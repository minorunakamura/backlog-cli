//! 状態の描画。他人が書いた文字列は `sanitize` を通してから出す。

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, Borders, Cell, Clear, HighlightSpacing, List, ListItem, ListState, Paragraph, Row,
    Table, TableState, Wrap,
};
use ratatui_image::sliced::{SignedPosition, SlicedImage};
use time::OffsetDateTime;
use time::UtcOffset;
use time::format_description::well_known::Rfc3339;
use unicode_normalization::UnicodeNormalization;

use super::markdown::{BodyTextImage, DONE_TEXT, ImagePosition, check_span, markdown_text};
use super::state::{
    Attachment, AttachmentDelete, AttachmentDeleteStage, BodyLink, Candidate, ChangeTag,
    ChecklistPopup, ChecklistStage, Comment, CommentChange, CreateCandidates, CreateField,
    CreateForm, CreateResult, CreateStage, DONE_STATUS_ID, Fetched, Focus, FormTarget, HelpPopup,
    IssueDetail, IssueRelations, IssueRow, LinkPopup, LinkTab, LinkTarget, ListColumns, NewIssue,
    Project, ReadyImage, RelatedChange, RelatedEdit, RelatedStage, RelationRow, SearchDialog,
    SearchField, State, child_issue_progress, help_keys,
};
use crate::sanitize::sanitize;
use tui_input::Input;

/// これより小さい端末では、案内だけを出す。高さは、ヘッダー、課題一覧（罫線、見出し、20 行）、フッターが入る大きさ。
pub const MIN_WIDTH: u16 = 100;
pub const MIN_HEIGHT: u16 = 25;

/// 本文のタブを置き換える空白。端末へ出すときにタブは消えるため。
pub(super) const TAB: &str = "    ";

/// 描画で分かった、スクロールの上限と課題一覧に見えている行数と幅、詳細の本文の幅と描いた画像。
/// `Msg::DetailScrollLimit`、`Msg::CommentsScrollLimit`、`Msg::IssueListRows`、`Msg::IssueListWidth`、
/// `Msg::DetailBodyWidth`、`Msg::BodyImagesDrawn` で状態へ戻す。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ScrollLimits {
    pub detail: u16,
    pub comments: u16,
    pub issue_rows: u16,
    pub issue_width: u16,
    pub detail_width: u16,
    /// 描いた（見える位置にあった）本文の画像（`BodyImages::ready` のキー）。
    pub drawn_images: Vec<(u64, u16)>,
}

/// `color` が偽（`NO_COLOR`）なら色を使わない。
pub fn draw(frame: &mut Frame, state: &State, color: bool) -> ScrollLimits {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        draw_too_small(frame, area);
        // 本文を出していないので、今の位置から動かさない。
        return ScrollLimits {
            detail: state.detail.scroll,
            comments: state.comments.scroll,
            issue_rows: state.issue_list_rows,
            issue_width: state.issue_list_width,
            detail_width: state.images.width,
            drawn_images: Vec::new(),
        };
    }
    let style = Styles::new(color);
    let [title, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    draw_header(frame, state, title);
    // 詳細の画面は詳細とコメントを上下に置く。コメントにフォーカスがあれば 2:1（本文の 1/3）、
    // なければ 5:1（その半分）。課題一覧の画面は一覧が本文の領域を全部使う。詳細の画面から開いた
    // プロジェクトのポップアップの下には詳細の画面を描き、比は開く前のフォーカスで決める。
    let limits = if state.detail_screen_shown() {
        let comments_focused = state.projects_return.unwrap_or(state.focus) == Focus::Comments;
        let detail_share = if comments_focused { 2 } else { 5 };
        let [detail, comments] =
            Layout::vertical([Constraint::Fill(detail_share), Constraint::Fill(1)]).areas(body);
        // 2 つのパネルの本文の幅は同じ。状態の幅は描画の後に変わるので、今の画面の幅で選ぶ。
        let images = shown_images(state, Block::bordered().inner(body).width);
        let (detail, detail_width, mut drawn_images) =
            draw_detail(frame, state, detail, &style, color, &images);
        let (comments, comment_images) =
            draw_comments(frame, state, comments, &style, color, &images);
        drawn_images.extend(comment_images);
        ScrollLimits {
            detail,
            comments,
            // 課題一覧を出していないので、今の値を保つ。
            issue_rows: state.issue_list_rows,
            issue_width: state.issue_list_width,
            detail_width,
            drawn_images,
        }
    } else {
        draw_issues(frame, state, body, &style, color);
        // 本文を出していないので、今の位置から動かさない。
        ScrollLimits {
            detail: state.detail.scroll,
            comments: state.comments.scroll,
            // 罫線（上下）と見出しの行を除いた高さ。
            issue_rows: body.height.saturating_sub(3),
            issue_width: body.width,
            detail_width: state.images.width,
            drawn_images: Vec::new(),
        }
    };
    if state.focus == Focus::Projects {
        draw_projects(frame, state, body, &style);
    }
    if let Some(popup) = &state.links {
        draw_links(frame, state, popup, body, &style, color);
    }
    if let Some(edit) = &state.related_edit {
        draw_related_edit(frame, edit, body, &style, color);
    }
    if let Some(delete) = &state.attachment_delete {
        draw_attachment_delete(frame, delete, body, &style);
    }
    if let Some(popup) = &state.checklist {
        draw_checklist(frame, popup, body, &style, color);
    }
    if let Some(popup) = &state.help {
        draw_help(frame, popup, state.focus, body, &style);
    }
    if let Some(dialog) = &state.search {
        draw_search(frame, dialog, body, &style);
    }
    if let Some(form) = &state.create {
        draw_create(frame, form, body, &style);
    }
    draw_footer(frame, state, footer, &style);
    limits
}

/// ダイアログとフォームの最大幅（100 列の端末での幅）。広い端末で間延びさせない。
const DIALOG_MAX_WIDTH: u16 = MIN_WIDTH - 4;

/// ポップアップの範囲を消す。左隣の桁の全角の文字は枠の桁にかかって枠を隠すので、空白にする。
fn clear_popup(frame: &mut Frame, area: Rect) {
    frame.render_widget(Clear, area);
    let Some(left) = area.x.checked_sub(1) else {
        return;
    };
    let buffer = frame.buffer_mut();
    for y in area.top()..area.bottom() {
        let cell = &mut buffer[(left, y)];
        if Span::raw(cell.symbol()).width() > 1 {
            cell.set_symbol(" ");
        }
    }
}

/// ダイアログとフォームの幅。本文の領域の左右を2桁ずつ空け、DIALOG_MAX_WIDTH で抑える。
fn dialog_width(body: Rect) -> u16 {
    body.width.saturating_sub(4).min(DIALOG_MAX_WIDTH)
}

/// 検索のダイアログ。本文の領域の中央に重ねる。
fn draw_search<'a>(frame: &mut Frame, dialog: &'a SearchDialog, body: Rect, style: &Styles) {
    let area = body.centered(
        Constraint::Length(dialog_width(body)),
        Constraint::Length(body.height.min(20)),
    );
    clear_popup(frame, area);
    let block = Block::bordered()
        .title(" 検索 ")
        .border_style(style.focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [keyword, all, lists, message] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .areas(inner);
    let label = |field: SearchField, name: &str| {
        let text = format!("{name} ({}): ", field.shortcut());
        if dialog.field == field {
            Span::styled(text, style.focused.add_modifier(Modifier::BOLD))
        } else {
            Span::raw(text)
        }
    };

    draw_input(
        frame,
        label(SearchField::Keyword, "キーワード"),
        &dialog.keyword,
        dialog.field == SearchField::Keyword,
        keyword,
    );
    let mark = if dialog.draft.all_projects {
        "[x]"
    } else {
        "[ ]"
    };
    frame.render_widget(
        Line::from(vec![
            label(SearchField::AllProjects, "全プロジェクト"),
            Span::raw(mark),
            Span::raw("（キーワードと担当者「自分」だけ）"),
        ]),
        all,
    );

    let all_projects = dialog.draft.all_projects;
    let [statuses, users, milestones] = Layout::horizontal([Constraint::Fill(1); 3]).areas(lists);
    match &dialog.candidates {
        Some(candidates) => {
            let myself = Candidate {
                id: candidates.myself_id,
                name: "自分".to_string(),
            };
            let users_with_self: Vec<(&Candidate, bool, bool)> =
                std::iter::once((&myself, dialog.draft.myself.is_some(), true))
                    .chain(
                        candidates
                            .users
                            .iter()
                            .map(|u| (u, dialog.draft.assignee_ids.contains(&u.id), !all_projects)),
                    )
                    .collect();
            let pick = |list: &'a [Candidate], ids: &[u64]| -> Vec<(&'a Candidate, bool, bool)> {
                list.iter()
                    .map(|c| (c, ids.contains(&c.id), !all_projects))
                    .collect()
            };
            let not_closed = Candidate {
                id: 0,
                name: "完了以外".to_string(),
            };
            let statuses_with_not_closed: Vec<(&Candidate, bool, bool)> =
                pick(&candidates.statuses, &dialog.draft.status_ids)
                    .into_iter()
                    .chain(std::iter::once((
                        &not_closed,
                        dialog.draft.not_closed,
                        !all_projects,
                    )))
                    .collect();
            let lists = [
                (
                    SearchField::Status,
                    "状態",
                    statuses_with_not_closed,
                    statuses,
                ),
                (SearchField::Assignee, "担当者", users_with_self, users),
                (
                    SearchField::Milestone,
                    "マイルストーン",
                    pick(&candidates.milestones, &dialog.draft.milestone_ids),
                    milestones,
                ),
            ];
            for (index, (field, name, items, area)) in lists.into_iter().enumerate() {
                let cursor = (dialog.field == field).then_some(dialog.cursors[index]);
                let title = list_title(name, field.shortcut());
                draw_candidates(frame, &title, &items, cursor, area, style);
            }
        }
        None => {
            for (field, name, area) in [
                (SearchField::Status, "状態", statuses),
                (SearchField::Assignee, "担当者", users),
                (SearchField::Milestone, "マイルストーン", milestones),
            ] {
                frame.render_widget(
                    Block::bordered().title(list_title(name, field.shortcut())),
                    area,
                );
            }
        }
    }

    let line = if let Some(error) = &dialog.error {
        Line::styled(one_line(error), style.error)
    } else if dialog.pending.is_some() {
        Line::raw("候補を取得中…")
    } else if all_projects {
        Line::raw("全プロジェクトでは状態、マイルストーン、他の担当者は無効")
    } else {
        Line::raw("項目内はいずれか、項目間はすべてに一致")
    };
    frame.render_widget(line, message);
}

/// 課題の作成と更新のフォーム。本文の領域の中央に重ねる。確認画面と送信の結果も同じ枠に出す。
fn draw_create(frame: &mut Frame, form: &CreateForm, body: Rect, style: &Styles) {
    let area = body.centered(
        Constraint::Length(dialog_width(body)),
        Constraint::Length(body.height.min(22)),
    );
    clear_popup(frame, area);
    let (verb, target) = match &form.target {
        FormTarget::Create { project, parent } => (
            "課題の作成",
            match parent {
                Some(parent) => format!("{} 親 {parent}", project.key),
                None => project.key.clone(),
            },
        ),
        FormTarget::Update(key) => ("課題の更新", key.clone()),
        FormTarget::AddComment(key) => ("コメントの追加", key.clone()),
        FormTarget::EditComment { key, comment_id } => {
            ("コメントの編集", format!("{key} ID {comment_id}"))
        }
    };
    let title = match form.stage {
        CreateStage::Editing | CreateStage::Discarding => "",
        CreateStage::Confirming | CreateStage::Sending(_) => "の確認",
        CreateStage::Done(_) => "の結果",
    };
    let block = Block::bordered()
        .title(format!(" {verb}{title} {} ", one_line(&target)))
        .border_style(style.focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    match (&form.stage, &form.target) {
        (CreateStage::Editing | CreateStage::Discarding, _) => {
            draw_create_form(frame, form, inner, style)
        }
        (_, FormTarget::Create { .. }) => draw_create_confirm(frame, form, inner, style),
        (_, FormTarget::Update(_)) => draw_update_confirm(frame, form, inner, style),
        (_, FormTarget::AddComment(_) | FormTarget::EditComment { .. }) => {
            draw_comment_confirm(frame, form, inner, style)
        }
    }
}

fn draw_create_form(frame: &mut Frame, form: &CreateForm, area: Rect, style: &Styles) {
    if matches!(
        form.target,
        FormTarget::AddComment(_) | FormTarget::EditComment { .. }
    ) {
        return draw_comment_form(frame, form, area, style);
    }
    // 見た目の順は `Tab` の順（件名 → 候補の 3列×2段 → 日付 → 本文 → 添付）。
    let update = matches!(form.target, FormTarget::Update(_));
    let hint = if update {
        "* は必須。変更した項目だけを送る。Enter で確認画面へ"
    } else {
        "* は必須。Enter で確認画面へ"
    };
    let message_text = form_message(form, "候補を取得中…", hint, style);
    let [summary, lists, dates, description, attachments, message] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(6),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(attachment_field_rows(form)),
        Constraint::Length(message_rows(&message_text, area.width)),
    ])
    .areas(area);
    let label = |field: CreateField, name: &str| form_label(form, field, name, style);
    let input = |frame: &mut Frame, field, name, value: &Input, area: Rect| {
        draw_input(frame, label(field, name), value, form.field == field, area);
    };
    input(frame, CreateField::Summary, "件名*", &form.summary, summary);
    let [start, due] = Layout::horizontal([Constraint::Fill(1); 2]).areas(dates);
    input(
        frame,
        CreateField::StartDate,
        "開始日",
        &form.start_date,
        start,
    );
    input(frame, CreateField::DueDate, "期限日", &form.due_date, due);
    frame.render_widget(
        Line::from(vec![
            label(CreateField::Description, "本文"),
            Span::raw(body_summary(&form.description)),
        ]),
        description,
    );
    draw_attachment_field(frame, form, attachments, style);

    let [upper, lower] = Layout::vertical([Constraint::Fill(1); 2]).areas(lists);
    if update {
        let upper_titles = [
            (CreateField::IssueType, "種別*"),
            (CreateField::Priority, "優先度*"),
            (CreateField::Status, "状態*"),
        ];
        let lower_titles = [
            (CreateField::Resolution, "完了理由"),
            (CreateField::Assignee, "担当者"),
            (CreateField::Milestone, "マイルストーン"),
        ];
        draw_form_lists(frame, form, &upper_titles, upper, style);
        draw_form_lists(frame, form, &lower_titles, lower, style);
    } else {
        let upper_titles = [
            (CreateField::IssueType, "種別*"),
            (CreateField::Priority, "優先度*"),
            (CreateField::Assignee, "担当者"),
        ];
        // マイルストーンは 3列分の幅を1つで使う。
        let lower_titles = [(CreateField::Milestone, "マイルストーン")];
        draw_form_lists(frame, form, &upper_titles, upper, style);
        draw_form_lists(frame, form, &lower_titles, lower, style);
    }

    frame.render_widget(message_text, message);
}

/// フォームの下の行: 破棄の確認、エラー、取得中・検査中、なければ `hint`。
fn form_message(
    form: &CreateForm,
    loading: &'static str,
    hint: &'static str,
    style: &Styles,
) -> Paragraph<'static> {
    let line = if form.stage == CreateStage::Discarding {
        Line::styled("入力を破棄しますか？ y 破棄して閉じる  n 戻る", style.error)
    } else if let Some(error) = &form.error {
        Line::styled(one_line(error), style.error)
    } else if form.pending.is_some() {
        Line::raw(loading)
    } else if form.attachments.checking.is_some() {
        Line::raw("ファイルを確かめています…")
    } else if form.attachments.path.is_some() {
        Line::raw("複数のファイルは空白で区切る。空白を含むパスは '…' で囲む")
    } else {
        Line::raw(hint)
    };
    Paragraph::new(line).wrap(Wrap { trim: false })
}

/// フォームの下の行の高さ。エラーは長いパスを含みうるので、理由と書込みの結果の文が切れないように広げる。
fn message_rows(message: &Paragraph, width: u16) -> u16 {
    u16::try_from(message.line_count(width))
        .unwrap_or(u16::MAX)
        .clamp(2, 5)
}

/// フォームに一度に出す添付の行数。
const ATTACHMENT_ROWS: usize = 3;

/// 添付の項目の高さ: 件数の行、添付の一覧、開いていればパスの入力欄。
fn attachment_field_rows(form: &CreateForm) -> u16 {
    let field = &form.attachments;
    let rows = 1 + field.files.len().min(ATTACHMENT_ROWS) + usize::from(field.path.is_some());
    u16::try_from(rows).unwrap_or(u16::MAX)
}

fn draw_attachment_field(frame: &mut Frame, form: &CreateForm, area: Rect, style: &Styles) {
    let field = &form.attachments;
    let focused = form.field == CreateField::Attachments;
    let [summary, list, path] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(u16::from(field.path.is_some())),
    ])
    .areas(area);
    let count = match field.files.len() {
        0 => "なし".to_string(),
        n => format!("{n}件"),
    };
    frame.render_widget(
        Line::from(vec![
            form_label(form, CreateField::Attachments, "添付", style),
            Span::raw(count),
        ]),
        summary,
    );
    let rows = field
        .files
        .iter()
        .map(|f| ListItem::new(format!("{}（{}）", one_line(&f.name), file_size(f.size))));
    // 入力欄を開いている間は、一覧の選択は動かない。
    let selected = (focused && field.path.is_none()).then_some(field.cursor);
    let mut list_state = ListState::default().with_selected(selected);
    frame.render_stateful_widget(
        List::new(rows)
            .highlight_symbol("> ")
            .highlight_spacing(HighlightSpacing::Always)
            .highlight_style(style.selected),
        list,
        &mut list_state,
    );
    if let Some(input) = &field.path {
        draw_input(frame, Span::raw("  パス: "), input, focused, path);
    }
}

/// ファイルの大きさ（`12 B`、`3.4 KB`、`5.6 MB`）。
fn file_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let size = bytes as f64;
    if size < KB {
        format!("{bytes} B")
    } else if size < KB * KB {
        format!("{:.1} KB", size / KB)
    } else {
        format!("{:.1} MB", size / (KB * KB))
    }
}

/// フォームの入力と本文の項目名 `名前 (キー): `。フォーカスがあれば強調する。
fn form_label(form: &CreateForm, field: CreateField, name: &str, style: &Styles) -> Span<'static> {
    let text = format!("{name} ({}): ", field.shortcut());
    if form.field == field {
        Span::styled(text, style.focused.add_modifier(Modifier::BOLD))
    } else {
        Span::raw(text)
    }
}

/// 候補の一覧の枠のタイトル ` 名前 (キー) `。
fn list_title(name: &str, shortcut: char) -> String {
    format!(" {name} ({shortcut}) ")
}

/// フォームの候補一覧（種別・優先度・担当者・マイルストーン・状態・完了理由のうち `titles` の列）。候補の取得前は枠だけ。
fn draw_form_lists<'a>(
    frame: &mut Frame,
    form: &'a CreateForm,
    titles: &[(CreateField, &str)],
    area: Rect,
    style: &Styles,
) {
    let columns = Layout::horizontal(vec![Constraint::Fill(1); titles.len()]).split(area);
    match &form.candidates {
        Some(candidates) => {
            let myself = Candidate {
                id: candidates.myself_id,
                name: "自分".to_string(),
            };
            let single =
                |list: &'a [Candidate], id: Option<u64>| -> Vec<(&'a Candidate, bool, bool)> {
                    list.iter().map(|c| (c, id == Some(c.id), true)).collect()
                };
            // 「自分」と同じユーザーの行は、担当者が自分のとき「自分」の行だけに印を付ける。
            let assignee_is_myself = form.assignee_id == Some(candidates.myself_id);
            let assignees: Vec<(&Candidate, bool, bool)> =
                std::iter::once((&myself, assignee_is_myself, true))
                    .chain(candidates.users.iter().map(|c| {
                        (
                            c,
                            !assignee_is_myself && form.assignee_id == Some(c.id),
                            true,
                        )
                    }))
                    .collect();
            let mut milestones = Some(
                candidates
                    .milestones
                    .iter()
                    .map(|c| (c, form.milestone_ids.contains(&c.id), true))
                    .collect(),
            );
            let mut assignees = Some(assignees);
            for ((field, name), area) in titles.iter().zip(columns.iter()) {
                // `cursors` の添字は `CreateForm::list` と同じ。
                let (index, items) = match field {
                    CreateField::IssueType => {
                        (0, single(&candidates.issue_types, form.issue_type_id))
                    }
                    CreateField::Priority => (1, single(&candidates.priorities, form.priority_id)),
                    CreateField::Assignee => (2, assignees.take().unwrap_or_default()),
                    CreateField::Milestone => (3, milestones.take().unwrap_or_default()),
                    CreateField::Status => (4, single(&candidates.statuses, form.status_id)),
                    _ => (5, single(&candidates.resolutions, form.resolution_id)),
                };
                let cursor = (form.field == *field).then_some(form.cursors[index]);
                let title = list_title(name, field.shortcut());
                draw_candidates(frame, &title, &items, cursor, *area, style);
            }
        }
        None => {
            for ((field, name), area) in titles.iter().zip(columns.iter()) {
                frame.render_widget(
                    Block::bordered().title(list_title(name, field.shortcut())),
                    *area,
                );
            }
        }
    }
}

/// 本文の行数と先頭の行（`2行 一行目`）。空なら `なし`。
fn body_summary(body: &str) -> String {
    if body.is_empty() {
        return "なし".to_string();
    }
    let first = body.lines().next().unwrap_or_default();
    format!("{}行 {}", body.lines().count(), one_line(first))
}

/// コメントの追加と編集のフォーム。本文と、追加では状態・完了理由・担当者の候補と添付。
fn draw_comment_form(frame: &mut Frame, form: &CreateForm, area: Rect, style: &Styles) {
    let add = matches!(form.target, FormTarget::AddComment(_));
    let hint = if add {
        "変えた項目だけを変更として送る。Enter で確認画面へ"
    } else {
        "自分のコメントの本文を編集する。Enter で確認画面へ"
    };
    let message_text = form_message(form, "課題の値と候補を取得中…", hint, style);
    let [description, lists, attachments, message] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(if add { 3 } else { 0 }),
        Constraint::Length(if add { attachment_field_rows(form) } else { 0 }),
        Constraint::Length(message_rows(&message_text, area.width)),
    ])
    .areas(area);
    frame.render_widget(
        Line::from(vec![
            form_label(form, CreateField::Description, "本文", style),
            Span::raw(body_summary(&form.description)),
        ]),
        description,
    );
    if add {
        let titles = [
            (CreateField::Status, "状態*"),
            (CreateField::Resolution, "完了理由"),
            (CreateField::Assignee, "担当者"),
        ];
        draw_form_lists(frame, form, &titles, lists, style);
        draw_attachment_field(frame, form, attachments, style);
    }
    frame.render_widget(message_text, message);
}

/// コメントの追加と編集の確認画面と、送信中・送信の結果。本文の行数と先頭の行と、変更を `項目名: 変更前 -> 変更後` で出す。
fn draw_comment_confirm(frame: &mut Frame, form: &CreateForm, area: Rect, style: &Styles) {
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let (verb, body) = match form.target {
        FormTarget::EditComment { .. } => {
            let (before, after) = (
                body_summary(&form.initial.description),
                body_summary(&form.description),
            );
            let note = if before == after {
                INVISIBLE_DIFF_NOTE
            } else {
                ""
            };
            ("編集", format!("{before} -> {after}{note}"))
        }
        _ => ("追加", body_summary(&form.draft().description)),
    };
    let mut lines = vec![Line::from(vec![
        Span::styled("本文: ", bold),
        Span::raw(body),
    ])];
    if let Some(candidates) = &form.candidates {
        let draft = NewIssue {
            description: form.initial.description.clone(),
            ..form.draft()
        };
        lines.extend(change_lines(candidates, &form.initial, &draft));
    }
    draw_write_confirm(
        frame,
        form,
        lines,
        format!("コメントを{verb}しました"),
        "課題一覧と詳細とコメントを取り直します。Esc で閉じる",
        area,
        style,
    );
}

/// 確認画面と、送信中・送信の結果。
fn draw_create_confirm(frame: &mut Frame, form: &CreateForm, area: Rect, style: &Styles) {
    // 確認画面へは候補の取得後にだけ進む（種別と優先度は候補から選ぶ）。
    let Some(candidates) = &form.candidates else {
        return;
    };
    let name_of = |list: &[Candidate], id: Option<u64>| -> String {
        id.and_then(|id| list.iter().find(|c| c.id == id))
            .map(|c| one_line(&c.name))
            .unwrap_or_else(|| "なし".to_string())
    };
    let assignee = match form.assignee_id {
        Some(id) if id == candidates.myself_id => "自分".to_string(),
        id => name_of(&candidates.users, id),
    };
    let milestones = if form.milestone_ids.is_empty() {
        "なし".to_string()
    } else {
        form.milestone_ids
            .iter()
            .map(|id| name_of(&candidates.milestones, Some(*id)))
            .collect::<Vec<_>>()
            .join("、")
    };
    let or_none = |text: &str| {
        if text.is_empty() {
            "なし".to_string()
        } else {
            one_line(text)
        }
    };
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let FormTarget::Create { project, .. } = &form.target else {
        return;
    };
    let fields = vec![
        Line::from(vec![
            Span::styled("プロジェクト: ", bold),
            Span::raw(format!(
                "{} {}",
                one_line(&project.key),
                one_line(&project.name)
            )),
        ]),
        Line::from(vec![
            Span::styled("件名: ", bold),
            Span::raw(one_line(form.summary.value())),
        ]),
        Line::raw(format!(
            "種別: {}  優先度: {}  担当者: {}",
            name_of(&candidates.issue_types, form.issue_type_id),
            name_of(&candidates.priorities, form.priority_id),
            assignee
        )),
        Line::raw(format!("マイルストーン: {milestones}")),
        Line::raw(format!(
            "開始日: {}  期限日: {}",
            or_none(form.start_date.value()),
            or_none(form.due_date.value())
        )),
    ];
    let field_lines = u16::try_from(fields.len()).unwrap_or(u16::MAX);
    let [fields_area, rest, message] = Layout::vertical([
        Constraint::Length(field_lines),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(area);
    frame.render_widget(Paragraph::new(fields), fields_area);
    let (rest_text, message_line) = match &form.stage {
        CreateStage::Done(CreateResult::Created(key)) => (
            Text::styled(format!("作成しました: {}", one_line(key)), bold),
            Line::raw("課題一覧を取り直します。Esc で閉じる"),
        ),
        CreateStage::Done(CreateResult::Uncertain(text)) => (
            Text::styled(sanitize(text), style.error),
            Line::styled("再送せず、Backlog で確認してください", style.error),
        ),
        CreateStage::Sending(_) => (description_preview(form), Line::raw("送信中…")),
        _ => (
            description_preview(form),
            Line::raw("y で送信、n で入力へ戻る"),
        ),
    };
    draw_confirm_content(frame, form, rest_text, CREATE_BODY_ROWS, rest);
    frame.render_widget(message_line, message);
}

/// 更新の確認画面と、送信中・送信の結果。変更した項目だけを `項目名: 変更前 -> 変更後` で出す。
fn draw_update_confirm(frame: &mut Frame, form: &CreateForm, area: Rect, style: &Styles) {
    // 確認画面へは現在の値と候補の取得後にだけ進む。
    let Some(candidates) = &form.candidates else {
        return;
    };
    draw_write_confirm(
        frame,
        form,
        change_lines(candidates, &form.initial, &form.draft()),
        "更新しました".to_string(),
        "課題一覧と詳細を取り直します。Esc で閉じる",
        area,
        style,
    );
}

/// 変わる項目を `項目名: 変更前 -> 変更後` の行にする。
fn change_lines(
    candidates: &CreateCandidates,
    before: &NewIssue,
    after: &NewIssue,
) -> Vec<Line<'static>> {
    let bold = Style::new().add_modifier(Modifier::BOLD);
    update_changes(candidates, before, after)
        .into_iter()
        .map(|(label, before, after)| {
            Line::from(vec![
                Span::styled(format!("{label}: "), bold),
                Span::raw(format!("{before} -> {after}")),
            ])
        })
        .collect()
}

/// 更新とコメントの確認画面の共通部分。確認・送信中は `lines`、完了は `{done}: キー` と `reload`、結果不明はその文を出す。
fn draw_write_confirm(
    frame: &mut Frame,
    form: &CreateForm,
    mut lines: Vec<Line>,
    done: String,
    reload: &'static str,
    area: Rect,
    style: &Styles,
) {
    let message_line = match &form.stage {
        CreateStage::Done(CreateResult::Created(key)) => {
            lines = vec![Line::styled(
                format!("{done}: {}", one_line(key)),
                Style::new().add_modifier(Modifier::BOLD),
            )];
            Line::raw(reload)
        }
        CreateStage::Done(CreateResult::Uncertain(text)) => {
            lines = Text::styled(sanitize(text), style.error).lines;
            Line::styled("再送せず、Backlog で確認してください", style.error)
        }
        CreateStage::Sending(_) => Line::raw("送信中…"),
        _ => Line::raw("y で送信、n で入力へ戻る"),
    };
    let [rest, message] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(area);
    draw_confirm_content(frame, form, lines.into(), CHANGE_ROWS, rest);
    frame.render_widget(message_line, message);
}

/// 作成の確認画面で、添付があっても残す本文の行数（見出しを含む）。
const CREATE_BODY_ROWS: usize = 3;
/// 更新とコメントの確認画面で、添付があっても残す行数（フォームの項目の全部を変えた数）。
const CHANGE_ROWS: usize = 10;

/// 確認画面の `content` の下に、本文の末尾に足す画像の記述と添付を続ける。全部は入らないとき、足す記述が隠れないよう
/// `content` を `keep` 行まで縮め、次に添付、最後に記述を件数にまとめる。送信の結果と添付がないときは `content` だけ。
fn draw_confirm_content(
    frame: &mut Frame,
    form: &CreateForm,
    content: Text,
    keep: usize,
    area: Rect,
) {
    let content = Paragraph::new(content).wrap(Wrap { trim: false });
    if matches!(form.stage, CreateStage::Done(_)) || form.attachments.files.is_empty() {
        frame.render_widget(content, area);
        return;
    }
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let references: Vec<Line> = form
        .added_references()
        .iter()
        .map(|line| Line::raw(one_line(line)))
        .collect();
    let attachments: Vec<Line> = form
        .attachments
        .files
        .iter()
        .zip(form.attachments.send_names())
        .map(|(file, sent)| {
            let mut name = one_line(&file.name);
            // 分解形（NFD）の名前は、NFC にしても見た目が同じなので矢印を出さない。
            if !file.name.nfc().eq(sent.chars()) {
                name = format!("{name} → {}", one_line(&sent));
            }
            Line::from(vec![
                Span::styled("添付: ", bold),
                Span::raw(format!("{name}（{}）", file_size(file.size))),
            ])
        })
        .collect();

    let rows = |lines: &[Line]| wrapped_rows(lines, area.width);
    let content_rows = content.line_count(area.width);
    let heading = usize::from(!references.is_empty());
    let tail_rows =
        (usize::from(area.height).saturating_sub(content_rows.min(keep))).saturating_sub(heading);
    // 添付は、件数の行だけなら 1 行で済む。
    let references = limited(references, "", tail_rows.saturating_sub(1), area.width);
    let attachments = limited(
        attachments,
        "添付: ",
        tail_rows.saturating_sub(rows(&references)),
        area.width,
    );
    let mut tail = Vec::new();
    if heading == 1 {
        tail.push(Line::styled("本文の末尾に足す行:", bold));
    }
    tail.extend(references);
    tail.extend(attachments);

    let tail_rows = u16::try_from(rows(&tail)).unwrap_or(u16::MAX);
    let content_rows = u16::try_from(content_rows).unwrap_or(u16::MAX);
    let [content_area, tail_area] =
        Layout::vertical([Constraint::Length(content_rows), Constraint::Min(tail_rows)])
            .areas(area);
    frame.render_widget(content, content_area);
    if content_area.height < content_rows
        && let Some(last) = content_area.rows().next_back()
    {
        frame.render_widget(Clear, last);
        frame.render_widget(Line::raw("…（入りきらない行は省略）"), last);
    }
    frame.render_widget(Paragraph::new(tail).wrap(Wrap { trim: false }), tail_area);
}

/// `width` で折り返した行数。
fn wrapped_rows(lines: &[Line], width: u16) -> usize {
    Paragraph::new(lines.to_vec())
        .wrap(Wrap { trim: false })
        .line_count(width)
}

/// 折り返して `max` 行に入るだけの `items`。入らない分は、最後の 1 行に `label` と件数で出す。
fn limited<'a>(mut items: Vec<Line<'a>>, label: &str, max: usize, width: u16) -> Vec<Line<'a>> {
    let total = items.len();
    if wrapped_rows(&items, width) <= max {
        return items;
    }
    while !items.is_empty() && wrapped_rows(&items, width) + 1 > max {
        items.pop();
    }
    items.push(Line::raw(format!(
        "{label}…ほか {} 件（全 {total} 件）",
        total - items.len()
    )));
    items
}

/// 本文の要約が同じでも本文が違うときの注記。
const INVISIBLE_DIFF_NOTE: &str = "（末尾の改行など、見えない違いがあります）";

/// 更新で変わる項目の、項目名、変更前、変更後（解除は `（解除）`）。順はフォームの項目の順。
fn update_changes(
    candidates: &CreateCandidates,
    before: &NewIssue,
    after: &NewIssue,
) -> Vec<(&'static str, String, String)> {
    let name_of = |list: &[Candidate], id: u64| {
        list.iter()
            .find(|c| c.id == id)
            .map_or_else(|| format!("ID {id}"), |c| one_line(&c.name))
    };
    let one = |list: &[Candidate], before: Option<u64>, after: Option<u64>| {
        (before != after).then(|| {
            (
                before.map_or_else(|| "なし".to_string(), |id| name_of(list, id)),
                after.map_or_else(|| "（解除）".to_string(), |id| name_of(list, id)),
            )
        })
    };
    let text = |before: &str, after: &str, show: fn(&str) -> String| {
        (before != after).then(|| {
            (
                if before.is_empty() {
                    "なし".to_string()
                } else {
                    show(before)
                },
                if after.is_empty() {
                    "（解除）".to_string()
                } else {
                    show(after)
                },
            )
        })
    };
    let milestones = |ids: &[u64], empty: &str| {
        if ids.is_empty() {
            empty.to_string()
        } else {
            ids.iter()
                .map(|id| name_of(&candidates.milestones, *id))
                .collect::<Vec<_>>()
                .join("、")
        }
    };
    [
        ("件名", text(&before.summary, &after.summary, one_line)),
        (
            "種別",
            one(
                &candidates.issue_types,
                before.issue_type_id,
                after.issue_type_id,
            ),
        ),
        (
            "優先度",
            one(
                &candidates.priorities,
                before.priority_id,
                after.priority_id,
            ),
        ),
        (
            "状態",
            one(&candidates.statuses, before.status_id, after.status_id),
        ),
        (
            "完了理由",
            one(
                &candidates.resolutions,
                before.resolution_id,
                after.resolution_id,
            ),
        ),
        (
            "担当者",
            one(&candidates.users, before.assignee_id, after.assignee_id),
        ),
        (
            "マイルストーン",
            (before.milestone_ids != after.milestone_ids).then(|| {
                (
                    milestones(&before.milestone_ids, "なし"),
                    milestones(&after.milestone_ids, "（解除）"),
                )
            }),
        ),
        (
            "開始日",
            text(&before.start_date, &after.start_date, one_line),
        ),
        ("期限日", text(&before.due_date, &after.due_date, one_line)),
        (
            "本文",
            text(&before.description, &after.description, body_summary).map(
                |(before, mut after)| {
                    if before == after {
                        after.push_str(INVISIBLE_DIFF_NOTE);
                    }
                    (before, after)
                },
            ),
        ),
    ]
    .into_iter()
    .filter_map(|(label, change)| change.map(|(b, a)| (label, b, a)))
    .collect()
}

