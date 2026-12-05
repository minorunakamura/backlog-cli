//! Markdown の本文の整形。`tui-markdown` に渡す前に原文を加工し、一番外の区切り線は自前で描く。
//! 方針は `docs/designs/backlog-cli.md` の「Markdown の見た目」。

use std::ops::Range;

use pulldown_cmark::{Event, Options as ParseOptions, Parser, Tag, TagEnd};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span, Text};
use tui_markdown::StyleSheet;

/// Markdown の本文を整形する。`color` が偽なら既定の `StyleSheet`（見出しの `#` が残る）を使う。
/// 色の除去と制御文字の再無害化は呼び出し元で行う。
pub(super) fn markdown_text(src: &str, width: u16, color: bool) -> Text<'static> {
    let src = &unresolve_reference_definitions(src);
    let scanned = scan(src);

    // 一番外の区切り線で原文を片に分け、片と区切り線を原文の順に並べる。
    let mut blocks: Vec<Vec<Line<'static>>> = Vec::new();
    let mut start = 0;
    let end = src.len()..src.len();
    for rule in scanned.rules.iter().chain(std::iter::once(&end)) {
        let piece = start..rule.start;
        let stubs = footnote_stubs(&scanned, &piece);
        let source = piece_source(src, piece.clone(), &scanned, &stubs);
        let mut lines = render_piece(&source, width, color);
        if !remove_footnote_stub_lines(&mut lines, &stubs) {
            // 空の定義の行を取り除けない（閉じていないブロックに入ったなど）ときは、
            // 空の定義を足さずに整形し直す。その片の脚注は解決しない。
            let source = piece_source(src, piece, &scanned, &[]);
            lines = render_piece(&source, width, color);
        }
        blocks.push(lines);
        if rule.start < src.len() {
            blocks.push(vec![Line::raw("─".repeat(usize::from(width)))]);
        }
        start = rule.end;
    }

    // ブロックの間に空行を1行置く（`tui-markdown` のブロックの間と同じ）。空の片は飛ばす。
    let mut lines = Vec::new();
    for block in blocks.into_iter().filter(|b| !b.is_empty()) {
        if !lines.is_empty() {
            lines.push(Line::default());
        }
        lines.extend(block);
    }
    if color {
        for line in &mut lines {
            color_autolinks(line);
        }
    }
    Text::from(lines)
}

/// Backlog が自動でリンクにする語（前後が空白か行の端の URL・メールアドレス・課題キーと、`[[KEY-1]]`）に
/// リンクの色を付ける。文字は変えず span を分けるだけ。コード（`StyleSheet::code` の背景）と
/// Markdown のリンク（`StyleSheet::link` の色）の span、コードブロックの行は対象外。
fn color_autolinks(line: &mut Line<'static>) {
    let is_code = |style: Style| style.bg.is_some() && style.bg == ColorStyleSheet.code().bg;
    if is_code(line.style) {
        return;
    }
    let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
    let mut excluded = Vec::new();
    let mut at = 0;
    for span in &line.spans {
        let range = at..at + span.content.len();
        if is_code(span.style) || span.style.fg == ColorStyleSheet.link().fg {
            excluded.push(range.clone());
        }
        at = range.end;
    }
    let links: Vec<Range<usize>> = autolink_ranges(&text)
        .into_iter()
        .filter(|m| !excluded.iter().any(|e| e.start < m.end && m.start < e.end))
        .collect();
    if links.is_empty() {
        return;
    }
    // 各 span をリンクの範囲の境界で分ける。
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut at = 0;
    for span in std::mem::take(&mut line.spans) {
        let end = at + span.content.len();
        let mut cuts: Vec<usize> = links
            .iter()
            .flat_map(|l| [l.start, l.end])
            .filter(|&c| at < c && c < end)
            .collect();
        cuts.push(end);
        let mut from = at;
        for cut in cuts {
            let style = if links.iter().any(|l| l.start <= from && from < l.end) {
                span.style.patch(ColorStyleSheet.link())
            } else {
                span.style
            };
            match spans.last_mut() {
                // 同じ style の隣の span はつなぐ（`[[` などは別の span で来る）。
                Some(last) if last.style == style => {
                    last.content = format!("{}{}", last.content, &text[from..cut]).into();
                }
                _ => spans.push(Span::styled(text[from..cut].to_string(), style)),
            }
            from = cut;
        }
        at = end;
    }
    line.spans = spans;
}

