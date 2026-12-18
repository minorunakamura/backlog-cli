//! TUI `bl`。端末の扱いと main loop、通信の thread。状態は `backlog_cli::tui::state`、描画は `backlog_cli::tui::view`。

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use backlog_cli::api::{self, Client};
use backlog_cli::config::{ImagesSetting, IssueCreateSettings};
use backlog_cli::resolve::resolve_id;
use backlog_cli::search::IssueQuery;
use backlog_cli::state_file;
use backlog_cli::tui::state::{
    BODY_IMAGE_CACHE_LIMIT, BodyImage, COMMENTS_PAGE_SIZE, Candidates, CommentFetch, CommentPage,
    CreateCandidates, CreateOptions, Effect, FamilyFetch, FamilyIssues, Fetched, IssueDetail,
    IssuePage, IssueRelations, IssueRow, Msg, NewIssue, PAGE_SIZE, RELATED_SEARCH_COUNT,
    RelatedLookup, Resolved, Startup, State, UpdateOptions, WriteFailure, create_options,
    parents_of_grandchildren, parse_candidates, parse_comments, parse_issue_detail,
    parse_issue_values, parse_issues, parse_project, parse_projects, startup_project,
};
use backlog_cli::tui::view;
use backlog_cli::{Error, ErrorKind, Write, config};
use clap::Parser;
use crossterm::event::{self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyEventKind};
use image::DynamicImage;
use ratatui::buffer::CellDiffOption;
use ratatui::layout::Size;
use ratatui_image::Resize;
use ratatui_image::picker::{Picker, ProtocolType};
use ratatui_image::sliced::SlicedProtocol;
use serde_json::Value;

/// Backlog の TUI。
#[derive(Parser)]
#[command(name = "bl", version)]
struct Cli {
    /// 共通設定の profile 名
    #[arg(long, default_value = "default")]
    profile: String,
}

/// 入力を待つ時間。この間隔で通信の結果も受け取る。
const POLL_INTERVAL: Duration = Duration::from_millis(50);

fn main() -> ExitCode {
    let cli = Cli::parse();
    // 設定の誤りは、端末を切り替える前に標準エラーへ出す。
    let setup = match setup(&cli) {
        Ok(setup) => setup,
        Err(err) => {
            eprintln!("{}", describe(&err));
            return ExitCode::from(err.kind.exit_code());
        }
    };
    let color = std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());

    // panic のときも貼付けのモードを戻す（端末の他の後始末は ratatui::init の hook が行う）。
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        disable_bracketed_paste();
        hook(info);
    }));
    let mut terminal = init_terminal();
    // 端末への問い合わせは、TUI に切り替えた後、入力を読み始める前に行う。
    let picker = image_picker(setup.images);
    let result = run(&mut terminal, setup, color, picker);
    restore_terminal();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("端末の操作に失敗しました: {err}");
            ExitCode::FAILURE
        }
    }
}

/// 端末を TUI に切り替え、bracketed paste を有効にする（貼付けの改行を Enter として受け取らないため）。
fn init_terminal() -> ratatui::DefaultTerminal {
    let terminal = ratatui::init();
    let _ = crossterm::execute!(std::io::stdout(), EnableBracketedPaste);
    terminal
}

/// 本文の中の画像に使う端末の判別結果。画像を出さないときは `None`（`off` は問い合わせない）。
/// 問い合わせの失敗と、`auto` で kitty graphics・iTerm2・Sixel と分からなかったとき（ブロック文字での代用はしない）も `None`。
fn image_picker(setting: ImagesSetting) -> Option<Picker> {
    if setting == ImagesSetting::Off {
        return None;
    }
    let mut picker = Picker::from_query_stdio().ok()?;
    match setting {
        // kitty graphics の応答のない端末（herdr の pane の中など）でも kitty graphics を使う。セルの大きさは
        // 問い合わせの結果（応答がなければ ratatui-image の ioctl の値）を使う。問い合わせ自体が失敗（`Err`）
        // したら、端末の状態が分からないので画像なしで続ける。
        ImagesSetting::Kitty => picker.set_protocol_type(ProtocolType::Kitty),
        _ if picker.protocol_type() == ProtocolType::Halfblocks => return None,
        _ => {}
    }
    Some(picker)
}

/// `init_terminal` の逆。
fn restore_terminal() {
    disable_bracketed_paste();
    ratatui::restore();
}

fn disable_bracketed_paste() {
    let _ = crossterm::execute!(std::io::stdout(), DisableBracketedPaste);
}

/// 最後にポップアップで選んだプロジェクトの保存先。
struct LastProject {
    profile: String,
    path: Result<PathBuf, String>,
}

impl LastProject {
    fn read(&self) -> Result<Option<String>, String> {
        let path = self.path.as_ref().map_err(Clone::clone)?;
        state_file::read_last_project(path, &self.profile)
    }

    fn write(&self, key: &str) -> Result<(), String> {
        let path = self.path.as_ref().map_err(Clone::clone)?;
        state_file::write_last_project(path, &self.profile, key)
    }
}

/// 起動時に読む設定。
struct Setup {
    client: Client,
    /// ブラウザで開く URL の基底（profile の `spaceUrl`）。
    space_url: String,
    /// 共通設定の `editor`。
    editor: Option<Vec<String>>,
    /// 共通設定の `images`。
    images: ImagesSetting,
    /// 起動時に開くプロジェクト。
    startup: Startup,
    /// 最後のプロジェクトを覚える profile 名と、状態ファイルの場所（分からなければ最下行に出す文）。
    last_project: LastProject,
    /// 作業ディレクトリの設定 `issue.list.status`。
    status_names: Vec<String>,
    /// 作業ディレクトリの設定 `issue.create`。
    create_defaults: IssueCreateSettings,
}