fn description_preview(form: &CreateForm) -> Text<'static> {
    let mut text = Text::from(Line::styled(
        "本文:",
        Style::new().add_modifier(Modifier::BOLD),
    ));
    if form.description.is_empty() {
        if form.added_references().is_empty() {
            text.lines.push(Line::raw("なし"));
        }
    } else {
        text.lines
            .extend(Text::raw(sanitize(&form.description).replace('\t', TAB)).lines);
    }
    text
}

/// 1行の文字入力。`label` の後に値を出し、フォーカスがあればカーソルを置く。
fn draw_input(frame: &mut Frame, label: Span, input: &Input, focused: bool, area: Rect) {
    let label_width = u16::try_from(label.width()).unwrap_or(u16::MAX);
    let [label_area, input_area] =
        Layout::horizontal([Constraint::Length(label_width), Constraint::Min(0)]).areas(area);
    let width = usize::from(input_area.width.saturating_sub(1));
    let scroll = input.visual_scroll(width);
    frame.render_widget(label, label_area);
    frame.render_widget(
        Paragraph::new(one_line(input.value()))
            .scroll((0, u16::try_from(scroll).unwrap_or(u16::MAX))),
        input_area,
    );
    if focused {
        let cursor = input.visual_cursor().saturating_sub(scroll);
        frame.set_cursor_position((
            input_area.x + u16::try_from(cursor).unwrap_or(u16::MAX),
            area.y,
        ));
    }
}

/// 候補の一覧。`items` は候補、選択済みか、条件に使うか（使わない候補は `[-]` で出す）。
/// `cursor` はフォーカスがあるときの選択位置。
fn draw_candidates(
    frame: &mut Frame,
    title: &str,
    items: &[(&Candidate, bool, bool)],
    cursor: Option<usize>,
    area: Rect,
    style: &Styles,
) {
    let focused = cursor.is_some();
    let enabled = items.iter().any(|(_, _, used)| *used);
    let title = if enabled {
        title.to_string()
    } else {
        format!("{}（無効）", title.trim_end())
    };
    let rows: Vec<ListItem> = items
        .iter()
        .map(|(candidate, selected, used)| {
            let mark = match (used, selected) {
                (false, _) => "[-] ",
                (true, true) => "[x] ",
                (true, false) => "[ ] ",
            };
            let item = ListItem::new(format!("{mark}{}", one_line(&candidate.name)));
            if *used {
                item
            } else {
                item.style(Style::new().add_modifier(Modifier::DIM | Modifier::CROSSED_OUT))
            }
        })
        .collect();
    let mut list_state = ListState::default().with_selected(cursor);
    let list = List::new(rows)
        .block(panel(title, focused, style))
        .highlight_symbol(">")
        .highlight_style(style.selected);
    frame.render_stateful_widget(list, area, &mut list_state);
}

fn draw_too_small(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::raw("端末が小さすぎます"),
        Line::raw(format!("{MIN_WIDTH}x{MIN_HEIGHT} 以上に広げてください")),
        Line::raw(format!("現在 {}x{}", area.width, area.height)),
        Line::raw("q で終了"),
    ];
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}

struct Styles {
    focused: Style,
    selected: Style,
    error: Style,
}

impl Styles {
    fn new(color: bool) -> Self {
        let bold = Style::new().add_modifier(Modifier::BOLD);
        let reversed = Style::new().add_modifier(Modifier::REVERSED);
        if color {
            Styles {
                // 青緑（`#3cc8b4`）。端末のパレットに左右されないよう truecolor で指定する。
                focused: Style::new().fg(Color::Rgb(0x3c, 0xc8, 0xb4)),
                selected: reversed,
                error: Style::new().fg(Color::Red),
            }
        } else {
            Styles {
                focused: bold,
                selected: reversed,
                error: bold,
            }
        }
    }
}

fn panel<'a>(title: String, focused: bool, style: &Styles) -> Block<'a> {
    let block = Block::bordered().title(title);
    if focused {
        block.border_style(style.focused)
    } else {
        block
    }
}

/// プロジェクトの表示 `名前 (KEY)`。ヘッダーとポップアップで使う。
fn project_label(project: &Project) -> String {
    format!("{} ({})", one_line(&project.name), one_line(&project.key))
}

/// 上端の1行: 左に表示中のプロジェクト、右端にスペース名。
fn draw_header(frame: &mut Frame, state: &State, area: Rect) {
    let space = state
        .space_name
        .as_deref()
        .map(one_line)
        .unwrap_or_default();
    let project = match &state.issue_list {
        Some(list) => match &list.resolved {
            Some(r) => project_label(&r.project),
            None => one_line(&list.project),
        },
        None => "プロジェクト未選択".to_string(),
    };
    let space = Line::raw(format!(" {space} ")).right_aligned();
    let space_width = u16::try_from(space.width()).unwrap_or(u16::MAX);
    let [left, right] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(space_width)]).areas(area);
    frame.render_widget(Line::raw(format!(" {project}")), left);
    frame.render_widget(space, right);
}

/// プロジェクトのポップアップ。本文の領域の中央に重ねる。
/// 一番上が検索の欄、その下が絞り込んだ一覧。
fn draw_projects(frame: &mut Frame, state: &State, body: Rect, style: &Styles) {
    let projects = state.filtered_projects();
    let rows = u16::try_from(projects.len()).unwrap_or(u16::MAX);
    // 罫線（上下）と検索の欄の行。一覧が空でも検索の欄は出す。
    let area = body.centered(
        Constraint::Length(body.width.min(60)),
        Constraint::Length(rows.saturating_add(3).min(body.height)),
    );
    clear_popup(frame, area);
    let title = if state.projects_pending.is_some() {
        " プロジェクト（取得中） ".to_string()
    } else {
        " プロジェクト ".to_string()
    };
    let block = panel(title, true, style);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [input_area, list_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
    draw_input(
        frame,
        Span::raw("検索: "),
        &state.project_filter,
        true,
        input_area,
    );
    let items: Vec<ListItem> = projects
        .iter()
        .map(|p| ListItem::new(project_label(p)))
        .collect();
    let mut list_state = ListState::default().with_selected(Some(state.project_cursor));
    let list = List::new(items)
        .highlight_symbol("> ")
        .highlight_style(style.selected);
    frame.render_stateful_widget(list, list_area, &mut list_state);
}

/// `l` のポップアップ。本文の領域の中央に重ね、枠の上にタブ名を並べて今のタブを反転で示す。
/// リンクのタブは、課題は課題キー、URL は URL、`[文字](URL)` は `文字 (URL)`、画像は `画像: …`。親子と関連のタブは
/// `relation_line` の行（親子のタブは頭に開いている課題の印 `● ` の 2 桁）、添付のタブは `attachment_line` の行。他人が書いた文字列なので無害化して 1 行にし、幅に入らなければ末尾を `…` にする。
/// 行がなければ「ありません」、届く前は「取得中」、取得に失敗したら「取得できませんでした」。
/// 高さはタブや状態によらず検索のダイアログと同じ（本文の高さ、最大 20 行）にし、タブを切り替えても動かない。
/// 行が中に入りきらないときだけ、枠の下に `選択の位置/行数` を出す。
fn draw_links(
    frame: &mut Frame,
    state: &State,
    popup: &LinkPopup,
    body: Rect,
    style: &Styles,
    color: bool,
) {
    let dialog = dialog_width(body);
    // 枠（左右）と選択の記号（`> `）の幅を除いた幅。
    let width = dialog.saturating_sub(4);
    let items: Result<Vec<ListItem>, &str> = match popup.tab {
        LinkTab::Links => Ok(popup
            .links
            .iter()
            .map(|link| ListItem::new(ellipsis(&link_label(link), width)))
            .collect()),
        LinkTab::Attachments => match state.attachment_rows() {
            Fetched::Loading => Err("取得中"),
            Fetched::Failed => Err("取得できませんでした"),
            Fetched::Loaded(rows) => {
                let name_width = rows
                    .iter()
                    .map(|a| Span::raw(one_line(&a.name)).width())
                    .max()
                    .unwrap_or(0);
                Ok(rows
                    .iter()
                    .map(|a| ListItem::new(attachment_line(a, name_width, width)))
                    .collect())
            }
        },
        tab => match state.relation_rows(tab) {
            Fetched::Loading => Err("取得中"),
            Fetched::Failed => Err("取得できませんでした"),
            Fetched::Loaded(rows) => {
                let key_width = rows
                    .iter()
                    .map(|r| Span::raw(one_line(&r.key)).width() + 2 * r.depth)
                    .max()
                    .unwrap_or(0);
                // 親子のタブだけ、選択の記号の右に開いている課題の印の 2 桁を置く。
                let mark = tab == LinkTab::Family;
                let width = if mark { width.saturating_sub(2) } else { width };
                Ok(rows
                    .iter()
                    .map(|row| {
                        let line = relation_line(row, key_width, width, color);
                        ListItem::new(if mark {
                            opened_mark(row, line, color)
                        } else {
                            line
                        })
                    })
                    .collect())
            }
        },
    };
    let items = match items {
        Ok(items) if items.is_empty() => Err("ありません"),
        items => items,
    };
    let area = body.centered(
        Constraint::Length(dialog),
        Constraint::Length(body.height.min(20)),
    );
    clear_popup(frame, area);
    let mut title = vec![Span::raw(" ")];
    for (i, tab) in LinkTab::ORDER.into_iter().enumerate() {
        if i > 0 {
            title.push(Span::raw(" - "));
        }
        // 親子のタブは、家系が届いたら最上位を除く `完了数/総数` を名前に付ける。
        let name = match (tab, &state.detail.family) {
            (LinkTab::Family, Some(Fetched::Loaded(family))) => {
                format!("{} {}/{}", tab.name(), family.closed, family.total)
            }
            _ => tab.name().to_string(),
        };
        if tab == popup.tab {
            title.push(Span::styled(name, style.selected));
        } else {
            title.push(Span::raw(name));
        }
    }
    title.push(Span::raw(" "));
    let mut block = Block::bordered()
        .title(Line::from(title))
        .border_style(style.focused);
    // 枠の上下を除いた行数。
    let inner_rows = usize::from(area.height.saturating_sub(2));
    let cursor = match &items {
        Ok(items) => popup.cursor.min(items.len().saturating_sub(1)),
        Err(_) => 0,
    };
    if let Ok(items) = &items
        && items.len() > inner_rows
    {
        block = block
            .title_bottom(Line::raw(format!(" {}/{} ", cursor + 1, items.len())).right_aligned());
    }
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let items = match items {
        Ok(items) => items,
        Err(message) => {
            frame.render_widget(Line::raw(format!("  {message}")), inner);
            return;
        }
    };
    let mut list_state = ListState::default().with_selected(Some(cursor));
    let list = List::new(items)
        .highlight_symbol("> ")
        .highlight_style(style.selected);
    frame.render_stateful_widget(list, inner, &mut list_state);
}

/// 関連課題の追加（`a`）・解除（`d`）のポップアップ。`l` のポップアップと同じ位置と大きさで重ねる。追加は入力欄と、
/// 探した結果の一覧（関連のタブと同じ行の形）。確認と送信中は相手の行と案内の文、結果不明・実施済みは結果の文。
fn draw_related_edit(
    frame: &mut Frame,
    edit: &RelatedEdit,
    body: Rect,
    style: &Styles,
    color: bool,
) {
    let area = body.centered(
        Constraint::Length(dialog_width(body)),
        Constraint::Length(body.height.min(20)),
    );
    clear_popup(frame, area);
    let what = match edit.change {
        RelatedChange::Add => "関連課題の追加",
        RelatedChange::Remove => "関連課題の解除",
    };
    let block = panel(format!(" {what} {} ", one_line(&edit.key)), true, style);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    // 選択の記号（`> `）の幅を除いた行の幅。
    let width = inner.width.saturating_sub(2);
    let [head, rest, message] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    let target_line = |row: &RelationRow| {
        let key_width = Span::raw(one_line(&row.key)).width();
        relation_line(row, key_width, width, color)
    };
    match (&edit.stage, edit.change) {
        (RelatedStage::Done(text), _) => {
            draw_write_result(frame, text, head.union(rest), message, style);
        }
        (RelatedStage::Confirming | RelatedStage::Sending(_), change) => {
            let lead = match change {
                RelatedChange::Add => "次の課題を関連課題に追加します:",
                RelatedChange::Remove => "次の課題の関連を解除します:",
            };
            let mut lines = vec![Line::styled(
                lead,
                Style::new().add_modifier(Modifier::BOLD),
            )];
            if let Some(row) = &edit.target {
                let mut line = target_line(row);
                line.spans.insert(0, Span::raw("  "));
                lines.push(line);
            }
            frame.render_widget(Paragraph::new(lines), head.union(rest));
            let line = if matches!(edit.stage, RelatedStage::Sending(_)) {
                Line::raw("送信中…")
            } else {
                Line::raw("y で送信、n で戻る")
            };
            frame.render_widget(line, message);
        }
        (stage, _) => {
            draw_input(
                frame,
                Span::raw("課題キーかキーワード: "),
                &edit.input,
                *stage == RelatedStage::Input,
                head,
            );
            let found = match stage {
                RelatedStage::Searching(_) => Err("探しています…"),
                RelatedStage::Choosing => match edit.found.as_deref() {
                    Some([]) | None => Err("見つかりません"),
                    Some(rows) => Ok(rows),
                },
                _ => Err(""),
            };
            match found {
                Err(text) => frame.render_widget(Line::raw(format!("  {text}")), rest),
                Ok(rows) => {
                    let key_width = rows
                        .iter()
                        .map(|r| Span::raw(one_line(&r.key)).width())
                        .max()
                        .unwrap_or(0);
                    let items: Vec<ListItem> = rows
                        .iter()
                        .map(|row| ListItem::new(relation_line(row, key_width, width, color)))
                        .collect();
                    let cursor = edit.cursor.min(rows.len() - 1);
                    let mut list_state = ListState::default().with_selected(Some(cursor));
                    let list = List::new(items)
                        .highlight_symbol("> ")
                        .highlight_style(style.selected);
                    frame.render_stateful_widget(list, rest, &mut list_state);
                }
            }
        }
    }
}

/// 添付の削除（`x`）のポップアップ。`l` のポップアップと同じ位置と大きさで重ねる。取り違えないように、名前は
/// 省略せずに折り返す。結果不明・実施済みは結果の文。
fn draw_attachment_delete(
    frame: &mut Frame,
    delete: &AttachmentDelete,
    body: Rect,
    style: &Styles,
) {
    let area = body.centered(
        Constraint::Length(dialog_width(body)),
        Constraint::Length(body.height.min(20)),
    );
    clear_popup(frame, area);
    let title = format!(" 添付ファイルの削除 {} ", one_line(&delete.key));
    let block = panel(title, true, style);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [rest, message] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(inner);
    let guide = match &delete.stage {
        AttachmentDeleteStage::Done(text) => {
            draw_write_result(frame, text, rest, message, style);
            return;
        }
        AttachmentDeleteStage::Sending(_) => "送信中…",
        AttachmentDeleteStage::Confirming => "y で送信、n で戻る",
    };
    let a = &delete.attachment;
    let lines = vec![
        Line::styled(
            "次の添付ファイルを削除します:",
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Line::raw(one_line(&a.name)),
        Line::raw(format!(
            "{}  {}  {}",
            file_size(a.size),
            or_dash(one_line(&a.created_user)),
            or_dash(jst_date(&a.created))
        )),
    ];
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), rest);
    frame.render_widget(Line::raw(guide), message);
}

/// 結果不明・実施済みの書込みの結果の文と、下の行の案内。
fn draw_write_result(frame: &mut Frame, text: &str, rest: Rect, message: Rect, style: &Styles) {
    frame.render_widget(
        Paragraph::new(Text::styled(sanitize(text), style.error)).wrap(Wrap { trim: false }),
        rest,
    );
    frame.render_widget(
        Line::styled("再送せず、Backlog で確認してください", style.error),
        message,
    );
}

/// チェックリストのポップアップ（`t`）。リンクの一覧と同じ幅と位置で、高さは行数に合わせる。行は、切り替えた行の `* `（でなければ空白 2 つ）、
/// 入れ子の字下げ（1 段 2 桁）、切替後の `☐ ` / `☑ `、項目の文字（原文を無害化して 1 行にし、入らなければ末尾を `…`）。
/// 色ありでは切替後が済みの行の文字を `DONE_TEXT` にする。結果不明・実施済みでは中身を結果の文に替える。
fn draw_checklist(
    frame: &mut Frame,
    popup: &ChecklistPopup,
    body: Rect,
    style: &Styles,
    color: bool,
) {
    let rows = u16::try_from(popup.tasks.len()).unwrap_or(u16::MAX);
    let done = match &popup.stage {
        ChecklistStage::Done(text) => Some(text),
        _ => None,
    };
    // 結果の文は数行になるので、行が少なくても文と案内が入る高さにする。
    let rows = if done.is_some() { rows.max(4) } else { rows };
    let area = body.centered(
        Constraint::Length(dialog_width(body)),
        Constraint::Length(rows.saturating_add(2).min(body.height)),
    );
    clear_popup(frame, area);
    let title = match popup.changes() {
        0 => " チェック ".to_string(),
        n => format!(" チェック（変更 {n} 件） "),
    };
    let block = panel(title, true, style);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if let Some(text) = done {
        let [rest, message] =
            Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(inner);
        draw_write_result(frame, text, rest, message, style);
        return;
    }
    let items: Vec<ListItem> = popup
        .tasks
        .iter()
        .zip(&popup.toggled)
        .map(|(task, &toggled)| {
            let checked = task.checked != toggled;
            let head = format!(
                "{}{}",
                if toggled { "* " } else { "  " },
                " ".repeat(2 * task.depth)
            );
            let check = check_span(checked, color);
            // 選択の記号（`> `）、`head`、記号と空白（2 桁）を除いた幅。
            let width = inner
                .width
                .saturating_sub(4 + u16::try_from(head.len()).unwrap_or(u16::MAX));
            let text_style = if checked && color {
                Style::new().fg(DONE_TEXT)
            } else {
                Style::new()
            };
            ListItem::new(Line::from(vec![
                Span::raw(head),
                check,
                Span::raw(" "),
                Span::styled(ellipsis(&one_line(&task.text), width), text_style),
            ]))
        })
        .collect();
    let mut list_state = ListState::default().with_selected(Some(popup.cursor));
    let list = List::new(items)
        .highlight_symbol("> ")
        .highlight_style(style.selected);
    frame.render_stateful_widget(list, inner, &mut list_state);
}

/// ヘルプのポップアップ（`?`）。リンクの一覧と同じ幅と位置。行は、キー（全行で最長のキーの幅に揃える）、空白 2 つ、説明。
/// 選んだ行は `> ` と反転で示し、選んだ行が見えるようにするスクロールは `List` に任せる。
fn draw_help(frame: &mut Frame, popup: &HelpPopup, focus: Focus, body: Rect, style: &Styles) {
    let keys = help_keys(focus);
    let key_width = keys
        .iter()
        .map(|k| Span::raw(k.key).width())
        .max()
        .unwrap_or(0);
    let items: Vec<ListItem> = keys
        .iter()
        .map(|k| {
            let pad = key_width - Span::raw(k.key).width();
            ListItem::new(format!("{}{}  {}", k.key, " ".repeat(pad), k.description))
        })
        .collect();
    let rows = u16::try_from(items.len()).unwrap_or(u16::MAX);
    let area = body.centered(
        Constraint::Length(dialog_width(body)),
        Constraint::Length(rows.saturating_add(2).min(body.height)),
    );
    clear_popup(frame, area);
    let block = panel(" ヘルプ ".to_string(), true, style);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let selected = popup.cursor.min(keys.len().saturating_sub(1));
    let mut list_state = ListState::default().with_selected(Some(selected));
    let list = List::new(items)
        .highlight_symbol("> ")
        .highlight_style(style.selected);
    frame.render_stateful_widget(list, inner, &mut list_state);
}

/// 1 行にした文字列を `column` 桁に揃える。入らなければ末尾を `…`。
fn cell(text: &str, column: u16) -> String {
    let text = ellipsis(&one_line(text), column);
    let pad = usize::from(column).saturating_sub(Span::raw(text.as_str()).width());
    format!("{text}{}", " ".repeat(pad))
}

/// 添付のタブの1行: 名前（一番長い名前の `name_width` 桁に揃え、残りの列が入る幅で抑える）、大きさ（右寄せ）、
/// 登録者、登録日（JST の日付）。ない値は `-`。
fn attachment_line(attachment: &Attachment, name_width: usize, width: u16) -> String {
    /// 一番長い `1023.9 KB` の幅。
    const SIZE_WIDTH: u16 = 9;
    let fixed = SIZE_WIDTH + CREATED_USER_WIDTH + DATE_WIDTH + 3;
    let name_width = u16::try_from(name_width)
        .unwrap_or(u16::MAX)
        .min(width.saturating_sub(fixed));
    format!(
        "{} {:>size$} {} {}",
        cell(&attachment.name, name_width),
        file_size(attachment.size),
        cell(
            &or_dash(attachment.created_user.clone()),
            CREATED_USER_WIDTH
        ),
        cell(&or_dash(jst_date(&attachment.created)), DATE_WIDTH),
        size = usize::from(SIZE_WIDTH),
    )
}

/// 親子と関連のタブの1行: 字下げ（1 段 2 桁）とキー（合わせて `key_width` 桁に揃える）、状態、担当者、期限日（JST の日付。
/// なければ `-`）、件名。状態と担当者は列の幅、件名は残りの幅に入らなければ末尾を `…`。
/// 色ありでは完了（`DONE_STATUS_ID`）の行の文字を `DONE_TEXT` にする。
fn relation_line(row: &RelationRow, key_width: usize, width: u16, color: bool) -> Line<'static> {
    let head = format!("{}{}", " ".repeat(2 * row.depth), one_line(&row.key));
    let pad = key_width.saturating_sub(Span::raw(head.as_str()).width());
    let text = format!(
        "{head}{} {} {} {} ",
        " ".repeat(pad),
        cell(&row.status, STATUS_WIDTH),
        cell(&row.assignee, ASSIGNEE_WIDTH),
        cell(&or_dash(jst_date(&row.due_date)), DATE_WIDTH),
    );
    let room = usize::from(width).saturating_sub(Span::raw(text.as_str()).width());
    let text = format!(
        "{text}{}",
        ellipsis(
            &one_line(&row.summary),
            u16::try_from(room).unwrap_or(u16::MAX)
        )
    );
    if color && row.status_id == Some(DONE_STATUS_ID) {
        Line::styled(text, Style::new().fg(DONE_TEXT))
    } else {
        Line::raw(text)
    }
}

/// 親子のタブの行の頭に、開いている課題の印 `● `（他の行は空白 2 つ）を付ける。色ありでは開いている課題の行を太字にする。
fn opened_mark(row: &RelationRow, line: Line<'static>, color: bool) -> Line<'static> {
    let mut spans = vec![Span::raw(if row.opened { "● " } else { "  " })];
    spans.extend(line.spans);
    let line = Line::from(spans).style(line.style);
    if row.opened && color {
        line.patch_style(Modifier::BOLD)
    } else {
        line
    }
}

/// リンクの一覧の1行の文字（無害化して 1 行にしたもの）。画像は `画像: <ファイル名>`（添付）か `画像: <URL>`（外部）。
fn link_label(link: &BodyLink) -> String {
    let target = match &link.target {
        LinkTarget::Issue(key) => key,
        LinkTarget::Url(url) => url,
        LinkTarget::Attachment { name, .. } => return one_line(&format!("画像: {name}")),
        LinkTarget::Image(url) => return one_line(&format!("画像: {url}")),
    };
    match &link.label {
        Some(label) => one_line(&format!("{label} ({target})")),
        None => one_line(target),
    }
}

/// 課題一覧の列の幅。選択の記号（`> `）と、列の間（列の数 − 1 桁）も含めて件名の幅を計算する。
const SELECTION_WIDTH: u16 = 2;
const TYPE_WIDTH: u16 = 10;
const KEY_MIN_WIDTH: u16 = 4;
const SUMMARY_MIN_WIDTH: u16 = 25;
const ASSIGNEE_WIDTH: u16 = 10;
const STATUS_WIDTH: u16 = 10;
const PRIORITY_WIDTH: u16 = 6;
const UPDATED_WIDTH: u16 = 10;
/// 右端の2列の組（`]` `[`）の幅。見出しが入る幅以上。
const CATEGORY_WIDTH: u16 = 10;
const MILESTONE_WIDTH: u16 = 14;
const DATE_WIDTH: u16 = 10;
const CREATED_USER_WIDTH: u16 = 10;

/// 右端の2列の見出しと幅。
fn list_columns_layout(columns: ListColumns) -> [(&'static str, u16); 2] {
    match columns {
        ListColumns::PriorityUpdated => [("優先度", PRIORITY_WIDTH), ("更新日", UPDATED_WIDTH)],
        ListColumns::CategoryMilestone => [
            ("カテゴリー", CATEGORY_WIDTH),
            ("マイルストーン", MILESTONE_WIDTH),
        ],
        ListColumns::StartDue => [("開始日", DATE_WIDTH), ("期限日", DATE_WIDTH)],
        ListColumns::CreatedUserCreated => [("登録者", CREATED_USER_WIDTH), ("登録日", DATE_WIDTH)],
    }
}

/// 右端の2列の値。日付は JST の日付だけ、カテゴリーとマイルストーンは名前を `, ` でつなぐ。空の値は空欄。
fn list_columns_cells(columns: ListColumns, issue: &IssueRow, color: bool) -> [Cell<'static>; 2] {
    match columns {
        ListColumns::PriorityUpdated => {
            // 優先度は列の中央に矢印だけ。矢印がない優先度は名前を左寄せで出す。
            let priority = priority_arrow(issue.priority_id, color)
                .map(|arrow| Cell::from(Line::from(arrow).centered()))
                .unwrap_or_else(|| Cell::from(one_line(&issue.priority)));
            [priority, Cell::from(jst_date(&issue.updated))]
        }
        ListColumns::CategoryMilestone => [
            Cell::from(one_line(&issue.categories.join(", "))),
            Cell::from(one_line(&issue.milestones.join(", "))),
        ],
        ListColumns::StartDue => [
            Cell::from(jst_date(&issue.start_date)),
            Cell::from(jst_date(&issue.due_date)),
        ],
        ListColumns::CreatedUserCreated => [
            Cell::from(one_line(&issue.created_user)),
            Cell::from(jst_date(&issue.created)),
        ],
    }
}

fn draw_issues(frame: &mut Frame, state: &State, area: Rect, style: &Styles, color: bool) {
    let focused = state.focus == Focus::Issues;
    let Some(list) = &state.issue_list else {
        let block = panel(" 課題 ".to_string(), focused, style);
        frame.render_widget(
            Paragraph::new("プロジェクトを選んでください").block(block),
            area,
        );
        return;
    };
    let mut name = if list.conditions.all_projects {
        "全プロジェクト".to_string()
    } else {
        list.resolved
            .as_ref()
            .map(|r| one_line(&r.project.key))
            .unwrap_or_else(|| one_line(&list.project))
    };
    if let Some(keyword) = list.conditions.keyword() {
        name.push_str(&format!(" 「{}」", one_line(keyword)));
    }
    let conditions = &list.conditions;
    if conditions.myself.is_some()
        || (!conditions.all_projects
            && !(conditions.status_ids.is_empty()
                && conditions.assignee_ids.is_empty()
                && conditions.milestone_ids.is_empty()))
    {
        name.push_str(" 絞り込み中");
    }
    let page = match list.page_count() {
        Some(count) => format!("ページ {}/{count}", list.page + 1),
        None => format!("ページ {}", list.page + 1),
    };
    let total = list.total.map(|t| format!("（{t}件）")).unwrap_or_default();
    let loading = if list.pending.is_some() {
        " 取得中"
    } else {
        ""
    };
    let title = format!(" 課題 {name}  {page}{total}{loading} ");
    let block = panel(title, focused, style);

    let Some(current) = list.current() else {
        let text = if list.pending.is_some() {
            "取得中…"
        } else {
            ""
        };
        frame.render_widget(Paragraph::new(text).block(block), area);
        return;
    };
    if current.issues.is_empty() {
        frame.render_widget(Paragraph::new("課題がありません").block(block), area);
        return;
    }
    // 件名だけが幅の変わる列。キーの列は表示中のページで一番長いキーの幅（見出しの 4 桁以上）にし、
    // 件名に SUMMARY_MIN_WIDTH 桁残る幅で抑える（100 列の端末の組1で、キーは 19 桁まで）。
    // 右端の列は、端末の幅で選んだ組の2列、選んだ組を含む2組の4列、全部の組の8列のどれか。
    // 右端の列の幅は組で変わるので、固定の列の合計も組で変わる。
    let sets = state.list_columns.shown(area.width);
    let right: Vec<(&str, u16)> = sets.iter().flat_map(|&c| list_columns_layout(c)).collect();
    let gaps = u16::try_from(5 + right.len() - 1).unwrap_or(u16::MAX);
    let fixed = SELECTION_WIDTH + gaps + TYPE_WIDTH + ASSIGNEE_WIDTH + STATUS_WIDTH;
    let fixed = fixed + right.iter().map(|&(_, w)| w).sum::<u16>();
    let key_and_summary = area.width.saturating_sub(2).saturating_sub(fixed);
    let longest_key = current
        .issues
        .iter()
        .map(|i| Span::raw(one_line(&i.key)).width())
        .max()
        .unwrap_or(0);
    let key_width = u16::try_from(longest_key)
        .unwrap_or(u16::MAX)
        .max(KEY_MIN_WIDTH)
        .min(key_and_summary.saturating_sub(SUMMARY_MIN_WIDTH));
    let summary_width = key_and_summary.saturating_sub(key_width);
    let rows: Vec<Row> = current
        .issues
        .iter()
        .enumerate()
        .map(|(index, i)| {
            // 選択の行は反転するので、文字の色がそのまま背景になる。反転の帯を揃えるため色を付けない。
            let highlighted = focused && color && index == current.selected;
            let badge = |name: &str, backlog_color: &str| {
                if highlighted {
                    Cell::from(one_line(name))
                } else {
                    list_badge(name, backlog_color, color)
                }
            };
            let mut cells = vec![
                badge(&i.issue_type, &i.issue_type_color),
                Cell::from(one_line(&i.key)),
                Cell::from(ellipsis(&one_line(&i.summary), summary_width)),
                Cell::from(one_line(&i.assignee)),
                badge(&i.status, &i.status_color),
            ];
            let color = color && !highlighted;
            cells.extend(sets.iter().flat_map(|&c| list_columns_cells(c, i, color)));
            Row::new(cells)
        })
        .collect();
    let mut widths = vec![
        Constraint::Length(TYPE_WIDTH),
        Constraint::Length(key_width),
        Constraint::Length(summary_width),
        Constraint::Length(ASSIGNEE_WIDTH),
        Constraint::Length(STATUS_WIDTH),
    ];
    widths.extend(right.iter().map(|&(_, w)| Constraint::Length(w)));
    let mut header = vec!["種別", "キー", "件名", "担当者", "状態"];
    header.extend(right.iter().map(|&(h, _)| h));
    let header = Row::new(header).style(Style::new().add_modifier(Modifier::BOLD));
    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .highlight_symbol("> ");
    let table = if focused {
        table.row_highlight_style(style.selected)
    } else {
        table
    };
    let mut table_state = TableState::default()
        .with_offset(current.offset)
        .with_selected(Some(current.selected));
    frame.render_stateful_widget(table, area, &mut table_state);
}

/// 本文の中に出す変換済みの画像。課題の本文と表示中のコメントの本文で共有する。
struct ShownImage<'a> {
    /// 添付の名前。
    name: &'a str,
    /// 出す場所の幅。
    place_width: u16,
    /// `BodyImages::ready` のキー。
    key: (u64, u16),
    ready: &'a ReadyImage,
}

/// 本文の幅が `width` の今の画面で、本文の中に出す画像。ポップアップ・ダイアログ・フォームの間は、まだ描いていない画像を文字のまま出す
/// （kitty graphics は初めて描くときに画像のデータを 1 回だけ送るので、隠れた位置で送ると出ないままになる）。
fn shown_images(state: &State, width: u16) -> Vec<ShownImage<'_>> {
    let overlay = state.focus == Focus::Projects
        || state.links.is_some()
        || state.checklist.is_some()
        || state.help.is_some()
        || state.search.is_some()
        || state.create.is_some();
    state
        .body_images(width)
        .into_iter()
        .filter_map(|(attachment, place_width)| {
            let usable = |r: &ReadyImage| r.drawn || !overlay;
            let (key, ready) = state.images.ready_for(attachment.id, place_width, usable)?;
            Some(ShownImage {
                name: &attachment.name,
                place_width,
                key,
                ready,
            })
        })
        .collect()
}

/// `body_text_with_images` の `images`。
fn text_images<'a>(images: &[ShownImage<'a>]) -> Vec<BodyTextImage<'a>> {
    images
        .iter()
        .map(|i| BodyTextImage {
            name: i.name,
            place_width: i.place_width,
            size: i.ready.size(),
        })
        .collect()
}