/// 自動リンクの語の範囲（バイト位置、位置の順で重ならない）。
fn autolink_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    // `[[KEY-1]]` は前後を問わない。
    let mut from = 0;
    while let Some(found) = text[from..].find("[[") {
        let start = from + found;
        let inner = start + 2;
        if let Some(close) = text[inner..].find("]]")
            && is_issue_key(&text[inner..inner + close])
        {
            ranges.push(start..inner + close + 2);
            from = inner + close + 2;
        } else {
            // `[[[KEY-1]]` の2文字目からの `[[` も探す。
            from = start + 1;
        }
    }
    // 空白で区切った語。
    let mut at = 0;
    for word in text.split(char::is_whitespace) {
        let range = at..at + word.len();
        at = range.end + text[range.end..].chars().next().map_or(0, char::len_utf8);
        let url = ["http://", "https://"]
            .iter()
            .any(|scheme| word.len() > scheme.len() && word.starts_with(scheme));
        if (url || is_email(word) || is_issue_key(word))
            && !ranges
                .iter()
                .any(|r: &Range<usize>| r.start < range.end && range.start < r.end)
        {
            ranges.push(range);
        }
    }
    ranges.sort_by_key(|r| r.start);
    ranges
}

/// `[A-Z][A-Z0-9_]*-[0-9]+`。
fn is_issue_key(word: &str) -> bool {
    let Some((project, number)) = word.split_once('-') else {
        return false;
    };
    project.starts_with(|c: char| c.is_ascii_uppercase())
        && project
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && !number.is_empty()
        && number.chars().all(|c| c.is_ascii_digit())
}

/// `local@domain.tld` の形（ASCII の範囲だけを見る）。
fn is_email(word: &str) -> bool {
    let Some((local, domain)) = word.split_once('@') else {
        return false;
    };
    let local_ok = !local.is_empty()
        && local
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._%+-".contains(c));
    let labels: Vec<&str> = domain.split('.').collect();
    local_ok
        && labels.len() >= 2
        && labels.iter().all(|label| {
            !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// `tui-markdown` と同じ parse の Options（`renderer/mod.rs` の `from_str_with_options`）。
fn parse_options() -> ParseOptions {
    ParseOptions::ENABLE_STRIKETHROUGH
        | ParseOptions::ENABLE_TASKLISTS
        | ParseOptions::ENABLE_HEADING_ATTRIBUTES
        | ParseOptions::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | ParseOptions::ENABLE_SUPERSCRIPT
        | ParseOptions::ENABLE_SUBSCRIPT
        | ParseOptions::ENABLE_MATH
        | ParseOptions::ENABLE_FOOTNOTES
        | ParseOptions::ENABLE_DEFINITION_LIST
        | ParseOptions::ENABLE_GFM
        | ParseOptions::ENABLE_TABLES
}

/// 原文を読んで分かった、片に分けて加工するための位置と定義。
struct Scan {
    /// 原文の位置と、そこに挿入する文字列（位置の順）。SoftBreak の直前の `\`（強制改行にする）と、
    /// 表の最後の `[タイトル]` の行の前の空行（表から外して表の下の段落にする）。
    insertions: Vec<(usize, String)>,
    /// 一番外の区切り線の範囲。
    rules: Vec<Range<usize>>,
    /// 脚注の参照の位置と label。
    footnote_references: Vec<(usize, String)>,
    /// 一番外の脚注の定義の開始位置と label。
    footnote_definitions: Vec<(usize, String)>,
}

/// 参照リンクの定義の先頭に `\` を挿入して普通の文字の段落にする（Backlog は参照リンクを解決しない）。
/// 定義がなくなるので `[参照][r]` も文字のまま出る。複数行の定義の改行は、段落の改行として `scan` が扱う。
fn unresolve_reference_definitions(src: &str) -> String {
    let mut src = src.to_string();
    // `reference_definitions()` は名前ごとに最初の定義だけなので、定義がなくなるまで繰り返す。
    loop {
        let mut events = Parser::new_ext(&src, parse_options());
        events.by_ref().for_each(drop);
        let mut starts: Vec<usize> = events
            .reference_definitions()
            .iter()
            .map(|(_, definition)| definition.span.start)
            .collect();
        if starts.is_empty() {
            return src;
        }
        // 後ろから挿入して前の位置をずらさない。
        starts.sort_unstable_by(|a, b| b.cmp(a));
        for at in starts {
            src.insert(at, '\\');
        }
    }
}

fn scan(src: &str) -> Scan {
    let mut events = Parser::new_ext(src, parse_options()).into_offset_iter();
    let mut depth = 0usize;
    let mut last_table_row: Option<Range<usize>> = None;
    let mut scan = Scan {
        insertions: Vec::new(),
        rules: Vec::new(),
        footnote_references: Vec::new(),
        footnote_definitions: Vec::new(),
    };
    for (event, range) in events.by_ref() {
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::FootnoteDefinition(label) if depth == 0 => {
                        scan.footnote_definitions
                            .push((range.start, label.to_string()));
                    }
                    Tag::TableRow => last_table_row = Some(range),
                    _ => {}
                }
                depth += 1;
            }
            Event::End(tag) => {
                if tag == TagEnd::Table
                    && let Some(row) = last_table_row.take()
                {
                    let text = src[row.clone()].trim();
                    if text.starts_with('[') && text.ends_with(']') && !text.contains('|') {
                        // 行の前に、行頭の容器の記号（`>` など。末尾の空白を除く）だけの行を挿入して表を閉じる。
                        let line_start = src[..row.start].rfind('\n').map_or(0, |at| at + 1);
                        let prefix = src[line_start..row.start].trim_end();
                        scan.insertions.push((line_start, format!("{prefix}\n")));
                    }
                }
                depth = depth.saturating_sub(1);
            }
            Event::SoftBreak => scan.insertions.push((range.start, "\\".to_string())),
            Event::Rule if depth == 0 => scan.rules.push(range),
            Event::FootnoteReference(label) => {
                scan.footnote_references
                    .push((range.start, label.to_string()));
            }
            _ => {}
        }
    }
    scan.insertions.sort_by_key(|(at, _)| *at);
    scan
}

