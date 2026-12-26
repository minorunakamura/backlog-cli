use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

use backlog_cli::api::{self, Client};
use backlog_cli::attachment;
use backlog_cli::config;
use backlog_cli::resolve::resolve_id;
use backlog_cli::sanitize::{narrow_users, sanitize};
use backlog_cli::search::{IssueQuery, SELF_ASSIGNEE, SearchInput};
use backlog_cli::{Error, ErrorKind, Write};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::{Value, json};

/// Backlog の非対話 CLI
#[derive(Parser)]
#[command(name = "bl-cli", version)]
struct Cli {
    /// 使う profile（共通設定の profiles のキー）
    #[arg(long, global = true, default_value = "default")]
    profile: String,
    /// 結果を JSON で出す
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 参加プロジェクト
    #[command(subcommand)]
    Project(SpaceList),
    /// 優先度
    #[command(subcommand)]
    Priority(SpaceList),
    /// 完了理由
    #[command(subcommand)]
    Resolution(SpaceList),
    /// プロジェクトの種別
    #[command(subcommand)]
    IssueType(ProjectList),
    /// プロジェクトの状態
    #[command(subcommand)]
    Status(ProjectList),
    /// プロジェクトのユーザー
    #[command(subcommand)]
    User(ProjectList),
    /// プロジェクトのマイルストーン
    #[command(subcommand)]
    Milestone(ProjectList),
    /// 課題
    #[command(subcommand)]
    Issue(IssueCommand),
}

#[derive(Subcommand)]
enum SpaceList {
    /// 一覧を出す
    List,
}

#[derive(Subcommand)]
enum ProjectList {
    /// 一覧を出す
    List(ProjectArgs),
}

#[derive(Args)]
struct ProjectArgs {
    /// プロジェクトのキーか ID。省略時は .backlog/settings.json の project
    #[arg(short, long)]
    project: Option<String>,
}

#[derive(Subcommand)]
enum IssueCommand {
    /// 課題の検索（更新日時の降順で1ページ）
    List(IssueListArgs),
    /// 自分が担当の課題の検索（担当者は self に固定）
    Mine(SearchArgs),
    /// 課題の詳細
    View(IssueArgs),
    /// 課題の作成
    Create(Box<IssueCreateArgs>),
    /// 課題の部分更新（指定した項目だけを送る）
    Update(Box<IssueUpdateArgs>),
    /// コメント
    #[command(subcommand)]
    Comment(CommentCommand),
    /// 添付ファイル
    #[command(subcommand)]
    Attachment(AttachmentCommand),
}

#[derive(Subcommand)]
enum AttachmentCommand {
    /// 添付ファイルの一覧
    List(IssueArgs),
    /// 添付ファイルを保存し、保存したパスを出す。同じ名前のファイルがあれば上書きせず番号を付ける
    Download(AttachmentDownloadArgs),
}

#[derive(Args)]
struct AttachmentDownloadArgs {
    /// 課題のキーか ID
    issue: String,
    /// 添付ファイルの ID
    attachment_id: u64,
    /// 保存先のディレクトリ（作らない）。省略時は実行したディレクトリ
    #[arg(long, value_name = "ディレクトリ", default_value = ".")]
    dir: String,
}

#[derive(Subcommand)]
enum CommentCommand {
    /// コメントの一覧（変更履歴を含む）
    List(CommentListArgs),
    /// コメントの詳細
    View(CommentViewArgs),
    /// コメントの追加。状態・担当者・完了理由の変更があれば課題の更新の1回で送る
    Add(Box<CommentAddArgs>),
    /// 自分のコメントの本文の更新
    Update(CommentUpdateArgs),
}

#[derive(Args)]
struct IssueListArgs {
    #[command(flatten)]
    search: SearchArgs,
    /// 担当者の名前か self（反復で OR）
    #[arg(long)]
    assignee: Vec<String>,
    /// 担当者の ID（反復で OR）
    #[arg(long)]
    assignee_id: Vec<u64>,
}

/// `issue list` と `issue mine` に共通の検索条件。
#[derive(Args)]
struct SearchArgs {
    /// 件名と本文などに含むキーワード
    keyword: Option<String>,
    /// プロジェクトのキーか ID、all で全参加プロジェクト。省略時は .backlog/settings.json の project
    #[arg(short, long)]
    project: Option<String>,
    /// 状態の名前（反復で OR）。all で状態の条件を解除。省略時は .backlog/settings.json の issue.list.status
    #[arg(long)]
    status: Vec<String>,
    /// 状態の ID（反復で OR）
    #[arg(long)]
    status_id: Vec<u64>,
    /// マイルストーンの名前（反復で OR）
    #[arg(long)]
    milestone: Vec<String>,
    /// マイルストーンの ID（反復で OR）
    #[arg(long)]
    milestone_id: Vec<u64>,
    /// 件数（1〜100）
    #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u32).range(1..=100))]
    limit: u32,
    /// 開始位置
    #[arg(long, default_value_t = 0)]
    offset: u64,
}

#[derive(Args)]
struct IssueArgs {
    /// 課題のキーか ID
    issue: String,
}

#[derive(Args)]
struct IssueCreateArgs {
    /// プロジェクトのキーか ID。省略時は .backlog/settings.json の project
    #[arg(short, long)]
    project: Option<String>,
    /// 件名
    #[arg(long)]
    title: String,
    /// 親課題のキーか ID。数字だけなら ID、それ以外はキーとして取得して ID を得る
    #[arg(long)]
    parent: Option<String>,
    #[command(flatten)]
    fields: IssueFieldArgs,
}

#[derive(Args)]
struct IssueUpdateArgs {
    /// 課題のキーか ID
    issue: String,
    /// 件名
    #[arg(long)]
    title: Option<String>,
    #[command(flatten)]
    fields: IssueFieldArgs,
    #[command(flatten)]
    state: StatusResolutionArgs,
    /// 解除する項目（反復可）
    #[arg(long, value_enum)]
    clear: Vec<Clear>,
}

/// 本文の2つの指定。同時には使えない。課題の本文とコメントの本文に共通。
#[derive(Args)]
struct BodyArgs {
    /// 本文
    #[arg(long)]
    body: Option<String>,
    /// 本文のファイル。- で標準入力
    #[arg(long)]
    body_file: Option<String>,
}