fn setup(cli: &Cli) -> Result<Setup, Error> {
    if cli.profile.is_empty() {
        return Err(Error::input("--profile の値が空です"));
    }
    let settings = config::load_workdir_settings()?;
    let profile = config::load_profile(&cli.profile)?;
    let client = Client::new(
        format!("{}/api/v2", profile.space_url),
        profile.api_key,
        api::DEFAULT_TIMEOUT,
    );
    let last_project = LastProject {
        profile: cli.profile.clone(),
        path: state_file::state_path(),
    };
    let startup = startup_project(
        settings.project.filter(|p| !p.is_empty()),
        last_project.read(),
    );
    let (list, create) = match settings.issue {
        Some(issue) => (issue.list, issue.create),
        None => (None, None),
    };
    Ok(Setup {
        client,
        space_url: profile.space_url,
        editor: profile.editor,
        images: profile.images,
        startup,
        last_project,
        status_names: list.and_then(|l| l.status).unwrap_or_default(),
        create_defaults: create.unwrap_or_default(),
    })
}

/// decode 済みの本文の画像（添付の id ごと）。幅の変更や editor からの戻りで、取得し直さずに作り直すために持つ。
type DecodedImages = Arc<Mutex<HashMap<u64, Arc<DynamicImage>>>>;

fn run(
    terminal: &mut ratatui::DefaultTerminal,
    setup: Setup,
    color: bool,
    picker: Option<Picker>,
) -> std::io::Result<()> {
    let Setup {
        client,
        space_url,
        editor,
        images: _,
        startup,
        last_project,
        status_names,
        create_defaults,
    } = setup;
    let (mut state, effects) =
        State::new(startup, status_names, create_defaults, space_url.clone());
    state.images.enabled = picker.is_some();
    let (client, space_url) = (Arc::new(client), Arc::new(space_url));
    let images = picker.map(|picker| (Arc::new(picker), DecodedImages::default()));
    let (tx, rx): (Sender<Msg>, Receiver<Msg>) = mpsc::channel();
    let dispatch = |terminal: &mut ratatui::DefaultTerminal, effects: Vec<Effect>| {
        dispatch(
            terminal,
            editor.as_deref(),
            &last_project,
            &client,
            &space_url,
            images.as_ref(),
            &tx,
            effects,
        )
    };
    dispatch(terminal, effects)?;
    let mut redraw_all = false;
    while !state.quit {
        let mut limits = view::ScrollLimits::default();
        terminal.draw(|frame| {
            limits = view::draw(frame, &state, color);
            if redraw_all {
                for cell in &mut frame.buffer_mut().content {
                    cell.diff_option = CellDiffOption::AlwaysUpdate;
                }
            }
        })?;
        redraw_all = false;
        state.update(Msg::DetailScrollLimit { max: limits.detail });
        state.update(Msg::CommentsScrollLimit {
            max: limits.comments,
        });
        state.update(Msg::IssueListRows {
            rows: limits.issue_rows,
        });
        state.update(Msg::IssueListWidth {
            width: limits.issue_width,
        });
        state.update(Msg::BodyImagesDrawn {
            ids: limits.drawn_images,
        });
        let effects = state.update(Msg::DetailBodyWidth {
            width: limits.detail_width,
        });
        dispatch(terminal, effects)?;
        if event::poll(POLL_INTERVAL)? {
            // 大きさの変更は、次の描画で反映する。
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    let list_columns = state.list_columns;
                    let effects = state.update(Msg::Key(key));
                    if state.list_columns != list_columns {
                        // 列の位置がずれ、全角の文字の右半分が端末で背景色付きで消されることがある。
                        // ratatui の差分はその桁を書き直さないので、次の描画で全セルを差分に関係なく
                        // 書き直す（画面を消さないので、ちらつかない）。
                        redraw_all = true;
                    }
                    dispatch(terminal, effects)?;
                }
                Event::Paste(text) => dispatch(terminal, state.update(Msg::Paste(text)))?,
                _ => {}
            }
        }
        while let Ok(msg) = rx.try_recv() {
            let loaded = matches!(msg, Msg::BodyImageLoaded { .. });
            dispatch(terminal, state.update(msg))?;
            // decode 済みの画像も、上限を超えたら表示中の本文が参照していない画像を全部捨てる。
            if loaded && let Some((_, decoded)) = &images {
                let mut decoded = decoded.lock().unwrap_or_else(|e| e.into_inner());
                if decoded.len() > BODY_IMAGE_CACHE_LIMIT {
                    let shown: Vec<u64> = state.body_images().iter().map(|a| a.id).collect();
                    decoded.retain(|id, _| shown.contains(id));
                }
            }
        }
    }
    Ok(())
}

/// 操作を実行し、結果を channel に送る。editor は端末を渡すので、main loop の中で起動して終了を待つ
/// （その間は端末の入力を読まない）。状態ファイルの保存も main loop の中で行う（小さなファイルの書込み）。
/// 他は要求ごとに thread を作る。終了後に届いた結果は捨てられる。
#[allow(clippy::too_many_arguments)]
fn dispatch(
    terminal: &mut ratatui::DefaultTerminal,
    editor: Option<&[String]>,
    last_project: &LastProject,
    client: &Arc<Client>,
    space_url: &Arc<String>,
    images: Option<&(Arc<Picker>, DecodedImages)>,
    tx: &Sender<Msg>,
    effects: Vec<Effect>,
) -> std::io::Result<()> {
    for effect in effects {
        if let Effect::LoadBodyImage { key, id, width } = effect {
            // 画像が無効なら state は要求を出さない。
            let Some((picker, decoded)) = images else {
                continue;
            };
            let (client, picker, decoded) =
                (Arc::clone(client), Arc::clone(picker), Arc::clone(decoded));
            let tx = tx.clone();
            std::thread::spawn(move || {
                let result = load_body_image(&client, &picker, &decoded, &key, id, width);
                let _ = tx.send(Msg::BodyImageLoaded {
                    key,
                    id,
                    width,
                    result,
                });
            });
            continue;
        }
        if let Effect::OpenEditor { text } = effect {
            let result = edit_in_editor(terminal, editor, &text)?;
            let _ = tx.send(Msg::EditorClosed { result });
            continue;
        }
        if let Effect::OpenConfigEditor = effect {
            let result = edit_config(terminal, editor)?;
            let _ = tx.send(Msg::ConfigEditorClosed { result });
            continue;
        }
        if let Effect::SaveLastProject { key } = &effect {
            let result = last_project.write(key);
            let _ = tx.send(Msg::LastProjectSaved { result });
            continue;
        }
        let client = Arc::clone(client);
        let space_url = Arc::clone(space_url);
        let tx = tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(perform(&client, &space_url, effect));
        });
    }
    Ok(())
}

