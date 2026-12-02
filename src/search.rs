//! 課題の検索: 指定の入力チェックと、課題一覧と課題数の同じ query の組み立て。

use crate::Error;
use crate::api::path_segment;

/// `--project all` と `--status all` の値。
const ALL: &str = "all";
/// 担当者の `self`。
pub const SELF_ASSIGNEE: &str = "self";

/// 利用者が指定した検索条件。名前と ID は混在のまま。`issue mine` では `assignees` が `["self"]`。
#[derive(Debug, Default)]
pub struct SearchInput {
    pub project: Option<String>,
    pub keyword: Option<String>,
    pub statuses: Vec<String>,
    pub status_ids: Vec<u64>,
    pub assignees: Vec<String>,
    pub assignee_ids: Vec<u64>,
    pub milestones: Vec<String>,
    pub milestone_ids: Vec<u64>,
}

impl SearchInput {
    pub fn is_all_projects(&self) -> bool {
        self.project.as_deref() == Some(ALL)
    }

    /// 状態の指定（`--status all` を含む）があるか。
    pub fn has_status(&self) -> bool {
        !self.statuses.is_empty() || !self.status_ids.is_empty()
    }

    /// `--status all` で状態の条件を解除したか。
    pub fn is_all_statuses(&self) -> bool {
        self.statuses.iter().any(|s| s == ALL)
    }

    /// 名前の解決が要る状態。`--status all` なら空。空なら状態の一覧を取得しない。
    pub fn status_names(&self) -> &[String] {
        if self.is_all_statuses() {
            &[]
        } else {
            &self.statuses
        }
    }

    /// 名前の解決が要る担当者（`self` を除く）。空ならユーザーの一覧を取得しない。
    pub fn assignee_names(&self) -> Vec<&String> {
        self.assignees
            .iter()
            .filter(|a| *a != SELF_ASSIGNEE)
            .collect()
    }

    /// 担当者に `self` があり、認証ユーザーの取得が要るか。
    pub fn has_self(&self) -> bool {
        self.assignees.iter().any(|a| a == SELF_ASSIGNEE)
    }

    /// 送信の前に入力エラーを検出する。設定と API には触れない。
    pub fn check(&self) -> Result<(), Error> {
        if self.project.as_deref() == Some("") {
            return Err(Error::input("--project の値が空です"));
        }
        if self.keyword.as_deref() == Some("") {
            return Err(Error::input("キーワードが空です"));
        }
        for (flag, values) in [
            ("--status", &self.statuses),
            ("--assignee", &self.assignees),
            ("--milestone", &self.milestones),
        ] {
            if values.iter().any(String::is_empty) {
                return Err(Error::input(format!("{flag} の値が空です")));
            }
        }
        if self.is_all_statuses() && (self.statuses.len() > 1 || !self.status_ids.is_empty()) {
            return Err(Error::input(
                "--status all は他の状態の指定（--status、--status-id）と同時に使えません",
            ));
        }
        if self.is_all_projects() {
            if self.keyword.is_none() && !self.has_self() {
                return Err(Error::input(
                    "--project all にはキーワードか担当者 self（--assignee self または issue mine）が必要です",
                ));
            }
            if self.has_status() {
                return Err(Error::input(
                    "--project all では状態（--status、--status-id）を指定できません",
                ));
            }
            if !self.milestones.is_empty() || !self.milestone_ids.is_empty() {
                return Err(Error::input(
                    "--project all ではマイルストーン（--milestone、--milestone-id）を指定できません",
                ));
            }
            if self.assignees.iter().any(|a| a != SELF_ASSIGNEE) || !self.assignee_ids.is_empty() {
                return Err(Error::input(
                    "--project all では self 以外の担当者（--assignee、--assignee-id）を指定できません",
                ));
            }
        }
        Ok(())
    }
}

/// ID に解決した検索条件。項目内は OR（同じキーの反復）、項目間は AND。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct IssueQuery {
    /// `None` は全参加プロジェクト（`projectId[]` を付けない）。
    pub project_id: Option<u64>,
    pub keyword: Option<String>,
    pub status_ids: Vec<u64>,
    pub assignee_ids: Vec<u64>,
    pub milestone_ids: Vec<u64>,
}

impl IssueQuery {
    /// `GET /issues/count` の query（`?` を含まない）。
    pub fn count_query(&self) -> String {
        let mut params: Vec<String> = Vec::new();
        let mut ids = |key: &str, values: &[u64]| {
            for v in values {
                params.push(format!("{key}%5B%5D={v}"));
            }
        };
        ids("projectId", self.project_id.as_slice());
        ids("statusId", &self.status_ids);
        ids("assigneeId", &self.assignee_ids);
        ids("milestoneId", &self.milestone_ids);
        if let Some(keyword) = &self.keyword {
            params.push(format!("keyword={}", path_segment(keyword)));
        }
        params.join("&")
    }

    /// `GET /issues` の query（`?` を含まない）。更新日時の降順で固定。
    pub fn list_query(&self, limit: u32, offset: u64) -> String {
        let mut query = self.count_query();
        if !query.is_empty() {
            query.push('&');
        }
        query.push_str(&format!(
            "sort=updated&order=desc&count={limit}&offset={offset}"
        ));
        query
    }
}
