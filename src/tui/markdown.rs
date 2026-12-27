//! Markdown の本文の整形。`tui-markdown` に渡す前に原文を加工し、一番外のコードブロック（色ありのとき）・
//! 区切り線・リストは自前で描く。方針は `docs/designs/backlog-cli.md` の「Markdown の見た目」。

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, LazyLock, Mutex};

use pulldown_cmark::{
    Alignment, BrokenLink, CodeBlockKind, CowStr, Event, LinkType, Options as ParseOptions, Parser,
    Tag, TagEnd,
};
use ratatui::buffer::CellWidth;
use ratatui::layout::Size;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span, Text};
use syntect::easy::HighlightLines;
use syntect::highlighting::{Theme, ThemeSet};
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;
use tui_markdown::StyleSheet;
use unicode_normalization::UnicodeNormalization;

use super::state::{Attachment, BodyLink, BodyTask, LinkTarget};
use super::view::TAB;
use crate::sanitize::sanitize;

/// 本文の中に出せる画像。
pub(super) struct BodyTextImage<'a> {
    /// 添付の名前。
    pub name: &'a str,
    /// この大きさで出す場所の幅（`inline_image_places` の幅）。
    pub place_width: u16,
    /// 桁数と行数。
    pub size: Size,
}

/// 本文の中の画像の位置。
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ImagePosition {
    /// `markdown_text` の `images` の中の位置。
    pub image: usize,
    /// 開始行（返す `Text` の行の位置。画像のない行は折り返し前）。
    pub row: usize,
    pub column: u16,
}

/// Markdown の本文を整形する。`color` が偽なら既定の `StyleSheet`（見出しの `#` が残る）を使う。
/// 色の除去と制御文字の再無害化は呼び出し元で行う。`keys` は課題キーの色付けに使う取得済みのプロジェクトのキー。
/// `images` は本文の中に出せる画像。名前と場所の幅が合う画像の場所（`Parents::place`）を行の中に空け、本文の順に位置を返す。
/// 画像のある行は幅 `width` 以下に折り返す。それ以外の場所の画像と、場所の幅より広い画像は文字のまま。
/// `tasks` が真なら（課題の本文）箇条書きのチェック項目を `☐` / `☑` で描く
/// （一番外のリストとその入れ子は `list_lines`、引用の中は `mark_quote_tasks` と `draw_quote_tasks`）。
pub(super) fn markdown_text(
    src: &str,
    tasks: bool,
    width: u16,
    color: bool,
    keys: &[&str],
    images: &[BodyTextImage],
) -> (Text<'static>, Vec<ImagePosition>) {
    let src = unresolve_reference_definitions(src);
    let names: Vec<&str> = images.iter().map(|i| i.name).collect();
    let mut found: Vec<SizedImage> = inline_images(&src, &names, width)
        .into_iter()
        .filter_map(|inline| {
            let image = images
                .iter()
                .position(|i| i.name == inline.name && i.place_width == inline.place.width)?;
            let size = images[image].size;
            (size.width <= inline.place.width).then_some(SizedImage {
                inline,
                image,
                size,
            })
        })
        .collect();
    // 印にすると別の構文に読まれる画像（表、リンク、参照リンクの定義など）と、整形で印が 1 行に残らない画像は、
    // 元の記述のまま出す。1 つを戻すと他の印の読み方も変わりうるので、全部の印が残るまで繰り返す。
    let body = loop {
        let mut marked = mark_images(&src, &found);
        let mut kept = marks_in_place(&marked, &found, width);
        if !kept.contains(&false) {
            if tasks {
                marked = mark_quote_tasks(&marked);
            }
            let options = BlockOptions {
                tasks,
                color,
                keys,
                images: &found,
            };
            let body = blocks_text(&marked, &options, width, 0, &[]);
            kept = marks_in_lines(&body, found.len());
            if !kept.contains(&false) {
                break body;
            }
        }
        let mut kept = kept.into_iter();
        found.retain(|_| kept.next() == Some(true));
    };
    let mut lines = Vec::new();
    let mut positions = Vec::new();
    for line in body {
        expand_image_line(line, &found, width, &mut lines, &mut positions);
    }
    (Text::from(lines), positions)
}

/// 幅 `width` の本文の中に出せる場所（`markdown_text` と同じ規則）にある画像の、`names` の中の名前と場所の幅
/// （本文の順、重複あり）。
pub(super) fn inline_image_places(src: &str, names: &[&str], width: u16) -> Vec<(String, u16)> {
    inline_images(&unresolve_reference_definitions(src), names, width)
        .into_iter()
        .map(|inline| (inline.name, inline.place.width))
        .collect()
}

/// 本文の画像の名前 `name` が指す添付（`name_of` が添付の名前）。完全に一致するものを優先し、
/// なければ合成形（NFC）に揃えて比べる（本文の名前は分解形のことがあり、Backlog の添付の名前は合成形）。
fn find_named<'a, T>(items: &'a [T], name_of: fn(&T) -> &str, name: &str) -> Option<&'a T> {
    let same_composed = |i: &&T| name_of(i).nfc().eq(name.nfc());
    items
        .iter()
        .find(|i| name_of(i) == name)
        .or_else(|| items.iter().find(same_composed))
}

/// 定義のない `![..][名前]` を、`known` が名前を知っているときだけ画像にする broken link callback（行き先は名前）。
/// callback はリンクか画像かを言わないので、範囲の原文が `!` で始まるかで見分ける（`[参照][r]` は解決しない）。
fn image_reference<'s>(
    src: &'s str,
    known: impl Fn(&str) -> bool + 's,
) -> impl FnMut(BrokenLink<'_>) -> Option<(CowStr<'s>, CowStr<'s>)> + 's {
    move |broken| {
        let name = broken.reference.as_ref();
        (broken.link_type == LinkType::Reference
            && src[broken.span.clone()].starts_with('!')
            && known(name))
        .then(|| (CowStr::from(name.to_string()), CowStr::from("")))
    }
}

/// 画像を出せる場所。
#[derive(Clone, Copy, PartialEq)]
struct Place {
    /// 画像の幅の上限。
    width: u16,
    /// 引用の中か。
    quoted: bool,
    /// 表の中なら、列の揃え。
    column: Option<Alignment>,
}

/// 開いている要素。
struct OpenTag<'a> {
    tag: Tag<'a>,
    /// 親の中の位置（0 から）。
    index: u64,
    /// 今までの子の数。
    children: u64,
    /// チェックの印のある項目か。
    task: bool,
}

/// 整形の前の原文の、今の位置を囲む要素。場所の幅を、取得の対象を選ぶときと描くときで同じに数える。
struct Parents<'a> {
    /// 本文の幅。
    width: u16,
    open: Vec<OpenTag<'a>>,
}

impl<'a> Parents<'a> {
    fn new(width: u16) -> Self {
        Self {
            width,
            open: Vec::new(),
        }
    }

    fn read(&mut self, event: &Event<'a>) {
        match event {
            Event::Start(tag) => {
                let index = self.open.last_mut().map_or(0, |parent| {
                    parent.children += 1;
                    parent.children - 1
                });
                self.open.push(OpenTag {
                    tag: tag.clone(),
                    index,
                    children: 0,
                    task: false,
                });
            }
            Event::TaskListMarker(_) => {
                let item = self.open.iter_mut().rfind(|t| matches!(t.tag, Tag::Item));
                if let Some(item) = item {
                    item.task = true;
                }
            }
            Event::End(_) => {
                self.open.pop();
            }
            _ => {}
        }
    }

    /// 今の位置が画像を出せる場所（段落、見出し、リスト、引用、表の行の中。太字などの飾りの中を含む）なら、その場所。
    fn place(&self) -> Option<Place> {
        // 左に出す記号と字下げの桁数。`tui-markdown` が描く引用の中のリストの分は、直近の項目だけで決まるので分ける。
        let mut left = 0;
        let mut quoted_item = 0;
        let mut quoted = false;
        // 引用の中のリストの深さ。
        let mut quoted_lists = 0;
        // 直近のリストの開始番号。
        let mut list_start = None;
        let mut columns: &[Alignment] = &[];
        let mut column = None;
        for OpenTag {
            tag, index, task, ..
        } in &self.open
        {
            match tag {
                Tag::Paragraph
                | Tag::Heading { .. }
                | Tag::Emphasis
                | Tag::Strong
                | Tag::Strikethrough
                | Tag::Superscript
                | Tag::Subscript
                | Tag::TableHead
                | Tag::TableRow => {}
                Tag::Table(alignments) => columns = alignments,
                Tag::TableCell => {
                    let at = usize::try_from(*index).unwrap_or(usize::MAX);
                    column = Some(columns.get(at).copied().unwrap_or(Alignment::None));
                }
                // `>` の数と空白 1 つ（1 段ごとに 2 桁以下）。
                Tag::BlockQuote(_) => {
                    left += 2;
                    quoted = true;
                }
                Tag::List(start) => {
                    list_start = *start;
                    quoted_lists += usize::from(quoted);
                }
                Tag::Item => {
                    let number = list_start.map(|start| (start + index).to_string().len());
                    if quoted {
                        // `tui-markdown` の `start_item` の記号（`- ` か、右に揃えた番号と `. `）の幅。
                        let column = quoted_lists * 4 - 3;
                        quoted_item = number.map_or(column + 1, |digits| digits.max(column) + 2);
                        // チェックの記号と空白。
                        quoted_item += if *task && number.is_none() { 2 } else { 0 };
                    } else {
                        // `list_lines` の記号と字下げ。続きの行は番号の幅によらず 2 桁だが、番号と同じ行にも入る幅にする。
                        left += number.map_or(LIST_INDENT, |digits| digits + 2);
                    }
                }
                _ => return None,
            }
        }
        let mut width = usize::from(self.width).saturating_sub(left + quoted_item);
        if column.is_some() {
            // 左の罫線と、列ごとの余白 2 桁と右の罫線を引く。`tui-markdown` はどの列にもこの幅までは確保する。
            width = width.saturating_sub(3 * columns.len() + 1) / columns.len().max(1);
        }
        Some(Place {
            width: u16::try_from(width).unwrap_or(0),
            quoted,
            column,
        })
    }
}

/// 原文の中の、本文の中に出せる場所にある画像。
struct InlineImage {
    range: Range<usize>,
    name: String,
    place: Place,
    /// 印の前に空白を足すか（表のセルの中で、直前が空白でない）。セルは空白で折り返し、なければ文字で切るので、
    /// 空白がないと印が途中で切れることがある。
    gap: bool,
}

/// 幅 `width` の本文の、画像を出せる場所（`Parents::place`）にある `names` の画像（`![..](名前)`、定義のない
/// `![..][名前]`）。名前は `names` の中の名前。画像の alt の中の画像は含まない。
fn inline_images(src: &str, names: &[&str], width: u16) -> Vec<InlineImage> {
    if names.is_empty() {
        return Vec::new();
    }
    let shown = |name: &str| find_named(names, |n| n, name);
    let callback = image_reference(src, |name| shown(name).is_some());
    let mut found = Vec::new();
    let mut parents = Parents::new(width);
    // 今のセルの、ここまでの文字の終わりが空白でないか。
    let mut after_word = false;
    let parser = Parser::new_with_broken_link_callback(src, parse_options(), Some(callback));
    for (event, range) in parser.into_offset_iter() {
        if let Event::Start(Tag::Image { dest_url, .. }) = &event
            && let Some(place) = parents.place().filter(|p| p.width > 0)
            && let Some(name) = shown(dest_url)
        {
            found.push(InlineImage {
                range,
                name: name.to_string(),
                place,
                gap: after_word && place.column.is_some(),
            });
        }
        match &event {
            Event::Start(Tag::TableCell) => after_word = false,
            Event::Text(text) => after_word = !text.ends_with(char::is_whitespace),
            Event::Start(_) => {}
            // 画像は印か文字、リンクは行き先の `)` で終わる。
            Event::End(tag) => after_word |= matches!(tag, TagEnd::Image | TagEnd::Link),
            _ => after_word = true,
        }
        parents.read(&event);
    }
    found
}

/// 本文の中に出す画像。
struct SizedImage {
    inline: InlineImage,
    /// `markdown_text` の `images` の中の位置。
    image: usize,
    size: Size,
}

/// 画像の印に使う私用領域の文字。印は `⁅` + この文字 + `found` の中の位置（10 進数）+ `⁆`（`image_mark`）。
/// 記号の `⁅` `⁆`（U+2045、U+2046）で囲まないと、`**「太字」**` の直後の印で太字が崩れる。
const IMAGE_MARK: char = '\u{e002}';
/// 画像の印の、番号の前の部分（`⁅` と `IMAGE_MARK`）。
const IMAGE_MARK_START: &str = "\u{2045}\u{e002}";
/// 画像のある行の、画像の全部の行に出す引用の `>` の代わりの私用領域の文字。本文の `>` と見分け、
/// リストの記号や字下げが付いた後も位置が分かるように、整形の直後に置き換える（`mark_repeated`）。
const QUOTE_BAR: char = '\u{e003}';
/// `QUOTE_BAR` と同じく、表の縦の罫線の代わりの文字。
const TABLE_BAR: char = '\u{e004}';

/// 画像の印。表の列の幅が画像の幅で決まるよう、位置の前に 0 を足して画像と同じ幅にする
/// （狭い画像では印の方が広い。`pad_table_row` が差を埋める）。
fn image_mark(index: usize, size: Size) -> String {
    let digits = usize::from(size.width).saturating_sub(3);
    format!("{IMAGE_MARK_START}{index:0>digits$}\u{2046}")
}

/// 原文の画像の記述 `found`（`inline_images`）を印に置き換える。整形の後に `expand_image_line` が画像の場所に替える。
/// 本文に元からある `IMAGE_MARK` などは U+FFFD にして、印と取り違えない（置き換える画像がなければ何も変えない）。
fn mark_images(src: &str, found: &[SizedImage]) -> String {
    if found.is_empty() {
        return src.to_string();
    }
    let body =
        |range: Range<usize>| src[range].replace([IMAGE_MARK, QUOTE_BAR, TABLE_BAR], "\u{fffd}");
    let mut out = String::with_capacity(src.len());
    let mut copied = 0;
    for (i, SizedImage { inline, size, .. }) in found.iter().enumerate() {
        out.push_str(&body(copied..inline.range.start));
        if inline.gap {
            // 空白そのものだと、直前の `**` などが飾りの始まりに読まれなくなる。
            out.push_str("&#32;");
        }
        out.push_str(&image_mark(i, *size));
        copied = inline.range.end;
    }
    out.push_str(&body(copied..src.len()));
    out
}