/// 本文を一時ファイルに書いて editor で開く（Ratatui 公式の手順: 端末を戻してから起動し、終了を待って入り直し、画面を消す）。
/// shell は介さない。editor が正常終了し、内容を読めたときだけ `Ok` で本文を返す。
/// 外側の `Err` は端末の入り直しの失敗（アプリを続けられない）。
fn edit_in_editor(
    terminal: &mut ratatui::DefaultTerminal,
    editor: Option<&[String]>,
    text: &str,
) -> std::io::Result<Result<String, String>> {
    let file = match write_temp_file(text) {
        Ok(file) => file,
        Err(e) => return Ok(Err(format!("本文を一時ファイルに書けませんでした: {e}"))),
    };
    let result =
        run_editor(terminal, editor, file.path(), "。本文は変えていません")?.and_then(|()| {
            std::fs::read_to_string(file.path()).map_err(|e| {
                format!("editor で編集した本文を読めませんでした: {e}。本文は変えていません")
            })
        });
    Ok(result)
}

/// 共通設定のファイルを editor で直接開く（一時ファイルではない）。変更は次回の起動から反映する（読み直さない）。
fn edit_config(
    terminal: &mut ratatui::DefaultTerminal,
    editor: Option<&[String]>,
) -> std::io::Result<Result<(), String>> {
    let path = match config::config_path() {
        Ok(path) => path,
        Err(err) => return Ok(Err(describe(&err))),
    };
    run_editor(terminal, editor, &path, "")
}

/// editor で `path` を開き、終了を待つ（Ratatui 公式の手順: 端末を戻してから起動し、終了を待って入り直し、画面を消す）。
/// shell は介さない。正常終了なら `Ok`。失敗の文の末尾に `failed_suffix` を足す。
/// 外側の `Err` は端末の入り直しの失敗（アプリを続けられない）。
fn run_editor(
    terminal: &mut ratatui::DefaultTerminal,
    editor: Option<&[String]>,
    path: &std::path::Path,
    failed_suffix: &str,
) -> std::io::Result<Result<(), String>> {
    let Some((program, args)) = editor.and_then(<[String]>::split_first) else {
        return Ok(Err(
            "設定エラー: 共通設定に editor がありません（例: \"editor\": [\"nvim\"]）".to_string(),
        ));
    };
    restore_terminal();
    let status = std::process::Command::new(program)
        .args(args)
        .arg(path)
        .status();
    *terminal = init_terminal();
    terminal.clear()?;
    Ok(match status {
        Err(e) => Err(format!("editor（{program}）を起動できませんでした: {e}")),
        Ok(status) if !status.success() => Err(format!(
            "editor（{program}）が失敗しました（{status}）{failed_suffix}"
        )),
        Ok(_) => Ok(()),
    })
}

fn write_temp_file(text: &str) -> std::io::Result<tempfile::NamedTempFile> {
    use std::io::Write as _;
    let mut file = tempfile::Builder::new()
        .prefix("bl-body-")
        .suffix(".md")
        .tempfile()?;
    file.write_all(text.as_bytes())?;
    file.flush()?;
    Ok(file)
}

fn perform(client: &Client, space_url: &str, effect: Effect) -> Msg {
    match effect {
        Effect::FetchProjects { generation } => Msg::ProjectsLoaded {
            generation,
            result: fetch_projects(client).map_err(|e| describe(&e)),
        },
        Effect::ResolveProject {
            generation,
            project,
            status_names,
        } => Msg::ProjectResolved {
            generation,
            result: resolve_project(client, &project, &status_names).map_err(|e| describe(&e)),
        },
        Effect::FetchIssues {
            target,
            query,
            with_count,
        } => Msg::IssuesLoaded {
            target,
            result: fetch_issues(client, &query, target.page, with_count).map_err(|e| describe(&e)),
        },
        Effect::FetchSearchCandidates {
            generation,
            project_id,
        } => Msg::SearchCandidatesLoaded {
            generation,
            result: fetch_search_candidates(client, project_id).map_err(|e| describe(&e)),
        },
        Effect::FetchIssueDetail { target } => Msg::IssueDetailLoaded {
            result: fetch_issue_detail(client, &target.key).map_err(|e| describe(&e)),
            target,
        },
        Effect::FetchIssueRelations {
            target,
            issue_id,
            parent_issue_id,
        } => Msg::IssueRelationsLoaded {
            relations: fetch_issue_relations(client, &target.key, issue_id, parent_issue_id),
            target,
        },
        Effect::FetchIssueFamily { target, fetch } => Msg::IssueFamilyLoaded {
            result: fetch_issue_family(client, &fetch).map_err(|e| describe(&e)),
            target,
        },
        Effect::FetchComments {
            target,
            fetch,
            with_count,
        } => Msg::CommentsLoaded {
            result: fetch_comments(client, &target.key, fetch, with_count)
                .map_err(|e| describe(&e)),
            target,
        },
        Effect::OpenInBrowser { key } => Msg::BrowserOpened {
            result: open_in_browser(space_url, &key),
        },
        Effect::CopyIssue { key, summary } => Msg::Copied {
            result: copy_issue(space_url, &key, summary.as_deref()),
        },
        Effect::OpenUrl { url } => Msg::BrowserOpened {
            result: open_url(&url),
        },
        Effect::DownloadAttachment { key, id, name } => Msg::AttachmentDownloaded {
            result: download_attachment(client, &key, id, &name),
        },
        Effect::FetchCreateOptions {
            generation,
            project_id,
            defaults,
        } => Msg::CreateOptionsLoaded {
            generation,
            result: fetch_create_options(client, project_id, &defaults).map_err(|e| describe(&e)),
        },
        Effect::CreateIssue { generation, issue } => Msg::IssueCreated {
            generation,
            result: create_issue(client, &issue),
        },
        Effect::FetchUpdateOptions { generation, key } => Msg::UpdateOptionsLoaded {
            generation,
            result: fetch_update_options(client, &key).map_err(|e| describe(&e)),
        },
        Effect::UpdateIssue {
            generation,
            key,
            form,
        } => Msg::IssueUpdated {
            generation,
            result: update_issue(client, &key, &form),
        },
        Effect::AddComment {
            generation,
            key,
            content,
        } => Msg::CommentWritten {
            generation,
            result: comment_written(
                client.post_form(
                    &format!("/issues/{}/comments", api::path_segment(&key)),
                    &[("content", content)],
                ),
                key,
            ),
        },
        Effect::UpdateComment {
            generation,
            key,
            comment_id,
            content,
        } => Msg::CommentWritten {
            generation,
            result: comment_written(
                client.patch_form(
                    &format!("/issues/{}/comments/{comment_id}", api::path_segment(&key)),
                    &[("content", content)],
                ),
                key,
            ),
        },
        Effect::FindRelatedCandidates { generation, lookup } => Msg::RelatedCandidatesLoaded {
            generation,
            result: find_related_candidates(client, &lookup).map_err(|e| describe(&e)),
        },
        Effect::AddRelatedIssue {
            generation,
            key,
            target_id,
        } => Msg::RelatedIssueWritten {
            generation,
            // 関連課題の追加の成功は 201 ではなく 200（相手の課題を返す）。
            result: client
                .post_form_expecting(
                    &format!("/issues/{}/relatedIssues", api::path_segment(&key)),
                    &[("targetIssueId", target_id.to_string())],
                    200,
                )
                .map(|_| ())
                .map_err(write_failure),
        },
        Effect::RemoveRelatedIssue {
            generation,
            key,
            target_id,
        } => Msg::RelatedIssueWritten {
            generation,
            result: client
                .delete(&format!(
                    "/issues/{}/relatedIssues/{target_id}",
                    api::path_segment(&key)
                ))
                .map(|_| ())
                .map_err(write_failure),
        },
        Effect::FetchMyself => Msg::MyselfLoaded {
            result: myself_id(client).map_err(|e| describe(&e)),
        },
        Effect::OpenEditor { .. }
        | Effect::OpenConfigEditor
        | Effect::SaveLastProject { .. }
        | Effect::LoadBodyImage { .. } => {
            unreachable!("editor と状態ファイルの保存と本文の画像は dispatch で行う")
        }
    }
}