/// 状態と完了理由。課題の更新と、変更つきのコメント追加に共通。名前と ID は同じ項目に両方は指定できない。
#[derive(Args)]
struct StatusResolutionArgs {
    /// 状態の名前
    #[arg(long)]
    status: Option<String>,
    /// 状態の ID
    #[arg(long)]
    status_id: Option<u64>,
    /// 完了理由の名前
    #[arg(long)]
    resolution: Option<String>,
    /// 完了理由の ID（0 も有効な値）
    #[arg(long)]
    resolution_id: Option<u64>,
}

/// 作成と更新に共通の項目。名前と ID は同じ項目に両方は指定できない。
#[derive(Args)]
struct IssueFieldArgs {
    #[command(flatten)]
    body: BodyArgs,
    /// 種別の名前
    #[arg(long)]
    issue_type: Option<String>,
    /// 種別の ID
    #[arg(long)]
    issue_type_id: Option<u64>,
    /// 優先度の名前
    #[arg(long)]
    priority: Option<String>,
    /// 優先度の ID
    #[arg(long)]
    priority_id: Option<u64>,
    /// 担当者の名前か self
    #[arg(long)]
    assignee: Option<String>,
    /// 担当者の ID
    #[arg(long)]
    assignee_id: Option<u64>,
    /// 開始日（yyyy-MM-dd）
    #[arg(long)]
    start_date: Option<String>,
    /// 期限日（yyyy-MM-dd）
    #[arg(long)]
    due_date: Option<String>,
    /// マイルストーンの名前（反復可。更新では指定した集合に置き換える）
    #[arg(long)]
    milestone: Vec<String>,
    /// マイルストーンの ID（反復可。更新では指定した集合に置き換える）
    #[arg(long)]
    milestone_id: Vec<u64>,
    /// 添付するファイル（反復可）。Markdown のプロジェクトでは、本文が参照していない画像の記述を本文の末尾に足す
    #[arg(long, value_name = "パス")]
    attach: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Clear {
    Assignee,
    Resolution,
    StartDate,
    DueDate,
    Milestones,
    Body,
}

#[derive(Args)]
struct CommentAddArgs {
    /// 課題のキーか ID
    issue: String,
    #[command(flatten)]
    body: BodyArgs,
    #[command(flatten)]
    state: StatusResolutionArgs,
    /// 担当者の名前か self
    #[arg(long)]
    assignee: Option<String>,
    /// 担当者の ID
    #[arg(long)]
    assignee_id: Option<u64>,
    /// 解除する項目（反復可）
    #[arg(long, value_enum)]
    clear: Vec<CommentClear>,
    /// 添付するファイル（反復可）。Markdown のプロジェクトでは、本文が参照していない画像の記述を本文の末尾に足す
    #[arg(long, value_name = "パス")]
    attach: Vec<String>,
}

/// コメント追加で解除できる項目。
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CommentClear {
    Assignee,
    Resolution,
}

#[derive(Args)]
struct CommentUpdateArgs {
    /// 課題のキーか ID
    issue: String,
    /// コメントの ID
    comment_id: u64,
    // 新しい本文。--body か --body-file のどちらかが必須（run_comment_update が確かめる）
    #[command(flatten)]
    body: BodyArgs,
}

#[derive(Args)]
struct CommentListArgs {
    /// 課題のキーか ID
    issue: String,
    /// 件数（1〜100）
    #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u32).range(1..=100))]
    limit: u32,
    /// この ID より大きいコメントだけ（境界は含まない）
    #[arg(long)]
    min_id: Option<u64>,
    /// この ID より小さいコメントだけ（境界は含まない）
    #[arg(long)]
    max_id: Option<u64>,
    /// 並び順
    #[arg(long, value_enum, default_value_t = Order::Desc)]
    order: Order,
}

#[derive(Clone, Copy, ValueEnum)]
enum Order {
    Asc,
    Desc,
}

#[derive(Args)]
struct CommentViewArgs {
    /// 課題のキーか ID
    issue: String,
    /// コメントの ID
    comment_id: u64,
}

/// 送る要求と、固定表示の形。
enum Request {
    /// 一覧。固定表示は1件1行で、`fields` をタブ区切りで出す（object の値は `name`）。
    List(String, &'static [&'static str]),
    Issue(String),
    Comments(String),
    Comment(String),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let is_write = matches!(
        cli.command,
        Command::Issue(
            IssueCommand::Create(_)
                | IssueCommand::Update(_)
                | IssueCommand::Comment(CommentCommand::Add(_) | CommentCommand::Update(_))
        )
    );
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mut err) => {
            // 書込みコマンドの失敗には必ず write を付ける。client が付けていなければ、要求を出す前の失敗なので未実施。
            if is_write && err.write.is_none() {
                err.write = Some(Write::NotPerformed);
            }
            report(&err, cli.json);
            ExitCode::from(err.kind.exit_code())
        }
    }
}

