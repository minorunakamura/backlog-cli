//! TUI の状態と、状態を更新する関数 `State::update`。
//! `update` は端末と通信に触れない。キー入力か通信の結果を受け取り、状態を変えて、実行する操作（`Effect`）を返す。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use serde_json::Value;
pub use similar::ChangeTag;
use tui_input::backend::crossterm::EventHandler;
use tui_input::{Input, InputRequest};

use ratatui::layout::Size;
use ratatui_image::sliced::SlicedProtocol;

use super::markdown::{body_links, body_tasks, inline_image_places, toggled_body};
use crate::attachment::{LocalFile, image_reference, is_image, send_names, with_image_references};
use crate::config::IssueCreateSettings;
use crate::resolve::{DEFAULT_PRIORITY_ID, resolve_id};
use crate::sanitize::sanitize;
use crate::search::{IssueQuery, SELF_ASSIGNEE};
use crate::{Error, ErrorKind, Write};

/// 課題一覧の1ページの件数（`GET /issues` の上限）。
pub const PAGE_SIZE: u32 = 100;

/// 詳細とコメントのパネルで PageUp、PageDown が動かす行数。
const DETAIL_PAGE_LINES: isize = 10;

/// コメントの1回の取得件数（`bl-cli issue comment list` の既定と同じ）。
pub const COMMENTS_PAGE_SIZE: u32 = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: u64,
    pub key: String,
    pub name: String,
    /// `textFormattingRule` が `markdown` か。偽なら本文を原文のまま出す。
    pub markdown: bool,
    /// 親子課題が有効か（`subtaskingEnabled`）。
    pub subtasking_enabled: bool,
    /// 3 階層目（孫課題）が有効か（`grandchildIssueEnabled`）。
    pub grandchild_issue_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueRow {
    /// 課題の ID。
    pub id: u64,
    pub key: String,
    /// 課題のプロジェクトの ID。全プロジェクトの検索では課題ごとに違いうる。
    pub project_id: u64,
    pub issue_type: String,
    /// Backlog の色（`#rrggbb`）。ないときは空文字。
    pub issue_type_color: String,
    pub status: String,
    pub status_color: String,
    pub priority: String,
    /// 優先度の ID。矢印はこれで決める（名前は言語で変わる）。
    pub priority_id: Option<u64>,
    pub assignee: String,
    /// API の値のまま。
    pub updated: String,
    pub summary: String,
    /// カテゴリーの名前（応答の順）。
    pub categories: Vec<String>,
    /// マイルストーンの名前（応答の順）。
    pub milestones: Vec<String>,
    /// 開始日。API の値のまま、ないときは空文字。
    pub start_date: String,
    /// 期限日。API の値のまま、ないときは空文字。
    pub due_date: String,
    /// 登録者の名前。
    pub created_user: String,
    /// 登録日時。API の値のまま。
    pub created: String,
    /// 親課題の ID（`parentIssueId`）。親がなければ `None`。
    pub parent_issue_id: Option<u64>,
    /// 状態の ID。完了（`DONE_STATUS_ID`）の判定に使う。
    pub status_id: Option<u64>,
    /// 直下の子の完了数と総数（`expand[]=childIssueSummary` を付けた検索の応答だけにある）。
    pub child_issue_summary: Option<ChildIssueSummary>,
}

/// 標準の状態「完了」の ID。削除できず、状態を追加しても変わらない固定値。
pub const DONE_STATUS_ID: u64 = 4;

/// 課題の直下の子の完了数と総数（`childIssueSummary`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChildIssueSummary {
    pub closed: u64,
    pub total: u64,
}

/// 属性の表の子課題の `完了数/総数`。`children` は開いている課題の直下の子（`expand[]=childIssueSummary` 付き）。
pub fn child_issue_progress(children: &[IssueRow]) -> (u64, u64) {
    children.iter().fold((0, 0), |(closed, total), child| {
        let done = u64::from(child.status_id == Some(DONE_STATUS_ID));
        let grandchildren = child.child_issue_summary.unwrap_or(ChildIssueSummary {
            closed: 0,
            total: 0,
        });
        (
            closed + done + grandchildren.closed,
            total + 1 + grandchildren.total,
        )
    })
}

/// 親子のタブの家系の全体。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Family {
    /// 最上位、各子、その下に孫（各階層で期限日の昇順、同じ期限日は課題の番号の昇順、期限日なしは末尾）。
    pub rows: Vec<RelationRow>,
    /// 最上位を除く子と孫のうち完了（`DONE_STATUS_ID`）の数。
    pub closed: usize,
    /// 最上位を除く子と孫の数。
    pub total: usize,
}

/// 家系を組み立てる。`top` は最上位の行、`children` は最上位の子、`grandchildren` は子の子（親の違う孫を
/// まとめたもの。`parentIssueId` で親ごとに分ける）。どれも API の順のままでよい。`opened` は開いている課題のキー。
pub fn family_tree(
    top: &RelationRow,
    children: &[IssueRow],
    grandchildren: &[IssueRow],
    opened: &str,
) -> Family {
    let mut rows = vec![RelationRow {
        depth: 0,
        opened: top.key == opened,
        ..top.clone()
    }];
    let mut row = |issue: &IssueRow, depth: usize| {
        rows.push(RelationRow {
            opened: issue.key == opened,
            ..RelationRow::from_issue(issue, depth)
        });
    };
    for child in family_order(children.iter()) {
        row(child, 1);
        let below = grandchildren
            .iter()
            .filter(|g| g.parent_issue_id == Some(child.id));
        for grandchild in family_order(below) {
            row(grandchild, 2);
        }
    }
    let below = &rows[1..];
    Family {
        closed: below
            .iter()
            .filter(|r| r.status_id == Some(DONE_STATUS_ID))
            .count(),
        total: below.len(),
        rows,
    }
}

/// 親子のタブの行で `a`（子課題の追加）を断る文。`depth` は行の字下げの段（0 最上位、1 子、2 孫）、
/// `row_project_key` は行の課題のプロジェクトのキー、`list_project` は課題一覧のプロジェクト。追加できれば `None`。
pub fn add_child_refusal(
    depth: usize,
    row_project_key: &str,
    list_project: &Project,
) -> Option<&'static str> {
    if row_project_key != list_project.key {
        return Some(
            "プロジェクトが違うので子課題を追加できません。Ctrl+P で切り替え後、課題を開いて追加してください",
        );
    }
    if !list_project.subtasking_enabled {
        return Some("このプロジェクトは親子課題が無効なので、子課題を追加できません");
    }
    if depth >= 2 {
        return Some("孫課題には子課題を追加できません");
    }
    if depth == 1 && !list_project.grandchild_issue_enabled {
        return Some("このプロジェクトは孫課題が無効なので、子課題には子課題を追加できません");
    }
    None
}

/// 関連課題の追加の入力が課題キーの形か。前後の空白を除いた全体が、英大文字で始まる英大文字・数字・`_` の並び、
/// `-`、数字の並び。プロジェクトの一覧では絞らない。
pub fn is_issue_key(input: &str) -> bool {
    let Some((project, number)) = input.trim().split_once('-') else {
        return false;
    };
    project.starts_with(|c: char| c.is_ascii_uppercase())
        && project
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && !number.is_empty()
        && number.chars().all(|c| c.is_ascii_digit())
}

/// 家系の 1 階層の並び: 期限日の昇順、同じ期限日は課題の番号（キーの最後の `-` の後の数）の数値の昇順、期限日なしは末尾。
fn family_order<'a>(issues: impl Iterator<Item = &'a IssueRow>) -> Vec<&'a IssueRow> {
    let mut issues: Vec<&IssueRow> = issues.collect();
    let number = |key: &str| {
        key.rsplit_once('-')
            .and_then(|(_, n)| n.parse::<u64>().ok())
            .unwrap_or(u64::MAX)
    };
    issues.sort_by(|a, b| {
        (a.due_date.is_empty(), &a.due_date, number(&a.key)).cmp(&(
            b.due_date.is_empty(),
            &b.due_date,
            number(&b.key),
        ))
    });
    issues
}

/// 課題一覧の右端の2列の組。`]` で次、`[` で前の組へ巡回する。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ListColumns {
    /// 優先度と更新日（起動時）。
    #[default]
    PriorityUpdated,
    /// カテゴリーとマイルストーン。
    CategoryMilestone,
    /// 開始日と期限日。
    StartDue,
    /// 登録者と登録日。
    CreatedUserCreated,
}

/// 課題一覧の幅（端末の幅）がこれ以上なら、組を2つずつ（1と2、3と4）並べて切り替える。
pub const PAIRED_LIST_COLUMNS_WIDTH: u16 = 130;
/// 課題一覧の幅がこれ以上なら、組を切り替えずに全部並べる。
pub const ALL_LIST_COLUMNS_WIDTH: u16 = 180;

impl ListColumns {
    pub const ORDER: [ListColumns; 4] = [
        ListColumns::PriorityUpdated,
        ListColumns::CategoryMilestone,
        ListColumns::StartDue,
        ListColumns::CreatedUserCreated,
    ];

    /// 幅 `width` の課題一覧に並べる組（この組を含む）。
    pub fn shown(&self, width: u16) -> &[ListColumns] {
        let order: &'static [ListColumns; 4] = &Self::ORDER;
        if width >= ALL_LIST_COLUMNS_WIDTH {
            order
        } else if width >= PAIRED_LIST_COLUMNS_WIDTH {
            let start = self.index() / 2 * 2;
            &order[start..start + 2]
        } else {
            std::slice::from_ref(self)
        }
    }

    fn index(self) -> usize {
        Self::ORDER.iter().position(|&c| c == self).unwrap_or(0)
    }

    /// 並べている組の数だけずらす。全部並べているときは変えない。
    fn shifted(self, width: u16, forward: bool) -> ListColumns {
        let shown = self.shown(width);
        let len = Self::ORDER.len();
        if shown.len() == len {
            return self;
        }
        let start = shown[0].index();
        let delta = if forward {
            shown.len()
        } else {
            len - shown.len()
        };
        Self::ORDER[(start + delta) % len]
    }

    pub fn next(self, width: u16) -> ListColumns {
        self.shifted(width, true)
    }

    pub fn previous(self, width: u16) -> ListColumns {
        self.shifted(width, false)
    }
}

/// 課題一覧の取得に使う、ID に解決したプロジェクトと状態の条件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub project: Project,
    pub status_ids: Vec<u64>,
    /// 完了以外の状態の ID（状態の条件「完了以外」で送る）。
    pub open_status_ids: Vec<u64>,
}

/// 課題一覧の検索条件。項目内は OR、項目間は AND。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchConditions {
    pub keyword: String,
    pub status_ids: Vec<u64>,
    /// 状態「完了以外」。選ぶと個々の状態の選択は外れる（逆も同じ）。
    pub not_closed: bool,
    /// 担当者「自分」を選んでいれば、自分のユーザー ID。
    pub myself: Option<u64>,
    /// 「自分」以外の担当者。
    pub assignee_ids: Vec<u64>,
    pub milestone_ids: Vec<u64>,
    /// 全プロジェクト（横断）の検索。キーワードと「自分」だけを条件にする。
    pub all_projects: bool,
}

impl SearchConditions {
    /// 送るキーワード。前後の空白を除いて空なら条件にしない。
    pub fn keyword(&self) -> Option<&str> {
        Some(self.keyword.trim()).filter(|k| !k.is_empty())
    }

    /// `resolved` は課題一覧を開いたプロジェクト。横断では使わない。
    fn query(&self, resolved: &Resolved) -> IssueQuery {
        let keyword = self.keyword().map(str::to_string);
        if self.all_projects {
            return IssueQuery {
                keyword,
                assignee_ids: self.myself.into_iter().collect(),
                ..IssueQuery::default()
            };
        }
        IssueQuery {
            project_id: Some(resolved.project.id),
            keyword,
            status_ids: if self.not_closed {
                resolved.open_status_ids.clone()
            } else {
                self.status_ids.clone()
            },
            assignee_ids: self
                .myself
                .into_iter()
                .chain(self.assignee_ids.iter().copied())
                .collect(),
            milestone_ids: self.milestone_ids.clone(),
        }
    }
}

/// 検索のダイアログの候補の1つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub id: u64,
    pub name: String,
}

/// 検索のダイアログの候補。ダイアログを開くたびに取得する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidates {
    pub statuses: Vec<Candidate>,
    pub users: Vec<Candidate>,
    pub milestones: Vec<Candidate>,
    /// 担当者「自分」のユーザー ID。
    pub myself_id: u64,
}

/// 検索のダイアログの項目。`Tab` でこの順（画面の上から下、左から右）に移る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchField {
    Keyword,
    AllProjects,
    Status,
    Assignee,
    Milestone,
}

impl SearchField {
    /// この項目へ移る Shift+英字。
    pub fn shortcut(self) -> char {
        match self {
            SearchField::Keyword => 'K',
            SearchField::AllProjects => 'P',
            SearchField::Status => 'S',
            SearchField::Assignee => 'A',
            SearchField::Milestone => 'M',
        }
    }
}

const SEARCH_FIELDS: [SearchField; 5] = [
    SearchField::Keyword,
    SearchField::AllProjects,
    SearchField::Status,
    SearchField::Assignee,
    SearchField::Milestone,
];

/// 検索のダイアログ。実行するまで課題一覧の条件は変えない。
#[derive(Debug)]
pub struct SearchDialog {
    pub keyword: Input,
    /// 編集中の条件。キーワードは `keyword` にある。
    pub draft: SearchConditions,
    pub field: SearchField,
    /// 状態（最後は「完了以外」）、担当者（先頭は「自分」）、マイルストーンの候補の選択位置。
    pub cursors: [usize; 3],
    pub candidates: Option<Candidates>,
    /// 送信中の候補の要求の世代。
    pub pending: Option<u64>,
    pub error: Option<String>,
}

impl SearchDialog {
    /// 候補の一覧の項目なら、その位置（`cursors` の添字）と候補の数。
    fn list(&self) -> Option<(usize, usize)> {
        let candidates = self.candidates.as_ref()?;
        match self.field {
            SearchField::Status => Some((0, candidates.statuses.len() + 1)),
            SearchField::Assignee => Some((1, candidates.users.len() + 1)),
            SearchField::Milestone => Some((2, candidates.milestones.len())),
            SearchField::Keyword | SearchField::AllProjects => None,
        }
    }

    fn move_field(&mut self, delta: isize) {
        let index = SEARCH_FIELDS
            .iter()
            .position(|f| *f == self.field)
            .unwrap_or(0);
        let len = SEARCH_FIELDS.len() as isize;
        self.field = SEARCH_FIELDS[(index as isize + delta).rem_euclid(len) as usize];
    }

    /// `shortcut` が `c` の項目へ移る。ない項目のキーは何もしない。
    fn jump(&mut self, c: char) {
        if let Some(field) = SEARCH_FIELDS.into_iter().find(|f| f.shortcut() == c) {
            self.field = field;
        }
    }

    /// 候補の一覧の項目から、`Tab` の順で隣の候補の一覧へ移る。端では反対の端へ回る。
    fn move_list(&mut self, delta: isize) {
        if self.list().is_none() {
            return;
        }
        loop {
            self.move_field(delta);
            if self.list().is_some() {
                break;
            }
        }
    }

    fn move_cursor(&mut self, delta: isize) {
        if let Some((list, len)) = self.list().filter(|(_, len)| *len > 0) {
            let cursor = &mut self.cursors[list];
            *cursor = (*cursor as isize + delta).rem_euclid(len as isize) as usize;
        }
    }

    /// 選択位置の候補の選択を切り替える。全プロジェクトの項目なら横断を切り替える。
    fn toggle(&mut self) {
        if self.field == SearchField::AllProjects {
            self.draft.all_projects = !self.draft.all_projects;
            return;
        }
        let Some(candidates) = &self.candidates else {
            return;
        };
        let draft = &mut self.draft;
        let (ids, id) = match self.field {
            SearchField::Status if self.cursors[0] == candidates.statuses.len() => {
                draft.not_closed = !draft.not_closed;
                draft.status_ids.clear();
                return;
            }
            SearchField::Status => {
                draft.not_closed = false;
                (
                    &mut draft.status_ids,
                    candidates.statuses.get(self.cursors[0]),
                )
            }
            SearchField::Assignee if self.cursors[1] == 0 => {
                draft.myself = match draft.myself {
                    Some(_) => None,
                    None => Some(candidates.myself_id),
                };
                return;
            }
            SearchField::Assignee => (
                &mut draft.assignee_ids,
                candidates.users.get(self.cursors[1] - 1),
            ),
            SearchField::Milestone => (
                &mut draft.milestone_ids,
                candidates.milestones.get(self.cursors[2]),
            ),
            SearchField::Keyword | SearchField::AllProjects => return,
        };
        let Some(id) = id.map(|c| c.id) else {
            return;
        };
        match ids.iter().position(|i| *i == id) {
            Some(index) => {
                ids.remove(index);
            }
            None => ids.push(id),
        }
    }
}

/// 作成と更新のフォームの候補。フォームを開くたびに取得する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateCandidates {
    pub issue_types: Vec<Candidate>,
    pub priorities: Vec<Candidate>,
    /// 状態と完了理由。更新のフォームでだけ取得する（作成では空）。
    pub statuses: Vec<Candidate>,
    pub resolutions: Vec<Candidate>,
    pub users: Vec<Candidate>,
    pub milestones: Vec<Candidate>,
    /// 担当者「自分」のユーザー ID。
    pub myself_id: u64,
}

/// 作成のフォームの候補と、作業ディレクトリの設定 `issue.create` を ID に解決した初期値（設定がない種別と優先度は自動の値）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateOptions {
    pub candidates: CreateCandidates,
    pub issue_type_id: Option<u64>,
    pub priority_id: Option<u64>,
    pub assignee_id: Option<u64>,
    /// 設定の名前が候補に完全一致しなかったときの文。その項目の初期値は空にする。
    pub defaults_error: Option<String>,
}

/// 更新のフォームの候補と、課題の現在の値（フォームの初期値）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateOptions {
    pub candidates: CreateCandidates,
    pub current: NewIssue,
    /// 課題のプロジェクトの書式が Markdown か。
    pub markdown: bool,
    /// 課題の添付の名前。
    pub attachment_names: Vec<String>,
}

/// 作成と更新のフォームの入力。作成では空の本文と日付は送らない。入力の変更の有無も、この値どうしで比べる。
/// マイルストーンは ID の昇順（集合として比べる）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewIssue {
    pub project_id: u64,
    pub summary: String,
    pub description: String,
    pub issue_type_id: Option<u64>,
    pub priority_id: Option<u64>,
    /// 状態と完了理由は更新でだけ使う。完了理由の ID 0 は有効な値。
    pub status_id: Option<u64>,
    pub resolution_id: Option<u64>,
    pub assignee_id: Option<u64>,
    pub start_date: String,
    pub due_date: String,
    pub milestone_ids: Vec<u64>,
    /// 子課題として作るときの親課題の ID（作成でだけ使う。`parentIssueId`）。
    pub parent_issue_id: Option<u64>,
}

/// 更新の `PATCH /issues/:key` の form。初期値 `before` と違う項目だけを入れる（`bl-cli issue update` と同じ送り方）。
/// 解除は空文字の値。マイルストーンは変わったら全集合を送り、全部外したら空の値1つ。
pub fn update_form(before: &NewIssue, after: &NewIssue) -> Vec<(&'static str, String)> {
    let id = |v: Option<u64>| v.map_or_else(String::new, |i| i.to_string());
    let mut form: Vec<(&'static str, String)> = [
        ("summary", before.summary.clone(), after.summary.clone()),
        (
            "issueTypeId",
            id(before.issue_type_id),
            id(after.issue_type_id),
        ),
        ("priorityId", id(before.priority_id), id(after.priority_id)),
        ("statusId", id(before.status_id), id(after.status_id)),
        (
            "resolutionId",
            id(before.resolution_id),
            id(after.resolution_id),
        ),
        ("assigneeId", id(before.assignee_id), id(after.assignee_id)),
        (
            "startDate",
            before.start_date.clone(),
            after.start_date.clone(),
        ),
        ("dueDate", before.due_date.clone(), after.due_date.clone()),
        (
            "description",
            before.description.clone(),
            after.description.clone(),
        ),
    ]
    .into_iter()
    .filter(|(_, b, a)| b != a)
    .map(|(key, _, a)| (key, a))
    .collect();
    if before.milestone_ids != after.milestone_ids {
        if after.milestone_ids.is_empty() {
            form.push(("milestoneId[]", String::new()));
        }
        for id in &after.milestone_ids {
            form.push(("milestoneId[]", id.to_string()));
        }
    }
    form
}

/// 作成の失敗。`message` は日本語の文（書込みの結果の文は含まない）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteFailure {
    pub message: String,
    pub write: Write,
}

/// 作成と更新のフォームの項目。`Tab` で `CREATE_FIELDS`、`UPDATE_FIELDS` の順に移る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateField {
    Summary,
    IssueType,
    Priority,
    Status,
    Resolution,
    Assignee,
    Milestone,
    StartDate,
    DueDate,
    Description,
    Attachments,
}

impl CreateField {
    /// この項目へ移る Shift+英字。
    pub fn shortcut(self) -> char {
        match self {
            CreateField::Summary => 'T',
            CreateField::IssueType => 'I',
            CreateField::Priority => 'P',
            CreateField::Status => 'S',
            CreateField::Resolution => 'R',
            CreateField::Assignee => 'A',
            CreateField::Milestone => 'M',
            CreateField::StartDate => 'B',
            CreateField::DueDate => 'D',
            CreateField::Description => 'E',
            CreateField::Attachments => 'F',
        }
    }
}

const CREATE_FIELDS: [CreateField; 9] = [
    CreateField::Summary,
    CreateField::IssueType,
    CreateField::Priority,
    CreateField::Assignee,
    CreateField::Milestone,
    CreateField::StartDate,
    CreateField::DueDate,
    CreateField::Description,
    CreateField::Attachments,
];

const UPDATE_FIELDS: [CreateField; 11] = [
    CreateField::Summary,
    CreateField::IssueType,
    CreateField::Priority,
    CreateField::Status,
    CreateField::Resolution,
    CreateField::Assignee,
    CreateField::Milestone,
    CreateField::StartDate,
    CreateField::DueDate,
    CreateField::Description,
    CreateField::Attachments,
];

/// コメントの追加のフォームの項目。本文（`description` に持つ）と、状態・完了理由・担当者の変更、添付。
const ADD_COMMENT_FIELDS: [CreateField; 5] = [
    CreateField::Description,
    CreateField::Status,
    CreateField::Resolution,
    CreateField::Assignee,
    CreateField::Attachments,
];

// 投稿済みのコメントには、API がファイルを付けられない。
const EDIT_COMMENT_FIELDS: [CreateField; 1] = [CreateField::Description];

/// フォームの対象。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormTarget {
    /// 課題を作るプロジェクト。`parent` は親子のタブの `a` で開いたときの親課題のキー（`c` では `None`）。
    Create {
        project: Project,
        parent: Option<String>,
    },
    /// 更新する課題のキー。
    Update(String),
    /// コメントを追加する課題のキー。
    AddComment(String),
    /// 本文を編集する自分のコメント。
    EditComment { key: String, comment_id: u64 },
}

/// 作成のフォームの段階。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateStage {
    /// 入力中。
    Editing,
    /// 入力に変更があるときの取消で、破棄を確認している。
    Discarding,
    /// 送信前の確認画面。
    Confirming,
    /// 送信中の要求の世代。
    Sending(u64),
    /// 送信の結果。未実施の失敗は入力中へ戻るので、ここには来ない。
    Done(CreateResult),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateResult {
    /// 作成した（更新のフォームでは更新した）課題のキー。
    Created(String),
    /// 結果不明か、実施済みだが応答を読めなかった。文は書込みの結果の文を含む。
    Uncertain(String),
}

/// フォームの添付の項目。
#[derive(Debug, Default)]
pub struct AttachmentField {
    /// 付けるファイル。
    pub files: Vec<LocalFile>,
    /// 選択位置。
    pub cursor: usize,
    /// パスの入力欄。閉じていれば `None`。
    pub path: Option<Input>,
    /// 入力したファイルの検査の要求の世代。
    pub checking: Option<u64>,
    /// 画像の記述を本文に足す書式（Markdown）のプロジェクトか。
    markdown: bool,
    /// 課題の添付の名前。送る名前はこれと重ねない。
    existing_names: Vec<String>,
}

impl AttachmentField {
    /// 送る名前（`files` と同じ順）。
    pub fn send_names(&self) -> Vec<String> {
        self.names_with(&[])
            .expect("画像の名前の重複は、一覧に加えるときに確かめてある")
    }

    fn names_with(&self, added: &[LocalFile]) -> Result<Vec<String>, Error> {
        let names: Vec<String> = self
            .files
            .iter()
            .chain(added)
            .map(|f| f.name.clone())
            .collect();
        send_names(&names, &self.existing_names)
    }

    /// 検査の結果を受け取る。全部を加えられるときだけ加えて入力欄を閉じる。加えられなければ入力を残し、理由を返す。
    fn add(&mut self, checked: Result<Vec<LocalFile>, String>) -> Result<(), String> {
        self.checking = None;
        let added = checked?;
        self.names_with(&added)
            .map_err(|e| format!("入力エラー: {}", e.message))?;
        self.files.extend(added);
        self.cursor = self.files.len().saturating_sub(1);
        self.path = None;
        Ok(())
    }

    fn remove_selected(&mut self) {
        if self.cursor < self.files.len() {
            self.files.remove(self.cursor);
            self.cursor = self.cursor.min(self.files.len().saturating_sub(1));
        }
    }

    fn uploads(&self) -> Vec<Upload> {
        self.files
            .iter()
            .zip(self.send_names())
            .map(|(file, name)| Upload {
                path: file.path.clone(),
                name,
            })
            .collect()
    }
}

/// 書込みの前に送る添付のファイルと、送る名前。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upload {
    pub path: PathBuf,
    pub name: String,
}

/// 課題の作成と更新のフォーム。作成の対象は課題一覧で開いているプロジェクト、更新の対象は選択中の課題。
#[derive(Debug)]
pub struct CreateForm {
    pub target: FormTarget,
    pub summary: Input,
    pub start_date: Input,
    pub due_date: Input,
    pub description: String,
    pub issue_type_id: Option<u64>,
    pub priority_id: Option<u64>,
    pub status_id: Option<u64>,
    pub resolution_id: Option<u64>,
    pub assignee_id: Option<u64>,
    pub milestone_ids: Vec<u64>,
    pub attachments: AttachmentField,
    pub field: CreateField,
    /// 種別、優先度、担当者（先頭は「自分」）、マイルストーン、状態、完了理由の候補の選択位置。
    pub cursors: [usize; 6],
    pub candidates: Option<CreateCandidates>,
    /// 送信中の候補の要求の世代。
    pub pending: Option<u64>,
    pub stage: CreateStage,
    pub error: Option<String>,
    /// 開いたときの入力（作成では設定と自動の初期値、更新では課題の現在の値）。これと違えば、取消で破棄を確認する。
    pub initial: NewIssue,
}

impl CreateForm {
    /// 空の入力のフォーム。`generation` は候補の要求の世代。
    fn new(target: FormTarget, generation: u64, initial: NewIssue) -> CreateForm {
        // 更新とコメントの追加の書式は、課題の現在の値と一緒に届く。
        let markdown = matches!(&target, FormTarget::Create { project, .. } if project.markdown);
        CreateForm {
            attachments: AttachmentField {
                markdown,
                ..AttachmentField::default()
            },
            target,
            summary: Input::default(),
            start_date: Input::default(),
            due_date: Input::default(),
            description: String::new(),
            issue_type_id: None,
            priority_id: None,
            status_id: None,
            resolution_id: None,
            assignee_id: None,
            milestone_ids: Vec::new(),
            field: CreateField::Summary,
            cursors: [0; 6],
            candidates: None,
            pending: Some(generation),
            stage: CreateStage::Editing,
            error: None,
            initial,
        }
    }

    /// 送る本文。Markdown のプロジェクトでは、本文が参照していない添付の画像の記述を末尾に足す。
    fn body_to_send(&self) -> String {
        if self.attachments.markdown {
            with_image_references(&self.description, &self.attachments.send_names())
        } else {
            self.description.clone()
        }
    }

    /// 本文の末尾に足す画像の記述の行。
    pub fn added_references(&self) -> Vec<String> {
        self.body_to_send()[self.description.len()..]
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// 現在の入力。本文は添付の画像の記述を足したもの。
    pub fn draft(&self) -> NewIssue {
        let mut milestone_ids = self.milestone_ids.clone();
        milestone_ids.sort_unstable();
        NewIssue {
            project_id: self.initial.project_id,
            summary: self.summary.value().to_string(),
            description: self.body_to_send(),
            issue_type_id: self.issue_type_id,
            priority_id: self.priority_id,
            status_id: self.status_id,
            resolution_id: self.resolution_id,
            assignee_id: self.assignee_id,
            start_date: self.start_date.value().to_string(),
            due_date: self.due_date.value().to_string(),
            milestone_ids,
            parent_issue_id: self.initial.parent_issue_id,
        }
    }

    /// 作成以外のフォームなら、対象の課題のキー。
    pub fn issue_key(&self) -> Option<&str> {
        match &self.target {
            FormTarget::Update(key)
            | FormTarget::AddComment(key)
            | FormTarget::EditComment { key, .. } => Some(key),
            FormTarget::Create { .. } => None,
        }
    }

    pub fn fields(&self) -> &'static [CreateField] {
        match self.target {
            FormTarget::Create { .. } => &CREATE_FIELDS,
            FormTarget::Update(_) => &UPDATE_FIELDS,
            FormTarget::AddComment(_) => &ADD_COMMENT_FIELDS,
            FormTarget::EditComment { .. } => &EDIT_COMMENT_FIELDS,
        }
    }

    /// 更新とコメントの追加のフォームで、課題の現在の値と候補がまだ届いていない。
    fn awaiting_values(&self) -> bool {
        matches!(
            self.target,
            FormTarget::Update(_) | FormTarget::AddComment(_)
        ) && self.candidates.is_none()
    }

    /// コメントの追加で、本文のほかに変えた項目（状態、完了理由、担当者）の form。解除は空文字の値。
    pub fn comment_changes(&self) -> Vec<(&'static str, String)> {
        let draft = NewIssue {
            description: self.initial.description.clone(),
            ..self.draft()
        };
        update_form(&self.initial, &draft)
    }

    /// 確認画面の `y` で送る要求。
    fn write_effect(&self, generation: u64) -> Effect {
        let body = self.body_to_send();
        let attachments = self.attachments.uploads();
        match &self.target {
            FormTarget::Create { .. } => Effect::CreateIssue {
                generation,
                issue: self.draft(),
                attachments,
            },
            FormTarget::Update(key) => Effect::UpdateIssue {
                generation,
                key: key.clone(),
                form: update_form(&self.initial, &self.draft()),
                attachments,
            },
            FormTarget::AddComment(key) => {
                let changes = self.comment_changes();
                if changes.is_empty() && !body.is_empty() {
                    return Effect::AddComment {
                        generation,
                        key: key.clone(),
                        content: body,
                        attachments,
                    };
                }
                // 変更つきは課題の更新の1回で送り、本文は `comment` にする（2回の書込みに分けない）。
                // 本文のない添付だけも、コメントの追加の API は本文が必須なので課題の更新で送る。
                let comment = (!body.is_empty()).then_some(("comment", body));
                Effect::UpdateIssue {
                    generation,
                    key: key.clone(),
                    form: comment.into_iter().chain(changes).collect(),
                    attachments,
                }
            }
            FormTarget::EditComment { key, comment_id } => Effect::UpdateComment {
                generation,
                key: key.clone(),
                comment_id: *comment_id,
                content: body,
            },
        }
    }

    fn changed(&self) -> bool {
        self.draft() != self.initial || !self.attachments.files.is_empty()
    }

    /// 文字入力の項目なら、その入力。
    fn text_input(&mut self) -> Option<&mut Input> {
        match self.field {
            CreateField::Summary => Some(&mut self.summary),
            CreateField::StartDate => Some(&mut self.start_date),
            CreateField::DueDate => Some(&mut self.due_date),
            _ => None,
        }
    }

    /// 候補の一覧の項目なら、その位置（`cursors` の添字）と候補の数。
    fn list(&self) -> Option<(usize, usize)> {
        let candidates = self.candidates.as_ref()?;
        match self.field {
            CreateField::IssueType => Some((0, candidates.issue_types.len())),
            CreateField::Priority => Some((1, candidates.priorities.len())),
            CreateField::Assignee => Some((2, candidates.users.len() + 1)),
            CreateField::Milestone => Some((3, candidates.milestones.len())),
            CreateField::Status => Some((4, candidates.statuses.len())),
            CreateField::Resolution => Some((5, candidates.resolutions.len())),
            _ => None,
        }
    }

    fn move_field(&mut self, delta: isize) {
        let fields = self.fields();
        let index = fields.iter().position(|f| *f == self.field).unwrap_or(0);
        let len = fields.len() as isize;
        self.field = fields[(index as isize + delta).rem_euclid(len) as usize];
    }

    /// `shortcut` が `c` の項目がこのフォームにあれば移る。ない項目のキーは何もしない。
    fn jump(&mut self, c: char) {
        if let Some(field) = self.fields().iter().find(|f| f.shortcut() == c) {
            self.field = *field;
        }
    }

    /// 候補の一覧の項目から、`Tab` の順で隣の候補の一覧へ移る。端では反対の端へ回る。
    fn move_list(&mut self, delta: isize) {
        if self.list().is_none() {
            return;
        }
        loop {
            self.move_field(delta);
            if self.list().is_some() {
                break;
            }
        }
    }

    fn move_cursor(&mut self, delta: isize) {
        let (cursor, len) = if self.field == CreateField::Attachments {
            let AttachmentField { cursor, files, .. } = &mut self.attachments;
            (cursor, files.len())
        } else if let Some((list, len)) = self.list() {
            (&mut self.cursors[list], len)
        } else {
            return;
        };
        if len > 0 {
            *cursor = (*cursor as isize + delta).rem_euclid(len as isize) as usize;
        }
    }

    /// 選択位置の候補を選ぶ。選んだ候補なら外す。マイルストーンは複数選べる。
    fn toggle(&mut self) {
        let Some(candidates) = &self.candidates else {
            return;
        };
        let toggle_one = |slot: &mut Option<u64>, id: Option<u64>| {
            if let Some(id) = id {
                *slot = if *slot == Some(id) { None } else { Some(id) };
            }
        };
        match self.field {
            CreateField::IssueType => toggle_one(
                &mut self.issue_type_id,
                candidates.issue_types.get(self.cursors[0]).map(|c| c.id),
            ),
            CreateField::Priority => toggle_one(
                &mut self.priority_id,
                candidates.priorities.get(self.cursors[1]).map(|c| c.id),
            ),
            CreateField::Status => toggle_one(
                &mut self.status_id,
                candidates.statuses.get(self.cursors[4]).map(|c| c.id),
            ),
            CreateField::Resolution => toggle_one(
                &mut self.resolution_id,
                candidates.resolutions.get(self.cursors[5]).map(|c| c.id),
            ),
            CreateField::Assignee => {
                let id = match self.cursors[2] {
                    0 => Some(candidates.myself_id),
                    n => candidates.users.get(n - 1).map(|c| c.id),
                };
                toggle_one(&mut self.assignee_id, id);
            }
            CreateField::Milestone => {
                let Some(id) = candidates.milestones.get(self.cursors[3]).map(|c| c.id) else {
                    return;
                };
                let ids = &mut self.milestone_ids;
                match ids.iter().position(|i| *i == id) {
                    Some(index) => {
                        ids.remove(index);
                    }
                    None => ids.push(id),
                }
            }
            _ => {}
        }
    }

    /// 必須の項目（件名、種別、優先度、更新では状態）があれば確認画面へ。なければフォームにエラーを出す。
    /// 更新では、現在の値の取得前・失敗時と、変更がないときも進まない。
    /// コメントの追加は本文か変更か添付のどれかが、編集は空でない変わった本文が要る。
    fn confirm(&mut self) {
        if self.awaiting_values() {
            return;
        }
        let update = matches!(self.target, FormTarget::Update(_));
        let missing = if let FormTarget::AddComment(_) = self.target {
            if self.status_id.is_none() {
                Some("状態を選んでください")
            } else if self.description.is_empty()
                && self.comment_changes().is_empty()
                && self.attachments.files.is_empty()
            {
                Some("本文も変更も添付もありません（送信しません）")
            } else {
                None
            }
        } else if let FormTarget::EditComment { .. } = self.target {
            if self.description.is_empty() {
                Some("本文が空です（送信しません）")
            } else if !self.changed() {
                Some("変更がありません（送信しません）")
            } else {
                None
            }
        } else if self.summary.value().is_empty() {
            Some("件名を入力してください")
        } else if self.issue_type_id.is_none() {
            Some("種別を選んでください")
        } else if self.priority_id.is_none() {
            Some("優先度を選んでください")
        } else if update && self.status_id.is_none() {
            Some("状態を選んでください")
        } else if update && !self.changed() {
            Some("変更がありません（送信しません）")
        } else {
            None
        };
        match missing {
            Some(message) => self.error = Some(format!("入力エラー: {message}")),
            None => {
                self.error = None;
                self.stage = CreateStage::Confirming;
            }
        }
    }
}

/// `GET /issues/:key` から得た、課題の詳細。日時と色は API の値のまま。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueDetail {
    /// 課題の ID。子課題の検索（`parentIssueId[]`）に使う。
    pub id: u64,
    pub key: String,
    pub summary: String,
    pub issue_type: String,
    /// 種別の色（`#rrggbb`）。
    pub issue_type_color: String,
    pub status: String,
    /// 状態の色（`#rrggbb`）。
    pub status_color: String,
    /// 状態の ID。親子のタブの開いている課題の行の完了（`DONE_STATUS_ID`）の判定に使う。
    pub status_id: Option<u64>,
    pub priority: String,
    /// 優先度の ID。矢印の判定に使う。
    pub priority_id: Option<u64>,
    pub assignee: String,
    pub categories: Vec<String>,
    pub milestones: Vec<String>,
    pub resolution: String,
    /// 予定時間。API の数値を文字にしたもの。
    pub estimated_hours: String,
    /// 実績時間。API の数値を文字にしたもの。
    pub actual_hours: String,
    pub start_date: String,
    pub due_date: String,
    pub created_user: String,
    pub created: String,
    pub description: String,
    /// 課題の添付（`attachments[]`）。添付のタブの行と、本文の画像の名前から引くのに使う。
    pub attachments: Vec<Attachment>,
    /// 親課題の ID（`parentIssueId`）。親がなければ `None`。
    pub parent_issue_id: Option<u64>,
}

/// 課題の添付ファイル。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attachment {
    pub id: u64,
    pub name: String,
    /// 大きさ（バイト）。
    pub size: u64,
    /// 登録者の名前。ないときは空文字。
    pub created_user: String,
    /// 登録日時。API の値のまま、ないときは空文字。
    pub created: String,
}

/// 本文の中に出す画像の添付の大きさの上限。設計書の「10MB」を 10 MiB（10×1024×1024 バイト）と読む
/// （基準の決まりがないので、上限として緩い方）。
const BODY_IMAGE_MAX_SIZE: u64 = 10 * 1024 * 1024;

/// 変換済みの画像を持つ件数の上限。超えたら表示中の課題の本文とコメントが使わないものを全部捨てる
/// （`bin/bl.rs` の decode 済みの画像も、添付ごとに同じ規則）。
pub const BODY_IMAGE_CACHE_LIMIT: usize = 16;

/// 本文の中に出せる形式と大きさの添付か。
fn is_body_image(attachment: &Attachment) -> bool {
    is_image(&attachment.name) && attachment.size <= BODY_IMAGE_MAX_SIZE
}

/// 端末向けに変換した画像（`ratatui-image` の `SlicedProtocol`）。
pub struct BodyImage(pub SlicedProtocol);

impl std::fmt::Debug for BodyImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BodyImage").field(&self.0.size()).finish()
    }
}

/// 変換済みの本文の画像。
#[derive(Debug)]
pub struct ReadyImage {
    pub image: BodyImage,
    /// 描いたことがあるか（kitty graphics は初めて描くときに画像のデータを 1 回だけ送る）。
    pub drawn: bool,
}

impl ReadyImage {
    /// 画像の大きさ（桁数と行数）。
    pub fn size(&self) -> Size {
        self.image.0.size()
    }
}

/// 本文の中の画像。`enabled` が偽（設定の `off`、画像を出せない端末）なら取得の要求を出さない。
#[derive(Debug, Default)]
pub struct BodyImages {
    pub enabled: bool,
    /// 描画で分かった本文の幅。0 はまだ描いていない。
    pub width: u16,
    /// 変換済みの画像（添付の id と、作ったときの場所の幅の組ごと）。
    pub ready: BTreeMap<(u64, u16), ReadyImage>,
    /// 要求中の画像の添付の id。違う幅でも同じ画像の要求は同時に 1 つだけにして、取得を 1 回にする
    /// （残りの幅は届いてから要求し、`bin/bl.rs` が decode 済みから作る）。
    pending: BTreeSet<u64>,
}

impl BodyImages {
    /// 添付 `id` の画像を幅 `place_width` の場所に出すときの、`usable` な変換済みの画像とそのキー。その幅で
    /// 作ったものがなければ、その場所に入る別の幅のもの（幅の変更の後、届くまで出す）。
    pub fn ready_for(
        &self,
        id: u64,
        place_width: u16,
        usable: impl Fn(&ReadyImage) -> bool,
    ) -> Option<((u64, u16), &ReadyImage)> {
        self.ready
            .range((id, 0)..=(id, u16::MAX))
            .filter(|(_, image)| usable(image) && image.size().width <= place_width)
            .max_by_key(|((_, made), _)| (*made == place_width, *made))
            .map(|(key, image)| (*key, image))
    }
}

/// 本文のリンクの行き先。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    /// 課題キー。`bl` の詳細の画面で開く。
    Issue(String),
    /// `http`・`https` の URL。ブラウザで開く。
    Url(String),
    /// 課題の添付の画像。`<spaceUrl>/ViewAttachmentImage.action?attachmentId=<id>` をブラウザで開く。
    Attachment { id: u64, name: String },
    /// 外部の画像（`http`・`https` の URL）。ブラウザで開く。
    Image(String),
}

/// リンクの一覧の1件。`label` は `[文字](URL)` の文字（同じ行き先で最初に出たもの）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyLink {
    pub target: LinkTarget,
    pub label: Option<String>,
}

/// `l` のポップアップのタブ。`]` で次、`[` で前のタブへ巡回する。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LinkTab {
    /// フォーカスのある側の本文のリンクと画像。
    #[default]
    Links,
    /// 開いている課題の家系（最上位、子、孫）。
    Family,
    /// 開いている課題の関連課題。
    Related,
    /// 開いている課題の添付ファイル（画像以外も）。
    Attachments,
}

impl LinkTab {
    pub const ORDER: [LinkTab; 4] = [
        LinkTab::Links,
        LinkTab::Family,
        LinkTab::Related,
        LinkTab::Attachments,
    ];

    /// 枠の上に出すタブ名。
    pub fn name(self) -> &'static str {
        match self {
            LinkTab::Links => "リンク",
            LinkTab::Family => "親子",
            LinkTab::Related => "関連",
            LinkTab::Attachments => "添付",
        }
    }

    /// `step` 個先（負なら前）のタブ。端では反対の端へ巡回する。
    fn shifted(self, step: isize) -> LinkTab {
        let n = Self::ORDER.len() as isize;
        let index = Self::ORDER.iter().position(|&t| t == self).unwrap_or(0) as isize;
        Self::ORDER[(index + step).rem_euclid(n) as usize]
    }
}

/// `l` のポップアップ。開いている間、キーはポップアップが受け取る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkPopup {
    /// 今のタブ。
    pub tab: LinkTab,
    /// リンクのタブの行（開いたときのフォーカスのある側の本文のリンク）。
    pub links: Vec<BodyLink>,
    /// 今のタブの選択位置。親子・関連・添付のタブは行の数が届いて変わりうるので、使うときに最後の行で抑える。
    pub cursor: usize,
}

/// 親子と関連のタブの1行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationRow {
    /// 課題の ID（子課題の追加で親に指定する）。
    pub id: u64,
    pub key: String,
    pub status: String,
    /// 状態の ID。完了（`DONE_STATUS_ID`）の行を灰色にする。
    pub status_id: Option<u64>,
    pub assignee: String,
    /// 期限日。API の値のまま、ないときは空文字。
    pub due_date: String,
    pub summary: String,
    /// 字下げの段（1 段 2 桁）。
    pub depth: usize,
    /// 開いている課題自身の行か（`Enter` で何もしない）。
    pub opened: bool,
}

/// 開いている課題の詳細から作る、家系の最上位の行（最上位を開いているとき）。
fn opened_row(detail: &IssueDetail) -> RelationRow {
    RelationRow {
        id: detail.id,
        key: detail.key.clone(),
        status: detail.status.clone(),
        status_id: detail.status_id,
        assignee: detail.assignee.clone(),
        due_date: detail.due_date.clone(),
        summary: detail.summary.clone(),
        depth: 0,
        opened: true,
    }
}

impl RelationRow {
    fn from_issue(issue: &IssueRow, depth: usize) -> RelationRow {
        RelationRow {
            id: issue.id,
            key: issue.key.clone(),
            status: issue.status.clone(),
            status_id: issue.status_id,
            assignee: issue.assignee.clone(),
            due_date: issue.due_date.clone(),
            summary: issue.summary.clone(),
            depth,
            opened: false,
        }
    }
}

/// 課題の本文のチェック項目（`t` のポップアップの 1 行）。`markdown::body_tasks` が返す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyTask {
    /// 原文の `[ ]` / `[x]` / `[X]` の 3 バイト。
    pub range: std::ops::Range<usize>,
    /// 済み（`[x]` か `[X]`）。
    pub checked: bool,
    /// リストの入れ子の深さ（一番外のリストが 0。引用は数えない）。
    pub depth: usize,
    /// 印のある行の原文の、印の後ろの空白の後ろから行末まで（無害化していない）。
    pub text: String,
}

/// 本文のチェックリストのポップアップ（`t`）。開いている間、キーはポップアップが受け取る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecklistPopup {
    /// 本文の課題のキー。
    pub key: String,
    /// 開いたときの本文（無害化する前の原文）。送る本文はこれを書き換える。
    pub body: String,
    pub tasks: Vec<BodyTask>,
    /// 行ごとに、開いたときから切り替えたか。
    pub toggled: Vec<bool>,
    /// 選択位置。
    pub cursor: usize,
    pub stage: ChecklistStage,
}

impl ChecklistPopup {
    /// 切り替えた行の数。
    pub fn changes(&self) -> usize {
        self.toggled.iter().filter(|&&t| t).count()
    }
}

/// チェックリストのポップアップの段階。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChecklistStage {
    /// 操作中。
    Editing,
    /// 送信中の要求の世代。
    Sending(u64),
    /// 結果不明か実施済みで、書込みの結果の文。`Esc` で閉じるだけ。
    Done(String),
}

/// 関連課題の追加の検索の件数（1 ページだけ。ページ送りはしない）。
pub const RELATED_SEARCH_COUNT: u32 = 20;

/// 関連のタブの追加（`a`）か解除（`d`）のポップアップ。関連のタブのポップアップの上に重ね、開いている間はキーを
/// 受け取る。段階はチェックリストのポップアップと同じ（操作中 → 確認 → 送信中 → 結果）。
#[derive(Debug, Clone)]
pub struct RelatedEdit {
    pub change: RelatedChange,
    /// 開いている課題（関連の書込みの対象）のキー。
    pub key: String,
    /// 追加の入力欄（課題キーかキーワード）。
    pub input: Input,
    /// 追加の探した結果（API の順）。探す前は `None`。
    pub found: Option<Vec<RelationRow>>,
    /// 結果の一覧の選択位置。
    pub cursor: usize,
    /// 確認・送信中・結果の相手の課題。
    pub target: Option<RelationRow>,
    pub stage: RelatedStage,
}

/// 関連課題の追加か解除か。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelatedChange {
    Add,
    Remove,
}

/// 関連課題の追加・解除のポップアップの段階。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelatedStage {
    /// 入力欄（追加）。
    Input,
    /// 探している要求の世代（追加）。
    Searching(u64),
    /// 結果の一覧から選ぶ（追加）。
    Choosing,
    /// 確認。
    Confirming,
    /// 送信中の要求の世代。
    Sending(u64),
    /// 結果不明か実施済みで、書込みの結果の文。`Esc` で閉じるだけ。
    Done(String),
}

/// 添付のタブの削除（`x`）のポップアップ。添付のタブのポップアップの上に重ね、開いている間はキーを受け取る。
#[derive(Debug, Clone)]
pub struct AttachmentDelete {
    /// 開いている課題（添付の付いている課題）のキー。
    pub key: String,
    /// 消す添付。確認の間に一覧が取り直されても変わらない。
    pub attachment: Attachment,
    pub stage: AttachmentDeleteStage,
}

/// 添付の削除のポップアップの段階。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachmentDeleteStage {
    /// 確認。
    Confirming,
    /// 送信中の要求の世代。
    Sending(u64),
    /// 結果不明か実施済みで、書込みの結果の文。`Esc` で閉じるだけ。
    Done(String),
}

/// 関連課題の追加の相手の探し方。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelatedLookup {
    /// 課題キーの形の入力。`GET /issues/:key` で直接取得する（結果は 1 件）。
    Key(String),
    /// それ以外。キーワードで全プロジェクトを検索する（`RELATED_SEARCH_COUNT` 件）。
    Search(IssueQuery),
}

/// キーのヘルプのポップアップ（`?`）。開いている間、キーはポップアップが受け取る。
/// `Enter` でポップアップを閉じ、選んだ行のキーを本体の `on_key` に渡す。
/// 出す表は今のフォーカスで決まる（開いている間にフォーカスが変わればその表）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpPopup {
    /// 選択中の行。表が短くなると表の長さを超えうるので、使うときに最後の行で抑える。
    pub cursor: usize,
}

/// ヘルプに出す行（描画と実行が同じ行の列を使う）。課題一覧の画面は一覧のキー、詳細の画面は共通のキーと
/// 今のフォーカスのキー。空になることはない。
pub fn help_keys(focus: Focus) -> Vec<HelpKey> {
    match focus {
        Focus::Projects | Focus::Issues => ISSUE_LIST_HELP.to_vec(),
        Focus::Detail => [DETAIL_COMMON_HELP, DETAIL_FOCUS_HELP].concat(),
        Focus::Comments => [DETAIL_COMMON_HELP, COMMENTS_FOCUS_HELP].concat(),
    }
}

/// ヘルプの1行。`Enter` で `code` と `modifiers` のキーを実行する。`key` は表示（括弧の中は同じ操作の別名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpKey {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
    pub key: &'static str,
    pub description: &'static str,
}

const fn help_key(code: KeyCode, key: &'static str, description: &'static str) -> HelpKey {
    HelpKey {
        code,
        modifiers: KeyModifiers::NONE,
        key,
        description,
    }
}

const CTRL_C_HELP: HelpKey = HelpKey {
    code: KeyCode::Char('c'),
    modifiers: KeyModifiers::CONTROL,
    key: "Ctrl+C",
    description: "終了する",
};

const CTRL_P_HELP: HelpKey = HelpKey {
    code: KeyCode::Char('p'),
    modifiers: KeyModifiers::CONTROL,
    key: "Ctrl+P",
    description: "プロジェクトのポップアップを開く",
};

/// 課題一覧の画面のヘルプ。README のキー表と内容を合わせる。
pub const ISSUE_LIST_HELP: &[HelpKey] = &[
    help_key(KeyCode::PageDown, "PageDown（J）", "見えている行数ぶん下へ"),
    help_key(KeyCode::PageUp, "PageUp（K）", "見えている行数ぶん上へ"),
    help_key(KeyCode::Home, "Home（g）", "ページの先頭の行へ"),
    help_key(KeyCode::End, "End（G）", "ページの末尾の行へ"),
    help_key(KeyCode::Right, "→（n）", "次のページへ"),
    help_key(KeyCode::Left, "←（p）", "前のページへ"),
    help_key(KeyCode::Char('N'), "N", "最後のページへ"),
    help_key(KeyCode::Char('P'), "P", "最初のページへ"),
    help_key(KeyCode::Enter, "Enter", "選択中の課題の詳細の画面へ"),
    help_key(KeyCode::Char(']'), "]", "右端の2列を次の組に切り替える"),
    help_key(KeyCode::Char('['), "[", "右端の2列を前の組に切り替える"),
    CTRL_P_HELP,
    help_key(KeyCode::Char('/'), "/", "検索のダイアログを開く"),
    help_key(KeyCode::Char('c'), "c", "課題の作成のフォームを開く"),
    help_key(
        KeyCode::Char('u'),
        "u",
        "選択中の課題の更新のフォームを開く",
    ),
    help_key(KeyCode::Char('a'), "a", "選択中の課題にコメントを追加する"),
    help_key(KeyCode::Char('r'), "r", "表示中のページと件数を取得し直す"),
    help_key(KeyCode::Char('o'), "o", "選択中の課題をブラウザで開く"),
    help_key(KeyCode::Char('y'), "y", "選択中の課題のキーをコピーする"),
    help_key(
        KeyCode::Char('Y'),
        "Y",
        "選択中の課題のキーと件名をコピーする",
    ),
    help_key(
        KeyCode::Char('s'),
        "s",
        "共通設定のファイルを editor で開く",
    ),
    help_key(KeyCode::Char('q'), "q", "終了する"),
    CTRL_C_HELP,
];

/// 詳細の画面の、詳細とコメントのフォーカスで共通のキーのヘルプ。
pub const DETAIL_COMMON_HELP: &[HelpKey] = &[
    help_key(
        KeyCode::Tab,
        "Tab",
        "詳細とコメントのフォーカスを切り替える",
    ),
    HelpKey {
        code: KeyCode::BackTab,
        modifiers: KeyModifiers::SHIFT,
        key: "Shift+Tab",
        description: "詳細とコメントのフォーカスを切り替える",
    },
    help_key(
        KeyCode::Char('l'),
        "l",
        "リンク・親子・関連・添付のポップアップを開く",
    ),
    help_key(
        KeyCode::Char('t'),
        "t",
        "課題の本文のチェック項目のポップアップを開く",
    ),
    help_key(
        KeyCode::Backspace,
        "Backspace",
        "リンクからたどる前の課題へ戻る",
    ),
    help_key(KeyCode::Esc, "Esc", "課題一覧の画面へ戻る"),
    CTRL_P_HELP,
    help_key(KeyCode::Char('/'), "/", "検索のダイアログを開く"),
    help_key(KeyCode::Char('c'), "c", "課題の作成のフォームを開く"),
    help_key(
        KeyCode::Char('u'),
        "u",
        "開いている課題の更新のフォームを開く",
    ),
    help_key(
        KeyCode::Char('a'),
        "a",
        "開いている課題にコメントを追加する",
    ),
    help_key(KeyCode::Char('r'), "r", "フォーカスのある側を取得し直す"),
    help_key(KeyCode::Char('o'), "o", "開いている課題をブラウザで開く"),
    help_key(KeyCode::Char('y'), "y", "開いている課題のキーをコピーする"),
    help_key(
        KeyCode::Char('Y'),
        "Y",
        "開いている課題のキーと件名をコピーする",
    ),
    help_key(
        KeyCode::Char('s'),
        "s",
        "共通設定のファイルを editor で開く",
    ),
    help_key(KeyCode::Char('q'), "q", "終了する"),
    CTRL_C_HELP,
];

/// 詳細の画面の、詳細のフォーカスだけのキーのヘルプ。
pub const DETAIL_FOCUS_HELP: &[HelpKey] = &[
    help_key(KeyCode::PageUp, "PageUp（K）", "10行上へスクロールする"),
    help_key(KeyCode::PageDown, "PageDown（J）", "10行下へスクロールする"),
    help_key(KeyCode::Home, "Home（g）", "本文の一番上へ"),
    help_key(KeyCode::End, "End（G）", "本文の一番下へ"),
];

/// 詳細の画面の、コメントのフォーカスだけのキーのヘルプ。
pub const COMMENTS_FOCUS_HELP: &[HelpKey] = &[
    help_key(KeyCode::PageUp, "PageUp（K）", "10行上へスクロールする"),
    help_key(KeyCode::PageDown, "PageDown（J）", "10行下へスクロールする"),
    help_key(KeyCode::Home, "Home（g）", "コメントの一番上へ"),
    help_key(KeyCode::End, "End（G）", "コメントの一番下へ"),
    help_key(KeyCode::Left, "←（p）", "ひとつ古いコメントへ"),
    help_key(KeyCode::Right, "→（n）", "ひとつ新しいコメントへ"),
    help_key(KeyCode::Char('P'), "P", "最古のコメントへ"),
    help_key(KeyCode::Char('N'), "N", "最新のコメントへ"),
    help_key(
        KeyCode::Char('e'),
        "e",
        "表示中の自分のコメントの本文を編集する",
    ),
];

/// リンクから課題をたどる（`Backspace` で戻るときも）詳細の要求。取得が成功してから、開いている課題と履歴を変える。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Follow {
    pub target: DetailTarget,
    /// `Backspace` で履歴の1つ前へ戻る要求か。
    pub back: bool,
}

/// 課題の詳細の要求の対象。`generation` は要求のたびに新しくなる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailTarget {
    pub generation: u64,
    pub key: String,
}

/// 課題の詳細のパネル。詳細の画面で開いている課題の詳細を出す。
#[derive(Debug, Default)]
pub struct DetailPanel {
    /// 表示中の詳細。
    pub shown: Option<IssueDetail>,
    /// 送信中の要求。
    pub pending: Option<DetailTarget>,
    /// 本文の表示を始める行。
    pub scroll: u16,
    /// 描画で分かった、スクロールの上限。
    max_scroll: u16,
    /// 表示中の課題の親課題・子課題・関連課題。詳細の応答が届くたびに取り直す。
    pub relations: IssueRelations,
    /// 送信中の親課題・子課題・関連課題の要求。
    relations_pending: Option<DetailTarget>,
    /// 親子のタブの家系。親子のタブを初めて出したときに取得し、詳細の応答が届くたびに捨てる（`None` は未要求）。
    pub family: Option<Fetched<Family>>,
    /// 送信中の家系の残りの要求。
    family_pending: Option<DetailTarget>,
}

/// 詳細とは別に取得する値の状態。属性の表は取得中と失敗を空欄にする（失敗してもエラーを出さない）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Fetched<T> {
    #[default]
    Loading,
    Failed,
    Loaded(T),
}

/// 開いている課題の親課題（親がなければ `None`）、直下の子（`expand[]=childIssueSummary` 付き）、関連課題。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IssueRelations {
    pub parent: Fetched<Option<IssueRow>>,
    pub children: Fetched<Vec<IssueRow>>,
    pub related: Fetched<Vec<IssueRow>>,
}

/// 家系の残り（詳細を開いたときの取得にないもの）の要求。孫を開いているときは最上位と兄弟の階層、子を開いているときは
/// 兄弟、最上位を開いているときは孫だけ。兄弟の階層を取るときは、その中で子を持つものの孫も取る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyFetch {
    /// 最上位の ID（`GET /issues/:id`）。孫を開いているときだけ。
    pub top_id: Option<u64>,
    /// 子の階層（最上位の子）を取る最上位の ID。子か孫を開いているときだけ。
    pub children_of: Option<u64>,
    /// 孫を取る子の ID（`children_of` がないとき。あれば取った子の階層から決める）。
    pub grandchildren_of: Vec<u64>,
}

/// 家系の残りの応答。要求しなかったものは `None`（孫は空）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyIssues {
    pub top: Option<IssueRow>,
    pub children: Option<Vec<IssueRow>>,
    /// 子の階層の課題の子をまとめたもの（`parentIssueId` で親ごとに分ける）。
    pub grandchildren: Vec<IssueRow>,
}

/// `children` のうち子を持つもの（`childIssueSummary.total` が 1 以上）の ID。家系の孫の要求に使う。
pub fn parents_of_grandchildren(children: &[IssueRow]) -> Vec<u64> {
    children
        .iter()
        .filter(|c| c.child_issue_summary.is_some_and(|s| s.total > 0))
        .map(|c| c.id)
        .collect()
}

/// コメントの要求の対象。`generation` は要求のたびに新しくなる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentsTarget {
    pub generation: u64,
    pub key: String,
}

/// コメントの取り方。`minId` と `maxId` は境界の ID 自体を含まない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentFetch {
    /// 最新のページ（`order=desc`）。
    Newest,
    /// 最古のページ（`order=asc`）。
    Oldest,
    /// この ID より古いページ（`order=desc&maxId=`）。
    OlderThan(u64),
    /// この ID より新しいページ（`order=asc&minId=`）。
    NewerThan(u64),
}

/// コメントの1件。日時は API の値のまま。本文が null なら空文字。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub id: u64,
    pub author: String,
    /// 作成者のユーザー ID（`createdUser.id`）。自分のコメントかの判定に使う。
    pub author_id: Option<u64>,
    pub created: String,
    pub content: String,
    pub changes: Vec<CommentChange>,
}

/// コメントの変更履歴の1項目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommentChange {
    /// 項目名と前後の値。
    Field {
        field: String,
        original: String,
        new: String,
    },
    /// 課題の本文（`description`）の変更。取得したときに一度だけ計算した、行単位の差分。
    Description(Vec<DiffLine>),
}

/// 行単位の差分の1行。`text` は末尾の改行を除いた行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub tag: ChangeTag,
    pub text: String,
}

/// 取得したコメントの、ID 順に連続した窓。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentWindow {
    /// 課題のキー。
    pub key: String,
    /// ID の昇順（古い順）。
    pub comments: Vec<Comment>,
    /// 表示中のコメントの位置。
    pub index: usize,
    /// 最古のコメントが窓にある。
    pub has_oldest: bool,
    /// 最新のコメントが窓にある（取得した時点で）。
    pub has_newest: bool,
    /// 課題のコメントの件数（最後に取得した時点で）。
    pub total: u64,
}

impl CommentWindow {
    pub fn current(&self) -> Option<&Comment> {
        self.comments.get(self.index)
    }

    /// 表示中のコメントが古い方から何件目か（1 始まり）と、全体の件数。
    /// 窓は最古か最新のどちらかを必ず含むので、その端から数える。
    pub fn position(&self) -> (u64, u64) {
        let index = self.index as u64;
        let len = self.comments.len() as u64;
        let position = if self.has_oldest {
            index + 1
        } else {
            // 最新から数える。件数を取った後に増減していても、1 未満にはしない。
            self.total.saturating_sub(len - 1 - index).max(1)
        };
        (position, self.total.max(position))
    }
}

/// 取得したコメントの1ページと、課題のコメントの件数。`comments` は要求の `order` のまま。
/// `total` は件数も取得したときだけある（ないときは窓の件数を保つ）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentPage {
    pub comments: Vec<Comment>,
    pub total: Option<u64>,
}

/// 送信中のコメントの要求。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentsPending {
    pub target: CommentsTarget,
    pub fetch: CommentFetch,
}

/// コメントのパネル。詳細の画面で開いている課題のコメントを、1件ずつ出す。
#[derive(Debug, Default)]
pub struct CommentsPanel {
    /// 表示中の窓。
    pub shown: Option<CommentWindow>,
    /// 送信中の要求。
    pub pending: Option<CommentsPending>,
    /// 表示中のコメントの表示を始める行。
    pub scroll: u16,
    /// 描画で分かった、スクロールの上限。
    max_scroll: u16,
}

impl CommentsPanel {
    /// 届いたページを、取り方に合わせて窓へ入れる。`page` は要求の `order` のまま。
    /// 取得した件数が要求より少なければ、その方向の端に達したと記録する。
    fn apply(
        &mut self,
        pending: CommentsPending,
        CommentPage {
            comments: mut page,
            total,
        }: CommentPage,
    ) {
        let reached_end = page.len() < COMMENTS_PAGE_SIZE as usize;
        let key = pending.target.key;
        // 件数を取得しなかった移動では、前の窓の件数を使う。
        let total = total
            .or_else(|| self.shown.as_ref().map(|w| w.total))
            .unwrap_or(0);
        let window = match (pending.fetch, self.shown.take()) {
            (CommentFetch::OlderThan(_), Some(mut window)) if window.key == key => {
                page.reverse();
                let added = page.len();
                page.append(&mut window.comments);
                window.comments = page;
                window.has_oldest = reached_end;
                window.total = total;
                // 窓の最古から、ひとつ古いコメントへ移る。
                window.index = added.saturating_sub(1);
                window
            }
            (CommentFetch::NewerThan(_), Some(mut window)) if window.key == key => {
                let last = window.comments.len();
                window.comments.append(&mut page);
                window.has_newest = reached_end;
                window.total = total;
                // 窓の最新から、ひとつ新しいコメントへ移る。
                window.index = last.min(window.comments.len().saturating_sub(1));
                window
            }
            (CommentFetch::Oldest, _) => CommentWindow {
                key,
                comments: page,
                index: 0,
                has_oldest: true,
                has_newest: reached_end,
                total,
            },
            // 最新のページ。窓を置き換える（古い方、新しい方の取得で窓がないときも）。
            _ => {
                page.reverse();
                CommentWindow {
                    key,
                    index: page.len().saturating_sub(1),
                    comments: page,
                    has_oldest: reached_end,
                    has_newest: true,
                    total,
                }
            }
        };
        self.shown = Some(window);
        self.scroll = 0;
    }
}

/// 取得した1ページ。`total` は件数も取得したときだけある。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuePage {
    pub issues: Vec<IssueRow>,
    pub total: Option<u64>,
}

/// 課題一覧の要求の対象。`generation` はプロジェクトの切替と再取得のたびに新しくなる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IssueTarget {
    pub generation: u64,
    pub page: u64,
}

/// キー入力か通信の結果。通信の結果は、要求に付けた対象をそのまま持って返る。
#[derive(Debug)]
pub enum Msg {
    Key(KeyEvent),
    /// 貼付け（bracketed paste）の文字列。
    Paste(String),
    ProjectsLoaded {
        generation: u64,
        result: Result<(String, Vec<Project>), String>,
    },
    ProjectResolved {
        generation: u64,
        result: Result<Resolved, String>,
    },
    IssuesLoaded {
        target: IssueTarget,
        result: Result<IssuePage, String>,
    },
    IssueDetailLoaded {
        target: DetailTarget,
        result: Result<IssueDetail, String>,
    },
    /// 親課題・子課題・関連課題。項目ごとに成功か失敗。
    IssueRelationsLoaded {
        target: DetailTarget,
        relations: IssueRelations,
    },
    /// 家系の残り。失敗は親子のタブの「取得できませんでした」（エラーは出さない）。
    IssueFamilyLoaded {
        target: DetailTarget,
        result: Result<FamilyIssues, String>,
    },
    /// コメントの1ページと件数。コメントは API の順（要求の `order`）のまま。
    CommentsLoaded {
        target: CommentsTarget,
        result: Result<CommentPage, String>,
    },
    /// ブラウザで開く操作の結果。
    BrowserOpened {
        result: Result<(), String>,
    },
    /// クリップボードへのコピーの結果。成功ならコピーしたテキスト。
    Copied {
        result: Result<String, String>,
    },
    /// 添付の保存の結果。成功なら保存したファイルのパス。
    AttachmentDownloaded {
        result: Result<std::path::PathBuf, String>,
    },
    /// 描画で分かった、詳細のパネルのスクロールの上限。
    DetailScrollLimit {
        max: u16,
    },
    /// 描画で分かった、詳細の本文の幅。違えば本文の画像を作り直す。
    DetailBodyWidth {
        width: u16,
    },
    /// 描画で描いた（見える位置にあった）本文の画像（`BodyImages::ready` のキー）。
    BodyImagesDrawn {
        images: Vec<(u64, u16)>,
    },
    /// 本文の画像の取得・decode・縮小・変換の結果。失敗は文字のまま（エラーを出さない）。
    BodyImageLoaded {
        key: String,
        id: u64,
        width: u16,
        result: Result<BodyImage, String>,
    },
    /// 描画で分かった、コメントのパネルのスクロールの上限。
    CommentsScrollLimit {
        max: u16,
    },
    /// 描画で分かった、課題一覧に見えている行数。
    IssueListRows {
        rows: u16,
    },
    /// 描画で分かった、課題一覧の幅（`]` `[` でずらす組の数が決まる）。
    IssueListWidth {
        width: u16,
    },
    SearchCandidatesLoaded {
        generation: u64,
        result: Result<Candidates, String>,
    },
    /// 作成のフォームの候補と初期値。
    CreateOptionsLoaded {
        generation: u64,
        result: Result<CreateOptions, String>,
    },
    /// 更新のフォームの候補と、課題の現在の値。
    UpdateOptionsLoaded {
        generation: u64,
        result: Result<UpdateOptions, String>,
    },
    /// 添付の入力欄のファイルの検査の結果。1 件でも使えなければ理由。
    AttachmentsChecked {
        generation: u64,
        result: Result<Vec<LocalFile>, String>,
    },
    /// editor の結果。成功なら編集後の本文。
    EditorClosed {
        result: Result<String, String>,
    },
    /// 課題の作成の結果。成功なら作成した課題のキー。
    IssueCreated {
        generation: u64,
        result: Result<String, WriteFailure>,
    },
    /// 課題の更新の結果。成功なら更新した課題のキー。
    IssueUpdated {
        generation: u64,
        result: Result<String, WriteFailure>,
    },
    /// コメントの追加（本文だけ）か編集の結果。成功なら課題のキー。
    CommentWritten {
        generation: u64,
        result: Result<String, WriteFailure>,
    },
    /// 関連課題の追加の相手の候補。
    RelatedCandidatesLoaded {
        generation: u64,
        result: Result<Vec<IssueRow>, String>,
    },
    /// 関連課題の追加か解除の結果。
    RelatedIssueWritten {
        generation: u64,
        result: Result<(), WriteFailure>,
    },
    /// 添付の削除の結果。
    AttachmentDeleted {
        generation: u64,
        result: Result<(), WriteFailure>,
    },
    /// 認証ユーザー（自分）の ID。自分のコメントかの判定に使う。
    MyselfLoaded {
        result: Result<u64, String>,
    },
    /// 設定ファイルの editor の結果。
    ConfigEditorClosed {
        result: Result<(), String>,
    },
    /// 状態ファイルへの最後のプロジェクトの保存の結果。
    LastProjectSaved {
        result: Result<(), String>,
    },
}

/// 実行する通信。結果は対応する `Msg` で返す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// スペース名とプロジェクト一覧。
    FetchProjects { generation: u64 },
    /// プロジェクト（キーか ID）の ID と、状態の名前の ID を得る。
    ResolveProject {
        generation: u64,
        project: String,
        status_names: Vec<String>,
    },
    /// 課題一覧の1ページ。`with_count` なら件数も取得する。
    FetchIssues {
        target: IssueTarget,
        query: IssueQuery,
        with_count: bool,
    },
    /// 検索のダイアログの候補（状態、ユーザー、マイルストーン、自分）。
    FetchSearchCandidates { generation: u64, project_id: u64 },
    /// 課題の詳細。
    FetchIssueDetail { target: DetailTarget },
    /// 課題 `target.key`（ID `issue_id`）の直下の子と関連課題、`parent_issue_id` があれば親課題。結果は
    /// `Msg::IssueRelationsLoaded`。
    FetchIssueRelations {
        target: DetailTarget,
        issue_id: u64,
        parent_issue_id: Option<u64>,
    },
    /// 課題 `target.key` の家系の残り。結果は `Msg::IssueFamilyLoaded`。
    FetchIssueFamily {
        target: DetailTarget,
        fetch: FamilyFetch,
    },
    /// 課題のコメントの1ページ（`COMMENTS_PAGE_SIZE` 件）。`with_count` なら件数も取得する。
    FetchComments {
        target: CommentsTarget,
        fetch: CommentFetch,
        with_count: bool,
    },
    /// 課題をブラウザで開く。通信ではないが、終了を待つので thread で行う。
    OpenInBrowser { key: String },
    /// 本文のリンクの URL をブラウザで開く。`OpenInBrowser` と同じく thread で行い、結果は `Msg::BrowserOpened`。
    OpenUrl { url: String },
    /// 課題のキー（`summary` があれば件名も）をクリップボードに書く。`OpenInBrowser` と同じく thread で行い、
    /// 結果は `Msg::Copied`。
    CopyIssue {
        key: String,
        summary: Option<String>,
    },
    /// `text` をテキストだけでクリップボードに書く。`CopyIssue` と同じく thread で行い、結果は `Msg::Copied`。
    CopyText { text: String },
    /// 課題 `key` の添付 `id` を `$HOME/Downloads` に保存する（`GET /issues/:key/attachments/:id` を1回）。
    /// 結果は `Msg::AttachmentDownloaded`。
    DownloadAttachment { key: String, id: u64, name: String },
    /// 課題 `key` の添付 `id` を本文の幅 `width` に合わせた画像にする（`GET /issues/:key/attachments/:id` の取得と
    /// decode は、`bin/bl.rs` が decode 済みの画像を持っていなければ）。結果は `Msg::BodyImageLoaded`。
    LoadBodyImage { key: String, id: u64, width: u16 },
    /// 作成のフォームの候補（種別、優先度、ユーザー、マイルストーン、自分）と、`issue.create` の名前の解決。
    FetchCreateOptions {
        generation: u64,
        project_id: u64,
        defaults: IssueCreateSettings,
    },
    /// 本文を editor で編集する。通信の thread ではなく main loop で、端末を渡して行う。
    OpenEditor { text: String },
    /// 添付の入力欄の `input` が指すファイルを確かめる。通信はしないが、ファイルを読むので thread で行う。
    /// 結果は `Msg::AttachmentsChecked`。
    CheckAttachments { generation: u64, input: String },
    /// 課題の作成（`POST /issues` を1回）。自動で再送しない。`attachments` は先に順に送り、1 つでも失敗したら
    /// 残りも課題も送らない（更新とコメントの追加も同じ）。
    CreateIssue {
        generation: u64,
        issue: NewIssue,
        attachments: Vec<Upload>,
    },
    /// 更新のフォームの候補（種別、優先度、状態、完了理由、ユーザー、マイルストーン、自分）と、課題の現在の値と
    /// 添付の名前（`GET /issues/:key`）、書式（`GET /projects/:id`）。候補はその課題のプロジェクトから取る。課題の検索 API は使わない。
    FetchUpdateOptions { generation: u64, key: String },
    /// 課題の更新（`PATCH /issues/:key` を1回、`update_form` の form）。自動で再送しない。
    /// 変更つきと、本文のない添付だけのコメントの追加もこれで送る（本文は `comment`）。
    UpdateIssue {
        generation: u64,
        key: String,
        form: Vec<(&'static str, String)>,
        attachments: Vec<Upload>,
    },
    /// 本文と添付だけのコメントの追加（`POST /issues/:key/comments` を1回、`content`）。自動で再送しない。
    AddComment {
        generation: u64,
        key: String,
        content: String,
        attachments: Vec<Upload>,
    },
    /// コメントの本文の編集（`PATCH /issues/:key/comments/:id` を1回、`content`）。自動で再送しない。
    UpdateComment {
        generation: u64,
        key: String,
        comment_id: u64,
        content: String,
    },
    /// 関連課題の追加の相手の候補を探す。結果は `Msg::RelatedCandidatesLoaded`。
    FindRelatedCandidates {
        generation: u64,
        lookup: RelatedLookup,
    },
    /// 関連課題の追加（`POST /issues/:key/relatedIssues` を1回、`targetIssueId`）。自動で再送しない。
    AddRelatedIssue {
        generation: u64,
        key: String,
        target_id: u64,
    },
    /// 関連課題の解除（`DELETE /issues/:key/relatedIssues/:target_id` を1回）。自動で再送しない。
    RemoveRelatedIssue {
        generation: u64,
        key: String,
        target_id: u64,
    },
    /// 添付の削除（`DELETE /issues/:key/attachments/:attachment_id` を1回）。自動で再送しない。
    DeleteAttachment {
        generation: u64,
        key: String,
        attachment_id: u64,
    },
    /// 認証ユーザー（`GET /users/myself`）の ID。
    FetchMyself,
    /// 共通設定のファイルを editor で直接開く。`OpenEditor` と同じく main loop で行う。
    OpenConfigEditor,
    /// ポップアップで選び、名前の解決に成功したプロジェクトのキーを、profile の最後のプロジェクトとして状態ファイルに書く。
    SaveLastProject { key: String },
}

/// フォーカス。`Projects` はプロジェクトのポップアップ（開いた画面に重ねる。課題一覧の画面か詳細の画面）、`Issues` は課題一覧の画面、
/// `Detail` と `Comments` は詳細の画面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Projects,
    Issues,
    Detail,
    Comments,
}

impl Focus {
    /// 詳細の画面か。
    pub fn on_detail_screen(self) -> bool {
        matches!(self, Focus::Detail | Focus::Comments)
    }
}

/// 取得した1ページと、その中の選択位置と表示の先頭の行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub issues: Vec<IssueRow>,
    pub selected: usize,
    pub offset: usize,
}

impl Page {
    /// 選択を `rows` 行（見えている行数）の中に入れる。選択が見えている間は先頭を動かさない。
    /// `rows` が 0（まだ描画していない）なら何もしない。
    fn keep_selected_visible(&mut self, rows: usize) {
        if rows == 0 {
            return;
        }
        // 見えている行より下が空かないように抑える（端末を大きくしたとき）。
        self.offset = self.offset.min(self.issues.len().saturating_sub(rows));
        if self.selected < self.offset {
            self.offset = self.selected;
        } else if self.selected >= self.offset + rows {
            self.offset = self.selected + 1 - rows;
        }
    }
}

/// 送信中の課題一覧の要求。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pending {
    pub target: IssueTarget,
    /// 再取得か。成功したら保持したページを捨てる。
    pub refresh: bool,
}

/// 選んだプロジェクトの課題一覧。
#[derive(Debug)]
pub struct IssueList {
    /// 選んだときのプロジェクトの指定（キーか ID）。
    pub project: String,
    /// どこから開いたか。ポップアップで選んだときだけ、名前の解決の成功で状態ファイルに保存する。
    pub origin: ProjectOrigin,
    pub resolved: Option<Resolved>,
    /// 現在の検索条件。名前の解決で、作業ディレクトリの状態を初期値にする。
    pub conditions: SearchConditions,
    /// 表示中のページの世代。
    generation: u64,
    /// 訪問済みのページ。
    pub pages: BTreeMap<u64, Page>,
    pub page: u64,
    pub total: Option<u64>,
    pub pending: Option<Pending>,
}

impl IssueList {
    pub fn current(&self) -> Option<&Page> {
        self.pages.get(&self.page)
    }

    /// ページ数。件数が分からなければ `None`。
    pub fn page_count(&self) -> Option<u64> {
        self.total.map(|t| t.div_ceil(u64::from(PAGE_SIZE)).max(1))
    }

    /// 現在の検索条件の query。名前の解決の前は `None`。
    fn query(&self) -> Option<IssueQuery> {
        let resolved = self.resolved.as_ref()?;
        Some(self.conditions.query(resolved))
    }
}

/// 課題一覧のプロジェクトをどこから開いたか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectOrigin {
    /// 作業ディレクトリの設定 `project`。
    Workdir,
    /// 状態ファイルの、最後にポップアップで選んだプロジェクト。
    Remembered,
    /// ポップアップ。
    Popup,
}

/// 起動時に開くプロジェクト。`startup_project` で決める。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Startup {
    /// 作業ディレクトリの設定 `project`。
    Workdir(String),
    /// 状態ファイルの、最後にポップアップで選んだプロジェクト。
    Remembered(String),
    /// ポップアップから始める。`notice` は状態ファイルを読めなかったときの知らせ。
    Popup { notice: Option<String> },
}

/// 起動時のプロジェクトを決める。作業ディレクトリの `project` → 最後に選んだプロジェクト（`remembered`、
/// 状態ファイルを読んだ結果）→ ポップアップの順。
pub fn startup_project(
    workdir: Option<String>,
    remembered: Result<Option<String>, String>,
) -> Startup {
    if let Some(project) = workdir {
        return Startup::Workdir(project);
    }
    match remembered {
        Ok(Some(project)) => Startup::Remembered(project),
        Ok(None) => Startup::Popup { notice: None },
        Err(message) => Startup::Popup {
            notice: Some(message),
        },
    }
}

#[derive(Debug)]
pub struct State {
    pub space_name: Option<String>,
    pub projects: Vec<Project>,
    /// ポップアップの検索の欄。`projects` を名前かキーの部分一致で絞り込む。
    pub project_filter: Input,
    /// 絞り込んだ一覧（`filtered_projects`）での選択位置。
    pub project_cursor: usize,
    pub projects_pending: Option<u64>,
    /// 詳細の画面から開いたプロジェクトのポップアップの、開く前のフォーカス（`Detail` か `Comments`）。
    /// 課題一覧の画面から開いたときは `None`。
    pub projects_return: Option<Focus>,
    pub focus: Focus,
    pub issue_list: Option<IssueList>,
    /// 課題一覧の右端の2列の組。ページの移動、検索、再取得、プロジェクトの切替でも保つ（保存はしない）。
    pub list_columns: ListColumns,
    /// 課題一覧に見えている行数（描画で分かる。課題一覧を描かない間は前の値）。
    pub issue_list_rows: u16,
    /// 課題一覧の幅（描画で分かる。課題一覧を描かない間は前の値）。
    pub issue_list_width: u16,
    /// 詳細の画面で開いている課題のキー（一覧から開いた課題か、リンクからたどった課題）。詳細の画面の操作はこの課題を対象にする。
    pub opened: Option<String>,
    /// リンクからたどる前に開いていた課題のキー（古い順）。先頭が一覧から開いた課題。`Esc`、検索の実行、プロジェクトの切替で捨てる。
    pub history: Vec<String>,
    /// 送信中の、課題をたどる詳細の要求。
    pub follow: Option<Follow>,
    /// 開いている `l` のポップアップ。
    pub links: Option<LinkPopup>,
    /// `l` のポップアップで最後に見ていたタブ。次に開くときこのタブから出す（起動中だけ覚える）。
    pub link_tab: LinkTab,
    /// 子課題の追加の後、次に家系が届いたときに親子のタブのカーソルを置く行のキー。家系が届いたら捨てる。
    family_cursor_key: Option<String>,
    /// 開いている関連課題の追加・解除のポップアップ（関連のタブの上）。
    pub related_edit: Option<RelatedEdit>,
    /// 開いている添付の削除のポップアップ（添付のタブの上）。
    pub attachment_delete: Option<AttachmentDelete>,
    /// 開いているチェックリストのポップアップ。
    pub checklist: Option<ChecklistPopup>,
    /// 開いているキーのヘルプのポップアップ。
    pub help: Option<HelpPopup>,
    /// 本文の中の画像。
    pub images: BodyImages,
    /// スペースの URL（profile の `spaceUrl`）。同じスペースの課題の URL を課題として開くために使う。
    space_url: String,
    pub detail: DetailPanel,
    pub comments: CommentsPanel,
    /// 開いている検索のダイアログ。開いている間、キーはダイアログが受け取る。
    pub search: Option<SearchDialog>,
    /// 開いている作成か更新のフォーム。開いている間、キーはフォームが受け取る。
    pub create: Option<CreateForm>,
    /// 作業ディレクトリの設定 `issue.list.status`。
    status_names: Vec<String>,
    /// 作業ディレクトリの設定 `issue.create`。作成のフォームの初期値だけに使う。
    create_defaults: IssueCreateSettings,
    /// 認証ユーザー（自分）の ID。起動時に取得する。
    myself_id: Option<u64>,
    pub error: Option<String>,
    /// 下の行に出す案内（エラーではない）。次のキーで消す。
    pub notice: Option<String>,
    pub quit: bool,
    next_generation: u64,
}

impl State {
    /// 起動時の状態と、最初に実行する通信。`startup` がプロジェクトなら、そのプロジェクトを選択済みにして
    /// 課題一覧を取得する。ポップアップなら、状態ファイルの知らせを最下行に出す。
    pub fn new(
        startup: Startup,
        status_names: Vec<String>,
        create_defaults: IssueCreateSettings,
        space_url: String,
    ) -> (State, Vec<Effect>) {
        let mut state = State {
            space_name: None,
            projects: Vec::new(),
            project_filter: Input::default(),
            project_cursor: 0,
            projects_pending: None,
            projects_return: None,
            focus: Focus::Projects,
            issue_list: None,
            list_columns: ListColumns::default(),
            issue_list_rows: 0,
            issue_list_width: 0,
            opened: None,
            history: Vec::new(),
            follow: None,
            links: None,
            link_tab: LinkTab::default(),
            family_cursor_key: None,
            related_edit: None,
            attachment_delete: None,
            checklist: None,
            help: None,
            images: BodyImages::default(),
            space_url,
            detail: DetailPanel::default(),
            comments: CommentsPanel::default(),
            search: None,
            create: None,
            status_names,
            create_defaults,
            myself_id: None,
            error: None,
            notice: None,
            quit: false,
            next_generation: 0,
        };
        let mut effects = vec![state.fetch_projects(), Effect::FetchMyself];
        match startup {
            Startup::Workdir(project) => {
                effects.push(state.open_project(project, ProjectOrigin::Workdir))
            }
            Startup::Remembered(project) => {
                effects.push(state.open_project(project, ProjectOrigin::Remembered))
            }
            Startup::Popup { notice } => state.notice = notice,
        }
        (state, effects)
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Key(key) => self.on_key(key),
            Msg::Paste(text) => {
                self.on_paste(&text);
                Vec::new()
            }
            Msg::ProjectsLoaded { generation, result } => {
                if self.projects_pending != Some(generation) {
                    return Vec::new();
                }
                self.projects_pending = None;
                match result {
                    Ok((space_name, projects)) => {
                        // 課題一覧がないとき（起動時）は、覚えたプロジェクトを開けなかったエラーが先に届くことがあるので消さない。
                        if self.issue_list.is_some() {
                            self.error = None;
                        }
                        self.space_name = Some(space_name);
                        self.projects = projects;
                        let len = self.filtered_projects().len();
                        let clamped = self.project_cursor.min(len.saturating_sub(1));
                        // 入力があるときは、入力で先頭へ戻した選択を保つ。
                        self.project_cursor = if self.project_filter.value().is_empty() {
                            self.popup_project_index().unwrap_or(clamped)
                        } else {
                            clamped
                        };
                    }
                    Err(message) => self.error = Some(message),
                }
                Vec::new()
            }
            Msg::ProjectResolved { generation, result } => {
                let Some(list) = self.issue_list.as_mut() else {
                    return Vec::new();
                };
                let Some(pending) = list.pending else {
                    return Vec::new();
                };
                if pending.target.generation != generation || list.resolved.is_some() {
                    return Vec::new();
                }
                match result {
                    Ok(resolved) => {
                        // 作業ディレクトリの状態がなければ、Backlog の課題一覧と同じく「完了以外」。
                        list.conditions = SearchConditions {
                            status_ids: resolved.status_ids.clone(),
                            not_closed: resolved.status_ids.is_empty(),
                            ..SearchConditions::default()
                        };
                        let mut effects = vec![Effect::FetchIssues {
                            target: pending.target,
                            query: list.conditions.query(&resolved),
                            with_count: true,
                        }];
                        if list.origin == ProjectOrigin::Popup {
                            effects.push(Effect::SaveLastProject {
                                key: resolved.project.key.clone(),
                            });
                        }
                        list.resolved = Some(resolved);
                        effects
                    }
                    // 覚えたプロジェクトを開けなければ、起動時にプロジェクトがないときと同じくポップアップから選ぶ。
                    Err(message) if list.origin == ProjectOrigin::Remembered => {
                        self.error = Some(format!(
                            "最後に選んだプロジェクト {} を開けません: {message}",
                            list.project
                        ));
                        self.issue_list = None;
                        self.focus = Focus::Projects;
                        // ヘルプは本体の画面でだけ開くので、ポップアップに戻るときは閉じる。
                        self.help = None;
                        Vec::new()
                    }
                    Err(message) => {
                        list.pending = None;
                        self.error = Some(message);
                        Vec::new()
                    }
                }
            }
            Msg::IssuesLoaded { target, result } => {
                let detail_screen_shown = self.detail_screen_shown();
                let Some(list) = self.issue_list.as_mut() else {
                    return Vec::new();
                };
                // 要求の対象が送信中のものと違えば、古い応答として捨てる。
                let Some(pending) = list.pending.filter(|p| p.target == target) else {
                    return Vec::new();
                };
                list.pending = None;
                match result {
                    Ok(page) => {
                        // 再取得の成功で、保持したページを捨てる。失敗なら元の表示を保つ。
                        if pending.refresh {
                            list.pages.clear();
                            self.error = None;
                        }
                        list.generation = target.generation;
                        if page.total.is_some() {
                            list.total = page.total;
                        }
                        // 詳細の画面にいる間は、一覧から開いた課題（履歴の一番下。履歴が空なら開いている課題）の行を
                        // 選択したままにする（Esc で戻る位置）。
                        let selected = self
                            .history
                            .first()
                            .or(self.opened.as_ref())
                            .filter(|_| detail_screen_shown)
                            .and_then(|o| page.issues.iter().position(|i| &i.key == o))
                            .unwrap_or(0);
                        let mut page = Page {
                            issues: page.issues,
                            selected,
                            offset: 0,
                        };
                        page.keep_selected_visible(usize::from(self.issue_list_rows));
                        list.pages.insert(target.page, page);
                        list.page = target.page;
                    }
                    Err(message) => self.error = Some(message),
                }
                Vec::new()
            }
            Msg::IssueDetailLoaded { target, result } => {
                if self.follow.as_ref().is_some_and(|f| f.target == target) {
                    return self.on_followed(result);
                }
                // 要求の対象が送信中のものと違えば、古い応答として捨てる。
                if self.detail.pending.as_ref() != Some(&target) {
                    return Vec::new();
                }
                self.detail.pending = None;
                match result {
                    Ok(detail) => {
                        let mut effects = vec![self.fetch_relations(&detail)];
                        self.detail.shown = Some(detail);
                        effects.extend(self.load_body_images(true));
                        return effects;
                    }
                    // 失敗なら元の表示を保つ。
                    Err(message) => self.error = Some(message),
                }
                Vec::new()
            }
            Msg::IssueRelationsLoaded { target, relations } => {
                // 要求の対象が送信中のものと違えば（取り直した、別の課題を開いた）、古い応答として捨てる。
                if self.detail.relations_pending.as_ref() == Some(&target) {
                    self.detail.relations_pending = None;
                    self.detail.relations = relations;
                    // 親子のタブが先に出ていれば、ここで家系の残りを取る。
                    return self.fetch_family();
                }
                Vec::new()
            }
            Msg::IssueFamilyLoaded { target, result } => {
                // 要求の対象が送信中のものと違えば（取り直した、別の課題を開いた）、古い応答として捨てる。
                if self.detail.family_pending.as_ref() != Some(&target) {
                    return Vec::new();
                }
                self.detail.family_pending = None;
                let family = match result {
                    Ok(issues) => self.assemble_family(issues),
                    Err(_) => None,
                };
                self.set_family(family.map_or(Fetched::Failed, Fetched::Loaded));
                Vec::new()
            }
            Msg::CommentsLoaded { target, result } => {
                // 要求の対象が送信中のものと違えば、古い応答として捨てる。
                let Some(pending) = self
                    .comments
                    .pending
                    .take_if(|pending| pending.target == target)
                else {
                    return Vec::new();
                };
                match result {
                    Ok(page) => {
                        self.comments.apply(pending, page);
                        return self.load_comment_images();
                    }
                    // 失敗なら元の表示を保つ。
                    Err(message) => self.error = Some(message),
                }
                Vec::new()
            }
            Msg::BrowserOpened { result } => {
                if let Err(message) = result {
                    self.error = Some(message);
                }
                Vec::new()
            }
            Msg::Copied { result } => {
                match result {
                    Ok(text) => self.notice = Some(format!("コピーしました: {text}")),
                    Err(message) => self.error = Some(message),
                }
                Vec::new()
            }
            Msg::AttachmentDownloaded { result } => {
                match result {
                    Ok(path) => self.notice = Some(format!("保存しました: {}", path.display())),
                    Err(message) => self.error = Some(message),
                }
                Vec::new()
            }
            Msg::DetailScrollLimit { max } => {
                self.detail.max_scroll = max;
                self.detail.scroll = self.detail.scroll.min(max);
                Vec::new()
            }
            Msg::DetailBodyWidth { width } => {
                if width == self.images.width {
                    return Vec::new();
                }
                // 最初に幅が分かったら手元にないものを要求する（幅は描画で分かると 0 に戻らない）。
                let missing = self.images.width == 0;
                self.images.width = width;
                self.load_body_images(missing)
            }
            Msg::BodyImagesDrawn { images } => {
                for image in images {
                    if let Some(ready) = self.images.ready.get_mut(&image) {
                        ready.drawn = true;
                    }
                }
                Vec::new()
            }
            Msg::BodyImageLoaded {
                key,
                id,
                width,
                result,
            } => self.on_body_image_loaded(key, id, width, result),
            Msg::CommentsScrollLimit { max } => {
                self.comments.max_scroll = max;
                self.comments.scroll = self.comments.scroll.min(max);
                Vec::new()
            }
            Msg::IssueListWidth { width } => {
                self.issue_list_width = width;
                Vec::new()
            }
            Msg::IssueListRows { rows } => {
                self.issue_list_rows = rows;
                if let Some(page) = self.current_page_mut() {
                    page.keep_selected_visible(usize::from(rows));
                }
                Vec::new()
            }
            Msg::SearchCandidatesLoaded { generation, result } => {
                // ダイアログを閉じた後や、開き直した後に届いた応答は捨てる。
                let Some(dialog) = self
                    .search
                    .as_mut()
                    .filter(|d| d.pending == Some(generation))
                else {
                    return Vec::new();
                };
                dialog.pending = None;
                match result {
                    Ok(candidates) => dialog.candidates = Some(candidates),
                    Err(message) => dialog.error = Some(message),
                }
                Vec::new()
            }
            Msg::CreateOptionsLoaded { generation, result } => {
                // フォームを閉じた後や、開き直した後に届いた応答は捨てる。
                let Some(form) = self
                    .create
                    .as_mut()
                    .filter(|f| f.pending == Some(generation))
                else {
                    return Vec::new();
                };
                form.pending = None;
                match result {
                    Ok(options) => {
                        // 設定と自動の初期値は入力の変更と数えない。
                        form.issue_type_id = options.issue_type_id;
                        form.priority_id = options.priority_id;
                        form.assignee_id = options.assignee_id;
                        form.initial.issue_type_id = options.issue_type_id;
                        form.initial.priority_id = options.priority_id;
                        form.initial.assignee_id = options.assignee_id;
                        form.error = options.defaults_error;
                        form.candidates = Some(options.candidates);
                    }
                    Err(message) => form.error = Some(message),
                }
                Vec::new()
            }
            Msg::UpdateOptionsLoaded { generation, result } => {
                // フォームを閉じた後や、開き直した後に届いた応答は捨てる。
                let Some(form) = self
                    .create
                    .as_mut()
                    .filter(|f| f.pending == Some(generation))
                else {
                    return Vec::new();
                };
                form.pending = None;
                match result {
                    Ok(UpdateOptions {
                        candidates,
                        mut current,
                        markdown,
                        attachment_names,
                    }) => {
                        form.attachments.markdown = markdown;
                        form.attachments.existing_names = attachment_names;
                        current.milestone_ids.sort_unstable();
                        // コメントの追加では、本文の初期値は空（課題の本文ではない）。
                        if matches!(form.target, FormTarget::AddComment(_)) {
                            current.description.clear();
                        }
                        form.summary = Input::new(current.summary.clone());
                        form.start_date = Input::new(current.start_date.clone());
                        form.due_date = Input::new(current.due_date.clone());
                        form.description = current.description.clone();
                        form.issue_type_id = current.issue_type_id;
                        form.priority_id = current.priority_id;
                        form.status_id = current.status_id;
                        form.resolution_id = current.resolution_id;
                        form.assignee_id = current.assignee_id;
                        form.milestone_ids = current.milestone_ids.clone();
                        form.initial = current;
                        form.error = None;
                        form.candidates = Some(candidates);
                    }
                    Err(message) => form.error = Some(message),
                }
                Vec::new()
            }
            Msg::AttachmentsChecked { generation, result } => {
                // フォームを閉じた後や、入力をやめた後に届いた結果は捨てる。
                if let Some(form) = self
                    .create
                    .as_mut()
                    .filter(|f| f.attachments.checking == Some(generation))
                {
                    form.error = form.attachments.add(result).err();
                }
                Vec::new()
            }
            Msg::EditorClosed { result } => {
                let effects = self.rebuild_body_images();
                let Some(form) = self.create.as_mut() else {
                    return effects;
                };
                // 失敗なら元の本文と他の入力を保つ。
                match result {
                    // エラーは開くときに消してある。ここで消すと、editor の間に届いた候補の取得のエラーが見えないまま消える。
                    Ok(text) => form.description = text,
                    Err(message) => form.error = Some(message),
                }
                effects
            }
            Msg::IssueUpdated { generation, result }
                if self
                    .checklist
                    .as_ref()
                    .is_some_and(|p| p.stage == ChecklistStage::Sending(generation)) =>
            {
                self.on_checklist_written(result)
            }
            Msg::RelatedCandidatesLoaded { generation, result } => {
                self.on_related_candidates(generation, result)
            }
            Msg::RelatedIssueWritten { generation, result } => {
                self.on_related_written(generation, result)
            }
            Msg::AttachmentDeleted { generation, result } => {
                self.on_attachment_deleted(generation, result)
            }
            Msg::IssueCreated { generation, result }
            | Msg::IssueUpdated { generation, result }
            | Msg::CommentWritten { generation, result } => {
                self.on_issue_written(generation, result)
            }
            Msg::MyselfLoaded { result } => {
                match result {
                    Ok(id) => self.myself_id = Some(id),
                    Err(message) => self.error = Some(message),
                }
                Vec::new()
            }
            Msg::ConfigEditorClosed { result } => {
                let effects = self.rebuild_body_images();
                match result {
                    Ok(()) => {
                        self.notice =
                            Some("設定ファイルの変更は次回の起動から反映します".to_string())
                    }
                    Err(message) => self.error = Some(message),
                }
                effects
            }
            Msg::LastProjectSaved { result } => {
                // 保存に失敗しても操作は続けられる。最下行に知らせるだけ。
                if let Err(message) = result {
                    self.error = Some(message);
                }
                Vec::new()
            }
        }
    }

    fn on_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        if control && key.code == KeyCode::Char('c') {
            self.quit = true;
            return Vec::new();
        }
        if self.create.is_some() {
            return self.on_create_key(key);
        }
        if self.search.is_some() {
            return self.on_search_key(key);
        }
        if self.related_edit.is_some() {
            return self.on_related_edit_key(key);
        }
        if self.attachment_delete.is_some() {
            return self.on_attachment_delete_key(key);
        }
        if self.links.is_some() {
            return self.on_links_key(key);
        }
        if self.checklist.is_some() {
            return self.on_checklist_key(key);
        }
        if self.help.is_some() {
            return self.on_help_key(key);
        }
        if self.focus == Focus::Projects {
            return self.on_projects_key(key);
        }
        if control {
            return match key.code {
                KeyCode::Char('p') => self.open_project_popup(),
                _ => Vec::new(),
            };
        }
        self.notice = None;
        match key.code {
            KeyCode::Char('q') => {
                self.quit = true;
                Vec::new()
            }
            KeyCode::Char('r') => match self.focus {
                // ポップアップのキーは on_projects_key が受け取る。
                Focus::Projects => Vec::new(),
                Focus::Issues => self.refresh_issues(),
                Focus::Detail => self.refresh_detail(),
                Focus::Comments => self.refresh_comments(),
            },
            // 詳細の画面で、詳細とコメントのフォーカスを切り替える。
            KeyCode::Tab | KeyCode::BackTab => {
                self.focus = match self.focus {
                    Focus::Detail => Focus::Comments,
                    Focus::Comments => Focus::Detail,
                    focus => focus,
                };
                Vec::new()
            }
            KeyCode::Esc => {
                match self.focus {
                    // 詳細の画面から一覧へ。選択位置とページはそのまま。たどった履歴は捨てる。
                    Focus::Detail | Focus::Comments => {
                        self.focus = Focus::Issues;
                        self.forget_history();
                    }
                    Focus::Projects | Focus::Issues => {}
                }
                Vec::new()
            }
            KeyCode::Char('l') if self.focus.on_detail_screen() => self.open_links(),
            KeyCode::Char('t') if self.focus.on_detail_screen() => self.open_checklist(),
            KeyCode::Backspace if self.focus.on_detail_screen() => self.go_back(),
            KeyCode::Char(']') if self.focus == Focus::Issues => {
                self.list_columns = self.list_columns.next(self.issue_list_width);
                Vec::new()
            }
            KeyCode::Char('[') if self.focus == Focus::Issues => {
                self.list_columns = self.list_columns.previous(self.issue_list_width);
                Vec::new()
            }
            KeyCode::Down | KeyCode::Char('j') => self.move_cursor(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_cursor(-1),
            KeyCode::PageDown | KeyCode::Char('J') if self.focus.on_detail_screen() => {
                self.move_cursor(DETAIL_PAGE_LINES)
            }
            KeyCode::PageUp | KeyCode::Char('K') if self.focus.on_detail_screen() => {
                self.move_cursor(-DETAIL_PAGE_LINES)
            }
            KeyCode::PageDown | KeyCode::Char('J') if self.focus == Focus::Issues => {
                self.move_issue_page(1)
            }
            KeyCode::PageUp | KeyCode::Char('K') if self.focus == Focus::Issues => {
                self.move_issue_page(-1)
            }
            KeyCode::Home | KeyCode::Char('g') => self.move_cursor(isize::MIN),
            KeyCode::End | KeyCode::Char('G') => self.move_cursor(isize::MAX),
            KeyCode::Char('/') => self.open_search(),
            KeyCode::Char('c') => self.open_create(),
            KeyCode::Char('u') => self.open_update(),
            KeyCode::Char('a') => self.open_add_comment(),
            KeyCode::Char('e') if self.focus == Focus::Comments => self.open_edit_comment(),
            KeyCode::Char('s') => {
                self.error = None;
                vec![Effect::OpenConfigEditor]
            }
            KeyCode::Char('o') => match self.target_issue_key() {
                Some(key) => vec![Effect::OpenInBrowser {
                    key: key.to_string(),
                }],
                None => Vec::new(),
            },
            KeyCode::Char('y') => match self.target_issue_key() {
                Some(key) => {
                    let key = key.to_string();
                    self.error = None;
                    vec![Effect::CopyIssue { key, summary: None }]
                }
                None => Vec::new(),
            },
            KeyCode::Char('Y') => self.copy_issue_with_summary(),
            KeyCode::Char('?') => {
                self.help = Some(HelpPopup { cursor: 0 });
                Vec::new()
            }
            KeyCode::Enter if self.focus == Focus::Issues => self.open_selected_issue(),
            KeyCode::Right | KeyCode::Char('n') if self.focus == Focus::Issues => {
                self.go_to_page(|list| list.page.checked_add(1))
            }
            KeyCode::Left | KeyCode::Char('p') if self.focus == Focus::Issues => {
                self.go_to_page(|list| list.page.checked_sub(1))
            }
            KeyCode::Char('N') if self.focus == Focus::Issues => {
                self.go_to_page(|list| list.page_count().map(|count| count - 1))
            }
            KeyCode::Char('P') if self.focus == Focus::Issues => self.go_to_page(|_| Some(0)),
            KeyCode::Left | KeyCode::Char('p') if self.focus == Focus::Comments => {
                self.go_to_older_comment()
            }
            KeyCode::Right | KeyCode::Char('n') if self.focus == Focus::Comments => {
                self.go_to_newer_comment()
            }
            KeyCode::Char('P') if self.focus == Focus::Comments => self.go_to_oldest_comment(),
            KeyCode::Char('N') if self.focus == Focus::Comments => self.go_to_newest_comment(),
            _ => Vec::new(),
        }
    }

    /// プロジェクトのポップアップを開く。開くたびに検索の欄を空にし、プロジェクトの一覧を取得し直す。詳細の画面からも開ける。
    fn open_project_popup(&mut self) -> Vec<Effect> {
        self.notice = None;
        self.project_filter = Input::default();
        self.projects_return = Some(self.focus).filter(|f| f.on_detail_screen());
        if let Some(index) = self.popup_project_index() {
            self.project_cursor = index;
        }
        self.focus = Focus::Projects;
        vec![self.fetch_projects()]
    }

    /// プロジェクトのポップアップのキー。文字のキーはすべて検索の欄の入力になる。
    fn on_projects_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        self.notice = None;
        match key.code {
            KeyCode::Down => self.move_cursor(1),
            KeyCode::Up => self.move_cursor(-1),
            KeyCode::Enter => {
                let Some(project) = self.filtered_projects().get(self.project_cursor).copied()
                else {
                    return Vec::new();
                };
                let project = project.clone();
                self.focus = Focus::Issues;
                self.projects_return = None;
                // 表示中のプロジェクトなら取得し直さずに閉じる（課題一覧の画面へ。たどった履歴は捨てる）。
                if self.is_opened_project(&project) {
                    self.forget_history();
                    return Vec::new();
                }
                vec![self.open_project(project.key, ProjectOrigin::Popup)]
            }
            // 入力があれば消す。なければ閉じる（課題一覧がないときは閉じない）。
            KeyCode::Esc if !self.project_filter.value().is_empty() => {
                self.project_filter = Input::default();
                self.project_cursor = 0;
                Vec::new()
            }
            // 詳細の画面から開いたなら、開く前のフォーカスへ戻る。
            KeyCode::Esc => {
                if let Some(focus) = self.projects_return.take() {
                    self.focus = focus;
                } else if self.issue_list.is_some() {
                    self.focus = Focus::Issues;
                }
                Vec::new()
            }
            _ => {
                let changed = self
                    .project_filter
                    .handle_event(&Event::Key(key))
                    .is_some_and(|change| change.value);
                if changed {
                    self.project_cursor = 0;
                }
                Vec::new()
            }
        }
    }

    /// 貼付け。文字入力の項目（作成のフォームの入力中の件名、開始日、期限日、添付のパス（閉じていれば開く）、検索の
    /// ダイアログのキーワードと、プロジェクトのポップアップの検索の欄）でだけ、改行を空白にした1行として挿入する。他では無視する
    /// （確認画面へ進んだり、送信したりしない）。
    fn on_paste(&mut self, text: &str) {
        let input = if let Some(form) = self.create.as_mut() {
            if form.stage != CreateStage::Editing || form.awaiting_values() {
                return;
            }
            if form.field == CreateField::Attachments {
                // 検査中の入力は、結果で一覧に加わるまで変えない。
                if form.attachments.checking.is_some() {
                    return;
                }
                Some(form.attachments.path.get_or_insert_default())
            } else {
                form.text_input()
            }
        } else if let Some(dialog) = self.search.as_mut() {
            (dialog.field == SearchField::Keyword).then_some(&mut dialog.keyword)
        } else if let Some(edit) = self.related_edit.as_mut() {
            (edit.stage == RelatedStage::Input).then_some(&mut edit.input)
        } else if self.focus == Focus::Projects {
            self.project_cursor = 0;
            Some(&mut self.project_filter)
        } else {
            None
        };
        let Some(input) = input else {
            return;
        };
        for c in text.replace("\r\n", " ").chars() {
            let c = if matches!(c, '\n' | '\r') { ' ' } else { c };
            input.handle(InputRequest::InsertChar(c));
        }
    }

    /// 検索のダイアログのキー。キーワードの項目では、文字のキーはすべて入力になる。
    /// それ以外の項目では、Shift+英字（`SearchField::shortcut`）でその項目へ移る。
    fn on_search_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let Some(dialog) = self.search.as_mut() else {
            return Vec::new();
        };
        match key.code {
            KeyCode::Esc => self.search = None,
            KeyCode::Enter => return self.run_search(),
            KeyCode::Tab => dialog.move_field(1),
            KeyCode::BackTab => dialog.move_field(-1),
            _ if dialog.field == SearchField::Keyword => {
                dialog.keyword.handle_event(&Event::Key(key));
            }
            KeyCode::Down | KeyCode::Char('j') => dialog.move_cursor(1),
            KeyCode::Up | KeyCode::Char('k') => dialog.move_cursor(-1),
            KeyCode::Right | KeyCode::Char('l') => dialog.move_list(1),
            KeyCode::Left | KeyCode::Char('h') => dialog.move_list(-1),
            KeyCode::Char(c) if is_field_shortcut(c, key.modifiers) => dialog.jump(c),
            KeyCode::Char(' ') => dialog.toggle(),
            _ => {}
        }
        Vec::new()
    }

    /// 作成のフォームのキー。文字入力の項目では、文字のキーはすべて入力になる。
    /// それ以外の項目では、Shift+英字（`CreateField::shortcut`）でその項目へ移る。Alt+e はどの項目からでも本文を editor で開く。
    fn on_create_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let Some(form) = self.create.as_mut() else {
            return Vec::new();
        };
        match &form.stage {
            CreateStage::Editing if form.attachments.path.is_some() => {
                return self.on_attachment_path_key(key);
            }
            CreateStage::Editing => {}
            CreateStage::Discarding => {
                match key.code {
                    KeyCode::Char('y') => self.create = None,
                    KeyCode::Char('n') | KeyCode::Esc => form.stage = CreateStage::Editing,
                    _ => {}
                }
                return Vec::new();
            }
            CreateStage::Confirming => {
                match key.code {
                    KeyCode::Char('y')
                        if key.modifiers.difference(KeyModifiers::SHIFT).is_empty() =>
                    {
                        let generation = self.generation();
                        let Some(form) = self.create.as_mut() else {
                            return Vec::new();
                        };
                        form.stage = CreateStage::Sending(generation);
                        return vec![form.write_effect(generation)];
                    }
                    KeyCode::Char('n') | KeyCode::Esc => form.stage = CreateStage::Editing,
                    _ => {}
                }
                return Vec::new();
            }
            // 送信中は、終了（Ctrl+C）のほかは受け付けない。
            CreateStage::Sending(_) => return Vec::new(),
            // 送信直後の Enter で閉じないよう、Esc でだけ閉じる。
            CreateStage::Done(_) => {
                if key.code == KeyCode::Esc {
                    self.create = None;
                }
                return Vec::new();
            }
        }
        match key.code {
            KeyCode::Esc => {
                if form.changed() {
                    form.stage = CreateStage::Discarding;
                } else {
                    self.create = None;
                }
            }
            // 更新で課題の値が届く前（取得の失敗を含む）は、閉じるほかは受け付けない。
            _ if form.awaiting_values() => {}
            KeyCode::Enter => form.confirm(),
            KeyCode::Tab => form.move_field(1),
            KeyCode::BackTab => form.move_field(-1),
            KeyCode::Char('e')
                if key.modifiers == KeyModifiers::ALT || form.field == CreateField::Description =>
            {
                form.field = CreateField::Description;
                form.error = None;
                return vec![Effect::OpenEditor {
                    text: form.description.clone(),
                }];
            }
            _ if form.text_input().is_some() => {
                if let Some(input) = form.text_input() {
                    input.handle_event(&Event::Key(key));
                }
            }
            KeyCode::Char('a') if form.field == CreateField::Attachments => {
                form.attachments.path = Some(Input::default());
            }
            KeyCode::Char('d') if form.field == CreateField::Attachments => {
                form.attachments.remove_selected();
            }
            KeyCode::Down | KeyCode::Char('j') => form.move_cursor(1),
            KeyCode::Up | KeyCode::Char('k') => form.move_cursor(-1),
            KeyCode::Right | KeyCode::Char('l') => form.move_list(1),
            KeyCode::Left | KeyCode::Char('h') => form.move_list(-1),
            KeyCode::Char(c) if is_field_shortcut(c, key.modifiers) => form.jump(c),
            KeyCode::Char(' ') => form.toggle(),
            _ => {}
        }
        Vec::new()
    }

    /// 添付のパスの入力欄を開いている間のキー。入力したファイルを落としたまま進まないよう、項目の移動と確認は受け付けない。
    fn on_attachment_path_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let generation = self.generation();
        let Some(form) = self.create.as_mut() else {
            return Vec::new();
        };
        let AttachmentField { path, checking, .. } = &mut form.attachments;
        match (key.code, path.as_mut()) {
            (KeyCode::Esc, _) => {
                *path = None;
                *checking = None;
                form.error = None;
            }
            (KeyCode::Tab | KeyCode::BackTab, _) => {}
            _ if checking.is_some() => {}
            (KeyCode::Enter, Some(input)) if !input.value().trim().is_empty() => {
                *checking = Some(generation);
                form.error = None;
                return vec![Effect::CheckAttachments {
                    generation,
                    input: input.value().to_string(),
                }];
            }
            (KeyCode::Enter, _) => {
                form.error = Some("入力エラー: ファイルのパスを入力してください".to_string());
            }
            (_, Some(input)) => {
                input.handle_event(&Event::Key(key));
            }
            (_, None) => {}
        }
        Vec::new()
    }

    /// 課題一覧で開いているプロジェクト（名前解決済み）に課題を作るフォームを開き、候補を取得する。
    /// 全プロジェクトの検索を表示中でも、対象は課題一覧を開いたプロジェクト。詳細の画面で開いている課題の
    /// プロジェクトが課題一覧のプロジェクトと違う間は開かず、切替を案内する。
    fn open_create(&mut self) -> Vec<Effect> {
        let Some(project) = self
            .issue_list
            .as_ref()
            .and_then(|l| l.resolved.as_ref())
            .map(|r| r.project.clone())
        else {
            return Vec::new();
        };
        if self.focus.on_detail_screen()
            && self
                .opened
                .as_deref()
                .and_then(|key| key.rsplit_once('-'))
                .is_some_and(|(key, _)| key != project.key)
        {
            self.notice = Some(
                "プロジェクトが違うので作成できません。Ctrl+P でプロジェクトを切り替え後、c で作成してください"
                    .to_string(),
            );
            return Vec::new();
        }
        self.open_create_form(project, None)
    }

    /// 親子のタブの `cursor` の行の課題を親にした作成のフォームを、ポップアップの上に開く。家系が届いていない、
    /// 行がない、課題一覧のプロジェクトが未解決なら何もしない。追加できない行（`add_child_refusal`）では開かず、
    /// 下の行に理由を出す（ポップアップは開いたまま）。
    fn open_add_child(&mut self, cursor: usize) -> Vec<Effect> {
        let Fetched::Loaded(rows) = self.relation_rows(LinkTab::Family) else {
            return Vec::new();
        };
        let Some(row) = rows.into_iter().nth(cursor) else {
            return Vec::new();
        };
        let Some(project) = self
            .issue_list
            .as_ref()
            .and_then(|l| l.resolved.as_ref())
            .map(|r| r.project.clone())
        else {
            return Vec::new();
        };
        let row_project_key = row
            .key
            .rsplit_once('-')
            .map_or(row.key.as_str(), |(k, _)| k);
        if let Some(reason) = add_child_refusal(row.depth, row_project_key, &project) {
            self.notice = Some(reason.to_string());
            return Vec::new();
        }
        self.open_create_form(project, Some((row.key, row.id)))
    }

    /// プロジェクト `project` に課題を作るフォームを開き、候補を取得する。`parent` は親課題の（キー、ID）。
    fn open_create_form(&mut self, project: Project, parent: Option<(String, u64)>) -> Vec<Effect> {
        let generation = self.generation();
        let project_id = project.id;
        let (parent_key, parent_issue_id) = parent.unzip();
        self.create = Some(CreateForm::new(
            FormTarget::Create {
                project,
                parent: parent_key,
            },
            generation,
            NewIssue {
                project_id,
                parent_issue_id,
                ..NewIssue::default()
            },
        ));
        vec![Effect::FetchCreateOptions {
            generation,
            project_id,
            defaults: self.create_defaults.clone(),
        }]
    }

    /// 選択中（詳細の画面では開いている）課題の更新のフォームを開き、課題の現在の値と候補を取得する。値は取得後に入る。
    fn open_update(&mut self) -> Vec<Effect> {
        let Some(key) = self.target_issue_key().map(str::to_string) else {
            return Vec::new();
        };
        let generation = self.generation();
        self.create = Some(CreateForm::new(
            FormTarget::Update(key.clone()),
            generation,
            NewIssue::default(),
        ));
        vec![Effect::FetchUpdateOptions { generation, key }]
    }

    /// 選択中（詳細の画面では開いている）課題にコメントを追加するフォームを開き、課題の現在の値（状態、完了理由、担当者）と候補を取得する。
    fn open_add_comment(&mut self) -> Vec<Effect> {
        let Some(key) = self.target_issue_key().map(str::to_string) else {
            return Vec::new();
        };
        let generation = self.generation();
        let mut form = CreateForm::new(
            FormTarget::AddComment(key.clone()),
            generation,
            NewIssue::default(),
        );
        form.field = CreateField::Description;
        self.create = Some(form);
        vec![Effect::FetchUpdateOptions { generation, key }]
    }

    /// 表示中のコメントの本文を編集するフォームを開く。本文がない（変更履歴だけの）項目と、
    /// 自分のものと確かめられないコメントは開かず、下の行にエラーを出す。
    fn open_edit_comment(&mut self) -> Vec<Effect> {
        let Some((key, comment)) = self
            .comments
            .shown
            .as_ref()
            .and_then(|w| Some((w.key.clone(), w.current()?.clone())))
        else {
            return Vec::new();
        };
        if comment.content.is_empty() {
            self.error =
                Some("入力エラー: 本文のない変更履歴だけの項目は編集できません".to_string());
            return Vec::new();
        }
        let Some(myself_id) = self.myself_id else {
            self.error = Some(
                "自分のユーザーを取得できていないため編集できません（取得し直しています。少し待って e を押してください）"
                    .to_string(),
            );
            return vec![Effect::FetchMyself];
        };
        if comment.author_id != Some(myself_id) {
            self.error = Some("入力エラー: 自分のコメントだけを編集できます".to_string());
            return Vec::new();
        }
        self.error = None;
        let mut form = CreateForm::new(
            FormTarget::EditComment {
                key,
                comment_id: comment.id,
            },
            0,
            NewIssue {
                description: comment.content.clone(),
                ..NewIssue::default()
            },
        );
        // 候補は取得しない（本文だけを編集する）。
        form.pending = None;
        form.field = CreateField::Description;
        form.description = comment.content;
        self.create = Some(form);
        Vec::new()
    }

    fn on_issue_written(
        &mut self,
        generation: u64,
        result: Result<String, WriteFailure>,
    ) -> Vec<Effect> {
        // 送信中の要求と違えば（フォームを閉じた後など）捨てる。
        let Some(form) = self
            .create
            .as_mut()
            .filter(|f| f.stage == CreateStage::Sending(generation))
        else {
            return Vec::new();
        };
        // 子課題の追加なら、家系が届いたときに選ぶ行: 作った課題、キーが分からなければ `a` を押した行（親）。
        let parent = match &form.target {
            FormTarget::Create { parent, .. } => parent.clone(),
            _ => None,
        };
        let created = result.as_ref().ok().cloned();
        match result {
            Ok(key) => form.stage = CreateStage::Done(CreateResult::Created(key)),
            // 未実施なら入力を保ってフォームへ戻る。直して、確認画面から送り直せる。
            Err(failure) if failure.write == Write::NotPerformed => {
                form.error = Some(format!("{}{}", failure.message, failure.write.sentence()));
                form.stage = CreateStage::Editing;
                return Vec::new();
            }
            // 実施済みと結果不明では、送り直しの操作を出さず、Backlog での確認を促す。
            Err(failure) => {
                form.stage = CreateStage::Done(CreateResult::Uncertain(format!(
                    "{}{}",
                    failure.message,
                    failure.write.sentence()
                )));
            }
        }
        // 書き込まれたかもしれないので、課題一覧を取り直す。課題への書込みでは、詳細の画面ならその課題の詳細と
        // コメントも取り直し、一覧の画面なら保持した詳細とコメントを捨てる（次に開いたときに取得する）。
        let update = form.issue_key().is_some();
        let mut effects = self.refresh_issues();
        if update && self.focus.on_detail_screen() {
            effects.extend(self.refresh_detail());
            effects.extend(self.refresh_comments());
        } else if update {
            self.detail = DetailPanel::default();
            self.comments = CommentsPanel::default();
        }
        // 子課題の追加では詳細を取り直す（届くと親・子と、親子のタブが出ていれば家系も取り直す）。
        if let Some(parent) = parent {
            self.family_cursor_key = Some(created.unwrap_or(parent));
            effects.extend(self.refresh_detail());
        }
        effects
    }

    /// 課題一覧の現在の条件で検索のダイアログを開き、候補を取得する。
    fn open_search(&mut self) -> Vec<Effect> {
        let Some((project_id, draft)) = self.issue_list.as_ref().and_then(|list| {
            let resolved = list.resolved.as_ref()?;
            Some((resolved.project.id, list.conditions.clone()))
        }) else {
            return Vec::new();
        };
        let generation = self.generation();
        self.search = Some(SearchDialog {
            keyword: Input::new(draft.keyword.clone()),
            draft,
            field: SearchField::Keyword,
            cursors: [0; 3],
            candidates: None,
            pending: Some(generation),
            error: None,
        });
        vec![Effect::FetchSearchCandidates {
            generation,
            project_id,
        }]
    }

    /// ダイアログの条件で検索をやり直す。保持したページを捨てて、1ページ目と件数を取得する。
    fn run_search(&mut self) -> Vec<Effect> {
        let Some(dialog) = self.search.as_mut() else {
            return Vec::new();
        };
        let mut conditions = dialog.draft.clone();
        conditions.keyword = dialog.keyword.value().to_string();
        if conditions.all_projects && conditions.keyword().is_none() && conditions.myself.is_none()
        {
            dialog.error = Some(
                "入力エラー: 全プロジェクトの検索には、キーワードか担当者「自分」が必要です"
                    .to_string(),
            );
            return Vec::new();
        }
        self.search = None;
        let generation = self.generation();
        let Some(list) = self.issue_list.as_mut() else {
            return Vec::new();
        };
        let Some(resolved) = &list.resolved else {
            return Vec::new();
        };
        let target = IssueTarget {
            generation,
            page: 0,
        };
        let query = conditions.query(resolved);
        list.conditions = conditions;
        list.generation = generation;
        list.pages.clear();
        list.page = 0;
        list.total = None;
        list.pending = Some(Pending {
            target,
            refresh: false,
        });
        self.error = None;
        self.focus = Focus::Issues;
        // 選択中の課題がなくなるので、詳細とコメントを空にする（取得はしない）。
        self.opened = None;
        self.forget_history();
        self.detail = DetailPanel::default();
        self.comments = CommentsPanel::default();
        vec![Effect::FetchIssues {
            target,
            query,
            with_count: true,
        }]
    }

    /// フォーカスのあるパネルの選択を動かす。詳細のパネルでは本文をスクロールする。
    fn move_cursor(&mut self, delta: isize) -> Vec<Effect> {
        let (cursor, len) = match self.focus {
            Focus::Projects => {
                let len = self.filtered_projects().len();
                (&mut self.project_cursor, len)
            }
            Focus::Issues => {
                let rows = usize::from(self.issue_list_rows);
                if let Some(page) = self.current_page_mut()
                    && !page.issues.is_empty()
                {
                    page.selected = page
                        .selected
                        .saturating_add_signed(delta)
                        .min(page.issues.len() - 1);
                    page.keep_selected_visible(rows);
                }
                return Vec::new();
            }
            Focus::Detail => {
                let detail = &mut self.detail;
                detail.scroll = scrolled(detail.scroll, delta, detail.max_scroll);
                return Vec::new();
            }
            Focus::Comments => {
                let comments = &mut self.comments;
                comments.scroll = scrolled(comments.scroll, delta, comments.max_scroll);
                return Vec::new();
            }
        };
        if len == 0 {
            return Vec::new();
        }
        *cursor = cursor.saturating_add_signed(delta).min(len - 1);
        Vec::new()
    }

    /// 表示中の課題一覧のページ。
    fn current_page_mut(&mut self) -> Option<&mut Page> {
        self.issue_list
            .as_mut()
            .and_then(|l| l.pages.get_mut(&l.page))
    }

    /// 課題一覧の選択と表示の先頭を、見えている行数ぶん下（`direction` が 1）か上（-1）へ動かす。
    fn move_issue_page(&mut self, direction: isize) -> Vec<Effect> {
        let rows = isize::try_from(self.issue_list_rows.max(1)).unwrap_or(isize::MAX);
        let delta = direction.saturating_mul(rows);
        if let Some(page) = self.current_page_mut()
            && !page.issues.is_empty()
        {
            page.offset = page.offset.saturating_add_signed(delta);
        }
        self.move_cursor(delta)
    }

    /// 課題一覧で選択中の課題。
    fn selected_issue(&self) -> Option<&IssueRow> {
        let page = self.issue_list.as_ref()?.current()?;
        page.issues.get(page.selected)
    }

    /// 操作の対象の課題のキー。詳細の画面では開いている課題、それ以外では課題一覧で選択中の課題。
    fn target_issue_key(&self) -> Option<&str> {
        if self.focus.on_detail_screen() {
            self.opened.as_deref()
        } else {
            self.selected_issue().map(|i| i.key.as_str())
        }
    }

    /// 対象の課題のキーと件名をコピーする。件名は、詳細の画面では開いている課題の詳細、それ以外では課題一覧の行。
    /// 詳細の画面で開いている課題の詳細がまだ届いていなければ、コピーせずに「取得中です」と出す。
    fn copy_issue_with_summary(&mut self) -> Vec<Effect> {
        let (key, summary) = if self.focus.on_detail_screen() {
            let Some(opened) = self.opened.as_deref() else {
                return Vec::new();
            };
            match self.detail.shown.as_ref().filter(|d| d.key == opened) {
                Some(detail) => (detail.key.clone(), detail.summary.clone()),
                None => {
                    self.notice = Some("取得中です".to_string());
                    return Vec::new();
                }
            }
        } else {
            match self.selected_issue() {
                Some(issue) => (issue.key.clone(), issue.summary.clone()),
                None => return Vec::new(),
            }
        };
        self.error = None;
        vec![Effect::CopyIssue {
            key,
            summary: Some(summary),
        }]
    }

    /// 選択中の課題を詳細の画面で開き、詳細とコメントを合わせる。
    fn open_selected_issue(&mut self) -> Vec<Effect> {
        let Some(issue) = self.selected_issue().cloned() else {
            return Vec::new();
        };
        let key = issue.key.clone();
        self.opened = Some(issue.key);
        self.family_cursor_key = None;
        self.focus = Focus::Detail;
        let mut effects = self.sync_detail(&key);
        effects.extend(self.sync_comments(key));
        // 詳細を保持していれば、今の表示で手元にない画像を要求する（取得するなら届いたときに要求する）。
        effects.extend(self.load_body_images(true));
        effects
    }

    /// コメントのパネルを課題 `key` に合わせる。別の課題なら表示を消して、最新のページを取得する。
    fn sync_comments(&mut self, key: String) -> Option<Effect> {
        let current = match &self.comments.pending {
            Some(pending) => Some(&pending.target.key),
            None => self.comments.shown.as_ref().map(|w| &w.key),
        };
        if current == Some(&key) {
            return None;
        }
        self.comments = CommentsPanel::default();
        Some(self.fetch_comments(key, CommentFetch::Newest, true))
    }

    /// 件数は、窓を置き換えるとき（課題を開く、`r`、書込みの後、窓にない最古・最新へ移る）に取得する。
    /// 窓に続けるとき（前後）は前の件数を保つ。
    fn fetch_comments(&mut self, key: String, fetch: CommentFetch, with_count: bool) -> Effect {
        let target = CommentsTarget {
            generation: self.generation(),
            key,
        };
        self.comments.pending = Some(CommentsPending {
            target: target.clone(),
            fetch,
        });
        Effect::FetchComments {
            target,
            fetch,
            with_count,
        }
    }

    /// 詳細のパネルを課題 `key` に合わせる。別の課題なら表示を消して取得する。
    fn sync_detail(&mut self, key: &str) -> Vec<Effect> {
        let current = match &self.detail.pending {
            Some(pending) => Some(&pending.key),
            None => self.detail.shown.as_ref().map(|d| &d.key),
        };
        if current.is_some_and(|k| k == key) {
            return Vec::new();
        }
        self.detail = DetailPanel::default();
        vec![self.fetch_detail(key.to_string())]
    }

    /// 開いている課題のコメントの最新のページを取得し直して、窓を置き換える。失敗したら表示中の窓と表示位置を保つ。
    fn refresh_comments(&mut self) -> Vec<Effect> {
        let Some(key) = self.opened.clone() else {
            return Vec::new();
        };
        self.error = None;
        vec![self.fetch_comments(key, CommentFetch::Newest, true)]
    }

    /// 表示中の窓。取得中は移動を受け付けないので `None`。
    fn comment_window_to_move(&mut self) -> Option<&mut CommentWindow> {
        if self.comments.pending.is_some() {
            return None;
        }
        self.comments
            .shown
            .as_mut()
            .filter(|w| !w.comments.is_empty())
    }

    /// 窓の中で表示するコメントを変える。先頭から読む。
    fn show_comment(&mut self, index: usize) -> Vec<Effect> {
        if let Some(window) = self.comments.shown.as_mut() {
            window.index = index;
        }
        self.comments.scroll = 0;
        self.load_comment_images()
    }

    /// ひとつ古いコメントへ。窓の端を越えるときは、窓の最古より古いページを取得する。
    fn go_to_older_comment(&mut self) -> Vec<Effect> {
        let Some(window) = self.comment_window_to_move() else {
            return Vec::new();
        };
        if window.index > 0 {
            let index = window.index - 1;
            return self.show_comment(index);
        }
        if window.has_oldest {
            return Vec::new();
        }
        let (key, oldest) = (window.key.clone(), window.comments[0].id);
        self.error = None;
        vec![self.fetch_comments(key, CommentFetch::OlderThan(oldest), false)]
    }

    /// ひとつ新しいコメントへ。窓の端を越えるときは、窓の最新より新しいページを取得する。
    fn go_to_newer_comment(&mut self) -> Vec<Effect> {
        let Some(window) = self.comment_window_to_move() else {
            return Vec::new();
        };
        let last = window.comments.len() - 1;
        if window.index < last {
            let index = window.index + 1;
            return self.show_comment(index);
        }
        if window.has_newest {
            return Vec::new();
        }
        let (key, newest) = (window.key.clone(), window.comments[last].id);
        self.error = None;
        vec![self.fetch_comments(key, CommentFetch::NewerThan(newest), false)]
    }

    /// 最古のコメントへ。最古が窓になければ、全件を取得せずに最古のページを取り直して窓を置き換える。
    fn go_to_oldest_comment(&mut self) -> Vec<Effect> {
        let Some(window) = self.comment_window_to_move() else {
            return Vec::new();
        };
        if window.has_oldest {
            return self.show_comment(0);
        }
        let key = window.key.clone();
        self.error = None;
        vec![self.fetch_comments(key, CommentFetch::Oldest, true)]
    }

    /// 最新のコメントへ。最新が窓になければ、最新のページを取り直して窓を置き換える。
    fn go_to_newest_comment(&mut self) -> Vec<Effect> {
        let Some(window) = self.comment_window_to_move() else {
            return Vec::new();
        };
        if window.has_newest {
            let last = window.comments.len() - 1;
            return self.show_comment(last);
        }
        let key = window.key.clone();
        self.error = None;
        vec![self.fetch_comments(key, CommentFetch::Newest, true)]
    }

    /// 開いている課題の詳細を取得し直す。失敗したら表示中の詳細を保つ。
    fn refresh_detail(&mut self) -> Vec<Effect> {
        let Some(key) = self.opened.clone() else {
            return Vec::new();
        };
        self.error = None;
        vec![self.fetch_detail(key)]
    }

    fn fetch_detail(&mut self, key: String) -> Effect {
        // 後から要求した詳細を表示するので、送信中のたどる要求は捨てる。
        self.follow = None;
        let target = DetailTarget {
            generation: self.generation(),
            key,
        };
        self.detail.pending = Some(target.clone());
        Effect::FetchIssueDetail { target }
    }

    /// 届いた詳細の課題の親課題・子課題・関連課題を、取得中にして要求する（親がなければ親は「ない」）。
    fn fetch_relations(&mut self, detail: &IssueDetail) -> Effect {
        let target = DetailTarget {
            generation: self.generation(),
            key: detail.key.clone(),
        };
        self.detail.relations = IssueRelations {
            parent: match detail.parent_issue_id {
                Some(_) => Fetched::Loading,
                None => Fetched::Loaded(None),
            },
            ..IssueRelations::default()
        };
        self.detail.relations_pending = Some(target.clone());
        self.detail.family = None;
        self.detail.family_pending = None;
        Effect::FetchIssueRelations {
            target,
            issue_id: detail.id,
            parent_issue_id: detail.parent_issue_id,
        }
    }

    /// たどった履歴と、送信中のたどる要求を捨てる。
    fn forget_history(&mut self) {
        self.history.clear();
        self.follow = None;
    }

    /// プロジェクトのキーが `key` の前半（最後の `-` より前）と一致するプロジェクト。課題一覧のプロジェクトと、取得済みの一覧から探す。
    fn project_of_issue(&self, key: &str) -> Option<&Project> {
        let (project_key, _) = key.rsplit_once('-')?;
        self.issue_list
            .iter()
            .filter_map(|l| l.resolved.as_ref())
            .map(|r| &r.project)
            .chain(&self.projects)
            .find(|p| p.key == project_key)
    }

    /// 開いている課題の本文が Markdown か。課題キーの前半のプロジェクトで決める（見つからなければ偽）。
    pub fn opened_is_markdown(&self) -> bool {
        self.opened
            .as_deref()
            .and_then(|key| self.project_of_issue(key))
            .is_some_and(|p| p.markdown)
    }

    /// 課題キーの色付けとリンクの一覧に使う、取得済みのプロジェクトのキー。
    pub fn project_keys(&self) -> Vec<&str> {
        self.projects.iter().map(|p| p.key.as_str()).collect()
    }

    /// `l` のポップアップを、最後に見ていたタブで開く。リンクのタブはフォーカスのある側（課題の本文か、
    /// 表示中のコメントの本文）のリンク。本文が未取得なら何もしない。リンクがなくても開く。
    fn open_links(&mut self) -> Vec<Effect> {
        let Some(opened) = self.opened.as_deref() else {
            return Vec::new();
        };
        let detail = self.detail.shown.as_ref().filter(|d| d.key == opened);
        // コメントの画像も、開いている課題の添付から引く。
        let attachments = detail.map_or(&[][..], |d| d.attachments.as_slice());
        let body = match self.focus {
            Focus::Detail => detail.map(|d| d.description.as_str()),
            Focus::Comments => self.shown_comment_body(),
            Focus::Projects | Focus::Issues => None,
        };
        let Some(body) = body else {
            return Vec::new();
        };
        let links = body_links(
            body,
            self.opened_is_markdown(),
            &self.project_keys(),
            &self.space_url,
            opened,
            attachments,
        );
        self.links = Some(LinkPopup {
            tab: self.link_tab,
            links,
            cursor: 0,
        });
        self.on_link_tab_shown()
    }

    /// ポップアップの今のタブを出したとき。親子のタブなら、家系が届いていればカーソルを開いている課題の行へ置き、
    /// 未要求なら家系の残りを要求する。
    fn on_link_tab_shown(&mut self) -> Vec<Effect> {
        if self.links.as_ref().map(|p| p.tab) != Some(LinkTab::Family) {
            return Vec::new();
        }
        if let Some(Fetched::Loaded(family)) = &self.detail.family {
            let opened = family.rows.iter().position(|r| r.opened).unwrap_or(0);
            if let Some(popup) = self.links.as_mut() {
                popup.cursor = opened;
            }
            return Vec::new();
        }
        self.fetch_family()
    }

    /// 親子のタブが出ていて家系が未要求なら、家系の残りを要求する。詳細の親と子が届くまでは待ち（`IssueRelationsLoaded`
    /// でまた呼ぶ）、どちらかの取得に失敗していれば家系も失敗にする。残りが要らない（子を持つ子のない最上位）なら
    /// 要求せずに組み立てる。
    fn fetch_family(&mut self) -> Vec<Effect> {
        if self.links.as_ref().map(|p| p.tab) != Some(LinkTab::Family)
            || self.detail.family.is_some()
        {
            return Vec::new();
        }
        let relations = &self.detail.relations;
        let (parent, children) = match (&relations.parent, &relations.children) {
            (Fetched::Failed, _) | (_, Fetched::Failed) => {
                self.set_family(Fetched::Failed);
                return Vec::new();
            }
            (Fetched::Loaded(parent), Fetched::Loaded(children)) => (parent, children),
            _ => return Vec::new(),
        };
        let fetch = match parent {
            None => FamilyFetch {
                top_id: None,
                children_of: None,
                grandchildren_of: parents_of_grandchildren(children),
            },
            Some(parent) => FamilyFetch {
                top_id: parent.parent_issue_id,
                children_of: Some(parent.parent_issue_id.unwrap_or(parent.id)),
                grandchildren_of: Vec::new(),
            },
        };
        if fetch.children_of.is_none() && fetch.grandchildren_of.is_empty() {
            let family = self.assemble_family(FamilyIssues {
                top: None,
                children: None,
                grandchildren: Vec::new(),
            });
            self.set_family(family.map_or(Fetched::Failed, Fetched::Loaded));
            return Vec::new();
        }
        let Some(key) = self.opened.clone() else {
            return Vec::new();
        };
        let target = DetailTarget {
            generation: self.generation(),
            key,
        };
        self.detail.family = Some(Fetched::Loading);
        self.detail.family_pending = Some(target.clone());
        vec![Effect::FetchIssueFamily { target, fetch }]
    }

    /// 詳細を開いたときの取得（親、直下の子）と家系の残りから家系を組み立てる。要る値がなければ `None`。
    fn assemble_family(&self, issues: FamilyIssues) -> Option<Family> {
        let opened = self.opened.as_deref()?;
        let detail = self.detail.shown.as_ref().filter(|d| d.key == opened)?;
        let Fetched::Loaded(parent) = &self.detail.relations.parent else {
            return None;
        };
        let Fetched::Loaded(own_children) = &self.detail.relations.children else {
            return None;
        };
        let (top, children) = match parent {
            None => (opened_row(detail), own_children.clone()),
            Some(parent) => {
                let top = match parent.parent_issue_id {
                    None => parent.clone(),
                    Some(_) => issues.top?,
                };
                (RelationRow::from_issue(&top, 0), issues.children?)
            }
        };
        Some(family_tree(&top, &children, &issues.grandchildren, opened))
    }

    /// 家系を持つ。親子のタブが出ていて家系が届いたなら、カーソルを子課題の追加の後に選ぶ行（`family_cursor_key`）、
    /// なければ開いている課題の行へ置く。選ぶ行のキーは家系が届いたら（失敗でも）捨てる。
    fn set_family(&mut self, family: Fetched<Family>) {
        let select = self.family_cursor_key.take();
        if let (Fetched::Loaded(family), Some(popup)) = (&family, self.links.as_mut())
            && popup.tab == LinkTab::Family
        {
            let selected = select.and_then(|key| family.rows.iter().position(|r| r.key == key));
            popup.cursor = selected
                .or_else(|| family.rows.iter().position(|r| r.opened))
                .unwrap_or(0);
        }
        self.detail.family = Some(family);
    }

    /// 親子か関連のタブの行（開いている課題のもの。フォーカスによらない）。届く前は `Loading`、どれかの取得に
    /// 失敗したら `Failed`。関連は API が返した順。親子は家系の全体（`family_tree`）。リンクと添付のタブは空。
    pub fn relation_rows(&self, tab: LinkTab) -> Fetched<Vec<RelationRow>> {
        let relations = &self.detail.relations;
        match tab {
            LinkTab::Links | LinkTab::Attachments => Fetched::Loaded(Vec::new()),
            LinkTab::Related => match &relations.related {
                Fetched::Loading => Fetched::Loading,
                Fetched::Failed => Fetched::Failed,
                Fetched::Loaded(related) => Fetched::Loaded(
                    related
                        .iter()
                        .map(|r| RelationRow::from_issue(r, 0))
                        .collect(),
                ),
            },
            LinkTab::Family => match &self.detail.family {
                Some(Fetched::Loaded(family)) => Fetched::Loaded(family.rows.clone()),
                Some(Fetched::Failed) => Fetched::Failed,
                Some(Fetched::Loading) => Fetched::Loading,
                None if matches!(relations.parent, Fetched::Failed)
                    || matches!(relations.children, Fetched::Failed) =>
                {
                    Fetched::Failed
                }
                None => Fetched::Loading,
            },
        }
    }

    /// 添付のタブの行（開いている課題の添付の全部。フォーカスによらない）。詳細がまだなければ `Loading`、
    /// 取得に失敗して詳細がなければ `Failed`。
    pub fn attachment_rows(&self) -> Fetched<&[Attachment]> {
        let opened = self.opened.as_deref();
        match &self.detail.shown {
            Some(detail) if Some(detail.key.as_str()) == opened => {
                Fetched::Loaded(&detail.attachments)
            }
            _ if self.detail.pending.is_some() => Fetched::Loading,
            _ => Fetched::Failed,
        }
    }

    /// 開いている課題のキーと、添付のタブの `cursor` の行の添付。行のない状態（取得中・失敗・ありません）では `None`。
    fn attachment_at(&self, cursor: usize) -> Option<(String, Attachment)> {
        let Fetched::Loaded(rows) = self.attachment_rows() else {
            return None;
        };
        Some((self.opened.clone()?, rows.get(cursor)?.clone()))
    }

    /// `l` のポップアップの今のタブの行数（届く前と失敗は 0）。
    fn link_popup_rows(&self, popup: &LinkPopup) -> usize {
        match popup.tab {
            LinkTab::Links => popup.links.len(),
            LinkTab::Attachments => match self.attachment_rows() {
                Fetched::Loaded(rows) => rows.len(),
                Fetched::Loading | Fetched::Failed => 0,
            },
            tab => match self.relation_rows(tab) {
                Fetched::Loaded(rows) => rows.len(),
                Fetched::Loading | Fetched::Failed => 0,
            },
        }
    }

    /// `l` のポップアップのキー。`[` `]` でタブを巡回し（選択は先頭へ）、親子と関連の行の `Enter` は本文の課題の
    /// リンクと同じ経路でたどる（開いている課題自身の行は何もしない）。添付のタブの `Enter` は何もしない。
    /// `a` は、親子・関連・添付のタブで、それぞれ子課題・関連課題・添付を追加する。
    /// `d` は、リンクのタブの添付の画像の行と添付のタブでは保存、関連のタブでは解除。
    /// `y` は、リンクのタブの添付の画像の行と添付のタブで、画像の記述のコピー。
    fn on_links_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let Some(rows) = self.links.as_ref().map(|p| self.link_popup_rows(p)) else {
            return Vec::new();
        };
        let Some(popup) = self.links.as_mut() else {
            return Vec::new();
        };
        let last = rows.saturating_sub(1);
        popup.cursor = popup.cursor.min(last);
        self.notice = None;
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => popup.cursor = (popup.cursor + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => popup.cursor = popup.cursor.saturating_sub(1),
            KeyCode::Esc => self.links = None,
            KeyCode::Char(c @ ('[' | ']')) => {
                popup.tab = popup.tab.shifted(if c == ']' { 1 } else { -1 });
                popup.cursor = 0;
                self.link_tab = popup.tab;
                return self.on_link_tab_shown();
            }
            KeyCode::Enter if popup.tab == LinkTab::Attachments => {}
            KeyCode::Enter if popup.tab != LinkTab::Links => {
                let tab = popup.tab;
                let cursor = popup.cursor;
                let row = match self.relation_rows(tab) {
                    Fetched::Loaded(rows) => rows.into_iter().nth(cursor),
                    Fetched::Loading | Fetched::Failed => None,
                };
                if let Some(row) = row.filter(|r| !r.opened) {
                    self.links = None;
                    return self.follow_issue(row.key, false);
                }
            }
            KeyCode::Char('a') if popup.tab == LinkTab::Family => {
                let cursor = popup.cursor;
                return self.open_add_child(cursor);
            }
            KeyCode::Char('a') if popup.tab == LinkTab::Related => return self.open_add_related(),
            KeyCode::Char('a') if popup.tab == LinkTab::Attachments => {
                return self.open_add_attachment();
            }
            KeyCode::Char('d') if popup.tab == LinkTab::Related => {
                let cursor = popup.cursor;
                return self.open_remove_related(cursor);
            }
            KeyCode::Char('d') if popup.tab == LinkTab::Attachments => {
                let cursor = popup.cursor;
                if let Some((key, Attachment { id, name, .. })) = self.attachment_at(cursor) {
                    self.error = None;
                    return vec![Effect::DownloadAttachment { key, id, name }];
                }
            }
            KeyCode::Char('x') if popup.tab == LinkTab::Attachments => {
                let cursor = popup.cursor;
                self.open_delete_attachment(cursor);
            }
            KeyCode::Char('d') if popup.tab != LinkTab::Links => {}
            // 添付の画像の行だけ保存する。ポップアップは開いたまま。
            KeyCode::Char('d') => {
                if let Some(LinkTarget::Attachment { id, name }) =
                    popup.links.get(popup.cursor).map(|l| l.target.clone())
                    && let Some(key) = self.opened.clone()
                {
                    self.error = None;
                    return vec![Effect::DownloadAttachment { key, id, name }];
                }
            }
            KeyCode::Char('y') => {
                let cursor = popup.cursor;
                let name = match popup.tab {
                    LinkTab::Attachments => self.attachment_at(cursor).map(|(_, a)| a.name),
                    LinkTab::Links => match popup.links.get(cursor).map(|l| &l.target) {
                        Some(LinkTarget::Attachment { name, .. }) => Some(name.clone()),
                        _ => None,
                    },
                    LinkTab::Family | LinkTab::Related => None,
                };
                if let Some(name) = name {
                    return self.copy_image_reference(&name);
                }
            }
            KeyCode::Enter if popup.links.is_empty() => {}
            KeyCode::Enter => {
                let link = popup.links.get(popup.cursor).cloned();
                self.links = None;
                return match link.map(|l| l.target) {
                    Some(LinkTarget::Issue(key)) => self.follow_issue(key, false),
                    Some(LinkTarget::Url(url) | LinkTarget::Image(url)) => {
                        self.error = None;
                        vec![Effect::OpenUrl { url }]
                    }
                    // API key を載せない、Web の画面の画像の URL。
                    Some(LinkTarget::Attachment { id, .. }) => {
                        self.error = None;
                        let url = format!(
                            "{}/ViewAttachmentImage.action?attachmentId={id}",
                            self.space_url
                        );
                        vec![Effect::OpenUrl { url }]
                    }
                    None => Vec::new(),
                };
            }
            _ => {}
        }
        Vec::new()
    }

    /// 開いている課題の添付 `name` の画像の記述をコピーする。本文で画像にならないものは、コピーせずに理由を出す。
    fn copy_image_reference(&mut self, name: &str) -> Vec<Effect> {
        let refusal = if !self.opened_is_markdown() {
            "画像の記述は、本文が Markdown のプロジェクトでだけコピーできます"
        } else if !is_image(name) {
            "画像（png・jpg・jpeg・gif）ではないので、画像の記述をコピーできません"
        } else if name.contains(['[', ']']) {
            "名前に [ ] を含む画像は本文に表示できないので、コピーしません"
        } else {
            self.error = None;
            return vec![Effect::CopyText {
                text: image_reference(name),
            }];
        };
        self.error = Some(refusal.to_string());
        Vec::new()
    }

    /// ヘルプのポップアップのキー。`↑` `↓`（`k` `j`）で行を選び（端で止まる）、`Enter` で閉じて選んだ行のキーを
    /// 本体のキーとして実行する。`Esc` か `?` で閉じる。他のキーは何もしない。
    fn on_help_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let Some(help) = self.help.as_mut() else {
            return Vec::new();
        };
        let keys = help_keys(self.focus);
        let last = keys.len().saturating_sub(1);
        let cursor = help.cursor.min(last);
        self.notice = None;
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => help.cursor = (cursor + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => help.cursor = cursor.saturating_sub(1),
            KeyCode::Esc | KeyCode::Char('?') => self.help = None,
            KeyCode::Enter => {
                let selected = keys.get(cursor).copied();
                self.help = None;
                if let Some(row) = selected {
                    return self.on_key(KeyEvent::new(row.code, row.modifiers));
                }
            }
            _ => {}
        }
        Vec::new()
    }

    /// 開いている課題の本文のチェックリストのポップアップを開く（詳細とコメントのどちらのフォーカスでも）。
    /// 詳細が一度も届いていなければ何もしない。取得中（`r`、書込みの後の取り直し、リンクをたどる取得）は、
    /// 届く前の古い本文を送らないよう開かない。
    fn open_checklist(&mut self) -> Vec<Effect> {
        let Some(opened) = self.opened.as_deref() else {
            return Vec::new();
        };
        let Some(detail) = self.detail.shown.as_ref().filter(|d| d.key == opened) else {
            return Vec::new();
        };
        if self.detail.pending.is_some() || self.follow.is_some() {
            self.notice = Some("取得中です".to_string());
            return Vec::new();
        }
        let tasks = if self.opened_is_markdown() {
            body_tasks(&detail.description)
        } else {
            Vec::new()
        };
        if tasks.is_empty() {
            self.notice = Some("チェック項目がありません".to_string());
            return Vec::new();
        }
        self.checklist = Some(ChecklistPopup {
            key: detail.key.clone(),
            body: detail.description.clone(),
            toggled: vec![false; tasks.len()],
            tasks,
            cursor: 0,
            stage: ChecklistStage::Editing,
        });
        Vec::new()
    }

    /// チェックリストのポップアップのキー。送信中は受けない（`Ctrl+C` は `on_key` が受ける）。
    fn on_checklist_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let Some(popup) = self.checklist.as_mut() else {
            return Vec::new();
        };
        match popup.stage {
            ChecklistStage::Sending(_) => return Vec::new(),
            ChecklistStage::Done(_) => {
                if key.code == KeyCode::Esc {
                    self.checklist = None;
                }
                return Vec::new();
            }
            ChecklistStage::Editing => {}
        }
        // 未実施のエラーは次のキーで消す。
        self.error = None;
        self.notice = None;
        let last = popup.tasks.len().saturating_sub(1);
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => popup.cursor = (popup.cursor + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => popup.cursor = popup.cursor.saturating_sub(1),
            KeyCode::Char(' ') => {
                if let Some(toggled) = popup.toggled.get_mut(popup.cursor) {
                    *toggled = !*toggled;
                }
            }
            KeyCode::Esc => self.checklist = None,
            KeyCode::Enter => {
                let changes: Vec<(std::ops::Range<usize>, bool)> = popup
                    .tasks
                    .iter()
                    .zip(&popup.toggled)
                    .filter(|(_, toggled)| **toggled)
                    .map(|(task, _)| (task.range.clone(), !task.checked))
                    .collect();
                if changes.is_empty() {
                    self.checklist = None;
                    self.notice = Some("変更がありません（送信しません）".to_string());
                    return Vec::new();
                }
                let description = toggled_body(&popup.body, &changes);
                let key = popup.key.clone();
                let generation = self.generation();
                if let Some(popup) = self.checklist.as_mut() {
                    popup.stage = ChecklistStage::Sending(generation);
                }
                return vec![Effect::UpdateIssue {
                    generation,
                    key,
                    form: vec![("description", description)],
                    attachments: Vec::new(),
                }];
            }
            _ => {}
        }
        Vec::new()
    }

    /// チェックリストの送信の結果。未実施なら切替を残して下の行にエラーを出し、取り直さない。成功なら閉じ、
    /// 結果不明・実施済みなら結果の文を出して、どちらも課題一覧・詳細・コメントを取り直す。
    fn on_checklist_written(&mut self, result: Result<String, WriteFailure>) -> Vec<Effect> {
        let Some(popup) = self.checklist.as_mut() else {
            return Vec::new();
        };
        match result {
            Ok(_) => self.checklist = None,
            Err(failure) if failure.write == Write::NotPerformed => {
                popup.stage = ChecklistStage::Editing;
                self.error = Some(format!("{}{}", failure.message, failure.write.sentence()));
                return Vec::new();
            }
            Err(failure) => {
                popup.stage =
                    ChecklistStage::Done(format!("{}{}", failure.message, failure.write.sentence()))
            }
        }
        let mut effects = self.refresh_issues();
        effects.extend(self.refresh_detail());
        effects.extend(self.refresh_comments());
        effects
    }

    /// 関連のタブの `a`: 開いている課題に関連課題を追加する入力欄を開く。
    fn open_add_related(&mut self) -> Vec<Effect> {
        if self.follow.is_some() {
            self.notice = Some("取得中です".to_string());
            return Vec::new();
        }
        let Some(key) = self.opened.clone() else {
            return Vec::new();
        };
        self.error = None;
        self.related_edit = Some(RelatedEdit {
            change: RelatedChange::Add,
            key,
            input: Input::default(),
            found: None,
            cursor: 0,
            target: None,
            stage: RelatedStage::Input,
        });
        Vec::new()
    }

    /// 関連のタブの `d`: 選んだ行の解除の確認を開く。行のない状態（取得中・失敗・ありません）では何もしない。
    fn open_remove_related(&mut self, cursor: usize) -> Vec<Effect> {
        if self.follow.is_some() {
            self.notice = Some("取得中です".to_string());
            return Vec::new();
        }
        let Fetched::Loaded(rows) = self.relation_rows(LinkTab::Related) else {
            return Vec::new();
        };
        let (Some(row), Some(key)) = (rows.into_iter().nth(cursor), self.opened.clone()) else {
            return Vec::new();
        };
        self.error = None;
        self.related_edit = Some(RelatedEdit {
            change: RelatedChange::Remove,
            key,
            input: Input::default(),
            found: None,
            cursor: 0,
            target: Some(row),
            stage: RelatedStage::Confirming,
        });
        Vec::new()
    }

    /// 関連課題の追加・解除のポップアップのキー。入力欄は `Enter` で探し、結果の一覧は `Enter` で選び（開いている
    /// 課題自身は断る）、確認は `y` で 1 回だけ送る。探している間は `Esc` だけ、送信中は受けない（`Ctrl+C` は
    /// `on_key` が受ける）。結果の文は `Esc` で閉じる。
    fn on_related_edit_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let Some(edit) = self.related_edit.as_mut() else {
            return Vec::new();
        };
        match &edit.stage {
            RelatedStage::Sending(_) => return Vec::new(),
            RelatedStage::Done(_) => {
                if key.code == KeyCode::Esc {
                    self.related_edit = None;
                }
                return Vec::new();
            }
            // 探している間の Esc は入力欄へ戻る（届いた応答は捨てる）。
            RelatedStage::Searching(_) => {
                if key.code == KeyCode::Esc {
                    edit.stage = RelatedStage::Input;
                }
                return Vec::new();
            }
            RelatedStage::Input | RelatedStage::Choosing | RelatedStage::Confirming => {}
        }
        // 未実施のエラーと断る文は次のキーで消す。
        self.error = None;
        self.notice = None;
        match edit.stage {
            RelatedStage::Input => match key.code {
                KeyCode::Esc => self.related_edit = None,
                KeyCode::Enter => {
                    let text = edit.input.value().trim().to_string();
                    if text.is_empty() {
                        return Vec::new();
                    }
                    let lookup = if is_issue_key(&text) {
                        RelatedLookup::Key(text)
                    } else {
                        RelatedLookup::Search(IssueQuery {
                            keyword: Some(text),
                            ..IssueQuery::default()
                        })
                    };
                    let generation = self.generation();
                    if let Some(edit) = self.related_edit.as_mut() {
                        edit.stage = RelatedStage::Searching(generation);
                    }
                    return vec![Effect::FindRelatedCandidates { generation, lookup }];
                }
                _ => {
                    edit.input.handle_event(&Event::Key(key));
                }
            },
            RelatedStage::Choosing => {
                let found = edit.found.as_deref().unwrap_or_default();
                let last = found.len().saturating_sub(1);
                match key.code {
                    KeyCode::Down | KeyCode::Char('j') => edit.cursor = (edit.cursor + 1).min(last),
                    KeyCode::Up | KeyCode::Char('k') => edit.cursor = edit.cursor.saturating_sub(1),
                    // 語を足して絞るため、入力を残して入力欄へ戻る。
                    KeyCode::Esc => edit.stage = RelatedStage::Input,
                    KeyCode::Enter => match found.get(edit.cursor).cloned() {
                        Some(row) if row.key == edit.key => {
                            self.notice =
                                Some("開いている課題自身は関連課題にできません".to_string());
                        }
                        Some(row) => {
                            edit.target = Some(row);
                            edit.stage = RelatedStage::Confirming;
                        }
                        None => {}
                    },
                    _ => {}
                }
            }
            RelatedStage::Confirming => match key.code {
                KeyCode::Char('y') => {
                    let Some(target_id) = edit.target.as_ref().map(|t| t.id) else {
                        return Vec::new();
                    };
                    let key = edit.key.clone();
                    let change = edit.change;
                    let generation = self.generation();
                    if let Some(edit) = self.related_edit.as_mut() {
                        edit.stage = RelatedStage::Sending(generation);
                    }
                    return vec![match change {
                        RelatedChange::Add => Effect::AddRelatedIssue {
                            generation,
                            key,
                            target_id,
                        },
                        RelatedChange::Remove => Effect::RemoveRelatedIssue {
                            generation,
                            key,
                            target_id,
                        },
                    }];
                }
                KeyCode::Char('n') | KeyCode::Esc => match edit.change {
                    RelatedChange::Add => edit.stage = RelatedStage::Choosing,
                    RelatedChange::Remove => self.related_edit = None,
                },
                _ => {}
            },
            _ => {}
        }
        Vec::new()
    }

    /// 関連課題の追加の相手の候補。探している要求の応答でなければ捨てる。失敗なら入力欄へ戻して下の行にエラー。
    fn on_related_candidates(
        &mut self,
        generation: u64,
        result: Result<Vec<IssueRow>, String>,
    ) -> Vec<Effect> {
        let Some(edit) = self
            .related_edit
            .as_mut()
            .filter(|e| e.stage == RelatedStage::Searching(generation))
        else {
            return Vec::new();
        };
        match result {
            Ok(issues) => {
                edit.found = Some(
                    issues
                        .iter()
                        .map(|i| RelationRow::from_issue(i, 0))
                        .collect(),
                );
                edit.cursor = 0;
                edit.stage = RelatedStage::Choosing;
            }
            Err(message) => {
                edit.stage = RelatedStage::Input;
                self.error = Some(message);
            }
        }
        Vec::new()
    }

    /// 関連課題の追加・解除の送信の結果。送信中の要求の応答でなければ捨てる。未実施なら下の行にエラーを出して
    /// 操作中（追加は結果の一覧、解除は関連のタブ）へ戻り、取り直さない。成功なら閉じ、結果不明・実施済みなら結果の文を
    /// 出して、どちらも詳細を取り直す（詳細が届くと関連も取り直す）。
    fn on_related_written(
        &mut self,
        generation: u64,
        result: Result<(), WriteFailure>,
    ) -> Vec<Effect> {
        let Some(edit) = self
            .related_edit
            .as_mut()
            .filter(|e| e.stage == RelatedStage::Sending(generation))
        else {
            return Vec::new();
        };
        match result {
            Ok(()) => self.related_edit = None,
            Err(failure) if failure.write == Write::NotPerformed => {
                match edit.change {
                    RelatedChange::Add => edit.stage = RelatedStage::Choosing,
                    RelatedChange::Remove => self.related_edit = None,
                }
                self.error = Some(format!("{}{}", failure.message, failure.write.sentence()));
                return Vec::new();
            }
            Err(failure) => {
                edit.stage =
                    RelatedStage::Done(format!("{}{}", failure.message, failure.write.sentence()))
            }
        }
        self.refresh_detail()
    }

    /// 添付のタブの `a`: 詳細のフォーカスなら課題の更新、コメントのフォーカスならコメントの追加のフォームを、添付の欄を
    /// 選んだ状態で開く。タブは開いたままなので、フォームを閉じると添付のタブに戻る。
    fn open_add_attachment(&mut self) -> Vec<Effect> {
        if self.follow.is_some() {
            self.notice = Some("取得中です".to_string());
            return Vec::new();
        }
        self.error = None;
        let effects = if self.focus == Focus::Comments {
            self.open_add_comment()
        } else {
            self.open_update()
        };
        if let Some(form) = self.create.as_mut() {
            form.field = CreateField::Attachments;
        }
        effects
    }

    /// 添付のタブの `x`: 選んだ添付の削除の確認を開く。行のない状態（取得中・失敗・ありません）では何もしない。
    fn open_delete_attachment(&mut self, cursor: usize) {
        if self.follow.is_some() {
            self.notice = Some("取得中です".to_string());
            return;
        }
        let Some((key, attachment)) = self.attachment_at(cursor) else {
            return;
        };
        self.error = None;
        self.attachment_delete = Some(AttachmentDelete {
            key,
            attachment,
            stage: AttachmentDeleteStage::Confirming,
        });
    }

    /// 添付の削除のポップアップのキー。確認は `y` で 1 回だけ送り、`n` か `Esc` で取り消す。送信中は受けない
    /// （`Ctrl+C` は `on_key` が受ける）。結果の文は `Esc` で閉じる。
    fn on_attachment_delete_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let Some(delete) = self.attachment_delete.as_ref() else {
            return Vec::new();
        };
        match (&delete.stage, key.code) {
            (AttachmentDeleteStage::Confirming, KeyCode::Char('y')) => {
                let key = delete.key.clone();
                let attachment_id = delete.attachment.id;
                let generation = self.generation();
                if let Some(delete) = self.attachment_delete.as_mut() {
                    delete.stage = AttachmentDeleteStage::Sending(generation);
                }
                return vec![Effect::DeleteAttachment {
                    generation,
                    key,
                    attachment_id,
                }];
            }
            (AttachmentDeleteStage::Confirming, KeyCode::Char('n') | KeyCode::Esc)
            | (AttachmentDeleteStage::Done(_), KeyCode::Esc) => self.attachment_delete = None,
            _ => {}
        }
        Vec::new()
    }

    /// 添付の削除の送信の結果。送信中の要求の応答でなければ捨てる。未実施なら添付のタブに戻って下の行にエラーを出し、
    /// 取り直さない。成功なら閉じてリンクのタブからもその添付の行を除き、結果不明・実施済みなら結果の文を出して、
    /// どちらも詳細とコメント（変更履歴が増える）を取り直す。
    fn on_attachment_deleted(
        &mut self,
        generation: u64,
        result: Result<(), WriteFailure>,
    ) -> Vec<Effect> {
        let Some(delete) = self
            .attachment_delete
            .as_mut()
            .filter(|d| d.stage == AttachmentDeleteStage::Sending(generation))
        else {
            return Vec::new();
        };
        match result {
            Ok(()) => {
                let deleted = delete.attachment.id;
                self.attachment_delete = None;
                // リンクのタブの行は開いたときに作ったきりなので、消した添付の行をここで除く。
                if let Some(popup) = self.links.as_mut() {
                    popup.links.retain(
                        |l| !matches!(l.target, LinkTarget::Attachment { id, .. } if id == deleted),
                    );
                }
            }
            Err(failure) => {
                let text = format!("{}{}", failure.message, failure.write.sentence());
                if failure.write == Write::NotPerformed {
                    self.attachment_delete = None;
                    self.error = Some(text);
                    return Vec::new();
                }
                delete.stage = AttachmentDeleteStage::Done(text);
            }
        }
        let mut effects = self.refresh_detail();
        effects.extend(self.refresh_comments());
        effects
    }

    /// 履歴の1つ前の課題へ戻る。履歴が空なら何もしない。
    fn go_back(&mut self) -> Vec<Effect> {
        match self.history.last().cloned() {
            Some(key) => self.follow_issue(key, true),
            None => Vec::new(),
        }
    }

    /// 課題 `key` の詳細を要求する。表示は取得が成功するまで今の課題のまま（`on_followed`）。
    fn follow_issue(&mut self, key: String, back: bool) -> Vec<Effect> {
        self.error = None;
        let target = DetailTarget {
            generation: self.generation(),
            key,
        };
        self.follow = Some(Follow {
            target: target.clone(),
            back,
        });
        vec![Effect::FetchIssueDetail { target }]
    }

    /// たどる詳細の応答。成功なら開いている課題と履歴を変え、本文の先頭と最新のコメントから出す。
    /// 失敗なら今の課題の表示を保ってエラーを出す（履歴は変えない）。
    fn on_followed(&mut self, result: Result<IssueDetail, String>) -> Vec<Effect> {
        let Some(follow) = self.follow.take() else {
            return Vec::new();
        };
        let detail = match result {
            Ok(detail) => detail,
            Err(message) => {
                self.error = Some(message);
                return Vec::new();
            }
        };
        let previous = self.opened.replace(follow.target.key.clone());
        self.family_cursor_key = None;
        if follow.back {
            self.history.pop();
        } else {
            self.history.extend(previous);
        }
        // 詳細の画面から開いたプロジェクトのポップアップの間なら閉じず、Esc でたどった課題の詳細へ戻す。
        if self.focus == Focus::Projects {
            self.projects_return = Some(Focus::Detail);
        } else {
            self.focus = Focus::Detail;
        }
        self.links = None;
        self.detail = DetailPanel::default();
        let relations = self.fetch_relations(&detail);
        self.detail.shown = Some(detail);
        self.comments = CommentsPanel::default();
        let mut effects = vec![
            relations,
            self.fetch_comments(follow.target.key, CommentFetch::Newest, true),
        ];
        effects.extend(self.load_body_images(true));
        effects
    }

    /// 本文の幅が `width` のとき、課題の本文と表示中のコメントの本文の中に出す画像の添付と場所の幅
    /// （課題の本文、コメントの順。同じ組は 1 件）。
    pub fn body_images(&self, width: u16) -> Vec<(&Attachment, u16)> {
        let description = self.detail.shown.as_ref().map(|d| d.description.as_str());
        let bodies = description.into_iter().chain(self.shown_comment_body());
        self.images_in(bodies, width)
    }

    /// 開いている課題の、表示中のコメントの本文。コメントが 0 件なら空文字、コメントが届く前は `None`。
    fn shown_comment_body(&self) -> Option<&str> {
        self.comments
            .shown
            .as_ref()
            .filter(|w| self.opened.as_ref() == Some(&w.key))
            .map(|w| w.current().map_or("", |c| c.content.as_str()))
    }

    /// 幅 `width` の `bodies` の中に出す画像の添付と場所の幅（本文の順、同じ組は 1 件）。対象は、画像が有効なときの
    /// Markdown の課題の本文とコメントの本文の、画像を出せる場所（`inline_image_places`）にある、対象の形式と大きさの
    /// 添付の画像。
    fn images_in<'a>(
        &self,
        bodies: impl IntoIterator<Item = &'a str>,
        width: u16,
    ) -> Vec<(&Attachment, u16)> {
        if !self.images.enabled || !self.opened_is_markdown() {
            return Vec::new();
        }
        let Some(detail) = self
            .detail
            .shown
            .as_ref()
            .filter(|d| self.opened.as_ref() == Some(&d.key))
        else {
            return Vec::new();
        };
        let candidates: Vec<&Attachment> = detail
            .attachments
            .iter()
            .filter(|a| is_body_image(a))
            .collect();
        let names: Vec<&str> = candidates.iter().map(|a| a.name.as_str()).collect();
        // 描画と同じく、無害化した本文で位置を決める。
        let mut found: Vec<(&Attachment, u16)> = Vec::new();
        for body in bodies {
            for (name, place) in inline_image_places(&sanitize(body), &names, width) {
                if let Some(attachment) = candidates.iter().find(|a| a.name == name)
                    && !found
                        .iter()
                        .any(|f| (f.0.id, f.1) == (attachment.id, place))
                {
                    found.push((attachment, place));
                }
            }
        }
        found
    }

    /// 今の本文の幅で、課題の本文と表示中のコメントが使う画像（`BodyImages::ready` のキー）。
    fn used_images(&self) -> Vec<(u64, u16)> {
        let images = self.body_images(self.images.width);
        images.iter().map(|(a, width)| (a.id, *width)).collect()
    }

    /// 課題の本文と表示中のコメントの画像を要求する（`load_images`）。
    fn load_body_images(&mut self, missing: bool) -> Vec<Effect> {
        let images = self.used_images();
        self.load_images(images, missing)
    }

    /// 表示中のコメントの画像だけを要求する（コメントの窓が届いた、コメントを移った）。課題の本文の画像を
    /// 含めると、失敗した画像をコメントを移るたびに取り直してしまう。
    fn load_comment_images(&mut self) -> Vec<Effect> {
        let images = self
            .images_in(self.shown_comment_body(), self.images.width)
            .iter()
            .map(|(a, width)| (a.id, *width))
            .collect();
        self.load_images(images, true)
    }

    /// `images`（添付の id と場所の幅）のうち、同じ添付が要求中でなく、変換済みがないものを要求する。`missing` が
    /// 偽なら、別の幅の変換済みがあるもの（本文の幅の変更）だけ。幅が分からないうちは要求しない
    /// （幅が分かったときに要求する）。
    fn load_images(&mut self, images: Vec<(u64, u16)>, missing: bool) -> Vec<Effect> {
        // 課題一覧の画面では本文を出さないので要求しない（詳細の画面に戻ったときに要求する）。
        if !self.images.enabled || !self.detail_screen_shown() {
            return Vec::new();
        }
        if self.images.width == 0 {
            return Vec::new();
        }
        let Some(key) = self.detail.shown.as_ref().map(|d| d.key.clone()) else {
            return Vec::new();
        };
        let mut effects = Vec::new();
        for (id, width) in images {
            let ready = &self.images.ready;
            let wanted = !ready.contains_key(&(id, width))
                && (missing || ready.keys().any(|(ready_id, _)| *ready_id == id));
            if wanted && self.images.pending.insert(id) {
                effects.push(Effect::LoadBodyImage {
                    key: key.clone(),
                    id,
                    width,
                });
            }
        }
        effects
    }

    /// 本文の画像の応答。別の課題の応答と、今の画面が使わない幅の応答は捨てる。続けて、同じ画像の今の画面で要る
    /// 残りの幅を要求する。失敗は文字のままで、続けて要求しない。
    fn on_body_image_loaded(
        &mut self,
        key: String,
        id: u64,
        width: u16,
        result: Result<BodyImage, String>,
    ) -> Vec<Effect> {
        self.images.pending.remove(&id);
        if self.detail.shown.as_ref().is_none_or(|d| d.key != key) {
            return Vec::new();
        }
        let Ok(image) = result else {
            return Vec::new();
        };
        let mut used = self.used_images();
        if used.contains(&(id, width)) {
            let drawn = false;
            let images = &mut self.images;
            images
                .ready
                .insert((id, width), ReadyImage { image, drawn });
            if images.ready.len() > BODY_IMAGE_CACHE_LIMIT {
                // 届くまで代わりに出している別の幅のものも残す。
                let shown: Vec<(u64, u16)> = used
                    .iter()
                    .filter_map(|(id, width)| images.ready_for(*id, *width, |_| true))
                    .map(|(key, _)| key)
                    .collect();
                images.ready.retain(|key, _| shown.contains(key));
            }
        }
        used.retain(|(used_id, _)| *used_id == id);
        self.load_images(used, true)
    }

    /// editor から戻ると画面を消すので、変換済みの画像を捨てて表示中の本文とコメントの画像を作り直す
    /// （kitty graphics の画像のデータを送り直すため）。
    fn rebuild_body_images(&mut self) -> Vec<Effect> {
        self.images.ready.clear();
        self.load_body_images(true)
    }

    fn generation(&mut self) -> u64 {
        self.next_generation += 1;
        self.next_generation
    }

    fn fetch_projects(&mut self) -> Effect {
        let generation = self.generation();
        self.projects_pending = Some(generation);
        Effect::FetchProjects { generation }
    }

    /// プロジェクトを切り替える。保持したページを捨て、名前の解決から始める。
    fn open_project(&mut self, project: String, origin: ProjectOrigin) -> Effect {
        let generation = self.generation();
        self.error = None;
        self.focus = Focus::Issues;
        self.projects_return = None;
        self.opened = None;
        self.forget_history();
        self.detail = DetailPanel::default();
        self.comments = CommentsPanel::default();
        self.issue_list = Some(IssueList {
            project: project.clone(),
            origin,
            resolved: None,
            conditions: SearchConditions::default(),
            generation,
            pages: BTreeMap::new(),
            page: 0,
            total: None,
            pending: Some(Pending {
                target: IssueTarget {
                    generation,
                    page: 0,
                },
                refresh: false,
            }),
        });
        Effect::ResolveProject {
            generation,
            project,
            status_names: self.status_names.clone(),
        }
    }

    fn refresh_issues(&mut self) -> Vec<Effect> {
        let generation = self.generation();
        let Some(list) = self.issue_list.as_mut() else {
            return Vec::new();
        };
        self.error = None;
        let Some(query) = list.query() else {
            let (project, origin) = (list.project.clone(), list.origin);
            return vec![self.open_project(project, origin)];
        };
        let target = IssueTarget {
            generation,
            page: list.page,
        };
        list.pending = Some(Pending {
            target,
            refresh: true,
        });
        vec![Effect::FetchIssues {
            target,
            query,
            with_count: true,
        }]
    }

    /// `destination` が返すページへ移る。行き先がない、表示中のページのまま、取得中なら何もしない。
    fn go_to_page(&mut self, destination: impl FnOnce(&IssueList) -> Option<u64>) -> Vec<Effect> {
        let Some(list) = self.issue_list.as_mut() else {
            return Vec::new();
        };
        let Some(query) = list.query() else {
            return Vec::new();
        };
        if list.pending.is_some() {
            return Vec::new();
        }
        let Some(page) = destination(list).filter(|page| *page != list.page) else {
            return Vec::new();
        };
        if list.page_count().is_some_and(|count| page >= count) {
            return Vec::new();
        }
        self.error = None;
        // 訪問済みのページは取得し直さず、選択位置ごと戻る。
        if list.pages.contains_key(&page) {
            list.page = page;
            return Vec::new();
        }
        let target = IssueTarget {
            generation: list.generation,
            page,
        };
        list.pending = Some(Pending {
            target,
            refresh: false,
        });
        vec![Effect::FetchIssues {
            target,
            query,
            with_count: list.total.is_none(),
        }]
    }

    /// ポップアップに出すプロジェクト。検索の欄の入力を名前かキーに含むもの（大文字と小文字を区別しない）。
    pub fn filtered_projects(&self) -> Vec<&Project> {
        let filter = self.project_filter.value().to_lowercase();
        self.projects
            .iter()
            .filter(|p| {
                p.name.to_lowercase().contains(&filter) || p.key.to_lowercase().contains(&filter)
            })
            .collect()
    }

    /// 課題一覧を出しているプロジェクトか。
    fn is_opened_project(&self, project: &Project) -> bool {
        let Some(list) = self.issue_list.as_ref() else {
            return false;
        };
        match &list.resolved {
            Some(r) => project.id == r.project.id,
            None => project.key == list.project || project.id.to_string() == list.project,
        }
    }

    /// ポップアップのカーソルを合わせるプロジェクトの、絞り込んだ一覧での位置。詳細の画面から開いたときは
    /// 開いている課題のプロジェクト、課題一覧の画面から開いたときは課題一覧を出しているプロジェクト。
    fn popup_project_index(&self) -> Option<usize> {
        let projects = self.filtered_projects();
        if self.projects_return.is_some() {
            let (key, _) = self.opened.as_deref()?.rsplit_once('-')?;
            projects.iter().position(|p| p.key == key)
        } else {
            projects.iter().position(|p| self.is_opened_project(p))
        }
    }

    /// 詳細の画面を出しているか（詳細の画面から開いたプロジェクトのポップアップの間を含む）。
    pub fn detail_screen_shown(&self) -> bool {
        self.projects_return
            .unwrap_or(self.focus)
            .on_detail_screen()
    }
}

/// スクロールの位置を `delta` 行動かし、`0..=max` に収める。
fn scrolled(scroll: u16, delta: isize, max: u16) -> u16 {
    let scroll = usize::from(scroll).saturating_add_signed(delta);
    u16::try_from(scroll).unwrap_or(u16::MAX).min(max)
}

/// `GET /issues/:key/comments` の応答から、コメントを得る（応答の順のまま）。
/// 本文（`description`）の変更履歴は、ここで一度だけ行単位の差分にする（描画のたびに計算しない）。
pub fn parse_comments(value: &Value) -> Option<Vec<Comment>> {
    value
        .as_array()?
        .iter()
        .map(|comment| {
            let changes = match comment.get("changeLog") {
                Some(Value::Array(items)) => items.iter().map(parse_change).collect(),
                _ => Vec::new(),
            };
            Some(Comment {
                id: comment.get("id")?.as_u64()?,
                author: name(comment, "createdUser"),
                author_id: comment
                    .get("createdUser")
                    .and_then(|u| u.get("id"))
                    .and_then(Value::as_u64),
                created: text(comment, "created"),
                content: text(comment, "content"),
                changes,
            })
        })
        .collect()
}

fn parse_change(change: &Value) -> CommentChange {
    let field = text(change, "field");
    let original = value_text(change.get("originalValue"));
    let new = value_text(change.get("newValue"));
    if field == "description" {
        CommentChange::Description(description_diff(&original, &new))
    } else {
        CommentChange::Field {
            field,
            original,
            new,
        }
    }
}

/// 変更前後の本文の、行単位の差分。変更のない行も含めて、前から順に並べる。長さの上限は設けない。
pub fn description_diff(original: &str, new: &str) -> Vec<DiffLine> {
    similar::TextDiff::from_lines(original, new)
        .iter_all_changes()
        .map(|change| DiffLine {
            tag: change.tag(),
            text: change
                .value()
                .strip_suffix('\n')
                .unwrap_or(change.value())
                .to_string(),
        })
        .collect()
}

/// 変更履歴の値。文字列はそのまま、null とないときは空文字、それ以外は JSON の表記。
fn value_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(v) => v.to_string(),
    }
}

/// `GET /projects` の応答から、プロジェクトの一覧を得る。
pub fn parse_projects(value: &Value) -> Option<Vec<Project>> {
    value.as_array()?.iter().map(parse_project).collect()
}

/// `GET /projects/:p` の応答（1件）から、プロジェクトを得る。
pub fn parse_project(value: &Value) -> Option<Project> {
    Some(Project {
        id: value.get("id")?.as_u64()?,
        key: value.get("projectKey")?.as_str()?.to_string(),
        name: value.get("name")?.as_str()?.to_string(),
        markdown: value.get("textFormattingRule").and_then(Value::as_str) == Some("markdown"),
        subtasking_enabled: value.get("subtaskingEnabled").and_then(Value::as_bool) == Some(true),
        grandchild_issue_enabled: value.get("grandchildIssueEnabled").and_then(Value::as_bool)
            == Some(true),
    })
}

/// 状態、ユーザー、マイルストーンの一覧の応答から、検索のダイアログの候補を得る。
pub fn parse_candidates(value: &Value) -> Option<Vec<Candidate>> {
    value
        .as_array()?
        .iter()
        .map(|item| {
            Some(Candidate {
                id: item.get("id")?.as_u64()?,
                name: item.get("name")?.as_str()?.to_string(),
            })
        })
        .collect()
}

/// 作成のフォームの候補（種別、優先度、ユーザー、マイルストーンの一覧の応答）と、
/// 作業ディレクトリの設定 `issue.create` を ID に解決した初期値。名前は候補の `name` の完全一致
/// （`bl-cli issue create` と同じ規則）、担当者の `self` は `myself_id`。一致しない名前（入力エラー）は
/// 設定のキーを示す文を `defaults_error` に入れ、その項目を空にする。設定がない項目は、種別は候補の先頭、
/// 優先度は候補にあれば「中」（`DEFAULT_PRIORITY_ID`）、担当者は空にする。応答の形の誤りは `Err`。
pub fn create_options(
    defaults: &IssueCreateSettings,
    issue_types: &Value,
    priorities: &Value,
    users: &Value,
    milestones: &Value,
    myself_id: u64,
) -> Result<CreateOptions, Error> {
    let list = |value: &Value, what: &str| {
        parse_candidates(value)
            .ok_or_else(|| Error::network(format!("Backlog の{what}一覧の応答の形が違います")))
    };
    let mut errors = Vec::new();
    let mut resolve = |name: Option<&str>, value: &Value, source: &str, item: &str| {
        let Some(name) = name else {
            return Ok(None);
        };
        match resolve_id(value, name, source, item) {
            Ok(id) => Ok(Some(id)),
            Err(err) if matches!(err.kind, ErrorKind::Input) => {
                errors.push(err.message);
                Ok(None)
            }
            Err(err) => Err(err),
        }
    };
    let issue_type_candidates = list(issue_types, "種別")?;
    let priority_candidates = list(priorities, "優先度")?;
    let issue_type_id = match defaults.issue_type.as_deref() {
        None => issue_type_candidates.first().map(|c| c.id),
        name => resolve(name, issue_types, "issue.create.issueType", "種別")?,
    };
    let priority_id = match defaults.priority.as_deref() {
        None => priority_candidates
            .iter()
            .map(|c| c.id)
            .find(|id| *id == DEFAULT_PRIORITY_ID),
        name => resolve(name, priorities, "issue.create.priority", "優先度")?,
    };
    let assignee_id = match defaults.assignee.as_deref() {
        Some(SELF_ASSIGNEE) => Some(myself_id),
        name => resolve(name, users, "issue.create.assignee", "担当者")?,
    };
    Ok(CreateOptions {
        issue_type_id,
        priority_id,
        assignee_id,
        defaults_error: (!errors.is_empty()).then(|| format!("入力エラー: {}", errors.join("。"))),
        candidates: CreateCandidates {
            issue_types: issue_type_candidates,
            priorities: priority_candidates,
            statuses: Vec::new(),
            resolutions: Vec::new(),
            users: list(users, "ユーザー")?,
            milestones: list(milestones, "マイルストーン")?,
            myself_id,
        },
    })
}

/// `GET /issues/:key` の応答から、課題の詳細を得る。値がない項目（担当者、本文など）は空文字か空の配列にする。
pub fn parse_issue_detail(issue: &Value) -> Option<IssueDetail> {
    issue.as_object()?;
    let id = |key: &str| issue.get(key)?.get("id")?.as_u64();
    let color = |key: &str| issue.get(key).map(|v| text(v, "color")).unwrap_or_default();
    let number = |key: &str| match issue.get(key) {
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    Some(IssueDetail {
        id: issue.get("id").and_then(Value::as_u64).unwrap_or(0),
        key: text(issue, "issueKey"),
        summary: text(issue, "summary"),
        issue_type: name(issue, "issueType"),
        issue_type_color: color("issueType"),
        status: name(issue, "status"),
        status_color: color("status"),
        status_id: id("status"),
        priority: name(issue, "priority"),
        priority_id: id("priority"),
        assignee: name(issue, "assignee"),
        categories: names(issue, "category"),
        milestones: names(issue, "milestone"),
        resolution: name(issue, "resolution"),
        estimated_hours: number("estimatedHours"),
        actual_hours: number("actualHours"),
        start_date: text(issue, "startDate"),
        due_date: text(issue, "dueDate"),
        created_user: name(issue, "createdUser"),
        created: text(issue, "created"),
        description: text(issue, "description"),
        attachments: attachments(issue),
        parent_issue_id: issue.get("parentIssueId").and_then(Value::as_u64),
    })
}

/// 課題の `attachments[]`（id、名前、大きさ、登録者、登録日時）。id か名前がない項目は飛ばす。
fn attachments(issue: &Value) -> Vec<Attachment> {
    let Some(Value::Array(items)) = issue.get("attachments") else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|a| {
            Some(Attachment {
                id: a.get("id")?.as_u64()?,
                name: a.get("name")?.as_str()?.to_string(),
                size: a.get("size").and_then(Value::as_u64).unwrap_or(0),
                created_user: name(a, "createdUser"),
                created: text(a, "created"),
            })
        })
        .collect()
}

/// `GET /issues/:key` の応答から、更新のフォームの初期値（課題の現在の値）を得る。
/// 日付は先頭10文字（`yyyy-MM-dd`）、null の本文と日付は空文字、マイルストーンは ID の昇順。
pub fn parse_issue_values(issue: &Value) -> Option<NewIssue> {
    let id = |key: &str| issue.get(key)?.get("id")?.as_u64();
    let date = |key: &str| text(issue, key).chars().take(10).collect();
    let mut milestone_ids = match issue.get("milestone") {
        Some(Value::Array(items)) => items
            .iter()
            .map(|m| m.get("id")?.as_u64())
            .collect::<Option<Vec<_>>>()?,
        _ => Vec::new(),
    };
    milestone_ids.sort_unstable();
    Some(NewIssue {
        project_id: issue.get("projectId")?.as_u64()?,
        summary: text(issue, "summary"),
        description: text(issue, "description"),
        issue_type_id: id("issueType"),
        priority_id: id("priority"),
        status_id: id("status"),
        resolution_id: id("resolution"),
        assignee_id: id("assignee"),
        start_date: date("startDate"),
        due_date: date("dueDate"),
        milestone_ids,
        parent_issue_id: None,
    })
}

/// `GET /issues` の応答から、課題一覧の行を得る。
pub fn parse_issues(value: &Value) -> Option<Vec<IssueRow>> {
    value
        .as_array()?
        .iter()
        .map(|issue| {
            issue.as_object()?;
            let color = |key: &str| issue.get(key).map(|v| text(v, "color")).unwrap_or_default();
            Some(IssueRow {
                id: issue.get("id").and_then(Value::as_u64).unwrap_or(0),
                key: text(issue, "issueKey"),
                project_id: issue.get("projectId")?.as_u64()?,
                issue_type: name(issue, "issueType"),
                issue_type_color: color("issueType"),
                status: name(issue, "status"),
                status_color: color("status"),
                priority: name(issue, "priority"),
                priority_id: issue
                    .get("priority")
                    .and_then(|v| v.get("id"))
                    .and_then(Value::as_u64),
                assignee: name(issue, "assignee"),
                updated: text(issue, "updated"),
                summary: text(issue, "summary"),
                categories: names(issue, "category"),
                milestones: names(issue, "milestone"),
                start_date: text(issue, "startDate"),
                due_date: text(issue, "dueDate"),
                created_user: name(issue, "createdUser"),
                created: text(issue, "created"),
                parent_issue_id: issue.get("parentIssueId").and_then(Value::as_u64),
                status_id: issue
                    .get("status")
                    .and_then(|v| v.get("id"))
                    .and_then(Value::as_u64),
                child_issue_summary: issue.get("childIssueSummary").and_then(|v| {
                    Some(ChildIssueSummary {
                        closed: v.get("closed")?.as_u64()?,
                        total: v.get("total")?.as_u64()?,
                    })
                }),
            })
        })
        .collect()
}

/// `v[key]` の文字列。文字列でない、ないときは空文字。
fn text(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    }
}

/// `v[key].name` の文字列。ないときは空文字。
fn name(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|v| v.get("name"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// `v[key]` の配列の各要素の `name`（`name` がない要素は空文字）。配列でないときは空。
fn names(v: &Value, key: &str) -> Vec<String> {
    match v.get(key) {
        Some(Value::Array(items)) => items.iter().map(|item| text(item, "name")).collect(),
        _ => Vec::new(),
    }
}

/// 項目へ移る Shift+英字か。端末によっては Shift の印なしの大文字で届くので、印なしも受け付ける。
fn is_field_shortcut(c: char, modifiers: KeyModifiers) -> bool {
    c.is_ascii_uppercase() && modifiers.difference(KeyModifiers::SHIFT).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// テストのスペースの URL（架空の host）。
    const SPACE_URL: &str = "https://space.example.com";

    fn key(code: KeyCode) -> Msg {
        Msg::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn project(id: u64, key: &str) -> Project {
        Project {
            id,
            key: key.to_string(),
            name: format!("{key} の名前"),
            markdown: true,
            subtasking_enabled: true,
            grandchild_issue_enabled: true,
        }
    }

    fn rows(prefix: &str, n: usize) -> Vec<IssueRow> {
        (0..n)
            .map(|i| IssueRow {
                id: 1,
                key: format!("{prefix}-{i}"),
                project_id: 1,
                issue_type: "タスク".to_string(),
                issue_type_color: "#7ea800".to_string(),
                status: "未対応".to_string(),
                status_color: "#ed8077".to_string(),
                priority: "中".to_string(),
                priority_id: Some(3),
                assignee: String::new(),
                updated: "2026-12-01T00:00:00Z".to_string(),
                summary: format!("件名 {i}"),
                categories: Vec::new(),
                milestones: Vec::new(),
                start_date: String::new(),
                due_date: String::new(),
                created_user: String::new(),
                created: String::new(),
                parent_issue_id: None,
                status_id: Some(1),
                child_issue_summary: None,
            })
            .collect()
    }

    /// 起動してプロジェクト一覧が届いた状態。
    fn started() -> State {
        let (mut state, effects) = State::new(
            Startup::Popup { notice: None },
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        let Effect::FetchProjects { generation } = effects[0] else {
            panic!("{effects:?}");
        };
        state.update(Msg::ProjectsLoaded {
            generation,
            result: Ok((
                "スペース".to_string(),
                vec![project(1, "AAA"), project(2, "BBB")],
            )),
        });
        state
    }

    /// 選択中のプロジェクトを Enter で開き、名前の解決の結果を返して、課題一覧の要求を得る
    /// （ポップアップで選んだので、状態ファイルへの保存も出る）。
    fn open_selected(state: &mut State) -> Effect {
        let effects = state.update(key(KeyCode::Enter));
        let [
            Effect::ResolveProject {
                generation,
                project: key,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        let resolved = state
            .projects
            .iter()
            .find(|p| &p.key == key)
            .unwrap()
            .clone();
        let saved_key = resolved.key.clone();
        let effects = state.update(Msg::ProjectResolved {
            generation: *generation,
            result: Ok(Resolved {
                project: resolved,
                status_ids: Vec::new(),
                open_status_ids: vec![11, 12],
            }),
        });
        let [effect, Effect::SaveLastProject { key }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(key, &saved_key);
        effect.clone()
    }

    fn target_of(effect: &Effect) -> IssueTarget {
        let Effect::FetchIssues { target, .. } = effect else {
            panic!("{effect:?}");
        };
        *target
    }

    fn shown_keys(state: &State) -> Vec<String> {
        state
            .issue_list
            .as_ref()
            .and_then(IssueList::current)
            .map(|p| p.issues.iter().map(|i| i.key.clone()).collect())
            .unwrap_or_default()
    }

    #[test]
    fn response_for_previous_project_is_discarded_after_switching() {
        let mut state = started();
        let old = target_of(&open_selected(&mut state));

        // 応答が届く前に、ポップアップで別のプロジェクトへ切り替える。
        state.update(ctrl_key('p'));
        state.update(key(KeyCode::Down));
        let new = target_of(&open_selected(&mut state));

        // 旧プロジェクトの応答が後から届いても、表示に反映しない。
        state.update(Msg::IssuesLoaded {
            target: old,
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        assert_eq!(shown_keys(&state), Vec::<String>::new());

        // 新しいプロジェクトの応答は反映する。
        state.update(Msg::IssuesLoaded {
            target: new,
            result: Ok(IssuePage {
                issues: rows("BBB", 2),
                total: Some(2),
            }),
        });
        assert_eq!(shown_keys(&state), vec!["BBB-0", "BBB-1"]);
    }

    #[test]
    fn startup_project_prefers_workdir_then_remembered_then_popup() {
        let some = |key: &str| Some(key.to_string());
        assert_eq!(
            startup_project(some("WORK"), Ok(some("LAST"))),
            Startup::Workdir("WORK".to_string())
        );
        // 作業ディレクトリの project があれば、壊れた状態ファイルは知らせない。
        assert_eq!(
            startup_project(some("WORK"), Err("壊れています".to_string())),
            Startup::Workdir("WORK".to_string())
        );
        assert_eq!(
            startup_project(None, Ok(some("LAST"))),
            Startup::Remembered("LAST".to_string())
        );
        // ファイルがない（または profile の値がない）なら、何も言わずにポップアップ。
        assert_eq!(
            startup_project(None, Ok(None)),
            Startup::Popup { notice: None }
        );
        assert_eq!(
            startup_project(None, Err("壊れています".to_string())),
            Startup::Popup {
                notice: Some("壊れています".to_string())
            }
        );
    }

    /// `startup` で起動し、名前の解決の要求に `result` を返した結果の通信。
    fn resolve_at_startup(
        startup: Startup,
        result: Result<Resolved, String>,
    ) -> (State, Vec<Effect>) {
        let (mut state, effects) = State::new(
            startup,
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        let [_, _, Effect::ResolveProject { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let effects = state.update(Msg::ProjectResolved {
            generation: *generation,
            result,
        });
        (state, effects)
    }

    #[test]
    fn last_project_is_saved_only_when_chosen_in_popup_and_resolved() {
        // ポップアップで選び、名前の解決に成功したら、解決後のキーを保存する（open_selected が確かめる）。
        let mut state = started();
        open_selected(&mut state);

        // 名前の解決に失敗したら保存しない。
        let mut state = started();
        let generation = resolve_generation(&mut state);
        let effects = state.update(Msg::ProjectResolved {
            generation,
            result: Err("API エラー: 見つかりません".to_string()),
        });
        assert_eq!(effects, Vec::new());

        // 作業ディレクトリの project や、覚えたプロジェクトで開いたときは保存しない。
        for startup in [
            Startup::Workdir("AAA".to_string()),
            Startup::Remembered("AAA".to_string()),
        ] {
            let (_, effects) = resolve_at_startup(
                startup,
                Ok(Resolved {
                    project: project(1, "AAA"),
                    status_ids: Vec::new(),
                    open_status_ids: vec![11, 12],
                }),
            );
            assert!(
                matches!(effects.as_slice(), [Effect::FetchIssues { .. }]),
                "{effects:?}"
            );
        }
    }

    #[test]
    fn remembered_project_that_cannot_be_opened_leaves_the_popup_open_with_error() {
        let (mut state, effects) = resolve_at_startup(
            Startup::Remembered("GONE".to_string()),
            Err("API エラー: プロジェクトがありません".to_string()),
        );
        assert_eq!(effects, Vec::new());
        assert_eq!(state.focus, Focus::Projects);
        assert!(state.issue_list.is_none());
        let error = state.error.clone().unwrap();
        assert!(
            error.contains("GONE") && error.contains("プロジェクトがありません"),
            "{error}"
        );
        // プロジェクト一覧が後から届いても、エラーは残る。
        state.update(Msg::ProjectsLoaded {
            generation: 1,
            result: Ok(("スペース".to_string(), vec![project(1, "AAA")])),
        });
        assert_eq!(state.error, Some(error));
        // 課題一覧がないので、Esc で閉じない。
        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Projects);
        // ポップアップで選べば開き、保存する。
        target_of(&open_selected(&mut state));
        assert_eq!(state.error, None);

        // 取得中に `?` で開いたヘルプは、失敗が届いてポップアップに戻るときに閉じる。
        let (mut state, effects) = State::new(
            Startup::Remembered("GONE".to_string()),
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        let [_, _, Effect::ResolveProject { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(char_key('?'));
        assert!(state.help.is_some());
        state.update(Msg::ProjectResolved {
            generation: *generation,
            result: Err("API エラー: プロジェクトがありません".to_string()),
        });
        assert_eq!(state.focus, Focus::Projects);
        assert!(state.help.is_none());
    }

    #[test]
    fn unreadable_state_file_starts_with_popup_and_a_notice_once() {
        let (mut state, effects) = State::new(
            Startup::Popup {
                notice: Some(
                    "状態ファイルが壊れています（EOF while parsing）: state.json".to_string(),
                ),
            },
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        assert!(matches!(
            effects.as_slice(),
            [Effect::FetchProjects { .. }, Effect::FetchMyself]
        ));
        assert_eq!(state.focus, Focus::Projects);
        assert!(state.notice.as_deref().unwrap().contains("壊れています"));
        // 次のキーで消える。
        state.update(key(KeyCode::Down));
        assert_eq!(state.notice, None);
    }

    #[test]
    fn failed_save_of_last_project_is_shown_and_the_list_keeps_working() {
        let mut state = with_issue_list();
        state.update(Msg::LastProjectSaved {
            result: Err("状態ファイルが壊れています（EOF while parsing）: state.json".to_string()),
        });
        assert!(state.error.as_deref().unwrap().contains("壊れています"));
        assert_eq!(state.focus, Focus::Issues);
        state.update(key(KeyCode::Down));
        assert_eq!(
            state
                .issue_list
                .as_ref()
                .unwrap()
                .current()
                .unwrap()
                .selected,
            1
        );
        // 成功なら何も出さない。
        let mut state = with_issue_list();
        state.update(Msg::LastProjectSaved { result: Ok(()) });
        assert_eq!((state.error.clone(), state.notice.clone()), (None, None));
    }

    #[test]
    fn startup_opens_project_popup_without_project_and_list_with_project() {
        let (state, effects) = State::new(
            Startup::Popup { notice: None },
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        assert_eq!(state.focus, Focus::Projects);
        assert!(matches!(
            effects.as_slice(),
            [Effect::FetchProjects { .. }, Effect::FetchMyself]
        ));

        let (state, effects) = State::new(
            Startup::Workdir("AAA".to_string()),
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        assert_eq!(state.focus, Focus::Issues);
        assert!(
            matches!(
                effects.as_slice(),
                [
                    Effect::FetchProjects { .. },
                    Effect::FetchMyself,
                    Effect::ResolveProject { .. }
                ]
            ),
            "{effects:?}"
        );
    }

    #[test]
    fn project_popup_switches_project_or_closes_for_the_shown_one() {
        let mut state = with_issue_list();
        // Ctrl+P でポップアップを開くと、表示中のプロジェクトに合わせて開く。Esc で閉じる。
        assert!(matches!(
            state.update(ctrl_key('p')).as_slice(),
            [Effect::FetchProjects { .. }]
        ));
        assert_eq!((state.focus, state.project_cursor), (Focus::Projects, 0));
        assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
        assert_eq!(state.focus, Focus::Issues);
        // P では開かない。
        assert_eq!(state.update(char_key('P')), Vec::new());
        assert_eq!(state.focus, Focus::Issues);
        // 表示中のプロジェクトを確定しても、取得し直さずに閉じる。
        state.update(ctrl_key('p'));
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert_eq!(state.focus, Focus::Issues);
        assert_eq!(shown_keys(&state)[0], "P0-0");
        // 別のプロジェクトを確定すると、その課題一覧を取得する。
        state.update(ctrl_key('p'));
        state.update(key(KeyCode::Down));
        let effects = state.update(key(KeyCode::Enter));
        let [Effect::ResolveProject { project, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(project, "BBB");
        assert_eq!(state.focus, Focus::Issues);
        // 詳細の画面でも Ctrl+P で開く（課題一覧のプロジェクトの課題なら、カーソルはそのプロジェクト）。
        let mut state = with_issue_list();
        state.update(key(KeyCode::Enter));
        state.update(ctrl_key('p'));
        assert_eq!((state.focus, state.project_cursor), (Focus::Projects, 0));
    }

    /// 起動し、名前の違う3つのプロジェクトの一覧が届いた状態（ポップアップ、課題一覧なし）。
    fn started_with_named_projects() -> State {
        let (mut state, effects) = State::new(
            Startup::Popup { notice: None },
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        let Effect::FetchProjects { generation } = effects[0] else {
            panic!("{effects:?}");
        };
        let named = |id: u64, key: &str, name: &str| Project {
            id,
            key: key.to_string(),
            name: name.to_string(),
            markdown: true,
            subtasking_enabled: true,
            grandchild_issue_enabled: true,
        };
        state.update(Msg::ProjectsLoaded {
            generation,
            result: Ok((
                "スペース".to_string(),
                vec![
                    named(1, "BLCLI", "bl-cli"),
                    named(2, "WEB", "社内サイト"),
                    named(3, "OPS", "運用 Web"),
                ],
            )),
        });
        state
    }

    fn filtered_keys(state: &State) -> Vec<String> {
        state
            .filtered_projects()
            .iter()
            .map(|p| p.key.clone())
            .collect()
    }

    #[test]
    fn project_popup_filters_by_name_or_key_ignoring_case() {
        let mut state = started_with_named_projects();
        assert_eq!(filtered_keys(&state), vec!["BLCLI", "WEB", "OPS"]);
        // キーの部分一致（小文字で打っても大文字のキーに合う）。
        type_text(&mut state, "bl");
        assert_eq!(filtered_keys(&state), vec!["BLCLI"]);
        // 名前とキーのどちらかに合えば出す（WEB はキー、運用 Web は名前）。
        state.update(key(KeyCode::Esc));
        type_text(&mut state, "wEb");
        assert_eq!(filtered_keys(&state), vec!["WEB", "OPS"]);
        // 日本語の名前の部分一致。
        state.update(key(KeyCode::Esc));
        type_text(&mut state, "サイト");
        assert_eq!(filtered_keys(&state), vec!["WEB"]);
        // 一致がなければ空で、Enter は何もしない。
        type_text(&mut state, "x");
        assert_eq!(filtered_keys(&state), Vec::<String>::new());
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert_eq!(state.focus, Focus::Projects);
        assert!(state.issue_list.is_none());
    }

    #[test]
    fn project_popup_enter_opens_the_selected_row_of_the_filtered_list() {
        let mut state = started_with_named_projects();
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Down));
        assert_eq!(state.project_cursor, 2);
        // 入力が変わると選択は先頭へ戻る。
        type_text(&mut state, "w");
        assert_eq!(state.project_cursor, 0);
        assert_eq!(filtered_keys(&state), vec!["WEB", "OPS"]);
        // 絞り込んだ一覧の範囲で選ぶ。
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Down));
        assert_eq!(state.project_cursor, 1);
        let effects = state.update(key(KeyCode::Enter));
        let [Effect::ResolveProject { project, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(project, "OPS");
        assert_eq!(state.focus, Focus::Issues);
    }

    #[test]
    fn project_popup_takes_letter_keys_as_input_and_esc_clears_then_closes() {
        let mut state = with_issue_list();
        state.update(ctrl_key('p'));
        // 一覧と詳細の画面のキーも入力になり、終了、取得、設定、移動をしない。
        for c in "rsqjkPcuaonpgG][/".chars() {
            assert_eq!(state.update(char_key(c)), Vec::new(), "{c}");
        }
        assert!(!state.quit);
        assert_eq!(state.focus, Focus::Projects);
        assert_eq!(state.project_filter.value(), "rsqjkPcuaonpgG][/");
        assert_eq!(state.list_columns, ListColumns::PriorityUpdated);
        assert_eq!(shown_keys(&state)[0], "P0-0");
        // Esc は入力を消し、もう一度で閉じる。
        state.update(key(KeyCode::Esc));
        assert_eq!(state.project_filter.value(), "");
        assert_eq!(state.focus, Focus::Projects);
        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Issues);
        // Ctrl+C はポップアップでも終了する。
        state.update(ctrl_key('p'));
        state.update(Msg::Key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
        )));
        assert!(state.quit);

        // 課題一覧がない（起動時）ときは、入力が空でも Esc で閉じない。
        let mut state = started();
        type_text(&mut state, "a");
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Projects);
    }

    #[test]
    fn project_popup_fetches_projects_each_time_it_opens_with_an_empty_filter() {
        let mut state = with_issue_list();
        for _ in 0..2 {
            let effects = state.update(ctrl_key('p'));
            assert!(
                matches!(effects.as_slice(), [Effect::FetchProjects { .. }]),
                "{effects:?}"
            );
            assert!(state.projects_pending.is_some());
            type_text(&mut state, "b");
            state.update(key(KeyCode::Esc));
            state.update(key(KeyCode::Esc));
            assert_eq!(state.focus, Focus::Issues);
        }
        // 入力を残して閉じても、開き直すと空。
        state.update(ctrl_key('p'));
        type_text(&mut state, "b");
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Enter));
        state.update(ctrl_key('p'));
        assert_eq!(state.project_filter.value(), "");
    }

    #[test]
    fn projects_loaded_keeps_the_cursor_on_the_filtered_list() {
        let mut state = with_issue_list();
        // 入力がないときは、表示中のプロジェクト（AAA）の位置。
        let effects = state.update(ctrl_key('p'));
        let [Effect::FetchProjects { generation }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let generation = *generation;
        // 届く前に絞り込むと、届いた後も絞り込んだ一覧の先頭のまま。
        type_text(&mut state, "bbb");
        state.update(Msg::ProjectsLoaded {
            generation,
            result: Ok((
                "スペース".to_string(),
                vec![project(3, "CCC"), project(1, "AAA"), project(2, "BBB")],
            )),
        });
        assert_eq!(filtered_keys(&state), vec!["BBB"]);
        assert_eq!(state.project_cursor, 0);
        // 入力がなければ、表示中のプロジェクトの位置に合わせる。
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Esc));
        let effects = state.update(ctrl_key('p'));
        let [Effect::FetchProjects { generation }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let generation = *generation;
        state.update(Msg::ProjectsLoaded {
            generation,
            result: Ok((
                "スペース".to_string(),
                vec![project(3, "CCC"), project(1, "AAA"), project(2, "BBB")],
            )),
        });
        assert_eq!(state.project_cursor, 1);
    }

    #[test]
    fn paste_into_project_popup_filter_turns_newlines_into_spaces() {
        let mut state = started_with_named_projects();
        state.update(key(KeyCode::Down));
        state.update(Msg::Paste("運用\r\nweb".to_string()));
        assert_eq!(state.project_filter.value(), "運用 web");
        assert_eq!(state.project_cursor, 0);
        assert_eq!(filtered_keys(&state), vec!["OPS"]);
        // 課題一覧の画面では貼付けを無視する。
        let mut state = with_issue_list();
        state.update(Msg::Paste("x".to_string()));
        assert_eq!(state.project_filter.value(), "");
    }

    #[test]
    fn list_columns_move_by_two_sets_from_130_columns_and_stay_from_180_columns() {
        let mut state = with_issue_list();
        state.update(Msg::IssueListWidth { width: 130 });
        // 1と2 → 3と4 → 1と2。2 を選んでいても次は 3。
        state.list_columns = ListColumns::CategoryMilestone;
        state.update(char_key(']'));
        assert_eq!(state.list_columns, ListColumns::StartDue);
        state.update(char_key(']'));
        assert_eq!(state.list_columns, ListColumns::PriorityUpdated);
        state.update(char_key('['));
        assert_eq!(state.list_columns, ListColumns::StartDue);
        // 180 列以上では全部並べているので変えない。
        state.update(Msg::IssueListWidth { width: 180 });
        state.update(char_key(']'));
        state.update(char_key('['));
        assert_eq!(state.list_columns, ListColumns::StartDue);
        // 129 列では1組ずつ。
        state.update(Msg::IssueListWidth { width: 129 });
        state.update(char_key(']'));
        assert_eq!(state.list_columns, ListColumns::CreatedUserCreated);
    }

    #[test]
    fn list_columns_cycle_with_brackets_only_on_the_issue_list_and_stay_across_reloads() {
        let mut state = with_issue_list();
        assert_eq!(state.list_columns, ListColumns::PriorityUpdated);
        // `]` で 1 → 2 → 3 → 4 → 1。取得はしない。
        for expected in [
            ListColumns::CategoryMilestone,
            ListColumns::StartDue,
            ListColumns::CreatedUserCreated,
            ListColumns::PriorityUpdated,
        ] {
            assert_eq!(state.update(char_key(']')), Vec::new());
            assert_eq!(state.list_columns, expected);
        }
        // `[` で逆。1 の前は 4。
        for expected in [
            ListColumns::CreatedUserCreated,
            ListColumns::StartDue,
            ListColumns::CategoryMilestone,
            ListColumns::PriorityUpdated,
        ] {
            assert_eq!(state.update(char_key('[')), Vec::new());
            assert_eq!(state.list_columns, expected);
        }

        // 課題一覧のフォーカス以外（ポップアップ、詳細、コメント）では効かない。ポップアップでは検索の欄の入力になる。
        state.update(ctrl_key('p'));
        assert_eq!(state.focus, Focus::Projects);
        state.update(char_key(']'));
        state.update(char_key('['));
        state.update(char_key(']'));
        assert_eq!(state.list_columns, ListColumns::PriorityUpdated);
        assert_eq!(state.project_filter.value(), "][]");
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Enter));
        for focus in [Focus::Detail, Focus::Comments] {
            assert_eq!(state.focus, focus);
            state.update(char_key(']'));
            assert_eq!(state.list_columns, ListColumns::PriorityUpdated);
            state.update(key(KeyCode::Tab));
        }
        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Issues);

        // 組3 にして、ページの移動、再取得、検索、プロジェクトの切替でも保つ。
        state.update(char_key(']'));
        state.update(char_key(']'));
        assert_eq!(state.list_columns, ListColumns::StartDue);
        let effects = state.update(char_key('n'));
        let [next] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::IssuesLoaded {
            target: target_of(next),
            result: Ok(IssuePage {
                issues: rows("P1", 5),
                total: None,
            }),
        });
        assert_eq!(shown_keys(&state)[0], "P1-0");
        state.update(char_key('p'));
        assert_eq!(state.list_columns, ListColumns::StartDue);

        let effects = state.update(char_key('r'));
        let (target, _, _) = query_of(&effects);
        state.update(Msg::IssuesLoaded {
            target,
            result: Ok(IssuePage {
                issues: rows("R0", 3),
                total: Some(3),
            }),
        });
        assert_eq!(shown_keys(&state)[0], "R0-0");
        assert_eq!(state.list_columns, ListColumns::StartDue);

        // 検索のダイアログでは `]` はキーワードの入力になり、組は変わらない。
        open_search_with_candidates(&mut state);
        type_text(&mut state, "]");
        assert_eq!(keyword_value(&state), "]");
        let (target, _, _) = query_of(&state.update(key(KeyCode::Enter)));
        state.update(Msg::IssuesLoaded {
            target,
            result: Ok(IssuePage {
                issues: rows("S0", 2),
                total: Some(2),
            }),
        });
        assert_eq!(shown_keys(&state)[0], "S0-0");
        assert_eq!(state.list_columns, ListColumns::StartDue);

        state.update(ctrl_key('p'));
        state.update(key(KeyCode::Down));
        let effect = open_selected(&mut state);
        state.update(Msg::IssuesLoaded {
            target: target_of(&effect),
            result: Ok(IssuePage {
                issues: rows("BBB", 2),
                total: Some(2),
            }),
        });
        assert_eq!(shown_keys(&state)[0], "BBB-0");
        assert_eq!(state.list_columns, ListColumns::StartDue);
    }

    /// 課題一覧の取得を含むか。
    fn fetches_issues(effects: &[Effect]) -> bool {
        effects
            .iter()
            .any(|e| matches!(e, Effect::FetchIssues { .. }))
    }

    fn selected(state: &State) -> usize {
        state
            .issue_list
            .as_ref()
            .and_then(IssueList::current)
            .unwrap()
            .selected
    }

    #[test]
    fn returning_to_visited_page_keeps_selection_without_fetching() {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("P0", 100),
                total: Some(125),
            }),
        });
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Down));

        let effects = state.update(key(KeyCode::Char('n')));
        let [next] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::IssuesLoaded {
            target: target_of(next),
            result: Ok(IssuePage {
                issues: rows("P1", 5),
                total: None,
            }),
        });
        assert_eq!(shown_keys(&state)[0], "P1-0");

        // 訪問済みの前のページへ戻る: 取得せず、選択位置が残る。
        assert!(!fetches_issues(&state.update(key(KeyCode::Char('p')))));
        assert_eq!(shown_keys(&state)[0], "P0-0");
        assert_eq!(selected(&state), 2);

        // 次のページも訪問済み。
        assert!(!fetches_issues(&state.update(key(KeyCode::Char('n')))));
        assert_eq!(shown_keys(&state)[0], "P1-0");
    }

    #[test]
    fn issue_list_of_125_has_two_pages_and_n_on_last_page_does_not_fetch() {
        let mut state = with_issue_list();
        assert_eq!(state.issue_list.as_ref().unwrap().page_count(), Some(2));
        let effects = state.update(key(KeyCode::Char('n')));
        let [next] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::IssuesLoaded {
            target: target_of(next),
            result: Ok(IssuePage {
                issues: rows("P1", 25),
                total: None,
            }),
        });
        assert_eq!(shown_keys(&state)[0], "P1-0");
        // 最後のページでは n で取得しない。
        assert!(!fetches_issues(&state.update(key(KeyCode::Char('n')))));
        assert_eq!(shown_keys(&state)[0], "P1-0");
    }

    #[test]
    fn failed_refresh_keeps_shown_page_and_successful_refresh_discards_kept_pages() {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("P0", 100),
                total: Some(125),
            }),
        });
        let effects = state.update(key(KeyCode::Char('n')));
        state.update(Msg::IssuesLoaded {
            target: target_of(&effects[0]),
            result: Ok(IssuePage {
                issues: rows("P1", 5),
                total: None,
            }),
        });
        state.update(key(KeyCode::Down));

        // 再取得が失敗しても、表示中のページと選択位置、保持したページを保ち、エラーを出す。
        let effects = state.update(key(KeyCode::Char('r')));
        let [refresh] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::IssuesLoaded {
            target: target_of(refresh),
            result: Err("Backlog がエラーを返しました（HTTP 429）".to_string()),
        });
        assert_eq!(shown_keys(&state)[0], "P1-0");
        assert_eq!(selected(&state), 1);
        assert!(state.error.as_deref().unwrap().contains("429"));
        assert!(!fetches_issues(&state.update(key(KeyCode::Char('p')))));
        assert_eq!(shown_keys(&state)[0], "P0-0");

        // 再取得が成功したら、保持していた他のページを捨てる。
        let effects = state.update(key(KeyCode::Char('r')));
        state.update(Msg::IssuesLoaded {
            target: target_of(&effects[0]),
            result: Ok(IssuePage {
                issues: rows("R0", 100),
                total: Some(125),
            }),
        });
        assert_eq!(shown_keys(&state)[0], "R0-0");
        assert_eq!(state.error, None);
        let effects = state.update(key(KeyCode::Char('n')));
        assert!(
            matches!(effects.as_slice(), [Effect::FetchIssues { .. }]),
            "{effects:?}"
        );
    }

    fn ctrl_key(c: char) -> Msg {
        Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL))
    }

    /// 表示中のページの選択位置と表示の先頭。
    fn selected_and_offset(state: &State) -> (usize, usize) {
        let page = state
            .issue_list
            .as_ref()
            .and_then(IssueList::current)
            .unwrap();
        (page.selected, page.offset)
    }

    #[test]
    fn issue_list_page_keys_move_by_visible_rows_and_to_both_ends() {
        let mut state = with_issue_list();
        state.update(Msg::IssueListRows { rows: 20 });
        assert_eq!(selected_and_offset(&state), (0, 0));

        // PageDown と J は見えている行数（20）ぶん下へ、PageUp と K は上へ。取得はしない。
        assert_eq!(state.update(key(KeyCode::PageDown)), Vec::new());
        assert_eq!(selected_and_offset(&state), (20, 20));
        assert_eq!(state.update(char_key('J')), Vec::new());
        assert_eq!(selected_and_offset(&state), (40, 40));
        state.update(key(KeyCode::PageUp));
        assert_eq!(selected_and_offset(&state), (20, 20));
        state.update(char_key('K'));
        assert_eq!(selected_and_offset(&state), (0, 0));
        // 先頭で上へは動かない。
        state.update(key(KeyCode::PageUp));
        assert_eq!(selected_and_offset(&state), (0, 0));

        // End と G はページの末尾、Home と g はページの先頭。
        state.update(key(KeyCode::End));
        assert_eq!(selected_and_offset(&state), (99, 80));
        state.update(key(KeyCode::Home));
        assert_eq!(selected_and_offset(&state), (0, 0));
        state.update(char_key('G'));
        assert_eq!(selected_and_offset(&state), (99, 80));
        // 末尾で下へは動かない（表示の下を空けない）。
        state.update(char_key('J'));
        assert_eq!(selected_and_offset(&state), (99, 80));
        state.update(char_key('g'));
        assert_eq!(selected_and_offset(&state), (0, 0));
        assert_eq!(state.focus, Focus::Issues);
    }

    #[test]
    fn down_on_last_row_of_page_stops_without_fetching() {
        let mut state = with_issue_list();
        state.update(Msg::IssueListRows { rows: 20 });
        state.update(key(KeyCode::End));
        for code in [KeyCode::Down, KeyCode::Char('j'), KeyCode::PageDown] {
            assert_eq!(state.update(key(code)), Vec::new());
        }
        assert_eq!(selected_and_offset(&state), (99, 80));
        assert_eq!(state.issue_list.as_ref().unwrap().page, 0);
        assert!(state.issue_list.as_ref().unwrap().pending.is_none());
    }

    #[test]
    fn issue_list_top_stays_while_selection_is_visible_and_is_kept_per_page() {
        let mut state = with_issue_list();
        state.update(Msg::IssueListRows { rows: 20 });
        // 見えている最後の行を越えると、選択が最下行に来るように1行ずつスクロールする。
        for _ in 0..25 {
            state.update(key(KeyCode::Down));
        }
        assert_eq!(selected_and_offset(&state), (25, 6));
        // 選択が見えている間は、上に戻しても先頭は動かない。
        for _ in 0..19 {
            state.update(key(KeyCode::Up));
        }
        assert_eq!(selected_and_offset(&state), (6, 6));
        state.update(key(KeyCode::Up));
        assert_eq!(selected_and_offset(&state), (5, 5));

        // 2ページ目は先頭から。戻ると選択と先頭が残る。
        let effects = state.update(char_key('n'));
        state.update(Msg::IssuesLoaded {
            target: target_of(&effects[0]),
            result: Ok(IssuePage {
                issues: rows("P1", 25),
                total: None,
            }),
        });
        assert_eq!(selected_and_offset(&state), (0, 0));
        state.update(key(KeyCode::End));
        assert_eq!(selected_and_offset(&state), (24, 5));
        assert!(!fetches_issues(&state.update(char_key('p'))));
        assert_eq!(selected_and_offset(&state), (5, 5));
        assert!(!fetches_issues(&state.update(char_key('n'))));
        assert_eq!(selected_and_offset(&state), (24, 5));

        // 見えている行数が増えると、下が空かないように先頭を戻す。減ると選択が見える位置まで進める。
        state.update(Msg::IssueListRows { rows: 30 });
        assert_eq!(selected_and_offset(&state), (24, 0));
        state.update(Msg::IssueListRows { rows: 10 });
        assert_eq!(selected_and_offset(&state), (24, 15));
    }

    #[test]
    fn ctrl_f_and_ctrl_b_do_nothing() {
        let mut state = with_issue_list();
        state.update(Msg::IssueListRows { rows: 20 });
        state.update(key(KeyCode::PageDown));
        for c in ['f', 'b'] {
            assert_eq!(state.update(ctrl_key(c)), Vec::new());
            assert_eq!(selected_and_offset(&state), (20, 20));
        }
        state.update(key(KeyCode::Enter));
        state.update(Msg::DetailScrollLimit { max: 50 });
        assert_eq!(state.update(ctrl_key('f')), Vec::new());
        assert_eq!(state.detail.scroll, 0);
        state.update(key(KeyCode::Tab));
        assert_eq!(state.update(ctrl_key('f')), Vec::new());
        assert_eq!(state.comments.scroll, 0);
        state.update(key(KeyCode::Esc));

        // 検索のダイアログの中では、キーはダイアログが受け取り、一覧は動かない。
        open_search_with_candidates(&mut state);
        type_text(&mut state, "ab");
        state.update(ctrl_key('b'));
        state.update(ctrl_key('f'));
        state.update(key(KeyCode::End));
        assert!(state.search.is_some());
        assert_eq!(selected_and_offset(&state), (20, 20));
    }

    /// 件数が `total` 件の課題一覧の、最初のページが届いた状態。
    fn with_issue_total(total: Option<u64>) -> State {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("P0", 100),
                total,
            }),
        });
        state
    }

    #[test]
    fn upper_n_and_p_go_to_the_last_and_first_page_without_fetching_between() {
        let mut state = with_issue_total(Some(425));
        state.update(key(KeyCode::Down));
        // 最初のページの P は何もしない（前のエラーも残す）。
        state.error = Some("前のエラー".to_string());
        assert_eq!(state.update(char_key('P')), Vec::new());
        assert_eq!(state.error.as_deref(), Some("前のエラー"));

        // 間のページは取得せず、最後のページだけを取得する。
        let effects = state.update(char_key('N'));
        assert_eq!(effects.len(), 1, "{effects:?}");
        let last = target_of(&effects[0]);
        assert_eq!(last.page, 4);
        assert_eq!(state.error, None);
        // 取得中は何もしない。
        assert_eq!(state.update(char_key('N')), Vec::new());
        assert_eq!(state.update(char_key('P')), Vec::new());
        assert_eq!(shown_keys(&state)[0], "P0-0");
        state.update(Msg::IssuesLoaded {
            target: last,
            result: Ok(IssuePage {
                issues: rows("P4", 25),
                total: None,
            }),
        });
        assert_eq!(shown_keys(&state)[0], "P4-0");
        state.update(key(KeyCode::End));
        assert_eq!(state.update(char_key('N')), Vec::new());

        // 訪問済みのページは取得せず、選択の位置ごと戻る。
        assert_eq!(state.update(char_key('P')), Vec::new());
        assert_eq!(
            (shown_keys(&state)[0].as_str(), selected(&state)),
            ("P0-0", 1)
        );
        assert_eq!(state.update(char_key('N')), Vec::new());
        assert_eq!(
            (shown_keys(&state)[0].as_str(), selected(&state)),
            ("P4-0", 24)
        );
    }

    #[test]
    fn upper_n_does_nothing_while_the_page_count_is_unknown() {
        let mut state = with_issue_total(None);
        state.error = Some("前のエラー".to_string());
        assert_eq!(state.update(char_key('N')), Vec::new());
        assert_eq!(state.error.as_deref(), Some("前のエラー"));
        assert!(state.issue_list.as_ref().unwrap().pending.is_none());
    }

    /// Enter でプロジェクトを開き、名前の解決の要求の世代を得る。
    fn resolve_generation(state: &mut State) -> u64 {
        let effects = state.update(key(KeyCode::Enter));
        let [Effect::ResolveProject { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        *generation
    }

    #[test]
    fn resolution_for_previous_project_is_discarded_after_switching() {
        let mut state = started();
        let old = resolve_generation(&mut state);

        // 名前の解決の結果が届く前に、ポップアップで別のプロジェクトへ切り替える。
        state.update(ctrl_key('p'));
        state.update(key(KeyCode::Down));
        let new = resolve_generation(&mut state);

        // 旧プロジェクトの解決結果が後から届いても、課題一覧を要求しない。
        let effects = state.update(Msg::ProjectResolved {
            generation: old,
            result: Ok(Resolved {
                project: project(1, "AAA"),
                status_ids: Vec::new(),
                open_status_ids: vec![11, 12],
            }),
        });
        assert_eq!(effects, Vec::new());
        assert!(state.issue_list.as_ref().unwrap().resolved.is_none());

        // 新しいプロジェクトの解決結果で、課題一覧を要求する。
        let effects = state.update(Msg::ProjectResolved {
            generation: new,
            result: Ok(Resolved {
                project: project(2, "BBB"),
                status_ids: Vec::new(),
                open_status_ids: vec![11, 12],
            }),
        });
        assert!(
            matches!(
                effects.as_slice(),
                [Effect::FetchIssues { .. }, Effect::SaveLastProject { .. }]
            ),
            "{effects:?}"
        );
    }

    fn detail(key: &str) -> IssueDetail {
        IssueDetail {
            id: 1,
            key: key.to_string(),
            summary: format!("{key} の件名"),
            issue_type: "タスク".to_string(),
            issue_type_color: "#7ea800".to_string(),
            status: "未対応".to_string(),
            status_color: "#ed8077".to_string(),
            status_id: Some(1),
            priority: "中".to_string(),
            priority_id: Some(3),
            assignee: String::new(),
            categories: Vec::new(),
            milestones: Vec::new(),
            resolution: String::new(),
            estimated_hours: String::new(),
            actual_hours: String::new(),
            start_date: String::new(),
            due_date: String::new(),
            created_user: "作成者".to_string(),
            created: "2026-12-01T00:00:00Z".to_string(),
            description: format!("{key} の本文"),
            attachments: Vec::new(),
            parent_issue_id: None,
        }
    }

    /// 要求の一覧から、課題の詳細の要求の対象を得る。
    /// 課題の選択が変わるとコメントの要求も出るので、詳細の要求だけを見る。
    fn detail_target_of(effects: &[Effect]) -> DetailTarget {
        let mut found = effects.iter().filter_map(|e| match e {
            Effect::FetchIssueDetail { target } => Some(target.clone()),
            _ => None,
        });
        let (Some(target), None) = (found.next(), found.next()) else {
            panic!("{effects:?}");
        };
        target
    }

    fn shown_detail_key(state: &State) -> Option<String> {
        state.detail.shown.as_ref().map(|d| d.key.clone())
    }

    /// 課題一覧（AAA-0〜AAA-2）が届いた状態。
    fn with_three_issues() -> State {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        state
    }

    /// 詳細の画面から一覧へ戻り、ひとつ下の課題を開く。
    fn open_next_issue(state: &mut State) -> Vec<Effect> {
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Enter))
    }

    #[test]
    fn detail_response_for_previous_issue_is_discarded_after_opening_another_issue() {
        let mut state = with_three_issues();
        // Enter で開くと、選択中の先頭の課題の詳細を要求する。
        let old = detail_target_of(&state.update(key(KeyCode::Enter)));
        assert_eq!(old.key, "AAA-0");

        // 応答が届く前に、一覧へ戻って別の課題を開く。
        let effects = open_next_issue(&mut state);
        let new = detail_target_of(&effects);
        assert_eq!(new.key, "AAA-1");

        // 前の課題の応答が後から届いても、表示に反映しない。
        state.update(Msg::IssueDetailLoaded {
            target: old,
            result: Ok(detail("AAA-0")),
        });
        assert_eq!(shown_detail_key(&state), None);

        // 選択中の課題の応答は反映する。
        state.update(Msg::IssueDetailLoaded {
            target: new,
            result: Ok(detail("AAA-1")),
        });
        assert_eq!(shown_detail_key(&state), Some("AAA-1".to_string()));
    }

    /// 要求の一覧から、親課題・子課題・関連課題の要求（対象、課題の ID、親の ID）を得る。
    fn relations_request_of(effects: &[Effect]) -> (DetailTarget, u64, Option<u64>) {
        let mut found = effects.iter().filter_map(|e| match e {
            Effect::FetchIssueRelations {
                target,
                issue_id,
                parent_issue_id,
            } => Some((target.clone(), *issue_id, *parent_issue_id)),
            _ => None,
        });
        let (Some(request), None) = (found.next(), found.next()) else {
            panic!("{effects:?}");
        };
        request
    }

    /// 子 2 件と関連 1 件、親なしの取得の結果。
    fn loaded_relations() -> IssueRelations {
        IssueRelations {
            parent: Fetched::Loaded(None),
            children: Fetched::Loaded(rows("AAA", 2)),
            related: Fetched::Loaded(rows("BBB", 1)),
        }
    }

    #[test]
    fn relations_are_fetched_when_the_detail_arrives_and_stale_responses_are_discarded() {
        let mut state = with_three_issues();
        let effects = state.update(key(KeyCode::Enter));
        // 詳細の要求と一緒には出さない（詳細の ID と親の ID が要る）。
        assert!(
            !effects
                .iter()
                .any(|e| matches!(e, Effect::FetchIssueRelations { .. })),
            "{effects:?}"
        );
        let mut opened = detail("AAA-0");
        opened.id = 100;
        let effects = state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(opened.clone()),
        });
        let (first, issue_id, parent) = relations_request_of(&effects);
        assert_eq!((first.key.as_str(), issue_id, parent), ("AAA-0", 100, None));
        // 届くまでは子と関連が取得中、親がないので親は「ない」。
        assert_eq!(
            state.detail.relations,
            IssueRelations {
                parent: Fetched::Loaded(None),
                children: Fetched::Loading,
                related: Fetched::Loading,
            }
        );

        // r で取り直すと、詳細が届いたときに改めて要求する。前の要求の応答は捨てる。
        let effects = state.update(char_key('r'));
        let effects = state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(opened),
        });
        let (second, _, _) = relations_request_of(&effects);
        assert_ne!(first, second);
        state.update(Msg::IssueRelationsLoaded {
            target: first,
            relations: loaded_relations(),
        });
        assert_eq!(state.detail.relations.children, Fetched::Loading);
        // 失敗した項目は失敗のまま持ち、エラーは出さない。
        let relations = IssueRelations {
            related: Fetched::Failed,
            ..loaded_relations()
        };
        state.update(Msg::IssueRelationsLoaded {
            target: second.clone(),
            relations: relations.clone(),
        });
        assert_eq!(state.detail.relations, relations);
        assert_eq!(state.error, None);

        // 別の課題を開いた後に前の課題の応答が届いても、表示に反映しない。
        let effects = open_next_issue(&mut state);
        let effects = state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(detail("AAA-1")),
        });
        let (third, _, _) = relations_request_of(&effects);
        assert_eq!(third.key, "AAA-1");
        state.update(Msg::IssueRelationsLoaded {
            target: second,
            relations: loaded_relations(),
        });
        assert_eq!(state.detail.relations.children, Fetched::Loading);
    }

    #[test]
    fn following_an_issue_fetches_its_relations_with_the_parent() {
        let mut state = with_linked_issue("AAA-2", "");
        let target = follow_link(&mut state, 0);
        let mut child = detail("AAA-2");
        child.id = 200;
        child.parent_issue_id = Some(100);
        let effects = state.update(Msg::IssueDetailLoaded {
            target,
            result: Ok(child),
        });
        let (relations, issue_id, parent) = relations_request_of(&effects);
        assert_eq!(
            (relations.key.as_str(), issue_id, parent),
            ("AAA-2", 200, Some(100))
        );
        assert_eq!(state.detail.relations, IssueRelations::default());
    }

    #[test]
    fn failed_detail_refresh_keeps_shown_detail() {
        let mut state = with_three_issues();
        let effects = state.update(key(KeyCode::Enter));
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(detail("AAA-0")),
        });

        // 詳細のパネルで r で取得し直す。失敗したら元の詳細を保ち、エラーを出す。
        assert_eq!(state.focus, Focus::Detail);
        let effects = state.update(key(KeyCode::Char('r')));
        let refresh = detail_target_of(&effects);
        assert_eq!(refresh.key, "AAA-0");
        state.update(Msg::IssueDetailLoaded {
            target: refresh,
            result: Err("通信エラー: 時間切れ".to_string()),
        });
        assert_eq!(state.detail.shown, Some(detail("AAA-0")));
        assert!(state.error.as_deref().unwrap().contains("時間切れ"));

        // 成功したら表示を入れ替え、エラーを消す。
        let effects = state.update(key(KeyCode::Char('r')));
        let mut updated = detail("AAA-0");
        updated.description = "更新後の本文".to_string();
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(updated.clone()),
        });
        assert_eq!(state.detail.shown, Some(updated));
        assert_eq!(state.error, None);
    }

    #[test]
    fn detail_scroll_stays_within_limit_and_resets_on_another_issue() {
        let mut state = with_three_issues();
        state.update(key(KeyCode::Enter));
        state.update(Msg::DetailScrollLimit { max: 12 });
        state.update(key(KeyCode::Down));
        assert_eq!(state.detail.scroll, 1);
        state.update(key(KeyCode::PageDown));
        state.update(key(KeyCode::PageDown));
        assert_eq!(state.detail.scroll, 12);
        state.update(key(KeyCode::PageUp));
        assert_eq!(state.detail.scroll, 2);

        // 一覧へ戻って別の課題を開くと、本文の先頭から出す。
        open_next_issue(&mut state);
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(state.detail.scroll, 0);
    }

    #[test]
    fn detail_and_comments_scroll_by_10_lines_and_to_both_ends() {
        let mut state = with_newest_comments(101, 120);
        state.update(key(KeyCode::Left));
        state.update(Msg::DetailScrollLimit { max: 25 });
        state.update(Msg::CommentsScrollLimit { max: 25 });
        for focus in [Focus::Detail, Focus::Comments] {
            state.focus = focus;
            for (code, expected) in [
                (KeyCode::Char('J'), 10),
                (KeyCode::PageDown, 20),
                (KeyCode::Char('J'), 25),
                (KeyCode::Char('K'), 15),
                (KeyCode::PageUp, 5),
                (KeyCode::Char('K'), 0),
                (KeyCode::Char('G'), 25),
                (KeyCode::Char('G'), 25),
                (KeyCode::Char('g'), 0),
                (KeyCode::Char('g'), 0),
                (KeyCode::End, 25),
                (KeyCode::Home, 0),
            ] {
                assert_eq!(state.update(key(code)), Vec::new());
                let scroll = match focus {
                    Focus::Detail => state.detail.scroll,
                    _ => state.comments.scroll,
                };
                assert_eq!(scroll, expected, "{focus:?} {code:?}");
            }
            // 表示中のコメントは変わらない。
            assert_eq!(shown_comment_id(&state), Some(119));
        }
        // 詳細のフォーカスの n / p / N / P は何もしない。
        state.focus = Focus::Detail;
        for c in ['n', 'p', 'N', 'P'] {
            assert_eq!(state.update(char_key(c)), Vec::new());
        }
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(shown_comment_id(&state), Some(119));
    }

    #[test]
    fn open_in_browser_targets_selected_issue() {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        state.update(key(KeyCode::Down));
        assert_eq!(
            state.update(key(KeyCode::Char('o'))),
            vec![Effect::OpenInBrowser {
                key: "AAA-1".to_string()
            }]
        );
    }

    fn copy_issue(key: &str, summary: Option<&str>) -> Vec<Effect> {
        vec![Effect::CopyIssue {
            key: key.to_string(),
            summary: summary.map(str::to_string),
        }]
    }

    #[test]
    fn copy_on_issue_list_targets_selected_issue_and_its_row_summary() {
        let mut state = with_three_issues();
        state.update(key(KeyCode::Down));
        assert_eq!(state.update(char_key('y')), copy_issue("AAA-1", None));
        assert_eq!(
            state.update(char_key('Y')),
            copy_issue("AAA-1", Some("件名 1"))
        );
    }

    #[test]
    fn copy_on_detail_screen_targets_opened_issue_in_both_focuses() {
        let mut state = with_linked_issue("", "");
        for focus in [Focus::Detail, Focus::Comments] {
            state.focus = focus;
            assert_eq!(state.update(char_key('y')), copy_issue("AAA-1", None));
            assert_eq!(
                state.update(char_key('Y')),
                copy_issue("AAA-1", Some("AAA-1 の件名"))
            );
        }
    }

    #[test]
    fn copy_with_summary_waits_for_the_detail_and_copy_of_key_does_not() {
        let mut state = with_three_issues();
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Enter));
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(state.update(char_key('Y')), Vec::new());
        assert_eq!(state.notice.as_deref(), Some("取得中です"));
        assert_eq!(state.update(char_key('y')), copy_issue("AAA-1", None));

        // 表示中の詳細が開いている課題と別の課題。
        let mut state = with_linked_issue("", "");
        state.opened = Some("AAA-2".to_string());
        assert_eq!(state.notice, None);
        assert_eq!(
            state.detail.shown.as_ref().map(|d| d.key.as_str()),
            Some("AAA-1")
        );
        assert_eq!(state.update(char_key('Y')), Vec::new());
        assert_eq!(state.notice.as_deref(), Some("取得中です"));
    }

    #[test]
    fn copy_keys_are_not_taken_in_popups_search_or_forms() {
        let copies = |effects: Vec<Effect>| {
            effects
                .iter()
                .any(|e| matches!(e, Effect::CopyIssue { .. }))
        };
        let press_both = |state: &mut State| {
            copies(state.update(char_key('y'))) || copies(state.update(char_key('Y')))
        };

        let mut state = with_linked_issue("BBB-1", "");
        state.update(char_key('l'));
        assert!(state.links.is_some());
        assert!(!press_both(&mut state), "links");

        let mut state = with_linked_issue(CHECKLIST_BODY, "");
        state.update(char_key('t'));
        assert!(state.checklist.is_some());
        assert!(!press_both(&mut state), "checklist");

        let mut state = with_three_issues();
        state.update(char_key('/'));
        assert!(state.search.is_some());
        assert!(!press_both(&mut state), "search");

        let mut state = with_three_issues();
        state.update(char_key('c'));
        assert!(state.create.is_some());
        assert!(!press_both(&mut state), "form");

        let mut state = with_three_issues();
        state.update(ctrl_key('p'));
        assert_eq!(state.focus, Focus::Projects);
        assert!(!press_both(&mut state), "projects");
    }

    #[test]
    fn help_opens_with_question_mark_on_the_list_and_each_detail_focus() {
        let mut state = with_three_issues();
        assert_eq!(state.update(char_key('?')), Vec::new());
        assert_eq!(state.help, Some(HelpPopup { cursor: 0 }));
        // 開いている間、他のキー（q、o、Tab）は何もしない。
        assert_eq!(state.update(char_key('q')), Vec::new());
        assert_eq!(state.update(char_key('o')), Vec::new());
        assert_eq!(state.update(key(KeyCode::Tab)), Vec::new());
        assert!(!state.quit);
        assert_eq!(state.focus, Focus::Issues);
        assert!(state.help.is_some());
        // Ctrl+C は終了する。
        state.update(ctrl_key('c'));
        assert!(state.quit);

        let mut state = with_linked_issue("", "");
        for focus in [Focus::Detail, Focus::Comments] {
            state.focus = focus;
            state.update(char_key('?'));
            assert_eq!(state.help, Some(HelpPopup { cursor: 0 }));
            state.update(key(KeyCode::Esc));
            assert!(state.help.is_none());
            assert_eq!(state.focus, focus);
        }
    }

    #[test]
    fn help_selection_stops_at_both_ends_and_closes_with_esc_or_question_mark() {
        let mut state = with_linked_issue("", "");
        state.update(char_key('?'));
        let last = help_keys(Focus::Detail).len() - 1;
        let cursor = |state: &State| state.help.as_ref().unwrap().cursor;
        for (code, expected) in [
            (KeyCode::Up, 0),
            (KeyCode::Char('k'), 0),
            (KeyCode::Down, 1),
            (KeyCode::Char('j'), 2),
            (KeyCode::Char('k'), 1),
        ] {
            state.update(key(code));
            assert_eq!(cursor(&state), expected, "{code:?}");
        }
        for _ in 0..last + 3 {
            state.update(char_key('j'));
        }
        assert_eq!(cursor(&state), last);
        state.update(key(KeyCode::Down));
        assert_eq!(cursor(&state), last);
        // 詳細の本文はスクロールしない。
        assert_eq!(state.detail.scroll, 0);
        state.update(char_key('?'));
        assert!(state.help.is_none());
        assert_eq!(state.focus, Focus::Detail);
        // 開き直すと先頭から。
        state.update(char_key('?'));
        assert_eq!(cursor(&state), 0);
        state.update(key(KeyCode::Esc));
        assert!(state.help.is_none());
        assert_eq!(state.focus, Focus::Detail);
    }

    /// ヘルプを開き、表示が `key` の行を選んで `Enter` を押す。
    fn run_help_row(state: &mut State, key_text: &str) -> Vec<Effect> {
        state.update(char_key('?'));
        let keys = help_keys(state.focus);
        let index = keys.iter().position(|k| k.key == key_text).unwrap();
        for _ in 0..index {
            state.update(char_key('j'));
        }
        let effects = state.update(key(KeyCode::Enter));
        assert!(state.help.is_none(), "{key_text}");
        effects
    }

    #[test]
    fn help_enter_closes_and_runs_the_key_of_the_selected_row() {
        // 一覧で `o` の行。
        let mut state = with_three_issues();
        assert_eq!(
            run_help_row(&mut state, "o"),
            vec![Effect::OpenInBrowser {
                key: "AAA-0".to_string()
            }]
        );
        // 一覧で `]` の行。
        let mut state = with_three_issues();
        state.update(Msg::IssueListWidth { width: 130 });
        let before = state.list_columns;
        run_help_row(&mut state, "]");
        assert_eq!(state.list_columns, before.next(130));
        assert_ne!(state.list_columns, before);
        // 一覧で `q` の行。
        let mut state = with_three_issues();
        run_help_row(&mut state, "q");
        assert!(state.quit);
        // 詳細のフォーカスで `Esc` の行は課題一覧へ戻る。
        let mut state = with_linked_issue("", "");
        run_help_row(&mut state, "Esc");
        assert_eq!(state.focus, Focus::Issues);
        // 詳細のフォーカスで `Tab` の行はコメントのフォーカスへ。
        let mut state = with_linked_issue("", "");
        run_help_row(&mut state, "Tab");
        assert_eq!(state.focus, Focus::Comments);
        // `Ctrl+P` の行はプロジェクトのポップアップを開く。
        for mut state in [with_three_issues(), with_linked_issue("", "")] {
            assert!(matches!(
                run_help_row(&mut state, "Ctrl+P").as_slice(),
                [Effect::FetchProjects { .. }]
            ));
            assert_eq!(state.focus, Focus::Projects);
        }
        // `Ctrl+C` の行は終了する。
        let mut state = with_linked_issue("", "");
        run_help_row(&mut state, "Ctrl+C");
        assert!(state.quit);
        // `e` の行はコメントのフォーカスの表にだけある。
        assert!(help_keys(Focus::Comments).iter().any(|k| k.key == "e"));
        assert!(!help_keys(Focus::Detail).iter().any(|k| k.key == "e"));
    }

    #[test]
    fn help_follows_the_focus_changed_while_open() {
        // コメントのフォーカスでたどってから Backspace で戻る。取得中に `?` を開く。
        let mut state = with_linked_issue("本文", "AAA-2 を参照");
        state.update(key(KeyCode::Tab));
        let target = follow_link(&mut state, 0);
        followed(&mut state, target);
        state.update(key(KeyCode::Tab));
        assert_eq!(state.focus, Focus::Comments);
        let back = detail_target_of(&state.update(key(KeyCode::Backspace)));
        state.update(char_key('?'));
        let comments_last = help_keys(Focus::Comments).len() - 1;
        for _ in 0..comments_last {
            state.update(char_key('j'));
        }
        assert_eq!(
            state.help,
            Some(HelpPopup {
                cursor: comments_last
            })
        );
        // 取得が成功するとフォーカスは詳細へ。ヘルプは開いたままで、表は詳細のフォーカスのもの。
        followed(&mut state, back);
        assert_eq!(state.focus, Focus::Detail);
        assert!(state.help.is_some());
        let keys = help_keys(state.focus);
        assert!(!keys.iter().any(|k| k.key == "e"));
        // 表より長い選択は最後の行（End）に抑えて実行する。
        assert_eq!(keys.last().unwrap().code, KeyCode::End);
        state.update(Msg::DetailScrollLimit { max: 100 });
        state.update(key(KeyCode::Enter));
        assert!(state.help.is_none());
        assert_eq!(state.detail.scroll, 100);

        // 抑えた位置から `k` で 1 つ上へ。
        state.focus = Focus::Comments;
        state.update(char_key('?'));
        for _ in 0..comments_last {
            state.update(char_key('j'));
        }
        state.focus = Focus::Detail;
        state.update(char_key('k'));
        let detail_last = help_keys(Focus::Detail).len() - 1;
        assert_eq!(
            state.help,
            Some(HelpPopup {
                cursor: detail_last - 1
            })
        );
    }

    /// ヘルプの行の `code` と `modifiers` の表示（括弧の外のキー）。
    fn help_key_name(row: &HelpKey) -> String {
        match (row.code, row.modifiers) {
            (KeyCode::Char(c), KeyModifiers::CONTROL) => format!("Ctrl+{}", c.to_ascii_uppercase()),
            (KeyCode::Char(c), KeyModifiers::NONE) => c.to_string(),
            (KeyCode::BackTab, KeyModifiers::SHIFT) => "Shift+Tab".to_string(),
            (code, KeyModifiers::NONE) => match code {
                KeyCode::PageDown => "PageDown",
                KeyCode::PageUp => "PageUp",
                KeyCode::Home => "Home",
                KeyCode::End => "End",
                KeyCode::Right => "→",
                KeyCode::Left => "←",
                KeyCode::Enter => "Enter",
                KeyCode::Tab => "Tab",
                KeyCode::Backspace => "Backspace",
                KeyCode::Esc => "Esc",
                _ => panic!("{row:?}"),
            }
            .to_string(),
            _ => panic!("{row:?}"),
        }
    }

    #[test]
    fn help_tables_have_one_runnable_key_per_row_without_arrows_or_question_mark() {
        for (screen, rows) in [
            (Focus::Issues, 23),
            (Focus::Detail, 22),
            (Focus::Comments, 27),
        ] {
            let keys = help_keys(screen);
            assert_eq!(keys.len(), rows, "{screen:?}");
            let mut seen = BTreeSet::new();
            for row in &keys {
                // 表示の括弧の外が実行するキー。
                let outside = row.key.split('（').next().unwrap();
                assert_eq!(outside, help_key_name(row), "{row:?}");
                assert!(!row.key.contains('↑') && !row.key.contains('↓'), "{row:?}");
                assert_ne!(row.code, KeyCode::Char('?'), "{row:?}");
                assert!(seen.insert(row.key), "重複 {row:?}");
            }
            for key in ["y", "Y"] {
                assert!(keys.iter().any(|k| k.key == key), "{screen:?} {key}");
            }
        }
    }

    #[test]
    fn help_is_not_opened_in_popups_search_or_forms() {
        let mut state = with_linked_issue("BBB-1", "");
        state.update(char_key('l'));
        state.update(char_key('?'));
        assert!(state.links.is_some() && state.help.is_none(), "links");

        let mut state = with_linked_issue(CHECKLIST_BODY, "");
        state.update(char_key('t'));
        state.update(char_key('?'));
        assert!(
            state.checklist.is_some() && state.help.is_none(),
            "checklist"
        );

        let mut state = with_three_issues();
        state.update(char_key('/'));
        state.update(char_key('?'));
        assert!(state.search.is_some() && state.help.is_none(), "search");

        let mut state = with_three_issues();
        state.update(char_key('c'));
        state.update(char_key('?'));
        assert!(state.create.is_some() && state.help.is_none(), "form");

        let mut state = with_three_issues();
        state.update(ctrl_key('p'));
        state.update(char_key('?'));
        assert_eq!(state.focus, Focus::Projects);
        assert!(state.help.is_none(), "projects");
        // プロジェクトのポップアップでは検索の欄の入力になる。
        assert_eq!(state.project_filter.value(), "?");
    }

    #[test]
    fn copied_result_is_shown_as_notice_or_error() {
        let mut state = with_three_issues();
        state.update(Msg::Copied {
            result: Ok("AAA-1 件名 1".to_string()),
        });
        assert_eq!(
            state.notice.as_deref(),
            Some("コピーしました: AAA-1 件名 1")
        );
        state.update(Msg::Copied {
            result: Err(
                "コピーできませんでした: osascript が失敗しました（exit status: 1）".to_string(),
            ),
        });
        assert_eq!(
            state.error.as_deref(),
            Some("コピーできませんでした: osascript が失敗しました（exit status: 1）")
        );
        assert_eq!(state.update(char_key('y')), copy_issue("AAA-0", None));
        assert_eq!(state.error, None);
        state.update(Msg::Copied {
            result: Ok("AAA-0".to_string()),
        });
        assert_eq!(state.notice.as_deref(), Some("コピーしました: AAA-0"));
    }

    /// 要求の一覧から、コメントの要求の対象と取り方を得る。
    fn comments_request_of(effects: &[Effect]) -> (CommentsTarget, CommentFetch) {
        let mut found = effects.iter().filter_map(|e| match e {
            Effect::FetchComments { target, fetch, .. } => Some((target.clone(), *fetch)),
            _ => None,
        });
        let (Some(request), None) = (found.next(), found.next()) else {
            panic!("{effects:?}");
        };
        request
    }

    fn comment(id: u64) -> Comment {
        Comment {
            id,
            author: "作成者".to_string(),
            author_id: Some(21),
            created: "2026-12-01T00:00:00Z".to_string(),
            content: format!("コメント {id}"),
            changes: Vec::new(),
        }
    }

    fn shown_comments_key(state: &State) -> Option<String> {
        state.comments.shown.as_ref().map(|w| w.key.clone())
    }

    #[test]
    fn comments_response_for_previous_issue_is_discarded_after_opening_another_issue() {
        let mut state = with_three_issues();
        // Enter で開くと、選択中の先頭の課題のコメントも要求する。
        let (old, _) = comments_request_of(&state.update(key(KeyCode::Enter)));
        assert_eq!(old.key, "AAA-0");

        // 応答が届く前に、一覧へ戻って別の課題を開く。
        let effects = open_next_issue(&mut state);
        let (new, _) = comments_request_of(&effects);
        assert_eq!(new.key, "AAA-1");

        // 前の課題の応答が後から届いても、表示に反映しない。
        state.update(Msg::CommentsLoaded {
            target: old,
            result: Ok(CommentPage {
                comments: vec![comment(2), comment(1)],
                total: Some(2),
            }),
        });
        assert_eq!(shown_comments_key(&state), None);

        // 選択中の課題の応答は反映する。
        state.update(Msg::CommentsLoaded {
            target: new,
            result: Ok(CommentPage {
                comments: vec![comment(5)],
                total: Some(1),
            }),
        });
        assert_eq!(shown_comments_key(&state), Some("AAA-1".to_string()));
    }

    /// 課題一覧が届き、先頭の課題を開いてコメントの最新のページ（ID `first..=last` の降順）が届いて、
    /// コメントのパネルにフォーカスがある状態。
    fn with_newest_comments(first: u64, last: u64) -> State {
        let mut state = with_three_issues();
        let (target, fetch) = comments_request_of(&state.update(key(KeyCode::Enter)));
        assert_eq!(fetch, CommentFetch::Newest);
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok(CommentPage {
                comments: (first..=last).rev().map(comment).collect(),
                total: Some(last),
            }),
        });
        // 詳細 → コメント。
        state.update(key(KeyCode::Tab));
        assert_eq!(state.focus, Focus::Comments);
        state
    }

    fn shown_comment_id(state: &State) -> Option<u64> {
        state
            .comments
            .shown
            .as_ref()
            .and_then(CommentWindow::current)
            .map(|c| c.id)
    }

    #[test]
    fn moving_past_oldest_in_window_fetches_older_page_with_max_id() {
        // 最新のページが満杯（20件）なら、さらに古いコメントがありうる。
        let mut state = with_newest_comments(11, 30);
        assert_eq!(shown_comment_id(&state), Some(30));
        for _ in 0..19 {
            assert_eq!(state.update(key(KeyCode::Left)), Vec::new());
        }
        assert_eq!(shown_comment_id(&state), Some(11));

        // 窓の端を越えると、窓の最古の ID を maxId にして取得する。
        let (target, fetch) = comments_request_of(&state.update(key(KeyCode::Left)));
        assert_eq!(fetch, CommentFetch::OlderThan(11));
        // 取得中の移動は受け付けない。
        assert_eq!(state.update(key(KeyCode::Left)), Vec::new());
        assert_eq!(state.update(char_key('P')), Vec::new());

        // 要求より少なければ最古に達している。窓の前に続け、ひとつ古いコメントを出す。
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok(CommentPage {
                comments: (1..=10).rev().map(comment).collect(),
                total: Some(30),
            }),
        });
        assert_eq!(shown_comment_id(&state), Some(10));
        let window = state.comments.shown.as_ref().unwrap();
        assert_eq!(
            window.comments.iter().map(|c| c.id).collect::<Vec<_>>(),
            (1..=30).collect::<Vec<_>>()
        );
        assert!(window.has_oldest);

        // 最古が窓にあれば、取得せずに移る。それより古い方へは進まない。
        assert_eq!(state.update(char_key('P')), Vec::new());
        assert_eq!(shown_comment_id(&state), Some(1));
        assert_eq!(state.update(key(KeyCode::Left)), Vec::new());
        assert_eq!(state.update(char_key('N')), Vec::new());
        assert_eq!(shown_comment_id(&state), Some(30));
    }

    /// 要求の一覧から、コメントの要求が件数も取得するか。
    fn comments_with_count(effects: &[Effect]) -> bool {
        effects
            .iter()
            .find_map(|e| match e {
                Effect::FetchComments { with_count, .. } => Some(*with_count),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{effects:?}"))
    }

    #[test]
    fn comment_count_is_fetched_when_the_window_is_replaced_and_kept_when_extended() {
        // 課題を開いたときは件数も取得する。
        let mut state = with_three_issues();
        assert!(comments_with_count(&state.update(key(KeyCode::Enter))));
        let mut state = with_newest_comments(101, 120);
        // 窓にない最古へ移ると、窓を置き換えるので件数も取り直す。
        let effects = state.update(char_key('P'));
        assert!(comments_with_count(&effects));
        state.update(Msg::CommentsLoaded {
            target: comments_request_of(&effects).0,
            result: Ok(CommentPage {
                comments: (1..=20).map(comment).collect(),
                total: Some(120),
            }),
        });
        // 窓に続ける（新しい方）ときは件数を取得せず、前の件数を保つ。
        for _ in 0..19 {
            state.update(key(KeyCode::Right));
        }
        let effects = state.update(key(KeyCode::Right));
        assert!(!comments_with_count(&effects));
        state.update(Msg::CommentsLoaded {
            target: comments_request_of(&effects).0,
            result: Ok(CommentPage {
                comments: (21..=40).map(comment).collect(),
                total: None,
            }),
        });
        assert_eq!(state.comments.shown.as_ref().unwrap().position(), (21, 120));
        // 窓にない最新へ移るときも件数を取り直す。その間に1件増えていれば、新しい件数で数える。
        let effects = state.update(char_key('N'));
        assert!(comments_with_count(&effects));
        state.update(Msg::CommentsLoaded {
            target: comments_request_of(&effects).0,
            result: Ok(CommentPage {
                comments: (102..=121).rev().map(comment).collect(),
                total: Some(121),
            }),
        });
        assert_eq!(
            state.comments.shown.as_ref().unwrap().position(),
            (121, 121)
        );
        // r では件数も取り直す。
        assert!(comments_with_count(&state.update(key(KeyCode::Char('r')))));
    }

    #[test]
    fn comment_position_counts_from_the_end_the_window_holds() {
        // 最新の窓（101〜120、件数 120）: 最新から数える。
        let mut state = with_newest_comments(101, 120);
        let window = |state: &State| state.comments.shown.clone().unwrap();
        assert_eq!(window(&state).position(), (120, 120));
        state.update(key(KeyCode::Left));
        assert_eq!(window(&state).position(), (119, 120));
        // 最古の窓: 最古から数える。
        let (target, _) = comments_request_of(&state.update(char_key('P')));
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok(CommentPage {
                comments: (1..=20).map(comment).collect(),
                total: Some(120),
            }),
        });
        assert_eq!(window(&state).position(), (1, 120));
        state.update(key(KeyCode::Right));
        assert_eq!(window(&state).position(), (2, 120));
        // 件数が窓より少なく届いても（取得の間に削除）、1 未満や件数を超える位置にしない。
        let mut w = window(&state);
        w.has_oldest = false;
        w.total = 3;
        w.index = 0;
        assert_eq!(w.position(), (1, 3));
        w.has_oldest = true;
        w.index = 10;
        assert_eq!(w.position(), (11, 11));
    }

    #[test]
    fn jumping_to_oldest_outside_window_fetches_only_the_oldest_page() {
        let mut state = with_newest_comments(101, 120);

        // 最古が窓にない: 全件をたどらず、昇順の先頭の1ページだけを取得する。
        let (target, fetch) = comments_request_of(&state.update(char_key('P')));
        assert_eq!(fetch, CommentFetch::Oldest);
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok(CommentPage {
                comments: (1..=20).map(comment).collect(),
                total: Some(120),
            }),
        });
        assert_eq!(shown_comment_id(&state), Some(1));
        let window = state.comments.shown.as_ref().unwrap();
        assert!(window.has_oldest && !window.has_newest);

        // 窓の最新を越えると、minId つきで新しい方を取得する。
        for _ in 0..19 {
            assert_eq!(state.update(key(KeyCode::Right)), Vec::new());
        }
        let (target, fetch) = comments_request_of(&state.update(key(KeyCode::Right)));
        assert_eq!(fetch, CommentFetch::NewerThan(20));
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok(CommentPage {
                comments: (21..=24).map(comment).collect(),
                total: Some(24),
            }),
        });
        assert_eq!(shown_comment_id(&state), Some(21));
        let window = state.comments.shown.as_ref().unwrap();
        assert_eq!(
            window.comments.iter().map(|c| c.id).collect::<Vec<_>>(),
            (1..=24).collect::<Vec<_>>()
        );
        assert!(window.has_newest);
    }

    #[test]
    fn failed_comments_refresh_keeps_window_and_position() {
        let mut state = with_newest_comments(1, 5);
        state.update(key(KeyCode::Left));
        state.update(key(KeyCode::Left));
        assert_eq!(shown_comment_id(&state), Some(3));
        let before = state.comments.shown.clone();

        // r で最新のページを取り直す。失敗したら、窓と表示位置を保ち、エラーを出す。
        let (target, fetch) = comments_request_of(&state.update(key(KeyCode::Char('r'))));
        assert_eq!(
            (target.key.as_str(), fetch),
            ("AAA-0", CommentFetch::Newest)
        );
        state.update(Msg::CommentsLoaded {
            target,
            result: Err("通信エラー: 時間切れ".to_string()),
        });
        assert_eq!(state.comments.shown, before);
        assert_eq!(shown_comment_id(&state), Some(3));
        assert!(state.error.as_deref().unwrap().contains("時間切れ"));

        // 成功したら、最新のページで窓を置き換え、最新のコメントを出す。
        let (target, _) = comments_request_of(&state.update(key(KeyCode::Char('r'))));
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok(CommentPage {
                comments: (1..=6).rev().map(comment).collect(),
                total: Some(6),
            }),
        });
        assert_eq!(shown_comment_id(&state), Some(6));
        assert_eq!(state.error, None);
    }

    #[test]
    fn description_diff_marks_removed_and_added_lines() {
        let diff = description_diff("a\nb\nc\n", "a\nB\nc\nd");
        let lines: Vec<(ChangeTag, &str)> = diff.iter().map(|l| (l.tag, l.text.as_str())).collect();
        assert_eq!(
            lines,
            vec![
                (ChangeTag::Equal, "a"),
                (ChangeTag::Delete, "b"),
                (ChangeTag::Insert, "B"),
                (ChangeTag::Equal, "c"),
                (ChangeTag::Insert, "d"),
            ]
        );
    }

    #[test]
    fn successful_project_refetch_clears_previous_error() {
        let mut state = with_issue_list();

        // Ctrl+P で開き直したときのプロジェクト一覧の再取得が失敗したら、エラーを出す。
        let effects = state.update(ctrl_key('p'));
        let [Effect::FetchProjects { generation }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::ProjectsLoaded {
            generation: *generation,
            result: Err("Backlog がエラーを返しました（HTTP 429）".to_string()),
        });
        assert!(state.error.as_deref().unwrap().contains("429"));

        // 開き直して再取得が成功したら、エラーを消す。
        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Issues);
        let effects = state.update(ctrl_key('p'));
        let [Effect::FetchProjects { generation }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::ProjectsLoaded {
            generation: *generation,
            result: Ok((
                "スペース".to_string(),
                vec![project(1, "AAA"), project(2, "BBB")],
            )),
        });
        assert_eq!(state.error, None);
    }

    fn char_key(c: char) -> Msg {
        key(KeyCode::Char(c))
    }

    /// 課題一覧（1ページ目、125件中100件）が届いた状態。
    fn with_issue_list() -> State {
        with_issue_total(Some(125))
    }

    #[test]
    fn moving_selection_does_not_fetch_and_enter_fetches_detail_and_comments_once() {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        // 課題一覧が届いても、詳細とコメントは取得しない。
        let effects = state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("P0", 100),
                total: Some(125),
            }),
        });
        assert_eq!(effects, Vec::new());
        // 選択の移動でも取得しない。
        for code in [
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Char('j'),
            KeyCode::Up,
        ] {
            assert_eq!(state.update(key(code)), Vec::new());
        }
        assert_eq!(selected(&state), 2);
        assert_eq!(state.focus, Focus::Issues);

        // Enter で詳細の画面へ移り、選んだ課題の詳細とコメントを1回ずつ取得する。
        let effects = state.update(key(KeyCode::Enter));
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(effects.len(), 2, "{effects:?}");
        assert_eq!(detail_target_of(&effects).key, "P0-2");
        let (target, fetch) = comments_request_of(&effects);
        assert_eq!((target.key.as_str(), fetch), ("P0-2", CommentFetch::Newest));
    }

    #[test]
    fn esc_returns_to_list_with_selection_and_page_kept() {
        let mut state = with_issue_list();
        let effects = state.update(char_key('n'));
        state.update(Msg::IssuesLoaded {
            target: target_of(&effects[0]),
            result: Ok(IssuePage {
                issues: rows("P1", 5),
                total: None,
            }),
        });
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Enter));
        state.update(key(KeyCode::Tab));
        assert_eq!(state.focus, Focus::Comments);

        assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
        assert_eq!(state.focus, Focus::Issues);
        assert_eq!(state.issue_list.as_ref().unwrap().page, 1);
        assert_eq!(shown_keys(&state)[0], "P1-0");
        assert_eq!(selected(&state), 1);
        // 一覧での Esc は何もしない。
        assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
        assert_eq!(state.focus, Focus::Issues);
        assert_eq!(selected(&state), 1);
    }

    #[test]
    fn reopening_the_same_issue_does_not_fetch_again() {
        let mut state = with_issue_list();
        let effects = state.update(key(KeyCode::Enter));
        let (comments_target, _) = comments_request_of(&effects);
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(detail("P0-0")),
        });
        state.update(key(KeyCode::Esc));
        // 表示中の課題を開き直しても取得しない。
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(shown_detail_key(&state), Some("P0-0".to_string()));
        // 取得中のコメントも要求し直さず、その応答を使う。
        state.update(Msg::CommentsLoaded {
            target: comments_target,
            result: Ok(CommentPage {
                comments: vec![comment(1)],
                total: Some(1),
            }),
        });
        assert_eq!(shown_comments_key(&state), Some("P0-0".to_string()));

        // 別の課題を開くと取得する。
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Down));
        let effects = state.update(key(KeyCode::Enter));
        assert_eq!(detail_target_of(&effects).key, "P0-1");
        assert_eq!(comments_request_of(&effects).0.key, "P0-1");
    }

    /// 更新のフォームで件名を変えて送り、送信の要求の世代と対象のキーを返す。
    fn send_summary_change(state: &mut State) -> (u64, String) {
        let effects = state.update(char_key('u'));
        let [Effect::FetchUpdateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let generation = *generation;
        load_update_values(state, generation);
        type_text(state, "2");
        state.update(key(KeyCode::Enter));
        let effects = state.update(char_key('y'));
        let [
            Effect::UpdateIssue {
                generation, key, ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        (*generation, key.clone())
    }

    #[test]
    fn write_success_on_list_screen_refreshes_only_the_list_and_drops_cached_detail() {
        let mut state = with_issue_list();
        // 詳細とコメントを表示してから一覧へ戻る。
        let effects = state.update(key(KeyCode::Enter));
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(detail("P0-0")),
        });
        state.update(Msg::CommentsLoaded {
            target: comments_request_of(&effects).0,
            result: Ok(CommentPage {
                comments: vec![comment(1)],
                total: Some(1),
            }),
        });
        state.update(key(KeyCode::Esc));

        let (generation, key_sent) = send_summary_change(&mut state);
        assert_eq!(key_sent, "P0-0");
        let effects = state.update(Msg::IssueUpdated {
            generation,
            result: Ok("P0-0".to_string()),
        });
        // 一覧だけを取り直す。
        let [Effect::FetchIssues { .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        // 保持していた詳細とコメントは捨て、次に開いたときに取り直す。
        assert_eq!(shown_detail_key(&state), None);
        assert_eq!(shown_comments_key(&state), None);
        state.update(key(KeyCode::Esc));
        let effects = state.update(key(KeyCode::Enter));
        assert_eq!(detail_target_of(&effects).key, "P0-0");
        assert_eq!(comments_request_of(&effects).0.key, "P0-0");
    }

    #[test]
    fn write_success_on_detail_screen_refreshes_list_detail_and_comments_of_opened_issue() {
        let mut state = with_issue_list();
        state.update(Msg::IssueListRows { rows: 20 });
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Enter));
        let (generation, key_sent) = send_summary_change(&mut state);
        assert_eq!(key_sent, "P0-1");
        let effects = state.update(Msg::IssueUpdated {
            generation,
            result: Ok("P0-1".to_string()),
        });
        // 一覧と、開いている課題の詳細とコメントを取り直す。
        let (target, _, _) = query_of(&effects);
        assert_eq!(detail_target_of(&effects).key, "P0-1");
        assert_eq!(comments_request_of(&effects).0.key, "P0-1");
        assert_eq!(effects.len(), 3, "{effects:?}");
        // 取り直した詳細が届くと、親課題・子課題・関連課題も取り直す（コメントに書いた課題キーの関連を拾う）。
        let detail_effects = state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(detail("P0-1")),
        });
        assert_eq!(relations_request_of(&detail_effects).0.key, "P0-1");

        // 取り直した一覧で開いた課題が末尾に移っても、その行を選択したまま。
        let mut issues = rows("P0", 100);
        issues.rotate_left(2);
        state.update(Msg::IssuesLoaded {
            target,
            result: Ok(IssuePage {
                issues,
                total: Some(125),
            }),
        });
        assert_eq!(selected_and_offset(&state), (99, 80));
        // 詳細の画面の操作は開いた課題を指す。
        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(detail_target_of(&state.update(char_key('r'))).key, "P0-1");
        assert_eq!(
            state.update(char_key('o')),
            vec![Effect::OpenInBrowser {
                key: "P0-1".to_string()
            }]
        );
        let effects = state.update(char_key('a'));
        let [Effect::FetchUpdateOptions { key: sent, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(sent, "P0-1");

        // Esc で一覧の画面に戻ると、開いた課題の行が選択されている。
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Issues);
        assert_eq!(selected(&state), 99);
        assert_eq!(state.selected_issue().unwrap().key, "P0-1");
    }

    /// 課題一覧（AAA-0〜AAA-2）の 2 行目（AAA-1）を開き、本文が `description` の詳細と、本文が `comment_body` の
    /// コメント 1 件が届いた状態（フォーカスは詳細）。
    fn with_linked_issue(description: &str, comment_body: &str) -> State {
        let mut state = with_three_issues();
        state.update(key(KeyCode::Down));
        let effects = state.update(key(KeyCode::Enter));
        let mut shown = detail("AAA-1");
        shown.description = description.to_string();
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(shown),
        });
        let mut posted = comment(7);
        posted.content = comment_body.to_string();
        state.update(Msg::CommentsLoaded {
            target: comments_request_of(&effects).0,
            result: Ok(CommentPage {
                comments: vec![posted],
                total: Some(1),
            }),
        });
        state
    }

    fn popup_targets(state: &State) -> Vec<LinkTarget> {
        state
            .links
            .as_ref()
            .map(|p| p.links.iter().map(|l| l.target.clone()).collect())
            .unwrap_or_default()
    }

    fn issue_link(key: &str) -> LinkTarget {
        LinkTarget::Issue(key.to_string())
    }

    /// リンクの一覧で `index` 行目を選んで Enter を押し、出た詳細の要求を返す。
    fn follow_link(state: &mut State, index: usize) -> DetailTarget {
        state.update(char_key('l'));
        for _ in 0..index {
            state.update(char_key('j'));
        }
        detail_target_of(&state.update(key(KeyCode::Enter)))
    }

    /// たどった課題の詳細が届く。コメントの要求を返す。
    fn followed(state: &mut State, target: DetailTarget) -> CommentsTarget {
        let key = target.key.clone();
        let effects = state.update(Msg::IssueDetailLoaded {
            target,
            result: Ok(detail(&key)),
        });
        let (target, fetch) = comments_request_of(&effects);
        assert_eq!(fetch, CommentFetch::Newest);
        target
    }

    /// 課題一覧（AAA）の AAA-1 から、別のプロジェクトの課題 BBB-1 へたどった状態。
    fn with_followed_other_project_issue() -> State {
        let mut state = with_linked_issue("BBB-1", "");
        let target = follow_link(&mut state, 0);
        assert_eq!(target.key, "BBB-1");
        followed(&mut state, target);
        assert_eq!(state.history, ["AAA-1"]);
        state
    }

    #[test]
    fn create_on_detail_screen_is_refused_while_the_opened_issue_is_in_another_project() {
        let mut state = with_followed_other_project_issue();
        for focus in [Focus::Detail, Focus::Comments] {
            state.focus = focus;
            assert_eq!(state.update(char_key('c')), Vec::new());
            assert!(state.create.is_none());
            assert_eq!(
                state.notice.as_deref(),
                Some(
                    "プロジェクトが違うので作成できません。Ctrl+P でプロジェクトを切り替え後、c で作成してください"
                )
            );
        }
        // 課題一覧の画面の c は今のまま開く。
        state.update(key(KeyCode::Esc));
        assert!(matches!(
            state.update(char_key('c')).as_slice(),
            [Effect::FetchCreateOptions { project_id: 1, .. }]
        ));

        // 同じプロジェクトの課題へたどった先では開く。
        let mut state = with_linked_issue("AAA-2", "");
        let target = follow_link(&mut state, 0);
        followed(&mut state, target);
        assert_eq!(state.opened.as_deref(), Some("AAA-2"));
        assert!(matches!(
            state.update(char_key('c')).as_slice(),
            [Effect::FetchCreateOptions { project_id: 1, .. }]
        ));
        assert!(state.create.is_some());
        assert_eq!(state.notice, None);
    }

    #[test]
    fn project_popup_on_detail_screen_points_at_the_opened_issue_project_and_switches() {
        let mut state = with_followed_other_project_issue();
        let effects = state.update(ctrl_key('p'));
        let [Effect::FetchProjects { generation }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!((state.focus, state.project_cursor), (Focus::Projects, 1));
        // 一覧が届いても、開いている課題のプロジェクト（BBB）に合わせる。
        state.project_cursor = 0;
        state.update(Msg::ProjectsLoaded {
            generation: *generation,
            result: Ok((
                "スペース".to_string(),
                vec![project(1, "AAA"), project(2, "BBB")],
            )),
        });
        assert_eq!(state.project_cursor, 1);
        // Enter で BBB の課題一覧へ切り替え、履歴を捨てる。
        let effects = state.update(key(KeyCode::Enter));
        let [Effect::ResolveProject { project, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(project, "BBB");
        assert_eq!(state.focus, Focus::Issues);
        assert!(state.history.is_empty());
        assert!(state.create.is_none());

        // 課題一覧と同じプロジェクトを選べば、取得し直さずに一覧へ戻る。これも履歴を捨てる。
        let mut state = with_followed_other_project_issue();
        state.update(ctrl_key('p'));
        state.update(key(KeyCode::Up));
        assert_eq!(state.project_cursor, 0);
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert_eq!(state.focus, Focus::Issues);
        assert!(state.history.is_empty());
        assert_eq!(shown_keys(&state)[0], "AAA-0");
    }

    #[test]
    fn esc_in_project_popup_opened_on_detail_screen_returns_to_the_previous_focus() {
        let mut state = with_followed_other_project_issue();
        for focus in [Focus::Detail, Focus::Comments] {
            state.focus = focus;
            state.update(ctrl_key('p'));
            // 入力があれば消し、空なら開く前のフォーカスへ戻る。
            type_text(&mut state, "a");
            state.update(key(KeyCode::Esc));
            assert_eq!(state.focus, Focus::Projects);
            assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
            assert_eq!(state.focus, focus);
            assert_eq!(state.opened.as_deref(), Some("BBB-1"));
            assert_eq!(state.history, ["AAA-1"]);
            assert_eq!(shown_detail_key(&state), Some("BBB-1".to_string()));
        }
        // 詳細の画面から戻った後、課題一覧の画面から開いたポップアップの Esc は今のまま一覧へ閉じる。
        state.update(key(KeyCode::Esc));
        state.update(ctrl_key('p'));
        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Issues);
    }

    #[test]
    fn followed_during_project_popup_on_detail_screen_keeps_the_popup_and_esc_returns_to_detail() {
        let mut state = with_linked_issue("BBB-1", "");
        let target = follow_link(&mut state, 0);
        // たどる応答の前にポップアップを開く。
        state.update(ctrl_key('p'));
        followed(&mut state, target);
        assert_eq!(state.focus, Focus::Projects);
        assert_eq!(state.opened.as_deref(), Some("BBB-1"));
        assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(shown_detail_key(&state), Some("BBB-1".to_string()));
    }

    #[test]
    fn issue_list_refetched_during_project_popup_on_detail_screen_keeps_the_opened_row() {
        let mut state = with_followed_other_project_issue();
        // 一覧の再取得の応答が、詳細の画面から開いたポップアップの間に届く。
        let effects = state.refresh_issues();
        state.update(ctrl_key('p'));
        state.update(Msg::IssuesLoaded {
            target: target_of(&effects[0]),
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        assert_eq!(selected(&state), 1);
    }

    #[test]
    fn link_popup_lists_links_of_the_focused_body_and_closes_with_esc() {
        let mut state = with_linked_issue(
            &format!(
                "AAA-0 AAA-1 [[AAA-2]] {SPACE_URL}/view/BBB-1#comment-3 https://example.com/a"
            ),
            "コメントの BBB-2",
        );
        assert_eq!(state.update(char_key('l')), Vec::new());
        assert_eq!(
            popup_targets(&state),
            [
                issue_link("AAA-0"),
                issue_link("AAA-2"),
                issue_link("BBB-1"),
                LinkTarget::Url("https://example.com/a".to_string()),
            ]
        );
        // ↓↑jk で選び、端で止まる。
        for (code, cursor) in [
            (KeyCode::Down, 1),
            (KeyCode::Char('j'), 2),
            (KeyCode::Char('j'), 3),
            (KeyCode::Down, 3),
            (KeyCode::Char('k'), 2),
            (KeyCode::Up, 1),
            (KeyCode::Up, 0),
            (KeyCode::Up, 0),
        ] {
            state.update(key(code));
            assert_eq!(state.links.as_ref().unwrap().cursor, cursor, "{code:?}");
        }
        // 開いている間、他のキー（q、Tab）はポップアップが受け取る。
        state.update(char_key('q'));
        state.update(key(KeyCode::Tab));
        assert!(!state.quit);
        assert_eq!(state.focus, Focus::Detail);
        state.update(key(KeyCode::Esc));
        assert!(state.links.is_none());
        assert_eq!(state.focus, Focus::Detail);

        // コメントにフォーカスがあれば、表示中のコメントの本文のリンク。
        state.update(key(KeyCode::Tab));
        state.update(char_key('l'));
        assert_eq!(popup_targets(&state), [issue_link("BBB-2")]);
    }

    /// チェックリストのポップアップの行の (切り替えたか, 切替後の状態, 文字)。
    fn checklist_rows(state: &State) -> Vec<(bool, bool, String)> {
        let popup = state.checklist.as_ref().unwrap();
        popup
            .tasks
            .iter()
            .zip(&popup.toggled)
            .map(|(t, &toggled)| (toggled, t.checked != toggled, t.text.clone()))
            .collect()
    }

    /// チェックリストで切り替えて Enter を押し、出た更新の世代と form を返す。
    fn send_checklist(state: &mut State) -> (u64, Vec<(&'static str, String)>) {
        let effects = state.update(key(KeyCode::Enter));
        let [
            Effect::UpdateIssue {
                generation,
                key,
                form,
                attachments,
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        assert_eq!(attachments, &[]);
        assert_eq!(key, "AAA-1");
        (*generation, form.clone())
    }

    const CHECKLIST_BODY: &str = "- [ ] 牛乳\n  - [X] 卵\n1. [ ] 番号\n\n> - [x] 引用\n";

    #[test]
    fn checklist_popup_toggles_with_space_and_closes_with_esc_without_sending() {
        let mut state = with_linked_issue(CHECKLIST_BODY, "");
        // コメントのフォーカスでも、対象は課題の本文。
        state.update(key(KeyCode::Tab));
        assert_eq!(state.update(char_key('t')), Vec::new());
        assert_eq!(
            checklist_rows(&state),
            [
                (false, false, "牛乳".to_string()),
                (false, true, "卵".to_string()),
                (false, true, "引用".to_string()),
            ]
        );
        // ↓↑jk で選び、端で止まる。Space で切り替え、もう一度で戻る。
        for (code, cursor) in [
            (KeyCode::Up, 0),
            (KeyCode::Char('j'), 1),
            (KeyCode::Down, 2),
            (KeyCode::Down, 2),
            (KeyCode::Char('k'), 1),
        ] {
            state.update(key(code));
            assert_eq!(state.checklist.as_ref().unwrap().cursor, cursor, "{code:?}");
        }
        state.update(char_key(' '));
        assert_eq!(checklist_rows(&state)[1], (true, false, "卵".to_string()));
        assert_eq!(state.checklist.as_ref().unwrap().changes(), 1);
        state.update(char_key(' '));
        assert_eq!(state.checklist.as_ref().unwrap().changes(), 0);
        state.update(char_key(' '));
        // 開いている間、他のキー（q、Tab）はポップアップが受け取る。
        state.update(char_key('q'));
        state.update(key(KeyCode::Tab));
        assert!(!state.quit);
        assert_eq!(state.focus, Focus::Comments);
        assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
        assert!(state.checklist.is_none());
        assert_eq!(state.focus, Focus::Comments);
    }

    #[test]
    fn checklist_enter_without_changes_closes_without_sending() {
        let mut state = with_linked_issue(CHECKLIST_BODY, "");
        state.update(char_key('t'));
        // 切り替えて戻した場合も変更なし。
        state.update(char_key(' '));
        state.update(char_key(' '));
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert!(state.checklist.is_none());
        assert_eq!(
            state.notice.as_deref(),
            Some("変更がありません（送信しません）")
        );
    }

    #[test]
    fn checklist_is_not_opened_without_items_for_backlog_notation_or_while_fetching() {
        let mut state = with_linked_issue("1. [ ] 番号\n- [x]続き", "- [ ] コメント");
        state.update(key(KeyCode::Tab));
        state.update(char_key('t'));
        assert!(state.checklist.is_none());
        assert_eq!(state.notice.as_deref(), Some("チェック項目がありません"));

        // Backlog 記法のプロジェクト。
        let mut state = with_linked_issue(CHECKLIST_BODY, "");
        assert!(state.opened_is_markdown());
        for project in state.projects.iter_mut().chain(
            state
                .issue_list
                .iter_mut()
                .filter_map(|l| l.resolved.as_mut())
                .map(|r| &mut r.project),
        ) {
            project.markdown = false;
        }
        assert!(!state.opened_is_markdown());
        state.update(char_key('t'));
        assert!(state.checklist.is_none());
        assert_eq!(state.notice.as_deref(), Some("チェック項目がありません"));

        // r の直後（詳細の取得中）。
        let mut state = with_linked_issue(CHECKLIST_BODY, "");
        state.update(char_key('r'));
        state.update(char_key('t'));
        assert!(state.checklist.is_none());
        assert_eq!(state.notice.as_deref(), Some("取得中です"));

        // リンクをたどる取得中。
        let mut state = with_linked_issue(&format!("AAA-2\n\n{CHECKLIST_BODY}"), "");
        follow_link(&mut state, 0);
        state.update(char_key('t'));
        assert!(state.checklist.is_none());
        assert_eq!(state.notice.as_deref(), Some("取得中です"));

        // 詳細が一度も届いていなければ何もしない。
        let mut state = with_three_issues();
        state.update(key(KeyCode::Enter));
        assert_eq!(state.update(char_key('t')), Vec::new());
        assert!(state.checklist.is_none());
        assert_eq!(state.notice, None);
    }

    #[test]
    fn checklist_sends_the_body_with_only_toggled_markers_changed_once_and_refreshes() {
        let mut state = with_linked_issue(CHECKLIST_BODY, "");
        state.update(char_key('t'));
        state.update(char_key(' '));
        state.update(char_key('j'));
        state.update(char_key('j'));
        state.update(char_key(' '));
        let (generation, form) = send_checklist(&mut state);
        assert_eq!(
            form,
            [(
                "description",
                "- [x] 牛乳\n  - [X] 卵\n1. [ ] 番号\n\n> - [ ] 引用\n".to_string()
            )]
        );
        // 送信中は入力を受けない。
        for k in [
            key(KeyCode::Enter),
            key(KeyCode::Esc),
            char_key(' '),
            char_key('k'),
        ] {
            assert_eq!(state.update(k), Vec::new());
        }
        let popup = state.checklist.as_ref().unwrap();
        assert_eq!(
            (popup.stage.clone(), popup.cursor),
            (ChecklistStage::Sending(generation), 2)
        );
        // 成功で閉じ、課題一覧・詳細・コメントを取り直す。
        let effects = state.update(Msg::IssueUpdated {
            generation,
            result: Ok("AAA-1".to_string()),
        });
        assert!(state.checklist.is_none());
        assert!(fetches_issues(&effects), "{effects:?}");
        assert_eq!(detail_target_of(&effects).key, "AAA-1");
        assert_eq!(comments_request_of(&effects).0.key, "AAA-1");
    }

    #[test]
    fn checklist_keeps_toggles_when_not_performed_and_shows_uncertain_results_until_esc() {
        let mut state = with_linked_issue(CHECKLIST_BODY, "");
        state.update(char_key('t'));
        state.update(char_key(' '));
        let (generation, _) = send_checklist(&mut state);
        // 世代の違う応答は捨てる。
        let effects = state.update(Msg::IssueUpdated {
            generation: generation + 100,
            result: Ok("AAA-1".to_string()),
        });
        assert_eq!(effects, Vec::new());
        assert_eq!(
            state.checklist.as_ref().unwrap().stage,
            ChecklistStage::Sending(generation)
        );
        // 未実施: 切替を残してエラーを出し、取り直さない。
        let effects = state.update(Msg::IssueUpdated {
            generation,
            result: Err(WriteFailure {
                message: "API エラー: Backlog がエラーを返しました（HTTP 400）".to_string(),
                write: Write::NotPerformed,
            }),
        });
        assert_eq!(effects, Vec::new());
        assert_eq!(checklist_rows(&state)[0], (true, true, "牛乳".to_string()));
        assert_eq!(
            state.checklist.as_ref().unwrap().stage,
            ChecklistStage::Editing
        );
        assert!(state.error.as_deref().unwrap().contains("書込み: 未実施"));
        // 次のキーでエラーは消え、Enter で送り直せる。
        state.update(char_key('j'));
        assert_eq!(state.error, None);
        for write in [Write::Unknown, Write::Performed] {
            let (generation, _) = send_checklist(&mut state);
            let effects = state.update(Msg::IssueUpdated {
                generation,
                result: Err(WriteFailure {
                    message: "通信エラー".to_string(),
                    write,
                }),
            });
            // 結果の文を出し、裏で取り直す。Esc のほかのキーでは閉じず、送り直しもしない。
            assert!(fetches_issues(&effects), "{effects:?}");
            assert_eq!(detail_target_of(&effects).key, "AAA-1");
            assert_eq!(comments_request_of(&effects).0.key, "AAA-1");
            let ChecklistStage::Done(text) = &state.checklist.as_ref().unwrap().stage else {
                panic!("{:?}", state.checklist);
            };
            assert!(text.starts_with("通信エラー"), "{text}");
            assert!(text.ends_with(&write.sentence()), "{text}");
            for k in [key(KeyCode::Enter), char_key(' '), char_key('q')] {
                assert_eq!(state.update(k), Vec::new());
            }
            assert!(state.checklist.is_some() && !state.quit);
            state.update(key(KeyCode::Esc));
            assert!(state.checklist.is_none());
            // 取り直しが届く前なので、次の確認のために開き直せるよう詳細の要求を終える。
            state.detail.pending = None;
            state.update(char_key('t'));
            state.update(char_key(' '));
        }
    }

    #[test]
    fn issue_updated_for_the_form_is_not_taken_by_the_checklist_popup() {
        let mut state = with_linked_issue(CHECKLIST_BODY, "");
        state.update(char_key('t'));
        state.update(char_key(' '));
        let (generation, _) = send_checklist(&mut state);
        // 送信中の世代と違う応答はフォームの on_issue_written へ渡る（フォームがないので捨てる）。
        assert_eq!(
            state.update(Msg::IssueUpdated {
                generation: generation - 1,
                result: Err(WriteFailure {
                    message: "x".to_string(),
                    write: Write::NotPerformed,
                }),
            }),
            Vec::new()
        );
        assert_eq!(state.error, None);
    }

    #[test]
    fn link_popup_opens_without_links_but_not_before_the_body_arrives() {
        let mut state = with_linked_issue("リンクなし a@example.com `AAA-0` ISO-9001", "");
        state.update(char_key('l'));
        let popup = state.links.clone().unwrap();
        assert_eq!((popup.tab, popup.links.len()), (LinkTab::Links, 0));
        assert_eq!(state.notice, None);
        // 行がないので Enter と d は何もしない。
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert_eq!(state.update(char_key('d')), Vec::new());
        assert!(state.links.is_some());
        state.update(key(KeyCode::Esc));
        // 変更履歴だけのコメントも同じ。
        state.update(key(KeyCode::Tab));
        state.update(char_key('l'));
        assert!(state.links.as_ref().is_some_and(|p| p.links.is_empty()));
        assert_eq!(state.notice, None);

        // コメントのフォーカスでは、コメントが届く前は何もせず、0 件で届いたら開く。
        let mut state = with_three_issues();
        let effects = state.update(key(KeyCode::Enter));
        state.update(key(KeyCode::Tab));
        state.update(char_key('l'));
        assert!(state.links.is_none());
        state.update(Msg::CommentsLoaded {
            target: comments_request_of(&effects).0,
            result: Ok(CommentPage {
                comments: Vec::new(),
                total: Some(0),
            }),
        });
        state.update(char_key('l'));
        assert!(state.links.as_ref().is_some_and(|p| p.links.is_empty()));

        // 本文が未取得（取得中）なら何もしない。
        let mut state = with_three_issues();
        state.update(key(KeyCode::Enter));
        assert_eq!(state.update(char_key('l')), Vec::new());
        assert!(state.links.is_none());
        assert_eq!(state.notice, None);
        // 課題一覧の画面の l は今のまま何もしない。
        state.update(key(KeyCode::Esc));
        assert_eq!(state.update(char_key('l')), Vec::new());
        assert!(state.links.is_none());
    }

    /// 開いている課題の親子・関連の取得の結果を届ける。
    fn relations_loaded(state: &mut State, relations: IssueRelations) {
        let target = state.detail.relations_pending.clone().unwrap();
        state.update(Msg::IssueRelationsLoaded { target, relations });
    }

    #[test]
    fn link_popup_switches_tabs_with_brackets_and_reopens_on_the_last_tab() {
        let mut state = with_linked_issue("AAA-2 AAA-0", "");
        state.update(char_key('l'));
        state.update(char_key('j'));
        let tab = |state: &State| state.links.as_ref().map(|p| (p.tab, p.cursor));
        assert_eq!(tab(&state), Some((LinkTab::Links, 1)));
        // ] で次、[ で前へ。端では反対の端へ巡回し、選択は先頭へ戻る。
        state.update(char_key(']'));
        assert_eq!(tab(&state), Some((LinkTab::Family, 0)));
        state.update(char_key(']'));
        assert_eq!(tab(&state), Some((LinkTab::Related, 0)));
        state.update(char_key(']'));
        assert_eq!(tab(&state), Some((LinkTab::Attachments, 0)));
        state.update(char_key(']'));
        assert_eq!(tab(&state), Some((LinkTab::Links, 0)));
        state.update(char_key('['));
        assert_eq!(tab(&state), Some((LinkTab::Attachments, 0)));
        state.update(char_key('['));
        assert_eq!(tab(&state), Some((LinkTab::Related, 0)));
        // 閉じて開き直すと最後のタブから（選択は先頭）。フォーカスを変えても、別の課題へたどっても同じ。
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Tab));
        state.update(char_key('l'));
        assert_eq!(tab(&state), Some((LinkTab::Related, 0)));
        state.update(char_key('['));
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Tab));
        let target = detail_target_of(&state.follow_issue("AAA-2".to_string(), false));
        followed(&mut state, target);
        state.update(char_key('l'));
        assert_eq!(tab(&state), Some((LinkTab::Family, 0)));
    }

    #[test]
    fn relation_rows_are_loading_until_the_relations_arrive_and_failed_after_a_failure() {
        let mut state = with_linked_issue("本文", "");
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Loading);
        assert_eq!(state.relation_rows(LinkTab::Related), Fetched::Loading);
        relations_loaded(
            &mut state,
            IssueRelations {
                parent: Fetched::Loaded(None),
                children: Fetched::Failed,
                related: Fetched::Loaded(Vec::new()),
            },
        );
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Failed);
        assert_eq!(
            state.relation_rows(LinkTab::Related),
            Fetched::Loaded(Vec::new())
        );
        // 行がないタブでも Enter は何もしない。
        state.update(char_key('l'));
        state.update(char_key('['));
        state.update(char_key('['));
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert!(state.links.is_some());
    }

    /// 要求の一覧から、家系の残りの要求を得る。
    fn family_request_of(effects: &[Effect]) -> (DetailTarget, FamilyFetch) {
        let mut found = effects.iter().filter_map(|e| match e {
            Effect::FetchIssueFamily { target, fetch } => Some((target.clone(), fetch.clone())),
            _ => None,
        });
        let (Some(request), None) = (found.next(), found.next()) else {
            panic!("{effects:?}");
        };
        request
    }

    fn has_family_request(effects: &[Effect]) -> bool {
        effects
            .iter()
            .any(|e| matches!(e, Effect::FetchIssueFamily { .. }))
    }

    /// 親子のタブの行の（キー、字下げの段、開いている課題か）。
    fn family_rows(state: &State) -> Vec<(String, usize, bool)> {
        let Fetched::Loaded(rows) = state.relation_rows(LinkTab::Family) else {
            panic!("{:?}", state.relation_rows(LinkTab::Family));
        };
        rows.into_iter()
            .map(|r| (r.key, r.depth, r.opened))
            .collect()
    }

    fn row_shape(rows: &[(&str, usize, bool)]) -> Vec<(String, usize, bool)> {
        rows.iter()
            .map(|&(key, depth, opened)| (key.to_string(), depth, opened))
            .collect()
    }

    /// 子を持つ（`childIssueSummary.total` が `total`）家系の行。
    fn with_children(mut row: IssueRow, total: u64) -> IssueRow {
        row.child_issue_summary = Some(ChildIssueSummary { closed: 0, total });
        row
    }

    /// 開いている AAA-1（ID 1）が子のとき: 親 PPP-0（ID 100、最上位）、直下の子 CCC-0（ID 10）。
    fn opened_as_a_child(state: &mut State) {
        relations_loaded(
            state,
            IssueRelations {
                parent: Fetched::Loaded(Some(family_row(100, "PPP-0", "", None))),
                children: Fetched::Loaded(vec![family_row(10, "CCC-0", "", Some(1))]),
                related: Fetched::Loaded(Vec::new()),
            },
        );
    }

    /// 子として開いた AAA-1 の家系の残り: 兄弟（自分 AAA-1 と AAA-9、期限日なしの AAA-1 が API では先頭）、孫 CCC-0。
    fn siblings_of_a_child() -> FamilyIssues {
        FamilyIssues {
            top: None,
            children: Some(vec![
                with_children(family_row(1, "AAA-1", "", Some(100)), 1),
                family_row(9, "AAA-9", "2026-12-01T00:00:00Z", Some(100)),
            ]),
            grandchildren: vec![family_row(10, "CCC-0", "", Some(1))],
        }
    }

    #[test]
    fn family_is_fetched_when_the_family_tab_is_first_shown_and_kept_while_the_issue_is_open() {
        let mut state = with_linked_issue("本文", "");
        opened_as_a_child(&mut state);
        // リンクのタブで開いても家系は取らない。
        assert!(!has_family_request(&state.update(char_key('l'))));
        // ] で親子のタブを初めて出したときに、最上位の子（兄弟の階層）を取る。孫は兄弟から決める。
        let effects = state.update(char_key(']'));
        let (target, fetch) = family_request_of(&effects);
        assert_eq!(target.key, "AAA-1");
        assert_eq!(
            fetch,
            FamilyFetch {
                top_id: None,
                children_of: Some(100),
                grandchildren_of: Vec::new(),
            }
        );
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Loading);
        state.update(Msg::IssueFamilyLoaded {
            target,
            result: Ok(siblings_of_a_child()),
        });
        assert_eq!(
            family_rows(&state),
            row_shape(&[
                ("PPP-0", 0, false),
                ("AAA-9", 1, false),
                ("AAA-1", 1, true),
                ("CCC-0", 2, false),
            ])
        );
        // 届いたらカーソルは開いている課題の行。
        assert_eq!(state.links.as_ref().map(|p| p.cursor), Some(2));
        // 2 回目からは取らない（タブを切り替えても、閉じて開き直しても）。カーソルは開いている課題の行から。
        state.update(char_key('j'));
        assert!(!has_family_request(&state.update(char_key(']'))));
        assert!(!has_family_request(&state.update(char_key('['))));
        assert_eq!(state.links.as_ref().map(|p| p.cursor), Some(2));
        state.update(key(KeyCode::Esc));
        assert!(!has_family_request(&state.update(char_key('l'))));
        assert_eq!(state.links.as_ref().map(|p| p.cursor), Some(2));

        // 開いている課題自身の行の Enter は何もしない。他の行はたどる。
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert!(state.links.is_some());
        state.update(char_key('k'));
        let target = detail_target_of(&state.update(key(KeyCode::Enter)));
        assert_eq!(target.key, "AAA-9");
        assert!(state.links.is_none());
    }

    #[test]
    fn family_is_discarded_and_fetched_again_when_the_detail_is_fetched_again_or_another_issue_opens()
     {
        let mut state = with_linked_issue("本文", "");
        opened_as_a_child(&mut state);
        state.update(char_key('l'));
        let (first, _) = family_request_of(&state.update(char_key(']')));
        // r で取り直すと家系を捨てる。親子が届く前に親子のタブを出すと取得中で、親子が届いた時点で取り直す。
        state.update(key(KeyCode::Esc));
        let effects = state.update(char_key('r'));
        let effects = state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(detail("AAA-1")),
        });
        assert!(!has_family_request(&effects));
        assert_eq!(state.detail.family, None);
        assert!(!has_family_request(&state.update(char_key('l'))));
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Loading);
        let target = state.detail.relations_pending.clone().unwrap();
        let effects = state.update(Msg::IssueRelationsLoaded {
            target,
            relations: IssueRelations {
                parent: Fetched::Loaded(Some(family_row(100, "PPP-0", "", None))),
                children: Fetched::Loaded(vec![family_row(10, "CCC-0", "", Some(1))]),
                related: Fetched::Loaded(Vec::new()),
            },
        });
        let (second, _) = family_request_of(&effects);
        assert_ne!(first, second);
        // 前の要求の応答は捨てる。
        state.update(Msg::IssueFamilyLoaded {
            target: first,
            result: Ok(siblings_of_a_child()),
        });
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Loading);
        state.update(Msg::IssueFamilyLoaded {
            target: second.clone(),
            result: Ok(siblings_of_a_child()),
        });
        assert_eq!(family_rows(&state).len(), 4);
        // ユーザーが動かしたカーソルは、後から届いた古い応答では戻らない。
        state.update(char_key('k'));
        state.update(Msg::IssueFamilyLoaded {
            target: second.clone(),
            result: Ok(siblings_of_a_child()),
        });
        assert_eq!(state.links.as_ref().map(|p| p.cursor), Some(1));

        // 別の課題へたどると家系を捨て、親子のタブを出したときにその課題の家系を取る。
        state.update(key(KeyCode::Enter));
        let target = state.follow.as_ref().unwrap().target.clone();
        followed(&mut state, target);
        assert_eq!(state.opened.as_deref(), Some("AAA-9"));
        assert_eq!(state.detail.family, None);
        // 前の課題の家系の応答は捨てる。
        state.update(Msg::IssueFamilyLoaded {
            target: second,
            result: Ok(siblings_of_a_child()),
        });
        assert_eq!(state.detail.family, None);
        // 親子が届く前にタブを出すと取得中で、届いた時点で取る。
        assert!(!has_family_request(&state.update(char_key('l'))));
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Loading);
        let target = state.detail.relations_pending.clone().unwrap();
        let effects = state.update(Msg::IssueRelationsLoaded {
            target,
            relations: IssueRelations {
                parent: Fetched::Loaded(Some(family_row(100, "PPP-0", "", None))),
                children: Fetched::Loaded(Vec::new()),
                related: Fetched::Loaded(Vec::new()),
            },
        });
        assert_eq!(family_request_of(&effects).0.key, "AAA-9");
    }

    #[test]
    fn family_requests_differ_for_the_top_a_child_and_a_grandchild() {
        // 最上位: 子を持つ子の ID をまとめて孫だけを取る。
        let mut state = with_linked_issue("本文", "");
        relations_loaded(
            &mut state,
            IssueRelations {
                parent: Fetched::Loaded(None),
                children: Fetched::Loaded(vec![
                    with_children(family_row(10, "AAA-10", "", Some(1)), 2),
                    family_row(11, "AAA-11", "", Some(1)),
                    with_children(family_row(12, "AAA-12", "", Some(1)), 1),
                ]),
                related: Fetched::Loaded(Vec::new()),
            },
        );
        state.update(char_key('l'));
        let (target, fetch) = family_request_of(&state.update(char_key(']')));
        assert_eq!(
            fetch,
            FamilyFetch {
                top_id: None,
                children_of: None,
                grandchildren_of: vec![10, 12],
            }
        );
        state.update(Msg::IssueFamilyLoaded {
            target,
            result: Ok(FamilyIssues {
                top: None,
                children: None,
                grandchildren: vec![
                    family_row(20, "AAA-20", "", Some(12)),
                    family_row(21, "AAA-21", "", Some(10)),
                ],
            }),
        });
        assert_eq!(
            family_rows(&state),
            row_shape(&[
                ("AAA-1", 0, true),
                ("AAA-10", 1, false),
                ("AAA-21", 2, false),
                ("AAA-11", 1, false),
                ("AAA-12", 1, false),
                ("AAA-20", 2, false),
            ])
        );
        assert_eq!(state.links.as_ref().map(|p| p.cursor), Some(0));

        // 最上位で子を持つ子がなければ要求せず、詳細を開いたときの取得から組み立てる。
        let mut state = with_linked_issue("本文", "");
        relations_loaded(
            &mut state,
            IssueRelations {
                parent: Fetched::Loaded(None),
                children: Fetched::Loaded(vec![family_row(10, "AAA-10", "", Some(1))]),
                related: Fetched::Loaded(Vec::new()),
            },
        );
        state.update(char_key('l'));
        assert!(!has_family_request(&state.update(char_key(']'))));
        assert_eq!(
            family_rows(&state),
            row_shape(&[("AAA-1", 0, true), ("AAA-10", 1, false)])
        );

        // 孫: 最上位（親の親）と、その子の階層を取る。孫は取った子の階層から決める。
        let mut state = with_linked_issue("本文", "");
        relations_loaded(
            &mut state,
            IssueRelations {
                parent: Fetched::Loaded(Some(family_row(100, "PPP-5", "", Some(50)))),
                children: Fetched::Loaded(Vec::new()),
                related: Fetched::Loaded(Vec::new()),
            },
        );
        state.update(char_key('l'));
        let (target, fetch) = family_request_of(&state.update(char_key(']')));
        assert_eq!(
            fetch,
            FamilyFetch {
                top_id: Some(50),
                children_of: Some(50),
                grandchildren_of: Vec::new(),
            }
        );
        state.update(Msg::IssueFamilyLoaded {
            target,
            result: Ok(FamilyIssues {
                top: Some(family_row(50, "PPP-1", "", None)),
                children: Some(vec![with_children(
                    family_row(100, "PPP-5", "", Some(50)),
                    1,
                )]),
                grandchildren: vec![family_row(1, "AAA-1", "", Some(100))],
            }),
        });
        assert_eq!(
            family_rows(&state),
            row_shape(&[("PPP-1", 0, false), ("PPP-5", 1, false), ("AAA-1", 2, true)])
        );
        assert_eq!(state.links.as_ref().map(|p| p.cursor), Some(2));
    }

    #[test]
    fn family_tab_is_failed_when_the_relations_or_the_family_fail_without_an_error() {
        // 詳細を開いたときの子の取得に失敗していれば、家系は取らずに失敗。
        let mut state = with_linked_issue("本文", "");
        relations_loaded(
            &mut state,
            IssueRelations {
                children: Fetched::Failed,
                ..loaded_relations()
            },
        );
        state.update(char_key('l'));
        assert!(!has_family_request(&state.update(char_key(']'))));
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Failed);
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());

        // 家系の残りの取得に失敗したら失敗。エラーは出さない。
        let mut state = with_linked_issue("本文", "");
        opened_as_a_child(&mut state);
        state.update(char_key('l'));
        let (target, _) = family_request_of(&state.update(char_key(']')));
        state.update(Msg::IssueFamilyLoaded {
            target,
            result: Err("通信エラー".to_string()),
        });
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Failed);
        assert_eq!(state.error, None);
        // 失敗は課題を開いている間は持ち、取り直さない。
        state.update(char_key(']'));
        assert!(!has_family_request(&state.update(char_key('['))));
    }

    /// 最上位 AAA-1（ID 1。開いている）の家系の結果: 子 AAA-10（ID 10）、その子 `grandchildren`。
    fn top_family(grandchildren: Vec<IssueRow>) -> (IssueRelations, FamilyIssues) {
        let total = grandchildren.len() as u64;
        (
            IssueRelations {
                parent: Fetched::Loaded(None),
                children: Fetched::Loaded(vec![with_children(
                    family_row(10, "AAA-10", "", Some(1)),
                    total,
                )]),
                related: Fetched::Loaded(Vec::new()),
            },
            FamilyIssues {
                top: None,
                children: None,
                grandchildren,
            },
        )
    }

    /// 家系の取得（詳細を開いたときの親・子と、親子のタブが出ているので出る家系の残り）を届ける。
    fn family_loaded(state: &mut State, (relations, issues): (IssueRelations, FamilyIssues)) {
        let target = state.detail.relations_pending.clone().unwrap();
        let effects = state.update(Msg::IssueRelationsLoaded { target, relations });
        let (target, _) = family_request_of(&effects);
        state.update(Msg::IssueFamilyLoaded {
            target,
            result: Ok(issues),
        });
    }

    /// 課題一覧 AAA で AAA-1 を開き、親子のタブに家系 AAA-1、AAA-10（子）、AAA-20（孫、ID 20）を出した状態。
    fn with_family_tab() -> State {
        let mut state = with_linked_issue("本文", "");
        state.update(char_key('l'));
        state.update(char_key(']'));
        family_loaded(
            &mut state,
            top_family(vec![family_row(20, "AAA-20", "", Some(10))]),
        );
        assert_eq!(
            family_rows(&state),
            row_shape(&[
                ("AAA-1", 0, true),
                ("AAA-10", 1, false),
                ("AAA-20", 2, false)
            ])
        );
        state
    }

    fn family_cursor(state: &State) -> Option<usize> {
        state
            .links
            .as_ref()
            .filter(|p| p.tab == LinkTab::Family)
            .map(|p| p.cursor)
    }

    /// 作成のフォームの候補を届け、件名を入れて種別と優先度を先頭から選び、確認画面から送る。作成の要求を返す。
    fn fill_and_send_create(state: &mut State, options: &[Effect]) -> (u64, NewIssue) {
        let [Effect::FetchCreateOptions { generation, .. }] = options else {
            panic!("{options:?}");
        };
        state.update(Msg::CreateOptionsLoaded {
            generation: *generation,
            result: Ok(CreateOptions {
                candidates: CreateCandidates {
                    issue_types: vec![candidate(41, "タスク")],
                    priorities: vec![candidate(51, "高")],
                    users: vec![candidate(21, "自分の名前")],
                    milestones: Vec::new(),
                    myself_id: 21,
                    statuses: Vec::new(),
                    resolutions: Vec::new(),
                },
                issue_type_id: None,
                priority_id: None,
                assignee_id: None,
                defaults_error: None,
            }),
        });
        type_text(state, "子");
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(key(KeyCode::Enter));
        let effects = state.update(char_key('y'));
        let [
            Effect::CreateIssue {
                generation, issue, ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        (*generation, issue.clone())
    }

    #[test]
    fn add_child_opens_the_create_form_over_the_family_tab_with_the_row_as_the_parent() {
        let mut state = with_family_tab();
        state.update(char_key('j'));
        let effects = state.update(char_key('a'));
        assert!(
            matches!(
                effects.as_slice(),
                [Effect::FetchCreateOptions { project_id: 1, .. }]
            ),
            "{effects:?}"
        );
        let form = state.create.as_ref().unwrap();
        let FormTarget::Create { project, parent } = &form.target else {
            panic!("{:?}", form.target);
        };
        assert_eq!(
            (project.key.as_str(), parent.as_deref()),
            ("AAA", Some("AAA-10"))
        );
        // ポップアップは閉じず、キーはフォームが受け取る。
        assert_eq!(family_cursor(&state), Some(1));
        // 確認の y で 1 回だけ送り、親の ID を付ける。
        let (_, issue) = fill_and_send_create(&mut state, &effects);
        assert_eq!(
            issue,
            NewIssue {
                project_id: 1,
                summary: "子".to_string(),
                issue_type_id: Some(41),
                priority_id: Some(51),
                parent_issue_id: Some(10),
                ..NewIssue::default()
            }
        );
    }

    #[test]
    fn add_child_success_refreshes_the_detail_and_selects_the_created_row_when_the_family_arrives()
    {
        let mut state = with_family_tab();
        let effects = state.update(char_key('a'));
        let (generation, _) = fill_and_send_create(&mut state, &effects);
        let effects = state.update(Msg::IssueCreated {
            generation,
            result: Ok("AAA-30".to_string()),
        });
        // 課題一覧に加えて詳細を取り直す。
        assert!(fetches_issues(&effects), "{effects:?}");
        assert_eq!(detail_target_of(&effects).key, "AAA-1");
        // 結果の画面を Esc で閉じると親子のタブに戻る。
        state.update(key(KeyCode::Esc));
        assert!(state.create.is_none());
        assert_eq!(family_cursor(&state), Some(0));
        // 詳細が届くと家系を捨て、親・子と家系を取り直して、追加した行を選ぶ。
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(detail("AAA-1")),
        });
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Loading);
        family_loaded(
            &mut state,
            top_family(vec![
                family_row(20, "AAA-20", "", Some(10)),
                family_row(30, "AAA-30", "", Some(10)),
            ]),
        );
        assert_eq!(family_rows(&state).len(), 4);
        assert_eq!(family_cursor(&state), Some(3));
        assert_eq!(state.family_cursor_key, None);
    }

    #[test]
    fn add_child_result_unknown_or_performed_refreshes_and_keeps_the_row_where_a_was_pressed() {
        for write in [Write::Unknown, Write::Performed] {
            let mut state = with_family_tab();
            state.update(char_key('j'));
            let effects = state.update(char_key('a'));
            let (generation, _) = fill_and_send_create(&mut state, &effects);
            let effects = state.update(Msg::IssueCreated {
                generation,
                result: Err(WriteFailure {
                    message: "通信エラー: 切断".to_string(),
                    write,
                }),
            });
            assert!(fetches_issues(&effects), "{effects:?}");
            state.update(key(KeyCode::Esc));
            state.update(Msg::IssueDetailLoaded {
                target: detail_target_of(&effects),
                result: Ok(detail("AAA-1")),
            });
            // 取り直し中は行がなく、キーでカーソルが 0 に抑えられても、届いたら元の行へ戻る。
            state.update(char_key('j'));
            assert_eq!(family_cursor(&state), Some(0));
            family_loaded(
                &mut state,
                top_family(vec![family_row(20, "AAA-20", "", Some(10))]),
            );
            assert_eq!(family_cursor(&state), Some(1), "{write:?}");
        }
    }

    #[test]
    fn add_child_not_performed_returns_to_the_form_without_refreshing() {
        let mut state = with_family_tab();
        let effects = state.update(char_key('a'));
        let (generation, _) = fill_and_send_create(&mut state, &effects);
        let effects = state.update(Msg::IssueCreated {
            generation,
            result: Err(WriteFailure {
                message: "API エラー".to_string(),
                write: Write::NotPerformed,
            }),
        });
        assert_eq!(effects, Vec::new());
        assert_eq!(state.create.as_ref().unwrap().stage, CreateStage::Editing);
        assert_eq!(state.family_cursor_key, None);
        assert_eq!(family_rows(&state).len(), 3);
    }

    #[test]
    fn add_child_cancel_keeps_the_row_where_a_was_pressed() {
        let mut state = with_family_tab();
        state.update(char_key('j'));
        state.update(char_key('a'));
        type_text(&mut state, "x");
        state.update(key(KeyCode::Esc));
        state.update(char_key('y'));
        assert!(state.create.is_none());
        assert_eq!(family_cursor(&state), Some(1));
        assert_eq!(state.family_cursor_key, None);
    }

    #[test]
    fn add_child_is_refused_on_rows_that_cannot_have_a_child_without_a_request() {
        let refused = |state: &mut State, cursor: usize, text: &str| {
            state.links.as_mut().unwrap().cursor = cursor;
            assert_eq!(state.update(char_key('a')), Vec::new());
            assert!(state.create.is_none());
            assert_eq!(state.notice.as_deref(), Some(text));
            assert_eq!(family_cursor(state), Some(cursor));
            // 次のキーで消える。
            state.update(char_key('k'));
            assert_eq!(state.notice, None);
        };
        let mut state = with_family_tab();
        refused(&mut state, 2, "孫課題には子課題を追加できません");
        let set_project = |state: &mut State, subtasking: bool, grandchild: bool| {
            let project = &mut state
                .issue_list
                .as_mut()
                .unwrap()
                .resolved
                .as_mut()
                .unwrap()
                .project;
            project.subtasking_enabled = subtasking;
            project.grandchild_issue_enabled = grandchild;
        };
        set_project(&mut state, true, false);
        refused(
            &mut state,
            1,
            "このプロジェクトは孫課題が無効なので、子課題には子課題を追加できません",
        );
        set_project(&mut state, false, false);
        refused(
            &mut state,
            0,
            "このプロジェクトは親子課題が無効なので、子課題を追加できません",
        );

        // 課題一覧のプロジェクトと違うプロジェクトの課題の行（最上位 PPP-0）。
        let mut state = with_linked_issue("本文", "");
        opened_as_a_child(&mut state);
        state.update(char_key('l'));
        let (target, _) = family_request_of(&state.update(char_key(']')));
        state.update(Msg::IssueFamilyLoaded {
            target,
            result: Ok(siblings_of_a_child()),
        });
        refused(
            &mut state,
            0,
            "プロジェクトが違うので子課題を追加できません。Ctrl+P で切り替え後、課題を開いて追加してください",
        );
    }

    #[test]
    fn add_child_does_nothing_without_family_rows_or_on_other_tabs() {
        // 家系が取得中。
        let mut state = with_linked_issue("AAA-2", "");
        state.update(char_key('l'));
        state.update(char_key(']'));
        assert_eq!(state.relation_rows(LinkTab::Family), Fetched::Loading);
        assert_eq!(state.update(char_key('a')), Vec::new());
        assert!(state.create.is_none());
        assert_eq!(state.notice, None);
        // リンクのタブ（子を持つ子がないので、家系は親・子から組み立てる）。
        relations_loaded(&mut state, top_family(Vec::new()).0);
        state.update(char_key('['));
        assert_eq!(state.update(char_key('a')), Vec::new());
        assert!(state.create.is_none());
        assert!(state.links.is_some());
        // 課題一覧のプロジェクトが未解決。
        state.update(char_key(']'));
        assert_eq!(family_rows(&state).len(), 2);
        state.issue_list.as_mut().unwrap().resolved = None;
        assert_eq!(state.update(char_key('a')), Vec::new());
        assert!(state.create.is_none());
        assert_eq!(state.notice, None);
    }

    #[test]
    fn add_child_row_key_to_select_is_discarded_when_another_issue_opens() {
        let mut state = with_family_tab();
        let effects = state.update(char_key('a'));
        let (generation, _) = fill_and_send_create(&mut state, &effects);
        state.update(Msg::IssueCreated {
            generation,
            result: Ok("AAA-30".to_string()),
        });
        assert_eq!(state.family_cursor_key.as_deref(), Some("AAA-30"));
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Up));
        state.update(key(KeyCode::Enter));
        assert_eq!(state.opened.as_deref(), Some("AAA-0"));
        assert_eq!(state.family_cursor_key, None);
    }

    #[test]
    fn create_with_c_has_no_parent() {
        let mut state = with_issue_list();
        open_create_with(&mut state, [None, None, None]);
        let form = state.create.as_ref().unwrap();
        assert!(matches!(
            &form.target,
            FormTarget::Create { parent: None, .. }
        ));
        assert_eq!(form.draft().parent_issue_id, None);
    }

    #[test]
    fn related_tab_rows_follow_like_body_links_and_backspace_goes_back() {
        let mut state = with_linked_issue("![image][a.png]", "");
        state.detail.shown.as_mut().unwrap().attachments = vec![Attachment {
            id: 21,
            name: "a.png".to_string(),
            size: 10,
            ..Attachment::default()
        }];
        let mut related = rows("BBB", 1);
        related.extend(rows("AAA", 1));
        relations_loaded(
            &mut state,
            IssueRelations {
                related: Fetched::Loaded(related),
                ..loaded_relations()
            },
        );
        // API が返した順（別のプロジェクトの課題も）。
        let Fetched::Loaded(shown) = state.relation_rows(LinkTab::Related) else {
            panic!();
        };
        let keys: Vec<&str> = shown.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, ["BBB-0", "AAA-0"]);

        // リンクのタブの添付の画像の行では d で保存する。親子のタブでは何もしない。関連のタブは解除の確認（要求は出さない）。
        state.update(char_key('l'));
        assert!(matches!(
            state.update(char_key('d')).as_slice(),
            [Effect::DownloadAttachment { .. }]
        ));
        state.update(char_key(']'));
        assert_eq!(state.update(char_key('d')), Vec::new());
        assert!(state.related_edit.is_none());
        state.update(char_key(']'));
        assert_eq!(state.update(char_key('d')), Vec::new());
        state.update(key(KeyCode::Esc));
        assert!(state.related_edit.is_none());
        assert!(state.links.is_some());

        // Enter で本文のリンクと同じ経路でたどり、Backspace で戻る。
        let target = detail_target_of(&state.update(key(KeyCode::Enter)));
        assert_eq!(target.key, "BBB-0");
        assert!(state.links.is_none());
        assert_eq!(state.opened.as_deref(), Some("AAA-1"));
        followed(&mut state, target);
        assert_eq!(state.opened.as_deref(), Some("BBB-0"));
        assert_eq!(state.history, ["AAA-1"]);
        let back = detail_target_of(&state.update(key(KeyCode::Backspace)));
        assert_eq!(back.key, "AAA-1");
        followed(&mut state, back);
        assert_eq!(state.opened.as_deref(), Some("AAA-1"));
        assert!(state.history.is_empty());

        // 開けなければ今の課題に留まってエラーを出す。
        relations_loaded(
            &mut state,
            IssueRelations {
                related: Fetched::Loaded(rows("ZZZ", 1)),
                ..loaded_relations()
            },
        );
        state.update(char_key('l'));
        let target = detail_target_of(&state.update(key(KeyCode::Enter)));
        state.update(Msg::IssueDetailLoaded {
            target,
            result: Err("課題が見つかりません".to_string()),
        });
        assert_eq!(state.opened.as_deref(), Some("AAA-1"));
        assert_eq!(state.error.as_deref(), Some("課題が見つかりません"));
    }

    /// 課題一覧 AAA で AAA-1（ID 1）を開き、関連 BBB-5（ID 55）を届けて関連のタブを出した状態。
    fn with_related_tab() -> State {
        let mut state = with_linked_issue("本文", "");
        relations_loaded(
            &mut state,
            IssueRelations {
                related: Fetched::Loaded(vec![family_row(55, "BBB-5", "", None)]),
                ..loaded_relations()
            },
        );
        state.update(char_key('l'));
        state.update(char_key('['));
        state.update(char_key('['));
        assert_eq!(state.links.as_ref().map(|p| p.tab), Some(LinkTab::Related));
        state
    }

    #[test]
    fn related_edit_is_refused_while_following_a_related_row() {
        let mut state = with_related_tab();
        let target = detail_target_of(&state.update(key(KeyCode::Enter)));
        assert_eq!(target.key, "BBB-5");
        // 詳細が届く前は、追加も解除も開かない（届くと開いている課題が変わるため）。
        state.update(char_key('l'));
        assert_eq!(state.links.as_ref().map(|p| p.tab), Some(LinkTab::Related));
        for c in ['a', 'd'] {
            state.notice = None;
            assert_eq!(state.update(char_key(c)), Vec::new());
            assert!(state.related_edit.is_none());
            assert_eq!(state.notice.as_deref(), Some("取得中です"));
        }
        // 届いた後は開ける。
        followed(&mut state, target);
        assert_eq!(state.opened.as_deref(), Some("BBB-5"));
        state.update(char_key('l'));
        assert_eq!(state.links.as_ref().map(|p| p.tab), Some(LinkTab::Related));
        assert_eq!(state.update(char_key('a')), Vec::new());
        assert_eq!(related_stage(&state), Some(RelatedStage::Input));
        assert_eq!(state.related_edit.as_ref().unwrap().key, "BBB-5");
    }

    fn related_stage(state: &State) -> Option<RelatedStage> {
        state.related_edit.as_ref().map(|e| e.stage.clone())
    }

    /// `a` で入力欄を開き、`text` を入れて `Enter` で探す。探す要求を返す。
    fn find_related(state: &mut State, text: &str) -> (u64, RelatedLookup) {
        assert_eq!(state.update(char_key('a')), Vec::new());
        assert_eq!(related_stage(state), Some(RelatedStage::Input));
        type_text(state, text);
        let effects = state.update(key(KeyCode::Enter));
        let [Effect::FindRelatedCandidates { generation, lookup }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(
            related_stage(state),
            Some(RelatedStage::Searching(*generation))
        );
        (*generation, lookup.clone())
    }

    /// 候補を届け、`down` 行下を選んで確認へ進み、`y` で送る。送る要求を返す。
    fn choose_and_send(
        state: &mut State,
        generation: u64,
        found: Vec<IssueRow>,
        down: usize,
    ) -> Vec<Effect> {
        state.update(Msg::RelatedCandidatesLoaded {
            generation,
            result: Ok(found),
        });
        assert_eq!(related_stage(state), Some(RelatedStage::Choosing));
        for _ in 0..down {
            state.update(char_key('j'));
        }
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert_eq!(related_stage(state), Some(RelatedStage::Confirming));
        state.update(char_key('y'))
    }

    #[test]
    fn add_related_with_an_issue_key_fetches_that_issue_and_sends_once_after_confirming() {
        let mut state = with_related_tab();
        let (generation, lookup) = find_related(&mut state, " CCC-12 ");
        // 課題キーの形は直接取得する（プロジェクトの一覧にないキーでも）。
        assert_eq!(lookup, RelatedLookup::Key("CCC-12".to_string()));
        let effects = choose_and_send(
            &mut state,
            generation,
            vec![family_row(120, "CCC-12", "", None)],
            0,
        );
        let [
            Effect::AddRelatedIssue {
                generation,
                key: issue_key,
                target_id,
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        assert_eq!((issue_key.as_str(), *target_id), ("AAA-1", 120));
        assert_eq!(
            related_stage(&state),
            Some(RelatedStage::Sending(*generation))
        );
        // 送信中はキーを受けない（再送しない）。
        for code in [KeyCode::Char('y'), KeyCode::Enter, KeyCode::Esc] {
            assert_eq!(state.update(key(code)), Vec::new());
        }
        assert_eq!(
            related_stage(&state),
            Some(RelatedStage::Sending(*generation))
        );
        // 成功で閉じて詳細を取り直す（詳細が届くと関連も取り直す）。関連のタブは開いたまま。
        let effects = state.update(Msg::RelatedIssueWritten {
            generation: *generation,
            result: Ok(()),
        });
        assert!(state.related_edit.is_none());
        assert_eq!(state.links.as_ref().map(|p| p.tab), Some(LinkTab::Related));
        let target = detail_target_of(&effects);
        assert_eq!(target.key, "AAA-1");
        let effects = state.update(Msg::IssueDetailLoaded {
            target,
            result: Ok(detail("AAA-1")),
        });
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, Effect::FetchIssueRelations { .. })),
            "{effects:?}"
        );
        assert_eq!(state.relation_rows(LinkTab::Related), Fetched::Loading);
    }

    #[test]
    fn add_related_with_a_keyword_searches_all_projects_and_lets_the_user_pick_a_row() {
        let mut state = with_related_tab();
        let (generation, lookup) = find_related(&mut state, "  検索 語 ");
        assert_eq!(
            lookup,
            RelatedLookup::Search(IssueQuery {
                keyword: Some("検索 語".to_string()),
                ..IssueQuery::default()
            })
        );
        let effects = choose_and_send(
            &mut state,
            generation,
            vec![
                family_row(70, "DDD-7", "", None),
                family_row(80, "EEE-8", "", None),
            ],
            1,
        );
        assert!(
            matches!(
                effects.as_slice(),
                [Effect::AddRelatedIssue { target_id: 80, .. }]
            ),
            "{effects:?}"
        );
    }

    #[test]
    fn add_related_refuses_the_opened_issue_itself_without_sending() {
        let mut state = with_related_tab();
        let (generation, _) = find_related(&mut state, "AAA-1");
        state.update(Msg::RelatedCandidatesLoaded {
            generation,
            result: Ok(vec![family_row(1, "AAA-1", "", None)]),
        });
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert_eq!(
            state.notice.as_deref(),
            Some("開いている課題自身は関連課題にできません")
        );
        assert_eq!(related_stage(&state), Some(RelatedStage::Choosing));
        assert_eq!(state.update(char_key('y')), Vec::new());
    }

    #[test]
    fn add_related_input_steps_back_with_esc_and_ignores_an_empty_input() {
        let mut state = with_related_tab();
        state.update(char_key('a'));
        // 空の入力では探さない。
        type_text(&mut state, "  ");
        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        assert_eq!(related_stage(&state), Some(RelatedStage::Input));
        state.update(key(KeyCode::Esc));
        assert!(state.related_edit.is_none());
        assert!(state.links.is_some());

        // 確認の n で一覧へ、一覧の Esc で入力を残して入力欄へ戻る。
        let (generation, _) = find_related(&mut state, "語");
        state.update(Msg::RelatedCandidatesLoaded {
            generation,
            result: Ok(vec![family_row(70, "DDD-7", "", None)]),
        });
        state.update(key(KeyCode::Enter));
        state.update(char_key('n'));
        assert_eq!(related_stage(&state), Some(RelatedStage::Choosing));
        state.update(key(KeyCode::Esc));
        assert_eq!(related_stage(&state), Some(RelatedStage::Input));
        assert_eq!(state.related_edit.as_ref().unwrap().input.value(), "語");
    }

    #[test]
    fn add_related_discards_stale_candidates_and_shows_a_lookup_failure_on_the_bottom_line() {
        let mut state = with_related_tab();
        let (first, _) = find_related(&mut state, "語");
        // 探している間の Esc で入力欄へ戻り、その後に届いた応答は捨てる。
        state.update(key(KeyCode::Esc));
        assert_eq!(related_stage(&state), Some(RelatedStage::Input));
        state.update(Msg::RelatedCandidatesLoaded {
            generation: first,
            result: Ok(vec![family_row(70, "DDD-7", "", None)]),
        });
        assert_eq!(related_stage(&state), Some(RelatedStage::Input));
        assert_eq!(state.related_edit.as_ref().unwrap().found, None);
        // 取得の失敗は入力欄へ戻して下の行にエラー。
        let effects = state.update(key(KeyCode::Enter));
        let [Effect::FindRelatedCandidates { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::RelatedCandidatesLoaded {
            generation: *generation,
            result: Err("API エラー: 見つかりません".to_string()),
        });
        assert_eq!(related_stage(&state), Some(RelatedStage::Input));
        assert_eq!(state.error.as_deref(), Some("API エラー: 見つかりません"));
    }

    #[test]
    fn remove_related_confirms_the_selected_row_and_sends_delete_once() {
        let mut state = with_related_tab();
        assert_eq!(state.update(char_key('d')), Vec::new());
        assert_eq!(related_stage(&state), Some(RelatedStage::Confirming));
        assert_eq!(
            state
                .related_edit
                .as_ref()
                .unwrap()
                .target
                .as_ref()
                .map(|t| t.key.as_str()),
            Some("BBB-5")
        );
        // n で送らずに関連のタブへ戻る。
        assert_eq!(state.update(char_key('n')), Vec::new());
        assert!(state.related_edit.is_none());
        assert!(state.links.is_some());
        state.update(char_key('d'));
        let effects = state.update(char_key('y'));
        let [
            Effect::RemoveRelatedIssue {
                generation,
                key: issue_key,
                target_id,
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        assert_eq!((issue_key.as_str(), *target_id), ("AAA-1", 55));
        assert_eq!(state.update(char_key('y')), Vec::new());
        let effects = state.update(Msg::RelatedIssueWritten {
            generation: *generation,
            result: Ok(()),
        });
        assert!(state.related_edit.is_none());
        assert_eq!(detail_target_of(&effects).key, "AAA-1");
    }

    #[test]
    fn remove_related_does_nothing_without_rows() {
        for related in [
            Fetched::Loading,
            Fetched::Failed,
            Fetched::Loaded(Vec::new()),
        ] {
            let mut state = with_linked_issue("本文", "");
            if related != Fetched::Loading {
                relations_loaded(
                    &mut state,
                    IssueRelations {
                        related,
                        ..loaded_relations()
                    },
                );
            }
            state.update(char_key('l'));
            state.update(char_key('['));
            state.update(char_key('['));
            assert_eq!(state.update(char_key('d')), Vec::new());
            assert!(state.related_edit.is_none());
        }
    }

    #[test]
    fn related_write_not_performed_shows_the_error_and_returns_to_editing_without_refreshing() {
        let not_performed = || {
            Err(WriteFailure {
                message: "API エラー: x".to_string(),
                write: Write::NotPerformed,
            })
        };
        // 追加は結果の一覧へ戻る。
        let mut state = with_related_tab();
        let (generation, _) = find_related(&mut state, "語");
        let effects = choose_and_send(
            &mut state,
            generation,
            vec![family_row(70, "DDD-7", "", None)],
            0,
        );
        let [Effect::AddRelatedIssue { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let effects = state.update(Msg::RelatedIssueWritten {
            generation: *generation,
            result: not_performed(),
        });
        assert_eq!(effects, Vec::new());
        assert_eq!(related_stage(&state), Some(RelatedStage::Choosing));
        assert_eq!(
            state.error.as_deref(),
            Some("API エラー: x（書込み: 未実施）")
        );
        // 解除は関連のタブへ戻る。
        let mut state = with_related_tab();
        state.update(char_key('d'));
        let effects = state.update(char_key('y'));
        let [Effect::RemoveRelatedIssue { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let effects = state.update(Msg::RelatedIssueWritten {
            generation: *generation,
            result: not_performed(),
        });
        assert_eq!(effects, Vec::new());
        assert!(state.related_edit.is_none());
        assert!(state.links.is_some());
        assert_eq!(
            state.error.as_deref(),
            Some("API エラー: x（書込み: 未実施）")
        );
    }

    #[test]
    fn related_write_unknown_or_performed_shows_the_result_refreshes_and_closes_only_with_esc() {
        for write in [Write::Unknown, Write::Performed] {
            let mut state = with_related_tab();
            state.update(char_key('d'));
            let effects = state.update(char_key('y'));
            let [Effect::RemoveRelatedIssue { generation, .. }] = effects.as_slice() else {
                panic!("{effects:?}");
            };
            let effects = state.update(Msg::RelatedIssueWritten {
                generation: *generation,
                result: Err(WriteFailure {
                    message: "通信エラー: x".to_string(),
                    write,
                }),
            });
            assert_eq!(
                related_stage(&state),
                Some(RelatedStage::Done(format!(
                    "通信エラー: x{}",
                    write.sentence()
                )))
            );
            assert_eq!(detail_target_of(&effects).key, "AAA-1");
            // 再送しない。Esc で閉じるだけ。
            for c in ['y', 'd', 'a'] {
                assert_eq!(state.update(char_key(c)), Vec::new());
            }
            assert!(state.related_edit.is_some());
            assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
            assert!(state.related_edit.is_none());
            assert!(state.links.is_some());
        }
    }

    #[test]
    fn related_write_response_for_another_request_is_discarded() {
        let mut state = with_related_tab();
        state.update(char_key('d'));
        let effects = state.update(char_key('y'));
        let [Effect::RemoveRelatedIssue { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(
            state.update(Msg::RelatedIssueWritten {
                generation: generation + 100,
                result: Ok(()),
            }),
            Vec::new()
        );
        assert_eq!(
            related_stage(&state),
            Some(RelatedStage::Sending(*generation))
        );
    }

    #[test]
    fn add_related_is_only_on_the_related_tab_and_pasting_goes_to_the_input() {
        let mut state = with_related_tab();
        // リンクのタブの a は何もしない。
        state.update(char_key(']'));
        state.update(char_key(']'));
        assert_eq!(state.update(char_key('a')), Vec::new());
        assert!(state.related_edit.is_none());
        state.update(char_key('['));
        state.update(char_key('['));
        state.update(char_key('a'));
        state.update(Msg::Paste("CCC-\n3".to_string()));
        assert_eq!(state.related_edit.as_ref().unwrap().input.value(), "CCC- 3");
    }

    /// AAA-1 に画像（ID 21）と画像以外（ID 22）の添付があり、添付のタブを出した状態。
    fn with_attachments_tab() -> State {
        let mut state = with_linked_issue("本文", "コメント");
        state.detail.shown.as_mut().unwrap().attachments = attachments_of(&["a.png", "b.txt"]);
        state.update(char_key('l'));
        state.update(char_key('['));
        assert_eq!(
            state.links.as_ref().map(|p| p.tab),
            Some(LinkTab::Attachments)
        );
        state
    }

    fn attachments_of(names: &[&str]) -> Vec<Attachment> {
        (21..)
            .zip(names)
            .map(|(id, name)| Attachment {
                id,
                name: name.to_string(),
                size: 10,
                ..Attachment::default()
            })
            .collect()
    }

    /// 選んだ添付の削除を `x` と `y` で送り、要求の世代を返す。
    fn send_attachment_delete(state: &mut State) -> u64 {
        assert_eq!(state.update(char_key('x')), Vec::new());
        let effects = state.update(char_key('y'));
        let [Effect::DeleteAttachment { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        *generation
    }

    fn attachment_delete_stage(state: &State) -> Option<AttachmentDeleteStage> {
        state.attachment_delete.as_ref().map(|d| d.stage.clone())
    }

    /// 詳細とコメントの最新のページの取り直しだけか。
    fn assert_refreshes_detail_and_comments(effects: &[Effect]) {
        let [
            Effect::FetchIssueDetail { target: detail },
            Effect::FetchComments {
                target: comments,
                fetch: CommentFetch::Newest,
                with_count: true,
            },
        ] = effects
        else {
            panic!("{effects:?}");
        };
        assert_eq!(
            (detail.key.as_str(), comments.key.as_str()),
            ("AAA-1", "AAA-1")
        );
    }

    #[test]
    fn attachments_tab_lists_all_files_for_either_focus_and_d_downloads_the_selected_one() {
        let mut state = with_attachments_tab();
        for focus in [Focus::Detail, Focus::Comments] {
            assert_eq!(state.focus, focus);
            assert_eq!(
                state.attachment_rows(),
                Fetched::Loaded(attachments_of(&["a.png", "b.txt"]).as_slice())
            );
            // Enter は何もしない。
            let before = state.links.clone();
            assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
            assert_eq!(state.links, before);
            // 画像以外も保存でき、ポップアップは開いたまま。
            state.update(char_key('j'));
            assert_eq!(
                state.update(char_key('d')),
                vec![Effect::DownloadAttachment {
                    key: "AAA-1".to_string(),
                    id: 22,
                    name: "b.txt".to_string(),
                }]
            );
            assert!(state.links.is_some());
            state.update(char_key('x'));
            assert_eq!(state.attachment_delete.as_ref().unwrap().attachment.id, 22);
            state.update(key(KeyCode::Esc));
            // コメントのフォーカスで開き直す（最後のタブから）。
            state.update(key(KeyCode::Esc));
            state.update(key(KeyCode::Tab));
            state.update(char_key('l'));
        }
    }

    #[test]
    fn attachments_tab_ignores_d_and_x_without_rows() {
        let mut state = with_attachments_tab();
        let check = |state: &mut State, rows: Fetched<&[Attachment]>| {
            assert_eq!(state.attachment_rows(), rows);
            for c in ['d', 'x'] {
                assert_eq!(state.update(char_key(c)), Vec::new());
                assert!(state.attachment_delete.is_none());
            }
        };
        state.detail.shown.as_mut().unwrap().attachments.clear();
        check(&mut state, Fetched::Loaded(&[]));
        // コメントだけ先に届いて開いたとき。詳細の取得に失敗したら Failed。
        state.detail.shown = None;
        let effects = state.refresh_detail();
        check(&mut state, Fetched::Loading);
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Err("通信エラー".to_string()),
        });
        check(&mut state, Fetched::Failed);
    }

    #[test]
    fn attachment_add_and_delete_are_refused_while_following_an_issue() {
        for c in ['a', 'x'] {
            let mut state = with_attachments_tab();
            state.follow_issue("AAA-2".to_string(), false);
            assert_eq!(state.update(char_key(c)), Vec::new());
            assert!(state.create.is_none() && state.attachment_delete.is_none());
            assert_eq!(state.notice.as_deref(), Some("取得中です"));
        }
    }

    #[test]
    fn attachment_add_opens_the_form_of_the_focus_and_returns_to_the_refreshed_tab() {
        for (focus, target) in [
            (Focus::Detail, FormTarget::Update("AAA-1".to_string())),
            (Focus::Comments, FormTarget::AddComment("AAA-1".to_string())),
        ] {
            // 添付が 1 件もない課題。
            let mut state = with_attachments_tab();
            state.detail.shown.as_mut().unwrap().attachments.clear();
            if focus == Focus::Comments {
                state.update(key(KeyCode::Esc));
                state.update(key(KeyCode::Tab));
                state.update(char_key('l'));
            }
            assert_eq!(state.focus, focus);
            let open = |state: &mut State| {
                let effects = state.update(char_key('a'));
                let [Effect::FetchUpdateOptions { generation, key }] = effects.as_slice() else {
                    panic!("{effects:?}");
                };
                assert_eq!(key, "AAA-1");
                // 候補が届いた後も添付の欄を選んだまま。
                load_update_values(state, *generation);
                let form = state.create.as_ref().unwrap();
                assert_eq!(
                    (&form.target, form.field),
                    (&target, CreateField::Attachments)
                );
            };
            let assert_on_tab = |state: &State| {
                assert!(state.create.is_none());
                assert_eq!(
                    state.links.as_ref().map(|p| p.tab),
                    Some(LinkTab::Attachments)
                );
            };
            // 取り消すと添付のタブに戻る。
            state.error = Some("前の失敗".to_string());
            open(&mut state);
            assert_eq!(state.error, None);
            state.update(key(KeyCode::Esc));
            assert_on_tab(&state);

            // 送った後は詳細とコメントを取り直し、結果を閉じると新しい添付が一覧に出る。
            open(&mut state);
            attach(&mut state, &["new.png"]);
            state.update(key(KeyCode::Enter));
            let effects = state.update(char_key('y'));
            let result = Ok("AAA-1".to_string());
            let written = match (focus, effects.as_slice()) {
                (Focus::Detail, &[Effect::UpdateIssue { generation, .. }]) => {
                    Msg::IssueUpdated { generation, result }
                }
                (Focus::Comments, &[Effect::AddComment { generation, .. }]) => {
                    Msg::CommentWritten { generation, result }
                }
                _ => panic!("{effects:?}"),
            };
            let effects = state.update(written);
            let at = effects
                .iter()
                .position(|e| matches!(e, Effect::FetchIssueDetail { .. }))
                .expect("詳細を取り直す");
            assert_refreshes_detail_and_comments(&effects[at..]);
            state.update(key(KeyCode::Esc));
            assert_on_tab(&state);
            let mut shown = detail("AAA-1");
            shown.attachments = attachments_of(&["new.png"]);
            state.update(Msg::IssueDetailLoaded {
                target: detail_target_of(&effects[at..]),
                result: Ok(shown),
            });
            assert_eq!(
                state.attachment_rows(),
                Fetched::Loaded(attachments_of(&["new.png"]).as_slice())
            );
        }
    }

    #[test]
    fn attachment_delete_is_sent_once_after_y_and_refreshes_the_detail_and_comments() {
        let mut state = with_attachments_tab();
        state.update(char_key('j'));
        // n と Esc で送らずに添付のタブへ戻る。他のキーは何もしない。
        for cancel in [char_key('n'), key(KeyCode::Esc)] {
            state.update(char_key('x'));
            assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
            assert_eq!(state.update(char_key('x')), Vec::new());
            assert_eq!(
                attachment_delete_stage(&state),
                Some(AttachmentDeleteStage::Confirming)
            );
            assert_eq!(state.update(cancel), Vec::new());
            assert!(state.attachment_delete.is_none());
            assert_eq!(state.links.as_ref().map(|p| p.cursor), Some(1));
        }
        state.update(char_key('x'));
        let effects = state.update(char_key('y'));
        let [
            Effect::DeleteAttachment {
                generation,
                key: issue_key,
                attachment_id,
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        assert_eq!((issue_key.as_str(), *attachment_id), ("AAA-1", 22));
        // 送信中はキーを受けず、別の世代の応答は捨てる。
        let sending = Some(AttachmentDeleteStage::Sending(*generation));
        for pressed in [char_key('y'), char_key('n'), key(KeyCode::Esc)] {
            assert_eq!(state.update(pressed), Vec::new());
        }
        assert_eq!(
            state.update(Msg::AttachmentDeleted {
                generation: generation + 100,
                result: Ok(()),
            }),
            Vec::new()
        );
        assert_eq!(attachment_delete_stage(&state), sending);

        let effects = state.update(Msg::AttachmentDeleted {
            generation: *generation,
            result: Ok(()),
        });
        assert!(state.attachment_delete.is_none());
        assert_refreshes_detail_and_comments(&effects);
        // 最後の行が消えたら、残った最後の行を選ぶ。
        let mut shown = detail("AAA-1");
        shown.attachments = attachments_of(&["a.png"]);
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(shown),
        });
        state.update(char_key('x'));
        assert_eq!(state.attachment_delete.as_ref().unwrap().attachment.id, 21);
    }

    #[test]
    fn attachment_delete_keeps_the_confirmed_target_when_a_refresh_drops_it() {
        let mut state = with_attachments_tab();
        let effects = state.refresh_detail();
        state.update(char_key('x'));
        let mut shown = detail("AAA-1");
        shown.attachments = attachments_of(&["a.png", "b.txt"]).split_off(1);
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(shown.clone()),
        });
        assert_eq!(
            state.attachment_rows(),
            Fetched::Loaded(shown.attachments.as_slice())
        );
        let effects = state.update(char_key('y'));
        assert!(
            matches!(
                effects.as_slice(),
                [Effect::DeleteAttachment {
                    attachment_id: 21,
                    ..
                }]
            ),
            "{effects:?}"
        );
    }

    #[test]
    fn deleted_attachment_leaves_the_links_tab_only_on_success() {
        let image = |id, name: &str| LinkTarget::Attachment {
            id,
            name: name.to_string(),
        };
        let url = LinkTarget::Url("https://example.com/c".to_string());
        let both = vec![image(21, "a.png"), image(22, "b.png"), url.clone()];
        let not_performed = Err(WriteFailure {
            message: "API エラー: x".to_string(),
            write: Write::NotPerformed,
        });
        for (result, expected) in [
            (Ok(()), vec![image(22, "b.png"), url]),
            (not_performed, both.clone()),
        ] {
            let mut state = with_linked_issue(
                "![image][a.png] ![image][b.png] https://example.com/c",
                "コメント",
            );
            state.detail.shown.as_mut().unwrap().attachments = attachments_of(&["a.png", "b.png"]);
            state.update(char_key('l'));
            assert_eq!(popup_targets(&state), both);
            state.update(char_key('['));
            let generation = send_attachment_delete(&mut state);
            state.update(Msg::AttachmentDeleted { generation, result });
            state.update(char_key(']'));
            assert_eq!(state.links.as_ref().map(|p| p.tab), Some(LinkTab::Links));
            assert_eq!(popup_targets(&state), expected);
        }
    }

    #[test]
    fn attachment_delete_not_performed_returns_to_the_tab_with_the_error_without_refreshing() {
        let mut state = with_attachments_tab();
        let generation = send_attachment_delete(&mut state);
        let effects = state.update(Msg::AttachmentDeleted {
            generation,
            result: Err(WriteFailure {
                message: "API エラー: x".to_string(),
                write: Write::NotPerformed,
            }),
        });
        assert_eq!(effects, Vec::new());
        assert!(state.attachment_delete.is_none());
        assert!(state.links.is_some());
        assert_eq!(
            state.error.as_deref(),
            Some("API エラー: x（書込み: 未実施）")
        );
    }

    #[test]
    fn attachment_delete_unknown_or_performed_shows_the_result_refreshes_and_closes_only_with_esc()
    {
        for write in [Write::Unknown, Write::Performed] {
            let mut state = with_attachments_tab();
            let generation = send_attachment_delete(&mut state);
            let effects = state.update(Msg::AttachmentDeleted {
                generation,
                result: Err(WriteFailure {
                    message: "通信エラー: x".to_string(),
                    write,
                }),
            });
            assert_refreshes_detail_and_comments(&effects);
            let done = Some(AttachmentDeleteStage::Done(format!(
                "通信エラー: x{}",
                write.sentence()
            )));
            // 再送しない。Esc で閉じるだけ。
            for c in ['y', 'n', 'x', 'd'] {
                assert_eq!(state.update(char_key(c)), Vec::new());
                assert_eq!(attachment_delete_stage(&state), done);
            }
            assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
            assert!(state.attachment_delete.is_none());
            assert!(state.links.is_some());
        }
    }

    #[test]
    fn following_an_issue_link_opens_it_after_the_detail_arrives_and_backspace_goes_back() {
        // コメントのフォーカスから、詳細の本文をスクロールした状態でたどる。
        let mut state = with_linked_issue("本文", "AAA-2 を参照");
        state.update(Msg::DetailScrollLimit { max: 10 });
        state.update(key(KeyCode::Down));
        assert_eq!(state.detail.scroll, 1);
        state.update(key(KeyCode::Tab));
        let target = follow_link(&mut state, 0);
        assert_eq!(target.key, "AAA-2");
        assert!(state.links.is_none());
        // 取得が成功するまでは、今の課題のまま。
        assert_eq!(state.opened.as_deref(), Some("AAA-1"));
        assert_eq!(shown_detail_key(&state), Some("AAA-1".to_string()));
        assert!(state.history.is_empty());

        let comments = followed(&mut state, target);
        assert_eq!(comments.key, "AAA-2");
        assert_eq!(state.opened.as_deref(), Some("AAA-2"));
        assert_eq!(state.history, ["AAA-1"]);
        // フォーカスは詳細、本文は先頭、コメントは取り直す（最新の 1 件）。
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(state.detail.scroll, 0);
        assert_eq!(shown_detail_key(&state), Some("AAA-2".to_string()));
        assert_eq!(shown_comments_key(&state), None);
        // 詳細の画面の操作はたどった課題を指す。
        assert_eq!(
            state.update(char_key('o')),
            vec![Effect::OpenInBrowser {
                key: "AAA-2".to_string()
            }]
        );

        // Backspace で 1 つ前へ。これも取得してから戻る。
        let effects = state.update(key(KeyCode::Backspace));
        let back = detail_target_of(&effects);
        assert_eq!(back.key, "AAA-1");
        assert_eq!(state.opened.as_deref(), Some("AAA-2"));
        followed(&mut state, back);
        assert_eq!(state.opened.as_deref(), Some("AAA-1"));
        assert!(state.history.is_empty());
        // 履歴が空なら何もしない。
        assert_eq!(state.update(key(KeyCode::Backspace)), Vec::new());
        assert_eq!(state.opened.as_deref(), Some("AAA-1"));
    }

    #[test]
    fn issue_that_cannot_be_fetched_keeps_the_current_issue_and_history() {
        let mut state = with_linked_issue("AAA-2 AAA-99999999", "");
        let target = follow_link(&mut state, 0);
        followed(&mut state, target);
        let shown_comments = state.comments.pending.clone();

        // AAA-2 の本文（`detail` の本文）にはリンクがないので、本文を差し替えて存在しない番号へ。
        state.detail.shown.as_mut().unwrap().description = "AAA-99999999".to_string();
        let target = follow_link(&mut state, 0);
        assert_eq!(target.key, "AAA-99999999");
        state.update(Msg::IssueDetailLoaded {
            target,
            result: Err("API エラー: 課題がありません（404）".to_string()),
        });
        assert!(state.error.as_deref().unwrap().contains("404"));
        assert_eq!(state.opened.as_deref(), Some("AAA-2"));
        assert_eq!(shown_detail_key(&state), Some("AAA-2".to_string()));
        assert_eq!(state.comments.pending, shown_comments);
        assert_eq!(state.history, ["AAA-1"]);
        assert_eq!(state.focus, Focus::Detail);
    }

    #[test]
    fn old_responses_do_not_replace_the_shown_issue_after_following() {
        // たどった直後に r を押すと、たどる応答は捨て、r の応答（今の課題）だけを出す。
        let mut state = with_linked_issue("AAA-2", "");
        let follow = follow_link(&mut state, 0);
        let refresh = detail_target_of(&state.update(char_key('r')));
        assert_eq!(refresh.key, "AAA-1");
        state.update(Msg::IssueDetailLoaded {
            target: follow,
            result: Ok(detail("AAA-2")),
        });
        assert_eq!(state.opened.as_deref(), Some("AAA-1"));
        assert!(state.history.is_empty());
        let mut refreshed = detail("AAA-1");
        refreshed.description = "AAA-2".to_string();
        state.update(Msg::IssueDetailLoaded {
            target: refresh,
            result: Ok(refreshed),
        });
        assert_eq!(shown_detail_key(&state), Some("AAA-1".to_string()));

        // r の直後にたどると、r の応答は捨てる。
        let refresh = detail_target_of(&state.update(char_key('r')));
        let follow = follow_link(&mut state, 0);
        state.update(Msg::IssueDetailLoaded {
            target: refresh,
            result: Ok(detail("AAA-1")),
        });
        let comments = followed(&mut state, follow);
        assert_eq!(state.opened.as_deref(), Some("AAA-2"));

        // 前の課題のコメントの応答が後から届いても、たどった課題の表示に入らない。
        state.update(Msg::CommentsLoaded {
            target: CommentsTarget {
                generation: 1,
                key: "AAA-1".to_string(),
            },
            result: Ok(CommentPage {
                comments: vec![comment(1)],
                total: Some(1),
            }),
        });
        assert_eq!(shown_comments_key(&state), None);
        state.update(Msg::CommentsLoaded {
            target: comments,
            result: Ok(CommentPage {
                comments: vec![comment(2)],
                total: Some(1),
            }),
        });
        assert_eq!(shown_comments_key(&state), Some("AAA-2".to_string()));

        // たどった直後に Esc で一覧へ戻れば、たどる応答は捨てる。
        state.detail.shown.as_mut().unwrap().description = "AAA-0".to_string();
        let follow = follow_link(&mut state, 0);
        state.update(key(KeyCode::Esc));
        state.update(Msg::IssueDetailLoaded {
            target: follow,
            result: Ok(detail("AAA-0")),
        });
        assert_eq!(state.focus, Focus::Issues);
        assert_eq!(state.opened.as_deref(), Some("AAA-2"));
        assert!(state.history.is_empty());
    }

    #[test]
    fn following_links_keeps_the_issue_list_and_esc_returns_to_the_row_it_was_opened_from() {
        let mut state = with_linked_issue("BBB-5", "");
        let list_before = |state: &State| {
            let list = state.issue_list.as_ref().unwrap();
            (
                list.project.clone(),
                list.conditions.clone(),
                list.page,
                selected(state),
            )
        };
        let before = list_before(&state);
        let target = follow_link(&mut state, 0);
        assert_eq!(target.key, "BBB-5");
        followed(&mut state, target);
        assert_eq!(list_before(&state), before);

        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Issues);
        assert!(state.history.is_empty());
        assert_eq!(state.selected_issue().unwrap().key, "AAA-1");
        // Backspace は一覧の画面では何もしない。
        assert_eq!(state.update(key(KeyCode::Backspace)), Vec::new());
    }

    #[test]
    fn following_closes_the_link_popup_opened_while_fetching() {
        let mut state = with_linked_issue("AAA-2", "");
        let target = follow_link(&mut state, 0);
        // 取得中は前の課題の本文でリンクの一覧が開く。
        state.update(char_key('l'));
        assert!(state.links.is_some());
        followed(&mut state, target);
        assert_eq!(state.opened.as_deref(), Some("AAA-2"));
        assert!(state.links.is_none());
    }

    #[test]
    fn failed_follow_keeps_the_pending_detail_of_the_opened_issue() {
        let mut state = with_three_issues();
        state.update(key(KeyCode::Down));
        let effects = state.update(key(KeyCode::Enter));
        let detail_target = detail_target_of(&effects);
        // 詳細の応答より先にコメントの応答だけが届く。
        state.update(Msg::CommentsLoaded {
            target: comments_request_of(&effects).0,
            result: Ok(CommentPage {
                comments: vec![Comment {
                    content: "AAA-2".to_string(),
                    ..comment(7)
                }],
                total: Some(1),
            }),
        });
        state.update(key(KeyCode::Tab));
        assert_eq!(state.focus, Focus::Comments);
        let follow = follow_link(&mut state, 0);
        assert_eq!(follow.key, "AAA-2");
        state.update(Msg::IssueDetailLoaded {
            target: follow,
            result: Err("失敗".to_string()),
        });
        state.update(Msg::IssueDetailLoaded {
            target: detail_target,
            result: Ok(detail("AAA-1")),
        });
        assert_eq!(shown_detail_key(&state), Some("AAA-1".to_string()));
        assert_eq!(state.opened.as_deref(), Some("AAA-1"));
        assert!(state.history.is_empty());
    }

    #[test]
    fn write_after_following_reselects_the_row_the_issue_list_opened() {
        let mut state = with_linked_issue("AAA-2", "");
        let target = follow_link(&mut state, 0);
        followed(&mut state, target);
        let (generation, key_sent) = send_summary_change(&mut state);
        assert_eq!(key_sent, "AAA-2");
        let effects = state.update(Msg::IssueUpdated {
            generation,
            result: Ok("AAA-2".to_string()),
        });
        // 一覧と、開いている課題の詳細とコメントを取り直す。
        let (target, _, _) = query_of(&effects);
        assert_eq!(detail_target_of(&effects).key, "AAA-2");
        assert_eq!(comments_request_of(&effects).0.key, "AAA-2");
        // 取り直した一覧の並びが変わっても、一覧から開いた AAA-1 の行を選ぶ。
        let mut issues = rows("AAA", 3);
        issues.reverse();
        state.update(Msg::IssuesLoaded {
            target,
            result: Ok(IssuePage {
                issues,
                total: Some(3),
            }),
        });
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Esc));
        assert_eq!(state.focus, Focus::Issues);
        assert_eq!(state.selected_issue().unwrap().key, "AAA-1");

        // r で一覧を取り直すときも同じ（課題一覧の画面の r は今のまま）。
        let mut state = with_linked_issue("AAA-2", "");
        let target = follow_link(&mut state, 0);
        followed(&mut state, target);
        state.update(key(KeyCode::Esc));
        let (target, _, _) = query_of(&state.update(char_key('r')));
        state.update(Msg::IssuesLoaded {
            target,
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        assert_eq!(state.selected_issue().unwrap().key, "AAA-0");
    }

    #[test]
    fn search_and_project_switch_discard_the_history() {
        let mut state = with_linked_issue("AAA-2", "");
        let target = follow_link(&mut state, 0);
        followed(&mut state, target);
        assert_eq!(state.history, ["AAA-1"]);
        open_search_with_candidates(&mut state);
        state.update(key(KeyCode::Enter));
        assert!(state.history.is_empty());
        assert!(state.opened.is_none());

        let mut state = with_linked_issue("AAA-2", "");
        let target = follow_link(&mut state, 0);
        followed(&mut state, target);
        state.open_project("BBB".to_string(), ProjectOrigin::Popup);
        assert!(state.history.is_empty());
        assert!(state.opened.is_none());
    }

    #[test]
    fn choosing_a_url_link_opens_it_in_the_browser() {
        let mut state = with_linked_issue(
            &format!("[資料](https://example.com/doc?a=1) {SPACE_URL}/view/AAA-2"),
            "",
        );
        state.update(char_key('l'));
        assert_eq!(
            state.update(key(KeyCode::Enter)),
            vec![Effect::OpenUrl {
                url: "https://example.com/doc?a=1".to_string()
            }]
        );
        assert!(state.links.is_none());
        assert_eq!(state.opened.as_deref(), Some("AAA-1"));
        // 失敗は下の行にエラー。
        state.update(Msg::BrowserOpened {
            result: Err("ブラウザで開けませんでした".to_string()),
        });
        assert_eq!(state.error.as_deref(), Some("ブラウザで開けませんでした"));
        // 同じスペースの課題の URL は bl の中で開く。
        assert_eq!(follow_link(&mut state, 1).key, "AAA-2");
    }

    #[test]
    fn choosing_an_image_link_opens_the_attachment_image_or_the_external_url() {
        let mut state = with_linked_issue(
            "![image][a.png] ![外](https://img.example/b.png) ![x][none.png]",
            "コメントの ![image][a.png] と ![y](c.png)",
        );
        let shown = state.detail.shown.as_mut().unwrap();
        shown.attachments = vec![
            Attachment {
                id: 21,
                name: "a.png".to_string(),
                size: 10,
                ..Attachment::default()
            },
            Attachment {
                id: 22,
                name: "c.png".to_string(),
                size: 20,
                ..Attachment::default()
            },
        ];
        state.update(char_key('l'));
        assert_eq!(
            popup_targets(&state),
            [
                LinkTarget::Attachment {
                    id: 21,
                    name: "a.png".to_string()
                },
                LinkTarget::Image("https://img.example/b.png".to_string()),
            ]
        );
        // 添付は Web の画面の画像の URL（API key を載せない）。
        assert_eq!(
            state.update(key(KeyCode::Enter)),
            vec![Effect::OpenUrl {
                url: format!("{SPACE_URL}/ViewAttachmentImage.action?attachmentId=21")
            }]
        );
        assert!(state.links.is_none());
        state.update(char_key('l'));
        state.update(char_key('j'));
        assert_eq!(
            state.update(key(KeyCode::Enter)),
            vec![Effect::OpenUrl {
                url: "https://img.example/b.png".to_string()
            }]
        );

        // コメントの画像も、開いている課題の添付から引く。
        state.update(key(KeyCode::Tab));
        state.update(char_key('l'));
        assert_eq!(
            popup_targets(&state),
            [
                LinkTarget::Attachment {
                    id: 21,
                    name: "a.png".to_string()
                },
                LinkTarget::Attachment {
                    id: 22,
                    name: "c.png".to_string()
                },
            ]
        );
    }

    #[test]
    fn d_on_an_attachment_image_downloads_it_and_keeps_the_popup_open() {
        let mut state = with_linked_issue(
            "![image][a.png] ![外](https://img.example/b.png) https://example.com/c AAA-2",
            "",
        );
        state.detail.shown.as_mut().unwrap().attachments = vec![Attachment {
            id: 21,
            name: "a.png".to_string(),
            size: 10,
            ..Attachment::default()
        }];
        state.update(char_key('l'));
        assert_eq!(
            state.update(char_key('d')),
            vec![Effect::DownloadAttachment {
                key: "AAA-1".to_string(),
                id: 21,
                name: "a.png".to_string(),
            }]
        );
        assert!(state.links.is_some());
        state.update(Msg::AttachmentDownloaded {
            result: Ok("/home/u/Downloads/a (1).png".into()),
        });
        assert_eq!(
            state.notice.as_deref(),
            Some("保存しました: /home/u/Downloads/a (1).png")
        );
        assert!(state.links.is_some());
        // 次のキーで消える。
        state.update(char_key('j'));
        assert!(state.notice.is_none());

        // 外部の画像、URL、課題の行の d は何もしない。
        for _ in 0..3 {
            let before = state.links.clone();
            assert!(state.update(char_key('d')).is_empty());
            assert_eq!(state.links, before);
            assert!(state.notice.is_none() && state.error.is_none());
            state.update(char_key('j'));
        }

        // 失敗は下の行にエラー。
        state.update(Msg::AttachmentDownloaded {
            result: Err("保存できませんでした: 保存先がありません".to_string()),
        });
        assert_eq!(
            state.error.as_deref(),
            Some("保存できませんでした: 保存先がありません")
        );
        assert!(state.links.is_some());
    }

    #[test]
    fn y_on_an_attachment_image_copies_its_reference_and_keeps_the_popup_open() {
        let copy = |text: &str| {
            vec![Effect::CopyText {
                text: text.to_string(),
            }]
        };
        // 添付のタブ。拡張子が大文字の画像もコピーできる。
        let mut state = with_attachments_tab();
        state.detail.shown.as_mut().unwrap().attachments = attachments_of(&["a.png", "図 (1).PNG"]);
        state.error = Some("前の失敗".to_string());
        assert_eq!(state.update(char_key('y')), copy("![image][a.png]"));
        assert_eq!(state.error, None);
        state.update(char_key('j'));
        assert_eq!(state.update(char_key('y')), copy("![image][図 (1).PNG]"));
        assert!(state.links.is_some());

        // リンクのタブ。課題、URL、外部の画像の行では何もしない。
        let mut state = with_linked_issue(
            "![図][a.png] ![外](https://img.example/b.png) https://example.com/c AAA-2",
            "",
        );
        state.detail.shown.as_mut().unwrap().attachments = attachments_of(&["a.png"]);
        state.update(char_key('l'));
        assert_eq!(popup_targets(&state).len(), 4);
        assert_eq!(state.update(char_key('y')), copy("![image][a.png]"));
        for _ in 0..3 {
            state.update(char_key('j'));
            assert_y_does_nothing(&mut state);
        }
    }

    fn assert_y_does_nothing(state: &mut State) {
        let before = state.links.clone();
        assert!(before.is_some());
        assert_eq!(state.update(char_key('y')), Vec::new());
        assert_eq!(state.links, before);
        assert!(state.notice.is_none() && state.error.is_none());
    }

    #[test]
    fn y_does_nothing_on_the_family_and_related_tabs_or_without_rows() {
        let mut state = with_related_tab();
        assert!(state.link_popup_rows(state.links.as_ref().unwrap()) > 0);
        assert_y_does_nothing(&mut state);
        state.update(char_key('['));
        assert_eq!(state.links.as_ref().unwrap().tab, LinkTab::Family);
        assert_y_does_nothing(&mut state);

        // 添付のタブの、ありません、取得中、取得できませんでした。
        let mut state = with_attachments_tab();
        state.detail.shown.as_mut().unwrap().attachments.clear();
        assert_y_does_nothing(&mut state);
        state.detail.shown = None;
        state.refresh_detail();
        assert_eq!(state.attachment_rows(), Fetched::Loading);
        assert_y_does_nothing(&mut state);
        state.detail.pending = None;
        assert_eq!(state.attachment_rows(), Fetched::Failed);
        assert_y_does_nothing(&mut state);

        // リンクのないリンクのタブ。
        let mut state = with_linked_issue("本文", "");
        state.update(char_key('l'));
        assert_y_does_nothing(&mut state);
    }

    #[test]
    fn y_refuses_references_that_would_not_become_images_with_the_reason() {
        let not_markdown = "画像の記述は、本文が Markdown のプロジェクトでだけコピーできます";
        let not_image = "画像（png・jpg・jpeg・gif）ではないので、画像の記述をコピーできません";
        let brackets = "名前に [ ] を含む画像は本文に表示できないので、コピーしません";
        for (markdown, name, reason) in [
            (false, "a[1].txt", not_markdown),
            (true, "a[1].txt", not_image),
            (true, "a[1.png", brackets),
            (true, "a]1.png", brackets),
        ] {
            let mut state = with_attachments_tab();
            state.detail.shown.as_mut().unwrap().attachments = attachments_of(&[name]);
            state
                .projects
                .iter_mut()
                .for_each(|p| p.markdown = markdown);
            let list = state.issue_list.as_mut().unwrap();
            list.resolved.as_mut().unwrap().project.markdown = markdown;
            assert_eq!(state.update(char_key('y')), Vec::new(), "{name}");
            assert_eq!(state.error.as_deref(), Some(reason), "{name}");
            assert!(state.notice.is_none() && state.links.is_some());
        }
        // プロジェクトの情報がまだない課題。
        let mut state = with_attachments_tab();
        state.projects.clear();
        state.issue_list = None;
        assert_eq!(state.update(char_key('y')), Vec::new());
        assert_eq!(state.error.as_deref(), Some(not_markdown));

        // リンクのタブでも同じ。
        let mut state = with_linked_issue("![](<a[1].png>)", "");
        state.detail.shown.as_mut().unwrap().attachments = attachments_of(&["a[1].png"]);
        state.update(char_key('l'));
        assert_eq!(state.update(char_key('y')), Vec::new());
        assert_eq!(state.error.as_deref(), Some(brackets));
    }

    fn candidate(id: u64, name: &str) -> Candidate {
        Candidate {
            id,
            name: name.to_string(),
        }
    }

    /// `/` で検索のダイアログを開き、候補（状態 11, 12, 13、ユーザー 21, 22、マイルストーン 31, 32、自分 21）を届ける。
    fn open_search_with_candidates(state: &mut State) {
        let effects = state.update(char_key('/'));
        let [
            Effect::FetchSearchCandidates {
                generation,
                project_id: 1,
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        state.update(Msg::SearchCandidatesLoaded {
            generation: *generation,
            result: Ok(Candidates {
                statuses: vec![
                    candidate(11, "未対応"),
                    candidate(12, "処理中"),
                    candidate(13, "完了"),
                ],
                users: vec![candidate(21, "自分の名前"), candidate(22, "他の人")],
                milestones: vec![candidate(31, "v1"), candidate(32, "v2")],
                myself_id: 21,
            }),
        });
    }

    fn query_of(effects: &[Effect]) -> (IssueTarget, IssueQuery, bool) {
        let mut found = effects.iter().filter_map(|e| match e {
            Effect::FetchIssues {
                target,
                query,
                with_count,
            } => Some((*target, query.clone(), *with_count)),
            _ => None,
        });
        let (Some(request), None) = (found.next(), found.next()) else {
            panic!("{effects:?}");
        };
        request
    }

    fn type_text(state: &mut State, text: &str) {
        for c in text.chars() {
            state.update(char_key(c));
        }
    }

    fn keyword_value(state: &State) -> String {
        state.search.as_ref().unwrap().keyword.value().to_string()
    }

    #[test]
    fn search_with_multiple_candidates_sends_or_within_and_across_fields() {
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        type_text(&mut state, "検索");
        // 状態: 1番目と3番目（OR）。全プロジェクトの次。最後は「完了以外」で、個々の状態を選ぶと外れる。
        state.update(key(KeyCode::Tab));
        state.update(key(KeyCode::Tab));
        assert!(state.search.as_ref().unwrap().draft.not_closed);
        state.update(char_key(' '));
        assert!(!state.search.as_ref().unwrap().draft.not_closed);
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Down));
        state.update(char_key(' '));
        // 担当者: 自分と、他の人（OR）。
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(char_key('j'));
        state.update(char_key('j'));
        state.update(char_key(' '));
        // マイルストーン: 2つ選んで、1つ目を外す。
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(char_key('j'));
        state.update(char_key(' '));
        state.update(char_key('k'));
        state.update(char_key(' '));

        // Enter 1回で、要求は1回。
        let effects = state.update(key(KeyCode::Enter));
        let (target, query, with_count) = query_of(&effects);
        assert!(state.search.is_none());
        assert_eq!(
            query,
            IssueQuery {
                project_id: Some(1),
                keyword: Some("検索".to_string()),
                status_ids: vec![11, 13],
                assignee_ids: vec![21, 22],
                milestone_ids: vec![32],
            }
        );
        assert!(with_count);
        assert_eq!(target.page, 0);
        // 同じ query 文字列で、項目内は同じキーの反復（OR）、項目間は別のキー（AND）。
        assert_eq!(
            query.count_query(),
            "projectId%5B%5D=1&statusId%5B%5D=11&statusId%5B%5D=13&assigneeId%5B%5D=21&assigneeId%5B%5D=22&milestoneId%5B%5D=32&keyword=%E6%A4%9C%E7%B4%A2"
        );

        // 再取得とダイアログの初期値は、現在の条件。
        state.update(Msg::IssuesLoaded {
            target,
            result: Ok(IssuePage {
                issues: rows("S", 2),
                total: Some(2),
            }),
        });
        let (_, refreshed, _) = query_of(&state.update(char_key('r')));
        assert_eq!(refreshed, query);
        state.update(char_key('/'));
        let dialog = state.search.as_ref().unwrap();
        assert_eq!(dialog.keyword.value(), "検索");
        assert_eq!(dialog.draft.status_ids, vec![11, 13]);
        assert_eq!(dialog.draft.myself, Some(21));
    }

    #[test]
    fn search_from_detail_screen_returns_to_issue_list_and_clears_opened_issue() {
        let mut state = with_issue_list();
        let effects = state.update(key(KeyCode::Enter));
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(detail("P0-0")),
        });
        state.update(Msg::CommentsLoaded {
            target: comments_request_of(&effects).0,
            result: Ok(CommentPage {
                comments: vec![comment(1)],
                total: Some(1),
            }),
        });
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(shown_detail_key(&state), Some("P0-0".to_string()));
        assert_eq!(shown_comments_key(&state), Some("P0-0".to_string()));

        open_search_with_candidates(&mut state);
        let effects = state.update(key(KeyCode::Enter));
        // 一覧だけを取り直し、詳細とコメントは取得しない。
        let [Effect::FetchIssues { .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(state.focus, Focus::Issues);
        assert!(state.opened.is_none());
        assert_eq!(shown_detail_key(&state), None);
        assert_eq!(shown_comments_key(&state), None);
    }

    #[test]
    fn all_projects_search_uses_only_keyword_and_myself() {
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        type_text(&mut state, "word");
        // 状態、担当者（自分と他の人）、マイルストーンを選んでから全プロジェクトにする。
        state.update(key(KeyCode::Tab));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Down));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        // 全プロジェクト（Shift+Tab でマイルストーンから戻る）。
        state.update(key(KeyCode::BackTab));
        state.update(key(KeyCode::BackTab));
        state.update(key(KeyCode::BackTab));
        assert_eq!(
            state.search.as_ref().unwrap().field,
            SearchField::AllProjects
        );
        state.update(char_key(' '));

        let (_, query, _) = query_of(&state.update(key(KeyCode::Enter)));
        assert_eq!(
            query,
            IssueQuery {
                project_id: None,
                keyword: Some("word".to_string()),
                assignee_ids: vec![21],
                ..IssueQuery::default()
            }
        );
    }

    #[test]
    fn all_projects_search_without_keyword_or_myself_is_not_sent() {
        // 作業ディレクトリの状態があっても、横断では使わない。
        let (mut state, _) = State::new(
            Startup::Popup { notice: None },
            vec!["未対応".to_string()],
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        state.update(Msg::ProjectsLoaded {
            generation: 1,
            result: Ok(("スペース".to_string(), vec![project(1, "AAA")])),
        });
        let effects = state.update(key(KeyCode::Enter));
        let [Effect::ResolveProject { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let effects = state.update(Msg::ProjectResolved {
            generation: *generation,
            result: Ok(Resolved {
                project: project(1, "AAA"),
                status_ids: vec![11],
                open_status_ids: vec![11, 12],
            }),
        });
        let (target, query, _) = query_of(&effects);
        assert_eq!(query.status_ids, vec![11]);
        state.update(Msg::IssuesLoaded {
            target,
            result: Ok(IssuePage {
                issues: rows("P0", 1),
                total: Some(1),
            }),
        });
        open_search_with_candidates(&mut state);
        // 空白だけのキーワードは、キーワードなしと同じ。
        type_text(&mut state, "  ");
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));

        assert_eq!(state.update(key(KeyCode::Enter)), Vec::new());
        let dialog = state.search.as_ref().unwrap();
        assert!(
            dialog
                .error
                .as_deref()
                .unwrap()
                .contains("キーワードか担当者「自分」")
        );

        // 「自分」を選べば送る。状態の条件は付けない。
        state.update(key(KeyCode::Tab));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        let (_, query, _) = query_of(&state.update(key(KeyCode::Enter)));
        assert_eq!(
            query,
            IssueQuery {
                assignee_ids: vec![21],
                ..IssueQuery::default()
            }
        );
    }

    #[test]
    fn new_search_discards_kept_pages_and_previous_responses() {
        let mut state = with_issue_list();
        // 2ページ目を訪問しておく。
        let effects = state.update(char_key('n'));
        let (old_next, _, _) = query_of(&effects);
        state.update(Msg::IssuesLoaded {
            target: old_next,
            result: Ok(IssuePage {
                issues: rows("P1", 5),
                total: None,
            }),
        });
        // 1ページ目へ戻る（訪問済み）。ここで再取得を出しておき、その応答が遅れて届くようにする。
        assert!(!fetches_issues(&state.update(char_key('p'))));
        let (old_refresh, _, _) = query_of(&state.update(char_key('r')));

        open_search_with_candidates(&mut state);
        type_text(&mut state, "x");
        let (new_first, _, with_count) = query_of(&state.update(key(KeyCode::Enter)));
        assert!(with_count);
        let list = state.issue_list.as_ref().unwrap();
        assert!(list.pages.is_empty());
        assert_eq!(list.total, None);

        // 前の検索の応答は捨てる。
        state.update(Msg::IssuesLoaded {
            target: old_refresh,
            result: Ok(IssuePage {
                issues: rows("OLD", 100),
                total: Some(125),
            }),
        });
        assert_eq!(shown_keys(&state), Vec::<String>::new());

        state.update(Msg::IssuesLoaded {
            target: new_first,
            result: Ok(IssuePage {
                issues: rows("N0", 100),
                total: Some(130),
            }),
        });
        assert_eq!(shown_keys(&state)[0], "N0-0");
        // 前の検索で訪問した2ページ目は、取得し直す。
        let (next, query, with_count) = query_of(&state.update(char_key('n')));
        assert_eq!(next.page, 1);
        assert_eq!(query.keyword.as_deref(), Some("x"));
        assert!(!with_count);
    }

    #[test]
    fn keyword_input_deletes_one_grapheme_at_a_time_and_keeps_command_keys_as_text() {
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        // 結合文字（か + 濁点）と ZWJ の絵文字を、1文字として消す。
        type_text(&mut state, "日本か\u{3099}👨\u{200d}👩\u{200d}👧");
        assert_eq!(
            keyword_value(&state),
            "日本か\u{3099}👨\u{200d}👩\u{200d}👧"
        );
        state.update(key(KeyCode::Backspace));
        assert_eq!(keyword_value(&state), "日本か\u{3099}");
        state.update(key(KeyCode::Backspace));
        assert_eq!(keyword_value(&state), "日本");
        state.update(key(KeyCode::Backspace));
        assert_eq!(keyword_value(&state), "日");

        // 一覧の操作のキーも入力になり、終了や移動をしない。
        type_text(&mut state, "qjk/rnpo");
        assert!(!state.quit);
        assert_eq!(keyword_value(&state), "日qjk/rnpo");
        // 候補の項目でも q で終了しない。
        state.update(key(KeyCode::Tab));
        state.update(key(KeyCode::Tab));
        state.update(char_key('q'));
        assert!(!state.quit);

        // Esc で取り消し、条件は変えない。
        assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
        assert!(state.search.is_none());
        let list = state.issue_list.as_ref().unwrap();
        assert_eq!(
            list.conditions,
            SearchConditions {
                not_closed: true,
                ..SearchConditions::default()
            }
        );
        assert_eq!(shown_keys(&state)[0], "P0-0");

        // Ctrl+C はダイアログの中でも終了する。
        state.update(char_key('/'));
        state.update(Msg::Key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
        )));
        assert!(state.quit);
    }

    #[test]
    fn candidates_for_closed_dialog_are_discarded() {
        let mut state = with_issue_list();
        let effects = state.update(char_key('/'));
        let [Effect::FetchSearchCandidates { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let old = *generation;
        state.update(key(KeyCode::Esc));
        state.update(char_key('/'));
        state.update(Msg::SearchCandidatesLoaded {
            generation: old,
            result: Ok(Candidates {
                statuses: vec![candidate(11, "未対応")],
                users: Vec::new(),
                milestones: Vec::new(),
                myself_id: 21,
            }),
        });
        let dialog = state.search.as_ref().unwrap();
        assert_eq!(dialog.candidates, None);
        assert!(dialog.pending.is_some());
    }

    #[test]
    fn switching_project_resets_search_conditions() {
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        type_text(&mut state, "x");
        state.update(key(KeyCode::Enter));
        state.update(ctrl_key('p'));
        state.update(key(KeyCode::Down));
        // 初期値は「完了以外」（完了を除く状態の ID）。
        let (_, query, _) = query_of(&[open_selected(&mut state)]);
        assert_eq!(
            query,
            IssueQuery {
                project_id: Some(2),
                status_ids: vec![11, 12],
                ..IssueQuery::default()
            }
        );
        assert_eq!(
            state.issue_list.as_ref().unwrap().conditions,
            SearchConditions {
                not_closed: true,
                ..SearchConditions::default()
            }
        );
    }

    /// `c` で作成のフォームを開き、候補（種別 41, 42、優先度 51, 52、ユーザー 21, 22、マイルストーン 31, 32、自分 21）と
    /// `options` の初期値を届ける。
    fn open_create_with(state: &mut State, defaults: [Option<u64>; 3]) {
        let effects = state.update(char_key('c'));
        let [
            Effect::FetchCreateOptions {
                generation,
                project_id: 1,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        state.update(Msg::CreateOptionsLoaded {
            generation: *generation,
            result: Ok(CreateOptions {
                candidates: CreateCandidates {
                    issue_types: vec![candidate(41, "タスク"), candidate(42, "バグ")],
                    priorities: vec![candidate(51, "高"), candidate(52, "中")],
                    users: vec![candidate(21, "自分の名前"), candidate(22, "他の人")],
                    milestones: vec![candidate(31, "v1"), candidate(32, "v2")],
                    myself_id: 21,
                    statuses: Vec::new(),
                    resolutions: Vec::new(),
                },
                issue_type_id: defaults[0],
                priority_id: defaults[1],
                assignee_id: defaults[2],
                defaults_error: None,
            }),
        });
    }

    /// 件名を入れ、種別と優先度を先頭の候補から選んだフォーム。
    fn filled_create_form() -> State {
        let mut state = with_issue_list();
        open_create_with(&mut state, [None, None, None]);
        type_text(&mut state, "件名");
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state
    }

    fn creates(effects: &[Effect]) -> usize {
        effects
            .iter()
            .filter(|e| matches!(e, Effect::CreateIssue { .. }))
            .count()
    }

    #[test]
    fn create_is_not_sent_without_the_confirm_screen() {
        let mut state = filled_create_form();
        // フォームの Enter は確認画面を出すだけで、送らない。
        assert_eq!(creates(&state.update(key(KeyCode::Enter))), 0);
        assert_eq!(
            state.create.as_ref().unwrap().stage,
            CreateStage::Confirming
        );
        // 確認画面から戻ったフォームで、送信の操作をしても送らない。
        state.update(key(KeyCode::Esc));
        assert_eq!(state.create.as_ref().unwrap().stage, CreateStage::Editing);
        for k in [char_key('y'), key(KeyCode::Enter)] {
            let effects = state.update(k);
            assert_eq!(creates(&effects), 0, "{effects:?}");
        }
        // 確認画面の独立した操作（y）で、1回だけ送る。
        let effects = state.update(char_key('y'));
        let [Effect::CreateIssue { issue, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(
            *issue,
            NewIssue {
                project_id: 1,
                summary: "件名".to_string(),
                issue_type_id: Some(41),
                priority_id: Some(51),
                ..NewIssue::default()
            }
        );
    }

    /// 確認画面から送り、送信の要求の世代を返す。
    fn send_create(state: &mut State) -> u64 {
        state.update(key(KeyCode::Enter));
        let effects = state.update(char_key('y'));
        let [Effect::CreateIssue { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        *generation
    }

    #[test]
    fn create_is_not_sent_again_while_sending() {
        let mut state = filled_create_form();
        let generation = send_create(&mut state);
        // 送信中の再操作（確認、送信、取消、フォームの操作）では送らない。
        for k in [
            char_key('y'),
            key(KeyCode::Enter),
            char_key('y'),
            key(KeyCode::Esc),
            char_key('y'),
            char_key('n'),
            key(KeyCode::Enter),
            char_key('y'),
        ] {
            let effects = state.update(k);
            assert_eq!(creates(&effects), 0, "{effects:?}");
        }
        assert_eq!(
            state.create.as_ref().unwrap().stage,
            CreateStage::Sending(generation)
        );

        // 成功の結果で送信中が解け、作成した課題キーを出し、課題一覧を取り直す。
        let effects = state.update(Msg::IssueCreated {
            generation,
            result: Ok("AAA-100".to_string()),
        });
        assert!(fetches_issues(&effects), "{effects:?}");
        assert_eq!(
            state.create.as_ref().unwrap().stage,
            CreateStage::Done(CreateResult::Created("AAA-100".to_string()))
        );
        // 結果の画面でも送らない。送信直後の Enter では閉じず、Esc でだけ閉じる。
        assert_eq!(creates(&state.update(char_key('y'))), 0);
        state.update(key(KeyCode::Enter));
        assert!(state.create.is_some());
        state.update(key(KeyCode::Esc));
        assert!(state.create.is_none());
    }

    #[test]
    fn create_result_unknown_or_performed_does_not_offer_resend_and_refreshes_list() {
        for write in [Write::Unknown, Write::Performed] {
            let mut state = filled_create_form();
            let generation = send_create(&mut state);
            let effects = state.update(Msg::IssueCreated {
                generation,
                result: Err(WriteFailure {
                    message: "通信エラー: 切断".to_string(),
                    write,
                }),
            });
            assert!(fetches_issues(&effects), "{effects:?}");
            let form = state.create.as_ref().unwrap();
            let CreateStage::Done(CreateResult::Uncertain(text)) = &form.stage else {
                panic!("{:?}", form.stage);
            };
            assert!(
                text.contains("Backlog で課題の状態を確認してください"),
                "{text}"
            );
            // 結果の画面から送り直す操作はない。
            for k in [char_key('y'), key(KeyCode::Enter)] {
                assert_eq!(creates(&state.update(k)), 0);
            }
            assert!(state.create.is_some());
            state.update(key(KeyCode::Esc));
            assert!(state.create.is_none());
        }
    }

    #[test]
    fn create_not_performed_returns_to_form_with_input_kept() {
        let mut state = filled_create_form();
        let generation = send_create(&mut state);
        let effects = state.update(Msg::IssueCreated {
            generation,
            result: Err(WriteFailure {
                message: "API エラー: Backlog がエラーを返しました（HTTP 400）".to_string(),
                write: Write::NotPerformed,
            }),
        });
        assert!(!fetches_issues(&effects), "{effects:?}");
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert!(form.error.as_deref().unwrap().contains("書込み: 未実施"));
        assert_eq!(form.summary.value(), "件名");
        // 直して確認画面からもう一度送れる（新しい世代）。
        let again = send_create(&mut state);
        assert_ne!(again, generation);
        // 前の送信の結果が遅れて届いても使わない。
        state.update(Msg::IssueCreated {
            generation,
            result: Ok("AAA-1".to_string()),
        });
        assert_eq!(
            state.create.as_ref().unwrap().stage,
            CreateStage::Sending(again)
        );
    }

    #[test]
    fn cancel_asks_to_discard_only_when_input_changed() {
        // 変更なし（設定の初期値だけ）ならすぐ閉じる。
        let mut state = with_issue_list();
        open_create_with(&mut state, [Some(41), Some(52), Some(21)]);
        state.update(key(KeyCode::Esc));
        assert!(state.create.is_none());

        // 変更ありなら破棄を確認する。n で入力へ戻り、入力は残る。
        let mut state = filled_create_form();
        state.update(key(KeyCode::Esc));
        assert_eq!(
            state.create.as_ref().unwrap().stage,
            CreateStage::Discarding
        );
        state.update(char_key('n'));
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert_eq!(form.summary.value(), "件名");
        // y で破棄して閉じる。送らない。
        state.update(key(KeyCode::Esc));
        assert_eq!(creates(&state.update(char_key('y'))), 0);
        assert!(state.create.is_none());

        // 入れて消した（初期値に戻った）なら、変更なし。
        let mut state = with_issue_list();
        open_create_with(&mut state, [None, None, None]);
        type_text(&mut state, "x");
        state.update(key(KeyCode::Backspace));
        state.update(key(KeyCode::Esc));
        assert!(state.create.is_none());
    }

    #[test]
    fn editor_failure_keeps_body_and_other_input() {
        let mut state = filled_create_form();
        // 本文の項目まで Tab で進み、e で editor を開く（現在の本文を渡す）。
        while state.create.as_ref().unwrap().field != CreateField::Description {
            state.update(key(KeyCode::Tab));
        }
        let effects = state.update(char_key('e'));
        assert_eq!(
            effects,
            vec![Effect::OpenEditor {
                text: String::new()
            }]
        );
        state.update(Msg::EditorClosed {
            result: Ok("一行目\n日本語\n".to_string()),
        });
        let before = state.create.as_ref().unwrap().draft();
        assert_eq!(before.description, "一行目\n日本語\n");

        let effects = state.update(char_key('e'));
        assert_eq!(
            effects,
            vec![Effect::OpenEditor {
                text: "一行目\n日本語\n".to_string()
            }]
        );
        state.update(Msg::EditorClosed {
            result: Err("editor（nvim）が失敗しました（exit status: 1）".to_string()),
        });
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.draft(), before);
        assert!(form.error.as_deref().unwrap().contains("nvim"));

        // 開き直して成功すると、失敗のエラーは消える。
        state.update(char_key('e'));
        state.update(Msg::EditorClosed {
            result: Ok("書き直した本文\n".to_string()),
        });
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.description, "書き直した本文\n");
        assert_eq!(form.error, None);
    }

    #[test]
    fn options_error_arriving_while_the_editor_is_open_is_kept_with_the_new_body() {
        let mut state = with_issue_list();
        let effects = state.update(char_key('c'));
        let [Effect::FetchCreateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(alt_e());
        state.update(Msg::CreateOptionsLoaded {
            generation: *generation,
            result: Err("候補を取得できません".to_string()),
        });
        state.update(Msg::EditorClosed {
            result: Ok("本文\n".to_string()),
        });
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.error.as_deref(), Some("候補を取得できません"));
        assert_eq!(form.description, "本文\n");
    }

    #[test]
    fn paste_with_newlines_goes_into_summary_as_one_line_and_is_not_sent() {
        let mut state = with_issue_list();
        open_create_with(&mut state, [Some(41), Some(51), None]);
        let effects = state.update(Msg::Paste("件名\ny\r\nz\rw\n".to_string()));
        assert!(effects.is_empty(), "{effects:?}");
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.summary.value(), "件名 y z w ");
        assert_eq!(form.stage, CreateStage::Editing);

        // 確認画面での貼付けは無視する（送らない、段階も変えない）。
        state.update(key(KeyCode::Enter));
        let effects = state.update(Msg::Paste("y\n".to_string()));
        assert_eq!(creates(&effects), 0);
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Confirming);
        assert_eq!(form.summary.value(), "件名 y z w ");

        // 候補の項目では無視する。
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Tab));
        state.update(Msg::Paste("x".to_string()));
        assert_eq!(
            state.create.as_ref().unwrap().draft().summary,
            "件名 y z w "
        );
    }

    #[test]
    fn paste_goes_into_search_keyword() {
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        let effects = state.update(Msg::Paste("改行\nあり".to_string()));
        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(keyword_value(&state), "改行 あり");
        assert!(state.search.is_some());
    }

    #[test]
    fn paste_is_ignored_outside_text_fields() {
        let mut state = with_issue_list();
        let effects = state.update(Msg::Paste("q\n".to_string()));
        assert!(effects.is_empty(), "{effects:?}");
        assert!(!state.quit);
    }

    #[test]
    fn create_form_text_fields_take_every_character_key() {
        let mut state = with_issue_list();
        open_create_with(&mut state, [None, None, None]);
        type_text(&mut state, "qcjk/e y日本か\u{3099}");
        state.update(key(KeyCode::Backspace));
        assert!(!state.quit);
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.summary.value(), "qcjk/e y日本");
        assert_eq!(form.stage, CreateStage::Editing);
    }

    #[test]
    fn create_form_requires_summary_type_and_priority_and_sends_chosen_values() {
        let mut state = with_issue_list();
        open_create_with(&mut state, [None, None, None]);
        state.update(key(KeyCode::Enter));
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert!(form.error.as_deref().unwrap().contains("件名"));

        type_text(&mut state, "件名");
        // 種別: 2番目。優先度: 2番目。担当者: 他の人。マイルストーン: 2つ。日付。
        state.update(key(KeyCode::Tab));
        state.update(char_key('j'));
        state.update(char_key(' '));
        state.update(key(KeyCode::Enter));
        assert!(
            state
                .create
                .as_ref()
                .unwrap()
                .error
                .as_deref()
                .unwrap()
                .contains("優先度")
        );
        state.update(key(KeyCode::Tab));
        state.update(key(KeyCode::Down));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(char_key('j'));
        state.update(char_key('j'));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(char_key('j'));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        type_text(&mut state, "2026-12-10");
        state.update(key(KeyCode::Tab));
        type_text(&mut state, "2026-12-20");
        state.update(key(KeyCode::Enter));
        let effects = state.update(char_key('y'));
        let [Effect::CreateIssue { issue, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(
            *issue,
            NewIssue {
                project_id: 1,
                summary: "件名".to_string(),
                description: String::new(),
                issue_type_id: Some(42),
                priority_id: Some(52),
                assignee_id: Some(22),
                start_date: "2026-12-10".to_string(),
                due_date: "2026-12-20".to_string(),
                milestone_ids: vec![31, 32],
                ..NewIssue::default()
            }
        );
    }

    #[test]
    fn create_options_resolve_workdir_defaults_by_exact_name() {
        let types = serde_json::json!([{"id": 41, "name": "タスク"}, {"id": 42, "name": "バグ"}]);
        let priorities = serde_json::json!([{"id": 51, "name": "高"}, {"id": 52, "name": "中"}]);
        let users =
            serde_json::json!([{"id": 21, "name": "自分の名前"}, {"id": 22, "name": "他の人"}]);
        let versions = serde_json::json!([{"id": 31, "name": "v1"}]);
        let settings = |t: &str, p: &str, a: &str| IssueCreateSettings {
            issue_type: Some(t.to_string()),
            priority: Some(p.to_string()),
            assignee: Some(a.to_string()),
        };
        let options = create_options(
            &settings("バグ", "中", "self"),
            &types,
            &priorities,
            &users,
            &versions,
            21,
        )
        .unwrap();
        assert_eq!(
            (
                options.issue_type_id,
                options.priority_id,
                options.assignee_id
            ),
            (Some(42), Some(52), Some(21))
        );
        let options = create_options(
            &settings("タスク", "高", "他の人"),
            &types,
            &priorities,
            &users,
            &versions,
            21,
        )
        .unwrap();
        assert_eq!(options.assignee_id, Some(22));
        // 設定がない項目だけを、種別は候補の先頭、優先度は ID 3 で補う。担当者は空。候補に該当がなければ空。
        let standard = serde_json::json!([{"id": 2, "name": "高"}, {"id": 3, "name": "中"}]);
        let empty = serde_json::json!([]);
        let only = |issue_type: Option<&str>, priority: Option<&str>| IssueCreateSettings {
            issue_type: issue_type.map(str::to_string),
            priority: priority.map(str::to_string),
            assignee: None,
        };
        for (s, types, priorities, ids) in [
            (only(None, None), &types, &standard, (Some(41), Some(3))),
            (
                only(Some("バグ"), None),
                &types,
                &standard,
                (Some(42), Some(3)),
            ),
            (
                only(None, Some("高")),
                &types,
                &standard,
                (Some(41), Some(2)),
            ),
            (only(None, None), &empty, &standard, (None, Some(3))),
            (only(None, None), &types, &priorities, (Some(41), None)),
        ] {
            let options = create_options(&s, types, priorities, &users, &versions, 21).unwrap();
            assert_eq!((options.issue_type_id, options.priority_id), ids);
            assert_eq!(options.assignee_id, None);
            assert_eq!(options.defaults_error, None);
        }
        // 完全一致しない名前は、設定のキーを示すエラーにして、その項目だけ空にする（自動の値で埋めない）。候補は使える。
        for (s, source, ids) in [
            (
                settings("タス", "高", "self"),
                "issue.create.issueType",
                (None, Some(2), Some(21)),
            ),
            (
                settings("タスク", "低", "self"),
                "issue.create.priority",
                (Some(41), None, Some(21)),
            ),
            (
                settings("タスク", "高", "Self"),
                "issue.create.assignee",
                (Some(41), Some(2), None),
            ),
        ] {
            let options = create_options(&s, &types, &standard, &users, &versions, 21).unwrap();
            let error = options.defaults_error.unwrap();
            assert!(error.contains(source), "{error}");
            assert_eq!(
                (
                    options.issue_type_id,
                    options.priority_id,
                    options.assignee_id
                ),
                ids
            );
            assert_eq!(options.candidates.issue_types.len(), 2);
        }
    }

    #[test]
    fn create_form_opens_only_for_the_resolved_project_and_drops_old_options() {
        // プロジェクトを開く前は開かない。
        let mut state = started();
        assert_eq!(state.update(char_key('c')), Vec::new());
        assert!(state.create.is_none());

        let mut state = with_issue_list();
        let effects = state.update(char_key('c'));
        let [Effect::FetchCreateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let old = *generation;
        state.update(key(KeyCode::Esc));
        state.update(char_key('c'));
        state.update(Msg::CreateOptionsLoaded {
            generation: old,
            result: Err("古い".to_string()),
        });
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.error, None);
        assert!(form.pending.is_some());
    }

    /// 課題一覧の先頭（P0-0）で `u` を押し、更新のフォームに現在の値と候補を届ける。マイルストーンは逆順で届ける。
    fn open_update_form() -> State {
        let mut state = with_issue_list();
        let effects = state.update(char_key('u'));
        let [Effect::FetchUpdateOptions { generation, key }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(key, "P0-0");
        let generation = *generation;
        load_update_values(&mut state, generation);
        state
    }

    fn load_update_values(state: &mut State, generation: u64) {
        state.update(Msg::UpdateOptionsLoaded {
            generation,
            result: Ok(UpdateOptions {
                candidates: CreateCandidates {
                    issue_types: vec![candidate(41, "タスク"), candidate(42, "バグ")],
                    priorities: vec![candidate(51, "高"), candidate(52, "中")],
                    statuses: vec![candidate(11, "未対応"), candidate(12, "処理中")],
                    resolutions: vec![candidate(0, "対応済み"), candidate(1, "対応しない")],
                    users: vec![candidate(21, "自分の名前"), candidate(22, "他の人")],
                    milestones: vec![candidate(31, "v1"), candidate(32, "v2")],
                    myself_id: 21,
                },
                current: NewIssue {
                    project_id: 1,
                    summary: "件名".to_string(),
                    description: "本文\n".to_string(),
                    issue_type_id: Some(41),
                    priority_id: Some(51),
                    status_id: Some(11),
                    resolution_id: Some(0),
                    assignee_id: Some(21),
                    start_date: "2026-12-10".to_string(),
                    due_date: "2026-12-20".to_string(),
                    milestone_ids: vec![32, 31],
                    parent_issue_id: None,
                },
                markdown: true,
                attachment_names: vec!["same.png".to_string()],
            }),
        });
    }

    fn go_to_field(state: &mut State, field: CreateField) {
        while state.create.as_ref().unwrap().field != field {
            state.update(key(KeyCode::Tab));
        }
    }

    fn alt_e() -> Msg {
        Msg::Key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::ALT))
    }

    #[test]
    fn alt_e_opens_the_body_editor_from_any_field() {
        for field in [
            CreateField::Summary,
            CreateField::IssueType,
            CreateField::DueDate,
            CreateField::Attachments,
        ] {
            let mut state = open_update_form();
            go_to_field(&mut state, field);
            let effects = state.update(alt_e());
            assert_eq!(
                effects,
                vec![Effect::OpenEditor {
                    text: "本文\n".to_string()
                }],
                "{field:?}"
            );
            let form = state.create.as_ref().unwrap();
            assert_eq!(form.field, CreateField::Description, "{field:?}");
            assert_eq!(form.summary.value(), "件名");
            assert_eq!(form.due_date.value(), "2026-12-20");
        }

        // 作成のフォームは、候補が届く前でも開ける。
        let mut state = with_issue_list();
        state.update(char_key('c'));
        assert!(state.create.as_ref().unwrap().pending.is_some());
        let effects = state.update(alt_e());
        assert_eq!(
            effects,
            vec![Effect::OpenEditor {
                text: String::new()
            }]
        );
        assert_eq!(
            state.create.as_ref().unwrap().field,
            CreateField::Description
        );
    }

    #[test]
    fn alt_e_is_ignored_while_awaiting_values_typing_a_path_or_confirming() {
        let mut state = with_issue_list();
        state.update(char_key('u'));
        assert_eq!(state.update(alt_e()), Vec::new());
        assert_eq!(state.create.as_ref().unwrap().field, CreateField::Summary);

        let mut state = open_update_form();
        go_to_field(&mut state, CreateField::Attachments);
        state.update(char_key('a'));
        state.update(char_key('x'));
        assert_eq!(state.update(alt_e()), Vec::new());
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.field, CreateField::Attachments);
        assert_eq!(form.attachments.path.as_ref().unwrap().value(), "x");

        let mut state = open_update_form();
        state.update(char_key('x'));
        state.update(key(KeyCode::Enter));
        assert_eq!(state.update(alt_e()), Vec::new());
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Confirming);
        assert_eq!(form.field, CreateField::Summary);
    }

    #[test]
    fn ctrl_e_in_the_summary_moves_the_cursor_to_the_end() {
        let mut state = open_update_form();
        state.update(key(KeyCode::Home));
        assert_eq!(state.create.as_ref().unwrap().summary.cursor(), 0);
        assert_eq!(state.update(ctrl_key('e')), Vec::new());
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.summary.cursor(), 2);
        assert_eq!(form.field, CreateField::Summary);
    }

    /// 確認画面へ進めて `y` で送り、送った form を返す。
    fn send_update(state: &mut State) -> (u64, Vec<(&'static str, String)>) {
        assert_eq!(updates(&state.update(key(KeyCode::Enter))), 0);
        let effects = state.update(char_key('y'));
        let [
            Effect::UpdateIssue {
                generation,
                key,
                form,
                attachments,
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        assert_eq!(attachments, &[]);
        assert_eq!(key, "P0-0");
        (*generation, form.clone())
    }

    fn updates(effects: &[Effect]) -> usize {
        effects
            .iter()
            .filter(|e| matches!(e, Effect::UpdateIssue { .. }))
            .count()
    }

    /// `Tab` で一周、`Shift+Tab` で逆に一周し、通った項目の列を返す。
    fn tab_cycle<F: Copy + PartialEq + std::fmt::Debug>(
        state: &mut State,
        field: impl Fn(&State) -> F,
        len: usize,
    ) -> (Vec<F>, Vec<F>) {
        let mut forward = vec![field(state)];
        for _ in 0..len {
            state.update(key(KeyCode::Tab));
            forward.push(field(state));
        }
        let mut backward = vec![field(state)];
        for _ in 0..len {
            state.update(key(KeyCode::BackTab));
            backward.push(field(state));
        }
        (forward, backward)
    }

    #[test]
    fn tab_follows_the_visible_order_in_search_create_and_update() {
        use CreateField::*;
        // 検索: キーワード、全プロジェクト（上の2行）、状態・担当者・マイルストーン（左から右）。
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        let search = [
            SearchField::Keyword,
            SearchField::AllProjects,
            SearchField::Status,
            SearchField::Assignee,
            SearchField::Milestone,
        ];
        let (forward, backward) = tab_cycle(
            &mut state,
            |s| s.search.as_ref().unwrap().field,
            search.len(),
        );
        let mut expected = search.to_vec();
        expected.push(search[0]);
        assert_eq!(forward, expected);
        expected.reverse();
        assert_eq!(backward, expected);

        // 作成と更新: 件名、候補の上段（左から右）、下段、開始日・期限日、本文、添付。
        let create = [
            Summary,
            IssueType,
            Priority,
            Assignee,
            Milestone,
            StartDate,
            DueDate,
            Description,
            Attachments,
        ];
        let update = [
            Summary,
            IssueType,
            Priority,
            Status,
            Resolution,
            Assignee,
            Milestone,
            StartDate,
            DueDate,
            Description,
            Attachments,
        ];
        let mut create_state = with_issue_list();
        open_create_with(&mut create_state, [None, None, None]);
        for (state, fields) in [
            (&mut create_state, &create[..]),
            (&mut open_update_form(), &update[..]),
        ] {
            let (forward, backward) =
                tab_cycle(state, |s| s.create.as_ref().unwrap().field, fields.len());
            let mut expected = fields.to_vec();
            expected.push(fields[0]);
            assert_eq!(forward, expected);
            expected.reverse();
            assert_eq!(backward, expected);
        }
    }

    #[test]
    fn update_form_without_changes_is_not_confirmed_or_sent() {
        let mut state = open_update_form();
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.summary.value(), "件名");
        assert_eq!(form.start_date.value(), "2026-12-10");
        assert_eq!(form.milestone_ids, vec![31, 32]);
        // 変更なしの Enter は確認画面へ進まず、送らない。
        assert_eq!(updates(&state.update(key(KeyCode::Enter))), 0);
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert!(form.error.as_deref().unwrap().contains("変更がありません"));
        // マイルストーンを外して逆の順で付け直しても（集合が同じなら）変更なし。取消もすぐ閉じる。
        go_to_field(&mut state, CreateField::Milestone);
        for k in [' ', 'j', ' ', ' ', 'k', ' '] {
            state.update(char_key(k));
        }
        assert_eq!(state.create.as_ref().unwrap().milestone_ids, vec![32, 31]);
        state.update(key(KeyCode::Enter));
        assert_eq!(state.create.as_ref().unwrap().stage, CreateStage::Editing);
        state.update(key(KeyCode::Esc));
        assert!(state.create.is_none());
    }

    #[test]
    fn update_sends_only_changed_fields_once_and_refreshes_issue() {
        let mut state = open_update_form();
        state.update(key(KeyCode::Backspace));
        type_text(&mut state, "名2");
        go_to_field(&mut state, CreateField::Status);
        state.update(char_key('j'));
        state.update(char_key(' '));
        let (generation, form) = send_update(&mut state);
        assert_eq!(
            form,
            vec![
                ("summary", "件名2".to_string()),
                ("statusId", "12".to_string())
            ]
        );
        // 送信中の再操作では送らない。
        for k in [
            char_key('y'),
            key(KeyCode::Enter),
            key(KeyCode::Esc),
            char_key('y'),
        ] {
            assert_eq!(updates(&state.update(k)), 0);
        }
        // 成功で課題一覧を取り直す（一覧の画面なので詳細とコメントは取得しない）。
        let effects = state.update(Msg::IssueUpdated {
            generation,
            result: Ok("P0-0".to_string()),
        });
        assert!(
            matches!(effects.as_slice(), [Effect::FetchIssues { .. }]),
            "{effects:?}"
        );
        assert_eq!(
            state.create.as_ref().unwrap().stage,
            CreateStage::Done(CreateResult::Created("P0-0".to_string()))
        );
    }

    #[test]
    fn update_clears_six_fields_with_empty_values_and_keeps_input_when_not_performed() {
        let mut state = open_update_form();
        // 完了理由（ID 0）、担当者（自分）、マイルストーン2つを、選んだ候補の Space で外す。
        go_to_field(&mut state, CreateField::Resolution);
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        for k in [' ', 'j', ' '] {
            state.update(char_key(k));
        }
        // 日付は文字を消して空にする。
        for field in [CreateField::StartDate, CreateField::DueDate] {
            go_to_field(&mut state, field);
            for _ in 0..10 {
                state.update(key(KeyCode::Backspace));
            }
        }
        // 本文は editor で全部消して保存する。
        state.update(Msg::EditorClosed {
            result: Ok(String::new()),
        });
        let (generation, form) = send_update(&mut state);
        assert_eq!(
            form,
            [
                "resolutionId",
                "assigneeId",
                "startDate",
                "dueDate",
                "description",
                "milestoneId[]"
            ]
            .map(|k| (k, String::new()))
            .to_vec()
        );
        let before = state.create.as_ref().unwrap().initial.clone();
        let one_milestone = NewIssue {
            milestone_ids: vec![32],
            ..before.clone()
        };
        assert_eq!(
            update_form(&before, &one_milestone),
            vec![("milestoneId[]", "32".to_string())]
        );
        let unresolved = NewIssue {
            resolution_id: None,
            ..before.clone()
        };
        assert_eq!(
            update_form(&unresolved, &before),
            vec![("resolutionId", "0".to_string())]
        );
        // 未実施ならフォームへ戻り、入力を保つ。一覧は取り直さない。
        let effects = state.update(Msg::IssueUpdated {
            generation,
            result: Err(WriteFailure {
                message: "API エラー: Backlog がエラーを返しました（HTTP 400）".to_string(),
                write: Write::NotPerformed,
            }),
        });
        assert!(!fetches_issues(&effects), "{effects:?}");
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert!(form.error.as_deref().unwrap().contains("書込み: 未実施"));
        assert_eq!((form.assignee_id, form.due_date.value()), (None, ""));
        // 必須の件名は解除できない。
        go_to_field(&mut state, CreateField::Summary);
        for _ in 0..2 {
            state.update(key(KeyCode::Backspace));
        }
        state.update(key(KeyCode::Enter));
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert!(form.error.as_deref().unwrap().contains("件名"));
    }

    #[test]
    fn update_form_is_not_confirmed_before_values_arrive_and_drops_old_values() {
        let mut state = with_issue_list();
        let effects = state.update(char_key('u'));
        let [Effect::FetchUpdateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let old = *generation;
        // 値が届く前は、Esc のほかのキーと貼付けを無視する（editor を開かず、文字も入らない）。
        for k in [
            key(KeyCode::Tab),
            key(KeyCode::Tab),
            char_key('e'),
            char_key('x'),
            key(KeyCode::Enter),
            Msg::Paste("貼付け".to_string()),
        ] {
            assert!(state.update(k).is_empty());
        }
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert_eq!(
            (form.field, form.summary.value()),
            (CreateField::Summary, "")
        );
        // 届いた値がそのまま入る。
        load_update_values(&mut state, old);
        assert_eq!(state.create.as_ref().unwrap().summary.value(), "件名");
        state.update(key(KeyCode::Esc));
        assert!(state.create.is_none());

        // 取得に失敗しても同じで、Esc で閉じる。古い世代の応答は捨てる。
        let effects = state.update(char_key('u'));
        let [Effect::FetchUpdateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let current = *generation;
        state.update(Msg::UpdateOptionsLoaded {
            generation: old,
            result: Err("古い".to_string()),
        });
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.error, None);
        assert!(form.pending.is_some());
        state.update(Msg::UpdateOptionsLoaded {
            generation: current,
            result: Err("失敗".to_string()),
        });
        type_text(&mut state, "x");
        state.update(Msg::Paste("y".to_string()));
        assert_eq!(state.create.as_ref().unwrap().summary.value(), "");
        state.update(key(KeyCode::Esc));
        assert!(state.create.is_none());
    }

    #[test]
    fn parse_issue_detail_takes_colors_dates_and_attributes() {
        let issue = serde_json::json!({
            "issueKey": "AAA-1", "summary": "件名", "description": null,
            "issueType": {"id": 41, "name": "バグ", "color": "#990000"},
            "status": {"id": 11, "name": "未対応", "color": "#ed8077"},
            "priority": {"id": 3, "name": "中"}, "assignee": null,
            "category": [{"id": 1, "name": "画面"}, {"id": 2, "name": "API"}],
            "milestone": [{"id": 31, "name": "v1"}],
            "resolution": null, "estimatedHours": 1.5, "actualHours": null,
            "startDate": "2026-12-10T00:00:00Z", "dueDate": null,
            "createdUser": {"name": "作成者"}, "created": "2026-12-01T00:00:00Z",
            "updated": "2026-12-02T00:00:00Z"
        });
        let detail = parse_issue_detail(&issue).unwrap();
        assert_eq!(detail.issue_type, "バグ");
        assert_eq!(detail.issue_type_color, "#990000");
        assert_eq!(detail.status_color, "#ed8077");
        assert_eq!(detail.priority, "中");
        assert_eq!(detail.priority_id, Some(3));
        assert_eq!(detail.categories, vec!["画面", "API"]);
        assert_eq!(detail.milestones, vec!["v1"]);
        assert_eq!(detail.resolution, "");
        assert_eq!(detail.estimated_hours, "1.5");
        assert_eq!(detail.actual_hours, "");
        assert_eq!(detail.start_date, "2026-12-10T00:00:00Z");
        assert_eq!(detail.due_date, "");
        assert_eq!(detail.assignee, "");
        assert_eq!(detail.description, "");
        assert_eq!(detail.attachments, Vec::new());
        let issue = serde_json::json!({
            "resolution": {"id": 0, "name": "対応済み"}, "actualHours": 2
        });
        let detail = parse_issue_detail(&issue).unwrap();
        assert_eq!(detail.resolution, "対応済み");
        assert_eq!(detail.actual_hours, "2");
        assert_eq!(detail.issue_type_color, "");
        assert_eq!(detail.priority, "");
        assert_eq!(detail.priority_id, None);
    }

    #[test]
    fn parse_takes_ids_parent_status_child_summary_and_project_subtasking_settings() {
        let issue = serde_json::json!({
            "id": 200, "issueKey": "AAA-2", "projectId": 1, "parentIssueId": 100,
            "status": {"id": 4, "name": "完了"},
            "childIssueSummary": {"closed": 1, "total": 3}
        });
        let detail = parse_issue_detail(&issue).unwrap();
        assert_eq!((detail.id, detail.parent_issue_id), (200, Some(100)));
        let rows = parse_issues(&serde_json::json!([
            issue,
            {"id": 100, "issueKey": "AAA-1", "projectId": 1, "parentIssueId": null,
             "childIssueSummary": null}
        ]))
        .unwrap();
        assert_eq!(
            (
                rows[0].id,
                rows[0].parent_issue_id,
                rows[0].status_id,
                rows[0].child_issue_summary
            ),
            (
                200,
                Some(100),
                Some(4),
                Some(ChildIssueSummary {
                    closed: 1,
                    total: 3
                })
            )
        );
        assert_eq!(
            (
                rows[1].parent_issue_id,
                rows[1].status_id,
                rows[1].child_issue_summary
            ),
            (None, None, None)
        );
        let project = |extra: serde_json::Value| {
            let mut value = serde_json::json!({"id": 1, "projectKey": "AAA", "name": "名前"});
            value
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let p = parse_project(&value).unwrap();
            (p.subtasking_enabled, p.grandchild_issue_enabled)
        };
        assert_eq!(
            project(serde_json::json!({"subtaskingEnabled": true, "grandchildIssueEnabled": true})),
            (true, true)
        );
        assert_eq!(
            project(
                serde_json::json!({"subtaskingEnabled": true, "grandchildIssueEnabled": false})
            ),
            (true, false)
        );
        assert_eq!(project(serde_json::json!({})), (false, false));
    }

    #[test]
    fn parse_issue_detail_takes_attachments() {
        let issue = serde_json::json!({
            "issueKey": "AAA-1",
            "attachments": [
                {"id": 21, "name": "img_a.png", "size": 1234, "createdUser": {"name": "作成者"},
                 "created": "2026-12-01T00:00:00Z"},
                {"id": 22, "name": "b.txt"},
                {"name": "id なし"}
            ]
        });
        assert_eq!(
            parse_issue_detail(&issue).unwrap().attachments,
            [
                Attachment {
                    id: 21,
                    name: "img_a.png".to_string(),
                    size: 1234,
                    created_user: "作成者".to_string(),
                    created: "2026-12-01T00:00:00Z".to_string(),
                },
                Attachment {
                    id: 22,
                    name: "b.txt".to_string(),
                    size: 0,
                    ..Attachment::default()
                },
            ]
        );
    }

    /// 子課題の数の計算の入力の行。状態の ID と、孫の完了数と総数だけを変える。
    fn child_row(status_id: u64, grandchildren: Option<(u64, u64)>) -> IssueRow {
        IssueRow {
            status_id: Some(status_id),
            child_issue_summary: grandchildren
                .map(|(closed, total)| ChildIssueSummary { closed, total }),
            ..rows("AAA", 1).remove(0)
        }
    }

    #[test]
    fn child_issue_progress_counts_done_children_and_their_grandchildren() {
        // 完了（状態 ID 4）の子 1 件と未完了の子 2 件。孫は 1/2 と 0/3、孫の件数なし（null）。
        let children = [
            child_row(4, Some((1, 2))),
            child_row(2, Some((0, 3))),
            child_row(1, None),
        ];
        assert_eq!(child_issue_progress(&children), (2, 8));
        assert_eq!(child_issue_progress(&[]), (0, 0));
    }

    /// 家系の組み立ての入力の行（ID、キー、期限日、親の ID）。
    fn family_row(id: u64, key: &str, due_date: &str, parent: Option<u64>) -> IssueRow {
        IssueRow {
            id,
            key: key.to_string(),
            due_date: due_date.to_string(),
            parent_issue_id: parent,
            ..rows("AAA", 1).remove(0)
        }
    }

    /// 家系の行の（キー、字下げの段）。
    fn family_shape(family: &Family) -> Vec<(&str, usize)> {
        family
            .rows
            .iter()
            .map(|r| (r.key.as_str(), r.depth))
            .collect()
    }

    /// 課題一覧のプロジェクト AAA（親子課題と孫課題の有効・無効を指定）。
    fn list_project(subtasking: bool, grandchild: bool) -> Project {
        Project {
            subtasking_enabled: subtasking,
            grandchild_issue_enabled: grandchild,
            ..project(1, "AAA")
        }
    }

    #[test]
    fn add_child_refusal_refuses_a_row_of_another_project_first() {
        // 別のプロジェクトの孫の行でも、プロジェクトの違いの文。
        for depth in [0, 1, 2] {
            assert_eq!(
                add_child_refusal(depth, "BBB", &list_project(true, true)),
                Some(
                    "プロジェクトが違うので子課題を追加できません。Ctrl+P で切り替え後、課題を開いて追加してください"
                )
            );
        }
    }

    #[test]
    fn add_child_refusal_refuses_any_row_when_subtasking_is_disabled() {
        // 親子無効かつ孫の行でも、親子無効の文。
        for depth in [0, 1, 2] {
            assert_eq!(
                add_child_refusal(depth, "AAA", &list_project(false, false)),
                Some("このプロジェクトは親子課題が無効なので、子課題を追加できません")
            );
        }
    }

    #[test]
    fn add_child_refusal_refuses_a_grandchild_row() {
        // 孫が無効のプロジェクトでも、孫の行は孫の文。
        for grandchild in [true, false] {
            assert_eq!(
                add_child_refusal(2, "AAA", &list_project(true, grandchild)),
                Some("孫課題には子課題を追加できません")
            );
        }
    }

    #[test]
    fn add_child_refusal_refuses_a_child_row_when_grandchildren_are_disabled() {
        assert_eq!(
            add_child_refusal(1, "AAA", &list_project(true, false)),
            Some("このプロジェクトは孫課題が無効なので、子課題には子課題を追加できません")
        );
    }

    #[test]
    fn add_child_refusal_allows_the_top_row_and_a_child_row_with_grandchildren_enabled() {
        assert_eq!(add_child_refusal(0, "AAA", &list_project(true, true)), None);
        assert_eq!(
            add_child_refusal(0, "AAA", &list_project(true, false)),
            None
        );
        assert_eq!(add_child_refusal(1, "AAA", &list_project(true, true)), None);
    }

    #[test]
    fn is_issue_key_accepts_a_key_with_surrounding_spaces() {
        for input in ["AAA-1", "  BLCLI-123 ", "A_1B-20", "\tX9-0\n"] {
            assert!(is_issue_key(input), "{input:?}");
        }
    }

    #[test]
    fn is_issue_key_rejects_inputs_that_are_searched_as_keywords() {
        for input in [
            "",
            "   ",
            "aaa-1",
            "Aaa-1",
            "1AA-1",
            "_AA-1",
            "AAA",
            "AAA-",
            "-1",
            "AAA-1a",
            "AAA-a1",
            "AAA-1-2",
            "AA-B-1",
            "AAA-1 件名",
            "関連 AAA-1",
            "AAA-１",
        ] {
            assert!(!is_issue_key(input), "{input:?}");
        }
    }

    #[test]
    fn family_tree_orders_each_level_by_due_date_then_key_number_with_no_due_date_last() {
        let top = RelationRow::from_issue(&family_row(1, "P0-1", "", None), 0);
        // API の順（期限日なしが先頭）のまま渡す。
        let children = [
            family_row(10, "P0-10", "", Some(1)),
            family_row(2, "P0-2", "2026-12-20T00:00:00Z", Some(1)),
            family_row(11, "P0-11", "2026-12-10T00:00:00Z", Some(1)),
            family_row(3, "P0-3", "2026-12-20T00:00:00Z", Some(1)),
        ];
        let grandchildren = [
            family_row(21, "P0-21", "", Some(2)),
            family_row(20, "P0-20", "2026-12-31T00:00:00Z", Some(2)),
            family_row(30, "P0-30", "2026-12-01T00:00:00Z", Some(10)),
            family_row(5, "P0-5", "2026-12-31T00:00:00Z", Some(2)),
        ];
        let family = family_tree(&top, &children, &grandchildren, "P0-1");
        assert_eq!(
            family_shape(&family),
            [
                ("P0-1", 0),
                ("P0-11", 1),
                ("P0-2", 1),
                ("P0-5", 2),
                ("P0-20", 2),
                ("P0-21", 2),
                ("P0-3", 1),
                ("P0-10", 1),
                ("P0-30", 2),
            ]
        );
    }

    #[test]
    fn family_tree_is_the_same_from_the_top_a_child_or_a_grandchild_and_marks_the_opened_issue() {
        let top = RelationRow::from_issue(&family_row(1, "P0-1", "", None), 0);
        let children = [
            family_row(2, "P0-2", "", Some(1)),
            family_row(3, "P0-3", "", Some(1)),
        ];
        let grandchildren = [family_row(4, "P0-4", "", Some(3))];
        let keys = ["P0-1", "P0-2", "P0-3", "P0-4"];
        for opened in keys {
            let family = family_tree(&top, &children, &grandchildren, opened);
            assert_eq!(
                family_shape(&family),
                [("P0-1", 0), ("P0-2", 1), ("P0-3", 1), ("P0-4", 2)]
            );
            let marked: Vec<&str> = family
                .rows
                .iter()
                .filter(|r| r.opened)
                .map(|r| r.key.as_str())
                .collect();
            assert_eq!(marked, [opened]);
        }
    }

    #[test]
    fn family_tree_counts_done_and_all_children_and_grandchildren_without_the_top() {
        let done = |mut row: IssueRow| {
            row.status_id = Some(DONE_STATUS_ID);
            row
        };
        // 完了の最上位は数えない。子 3 件（完了 1）、孫 2 件（完了 1）。
        let top = RelationRow::from_issue(&done(family_row(1, "P0-1", "", None)), 0);
        let children = [
            done(family_row(2, "P0-2", "", Some(1))),
            family_row(3, "P0-3", "", Some(1)),
            family_row(4, "P0-4", "", Some(1)),
        ];
        let grandchildren = [
            done(family_row(5, "P0-5", "", Some(3))),
            family_row(6, "P0-6", "", Some(3)),
        ];
        let family = family_tree(&top, &children, &grandchildren, "P0-1");
        assert_eq!((family.closed, family.total), (2, 5));
        // 子のない最上位は 0/0。
        let family = family_tree(&top, &[], &[], "P0-1");
        assert_eq!((family.closed, family.total, family.rows.len()), (0, 0, 1));
    }

    #[test]
    fn parse_issues_takes_type_status_colors_and_priority() {
        let issues = serde_json::json!([
            {
                "issueKey": "AAA-1", "projectId": 1, "summary": "件名",
                "issueType": {"id": 41, "name": "バグ", "color": "#990000"},
                "status": {"id": 11, "name": "未対応", "color": "#ed8077"},
                "priority": {"id": 2, "name": "高"},
                "assignee": {"name": "担当"}, "updated": "2026-12-01T00:00:00Z"
            },
            {"issueKey": "AAA-2", "projectId": 1}
        ]);
        let rows = parse_issues(&issues).unwrap();
        assert_eq!(rows[0].issue_type, "バグ");
        assert_eq!(rows[0].issue_type_color, "#990000");
        assert_eq!(rows[0].status, "未対応");
        assert_eq!(rows[0].status_color, "#ed8077");
        assert_eq!(rows[0].priority, "高");
        assert_eq!(rows[0].priority_id, Some(2));
        assert_eq!(rows[0].assignee, "担当");
        // 値がないときは空文字と None。
        assert_eq!(rows[1].issue_type, "");
        assert_eq!(rows[1].issue_type_color, "");
        assert_eq!(rows[1].status_color, "");
        assert_eq!(rows[1].priority, "");
        assert_eq!(rows[1].priority_id, None);
    }

    #[test]
    fn parse_issues_takes_categories_milestones_dates_and_created_user_or_leaves_them_empty() {
        let issues = serde_json::json!([
            {
                "issueKey": "AAA-1", "projectId": 1,
                "category": [{"id": 1, "name": "画面"}, {"id": 2, "name": "API"}],
                "milestone": [{"id": 31, "name": "v1"}, {"id": 32, "name": "v2"}],
                "startDate": "2026-12-10T00:00:00Z", "dueDate": "2026-12-20T00:00:00Z",
                "createdUser": {"id": 21, "name": "登録した人"},
                "created": "2026-11-30T15:30:00Z"
            },
            {
                "issueKey": "AAA-2", "projectId": 1, "category": [], "milestone": [],
                "startDate": null, "dueDate": null
            }
        ]);
        let rows = parse_issues(&issues).unwrap();
        assert_eq!(rows[0].categories, vec!["画面", "API"]);
        assert_eq!(rows[0].milestones, vec!["v1", "v2"]);
        assert_eq!(rows[0].start_date, "2026-12-10T00:00:00Z");
        assert_eq!(rows[0].due_date, "2026-12-20T00:00:00Z");
        assert_eq!(rows[0].created_user, "登録した人");
        assert_eq!(rows[0].created, "2026-11-30T15:30:00Z");
        // 空の配列、null、項目なしは空。
        assert!(rows[1].categories.is_empty());
        assert!(rows[1].milestones.is_empty());
        assert_eq!(rows[1].start_date, "");
        assert_eq!(rows[1].due_date, "");
        assert_eq!(rows[1].created_user, "");
        assert_eq!(rows[1].created, "");
    }

    #[test]
    fn parse_issue_values_takes_dates_and_keeps_resolution_zero() {
        let issue = serde_json::json!({
            "projectId": 1, "summary": "件名", "description": null,
            "issueType": {"id": 41}, "priority": {"id": 51}, "status": {"id": 11},
            "resolution": {"id": 0}, "assignee": null,
            "startDate": "2026-12-10T00:00:00Z", "dueDate": null,
            "milestone": [{"id": 32}, {"id": 31}]
        });
        let values = parse_issue_values(&issue).unwrap();
        assert_eq!(values.resolution_id, Some(0));
        assert_eq!(values.assignee_id, None);
        assert_eq!(values.description, "");
        assert_eq!(values.start_date, "2026-12-10");
        assert_eq!(values.due_date, "");
        assert_eq!(values.milestone_ids, vec![31, 32]);
    }

    /// 課題一覧の先頭（P0-0）で `a` を押し、コメントの追加のフォームに課題の現在の値（状態 11、完了理由 0、担当者 自分）と候補を届ける。
    fn open_add_comment_form() -> State {
        let mut state = with_issue_list();
        let effects = state.update(char_key('a'));
        let [Effect::FetchUpdateOptions { generation, key }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(key, "P0-0");
        let generation = *generation;
        load_update_values(&mut state, generation);
        state
    }

    /// 確認画面へ進めて `y` を押し、送った要求を返す。重ねた `y` と Enter では何も送らない。
    fn send_comment(state: &mut State) -> Effect {
        assert!(state.update(key(KeyCode::Enter)).is_empty());
        assert_eq!(
            state.create.as_ref().unwrap().stage,
            CreateStage::Confirming
        );
        let effects = state.update(char_key('y'));
        let [effect] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        for k in [char_key('y'), key(KeyCode::Enter), char_key('y')] {
            assert!(state.update(k).is_empty());
        }
        effect.clone()
    }

    #[test]
    fn comment_add_with_body_only_posts_once_after_the_confirm_screen() {
        let mut state = open_add_comment_form();
        // 本文の初期値は課題の本文ではなく空。本文の項目で開く。
        let form = state.create.as_ref().unwrap();
        assert_eq!(
            (form.field, form.description.as_str()),
            (CreateField::Description, "")
        );
        assert_eq!(
            state.update(char_key('e')),
            vec![Effect::OpenEditor {
                text: String::new()
            }]
        );
        state.update(Msg::EditorClosed {
            result: Ok("日本語のコメント\n".to_string()),
        });
        let effect = send_comment(&mut state);
        let Effect::AddComment {
            generation,
            key,
            content,
            attachments,
        } = effect
        else {
            panic!("{effect:?}");
        };
        assert_eq!(attachments, []);
        assert_eq!(
            (key.as_str(), content.as_str()),
            ("P0-0", "日本語のコメント\n")
        );
        // 成功で課題一覧を取り直す（一覧の画面なので詳細とコメントは取得しない）。
        let effects = state.update(Msg::CommentWritten {
            generation,
            result: Ok("P0-0".to_string()),
        });
        assert!(
            matches!(effects.as_slice(), [Effect::FetchIssues { .. }]),
            "{effects:?}"
        );
        assert_eq!(
            state.create.as_ref().unwrap().stage,
            CreateStage::Done(CreateResult::Created("P0-0".to_string()))
        );
    }

    #[test]
    fn comment_add_with_changes_patches_the_issue_once_with_comment_and_changed_fields() {
        let mut state = open_add_comment_form();
        state.update(Msg::EditorClosed {
            result: Ok("変更つき".to_string()),
        });
        // 状態を 12 に、完了理由（0）を外す、担当者は変えない。
        go_to_field(&mut state, CreateField::Status);
        state.update(char_key('j'));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        let effect = send_comment(&mut state);
        let Effect::UpdateIssue { key, form, .. } = effect else {
            panic!("{effect:?}");
        };
        assert_eq!(key, "P0-0");
        assert_eq!(
            form,
            vec![
                ("comment", "変更つき".to_string()),
                ("statusId", "12".to_string()),
                ("resolutionId", String::new()),
            ]
        );

        // 本文なしで担当者だけ外すと、comment なしの PATCH の1回。
        let mut state = open_add_comment_form();
        go_to_field(&mut state, CreateField::Assignee);
        state.update(char_key(' '));
        let Effect::UpdateIssue { form, .. } = send_comment(&mut state) else {
            panic!();
        };
        assert_eq!(form, vec![("assigneeId", String::new())]);
    }

    #[test]
    fn comment_add_without_body_or_changes_is_not_sent_and_status_cannot_be_cleared() {
        let mut state = open_add_comment_form();
        assert!(state.update(key(KeyCode::Enter)).is_empty());
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert!(
            form.error
                .as_deref()
                .unwrap()
                .contains("本文も変更も添付もありません")
        );
        // 状態は外せない。
        go_to_field(&mut state, CreateField::Status);
        state.update(char_key(' '));
        state.update(Msg::EditorClosed {
            result: Ok("本文".to_string()),
        });
        assert!(state.update(key(KeyCode::Enter)).is_empty());
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert!(form.error.as_deref().unwrap().contains("状態"));
        // 値が届く前は確認画面へ進まない。
        let mut state = with_issue_list();
        state.update(char_key('a'));
        state.update(Msg::EditorClosed {
            result: Ok("本文".to_string()),
        });
        assert!(state.update(key(KeyCode::Enter)).is_empty());
        assert_eq!(state.create.as_ref().unwrap().stage, CreateStage::Editing);
    }

    /// `with_newest_comments(1, 3)` で、ID 2 を他人のコメント、ID 1 を変更履歴だけの項目にし、自分（21）の ID が届いた状態。
    /// 表示中は ID 3（自分のコメント `コメント 3`）。
    fn with_own_and_others_comments() -> State {
        let mut state = with_newest_comments(1, 3);
        let window = state.comments.shown.as_mut().unwrap();
        window.comments[1].author_id = Some(22);
        window.comments[0].content = String::new();
        state.update(Msg::MyselfLoaded { result: Ok(21) });
        state
    }

    #[test]
    fn comment_edit_refuses_others_comments_and_change_log_only_items() {
        let mut state = with_own_and_others_comments();
        state.update(key(KeyCode::Left));
        assert_eq!(shown_comment_id(&state), Some(2));
        assert!(state.update(char_key('e')).is_empty());
        assert!(state.create.is_none());
        assert!(
            state
                .error
                .as_deref()
                .unwrap()
                .contains("自分のコメントだけ")
        );
        state.update(key(KeyCode::Left));
        assert_eq!(shown_comment_id(&state), Some(1));
        assert!(state.update(char_key('e')).is_empty());
        assert!(state.create.is_none());
        assert!(state.error.as_deref().unwrap().contains("変更履歴だけ"));
        // 自分の ID が分からないうちは開かず、取得し直す。
        let mut state = with_newest_comments(1, 3);
        assert_eq!(state.update(char_key('e')), vec![Effect::FetchMyself]);
        assert!(state.create.is_none());
    }

    #[test]
    fn comment_edit_patches_own_comment_once_and_refuses_empty_or_unchanged_body() {
        let mut state = with_own_and_others_comments();
        assert!(state.update(char_key('e')).is_empty());
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.description, "コメント 3");
        // 変更なしと空の本文は送らない。
        assert!(state.update(key(KeyCode::Enter)).is_empty());
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.stage, CreateStage::Editing);
        assert!(form.error.as_deref().unwrap().contains("変更がありません"));
        assert_eq!(
            state.update(char_key('e')),
            vec![Effect::OpenEditor {
                text: "コメント 3".to_string()
            }]
        );
        state.update(Msg::EditorClosed {
            result: Ok(String::new()),
        });
        assert!(state.update(key(KeyCode::Enter)).is_empty());
        assert!(
            state
                .create
                .as_ref()
                .unwrap()
                .error
                .as_deref()
                .unwrap()
                .contains("本文が空")
        );
        state.update(Msg::EditorClosed {
            result: Ok("編集した本文".to_string()),
        });
        let effect = send_comment(&mut state);
        let Effect::UpdateComment {
            key,
            comment_id,
            content,
            ..
        } = effect
        else {
            panic!("{effect:?}");
        };
        assert_eq!(
            (key.as_str(), comment_id, content.as_str()),
            ("AAA-0", 3, "編集した本文")
        );
    }

    fn search_field(state: &State) -> SearchField {
        state.search.as_ref().unwrap().field
    }

    fn form_field(state: &State) -> CreateField {
        state.create.as_ref().unwrap().field
    }

    #[test]
    fn candidate_lists_wrap_around_at_both_ends_in_search_and_forms() {
        // 検索の状態の一覧: 3件と「完了以外」の4行。
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        state.update(key(KeyCode::Tab));
        state.update(key(KeyCode::Tab));
        assert_eq!(search_field(&state), SearchField::Status);
        state.update(char_key('k'));
        assert_eq!(state.search.as_ref().unwrap().cursors[0], 3);
        state.update(char_key('j'));
        assert_eq!(state.search.as_ref().unwrap().cursors[0], 0);
        state.update(key(KeyCode::Up));
        assert_eq!(state.search.as_ref().unwrap().cursors[0], 3);
        state.update(key(KeyCode::Down));
        assert_eq!(state.search.as_ref().unwrap().cursors[0], 0);

        // 作成の種別の一覧: 2件。
        let mut state = with_issue_list();
        open_create_with(&mut state, [None, None, None]);
        go_to_field(&mut state, CreateField::IssueType);
        state.update(char_key('k'));
        assert_eq!(state.create.as_ref().unwrap().cursors[0], 1);
        state.update(char_key('j'));
        assert_eq!(state.create.as_ref().unwrap().cursors[0], 0);
    }

    /// `key` を `len` 回押し、通った項目の列（押す前を含む）を返す。
    fn press_cycle<F>(
        state: &mut State,
        msg: impl Fn() -> Msg,
        len: usize,
        field: impl Fn(&State) -> F,
    ) -> Vec<F> {
        let mut fields = vec![field(state)];
        for _ in 0..len {
            state.update(msg());
            fields.push(field(state));
        }
        fields
    }

    #[test]
    fn left_and_right_move_between_candidate_lists_in_tab_order_and_wrap() {
        use CreateField::*;
        // 更新: 種別 → 優先度 → 状態 → 完了理由 → 担当者 → マイルストーン → 種別。`h` は逆順。
        let mut state = open_update_form();
        go_to_field(&mut state, IssueType);
        let lists = [
            IssueType, Priority, Status, Resolution, Assignee, Milestone, IssueType,
        ];
        assert_eq!(
            press_cycle(&mut state, || char_key('l'), 6, form_field),
            lists
        );
        let mut reversed = lists;
        reversed.reverse();
        assert_eq!(
            press_cycle(&mut state, || char_key('h'), 6, form_field),
            reversed
        );
        assert_eq!(
            press_cycle(&mut state, || key(KeyCode::Right), 2, form_field),
            [IssueType, Priority, Status]
        );
        assert_eq!(
            press_cycle(&mut state, || key(KeyCode::Left), 1, form_field),
            [Status, Priority]
        );
        // 移った先の選択位置は前回のまま。
        state.update(char_key('j'));
        state.update(char_key('l'));
        state.update(char_key('h'));
        assert_eq!(state.create.as_ref().unwrap().cursors[1], 1);

        // 検索: 状態 → 担当者 → マイルストーン → 状態。
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        state.update(key(KeyCode::Tab));
        state.update(key(KeyCode::Tab));
        assert_eq!(
            press_cycle(&mut state, || char_key('l'), 3, search_field),
            [
                SearchField::Status,
                SearchField::Assignee,
                SearchField::Milestone,
                SearchField::Status
            ]
        );

        // コメントの追加: 状態 → 完了理由 → 担当者 → 状態。
        let mut state = open_add_comment_form();
        go_to_field(&mut state, Status);
        assert_eq!(
            press_cycle(&mut state, || char_key('l'), 3, form_field),
            [Status, Resolution, Assignee, Status]
        );
    }

    #[test]
    fn left_and_right_keep_focus_in_text_inputs_and_the_body() {
        // 件名では `l` は文字になり、`←` はカーソルの移動のまま。
        let mut state = open_update_form();
        go_to_field(&mut state, CreateField::Summary);
        for k in [
            char_key('h'),
            char_key('l'),
            key(KeyCode::Left),
            key(KeyCode::Right),
        ] {
            state.update(k);
        }
        let form = state.create.as_ref().unwrap();
        assert_eq!(form.field, CreateField::Summary);
        assert_eq!(form.summary.value(), "件名hl");
        // 本文では何もしない。
        go_to_field(&mut state, CreateField::Description);
        for k in [
            char_key('h'),
            char_key('l'),
            key(KeyCode::Left),
            key(KeyCode::Right),
        ] {
            state.update(k);
        }
        assert_eq!(form_field(&state), CreateField::Description);
        // 検索のキーワードと全プロジェクトでも変わらない。
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        state.update(char_key('l'));
        assert_eq!(search_field(&state), SearchField::Keyword);
        assert_eq!(keyword_value(&state), "l");
        state.update(key(KeyCode::Tab));
        state.update(char_key('l'));
        state.update(key(KeyCode::Left));
        assert_eq!(search_field(&state), SearchField::AllProjects);
    }

    fn shifted(c: char) -> Msg {
        Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::SHIFT))
    }

    #[test]
    fn shift_letters_jump_to_fields_from_lists_and_the_body() {
        use CreateField::*;
        // 検索: 状態の一覧から。Shift の印あり・なしの両方。
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        state.update(key(KeyCode::Tab));
        state.update(key(KeyCode::Tab));
        for (msg, field) in [
            (shifted('A'), SearchField::Assignee),
            (char_key('M'), SearchField::Milestone),
            (shifted('S'), SearchField::Status),
            (shifted('P'), SearchField::AllProjects),
            (char_key('M'), SearchField::Milestone),
            (shifted('K'), SearchField::Keyword),
        ] {
            state.update(msg);
            assert_eq!(search_field(&state), field);
        }
        // キーワードでは大文字の入力になる。
        state.update(shifted('S'));
        assert_eq!(search_field(&state), SearchField::Keyword);
        assert_eq!(keyword_value(&state), "S");
        // 検索にない項目のキーは何もしない。
        state.update(key(KeyCode::Tab));
        state.update(shifted('T'));
        assert_eq!(search_field(&state), SearchField::AllProjects);

        // 更新: 候補の一覧と本文から。
        let mut state = open_update_form();
        go_to_field(&mut state, IssueType);
        for (msg, field) in [
            (shifted('R'), Resolution),
            (char_key('S'), Status),
            (shifted('A'), Assignee),
            (shifted('M'), Milestone),
            (shifted('P'), Priority),
            (shifted('E'), Description),
            (shifted('I'), IssueType),
            (shifted('D'), DueDate),
        ] {
            state.update(msg);
            assert_eq!(form_field(&state), field);
        }
        // 期限日では大文字の入力になる。
        state.update(shifted('E'));
        assert_eq!(form_field(&state), DueDate);
        assert_eq!(
            state.create.as_ref().unwrap().due_date.value(),
            "2026-12-20E"
        );
        go_to_field(&mut state, Description);
        state.update(shifted('B'));
        assert_eq!(form_field(&state), StartDate);
        go_to_field(&mut state, Description);
        state.update(shifted('T'));
        assert_eq!(form_field(&state), Summary);
        // 件名では大文字の入力になる。
        state.update(shifted('S'));
        assert_eq!(form_field(&state), Summary);
        assert_eq!(state.create.as_ref().unwrap().summary.value(), "件名S");

        // 作成には状態と完了理由がないので何もしない。
        let mut state = with_issue_list();
        open_create_with(&mut state, [None, None, None]);
        go_to_field(&mut state, Priority);
        state.update(shifted('S'));
        state.update(shifted('R'));
        assert_eq!(form_field(&state), Priority);
    }

    #[test]
    fn shift_letters_with_ctrl_or_alt_do_not_jump() {
        let mut state = open_update_form();
        go_to_field(&mut state, CreateField::IssueType);
        for modifiers in [
            KeyModifiers::CONTROL,
            KeyModifiers::ALT,
            KeyModifiers::SHIFT | KeyModifiers::ALT,
        ] {
            state.update(Msg::Key(KeyEvent::new(KeyCode::Char('S'), modifiers)));
            assert_eq!(form_field(&state), CreateField::IssueType);
        }
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        state.update(key(KeyCode::Tab));
        state.update(Msg::Key(KeyEvent::new(
            KeyCode::Char('S'),
            KeyModifiers::ALT,
        )));
        assert_eq!(search_field(&state), SearchField::AllProjects);
    }

    /// 高さ `height` 行の変換済みの画像（テストだけ Halfblocks で作る。端末に問い合わせない）。
    fn body_image(height: u16) -> BodyImage {
        let picker = ratatui_image::picker::Picker::halfblocks();
        let font = picker.font_size();
        let image = image::DynamicImage::new_rgb8(
            u32::from(font.width) * 4,
            u32::from(font.height) * u32::from(height),
        );
        BodyImage(SlicedProtocol::new(&picker, image, None).unwrap())
    }

    fn image_attachment(id: u64, name: &str, size: u64) -> Attachment {
        Attachment {
            id,
            name: name.to_string(),
            size,
            ..Attachment::default()
        }
    }

    /// 本文の画像の要求（課題キー、添付の id、幅）。
    fn image_requests(effects: &[Effect]) -> Vec<(String, u64, u16)> {
        effects
            .iter()
            .filter_map(|e| match e {
                Effect::LoadBodyImage { key, id, width } => Some((key.clone(), *id, *width)),
                _ => None,
            })
            .collect()
    }

    /// 画像が有効で本文の幅が 40 の状態で、AAA-1 を開いて本文と添付が届いた状態と、届いたときの要求。
    fn with_body_images(description: &str, attachments: Vec<Attachment>) -> (State, Vec<Effect>) {
        let mut state = with_three_issues();
        state.images.enabled = true;
        state.update(Msg::DetailBodyWidth { width: 40 });
        state.update(key(KeyCode::Down));
        let effects = state.update(key(KeyCode::Enter));
        assert_eq!(image_requests(&effects), []);
        let mut shown = detail("AAA-1");
        shown.description = description.to_string();
        shown.attachments = attachments;
        let effects = state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(shown),
        });
        (state, effects)
    }

    fn loaded(id: u64, width: u16, result: Result<BodyImage, String>) -> Msg {
        Msg::BodyImageLoaded {
            key: "AAA-1".to_string(),
            id,
            width,
            result,
        }
    }

    /// `r` で詳細を取り直し、同じ本文が届いたときの要求。
    fn refresh_and_reload(state: &mut State) -> Vec<Effect> {
        let effects = state.update(char_key('r'));
        let shown = state.detail.shown.clone().unwrap();
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(shown),
        })
    }

    #[test]
    fn body_images_are_requested_once_for_target_attachments_when_the_detail_is_shown() {
        let description = "![a][a.png]\n![b][big.png]\n![c][c.txt]\n文の途中 ![d][d.png]\n\n\
                           # 見出し **![h][h.png]**\n\n\
                           - ![e][e.png]\n\n[リンク ![i][i.png]](https://a.example)\n\n![f][f.PNG]\n![g](https://img.example/g.png)\n![a][a.png]";
        let attachments = vec![
            image_attachment(21, "a.png", 10),
            // 10MB を超える、対象外の拡張子、文の途中（対象）、リストの中（対象。字下げの分だけ狭い）。
            image_attachment(22, "big.png", 10 * 1024 * 1024 + 1),
            image_attachment(23, "c.txt", 10),
            image_attachment(24, "d.png", 10),
            image_attachment(25, "e.png", 10),
            // 拡張子の大文字と小文字は区別しない。ちょうど 10MB は対象。
            image_attachment(26, "f.PNG", 10 * 1024 * 1024),
            // 見出しの太字の中（対象）、リンクの中。
            image_attachment(27, "h.png", 10),
            image_attachment(28, "i.png", 10),
        ];
        let (mut state, effects) = with_body_images(description, attachments);
        let requested = |ids: &[u64]| -> Vec<(String, u64, u16)> {
            ids.iter()
                .map(|id| ("AAA-1".to_string(), *id, if *id == 25 { 38 } else { 40 }))
                .collect()
        };
        assert_eq!(image_requests(&effects), requested(&[21, 24, 27, 25, 26]));
        // 要求中のものは、表示のきっかけがあっても要求しない。
        assert_eq!(image_requests(&refresh_and_reload(&mut state)), []);
        // 手元にあるものは要求しない。失敗したものは文字のままで、次の表示のきっかけで 1 回だけ要求する。
        for id in [21, 24, 27] {
            assert!(state.update(loaded(id, 40, Ok(body_image(3)))).is_empty());
        }
        assert!(state.update(loaded(25, 38, Ok(body_image(3)))).is_empty());
        assert!(
            state
                .update(loaded(26, 40, Err("壊れた画像".into())))
                .is_empty()
        );
        assert!(state.error.is_none());
        assert!(!state.images.ready.contains_key(&(26, 40)));
        assert_eq!(
            image_requests(&refresh_and_reload(&mut state)),
            requested(&[26])
        );
        assert_eq!(image_requests(&refresh_and_reload(&mut state)), []);
        // 一覧から開き直したときも、手元にないものだけ。
        state.update(loaded(26, 40, Err("壊れた画像".into())));
        state.update(key(KeyCode::Esc));
        assert_eq!(
            image_requests(&state.update(key(KeyCode::Enter))),
            requested(&[26])
        );
    }

    #[test]
    fn body_images_are_not_requested_when_disabled_or_in_backlog_notation() {
        let attachments = || vec![image_attachment(21, "a.png", 10)];
        let mut state = with_three_issues();
        state.update(Msg::DetailBodyWidth { width: 40 });
        let effects = state.update(key(KeyCode::Enter));
        let mut shown = detail("AAA-0");
        shown.description = "![a][a.png]".to_string();
        shown.attachments = attachments();
        let effects = state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(shown),
        });
        assert_eq!(image_requests(&effects), []);
        let comments = || vec![comment_with(1, "![a][a.png]")];
        assert_eq!(receive_comments(&mut state, comments()), []);
        assert_eq!(image_requests(&refresh_and_reload(&mut state)), []);
        assert_eq!(
            image_requests(&state.update(Msg::DetailBodyWidth { width: 30 })),
            []
        );
        assert_eq!(
            image_requests(&state.update(Msg::EditorClosed {
                result: Err("x".into())
            })),
            []
        );

        // Backlog 記法のプロジェクト。
        let (mut state, _) = with_body_images("", attachments());
        state
            .issue_list
            .as_mut()
            .unwrap()
            .resolved
            .as_mut()
            .unwrap()
            .project
            .markdown = false;
        state.projects.iter_mut().for_each(|p| p.markdown = false);
        state.detail.shown.as_mut().unwrap().description = "![a][a.png]".to_string();
        assert_eq!(receive_comments(&mut state, comments()), []);
        assert_eq!(image_requests(&refresh_and_reload(&mut state)), []);
    }

    #[test]
    fn body_images_wait_for_the_body_width_before_requesting() {
        let mut state = with_three_issues();
        state.images.enabled = true;
        let effects = state.update(key(KeyCode::Enter));
        let mut shown = detail("AAA-0");
        shown.description = "![a][a.png]".to_string();
        shown.attachments = vec![image_attachment(21, "a.png", 10)];
        let effects = state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(shown),
        });
        assert_eq!(image_requests(&effects), []);
        assert_eq!(
            image_requests(&state.update(Msg::DetailBodyWidth { width: 50 })),
            [("AAA-0".to_string(), 21, 50)]
        );
    }

    #[test]
    fn body_image_responses_for_another_issue_or_width_are_discarded() {
        let (mut state, _) =
            with_body_images("![a][a.png]", vec![image_attachment(21, "a.png", 10)]);
        // 別の課題の応答は捨てる。
        let effects = state.update(Msg::BodyImageLoaded {
            key: "AAA-0".to_string(),
            id: 21,
            width: 40,
            result: Ok(body_image(2)),
        });
        assert!(effects.is_empty());
        assert!(state.images.ready.is_empty());
        // 幅の違う応答は捨てて、今の幅で作り直す。
        let (mut state, _) =
            with_body_images("![a][a.png]", vec![image_attachment(21, "a.png", 10)]);
        state.update(Msg::DetailBodyWidth { width: 30 });
        let effects = state.update(loaded(21, 40, Ok(body_image(2))));
        assert_eq!(image_requests(&effects), [("AAA-1".to_string(), 21, 30)]);
        assert!(state.images.ready.is_empty());
        state.update(loaded(21, 30, Ok(body_image(2))));
        assert!(state.images.ready.contains_key(&(21, 30)));
        // 幅が変わったら、前の画像を出したまま作り直す（同じ画像の作り直しは同時に 1 つだけ）。
        let effects = state.update(Msg::DetailBodyWidth { width: 60 });
        assert_eq!(image_requests(&effects), [("AAA-1".to_string(), 21, 60)]);
        assert_eq!(
            image_requests(&state.update(Msg::DetailBodyWidth { width: 70 })),
            []
        );
        assert!(state.images.ready.contains_key(&(21, 30)));
    }

    #[test]
    fn returning_from_the_editor_discards_and_rebuilds_the_shown_body_images() {
        let (mut state, _) =
            with_body_images("![a][a.png]", vec![image_attachment(21, "a.png", 10)]);
        state.update(loaded(21, 40, Ok(body_image(2))));
        state.update(Msg::BodyImagesDrawn {
            images: vec![(21, 40)],
        });
        assert!(state.images.ready[&(21, 40)].drawn);
        for msg in [
            Msg::ConfigEditorClosed { result: Ok(()) },
            Msg::EditorClosed {
                result: Err("x".into()),
            },
        ] {
            let effects = state.update(msg);
            assert!(state.images.ready.is_empty());
            assert_eq!(image_requests(&effects), [("AAA-1".to_string(), 21, 40)]);
            state.update(loaded(21, 40, Ok(body_image(2))));
            assert!(!state.images.ready[&(21, 40)].drawn);
        }
    }

    #[test]
    fn body_images_over_the_limit_drop_only_those_the_shown_body_does_not_use() {
        // 表示中の本文が上限より多くの画像を使うなら、上限を超えて持つ。
        let count = BODY_IMAGE_CACHE_LIMIT as u64 + 1;
        let description: String = (1..=count).map(|id| format!("![i][{id}.png]\n")).collect();
        let attachments = (1..=count)
            .map(|id| image_attachment(id, &format!("{id}.png"), 10))
            .collect();
        let (mut state, effects) = with_body_images(&description, attachments);
        assert_eq!(image_requests(&effects).len(), count as usize);
        for id in 1..=count {
            state.update(loaded(id, 40, Ok(body_image(1))));
        }
        assert_eq!(state.images.ready.len(), count as usize);

        // 他の画像で上限を超えたら、表示中の本文とコメントが使っていない画像を全部捨てる。
        let (mut state, _) = with_body_images(
            "![a][a.png]",
            vec![
                image_attachment(21, "a.png", 10),
                image_attachment(22, "b.png", 10),
            ],
        );
        receive_comments(&mut state, vec![comment_with(1, "![b][b.png]")]);
        state.update(loaded(22, 40, Ok(body_image(1))));
        // 表示中の画像でも、今の画面が使わない幅のものは捨てる。
        for image in (100..100 + BODY_IMAGE_CACHE_LIMIT as u16).map(|width| (22, width)) {
            state.images.ready.insert(
                image,
                ReadyImage {
                    image: body_image(1),
                    drawn: true,
                },
            );
        }
        state.update(loaded(21, 40, Ok(body_image(1))));
        assert_eq!(ready_images(&state), [(21, 40), (22, 40)]);

        // 幅が変わった後は、まだ届いていない画像の代わりに出している前の大きさも残す。
        state.update(Msg::DetailBodyWidth { width: 60 });
        for id in 100..100 + BODY_IMAGE_CACHE_LIMIT as u64 {
            let image = ReadyImage {
                image: body_image(1),
                drawn: true,
            };
            state.images.ready.insert((id, 60), image);
        }
        state.update(loaded(22, 60, Ok(body_image(1))));
        assert_eq!(ready_images(&state), [(21, 40), (22, 60)]);
    }

    /// `content` の本文のコメント。
    fn comment_with(id: u64, content: &str) -> Comment {
        Comment {
            content: content.to_string(),
            ..comment(id)
        }
    }

    /// 送信中のコメントの要求に、最新のページ（降順）が届いたときの要求。
    fn receive_comments(state: &mut State, newest_first: Vec<Comment>) -> Vec<Effect> {
        let target = state.comments.pending.clone().unwrap().target;
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok(CommentPage {
                total: Some(newest_first.len() as u64),
                comments: newest_first,
            }),
        })
    }

    #[test]
    fn comment_images_are_requested_only_for_the_shown_comment_when_the_window_arrives_or_moves() {
        let request = |id: u64| ("AAA-1".to_string(), id, 40);
        let attachments = [21, 22, 23, 24]
            .map(|id| image_attachment(id, &format!("{id}.png"), 10))
            .to_vec();
        // 詳細が先に届く。課題の本文の画像を要求し、コメントが届いたら表示中（最新）のコメントの分だけを要求する。
        let (mut state, effects) = with_body_images("![a][21.png]", attachments);
        assert_eq!(image_requests(&effects), [request(21)]);
        let comments = vec![
            comment_with(4, "![b][22.png]\n![a][21.png]\n- ![d][24.png]"),
            comment(3),
            comment_with(2, "![a][21.png]\n![b][22.png]"),
            comment_with(1, "文の途中 ![c][23.png]"),
        ];
        // 課題の本文と同じ画像は要求中なので、もう要求しない。
        let effects = receive_comments(&mut state, comments);
        let in_list = ("AAA-1".to_string(), 24, 38);
        assert_eq!(image_requests(&effects), [request(22), in_list.clone()]);
        // 課題の本文の画像は失敗、コメントの画像は変換済み。
        state.update(loaded(21, 40, Err("壊れた画像".into())));
        state.update(loaded(22, 40, Ok(body_image(2))));
        state.update(loaded(24, 38, Ok(body_image(2))));
        state.update(key(KeyCode::Tab));
        // 画像のないコメントへ移っても、失敗した課題の本文の画像を取り直さない。
        assert_eq!(state.update(char_key('p')), []);
        // コメントが参照していれば取り直す。変換済みのものは要求しない。
        assert_eq!(image_requests(&state.update(char_key('p'))), [request(21)]);
        // 最古、最新へ移ったときも同じ。
        assert_eq!(image_requests(&state.update(char_key('P'))), [request(23)]);
        assert_eq!(image_requests(&state.update(char_key('N'))), []);
        // 詳細の取り直しと editor からの戻りは、課題の本文と表示中のコメントの両方を対象にする。
        for id in [21, 23] {
            state.update(loaded(id, 40, Err("壊れた画像".into())));
        }
        state.update(key(KeyCode::Tab));
        assert_eq!(
            image_requests(&refresh_and_reload(&mut state)),
            [request(21)]
        );
        assert_eq!(
            image_requests(&state.update(Msg::ConfigEditorClosed { result: Ok(()) })),
            [request(22), in_list]
        );
    }

    /// 変換済みの画像の (添付の id, 場所の幅)。
    fn ready_images(state: &State) -> Vec<(u64, u16)> {
        state.images.ready.keys().copied().collect()
    }

    #[test]
    fn the_same_image_in_places_of_different_widths_is_requested_one_width_at_a_time() {
        let request = |width: u16| ("AAA-1".to_string(), 21, width);
        let attachments = || vec![image_attachment(21, "a.png", 10)];
        // 本文は段落とリスト、コメントは表と段落（表は (40 - 4) / 1 桁）。要求は同時に 1 つなので、取得は 1 回で済む。
        let (mut state, effects) = with_body_images("![a][a.png]\n\n- ![a][a.png]", attachments());
        assert_eq!(image_requests(&effects), [request(40)]);
        let comments = vec![
            comment_with(2, "> ![a][a.png]"),
            comment_with(1, "| h |\n| - |\n| ![a][a.png] |\n\n![a][a.png]"),
        ];
        assert_eq!(receive_comments(&mut state, comments), []);
        // 届いたら、今の画面で要る残りの幅を続けて要求する（`> ` の 38 桁はリストと同じ組）。
        let effects = state.update(loaded(21, 40, Ok(body_image(2))));
        assert_eq!(image_requests(&effects), [request(38)]);
        assert_eq!(state.update(loaded(21, 38, Ok(body_image(2)))), []);
        assert_eq!(ready_images(&state), [(21, 38), (21, 40)]);
        // コメントを移ると足りない幅だけを要求し、課題の本文の画像は変わらない。
        state.update(key(KeyCode::Tab));
        assert_eq!(image_requests(&state.update(char_key('p'))), [request(36)]);
        assert_eq!(state.update(loaded(21, 36, Ok(body_image(2)))), []);
        assert_eq!(ready_images(&state), [(21, 36), (21, 38), (21, 40)]);
        // 描いた印は、描いた幅のものにだけ付く。
        state.update(Msg::BodyImagesDrawn {
            images: vec![(21, 36)],
        });
        let drawn: Vec<bool> = state.images.ready.values().map(|r| r.drawn).collect();
        assert_eq!(drawn, [true, false, false]);

        // 失敗したら、残りの幅を続けて要求しない（次の表示のきっかけで 1 回だけ取り直す）。
        let (mut state, _) = with_body_images("![a][a.png]\n\n- ![a][a.png]", attachments());
        assert_eq!(state.update(loaded(21, 40, Err("失敗".into()))), []);
        assert_eq!(
            image_requests(&refresh_and_reload(&mut state)),
            [request(40)]
        );
    }

    #[test]
    fn comment_images_are_requested_when_the_detail_arrives_after_the_comments() {
        let mut state = with_three_issues();
        state.images.enabled = true;
        state.update(Msg::DetailBodyWidth { width: 40 });
        let effects = state.update(key(KeyCode::Enter));
        let target = detail_target_of(&effects);
        // 添付は詳細の応答にあるので、コメントが先に届いても要求できない。
        let effects = receive_comments(&mut state, vec![comment_with(1, "![b][b.png]")]);
        assert_eq!(effects, []);
        let mut shown = detail("AAA-0");
        shown.description = "![a][a.png]".to_string();
        shown.attachments = vec![
            image_attachment(21, "a.png", 10),
            image_attachment(22, "b.png", 10),
        ];
        let effects = state.update(Msg::IssueDetailLoaded {
            target,
            result: Ok(shown),
        });
        assert_eq!(
            image_requests(&effects),
            [("AAA-0".to_string(), 21, 40), ("AAA-0".to_string(), 22, 40)]
        );
    }

    #[test]
    fn body_and_comment_images_with_decomposed_names_are_requested() {
        // 本文は分解形（NFD）、添付は合成形（NFC）の `が.png`・`ぎ.png`。
        let attachments = vec![
            image_attachment(21, "\u{304c}.png", 10),
            image_attachment(22, "\u{304e}.png", 10),
            image_attachment(23, "c.png", 10),
        ];
        let (mut state, effects) =
            with_body_images("![a][\u{304b}\u{3099}.png]\n![c][C.png]", attachments);
        assert_eq!(image_requests(&effects), [("AAA-1".to_string(), 21, 40)]);
        let comment = comment_with(1, "![b](\u{304d}\u{3099}.png)\n![c](C.png)");
        assert_eq!(
            image_requests(&receive_comments(&mut state, vec![comment])),
            [("AAA-1".to_string(), 22, 40)]
        );
    }

    fn paste(text: &str) -> Msg {
        Msg::Paste(text.to_string())
    }

    fn attachments(state: &State) -> &AttachmentField {
        &state.create.as_ref().unwrap().attachments
    }

    fn attached_names(state: &State) -> Vec<&str> {
        attachments(state)
            .files
            .iter()
            .map(|f| f.name.as_str())
            .collect()
    }

    fn local_file(name: &str) -> LocalFile {
        LocalFile {
            path: PathBuf::from(format!("/tmp/{name}")),
            name: name.to_string(),
            size: 10,
        }
    }

    /// 開いている入力欄の `Enter` で検査の要求を出し、その世代と入力を返す。
    fn check_path(state: &mut State) -> (u64, String) {
        let effects = state.update(key(KeyCode::Enter));
        let [Effect::CheckAttachments { generation, input }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        (*generation, input.clone())
    }

    /// 添付の項目で `names` のファイルを一度に加える。
    fn attach(state: &mut State, names: &[&str]) {
        go_to_field(state, CreateField::Attachments);
        state.update(char_key('a'));
        type_text(state, "x");
        let (generation, _) = check_path(state);
        state.update(Msg::AttachmentsChecked {
            generation,
            result: Ok(names.iter().map(|n| local_file(n)).collect()),
        });
        assert_eq!(state.create.as_ref().unwrap().error, None);
    }

    fn upload(name: &str, sent: &str) -> Upload {
        Upload {
            path: PathBuf::from(format!("/tmp/{name}")),
            name: sent.to_string(),
        }
    }

    fn write_body(state: &mut State, body: &str) {
        state.update(Msg::EditorClosed {
            result: Ok(body.to_string()),
        });
    }

    #[test]
    fn attachments_are_added_selected_and_removed() {
        let mut state = filled_create_form();
        attach(&mut state, &["a.txt", "b.txt"]);
        attach(&mut state, &["c.txt"]);
        assert_eq!(attached_names(&state), ["a.txt", "b.txt", "c.txt"]);
        // 加えた最後の行を選んでいる。端では回り込む。
        state.update(key(KeyCode::Down));
        state.update(char_key('d'));
        assert_eq!(attached_names(&state), ["b.txt", "c.txt"]);
        state.update(char_key('k'));
        state.update(char_key('d'));
        assert_eq!(attached_names(&state), ["b.txt"]);
        state.update(char_key('d'));
        state.update(char_key('d'));
        assert_eq!(attached_names(&state), [""; 0]);
    }

    #[test]
    fn the_path_input_keeps_every_key_until_it_is_added_or_canceled() {
        let mut state = filled_create_form();
        state.update(shifted('F'));
        assert_eq!(
            state.create.as_ref().unwrap().field,
            CreateField::Attachments
        );
        state.update(char_key('a'));
        // 空のまま、または入力中に、確認画面や別の項目へ移らない。
        assert!(state.update(key(KeyCode::Enter)).is_empty());
        assert!(state.create.as_ref().unwrap().error.is_some());
        type_text(&mut state, "~/adjk F");
        for code in [KeyCode::Tab, KeyCode::BackTab] {
            state.update(key(code));
        }
        let (generation, input) = check_path(&mut state);
        assert_eq!(input, "~/adjk F");
        // 検査中は、入力も移動も二重の検査も受け付けない。
        for k in [
            char_key('z'),
            key(KeyCode::Enter),
            key(KeyCode::Tab),
            paste("/tmp/late.txt"),
        ] {
            assert!(state.update(k).is_empty());
        }
        let form = state.create.as_ref().unwrap();
        assert_eq!(
            (form.field, &form.stage),
            (CreateField::Attachments, &CreateStage::Editing)
        );
        assert_eq!(form.attachments.path.as_ref().unwrap().value(), "~/adjk F");

        // Esc は入力だけをやめる。その後に届いた結果は、開き直した入力欄にも一覧にも影響しない。
        state.update(key(KeyCode::Esc));
        assert!(attachments(&state).path.is_none());
        state.update(char_key('a'));
        type_text(&mut state, "new");
        check_path(&mut state);
        state.update(Msg::AttachmentsChecked {
            generation,
            result: Ok(vec![local_file("old.txt")]),
        });
        assert_eq!(attached_names(&state), [""; 0]);
        assert_eq!(attachments(&state).path.as_ref().unwrap().value(), "new");
    }

    #[test]
    fn paste_goes_to_the_path_input_and_opens_it() {
        let mut state = open_add_comment_form();
        // 本文の項目では今までどおり無視する。
        state.update(paste("/tmp/x.txt"));
        assert!(attachments(&state).path.is_none());
        go_to_field(&mut state, CreateField::Attachments);
        state.update(paste("'/tmp/a b.txt'\n"));
        type_text(&mut state, "/tmp/");
        state.update(paste("c.txt"));
        assert_eq!(check_path(&mut state).1, "'/tmp/a b.txt' /tmp/c.txt");
    }

    #[test]
    fn nothing_is_added_and_the_input_stays_when_a_file_is_refused() {
        let mut state = filled_create_form();
        attach(&mut state, &["a.png"]);
        state.update(paste("/tmp/b.txt /tmp/A.PNG"));
        for (result, reason) in [
            (Err("入力エラー: ありません".to_string()), "ありません"),
            // 一覧の画像と名前が重なる画像。
            (
                Ok(vec![local_file("b.txt"), local_file("A.PNG")]),
                "同じ名前の画像",
            ),
        ] {
            let (generation, _) = check_path(&mut state);
            state.update(Msg::AttachmentsChecked { generation, result });
            assert_eq!(attached_names(&state), ["a.png"]);
            let form = state.create.as_ref().unwrap();
            assert!(form.error.as_ref().unwrap().contains(reason));
            assert_eq!(
                form.attachments.path.as_ref().unwrap().value(),
                "/tmp/b.txt /tmp/A.PNG"
            );
        }
    }

    #[test]
    fn create_sends_the_attachments_with_the_references_in_the_body() {
        let mut state = filled_create_form();
        write_body(&mut state, "![図][b.png]");
        attach(&mut state, &["a[1].png", "log.txt", "b.png"]);
        state.update(key(KeyCode::Enter));
        let effects = state.update(char_key('y'));
        let [
            Effect::CreateIssue {
                issue, attachments, ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        assert_eq!(issue.description, "![図][b.png]\n\n![image][a_1_.png]");
        assert_eq!(
            attachments,
            &[
                upload("a[1].png", "a_1_.png"),
                upload("log.txt", "log.txt"),
                upload("b.png", "b.png")
            ]
        );
    }

    #[test]
    fn update_sends_the_body_only_when_a_reference_is_added() {
        for (file, form) in [
            (
                upload("same.png", "same (1).png"),
                vec![("description", "本文\n\n![image][same (1).png]".to_string())],
            ),
            (upload("log.txt", "log.txt"), Vec::new()),
        ] {
            let mut state = open_update_form();
            let name = file.path.file_name().unwrap().to_str().unwrap().to_string();
            attach(&mut state, &[&name]);
            let Effect::UpdateIssue {
                form: sent,
                attachments,
                ..
            } = send_comment(&mut state)
            else {
                panic!();
            };
            assert_eq!((sent, attachments), (form, vec![file]));
        }
    }

    #[test]
    fn comment_attachments_choose_the_request_by_body_and_changes() {
        // 画像の記述だけの本文: コメントの追加。
        let mut state = open_add_comment_form();
        attach(&mut state, &["same.png"]);
        let Effect::AddComment {
            content,
            attachments,
            ..
        } = send_comment(&mut state)
        else {
            panic!();
        };
        assert_eq!(content, "![image][same (1).png]");
        assert_eq!(attachments, [upload("same.png", "same (1).png")]);

        // 変更つき: 課題の更新の 1 回で、本文は comment。
        let mut state = open_add_comment_form();
        write_body(&mut state, "コメント");
        go_to_field(&mut state, CreateField::Assignee);
        state.update(char_key(' '));
        attach(&mut state, &["a.png"]);
        let Effect::UpdateIssue {
            form, attachments, ..
        } = send_comment(&mut state)
        else {
            panic!();
        };
        assert_eq!(
            form,
            [
                ("comment", "コメント\n\n![image][a.png]".to_string()),
                ("assigneeId", String::new())
            ]
        );
        assert_eq!(attachments, [upload("a.png", "a.png")]);

        // 本文も変更も足す記述もない: 課題の更新で添付だけ。
        let mut state = open_add_comment_form();
        attach(&mut state, &["log.txt"]);
        let Effect::UpdateIssue {
            form, attachments, ..
        } = send_comment(&mut state)
        else {
            panic!();
        };
        assert_eq!(form, []);
        assert_eq!(attachments, [upload("log.txt", "log.txt")]);
    }

    #[test]
    fn backlog_notation_attaches_images_without_references() {
        let mut state = open_add_comment_form();
        state.create.as_mut().unwrap().attachments.markdown = false;
        attach(&mut state, &["a.png"]);
        assert_eq!(state.create.as_ref().unwrap().added_references(), [""; 0]);
        let Effect::UpdateIssue { form, .. } = send_comment(&mut state) else {
            panic!();
        };
        assert_eq!(form, []);
    }

    #[test]
    fn attachments_stay_after_a_not_performed_failure_and_ask_before_discarding() {
        let mut state = open_add_comment_form();
        attach(&mut state, &["log.txt"]);
        let Effect::UpdateIssue { generation, .. } = send_comment(&mut state) else {
            panic!();
        };
        let effects = state.update(Msg::IssueUpdated {
            generation,
            result: Err(WriteFailure {
                message: "通信エラー".to_string(),
                write: Write::NotPerformed,
            }),
        });
        assert!(effects.is_empty());
        assert_eq!(attached_names(&state), ["log.txt"]);
        state.update(key(KeyCode::Esc));
        assert_eq!(
            state.create.as_ref().unwrap().stage,
            CreateStage::Discarding
        );
        // 全部外せば、変更なしとして閉じる。
        state.update(char_key('n'));
        state.update(char_key('d'));
        state.update(key(KeyCode::Esc));
        assert!(state.create.is_none());
    }
}