/// 作成のフォームの候補と、作業ディレクトリの設定 `issue.create` の初期値。課題の検索 API は使わない。
fn fetch_create_options(
    client: &Client,
    project_id: u64,
    defaults: &IssueCreateSettings,
) -> Result<CreateOptions, Error> {
    let myself_id = myself_id(client)?;
    create_options(
        defaults,
        &client.get(&format!("/projects/{project_id}/issueTypes"))?,
        &client.get("/priorities")?,
        &client.get(&format!("/projects/{project_id}/users"))?,
        &client.get(&format!("/projects/{project_id}/versions"))?,
        myself_id,
    )
}

/// 更新のフォームの、課題の現在の値と、その課題のプロジェクトの候補。課題の検索 API は使わない。
fn fetch_update_options(client: &Client, key: &str) -> Result<UpdateOptions, Error> {
    let issue = client.get(&format!("/issues/{}", api::path_segment(key)))?;
    let current = parse_issue_values(&issue)
        .ok_or_else(|| Error::network("Backlog の課題の応答の形が違います"))?;
    let project_id = current.project_id;
    let list = |path: &str, what: &str| {
        parse_candidates(&client.get(path)?)
            .ok_or_else(|| Error::network(format!("Backlog の{what}一覧の応答の形が違います")))
    };
    let candidates = CreateCandidates {
        issue_types: list(&format!("/projects/{project_id}/issueTypes"), "種別")?,
        priorities: list("/priorities", "優先度")?,
        statuses: list(&format!("/projects/{project_id}/statuses"), "状態")?,
        resolutions: list("/resolutions", "完了理由")?,
        users: list(&format!("/projects/{project_id}/users"), "ユーザー")?,
        milestones: list(
            &format!("/projects/{project_id}/versions"),
            "マイルストーン",
        )?,
        myself_id: myself_id(client)?,
    };
    Ok(UpdateOptions {
        candidates,
        current,
    })
}