/// `text` の中の `count` 個の画像の印を `kept` に記す。
fn keep_marks(text: &str, kept: &mut [bool]) {
    let mut rest = text;
    while let Some((_, index, after)) = split_at_image_mark(rest, kept.len()) {
        kept[index] = true;
        rest = after;
    }
}

/// `mark_images` の結果 `marked` を読み、`found` の印がそれぞれ、元の画像と同じ場所の文字のままか。
fn marks_in_place(marked: &str, found: &[SizedImage], width: u16) -> Vec<bool> {
    let mut kept = vec![false; found.len()];
    if found.is_empty() {
        return kept;
    }
    let mut parents = Parents::new(width);
    for event in Parser::new_ext(marked, parse_options()) {
        if let Event::Text(text) = &event
            && let Some(place) = parents.place()
        {
            let mut here = vec![false; found.len()];
            keep_marks(text, &mut here);
            for (i, image) in found.iter().enumerate() {
                kept[i] |= here[i] && image.inline.place == place;
            }
        }
        parents.read(&event);
    }
    kept
}

/// 整形した `lines` に、`count` 個の印がそれぞれ途中で切れずに残っているか。
fn marks_in_lines(lines: &[Line], count: usize) -> Vec<bool> {
    let mut kept = vec![false; count];
    for span in lines.iter().flat_map(|line| &line.spans) {
        keep_marks(&span.content, &mut kept);
    }
    kept
}

/// 画像のある行の折り返しの単位（1 文字か 1 つの画像）。
#[derive(Clone)]
struct Cell {
    /// 文字（画像なら印）。
    symbol: String,
    style: Style,
    width: u16,
    /// 画像なら `found` の中の位置。
    image: Option<usize>,
}

/// `cells` を 1 行にする。
fn cells_line(cells: impl IntoIterator<Item = Cell>) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    for cell in cells {
        match spans.last_mut() {
            Some(last) if last.style == cell.style => {
                last.content.to_mut().push_str(&cell.symbol);
            }
            _ => spans.push(Span::styled(cell.symbol, cell.style)),
        }
    }
    Line::from(spans)
}

impl Cell {
    fn blank(width: u16) -> Self {
        Self {
            symbol: " ".repeat(usize::from(width)),
            style: Style::new(),
            width,
            image: None,
        }
    }

    fn is_space(&self) -> bool {
        self.image.is_none() && self.symbol.trim().is_empty()
    }

    /// 画像の全部の行に出す文字か。
    fn is_repeated(&self) -> bool {
        self.symbol.starts_with([QUOTE_BAR, TABLE_BAR])
    }
}

/// 整形した直後の行に画像の印があれば、引用の `>` を `QUOTE_BAR` に、表の縦の罫線を `TABLE_BAR` に替える。
/// 文字参照（`&#xe003;` など）から戻ったその文字は、先に U+FFFD にして取り違えない（画像がなければ何も変えない）。
fn mark_repeated(line: &mut Line<'static>, found: &[SizedImage]) {
    if found.is_empty() {
        return;
    }
    for span in &mut line.spans {
        if span.content.contains([QUOTE_BAR, TABLE_BAR]) {
            span.content = span
                .content
                .replace([QUOTE_BAR, TABLE_BAR], "\u{fffd}")
                .into();
        }
    }
    let image = line
        .spans
        .iter()
        .find_map(|span| split_at_image_mark(&span.content, found.len()));
    let Some((_, index, _)) = image else {
        return;
    };
    let place = found[index].inline.place;
    if place.quoted {
        for span in line.spans.iter_mut().take_while(|s| s.content == ">") {
            span.content = QUOTE_BAR.to_string().into();
        }
    }
    if place.column.is_some() {
        // 表の行は左の罫線で始まり、罫線の style はセルの文字と違う（`NO_COLOR` の色は、この後で呼び出し元が外す）。
        let border = line.spans.iter().find(|s| s.content == "│");
        let border = border.map(|s| s.style);
        let borders = |s: &&mut Span| s.content == "│" && Some(s.style) == border;
        for span in line.spans.iter_mut().filter(borders) {
            span.content = TABLE_BAR.to_string().into();
        }
    }
}

/// 表の行 `row` の、画像を印より狭く描く分の空白を、列の揃えに合わせて足す（罫線の桁を印で数えた幅に保つ）。
fn pad_table_row(row: Vec<Cell>, found: &[SizedImage]) -> Vec<Cell> {
    let mut out: Vec<Cell> = Vec::new();
    // 今のセルの、`out` の中の開始位置と、足す空白と、列の揃え。
    let (mut start, mut missing, mut alignment) = (0, 0, Alignment::None);
    for cell in row {
        if let Some(SizedImage { inline, size, .. }) = cell.image.map(|i| &found[i]) {
            let mark = u16::try_from(cell.symbol.chars().count()).unwrap_or(u16::MAX);
            missing += mark.saturating_sub(size.width);
            alignment = inline.place.column.unwrap_or(Alignment::None);
        }
        let border = cell.symbol.starts_with(TABLE_BAR);
        if border {
            let left = match alignment {
                Alignment::Right => missing,
                Alignment::Center => missing / 2,
                Alignment::Left | Alignment::None => 0,
            };
            out.insert(start, Cell::blank(left));
            out.push(Cell::blank(missing - left));
        }
        out.push(cell);
        if border {
            (start, missing) = (out.len(), 0);
        }
    }
    out
}

/// 画像の印がある行か、それを折り返した行か。
fn is_image_line(line: &Line, found: &[SizedImage]) -> bool {
    !found.is_empty()
        && line.spans.iter().any(|span| {
            span.content.contains([QUOTE_BAR, TABLE_BAR])
                || split_at_image_mark(&span.content, found.len()).is_some()
        })
}

/// 画像の印がある行を、画像の幅で数えて幅 `width` 以下に折り返す。引用の中では、続きの行にも `>` を出し、
/// 引用の中のリストの記号の幅だけ字下げする。
fn wrap_image_line(line: &Line<'static>, found: &[SizedImage], width: u16) -> Vec<Vec<Cell>> {
    let mut head = image_line_cells(line, found);
    let content = head.split_off(quote_prefix_len(&head, width));
    let indent: Vec<Cell> = head
        .iter()
        .map(|c| {
            if c.is_repeated() {
                c.clone()
            } else {
                Cell::blank(c.width)
            }
        })
        .collect();
    let head_width: u16 = head.iter().map(|c| c.width).sum();
    wrap_cells(content, width.saturating_sub(head_width))
        .into_iter()
        .enumerate()
        .map(|(i, row)| {
            let mut cells = if i == 0 { head.clone() } else { indent.clone() };
            cells.extend(row);
            cells
        })
        .collect()
}

/// `cells` の先頭から、引用の `>` と空白、続くリストの記号（`- ` か `1. `。字下げを含む）までの数。引用でなければ 0。
/// 記号は文字の形で見分ける。記号の後ろに中身がないか、行の画像か文字が幅 `width` に入らなければ、
/// リストの記号に見える普通の文字なので含めない（本物のリストの画像は、`Parents::place` が記号の幅を引いているので必ず入る）。
fn quote_prefix_len(cells: &[Cell], width: u16) -> usize {
    let is_quote = |c: &Cell| c.symbol.starts_with(QUOTE_BAR);
    let Some(start) = cells.iter().position(is_quote) else {
        return 0;
    };
    let count = |from: usize, matches: fn(&Cell) -> bool| {
        cells[from..].iter().take_while(|c| matches(c)).count()
    };
    let content = start + count(start, |c| c.symbol.starts_with(QUOTE_BAR)) + 1;
    let number = content + count(content.min(cells.len()), |c| c.symbol == " ");
    let digits = count(number.min(cells.len()), |c| {
        c.symbol.starts_with(|c: char| c.is_ascii_digit())
    });
    let end = if digits > 0 { "." } else { "-" };
    let marker = number + digits;
    let symbol = |at: usize| cells.get(at).map(|c| c.symbol.as_str());
    let columns = |c: &Cell| usize::from(c.width);
    let has_content_that_fits = || {
        let (prefix, content) = cells.split_at(marker + 2);
        let widest = content.iter().map(columns).max().unwrap_or(0);
        !content.iter().all(Cell::is_space)
            && prefix.iter().map(columns).sum::<usize>() + widest <= usize::from(width)
    };
    if symbol(marker) == Some(end) && symbol(marker + 1) == Some(" ") && has_content_that_fits() {
        marker + 2
    } else {
        content.min(cells.len())
    }
}

/// 整形した行を `lines` に足す。画像の印があれば、幅 `width` 以下に折り返し、画像のある行を一番高い画像の高さに
/// 広げて（文字は一番下の行、画像は下端を揃える）、画像の位置を `positions` に足す。
fn expand_image_line(
    line: Line<'static>,
    found: &[SizedImage],
    width: u16,
    lines: &mut Vec<Line<'static>>,
    positions: &mut Vec<ImagePosition>,
) {
    if !is_image_line(&line, found) {
        lines.push(line);
        return;
    }
    for row in wrap_image_line(&line, found, width) {
        let mut row = pad_table_row(row, found);
        let height = |cell: &Cell| cell.image.map_or(1, |i| usize::from(found[i].size.height));
        let last = lines.len() + row.iter().map(height).max().unwrap_or(1) - 1;
        // 画像の上の方の行には、全部の行に出す文字だけを同じ桁に出す。
        let mut upper = Vec::new();
        let repeated = row.iter().rposition(Cell::is_repeated);
        for cell in &mut row[..repeated.map_or(0, |i| i + 1)] {
            if cell.is_repeated() {
                let bar = if cell.symbol.starts_with(QUOTE_BAR) {
                    ">"
                } else {
                    "│"
                };
                cell.symbol = bar.to_string();
                upper.push(cell.clone());
            } else {
                upper.push(Cell::blank(cell.width));
            }
        }
        lines.resize(last, cells_line(upper));
        let mut column = 0;
        for cell in &mut row {
            if let Some(i) = cell.image {
                positions.push(ImagePosition {
                    image: found[i].image,
                    row: last + 1 - height(cell),
                    column,
                });
                cell.symbol = " ".repeat(usize::from(cell.width));
            }
            column += cell.width;
        }
        lines.push(cells_line(row));
    }
}

/// 整形した行を、画像の印を画像に替えて `Cell` に分ける。文字は描画（`Paragraph`）と同じ書記素の単位と
/// 幅（`CellWidth`）で数え、描画が捨てる幅 0 の文字は除く（行が再び折り返されて位置がずれないように）。行の style は文字に移し、画像の場所には掛けない。
fn image_line_cells(line: &Line<'static>, found: &[SizedImage]) -> Vec<Cell> {
    let mut cells = Vec::new();
    for span in &line.spans {
        let text_cells = |text: &str| -> Vec<Cell> {
            // 折り返しの前に、描画の前の置き換え（`body_text_with_images`）を済ませて幅を揃える。
            let text = sanitize(text).replace('\t', TAB);
            Span::styled(text, span.style)
                .styled_graphemes(line.style)
                .filter(|g| g.symbol.cell_width() > 0)
                .map(|g| Cell {
                    symbol: g.symbol.to_string(),
                    style: g.style,
                    width: g.symbol.cell_width(),
                    image: None,
                })
                .collect()
        };
        let mut rest = span.content.as_ref();
        while let Some((before, index, after)) = split_at_image_mark(rest, found.len()) {
            cells.extend(text_cells(before));
            cells.push(Cell {
                symbol: rest[before.len()..rest.len() - after.len()].to_string(),
                style: Style::new(),
                width: found[index].size.width,
                image: Some(index),
            });
            rest = after;
        }
        cells.extend(text_cells(rest));
    }
    cells
}

/// `cells` を幅 `width` 以下の行に折り返す。入らない画像はその前で切る。入らない文字は、行の最後の画像より
/// 後ろにある空白の後ろで切り、なければその文字の前で切る（入っていた画像を次の行へ送らない）。
fn wrap_cells(cells: Vec<Cell>, width: u16) -> Vec<Vec<Cell>> {
    let mut rows = Vec::new();
    let mut row: Vec<Cell> = Vec::new();
    for cell in cells {
        // 行の幅の和は `width` 以下か 1 文字分。1 つの書記素の幅には上限がない（ハングルの字母の連続など）ので、足し算だけ飽和させる。
        while !row.is_empty()
            && row
                .iter()
                .map(|c| c.width)
                .sum::<u16>()
                .saturating_add(cell.width)
                > width
        {
            let after_image = row
                .iter()
                .rposition(|c| c.image.is_some())
                .map_or(0, |i| i + 1);
            let space = row[after_image..].iter().rposition(Cell::is_space);
            let rest = match space {
                Some(at) if cell.image.is_none() => row.split_off(after_image + at + 1),
                _ => Vec::new(),
            };
            rows.push(std::mem::replace(&mut row, rest));
        }
        row.push(cell);
    }
    rows.push(row);
    // 幅いっぱいの画像の前後の空白だけの行は出さない。
    rows.retain(|row| !row.iter().all(Cell::is_space));
    rows
}

/// `text` を最初の画像の印（番号が `count` より小さいもの）の前、番号、後ろに分ける。
/// shortcut: 文字参照（`&#xe002;` など）で書いた印は本物と見分けず、同じ画像を重ねて出す。実害が出たら印を原文と重ならない文字にする。
fn split_at_image_mark(text: &str, count: usize) -> Option<(&str, usize, &str)> {
    text.match_indices(IMAGE_MARK_START).find_map(|(at, _)| {
        let (index, after) = text[at + IMAGE_MARK_START.len()..].split_once('\u{2046}')?;
        let index = index.parse().ok().filter(|i| *i < count)?;
        Some((&text[..at], index, after))
    })
}

/// リストの入れ子によらず同じ、`blocks_text` の引数。
struct BlockOptions<'a> {
    /// `tasks`、`color`、`keys` は `markdown_text` と同じ。
    tasks: bool,
    color: bool,
    keys: &'a [&'a str],
    /// 原文の印の画像。
    images: &'a [SizedImage],
}

