//! 状態の描画。他人が書いた文字列は `sanitize` を通してから出す。

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, Borders, List, ListItem, ListState, Paragraph, Row, Table, TableState, Wrap,
};
use time::OffsetDateTime;
use time::UtcOffset;
use time::format_description::well_known::Rfc3339;

use super::state::{Focus, IssueDetail, State};
use crate::sanitize::sanitize;

/// これより小さい端末では、案内だけを出す。
pub const MIN_WIDTH: u16 = 60;
pub const MIN_HEIGHT: u16 = 12;

/// 本文のタブを置き換える空白。端末へ出すときにタブは消えるため。
const TAB: &str = "    ";

/// `color` が偽（`NO_COLOR`）なら色を使わない。
/// 返り値は、詳細の本文のスクロールの上限（`Msg::DetailScrollLimit` で状態へ戻す）。
pub fn draw(frame: &mut Frame, state: &State, color: bool) -> u16 {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        draw_too_small(frame, area);
        // 本文を出していないので、今の位置から動かさない。
        return state.detail.scroll;
    }
    let style = Styles::new(color);
    let [title, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    let [projects, right] =
        Layout::horizontal([Constraint::Length(24), Constraint::Min(0)]).areas(body);
    let [issues, detail] =
        Layout::vertical([Constraint::Percentage(45), Constraint::Min(0)]).areas(right);

    let space = state
        .space_name
        .as_deref()
        .map(one_line)
        .unwrap_or_default();
    frame.render_widget(
        Line::from(vec![
            Span::styled(" bl ", style.title),
            Span::raw(" "),
            Span::raw(space),
        ]),
        title,
    );
    draw_projects(frame, state, projects, &style);
    draw_issues(frame, state, issues, &style);
    let max_scroll = draw_detail(frame, state, detail, &style, color);
    draw_footer(frame, state, footer, &style);
    max_scroll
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
    title: Style,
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
                title: bold.fg(Color::Black).bg(Color::Cyan),
                focused: Style::new().fg(Color::Cyan),
                selected: reversed,
                error: Style::new().fg(Color::Red),
            }
        } else {
            Styles {
                title: reversed,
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

fn draw_projects(frame: &mut Frame, state: &State, area: Rect, style: &Styles) {
    let focused = state.focus == Focus::Projects;
    let title = if state.projects_pending.is_some() {
        " プロジェクト（取得中） ".to_string()
    } else {
        " プロジェクト ".to_string()
    };
    let items: Vec<ListItem> = state
        .projects
        .iter()
        .map(|p| {
            ListItem::new(Line::from(vec![
                Span::styled(one_line(&p.key), Style::new().add_modifier(Modifier::BOLD)),
                Span::raw(" "),
                Span::raw(one_line(&p.name)),
            ]))
        })
        .collect();
    let mut list_state = ListState::default().with_selected(Some(state.project_cursor));
    let list = List::new(items)
        .block(panel(title, focused, style))
        .highlight_symbol("> ");
    let list = if focused {
        list.highlight_style(style.selected)
    } else {
        list
    };
    frame.render_stateful_widget(list, area, &mut list_state);
}

fn draw_issues(frame: &mut Frame, state: &State, area: Rect, style: &Styles) {
    let focused = state.focus == Focus::Issues;
    let Some(list) = &state.issue_list else {
        let block = panel(" 課題 ".to_string(), focused, style);
        frame.render_widget(
            Paragraph::new("プロジェクトを選んで Enter").block(block),
            area,
        );
        return;
    };
    let name = list
        .resolved
        .as_ref()
        .map(|r| one_line(&r.project.key))
        .unwrap_or_else(|| one_line(&list.project));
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
    let rows: Vec<Row> = current
        .issues
        .iter()
        .map(|i| {
            Row::new(vec![
                one_line(&i.key),
                one_line(&i.status),
                one_line(&i.assignee),
                one_line(&i.updated),
                one_line(&i.summary),
            ])
        })
        .collect();
    let widths = [
        Constraint::Length(12),
        Constraint::Length(8),
        Constraint::Length(10),
        Constraint::Length(20),
        Constraint::Min(10),
    ];
    let header = Row::new(vec!["キー", "状態", "担当者", "更新日時", "件名"])
        .style(Style::new().add_modifier(Modifier::BOLD));
    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .highlight_symbol("> ");
    let table = if focused {
        table.row_highlight_style(style.selected)
    } else {
        table
    };
    let mut table_state = TableState::default().with_selected(Some(current.selected));
    frame.render_stateful_widget(table, area, &mut table_state);
}

/// 選択中の課題の詳細と本文。返り値は本文のスクロールの上限。
fn draw_detail(frame: &mut Frame, state: &State, area: Rect, style: &Styles, color: bool) -> u16 {
    let focused = state.focus == Focus::Detail;
    let panel_state = &state.detail;
    let loading = if panel_state.pending.is_some() {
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
        return 0;
    };
    let block = panel(
        format!(" 詳細 {}{loading} ", one_line(&detail.key)),
        focused,
        style,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let meta = Paragraph::new(detail_meta(detail)).wrap(Wrap { trim: false });
    let meta_height = u16::try_from(meta.line_count(inner.width)).unwrap_or(u16::MAX);
    let [meta_area, body_block_area] =
        Layout::vertical([Constraint::Length(meta_height), Constraint::Min(0)]).areas(inner);
    frame.render_widget(meta, meta_area);
    // 見出しと本文の間の区切り線。
    let body_block = Block::new().borders(Borders::TOP);
    let body_area = body_block.inner(body_block_area);
    frame.render_widget(body_block, body_block_area);

    let markdown = state
        .issue_list
        .as_ref()
        .and_then(|l| l.resolved.as_ref())
        .is_some_and(|r| r.markdown);
    let description = sanitize(&detail.description);
    let text = body_text(&description, markdown, body_area.width, color);
    let body = Paragraph::new(text).wrap(Wrap { trim: false });
    let lines = u16::try_from(body.line_count(body_area.width)).unwrap_or(u16::MAX);
    let max_scroll = lines.saturating_sub(body_area.height);
    let body = body.scroll((panel_state.scroll.min(max_scroll), 0));
    frame.render_widget(body, body_area);
    max_scroll
}

/// 詳細の見出しの行: 件名、種別などの項目、作成と更新の日時（JST）。
fn detail_meta(detail: &IssueDetail) -> Vec<Line<'static>> {
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let assignee = if detail.assignee.is_empty() {
        "なし".to_string()
    } else {
        one_line(&detail.assignee)
    };
    vec![
        Line::styled(one_line(&detail.summary), bold),
        Line::raw(format!(
            "種別 {}  状態 {}  優先度 {}  担当者 {}",
            one_line(&detail.issue_type),
            one_line(&detail.status),
            one_line(&detail.priority),
            assignee,
        )),
        Line::raw(format!(
            "作成者 {}  作成 {}  更新 {}（JST）",
            one_line(&detail.created_user),
            jst(&detail.created),
            jst(&detail.updated),
        )),
    ]
}

/// 本文の表示。`markdown` なら整形し、そうでなければ原文のまま出す。`description` は無害化済み。
/// `width` は表の幅の上限。
fn body_text(description: &str, markdown: bool, width: u16, color: bool) -> Text<'_> {
    let mut text = if markdown {
        let options = tui_markdown::Options::default().table_width(width);
        tui_markdown::from_str_with_options(description, &options)
    } else {
        Text::raw(description)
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
    text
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

fn draw_footer(frame: &mut Frame, state: &State, area: Rect, style: &Styles) {
    let line = match (&state.error, state.focus) {
        (Some(message), _) => Line::styled(format!(" {}", one_line(message)), style.error),
        (None, Focus::Detail) => Line::raw(
            " ↑↓/jk PgUp/PgDn スクロール  Tab 切替  r 再取得  o ブラウザで開く  q/Ctrl+C 終了",
        ),
        (None, _) => Line::raw(
            " ↑↓/jk 移動  Enter 選択  Tab 切替  ←→/p n ページ  r 再取得  o ブラウザで開く  q/Ctrl+C 終了",
        ),
    };
    frame.render_widget(line, area);
}

/// 1行に出す文字列。制御文字を無害化し、改行とタブを空白にする。
fn one_line(text: &str) -> String {
    sanitize(text).replace(['\n', '\t'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::state::{DetailTarget, Effect, IssuePage, IssueRow, Msg, Project, Resolved};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    fn jst_adds_nine_hours_to_api_time() {
        assert_eq!(jst("2026-12-01T00:00:00Z"), "2026-12-01 09:00");
        assert_eq!(jst("2026-12-01T15:30:59Z"), "2026-12-02 00:30");
        assert_eq!(jst("壊れた値"), "壊れた値");
    }

    /// プロジェクトを開き、課題1件の一覧と、その詳細が届いた状態。
    fn state_with_detail(markdown: bool, description: &str) -> State {
        let (mut state, effects) = State::new(None, Vec::new());
        let [Effect::FetchProjects { generation }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let project = Project {
            id: 1,
            key: "AAA".to_string(),
            name: "名前".to_string(),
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
                markdown,
            }),
        });
        let [Effect::FetchIssues { target, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let effects = state.update(Msg::IssuesLoaded {
            target: *target,
            result: Ok(IssuePage {
                issues: vec![IssueRow {
                    key: "AAA-1".to_string(),
                    status: "未対応".to_string(),
                    assignee: String::new(),
                    updated: "2026-12-01T00:00:00Z".to_string(),
                    summary: "件名".to_string(),
                }],
                total: Some(1),
            }),
        });
        let [Effect::FetchIssueDetail { target }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let target: DetailTarget = target.clone();
        state.update(Msg::IssueDetailLoaded {
            target,
            result: Ok(IssueDetail {
                key: "AAA-1".to_string(),
                summary: "件名\u{1b}[31m".to_string(),
                issue_type: "タスク".to_string(),
                status: "未対応".to_string(),
                priority: "中".to_string(),
                assignee: String::new(),
                created_user: "作成\u{1b}者".to_string(),
                created: "2026-12-01T00:00:00Z".to_string(),
                updated: "2026-12-01T15:30:00Z".to_string(),
                description: description.to_string(),
            }),
        });
        state
    }

    fn screen(state: &State) -> String {
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
        terminal
            .draw(|frame| {
                draw(frame, state, true);
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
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

    const BODY: &str = "## 見出し\n\n- 項目\n\n| 列A | 列B |\n| --- | --- |\n| 値1 | 値2 |\n\n```\nlet x = 1;\n```\n\n終わり\u{1b}[2J 参照&#x1b;[1m";

    #[test]
    fn markdown_project_body_is_formatted() {
        let screen = screen(&state_with_detail(true, BODY));
        // 表は罫線で囲まれ、記号の行 `| --- |` は出ない。
        assert!(screen.contains("│ 列A │ 列B │"), "{screen}");
        assert!(!screen.contains("| --- |"), "{screen}");
        assert!(screen.contains("## 見出し"), "{screen}");
        assert!(screen.contains("let x = 1;"), "{screen}");
        // 制御文字は見える表記になる。
        assert!(screen.contains("終わり\\u{1b}[2J"), "{screen}");
        // 文字参照から戻った制御文字も、見える表記になる。
        assert!(screen.contains("参照\\u{1b}[1m"), "{screen}");
        assert!(screen.contains("件名\\u{1b}[31m"), "{screen}");
        assert!(screen.contains("作成者 作成\\u{1b}者"), "{screen}");
        assert!(
            screen.contains("作成 2026-12-01 09:00  更新 2026-12-02 00:30（JST）"),
            "{screen}"
        );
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

    #[test]
    fn small_terminal_shows_only_the_guide() {
        let (state, _) = State::new(None, Vec::new());
        let mut terminal = Terminal::new(TestBackend::new(59, 5)).unwrap();
        terminal
            .draw(|frame| {
                draw(frame, &state, true);
            })
            .unwrap();
        terminal.backend().assert_buffer_lines([
            "端末が小さすぎます                                         ",
            "60x12 以上に広げてください                                 ",
            "現在 59x5                                                  ",
            "q で終了                                                   ",
            "                                                           ",
        ]);
    }
}