/// `PATCH /issues/:key` を1回送る。自動で再送しない。
fn update_issue(
    client: &Client,
    key: &str,
    form: &[(&'static str, String)],
) -> Result<String, WriteFailure> {
    written_key(
        client.patch_form(&format!("/issues/{}", api::path_segment(key)), form),
        "更新",
    )
}

/// 作成・更新の応答から課題キーを読む。`what` は「作成」か「更新」。
fn written_key(result: Result<Value, Error>, what: &str) -> Result<String, WriteFailure> {
    let written = result.map_err(write_failure)?;
    // 成功の応答の後に課題キーを読めなければ、実施済みとして扱う。
    written
        .get("issueKey")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| WriteFailure {
            message: format!("通信エラー: Backlog の{what}の応答に issueKey がありません"),
            write: Write::Performed,
        })
}

/// コメントの追加・編集の結果。応答はコメント object（`issueKey` を持たない）なので、成功なら送った課題のキーを返す。
fn comment_written(result: Result<Value, Error>, key: String) -> Result<String, WriteFailure> {
    result.map(|_| key).map_err(write_failure)
}

fn write_failure(err: Error) -> WriteFailure {
    WriteFailure {
        message: describe(&err),
        // client が書込みの結果を付ける。付いていなければ判別できないので結果不明。
        write: err.write.unwrap_or(Write::Unknown),
    }
}

/// 認証ユーザー（API key のユーザー）の ID。
fn myself_id(client: &Client) -> Result<u64, Error> {
    client
        .get("/users/myself")?
        .get("id")
        .and_then(Value::as_u64)
        .ok_or_else(|| Error::network("Backlog の認証ユーザーの応答に id がありません"))
}

/// `POST /issues` を1回送る。自動で再送しない。空の本文と日付は送らない。
fn create_issue(client: &Client, issue: &NewIssue) -> Result<String, WriteFailure> {
    let (Some(issue_type_id), Some(priority_id)) = (issue.issue_type_id, issue.priority_id) else {
        return Err(WriteFailure {
            message: "入力エラー: 種別と優先度は必須です".to_string(),
            write: Write::NotPerformed,
        });
    };
    let mut form = vec![
        ("projectId", issue.project_id.to_string()),
        ("summary", issue.summary.clone()),
        ("issueTypeId", issue_type_id.to_string()),
        ("priorityId", priority_id.to_string()),
    ];
    if !issue.description.is_empty() {
        form.push(("description", issue.description.clone()));
    }
    if let Some(id) = issue.assignee_id {
        form.push(("assigneeId", id.to_string()));
    }
    if !issue.start_date.is_empty() {
        form.push(("startDate", issue.start_date.clone()));
    }
    if !issue.due_date.is_empty() {
        form.push(("dueDate", issue.due_date.clone()));
    }
    for id in &issue.milestone_ids {
        form.push(("milestoneId[]", id.to_string()));
    }
    if let Some(id) = issue.parent_issue_id {
        form.push(("parentIssueId", id.to_string()));
    }
    written_key(client.post_form("/issues", &form), "作成")
}

/// 検索のダイアログの候補。課題の検索 API は使わない。
fn fetch_search_candidates(client: &Client, project_id: u64) -> Result<Candidates, Error> {
    let list = |path: &str, what: &str| {
        parse_candidates(&client.get(&format!("/projects/{project_id}/{path}"))?)
            .ok_or_else(|| Error::network(format!("Backlog の{what}一覧の応答の形が違います")))
    };
    let myself_id = myself_id(client)?;
    Ok(Candidates {
        statuses: list("statuses", "状態")?,
        users: list("users", "ユーザー")?,
        milestones: list("versions", "マイルストーン")?,
        myself_id,
    })
}

fn fetch_issue_detail(client: &Client, key: &str) -> Result<IssueDetail, Error> {
    let issue = client.get(&format!("/issues/{}", api::path_segment(key)))?;
    parse_issue_detail(&issue).ok_or_else(|| Error::network("Backlog の課題の応答の形が違います"))
}

/// 課題 `key`（ID `issue_id`）の直下の子（期限日の昇順、孫の件数つき。100 件まで）と関連課題、親があれば親課題。
/// 項目ごとに取得し、失敗した項目は `Fetched::Failed`（属性の表で空欄。エラーは出さない）。
fn fetch_issue_relations(
    client: &Client,
    key: &str,
    issue_id: u64,
    parent_issue_id: Option<u64>,
) -> IssueRelations {
    let children = match children_of(client, &[issue_id]) {
        Ok(rows) => Fetched::Loaded(rows),
        Err(_) => Fetched::Failed,
    };
    let related = match client
        .get(&format!("/issues/{}/relatedIssues", api::path_segment(key)))
        .ok()
        .as_ref()
        .and_then(parse_issues)
    {
        Some(rows) => Fetched::Loaded(rows),
        None => Fetched::Failed,
    };
    let parent = match parent_issue_id {
        None => Fetched::Loaded(None),
        Some(id) => match issue_row(client, id) {
            Ok(row) => Fetched::Loaded(Some(row)),
            Err(_) => Fetched::Failed,
        },
    };
    IssueRelations {
        parent,
        children,
        related,
    }
}

/// 家系の残り: 最上位（`GET /issues/:id`）、子の階層（最上位の子。期限日の昇順、孫の件数つき、100 件まで）、
/// 孫（子を持つ子の ID をまとめた 1 要求。100 件まで）。どれかに失敗したら失敗。
fn fetch_issue_family(client: &Client, fetch: &FamilyFetch) -> Result<FamilyIssues, Error> {
    let top = match fetch.top_id {
        None => None,
        Some(id) => Some(issue_row(client, id)?),
    };
    let children = match fetch.children_of {
        None => None,
        Some(id) => Some(children_of(client, &[id])?),
    };
    let parents = match &children {
        Some(children) => parents_of_grandchildren(children),
        None => fetch.grandchildren_of.clone(),
    };
    let grandchildren = if parents.is_empty() {
        Vec::new()
    } else {
        children_of(client, &parents)?
    };
    Ok(FamilyIssues {
        top,
        children,
        grandchildren,
    })
}

/// 課題 `ids` の直下の子をまとめた 1 要求（期限日の昇順、孫の件数つき。100 件まで）。
fn children_of(client: &Client, ids: &[u64]) -> Result<Vec<IssueRow>, Error> {
    let parents: String = ids
        .iter()
        .map(|id| format!("parentIssueId%5B%5D={id}&"))
        .collect();
    let path =
        format!("/issues?{parents}sort=dueDate&order=asc&expand%5B%5D=childIssueSummary&count=100");
    parse_issues(&client.get(&path)?)
        .ok_or_else(|| Error::network("Backlog の課題一覧の応答の形が違います"))
}

/// 課題 `id` の 1 行（`GET /issues/:id`）。
fn issue_row(client: &Client, id: u64) -> Result<IssueRow, Error> {
    issue_row_at(client, &id.to_string())
}

/// 課題 `id_or_key` の 1 行（`GET /issues/:issueIdOrKey`）。
fn issue_row_at(client: &Client, id_or_key: &str) -> Result<IssueRow, Error> {
    let issue = client.get(&format!("/issues/{}", api::path_segment(id_or_key)))?;
    parse_issues(&Value::Array(vec![issue]))
        .and_then(|mut rows| rows.pop())
        .ok_or_else(|| Error::network("Backlog の課題の応答の形が違います"))
}

/// 関連課題の追加の相手の候補。課題キーならその課題 1 件、キーワードなら全プロジェクトの検索の 1 ページ。
fn find_related_candidates(
    client: &Client,
    lookup: &RelatedLookup,
) -> Result<Vec<IssueRow>, Error> {
    match lookup {
        RelatedLookup::Key(key) => Ok(vec![issue_row_at(client, key)?]),
        RelatedLookup::Search(query) => parse_issues(&client.get(&format!(
            "/issues?{}",
            query.list_query(RELATED_SEARCH_COUNT, 0)
        ))?)
        .ok_or_else(|| Error::network("Backlog の課題一覧の応答の形が違います")),
    }
}

/// コメントの1ページ。`minId` と `maxId` は境界の ID 自体を含まない。
fn fetch_comments(
    client: &Client,
    key: &str,
    fetch: CommentFetch,
    with_count: bool,
) -> Result<CommentPage, Error> {
    let bound = match fetch {
        CommentFetch::Newest => "order=desc".to_string(),
        CommentFetch::Oldest => "order=asc".to_string(),
        CommentFetch::OlderThan(id) => format!("order=desc&maxId={id}"),
        CommentFetch::NewerThan(id) => format!("order=asc&minId={id}"),
    };
    let path = format!(
        "/issues/{}/comments?count={COMMENTS_PAGE_SIZE}&{bound}",
        api::path_segment(key)
    );
    let comments = parse_comments(&client.get(&path)?)
        .ok_or_else(|| Error::network("Backlog のコメント一覧の応答の形が違います"))?;
    // 位置の「n/件数」の件数。窓を置き換えるとき（課題を開く、`r`、書込みの後、窓にない最古・最新）だけ取得する。
    let total = if with_count {
        let count = client
            .get(&format!(
                "/issues/{}/comments/count",
                api::path_segment(key)
            ))?
            .get("count")
            .and_then(Value::as_u64)
            .ok_or_else(|| Error::network("Backlog のコメント数の応答に count がありません"))?;
        Some(count)
    } else {
        None
    };
    Ok(CommentPage { comments, total })
}

/// 課題の URL（`<spaceUrl>/view/<課題キー>`）をブラウザで開く。
fn open_in_browser(space_url: &str, key: &str) -> Result<(), String> {
    open_url(&format!("{space_url}/view/{}", api::path_segment(key)))
}

/// `y` / `Y` でクリップボードに書くテキスト（`KEY` / `KEY 件名`）と HTML（課題キーだけを課題の URL へのリンクにし、
/// 件名を続ける）。URL は `open_in_browser` と同じ組み立て。
fn copy_payload(space_url: &str, key: &str, summary: Option<&str>) -> (String, String) {
    let url = format!(
        "{}/view/{}",
        space_url.trim_end_matches('/'),
        api::path_segment(key)
    );
    let link = format!(
        r#"<a href="{}">{}</a>"#,
        escape_html(&url),
        escape_html(key)
    );
    match summary {
        Some(summary) => (
            format!("{key} {summary}"),
            format!("{link} {}", escape_html(summary)),
        ),
        None => (key.to_string(), link),
    }
}

/// HTML の本文と属性の値のために `&` `<` `>` `"` をエスケープする（`&` を最初に）。
fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// JXA で一般のペーストボードを空にし、argv[0] を HTML、argv[1] をテキストとして書く。書けなければ throw して
/// 0 以外で終わる。値はスクリプトに埋め込まず argv で受け取る。
const COPY_SCRIPT: &str = "ObjC.import('AppKit');
function run(argv) {
  const pasteboard = $.NSPasteboard.generalPasteboard;
  pasteboard.clearContents;
  if (!pasteboard.setStringForType($(argv[0]), 'public.html')) throw new Error('public.html');
  if (!pasteboard.setStringForType($(argv[1]), 'public.utf8-plain-text')) throw new Error('public.utf8-plain-text');
}";

/// 課題のキー（`summary` があれば件名も）をテキストと HTML の 2 形式で、macOS の `osascript` でクリップボードに書く。
/// shell は介さない。成功ならコピーしたテキスト。
fn copy_issue(space_url: &str, key: &str, summary: Option<&str>) -> Result<String, String> {
    let (text, html) = copy_payload(space_url, key, summary);
    let status = std::process::Command::new("osascript")
        .args(["-l", "JavaScript", "-e", COPY_SCRIPT, &html, &text])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("コピーできませんでした: osascript を起動できません（{e}）"))?;
    if status.success() {
        Ok(text)
    } else {
        Err(format!(
            "コピーできませんでした: osascript が失敗しました（{status}）"
        ))
    }
}