/// 原文を一番外の区切り線（`depth` が 0 のときだけ）とリストで片に分けて整形する。
/// `depth` はリストの入れ子の深さ（リストの項目の中身を再帰で整形するときに 1 ずつ増える）。
/// `outer_footnotes` は、この原文の外（項目を囲む原文）で定義された脚注の label。
fn blocks_text(
    src: &str,
    options: &BlockOptions,
    width: u16,
    depth: usize,
    outer_footnotes: &[String],
) -> Vec<Line<'static>> {
    let BlockOptions {
        tasks, color, keys, ..
    } = *options;
    // 外の定義の空の定義を足して読む（定義のない `[^1]` は参照にならないため）。足した定義は原文の終わりより後ろなので、
    // どの片にも入らず「片の外の定義」になる。
    let stubs: String = outer_footnotes
        .iter()
        .map(|label| format!("\n\n[^{label}]: "))
        .collect();
    let mut scanned = scan(&format!("{src}{stubs}"));
    // 空の定義を足したため、原文の終わりで終わるリストの範囲が足した部分まで伸びることがある。原文の中に切り詰める。
    for list in &mut scanned.lists {
        list.range.end = list.range.end.min(src.len());
        for item in &mut list.items {
            if !tasks {
                item.task = None;
            }
            item.content.end = item.content.end.min(src.len());
            item.content.start = item.content.start.min(item.content.end);
        }
    }
    // 片を分ける範囲を原文の順に並べ、最後に原文の終わりを置く。区切り線とコードブロックは一番外だけ、
    // コードブロックは色ありのときだけ（`NO_COLOR` では `tui-markdown` の ``` で囲む表示）。
    let rules = scanned.rules.iter().filter(|_| depth == 0);
    let code_blocks = scanned.code_blocks.iter().filter(|_| depth == 0 && color);
    let mut stops: Vec<(Range<usize>, Stop)> = rules
        .map(|rule| (rule.clone(), Stop::Rule))
        .chain(
            scanned
                .lists
                .iter()
                .map(|list| (list.range.clone(), Stop::List(list))),
        )
        .chain(code_blocks.map(|code| (code.range.clone(), Stop::Code(code))))
        .collect();
    stops.sort_by_key(|(range, _)| range.start);
    stops.push((src.len()..src.len(), Stop::End));

    // リストの項目の外で定義された脚注（外の原文とこの原文）。
    let mut list_footnotes = outer_footnotes.to_vec();
    list_footnotes.extend(scanned.footnote_definitions.iter().map(|(_, l)| l.clone()));
    // 片・区切り線・リスト・コードブロックを原文の順に並べる（真はリスト）。
    let mut blocks: Vec<(bool, Vec<Line<'static>>)> = Vec::new();
    let mut start = 0;
    for (stop, kind) in &stops {
        let piece = start..stop.start;
        let stubs = footnote_stubs(&scanned, &piece);
        let source = piece_source(src, piece.clone(), &scanned, &stubs);
        let mut lines = render_piece(&source, width, color);
        if !remove_footnote_stub_lines(&mut lines, &stubs) {
            // 空の定義の行を取り除けない（閉じていないブロックに入ったなど）ときは、
            // 空の定義を足さずに整形し直す。その片の脚注は解決しない。
            let source = piece_source(src, piece, &scanned, &[]);
            lines = render_piece(&source, width, color);
        }
        for line in &mut lines {
            mark_repeated(line, options.images);
        }
        if color {
            for line in &mut lines {
                color_autolinks(line, keys);
            }
        }
        if tasks {
            for line in &mut lines {
                draw_quote_tasks(line, color);
            }
        }
        blocks.push((false, lines));
        match kind {
            Stop::List(list) => blocks.push((
                true,
                list_lines(src, list, options, width, depth, &list_footnotes),
            )),
            Stop::Rule => {
                let rule = vec![Line::raw("─".repeat(usize::from(width)))];
                blocks.push((false, rule));
            }
            Stop::Code(code) => {
                let mut lines = code_block_lines(code, width);
                // 言語名の文字参照も文字に戻っている。
                for line in &mut lines {
                    mark_repeated(line, options.images);
                }
                blocks.push((false, lines));
            }
            Stop::End => {}
        }
        start = stop.end;
    }

    // ブロックの間に空行を1行置く（`tui-markdown` のブロックの間と同じ）。空の片は飛ばす。
    // 項目の中では入れ子のリストの前に空行を置かない（`tui-markdown` と同じ）。
    let mut lines = Vec::new();
    for (is_list, block) in blocks.into_iter().filter(|(_, b)| !b.is_empty()) {
        if !lines.is_empty() && !(is_list && depth > 0) {
            lines.push(Line::default());
        }
        lines.extend(block);
    }
    lines
}

/// 原文を片に分ける位置の種類。
enum Stop<'a> {
    Rule,
    List(&'a ListScan),
    Code(&'a CodeScan),
    /// 原文の終わり。
    End,
}

/// コードブロックの背景（GitHub の dark の配色に寄せた固定の色）。
const CODE_BACKGROUND: Color = Color::Rgb(0x26, 0x2c, 0x36);
/// 言語名がない・文法の集合で見つからないコードの文字の色。
const CODE_FOREGROUND: Color = Color::Rgb(0xe6, 0xed, 0xf3);
/// コードブロックの上の行の言語名の色。
const CODE_LANGUAGE: Color = Color::Rgb(0x8b, 0x94, 0x9e);
/// syntect の配色（同梱の dark の配色。前景色だけ使う）。
const CODE_THEME: &str = "base16-ocean.dark";

/// コードブロックの文法の集合（two-face の bat の文法）。初めてコードブロックを描くときに1回だけ読む。
static SYNTAX_SET: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

/// 言語名の別名（大文字小文字を区別しない）→ 文法の集合で見つかる語。
const LANGUAGE_ALIASES: &[(&str, &str)] = &[("csharp", "cs")];

/// 言語名を別名の表で置き換えてから文法の集合で探す。
fn find_syntax(language: &str) -> Option<&'static SyntaxReference> {
    let token = LANGUAGE_ALIASES
        .iter()
        .find(|(alias, _)| alias.eq_ignore_ascii_case(language))
        .map_or(language, |(_, token)| token);
    SYNTAX_SET.find_syntax_by_token(token)
}

/// syntect の配色。初めてコードブロックを描くときに1回だけ読む。
static CODE_THEME_DATA: LazyLock<Theme> = LazyLock::new(|| {
    ThemeSet::load_defaults()
        .themes
        .remove(CODE_THEME)
        .unwrap_or_default()
});

/// 一番外のコードブロックを描く（色ありのときだけ）。本文の幅いっぱいの背景、左右 1 桁の余白、
/// 上の行に言語名（なければ背景だけの行）、下に背景だけの行。長い行は文字の位置で折り返す。
/// タブの置換と制御文字の無害化は折り返しの前に行い、どの行も `width` 桁ちょうどにする
/// （`Paragraph::line_count` で数えるスクロールの上限と描画を一致させるため）。
fn code_block_lines(code: &CodeScan, width: u16) -> Vec<Line<'static>> {
    // shortcut: 幅が 3 桁より狭いと行が幅を超える（中身の幅が 1 で全角も同じ）。極小の本文の幅で問題になったら直す。
    let inner = usize::from(width).saturating_sub(2).max(1);
    let background = Style::new().bg(CODE_BACKGROUND);

    let mut rows: Vec<Vec<(String, Style)>> = Vec::new();
    let label = code.language.as_deref().unwrap_or_default();
    rows.extend(wrap_chars(
        vec![(sanitize(label), background.fg(CODE_LANGUAGE))],
        inner,
    ));
    for line in highlighted_code(code).iter() {
        let pieces = line
            .iter()
            .map(|(text, fg)| {
                let text = text.trim_end_matches(['\n', '\r']).replace('\t', TAB);
                (sanitize(&text), background.fg(*fg))
            })
            .collect();
        rows.extend(wrap_chars(pieces, inner));
    }
    rows.push(Vec::new());

    rows.into_iter()
        .map(|row| {
            let used: usize = row.iter().map(|(text, _)| Span::raw(text).width()).sum();
            let mut spans = vec![Span::styled(" ", background)];
            spans.extend(
                row.into_iter()
                    .map(|(text, style)| Span::styled(text, style)),
            );
            spans.push(Span::styled(
                " ".repeat(inner.saturating_sub(used) + 1),
                background,
            ));
            Line::from(spans)
        })
        .collect()
}

/// 色付けしたコードの行（折り返し前。各行は (原文の文字, 前景) の並び）。
type HighlightedCode = Arc<Vec<Vec<(String, Color)>>>;

/// 色付けの保持のキー（言語名、コードの中身）。
type HighlightKey = (Option<String>, String);

/// これより多くのコードブロックの色付けを保持したら全部捨てる。
const HIGHLIGHT_CACHE_LIMIT: usize = 64;

/// 色付けの結果の保持（キーは (言語名, コードの中身)）。syntect の色付けは 200 行で約 50ms かかり、
/// 本文は描き直しのたびに整形し直すため、同じコードブロックの色付けをやり直さない。
/// shortcut: 上限を超えたら全部捨てる（最近使ったものも捨てる）。多くの課題を行き来して遅れが目立ったら、捨て方を変える。
static HIGHLIGHT_CACHE: LazyLock<Mutex<HashMap<HighlightKey, HighlightedCode>>> =
    LazyLock::new(Mutex::default);

/// コードブロックの中身を、言語名が文法の集合で見つかれば色付けし、なければ単色にする（結果は保持する）。
fn highlighted_code(code: &CodeScan) -> HighlightedCode {
    let key: HighlightKey = (code.language.clone(), code.text.clone());
    // 保持が使えない（別の描画が panic して poison された）ときは、保持せずに色付けする。
    if let Ok(cache) = HIGHLIGHT_CACHE.lock()
        && let Some(lines) = cache.get(&key)
    {
        return Arc::clone(lines);
    }
    let lines = Arc::new(highlight_code(code));
    if let Ok(mut cache) = HIGHLIGHT_CACHE.lock() {
        if cache.len() >= HIGHLIGHT_CACHE_LIMIT {
            cache.clear();
        }
        cache.insert(key, Arc::clone(&lines));
    }
    lines
}

fn highlight_code(code: &CodeScan) -> Vec<Vec<(String, Color)>> {
    let syntax = code.language.as_deref().and_then(find_syntax);
    let mut highlighter = syntax.map(|syntax| HighlightLines::new(syntax, &CODE_THEME_DATA));
    LinesWithEndings::from(&code.text)
        .map(|line| {
            match highlighter
                .as_mut()
                .and_then(|h| h.highlight_line(line, &SYNTAX_SET).ok())
            {
                Some(ranges) => ranges
                    .into_iter()
                    .map(|(style, text)| {
                        let fg = style.foreground;
                        (text.to_string(), Color::Rgb(fg.r, fg.g, fg.b))
                    })
                    .collect(),
                None => {
                    // 文法の読みに失敗した行から後ろは単色にする。
                    highlighter = None;
                    vec![(line.to_string(), CODE_FOREGROUND)]
                }
            }
        })
        .collect()
}

/// 文字の並びを表示幅 `width` 以下の行に、文字の位置で折り返す。空の並びは空の行 1 つ。
/// 幅は `Line::width` と同じく片の文字列ごとに数える（異体字セレクタなどで、1 文字ずつ数えた合計と違うことがある）。
fn wrap_chars(pieces: Vec<(String, Style)>, width: usize) -> Vec<Vec<(String, Style)>> {
    let mut rows: Vec<Vec<(String, Style)>> = vec![Vec::new()];
    // 今の行の幅（片の文字列ごとの幅の合計）。
    let mut used = 0;
    for (text, style) in pieces {
        for c in text.chars() {
            let row = rows.last_mut().expect("空でない");
            // c を足した後の行の幅。同じ色の片には続けて足すので、その片の文字列の幅の差だけ変える。
            let after = match row.last() {
                Some((last, last_style)) if *last_style == style => {
                    used - Span::raw(last).width() + Span::raw(format!("{last}{c}")).width()
                }
                _ => used + Span::raw(c.to_string()).width(),
            };
            used = if after > width && !row.is_empty() {
                rows.push(Vec::new());
                Span::raw(c.to_string()).width()
            } else {
                after
            };
            let row = rows.last_mut().expect("空でない");
            match row.last_mut() {
                Some((last, last_style)) if *last_style == style => last.push(c),
                _ => row.push((c.to_string(), style)),
            }
        }
    }
    rows
}

/// リストの続きの行・段落・入れ子・折り返しの字下げの幅（1 段）。
const LIST_INDENT: usize = 2;