fn run(cli: &Cli) -> Result<(), Error> {
    if cli.profile.is_empty() {
        return Err(Error::input("--profile の値が空です"));
    }
    let request = match &cli.command {
        Command::Issue(IssueCommand::List(args)) => {
            let input = search_input(&args.search, &args.assignee, &args.assignee_id);
            return run_search(cli, input, &args.search);
        }
        Command::Issue(IssueCommand::Mine(args)) => {
            let input = search_input(args, &[SELF_ASSIGNEE.to_string()], &[]);
            return run_search(cli, input, args);
        }
        Command::Issue(IssueCommand::Create(args)) => return run_create(cli, args),
        Command::Issue(IssueCommand::Update(args)) => return run_update(cli, args),
        Command::Issue(IssueCommand::Comment(CommentCommand::Add(args))) => {
            return run_comment_add(cli, args);
        }
        Command::Issue(IssueCommand::Comment(CommentCommand::Update(args))) => {
            return run_comment_update(cli, args);
        }
        Command::Issue(IssueCommand::Attachment(AttachmentCommand::Download(args))) => {
            return run_attachment_download(cli, args);
        }
        Command::Issue(IssueCommand::Attachment(AttachmentCommand::List(args))) => Request::List(
            format!("/issues/{}/attachments", issue_segment(&args.issue)?),
            &["id", "name", "size", "createdUser", "created"],
        ),
        Command::Project(SpaceList::List) => {
            Request::List("/projects".into(), &["id", "projectKey", "name"])
        }
        Command::Priority(SpaceList::List) => Request::List("/priorities".into(), &["id", "name"]),
        Command::Resolution(SpaceList::List) => {
            Request::List("/resolutions".into(), &["id", "name"])
        }
        Command::IssueType(ProjectList::List(args)) => Request::List(
            format!("/projects/{}/issueTypes", project_segment(args)?),
            &["id", "name"],
        ),
        Command::Status(ProjectList::List(args)) => Request::List(
            format!("/projects/{}/statuses", project_segment(args)?),
            &["id", "name"],
        ),
        Command::User(ProjectList::List(args)) => Request::List(
            format!("/projects/{}/users", project_segment(args)?),
            &["id", "userId", "name"],
        ),
        Command::Milestone(ProjectList::List(args)) => Request::List(
            format!("/projects/{}/versions", project_segment(args)?),
            &["id", "name"],
        ),
        Command::Issue(IssueCommand::View(args)) => {
            Request::Issue(format!("/issues/{}", issue_segment(&args.issue)?))
        }
        Command::Issue(IssueCommand::Comment(CommentCommand::List(args))) => {
            let order = match args.order {
                Order::Asc => "asc",
                Order::Desc => "desc",
            };
            let mut path = format!(
                "/issues/{}/comments?count={}&order={order}",
                issue_segment(&args.issue)?,
                args.limit
            );
            if let Some(id) = args.min_id {
                path.push_str(&format!("&minId={id}"));
            }
            if let Some(id) = args.max_id {
                path.push_str(&format!("&maxId={id}"));
            }
            Request::Comments(path)
        }
        Command::Issue(IssueCommand::Comment(CommentCommand::View(args))) => {
            Request::Comment(format!(
                "/issues/{}/comments/{}",
                issue_segment(&args.issue)?,
                args.comment_id
            ))
        }
    };
    let path = match &request {
        Request::List(path, _)
        | Request::Issue(path)
        | Request::Comments(path)
        | Request::Comment(path) => path,
    };
    let client = connect(cli)?;
    let mut body = client.get(path)?;
    narrow_users(&mut body);
    match request {
        Request::List(_, _) | Request::Comments(_) => {
            let Some(items) = body.as_array() else {
                return Err(Error::network("Backlog の応答が一覧の形ではありません"));
            };
            if cli.json {
                println!("{}", json!({ "items": items }));
            } else if let Request::List(_, fields) = request {
                for item in items {
                    let cells: Vec<String> = fields
                        .iter()
                        .map(|f| item.get(*f))
                        .map(|v| cell(v.and_then(|v| v.get("name")).or(v)))
                        .collect();
                    println!("{}", cells.join("\t"));
                }
            } else {
                for (index, comment) in items.iter().enumerate() {
                    if index > 0 {
                        println!();
                    }
                    print_comment(comment);
                }
            }
        }
        Request::Issue(_) | Request::Comment(_) => {
            if !body.is_object() {
                return Err(Error::network("Backlog の応答が object の形ではありません"));
            }
            if cli.json {
                println!("{body}");
            } else if let Request::Issue(_) = request {
                print_issue(&body);
            } else {
                print_comment(&body);
            }
        }
    }
    Ok(())
}

fn connect(cli: &Cli) -> Result<Client, Error> {
    let profile = config::load_profile(&cli.profile)?;
    Ok(Client::new(
        format!("{}/api/v2", profile.space_url),
        profile.api_key,
        api::DEFAULT_TIMEOUT,
    ))
}

fn search_input(args: &SearchArgs, assignees: &[String], assignee_ids: &[u64]) -> SearchInput {
    SearchInput {
        project: args.project.clone(),
        keyword: args.keyword.clone(),
        statuses: args.status.clone(),
        status_ids: args.status_id.clone(),
        assignees: assignees.to_vec(),
        assignee_ids: assignee_ids.to_vec(),
        milestones: args.milestone.clone(),
        milestone_ids: args.milestone_id.clone(),
    }
}

/// 課題の検索。入力を確かめ、作業ディレクトリの既定値を補い、名前を ID に解決して、
/// 課題一覧と課題数を同じ条件で取得する。名前の解決に要る一覧だけを取得する。
fn run_search(cli: &Cli, mut input: SearchInput, args: &SearchArgs) -> Result<(), Error> {
    input.check()?;
    // 作業ディレクトリの既定値の状態。`all` も状態の名前として解決する（解除は --status all だけ）。
    let mut setting_statuses: Option<Vec<String>> = None;
    // 横断検索は -p all だけ。作業ディレクトリの設定の project の値は、all でもプロジェクトとして扱う。
    let all_projects = input.is_all_projects();
    if !all_projects && (input.project.is_none() || !input.has_status()) {
        let settings = config::load_workdir_settings()?;
        if input.project.is_none() {
            input.project = Some(default_project(settings.project)?);
        }
        if !input.has_status() {
            setting_statuses = Some(
                settings
                    .issue
                    .and_then(|i| i.list)
                    .and_then(|l| l.status)
                    .unwrap_or_default(),
            );
        }
    }

    let client = connect(cli)?;
    let mut query = IssueQuery {
        keyword: input.keyword.clone(),
        status_ids: input.status_ids.clone(),
        assignee_ids: input.assignee_ids.clone(),
        milestone_ids: input.milestone_ids.clone(),
        ..IssueQuery::default()
    };
    if let Some(project) = input.project.as_deref().filter(|_| !all_projects) {
        let segment = api::path_segment(project);
        query.project_id = Some(get_id(
            &client,
            &format!("/projects/{segment}"),
            "id",
            "プロジェクト",
        )?);
        let (names, status_source) = match &setting_statuses {
            Some(names) => (names.as_slice(), "issue.list.status"),
            None => (input.status_names(), "--status"),
        };
        if !names.is_empty() {
            let list = client.get(&format!("/projects/{segment}/statuses"))?;
            for name in names {
                query
                    .status_ids
                    .push(resolve_id(&list, name, status_source, "状態")?);
            }
        }
        let names = input.assignee_names();
        if !names.is_empty() {
            let list = client.get(&format!("/projects/{segment}/users"))?;
            for name in names {
                query
                    .assignee_ids
                    .push(resolve_id(&list, name, "--assignee", "担当者")?);
            }
        }
        if !input.milestones.is_empty() {
            let list = client.get(&format!("/projects/{segment}/versions"))?;
            for name in &input.milestones {
                query
                    .milestone_ids
                    .push(resolve_id(&list, name, "--milestone", "マイルストーン")?);
            }
        }
    }
    if input.has_self() {
        query
            .assignee_ids
            .push(get_id(&client, "/users/myself", "id", "認証ユーザー")?);
    }

    let mut items = client.get(&format!(
        "/issues?{}",
        query.list_query(args.limit, args.offset)
    ))?;
    narrow_users(&mut items);
    let Some(items) = items.as_array() else {
        return Err(Error::network("Backlog の応答が一覧の形ではありません"));
    };
    let total = client
        .get(&format!("/issues/count?{}", query.count_query()))?
        .get("count")
        .and_then(Value::as_u64)
        .ok_or_else(|| Error::network("Backlog の課題数の応答に count がありません"))?;
    if cli.json {
        println!(
            "{}",
            json!({ "items": items, "offset": args.offset, "limit": args.limit, "total": total })
        );
    } else {
        for issue in items {
            let name = |key: &str| cell(issue.get(key).and_then(|v| v.get("name")));
            println!(
                "{}\t{}\t{}\t{}\t{}",
                cell(issue.get("issueKey")),
                name("status"),
                name("assignee"),
                cell(issue.get("updated")),
                cell(issue.get("summary"))
            );
        }
    }
    Ok(())
}