/// 本文 `text` を `scroll` の行から `area` に描き、`images` の画像を `positions` に重ねる。
/// 返り値はスクロールの上限と、描いた画像（`BodyImages::ready` のキー）。
fn draw_body(
    frame: &mut Frame,
    text: Text<'_>,
    positions: &[ImagePosition],
    images: &[ShownImage<'_>],
    scroll: u16,
    area: Rect,
) -> (u16, Vec<(u64, u16)>) {
    // 画像の開始行を、スクロールと同じく折り返し後の行で数える。画像ごとに先頭から数え直すと、画像の多い本文の
    // 描き直しが遅いので、最後の画像までの行を 1 回ずつ数えた累計を引く。
    let last = positions.iter().map(|p| p.row).max().unwrap_or(0);
    let mut starts = vec![0];
    for line in &text.lines[..last] {
        let rows = Paragraph::new(line.clone())
            .wrap(Wrap { trim: false })
            .line_count(area.width);
        starts.push(starts[starts.len() - 1] + rows);
    }
    let body = Paragraph::new(text).wrap(Wrap { trim: false });
    let lines = u16::try_from(body.line_count(area.width)).unwrap_or(u16::MAX);
    let max_scroll = lines.saturating_sub(area.height);
    let scroll = scroll.min(max_scroll);
    frame.render_widget(body.scroll((scroll, 0)), area);
    let mut drawn = Vec::new();
    for p in positions {
        let ShownImage { key, ready, .. } = &images[p.image];
        let top = i64::try_from(starts[p.row]).unwrap_or(i64::MAX) - i64::from(scroll);
        let bottom = top + i64::from(ready.size().height);
        // 見える行にかからない画像は描かない（`SlicedImage` も描かない）。
        if bottom <= 0 || top >= i64::from(area.height) {
            continue;
        }
        let position = SignedPosition::from((
            i16::try_from(p.column).unwrap_or(i16::MAX),
            i16::try_from(top).unwrap_or(i16::MIN),
        ));
        frame.render_widget(SlicedImage::new(&ready.image.0, position), area);
        drawn.push(*key);
    }
    (max_scroll, drawn)
}

/// 開いている課題の詳細と本文。返り値は本文のスクロールの上限、本文の幅、描いた本文の画像。
fn draw_detail(
    frame: &mut Frame,
    state: &State,
    area: Rect,
    style: &Styles,
    color: bool,
    images: &[ShownImage<'_>],
) -> (u16, u16, Vec<(u64, u16)>) {
    let focused = state.focus == Focus::Detail;
    let panel_state = &state.detail;
    // リンクからたどる課題の取得中も、表示中の課題のまま「取得中」を出す。
    let loading = if panel_state.pending.is_some() || state.follow.is_some() {
        " 取得中"
    } else {
        ""
    };
    let Some(detail) = &panel_state.shown else {
        let block = panel(format!(" 詳細{loading} "), focused, style);
        let text = if panel_state.pending.is_some() {
            "取得中…"
        } else {
            ""
        };
        frame.render_widget(Paragraph::new(text).block(block), area);
        return (0, state.images.width, Vec::new());
    };
    let block = panel(
        format!(" 詳細 {}{loading} ", one_line(&detail.key)),
        focused,
        style,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let meta = Paragraph::new(detail_meta(
        detail,
        &panel_state.relations,
        inner.width,
        color,
    ))
    .wrap(Wrap { trim: false });
    let meta_height = u16::try_from(meta.line_count(inner.width)).unwrap_or(u16::MAX);
    let [meta_area, body_block_area] =
        Layout::vertical([Constraint::Length(meta_height), Constraint::Min(0)]).areas(inner);
    frame.render_widget(meta, meta_area);
    // 属性の表と本文の間の区切り線。
    let body_block = Block::new().borders(Borders::TOP);
    let body_area = body_block.inner(body_block_area);
    frame.render_widget(body_block, body_block_area);

    let description = sanitize(&detail.description);
    let markdown = state.opened_is_markdown();
    let keys = state.project_keys();
    let (text, positions) = body_text_with_images(
        &description,
        markdown,
        true,
        body_area.width,
        color,
        &keys,
        &text_images(images),
    );
    let (max_scroll, drawn) = draw_body(
        frame,
        text,
        &positions,
        images,
        panel_state.scroll,
        body_area,
    );
    (max_scroll, body_area.width, drawn)
}

/// 開いている課題のコメントを1件。返り値はスクロールの上限と、描いた本文の画像。
fn draw_comments(
    frame: &mut Frame,
    state: &State,
    area: Rect,
    style: &Styles,
    color: bool,
    images: &[ShownImage<'_>],
) -> (u16, Vec<(u64, u16)>) {
    let focused = state.focus == Focus::Comments;
    let panel_state = &state.comments;
    let loading = if panel_state.pending.is_some() {
        " 取得中"
    } else {
        ""
    };
    let Some(window) = &panel_state.shown else {
        let block = panel(format!(" コメント{loading} "), focused, style);
        let text = if panel_state.pending.is_some() {
            "取得中…"
        } else {
            ""
        };
        frame.render_widget(Paragraph::new(text).block(block), area);
        return (0, Vec::new());
    };
    let Some(comment) = window.current() else {
        let block = panel(format!(" コメント{loading} "), focused, style);
        frame.render_widget(Paragraph::new("コメントはありません").block(block), area);
        return (0, Vec::new());
    };
    let (position, total) = window.position();
    let block = panel(
        format!(" コメント {position}/{total}{loading} "),
        focused,
        style,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let content = sanitize(&comment.content);
    let keys = state.project_keys();
    let (text, positions) = comment_text(
        comment,
        &content,
        state.opened_is_markdown(),
        inner.width,
        color,
        &keys,
        &text_images(images),
    );
    draw_body(frame, text, &positions, images, panel_state.scroll, inner)
}

/// コメント1件の表示: 見出し、変更履歴、本文。`content` は無害化済みの本文。返り値の 2 つめは、見出しから
/// 数えた画像の位置。
fn comment_text<'a>(
    comment: &Comment,
    content: &'a str,
    markdown: bool,
    width: u16,
    color: bool,
    keys: &[&str],
    images: &[BodyTextImage],
) -> (Text<'a>, Vec<ImagePosition>) {
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let mut lines = vec![Line::styled(
        format!("{}  {}", one_line(&comment.author), jst(&comment.created)),
        bold,
    )];
    let or_unset = |value: &str| {
        let value = one_line(value);
        if value.is_empty() {
            "未設定".to_string()
        } else {
            value
        }
    };
    for change in &comment.changes {
        match change {
            CommentChange::Field {
                field,
                original,
                new,
            } => lines.push(Line::raw(format!(
                "{}  {} → {}",
                change_field_name(field),
                or_unset(original),
                or_unset(new)
            ))),
            CommentChange::Description(diff) => {
                lines.push(Line::raw(change_field_name("description")));
                for line in diff {
                    let (mark, fg) = match line.tag {
                        ChangeTag::Delete => ("-", Some(Color::Red)),
                        ChangeTag::Insert => ("+", Some(Color::Green)),
                        ChangeTag::Equal => (" ", None),
                    };
                    let text = format!("{mark}{}", sanitize(&line.text).replace('\t', TAB));
                    let line_style = match fg {
                        Some(fg) if color => Style::new().fg(fg),
                        _ => Style::new(),
                    };
                    lines.push(Line::styled(text, line_style));
                }
            }
        }
    }
    let mut text = Text::from(lines);
    let mut positions = Vec::new();
    if !content.is_empty() {
        text.lines.push(Line::raw(""));
        let before = text.lines.len();
        // コメントの本文はチェック項目を描かない（文字のまま）。
        let (body, body_positions) =
            body_text_with_images(content, markdown, false, width, color, keys, images);
        text.lines.extend(body.lines);
        positions.extend(body_positions.into_iter().map(|p| ImagePosition {
            row: before + p.row,
            ..p
        }));
    }
    (text, positions)
}

/// 変更履歴の項目名（API の `changeLog[].field`）の表示名。表にない項目は API の名前のまま。
fn change_field_name(field: &str) -> String {
    let name = match field {
        "summary" => "件名",
        "description" => "詳細",
        "status" => "状態",
        "limitDate" => "期限日",
        "startDate" => "開始日",
        "assigner" => "担当者",
        "issueType" => "種別",
        "priority" => "優先度",
        "milestone" => "マイルストーン",
        "component" => "カテゴリー",
        "version" => "発生バージョン",
        "resolution" => "完了理由",
        "estimatedHours" => "予定時間",
        "actualHours" => "実績時間",
        "attachment" => "添付ファイル",
        _ => return one_line(field),
    };
    name.to_string()
}

/// 詳細の見出しの行: 種別と状態のバッジ・課題キー・開始日と期限日、件名、作成者と登録日、属性の表。
/// 1行目が `width` に収まらなければ、日付を次の行へ回す。属性の表の親課題・子課題・関連課題は `relations` から出し、
/// 取得中と失敗は空欄、ないときは `-`。
fn detail_meta(
    detail: &IssueDetail,
    relations: &IssueRelations,
    width: u16,
    color: bool,
) -> Vec<Line<'static>> {
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let dates = Line::raw(format!(
        "開始日 {}  期限日 {}",
        or_dash(jst_date(&detail.start_date)),
        or_dash(jst_date(&detail.due_date)),
    ));
    let mut first = Line::from(vec![
        badge(&detail.issue_type, &detail.issue_type_color, color),
        Span::raw(format!(" {}  ", one_line(&detail.key))),
    ]);
    let status = badge(&detail.status, &detail.status_color, color);
    let mut lines = if first.width() + dates.width() + 2 + status.width() <= usize::from(width) {
        first.spans.extend(dates.spans);
        first.spans.push(Span::raw("  "));
        first.spans.push(status);
        vec![first]
    } else {
        first.spans.push(status);
        vec![first, dates]
    };
    lines.push(Line::styled(one_line(&detail.summary), bold));
    lines.push(Line::raw(format!(
        "作成者 {}  登録日 {}",
        one_line(&detail.created_user),
        jst(&detail.created),
    )));
    let text = |value: &str| vec![Span::raw(or_dash(one_line(value)))];
    let priority = match priority_arrow(detail.priority_id, color) {
        Some(arrow) => vec![
            arrow,
            Span::raw(" "),
            Span::raw(or_dash(one_line(&detail.priority))),
        ],
        None => text(&detail.priority),
    };
    let parent = relation_text(&relations.parent, |parent| match parent {
        Some(p) => format!("{} {}", one_line(&p.key), one_line(&p.summary)),
        None => String::new(),
    });
    let children = relation_text(&relations.children, |children| {
        if children.is_empty() {
            return String::new();
        }
        let (closed, total) = child_issue_progress(children);
        format!("{closed}/{total}")
    });
    let related = relation_text(&relations.related, |related| {
        if related.is_empty() {
            return String::new();
        }
        format!("{} 件", related.len())
    });
    // 3 つ目は、欄に入らなければ末尾を `…` にする値か。
    let attributes = [
        ("優先度", priority, false),
        ("担当者", text(&detail.assignee), false),
        ("カテゴリー", text(&detail.categories.join(", ")), false),
        ("マイルストーン", text(&detail.milestones.join(", ")), false),
        ("予定時間", text(&detail.estimated_hours), false),
        ("実績時間", text(&detail.actual_hours), false),
        ("完了理由", text(&detail.resolution), false),
        ("親課題", vec![Span::raw(parent)], true),
        ("子課題", vec![Span::raw(children)], false),
        ("関連課題", vec![Span::raw(related)], false),
    ];
    // 2列の表。左の列は幅の半分まで空白で埋める。
    let half = usize::from(width / 2);
    for pair in attributes.chunks(2) {
        // `start` は欄の左端の桁。
        let cell = |(label, value, fit): &(&str, Vec<Span<'static>>, bool), start: usize| {
            let label_width = Line::raw(*label).width();
            let mut spans = vec![Span::raw(format!(
                "{label}{}",
                " ".repeat(16usize.saturating_sub(label_width))
            ))];
            if *fit {
                let room = usize::from(width).saturating_sub(start + label_width.max(16));
                let text: String = value.iter().map(|s| s.content.as_ref()).collect();
                spans.push(Span::raw(ellipsis(
                    &text,
                    u16::try_from(room).unwrap_or(u16::MAX),
                )));
            } else {
                spans.extend(value.iter().cloned());
            }
            Line::from(spans)
        };
        let mut line = cell(&pair[0], 0);
        if let Some(right) = pair.get(1) {
            let pad = half.saturating_sub(line.width()).max(2);
            line.spans.push(Span::raw(" ".repeat(pad)));
            let start = line.width();
            line.spans.extend(cell(right, start).spans);
        }
        lines.push(line);
    }
    lines
}

/// 属性の表の親課題・子課題・関連課題の値。取得中と失敗は空欄、取得できたら `shown` の文（空ならないので `-`）。
fn relation_text<T>(value: &Fetched<T>, shown: impl Fn(&T) -> String) -> String {
    match value {
        Fetched::Loading | Fetched::Failed => String::new(),
        Fetched::Loaded(value) => or_dash(shown(value)),
    }
}

/// 優先度の矢印。ID は Backlog の公式の固定値（2 高、3 中、4 低）で、名前では判定しない。
/// 色は Web 画面のダークの表示から測った値。それ以外の ID や優先度なしは `None`。`color` が偽（`NO_COLOR`）なら色なし。
fn priority_arrow(priority_id: Option<u64>, color: bool) -> Option<Span<'static>> {
    let (arrow, fg) = match priority_id? {
        2 => ("↑", Color::Rgb(0xc4, 0x37, 0x64)),
        3 => ("→", Color::Rgb(0x58, 0x70, 0xd5)),
        4 => ("↓", Color::Rgb(0x67, 0x92, 0x7d)),
        _ => return None,
    };
    Some(if color {
        Span::styled(arrow, Style::new().fg(fg))
    } else {
        Span::raw(arrow)
    })
}

/// 種別や状態のバッジ。`color` が偽（`NO_COLOR`）か、Backlog の色が読めなければ `[名前]` の文字だけにする。
fn badge(name: &str, backlog_color: &str, color: bool) -> Span<'static> {
    match rgb(backlog_color) {
        Some(bg) if color => Span::styled(
            format!(" {} ", one_line(name)),
            Style::new().fg(Color::Rgb(255, 255, 255)).bg(bg),
        ),
        _ => Span::raw(format!("[{}]", one_line(name))),
    }
}

/// 課題一覧の種別や状態。名前を Backlog の色の文字で左に寄せる（塗らない。セルより長い名前は末尾が切れる）。
/// `color` が偽（`NO_COLOR`）か、色が読めなければ `[名前]` の文字だけ。
fn list_badge(name: &str, backlog_color: &str, color: bool) -> Cell<'static> {
    let name = one_line(name);
    match rgb(backlog_color) {
        Some(fg) if color => Cell::from(name).style(Style::new().fg(readable(fg))),
        _ => Cell::from(badge(&name, "", false)),
    }
}

/// 暗い端末の背景で文字として読めるよう、暗い色（輝度 80 未満。Backlog のバグの `#990000` など）を白へ 40% 寄せる。
fn readable(color: Color) -> Color {
    let Color::Rgb(r, g, b) = color else {
        return color;
    };
    let luma = (299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b)) / 1000;
    if luma >= 80 {
        return color;
    }
    let mix = |c: u8| c + ((255 - u16::from(c)) * 2 / 5) as u8;
    Color::Rgb(mix(r), mix(g), mix(b))
}

/// 表示の幅が `width` 桁に入らなければ、末尾を `…` にして `width` 桁に収める（全角は 2 桁）。
fn ellipsis(text: &str, width: u16) -> String {
    let width = usize::from(width);
    if Span::raw(text).width() <= width {
        return text.to_string();
    }
    // 1文字ずつの幅の和は文字列の幅と違うことがある（異体字セレクタ付きの絵文字など）ので、足すたびに文字列で測る。
    let mut out = String::new();
    for c in text.chars() {
        out.push(c);
        if Span::raw(out.as_str()).width() + 1 > width {
            out.pop();
            break;
        }
    }
    if width > 0 {
        out.push('…');
    }
    out
}

/// Backlog の色（`#rrggbb`）を truecolor の色にする。読めなければ `None`。
fn rgb(value: &str) -> Option<Color> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let part = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some(Color::Rgb(part(0)?, part(2)?, part(4)?))
}

/// 空の値は `-` にする。
fn or_dash(value: String) -> String {
    if value.is_empty() {
        "-".to_string()
    } else {
        value
    }
}

/// 本文の表示。`markdown` なら整形し、そうでなければ原文のまま出す。`description` は無害化済み。
/// `width` は表と区切り線の幅。`keys` は課題キーの色付けに使うプロジェクトのキー。課題の本文としてチェック項目を描く。
#[cfg(test)]
fn body_text<'a>(
    description: &'a str,
    markdown: bool,
    width: u16,
    color: bool,
    keys: &[&str],
) -> Text<'a> {
    body_text_with_images(description, markdown, true, width, color, keys, &[]).0
}

/// `body_text` に、チェック項目を描くか（`markdown_text` の `tasks`）と本文の中に出す画像（`markdown_text` の `images`）を渡す。
fn body_text_with_images<'a>(
    description: &'a str,
    markdown: bool,
    tasks: bool,
    width: u16,
    color: bool,
    keys: &[&str],
    images: &[BodyTextImage],
) -> (Text<'a>, Vec<ImagePosition>) {
    let (mut text, positions) = if markdown {
        markdown_text(description, tasks, width, color, keys, images)
    } else {
        (Text::raw(description), Vec::new())
    };
    let no_color = |style: Style| Style {
        fg: None,
        bg: None,
        ..style
    };
    for line in &mut text.lines {
        for span in &mut line.spans {
            // Markdown の文字参照（`&#x1b;` など）は整形で制御文字に戻るので、もう一度無害化する。
            if markdown && span.content.chars().any(char::is_control) {
                span.content = sanitize(&span.content).into();
            }
            if span.content.contains('\t') {
                span.content = span.content.replace('\t', TAB).into();
            }
            if !color {
                span.style = no_color(span.style);
            }
        }
        if !color {
            line.style = no_color(line.style);
        }
    }
    if !color {
        text.style = no_color(text.style);
    }
    (text, positions)
}

/// API の日時（RFC 3339、例 `2026-12-01T00:00:00Z`）を JST の `2026-12-01 09:00` にする。読めなければ値のまま出す。
fn jst(value: &str) -> String {
    const JST: UtcOffset = match UtcOffset::from_hms(9, 0, 0) {
        Ok(offset) => offset,
        Err(_) => panic!("JST の時差"),
    };
    match OffsetDateTime::parse(value, &Rfc3339) {
        Ok(t) => {
            let t = t.to_offset(JST);
            format!(
                "{:04}-{:02}-{:02} {:02}:{:02}",
                t.year(),
                u8::from(t.month()),
                t.day(),
                t.hour(),
                t.minute()
            )
        }
        Err(_) => one_line(value),
    }
}

/// API の日時を JST に変換した日付（`2026-12-01`）にする。読めなければ値のまま出す。
fn jst_date(value: &str) -> String {
    let t = jst(value);
    if OffsetDateTime::parse(value, &Rfc3339).is_ok() {
        t.chars().take(10).collect()
    } else {
        t
    }
}

fn draw_footer(frame: &mut Frame, state: &State, area: Rect, style: &Styles) {
    if let Some(form) = &state.create {
        frame.render_widget(Line::raw(create_keys(form)), area);
        return;
    }
    // 送信中と結果の段階は、裏の取り直しのエラーより案内を先に出す（受け付けるキーが変わるため）。
    let checklist_keys = match state.checklist.as_ref().map(|p| &p.stage) {
        Some(ChecklistStage::Sending(_)) => {
            Some(" 送信中…  Ctrl+C 終了（結果は分からなくなります）")
        }
        Some(ChecklistStage::Done(_)) => Some(" Esc 閉じる  Ctrl+C 終了"),
        _ => None,
    };
    let related_keys = match state.related_edit.as_ref().map(|e| (&e.stage, e.change)) {
        Some((RelatedStage::Sending(_), _)) => {
            Some(" 送信中…  Ctrl+C 終了（結果は分からなくなります）")
        }
        Some((RelatedStage::Done(_), _)) => Some(" Esc 閉じる  Ctrl+C 終了"),
        Some((RelatedStage::Searching(_), _)) => {
            Some(" 探しています…  Esc 入力へ戻る  Ctrl+C 終了")
        }
        _ => None,
    };
    let delete_keys = match state.attachment_delete.as_ref().map(|d| &d.stage) {
        Some(AttachmentDeleteStage::Sending(_)) => {
            Some(" 送信中…  Ctrl+C 終了（結果は分からなくなります）")
        }
        Some(AttachmentDeleteStage::Done(_)) => Some(" Esc 閉じる  Ctrl+C 終了"),
        _ => None,
    };
    if let Some(keys) = checklist_keys.or(related_keys).or(delete_keys) {
        frame.render_widget(Line::raw(keys), area);
        return;
    }
    let line = match (&state.error, state.focus) {
        (Some(message), _) => Line::styled(format!(" {}", one_line(message)), style.error),
        (None, _) if state.search.is_none() && state.notice.is_some() => Line::raw(format!(
            " {}",
            one_line(state.notice.as_deref().unwrap_or_default())
        )),
        (None, _)
            if state
                .search
                .as_ref()
                .is_some_and(|d| d.field == SearchField::Keyword) =>
        {
            Line::raw(" 文字を入力  Tab/Shift+Tab 項目  Enter 検索  Esc 取消  Ctrl+C 終了")
        }
        (None, _)
            if state
                .search
                .as_ref()
                .is_some_and(|d| d.field == SearchField::AllProjects) =>
        {
            Line::raw(
                " Space 選択  Tab/Shift+Tab/Shift+英字 項目  Enter 検索  Esc 取消  Ctrl+C 終了",
            )
        }
        (None, _) if state.search.is_some() => Line::raw(
            " ↑↓/jk 候補  ←→/hl 列  Space 選択  Tab/Shift+Tab/Shift+英字 項目  Enter 検索  Esc 取消  Ctrl+C 終了",
        ),
        (None, Focus::Projects) if state.issue_list.is_some() => {
            Line::raw(" 文字で絞り込み ↑↓選択 Enter開く Esc消す/閉じる Ctrl+C終了")
        }
        (None, Focus::Projects) => Line::raw(" 文字で絞り込み ↑↓選択 Enter開く Esc消す Ctrl+C終了"),
        (None, _) if state.related_edit.is_some() => Line::raw(
            match state.related_edit.as_ref().map(|e| (&e.stage, e.change)) {
                Some((RelatedStage::Choosing, _)) => " ↑↓選択 Enter選ぶ Esc入力へ戻る Ctrl+C終了",
                Some((RelatedStage::Confirming, RelatedChange::Add)) => {
                    " y 送信  n/Esc 一覧へ戻る  Ctrl+C 終了"
                }
                Some((RelatedStage::Confirming, RelatedChange::Remove)) => {
                    " y 送信  n/Esc 取消  Ctrl+C 終了"
                }
                _ => " 文字を入力  Enter 探す  Esc 取消  Ctrl+C 終了",
            },
        ),
        (None, _) if state.attachment_delete.is_some() => {
            Line::raw(" y 送信  n/Esc 取消  Ctrl+C 終了")
        }
        (None, _)
            if state
                .links
                .as_ref()
                .is_some_and(|p| p.tab == LinkTab::Attachments) =>
        {
            // `a` の行き先は、`l` を押したときのフォーカスで変わる。
            let add = if state.focus == Focus::Comments {
                "aコメントで追加"
            } else {
                "a本文に追加"
            };
            Line::raw(format!(
                " ↑↓選択 []タブ {add} dダウンロード y記述をコピー x削除 Esc閉じる Ctrl+C終了"
            ))
        }
        (None, _) if state.links.is_some() => {
            let attachment = state.links.as_ref().is_some_and(|p| {
                p.tab == LinkTab::Links
                    && matches!(
                        p.links.get(p.cursor).map(|l| &l.target),
                        Some(LinkTarget::Attachment { .. })
                    )
            });
            let tab = state.links.as_ref().map(|p| p.tab);
            let extra = if attachment {
                " dダウンロード y記述をコピー"
            } else if tab == Some(LinkTab::Family) {
                " a子課題追加"
            } else if tab == Some(LinkTab::Related) {
                " a関連追加 d関連解除"
            } else {
                ""
            };
            Line::raw(format!(
                " ↑↓選択 []タブ Enter開く{extra} Esc閉じる Ctrl+C終了"
            ))
        }
        (None, _) if state.checklist.is_some() => {
            Line::raw(" ↑↓選択 Space切替 Enter送信 Esc捨てて閉じる Ctrl+C終了")
        }
        (None, _) if state.help.is_some() => Line::raw(HELP_FOOTER),
        // 100 列に収まるよう主要なキーだけを出す（残りは `?` のヘルプ）。`↑↓` は「移動」と短く書く。
        (None, Focus::Issues) => Line::raw(
            " ↑↓移動 Enter詳細 ←→ページ /検索 Ctrl+Pプロジェクト c作成 u更新 oブラウザ yコピー ?ヘルプ q終了",
        ),
        (None, Focus::Detail) => Line::raw(format!(
            " ↑↓移動 Tab切替 lリンク{} tチェック Esc一覧 u更新 a追加 oブラウザ yコピー ?ヘルプ q終了",
            back_hint(state)
        )),
        (None, Focus::Comments) => Line::raw(format!(
            " ←→前後 ↑↓移動 Tab切替 lリンク{} e編集 a追加 Esc一覧 oブラウザ yコピー ?ヘルプ q終了",
            back_hint(state)
        )),
    };
    frame.render_widget(line, area);
}

/// ヘルプを開いている間の案内。
const HELP_FOOTER: &str = " ↑↓選択 Enter実行 Esc/?閉じる Ctrl+C終了";

/// 履歴があるときだけ出す `BS戻る` の案内（前に空白を付ける）。
fn back_hint(state: &State) -> &'static str {
    if state.history.is_empty() {
        ""
    } else {
        " BS戻る"
    }
}

/// 作成と更新のフォームのキーの案内。
fn create_keys(form: &CreateForm) -> &'static str {
    match form.stage {
        CreateStage::Discarding => " y 破棄して閉じる  n/Esc 入力へ戻る  Ctrl+C 終了",
        CreateStage::Confirming => " y 送信  n/Esc 入力へ戻る  Ctrl+C 終了",
        CreateStage::Sending(_) => " 送信中…  Ctrl+C 終了（結果は分からなくなります）",
        CreateStage::Done(_) => " Esc 閉じる  Ctrl+C 終了",
        CreateStage::Editing => match form.field {
            CreateField::Summary | CreateField::StartDate | CreateField::DueDate => {
                " 文字を入力  Tab/Shift+Tab 項目  Opt+E 本文を編集  Enter 確認へ  Esc 取消  Ctrl+C 終了"
            }
            CreateField::Attachments if form.attachments.checking.is_some() => {
                " 確認中…  Esc 入力をやめる  Ctrl+C 終了"
            }
            CreateField::Attachments if form.attachments.path.is_some() => {
                " パスを入力（貼付け可）  Enter 一覧に加える  Esc 入力をやめる  Ctrl+C 終了"
            }
            CreateField::Attachments => {
                " a 追加  d 外す  ↑↓/jk 選択  Tab/Shift+Tab/Shift+英字 項目  Enter 確認へ  Esc 取消  Ctrl+C 終了"
            }
            CreateField::Description => {
                " e editor で編集  Tab/Shift+Tab/Shift+英字 項目  Enter 確認へ  Esc 取消  Ctrl+C 終了"
            }
            _ => {
                " ↑↓/jk 候補  ←→/hl 列  Space 選択  Tab/Shift+Tab/Shift+英字 項目  Enter 確認  Esc 取消  Ctrl+C 終了"
            }
        },
    }
}