/// 一番外のリストを、項目ごとに記号（番号）と字下げで描く。項目の間に空行は置かない（`tui-markdown` と同じ）。
/// 箇条書きのチェック項目は記号の代わりに未は `☐`、済みは `☑` と空白 1 つ（`check_span`）を出し、原文の印と
/// 後ろの空白は出さない（どちらも 2 桁）。色ありでは済みの項目の印のある段落（項目の中身の最初の段落）の文字を
/// `DONE_TEXT` にする。2 つ目以降の段落・コードブロック・入れ子のリストは変えない。
/// `footnotes` は項目の外（リストを含む原文とその外）で定義された脚注の label。
fn list_lines(
    src: &str,
    list: &ListScan,
    options: &BlockOptions,
    width: u16,
    depth: usize,
    footnotes: &[String],
) -> Vec<Line<'static>> {
    let color = options.color;
    let bullet = match depth {
        0 => "●",
        1 => "○",
        _ => "▸",
    };
    let mut lines = Vec::new();
    for (number, item) in (list.start.unwrap_or(1)..).zip(&list.items) {
        let marker = match (list.start, &item.task) {
            (Some(_), _) => Span::styled(
                format!("{number}. "),
                if color {
                    Style::new().fg(CHECKED_MARK)
                } else {
                    Style::new()
                },
            ),
            (None, Some(task)) => {
                let mut check = check_span(task.checked, color);
                check.content.to_mut().push(' ');
                check
            }
            (None, None) => Span::raw(format!("{bullet} ")),
        };
        // 字下げは記号・番号の幅によらず 2 桁。
        // shortcut: 幅が記号の幅＋1 桁より狭いと行が幅を超える（中身の幅が 1 で全角も同じ）。極小の本文の幅で問題になったら直す。
        let inner_width = width.saturating_sub(LIST_INDENT as u16).max(1);
        let first_width = usize::from(width).saturating_sub(marker.width()).max(1);
        // 項目の字下げ（中身の1行目の列）を、続きの行から最大その数の空白だけ外す。lazy な継続行はそのまま。
        // チェック項目は 1 行目から印と後ろの空白を除く（外す字下げの量は変えない）。
        // shortcut: タブの字下げは外さない。タブで字下げした項目が崩れたら列の計算にタブを入れる。
        let line_start = src[..item.content.start].rfind('\n').map_or(0, |at| at + 1);
        let column = item.content.start - line_start;
        let first_start = item.task.as_ref().map_or(item.content.start, |task| {
            task.range.end
                + src[task.range.end..item.content.end]
                    .bytes()
                    .take_while(|b| matches!(b, b' ' | b'\t'))
                    .count()
        });
        let mut content: String = src[first_start..item.content.end]
            .split_inclusive('\n')
            .enumerate()
            .map(|(i, line)| {
                let spaces = if i == 0 {
                    0
                } else {
                    line.bytes().take(column).take_while(|&b| b == b' ').count()
                };
                &line[spaces..]
            })
            .collect();
        // 済みの項目で灰色にする行の数（中身の最初の段落の中の改行の数 + 1。段落の中の改行は `scan` が強制改行にする）。
        let mut done_lines = 0;
        if let Some(task) = &item.task {
            escape_block_start(&mut content);
            if task.checked && color {
                done_lines = first_paragraph_lines(&content);
            }
        }
        let mut item_lines = blocks_text(&content, options, inner_width, depth + 1, footnotes);
        if item_lines.is_empty() {
            item_lines.push(Line::default());
        }
        // 行の style（コードブロックの背景）は span に移し、差し込む記号と字下げに掛からないようにする。
        let mut item_lines = item_lines.into_iter().enumerate().map(|(i, line)| {
            let spans = line
                .spans
                .into_iter()
                .map(|span| {
                    let style = line.style.patch(span.style);
                    let style = if i < done_lines {
                        style.fg(DONE_TEXT)
                    } else {
                        style
                    };
                    Span::styled(span.content, style)
                })
                .collect();
            Line {
                spans,
                style: Style::new(),
                ..line
            }
        });
        // 1 行目は記号を付けて幅に収まるように折り返し、はみ出した分は字下げの幅で折り返し直す。
        // 画像のある行は、残りを字下げの幅で折り返し直さない（どの行も記号と同じ行の幅に収まっている）。
        let first_line = item_lines.next().unwrap_or_default();
        let rewrap = !is_image_line(&first_line, options.images);
        let mut first = wrap_list_line(first_line, options.images, first_width);
        let mut head = first.remove(0);
        head.spans.insert(0, marker);
        lines.push(head);
        if rewrap {
            let joined = first.into_iter().reduce(|mut joined, row| {
                joined.spans.extend(row.spans);
                joined
            });
            first = joined.into_iter().collect();
        }
        for line in first.into_iter().chain(item_lines) {
            for mut row in wrap_list_line(line, options.images, usize::from(inner_width)) {
                if row.width() > 0 {
                    row.spans.insert(0, Span::raw(" ".repeat(LIST_INDENT)));
                }
                lines.push(row);
            }
        }
    }
    lines
}

/// 済みのチェックの記号 `☑` の色（番号付きのリストの番号と同じ）。
const CHECKED_MARK: Color = Color::Rgb(0x7e, 0xe7, 0x87);
/// 済みのチェック項目の文字の色（引用と同じ）。
pub(super) const DONE_TEXT: Color = Color::Rgb(0x8b, 0x94, 0x9e);
/// 引用の中の未のチェックの印の代わりに `tui-markdown` に渡す私用領域の文字（UTF-8 で原文の印と同じ 3 バイト）。
const QUOTE_TASK_UNCHECKED: char = '\u{e000}';
/// 引用の中の済みのチェックの印の代わりに渡す私用領域の文字。
const QUOTE_TASK_CHECKED: char = '\u{e001}';

/// チェックの記号。未は `☐`、済みは `☑`（色ありでは `CHECKED_MARK`）。
pub(super) fn check_span(checked: bool, color: bool) -> Span<'static> {
    if checked {
        let style = if color {
            Style::new().fg(CHECKED_MARK)
        } else {
            Style::new()
        };
        Span::styled("\u{2611}", style)
    } else {
        Span::raw("\u{2610}")
    }
}

/// 原文の最初のブロックが段落なら、その中の改行（`SoftBreak` と `HardBreak`）の数 + 1。段落でなければ 0。
/// 原文の行の数ではない（行をまたぐインラインコードなどは改行にならず表示は 1 行）。
fn first_paragraph_lines(src: &str) -> usize {
    let mut events = Parser::new_ext(src, parse_options());
    if !matches!(events.next(), Some(Event::Start(Tag::Paragraph))) {
        return 0;
    }
    1 + events
        .take_while(|event| !matches!(event, Event::End(TagEnd::Paragraph)))
        .filter(|event| matches!(event, Event::SoftBreak | Event::HardBreak))
        .count()
}

/// 引用の中のチェック項目の印（`is_body_task` に当たるもの）の 3 バイトを
/// `QUOTE_TASK_UNCHECKED` / `QUOTE_TASK_CHECKED` に置き換える。整形後に `draw_quote_tasks` が記号に替える。
/// 本文に元からあるその文字は、先に U+FFFD にしてチェックと取り違えない（どちらも 3 バイトなので位置はずれない）。
fn mark_quote_tasks(src: &str) -> String {
    let mut out = src.replace([QUOTE_TASK_UNCHECKED, QUOTE_TASK_CHECKED], "\u{fffd}");
    let mut marks = Vec::new();
    let mut parents: Vec<Tag> = Vec::new();
    for (event, range) in Parser::new_ext(&out, parse_options()).into_offset_iter() {
        match event {
            Event::Start(tag) => parents.push(tag),
            Event::End(_) => {
                parents.pop();
            }
            Event::TaskListMarker(checked)
                if parents.iter().any(|t| matches!(t, Tag::BlockQuote(_)))
                    && is_body_task(&parents)
                    && range.len() == 3 =>
            {
                marks.push((range, checked));
            }
            _ => {}
        }
    }
    for (range, checked) in marks {
        let mark = if checked {
            QUOTE_TASK_CHECKED
        } else {
            QUOTE_TASK_UNCHECKED
        };
        out.replace_range(range, mark.encode_utf8(&mut [0; 4]));
    }
    out
}

/// `mark_quote_tasks` の文字を `☐` / `☑`（`check_span`）に替える。色ありでは、済みの記号の後ろから行の終わりまでの
/// 文字を `DONE_TEXT` にする（飾りは残す）。
fn draw_quote_tasks(line: &mut Line<'static>, color: bool) {
    let has_mark = |s: &Span| {
        s.content
            .contains([QUOTE_TASK_UNCHECKED, QUOTE_TASK_CHECKED])
    };
    if !line.spans.iter().any(has_mark) {
        return;
    }
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut done = false;
    for span in std::mem::take(&mut line.spans) {
        let style = if done {
            span.style.fg(DONE_TEXT)
        } else {
            span.style
        };
        let mut rest = span.content.as_ref();
        while let Some(at) = rest.find([QUOTE_TASK_UNCHECKED, QUOTE_TASK_CHECKED]) {
            if at > 0 {
                spans.push(Span::styled(rest[..at].to_string(), style));
            }
            let checked = rest[at..].starts_with(QUOTE_TASK_CHECKED);
            let check = check_span(checked, color);
            spans.push(Span::styled(check.content, style.patch(check.style)));
            done = checked && color;
            rest = &rest[at + QUOTE_TASK_CHECKED.len_utf8()..];
        }
        if !rest.is_empty() {
            let style = if done { style.fg(DONE_TEXT) } else { style };
            spans.push(Span::styled(rest.to_string(), style));
        }
    }
    line.spans = spans;
}

/// 親が `parents` の印がチェック項目か（直近のリストが箇条書きで、親がリスト・項目・段落・引用だけ）。
/// `body_tasks` と `mark_quote_tasks` で同じ判定にし、描く項目と切り替えられる項目を揃える。
fn is_body_task(parents: &[Tag]) -> bool {
    let only_lists_and_quotes = parents.iter().all(|t| {
        matches!(
            t,
            Tag::List(_) | Tag::Item | Tag::Paragraph | Tag::BlockQuote(_)
        )
    });
    let bullet = parents
        .iter()
        .rev()
        .find_map(|t| match t {
            Tag::List(start) => Some(start.is_none()),
            _ => None,
        })
        .unwrap_or(false);
    only_lists_and_quotes && bullet
}

/// 本文（原文）の、`markdown_text` が `☐` / `☑` で描くチェック項目（箇条書きの項目に直接付いた印で、
/// 親がリスト・項目・段落・引用だけのもの）を本文の順に返す。
/// shortcut: 表示は無害化した本文、ここは原文を読むので、制御文字（改行とタブ以外）があると描く項目と食い違いうる。
/// 実害が出たら同じ本文から読むように揃える。
pub(super) fn body_tasks(src: &str) -> Vec<BodyTask> {
    let mut tasks = Vec::new();
    let mut parents: Vec<Tag> = Vec::new();
    for (event, range) in Parser::new_ext(src, parse_options()).into_offset_iter() {
        match event {
            Event::Start(tag) => parents.push(tag),
            Event::End(_) => {
                parents.pop();
            }
            Event::TaskListMarker(checked) if is_body_task(&parents) && range.len() == 3 => {
                let depth = parents.iter().filter(|t| matches!(t, Tag::List(_))).count() - 1;
                let rest = &src[range.end..];
                let line = &rest[..rest.find('\n').unwrap_or(rest.len())];
                tasks.push(BodyTask {
                    range,
                    checked,
                    depth,
                    text: line
                        .trim_start_matches([' ', '\t'])
                        .trim_end_matches('\r')
                        .to_string(),
                });
            }
            _ => {}
        }
    }
    tasks
}

/// 本文の `changes`（`body_tasks` の印の範囲と新しい状態）の 3 バイトだけを `[x]` / `[ ]` に置き換えた全文。
pub(super) fn toggled_body(src: &str, changes: &[(Range<usize>, bool)]) -> String {
    let mut out = src.to_string();
    for (range, checked) in changes {
        out.replace_range(range.clone(), if *checked { "[x]" } else { "[ ]" });
    }
    out
}