/// URL を macOS の `open` に 1 つの引数で渡す。shell は介さない。
fn open_url(url: &str) -> Result<(), String> {
    let status = std::process::Command::new("open")
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("ブラウザで開けませんでした: open を起動できません（{e}）"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "ブラウザで開けませんでした: open が失敗しました（{status}）"
        ))
    }
}

fn fetch_projects(
    client: &Client,
) -> Result<(String, Vec<backlog_cli::tui::state::Project>), Error> {
    let space = client.get("/space")?;
    let name = space
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::network("Backlog のスペースの応答に name がありません"))?
        .to_string();
    let projects = parse_projects(&client.get("/projects")?)
        .ok_or_else(|| Error::network("Backlog のプロジェクト一覧の応答の形が違います"))?;
    Ok((name, projects))
}

/// プロジェクトの ID と、作業ディレクトリの設定 `issue.list.status` の状態の ID を得る。
/// 状態は `bl-cli issue list` と同じく名前の完全一致で解決し、`all` も状態の名前として扱う。
fn resolve_project(
    client: &Client,
    project: &str,
    status_names: &[String],
) -> Result<Resolved, Error> {
    let segment = api::path_segment(project);
    let value = client.get(&format!("/projects/{segment}"))?;
    let project = parse_project(&value)
        .ok_or_else(|| Error::network("Backlog のプロジェクトの応答の形が違います"))?;
    let list = client.get(&format!("/projects/{segment}/statuses"))?;
    let mut status_ids = Vec::new();
    for name in status_names {
        status_ids.push(resolve_id(&list, name, "issue.list.status", "状態")?);
    }
    // 標準の状態「完了」の ID は 4 で固定（削除できず、状態を追加しても変わらない）。
    let open_status_ids = parse_candidates(&list)
        .ok_or_else(|| Error::network("Backlog の状態一覧の応答の形が違います"))?
        .into_iter()
        .map(|c| c.id)
        .filter(|id| *id != 4)
        .collect();
    Ok(Resolved {
        project,
        status_ids,
        open_status_ids,
    })
}

