#!/bin/sh
# TUI のコメントの本文の差分の速さを測る（Work Item #8 の節）。repository に測定用のコードを足さないため、
# 一時ディレクトリに Cargo package を作り、backlog-cli を path で依存させて、bl と同じ library の関数を呼ぶ。
# 測るもの: parse_comments（本文の変更の差分の計算を含む。取得時に一度だけ行う）と、view::draw（TestBackend 120x40、
# PageDown でスクロールしながら20回）の時間。入力は、実 Backlog のコメント一覧の応答のうち description の変更履歴を持つ1件と、
# 長い本文の版1と版2の全文を変更前後にしたもの（実 Backlog の変更履歴より長い場合の最悪値）。debug と release の両方で測る。
# 通信はしない。
# 使い方: measure-diff.sh <repository の root> <作業ディレクトリ> <comment list --json の出力> <版1> <版2>
set -eu
repo=$1 work=$2 comments=$3 v1=$4 v2=$5
mkdir -p "$work/src"
cat > "$work/Cargo.toml" <<TOML
[package]
name = "measure-diff"
version = "0.0.0"
edition = "2024"
publish = false
[dependencies]
backlog-cli = { path = "$repo" }
ratatui = "=0.30.2"
crossterm = "0.29.0"
serde_json = "1"
[workspace]
TOML
cat > "$work/src/main.rs" <<'RUST'
use std::time::Instant;
use backlog_cli::tui::state::*;
use backlog_cli::tui::view;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use serde_json::{Value, json};

fn key(c: KeyCode) -> Msg { Msg::Key(KeyEvent::new(c, KeyModifiers::NONE)) }

fn state_with(comments: Vec<Comment>) -> State {
    let (mut s, e) = State::new(None, Vec::new());
    let Effect::FetchProjects { generation } = e[0] else { panic!() };
    let p = Project { id: 1, key: "AAA".into(), name: "n".into() };
    s.update(Msg::ProjectsLoaded { generation, result: Ok(("s".into(), vec![p.clone()])) });
    let e = s.update(key(KeyCode::Enter));
    let Effect::ResolveProject { generation, .. } = e[0] else { panic!() };
    let e = s.update(Msg::ProjectResolved { generation, result: Ok(Resolved { project: p, status_ids: vec![], markdown: true }) });
    let Effect::FetchIssues { target, .. } = e[0].clone() else { panic!() };
    s.update(Msg::IssuesLoaded { target, result: Ok(IssuePage { issues: vec![IssueRow { key: "AAA-1".into(), status: "".into(), assignee: "".into(), updated: "".into(), summary: "".into() }], total: Some(1) }) });
    let target = s.comments.pending.clone().unwrap().target;
    s.update(Msg::CommentsLoaded { target, result: Ok(comments) });
    s.update(key(KeyCode::Tab)); s.update(key(KeyCode::Tab));
    s
}

fn measure(label: &str, item: &Value) {
    let arr = Value::Array(vec![item.clone()]);
    let t = Instant::now();
    let comments = parse_comments(&arr).unwrap();
    let parse_ms = t.elapsed().as_secs_f64() * 1e3;
    let diff_lines = match &comments[0].changes[0] { CommentChange::Description(d) => d.len(), _ => 0 };
    let mut s = state_with(comments);
    let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
    let mut first = 0.0; let mut total = 0.0; let n = 20;
    for i in 0..n {
        let t = Instant::now();
        let mut limits = view::ScrollLimits::default();
        term.draw(|f| limits = view::draw(f, &s, true)).unwrap();
        s.update(Msg::CommentsScrollLimit { max: limits.comments });
        let ms = t.elapsed().as_secs_f64() * 1e3;
        if i == 0 { first = ms } total += ms;
        s.update(key(KeyCode::PageDown));
    }
    println!("{label}: parse+diff_ms={parse_ms:.2} diff_lines={diff_lines} draw_first_ms={first:.2} draw_avg_ms={:.2} (120x40, {n} frames with PageDown)", total / n as f64);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let all: Value = serde_json::from_str(&std::fs::read_to_string(&args[1]).unwrap()).unwrap();
    let real = all["items"].as_array().unwrap().iter().find(|c| c["changeLog"].as_array().unwrap().iter().any(|x| x["field"] == "description")).unwrap().clone();
    let cl = &real["changeLog"][0];
    println!("real changeLog: original_chars={} new_chars={}", cl["originalValue"].as_str().unwrap().chars().count(), cl["newValue"].as_str().unwrap().chars().count());
    measure("real (Backlog changeLog)", &real);
    let v1 = std::fs::read_to_string(&args[2]).unwrap();
    let v2 = std::fs::read_to_string(&args[3]).unwrap();
    println!("full body: v1 lines={} bytes={} / v2 lines={} bytes={}", v1.lines().count(), v1.len(), v2.lines().count(), v2.len());
    let full = json!({"id": 1, "content": null, "created": "2026-12-02T00:00:00Z", "createdUser": {"name": "x"}, "changeLog": [{"field": "description", "originalValue": v1, "newValue": v2}]});
    measure("full (whole long body, worst case)", &full);
}
RUST
for profile in debug release; do
  flag=; [ "$profile" = release ] && flag=--release
  echo "# $profile"
  (cd "$work" && CARGO_TARGET_DIR="$work/target" cargo run --offline -q $flag -- "$comments" "$v1" "$v2")
done