/// 課題の作成。入力を確かめ、作業ディレクトリの既定値を補い、名前を ID に解決して `POST /issues` を1回送る。
fn run_create(cli: &Cli, args: &IssueCreateArgs) -> Result<(), Error> {
    let f = &args.fields;
    non_empty("--title", Some(&args.title))?;
    non_empty("--parent", args.parent.as_ref())?;
    check_fields(f)?;
    let file_names = check_attachments(&f.attach)?;
    let body = read_body(&f.body, ISSUE_BODY_EMPTY)?;
    let mut issue_type = f.issue_type.clone();
    let mut priority = f.priority.clone();
    let mut assignee = f.assignee.clone();
    // 名前の出どころ。設定の値の誤りは設定のキーで示す。
    let (mut type_source, mut priority_source, mut assignee_source) =
        ("--issue-type", "--priority", "--assignee");
    let has_type = issue_type.is_some() || f.issue_type_id.is_some();
    let has_priority = priority.is_some() || f.priority_id.is_some();
    let has_assignee = assignee.is_some() || f.assignee_id.is_some();
    non_empty("--project", args.project.as_ref())?;
    // 作業ディレクトリの設定は、補う項目があるときだけ読む。明示したフラグ（名前か ID）の項目には使わない。
    let settings = if args.project.is_none() || !has_type || !has_priority || !has_assignee {
        config::load_workdir_settings()?
    } else {
        config::WorkdirSettings::default()
    };
    if let Some(create) = settings.issue.and_then(|i| i.create) {
        if !has_type {
            issue_type = create.issue_type;
            type_source = "issue.create.issueType";
        }
        if !has_priority {
            priority = create.priority;
            priority_source = "issue.create.priority";
        }
        if !has_assignee {
            assignee = create.assignee;
            assignee_source = "issue.create.assignee";
        }
    }
    let project = match &args.project {
        Some(p) => p.clone(),
        None => default_project(settings.project)?,
    };
    if issue_type.is_none() && f.issue_type_id.is_none() {
        return Err(Error::input(
            "種別が指定されていません。--issue-type/--issue-type-id か .backlog/settings.json の issue.create.issueType で指定してください",
        ));
    }
    if priority.is_none() && f.priority_id.is_none() {
        return Err(Error::input(
            "優先度が指定されていません。--priority/--priority-id か .backlog/settings.json の issue.create.priority で指定してください",
        ));
    }

    let client = connect(cli)?;
    let segment = api::path_segment(&project);
    let project = client.get(&format!("/projects/{segment}"))?;
    let project_id = number(&project, "id", "プロジェクト")?;
    let attachments = Attachments {
        paths: &f.attach,
        names: attachment::send_names(&file_names, &[])?,
        markdown: is_markdown(&project),
    };
    let mut form = vec![
        ("projectId", project_id.to_string()),
        ("summary", args.title.clone()),
    ];
    if let Some(body) = attachments.add_references(body) {
        form.push(("description", body));
    }
    let names = Names {
        client: &client,
        project: Some(segment),
    };
    let type_id = match (&issue_type, f.issue_type_id) {
        (_, Some(id)) => id,
        (Some(name), None) => names.project_list("issueTypes", name, type_source, "種別")?,
        (None, None) => unreachable!("種別の有無は送信前に確かめた"),
    };
    form.push(("issueTypeId", type_id.to_string()));
    let priority_id = match (&priority, f.priority_id) {
        (_, Some(id)) => id,
        (Some(name), None) => {
            resolve_id(&client.get("/priorities")?, name, priority_source, "優先度")?
        }
        (None, None) => unreachable!("優先度の有無は送信前に確かめた"),
    };
    form.push(("priorityId", priority_id.to_string()));
    if let Some(id) =
        names.optional_assignee(assignee.as_deref(), f.assignee_id, assignee_source)?
    {
        form.push(("assigneeId", id.to_string()));
    }
    push_dates_and_milestones(&mut form, f, &names)?;
    if let Some(parent) = &args.parent {
        // 数字だけなら ID としてそのまま送る。それ以外はキーとして取得して ID を得る。取得できなければ作成しない。
        let parent_id = if parent.bytes().all(|b| b.is_ascii_digit()) {
            parent.clone()
        } else {
            get_id(
                &client,
                &format!("/issues/{}", api::path_segment(parent)),
                "id",
                "課題",
            )?
            .to_string()
        };
        form.push(("parentIssueId", parent_id));
    }
    attachments.upload(&client, &mut form)?;
    let mut issue = client.post_form("/issues", &form)?;
    print_written(cli, &mut issue, print_issue);
    Ok(())
}

