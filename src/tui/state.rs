//! TUI の状態と、状態を更新する関数 `State::update`。
//! `update` は端末と通信に触れない。キー入力か通信の結果を受け取り、状態を変えて、実行する操作（`Effect`）を返す。

use std::collections::BTreeMap;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use serde_json::Value;
pub use similar::ChangeTag;
use tui_input::Input;
use tui_input::backend::crossterm::EventHandler;

use crate::search::IssueQuery;

/// 課題一覧の1ページの件数（`bl-cli issue list` の既定と同じ）。
pub const PAGE_SIZE: u32 = 20;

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueRow {
    pub key: String,
    /// 課題のプロジェクトの ID。全プロジェクトの検索では課題ごとに違いうる。
    pub project_id: u64,
    pub status: String,
    pub assignee: String,
    /// API の値のまま。
    pub updated: String,
    pub summary: String,
}

/// 課題一覧の取得に使う、ID に解決したプロジェクトと状態の条件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub project: Project,
    pub status_ids: Vec<u64>,
}

/// 課題一覧の検索条件。項目内は OR、項目間は AND。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchConditions {
    pub keyword: String,
    pub status_ids: Vec<u64>,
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

    /// `project_id` は課題一覧を開いたプロジェクト。横断では使わない。
    fn query(&self, project_id: u64) -> IssueQuery {
        let keyword = self.keyword().map(str::to_string);
        if self.all_projects {
            return IssueQuery {
                keyword,
                assignee_ids: self.myself.into_iter().collect(),
                ..IssueQuery::default()
            };
        }
        IssueQuery {
            project_id: Some(project_id),
            keyword,
            status_ids: self.status_ids.clone(),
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

/// 検索のダイアログの項目。`Tab` でこの順に移る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchField {
    Keyword,
    Status,
    Assignee,
    Milestone,
    AllProjects,
}

const SEARCH_FIELDS: [SearchField; 5] = [
    SearchField::Keyword,
    SearchField::Status,
    SearchField::Assignee,
    SearchField::Milestone,
    SearchField::AllProjects,
];

/// 検索のダイアログ。実行するまで課題一覧の条件は変えない。
#[derive(Debug)]
pub struct SearchDialog {
    pub keyword: Input,
    /// 編集中の条件。キーワードは `keyword` にある。
    pub draft: SearchConditions,
    pub field: SearchField,
    /// 状態、担当者（先頭は「自分」）、マイルストーンの候補の選択位置。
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
            SearchField::Status => Some((0, candidates.statuses.len())),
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

    fn move_cursor(&mut self, delta: isize) {
        if let Some((list, len)) = self.list().filter(|(_, len)| *len > 0) {
            let cursor = &mut self.cursors[list];
            *cursor = cursor.saturating_add_signed(delta).min(len - 1);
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
            SearchField::Status => (
                &mut draft.status_ids,
                candidates.statuses.get(self.cursors[0]),
            ),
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

/// `GET /issues/:key` から得た、課題の詳細。日時は API の値のまま。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueDetail {
    pub key: String,
    pub summary: String,
    pub issue_type: String,
    pub status: String,
    pub priority: String,
    pub assignee: String,
    pub created_user: String,
    pub created: String,
    pub updated: String,
    pub description: String,
}

/// 課題の詳細の要求の対象。`generation` は要求のたびに新しくなる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailTarget {
    pub generation: u64,
    pub key: String,
}

/// 課題の詳細のパネル。課題一覧で選択中の課題の詳細を出す。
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
}

impl CommentWindow {
    pub fn current(&self) -> Option<&Comment> {
        self.comments.get(self.index)
    }
}

/// 送信中のコメントの要求。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentsPending {
    pub target: CommentsTarget,
    pub fetch: CommentFetch,
}