fn fetch_issues(
    client: &Client,
    query: &IssueQuery,
    page: u64,
    with_count: bool,
) -> Result<IssuePage, Error> {
    let offset = page * u64::from(PAGE_SIZE);
    let issues =
        parse_issues(&client.get(&format!("/issues?{}", query.list_query(PAGE_SIZE, offset)))?)
            .ok_or_else(|| Error::network("Backlog の課題一覧の応答の形が違います"))?;
    let total = if with_count {
        let count = client
            .get(&format!("/issues/count?{}", query.count_query()))?
            .get("count")
            .and_then(Value::as_u64)
            .ok_or_else(|| Error::network("Backlog の課題数の応答に count がありません"))?;
        Some(count)
    } else {
        None
    };
    Ok(IssuePage { issues, total })
}

/// 画面と標準エラーに出す、日本語の文。
fn describe(err: &Error) -> String {
    let label = match err.kind {
        ErrorKind::Input => "入力エラー",
        ErrorKind::Config => "設定エラー",
        ErrorKind::Api => "API エラー",
        ErrorKind::Network => "通信エラー",
    };
    format!("{label}: {}", err.message)
}

/// 本文の画像を、本文の幅 `width` までに縦横比を保って縮小し（拡大しない）、端末向けに変換する。
/// decode 済みの画像がなければ、添付を取得して decode し（GIF は 1 枚目。上限は `image` crate の既定）、持っておく。
fn load_body_image(
    client: &Client,
    picker: &Picker,
    decoded: &DecodedImages,
    key: &str,
    id: u64,
    width: u16,
) -> Result<BodyImage, String> {
    let cached = decoded
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&id)
        .cloned();
    let image = match cached {
        Some(image) => image,
        None => {
            let mut bytes = Vec::new();
            let path = format!("/issues/{}/attachments/{id}", api::path_segment(key));
            client
                .download(&path, &mut bytes)
                .map_err(|e| describe(&e))?;
            let image = Arc::new(decode_image(&bytes)?);
            decoded
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(id, Arc::clone(&image));
            image
        }
    };
    body_image(picker, &image, width)
}

/// 画像のデータを decode する（形式は中身から判別する。GIF は 1 枚目）。
fn decode_image(bytes: &[u8]) -> Result<DynamicImage, String> {
    image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())
}

/// kitty graphics の行番号の結合文字の数（ratatui-image が公開していない）。これより高い画像は行がずれる。
const BODY_IMAGE_MAX_ROWS: u16 = 297;

/// decode 済みの画像を、幅 `width` 桁・高さ `BODY_IMAGE_MAX_ROWS` 行までに縦横比を保って縮小し（拡大しない）、端末向けに変換する。
fn body_image(picker: &Picker, image: &DynamicImage, width: u16) -> Result<BodyImage, String> {
    SlicedProtocol::new_with_resize(
        picker,
        image.clone(),
        Size::new(width, BODY_IMAGE_MAX_ROWS),
        Resize::Fit(None),
    )
    .map(BodyImage)
    .map_err(|e| e.to_string())
}

/// 添付を `$HOME/Downloads` に保存する。HOME がなければエラー。
fn download_attachment(client: &Client, key: &str, id: u64, name: &str) -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .ok_or("保存できませんでした: HOME が設定されていません")?;
    let path = format!("/issues/{}/attachments/{id}", api::path_segment(key));
    save_new_file(&PathBuf::from(home).join("Downloads"), name, |file| {
        client.download(&path, file).map_err(|e| describe(&e))
    })
}

/// `dir` に添付の名前のファイルを新しく作り、`write` で書く。`dir` は作らない。
/// 同じ名前があれば番号を付ける（`create_new` で開くので、競合しても上書きしない）。失敗したら書きかけを消す。
fn save_new_file(
    dir: &std::path::Path,
    name: &str,
    write: impl FnOnce(&mut std::fs::File) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let name = download_file_name(name)?;
    if !dir.is_dir() {
        return Err(format!(
            "保存できませんでした: 保存先がありません（{}）",
            dir.display()
        ));
    }
    for n in 0..u32::MAX {
        let path = dir.join(numbered_file_name(name, n));
        let mut file = match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "保存できませんでした: {} を作れません（{e}）",
                    path.display()
                ));
            }
        };
        let result = write(&mut file).and_then(|_| {
            file.sync_all()
                .map_err(|e| format!("書込みに失敗しました（{e}）"))
        });
        return match result {
            Ok(()) => Ok(path),
            Err(message) => {
                drop(file);
                let _ = std::fs::remove_file(&path);
                Err(format!("保存できませんでした: {message}"))
            }
        };
    }
    Err(format!(
        "保存できませんでした: {name} の番号付きの名前が空いていません"
    ))
}

/// 添付の名前から、保存するファイル名（`/` より後ろの最後の部分）を決める。空、`.`、`..` はエラー。
fn download_file_name(name: &str) -> Result<&str, String> {
    let last = name.rsplit('/').next().unwrap_or_default();
    if matches!(last, "" | "." | "..") {
        return Err(format!(
            "保存できませんでした: 添付の名前（{name}）からファイル名を決められません"
        ));
    }
    Ok(last)
}

