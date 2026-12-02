use std::process::ExitCode;

use backlog_cli::api::{self, Client};
use backlog_cli::config;
use backlog_cli::resolve::resolve_id;
use backlog_cli::sanitize::{narrow_users, sanitize};
use backlog_cli::search::{IssueQuery, SELF_ASSIGNEE, SearchInput};
use backlog_cli::{Error, ErrorKind};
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
    /// コメント
    #[command(subcommand)]
    Comment(CommentCommand),
}

#[derive(Subcommand)]
enum CommentCommand {
    /// コメントの一覧（変更履歴を含む）
    List(CommentListArgs),
    /// コメントの詳細
    View(CommentViewArgs),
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
    /// 一覧。固定表示は1件1行で、`fields` をタブ区切りで出す。
    List(String, &'static [&'static str]),
    Issue(String),
    Comments(String),
    Comment(String),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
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
                    let cells: Vec<String> = fields.iter().map(|f| cell(item.get(*f))).collect();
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
        query.project_id = Some(
            client
                .get(&format!("/projects/{segment}"))?
                .get("id")
                .and_then(Value::as_u64)
                .ok_or_else(|| Error::network("Backlog のプロジェクトの応答に id がありません"))?,
        );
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
        let myself = client
            .get("/users/myself")?
            .get("id")
            .and_then(Value::as_u64)
            .ok_or_else(|| Error::network("Backlog の認証ユーザーの応答に id がありません"))?;
        query.assignee_ids.push(myself);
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
        eprintln!("{}", json!({ "error": body }));
    } else {
        let label = match err.kind {
            ErrorKind::Input => "入力エラー",
            ErrorKind::Config => "設定エラー",
            ErrorKind::Api => "API エラー",
            ErrorKind::Network => "通信エラー",
        };
        eprintln!("{label}: {}", sanitize(&err.message));
    }
}