/// 課題の部分更新。指定した項目だけを `PATCH /issues/:key` の1回で送る。現在の値は、`--attach` の画像の記述を今の本文に
/// 足すときのほかは取得しない。
fn run_update(cli: &Cli, args: &IssueUpdateArgs) -> Result<(), Error> {
    let f = &args.fields;
    let segment = issue_segment(&args.issue)?;
    non_empty("--title", args.title.as_ref())?;
    check_fields(f)?;
    check_status_resolution(&args.state)?;
    let clears = |c: Clear| args.clear.contains(&c);
    let conflicts = [
        (
            Clear::Assignee,
            "assignee",
            f.assignee.is_some() || f.assignee_id.is_some(),
        ),
        (Clear::Resolution, "resolution", args.state.has_resolution()),
        (Clear::StartDate, "start-date", f.start_date.is_some()),
        (Clear::DueDate, "due-date", f.due_date.is_some()),
        (
            Clear::Milestones,
            "milestones",
            !f.milestone.is_empty() || !f.milestone_id.is_empty(),
        ),
        (Clear::Body, "body", f.body.is_specified()),
    ];
    for (clear, name, specified) in conflicts {
        if clears(clear) && specified {
            return Err(Error::input(format!(
                "--clear {name} と同じ項目の値の指定は同時に使えません"
            )));
        }
    }
    let specified = args.title.is_some()
        || f.issue_type.is_some()
        || f.issue_type_id.is_some()
        || f.priority.is_some()
        || f.priority_id.is_some()
        || args.state.has_status()
        || !args.clear.is_empty()
        || !f.attach.is_empty()
        || conflicts.iter().any(|(_, _, specified)| *specified);
    if !specified {
        return Err(Error::input(
            "更新する項目が指定されていません。変更する項目のフラグか --clear か --attach を指定してください",
        ));
    }
    let file_names = check_attachments(&f.attach)?;
    let body = if clears(Clear::Body) {
        Some(String::new())
    } else {
        read_body(&f.body, ISSUE_BODY_EMPTY)?
    };

    let client = connect(cli)?;
    let needs_project = f.issue_type.is_some()
        || args.state.status.is_some()
        || f.assignee.as_deref().is_some_and(|a| a != SELF_ASSIGNEE)
        || !f.milestone.is_empty();
    let path = format!("/issues/{segment}");
    let issue = get_if(&client, &path, needs_project || !f.attach.is_empty())?;
    let names = Names::for_issue(&client, issue.as_ref())?;
    let mut form = Vec::new();
    if let Some(title) = &args.title {
        form.push(("summary", title.clone()));
    }
    if let Some(id) = match (&f.issue_type, f.issue_type_id) {
        (Some(name), _) => Some(names.project_list("issueTypes", name, "--issue-type", "種別")?),
        (None, id) => id,
    } {
        form.push(("issueTypeId", id.to_string()));
    }
    if let Some(id) = match (&f.priority, f.priority_id) {
        (Some(name), _) => Some(resolve_id(
            &client.get("/priorities")?,
            name,
            "--priority",
            "優先度",
        )?),
        (None, id) => id,
    } {
        form.push(("priorityId", id.to_string()));
    }
    push_status_resolution(&mut form, &args.state, &names)?;
    if let Some(id) = names.optional_assignee(f.assignee.as_deref(), f.assignee_id, "--assignee")? {
        form.push(("assigneeId", id.to_string()));
    }
    push_dates_and_milestones(&mut form, f, &names)?;
    // 解除は空文字の値で送る。マイルストーンは空の値1つで全解除になる。
    for (clear, key) in [
        (Clear::Assignee, "assigneeId"),
        (Clear::Resolution, "resolutionId"),
        (Clear::StartDate, "startDate"),
        (Clear::DueDate, "dueDate"),
        (Clear::Milestones, "milestoneId[]"),
    ] {
        if clears(clear) {
            form.push((key, String::new()));
        }
    }
    let attachments = Attachments::for_issue(&names, &f.attach, &file_names, issue.as_ref())?;
    attachments.upload(&client, &mut form)?;
    if body.is_some() {
        if let Some(body) = attachments.add_references(body) {
            form.push(("description", body));
        }
    } else if attachments.has_references() {
        // 他の人の変更を消す隙間を短くするため、今の本文はファイルの送信の後に取得する。
        let current = match client.get(&path)?.get("description") {
            Some(Value::String(body)) => body.clone(),
            Some(Value::Null) => String::new(),
            _ => {
                return Err(Error::network(
                    "Backlog の課題の応答に description がありません",
                ));
            }
        };
        let body = attachment::with_image_references(&current, &attachments.names);
        if body != current {
            form.push(("description", body));
        }
    }
    let mut issue = client.patch_form(&path, &form)?;
    print_written(cli, &mut issue, print_issue);
    Ok(())
}