/// リストの中の行を幅 `width` 以下に折り返す。画像の印がある行は画像の幅で数え、印は残す
/// （高さは `expand_image_line` が最後に広げる）。
fn wrap_list_line(line: Line<'static>, found: &[SizedImage], width: usize) -> Vec<Line<'static>> {
    if !is_image_line(&line, found) {
        return wrap_line(line, width);
    }
    let width = u16::try_from(width).unwrap_or(u16::MAX);
    let rows = wrap_image_line(&line, found, width);
    rows.into_iter().map(cells_line).collect()
}

/// 行を表示幅 `width` 以下に折り返す。空白の後ろで切るのを優先し、空白がなければ文字で切る。
/// span の style と行の style は保つ。
fn wrap_line(line: Line<'static>, width: usize) -> Vec<Line<'static>> {
    if line.width() <= width {
        return vec![line];
    }
    let char_width = |c: char| Span::raw(&*c.encode_utf8(&mut [0; 4])).width();
    let mut rows: Vec<Vec<(char, Style)>> = Vec::new();
    let mut row: Vec<(char, Style)> = Vec::new();
    let mut row_width = 0;
    for span in &line.spans {
        for c in span.content.chars() {
            let w = char_width(c);
            while row_width + w > width && !row.is_empty() {
                let rest = match row.iter().rposition(|(c, _)| c.is_whitespace()) {
                    Some(at) => row.split_off(at + 1),
                    None => Vec::new(),
                };
                rows.push(std::mem::replace(&mut row, rest));
                row_width = row.iter().map(|&(c, _)| char_width(c)).sum();
            }
            row.push((c, span.style));
            row_width += w;
        }
    }
    rows.push(row);
    rows.into_iter()
        .map(|row| {
            let mut spans: Vec<Span<'static>> = Vec::new();
            for (c, style) in row {
                match spans.last_mut() {
                    Some(last) if last.style == style => last.content.to_mut().push(c),
                    _ => spans.push(Span::styled(c.to_string(), style)),
                }
            }
            Line {
                spans,
                ..line.clone()
            }
        })
        .collect()
}

/// Backlog が自動でリンクにする語（前後が空白か行の端の URL・メールアドレスと、`keys` のプロジェクトの課題キー・
/// `[[KEY-1]]`。規則は `autolink_ranges`）にリンクの色を付ける。文字は変えず span を分けるだけ。コード（`StyleSheet::code` の背景）と
/// Markdown のリンク（`StyleSheet::link` の色）の span、コードブロックの行は対象外。
fn color_autolinks(line: &mut Line<'static>, keys: &[&str]) {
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
    let links: Vec<Range<usize>> = autolink_ranges(&text, keys)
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

/// `http://` か `https://` で始まり、その後ろに 1 文字以上ある。
fn is_web_url(s: &str) -> bool {
    ["http://", "https://"]
        .iter()
        .any(|scheme| s.len() > scheme.len() && s.starts_with(scheme))
}

/// 自動リンクの語の範囲（バイト位置、位置の順で重ならない）。`keys` は取得済みのプロジェクトのキー。
/// URL とメールアドレスの語を先に決め、その外で課題キー（`[[KEY-1]]` は括弧ごと）を探す。
fn autolink_ranges(text: &str, keys: &[&str]) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = Vec::new();
    // 空白で区切った URL とメールアドレスの語。
    let mut at = 0;
    for word in text.split(char::is_whitespace) {
        let range = at..at + word.len();
        at = range.end + text[range.end..].chars().next().map_or(0, char::len_utf8);
        if is_web_url(word) || is_email(word) {
            ranges.push(range);
        }
    }
    let free = |ranges: &[Range<usize>], range: &Range<usize>| {
        !ranges
            .iter()
            .any(|r| r.start < range.end && range.start < r.end)
    };
    // `[[KEY-1]]` は前後を問わない。
    let mut from = 0;
    while let Some(found) = text[from..].find("[[") {
        let start = from + found;
        let inner = start + 2;
        if let Some(close) = text[inner..].find("]]")
            && issue_key_len(&text[inner..], keys) == Some(close)
            && free(&ranges, &(start..inner + close + 2))
        {
            ranges.push(start..inner + close + 2);
            from = inner + close + 2;
        } else {
            // `[[[KEY-1]]` の2文字目からの `[[` も探す。
            from = start + 1;
        }
    }
    // 課題キーは前後の文字を問わない。左から探し、同じ位置で始まるものは一番長いキーを採る。
    let mut start = 0;
    while start < text.len() {
        if let Some(len) = issue_key_len(&text[start..], keys)
            && free(&ranges, &(start..start + len))
        {
            ranges.push(start..start + len);
            start += len;
        } else {
            start += text[start..].chars().next().map_or(1, char::len_utf8);
        }
    }
    ranges.sort_by_key(|r| r.start);
    ranges
}

/// `text` の先頭の課題キー（`keys` のどれか + `-` + 数字）の長さ（バイト）。キーが重なるときは一番長いもの。
fn issue_key_len(text: &str, keys: &[&str]) -> Option<usize> {
    keys.iter()
        .filter(|key| !key.is_empty())
        .filter_map(|key| {
            let number = text.strip_prefix(key)?.strip_prefix('-')?;
            let digits = number.bytes().take_while(u8::is_ascii_digit).count();
            (digits > 0).then_some(key.len() + 1 + digits)
        })
        .max()
}

/// 本文のリンクの一覧（`l`）。行き先が同じものは 1 件にまとめ、本文に出た順に並べる。開いている課題 `opened_key` は出さない。
/// `markdown` なら Markdown として読み、偽（Backlog 記法）なら原文にそのまま規則を当てる。`keys` は取得済みのプロジェクトのキー、
/// `space_url` は同じスペースの課題の URL（`<space_url>/view/<課題キー>`）を課題として扱うための基底。
/// `attachments` は開いている課題の添付。
pub(crate) fn body_links(
    body: &str,
    markdown: bool,
    keys: &[&str],
    space_url: &str,
    opened_key: &str,
    attachments: &[Attachment],
) -> Vec<BodyLink> {
    let mut links = Links {
        keys,
        space_url,
        opened_key,
        attachments,
        list: Vec::new(),
    };
    if !markdown {
        links.push_words(body, autolink_ranges(body, keys));
        return links.list;
    }
    // コードとリンクの外の文字をつなげて `autolink_ranges` を当てる。コードとリンクの位置には空白でない印を置き、
    // 表示と同じく前後の語とつながったまま扱う（印を含む URL の語は拾わない）。ブロックの境目は改行。
    let mut free = String::new();
    // Markdown のリンクと画像（`free` での位置、行き先、添える文字）。
    let mut marked: Vec<(usize, Mark)> = Vec::new();
    // 開いているリンク（行き先、添える文字、文字を添えるか）。
    let mut link: Option<(String, String, bool)> = None;
    let mut in_code_block = false;
    let source = unresolve_reference_definitions(body);
    // 定義のない `![..][名前]` は、名前が添付と一致するときだけ画像にする。
    let attachment_image = image_reference(&source, |name| {
        find_named(attachments, |a| &a.name, name).is_some()
    });
    let parser =
        Parser::new_with_broken_link_callback(&source, parse_options(), Some(attachment_image));
    for event in parser {
        match event {
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                ..
            }) => {
                // `<URL>` とメールアドレスの自動リンクは文字が行き先と同じなので添えない。
                let labeled = !matches!(link_type, LinkType::Autolink | LinkType::Email);
                link = Some((dest_url.to_string(), String::new(), labeled));
            }
            Event::End(TagEnd::Link) => {
                if let Some((url, label, labeled)) = link.take() {
                    let label = Some(label.trim().to_string()).filter(|l| labeled && !l.is_empty());
                    marked.push((free.len(), Mark::Link { url, label }));
                    free.push(EXCLUDED);
                }
            }
            // 画像は今までどおりブロックの境目として扱い、alt の文字も今までどおり読む。リンクの中の画像も拾う。
            Event::Start(Tag::Image { dest_url, .. }) if !in_code_block => {
                marked.push((free.len(), Mark::Image(dest_url.to_string())));
                if link.is_none() {
                    free.push('\n');
                }
            }
            Event::Start(Tag::CodeBlock(_)) => in_code_block = true,
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                free.push('\n');
            }
            _ if in_code_block => {}
            Event::Text(text) | Event::Code(text) if link.is_some() => {
                if let Some((_, label, _)) = &mut link {
                    label.push_str(&text);
                }
            }
            Event::SoftBreak | Event::HardBreak if link.is_some() => {
                if let Some((_, label, _)) = &mut link {
                    label.push(' ');
                }
            }
            _ if link.is_some() => {}
            Event::Text(text) => free.push_str(&text),
            Event::SoftBreak | Event::HardBreak => free.push('\n'),
            // 段落の中の飾りは文字をつなげたまま。
            Event::Start(
                Tag::Emphasis
                | Tag::Strong
                | Tag::Strikethrough
                | Tag::Superscript
                | Tag::Subscript,
            )
            | Event::End(
                TagEnd::Emphasis
                | TagEnd::Strong
                | TagEnd::Strikethrough
                | TagEnd::Superscript
                | TagEnd::Subscript,
            ) => {}
            Event::Start(_) | Event::End(_) | Event::Rule => free.push('\n'),
            // コード、HTML、数式などは対象外。
            _ => free.push(EXCLUDED),
        }
    }
    // 自動リンクの語と Markdown のリンクを、本文に出た順にまとめる。
    let words = autolink_ranges(&free, keys)
        .into_iter()
        .filter(|r| !free[r.clone()].contains(EXCLUDED));
    let mut marked = marked.into_iter().peekable();
    for range in words {
        while let Some((_, mark)) = marked.next_if(|(at, _)| *at < range.start) {
            links.push_mark(mark);
        }
        links.push_words(&free, [range]);
    }
    for (_, mark) in marked {
        links.push_mark(mark);
    }
    links.list
}

/// `body_links` で集める、Markdown のリンクと画像の行き先。
enum Mark {
    /// `[文字](URL)` などのリンク。`label` は添える文字。
    Link { url: String, label: Option<String> },
    /// `![..](行き先)` と、添付と一致する `![..][名前]`（行き先は名前）。
    Image(String),
}

/// `body_links` で、コードとリンクの位置に置く印（空白でない文字）。
const EXCLUDED: char = '\0';

/// まとめながら集めるリンクの一覧。
struct Links<'a> {
    keys: &'a [&'a str],
    space_url: &'a str,
    opened_key: &'a str,
    attachments: &'a [Attachment],
    list: Vec<BodyLink>,
}

impl Links<'_> {
    fn push_mark(&mut self, mark: Mark) {
        match mark {
            Mark::Link { url, label } => self.push_url(&url, label),
            Mark::Image(dest) => self.push_image(&dest),
        }
    }

    /// 画像を足す。行き先が添付の名前と一致すれば（`find_named`）添付の画像、`http`・`https` の URL なら外部の画像。
    /// どちらでもなければ足さない。
    fn push_image(&mut self, dest: &str) {
        if let Some(a) = find_named(self.attachments, |a| &a.name, dest) {
            let target = LinkTarget::Attachment {
                id: a.id,
                name: a.name.clone(),
            };
            self.push(target, None);
        } else if is_web_url(dest) && !dest.chars().any(char::is_control) {
            self.push(LinkTarget::Image(dest.to_string()), None);
        }
    }

    /// `text` の自動リンクの語（`autolink_ranges` の範囲）のうち、URL と課題キー（`[[KEY-1]]` を含む）を足す。
    /// メールアドレスは足さない。
    fn push_words(&mut self, text: &str, ranges: impl IntoIterator<Item = Range<usize>>) {
        for range in ranges {
            let word = &text[range];
            let key = word
                .strip_prefix("[[")
                .and_then(|w| w.strip_suffix("]]"))
                .unwrap_or(word);
            if issue_key_len(key, self.keys) == Some(key.len()) {
                self.push(LinkTarget::Issue(key.to_string()), None);
            } else {
                self.push_url(word, None);
            }
        }
    }

    /// `http`・`https` で制御文字を含まない URL を足す。同じスペースの課題の URL は課題として足す。
    fn push_url(&mut self, url: &str, label: Option<String>) {
        if !is_web_url(url) || url.chars().any(char::is_control) {
            return;
        }
        let target = match self.issue_of_url(url) {
            Some(key) => LinkTarget::Issue(key.to_string()),
            None => LinkTarget::Url(url.to_string()),
        };
        self.push(target, label);
    }

    /// `<space_url>/view/<課題キー>` の形（後ろが終わりか `#`・`?`）で、キーのプロジェクトが一覧にあれば、その課題キー。
    fn issue_of_url<'u>(&self, url: &'u str) -> Option<&'u str> {
        if self.space_url.is_empty() {
            return None;
        }
        let rest = url.strip_prefix(self.space_url)?.strip_prefix("/view/")?;
        let len = issue_key_len(rest, self.keys)?;
        (rest.len() == len || rest[len..].starts_with(['#', '?'])).then(|| &rest[..len])
    }

    /// 行き先が出ていなければ足す。出ていて文字がなければ、この文字を添える。開いている課題は足さない。
    fn push(&mut self, target: LinkTarget, label: Option<String>) {
        if target == LinkTarget::Issue(self.opened_key.to_string()) {
            return;
        }
        match self.list.iter_mut().find(|l| l.target == target) {
            Some(link) => {
                if link.label.is_none() {
                    link.label = label;
                }
            }
            None => self.list.push(BodyLink { target, label }),
        }
    }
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
    /// 一番外と一番外のリストの項目の中の、脚注の定義の開始位置と label。
    footnote_definitions: Vec<(usize, String)>,
    /// 一番外のリスト（引用の中は含まない）。
    lists: Vec<ListScan>,
    /// 一番外のコードブロック（引用とリストの中は含まない）。
    code_blocks: Vec<CodeScan>,
}

/// 一番外のコードブロックの範囲と中身。
struct CodeScan {
    range: Range<usize>,
    /// info string の最初の語。インデントのコードブロックと info string が空のときは `None`。
    language: Option<String>,
    /// 中身（フェンスと字下げを除いた行。各行は改行で終わる）。
    text: String,
}

/// 一番外のリストの範囲と項目。
struct ListScan {
    range: Range<usize>,
    /// 番号付きのリストの開始番号。箇条書きは `None`。
    start: Option<u64>,
    items: Vec<ItemScan>,
}

/// チェック項目の印と後ろの空白を除いた中身の 1 行目が、段落でないもの（見出し・引用・リスト・区切り線・
/// コードブロック・参照リンクや脚注の定義など）として読まれるなら、先頭の記号の前（番号付きリストの形なら番号の
/// 後ろの `.` / `)` の前）に `\` を入れて段落の文字にする。原文で印の後ろは段落の中身なので、表示を合わせる。
/// 段落として読まれるとき（`**太字**`、`<https://…>` など）は変えない（逃がすとインラインの意味が消える）。
fn escape_block_start(content: &mut String) {
    let starts_paragraph = Parser::new_ext(content, parse_options())
        .into_offset_iter()
        .next()
        .is_some_and(|(event, range)| {
            matches!(event, Event::Start(Tag::Paragraph)) && range.start == 0
        });
    if starts_paragraph {
        return;
    }
    let bytes = content.as_bytes();
    let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    let at = if digits > 0 && matches!(bytes.get(digits), Some(b'.' | b')')) {
        digits
    } else if bytes.first().is_some_and(u8::is_ascii_punctuation) {
        0
    } else {
        return;
    };
    content.insert(at, '\\');
}

/// 一番外のリストの項目。
struct ItemScan {
    /// 中身（記号の後ろから項目の終わりまで）の範囲。
    content: Range<usize>,
    /// 項目に直接属する（項目の直下か項目の段落の中の）チェックの印。入れ子のリストや引用の中の印は含まない。
    task: Option<TaskMarker>,
}