/// 同じ名前があるときの `n` 番目の名前（`a.png` → `a (1).png`）。番号は拡張子の前に入れる。
fn numbered_file_name(name: &str, n: u32) -> String {
    match name.rsplit_once('.') {
        _ if n == 0 => name.to_string(),
        // 先頭のドットだけの名前（`.bashrc`）は拡張子なしとして扱う。
        Some((stem, extension)) if !stem.is_empty() => format!("{stem} ({n}).{extension}"),
        _ => format!("{name} ({n})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `width`×`height` ピクセルの PNG のデータ。
    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        DynamicImage::new_rgb8(width, height)
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .unwrap();
        bytes
    }

    #[test]
    fn copy_payload_of_key_is_the_key_and_a_link_to_the_issue() {
        assert_eq!(
            copy_payload("https://example.backlog.com", "PRJ-123", None),
            (
                "PRJ-123".to_string(),
                r#"<a href="https://example.backlog.com/view/PRJ-123">PRJ-123</a>"#.to_string()
            )
        );
    }

    #[test]
    fn copy_payload_with_summary_follows_the_link_with_the_summary() {
        assert_eq!(
            copy_payload("https://example.backlog.com", "PRJ-123", Some("ログインできない")),
            (
                "PRJ-123 ログインできない".to_string(),
                r#"<a href="https://example.backlog.com/view/PRJ-123">PRJ-123</a> ログインできない"#
                    .to_string()
            )
        );
    }

    #[test]
    fn copy_payload_escapes_the_key_and_summary_only_in_the_html() {
        let (text, html) = copy_payload(
            "https://example.backlog.com",
            r#"A&"<>-1"#,
            Some(r#"a & b <c> "d" &lt;"#),
        );
        assert_eq!(text, r#"A&"<>-1 a & b <c> "d" &lt;"#);
        assert_eq!(
            html,
            concat!(
                r#"<a href="https://example.backlog.com/view/A%26%22%3C%3E-1">"#,
                "A&amp;&quot;&lt;&gt;-1</a> ",
                "a &amp; b &lt;c&gt; &quot;d&quot; &amp;lt;"
            )
        );
    }

    #[test]
    fn copy_payload_does_not_double_the_slash_after_the_space_url() {
        let (_, html) = copy_payload("https://example.backlog.com/", "PRJ-1", None);
        assert_eq!(
            html,
            r#"<a href="https://example.backlog.com/view/PRJ-1">PRJ-1</a>"#
        );
    }

    #[test]
    fn decode_image_reads_by_content_and_fails_on_broken_data() {
        let image = decode_image(&png(3, 2)).unwrap();
        assert_eq!((image.width(), image.height()), (3, 2));
        assert!(decode_image(b"not an image").is_err());
    }

    #[test]
    fn body_image_shrinks_to_the_width_keeping_the_ratio_and_does_not_enlarge() {
        // テストだけ Halfblocks で作る（端末に問い合わせない）。セルの大きさは 10×20 ピクセル。
        let picker = Picker::halfblocks();
        let size = |w: u32, h: u32, width: u16| {
            let image = decode_image(&png(w, h)).unwrap();
            body_image(&picker, &image, width).unwrap().0.size()
        };
        assert_eq!(size(400, 400, 20), Size::new(20, 10));
        assert_eq!(size(100, 100, 20), Size::new(10, 5));
        // 縦長の画像は高さ 297 行まで（幅はさらに縮む）。
        assert!(size(100, 20000, 20).height <= 297);
    }

    #[test]
    fn download_file_name_uses_only_the_last_part() {
        assert_eq!(download_file_name("a/b/c.png"), Ok("c.png"));
        assert_eq!(download_file_name("../x.png"), Ok("x.png"));
        assert_eq!(download_file_name("c.png"), Ok("c.png"));
        // `\` は区切りとして扱わない（`/` を含まないので保存先の外は指さない）。
        assert_eq!(download_file_name("a\\b.png"), Ok("a\\b.png"));
    }

    #[test]
    fn download_file_name_rejects_empty_dot_and_dot_dot() {
        for name in ["dir/", "..", ".", "", "a/..", "a/."] {
            assert!(download_file_name(name).is_err(), "{name}");
        }
    }

    #[test]
    fn save_new_file_writes_the_content_and_numbers_instead_of_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let write = |data: &'static [u8]| {
            move |file: &mut std::fs::File| {
                use std::io::Write as _;
                file.write_all(data).map_err(|e| e.to_string())
            }
        };
        let first = save_new_file(dir.path(), "a/../b/c.png", write(b"one")).unwrap();
        assert_eq!(first, dir.path().join("c.png"));
        assert_eq!(std::fs::read(&first).unwrap(), b"one");
        let second = save_new_file(dir.path(), "c.png", write(b"two")).unwrap();
        assert_eq!(second, dir.path().join("c (1).png"));
        assert_eq!(std::fs::read(&first).unwrap(), b"one");
        assert_eq!(std::fs::read(&second).unwrap(), b"two");
        let third = save_new_file(dir.path(), "c.png", write(b"3")).unwrap();
        assert_eq!(third, dir.path().join("c (2).png"));
    }

    #[test]
    fn save_new_file_does_not_create_a_missing_directory() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("Downloads");
        let err = save_new_file(&missing, "c.png", |_| Ok(())).unwrap_err();
        assert!(err.contains("保存先がありません"), "{err}");
        assert!(!missing.exists());
    }

    #[test]
    fn save_new_file_removes_the_partial_file_on_failure() {
        let dir = tempfile::tempdir().unwrap();
        let err = save_new_file(dir.path(), "c.png", |file| {
            use std::io::Write as _;
            file.write_all(b"partial").unwrap();
            Err("通信エラー: 途中で切れました".to_string())
        })
        .unwrap_err();
        assert_eq!(err, "保存できませんでした: 通信エラー: 途中で切れました");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn save_new_file_rejects_a_name_outside_the_directory() {
        let dir = tempfile::tempdir().unwrap();
        assert!(save_new_file(dir.path(), "a/..", |_| Ok(())).is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn numbered_file_name_puts_the_number_before_the_extension() {
        assert_eq!(numbered_file_name("c.png", 0), "c.png");
        assert_eq!(numbered_file_name("c.png", 1), "c (1).png");
        assert_eq!(numbered_file_name("a.tar.gz", 1), "a.tar (1).gz");
        assert_eq!(numbered_file_name("README", 2), "README (2)");
        assert_eq!(numbered_file_name(".bashrc", 1), ".bashrc (1)");
    }
}