/// コメントの追加。本文だけなら `POST /issues/:key/comments`、状態・担当者・完了理由の変更（解除を含む）が
/// あれば、本文と変更を `PATCH /issues/:key` の1回で送る（2回の書込みに分けない）。本文も画像の記述もない添付だけの
/// ときも、コメントの追加の API は本文が必須なので `PATCH` で送る。項目の現在の値は取得しない。
fn run_comment_add(cli: &Cli, args: &CommentAddArgs) -> Result<(), Error> {
    let segment = issue_segment(&args.issue)?;
    args.body.check()?;
    check_status_resolution(&args.state)?;
    non_empty("--assignee", args.assignee.as_ref())?;
    one_of("--assignee", &args.assignee, args.assignee_id)?;
    let clears = |c: CommentClear| args.clear.contains(&c);
    let has_assignee = args.assignee.is_some() || args.assignee_id.is_some();
    for (clear, name, specified) in [
        (CommentClear::Assignee, "assignee", has_assignee),
        (
            CommentClear::Resolution,
            "resolution",
            args.state.has_resolution(),
        ),
    ] {
        if clears(clear) && specified {
            return Err(Error::input(format!(
                "--clear {name} と同じ項目の値の指定は同時に使えません"
            )));
        }
    }
    let has_change = args.state.has_status()
        || args.state.has_resolution()
        || has_assignee
        || !args.clear.is_empty();
    if !args.body.is_specified() && !has_change && args.attach.is_empty() {
        return Err(Error::input(
            "本文も変更も添付も指定されていません。--body/--body-file か、状態・担当者・完了理由のフラグか --clear か --attach を指定してください",
        ));
    }
    let file_names = check_attachments(&args.attach)?;
    let body = read_body(&args.body, COMMENT_BODY_EMPTY)?;

    let client = connect(cli)?;
    let needs_project =
        args.state.status.is_some() || args.assignee.as_deref().is_some_and(|a| a != SELF_ASSIGNEE);
    let path = format!("/issues/{segment}");
    let issue = get_if(&client, &path, needs_project || !args.attach.is_empty())?;
    let names = Names::for_issue(&client, issue.as_ref())?;
    let mut form = Vec::new();
    push_status_resolution(&mut form, &args.state, &names)?;
    if let Some(id) =
        names.optional_assignee(args.assignee.as_deref(), args.assignee_id, "--assignee")?
    {
        form.push(("assigneeId", id.to_string()));
    }
    // 解除は空文字の値で送る。
    for (clear, key) in [
        (CommentClear::Assignee, "assigneeId"),
        (CommentClear::Resolution, "resolutionId"),
    ] {
        if clears(clear) {
            form.push((key, String::new()));
        }
    }
    let attachments = Attachments::for_issue(&names, &args.attach, &file_names, issue.as_ref())?;
    let body = attachments.add_references(body);
    attachments.upload(&client, &mut form)?;
    if let Some(body) = body {
        if !has_change {
            form.push(("content", body));
            let mut comment = client.post_form(&format!("{path}/comments"), &form)?;
            print_written(cli, &mut comment, print_comment);
            return Ok(());
        }
        form.push(("comment", body));
    }
    let mut issue = client.patch_form(&path, &form)?;
    print_written(cli, &mut issue, print_issue);
    Ok(())
}

/// 自分のコメントの本文の更新。`PATCH /issues/:key/comments/:id` を1回送る。
fn run_comment_update(cli: &Cli, args: &CommentUpdateArgs) -> Result<(), Error> {
    let segment = issue_segment(&args.issue)?;
    args.body.check()?;
    let Some(body) = read_body(&args.body, COMMENT_BODY_EMPTY)? else {
        return Err(Error::input(
            "本文が指定されていません。--body か --body-file で新しい本文を指定してください",
        ));
    };
    let client = connect(cli)?;
    let mut comment = client.patch_form(
        &format!("/issues/{segment}/comments/{}", args.comment_id),
        &[("content", body)],
    )?;
    print_written(cli, &mut comment, print_comment);
    Ok(())
}

/// 添付の保存。名前は課題の添付の一覧から得る。一覧に ID がなければ何も書かずに失敗する。
fn run_attachment_download(cli: &Cli, args: &AttachmentDownloadArgs) -> Result<(), Error> {
    let path = format!("/issues/{}/attachments", issue_segment(&args.issue)?);
    non_empty("--dir", Some(&args.dir))?;
    let id = args.attachment_id;
    let client = connect(cli)?;
    let list = client.get(&path)?;
    let name = list
        .as_array()
        .ok_or_else(|| Error::network("Backlog の応答が一覧の形ではありません"))?
        .iter()
        .find(|a| a.get("id").and_then(Value::as_u64) == Some(id))
        .ok_or_else(|| Error::input(format!("課題に ID が {id} の添付がありません")))?
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::network("Backlog の添付の一覧の応答に name がありません"))?;
    let saved = attachment::save_new_file(Path::new(&args.dir), name, |file| {
        client.download(&format!("{path}/{id}"), file)
    })?;
    let saved = saved.display().to_string();
    if cli.json {
        println!("{}", json!({ "path": saved }));
    } else {
        println!("{}", sanitize(&saved));
    }
    Ok(())
}

/// `path` の応答の数値 `key`。なければ、`what` の応答の形の誤りとして network エラー。
fn get_id(client: &Client, path: &str, key: &str, what: &str) -> Result<u64, Error> {
    number(&client.get(path)?, key, what)
}

/// `response` の数値 `key`。なければ、`what` の応答の形の誤りとして network エラー。
fn number(response: &Value, key: &str, what: &str) -> Result<u64, Error> {
    response
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| Error::network(format!("Backlog の{what}の応答に {key} がありません")))
}

/// `needed` のときだけ `path` を取得する。
fn get_if(client: &Client, path: &str, needed: bool) -> Result<Option<Value>, Error> {
    needed.then(|| client.get(path)).transpose()
}

/// `GET /projects/:p` の応答の文字の書式が Markdown か。
fn is_markdown(project: &Value) -> bool {
    project.get("textFormattingRule").and_then(Value::as_str) == Some("markdown")
}

/// `--attach` のファイルを送信の前に確かめ、ファイル名を返す。
fn check_attachments(paths: &[String]) -> Result<Vec<String>, Error> {
    let names = paths
        .iter()
        .map(|path| {
            non_empty("--attach", Some(path))?;
            attachment::check_file(Path::new(path))
        })
        .collect::<Result<Vec<_>, _>>()?;
    // 同じ送信の中の画像の重複は、課題の添付を取得する前に分かる。
    attachment::send_names(&names, &[])?;
    Ok(names)
}

/// `--attach` のファイル。
struct Attachments<'a> {
    paths: &'a [String],
    /// 送る名前（`paths` と同じ順）。
    names: Vec<String>,
    /// 本文に画像の記述を足す書式か。
    markdown: bool,
}