/// チェック項目の印。
struct TaskMarker {
    /// 原文の `[ ]` / `[x]` / `[X]` の 3 バイト。
    range: Range<usize>,
    /// 済み（`[x]` か `[X]`）。
    checked: bool,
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
        lists: Vec::new(),
        code_blocks: Vec::new(),
    };
    let mut in_top_level_code = false;
    for (event, range) in events.by_ref() {
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::List(start) if depth == 0 => scan.lists.push(ListScan {
                        range: range.clone(),
                        start,
                        items: Vec::new(),
                    }),
                    Tag::Item if depth == 1 => {
                        if let Some(list) = scan.lists.last_mut() {
                            let start = item_content_start(src, range.start);
                            list.items.push(ItemScan {
                                content: start..range.end.max(start),
                                task: None,
                            });
                        }
                    }
                    // 一番外のリストの項目の中の定義も、項目の外の片から参照できるよう集める。
                    Tag::FootnoteDefinition(label)
                        if depth == 0
                            || scan
                                .lists
                                .last()
                                .is_some_and(|l| l.range.contains(&range.start)) =>
                    {
                        scan.footnote_definitions
                            .push((range.start, label.to_string()));
                    }
                    Tag::TableRow => last_table_row = Some(range),
                    Tag::CodeBlock(kind) if depth == 0 => {
                        let language = match kind {
                            CodeBlockKind::Fenced(info) => {
                                info.split_whitespace().next().map(str::to_string)
                            }
                            CodeBlockKind::Indented => None,
                        };
                        scan.code_blocks.push(CodeScan {
                            range: range.clone(),
                            language,
                            text: String::new(),
                        });
                        in_top_level_code = true;
                    }
                    _ => {}
                }
                depth += 1;
            }
            Event::End(tag) => {
                if tag == TagEnd::CodeBlock {
                    in_top_level_code = false;
                }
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
            Event::Text(text) if in_top_level_code => {
                if let Some(code) = scan.code_blocks.last_mut() {
                    code.text.push_str(&text);
                }
            }
            Event::SoftBreak => scan.insertions.push((range.start, "\\".to_string())),
            Event::Rule if depth == 0 => scan.rules.push(range),
            // 番号付きのリストの項目に直接付いた印はチェック項目にしない（Web 画面と同じく文字のまま）。
            Event::TaskListMarker(checked) if depth == 2 || depth == 3 => {
                let item = scan
                    .lists
                    .last_mut()
                    .filter(|l| l.start.is_none())
                    .and_then(|l| l.items.last_mut());
                // 印は項目の中身の 1 行目にある（`item_content_start` の空白の数え方と食い違うときはチェック項目にしない）。
                if let Some(item) = item
                    && range.start >= item.content.start
                    && src[item.content.start..range.start].trim().is_empty()
                    && !src[item.content.start..range.start].contains('\n')
                {
                    item.task = Some(TaskMarker { range, checked });
                }
            }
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

/// 項目の中身の開始位置（`item` は項目の開始位置。行頭の字下げを含む）。記号の後ろの空白が 1〜4 個ならその後ろ、
/// 5 個以上（中身がコードブロック）なら空白 1 個の後ろ、空白がなければ記号の直後。
/// shortcut: 記号の後ろのタブは数えない。タブで区切った項目が崩れたらタブの幅を入れる。
fn item_content_start(src: &str, item: usize) -> usize {
    let item = item + src[item..].bytes().take_while(|&b| b == b' ').count();
    let rest = &src[item..];
    let marker = rest
        .find(|c: char| !c.is_ascii_digit())
        .map_or(rest.len(), |digits| digits + 1)
        .min(rest.len());
    let spaces = rest[marker..].bytes().take_while(|&b| b == b' ').count();
    let at_line_end =
        rest[marker + spaces..].starts_with(['\n', '\r']) || marker + spaces == rest.len();
    item + marker
        + match spaces {
            _ if at_line_end => spaces.min(1),
            1..=4 => spaces,
            0 => 0,
            _ => 1,
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// `autolink_ranges` が拾う範囲の文字列。
    fn autolinks<'a>(text: &'a str, keys: &[&str]) -> Vec<&'a str> {
        autolink_ranges(text, keys)
            .into_iter()
            .map(|r| &text[r])
            .collect()
    }

    const SPACE: &str = "https://space.example.com";

    fn issue(key: &str) -> BodyLink {
        BodyLink {
            target: LinkTarget::Issue(key.to_string()),
            label: None,
        }
    }

    fn url(url: &str, label: Option<&str>) -> BodyLink {
        BodyLink {
            target: LinkTarget::Url(url.to_string()),
            label: label.map(str::to_string),
        }
    }

    fn attachment(id: u64, name: &str) -> Attachment {
        Attachment {
            id,
            name: name.to_string(),
            size: 100,
            ..Attachment::default()
        }
    }

    fn image(id: u64, name: &str) -> BodyLink {
        BodyLink {
            target: LinkTarget::Attachment {
                id,
                name: name.to_string(),
            },
            label: None,
        }
    }

    /// 幅 `width` 桁の `markdown_text` の整形と画像の位置。`images` は名前と元の大きさで、場所の幅より広ければ
    /// 場所の幅まで幅だけ縮める。
    fn styled_layout(
        src: &str,
        width: u16,
        color: bool,
        images: &[(&str, (u16, u16))],
    ) -> (Vec<Line<'static>>, Vec<(String, usize, u16)>) {
        let names: Vec<&str> = images.iter().map(|(n, _)| *n).collect();
        let places = inline_image_places(src, &names, width);
        let images: Vec<BodyTextImage> = places
            .iter()
            .map(|(name, place_width)| {
                let (_, (w, h)) = images.iter().find(|(n, _)| n == name).unwrap();
                BodyTextImage {
                    name,
                    place_width: *place_width,
                    size: Size::new(*w.min(place_width), *h),
                }
            })
            .collect();
        let (text, positions) = markdown_text(src, true, width, color, &[], &images);
        for line in &text.lines {
            let drawn: u16 = line.spans.iter().map(|s| s.content.cell_width()).sum();
            assert!(positions.is_empty() || drawn <= width, "{line:?}");
        }
        let positions = positions
            .into_iter()
            .map(|p| at(images[p.image].name, p.row, p.column))
            .collect();
        (text.lines, positions)
    }

    /// 幅 40 桁の `styled_layout`（色なし）の行の文字と画像の位置（名前、行、桁）。
    fn image_layout(
        src: &str,
        images: &[(&str, (u16, u16))],
    ) -> (Vec<String>, Vec<(String, usize, u16)>) {
        let (lines, positions) = styled_layout(src, 40, false, images);
        (lines.iter().map(ToString::to_string).collect(), positions)
    }

    fn at(name: &str, row: usize, column: u16) -> (String, usize, u16) {
        (name.to_string(), row, column)
    }

    #[test]
    fn markdown_text_puts_an_image_between_the_words_with_text_on_its_last_row() {
        let (lines, positions) = image_layout("前 ![image][a.png] 後", &[("a.png", (4, 3))]);
        assert_eq!(lines, ["", "", "前      後"]);
        assert_eq!(positions, [at("a.png", 0, 3)]);
        // 1 桁の画像。alt の中の画像は外側だけを出す。
        let images = [("a.png", (1, 1)), ("b.png", (2, 1))];
        let (lines, positions) = image_layout("前![x][a.png]![x ![y][a.png]][b.png]後", &images);
        assert_eq!(lines, ["前   後"]);
        assert_eq!(positions, [at("a.png", 0, 2), at("b.png", 0, 3)]);
    }

    #[test]
    fn markdown_text_keeps_the_styles_of_the_words_around_an_image() {
        let images = [BodyTextImage {
            name: "a.png",
            place_width: 40,
            size: Size::new(4, 1),
        }];
        // 画像の直後の URL は、元の記述と同じく語の途中なのでリンクの色を付けない。
        let src = "BLCLI-1![x][a.png]https://a.example";
        let (text, _) = markdown_text(src, true, 40, true, &["BLCLI"], &images);
        let link = ColorStyleSheet.link();
        assert_eq!(
            text.lines,
            [Line::from(vec![
                Span::styled("BLCLI-1", link),
                Span::raw("    https://a.example"),
            ])]
        );
        // 見出しの色と太字は文字にだけ掛かり、画像の場所には掛からない。
        let (text, _) = markdown_text("# 前![x][a.png]後", true, 40, true, &[], &images);
        let heading = ColorStyleSheet.heading(1);
        assert_eq!(
            text.lines,
            [Line::from(vec![
                Span::styled("前", heading),
                Span::raw("    "),
                Span::styled("後", heading),
            ])]
        );
    }

    #[test]
    fn markdown_text_puts_images_in_headings_and_decorations() {
        let images = [("a.png", (4, 2))];
        for (src, last, column) in [
            ("# 前 ![x][a.png] 後", "# 前      後", 5),
            ("前 ![x][a.png]\n===", "# 前     ", 5),
            ("前**太 ![x][a.png] 字**後", "前太      字後", 5),
            ("~~*![x](a.png)*~~", "    ", 0),
            // 印を記号として読ませないと、直前の太字の終わりが崩れる。
            ("**「太字」**![x][a.png]", "「太字」    ", 8),
        ] {
            let (lines, positions) = image_layout(src, &images);
            assert_eq!(lines, ["", last], "{src:?}");
            assert_eq!(positions, [at("a.png", 0, column)], "{src:?}");
        }
    }

    #[test]
    fn markdown_text_sends_images_that_do_not_fit_to_the_next_row_and_aligns_their_bottoms() {
        let images = [("a.png", (16, 1)), ("b.png", (22, 3)), ("c.png", (40, 2))];
        // 幅 40 桁にちょうど入る 2 つは並び、下端が揃う。入らない画像は次の行へ。
        let (lines, positions) = image_layout("![a][a.png]![b][b.png]字![a][a.png]", &images);
        let pad = |n: usize| " ".repeat(n);
        assert_eq!(
            lines,
            ["", "", &format!("{}字", pad(38)), &pad(16)].map(str::to_string)
        );
        assert_eq!(
            positions,
            [at("a.png", 2, 0), at("b.png", 0, 16), at("a.png", 3, 0)]
        );
        // 幅いっぱいの画像と間の空白で、空の行を作らない。
        let (lines, positions) = image_layout("前 ![c][c.png] ![c][c.png] 後", &images);
        assert_eq!(lines, ["前 ", "", &pad(40), "", &pad(40), " 後"]);
        assert_eq!(positions, [at("c.png", 1, 0), at("c.png", 3, 0)]);
    }

    #[test]
    fn markdown_text_wraps_the_words_of_an_image_row_after_a_space_behind_the_last_image() {
        let images = [("a.png", (16, 1))];
        let pad = " ".repeat(16);
        for (src, expected) in [
            // 画像より後ろの空白の後ろで切る。続きの行も同じ。
            (
                format!("![a][a.png]1234567890 1234567890 abc{} 後", "x".repeat(35)),
                vec![
                    format!("{pad}1234567890 1234567890 "),
                    format!("abc{} ", "x".repeat(35)),
                    "後".to_string(),
                ],
            ),
            // 画像より後ろに空白がなければ文字で切る（画像より前の空白でも、画像の場所でも切らない）。
            (
                format!("前 ![a][a.png]{}", "全".repeat(12)),
                vec![format!("前 {pad}{}", "全".repeat(10)), "全全".to_string()],
            ),
        ] {
            let (lines, positions) = image_layout(&src, &images);
            assert_eq!(lines, expected);
            assert_eq!(positions.len(), 1);
            assert_eq!(positions[0].1, 0);
        }
    }

    #[test]
    fn markdown_text_keeps_an_image_wider_than_the_body_as_text() {
        let image = |name, columns| BodyTextImage {
            name,
            place_width: 40,
            size: Size::new(columns, 1),
        };
        let images = [image("a.png", 41), image("b.png", 40)];
        let src = "前 ![x][a.png] 後\n![y][b.png]";
        let (text, positions) = markdown_text(src, true, 40, false, &[], &images);
        assert_eq!(
            text.to_string(),
            format!("前 ![x][a.png] 後\n{}", " ".repeat(40))
        );
        let expected = ImagePosition {
            image: 1,
            row: 1,
            column: 0,
        };
        assert_eq!(positions, [expected]);
    }

    #[test]
    fn markdown_text_replaces_tabs_and_control_characters_before_wrapping_an_image_row() {
        let src = format!("a\tb&#x1b;![x][a.png]{}", "c".repeat(9));
        let (lines, positions) = image_layout(&src, &[("a.png", (20, 1))]);
        // タブは空白 4 つ、ESC は `\u{1b}`（6 桁）。画像は 12 桁目から。
        let first = format!("a    b\\u{{1b}}{}cccccccc", " ".repeat(20));
        assert_eq!(lines, [first.as_str(), "c"]);
        assert_eq!(positions, [at("a.png", 0, 12)]);
    }

    #[test]
    fn markdown_text_does_not_take_mark_characters_in_the_body_as_an_image() {
        let marks = "\u{2045}\u{e002}0\u{2046} \u{2045}0\u{2046}";
        let (lines, positions) = image_layout(&format!("{marks}![x][a.png]"), &[("a.png", (4, 1))]);
        assert_eq!(lines, ["\u{2045}\u{fffd}0\u{2046} \u{2045}0\u{2046}    "]);
        assert_eq!(positions, [at("a.png", 0, 8)]);
        // 出せる画像がない本文では何も変えない。
        assert_eq!(image_layout(marks, &[("a.png", (4, 1))]).0, [marks]);
    }

    #[test]
    fn markdown_text_does_not_take_character_references_as_quote_marks_or_borders() {
        for code in ["&#xe003;", "&#xe004;"] {
            for (block, expected) in [
                (format!("- {code}"), "● \u{fffd}"),
                (code.to_string(), "\u{fffd}"),
                (format!("> {code}"), "> \u{fffd}"),
            ] {
                let src = format!("{block}\n\n![x][a.png]");
                let (lines, positions) = image_layout(&src, &[("a.png", (4, 1))]);
                assert_eq!(lines, [expected, "", "    "], "{src:?}");
                assert_eq!(positions, [at("a.png", 2, 0)], "{src:?}");
            }
            // コードブロックの言語名の文字参照も同じ。
            let src = format!("```{code}\nx\n```\n\n![x][a.png]");
            let (lines, positions) = styled_layout(&src, 10, true, &[("a.png", (4, 1))]);
            assert_eq!(lines[0].to_string(), format!(" \u{fffd}{}", " ".repeat(8)));
            assert_eq!(positions, [at("a.png", 4, 0)], "{src:?}");
        }
        // 出せる画像がない本文では何も変えない。
        assert_eq!(image_layout("- &#xe003;", &[]).0, ["● \u{e003}"]);
    }

    #[test]
    fn markdown_text_keeps_an_image_as_text_when_its_mark_does_not_survive_rendering() {
        // 印に置き換えると参照リンクの定義になって消える段落。他の画像は出す。
        let src = "[![x][a.png]]: https://a.example\n\n![y][b.png]";
        let (lines, positions) = image_layout(src, &[("a.png", (4, 2)), ("b.png", (5, 1))]);
        assert_eq!(lines, ["[![x][a.png]]: https://a.example", "", "     "]);
        assert_eq!(positions, [at("b.png", 2, 0)]);
        // 文字参照で書いた印の文字は、番号の画像がなければ文字のまま。
        let (lines, positions) =
            image_layout("&#x2045;&#xe002;9&#x2046;![y][b.png]", &[("b.png", (5, 1))]);
        assert_eq!(lines, ["\u{2045}\u{e002}9\u{2046}     "]);
        assert_eq!(positions, [at("b.png", 0, 4)]);
    }

    #[test]
    fn markdown_text_keeps_an_image_as_text_when_its_mark_reads_as_another_syntax() {
        for src in [
            // alt の `|` が消えて、段落が表になる（1 列、2 列）。
            "| ![a|b][a.png] |\n| --- |",
            "| 図 | ![a|b][a.png] |\n| - | - |",
            // alt の空白が消えて、自動リンクとリンクの行き先になる。
            "<https://a.example/![図 1][a.png]>",
            "[文字](![図 1][a.png])",
        ] {
            let (lines, positions) = image_layout(src, &[("a.png", (10, 3))]);
            assert_eq!(positions, [], "{src:?}");
            assert_eq!(lines, image_layout(src, &[]).0, "{src:?}");
        }
    }

    #[test]
    fn markdown_text_adds_no_blank_line_around_an_image_alone_on_a_line() {
        let (lines, positions) =
            image_layout("前の文\n![image][a.png]\n後の文", &[("a.png", (4, 3))]);
        assert_eq!(lines, ["前の文", "", "", "    ", "後の文"]);
        assert_eq!(positions, [at("a.png", 1, 0)]);
        // `![..](名前)` も同じ。前後に空白があってもよい。
        let (lines, positions) = image_layout("  ![x](b.png) ", &[("b.png", (4, 2))]);
        assert_eq!(lines, ["", "    "]);
        assert_eq!(positions, [at("b.png", 0, 0)]);
        // 本文の名前が分解形でも、`images` の名前（添付の名前）を返す。
        let (lines, positions) =
            image_layout(&format!("![x][{DECOMPOSED}]"), &[(COMPOSED, (4, 2))]);
        assert_eq!(lines, ["", "    "]);
        assert_eq!(positions, [at(COMPOSED, 0, 0)]);
    }

    #[test]
    fn markdown_text_keeps_the_blank_line_between_blocks_around_images() {
        let src = "# 見出し\n\n![a][a.png]\n![b][b.png]\n\n- 項目";
        let (lines, positions) = image_layout(src, &[("a.png", (4, 1)), ("b.png", (4, 2))]);
        assert_eq!(lines, ["# 見出し", "", "    ", "", "    ", "", "● 項目"]);
        assert_eq!(positions, [at("a.png", 2, 0), at("b.png", 3, 0)]);
    }

    /// 場所の幅まで縮む、大きい画像と小さい画像。
    const LARGE_AND_SMALL: [(&str, (u16, u16)); 2] = [("L.png", (400, 2)), ("s.png", (4, 2))];

    #[test]
    fn markdown_text_puts_images_in_list_items_with_the_marker_on_their_last_row() {
        let pad = |n: usize| " ".repeat(n);
        // 入れ子は階層ごとに 2 桁引く。2 桁より広い番号は番号の幅を引く。続きの段落の画像も同じ幅。
        let src = "- 前![x][s.png]後\n- ![x][L.png]\n  - ![x][L.png]\n\n\
                   9. ![x][L.png]\n10. **![x][L.png]**\n\n    ![x][L.png]";
        let (lines, positions) = image_layout(src, &LARGE_AND_SMALL);
        assert_eq!(
            lines,
            [
                "",
                "● 前    後",
                "",
                &format!("● {}", pad(38)),
                "",
                &format!("  ○ {}", pad(36)),
                "",
                "",
                &format!("9. {}", pad(37)),
                "",
                &format!("10. {}", pad(36)),
                "",
                "",
                &format!("  {}", pad(36)),
            ]
        );
        let expected = [(0, 4), (2, 2), (4, 4), (7, 3), (9, 4), (12, 2)];
        let expected: Vec<_> = expected
            .iter()
            .enumerate()
            .map(|(i, (row, column))| at(if i == 0 { "s.png" } else { "L.png" }, *row, *column))
            .collect();
        assert_eq!(positions, expected);
        // 行の残りに入らない画像は、途中で切れずに字下げした次の行へ送られ、後ろの文字も字下げの位置で折り返す。
        let src = format!("1. {}![x][s.png]{} 後", "a".repeat(35), "b".repeat(32));
        let (lines, positions) = image_layout(&src, &LARGE_AND_SMALL);
        assert_eq!(
            lines,
            [
                format!("1. {}", "a".repeat(35)),
                String::new(),
                format!("      {} ", "b".repeat(32)),
                "  後".to_string(),
            ]
        );
        assert_eq!(positions, [at("s.png", 1, 2)]);
    }

    #[test]
    fn markdown_text_puts_images_in_quotes_with_the_quote_mark_on_every_row() {
        for (src, upper, marker, columns) in [
            ("> ![x][L.png]", ">", "> ", 38),
            // 入れ子の引用の記号は `>>` と空白で 3 桁だが、幅は 1 段ごとに 2 桁引く。
            ("> > ![x][L.png]", ">>", ">> ", 36),
            ("- > ![x][L.png]", "  >", "● > ", 36),
            // 引用の中のリストの記号は `tui-markdown` の字下げ。印とチェックは画像の下端の行だけ。
            ("> - ![x][L.png]", ">", "> - ", 36),
            ("> - 親\n>   - ![x][L.png]", ">", ">     - ", 32),
            ("> 10. ![x][L.png]", ">", "> 10. ", 34),
            ("> - [x] ![x][L.png]", ">", "> - \u{2611} ", 34),
            // 本文の `>` は引用の記号ではない。
            ("> \\> ![x][s.png]", ">", "> > ", 4),
        ] {
            let (mut lines, positions) = image_layout(src, &LARGE_AND_SMALL);
            let last = format!("{marker}{}", " ".repeat(columns));
            let row = lines.len() - 2;
            assert_eq!(lines.split_off(row), [upper, &last], "{src:?}");
            let column = u16::try_from(marker.chars().count()).unwrap();
            assert_eq!(positions.len(), 1, "{src:?}");
            assert_eq!((positions[0].1, positions[0].2), (row, column), "{src:?}");
        }
    }

    #[test]
    fn markdown_text_wraps_an_image_row_in_a_quote_behind_the_quote_mark_and_indent() {
        let src = format!("> - {}![x][s.png]{} 後", "a".repeat(35), "b".repeat(32));
        let (lines, positions) = image_layout(&src, &LARGE_AND_SMALL);
        assert_eq!(
            lines,
            [
                format!("> - {}", "a".repeat(35)),
                ">".to_string(),
                format!(">       {}", "b".repeat(32)),
                ">    後".to_string(),
            ]
        );
        assert_eq!(positions, [at("s.png", 1, 4)]);
    }

    #[test]
    fn markdown_text_keeps_a_quoted_line_that_looks_like_a_list_item_within_the_body() {
        let pad = |n: usize| " ".repeat(n);
        for (src, before, image_columns) in [
            ("> 手順\n> 10. ![x][L.png]", vec!["> 手順", "> 10. "], 38),
            ("> 説明\n> 2. ![x][L.png]", vec!["> 説明", "> 2. "], 38),
            ("> \\- ![x][L.png]", vec!["> - "], 38),
        ] {
            let (lines, positions) = image_layout(src, &LARGE_AND_SMALL);
            let mut expected: Vec<String> = before.iter().map(ToString::to_string).collect();
            expected.extend([">".to_string(), format!("> {}", pad(image_columns))]);
            assert_eq!(lines, expected, "{src:?}");
            assert_eq!(positions, [at("L.png", before.len(), 2)], "{src:?}");
        }
        // リストの段落の続きの行（画像の幅はリストの分だけ狭い）。
        let (lines, positions) = image_layout("> - a\n>   2. ![x][L.png]", &LARGE_AND_SMALL);
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert_eq!(positions.len(), 1);
    }

    #[test]
    fn markdown_text_keeps_the_words_that_look_like_a_list_marker_alone_on_a_wrapped_row() {
        let pad = " ".repeat(36);
        let image = ["  >".to_string(), format!("  > {pad}")];
        for (src, words, columns) in [
            ("- > ![x][L.png] - ![x][L.png]", "  >  - ", 4),
            ("- > 説明\n  > 2. ![x][L.png]", "  > 2. ", 4),
        ] {
            let (lines, positions) = image_layout(src, &LARGE_AND_SMALL);
            let at_words = lines.iter().position(|l| l == words);
            let at_words = at_words.unwrap_or_else(|| panic!("{src:?}: {lines:?}"));
            assert_eq!(lines[at_words + 1..], image, "{src:?}");
            let last = positions.last().unwrap();
            assert_eq!((last.1, last.2), (at_words + 1, columns), "{src:?}");
        }
    }

    #[test]
    fn markdown_text_puts_images_in_table_cells_keeping_the_borders_and_alignment() {
        let images = [("s.png", (4, 2)), ("t.png", (2, 1))];
        // 高さの違う画像は下端が揃う。セルの文字の `│` は罫線ではないので、上の行に出さない。
        let src = "| 左 | 右 |\n| :- | -: |\n| 前![x][s.png]後 | **│** ![x][t.png] |";
        let (lines, positions) = image_layout(src, &images);
        assert_eq!(
            lines,
            [
                "┌───────────┬────────┐",
                "│ 左        │     右 │",
                "├───────────┼────────┤",
                "│           │        │",
                "│ 前     後 │   │    │",
                "└───────────┴────────┘",
            ]
        );
        assert_eq!(positions, [at("s.png", 3, 5), at("t.png", 4, 18)]);
        let src = "| 見出し列 |\n| :-: |\n| ![x][t.png] |";
        let (lines, positions) = image_layout(src, &images);
        assert_eq!(lines[3], "│          │");
        assert_eq!(positions, [at("t.png", 3, 5)]);
    }

    #[test]
    fn markdown_text_does_not_cut_images_in_wrapped_table_cells() {
        // 空白のないセルでも、画像は途中で切れずにセルの次の行へ送られる。
        let small = "![x][s.png]".repeat(4);
        let src = format!("| h | i |\n| - | - |\n| ああああああああ![x][L.png]後 | {small} |");
        let (lines, positions) = image_layout(&src, &LARGE_AND_SMALL);
        let row = |left: &str, right: &str| {
            let pad = |s: &str, width: usize| " ".repeat(width - Span::raw(s).width());
            format!("│ {left}{} │ {right}{} │", pad(left, 17), pad(right, 16))
        };
        assert_eq!(
            lines[3..lines.len() - 1],
            [
                row("", ""),
                row("ああああああああ", ""),
                row("", ""),
                row("", ""),
                row("後", ""),
            ]
        );
        assert_eq!(
            positions,
            [
                at("s.png", 3, 22),
                at("s.png", 3, 27),
                at("s.png", 3, 32),
                at("L.png", 5, 2),
                at("s.png", 5, 22),
            ]
        );
    }

    #[test]
    fn markdown_text_puts_images_in_tables_inside_lists_and_quotes() {
        for (first, rest, upper, columns) in [
            ("- ", "  ", "  │", 34),
            // 番号は 3 桁なので、画像はその分だけ狭い。続きの行の字下げは 2 桁。
            ("1. ", "   ", "  │", 33),
            ("> ", "> ", "> │", 34),
            ("> - ", ">   ", ">   │", 32),
            ("- > ", "  > ", "  > │", 32),
        ] {
            let src = format!("{first}| h |\n{rest}| - |\n{rest}| ![x][L.png] |");
            let (lines, positions) = image_layout(&src, &LARGE_AND_SMALL);
            let row = format!("{upper} {} │", " ".repeat(columns));
            assert_eq!(lines[3..5], [row.as_str(), &row], "{src:?}");
            let column = u16::try_from(upper.chars().count()).unwrap() + 1;
            assert_eq!(positions, [at("L.png", 3, column)], "{src:?}");
        }
    }

    #[test]
    fn markdown_text_sizes_the_same_image_for_each_place() {
        // 場所の幅ごとに別の大きさを渡せて、その幅の分がない場所は文字のまま。
        let image = |place_width| BodyTextImage {
            name: "L.png",
            place_width,
            size: Size::new(place_width, 1),
        };
        let src = "![x][L.png]\n\n- ![x][L.png]\n  - ![x][L.png]";
        let (text, positions) = markdown_text(src, true, 40, false, &[], &[image(36), image(40)]);
        assert_eq!(text.lines[2].to_string(), "● ![x][L.png]");
        let positions: Vec<_> = positions
            .iter()
            .map(|p| (p.image, p.row, p.column))
            .collect();
        assert_eq!(positions, [(1, 0, 0), (0, 3, 4)]);
    }

    #[test]
    fn markdown_text_grays_the_same_words_of_done_items_with_images() {
        // 済みの項目の、印のある段落（改行と画像の折り返しを含む）だけが灰色。
        let src = format!(
            "- [x] 前![x][s.png]\n  二{}![x][s.png]三\n\n  次の段落\n  - ![x][s.png]子\n\n\
             > - [x] 四![x][s.png]五\n>   六",
            "a".repeat(34)
        );
        let (lines, positions) = styled_layout(&src, 40, true, &LARGE_AND_SMALL);
        assert_eq!(positions.len(), 4);
        let gray: String = lines
            .iter()
            .flat_map(|line| line.spans.iter().map(|s| (line.style.patch(s.style), s)))
            .filter(|(style, _)| style.fg == Some(DONE_TEXT))
            .map(|(_, s)| s.content.replace(' ', ""))
            .collect();
        // 引用の文字は、済みでなくても同じ灰色。
        assert_eq!(gray, format!("前二{}三>>-四五>六", "a".repeat(34)));
    }

    #[test]
    fn markdown_text_keeps_an_image_as_text_where_its_place_is_too_narrow() {
        let cells = |count: usize, cell: &str| format!("|{}", format!(" {cell} |").repeat(count));
        let src = format!(
            "{}\n{}\n| ![x][L.png] |\n\n![x][L.png]",
            cells(8, "hhhh"),
            cells(8, "-")
        );
        let (mut lines, positions) = image_layout(&src, &LARGE_AND_SMALL);
        // 他の場所の同じ画像は出す。
        assert_eq!(positions, [at("L.png", lines.len() - 2, 0)]);
        lines.truncate(lines.len() - 2);
        let mut text = image_layout(&src, &[]).0;
        text.pop();
        assert_eq!(lines, text);
        // 深い入れ子で幅が残らないリスト。
        let src: String = (0..20)
            .map(|depth| format!("{}- a\n", "  ".repeat(depth)))
            .collect();
        let src = format!("{src}{}![x][L.png]", "  ".repeat(20));
        assert_eq!(image_layout(&src, &LARGE_AND_SMALL).1, []);
    }

    #[test]
    fn markdown_text_keeps_other_images_as_text() {
        let images = [("a.png", (4, 3))];
        for src in [
            // 出せる画像にない名前（変換前・失敗・対象外）。
            "![image][c.png]",
            // リンク・コード・脚注・定義リストの中（リスト・引用・表の中でも同じ）。
            "| h |\n| - |\n| `![image][a.png]` [文字 ![image][a.png]](https://a.example) |",
            "[文字 ![image][a.png] 後](https://a.example)",
            "**[![image][a.png]](https://a.example)**",
            "`![image][a.png]`",
            "文[^1]\n\n[^1]: ![image][a.png]",
            "用語\n: ![image][a.png]",
            "- [文字 ![image][a.png] 後](https://a.example)",
            "- 文[^1]\n\n  [^1]: ![image][a.png]",
            "- 用語\n  : ![image][a.png]",
            "> 用語\n> : ![image][a.png]",
        ] {
            let (with_images, positions) = image_layout(src, &images);
            assert_eq!(positions, [], "{src:?}");
            assert_eq!(with_images, image_layout(src, &[]).0, "{src:?}");
        }
        assert_eq!(
            image_layout("![image][c.png]", &images).0,
            ["![image][c.png]"]
        );
    }

    #[test]
    fn body_links_mixes_images_with_links_in_body_order_and_lists_an_attachment_once() {
        let attachments = [attachment(11, "a.png"), attachment(12, "b.png")];
        let body = "BLCLI-2 ![x](b.png) https://a.example/x \
                    ![外](https://img.example/c.png) [資料](https://d.example) ![y][a.png] ![z][b.png] \
                    ![w](none.png) ![v](ftp://img.example/e.png)";
        assert_eq!(
            body_links(body, true, &["BLCLI"], SPACE, "BLCLI-1", &attachments),
            [
                issue("BLCLI-2"),
                image(12, "b.png"),
                url("https://a.example/x", None),
                BodyLink {
                    target: LinkTarget::Image("https://img.example/c.png".to_string()),
                    label: None,
                },
                url("https://d.example", Some("資料")),
                image(11, "a.png"),
            ]
        );
    }

    #[test]
    fn body_links_keeps_other_references_unresolved_and_matches_names_case_sensitively() {
        let attachments = [attachment(11, "a.png")];
        let body = "[参照][a.png] [a.png] ![a.png] ![x][A.PNG] ![y][a.png][] BLCLI-2";
        assert_eq!(
            body_links(body, true, &["BLCLI"], SPACE, "BLCLI-1", &attachments),
            [image(11, "a.png"), issue("BLCLI-2")]
        );
        // 画像の名前を拾わせるために参照リンクの読み方を変えない（`[BLCLI-3][a.png]` はリンクにならず、中の課題キーを拾う）。
        assert_eq!(
            body_links(
                "[BLCLI-3][a.png]",
                true,
                &["BLCLI"],
                SPACE,
                "BLCLI-1",
                &attachments
            ),
            [issue("BLCLI-3")]
        );
        // `!` をエスケープすると画像ではない。
        assert_eq!(
            body_links(r"\![x][a.png]", true, &[], SPACE, "", &attachments),
            []
        );
        // リンクの中の画像も拾う。
        assert_eq!(
            body_links(
                "[![x][a.png]](https://link.example)",
                true,
                &[],
                SPACE,
                "",
                &attachments
            ),
            [image(11, "a.png"), url("https://link.example", Some("x"))]
        );
    }

    /// 合成形（NFC）と分解形（NFD）の `が.png`。見た目が同じなので `\u{...}` で書く。
    const COMPOSED: &str = "\u{304c}.png";
    const DECOMPOSED: &str = "\u{304b}\u{3099}.png";

    #[test]
    fn body_links_matches_decomposed_names_and_prefers_an_exact_match() {
        let body = format!("![x][{DECOMPOSED}] ![y]({DECOMPOSED})");
        for body in [
            format!("![x][{DECOMPOSED}]"),
            format!("![y]({DECOMPOSED})"),
            body.clone(),
        ] {
            assert_eq!(
                body_links(&body, true, &[], SPACE, "", &[attachment(11, COMPOSED)]),
                [image(11, COMPOSED)],
                "{body:?}"
            );
        }
        // 完全に一致する添付があれば、並びによらずそれを指す。
        let both = [attachment(11, COMPOSED), attachment(12, DECOMPOSED)];
        assert_eq!(
            body_links(&body, true, &[], SPACE, "", &both),
            [image(12, DECOMPOSED)]
        );
    }

    #[test]
    fn body_links_picks_images_in_lists_quotes_and_sentences_but_not_in_code() {
        let attachments = [
            attachment(11, "a.png"),
            attachment(12, "b.png"),
            attachment(13, "c.png"),
            attachment(14, "d.png"),
        ];
        let body = "- 項目 ![x][a.png]\n\n> 引用 ![y](b.png)\n\n文の途中![z][c.png]の画像\n\n\
                    `![c][d.png]`\n\n```\n![c](d.png)\n```";
        assert_eq!(
            body_links(body, true, &[], SPACE, "", &attachments),
            [image(11, "a.png"), image(12, "b.png"), image(13, "c.png")]
        );
    }

    #[test]
    fn body_links_of_backlog_notation_pick_no_images() {
        let attachments = [attachment(11, "a.png")];
        assert_eq!(
            body_links(
                "![x][a.png] ![y](a.png) #image(a.png) https://a.example",
                false,
                &[],
                SPACE,
                "",
                &attachments,
            ),
            [url("https://a.example", None)]
        );
    }

    #[test]
    fn body_links_lists_issue_keys_once_in_order_without_the_opened_issue() {
        assert_eq!(
            body_links(
                "BLCLI-2 と課題BLCLI-3を参照、[[BLCLI-2]] BLCLI-1 ISO-9001",
                true,
                &["BLCLI"],
                SPACE,
                "BLCLI-1",
                &[],
            ),
            [issue("BLCLI-2"), issue("BLCLI-3")]
        );
    }

    #[test]
    fn body_links_merges_a_markdown_link_and_the_same_bare_url_with_the_first_label() {
        let body = "見て https://a.example/x と [資料](https://b.example/y) と a.b@example.com\n\n\
                    [最初](https://a.example/x) https://b.example/y [次](https://b.example/y) BLCLI-1";
        assert_eq!(
            body_links(body, true, &["BLCLI"], SPACE, "BLCLI-9", &[]),
            [
                url("https://a.example/x", Some("最初")),
                url("https://b.example/y", Some("資料")),
                issue("BLCLI-1"),
            ]
        );
    }

    #[test]
    fn body_links_treats_issue_urls_of_the_same_space_as_the_issue() {
        let body = format!(
            "BLCLI-2 {SPACE}/view/BLCLI-2#comment-1 {SPACE}/view/BLCLI-3?x=1 [課題]({SPACE}/view/BLCLI-4) \
             {SPACE}/view/BLCLI-1 {SPACE}/view/ISO-1 {SPACE}/view/BLCLI-5a https://other.example/view/BLCLI-6"
        );
        assert_eq!(
            body_links(&body, true, &["BLCLI"], SPACE, "BLCLI-1", &[]),
            [
                issue("BLCLI-2"),
                issue("BLCLI-3"),
                BodyLink {
                    target: LinkTarget::Issue("BLCLI-4".to_string()),
                    label: Some("課題".to_string()),
                },
                url(&format!("{SPACE}/view/ISO-1"), None),
                url(&format!("{SPACE}/view/BLCLI-5a"), None),
                url("https://other.example/view/BLCLI-6", None),
            ]
        );
    }

    #[test]
    fn body_links_skips_code_emails_other_schemes_and_control_characters() {
        let body = "`BLCLI-1` と `https://code.example` a@example.com <a@example.com>\n\n\
                    ```\nBLCLI-2 https://block.example\n```\n\n    BLCLI-3\n\n\
                    [m](mailto:a@example.com) [f](ftp://f.example) [c](https://c.example/%0a) \
                    [x](https://x.example/\u{1b}) https://ok.example/\u{7} BLCLI-4 <https://auto.example>";
        assert_eq!(
            body_links(body, true, &["BLCLI"], SPACE, "BLCLI-9", &[]),
            [
                url("https://c.example/%0a", Some("c")),
                issue("BLCLI-4"),
                url("https://auto.example", None),
            ]
        );
    }

    #[test]
    fn body_links_of_backlog_notation_apply_the_same_rules_to_the_source() {
        let body = "BLCLI-2 [[BLCLI-3]] {code}BLCLI-4{/code} https://a.example a@example.com \
                    [[リンク>https://b.example]] BLCLI-2 ISO-9001";
        assert_eq!(
            body_links(body, false, &["BLCLI"], SPACE, "BLCLI-1", &[]),
            [
                issue("BLCLI-2"),
                issue("BLCLI-3"),
                issue("BLCLI-4"),
                url("https://a.example", None),
            ]
        );
    }

    /// `body_tasks` の (印の原文, 済み, 入れ子の深さ, 項目の文字)。
    fn tasks(src: &str) -> Vec<(&str, bool, usize, String)> {
        body_tasks(src)
            .into_iter()
            .map(|t| (&src[t.range], t.checked, t.depth, t.text))
            .collect()
    }

    #[test]
    fn body_tasks_lists_bullet_task_items_in_body_order() {
        assert_eq!(
            tasks("- [ ] 牛乳を買う\n* [x] 卵\n+ [X] **太字** のまま\n- 普通"),
            [
                ("[ ]", false, 0, "牛乳を買う".to_string()),
                ("[x]", true, 0, "卵".to_string()),
                ("[X]", true, 0, "**太字** のまま".to_string()),
            ]
        );
    }

    #[test]
    fn body_tasks_skips_markers_directly_on_numbered_items_but_takes_bullets_inside_them() {
        assert_eq!(
            tasks("1. [ ] 一\n2. [x] 二\n   - [ ] 中の箇条書き"),
            [("[ ]", false, 1, "中の箇条書き".to_string())]
        );
    }

    #[test]
    fn body_tasks_gives_the_nesting_depth_of_lists_and_takes_loose_lists() {
        assert_eq!(
            tasks("- [ ] 親\n  - [x] 子\n    - [ ] 孫\n\n- [x] 空行の後"),
            [
                ("[ ]", false, 0, "親".to_string()),
                ("[x]", true, 1, "子".to_string()),
                ("[ ]", false, 2, "孫".to_string()),
                ("[x]", true, 0, "空行の後".to_string()),
            ]
        );
    }

    #[test]
    fn body_tasks_takes_bullets_in_quotes_and_quotes_in_items() {
        assert_eq!(
            tasks("> - [ ] 引用\n> 1. [x] 番号\n\n- 項目\n  > - [x] 項目の中の引用"),
            [
                ("[ ]", false, 0, "引用".to_string()),
                ("[x]", true, 1, "項目の中の引用".to_string()),
            ]
        );
    }

    #[test]
    fn body_tasks_skips_footnotes_code_and_markers_without_a_following_space() {
        let src = "文[^1]\n\n[^1]: - [ ] 脚注\n\n```\n- [ ] コード\n```\n\n    - [ ] 字下げ\n\n\
                   - [x]続き\n- \\[ ] 逃がし\n- 文 [x] 途中";
        assert_eq!(tasks(src), []);
    }

    #[test]
    fn body_tasks_keeps_items_with_the_same_text_apart_and_reads_crlf() {
        let src = "- [ ] 同じ\r\n- [ ] 同じ\r\n";
        let found = body_tasks(src);
        assert_eq!(
            found.iter().map(|t| t.range.clone()).collect::<Vec<_>>(),
            [2..5, 16..19]
        );
        assert_eq!(found[1].text, "同じ");
    }

    #[test]
    fn body_tasks_are_the_items_markdown_text_draws_with_check_symbols() {
        let src = "- [ ] 一\n  - [x] 入れ子\n\n- [X] 空行の後\n\n1. [ ] 番号\n   - [x] 番号の中\n\n\
                   > - [ ] 引用\n> 1. [x] 引用の番号\n\n> 用語\n> : - [ ] 定義\n\n- 項目\n  > - [x] 項目の中の引用\n\n\
                   ```\n- [ ] コード\n```\n\n+ [x]続き\n\n文[^1]\n\n[^1]: - [ ] 脚注\n";
        let (text, _) = markdown_text(src, true, 60, false, &[], &[]);
        let drawn: Vec<bool> = text
            .lines
            .iter()
            .flat_map(|line| line.to_string().chars().collect::<Vec<_>>())
            .filter_map(|c| match c {
                '\u{2610}' => Some(false),
                '\u{2611}' => Some(true),
                _ => None,
            })
            .collect();
        let found: Vec<bool> = body_tasks(src).iter().map(|t| t.checked).collect();
        assert_eq!(found, [false, true, true, true, false, true]);
        assert_eq!(drawn, found);
    }

    #[test]
    fn toggled_body_replaces_only_the_three_bytes_of_the_toggled_markers() {
        let src =
            "日本語の本文\r\n\r\n- [ ] 同じ\r\n- [X] 同じ\r\n> - [x] 引用\r\n- [ ] そのまま\r\n";
        let found = body_tasks(src);
        let changes = [
            (found[0].range.clone(), true),
            (found[2].range.clone(), false),
        ];
        let out = toggled_body(src, &changes);
        assert_eq!(
            out,
            "日本語の本文\r\n\r\n- [x] 同じ\r\n- [X] 同じ\r\n> - [ ] 引用\r\n- [ ] そのまま\r\n"
        );
        // 切り替えていない部分はバイト単位で同じ。
        let differ: Vec<usize> = (0..src.len())
            .filter(|&i| src.as_bytes()[i] != out.as_bytes()[i])
            .collect();
        assert_eq!(out.len(), src.len());
        assert_eq!(differ, [found[0].range.start + 1, found[2].range.start + 1]);
        assert_eq!(toggled_body(src, &[]), src);
    }

    #[test]
    fn autolink_ranges_picks_issue_keys_of_listed_projects_regardless_of_neighbors() {
        let keys = ["BLCLI"];
        for (text, expected) in [
            ("BLCLI-1", vec!["BLCLI-1"]),
            ("BLCLI-99999999", vec!["BLCLI-99999999"]),
            ("BLCLI-1a", vec!["BLCLI-1"]),
            ("課題BLCLI-1を参照", vec!["BLCLI-1"]),
            ("aBLCLI-1", vec!["BLCLI-1"]),
            ("XBLCLI-1", vec!["BLCLI-1"]),
            ("BLCLI-a1", vec![]),
            ("BLCLI-aaa", vec![]),
            ("blcli-1", vec![]),
            ("ISO-9001", vec![]),
            ("[[ISO-9001]]", vec![]),
            ("BLCLI-1 と BLCLI-2", vec!["BLCLI-1", "BLCLI-2"]),
        ] {
            assert_eq!(autolinks(text, &keys), expected, "{text:?}");
        }
    }

    #[test]
    fn autolink_ranges_takes_longest_key_among_leftmost_matches() {
        assert_eq!(
            autolinks("BLCLI-1 CLI-2", &["CLI", "BLCLI"]),
            ["BLCLI-1", "CLI-2"]
        );
        assert_eq!(autolinks("BLCLI-1", &["BLCLI", "CLI"]), ["BLCLI-1"]);
        // `BL-` の後ろが数字でないときは、その中の `CLI-1` を採る。
        assert_eq!(autolinks("BLCLI-1", &["BL", "CLI"]), ["CLI-1"]);
    }

    #[test]
    fn autolink_ranges_picks_no_issue_keys_without_projects() {
        assert!(autolinks("BLCLI-1 [[BLCLI-1]]", &[]).is_empty());
    }

    #[test]
    fn autolink_ranges_colors_bracketed_issue_key_with_brackets() {
        let keys = ["BLCLI"];
        assert_eq!(autolinks("x[[BLCLI-1]]y", &keys), ["[[BLCLI-1]]"]);
        assert_eq!(autolinks("[[[BLCLI-1]]", &keys), ["[[BLCLI-1]]"]);
        // 中身が課題キーちょうどでなければ括弧は含めない。
        assert_eq!(autolinks("[[aBLCLI-1]]", &keys), ["BLCLI-1"]);
        assert!(autolinks("[[Home]]", &keys).is_empty());
    }

    #[test]
    fn autolink_ranges_keeps_url_and_email_words_and_skips_issue_keys_inside() {
        let keys = ["BLCLI"];
        assert_eq!(
            autolinks("見て https://example.com/view/BLCLI-1 と", &keys),
            ["https://example.com/view/BLCLI-1"]
        );
        assert_eq!(
            autolinks(
                "http://a.example a.b@example.com BLCLI-1@example.com",
                &keys
            ),
            ["http://a.example", "a.b@example.com", "BLCLI-1@example.com"]
        );
        // 前後が空白でない URL・メールアドレスは今のまま拾わない。
        assert!(autolinks("xhttps://a.example (a@example.com)", &[]).is_empty());
    }
}