/// 1行に出す文字列。制御文字を無害化し、改行とタブを空白にする。
fn one_line(text: &str) -> String {
    sanitize(text).replace(['\n', '\t'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// テストのスペースの URL（架空の host）。
    const SPACE_URL: &str = "https://space.example.com";
    use crate::Write;
    use crate::attachment::LocalFile;
    use crate::config::IssueCreateSettings;
    use crate::tui::state::{
        Candidate, ChildIssueSummary, CommentPage, CreateCandidates, CreateOptions, DetailTarget,
        Effect, HelpKey, IssuePage, IssueRow, Msg, NewIssue, Project, Resolved, Startup,
        UpdateOptions, WriteFailure, add_child_refusal, description_diff,
    };
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    fn change_field_name_maps_known_fields_to_japanese_and_keeps_others() {
        let cases = [
            ("summary", "件名"),
            ("description", "詳細"),
            ("status", "状態"),
            ("limitDate", "期限日"),
            ("startDate", "開始日"),
            ("assigner", "担当者"),
            ("issueType", "種別"),
            ("priority", "優先度"),
            ("milestone", "マイルストーン"),
            ("component", "カテゴリー"),
            ("version", "発生バージョン"),
            ("resolution", "完了理由"),
            ("estimatedHours", "予定時間"),
            ("actualHours", "実績時間"),
            ("attachment", "添付ファイル"),
            ("customField", "customField"),
        ];
        for (field, name) in cases {
            assert_eq!(change_field_name(field), name, "{field}");
        }
    }

    #[test]
    fn jst_adds_nine_hours_to_api_time() {
        assert_eq!(jst("2026-12-01T00:00:00Z"), "2026-12-01 09:00");
        assert_eq!(jst("2026-12-01T15:30:59Z"), "2026-12-02 00:30");
        assert_eq!(jst("壊れた値"), "壊れた値");
    }

    #[test]
    fn jst_date_is_the_date_in_jst() {
        assert_eq!(jst_date("2026-12-20T00:00:00Z"), "2026-12-20");
        assert_eq!(jst_date("2026-12-01T15:30:00Z"), "2026-12-02");
        assert_eq!(jst_date("2026-12-31"), "2026-12-31");
        assert_eq!(jst_date(""), "");
    }

    #[test]
    fn badge_uses_backlog_color_and_only_brackets_without_color() {
        assert_eq!(rgb("#7ea800"), Some(Color::Rgb(0x7e, 0xa8, 0x00)));
        assert_eq!(rgb("#ED8077"), Some(Color::Rgb(0xed, 0x80, 0x77)));
        for broken in ["", "7ea800", "#7ea80", "#7ea8000", "#gggggg", "#７ea80"] {
            assert_eq!(rgb(broken), None, "{broken}");
        }
        let colored = badge("バグ", "#990000", true);
        assert_eq!(colored.content, " バグ ");
        assert_eq!(colored.style.bg, Some(Color::Rgb(0x99, 0, 0)));
        assert_eq!(colored.style.fg, Some(Color::Rgb(255, 255, 255)));
        // 読めない色は色なし、`NO_COLOR` は文字だけ。
        for (backlog_color, color) in [("red", true), ("#990000", false)] {
            let plain = badge("バグ\u{1b}", backlog_color, color);
            assert_eq!(plain.content, "[バグ\\u{1b}]");
            assert_eq!(plain.style, Style::new());
        }
    }

    #[test]
    fn priority_arrow_uses_the_priority_id_and_no_color_without_color() {
        for (id, arrow, rgb) in [
            (2, "↑", Color::Rgb(0xc4, 0x37, 0x64)),
            (3, "→", Color::Rgb(0x58, 0x70, 0xd5)),
            (4, "↓", Color::Rgb(0x67, 0x92, 0x7d)),
        ] {
            let colored = priority_arrow(Some(id), true).unwrap();
            assert_eq!(colored.content, arrow);
            assert_eq!(colored.style, Style::new().fg(rgb));
            let plain = priority_arrow(Some(id), false).unwrap();
            assert_eq!(plain.content, arrow);
            assert_eq!(plain.style, Style::new());
        }
        for id in [Some(1), Some(51), None] {
            assert_eq!(priority_arrow(id, true), None, "{id:?}");
            assert_eq!(priority_arrow(id, false), None, "{id:?}");
        }
    }

    /// プロジェクトを開き、課題1件の一覧が届き、その課題を Enter で開いて詳細が届いた状態（詳細の画面）。
    fn state_with_detail(markdown: bool, description: &str) -> State {
        let (mut state, effects) = State::new(
            Startup::Popup { notice: None },
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        let [Effect::FetchProjects { generation }, Effect::FetchMyself] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let project = Project {
            id: 1,
            key: "AAA".to_string(),
            name: "名前".to_string(),
            markdown,
            subtasking_enabled: true,
            grandchild_issue_enabled: true,
        };
        state.update(Msg::ProjectsLoaded {
            generation: *generation,
            result: Ok(("スペース".to_string(), vec![project.clone()])),
        });
        let effects = state.update(Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)));
        let [Effect::ResolveProject { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let effects = state.update(Msg::ProjectResolved {
            generation: *generation,
            result: Ok(Resolved {
                project,
                status_ids: Vec::new(),
                open_status_ids: vec![11, 12],
            }),
        });
        let [
            Effect::FetchIssues { target, .. },
            Effect::SaveLastProject { .. },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        state.update(Msg::IssuesLoaded {
            target: *target,
            result: Ok(IssuePage {
                issues: vec![IssueRow {
                    id: 1,
                    key: "AAA-1".to_string(),
                    project_id: 1,
                    issue_type: "タスク".to_string(),
                    issue_type_color: "#7ea800".to_string(),
                    status: "未対応".to_string(),
                    status_color: "#ed8077".to_string(),
                    priority: "中".to_string(),
                    priority_id: Some(3),
                    assignee: String::new(),
                    updated: "2026-12-01T00:00:00Z".to_string(),
                    summary: "件名".to_string(),
                    categories: Vec::new(),
                    milestones: Vec::new(),
                    start_date: String::new(),
                    due_date: String::new(),
                    created_user: String::new(),
                    created: String::new(),
                    parent_issue_id: None,
                    status_id: Some(1),
                    child_issue_summary: None,
                }],
                total: Some(1),
            }),
        });
        let effects = state.update(Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)));
        let Some(target) = effects.iter().find_map(|e| match e {
            Effect::FetchIssueDetail { target } => Some(target.clone()),
            _ => None,
        }) else {
            panic!("{effects:?}");
        };
        let target: DetailTarget = target;
        state.update(Msg::IssueDetailLoaded {
            target,
            result: Ok(IssueDetail {
                id: 1,
                key: "AAA-1".to_string(),
                summary: "件名\u{1b}[31m".to_string(),
                issue_type: "タスク".to_string(),
                issue_type_color: "#7ea800".to_string(),
                status: "未対応".to_string(),
                status_color: "#ed8077".to_string(),
                status_id: Some(1),
                priority: "中".to_string(),
                priority_id: Some(3),
                assignee: String::new(),
                categories: Vec::new(),
                milestones: vec!["v1\u{1b}".to_string(), "v2".to_string()],
                resolution: String::new(),
                estimated_hours: "1.5".to_string(),
                actual_hours: String::new(),
                start_date: "2026-11-30T15:30:00Z".to_string(),
                due_date: String::new(),
                created_user: "作成\u{1b}者".to_string(),
                created: "2026-12-01T15:30:00Z".to_string(),
                description: description.to_string(),
                attachments: Vec::new(),
                parent_issue_id: None,
            }),
        });
        state
    }

    /// 詳細の画面は詳細とコメントのパネルが縦に並ぶので、詳細の本文とコメントが収まる高さで描く。
    fn screen(state: &State) -> String {
        sized_screen(state, 100, 80)
    }

    fn sized_screen(state: &State, width: u16, height: u16) -> String {
        buffer_text(&draw_buffer(state, width, height, true))
    }

    fn draw_buffer(state: &State, width: u16, height: u16, color: bool) -> ratatui::buffer::Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                draw(frame, state, color);
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn buffer_text(buffer: &ratatui::buffer::Buffer) -> String {
        // 全角の文字の後ろの、埋めのセルは飛ばす。
        let mut out = String::new();
        for y in 0..buffer.area.height {
            let mut x = 0;
            while x < buffer.area.width {
                let symbol = buffer[(x, y)].symbol();
                out.push_str(symbol);
                x += u16::try_from(Line::raw(symbol).width().max(1)).unwrap();
            }
            out.push('\n');
        }
        out
    }

    /// `xs` の各セルの文字と背景の色。全角の文字の後ろの埋めのセルは飛ばす。
    fn badge_colors(
        buffer: &ratatui::buffer::Buffer,
        y: u16,
        xs: std::ops::Range<u16>,
    ) -> Vec<(Option<Color>, Option<Color>)> {
        let mut out = Vec::new();
        let mut x = xs.start;
        while x < xs.end {
            let cell = &buffer[(x, y)];
            out.push((cell.style().fg, cell.style().bg));
            x += u16::try_from(Line::raw(cell.symbol()).width().max(1)).unwrap();
        }
        out
    }

    const BODY: &str = "## 見出し\n\n- 項目\n\n| 列A | 列B |\n| --- | --- |\n| 値1 | 値2 |\n\n```\nlet x = 1;\n```\n\n終わり\u{1b}[2J 参照&#x1b;[1m";

    #[test]
    fn markdown_project_body_is_formatted() {
        let screen = screen(&state_with_detail(true, BODY));
        // 表は罫線で囲まれ、記号の行 `| --- |` は出ない。
        assert!(screen.contains("│ 列A │ 列B │"), "{screen}");
        assert!(!screen.contains("| --- |"), "{screen}");
        // 見出しの `#` は出さない（`NO_COLOR` では残る。`markdown_headings_*` のテスト）。
        assert!(screen.contains("│見出し "), "{screen}");
        assert!(!screen.contains("## 見出し"), "{screen}");
        assert!(screen.contains("let x = 1;"), "{screen}");
        // 制御文字は見える表記になる。
        assert!(screen.contains("終わり\\u{1b}[2J"), "{screen}");
        // 文字参照から戻った制御文字も、見える表記になる。
        assert!(screen.contains("参照\\u{1b}[1m"), "{screen}");
        assert!(screen.contains("件名\\u{1b}[31m"), "{screen}");
        assert!(
            screen.contains("作成者 作成\\u{1b}者  登録日 2026-12-02 00:30"),
            "{screen}"
        );
    }

    /// 各行の文字列。
    fn text_lines(text: &Text) -> Vec<String> {
        text.lines.iter().map(ToString::to_string).collect()
    }

    /// 文字列が `content` の span と、その行の style を重ねた style。
    fn span_style(text: &Text, content: &str) -> Style {
        text.lines
            .iter()
            .find_map(|line| {
                line.spans
                    .iter()
                    .find(|s| s.content == content)
                    .map(|s| line.style.patch(s.style))
            })
            .unwrap_or_else(|| panic!("{content} がない: {:?}", text_lines(text)))
    }

    #[test]
    fn markdown_line_breaks_inside_blocks_are_kept() {
        let src = "段落1\n段落2 `code\nspan` 後\n行末\\\n次\n\n> 引用1\n> 引用2\n\n- 項目1\n  続き";
        for color in [true, false] {
            let lines = text_lines(&body_text(src, true, 40, color, &[]));
            assert_eq!(
                lines,
                [
                    "段落1",
                    "段落2 code span 後",
                    "行末",
                    "次",
                    "",
                    "> 引用1",
                    "> 引用2",
                    "",
                    "● 項目1",
                    "  続き",
                ]
            );
        }
    }

    #[test]
    fn markdown_headings_hide_marker_with_color_and_keep_it_without() {
        let src = "# 大見出し\n\n## 見出し";
        let text = body_text(src, true, 40, true, &[]);
        assert_eq!(text_lines(&text), ["大見出し", "", "見出し"]);
        let h1 = span_style(&text, "大見出し");
        let h2 = span_style(&text, "見出し");
        for h in [h1, h2] {
            assert!(h.add_modifier.contains(Modifier::BOLD));
            assert!(!h.add_modifier.contains(Modifier::UNDERLINED));
            assert!(h.fg.is_some());
        }
        assert_ne!(h1.fg, h2.fg);

        let text = body_text(src, true, 40, false, &[]);
        assert_eq!(text_lines(&text), ["# 大見出し", "", "## 見出し"]);
        let h2 = span_style(&text, "見出し");
        assert_eq!((h2.fg, h2.bg), (None, None));
    }

    #[test]
    fn markdown_top_level_rule_fills_width_and_nested_rules_stay() {
        let src = "前\n\n---\n\n- ***\n\n> ---\n\n後\n\n***";
        let rule = "─".repeat(20);
        for color in [true, false] {
            let lines = text_lines(&body_text(src, true, 20, color, &[]));
            assert_eq!(
                lines,
                [
                    "前",
                    "",
                    rule.as_str(),
                    "",
                    "● ---",
                    "",
                    "> ---",
                    "",
                    "後",
                    "",
                    rule.as_str(),
                ]
            );
        }
    }

    #[test]
    fn markdown_quote_table_and_link_keep_their_marks_and_are_colored() {
        let src = "> 引用\n\n| 列A |\n| --- |\n| 値 |\n\n[文字](https://example.com)";
        let text = body_text(src, true, 40, true, &[]);
        let lines = text_lines(&text);
        assert!(lines.contains(&"> 引用".to_string()), "{lines:?}");
        assert!(lines.contains(&"│ 列A │".to_string()), "{lines:?}");
        assert!(
            lines.contains(&"文字 (https://example.com)".to_string()),
            "{lines:?}"
        );
        for content in [">", "│", "文字", "https://example.com"] {
            assert!(span_style(&text, content).fg.is_some(), "{content}");
        }

        let text = body_text(src, true, 40, false, &[]);
        assert_eq!(text_lines(&text), lines);
        for content in [">", "│", "文字", "https://example.com"] {
            let style = span_style(&text, content);
            assert_eq!((style.fg, style.bg), (None, None), "{content}");
        }
    }

    #[test]
    fn markdown_reference_links_are_not_resolved() {
        let rule = "─".repeat(20);
        // Backlog と同じく、参照リンクと定義は文字のまま（区切り線の有無、定義がリスト・引用の中でも）。
        assert_eq!(
            text_lines(&body_text(
                "[参照][r] と [r]\n\n[r]: https://r.example",
                true,
                20,
                true,
                &[]
            )),
            ["[参照][r] と [r]", "", "[r]: https://r.example"]
        );
        assert_eq!(
            text_lines(&body_text(
                "[参照][r]\n\n---\n\n[r]: https://r.example",
                true,
                20,
                true,
                &[]
            )),
            ["[参照][r]", "", rule.as_str(), "", "[r]: https://r.example"]
        );
        assert_eq!(
            text_lines(&body_text(
                "[参照][r]\n\n- [r]: https://r.example\n\n> [r]: https://q.example",
                true,
                40,
                true,
                &[]
            )),
            [
                "[参照][r]",
                "",
                "● [r]: https://r.example",
                "",
                "> [r]: https://q.example"
            ]
        );
        // 複数行の定義は文字の段落になり、改行は改行のまま。
        assert_eq!(
            text_lines(&body_text(
                "[r]:\n  https://r.example \"題\"\n\n[参照][r]",
                true,
                40,
                false,
                &[]
            )),
            ["[r]:", "https://r.example \"題\"", "", "[参照][r]"]
        );
        // インラインのリンクは今のまま。
        assert_eq!(
            text_lines(&body_text("[文字](https://u.example)", true, 40, true, &[])),
            ["文字 (https://u.example)"]
        );
    }

    #[test]
    fn markdown_shortcut_and_collapsed_labels_keep_line_breaks_inside() {
        // 参照を解決しないので、ラベルの中の改行も段落の改行として改行する。
        for (src, first) in [
            ("[foo\nbar]\n\n[foo bar]: /u", "[foo"),
            ("[foo\nbar][]\n\n[foo bar]: /u", "[foo"),
        ] {
            let lines = text_lines(&body_text(src, true, 20, true, &[]));
            assert_eq!(lines[0], first, "{src:?}");
            assert!(lines[1].starts_with("bar]"), "{src:?} {lines:?}");
            assert_eq!(lines.last().map(String::as_str), Some("[foo bar]: /u"));
        }
    }

    #[test]
    fn markdown_autolinks_are_colored_like_links() {
        // Markdown のリンクと同じ色。
        let link = span_style(
            &body_text("[文字](https://u.example)", true, 40, true, &[]),
            "文字",
        )
        .fg;
        assert!(link.is_some());
        let src = "見て https://a.example/x?y=1 と a.b@example.com と BLG-1 と UTF-8\n\
                   x[[BLG-2]]y と 日本語BLG-3 と 文字コードはUTF-8です と [[Home]]\n\
                   `https://code.example BLG-4` と [リンク BLG-5](https://l.example)\n\n\
                   ```\nhttps://block.example BLG-6\n```";
        // 課題キーは取得済みのプロジェクトのキー（ここでは `BLG`）のものだけ、前後の文字を問わず色を付ける。
        let text = body_text(src, true, 80, true, &["BLG"]);
        for content in [
            "https://a.example/x?y=1",
            "a.b@example.com",
            "BLG-1",
            "[[BLG-2]]",
            "BLG-3",
        ] {
            assert_eq!(span_style(&text, content).fg, link, "{content}");
        }
        for content in [
            "見て ",
            " と ",
            " と UTF-8",
            "x",
            "y と 日本語",
            " と 文字コードはUTF-8です と [[Home]]",
        ] {
            assert_ne!(span_style(&text, content).fg, link, "{content}");
        }
        // コードスパン・リンク・コードブロックの中は分けない。
        assert!(span_style(&text, "https://code.example BLG-4").bg.is_some());
        assert_eq!(span_style(&text, "リンク BLG-5").fg, link);
        assert_ne!(span_style(&text, "https://block.example BLG-6").fg, link);
        // `[` が3つ続いても2文字目からの `[[BLG-7]]` に色を付け、文字は変えない。
        let triple = body_text("[[[BLG-7]]", true, 40, true, &["BLG"]);
        assert_eq!(span_style(&triple, "[[BLG-7]]").fg, link);
        assert_eq!(span_style(&triple, "[").fg, None);
        assert_eq!(text_lines(&triple), ["[[[BLG-7]]"]);
        // プロジェクトの一覧が空（取得前）なら課題キーに色を付けない。URL とメールアドレスは付ける。
        let text = body_text(src, true, 80, true, &[]);
        assert_eq!(span_style(&text, "https://a.example/x?y=1").fg, link);
        assert_eq!(span_style(&text, "a.b@example.com").fg, link);
        assert_ne!(span_style(&text, " と BLG-1 と UTF-8").fg, link);

        // `NO_COLOR` では自動リンクなし（色なし、span も分けない）。
        let text = body_text(src, true, 80, false, &["BLG"]);
        assert!(
            text.lines
                .iter()
                .flat_map(|l| &l.spans)
                .all(|s| s.style.fg.is_none())
        );
        assert_eq!(
            text.lines[0]
                .spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<Vec<_>>(),
            ["見て https://a.example/x?y=1 と a.b@example.com と BLG-1 と UTF-8"]
        );
    }

    #[test]
    fn markdown_table_title_is_shown_below_the_table() {
        let src = "| 列A | 列B |\n| --- | --- |\n| x || y |\n[タイトル]";
        for color in [true, false] {
            let lines = text_lines(&body_text(src, true, 40, color, &[]));
            let bottom = lines.iter().position(|l| l.starts_with('└')).unwrap();
            assert_eq!(lines[bottom + 1..], ["", "[タイトル]"], "{lines:?}");
            // `||` は結合せず空のセル。
            assert!(
                lines
                    .iter()
                    .any(|l| l.starts_with("│ x ") && l.contains("│  ")),
                "{lines:?}"
            );
        }
        // 引用の中でも容器を壊さない。
        let lines = text_lines(&body_text(
            "> | 列A |\n> | --- |\n> | x |\n> [タイトル]",
            true,
            40,
            true,
            &[],
        ));
        assert_eq!(
            lines.last().map(String::as_str),
            Some("> [タイトル]"),
            "{lines:?}"
        );
        assert!(lines.iter().any(|l| l.starts_with("> └")), "{lines:?}");
    }

    #[test]
    fn markdown_footnotes_resolve_across_top_level_rules() {
        let rule = "─".repeat(20);
        // 定義は元の位置に1回だけ出る。
        assert_eq!(
            text_lines(&body_text(
                "本文[^1]\n\n---\n\n[^1]: 注",
                true,
                20,
                true,
                &[]
            )),
            ["本文[1]", "", rule.as_str(), "", "[1]: 注"]
        );
        assert_eq!(
            text_lines(&body_text(
                "[^1]: 注\n\n---\n\n本文[^1]",
                true,
                20,
                true,
                &[]
            )),
            ["[1]: 注", "", rule.as_str(), "", "本文[1]"]
        );
        // 空の定義が閉じていないコードブロックに入るときは、足さずに整形し直す（脚注は解決しない）。
        // 色ありでは一番外のコードブロックが別の片になるので、`NO_COLOR` で確かめる。
        assert_eq!(
            text_lines(&body_text(
                "[^1]: 注\n\n---\n\n本文[^1]\n\n```\ncode 閉じない",
                true,
                10,
                false,
                &[]
            )),
            [
                "[1]: 注",
                "",
                "─".repeat(10).as_str(),
                "",
                "本文[^1]",
                "",
                "```",
                "code 閉じない",
                "```"
            ]
        );
    }

    /// Feature Map の #54 節の `wi54-body.md` のリスト（Backlog のヘルプの例。loose で空行を含む）。
    const LIST_EXAMPLE: &str = "- 箇条書き1\n\n  段落1\n  - 箇条書き2\n\n    段落2\n    - 箇条書き2-1\n    - 箇条書き2-2\n\n      段落2-2\n\n1. 箇条書き1\n2. 箇条書き2\n   1. 箇条書き2-1\n      1. 箇条書き2-1-1\n";

    #[test]
    fn markdown_top_level_list_is_drawn_with_bullets_and_indent() {
        // 空行は `tui-markdown` の規則と同じ（項目の中の段落の間だけ。入れ子のリストの前と項目の間には入らない）。
        for color in [true, false] {
            assert_eq!(
                text_lines(&body_text(LIST_EXAMPLE, true, 40, color, &[])),
                [
                    "● 箇条書き1",
                    "",
                    "  段落1",
                    "  ○ 箇条書き2",
                    "",
                    "    段落2",
                    "    ▸ 箇条書き2-1",
                    "    ▸ 箇条書き2-2",
                    "",
                    "      段落2-2",
                    "",
                    "1. 箇条書き1",
                    "2. 箇条書き2",
                    "  1. 箇条書き2-1",
                    "    1. 箇条書き2-1-1",
                ]
            );
        }
    }

    #[test]
    fn markdown_list_numbers_are_colored_and_start_from_the_source_number() {
        let src = "3. 三\n4. 四";
        let text = body_text(src, true, 40, true, &[]);
        assert_eq!(text_lines(&text), ["3. 三", "4. 四"]);
        assert!(span_style(&text, "3. ").fg.is_some());
        // `NO_COLOR` では同じ形で色なし。
        let text = body_text(src, true, 40, false, &[]);
        assert_eq!(text_lines(&text), ["3. 三", "4. 四"]);
        assert_eq!(span_style(&text, "3. ").fg, None);
        // 番号の幅によらず、続きの行は 2 桁の字下げ（1 行目の本文より左になる）。
        assert_eq!(
            text_lines(&body_text(
                "9. 九\n   続き\n10. 十\n    続き",
                true,
                40,
                true,
                &[]
            )),
            ["9. 九", "  続き", "10. 十", "  続き"]
        );
    }

    #[test]
    fn markdown_list_items_keep_tasks_loose_lazy_code_and_tables() {
        for color in [true, false] {
            let lines = |src: &str| text_lines(&body_text(src, true, 20, color, &[]));
            // loose（項目の間の空行と第2段落）と lazy な継続行。
            assert_eq!(
                lines("- a\nlazy\n\n- b\n\n  第2段落"),
                ["● a", "  lazy", "● b", "", "  第2段落"]
            );
            // 項目の中のコードブロックは今の `tui-markdown` の表示のまま字下げする。
            assert_eq!(
                lines("- a\n\n  ```\n  x\n  ```\n- b"),
                ["● a", "", "  ```", "  x", "  ```", "● b"]
            );
            // 項目の中の表は字下げを引いた幅（表は幅いっぱいの列を持つので右端が幅に収まる）。
            let table = lines(
                "- 表\n\n  | 列A | 列B |\n  | --- | --- |\n  | 長い長い長い値 | 長い長い長い値 |",
            );
            assert!(
                table.iter().skip(2).all(|l| l.starts_with("  ")),
                "{table:?}"
            );
            assert!(table.iter().any(|l| l.starts_with("  ┌")), "{table:?}");
            assert!(
                table.iter().all(|l| Line::raw(l.as_str()).width() <= 20),
                "{table:?}"
            );
        }
    }

    #[test]
    fn markdown_task_list_items_are_drawn_with_check_symbols() {
        for color in [true, false] {
            let lines = |src: &str| text_lines(&body_text(src, true, 30, color, &[]));
            // コメントの本文（`tasks` が偽）の表示。#73 より前の表示と同じ。
            let comment = |src: &str| {
                text_lines(&body_text_with_images(src, true, false, 30, color, &[], &[]).0)
            };
            assert_eq!(
                lines("- [ ] 未\n- [x] 済み\n- [X] 大文字\n- 普通"),
                ["☐ 未", "☑ 済み", "☑ 大文字", "● 普通"]
            );
            assert_eq!(lines("* [ ] 星\n"), ["☐ 星"]);
            // 番号付きの項目に直接付いた印は文字のまま。番号付きの項目の中の箇条書きは描く。
            let numbered = "1. [ ] 一\n2. [x] 二\n3. 三";
            assert_eq!(lines(numbered), ["1. [ ] 一", "2. [x] 二", "3. 三"]);
            assert_eq!(lines(numbered), comment(numbered));
            assert_eq!(lines("1. 手順\n   - [x] 子"), ["1. 手順", "  ☑ 子"]);
            // 入れ子も同じ規則（字下げは 2 桁）。
            assert_eq!(
                lines("- [ ] 親\n  - [x] 子\n    - [ ] 孫\n  - 普通"),
                ["☐ 親", "  ☑ 子", "    ☐ 孫", "  ○ 普通"]
            );
            // 入れ子のチェックは親の項目に付けない。
            assert_eq!(lines("- 親\n  - [ ] 子"), ["● 親", "  ☐ 子"]);
            // loose（項目の間の空行。印は項目の段落の中）。
            assert_eq!(
                lines("- [ ] 一\n\n- [x] 二\n\n  第2段落"),
                ["☐ 一", "☑ 二", "", "  第2段落"]
            );
            // 引用の中の箇条書きは、引用の表示のまま印の位置に記号を出す。項目の中の引用も同じ。
            assert_eq!(
                lines("> - [ ] 引用\n> - [x] 済み"),
                ["> - ☐ 引用", "> - ☑ 済み"]
            );
            assert_eq!(lines("- > - [ ] x"), ["● > - ☐ x"]);
            // 引用の中の番号付き、脚注の定義の中、コードの中は文字のまま（コメントの本文と同じ）。
            let unchanged = |src: &str| {
                assert_eq!(lines(src), comment(src), "{src}");
                assert!(!lines(src).concat().contains(['☐', '☑']), "{src}");
            };
            unchanged("> 1. [ ] 番号");
            unchanged("```\n- [ ] コード\n```");
            unchanged("- 本文[^1]\n\n[^1]: - [ ] 脚注");
            assert_eq!(lines("+ [x]続き"), ["● [x]続き"]);
            assert_eq!(lines("- \\[ ] 文字"), ["● [ ] 文字"]);
            assert_eq!(lines("- [ ] [x] 二つ目"), ["☐ [x] 二つ目"]);
            // 本文に元からある `☐` `☑` と私用領域の文字は記号にしない（私用領域の文字は U+FFFD）。
            assert_eq!(
                lines("- 普通 ☑\n\n段落の ☐ ☑"),
                ["● 普通 ☑", "", "段落の ☐ ☑"]
            );
            assert_eq!(lines("> \u{e000} \u{e001}"), ["> \u{fffd} \u{fffd}"]);
            // 印の後ろはブロック（リスト・見出し・参照リンクの定義・番号付きリスト）の始まりにせず文字のまま。
            assert_eq!(lines("- [ ] - [ ] x"), ["☐ - [ ] x"]);
            assert_eq!(lines("- [ ] # x"), ["☐ # x"]);
            assert_eq!(lines("- [ ] [x]: u"), ["☐ [x]: u"]);
            assert_eq!(lines("- [ ] 1. 手順"), ["☐ 1. 手順"]);
            // 印の後ろで改行した項目と CRLF の本文。
            assert_eq!(lines("- [ ]\n  中身"), ["☐ 中身"]);
            assert_eq!(lines("- [ ] 未\r\n- [x] 済み\r\n"), ["☐ 未", "☑ 済み"]);
            // 印の後ろの空白が多くても出さない。
            assert_eq!(lines("-  [ ]   多い空白"), ["☐ 多い空白"]);
            // 項目の中のコードブロックと lazy な継続行は崩れない（外す字下げの量は記号の後ろの列のまま）。
            assert_eq!(
                lines("- [ ] a\nlazy\n- [x] b\n\n  ```\n  x\n  ```"),
                ["☐ a", "  lazy", "☑ b", "", "  ```", "  x", "  ```"]
            );
            // コメントの本文は今のまま。
            assert_eq!(
                comment("- [ ] 未\n> - [x] 引用"),
                ["● [ ] 未", "", ">[x]  - 引用"]
            );
        }
    }

    #[test]
    fn markdown_task_list_items_color_checked_marks_and_done_text() {
        let gray = Some(Color::Rgb(0x8b, 0x94, 0x9e));
        let green = Some(Color::Rgb(0x7e, 0xe7, 0x87));
        let src = "- [x] 済み **太字** https://example.com/a BL-1\n  続き\n\n  第2段落\n  - [ ] 未の子\n- [ ] 未\n- 普通 ☑";
        let text = body_text(src, true, 60, true, &["BL"]);
        assert_eq!(
            text_lines(&text),
            [
                "☑ 済み 太字 https://example.com/a BL-1",
                "  続き",
                "",
                "  第2段落",
                "  ☐ 未の子",
                "☐ 未",
                "● 普通 ☑"
            ]
        );
        assert_eq!(span_style(&text, "☑ ").fg, green);
        assert_eq!(span_style(&text, "☐ ").fg, None);
        // 済みの項目の印のある段落は灰色（リンクと課題キーも）。太字は残す。2 つ目の段落と未の子は今の色。
        for content in ["済み ", "太字", "https://example.com/a", "BL-1", "続き"] {
            assert_eq!(span_style(&text, content).fg, gray, "{content}");
        }
        assert!(
            span_style(&text, "太字")
                .add_modifier
                .contains(Modifier::BOLD)
        );
        assert_eq!(span_style(&text, "第2段落").fg, None);
        assert_eq!(span_style(&text, "未の子").fg, None);
        assert_eq!(span_style(&text, "未").fg, None);
        // 本文に元からある `☑` には色を付けない。
        assert_eq!(span_style(&text, "普通 ☑").fg, None);
        // 済みの親の直後の未の子は今の色。
        let text = body_text("- [x] 親\n  - [ ] 子\n\n段落の ☑", true, 60, true, &[]);
        assert_eq!(text_lines(&text), ["☑ 親", "  ☐ 子", "", "段落の ☑"]);
        assert_eq!(span_style(&text, "親").fg, gray);
        assert_eq!(span_style(&text, "子").fg, None);
        assert_eq!(span_style(&text, "段落の ☑").fg, None);
        // 行をまたぐインラインコードで表示が 1 行の済みの親でも、直後の未の子は今の色。
        let text = body_text("- [x] a `c\n  d`\n  - [ ] 子", true, 60, true, &[]);
        assert_eq!(text_lines(&text)[1], "  ☐ 子");
        assert_eq!(span_style(&text, "☐ ").fg, None);
        assert_eq!(span_style(&text, "子").fg, None);

        // 引用の中: `☑` は緑、済みの記号の後ろから行の終わりまで灰色。未は引用の色のまま。
        let text = body_text("> - [x] 済み [[BL-2]]\n> - [ ] 未", true, 60, true, &["BL"]);
        assert_eq!(text_lines(&text), ["> - ☑ 済み [[BL-2]]", "> - ☐ 未"]);
        assert_eq!(span_style(&text, "☑").fg, green);
        assert_eq!(span_style(&text, " 済み ").fg, gray);
        assert_eq!(span_style(&text, "[[BL-2]]").fg, gray);
        assert_eq!(span_style(&text, "☐").fg, gray);

        // `NO_COLOR` では同じ形で色がない。
        for src in [src, "> - [x] 済み [[BL-2]]\n> - [ ] 未"] {
            let colored = body_text(src, true, 60, true, &["BL"]);
            let plain = body_text(src, true, 60, false, &["BL"]);
            assert_eq!(text_lines(&plain), text_lines(&colored));
            assert!(
                plain
                    .lines
                    .iter()
                    .all(|l| l.style.fg.is_none() && l.spans.iter().all(|s| s.style.fg.is_none())),
                "{src}"
            );
        }
    }

    #[test]
    fn markdown_long_task_list_items_wrap_with_two_column_indent() {
        let src = "- [ ] 全角の長い項目の文字が続きとても長い ascii words here\n  - [x] 入れ子の項目も長くて折り返す全角の文字列\n\n1. 番号付き\n   - [x] 番号付きの中の長い項目も折り返す全角の文字列";
        for color in [true, false] {
            let lines = text_lines(&body_text(src, true, 16, color, &[]));
            assert!(
                lines.iter().all(|l| Line::raw(l.as_str()).width() <= 16),
                "{lines:?}"
            );
            assert!(lines[0].starts_with("☐ 全"), "{lines:?}");
            let nested = lines.iter().position(|l| l.starts_with("  ☑ ")).unwrap();
            let blank = lines.iter().position(String::is_empty).unwrap();
            assert_eq!(lines[blank + 1], "1. 番号付き", "{lines:?}");
            assert!(lines[blank + 2].starts_with("  ☑ "), "{lines:?}");
            assert!(nested > 1 && blank > nested + 1, "{lines:?}");
            // 1 行目の続きは 2 桁、入れ子の続きは 4 桁の字下げ（文字は記号の後ろの 3 桁目からの列と揃う）。
            assert!(
                lines[1..nested]
                    .iter()
                    .all(|l| l.starts_with("  ") && !l.starts_with("   ")),
                "{lines:?}"
            );
            assert!(
                lines[nested + 1..blank]
                    .iter()
                    .chain(&lines[blank + 3..])
                    .all(|l| l.starts_with("    ") && !l.starts_with("     ")),
                "{lines:?}"
            );
            // 文字は失わず、原文の印は出さない。
            let joined: String = lines
                .concat()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            assert!(joined.contains("続きとても長いasciiwordshere"), "{joined}");
            assert!(joined.contains("全角の文字列"), "{joined}");
            assert!(!joined.contains('['), "{joined}");
        }
    }

    #[test]
    fn markdown_long_list_items_wrap_with_indent() {
        let src = "- 全角の長い項目の文字が続く とても長い ascii words here\n  - 入れ子の項目も長くて折り返す全角の文字列";
        for color in [true, false] {
            let text = body_text(src, true, 16, color, &[]);
            let lines = text_lines(&text);
            assert!(lines.len() > 4, "{lines:?}");
            assert!(
                lines.iter().all(|l| Line::raw(l.as_str()).width() <= 16),
                "{lines:?}"
            );
            assert!(lines[0].starts_with("● "), "{lines:?}");
            let nested = lines.iter().position(|l| l.starts_with("  ○ ")).unwrap();
            assert!(
                lines[1..nested]
                    .iter()
                    .all(|l| l.starts_with("  ") && !l.starts_with("   ")),
                "{lines:?}"
            );
            assert!(
                lines[nested + 1..].iter().all(|l| l.starts_with("    ")),
                "{lines:?}"
            );
            // 文字は失わない（空白の位置で切った行の末尾の空白は残る）。
            let joined: String = lines
                .iter()
                .map(|l| l.trim_start_matches(['●', '○', ' ']))
                .collect();
            assert!(joined.contains("とても長い"), "{joined}");
            assert!(joined.contains("全角の文字列"), "{joined}");
        }
        // 折り返しの後ろの行の自動リンクも色が付く。
        let link = span_style(
            &body_text("[文字](https://u.example)", true, 40, true, &[]),
            "文字",
        )
        .fg;
        let text = body_text(
            "- 全角の長い項目の文字が続く BLG-1",
            true,
            16,
            true,
            &["BLG"],
        );
        let lines = text_lines(&text);
        assert!(
            lines[0].starts_with("● ") && !lines[0].contains("BLG-1"),
            "{lines:?}"
        );
        assert_eq!(span_style(&text, "BLG-1").fg, link, "{lines:?}");
    }

    #[test]
    fn markdown_long_numbered_list_items_wrap_with_two_column_indent() {
        let src = "9. 全角の長い項目の文字が続く とても長い ascii words here\n10. 十番目の項目も長くて折り返す全角の文字列です";
        for color in [true, false] {
            let lines = text_lines(&body_text(src, true, 15, color, &[]));
            assert!(
                lines.iter().all(|l| Line::raw(l.as_str()).width() <= 15),
                "{lines:?}"
            );
            let tenth = lines.iter().position(|l| l.starts_with("10. ")).unwrap();
            assert!(lines[0].starts_with("9. "), "{lines:?}");
            assert!(tenth > 1 && tenth + 1 < lines.len(), "{lines:?}");
            assert!(
                lines[1..tenth]
                    .iter()
                    .chain(&lines[tenth + 1..])
                    .all(|l| l.starts_with("  ") && !l.starts_with("   ")),
                "{lines:?}"
            );
            // 文字は失わない。
            let joined: String = lines
                .iter()
                .flat_map(|l| {
                    l.strip_prefix("9. ")
                        .or(l.strip_prefix("10. "))
                        .unwrap_or(l)
                        .chars()
                })
                .filter(|c| !c.is_whitespace())
                .collect();
            assert_eq!(
                joined,
                "全角の長い項目の文字が続くとても長いasciiwordshere十番目の項目も長くて折り返す全角の文字列です"
            );
        }
    }

    #[test]
    fn markdown_lists_inside_quotes_stay_and_autolinks_are_colored_in_items() {
        for color in [true, false] {
            assert_eq!(
                text_lines(&body_text("> - a\n> - b", true, 20, color, &[])),
                ["> - a", "> - b"]
            );
        }
        let link = span_style(
            &body_text("[文字](https://u.example)", true, 40, true, &[]),
            "文字",
        )
        .fg;
        let text = body_text(
            "- 見て BLG-1 と https://a.example\n  - 入れ子 BLG-2",
            true,
            40,
            true,
            &["BLG"],
        );
        for content in ["BLG-1", "https://a.example", "BLG-2"] {
            assert_eq!(span_style(&text, content).fg, link, "{content}");
        }
    }

    #[test]
    fn markdown_footnotes_resolve_across_lists() {
        let src = "本文[^1]\n\n- 項目[^1]\n\n  [^2]: 注2\n\n後[^2]\n\n[^1]: 注1";
        assert_eq!(
            text_lines(&body_text(src, true, 20, true, &[])),
            [
                "本文[1]",
                "",
                "● 項目[1]",
                "",
                "  [2]: 注2",
                "",
                "後[2]",
                "",
                "[1]: 注1"
            ]
        );
    }

    #[test]
    fn markdown_list_items_ending_with_a_nested_list_and_outer_footnotes_do_not_panic() {
        assert_eq!(
            text_lines(&body_text("[^1]: 注\n\n- a\n  - b", true, 20, true, &[])),
            ["[1]: 注", "", "● a", "  ○ b"]
        );
        assert_eq!(
            text_lines(&body_text(
                "本文[^1]\n\n- a\n  - b[^1]\n\n[^1]: 注",
                true,
                20,
                true,
                &[]
            )),
            ["本文[1]", "", "● a", "  ○ b[1]", "", "[1]: 注"]
        );
    }

    #[test]
    fn markdown_indented_list_items_get_one_marker() {
        for color in [true, false] {
            let lines = |src: &str| text_lines(&body_text(src, true, 20, color, &[]));
            assert_eq!(lines("- a\n    - b"), ["● a", "  ○ b"]);
            assert_eq!(lines(" - a"), ["● a"]);
            assert_eq!(lines("1. a\n  - b"), ["1. a", "", "● b"]);
        }
    }

    #[test]
    fn markdown_list_markers_and_indent_have_no_code_background() {
        let text = body_text("- ```\n  x\n  y\n  ```", true, 20, true, &[]);
        assert_eq!(text_lines(&text), ["● ```", "  x", "  y", "  ```"]);
        let code_bg = span_style(&text, "x").bg;
        assert!(code_bg.is_some());
        assert_eq!(span_style(&text, "y").bg, code_bg);
        assert_eq!(span_style(&text, "● ").bg, None);
        assert_eq!(span_style(&text, "  ").bg, None);
    }

    #[test]
    fn markdown_list_other_markers_and_empty_items() {
        for color in [true, false] {
            let lines = |src: &str| text_lines(&body_text(src, true, 20, color, &[]));
            assert_eq!(lines("* a\n* b"), ["● a", "● b"]);
            assert_eq!(lines("+ a\n+ b"), ["● a", "● b"]);
            assert_eq!(lines("1) a\n2) b"), ["1. a", "2. b"]);
            assert_eq!(lines("-\n- b"), ["● ", "● b"]);
            assert_eq!(lines("-\n  foo"), ["● foo"]);
        }
    }

    /// 幅 `columns` 桁、高さ `height` 行の赤い画像。画像はテストだけ Halfblocks で作る（端末に問い合わせない）。
    fn red_image(columns: u16, height: u16) -> ReadyImage {
        use crate::tui::state::BodyImage;
        use ratatui_image::picker::Picker;
        use ratatui_image::sliced::SlicedProtocol;
        let picker = Picker::halfblocks();
        let font = picker.font_size();
        let image = image::RgbImage::from_pixel(
            u32::from(font.width) * u32::from(columns),
            u32::from(font.height) * u32::from(height),
            image::Rgb([255, 0, 0]),
        );
        ReadyImage {
            image: BodyImage(SlicedProtocol::new(&picker, image.into(), None).unwrap()),
            drawn: false,
        }
    }

    /// 本文が `description` で、添付 `a.png`（id 21）の高さ `height` 行の赤い画像が変換済みの詳細の画面。
    fn state_with_body_image(description: &str, height: u16) -> State {
        let mut state = state_with_detail(true, description);
        state.images.enabled = true;
        state.detail.shown.as_mut().unwrap().attachments = vec![Attachment {
            id: 21,
            name: "a.png".to_string(),
            size: 10,
            ..Attachment::default()
        }];
        state.images.ready.insert((21, 40), red_image(6, height));
        state
    }

    /// 赤い画像のセルがある画面の行。
    fn image_rows(buffer: &ratatui::buffer::Buffer) -> Vec<u16> {
        let red = Color::Rgb(255, 0, 0);
        (0..buffer.area.height)
            .filter(|y| {
                (0..buffer.area.width).any(|x| {
                    let cell = &buffer[(x, *y)];
                    cell.fg == red || cell.bg == red
                })
            })
            .collect()
    }

    /// 画面の行 `y` の赤い画像のセルの桁。
    fn image_columns(buffer: &ratatui::buffer::Buffer, y: u16) -> Vec<u16> {
        let red = Color::Rgb(255, 0, 0);
        (0..buffer.area.width)
            .filter(|x| buffer[(*x, y)].fg == red || buffer[(*x, y)].bg == red)
            .collect()
    }

    fn row_of(buffer: &ratatui::buffer::Buffer, text: &str) -> u16 {
        let screen = buffer_text(buffer);
        let row = screen.lines().position(|l| l.contains(text));
        u16::try_from(row.expect(text)).unwrap()
    }

    #[test]
    fn detail_body_draws_a_ready_image_between_the_words_of_its_line() {
        let state = state_with_body_image("前の文\n左 ![image][a.png] 右\n後の文", 3);
        for color in [true, false] {
            let buffer = draw_buffer(&state, 100, 40, color);
            let before = row_of(&buffer, "前の文");
            // 行が画像の高さに広がり、文字は画像の下端の行に出る。NO_COLOR でも画像を出す。
            assert_eq!(image_rows(&buffer), [before + 1, before + 2, before + 3]);
            assert_eq!(row_of(&buffer, "後の文"), before + 4);
            // 枠の内側は 1 桁目から。`左 ` の後ろに 6 桁の画像、その右に ` 右`。
            for row in image_rows(&buffer) {
                assert_eq!(image_columns(&buffer, row), [4, 5, 6, 7, 8, 9]);
            }
            assert_eq!(buffer[(1, before + 3)].symbol(), "左");
            assert_eq!(buffer[(11, before + 3)].symbol(), "右");
            assert!(!buffer_text(&buffer).contains("![image]"));
        }
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
        let mut limits = ScrollLimits::default();
        terminal
            .draw(|frame| limits = draw(frame, &state, true))
            .unwrap();
        assert_eq!(limits.drawn_images, [(21, 40)]);
        assert!(limits.detail_width > 0);
        // `Span::width` と描画（`CellWidth`）で幅が違う半角の濁点の後ろでも、画像のすぐ右に次の文字が出る。
        let state = state_with_body_image("ｶﾞ![image][a.png]右", 1);
        let buffer = draw_buffer(&state, 100, 40, true);
        let row = row_of(&buffer, "右");
        let last = *image_columns(&buffer, row).last().unwrap();
        assert_eq!(buffer[(last + 1, row)].symbol(), "右");
        // 画像だけの行の後にも空行が入らない（空白だけの行を `Paragraph` が 2 行に数えない）。
        let state = state_with_body_image("![image][a.png]\n![image][a.png]\n後の文", 2);
        let buffer = draw_buffer(&state, 100, 40, true);
        let after = row_of(&buffer, "後の文");
        assert_eq!(
            image_rows(&buffer),
            [after - 4, after - 3, after - 2, after - 1]
        );
    }

    #[test]
    fn detail_body_image_start_counts_wrapped_rows_and_is_clipped_by_scroll() {
        // 前の文は幅で折り返す（2 行）。
        let long = "長い文が続いて本文の幅で折り返す".repeat(8);
        // 後ろに行を足して、スクロールできる長さにする。
        let tail = "\n\n続き".repeat(30);
        let mut state = state_with_body_image(&format!("{long}\n![image][a.png]\n後の文{tail}"), 4);
        let buffer = draw_buffer(&state, 100, 40, true);
        let top = row_of(&buffer, "長い文");
        let rows = image_rows(&buffer);
        assert_eq!(rows.len(), 4);
        // 画像の開始行は、折り返した前の文（2 行以上）の後。
        let start = rows[0] - top;
        assert!(start >= 2, "{rows:?} {top}");
        assert_eq!(row_of(&buffer, "後の文"), rows[3] + 1);
        // スクロールで上の端にかかった画像は、見える行だけ出す。
        state.detail.scroll = start + 2;
        let scrolled = draw_buffer(&state, 100, 40, true);
        assert_eq!(image_rows(&scrolled), [top, top + 1]);
        assert_eq!(row_of(&scrolled, "後の文"), top + 2);
    }

    #[test]
    fn body_and_comment_draw_the_same_image_in_the_size_of_each_place() {
        // 本文の幅は 98 桁。段落は 98 桁、リストは 96 桁、1 列の表は 94 桁。
        let mut state = with_comments(
            state_with_body_image("![image][a.png]\n\n- 項目 ![image][a.png]", 1),
            vec![comment(1, "| h |\n| - |\n| ![image][a.png] |", Vec::new())],
        );
        state.images.ready.clear();
        for (place, columns) in [(98, 9), (96, 7), (94, 5)] {
            let image = red_image(columns, 2);
            state.images.ready.insert((21, place), image);
        }
        let columns = |buffer: &ratatui::buffer::Buffer| -> Vec<(u16, usize)> {
            let row = |y| image_columns(buffer, y);
            let rows = image_rows(buffer).into_iter();
            rows.map(|y| (row(y)[0], row(y).len())).collect()
        };
        let buffer = draw_buffer(&state, 100, 60, true);
        assert_eq!(
            columns(&buffer),
            [(1, 9), (1, 9), (8, 7), (8, 7), (3, 5), (3, 5)]
        );
        let item = row_of(&buffer, "● 項目");
        assert_eq!(image_rows(&buffer)[3], item);
        // 表の縦の罫線は画像の全部の行に、枠の内側の同じ桁に出る。
        for y in &image_rows(&buffer)[4..] {
            assert_eq!(buffer[(1, *y)].symbol(), "│");
            assert_eq!(buffer[(9, *y)].symbol(), "│");
        }
        // 端末を広げた直後は、届くまで前の大きさを出す。
        assert_eq!(columns(&draw_buffer(&state, 120, 60, true)).len(), 6);
        // どの大きさも入らない場所は文字で出す。
        state.images.ready.clear();
        state.images.ready.insert((21, 98), red_image(97, 2));
        let buffer = draw_buffer(&state, 100, 60, true);
        assert_eq!(image_rows(&buffer).len(), 2);
        assert_eq!(buffer_text(&buffer).matches("![image][a.png]").count(), 2);
    }

    #[test]
    fn detail_body_scrolls_to_the_last_line_below_images_in_lists_quotes_and_tables() {
        let long = "長い項目の文が続いて幅で折り返す".repeat(8);
        let src = format!(
            "- {long}\n- ![x][a.png]\n\n> 引用 ![x][a.png]\n\n\
             | h |\n| - |\n| ![x][a.png] |\n\n最後の行"
        );
        let mut state = state_with_body_image(&src, 9);
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut limits = ScrollLimits::default();
        let mut draw_limits = |state: &State| {
            terminal
                .draw(|frame| limits = draw(frame, state, true))
                .unwrap();
            limits.clone()
        };
        let top = row_of(&draw_buffer(&state, 100, 30, true), "● 長い");
        state.detail.scroll = draw_limits(&state).detail;
        let buffer = draw_buffer(&state, 100, 30, true);
        let last = row_of(&buffer, "最後の行");
        // 本文の枠の最下行に最後の行、その上に空行、表の下の罫線、表の中の画像。
        assert_eq!(buffer[(0, last + 1)].symbol(), "└");
        let rows = image_rows(&buffer);
        assert_eq!(
            rows[rows.len() - 9..],
            [11, 10, 9, 8, 7, 6, 5, 4, 3].map(|n| last - n)
        );
        // 折り返した 3 行、画像 9 行、空行、引用の画像 9 行、空行、表の罫線 3 行と見出しと画像 9 行、空行、最後の行。
        let total = 3 + 9 + 1 + 9 + 1 + 4 + 9 + 1 + 1;
        assert_eq!(state.detail.scroll, total - (last + 1 - top));
    }

    #[test]
    fn body_and_comment_keep_an_undrawn_image_as_text_while_a_popup_is_open() {
        // 課題の本文とコメントの両方に同じ画像がある。
        let mut state = with_comments(
            state_with_body_image("![image][a.png]\n後の文", 2),
            vec![comment(1, "![image][a.png]", Vec::new())],
        );
        state.links = Some(LinkPopup {
            tab: LinkTab::Links,
            links: vec![BodyLink {
                target: LinkTarget::Url("https://u.example".to_string()),
                label: None,
            }],
            cursor: 0,
        });
        // リンクのポップアップは本文の領域の中央に 20 行の高さで重なる。本文の先頭の行が上に見えるよう、画面を高くする。
        let buffer = draw_buffer(&state, 100, 60, true);
        assert!(image_rows(&buffer).is_empty());
        // チェックリストのポップアップの間も同じ。
        let links = state.links.take();
        state.checklist = Some(ChecklistPopup {
            key: "AAA-1".to_string(),
            body: String::new(),
            tasks: Vec::new(),
            toggled: Vec::new(),
            cursor: 0,
            stage: ChecklistStage::Editing,
        });
        assert!(image_rows(&draw_buffer(&state, 100, 40, true)).is_empty());
        state.checklist = None;
        state.links = links;
        assert_eq!(buffer_text(&buffer).matches("![image][a.png]").count(), 2);
        // 一度描いた画像は、ポップアップの間も描き続ける。
        state.images.ready.get_mut(&(21, 40)).unwrap().drawn = true;
        let buffer = draw_buffer(&state, 100, 60, true);
        assert_eq!(image_rows(&buffer).len(), 4);
        // 閉じたら、まだ描いていない画像も描く。
        state.images.ready.get_mut(&(21, 40)).unwrap().drawn = false;
        state.links = None;
        assert_eq!(image_rows(&draw_buffer(&state, 100, 40, true)).len(), 4);
    }

    #[test]
    fn comment_image_is_drawn_after_the_heading_and_changes_and_scrolls_with_the_body() {
        // 課題の本文と同じ画像を参照するコメント。変更履歴（1 行目は幅で折り返す）と空行の後に本文が始まる。
        let long = "長い変更後の値が続いて幅で折り返す".repeat(8);
        let changes = vec![
            field("customField", "", &long),
            field("attachment", "", "a.png"),
        ];
        let mut state = with_comments(
            state_with_body_image("![image][a.png]", 3),
            vec![comment(1, "前の文\n左 ![image][a.png] 右\n後の文", changes)],
        );
        state.focus = Focus::Comments;
        let buffer = draw_buffer(&state, 100, 60, true);
        let heading = row_of(&buffer, "書いた人");
        let changed = row_of(&buffer, "添付ファイル  未設定 → a.png");
        assert!(changed > heading + 2, "{}", buffer_text(&buffer));
        let before = row_of(&buffer, "前の文");
        assert_eq!(before, changed + 2);
        // 同じ画像が、課題の本文とコメントの両方に出る。
        let rows = image_rows(&buffer);
        assert_eq!(rows.len(), 6, "{rows:?}");
        assert!(rows[2] < heading);
        assert_eq!(rows[3..], [before + 1, before + 2, before + 3]);
        assert_eq!(image_columns(&buffer, rows[0]), [1, 2, 3, 4, 5, 6]);
        assert_eq!(image_columns(&buffer, rows[3]), [4, 5, 6, 7, 8, 9]);
        assert_eq!(row_of(&buffer, "後の文"), before + 4);

        // スクロールの上限は画像の高さを含み、一番下で最後の行が出る。上の端にかかった画像は見える行だけ出す。
        state.detail.shown.as_mut().unwrap().description = "本文".to_string();
        state.comments.scroll = u16::MAX;
        let mut terminal = Terminal::new(TestBackend::new(100, 25)).unwrap();
        let mut limits = ScrollLimits::default();
        terminal
            .draw(|frame| limits = draw(frame, &state, true))
            .unwrap();
        let buffer = terminal.backend().buffer();
        // 画面の下から、フッター、罫線、後の文。
        assert_eq!(row_of(buffer, "後の文"), 22);
        assert_eq!(image_rows(buffer), [19, 20, 21]);
        assert_eq!(limits.drawn_images, [(21, 40)]);
        // コメントの枠の中は 6 行（17〜22 行目）。
        let total = (before - heading) + 5;
        assert_eq!(limits.comments, total - 6);
        // 上に戻すと、画像の下が切れる。
        state.comments.scroll = limits.comments - 1;
        let buffer = draw_buffer(&state, 100, 25, true);
        assert_eq!(image_rows(&buffer), [20, 21, 22]);
        state.comments.scroll = limits.comments - 2;
        assert_eq!(image_rows(&draw_buffer(&state, 100, 25, true)), [21, 22]);
    }

    #[test]
    fn detail_body_scrolls_to_the_last_line_of_a_long_wrapped_list() {
        let item = "全角の長い項目の文字が続いて幅で折り返す ".repeat(8);
        let mut src: String = (1..=30).map(|n| format!("- {n} {item}\n")).collect();
        src.push_str("- 最後の項目");
        let mut state = state_with_detail(true, &src);
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
        let mut limits = ScrollLimits::default();
        terminal
            .draw(|frame| limits = draw(frame, &state, true))
            .unwrap();
        assert!(limits.detail > 0);
        state.detail.scroll = limits.detail;
        let screen = buffer_text(&draw_buffer(&state, 100, 40, true));
        assert!(screen.contains("● 最後の項目"), "{screen}");
    }

    /// span の文字・前景・背景。
    type SpanColors = (String, Option<Color>, Option<Color>);

    /// 各行の、各 span の文字・前景・背景（行の style を重ねる）。
    fn code_spans(text: &Text) -> Vec<Vec<SpanColors>> {
        text.lines
            .iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|s| {
                        let style = line.style.patch(s.style);
                        (s.content.to_string(), style.fg, style.bg)
                    })
                    .collect()
            })
            .collect()
    }

    /// 行がどれも `width` 桁ちょうどで、全 span に同じ背景があることを確かめ、その背景を返す。
    fn assert_code_block_background(text: &Text, width: usize) -> Color {
        let bg = code_spans(text)[0][0].2.expect("背景がある");
        for (line, spans) in text.lines.iter().zip(code_spans(text)) {
            assert_eq!(line.width(), width, "{:?}", text_lines(text));
            assert!(spans.iter().all(|s| s.2 == Some(bg)), "{spans:?}");
        }
        bg
    }

    #[test]
    fn markdown_top_level_code_block_has_background_margins_language_and_blank_line() {
        let text = body_text(
            "前\n\n```rust\nfn main() {}\n```\n\n後",
            true,
            20,
            true,
            &[],
        );
        let lines = text_lines(&text);
        assert_eq!(
            lines,
            [
                "前",
                "",
                " rust               ",
                " fn main() {}       ",
                "                    ",
                "",
                "後"
            ]
        );
        let code = Text::from(text.lines[2..5].to_vec());
        let bg = assert_code_block_background(&code, 20);
        // 段落の行には背景がない。
        assert_ne!(span_style(&text, "前").bg, Some(bg));
        // 言語名がない（インデントのコードブロックを含む）ときは、上の行が背景だけの行。
        for src in ["```\nx\n```", "    x"] {
            let text = body_text(src, true, 10, true, &[]);
            assert_eq!(
                text_lines(&text),
                ["          ", " x        ", "          "],
                "{src}"
            );
            assert_eq!(assert_code_block_background(&text, 10), bg);
        }
    }

    #[test]
    fn markdown_code_block_wraps_long_wide_and_tab_lines_inside_margins() {
        let text = body_text(
            "```text\nabcdefghijklmnopqrstuvwxyz\n全角の文字が続く行\n\tタブ\n```",
            true,
            12,
            true,
            &[],
        );
        assert_eq!(
            text_lines(&text),
            [
                " text       ",
                " abcdefghij ",
                " klmnopqrst ",
                " uvwxyz     ",
                // 全角は 2 桁。10 桁に 5 文字。
                " 全角の文字 ",
                " が続く行   ",
                // タブは空白 4 桁に置き換えてから折り返す。
                "     タブ   ",
                "            ",
            ]
        );
        assert_code_block_background(&text, 12);
        // 全角が 1 桁だけ余るときは次の行へ送り、余りは背景の空白で埋める。
        let text = body_text("```\na全角の文字が続く\n```", true, 12, true, &[]);
        assert_eq!(
            text_lines(&text),
            [
                "            ",
                " a全角の文  ",
                " 字が続く   ",
                "            "
            ]
        );
        assert_code_block_background(&text, 12);
        let text = body_text("```\nab全角の文字が続く\n```", true, 12, true, &[]);
        assert_eq!(
            text_lines(&text),
            [
                "            ",
                " ab全角の文 ",
                " 字が続く   ",
                "            "
            ]
        );
        assert_code_block_background(&text, 12);
        // 異体字セレクタ（VS16）の付いた文字は、文字列としての幅（2 桁）で数える。
        let text = body_text("```\n⚠\u{fe0f}⚠\u{fe0f}⚠\u{fe0f}\n```", true, 6, true, &[]);
        assert_eq!(text.lines.len(), 4, "{:?}", text_lines(&text));
        assert_code_block_background(&text, 6);
    }

    /// 一番外のコードブロックの、言語名の行と下の空行を除いた、空白でない文字の前景（重なりなし）。
    fn code_fgs(src: &str) -> Vec<Option<Color>> {
        let text = body_text(src, true, 60, true, &[]);
        let mut fgs: Vec<Option<Color>> = code_spans(&text)[1..text.lines.len() - 1]
            .iter()
            .flatten()
            .filter(|s| !s.0.trim().is_empty())
            .map(|s| s.1)
            .collect();
        fgs.sort_by_key(|fg| format!("{fg:?}"));
        fgs.dedup();
        fgs
    }

    #[test]
    fn markdown_code_block_is_highlighted_only_for_a_known_language() {
        let code = "fn main() {\n    let s = \"x\"; // c\n}\n";
        let rust = code_fgs(&format!("```rust\n{code}```"));
        assert!(rust.len() > 2, "{rust:?}");
        assert!(rust.iter().all(Option::is_some), "{rust:?}");
        // info string の最初の語だけを言語名にする。
        assert_eq!(code_fgs(&format!("```rust ignore\n{code}```")), rust);
        // 言語名がない・見つからないときは単色。
        let plain = code_fgs(&format!("```\n{code}```"));
        assert_eq!(plain.len(), 1, "{plain:?}");
        assert!(plain[0].is_some());
        assert_eq!(code_fgs(&format!("```no-such-language\n{code}```")), plain);
        assert_eq!(
            text_lines(&body_text(
                "```no-such-language\nx\n```",
                true,
                22,
                true,
                &[]
            ))[0],
            " no-such-language     "
        );
    }

    #[test]
    fn markdown_code_block_is_highlighted_for_typescript_and_csharp() {
        let typescript =
            "const n: number = 1; // c\nexport function f(s: string) { return \"x\"; }\n";
        let tsx = "const e = <div className=\"x\">{n}</div>; // c\n";
        let csharp = "public class A { int N = 1; string S = \"x\"; } // c\n";
        let plain = code_fgs(&format!("```no-such-language\n{csharp}```"));
        assert_eq!(plain.len(), 1, "{plain:?}");
        for (language, code) in [
            ("ts", typescript),
            ("typescript", typescript),
            ("tsx", tsx),
            ("cs", csharp),
            ("c#", csharp),
            ("csharp", csharp),
            ("CSharp", csharp),
        ] {
            let src = format!("```{language}\n{code}```");
            let colors = code_fgs(&src);
            assert!(colors.len() > 2, "{language}: {colors:?}");
            assert!(colors.iter().all(Option::is_some), "{language}: {colors:?}");
            // 言語名の行は原文の語のまま。
            assert_eq!(
                text_lines(&body_text(&src, true, 22, true, &[]))[0],
                format!(" {language:<20} ")
            );
        }
        // 別名の `csharp` は `cs` と同じ色付け（span ごとの前景が同じ）。
        let spans = |language: &str| {
            let src = format!("```{language}\n{csharp}```");
            code_spans(&body_text(&src, true, 60, true, &[]))[1..].to_vec()
        };
        assert_eq!(spans("csharp"), spans("cs"));
        assert_eq!(spans("CSharp"), spans("cs"));
    }

    #[test]
    fn markdown_code_block_highlighting_is_the_same_when_kept() {
        // 2 回目は保持した色付けを使う。幅を変えても折り返しはやり直す。
        let src = "```rust\nfn kept_highlighting() { let s = \"x\"; }\n```";
        let first = body_text(src, true, 30, true, &[]);
        assert_eq!(body_text(src, true, 30, true, &[]), first);
        assert_eq!(
            text_lines(&body_text(src, true, 60, true, &[]))[1],
            format!(" {:<58} ", "fn kept_highlighting() { let s = \"x\"; }")
        );
    }

    #[test]
    fn markdown_code_block_without_color_keeps_fences_and_no_style() {
        let text = body_text("```rust\nfn main() {}\n```", true, 20, false, &[]);
        assert_eq!(text_lines(&text), ["```rust", "fn main() {}", "```"]);
        assert!(
            code_spans(&text)
                .iter()
                .flatten()
                .all(|s| s.1.is_none() && s.2.is_none())
        );
    }

    #[test]
    fn markdown_code_blocks_inside_lists_and_quotes_keep_the_current_display() {
        let color_bg = code_spans(&body_text("```\nx\n```", true, 20, true, &[]))[0][0].2;
        let list = body_text("- a\n\n  ```rust\n  fn a() {}\n  ```", true, 20, true, &[]);
        assert_eq!(
            text_lines(&list),
            ["● a", "", "  ```rust", "  fn a() {}", "  ```"]
        );
        let quote = body_text("> ```rust\n> fn a() {}\n> ```", true, 20, true, &[]);
        assert_eq!(text_lines(&quote), ["> ```rust", "> fn a() {}", "> ```"]);
        for text in [list, quote] {
            assert!(
                code_spans(&text).iter().flatten().all(|s| s.2 != color_bg),
                "{:?}",
                text_lines(&text)
            );
        }
    }

    #[test]
    fn markdown_code_block_sanitizes_control_characters_before_wrapping() {
        let text = body_text("```\n\u{1b}[31mx\u{7}\n```", true, 12, true, &[]);
        assert_eq!(
            text_lines(&text),
            [
                "            ",
                " \\u{1b}[31m ",
                " x\\u{7}     ",
                "            "
            ]
        );
        assert_code_block_background(&text, 12);
    }

    #[test]
    fn detail_body_scrolls_to_the_last_line_of_a_long_wrapped_code_block() {
        let mut src = String::from("```rust\n");
        // 40 行の画面を確実に超える行数（debug の syntect は遅いので多くしない）。
        for n in 1..=30 {
            src.push_str(&format!(
                "let value_{n} = \"全角の長い文字列が続いて幅で折り返す行\"; // {}\n",
                "x".repeat(60)
            ));
        }
        src.push_str("let last = 0;\n```");
        let mut state = state_with_detail(true, &src);
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
        let mut limits = ScrollLimits::default();
        terminal
            .draw(|frame| limits = draw(frame, &state, true))
            .unwrap();
        assert!(limits.detail > 0);
        state.detail.scroll = limits.detail;
        let screen = buffer_text(&draw_buffer(&state, 100, 40, true));
        assert!(screen.contains(" let last = 0;"), "{screen}");
    }

    #[test]
    fn detail_attributes_show_parent_children_and_related_or_dash_and_blank_while_loading_or_failed()
     {
        let mut state = state_with_detail(true, "本文の行");
        let row = state.issue_list.as_ref().unwrap().pages[&0].issues[0].clone();
        let issue =
            |key: &str, summary: &str, status_id: u64, grandchildren: Option<(u64, u64)>| {
                IssueRow {
                    key: key.to_string(),
                    summary: summary.to_string(),
                    status_id: Some(status_id),
                    child_issue_summary: grandchildren
                        .map(|(closed, total)| ChildIssueSummary { closed, total }),
                    ..row.clone()
                }
            };
        // 親の件名は欄（100 列の端末で右の列の値は 33 桁）に入らないので末尾を `…` にする。
        // 子は完了 1 件・孫 1/2、未完了 1 件・孫なしで、完了数 2、総数 4。
        state.detail.relations = IssueRelations {
            parent: Fetched::Loaded(Some(issue(
                "AAA-9",
                "親の件名がとても長くて欄に入りきらない\u{1b}",
                1,
                None,
            ))),
            children: Fetched::Loaded(vec![
                issue("AAA-2", "子", 4, Some((1, 2))),
                issue("AAA-3", "子", 1, None),
            ]),
            related: Fetched::Loaded(vec![issue("BBB-1", "関連", 1, None); 3]),
        };
        let screen = sized_screen(&state, 100, 40);
        let lines: Vec<&str> = screen.lines().collect();
        assert!(lines[8].starts_with("│完了理由        -"), "{screen}");
        assert!(
            lines[8].ends_with("親課題          AAA-9 親の件名がとても長くて欄に…│"),
            "{screen}"
        );
        assert!(lines[9].starts_with("│子課題          2/4 "), "{screen}");
        assert!(lines[9].contains("関連課題        3 件 "), "{screen}");

        // ないときは `-`。
        state.detail.relations = IssueRelations {
            parent: Fetched::Loaded(None),
            children: Fetched::Loaded(Vec::new()),
            related: Fetched::Loaded(Vec::new()),
        };
        let screen = sized_screen(&state, 100, 40);
        let lines: Vec<&str> = screen.lines().collect();
        assert!(lines[8].contains("親課題          -  "), "{screen}");
        assert!(lines[9].starts_with("│子課題          -  "), "{screen}");
        assert!(lines[9].contains("関連課題        -  "), "{screen}");

        // 取得中と失敗は空欄（エラーも出さない）。
        for relations in [
            IssueRelations::default(),
            IssueRelations {
                parent: Fetched::Failed,
                children: Fetched::Failed,
                related: Fetched::Failed,
            },
        ] {
            state.detail.relations = relations;
            let screen = sized_screen(&state, 100, 40);
            let lines: Vec<&str> = screen.lines().collect();
            assert!(
                lines[8].ends_with("親課題                                           │"),
                "{screen}"
            );
            assert!(
                lines[9].starts_with("│子課題                    "),
                "{screen}"
            );
            assert!(
                lines[9].ends_with("関連課題                                         │"),
                "{screen}"
            );
            assert_eq!(state.error, None);
        }
    }

    #[test]
    fn detail_panel_shows_badges_dates_attributes_then_body() {
        let state = state_with_detail(true, "本文の行");
        let screen = sized_screen(&state, 100, 40);
        let lines: Vec<&str> = screen.lines().collect();
        // 1行目: 種別、キー、開始日（UTC から JST で日付が変わる）、期限日（null）、状態。
        assert!(
            lines[2].starts_with("│ タスク  AAA-1  開始日 2026-12-01  期限日 -   未対応  "),
            "{screen}"
        );
        assert!(lines[3].starts_with("│件名\\u{1b}[31m "), "{screen}");
        assert!(
            lines[4].starts_with("│作成者 作成\\u{1b}者  登録日 2026-12-02 00:30 "),
            "{screen}"
        );
        // 属性の表（2列）。空は `-`。
        assert!(lines[5].contains("優先度          → 中"), "{screen}");
        assert!(lines[5].contains("担当者          -"), "{screen}");
        assert!(lines[6].contains("カテゴリー      -"), "{screen}");
        assert!(
            lines[6].contains("マイルストーン  v1\\u{1b}, v2"),
            "{screen}"
        );
        assert!(lines[7].contains("予定時間        1.5"), "{screen}");
        assert!(lines[7].contains("実績時間        -"), "{screen}");
        assert!(lines[8].contains("完了理由        -"), "{screen}");
        // 親課題・子課題・関連課題（親のない課題で、子と関連は取得中なので空欄）。
        assert!(lines[8].contains("親課題          -"), "{screen}");
        assert!(lines[9].starts_with("│子課題     "), "{screen}");
        assert!(lines[9].contains("関連課題        "), "{screen}");
        // 区切り線の下に本文。見出しは付けない。
        assert!(lines[10].starts_with("│────"), "{screen}");
        assert!(lines[11].starts_with("│本文の行 "), "{screen}");
        // 更新日時は出さない（フッターの `u更新` を除いた詳細のパネルで見る）。
        let panel = lines[1..lines.len() - 1].join("\n");
        assert!(!panel.contains("更新"), "{screen}");

        // バッジの背景は Backlog の色。`NO_COLOR` では `[名前]` の文字だけ。
        let buffer = draw_buffer(&state, 100, 40, true);
        assert_eq!(buffer[(2, 2)].bg, Color::Rgb(0x7e, 0xa8, 0x00));
        // 2行目の件名は太字。
        assert!(buffer[(1, 3)].modifier.contains(Modifier::BOLD));
        let buffer = draw_buffer(&state, 100, 40, false);
        let screen = buffer_text(&buffer);
        assert!(
            screen.contains("│[タスク] AAA-1  開始日 2026-12-01  期限日 -  [未対応]"),
            "{screen}"
        );
        assert_eq!(buffer[(2, 2)].bg, Color::Reset);

        // 優先度の矢印だけ着色し、名前は通常の色。`NO_COLOR` では同じ文字で色なし。
        // 罫線の1桁とラベルの16桁の後ろ（x = 17）が矢印、x = 19 が名前。
        let buffer = draw_buffer(&state, 100, 40, true);
        assert_eq!(buffer[(17, 5)].symbol(), "→");
        assert_eq!(buffer[(17, 5)].fg, Color::Rgb(0x58, 0x70, 0xd5));
        assert_eq!(buffer[(19, 5)].symbol(), "中");
        assert_eq!(buffer[(19, 5)].fg, Color::Reset);
        let buffer = draw_buffer(&state, 100, 40, false);
        assert!(
            buffer_text(&buffer)
                .lines()
                .nth(5)
                .unwrap()
                .contains("優先度          → 中"),
            "{}",
            buffer_text(&buffer)
        );
        assert_eq!(buffer[(17, 5)].symbol(), "→");
        assert_eq!(buffer[(17, 5)].fg, Color::Reset);

        // 表にない優先度の ID は名前だけ。
        let mut state = state;
        state.detail.shown.as_mut().unwrap().priority_id = Some(51);
        let screen = sized_screen(&state, 100, 40);
        let line = screen.lines().nth(5).unwrap();
        assert!(line.contains("優先度          中"), "{screen}");
        assert!(!line.contains('→'), "{screen}");
    }

    #[test]
    fn detail_first_line_moves_dates_to_the_next_line_when_names_are_long() {
        let mut state = state_with_detail(true, "本文");
        let detail = state.detail.shown.as_mut().unwrap();
        detail.issue_type = "とても長い種別の名前がここに入ります".to_string();
        detail.status = "とても長い状態の名前もここに入りますよ".to_string();
        let screen = sized_screen(&state, MIN_WIDTH, 40);
        let lines: Vec<&str> = screen.lines().collect();
        assert!(
            lines[2].starts_with(
                "│ とても長い種別の名前がここに入ります  AAA-1   とても長い状態の名前もここに入りますよ "
            ),
            "{screen}"
        );
        assert!(
            lines[3].starts_with("│開始日 2026-12-01  期限日 - "),
            "{screen}"
        );
        assert!(lines[4].starts_with("│件名"), "{screen}");
    }

    #[test]
    fn backlog_notation_project_body_is_shown_as_is() {
        let body = "* 見出し\n|列A|列B|h\n{code}\nlet x = 1;\n{/code}\n\tタブ";
        let screen = screen(&state_with_detail(false, body));
        assert!(screen.contains("* 見出し"), "{screen}");
        assert!(screen.contains("|列A|列B|h"), "{screen}");
        assert!(screen.contains("{code}"), "{screen}");
        assert!(screen.contains("    タブ"), "{screen}");
        // Markdown として読まれる本文でも、整形しない。
        let screen = super::tests::screen(&state_with_detail(false, BODY));
        assert!(screen.contains("| --- | --- |"), "{screen}");
    }

    /// `state_with_detail` に、選択中の課題のコメント（最新のページ、降順）が届いた状態。
    fn with_comments(mut state: State, newest_first: Vec<Comment>) -> State {
        let target = state.comments.pending.clone().unwrap().target;
        state.update(Msg::CommentsLoaded {
            target,
            result: Ok(CommentPage {
                total: Some(newest_first.len() as u64),
                comments: newest_first,
            }),
        });
        state
    }

    fn comment(id: u64, content: &str, changes: Vec<CommentChange>) -> Comment {
        Comment {
            id,
            author: "書いた人\u{1b}".to_string(),
            author_id: None,
            created: "2026-12-01T15:30:00Z".to_string(),
            content: content.to_string(),
            changes,
        }
    }

    fn field(field: &str, original: &str, new: &str) -> CommentChange {
        CommentChange::Field {
            field: field.to_string(),
            original: original.to_string(),
            new: new.to_string(),
        }
    }

    /// 画面で最初に `needle` が出るセルの文字色を、`needle` の文字ごとに並べる。
    fn text_fg(buffer: &ratatui::buffer::Buffer, needle: &str) -> Vec<Option<Color>> {
        for y in 0..buffer.area.height {
            let mut cells = Vec::new();
            let mut x = 0;
            while x < buffer.area.width {
                let cell = &buffer[(x, y)];
                cells.push((cell.symbol().to_string(), cell.style().fg));
                x += u16::try_from(Line::raw(cell.symbol()).width().max(1)).unwrap();
            }
            let row: Vec<&str> = cells.iter().map(|(s, _)| s.as_str()).collect();
            let chars: Vec<String> = needle.chars().map(String::from).collect();
            if let Some(at) = row.windows(chars.len()).position(|w| w == chars.as_slice()) {
                return cells[at..at + chars.len()]
                    .iter()
                    .map(|(_, fg)| *fg)
                    .collect();
            }
        }
        panic!("{needle} がない: {}", buffer_text(buffer));
    }

    #[test]
    fn issue_keys_of_fetched_projects_are_colored_in_detail_and_comment_bodies() {
        let link = span_style(
            &body_text("[文字](https://u.example)", true, 40, true, &[]),
            "文字",
        )
        .fg;
        // `state_with_detail` のプロジェクトの一覧は `AAA` だけ。
        let mut state = with_comments(
            state_with_detail(true, "本文 日本語AAA-12 と ZZZ-1 https://a.example"),
            vec![comment(1, "コメント[[AAA-3]]x", Vec::new())],
        );
        let buffer = draw_buffer(&state, 100, 80, true);
        assert_eq!(text_fg(&buffer, "AAA-12"), vec![link; 6]);
        assert_eq!(text_fg(&buffer, "[[AAA-3]]"), vec![link; 9]);
        assert_ne!(text_fg(&buffer, "語")[0], link);
        assert!(!text_fg(&buffer, "ZZZ-1").contains(&link));
        assert_ne!(text_fg(&buffer, "]]x")[2], link);

        // プロジェクトの一覧が空なら課題キーに色を付けない（URL には付ける）。
        state.projects.clear();
        let buffer = draw_buffer(&state, 100, 80, true);
        assert_eq!(text_fg(&buffer, "https://a.example"), vec![link; 17]);
        assert!(!text_fg(&buffer, "AAA-12").contains(&link));
        assert!(!text_fg(&buffer, "[[AAA-3]]").contains(&link));
    }

    #[test]
    fn comments_panel_is_half_as_tall_without_focus() {
        // 本文の領域は 40 − 2 = 38 行。フォーカスがあれば 2:1（コメントは枠を含めて 13 行）、なければ 5:1（6 行）。
        let mut state = with_comments(
            state_with_detail(true, "本文"),
            vec![comment(1, "コメント", Vec::new())],
        );
        let comments_height = |state: &State| {
            let screen = sized_screen(state, MIN_WIDTH, 40);
            let lines: Vec<&str> = screen.lines().collect();
            let top = lines
                .iter()
                .position(|l| l.starts_with("┌ コメント"))
                .unwrap();
            lines.len() - 1 - top
        };
        assert_eq!(state.focus, Focus::Detail);
        assert_eq!(comments_height(&state), 6);
        state.update(Msg::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)));
        assert_eq!(state.focus, Focus::Comments);
        assert_eq!(comments_height(&state), 13);
    }

    #[test]
    fn comment_shows_heading_changes_diff_and_body_one_at_a_time() {
        let state = with_comments(
            state_with_detail(true, "本文"),
            vec![
                comment(
                    3,
                    "## 両方の本文\n\n終わり\u{1b}[2J",
                    vec![
                        field("status", "未対応", "処理中"),
                        field("customField\u{1b}", "a", "b"),
                    ],
                ),
                comment(
                    2,
                    "",
                    vec![
                        field("limitDate", "", "2026-12-31"),
                        field("startDate", "2026-12-01", ""),
                        CommentChange::Description(description_diff(
                            "一行目\n二行目\n",
                            "一行目\n二行目を変更\n三行目\n",
                        )),
                    ],
                ),
                comment(1, "本文だけのコメント", Vec::new()),
            ],
        );
        // 最新の1件（本文と変更履歴の両方）だけを出す。見出しは作成者と JST の日時だけ、タイトルに課題キーはない。
        let screen = screen(&state);
        assert!(screen.contains("┌ コメント 3/3 ─"), "{screen}");
        assert!(!screen.contains("コメント AAA-1"), "{screen}");
        assert!(
            screen.contains("│書いた人\\u{1b}  2026-12-02 00:30 "),
            "{screen}"
        );
        assert!(!screen.contains("ID 3"), "{screen}");
        assert!(screen.contains("│状態  未対応 → 処理中 "), "{screen}");
        // 表にない項目は API の名前のまま（無害化して）出す。
        assert!(screen.contains("│customField\\u{1b}  a → b "), "{screen}");
        // 見出しの `#` は出さない。
        assert!(screen.contains("│両方の本文 "), "{screen}");
        assert!(!screen.contains("## 両方の本文"), "{screen}");
        assert!(screen.contains("終わり\\u{1b}[2J"), "{screen}");
        assert!(!screen.contains("本文だけのコメント"), "{screen}");

        // ひとつ古い項目（変更履歴だけ）: 空の値は `未設定`、本文の変更は `詳細` の下に行単位の差分で出す。
        let mut state = state;
        // 詳細 → コメント。
        state.update(Msg::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)));
        assert_eq!(state.focus, Focus::Comments);
        state.update(Msg::Key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)));
        let screen = super::tests::screen(&state);
        assert!(screen.contains("┌ コメント 2/3 ─"), "{screen}");
        assert!(screen.contains("│期限日  未設定 → 2026-12-31 "), "{screen}");
        assert!(screen.contains("│開始日  2026-12-01 → 未設定 "), "{screen}");
        let lines: Vec<&str> = screen.lines().collect();
        let at = lines
            .iter()
            .position(|line| line.contains("│詳細 "))
            .expect(&screen);
        assert!(lines[at + 1].contains("│ 一行目 "), "{screen}");
        assert!(lines[at + 2].contains("│-二行目 "), "{screen}");
        assert!(lines[at + 3].contains("│+二行目を変更 "), "{screen}");
        assert!(lines[at + 4].contains("│+三行目 "), "{screen}");

        // 最古へ直接移る（本文だけのコメント）。
        state.update(Msg::Key(KeyEvent::new(
            KeyCode::Char('P'),
            KeyModifiers::NONE,
        )));
        let screen = super::tests::screen(&state);
        assert!(screen.contains("┌ コメント 1/3 ─"), "{screen}");
        assert!(screen.contains("本文だけのコメント"), "{screen}");
        assert!(!screen.contains("│詳細 "), "{screen}");
    }

    #[test]
    fn body_format_follows_the_project_of_the_opened_issue() {
        // 開いたプロジェクトは Backlog 記法でも、課題キーの前半のプロジェクトが Markdown なら整形する
        // （全プロジェクトの検索、リンクからたどった課題）。
        let mut state = state_with_detail(false, BODY);
        state.projects.push(Project {
            id: 2,
            key: "BBB".to_string(),
            name: "別".to_string(),
            markdown: true,
            subtasking_enabled: true,
            grandchild_issue_enabled: true,
        });
        state.opened = Some("BBB-1".to_string());
        let screen = screen(&state);
        assert!(screen.contains("│ 列A │ 列B │"), "{screen}");

        // その逆。
        let mut state = state_with_detail(true, BODY);
        state.projects[0].markdown = false;
        state.projects.push(Project {
            id: 2,
            key: "BBB".to_string(),
            name: "別".to_string(),
            markdown: false,
            subtasking_enabled: true,
            grandchild_issue_enabled: true,
        });
        state.opened = Some("BBB-1".to_string());
        let screen = super::tests::screen(&state);
        assert!(screen.contains("| --- | --- |"), "{screen}");
    }

    /// 画面の最下行。
    fn footer_line(screen: &str) -> &str {
        screen.lines().last().unwrap().trim_end()
    }

    #[test]
    fn link_popup_shows_one_line_per_link_sanitized_and_cut_to_the_width() {
        let long = format!("https://example.com/{}", "x".repeat(120));
        let body = format!(
            "[改行\n入り\u{1b}](https://example.com/a) AAA-2 {long} a@example.com https://example.com/a"
        );
        let mut state = state_with_detail(true, &body);
        state.projects.push(Project {
            id: 2,
            key: "BBB".to_string(),
            name: "別".to_string(),
            markdown: true,
            subtasking_enabled: true,
            grandchild_issue_enabled: true,
        });
        press(&mut state, KeyCode::Char('l'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        // 左の罫線の桁には本文の全角の文字が重なることがあるので、罫線の後ろから比べる。
        assert!(
            screen.contains(" リンク - 親子 - 関連 - 添付 ─"),
            "{screen}"
        );
        assert!(
            screen.contains("> 改行 入り\\u{1b} (https://example.com/a)  "),
            "{screen}"
        );
        assert!(screen.contains("│  AAA-2 "), "{screen}");
        assert!(screen.contains("│  https://example.com/xxx"), "{screen}");
        assert!(screen.contains("x…│"), "{screen}");
        assert!(!screen.contains("a@example.com"), "{screen}");
        assert_eq!(
            footer_line(&screen),
            " ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了",
            "{screen}"
        );
        // 色なしでも一覧（ポップアップの行）は同じ。
        // 枠の上（タブ名の行）と、リンクの 3 行。
        let popup_rows = |screen: &str| -> Vec<String> {
            screen
                .lines()
                .skip_while(|l| !l.contains(" リンク - 親子 - 関連 - 添付 "))
                .take(4)
                .map(str::to_string)
                .collect()
        };
        let plain = buffer_text(&draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, false));
        assert_eq!(popup_rows(&screen).len(), 4, "{screen}");
        assert!(popup_rows(&screen)[3].contains("x…│"), "{screen}");
        assert_eq!(popup_rows(&plain), popup_rows(&screen), "{plain}");
    }

    #[test]
    fn link_popup_shows_images_as_image_lines_sanitized_and_cut_to_the_width() {
        let long = format!("https://img.example/{}.png", "x".repeat(120));
        let body = format!("![image][a\u{1b}.png] AAA-2 ![外]({long})");
        let mut state = state_with_detail(true, &body);
        state.detail.shown.as_mut().unwrap().attachments = vec![Attachment {
            id: 21,
            name: "a\u{1b}.png".to_string(),
            size: 10,
            ..Attachment::default()
        }];
        press(&mut state, KeyCode::Char('l'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│> 画像: a\\u{1b}.png  "), "{screen}");
        assert!(screen.contains("│  AAA-2 "), "{screen}");
        assert!(
            screen.contains("│  画像: https://img.example/xxx"),
            "{screen}"
        );
        assert!(screen.contains("x…│"), "{screen}");
        // 保存の結果は、ポップアップを開いたまま下の行に出す（名前は無害化する）。
        state.update(Msg::AttachmentDownloaded {
            result: Ok("/d/a\u{1b}.png".into()),
        });
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│> 画像: a\\u{1b}.png  "), "{screen}");
        assert_eq!(footer_line(&screen), " 保存しました: /d/a\\u{1b}.png");
        // 次のキーで消え、添付の画像の行だけ dダウンロード と y記述をコピー を案内する。
        press(&mut state, KeyCode::Char('k'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert_eq!(
            footer_line(&screen),
            " ↑↓選択 []タブ Enter開く dダウンロード y記述をコピー Esc閉じる Ctrl+C終了",
            "{screen}"
        );
        for _ in 0..2 {
            press(&mut state, KeyCode::Char('j'));
            let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
            assert_eq!(
                footer_line(&screen),
                " ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了",
                "{screen}"
            );
        }
    }

    #[test]
    fn link_popup_scrolls_with_the_selection() {
        let body: String = (1..=40).map(|n| format!("AAA-{} ", n + 1)).collect();
        let mut state = state_with_detail(true, &body);
        press(&mut state, KeyCode::Char('l'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│> AAA-2 "), "{screen}");
        for _ in 0..39 {
            press(&mut state, KeyCode::Char('j'));
        }
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│> AAA-41 "), "{screen}");
        assert!(!screen.contains("│  AAA-2 "), "{screen}");
    }

    #[test]
    fn link_popup_tabs_show_nothing_loading_failed_and_relation_rows_with_done_rows_in_gray() {
        let mut state = state_with_detail(true, "リンクなし");
        press(&mut state, KeyCode::Char('l'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(
            screen.contains(" リンク - 親子 - 関連 - 添付 ─"),
            "{screen}"
        );
        assert!(screen.contains("│  ありません "), "{screen}");
        // 今のタブの名前だけを反転する。
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, true);
        let reversed = |name: &str| {
            let screen = buffer_text(&buffer);
            let (y, line) = screen
                .lines()
                .enumerate()
                .find(|(_, l)| l.contains(" リンク - "))
                .unwrap();
            let x = Span::raw(&line[..line.find(name).unwrap()]).width();
            buffer[(u16::try_from(x).unwrap(), u16::try_from(y).unwrap())]
                .modifier
                .contains(Modifier::REVERSED)
        };
        assert!(reversed("リンク"));
        assert!(!reversed("親子"));
        assert!(!reversed("関連"));
        assert!(!reversed("添付"));

        // 届く前は取得中、失敗は取得できませんでした、空はありません。
        press(&mut state, KeyCode::Char('['));
        press(&mut state, KeyCode::Char('['));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│  取得中 "), "{screen}");
        // 関連のタブは行の有無によらず a と d を案内する（行のないときの d は何もしない）。
        assert_eq!(
            footer_line(&screen),
            " ↑↓選択 []タブ Enter開く a関連追加 d関連解除 Esc閉じる Ctrl+C終了"
        );
        state.detail.relations.related = Fetched::Failed;
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│  取得できませんでした "), "{screen}");
        assert_eq!(state.error, None);
        state.detail.relations.related = Fetched::Loaded(Vec::new());
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│  ありません "), "{screen}");

        // 行はキー、状態、担当者、期限日（JST。なければ -）、件名（無害化し、入らなければ …）。完了の行は灰色。
        let row = state.issue_list.as_ref().unwrap().pages[&0].issues[0].clone();
        state.detail.relations.related = Fetched::Loaded(vec![
            IssueRow {
                key: "BBB-1".to_string(),
                status: "完了".to_string(),
                status_id: Some(DONE_STATUS_ID),
                assignee: "担当".to_string(),
                due_date: "2026-12-01T15:00:00Z".to_string(),
                summary: format!("改行\n入り\u{1b}{}", "長".repeat(60)),
                ..row.clone()
            },
            IssueRow {
                key: "AAA-12".to_string(),
                status: "処理中".to_string(),
                status_id: Some(2),
                assignee: String::new(),
                due_date: String::new(),
                summary: "短い".to_string(),
                ..row
            },
        ]);
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, true);
        let screen = buffer_text(&buffer);
        assert!(
            screen.contains("│> BBB-1  完了       担当       2026-12-02 改行 入り\\u{1b}長"),
            "{screen}"
        );
        assert!(screen.contains("長…│"), "{screen}");
        assert!(
            screen.contains("│  AAA-12 処理中                -          短い "),
            "{screen}"
        );
        let fg_at = |text: &str| {
            let y = row_of(&buffer, text);
            let line = screen.lines().nth(usize::from(y)).unwrap();
            let x = Span::raw(&line[..line.find(text).unwrap()]).width();
            buffer[(u16::try_from(x).unwrap(), y)].fg
        };
        assert_eq!(fg_at("完了 "), DONE_TEXT);
        assert_eq!(fg_at("短い"), Color::Reset);
        // 色なしでは灰色にしない。
        let plain = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, false);
        let y = row_of(&plain, "BBB-1 ");
        assert!((0..MIN_WIDTH).all(|x| plain[(x, y)].fg == Color::Reset));
    }

    #[test]
    fn family_tab_shows_the_family_with_indents_the_opened_mark_in_bold_and_the_count_in_the_tab_name()
     {
        let mut state = state_with_detail(true, "リンクなし");
        let row = state.issue_list.as_ref().unwrap().pages[&0].issues[0].clone();
        let child = |id: u64, key: &str, due_date: &str, status_id: u64| IssueRow {
            id,
            key: key.to_string(),
            due_date: due_date.to_string(),
            status_id: Some(status_id),
            status: if status_id == DONE_STATUS_ID {
                "完了"
            } else {
                "未対応"
            }
            .to_string(),
            parent_issue_id: Some(1),
            summary: format!("{key} の件名"),
            ..row.clone()
        };
        // 開いている AAA-1 が最上位。子を持つ子がないので、家系の残りは要求せずに出す。
        state.detail.relations = IssueRelations {
            parent: Fetched::Loaded(None),
            children: Fetched::Loaded(vec![
                child(12, "AAA-12", "", 1),
                child(2, "AAA-2", "2026-12-01T15:00:00Z", DONE_STATUS_ID),
                child(10, "AAA-10", "2026-12-01T15:00:00Z", 1),
            ]),
            related: Fetched::Loaded(Vec::new()),
        };
        press(&mut state, KeyCode::Char('l'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        // 家系が出るまではタブ名は「親子」だけ。
        assert!(
            screen.contains(" リンク - 親子 - 関連 - 添付 ─"),
            "{screen}"
        );
        press(&mut state, KeyCode::Char(']'));
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, true);
        let screen = buffer_text(&buffer);
        // タブ名に最上位を除く完了数/総数。
        assert!(
            screen.contains(" リンク - 親子 1/3 - 関連 - 添付 ─"),
            "{screen}"
        );
        // 選択の記号の右の 2 桁に、開いている課題の印（他の行は空白 2 つ）。字下げは 1 段 2 桁。
        // カーソルは開いている課題の行。並びは期限日の昇順、同日は番号の数値順、期限日なしは末尾。
        // ポップアップの中の行（本文の枠の内側の、ポップアップの左の枠から）。
        let rows: Vec<&str> = screen
            .lines()
            .filter_map(|l| l.strip_prefix("│ "))
            .filter(|l| l.starts_with('│') && l.contains(" AAA-"))
            .collect();
        assert!(rows[0].starts_with("│> ● AAA-1  "), "{screen}");
        assert!(rows[1].starts_with("│      AAA-2  完了 "), "{screen}");
        assert!(rows[2].starts_with("│      AAA-10 未対応 "), "{screen}");
        assert!(rows[3].starts_with("│      AAA-12 未対応 "), "{screen}");
        assert_eq!(rows.len(), 4, "{screen}");
        // 色ありでは開いている課題の行を太字にする。他の行は太字にしない。完了の行は灰色のまま。
        let at = |buffer: &ratatui::buffer::Buffer, text: &str| {
            let screen = buffer_text(buffer);
            let y = row_of(buffer, text);
            let line = screen.lines().nth(usize::from(y)).unwrap();
            let x = Span::raw(&line[..line.find(text).unwrap()]).width();
            buffer[(u16::try_from(x).unwrap(), y)].clone()
        };
        assert!(at(&buffer, "AAA-1    ").modifier.contains(Modifier::BOLD));
        assert!(!at(&buffer, "AAA-10 ").modifier.contains(Modifier::BOLD));
        assert_eq!(at(&buffer, "AAA-2 ").fg, DONE_TEXT);
        // NO_COLOR では印だけ（太字にしない）。
        let plain = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, false);
        assert!(buffer_text(&plain).contains("│> ● AAA-1 "));
        assert!(!at(&plain, "AAA-1    ").modifier.contains(Modifier::BOLD));
        // 関連のタブの行には印の 2 桁を置かない。
        state.detail.relations.related = Fetched::Loaded(vec![child(30, "BBB-1", "", 1)]);
        press(&mut state, KeyCode::Char(']'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│> BBB-1 "), "{screen}");
        // 家系はタブを変えても持ち、タブ名の数も出したまま。
        assert!(
            screen.contains(" リンク - 親子 1/3 - 関連 - 添付 ─"),
            "{screen}"
        );
    }

    #[test]
    fn family_tab_guides_a_and_the_add_child_form_shows_the_parent_key_in_the_title() {
        let mut state = state_with_detail(true, "リンクなし");
        let row = state.issue_list.as_ref().unwrap().pages[&0].issues[0].clone();
        state.detail.relations = IssueRelations {
            parent: Fetched::Loaded(None),
            children: Fetched::Loaded(vec![IssueRow {
                id: 12,
                key: "AAA-12".to_string(),
                parent_issue_id: Some(1),
                ..row
            }]),
            related: Fetched::Loaded(Vec::new()),
        };
        press(&mut state, KeyCode::Char('l'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert_eq!(
            footer_line(&screen),
            " ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了",
            "{screen}"
        );
        // 親子のタブだけ a を案内する（100 列に収まる）。
        press(&mut state, KeyCode::Char(']'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let footer = footer_line(&screen);
        assert_eq!(
            footer, " ↑↓選択 []タブ Enter開く a子課題追加 Esc閉じる Ctrl+C終了",
            "{screen}"
        );
        assert!(Span::raw(footer).width() <= usize::from(MIN_WIDTH));
        // 子の行で a を押すと、ポップアップの上に重ねた作成のフォームの枠に親のキー。
        press(&mut state, KeyCode::Char('j'));
        press(&mut state, KeyCode::Char('a'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" 課題の作成 AAA 親 AAA-12 "), "{screen}");
        assert!(state.links.is_some());
        // 取消すると親子のタブに戻る。
        press(&mut state, KeyCode::Esc);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(!screen.contains(" 課題の作成 "), "{screen}");
        assert!(screen.contains("│>     AAA-12 "), "{screen}");
    }

    #[test]
    fn related_tab_guides_a_and_d_and_the_add_popup_walks_through_input_results_confirm_and_result()
    {
        let mut state = state_with_detail(true, "リンクなし");
        let row = state.issue_list.as_ref().unwrap().pages[&0].issues[0].clone();
        state.detail.relations = IssueRelations {
            parent: Fetched::Loaded(None),
            children: Fetched::Loaded(Vec::new()),
            related: Fetched::Loaded(vec![IssueRow {
                id: 55,
                key: "BBB-5".to_string(),
                ..row.clone()
            }]),
        };
        press(&mut state, KeyCode::Char('l'));
        press(&mut state, KeyCode::Char('['));
        press(&mut state, KeyCode::Char('['));
        // 関連のタブだけ a と d を案内する（100 列に収まる）。
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let footer = footer_line(&screen);
        assert_eq!(
            footer, " ↑↓選択 []タブ Enter開く a関連追加 d関連解除 Esc閉じる Ctrl+C終了",
            "{screen}"
        );
        assert!(Span::raw(footer).width() <= usize::from(MIN_WIDTH));

        // a: 入力欄。
        press(&mut state, KeyCode::Char('a'));
        for c in "語".chars() {
            press(&mut state, KeyCode::Char(c));
        }
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" 関連課題の追加 AAA-1 "), "{screen}");
        assert!(screen.contains("課題キーかキーワード: 語"), "{screen}");
        assert_eq!(
            footer_line(&screen),
            " 文字を入力  Enter 探す  Esc 取消  Ctrl+C 終了",
            "{screen}"
        );
        // 探している間。
        press(&mut state, KeyCode::Enter);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("探しています…"), "{screen}");
        assert_eq!(
            footer_line(&screen),
            " 探しています…  Esc 入力へ戻る  Ctrl+C 終了",
            "{screen}"
        );
        // 結果の一覧。
        let Some(RelatedStage::Searching(generation)) =
            state.related_edit.as_ref().map(|e| e.stage.clone())
        else {
            panic!();
        };
        state.update(Msg::RelatedCandidatesLoaded {
            generation,
            result: Ok(vec![IssueRow {
                id: 70,
                key: "DDD-7".to_string(),
                summary: "相手の件名".to_string(),
                ..row.clone()
            }]),
        });
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("> DDD-7 "), "{screen}");
        assert!(screen.contains("相手の件名"), "{screen}");
        assert_eq!(
            footer_line(&screen),
            " ↑↓選択 Enter選ぶ Esc入力へ戻る Ctrl+C終了",
            "{screen}"
        );
        // 確認。
        press(&mut state, KeyCode::Enter);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(
            screen.contains("次の課題を関連課題に追加します:"),
            "{screen}"
        );
        assert!(screen.contains("DDD-7 "), "{screen}");
        assert!(screen.contains("y で送信、n で戻る"), "{screen}");
        assert_eq!(
            footer_line(&screen),
            " y 送信  n/Esc 一覧へ戻る  Ctrl+C 終了",
            "{screen}"
        );
        // 送信中。
        press(&mut state, KeyCode::Char('y'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert_eq!(
            footer_line(&screen),
            " 送信中…  Ctrl+C 終了（結果は分からなくなります）",
            "{screen}"
        );
        // 結果不明。
        let Some(RelatedStage::Sending(generation)) =
            state.related_edit.as_ref().map(|e| e.stage.clone())
        else {
            panic!();
        };
        state.update(Msg::RelatedIssueWritten {
            generation,
            result: Err(WriteFailure {
                message: "通信エラー: x".to_string(),
                write: Write::Unknown,
            }),
        });
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(
            screen.contains("通信エラー: x（書込み: 結果不明"),
            "{screen}"
        );
        assert!(
            screen.contains("再送せず、Backlog で確認してください"),
            "{screen}"
        );
        assert_eq!(footer_line(&screen), " Esc 閉じる  Ctrl+C 終了", "{screen}");
    }

    #[test]
    fn related_tab_d_confirms_removal_of_the_selected_row() {
        let mut state = state_with_detail(true, "リンクなし");
        let row = state.issue_list.as_ref().unwrap().pages[&0].issues[0].clone();
        state.detail.relations = IssueRelations {
            parent: Fetched::Loaded(None),
            children: Fetched::Loaded(Vec::new()),
            related: Fetched::Loaded(vec![IssueRow {
                id: 55,
                key: "BBB-5".to_string(),
                ..row
            }]),
        };
        press(&mut state, KeyCode::Char('l'));
        press(&mut state, KeyCode::Char('['));
        press(&mut state, KeyCode::Char('['));
        press(&mut state, KeyCode::Char('d'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" 関連課題の解除 AAA-1 "), "{screen}");
        assert!(screen.contains("次の課題の関連を解除します:"), "{screen}");
        assert!(screen.contains("BBB-5 "), "{screen}");
        assert_eq!(
            footer_line(&screen),
            " y 送信  n/Esc 取消  Ctrl+C 終了",
            "{screen}"
        );
    }

    /// 詳細に添付 `attachments` を持たせ、添付のタブを出した状態。
    fn state_with_attachments_tab(attachments: Vec<Attachment>) -> State {
        let mut state = state_with_detail(true, "リンクなし");
        state.detail.shown.as_mut().unwrap().attachments = attachments;
        press(&mut state, KeyCode::Char('l'));
        press(&mut state, KeyCode::Char('['));
        state
    }

    #[test]
    fn attachments_tab_lists_aligned_sanitized_rows_with_its_own_keys() {
        let mut state = state_with_attachments_tab(vec![
            Attachment {
                id: 21,
                name: "図 a\u{1b}.png".to_string(),
                size: 2048,
                created_user: "作成\u{1b}者".to_string(),
                // JST では翌日。
                created: "2026-12-01T15:00:00Z".to_string(),
            },
            Attachment {
                id: 22,
                name: "b.txt".to_string(),
                size: 12,
                ..Attachment::default()
            },
        ]);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(
            screen.contains("│> 図 a\\u{1b}.png    2.0 KB 作成\\u{1b… 2026-12-02 "),
            "{screen}"
        );
        assert!(
            screen.contains("│  b.txt               12 B -          -          "),
            "{screen}"
        );
        // Enter を案内しない。
        let footer = footer_line(&screen);
        assert_eq!(
            footer,
            " ↑↓選択 []タブ a本文に追加 dダウンロード y記述をコピー x削除 Esc閉じる Ctrl+C終了"
        );
        // コメントのフォーカスでは、`a` の行き先だけが変わる。
        state.focus = Focus::Comments;
        assert_eq!(
            footer_line(&sized_screen(&state, MIN_WIDTH, MIN_HEIGHT)),
            " ↑↓選択 []タブ aコメントで追加 dダウンロード y記述をコピー x削除 Esc閉じる Ctrl+C終了"
        );
        state.focus = Focus::Detail;
        // 長い名前は末尾を … にし、右の列は枠の中に残る（最小の端末）。
        let detail = state.detail.shown.as_mut().unwrap();
        detail.attachments[1].name = format!("{}.txt", "長".repeat(100));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(
            screen.contains("長…       12 B -          -         │"),
            "{screen}"
        );
        assert!(screen.contains(" 2026-12-02│"), "{screen}");
    }

    #[test]
    fn attachments_tab_tells_loading_failed_and_empty_apart() {
        let mut state = state_with_attachments_tab(Vec::new());
        let message = |state: &State| {
            let screen = sized_screen(state, MIN_WIDTH, MIN_HEIGHT);
            ["ありません", "取得中", "取得できませんでした"]
                .into_iter()
                .find(|m| screen.contains(&format!("│  {m} ")))
        };
        assert_eq!(message(&state), Some("ありません"));
        // 詳細が届く前（コメントだけ先に届いて開いたとき）と、取得に失敗したとき。
        state.detail.shown = None;
        state.detail.pending = Some(DetailTarget {
            generation: 99,
            key: "AAA-1".to_string(),
        });
        assert_eq!(message(&state), Some("取得中"));
        state.detail.pending = None;
        assert_eq!(message(&state), Some("取得できませんでした"));
    }

    #[test]
    fn attachment_delete_popup_walks_through_confirm_sending_and_result() {
        let name = format!("{}\u{1b}終.txt", "長".repeat(60));
        let mut state = state_with_attachments_tab(vec![Attachment {
            id: 21,
            name,
            size: 12,
            created_user: "作成者".to_string(),
            created: "2026-12-01T00:00:00Z".to_string(),
        }]);
        press(&mut state, KeyCode::Char('x'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" 添付ファイルの削除 AAA-1 "), "{screen}");
        assert!(screen.contains("次の添付ファイルを削除します:"), "{screen}");
        // 長い名前は省略せずに折り返す。
        assert!(screen.contains("長\\u{1b}終.txt"), "{screen}");
        assert!(screen.contains("12 B  作成者  2026-12-01"), "{screen}");
        assert!(screen.contains("y で送信、n で戻る"), "{screen}");
        assert_eq!(footer_line(&screen), " y 送信  n/Esc 取消  Ctrl+C 終了");

        press(&mut state, KeyCode::Char('y'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│送信中…"), "{screen}");
        assert_eq!(
            footer_line(&screen),
            " 送信中…  Ctrl+C 終了（結果は分からなくなります）"
        );
        let Some(AttachmentDeleteStage::Sending(generation)) =
            state.attachment_delete.as_ref().map(|d| d.stage.clone())
        else {
            panic!();
        };
        state.update(Msg::AttachmentDeleted {
            generation,
            result: Err(WriteFailure {
                message: "通信エラー: x".to_string(),
                write: Write::Unknown,
            }),
        });
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(
            screen.contains("通信エラー: x（書込み: 結果不明"),
            "{screen}"
        );
        assert!(
            screen.contains("再送せず、Backlog で確認してください"),
            "{screen}"
        );
        assert_eq!(footer_line(&screen), " Esc 閉じる  Ctrl+C 終了");
    }

    #[test]
    fn family_tab_shows_loading_until_the_family_arrives_and_failed_after_a_failure() {
        let mut state = state_with_detail(true, "リンクなし");
        press(&mut state, KeyCode::Char('l'));
        press(&mut state, KeyCode::Char(']'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│  取得中 "), "{screen}");
        assert!(
            screen.contains(" リンク - 親子 - 関連 - 添付 ─"),
            "{screen}"
        );
        state.detail.relations.children = Fetched::Failed;
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│  取得できませんでした "), "{screen}");
        assert!(
            screen.contains(" リンク - 親子 - 関連 - 添付 ─"),
            "{screen}"
        );
    }

    /// リンクのポップアップの枠の上と下の行（画面の行の位置）。
    fn link_popup_border_rows(screen: &str) -> (usize, usize) {
        let lines: Vec<&str> = screen.lines().collect();
        let top = lines
            .iter()
            .position(|l| l.contains(" リンク - 親子 - 関連 - 添付 "))
            .expect(screen);
        // 本文の枠の内側（2 桁目）から始まる、ポップアップの下の枠。
        let bottom = lines
            .iter()
            .enumerate()
            .skip(top + 1)
            .find(|(_, l)| l.chars().nth(2) == Some('└'))
            .map(|(y, _)| y)
            .expect(screen);
        (top, bottom)
    }

    #[test]
    fn link_popup_keeps_one_height_across_tabs_and_states() {
        let mut state = state_with_detail(true, "リンクなし");
        press(&mut state, KeyCode::Char('l'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│  ありません "), "{screen}");
        let links = link_popup_border_rows(&screen);
        // 本文の高さ（20 行以上）に関わらず 20 行。
        assert_eq!(links.1 - links.0 + 1, 20, "{screen}");
        press(&mut state, KeyCode::Char('['));
        press(&mut state, KeyCode::Char('['));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│  取得中 "), "{screen}");
        assert_eq!(link_popup_border_rows(&screen), links, "{screen}");
        let row = state.issue_list.as_ref().unwrap().pages[&0].issues[0].clone();
        state.detail.relations.related = Fetched::Loaded(
            (1..=3)
                .map(|n| IssueRow {
                    key: format!("BBB-{n}"),
                    ..row.clone()
                })
                .collect(),
        );
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│> BBB-1 "), "{screen}");
        assert_eq!(link_popup_border_rows(&screen), links, "{screen}");
        // 行が入りきるときは位置/総数を出さない。
        assert!(!screen.contains("1/3"), "{screen}");
    }

    #[test]
    fn link_popup_shows_position_and_total_on_the_bottom_border_only_when_rows_overflow() {
        let mut state = state_with_detail(true, "リンクなし");
        press(&mut state, KeyCode::Char('l'));
        press(&mut state, KeyCode::Char('['));
        press(&mut state, KeyCode::Char('['));
        let row = state.issue_list.as_ref().unwrap().pages[&0].issues[0].clone();
        state.detail.relations.related = Fetched::Loaded(
            (1..=30)
                .map(|n| IssueRow {
                    key: format!("BBB-{n}"),
                    ..row.clone()
                })
                .collect(),
        );
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let (_, bottom) = link_popup_border_rows(&screen);
        let bottom_line = screen.lines().nth(bottom).unwrap();
        assert!(bottom_line.contains("─ 1/30 ┘"), "{screen}");
        for _ in 0..4 {
            press(&mut state, KeyCode::Char('j'));
        }
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│> BBB-5 "), "{screen}");
        assert!(screen.contains("─ 5/30 ┘"), "{screen}");
        assert!(!screen.contains("1/30"), "{screen}");
        // 一番下でも総数を超えない。
        for _ in 0..40 {
            press(&mut state, KeyCode::Char('j'));
        }
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│> BBB-30 "), "{screen}");
        assert!(screen.contains("─ 30/30 ┘"), "{screen}");
        // 行が減って選択が行の外になっても、描くときに最後の行に寄せる。
        if let Fetched::Loaded(rows) = &mut state.detail.relations.related {
            rows.truncate(25);
        }
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│> BBB-25 "), "{screen}");
        assert!(screen.contains("─ 25/25 ┘"), "{screen}");
        // 取得中などの文の状態では出さない。
        state.detail.relations.related = Fetched::Loading;
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│  取得中 "), "{screen}");
        assert!(!screen.contains("/30"), "{screen}");
    }

    #[test]
    fn help_describes_l_as_links_family_related_and_attachments() {
        let l = help_keys(Focus::Detail)
            .into_iter()
            .find(|k| k.code == KeyCode::Char('l'))
            .unwrap();
        assert_eq!(
            l.description,
            "リンク・親子・関連・添付のポップアップを開く"
        );
    }

    #[test]
    fn detail_footer_shows_links_and_back_only_with_history_within_100_columns() {
        let mut state = with_comments(
            state_with_detail(true, "AAA-2"),
            vec![comment(1, "本文", Vec::new())],
        );
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let footer = footer_line(&screen);
        assert!(footer.contains("lリンク"), "{screen}");
        assert!(!footer.contains("BS戻る"), "{screen}");
        assert!(footer.ends_with("?ヘルプ q終了"), "{screen}");

        // たどった後は BS戻る も出て、詳細とコメントのどちらでも 100 列に収まる。
        press(&mut state, KeyCode::Char('l'));
        let effects = press(&mut state, KeyCode::Enter);
        let Some(target) = effects.iter().find_map(|e| match e {
            Effect::FetchIssueDetail { target } => Some(target.clone()),
            _ => None,
        }) else {
            panic!("{effects:?}");
        };
        let mut followed = state.detail.shown.clone().unwrap();
        followed.key = "AAA-2".to_string();
        state.update(Msg::IssueDetailLoaded {
            target,
            result: Ok(followed),
        });
        assert_eq!(state.history, ["AAA-1"]);
        for (focus, hints) in [
            (
                Focus::Detail,
                [
                    "Tab切替",
                    "lリンク",
                    "BS戻る",
                    "tチェック",
                    "Esc一覧",
                    "yコピー",
                ]
                .as_slice(),
            ),
            (
                Focus::Comments,
                ["lリンク", "BS戻る", "Esc一覧", "oブラウザ", "yコピー"].as_slice(),
            ),
        ] {
            state.focus = focus;
            let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
            let footer = footer_line(&screen);
            for hint in hints {
                assert!(footer.contains(hint), "{hint} {screen}");
            }
            assert!(footer.ends_with("?ヘルプ q終了"), "{screen}");
            assert!(
                Span::raw(footer).width() <= usize::from(MIN_WIDTH),
                "{screen}"
            );
        }
        // 詳細とコメントのフォーカスの案内（BS戻る を含む）の全体。
        state.focus = Focus::Detail;
        assert_eq!(
            footer_line(&sized_screen(&state, MIN_WIDTH, MIN_HEIGHT)),
            " ↑↓移動 Tab切替 lリンク BS戻る tチェック Esc一覧 u更新 a追加 oブラウザ yコピー ?ヘルプ q終了"
        );
        state.focus = Focus::Comments;
        assert_eq!(
            footer_line(&sized_screen(&state, MIN_WIDTH, MIN_HEIGHT)),
            " ←→前後 ↑↓移動 Tab切替 lリンク BS戻る e編集 a追加 Esc一覧 oブラウザ yコピー ?ヘルプ q終了"
        );
    }

    #[test]
    fn list_footer_shows_main_keys_and_help_within_100_columns() {
        let mut state = state_with_detail(true, "本文");
        press(&mut state, KeyCode::Esc);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let footer = footer_line(&screen);
        assert_eq!(
            footer,
            " ↑↓移動 Enter詳細 ←→ページ /検索 Ctrl+Pプロジェクト c作成 u更新 oブラウザ yコピー ?ヘルプ q終了"
        );
        assert!(
            Span::raw(footer).width() <= usize::from(MIN_WIDTH),
            "{screen}"
        );
    }

    #[test]
    fn other_project_notices_fit_in_100_columns() {
        // 開いている課題が、課題一覧（AAA）と別のプロジェクトのとき。
        let mut state = state_with_detail(true, "本文");
        state.opened = Some("BBB-1".to_string());
        press(&mut state, KeyCode::Char('c'));
        let create = state.notice.clone().unwrap();
        let add_child = add_child_refusal(0, "BBB", &state.projects[0]).unwrap();
        for notice in [create.as_str(), add_child] {
            state.notice = Some(notice.to_string());
            let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
            let footer = footer_line(&screen);
            assert_eq!(footer, format!(" {notice}"));
            assert!(Span::raw(footer).width() <= usize::from(MIN_WIDTH));
        }
    }

    /// ヘルプの行の文字（キーを全行で最長のキーの幅に揃え、空白 2 つ、説明）。
    fn help_row_text(keys: &[HelpKey], row: &HelpKey) -> String {
        let width = keys.iter().map(|k| Span::raw(k.key).width()).max().unwrap();
        let pad = width - Span::raw(row.key).width();
        format!("{}{}  {}", row.key, " ".repeat(pad), row.description)
    }

    /// 画面に、ヘルプの `row` の行があるか。`selected` なら先頭に `> ` が付いた行。
    fn shows_help_row(screen: &str, keys: &[HelpKey], row: &HelpKey, selected: bool) -> bool {
        let text = help_row_text(keys, row);
        let prefix = if selected { "> " } else { "  " };
        screen
            .lines()
            .any(|line| line.contains(&format!("{prefix}{text}")))
    }

    #[test]
    fn popup_left_border_is_not_hidden_by_a_wide_character_on_its_left() {
        // 詳細のパネルの全角の文字（「作成者」など）がポップアップの左の枠の桁にかからない。
        let mut state = state_with_detail(true, "本文");
        press(&mut state, KeyCode::Char('?'));
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, true);
        let top = (0..MIN_HEIGHT)
            .find(|&y| (0..MIN_WIDTH).any(|x| buffer[(x, y)].symbol() == "┌" && x > 1))
            .unwrap();
        let left = (2..MIN_WIDTH)
            .find(|&x| buffer[(x, top)].symbol() == "┌")
            .unwrap();
        for y in top + 1..MIN_HEIGHT - 2 {
            if buffer[(left, y)].symbol() == "└" {
                break;
            }
            assert_eq!(buffer[(left, y)].symbol(), "│", "y={y}");
            assert!(
                Span::raw(buffer[(left - 1, y)].symbol()).width() <= 1,
                "y={y} {}",
                buffer_text(&buffer)
            );
        }
    }

    #[test]
    fn help_popup_shows_the_keys_of_the_focus_and_follows_the_selection_in_the_smallest_terminal() {
        // 課題一覧の画面、詳細のフォーカス、コメントのフォーカス。
        for focus in [Focus::Issues, Focus::Detail, Focus::Comments] {
            let mut state = state_with_detail(true, "本文");
            match focus {
                Focus::Issues => {
                    press(&mut state, KeyCode::Esc);
                }
                _ => state.focus = focus,
            }
            assert_eq!(state.focus, focus);
            press(&mut state, KeyCode::Char('?'));
            let keys = help_keys(focus);
            let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
            assert!(screen.contains(" ヘルプ ─"), "{screen}");
            // 先頭の行が選ばれている。
            assert!(shows_help_row(&screen, &keys, &keys[0], true), "{screen}");
            for key in ["y", "Y"] {
                let row = keys.iter().find(|k| k.key == key).unwrap();
                assert!(shows_help_row(&screen, &keys, row, false), "{key} {screen}");
            }
            // 見出しはない。
            assert!(!screen.contains("詳細のフォーカス"), "{screen}");
            assert_eq!(footer_line(&screen), HELP_FOOTER);

            // 最後の行まで動かすと、最後の行が選ばれて見える。
            for _ in 0..keys.len() {
                press(&mut state, KeyCode::Char('j'));
            }
            let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
            let last = keys.last().unwrap();
            assert!(shows_help_row(&screen, &keys, last, true), "{screen}");
            // 最後の行の下は枠。
            let lines: Vec<&str> = screen.lines().collect();
            let row = lines
                .iter()
                .position(|l| l.contains(&help_row_text(&keys, last)))
                .unwrap();
            assert!(lines[row + 1].contains("└"), "{screen}");

            press(&mut state, KeyCode::Esc);
            let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
            assert!(!screen.contains(" ヘルプ ─"), "{screen}");
            assert!(footer_line(&screen).ends_with("?ヘルプ q終了"), "{screen}");
        }
        assert_eq!(HELP_FOOTER, " ↑↓選択 Enter実行 Esc/?閉じる Ctrl+C終了");

        // コメントのフォーカスの行は 100×25 に入りきらず、最後の行は選ぶまで見えない。
        let mut state = state_with_detail(true, "本文");
        state.focus = Focus::Comments;
        press(&mut state, KeyCode::Char('?'));
        let keys = help_keys(Focus::Comments);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(
            !screen.contains(&help_row_text(&keys, keys.last().unwrap())),
            "{screen}"
        );
    }

    #[test]
    fn checklist_popup_shows_toggles_nesting_and_colors_and_cuts_long_items() {
        let long = "長".repeat(60);
        let body =
            format!("- [ ] 牛乳\n  - [x] 卵\n\n> - [ ] 引用 **太字**\n- [ ] 改行\u{1b}{long}");
        let mut state = state_with_detail(true, &body);
        press(&mut state, KeyCode::Char('t'));
        press(&mut state, KeyCode::Char(' '));
        press(&mut state, KeyCode::Char('j'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" チェック（変更 1 件） ─"), "{screen}");
        assert!(screen.contains("│  * ☑ 牛乳  "), "{screen}");
        assert!(screen.contains("│>     ☑ 卵  "), "{screen}");
        assert!(screen.contains("│    ☐ 引用 **太字**  "), "{screen}");
        assert!(screen.contains("│    ☐ 改行\\u{1b}長"), "{screen}");
        assert!(screen.contains("長… │"), "{screen}");
        assert_eq!(
            footer_line(&screen),
            " ↑↓選択 Space切替 Enter送信 Esc捨てて閉じる Ctrl+C終了"
        );
        // 色ありでは切替後が済みの行の ☑ が緑、文字が灰色。未の行には付かない。NO_COLOR では色なし。
        // 行 `row` の最初の `symbol` のセルの文字の色。
        let colors = |buffer: &ratatui::buffer::Buffer, row: &str| {
            let y = row_of(buffer, row);
            let buffer = buffer.clone();
            move |symbol: &str| {
                let x = (0..buffer.area.width)
                    .find(|&x| buffer[(x, y)].symbol() == symbol)
                    .unwrap();
                buffer[(x, y)].fg
            }
        };
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, true);
        assert_eq!(
            colors(&buffer, "* ☑ 牛乳")("☑"),
            Color::Rgb(0x7e, 0xe7, 0x87)
        );
        assert_eq!(
            colors(&buffer, "* ☑ 牛乳")("牛"),
            Color::Rgb(0x8b, 0x94, 0x9e)
        );
        assert_eq!(colors(&buffer, "☐ 引用 **")("☐"), Color::Reset);
        assert_eq!(colors(&buffer, "☐ 引用 **")("引"), Color::Reset);
        let plain = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, false);
        assert_eq!(colors(&plain, "* ☑ 牛乳")("☑"), Color::Reset);
        assert_eq!(colors(&plain, "* ☑ 牛乳")("牛"), Color::Reset);
        // ポップアップの行の文字は色なしでも同じ。
        let popup_rows = |buffer: &ratatui::buffer::Buffer| -> Vec<String> {
            buffer_text(buffer)
                .lines()
                .skip(10)
                .take(6)
                .map(str::to_string)
                .collect()
        };
        assert_eq!(popup_rows(&plain), popup_rows(&buffer));
        // Space でもう一度切り替えると * と件数が変わる。
        press(&mut state, KeyCode::Char(' '));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" チェック（変更 2 件） ─"), "{screen}");
        assert!(screen.contains("│> *   ☐ 卵  "), "{screen}");
    }

    #[test]
    fn checklist_popup_footer_while_sending_and_result_text_until_esc() {
        let mut state = state_with_detail(true, "- [ ] 牛乳");
        press(&mut state, KeyCode::Char('t'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" チェック ─"), "{screen}");
        press(&mut state, KeyCode::Char(' '));
        let effects = press(&mut state, KeyCode::Enter);
        let [Effect::UpdateIssue { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert_eq!(
            footer_line(&screen),
            " 送信中…  Ctrl+C 終了（結果は分からなくなります）"
        );
        let effects = state.update(Msg::IssueUpdated {
            generation: *generation,
            result: Err(crate::tui::state::WriteFailure {
                message: "通信エラー".to_string(),
                write: crate::Write::Unknown,
            }),
        });
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│通信エラー"), "{screen}");
        assert!(
            screen.contains("再送せず、Backlog で確認してください"),
            "{screen}"
        );
        assert!(!screen.contains("牛乳  "), "{screen}");
        assert_eq!(footer_line(&screen), " Esc 閉じる  Ctrl+C 終了");
        // 裏の取り直しが失敗してエラーが入っても、案内は隠れない。
        let [Effect::FetchIssues { target, .. }, ..] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::IssuesLoaded {
            target: *target,
            result: Err("取り直しの失敗".to_string()),
        });
        assert!(state.error.is_some());
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert_eq!(footer_line(&screen), " Esc 閉じる  Ctrl+C 終了");
    }

    fn press(state: &mut State, code: KeyCode) -> Vec<Effect> {
        state.update(Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)))
    }

    fn press_ctrl_p(state: &mut State) {
        state.update(Msg::Key(KeyEvent::new(
            KeyCode::Char('p'),
            KeyModifiers::CONTROL,
        )));
    }

    /// `state_with_detail` で検索のダイアログを開き、候補が届いた状態。
    fn with_search_dialog() -> State {
        let mut state = state_with_detail(true, "本文");
        let effects = press(&mut state, KeyCode::Char('/'));
        let [Effect::FetchSearchCandidates { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let candidate = |id, name: &str| Candidate {
            id,
            name: name.to_string(),
        };
        state.update(Msg::SearchCandidatesLoaded {
            generation: *generation,
            result: Ok(super::super::state::Candidates {
                statuses: vec![candidate(11, "未対応"), candidate(12, "処理中\u{1b}")],
                users: vec![candidate(21, "自分の名前"), candidate(22, "他の人")],
                milestones: vec![candidate(31, "v1")],
                myself_id: 21,
            }),
        });
        state
    }

    #[test]
    fn search_dialog_shows_fields_and_disabled_conditions_for_all_projects() {
        let mut state = with_search_dialog();
        for c in "日本か\u{3099}".chars() {
            press(&mut state, KeyCode::Char(c));
        }
        press(&mut state, KeyCode::Tab);
        press(&mut state, KeyCode::Tab);
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains("[x] 完了以外"), "{screen}");
        press(&mut state, KeyCode::Char(' '));
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains(" 検索 "), "{screen}");
        assert!(screen.contains("[ ] 完了以外"), "{screen}");
        assert!(
            screen.contains("キーワード (K): 日本か\u{3099}"),
            "{screen}"
        );
        assert!(screen.contains(">[x] 未対応"), "{screen}");
        assert!(screen.contains("[ ] 処理中\\u{1b}"), "{screen}");
        assert!(screen.contains("[ ] 自分 "), "{screen}");
        assert!(screen.contains("Space 選択"), "{screen}");
        assert!(!screen.contains("（無効）"), "{screen}");

        // 全プロジェクトでは、状態とマイルストーンを使わないと分かる。
        press(&mut state, KeyCode::BackTab);
        press(&mut state, KeyCode::Char(' '));
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains("全プロジェクト (P): [x]"), "{screen}");
        assert!(screen.contains("状態 (S)（無効）"), "{screen}");
        assert!(screen.contains("マイルストーン (M)（無効）"), "{screen}");
        assert!(screen.contains("[-] v1"), "{screen}");
        assert!(screen.contains("[-] 未対応"), "{screen}");
        assert!(screen.contains("[ ] 自分 "), "{screen}");
        assert!(screen.contains("[-] 他の人"), "{screen}");

        // 実行すると、課題一覧のタイトルに条件が出る。
        press(&mut state, KeyCode::Enter);
        let screen = sized_screen(&state, 100, 40);
        assert!(
            screen.contains("課題 全プロジェクト 「日本か\u{3099}」  ページ 1"),
            "{screen}"
        );
    }

    #[test]
    fn search_dialog_fits_the_smallest_terminal() {
        let mut state = with_search_dialog();
        for c in "検索".chars() {
            press(&mut state, KeyCode::Char(c));
        }
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert_eq!(lines.len(), usize::from(MIN_HEIGHT), "{screen}");
        assert!(lines[0].starts_with(" 名前 (AAA)"), "{screen}");
        assert!(screen.contains(" 検索 "), "{screen}");
        assert!(screen.contains("キーワード (K): 検索"), "{screen}");
        assert!(screen.contains("全プロジェクト (P): [ ]"), "{screen}");
        assert!(
            lines[usize::from(MIN_HEIGHT) - 1].contains("Enter 検索"),
            "{screen}"
        );
    }

    #[test]
    fn dialog_width_stops_growing_at_the_width_in_a_100_column_terminal() {
        let state = with_search_dialog();
        // 検索の枠の上端（`─` の連続と、その右端の `┐`）の幅。
        let width_of = |cols: u16| {
            let screen = sized_screen(&state, cols, MIN_HEIGHT);
            let line = screen
                .lines()
                .find(|l| l.contains(" 検索 ─"))
                .unwrap()
                .to_string();
            let top = &line[line.find(" 検索 ").unwrap()..];
            let top = &top[..top.find('┐').unwrap() + '┐'.len_utf8()];
            Line::raw(top).width() + 1 // 左上の角の1桁
        };
        assert_eq!(width_of(MIN_WIDTH), usize::from(MIN_WIDTH - 4));
        assert_eq!(width_of(250), usize::from(MIN_WIDTH - 4));
    }

    #[test]
    fn terminal_narrower_than_100_columns_shows_only_the_guide_until_widened() {
        let mut state = state_with_detail(true, "本文");
        let screen = sized_screen(&state, MIN_WIDTH - 1, 40);
        assert!(screen.starts_with("端末が小さすぎます"), "{screen}");
        assert!(screen.contains("100x25 以上に広げてください"), "{screen}");
        assert!(screen.contains("現在 99x40"), "{screen}");
        assert!(!screen.contains("名前 (AAA)"), "{screen}");
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT - 1);
        assert!(screen.contains("現在 100x24"), "{screen}");
        // 広げると元の画面に戻る。
        press(&mut state, KeyCode::Esc);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.starts_with(" 名前 (AAA)"), "{screen}");
        assert!(!screen.contains("端末が小さすぎます"), "{screen}");
    }

    #[test]
    fn list_screen_fits_a_full_page_with_badges_arrows_and_dates_in_the_smallest_terminal() {
        let mut state = state_with_detail(true, "本文");
        press(&mut state, KeyCode::Esc);
        let list = state.issue_list.as_mut().unwrap();
        let issues = &mut list.pages.get_mut(&0).unwrap().issues;
        let row = issues[0].clone();
        // 優先度は 高・中・低 と、矢印のない ID（名前を出す）を順に置く。
        let priorities = [
            (Some(2), "高"),
            (Some(3), "中"),
            (Some(4), "低"),
            (None, ""),
        ];
        *issues = (0..100)
            .map(|i| IssueRow {
                key: format!("AAA-{}", i + 1),
                priority_id: priorities[i % 4].0,
                priority: priorities[i % 4].1.to_string(),
                summary: "件名0123456789012345678901234567890".to_string(),
                ..row.clone()
            })
            .collect();
        issues[3].priority = "最高".to_string();
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, true);
        let screen = buffer_text(&buffer);
        let lines: Vec<&str> = screen.lines().collect();
        assert_eq!(
            lines[0],
            format!(" 名前 (AAA){}スペース ", " ".repeat(100 - 11 - 9)),
            "{screen}"
        );
        // キーの列はページで一番長いキー（`AAA-100`）の 7 桁、件名は残りの 37 桁。
        assert_eq!(
            lines[2],
            "│  種別       キー    件名                                  担当者     状態       優先度 更新日    │",
            "{screen}"
        );
        // 1ページ100件のうち20行が見え、更新日は JST の日付だけ。件名は 25 桁以上読める。
        assert_eq!(
            lines[3],
            "│> タスク     AAA-1   件名0123456789012345678901234567890              未対応       ↑    2026-12-01│",
            "{screen}"
        );
        assert!(lines[6].contains(" 最高   2026-12-01"), "{screen}");
        assert!(lines[22].contains("AAA-20 "), "{screen}");
        assert!(!screen.contains("AAA-21 "), "{screen}");
        assert!(!screen.contains("09:00"), "{screen}");
        assert!(!screen.contains("2026-12-01T00:00:00Z"), "{screen}");
        // 種別と状態は Backlog の色の文字（背景は塗らない）、矢印は優先度の色。
        let cell = |line: usize, text: &str| {
            let y = u16::try_from(line).unwrap();
            let x = (0..buffer.area.width)
                .find(|&x| buffer[(x, y)].symbol() == text)
                .unwrap_or_else(|| panic!("{text} {screen}"));
            buffer[(x, y)].style()
        };
        let task = (Some(Color::Rgb(0x7e, 0xa8, 0x00)), Some(Color::Reset));
        assert_eq!(badge_colors(&buffer, 4, 3..9), vec![task; 3], "{screen}");
        let status = (Some(Color::Rgb(0xed, 0x80, 0x77)), Some(Color::Reset));
        assert_eq!(
            badge_colors(&buffer, 4, 71..77),
            vec![status; 3],
            "{screen}"
        );
        for (line, arrow, fg) in [
            (7, "↑", Color::Rgb(0xc4, 0x37, 0x64)),
            (4, "→", Color::Rgb(0x58, 0x70, 0xd5)),
            (5, "↓", Color::Rgb(0x67, 0x92, 0x7d)),
        ] {
            assert_eq!(cell(line, arrow).fg, Some(fg), "{arrow}");
        }
        // 矢印は 6 桁の優先度のセルの中央（左に 2 桁）。セルの左端は見出しの `優` の位置。
        let x_of = |line: u16, text: &str| {
            (0..buffer.area.width)
                .find(|&x| buffer[(x, line)].symbol() == text)
                .unwrap_or_else(|| panic!("{text} {screen}"))
        };
        assert_eq!(x_of(3, "↑"), x_of(2, "優") + 2, "{screen}");
        // 一覧の画面に詳細とコメントのパネルはない。
        assert!(!screen.contains(" 詳細 "), "{screen}");
        assert!(!screen.contains(" コメント "), "{screen}");
        assert!(
            lines[usize::from(MIN_HEIGHT) - 1].contains("Enter詳細"),
            "{screen}"
        );

        // `NO_COLOR` ではバッジは `[名前]` の文字だけ、矢印は色なし。
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, false);
        let plain = buffer_text(&buffer);
        let plain_lines: Vec<&str> = plain.lines().collect();
        assert_eq!(
            plain_lines[4],
            "│  [タスク]   AAA-2   件名0123456789012345678901234567890              [未対応]     →    2026-12-01│",
            "{plain}"
        );
        for line in 3..6 {
            let y = u16::try_from(line).unwrap();
            for x in 0..buffer.area.width {
                let style = buffer[(x, y)].style();
                assert_eq!(
                    (style.fg, style.bg),
                    (Some(Color::Reset), Some(Color::Reset)),
                    "{plain}"
                );
            }
        }

        // 詳細の画面は、詳細とコメントを上下に置く。
        press(&mut state, KeyCode::Enter);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" 詳細 AAA-1 "), "{screen}");
        assert!(screen.contains(" コメント"), "{screen}");
        assert!(!screen.contains("AAA-20 "), "{screen}");
    }

    #[test]
    fn list_scrolls_to_keep_selection_visible_in_the_smallest_terminal() {
        let mut state = state_with_detail(true, "本文");
        press(&mut state, KeyCode::Esc);
        let list = state.issue_list.as_mut().unwrap();
        let issues = &mut list.pages.get_mut(&0).unwrap().issues;
        let row = issues[0].clone();
        *issues = (0..100)
            .map(|i| IssueRow {
                key: format!("AAA-{}", i + 1),
                ..row.clone()
            })
            .collect();
        // 描画が返す見えている行数を状態へ戻す（`bl` の描画ループと同じ）。
        let rows_of = |state: &State| {
            let mut terminal = Terminal::new(TestBackend::new(MIN_WIDTH, MIN_HEIGHT)).unwrap();
            let mut limits = ScrollLimits::default();
            terminal
                .draw(|frame| limits = draw(frame, state, true))
                .unwrap();
            limits.issue_rows
        };
        let rows = rows_of(&state);
        assert_eq!(rows, 20);
        state.update(Msg::IssueListRows { rows });
        let visible_keys = |screen: &str| -> Vec<String> {
            screen
                .lines()
                .skip(3)
                .take(20)
                .map(|l| l.split_whitespace().nth(2).unwrap_or_default().to_string())
                .collect()
        };

        // 25 行下へ動かすと、選択（`AAA-26`）が最下行に来るようにスクロールする。
        for _ in 0..25 {
            press(&mut state, KeyCode::Down);
        }
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        let keys = visible_keys(&screen);
        assert_eq!(keys.first().map(String::as_str), Some("AAA-7"), "{screen}");
        assert_eq!(keys.last().map(String::as_str), Some("AAA-26"), "{screen}");
        assert!(lines[22].starts_with("│>"), "{screen}");
        assert!(lines[22].contains("AAA-26 "), "{screen}");

        // End でページの末尾、選択は最下行。
        press(&mut state, KeyCode::End);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let keys = visible_keys(&screen);
        assert_eq!(keys.first().map(String::as_str), Some("AAA-81"), "{screen}");
        assert_eq!(keys.last().map(String::as_str), Some("AAA-100"), "{screen}");
        assert!(
            screen.lines().nth(22).unwrap().starts_with("│>"),
            "{screen}"
        );
    }

    /// 課題一覧の画面にし、表示中のページを `rows` に置き換える（他の項目は `state_with_detail` の課題のまま）。
    fn list_with_rows(rows: &[(&str, &str, &str, &str)]) -> State {
        let mut state = state_with_detail(true, "本文");
        press(&mut state, KeyCode::Esc);
        let list = state.issue_list.as_mut().unwrap();
        let issues = &mut list.pages.get_mut(&0).unwrap().issues;
        let row = issues[0].clone();
        *issues = rows
            .iter()
            .map(|&(issue_type, key, summary, status)| IssueRow {
                issue_type: issue_type.to_string(),
                key: key.to_string(),
                summary: summary.to_string(),
                status: status.to_string(),
                ..row.clone()
            })
            .collect();
        state
    }

    #[test]
    fn list_badges_color_the_name_left_aligned_or_cut_a_long_name() {
        // 名前は左に寄せ、セルより長い名前は先頭から出て末尾が切れる。2行目（選択していない行）で確かめる。
        let mut state = list_with_rows(&[
            ("Bug", "AAA-1", "件名", "とても長い状態の名前"),
            ("Bug", "AAA-2", "件名", "とても長い状態の名前"),
        ]);
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, true);
        let screen = buffer_text(&buffer);
        let lines: Vec<&str> = screen.lines().collect();
        assert!(lines[4].starts_with("│  Bug        AAA-2 件名"), "{screen}");
        assert!(lines[4].contains(" とても長い   →"), "{screen}");
        // 文字だけ Backlog の色で、背景は塗らない。
        let x = (0..buffer.area.width)
            .find(|&x| buffer[(x, 4)].symbol() == "と")
            .unwrap();
        let bug = (Some(Color::Rgb(0x7e, 0xa8, 0x00)), Some(Color::Reset));
        assert_eq!(badge_colors(&buffer, 4, 3..6), vec![bug; 3], "{screen}");
        let status = (Some(Color::Rgb(0xed, 0x80, 0x77)), Some(Color::Reset));
        assert_eq!(
            badge_colors(&buffer, 4, x..x + 10),
            vec![status; 5],
            "{screen}"
        );
        for x in 0..buffer.area.width {
            assert_eq!(buffer[(x, 4)].style().bg, Some(Color::Reset), "{screen}");
        }
        // 選択の行は反転するだけで、種別・状態・矢印に色を付けない（反転で色の帯にならない）。
        // 全角の文字の後ろの埋めのセルは飛ばす。
        let mut x = 1;
        while x < buffer.area.width - 1 {
            let cell = &buffer[(x, 3)];
            assert_eq!(cell.style().fg, Some(Color::Reset), "{x} {screen}");
            assert!(cell.modifier.contains(Modifier::REVERSED), "{x} {screen}");
            x += u16::try_from(Line::raw(cell.symbol()).width().max(1)).unwrap();
        }
        // フォーカスが一覧にない（ポップアップを開いている）間は、選択の行も色を付ける。
        state.focus = Focus::Projects;
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, true);
        assert_eq!(badge_colors(&buffer, 3, 3..6), vec![bug; 3]);

        // `NO_COLOR` では `[名前]` を左に寄せ、色なし。
        let buffer = draw_buffer(&state, MIN_WIDTH, MIN_HEIGHT, false);
        let plain = buffer_text(&buffer);
        let plain_lines: Vec<&str> = plain.lines().collect();
        assert!(
            plain_lines[3].starts_with("│> [Bug]      AAA-1 件名"),
            "{plain}"
        );
        assert!(plain_lines[3].contains(" [とても長 "), "{plain}");
    }

    #[test]
    fn list_key_column_fits_the_longest_key_on_the_page_up_to_leaving_25_columns_for_the_summary() {
        let summary = "長い件名の課題です。ここから先は切れるかもしれない文字列が続きます";
        // 短いキーだけなら、見出しの `キー` の 4 桁。
        let state = list_with_rows(&[("タスク", "A-1", summary, "未対応")]);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert!(lines[2].starts_with("│  種別       キー 件名 "), "{screen}");
        assert!(lines[3].contains(" A-1  長い件名"), "{screen}");

        // 長いキーは切れずに出て、件名がその分短くなる。件名の末尾は `…`。
        let state = list_with_rows(&[
            ("タスク", "A-1", summary, "未対応"),
            ("タスク", "LONGPROJECT-12345", summary, "未対応"),
        ]);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        // キー 17 桁、件名は 44 − 17 = 27 桁。
        assert!(
            lines[4].contains(" LONGPROJECT-12345 長い件名の課題です。ここか… "),
            "{screen}"
        );
        assert!(
            lines[3].contains(&format!(" A-1{} 長い件名", " ".repeat(14))),
            "{screen}"
        );

        // 上限（100 列で 19 桁）を超えるキーは切れ、件名に 25 桁残る。キーには `…` を付けない。
        let long_key = "VERYLONGPROJECTKEY-123456";
        let state = list_with_rows(&[("タスク", long_key, summary, "未対応")]);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert!(
            lines[3].contains(" VERYLONGPROJECTKEY- 長い件名の課題です。ここ… "),
            "{screen}"
        );
        assert_eq!(Line::raw("長い件名の課題です。ここ…").width(), 25);

        // 広い端末（右端が2列のままの 129 列）では上限が広がってキーが切れず、件名も長く出る（キー 25 桁、件名 73 − 25 = 48 桁）。
        let screen = sized_screen(&state, 129, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        let wide = ellipsis(summary, 48);
        assert_eq!(wide, "長い件名の課題です。ここから先は切れるかもしれ…");
        assert!(
            lines[3].contains(&format!(" {long_key} {wide} ")),
            "{screen}"
        );
    }

    #[test]
    fn list_right_columns_switch_headers_and_values_and_keep_the_key_and_summary_rule() {
        let summary = "長い件名の課題です。ここから先は切れるかもしれない文字列が続きます";
        let long_key = "LONGPROJECT-12345";
        let mut state = list_with_rows(&[
            ("タスク", "AAA-1", summary, "未対応"),
            ("タスク", long_key, summary, "未対応"),
        ]);
        let issues = &mut state
            .issue_list
            .as_mut()
            .unwrap()
            .pages
            .get_mut(&0)
            .unwrap()
            .issues;
        // 1行目は値あり（複数のカテゴリーとマイルストーン、JST で日付が変わる時刻、制御文字）、2行目は空。
        issues[0].categories = vec!["画面".to_string(), "API".to_string()];
        issues[0].milestones = vec!["v1".to_string(), "v2\u{1b}".to_string()];
        issues[0].start_date = "2026-12-10T00:00:00Z".to_string();
        issues[0].due_date = "2026-12-20T15:00:00Z".to_string();
        issues[0].created_user = "登録した人".to_string();
        issues[0].created = "2026-11-30T15:30:00Z".to_string();

        // 各組の見出しと、1行目の値。100 列の表の内側は 98 桁、選択の記号 2、列の間 6、種別・担当者・状態 30。
        // キーと件名の幅は 98 − 38 − 右端の2列。キーは一番長いキーの幅で、件名に 25 桁残る幅で抑える。
        let cases = [
            // 組1: 右端 16、キーと件名 44。キー 17 桁、件名 27 桁。
            (
                ListColumns::PriorityUpdated,
                "│  種別       キー              件名                        担当者     状態       優先度 更新日    │",
                "未対応       →    2026-12-01│",
                (17_u16, 27_u16),
            ),
            // 組2: 右端 24、キーと件名 36。キーの上限は 11 桁。
            (
                ListColumns::CategoryMilestone,
                "│  種別       キー        件名                      担当者     状態       カテゴリー マイルストーン│",
                "   画面, API  v1, v2\\u{1b}  │",
                (11, 25),
            ),
            // 組3: 右端 20、キーと件名 40。キーの上限は 15 桁。
            (
                ListColumns::StartDue,
                "│  種別       キー            件名                      担当者     状態       開始日     期限日    │",
                "   2026-12-10 2026-12-21│",
                (15, 25),
            ),
            // 組4: 右端 20。登録日は JST の日付。
            (
                ListColumns::CreatedUserCreated,
                "│  種別       キー            件名                      担当者     状態       登録者     登録日    │",
                "   登録した人 2026-12-01│",
                (15, 25),
            ),
        ];
        for (columns, header, first_row_end, (key_width, summary_width)) in cases {
            state.list_columns = columns;
            let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
            let lines: Vec<&str> = screen.lines().collect();
            assert_eq!(lines[2], header, "{columns:?} {screen}");
            assert!(lines[3].ends_with(first_row_end), "{columns:?} {screen}");
            // 長いキーの行で、キーの列（上限で切れる）と件名の幅（末尾 `…`）。
            let shown_key: String = long_key.chars().take(usize::from(key_width)).collect();
            let cut = ellipsis(summary, summary_width);
            assert_eq!(Line::raw(cut.as_str()).width(), usize::from(summary_width));
            assert!(
                lines[4].contains(&format!(" {shown_key} {cut} ")),
                "{columns:?} {screen}"
            );
            // 値のない行の右端の2列は空欄（組1 は優先度の矢印と更新日がある）。
            if columns != ListColumns::PriorityUpdated {
                let [(_, right), (_, last)] = list_columns_layout(columns);
                let blank = " ".repeat(usize::from(1 + right + last));
                assert!(
                    lines[4].ends_with(&format!("{blank}│")),
                    "{columns:?} {screen}"
                );
            }
        }
    }

    #[test]
    fn list_shows_two_sets_from_130_columns_and_all_sets_from_180_columns() {
        let mut state = list_with_rows(&[("タスク", "AAA-1", "件名", "未対応")]);
        let all = "優先度 更新日     カテゴリー マイルストーン 開始日     期限日     登録者     登録日    │";
        for columns in ListColumns::ORDER {
            state.list_columns = columns;
            let screen = sized_screen(&state, 180, MIN_HEIGHT);
            let lines: Vec<&str> = screen.lines().collect();
            assert!(lines[2].ends_with(all), "{columns:?} {screen}");
            assert!(
                lines[2].starts_with("│  種別       キー  件名 "),
                "{screen}"
            );
        }
        // 130〜179 列では選んだ組を含む2組の4列（1と2、3と4）。129 列では選んだ組の2列だけ。
        let header = |state: &State, width: u16| {
            sized_screen(state, width, MIN_HEIGHT)
                .lines()
                .nth(2)
                .unwrap()
                .to_string()
        };
        let first = "優先度 更新日     カテゴリー マイルストーン│";
        let second = "開始日     期限日     登録者     登録日    │";
        for (columns, expected) in [
            (ListColumns::PriorityUpdated, first),
            (ListColumns::CategoryMilestone, first),
            (ListColumns::StartDue, second),
            (ListColumns::CreatedUserCreated, second),
        ] {
            state.list_columns = columns;
            for width in [130, 179] {
                let line = header(&state, width);
                assert!(line.ends_with(expected), "{columns:?} {width} {line}");
                assert!(line.starts_with("│  種別       キー  件名 "), "{line}");
            }
        }
        let line = header(&state, 129);
        assert!(line.ends_with("登録者     登録日    │"), "{line}");
        assert!(!line.contains("開始日"), "{line}");
    }

    #[test]
    fn readable_lightens_only_dark_colors() {
        assert_eq!(
            readable(Color::Rgb(0x99, 0, 0)),
            Color::Rgb(0xc1, 0x66, 0x66)
        );
        assert_eq!(
            readable(Color::Rgb(0x7e, 0xa8, 0x00)),
            Color::Rgb(0x7e, 0xa8, 0x00)
        );
        assert_eq!(readable(Color::Rgb(0, 0, 0)), Color::Rgb(0x66, 0x66, 0x66));
        assert_eq!(
            readable(Color::Rgb(255, 255, 255)),
            Color::Rgb(255, 255, 255)
        );
    }

    #[test]
    fn ellipsis_cuts_by_display_width_and_ends_with_an_ellipsis() {
        assert_eq!(ellipsis("abc", 3), "abc");
        assert_eq!(ellipsis("abcd", 3), "ab…");
        assert_eq!(ellipsis("件名です", 8), "件名です");
        // 全角は 2 桁。`…` の 1 桁を足して入るところまで。
        assert_eq!(ellipsis("件名です", 7), "件名で…");
        assert_eq!(ellipsis("件名です", 6), "件名…");
        assert_eq!(ellipsis("a件名", 3), "a…");
        // `❤️`（U+2764 U+FE0F）は1文字ずつなら 1+0 桁、文字列では 2 桁。文字列の幅で数え、`…` が落ちない。
        // 幅 4 では U+FE0F を足すと `…` が入らないので、`❤` だけ（1 桁）残る。
        assert_eq!(Line::raw("❤️").width(), 2);
        let cut = ellipsis("ab❤️cd", 4);
        assert_eq!(cut, "ab❤…");
        assert!(Line::raw(cut.as_str()).width() <= 4, "{cut}");
        assert_eq!(ellipsis("ab❤️cd", 5), "ab❤️…");
    }

    #[test]
    fn project_popup_lists_projects_over_the_list_screen() {
        let (mut state, effects) = State::new(
            Startup::Popup { notice: None },
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        let [Effect::FetchProjects { generation }, Effect::FetchMyself] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let project = |id, key: &str| Project {
            id,
            key: key.to_string(),
            name: format!("{key} の名前\u{1b}"),
            markdown: true,
            subtasking_enabled: true,
            grandchild_issue_enabled: true,
        };
        state.update(Msg::ProjectsLoaded {
            generation: *generation,
            result: Ok((
                "スペース".to_string(),
                vec![project(1, "AAA"), project(2, "BBB")],
            )),
        });
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert!(lines[0].starts_with(" プロジェクト未選択 "), "{screen}");
        assert!(lines[0].ends_with(" スペース "), "{screen}");
        assert!(screen.contains(" プロジェクト "), "{screen}");
        assert!(screen.contains("│検索: "), "{screen}");
        assert!(screen.contains("> AAA の名前\\u{1b} (AAA)"), "{screen}");
        assert!(screen.contains("BBB の名前\\u{1b} (BBB)"), "{screen}");
        assert_eq!(
            lines[usize::from(MIN_HEIGHT) - 1].trim_end(),
            " 文字で絞り込み ↑↓選択 Enter開く Esc消す Ctrl+C終了",
            "{screen}"
        );

        // 入力で絞り込み、一致がなければ一覧は空で検索の欄だけが残る。
        for c in "bb".chars() {
            press(&mut state, KeyCode::Char(c));
        }
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│検索: bb"), "{screen}");
        assert!(screen.contains("> BBB の名前"), "{screen}");
        assert!(!screen.contains("AAA の名前"), "{screen}");
        press(&mut state, KeyCode::Char('x'));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains("│検索: bbx"), "{screen}");
        assert!(!screen.contains("の名前"), "{screen}");
    }

    /// `screen` と同じ大きさで描いたときのスクロールの上限。
    fn drawn_limits(state: &State) -> ScrollLimits {
        let mut terminal = Terminal::new(TestBackend::new(100, 80)).unwrap();
        let mut limits = None;
        terminal
            .draw(|frame| limits = Some(draw(frame, state, true)))
            .unwrap();
        limits.unwrap()
    }

    #[test]
    fn project_popup_opened_on_detail_screen_is_drawn_over_the_detail_screen() {
        let mut state = state_with_detail(true, "本文の一行目");
        for focus in [Focus::Detail, Focus::Comments] {
            state.focus = focus;
            let limits_before = drawn_limits(&state);
            press_ctrl_p(&mut state);
            assert_eq!(state.focus, Focus::Projects);
            let screen = screen(&state);
            assert!(screen.contains(" プロジェクト（取得中） "), "{screen}");
            assert!(screen.contains("> 名前 (AAA)"), "{screen}");
            assert!(screen.contains(" 詳細 AAA-1 "), "{screen}");
            assert!(screen.contains("本文の一行目"), "{screen}");
            assert!(screen.contains(" コメント"), "{screen}");
            assert!(!screen.contains(" 課題 AAA "), "{screen}");
            // スクロールの上限も詳細の画面のもの（開く前と同じ配置）。
            let limits = drawn_limits(&state);
            assert_eq!(
                (limits.detail, limits.comments),
                (limits_before.detail, limits_before.comments)
            );
            press(&mut state, KeyCode::Esc);
            assert_eq!(state.focus, focus);
        }
    }

    #[test]
    fn header_shows_project_name_and_key_left_and_space_name_right() {
        let mut state = state_with_detail(true, "本文");
        press(&mut state, KeyCode::Esc);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let header = screen.lines().next().unwrap();
        assert!(header.starts_with(" 名前 (AAA) "), "{screen}");
        assert!(header.ends_with(" スペース "), "{screen}");
        assert!(!screen.contains(" bl "), "{screen}");
        assert!(!screen.contains("（JST）"), "{screen}");
        assert!(!screen.contains("プロジェクト: "), "{screen}");
        // 課題一覧のパネルのタイトルは変わらない。
        assert!(screen.contains(" 課題 AAA "), "{screen}");

        // Ctrl+P で開いたポップアップの案内は、閉じられることを含む。
        press_ctrl_p(&mut state);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert!(screen.contains(" プロジェクト（取得中） "), "{screen}");
        assert!(screen.contains("> 名前 (AAA)"), "{screen}");
        assert_eq!(
            lines[usize::from(MIN_HEIGHT) - 1].trim_end(),
            " 文字で絞り込み ↑↓選択 Enter開く Esc消す/閉じる Ctrl+C終了",
            "{screen}"
        );

        // 名前の解決の前は、指定したキーか ID をそのまま出す。
        let (state, _) = State::new(
            Startup::Workdir("BBB".to_string()),
            Vec::new(),
            IssueCreateSettings::default(),
            SPACE_URL.to_string(),
        );
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(
            screen.lines().next().unwrap().starts_with(" BBB "),
            "{screen}"
        );
    }

    /// `state_with_detail` で作成のフォームを開き、候補と設定の初期値（種別 タスク、優先度 中、担当者 自分）が届いた状態。
    fn with_create_form() -> State {
        let mut state = state_with_detail(true, "本文");
        let effects = press(&mut state, KeyCode::Char('c'));
        let [Effect::FetchCreateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let candidate = |id, name: &str| Candidate {
            id,
            name: name.to_string(),
        };
        state.update(Msg::CreateOptionsLoaded {
            generation: *generation,
            result: Ok(CreateOptions {
                candidates: CreateCandidates {
                    issue_types: vec![candidate(41, "タスク"), candidate(42, "バグ\u{1b}")],
                    priorities: vec![candidate(51, "高"), candidate(52, "中")],
                    users: vec![candidate(21, "自分の名前"), candidate(22, "他の人")],
                    milestones: vec![candidate(31, "v1"), candidate(32, "v2")],
                    myself_id: 21,
                    statuses: Vec::new(),
                    resolutions: Vec::new(),
                },
                issue_type_id: Some(41),
                priority_id: Some(52),
                assignee_id: Some(21),
                defaults_error: None,
            }),
        });
        for c in "日本語の件名".chars() {
            press(&mut state, KeyCode::Char(c));
        }
        state.update(Msg::EditorClosed {
            result: Ok("一行目\n二行目\n".to_string()),
        });
        state
    }

    #[test]
    fn create_form_shows_fields_defaults_and_confirm_screen() {
        let mut state = with_create_form();
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains(" 課題の作成 AAA "), "{screen}");
        assert!(screen.contains("件名* (T): 日本語の件名"), "{screen}");
        assert!(screen.contains("本文 (E): 2行 一行目"), "{screen}");
        assert!(screen.contains("│[x] タスク"), "{screen}");
        assert!(screen.contains("[ ] バグ\\u{1b}"), "{screen}");
        assert!(screen.contains("[x] 中"), "{screen}");
        assert!(screen.contains("[x] 自分 "), "{screen}");
        assert!(screen.contains("[ ] 自分の名前"), "{screen}");
        assert!(screen.contains("Enter 確認へ"), "{screen}");

        press(&mut state, KeyCode::Enter);
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains(" 課題の作成の確認 AAA "), "{screen}");
        assert!(screen.contains("件名: 日本語の件名"), "{screen}");
        assert!(
            screen.contains("種別: タスク  優先度: 中  担当者: 自分"),
            "{screen}"
        );
        assert!(screen.contains("マイルストーン: なし"), "{screen}");
        assert!(screen.contains("開始日: なし  期限日: なし"), "{screen}");
        assert!(screen.contains("二行目"), "{screen}");
        assert!(screen.contains("y 送信"), "{screen}");

        // 変更ありの取消で、破棄の確認を出す。
        press(&mut state, KeyCode::Esc);
        press(&mut state, KeyCode::Esc);
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains("入力を破棄しますか？"), "{screen}");
    }

    #[test]
    fn create_result_shows_key_or_write_result_without_resend() {
        let mut state = with_create_form();
        press(&mut state, KeyCode::Enter);
        let effects = press(&mut state, KeyCode::Char('y'));
        let [Effect::CreateIssue { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let generation = *generation;
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains("送信中…"), "{screen}");
        state.update(Msg::IssueCreated {
            generation,
            result: Err(crate::tui::state::WriteFailure {
                message: "通信エラー: 切断".to_string(),
                write: crate::Write::Unknown,
            }),
        });
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains(" 課題の作成の結果 AAA "), "{screen}");
        assert!(screen.contains("書込み: 結果不明"), "{screen}");
        assert!(
            screen.contains("再送せず、Backlog で確認してください"),
            "{screen}"
        );
        assert!(!screen.contains("y 送信"), "{screen}");
    }

    #[test]
    fn create_form_and_confirm_screen_fit_the_smallest_terminal() {
        let mut state = with_create_form();
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert_eq!(lines.len(), usize::from(MIN_HEIGHT), "{screen}");
        assert!(lines[0].starts_with(" 名前 (AAA)"), "{screen}");
        assert!(screen.contains(" 課題の作成 AAA "), "{screen}");
        assert!(screen.contains("件名* (T): 日本語の件名"), "{screen}");
        assert!(screen.contains("開始日 (B): "), "{screen}");
        assert!(screen.contains("本文 (E): 2行 一行目"), "{screen}");
        for guide in ["Opt+E 本文を編集", "Enter 確認へ", "Ctrl+C 終了"] {
            assert!(
                lines[usize::from(MIN_HEIGHT) - 1].contains(guide),
                "{screen}"
            );
        }

        press(&mut state, KeyCode::Enter);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert_eq!(lines.len(), usize::from(MIN_HEIGHT), "{screen}");
        assert!(screen.contains(" 課題の作成の確認 AAA "), "{screen}");
        assert!(screen.contains("件名: 日本語の件名"), "{screen}");
        // 本文の領域が狭くても、送信の案内（枠の中と最下行）は出る。
        assert!(screen.contains("y で送信"), "{screen}");
        assert!(
            lines[usize::from(MIN_HEIGHT) - 1].contains("y 送信"),
            "{screen}"
        );
    }

    #[test]
    fn not_performed_error_with_write_result_is_not_cut_off_in_the_form() {
        let mut state = with_create_form();
        press(&mut state, KeyCode::Enter);
        let effects = press(&mut state, KeyCode::Char('y'));
        let [Effect::CreateIssue { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::IssueCreated {
            generation: *generation,
            result: Err(crate::tui::state::WriteFailure {
                message:
                    "API エラー: Backlog がエラーを返しました（HTTP 400）: error.date : dueDate"
                        .to_string(),
                write: crate::Write::NotPerformed,
            }),
        });
        for (width, height) in [(100, 40), (MIN_WIDTH, MIN_HEIGHT)] {
            let screen = sized_screen(&state, width, height).replace(['│', '\n'], "");
            assert!(screen.contains("書込み: 未実施"), "{screen}");
        }
    }

    /// `state_with_detail` で `u` を押し、更新のフォームに現在の値（担当者 自分、期限日、マイルストーン v1、本文2行）を届けた状態。
    fn with_update_form() -> State {
        let mut state = state_with_detail(true, "本文");
        let effects = press(&mut state, KeyCode::Char('u'));
        let [Effect::FetchUpdateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let candidate = |id, name: &str| Candidate {
            id,
            name: name.to_string(),
        };
        state.update(Msg::UpdateOptionsLoaded {
            generation: *generation,
            result: Ok(UpdateOptions {
                candidates: CreateCandidates {
                    issue_types: vec![candidate(41, "タスク")],
                    priorities: vec![candidate(51, "高")],
                    statuses: vec![candidate(11, "未対応"), candidate(12, "処理中\u{1b}")],
                    resolutions: vec![candidate(0, "対応済み")],
                    users: vec![candidate(21, "自分の名前")],
                    milestones: vec![candidate(31, "v1")],
                    myself_id: 21,
                },
                current: NewIssue {
                    project_id: 1,
                    summary: "件名".to_string(),
                    description: "一行目\n二行目\n".to_string(),
                    issue_type_id: Some(41),
                    priority_id: Some(51),
                    status_id: Some(11),
                    assignee_id: Some(21),
                    due_date: "2026-12-20".to_string(),
                    milestone_ids: vec![31],
                    ..NewIssue::default()
                },
                markdown: true,
                attachment_names: vec!["same.png".to_string()],
            }),
        });
        state
    }

    #[test]
    fn update_confirm_screen_shows_only_changes_and_clears_and_fits_the_smallest_terminal() {
        let mut state = with_update_form();
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains(" 課題の更新 AAA-1 "), "{screen}");
        assert!(screen.contains("件名* (T): 件名"), "{screen}");
        assert!(screen.contains("期限日 (D): 2026-12-20"), "{screen}");
        assert!(screen.contains("本文 (E): 2行 一行目"), "{screen}");
        assert!(screen.contains(" 状態* (S) "), "{screen}");
        assert!(screen.contains(" 完了理由 (R) "), "{screen}");
        assert!(screen.contains("[x] 未対応"), "{screen}");

        // 状態を変え、担当者とマイルストーンを外し、期限日と本文を空にする。
        for code in [KeyCode::Tab, KeyCode::Tab, KeyCode::Tab] {
            press(&mut state, code);
        }
        for code in [
            KeyCode::Char('j'),
            KeyCode::Char(' '),
            KeyCode::Tab,
            KeyCode::Tab,
            KeyCode::Char(' '),
            KeyCode::Tab,
            KeyCode::Char(' '),
            KeyCode::Tab,
            KeyCode::Tab,
        ] {
            press(&mut state, code);
        }
        for _ in 0..10 {
            press(&mut state, KeyCode::Backspace);
        }
        state.update(Msg::EditorClosed {
            result: Ok(String::new()),
        });
        press(&mut state, KeyCode::Enter);
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains(" 課題の更新の確認 AAA-1 "), "{screen}");
        assert!(screen.contains("状態: 未対応 -> 処理中\\u{1b}"), "{screen}");
        assert!(
            screen.contains("担当者: 自分の名前 -> （解除）"),
            "{screen}"
        );
        assert!(
            screen.contains("マイルストーン: v1 -> （解除）"),
            "{screen}"
        );
        assert!(
            screen.contains("期限日: 2026-12-20 -> （解除）"),
            "{screen}"
        );
        assert!(screen.contains("本文: 2行 一行目 -> （解除）"), "{screen}");
        // 変更していない項目は出さない。
        for label in ["件名:", "種別:", "優先度:", "完了理由:", "開始日:"] {
            assert!(!screen.contains(label), "{label} {screen}");
        }

        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert_eq!(lines.len(), usize::from(MIN_HEIGHT), "{screen}");
        assert!(screen.contains(" 課題の更新の確認 AAA-1 "), "{screen}");
        assert!(screen.contains("状態: 未対応 -> "), "{screen}");
        assert!(screen.contains("y で送信"), "{screen}");
        assert!(
            lines[usize::from(MIN_HEIGHT) - 1].contains("y 送信"),
            "{screen}"
        );
        press(&mut state, KeyCode::Esc);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" 課題の更新 AAA-1 "), "{screen}");
        assert!(lines[0].starts_with(" 名前 (AAA)"), "{screen}");

        // 本文の違いが末尾の改行だけなら、プレビューが同じでも違いがあると出す。
        state.update(Msg::EditorClosed {
            result: Ok("一行目\n二行目".to_string()),
        });
        press(&mut state, KeyCode::Enter);
        let screen = sized_screen(&state, 100, 40);
        assert!(
            screen.contains(
                "本文: 2行 一行目 -> 2行 一行目（末尾の改行など、見えない違いがあります）"
            ),
            "{screen}"
        );
    }

    #[test]
    fn update_form_lays_out_lists_in_three_columns_by_two_rows_with_readable_milestone_at_100_columns()
     {
        const MILESTONE: &str = "二〇二七年度上期リリース";
        let mut state = state_with_detail(true, "本文");
        let effects = press(&mut state, KeyCode::Char('u'));
        let [Effect::FetchUpdateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let candidate = |id, name: &str| Candidate {
            id,
            name: name.to_string(),
        };
        state.update(Msg::UpdateOptionsLoaded {
            generation: *generation,
            result: Ok(UpdateOptions {
                candidates: CreateCandidates {
                    issue_types: vec![candidate(41, "タスク")],
                    priorities: vec![candidate(51, "高")],
                    statuses: vec![candidate(11, "未対応")],
                    resolutions: vec![candidate(0, "対応済み")],
                    users: vec![candidate(21, "自分の名前")],
                    milestones: vec![candidate(31, MILESTONE)],
                    myself_id: 21,
                },
                current: NewIssue {
                    project_id: 1,
                    summary: "件名".to_string(),
                    issue_type_id: Some(41),
                    priority_id: Some(51),
                    status_id: Some(11),
                    milestone_ids: vec![31],
                    ..NewIssue::default()
                },
                markdown: true,
                attachment_names: vec!["same.png".to_string()],
            }),
        });
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert_eq!(lines.len(), usize::from(MIN_HEIGHT), "{screen}");
        assert!(screen.contains(&format!("[x] {MILESTONE}")), "{screen}");
        // 件名 → 候補の上段（種別・優先度・状態）→ 下段（完了理由・担当者・マイルストーン）→ 日付 → 本文。
        let row = |needle: &str| {
            lines
                .iter()
                .position(|l| l.contains(needle))
                .unwrap_or_else(|| panic!("{needle} {screen}"))
        };
        let upper = row(" 種別* ");
        assert!(
            lines[upper].find(" 種別* ") < lines[upper].find(" 優先度* (P) ")
                && lines[upper].find(" 優先度* (P) ") < lines[upper].find(" 状態* (S) "),
            "{screen}"
        );
        let lower = row(" 完了理由 (R) ");
        assert!(
            lines[lower].find(" 完了理由 (R) ") < lines[lower].find(" 担当者 (A) ")
                && lines[lower].find(" 担当者 (A) ") < lines[lower].find(" マイルストーン "),
            "{screen}"
        );
        assert!(row("件名* (T): 件名") < upper, "{screen}");
        assert!(upper < lower, "{screen}");
        assert!(lower < row("開始日 (B): "), "{screen}");
        assert_eq!(row("開始日 (B): "), row("期限日 (D): "), "{screen}");
        assert!(row("開始日 (B): ") < row("本文 (E): "), "{screen}");
    }

    #[test]
    fn create_form_puts_only_the_milestone_on_the_second_row() {
        let state = with_create_form();
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        let row = |needle: &str| {
            lines
                .iter()
                .position(|l| l.contains(needle))
                .unwrap_or_else(|| panic!("{needle} {screen}"))
        };
        let upper = row(" 種別* ");
        assert!(lines[upper].contains(" 優先度* (P) "), "{screen}");
        assert!(lines[upper].contains(" 担当者 (A) "), "{screen}");
        let lower = row(" マイルストーン ");
        assert!(upper < lower, "{screen}");
        // 2段目はマイルストーン1つで、3列分の幅を使う。
        let lower_line = lines[lower].replace(" マイルストーン ", "");
        assert_eq!(lower_line.matches('┌').count(), 1, "{screen}");
        assert_eq!(lower_line.matches('┐').count(), 1, "{screen}");
        assert!(row("件名* (T): 日本語の件名") < upper, "{screen}");
        assert!(lower < row("開始日 (B): "), "{screen}");
        assert!(
            row("開始日 (B): ") < row("本文 (E): 2行 一行目"),
            "{screen}"
        );
    }

    #[test]
    fn comment_add_form_and_confirm_screen_show_body_and_changes_and_fit_the_smallest_terminal() {
        let mut state = state_with_detail(true, "本文");
        let effects = press(&mut state, KeyCode::Char('a'));
        let [Effect::FetchUpdateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let candidate = |id, name: &str| Candidate {
            id,
            name: name.to_string(),
        };
        state.update(Msg::UpdateOptionsLoaded {
            generation: *generation,
            result: Ok(UpdateOptions {
                candidates: CreateCandidates {
                    issue_types: vec![candidate(41, "タスク")],
                    priorities: vec![candidate(51, "高")],
                    statuses: vec![candidate(11, "未対応"), candidate(12, "処理中")],
                    resolutions: vec![candidate(0, "対応済み")],
                    users: vec![candidate(21, "自分の名前")],
                    milestones: Vec::new(),
                    myself_id: 21,
                },
                current: NewIssue {
                    project_id: 1,
                    description: "課題の本文".to_string(),
                    status_id: Some(11),
                    assignee_id: Some(21),
                    ..NewIssue::default()
                },
                markdown: true,
                attachment_names: vec!["same.png".to_string()],
            }),
        });
        let screen = sized_screen(&state, 100, 40);
        assert!(screen.contains(" コメントの追加 AAA-1 "), "{screen}");
        assert!(screen.contains("本文 (E): なし"), "{screen}");
        assert!(screen.contains("[x] 未対応"), "{screen}");
        assert!(screen.contains("[x] 自分 "), "{screen}");
        state.update(Msg::EditorClosed {
            result: Ok("一行目\n二行目\n".to_string()),
        });
        // 状態を変え、担当者を外す。
        for code in [
            KeyCode::Tab,
            KeyCode::Char('j'),
            KeyCode::Char(' '),
            KeyCode::Tab,
            KeyCode::Tab,
            KeyCode::Char(' '),
            KeyCode::Enter,
        ] {
            press(&mut state, code);
        }
        for (width, height) in [(100, 40), (MIN_WIDTH, MIN_HEIGHT)] {
            let screen = sized_screen(&state, width, height);
            let lines: Vec<&str> = screen.lines().collect();
            assert_eq!(lines.len(), usize::from(height), "{screen}");
            assert!(screen.contains(" コメントの追加の確認 AAA-1 "), "{screen}");
            assert!(screen.contains("本文: 2行 一行目"), "{screen}");
            assert!(screen.contains("状態: 未対応 -> 処理中"), "{screen}");
            assert!(
                screen.contains("担当者: 自分の名前 -> （解除）"),
                "{screen}"
            );
            assert!(!screen.contains("完了理由:"), "{screen}");
            assert!(screen.contains("y で送信"), "{screen}");
            assert!(
                lines[usize::from(height) - 1].contains("y 送信"),
                "{screen}"
            );
        }
    }

    #[test]
    fn search_dialog_shows_field_keys_and_list_key_hints_at_the_smallest_terminal() {
        let mut state = with_search_dialog();
        press(&mut state, KeyCode::Tab);
        press(&mut state, KeyCode::Tab);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert_eq!(lines.len(), usize::from(MIN_HEIGHT), "{screen}");
        for name in [
            "キーワード (K): ",
            "全プロジェクト (P): ",
            " 状態 (S) ",
            " 担当者 (A) ",
            " マイルストーン (M) ",
        ] {
            assert!(screen.contains(name), "{name} {screen}");
        }
        let footer = lines[usize::from(MIN_HEIGHT) - 1];
        for hint in ["↑↓/jk 候補", "←→/hl 列", "Shift+英字 項目", "Ctrl+C 終了"] {
            assert!(footer.contains(hint), "{hint} {screen}");
        }
        // 全プロジェクトの項目では列の移動の案内を出さない。
        press(&mut state, KeyCode::BackTab);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let footer = screen.lines().last().unwrap();
        assert!(footer.contains("Shift+英字 項目"), "{screen}");
        assert!(!footer.contains("←→/hl 列"), "{screen}");
        assert!(footer.contains("Ctrl+C 終了"), "{screen}");
        // 全プロジェクトでは、項目名・キー・無効が読める。
        press(&mut state, KeyCode::Char(' '));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        assert!(screen.contains(" 状態 (S)（無効）"), "{screen}");
        assert!(screen.contains(" マイルストーン (M)（無効）"), "{screen}");
        assert!(screen.contains(" 担当者 (A) "), "{screen}");
    }

    #[test]
    fn update_form_shows_field_keys_and_list_key_hints_at_the_smallest_terminal() {
        let mut state = with_update_form();
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        for name in [
            "件名* (T): ",
            " 種別* (I) ",
            " 優先度* (P) ",
            " 状態* (S) ",
            " 完了理由 (R) ",
            " 担当者 (A) ",
            " マイルストーン (M) ",
            "開始日 (B): ",
            "期限日 (D): ",
            "本文 (E): ",
        ] {
            assert!(screen.contains(name), "{name} {screen}");
        }
        // 件名では文字の入力なので、Shift+英字の案内を出さない。
        let footer = screen.lines().last().unwrap();
        assert!(footer.contains("文字を入力"), "{screen}");
        assert!(!footer.contains("Shift+英字"), "{screen}");

        press(&mut state, KeyCode::Tab);
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let lines: Vec<&str> = screen.lines().collect();
        assert_eq!(lines.len(), usize::from(MIN_HEIGHT), "{screen}");
        let footer = lines[usize::from(MIN_HEIGHT) - 1];
        for hint in [
            "↑↓/jk 候補",
            "←→/hl 列",
            "Shift+英字 項目",
            "Enter 確認",
            "Ctrl+C 終了",
        ] {
            assert!(footer.contains(hint), "{hint} {screen}");
        }
        state.update(Msg::Key(KeyEvent::new(
            KeyCode::Char('E'),
            KeyModifiers::SHIFT,
        )));
        let screen = sized_screen(&state, MIN_WIDTH, MIN_HEIGHT);
        let footer = screen.lines().last().unwrap();
        assert!(footer.contains("e editor で編集"), "{screen}");
        assert!(footer.contains("Shift+英字 項目"), "{screen}");
        assert!(footer.contains("Ctrl+C 終了"), "{screen}");
    }

    /// 開いているフォームの添付の項目で、（名前、大きさ）のファイルを加える。
    fn attach(state: &mut State, files: &[(&str, u64)]) {
        while state.create.as_ref().unwrap().field != CreateField::Attachments {
            press(state, KeyCode::Tab);
        }
        state.update(Msg::Paste("x".to_string()));
        let effects = press(state, KeyCode::Enter);
        let [Effect::CheckAttachments { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::AttachmentsChecked {
            generation: *generation,
            result: Ok(files
                .iter()
                .map(|(name, size)| LocalFile {
                    path: name.into(),
                    name: name.to_string(),
                    size: *size,
                })
                .collect()),
        });
    }

    /// 更新のフォームをコメントの追加のフォームとして開いた状態。
    fn with_comment_form() -> State {
        let mut state = with_update_form();
        let form = state.create.as_ref().unwrap();
        let options = UpdateOptions {
            candidates: form.candidates.clone().unwrap(),
            current: form.initial.clone(),
            markdown: true,
            attachment_names: vec!["same.png".to_string()],
        };
        press(&mut state, KeyCode::Esc);
        let effects = press(&mut state, KeyCode::Char('a'));
        let [Effect::FetchUpdateOptions { generation, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        state.update(Msg::UpdateOptionsLoaded {
            generation: *generation,
            result: Ok(options),
        });
        state
    }

    fn smallest(state: &State) -> String {
        sized_screen(state, MIN_WIDTH, MIN_HEIGHT)
    }

    #[test]
    fn attachment_field_and_its_keys_fit_the_smallest_terminal() {
        for mut state in [with_create_form(), with_update_form(), with_comment_form()] {
            assert!(smallest(&state).contains("添付 (F): なし"));
            attach(
                &mut state,
                &[
                    ("1.txt", 12),
                    ("2.txt", 1536),
                    ("3.txt", 1),
                    ("4\u{1b}.txt", 3 << 20),
                ],
            );
            let screen = smallest(&state);
            // 選んだ行（最後に加えたファイル）まで一覧が送られる。
            assert!(screen.contains("添付 (F): 4件"), "{screen}");
            assert!(screen.contains("> 4\\u{1b}.txt（3.0 MB）"), "{screen}");
            assert!(screen.contains("  2.txt（1.5 KB）"), "{screen}");
            assert!(!screen.contains("1.txt（12 B）"), "{screen}");
            let footer = footer_line(&screen);
            for hint in ["a 追加", "d 外す", "Enter 確認へ", "Ctrl+C 終了"] {
                assert!(footer.contains(hint), "{hint} {screen}");
            }
            press(&mut state, KeyCode::Up);
            press(&mut state, KeyCode::Up);
            press(&mut state, KeyCode::Up);
            assert!(smallest(&state).contains("> 1.txt（12 B）"));

            state.update(Msg::Paste("/tmp/パス.txt".to_string()));
            let screen = smallest(&state);
            assert!(screen.contains("パス: /tmp/パス.txt"), "{screen}");
            assert!(screen.contains("'…' で囲む"), "{screen}");
            let footer = footer_line(&screen);
            for hint in ["Enter 一覧に加える", "Esc 入力をやめる", "Ctrl+C 終了"] {
                assert!(footer.contains(hint), "{hint} {screen}");
            }
            // 長いパスのエラーも、最後にある理由まで読める。
            let effects = press(&mut state, KeyCode::Enter);
            let [Effect::CheckAttachments { generation, .. }] = effects.as_slice() else {
                panic!("{effects:?}");
            };
            assert!(smallest(&state).contains("ファイルを確かめています…"));
            state.update(Msg::AttachmentsChecked {
                generation: *generation,
                result: Err(format!("入力エラー: {} は空です", "長い".repeat(60))),
            });
            let screen = smallest(&state);
            assert!(screen.contains("は空です"), "{screen}");
            assert!(screen.contains("パス: /tmp/パス.txt"), "{screen}");
        }
    }

    #[test]
    fn comment_edit_form_has_no_attachment_field() {
        let mut state = with_comment_form();
        let form = state.create.as_mut().unwrap();
        form.target = FormTarget::EditComment {
            key: "AAA-1".to_string(),
            comment_id: 1,
        };
        assert!(!form.fields().contains(&CreateField::Attachments));
        assert!(!smallest(&state).contains("添付"));
    }

    #[test]
    fn confirm_screens_show_added_references_and_attachments_below_a_long_body() {
        let body = "長い行".repeat(40) + &"\n行".repeat(60);
        for mut state in [with_create_form(), with_update_form(), with_comment_form()] {
            state.update(Msg::EditorClosed {
                result: Ok(body.clone()),
            });
            attach(
                &mut state,
                &[
                    ("新 [1].png", 2048),
                    ("log.txt", 3),
                    ("ハ\u{3099}ク\u{3099}.txt", 4),
                ],
            );
            press(&mut state, KeyCode::Enter);
            let screen = smallest(&state);
            for text in [
                "本文の末尾に足す行:",
                "![image][新 _1_.png]",
                "添付: 新 [1].png → 新 _1_.png（2.0 KB）",
                "添付: log.txt（3 B）",
                "添付: ハ\u{3099}ク\u{3099}.txt（4 B）",
                "y で送信",
            ] {
                assert!(screen.contains(text), "{text} {screen}");
            }
        }
    }

    #[test]
    fn confirm_screens_say_how_many_attachments_do_not_fit() {
        let names: Vec<String> = (0..30).map(|n| format!("{n}.png")).collect();
        let files: Vec<(&str, u64)> = names.iter().map(|n| (n.as_str(), 1)).collect();
        for mut state in [with_create_form(), with_update_form(), with_comment_form()] {
            attach(&mut state, &files);
            press(&mut state, KeyCode::Enter);
            let screen = smallest(&state);
            assert!(screen.contains("![image][0.png]"), "{screen}");
            assert_eq!(screen.matches("（全 30 件）").count(), 2, "{screen}");
            assert!(screen.contains("添付: …ほか 30 件（全 30 件）"), "{screen}");
            assert!(screen.contains("y で送信"), "{screen}");
        }
        // 添付だけが多いとき、入るだけ出す。
        let names: Vec<String> = (0..30).map(|n| format!("{n}.txt")).collect();
        let files: Vec<(&str, u64)> = names.iter().map(|n| (n.as_str(), 1)).collect();
        let mut state = with_comment_form();
        attach(&mut state, &files);
        press(&mut state, KeyCode::Enter);
        let screen = smallest(&state);
        assert!(screen.contains("添付: 16.txt（1 B）"), "{screen}");
        assert!(screen.contains("…ほか 13 件（全 30 件）"), "{screen}");
    }
}