impl<'a> Attachments<'a> {
    /// 課題に付けるとき。`issue` は取得した課題（添付の名前と重ならない名前にする）。書式は画像があるときだけ取得する。
    fn for_issue(
        names: &Names,
        paths: &'a [String],
        file_names: &[String],
        issue: Option<&Value>,
    ) -> Result<Self, Error> {
        let existing: Vec<String> = issue
            .and_then(|i| i.get("attachments"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|a| Some(a.get("name")?.as_str()?.to_string()))
            .collect();
        let send_names = attachment::send_names(file_names, &existing)?;
        let markdown = send_names.iter().any(|name| attachment::is_image(name))
            && is_markdown(
                &names
                    .client
                    .get(&format!("/projects/{}", names.project()))?,
            );
        Ok(Attachments {
            paths,
            names: send_names,
            markdown,
        })
    }

    /// 本文が参照していなければ記述を足す画像があるか。
    fn has_references(&self) -> bool {
        self.markdown && self.names.iter().any(|name| attachment::is_image(name))
    }

    /// 送る本文に画像の記述を足す。本文がなければ記述だけの本文にする。
    fn add_references(&self, body: Option<String>) -> Option<String> {
        if !self.has_references() {
            return body;
        }
        Some(attachment::with_image_references(
            &body.unwrap_or_default(),
            &self.names,
        ))
    }

    /// ファイルを順に送り、ID を form に足す。1 つでも失敗したら残りを送らない。
    fn upload(&self, client: &Client, form: &mut Vec<(&'static str, String)>) -> Result<(), Error> {
        for (path, name) in self.paths.iter().zip(&self.names) {
            let id = client.upload_attachment(Path::new(path), name)?;
            form.push(("attachmentId[]", id.to_string()));
        }
        Ok(())
    }
}

/// 名前の解決。必要な一覧だけを、そのときに取得する。`project` はプロジェクトの一覧のパスの区間。
struct Names<'a> {
    client: &'a Client,
    project: Option<String>,
}

impl<'a> Names<'a> {
    /// 課題を指定する操作の名前の解決。プロジェクトは、取得した課題 `issue`（要るときだけ取得する）から得る。
    fn for_issue(client: &'a Client, issue: Option<&Value>) -> Result<Self, Error> {
        let project = issue
            .map(|issue| number(issue, "projectId", "課題"))
            .transpose()?
            .map(|id| id.to_string());
        Ok(Names { client, project })
    }

    fn project(&self) -> &str {
        self.project
            .as_deref()
            .expect("プロジェクトが要るときは、課題を取得してプロジェクトを得てある")
    }

    fn project_list(&self, list: &str, name: &str, source: &str, item: &str) -> Result<u64, Error> {
        let project = self.project();
        resolve_id(
            &self.client.get(&format!("/projects/{project}/{list}"))?,
            name,
            source,
            item,
        )
    }

