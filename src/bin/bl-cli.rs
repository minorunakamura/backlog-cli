use std::process::ExitCode;

use backlog_cli::api::{self, Client};
use backlog_cli::config;
use backlog_cli::sanitize::sanitize;
use backlog_cli::{Error, ErrorKind};
use clap::{Args, Parser, Subcommand};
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
    /// プロジェクトのマイルストーン
    #[command(subcommand)]
    Milestone(ProjectList),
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
    let (path, fields): (String, &[&str]) = match &cli.command {
        Command::Project(SpaceList::List) => ("/projects".into(), &["id", "projectKey", "name"]),
        Command::Priority(SpaceList::List) => ("/priorities".into(), &["id", "name"]),
        Command::Resolution(SpaceList::List) => ("/resolutions".into(), &["id", "name"]),
        Command::IssueType(ProjectList::List(args)) => (
            format!("/projects/{}/issueTypes", project_segment(args)?),
            &["id", "name"],
        ),
        Command::Status(ProjectList::List(args)) => (
            format!("/projects/{}/statuses", project_segment(args)?),
            &["id", "name"],
        ),
        Command::Milestone(ProjectList::List(args)) => (
            format!("/projects/{}/versions", project_segment(args)?),
            &["id", "name"],
        ),
    };
    let profile = config::load_profile(&cli.profile)?;
    let client = Client::new(
        format!("{}/api/v2", profile.space_url),
        profile.api_key,
        api::DEFAULT_TIMEOUT,
    );
    let items = client.get(&path)?;
    let Some(list) = items.as_array() else {
        return Err(Error::network("Backlog の応答が一覧の形ではありません"));
    };
    if cli.json {
        println!("{}", json!({ "items": items }));
    } else {
        for item in list {
            let cells: Vec<String> = fields.iter().map(|f| cell(item.get(*f))).collect();
            println!("{}", cells.join("\t"));
        }
    }
    Ok(())
}

/// `-p` の値、なければ作業ディレクトリの設定の project を、パスの区間にして返す。
fn project_segment(args: &ProjectArgs) -> Result<String, Error> {
    let project = match &args.project {
        Some(p) if p.is_empty() => return Err(Error::input("--project の値が空です")),
        Some(p) => p.clone(),
        None => match config::load_workdir_settings()?.project {
            Some(p) if !p.is_empty() => p,
            _ => {
                return Err(Error::input(
                    "プロジェクトが指定されていません。-p/--project か .backlog/settings.json の project で指定してください",
                ));
            }
        },
    };
    Ok(api::path_segment(&project))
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
