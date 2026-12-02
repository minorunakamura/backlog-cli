//! TUI `bl`。端末の扱いと main loop、通信の thread。状態は `backlog_cli::tui::state`、描画は `backlog_cli::tui::view`。

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use backlog_cli::api::{self, Client};
use backlog_cli::resolve::resolve_id;
use backlog_cli::search::IssueQuery;
use backlog_cli::tui::state::{
    Effect, IssuePage, Msg, PAGE_SIZE, Resolved, State, parse_issues, parse_project, parse_projects,
};
use backlog_cli::tui::view;
use backlog_cli::{Error, ErrorKind, config};
use clap::Parser;
use crossterm::event::{self, Event, KeyEventKind};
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
    let (client, project, status_names) = match setup(&cli) {
        Ok(setup) => setup,
        Err(err) => {
            eprintln!("{}", describe(&err));
            return ExitCode::from(err.kind.exit_code());
        }
    };
    let color = std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());

    let mut terminal = ratatui::init();
    let result = run(
        &mut terminal,
        Arc::new(client),
        project,
        status_names,
        color,
    );
    ratatui::restore();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("端末の操作に失敗しました: {err}");
            ExitCode::FAILURE
        }
    }
}

fn setup(cli: &Cli) -> Result<(Client, Option<String>, Vec<String>), Error> {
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
    let project = settings.project.filter(|p| !p.is_empty());
    let status_names = settings
        .issue
        .and_then(|i| i.list)
        .and_then(|l| l.status)
        .unwrap_or_default();
    Ok((client, project, status_names))
}

fn run(
    terminal: &mut ratatui::DefaultTerminal,
    client: Arc<Client>,
    project: Option<String>,
    status_names: Vec<String>,
    color: bool,
) -> std::io::Result<()> {
    let (tx, rx): (Sender<Msg>, Receiver<Msg>) = mpsc::channel();
    let (mut state, effects) = State::new(project, status_names);
    spawn_all(&client, &tx, effects);
    while !state.quit {
        terminal.draw(|frame| view::draw(frame, &state, color))?;
        if event::poll(POLL_INTERVAL)? {
            // 大きさの変更は、次の描画で反映する。
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                let effects = state.update(Msg::Key(key));
                spawn_all(&client, &tx, effects);
            }
        }
        while let Ok(msg) = rx.try_recv() {
            let effects = state.update(msg);
            spawn_all(&client, &tx, effects);
        }
    }
    Ok(())
}

/// 要求ごとに thread を作り、結果を channel に送る。終了後に届いた結果は捨てられる。
fn spawn_all(client: &Arc<Client>, tx: &Sender<Msg>, effects: Vec<Effect>) {
    for effect in effects {
        let client = Arc::clone(client);
        let tx = tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(perform(&client, effect));
        });
    }
}

fn perform(client: &Client, effect: Effect) -> Msg {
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
            project_id,
            status_ids,
            with_count,
        } => {
            let query = IssueQuery {
                project_id: Some(project_id),
                status_ids,
                ..IssueQuery::default()
            };
            Msg::IssuesLoaded {
                target,
                result: fetch_issues(client, &query, target.page, with_count)
                    .map_err(|e| describe(&e)),
            }
        }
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
    let project = parse_project(&client.get(&format!("/projects/{segment}"))?)
        .ok_or_else(|| Error::network("Backlog のプロジェクトの応答の形が違います"))?;
    let mut status_ids = Vec::new();
    if !status_names.is_empty() {
        let list = client.get(&format!("/projects/{segment}/statuses"))?;
        for name in status_names {
            status_ids.push(resolve_id(&list, name, "issue.list.status", "状態")?);
        }
    }
    Ok(Resolved {
        project,
        status_ids,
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
