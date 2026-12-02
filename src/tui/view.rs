//! 状態の描画。他人が書いた文字列は `sanitize` を通してから出す。

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph, Row, Table, TableState, Wrap};

use super::state::{Focus, State};
use crate::sanitize::sanitize;

/// これより小さい端末では、案内だけを出す。
pub const MIN_WIDTH: u16 = 60;
pub const MIN_HEIGHT: u16 = 12;

/// `color` が偽（`NO_COLOR`）なら色を使わない。
pub fn draw(frame: &mut Frame, state: &State, color: bool) {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        draw_too_small(frame, area);
        return;
    }
    let style = Styles::new(color);
    let [title, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    let [projects, issues] =
        Layout::horizontal([Constraint::Length(24), Constraint::Min(0)]).areas(body);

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
    draw_footer(frame, state, footer, &style);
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

fn draw_footer(frame: &mut Frame, state: &State, area: Rect, style: &Styles) {
    let line = match &state.error {
        Some(message) => Line::styled(format!(" {}", one_line(message)), style.error),
        None => {
            Line::raw(" ↑↓/jk 移動  Enter 選択  Tab 切替  ←→/p n ページ  r 再取得  q/Ctrl+C 終了")
        }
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
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    fn small_terminal_shows_only_the_guide() {
        let (state, _) = State::new(None, Vec::new());
        let mut terminal = Terminal::new(TestBackend::new(59, 5)).unwrap();
        terminal.draw(|frame| draw(frame, &state, true)).unwrap();
        terminal.backend().assert_buffer_lines([
            "端末が小さすぎます                                         ",
            "60x12 以上に広げてください                                 ",
            "現在 59x5                                                  ",
            "q で終了                                                   ",
            "                                                           ",
        ]);
    }
}