    /// 担当者の名前か `self`、または ID。どちらもなければ `None`。
    fn optional_assignee(
        &self,
        name: Option<&str>,
        id: Option<u64>,
        source: &str,
    ) -> Result<Option<u64>, Error> {
        match name {
            Some(SELF_ASSIGNEE) => {
                get_id(self.client, "/users/myself", "id", "認証ユーザー").map(Some)
            }
            Some(name) => self.project_list("users", name, source, "担当者").map(Some),
            None => Ok(id),
        }
    }
}

/// 開始日、期限日、マイルストーン（`milestoneId[]` の反復）を form に足す。
fn push_dates_and_milestones(
    form: &mut Vec<(&'static str, String)>,
    f: &IssueFieldArgs,
    names: &Names,
) -> Result<(), Error> {
    if let Some(date) = &f.start_date {
        form.push(("startDate", date.clone()));
    }
    if let Some(date) = &f.due_date {
        form.push(("dueDate", date.clone()));
    }
    for name in &f.milestone {
        let id = names.project_list("versions", name, "--milestone", "マイルストーン")?;
        form.push(("milestoneId[]", id.to_string()));
    }
    for id in &f.milestone_id {
        form.push(("milestoneId[]", id.to_string()));
    }
    Ok(())
}

/// 作成と更新に共通の項目の、送信前の確かめ: 空文字の値と、名前と ID の併用、本文の2つの指定。
fn check_fields(f: &IssueFieldArgs) -> Result<(), Error> {
    f.body.check()?;
    for (flag, value) in [
        ("--issue-type", &f.issue_type),
        ("--priority", &f.priority),
        ("--assignee", &f.assignee),
        ("--start-date", &f.start_date),
        ("--due-date", &f.due_date),
    ] {
        non_empty(flag, value.as_ref())?;
    }
    for name in &f.milestone {
        non_empty("--milestone", Some(name))?;
    }
    one_of("--issue-type", &f.issue_type, f.issue_type_id)?;
    one_of("--priority", &f.priority, f.priority_id)?;
    one_of("--assignee", &f.assignee, f.assignee_id)?;
    if !f.milestone.is_empty() && !f.milestone_id.is_empty() {
        return Err(Error::input(
            "--milestone と --milestone-id は同時に指定できません",
        ));
    }
    Ok(())
}

fn non_empty(flag: &str, value: Option<&String>) -> Result<(), Error> {
    if value.is_some_and(|v| v.is_empty()) {
        return Err(Error::input(format!("{flag} の値が空です")));
    }
    Ok(())
}

/// 書込みでは、同じ項目に名前と ID の両方は指定できない。
fn one_of(flag: &str, name: &Option<String>, id: Option<u64>) -> Result<(), Error> {
    if name.is_some() && id.is_some() {
        return Err(Error::input(format!(
            "{flag} と {flag}-id は同時に指定できません"
        )));
    }
    Ok(())
}

impl BodyArgs {
    fn is_specified(&self) -> bool {
        self.body.is_some() || self.body_file.is_some()
    }

    /// 送信前の確かめ: `--body-file` の空文字と、2つの指定の併用。空の本文は `read_body` が確かめる。
    fn check(&self) -> Result<(), Error> {
        non_empty("--body-file", self.body_file.as_ref())?;
        if self.body.is_some() && self.body_file.is_some() {
            return Err(Error::input("--body と --body-file は同時に指定できません"));
        }
        Ok(())
    }
}

impl StatusResolutionArgs {
    fn has_status(&self) -> bool {
        self.status.is_some() || self.status_id.is_some()
    }

    fn has_resolution(&self) -> bool {
        self.resolution.is_some() || self.resolution_id.is_some()
    }
}

/// 状態と完了理由の、送信前の確かめ: 空文字の値と、名前と ID の併用。
fn check_status_resolution(s: &StatusResolutionArgs) -> Result<(), Error> {
    non_empty("--status", s.status.as_ref())?;
    non_empty("--resolution", s.resolution.as_ref())?;
    one_of("--status", &s.status, s.status_id)?;
    one_of("--resolution", &s.resolution, s.resolution_id)
}

/// 状態（`statusId`）と完了理由（`resolutionId`）を form に足す。完了理由の ID 0 も値として送る。
fn push_status_resolution(
    form: &mut Vec<(&'static str, String)>,
    s: &StatusResolutionArgs,
    names: &Names,
) -> Result<(), Error> {
    if let Some(id) = match (&s.status, s.status_id) {
        (Some(name), _) => Some(names.project_list("statuses", name, "--status", "状態")?),
        (None, id) => id,
    } {
        form.push(("statusId", id.to_string()));
    }
    if let Some(id) = match (&s.resolution, s.resolution_id) {
        (Some(name), _) => Some(resolve_id(
            &names.client.get("/resolutions")?,
            name,
            "--resolution",
            "完了理由",
        )?),
        (None, id) => id,
    } {
        form.push(("resolutionId", id.to_string()));
    }
    Ok(())
}

const ISSUE_BODY_EMPTY: &str = "本文が空です。本文を消すときは --clear body を使ってください";
const COMMENT_BODY_EMPTY: &str = "本文が空です";

/// `--body` か `--body-file` の本文。前後の空白と改行は削らない。空なら `empty_message` の入力エラー。
fn read_body(b: &BodyArgs, empty_message: &str) -> Result<Option<String>, Error> {
    let body = match (&b.body, b.body_file.as_deref()) {
        (Some(body), _) => body.clone(),
        (None, Some("-")) => {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|e| Error::input(format!("標準入力から本文を読めません: {e}")))?;
            text
        }
        (None, Some(path)) => std::fs::read_to_string(path)
            .map_err(|e| Error::input(format!("本文のファイル {path} を読めません: {e}")))?,
        (None, None) => return Ok(None),
    };
    if body.is_empty() {
        return Err(Error::input(empty_message));
    }
    Ok(Some(body))
}

/// 書込みの応答の object（課題かコメント）を出す。固定表示は `print_text` の形。
fn print_written(cli: &Cli, written: &mut Value, print_text: fn(&Value)) {
    narrow_users(written);
    if cli.json {
        println!("{written}");
    } else {
        print_text(written);
    }
}

/// 課題の固定表示: 見出し行、空行、本文（原文）。
fn print_issue(issue: &Value) {
    let name = |key: &str| cell(issue.get(key).and_then(|v| v.get("name")));
    let milestones = issue
        .get("milestone")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|m| cell(m.get("name")))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let lines = [
        ("キー", cell(issue.get("issueKey"))),
        ("件名", cell(issue.get("summary"))),
        ("種別", name("issueType")),
        ("状態", name("status")),
        ("優先度", name("priority")),
        ("完了理由", name("resolution")),
        ("担当者", name("assignee")),
        ("マイルストーン", milestones),
        ("開始日", cell(issue.get("startDate"))),
        ("期限日", cell(issue.get("dueDate"))),
        ("作成者", name("createdUser")),
        ("作成日時", cell(issue.get("created"))),
        ("更新者", name("updatedUser")),
        ("更新日時", cell(issue.get("updated"))),
    ];
    for (label, value) in lines {
        println!("{label}: {value}");
    }
    println!();
    print_body(issue.get("description"));
}

/// コメントの固定表示: 見出し行、変更履歴の行、本文（原文）。
fn print_comment(comment: &Value) {
    println!(
        "--- コメント {} / {} / {}",
        cell(comment.get("id")),
        cell(comment.get("createdUser").and_then(|u| u.get("name"))),
        cell(comment.get("created"))
    );
    if let Some(changes) = comment.get("changeLog").and_then(Value::as_array) {
        for change in changes {
            println!(
                "{}: {} -> {}",
                cell(change.get("field")),
                cell(change.get("originalValue")),
                cell(change.get("newValue"))
            );
        }
    }
    print_body(comment.get("content"));
}

/// 本文を整形せず、制御文字だけ無害化して出す。末尾に改行がなければ1つ足す。null や空なら何も出さない。
fn print_body(body: Option<&Value>) {
    let text = cell(body);
    print!("{text}");
    if !text.is_empty() && !text.ends_with('\n') {
        println!();
    }
}

/// 課題のキーか ID を、パスの区間にして返す。
fn issue_segment(issue: &str) -> Result<String, Error> {
    if issue.is_empty() {
        return Err(Error::input("課題の値が空です"));
    }
    Ok(api::path_segment(issue))
}

/// `-p` の値、なければ作業ディレクトリの設定の project を、パスの区間にして返す。
fn project_segment(args: &ProjectArgs) -> Result<String, Error> {
    let project = match &args.project {
        Some(p) if p.is_empty() => return Err(Error::input("--project の値が空です")),
        Some(p) => p.clone(),
        None => default_project(config::load_workdir_settings()?.project)?,
    };
    Ok(api::path_segment(&project))
}

/// 作業ディレクトリの設定の project。なければ入力エラー。
fn default_project(project: Option<String>) -> Result<String, Error> {
    match project {
        Some(p) if !p.is_empty() => Ok(p),
        _ => Err(Error::input(
            "プロジェクトが指定されていません。-p/--project か .backlog/settings.json の project で指定してください",
        )),
    }
}

fn cell(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => sanitize(s),
        Some(Value::Null) | None => String::new(),
        Some(v) => sanitize(&v.to_string()),
    }
}

fn report(err: &Error, as_json: bool) {
    if as_json {
        let mut body = json!({ "kind": err.kind.as_str(), "message": err.message });
        if let Some(status) = err.status {
            body["status"] = json!(status);
        }
        if let Some(errors) = &err.errors {
            body["errors"] = errors.clone();
        }
        if let Some(write) = err.write {
            body["write"] = json!(write.as_str());
        }
        eprintln!("{}", json!({ "error": body }));
    } else {
        let label = match err.kind {
            ErrorKind::Input => "入力エラー",
            ErrorKind::Config => "設定エラー",
            ErrorKind::Api => "API エラー",
            ErrorKind::Network => "通信エラー",
        };
        let write = err.write.map(Write::sentence).unwrap_or_default();
        eprintln!("{label}: {}{write}", sanitize(&err.message));
    }
}