/// 片の中で参照され、定義が片の外にだけある脚注の label（重複なし、参照の順）。
fn footnote_stubs(scan: &Scan, piece: &Range<usize>) -> Vec<String> {
    let mut labels: Vec<String> = Vec::new();
    for (_, label) in scan
        .footnote_references
        .iter()
        .filter(|(at, _)| piece.contains(at))
    {
        let folded = label.to_lowercase();
        let defined = |inside: bool| {
            scan.footnote_definitions
                .iter()
                .any(|(at, l)| piece.contains(at) == inside && l.to_lowercase() == folded)
        };
        if defined(false) && !defined(true) && !labels.iter().any(|l| l.to_lowercase() == folded) {
            labels.push(label.clone());
        }
    }
    labels
}

/// 片の原文。`scan` の挿入を行い、最後に脚注の空の定義を足す。
fn piece_source(src: &str, piece: Range<usize>, scan: &Scan, footnote_stubs: &[String]) -> String {
    let mut out = String::with_capacity(piece.len());
    let mut copied = piece.start;
    for (at, text) in scan.insertions.iter().filter(|(at, _)| piece.contains(at)) {
        out.push_str(&src[copied..*at]);
        out.push_str(text);
        copied = *at;
    }
    out.push_str(&src[copied..piece.end]);
    for label in footnote_stubs {
        out.push_str(&format!("\n\n[^{label}]: "));
    }
    out
}

/// 脚注の空の定義が出した行（1つにつき空行と `[label]: ` の行）を末尾から取り除く。
/// 並びが期待と違うときは、行を誤って消さないよう何もせず偽を返す。空の定義がなければ真を返す。
fn remove_footnote_stub_lines(lines: &mut Vec<Line<'static>>, footnote_stubs: &[String]) -> bool {
    let count = footnote_stubs.len() * 2;
    if count == 0 {
        return true;
    }
    if lines.len() < count {
        return false;
    }
    let tail = &lines[lines.len() - count..];
    let matches = footnote_stubs.iter().enumerate().all(|(i, label)| {
        tail[i * 2].to_string().is_empty()
            && tail[i * 2 + 1].spans.len() == 1
            && tail[i * 2 + 1].to_string() == format!("[{label}]: ")
    });
    if matches {
        lines.truncate(lines.len() - count);
    }
    matches
}

fn render_piece(piece: &str, width: u16, color: bool) -> Vec<Line<'static>> {
    let text = if color {
        let options = tui_markdown::Options::new(ColorStyleSheet).table_width(width);
        tui_markdown::from_str_with_options(piece, &options)
    } else {
        let options = tui_markdown::Options::default().table_width(width);
        tui_markdown::from_str_with_options(piece, &options)
    };
    text.lines
        .into_iter()
        .map(|line| Line {
            spans: line
                .spans
                .into_iter()
                .map(|span| Span::styled(span.content.into_owned(), span.style))
                .collect(),
            ..line
        })
        .collect()
}

/// 色ありの見た目。見出しは `#` を出さず、レベルごとの色と太字（下線と斜体なし）。
/// 色は truecolor の端末を前提にした固定の値（GitHub の dark の配色に寄せた）。
#[derive(Clone)]
struct ColorStyleSheet;

impl StyleSheet for ColorStyleSheet {
    fn heading(&self, level: u8) -> Style {
        let fg = match level {
            1 => Color::Rgb(0x7e, 0xe7, 0x87),
            2 => Color::Rgb(0xa5, 0xd6, 0xff),
            3 => Color::Rgb(0xff, 0xa6, 0x57),
            4 => Color::Rgb(0xf2, 0xcc, 0x60),
            5 => Color::Rgb(0xd2, 0xa8, 0xff),
            _ => Color::Rgb(0x8b, 0x94, 0x9e),
        };
        Style::new().fg(fg).bold()
    }

    fn heading_marker(&self, _level: u8) -> &str {
        ""
    }

    fn link(&self) -> Style {
        Style::new().fg(Color::Rgb(0x58, 0xa6, 0xff))
    }

    fn blockquote(&self) -> Style {
        Style::new().fg(Color::Rgb(0x8b, 0x94, 0x9e))
    }

    fn table_header(&self) -> Style {
        Style::new().fg(Color::Rgb(0x79, 0xc0, 0xff)).bold()
    }

    fn table_border(&self) -> Style {
        Style::new().fg(Color::Rgb(0x6e, 0x76, 0x81))
    }
}