/// コメントのパネル。課題一覧で選択中の課題のコメントを、1件ずつ出す。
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
    fn apply(&mut self, pending: CommentsPending, mut page: Vec<Comment>) {
        let reached_end = page.len() < COMMENTS_PAGE_SIZE as usize;
        let key = pending.target.key;
        let window = match (pending.fetch, self.shown.take()) {
            (CommentFetch::OlderThan(_), Some(mut window)) if window.key == key => {
                page.reverse();
                let added = page.len();
                page.append(&mut window.comments);
                window.comments = page;
                window.has_oldest = reached_end;
                // 窓の最古から、ひとつ古いコメントへ移る。
                window.index = added.saturating_sub(1);
                window
            }
            (CommentFetch::NewerThan(_), Some(mut window)) if window.key == key => {
                let last = window.comments.len();
                window.comments.append(&mut page);
                window.has_newest = reached_end;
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
    /// コメントの1ページ。API の順（要求の `order`）のまま。
    CommentsLoaded {
        target: CommentsTarget,
        result: Result<Vec<Comment>, String>,
    },
    /// ブラウザで開く操作の結果。
    BrowserOpened {
        result: Result<(), String>,
    },
    /// 描画で分かった、詳細のパネルのスクロールの上限。
    DetailScrollLimit {
        max: u16,
    },
    /// 描画で分かった、コメントのパネルのスクロールの上限。
    CommentsScrollLimit {
        max: u16,
    },
    SearchCandidatesLoaded {
        generation: u64,
        result: Result<Candidates, String>,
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
    /// 課題のコメントの1ページ（`COMMENTS_PAGE_SIZE` 件）。
    FetchComments {
        target: CommentsTarget,
        fetch: CommentFetch,
    },
    /// 課題をブラウザで開く。通信ではないが、終了を待つので thread で行う。
    OpenInBrowser { key: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Projects,
    Issues,
    Detail,
    Comments,
}

/// 取得した1ページと、その中の選択位置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub issues: Vec<IssueRow>,
    pub selected: usize,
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
        Some(self.conditions.query(resolved.project.id))
    }
}

#[derive(Debug)]
pub struct State {
    pub space_name: Option<String>,
    pub projects: Vec<Project>,
    pub project_cursor: usize,
    pub projects_pending: Option<u64>,
    pub focus: Focus,
    pub issue_list: Option<IssueList>,
    pub detail: DetailPanel,
    pub comments: CommentsPanel,
    /// 開いている検索のダイアログ。開いている間、キーはダイアログが受け取る。
    pub search: Option<SearchDialog>,
    /// 作業ディレクトリの設定 `issue.list.status`。
    status_names: Vec<String>,
    pub error: Option<String>,
    pub quit: bool,
    next_generation: u64,
}

impl State {
    /// 起動時の状態と、最初に実行する通信。`project` があれば、そのプロジェクトを選択済みにして課題一覧を取得する。
    pub fn new(project: Option<String>, status_names: Vec<String>) -> (State, Vec<Effect>) {
        let mut state = State {
            space_name: None,
            projects: Vec::new(),
            project_cursor: 0,
            projects_pending: None,
            focus: Focus::Projects,
            issue_list: None,
            detail: DetailPanel::default(),
            comments: CommentsPanel::default(),
            search: None,
            status_names,
            error: None,
            quit: false,
            next_generation: 0,
        };
        let mut effects = vec![state.fetch_projects()];
        if let Some(project) = project {
            effects.push(state.open_project(project));
        }
        (state, effects)
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Key(key) => self.on_key(key),
            Msg::ProjectsLoaded { generation, result } => {
                if self.projects_pending != Some(generation) {
                    return Vec::new();
                }
                self.projects_pending = None;
                match result {
                    Ok((space_name, projects)) => {
                        self.error = None;
                        self.space_name = Some(space_name);
                        self.projects = projects;
                        self.project_cursor = self.opened_project_index().unwrap_or(
                            self.project_cursor
                                .min(self.projects.len().saturating_sub(1)),
                        );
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
                        list.conditions = SearchConditions {
                            status_ids: resolved.status_ids.clone(),
                            ..SearchConditions::default()
                        };
                        let effect = Effect::FetchIssues {
                            target: pending.target,
                            query: list.conditions.query(resolved.project.id),
                            with_count: true,
                        };
                        list.resolved = Some(resolved);
                        if let Some(index) = self.opened_project_index() {
                            self.project_cursor = index;
                        }
                        vec![effect]
                    }
                    Err(message) => {
                        list.pending = None;
                        self.error = Some(message);
                        Vec::new()
                    }
                }
            }
            Msg::IssuesLoaded { target, result } => {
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
                        list.pages.insert(
                            target.page,
                            Page {
                                issues: page.issues,
                                selected: 0,
                            },
                        );
                        list.page = target.page;
                        return self.sync_selected_issue();
                    }
                    Err(message) => self.error = Some(message),
                }
                Vec::new()
            }
            Msg::IssueDetailLoaded { target, result } => {
                // 要求の対象が送信中のものと違えば、古い応答として捨てる。
                if self.detail.pending.as_ref() != Some(&target) {
                    return Vec::new();
                }
                self.detail.pending = None;
                match result {
                    Ok(detail) => self.detail.shown = Some(detail),
                    // 失敗なら元の表示を保つ。
                    Err(message) => self.error = Some(message),
                }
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
                    Ok(page) => self.comments.apply(pending, page),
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
            Msg::DetailScrollLimit { max } => {
                self.detail.max_scroll = max;
                self.detail.scroll = self.detail.scroll.min(max);
                Vec::new()
            }
            Msg::CommentsScrollLimit { max } => {
                self.comments.max_scroll = max;
                self.comments.scroll = self.comments.scroll.min(max);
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
        }
    }

    fn on_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        if control && key.code == KeyCode::Char('c') {
            self.quit = true;
            return Vec::new();
        }
        if self.search.is_some() {
            return self.on_search_key(key);
        }
        if control {
            return Vec::new();
        }
        match key.code {
            KeyCode::Char('q') => {
                self.quit = true;
                Vec::new()
            }
            KeyCode::Char('r') => match self.focus {
                Focus::Projects => vec![self.fetch_projects()],
                Focus::Issues => self.refresh_issues(),
                Focus::Detail => self.refresh_detail(),
                Focus::Comments => self.refresh_comments(),
            },
            KeyCode::Tab => {
                if self.issue_list.is_some() {
                    self.focus = match self.focus {
                        Focus::Projects => Focus::Issues,
                        Focus::Issues => Focus::Detail,
                        Focus::Detail => Focus::Comments,
                        Focus::Comments => Focus::Projects,
                    };
                }
                Vec::new()
            }
            KeyCode::BackTab => {
                if self.issue_list.is_some() {
                    self.focus = match self.focus {
                        Focus::Projects => Focus::Comments,
                        Focus::Issues => Focus::Projects,
                        Focus::Detail => Focus::Issues,
                        Focus::Comments => Focus::Detail,
                    };
                }
                Vec::new()
            }
            KeyCode::Esc => {
                self.focus = Focus::Projects;
                Vec::new()
            }
            KeyCode::Down | KeyCode::Char('j') => self.move_cursor(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_cursor(-1),
            KeyCode::PageDown if matches!(self.focus, Focus::Detail | Focus::Comments) => {
                self.move_cursor(DETAIL_PAGE_LINES)
            }
            KeyCode::PageUp if matches!(self.focus, Focus::Detail | Focus::Comments) => {
                self.move_cursor(-DETAIL_PAGE_LINES)
            }
            KeyCode::Char('/') => self.open_search(),
            KeyCode::Char('o') if self.focus != Focus::Projects => {
                match self.selected_issue_key() {
                    Some(key) => vec![Effect::OpenInBrowser {
                        key: key.to_string(),
                    }],
                    None => Vec::new(),
                }
            }
            KeyCode::Enter if self.focus == Focus::Projects => {
                let Some(project) = self.projects.get(self.project_cursor) else {
                    return Vec::new();
                };
                let project = project.clone();
                self.focus = Focus::Issues;
                if self.opened_project_index() == Some(self.project_cursor) {
                    return Vec::new();
                }
                vec![self.open_project(project.key)]
            }
            KeyCode::Right | KeyCode::Char('n') if self.focus == Focus::Issues => {
                self.go_to_page(1)
            }
            KeyCode::Left | KeyCode::Char('p') if self.focus == Focus::Issues => {
                self.go_to_page(-1)
            }
            KeyCode::Left | KeyCode::Char('p') if self.focus == Focus::Comments => {
                self.go_to_older_comment()
            }
            KeyCode::Right | KeyCode::Char('n') if self.focus == Focus::Comments => {
                self.go_to_newer_comment()
            }
            KeyCode::Home | KeyCode::Char('g') if self.focus == Focus::Comments => {
                self.go_to_oldest_comment()
            }
            KeyCode::End | KeyCode::Char('G') if self.focus == Focus::Comments => {
                self.go_to_newest_comment()
            }
            _ => Vec::new(),
        }
    }

    /// 検索のダイアログのキー。キーワードの項目では、文字のキーはすべて入力になる。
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
            KeyCode::Char(' ') => dialog.toggle(),
            _ => {}
        }
        Vec::new()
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
        let query = conditions.query(resolved.project.id);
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
        let mut effects = vec![Effect::FetchIssues {
            target,
            query,
            with_count: true,
        }];
        // 選択中の課題がなくなるので、詳細とコメントを空にする。
        effects.extend(self.sync_selected_issue());
        effects
    }

    /// フォーカスのあるパネルの選択を動かす。詳細のパネルでは本文をスクロールする。
    fn move_cursor(&mut self, delta: isize) -> Vec<Effect> {
        let (cursor, len) = match self.focus {
            Focus::Projects => (&mut self.project_cursor, self.projects.len()),
            Focus::Issues => {
                let Some(page) = self
                    .issue_list
                    .as_mut()
                    .and_then(|l| l.pages.get_mut(&l.page))
                else {
                    return Vec::new();
                };
                let len = page.issues.len();
                (&mut page.selected, len)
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
        if self.focus == Focus::Issues {
            self.sync_selected_issue()
        } else {
            Vec::new()
        }
    }

    /// 課題一覧で選択中の課題のキー。
    fn selected_issue_key(&self) -> Option<&str> {
        let page = self.issue_list.as_ref()?.current()?;
        page.issues.get(page.selected).map(|i| i.key.as_str())
    }

    /// 詳細とコメントのパネルを、課題一覧で選択中の課題に合わせる。
    fn sync_selected_issue(&mut self) -> Vec<Effect> {
        let mut effects = self.sync_detail();
        effects.extend(self.sync_comments());
        effects
    }

    /// コメントのパネルを、選択中の課題に合わせる。別の課題なら表示を消して、最新のページを取得する。
    fn sync_comments(&mut self) -> Option<Effect> {
        let Some(key) = self.selected_issue_key().map(str::to_string) else {
            self.comments = CommentsPanel::default();
            return None;
        };
        let current = match &self.comments.pending {
            Some(pending) => Some(&pending.target.key),
            None => self.comments.shown.as_ref().map(|w| &w.key),
        };
        if current == Some(&key) {
            return None;
        }
        self.comments = CommentsPanel::default();
        Some(self.fetch_comments(key, CommentFetch::Newest))
    }

    fn fetch_comments(&mut self, key: String, fetch: CommentFetch) -> Effect {
        let target = CommentsTarget {
            generation: self.generation(),
            key,
        };
        self.comments.pending = Some(CommentsPending {
            target: target.clone(),
            fetch,
        });
        Effect::FetchComments { target, fetch }
    }

    /// 詳細のパネルを、課題一覧で選択中の課題に合わせる。別の課題なら表示を消して取得する。
    fn sync_detail(&mut self) -> Vec<Effect> {
        let Some(key) = self.selected_issue_key().map(str::to_string) else {
            self.detail = DetailPanel::default();
            return Vec::new();
        };
        let current = match &self.detail.pending {
            Some(pending) => Some(&pending.key),
            None => self.detail.shown.as_ref().map(|d| &d.key),
        };
        if current == Some(&key) {
            return Vec::new();
        }
        self.detail = DetailPanel::default();
        vec![self.fetch_detail(key)]
    }

    /// コメントの最新のページを取得し直して、窓を置き換える。失敗したら表示中の窓と表示位置を保つ。
    fn refresh_comments(&mut self) -> Vec<Effect> {
        let Some(key) = self.selected_issue_key().map(str::to_string) else {
            return Vec::new();
        };
        self.error = None;
        vec![self.fetch_comments(key, CommentFetch::Newest)]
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
        Vec::new()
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
        vec![self.fetch_comments(key, CommentFetch::OlderThan(oldest))]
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
        vec![self.fetch_comments(key, CommentFetch::NewerThan(newest))]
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
        vec![self.fetch_comments(key, CommentFetch::Oldest)]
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
        vec![self.fetch_comments(key, CommentFetch::Newest)]
    }

    /// 詳細を取得し直す。失敗したら表示中の詳細を保つ。
    fn refresh_detail(&mut self) -> Vec<Effect> {
        let Some(key) = self.selected_issue_key().map(str::to_string) else {
            return Vec::new();
        };
        self.error = None;
        vec![self.fetch_detail(key)]
    }

    fn fetch_detail(&mut self, key: String) -> Effect {
        let target = DetailTarget {
            generation: self.generation(),
            key,
        };
        self.detail.pending = Some(target.clone());
        Effect::FetchIssueDetail { target }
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
    fn open_project(&mut self, project: String) -> Effect {
        let generation = self.generation();
        self.error = None;
        self.focus = Focus::Issues;
        self.detail = DetailPanel::default();
        self.comments = CommentsPanel::default();
        self.issue_list = Some(IssueList {
            project: project.clone(),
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
            let project = list.project.clone();
            return vec![self.open_project(project)];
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

    fn go_to_page(&mut self, delta: i64) -> Vec<Effect> {
        let Some(list) = self.issue_list.as_mut() else {
            return Vec::new();
        };
        let Some(query) = list.query() else {
            return Vec::new();
        };
        if list.pending.is_some() {
            return Vec::new();
        }
        let Some(page) = list.page.checked_add_signed(delta) else {
            return Vec::new();
        };
        if list.page_count().is_some_and(|count| page >= count) {
            return Vec::new();
        }
        self.error = None;
        // 訪問済みのページは取得し直さず、選択位置ごと戻る。
        if list.pages.contains_key(&page) {
            list.page = page;
            return self.sync_selected_issue();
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

    /// 課題一覧を出しているプロジェクトの、プロジェクト一覧での位置。
    fn opened_project_index(&self) -> Option<usize> {
        let list = self.issue_list.as_ref()?;
        self.projects.iter().position(|p| match &list.resolved {
            Some(r) => p.id == r.project.id,
            None => p.key == list.project || p.id.to_string() == list.project,
        })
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

/// `GET /issues/:key` の応答から、課題の詳細を得る。値がない項目（担当者、本文など）は空文字にする。
pub fn parse_issue_detail(issue: &Value) -> Option<IssueDetail> {
    issue.as_object()?;
    Some(IssueDetail {
        key: text(issue, "issueKey"),
        summary: text(issue, "summary"),
        issue_type: name(issue, "issueType"),
        status: name(issue, "status"),
        priority: name(issue, "priority"),
        assignee: name(issue, "assignee"),
        created_user: name(issue, "createdUser"),
        created: text(issue, "created"),
        updated: text(issue, "updated"),
        description: text(issue, "description"),
    })
}

/// `GET /issues` の応答から、課題一覧の行を得る。
pub fn parse_issues(value: &Value) -> Option<Vec<IssueRow>> {
    value
        .as_array()?
        .iter()
        .map(|issue| {
            issue.as_object()?;
            Some(IssueRow {
                key: text(issue, "issueKey"),
                project_id: issue.get("projectId")?.as_u64()?,
                status: name(issue, "status"),
                assignee: name(issue, "assignee"),
                updated: text(issue, "updated"),
                summary: text(issue, "summary"),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> Msg {
        Msg::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn project(id: u64, key: &str) -> Project {
        Project {
            id,
            key: key.to_string(),
            name: format!("{key} の名前"),
            markdown: true,
        }
    }

    fn rows(prefix: &str, n: usize) -> Vec<IssueRow> {
        (0..n)
            .map(|i| IssueRow {
                key: format!("{prefix}-{i}"),
                project_id: 1,
                status: "未対応".to_string(),
                assignee: String::new(),
                updated: "2026-12-01T00:00:00Z".to_string(),
                summary: format!("件名 {i}"),
            })
            .collect()
    }

    /// 起動してプロジェクト一覧が届いた状態。
    fn started() -> State {
        let (mut state, effects) = State::new(None, Vec::new());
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

    /// 選択中のプロジェクトを Enter で開き、名前の解決の結果を返して、課題一覧の要求を得る。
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
        let effects = state.update(Msg::ProjectResolved {
            generation: *generation,
            result: Ok(Resolved {
                project: resolved,
                status_ids: Vec::new(),
            }),
        });
        let [effect] = effects.as_slice() else {
            panic!("{effects:?}");
        };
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

        // 応答が届く前に、別のプロジェクトへ切り替える。
        state.update(key(KeyCode::Esc));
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

    /// 課題一覧の取得を含むか。選択の課題が変わると詳細の取得は出るので、それとは分けて見る。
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
                issues: rows("P0", 20),
                total: Some(25),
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
    fn failed_refresh_keeps_shown_page_and_successful_refresh_discards_kept_pages() {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("P0", 20),
                total: Some(25),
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
                issues: rows("R0", 20),
                total: Some(25),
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

        // 名前の解決の結果が届く前に、別のプロジェクトへ切り替える。
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Down));
        let new = resolve_generation(&mut state);

        // 旧プロジェクトの解決結果が後から届いても、課題一覧を要求しない。
        let effects = state.update(Msg::ProjectResolved {
            generation: old,
            result: Ok(Resolved {
                project: project(1, "AAA"),
                status_ids: Vec::new(),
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
            }),
        });
        assert!(
            matches!(effects.as_slice(), [Effect::FetchIssues { .. }]),
            "{effects:?}"
        );
    }

    fn detail(key: &str) -> IssueDetail {
        IssueDetail {
            key: key.to_string(),
            summary: format!("{key} の件名"),
            issue_type: "タスク".to_string(),
            status: "未対応".to_string(),
            priority: "中".to_string(),
            assignee: String::new(),
            created_user: "作成者".to_string(),
            created: "2026-12-01T00:00:00Z".to_string(),
            updated: "2026-12-01T00:00:00Z".to_string(),
            description: format!("{key} の本文"),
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

    #[test]
    fn detail_response_for_previous_issue_is_discarded_after_moving_selection() {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        // 課題一覧が届くと、選択中の先頭の課題の詳細を要求する。
        let effects = state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        let old = detail_target_of(&effects);
        assert_eq!(old.key, "AAA-0");

        // 応答が届く前に、別の課題へ選択を移す。
        let effects = state.update(key(KeyCode::Down));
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

    #[test]
    fn failed_detail_refresh_keeps_shown_detail() {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        let effects = state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        state.update(Msg::IssueDetailLoaded {
            target: detail_target_of(&effects),
            result: Ok(detail("AAA-0")),
        });

        // 詳細のパネルへ移り、r で取得し直す。失敗したら元の詳細を保ち、エラーを出す。
        state.update(key(KeyCode::Tab));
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
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        state.update(Msg::DetailScrollLimit { max: 12 });
        state.update(key(KeyCode::Tab));
        state.update(key(KeyCode::Down));
        assert_eq!(state.detail.scroll, 1);
        state.update(key(KeyCode::PageDown));
        state.update(key(KeyCode::PageDown));
        assert_eq!(state.detail.scroll, 12);
        state.update(key(KeyCode::PageUp));
        assert_eq!(state.detail.scroll, 2);

        // 課題一覧で別の課題を選ぶと、本文の先頭から出す。
        state.update(key(KeyCode::BackTab));
        assert_eq!(state.focus, Focus::Issues);
        state.update(key(KeyCode::Down));
        assert_eq!(state.detail.scroll, 0);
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

    /// 要求の一覧から、コメントの要求の対象と取り方を得る。
    fn comments_request_of(effects: &[Effect]) -> (CommentsTarget, CommentFetch) {
        let mut found = effects.iter().filter_map(|e| match e {
            Effect::FetchComments { target, fetch } => Some((target.clone(), *fetch)),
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
            created: "2026-12-01T00:00:00Z".to_string(),
            content: format!("コメント {id}"),
            changes: Vec::new(),
        }
    }

    fn shown_comments_key(state: &State) -> Option<String> {
        state.comments.shown.as_ref().map(|w| w.key.clone())
    }

    #[test]
    fn comments_response_for_previous_issue_is_discarded_after_moving_selection() {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        // 課題一覧が届くと、選択中の先頭の課題のコメントも要求する。
        let effects = state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        let (old, _) = comments_request_of(&effects);
        assert_eq!(old.key, "AAA-0");

        // 応答が届く前に、別の課題へ選択を移す。
        let effects = state.update(key(KeyCode::Down));
        let (new, _) = comments_request_of(&effects);
        assert_eq!(new.key, "AAA-1");

        // 前の課題の応答が後から届いても、表示に反映しない。
        state.update(Msg::CommentsLoaded {
            target: old,
            result: Ok(vec![comment(2), comment(1)]),
        });
        assert_eq!(shown_comments_key(&state), None);

        // 選択中の課題の応答は反映する。
        state.update(Msg::CommentsLoaded {
            target: new,
            result: Ok(vec![comment(5)]),
        });
        assert_eq!(shown_comments_key(&state), Some("AAA-1".to_string()));
    }

    /// 課題一覧が届き、先頭の課題のコメントの最新のページ（ID `first..=last` の降順）が届いて、
    /// コメントのパネルにフォーカスがある状態。
    fn with_newest_comments(first: u64, last: u64) -> State {
        let mut state = started();
        let target = target_of(&open_selected(&mut state));
        let effects = state.update(Msg::IssuesLoaded {
            target,
            result: Ok(IssuePage {
                issues: rows("AAA", 3),
                total: Some(3),
            }),
        });
        let (target, fetch) = comments_request_of(&effects);
        assert_eq!(fetch, CommentFetch::Newest);
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok((first..=last).rev().map(comment).collect()),
        });
        // 課題一覧 → 詳細 → コメント。
        state.update(key(KeyCode::Tab));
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
        assert_eq!(state.update(key(KeyCode::Home)), Vec::new());

        // 要求より少なければ最古に達している。窓の前に続け、ひとつ古いコメントを出す。
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok((1..=10).rev().map(comment).collect()),
        });
        assert_eq!(shown_comment_id(&state), Some(10));
        let window = state.comments.shown.as_ref().unwrap();
        assert_eq!(
            window.comments.iter().map(|c| c.id).collect::<Vec<_>>(),
            (1..=30).collect::<Vec<_>>()
        );
        assert!(window.has_oldest);

        // 最古が窓にあれば、取得せずに移る。それより古い方へは進まない。
        assert_eq!(state.update(key(KeyCode::Home)), Vec::new());
        assert_eq!(shown_comment_id(&state), Some(1));
        assert_eq!(state.update(key(KeyCode::Left)), Vec::new());
        assert_eq!(state.update(key(KeyCode::End)), Vec::new());
        assert_eq!(shown_comment_id(&state), Some(30));
    }

    #[test]
    fn jumping_to_oldest_outside_window_fetches_only_the_oldest_page() {
        let mut state = with_newest_comments(101, 120);

        // 最古が窓にない: 全件をたどらず、昇順の先頭の1ページだけを取得する。
        let (target, fetch) = comments_request_of(&state.update(key(KeyCode::Home)));
        assert_eq!(fetch, CommentFetch::Oldest);
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok((1..=20).map(comment).collect()),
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
            result: Ok((21..=24).map(comment).collect()),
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
            result: Ok((1..=6).rev().map(comment).collect()),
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
        let mut state = started();

        // プロジェクト一覧の再取得が失敗したら、エラーを出す。
        let effects = state.update(key(KeyCode::Char('r')));
        let [Effect::FetchProjects { generation }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::ProjectsLoaded {
            generation: *generation,
            result: Err("Backlog がエラーを返しました（HTTP 429）".to_string()),
        });
        assert!(state.error.as_deref().unwrap().contains("429"));

        // 再取得が成功したら、エラーを消す。
        let effects = state.update(key(KeyCode::Char('r')));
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

    /// 課題一覧（1ページ目、25件中20件）が届いた状態。
    fn with_issue_list() -> State {
        let mut state = started();
        let first = target_of(&open_selected(&mut state));
        state.update(Msg::IssuesLoaded {
            target: first,
            result: Ok(IssuePage {
                issues: rows("P0", 20),
                total: Some(25),
            }),
        });
        state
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
        // 状態: 1番目と3番目（OR）。
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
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
    fn all_projects_search_uses_only_keyword_and_myself() {
        let mut state = with_issue_list();
        open_search_with_candidates(&mut state);
        type_text(&mut state, "word");
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        state.update(key(KeyCode::Down));
        state.update(key(KeyCode::Down));
        state.update(char_key(' '));
        state.update(key(KeyCode::Tab));
        state.update(char_key(' '));
        // 全プロジェクト（Shift+Tab でキーワードの前から回り込む）。
        state.update(key(KeyCode::BackTab));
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
        let (mut state, _) = State::new(None, vec!["未対応".to_string()]);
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
        state.update(key(KeyCode::BackTab));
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
        state.update(key(KeyCode::BackTab));
        state.update(key(KeyCode::BackTab));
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
                issues: rows("OLD", 20),
                total: Some(25),
            }),
        });
        assert_eq!(shown_keys(&state), Vec::<String>::new());

        state.update(Msg::IssuesLoaded {
            target: new_first,
            result: Ok(IssuePage {
                issues: rows("N0", 20),
                total: Some(30),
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
        state.update(char_key('q'));
        assert!(!state.quit);

        // Esc で取り消し、条件は変えない。
        assert_eq!(state.update(key(KeyCode::Esc)), Vec::new());
        assert!(state.search.is_none());
        let list = state.issue_list.as_ref().unwrap();
        assert_eq!(list.conditions, SearchConditions::default());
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
        state.update(key(KeyCode::Esc));
        state.update(key(KeyCode::Down));
        let (_, query, _) = query_of(&[open_selected(&mut state)]);
        assert_eq!(
            query,
            IssueQuery {
                project_id: Some(2),
                ..IssueQuery::default()
            }
        );
        assert_eq!(
            state.issue_list.as_ref().unwrap().conditions,
            SearchConditions::default()
        );
    }
}
