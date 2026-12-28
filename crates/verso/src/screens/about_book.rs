//! What a page about one book has, in a catalog and in the library: the cover,
//! beside it the title, the author and what is known about the book by name
//! ("Language", "English"), and under a line, or beside all that on a low
//! screen, a text (`prose`) or more of what is known (`Facts`), in pages.

use crate::geom::Rect;
use crate::gfx::{HAlign, StyledBlock, StyledParagraph, TextRenderer};
use crate::i18n::L10n;
use crate::library::covers::CoverImage;
use crate::screens::books::{cover_outline, draw_divider, draw_title_card};
use crate::screens::dictionary::styled_blocks;
use crate::ui::theme::{INK, INK_SOFT, LineStyle, Theme};
use crate::ui::widget::DrawCx;

/// Under the status bar.
const TOP_MM: f32 = 8.13;
const COVER_W_MM: f32 = 25.74;
const COVER_H_MM: f32 = 38.6;
/// Between the cover and the words beside it.
const SIDE_GAP_MM: f32 = 4.06;
/// Around the names of what is known about the book.
const ABOUT_TOP_MM: f32 = 2.88;
const ABOUT_NAME_W_MM: f32 = 14.4;
const ABOUT_GAP_MM: f32 = 2.03;
/// Between the rows there, and under a title.
pub(super) const ROW_GAP_MM: f32 = 1.02;
/// From the cover to the line over the text, at least from the words beside
/// the cover to it, and from it to the text.
const LINE_TOP_MM: f32 = 4.57;
const LINE_LEAST_MM: f32 = 1.86;
const TEXT_TOP_MM: f32 = 2.54;
/// From line to line of the text, and between its paragraphs.
const TEXT_LINE_MM: f32 = 4.91;
const TEXT_GAP_MM: f32 = 2.37;
/// Under the text, and between it and the page buttons.
const TEXT_BOTTOM_MM: f32 = 1.7;
const TURNS_TOP_MM: f32 = 3.0;
/// The text's part of a low screen, in hundredths.
const TEXT_BESIDE: i32 = 45;
/// The most of a row that the names take, in hundredths.
const NAMES_MOST: i32 = 60;
/// Over a heading among the facts.
const HEADING_TOP_MM: f32 = 3.4;

/// Where the parts of the page go on `screen`.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Layout {
    screen: Rect,
    pub(super) cover: Rect,
    /// The words beside the cover.
    pub(super) column: Rect,
    /// Wider than high: the text stands beside all the rest, as there is no
    /// room for it below.
    beside: Option<Rect>,
}

impl Layout {
    /// `text`: there is one, under or beside the rest.
    pub(super) fn new(screen: Rect, text: bool, t: &Theme) -> Self {
        let page = screen.inset_xy(t.sizes.margin_page, 0);
        let (w, h) = cover_size(t);
        let cover = Rect::new(page.x, screen.y + t.mm(TOP_MM), w as i32, h as i32);
        let w = page.w * TEXT_BESIDE / 100;
        let beside = (is_low(screen) && text).then_some(Rect { x: page.right() - w, w, ..cover });
        let x = cover.right() + t.mm(SIDE_GAP_MM);
        let right = beside.map_or(page.right(), |text| text.x - t.mm(SIDE_GAP_MM));
        Self { screen, cover, column: Rect { x, w: right - x, ..cover }, beside }
    }

    /// Where the text goes when the words beside the cover end at `end` and
    /// the page at `bottom`. Draws the line over it.
    pub(super) fn text(&self, cx: &mut DrawCx, end: i32, bottom: i32) -> Rect {
        let t = cx.theme;
        let top = self.beside.unwrap_or_else(|| {
            let page = self.screen.inset_xy(t.sizes.margin_page, 0);
            let y = (self.cover.bottom() + t.mm(LINE_TOP_MM)).max(end + t.mm(LINE_LEAST_MM));
            draw_divider(cx, Rect { y, ..page });
            Rect { y: y + t.sizes.divider + t.mm(TEXT_TOP_MM), ..page }
        });
        Rect { h: (bottom - t.mm(TEXT_BOTTOM_MM) - top.y).max(1), ..top }
    }

    /// The most lines the title and the author have.
    fn most_lines(&self) -> [i32; 2] {
        if is_low(self.screen) { [2, 1] } else { [3, 2] }
    }

    /// Whether all of the title and of the author show beside the cover.
    pub(super) fn has_room(&self, text: &mut TextRenderer, title: &str, authors: &str, t: &Theme) -> [bool; 2] {
        let [title_lines, author_lines] = self.most_lines();
        let mut fits = |words: &str, style: LineStyle, most: i32| {
            text.line_starts(words, style.style, self.column.w).len() as i32 <= most
        };
        [fits(title, t.text.book_title, title_lines), fits(authors, t.text.author, author_lines)]
    }

    /// The title and the author beside the cover; where what is known about
    /// the book starts.
    pub(super) fn draw_names(&self, cx: &mut DrawCx, title: &str, authors: &str) -> i32 {
        let t = cx.theme;
        let [title_lines, author_lines] = self.most_lines();
        let style = t.text.book_title;
        let y = self.column.y - t.mm(1.0);
        let rect = Rect { y, h: lines_h(cx.text, title, style, self.column.w, title_lines), ..self.column };
        cx.lines(title, style, INK, rect);
        let mut y = rect.bottom();
        if !authors.is_empty() {
            let style = t.text.author;
            y += t.mm(ROW_GAP_MM);
            let rect = Rect { y, h: lines_h(cx.text, authors, style, self.column.w, author_lines), ..self.column };
            cx.lines(authors, style, INK_SOFT, rect);
            y = rect.bottom();
        }
        y + t.mm(ABOUT_TOP_MM)
    }

    /// The names and values from `y` beside the cover, each value on at most
    /// `most` lines; where what comes after them starts.
    pub(super) fn draw_about(&self, cx: &mut DrawCx, about: &[(String, String)], mut y: i32, most: i32) -> i32 {
        let t = cx.theme;
        let style = t.text.author;
        let columns = Columns::of(cx.text, about.iter().map(|(name, _)| name.as_str()), self.column.w, t);
        for (name, value) in about {
            let (left, right) = columns.split(Rect { y, h: style.line, ..self.column });
            cx.label(name, style, INK_SOFT, left, HAlign::Left);
            let rect = Rect { h: lines_h(cx.text, value, style, right.w, most), ..right };
            cx.lines(value, style, INK, rect);
            y = rect.bottom() + t.mm(ROW_GAP_MM);
        }
        if about.is_empty() { y } else { y + t.mm(ABOUT_TOP_MM) - t.mm(ROW_GAP_MM) }
    }

    /// Those of `about` whose value has room beside the cover on `most` lines,
    /// and those that go under the line.
    pub(super) fn part_about(
        &self,
        text: &mut TextRenderer,
        about: Vec<Fact>,
        most: usize,
        t: &Theme,
    ) -> [Vec<Fact>; 2] {
        let columns = Columns::of(text, about.iter().map(|(name, _)| name.as_str()), self.column.w, t);
        let w = columns.split(self.column).1.w;
        let (beside, below) =
            about.into_iter().partition(|(_, value)| text.line_starts(value, t.text.author.style, w).len() <= most);
        [beside, below]
    }
}

/// The size the cover is drawn in.
pub(super) fn cover_size(t: &Theme) -> (u32, u32) {
    (t.mm(COVER_W_MM).max(1) as u32, t.mm(COVER_H_MM).max(1) as u32)
}

/// The cover, or a card with the names for a book without one.
pub(super) fn draw_cover(cx: &mut DrawCx, cover: Option<&CoverImage>, title: &str, authors: &str, rect: Rect) {
    match cover {
        Some(cover) => cover.blit(cx.canvas, rect),
        None => draw_title_card(cx, title, authors, rect, None, false),
    }
    cx.canvas.stroke_rounded_rect(rect, 0.0, cover_outline(cx.theme) as f32, INK);
}

fn is_low(screen: Rect) -> bool {
    screen.w > screen.h
}

/// How high `words` are on at most `most` lines.
pub(super) fn lines_h(text: &mut TextRenderer, words: &str, style: LineStyle, width: i32, most: i32) -> i32 {
    (text.line_starts(words, style.style, width).len() as i32).clamp(1, most) * style.line
}

/// A text about a book, set as prose: room between paragraphs, none after a
/// line break. `html` can be plain text too.
pub(super) fn prose(html: &str, t: &Theme, l10n: L10n) -> Vec<StyledBlock> {
    let html = synopsis_html(html.trim()).replace("</p>", "</p><br>").replace("</P>", "</P><br>");
    let spaced = |block| match block {
        StyledBlock::Gap(_) => StyledBlock::Gap(t.mm(TEXT_GAP_MM) as f32),
        StyledBlock::Paragraph(paragraph) => {
            StyledBlock::Paragraph(StyledParagraph { line: Some(t.mm(TEXT_LINE_MM) as f32), ..paragraph })
        }
        rule => rule,
    };
    styled_blocks(&crate::dictionary::html_blocks(&html), t, l10n).map(spaced).collect()
}

/// A synopsis as HTML for the styled text reader. Plain text (no tags) keeps
/// its paragraphs, which HTML would run together: blank lines part
/// paragraphs, single newlines break lines.
pub(crate) fn synopsis_html(text: &str) -> String {
    let markup = text
        .match_indices('<')
        .any(|(i, _)| text[i + 1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!'));
    if markup {
        return text.to_owned();
    }
    let escaped = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace("\r\n", "\n");
    let mut html = String::with_capacity(escaped.len() + 64);
    let mut paragraph = Vec::new();
    for line in escaped.lines().map(str::trim).chain([""]) {
        if line.is_empty() {
            if !paragraph.is_empty() {
                html.push_str(&format!("<p>{}</p>", paragraph.join("<br>")));
                paragraph.clear();
            }
        } else {
            paragraph.push(line);
        }
    }
    html
}

/// What something about the book is called, and what it is.
pub(super) type Fact = (String, String);

/// The column of the names and that of the values.
#[derive(Clone, Copy, Debug, Default)]
struct Columns {
    name_w: i32,
    gap: i32,
}

impl Columns {
    fn of<'a>(text: &mut TextRenderer, names: impl Iterator<Item = &'a str>, w: i32, t: &Theme) -> Self {
        let widest = names.map(|name| text.width(name, t.text.author.style).ceil() as i32 + 1).max();
        let name_w = widest.unwrap_or(0).max(t.mm(ABOUT_NAME_W_MM)).min(w * NAMES_MOST / 100);
        Self { name_w, gap: t.mm(ABOUT_GAP_MM) }
    }

    fn split(self, row: Rect) -> (Rect, Rect) {
        let (left, right) = row.split_left(self.name_w);
        (left, Rect { x: right.x + self.gap, w: right.w - self.gap, ..right })
    }
}

/// A line of `Facts`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Line {
    Heading(String),
    /// A line of a name and one of its value.
    Value(String, String),
}

/// Lines, each with the room above it.
type Page = Vec<(i32, Line)>;

/// What is known about a book under the line of its page: names and values,
/// a group of them under a heading, all of it however long, in pages.
#[derive(Default)]
pub(super) struct Facts {
    /// Each group with its heading, empty for none.
    groups: Vec<(String, Vec<Fact>)>,
    columns: Columns,
    /// The place it is laid out for, and its pages there.
    laid_out: Option<(Rect, Vec<Page>)>,
}

impl Facts {
    pub(super) fn new(groups: Vec<(String, Vec<Fact>)>) -> Self {
        Self { groups, ..Self::default() }
    }

    /// Lays it out in `area`, which holds the page buttons too if it takes
    /// more than one page. The place of those, and how many pages there are.
    pub(super) fn lay_out(&mut self, text: &mut TextRenderer, area: Rect, t: &Theme) -> (Rect, usize) {
        let turns = Rect { y: area.bottom() - t.target, h: t.target, ..area };
        if self.laid_out.as_ref().is_none_or(|(placed, _)| *placed != area) {
            let names = self.groups.iter().flat_map(|(_, facts)| facts).map(|(name, _)| name.as_str());
            self.columns = Columns::of(text, names, area.w, t);
            let lines = self.lines(text, area.w, t);
            let mut pages = paged(&lines, area.h, t);
            if pages.len() > 1 {
                pages = paged(&lines, turns.y - t.mm(TURNS_TOP_MM) - area.y, t);
            }
            self.laid_out = Some((area, pages));
        }
        (turns, self.laid_out.as_ref().map_or(1, |(_, pages)| pages.len().max(1)))
    }

    fn lines(&self, text: &mut TextRenderer, w: i32, t: &Theme) -> Page {
        let (name_w, value_w) = self.columns.split(Rect::new(0, 0, w, 1));
        // On a narrow screen a long name takes lines of its own too.
        let mut wrapped = |words: &str, w: i32| -> Vec<String> {
            let starts = text.line_starts(words, t.text.author.style, w);
            let ends = starts.iter().skip(1).copied().chain([words.len()]);
            starts.iter().zip(ends).map(|(&start, end)| words[start..end].trim().to_owned()).collect()
        };
        let mut lines = Vec::new();
        for (heading, facts) in &self.groups {
            if !heading.is_empty() {
                lines.push((t.mm(HEADING_TOP_MM), Line::Heading(heading.clone())));
            }
            for (name, value) in facts {
                let (mut names, mut values) = (wrapped(name, name_w.w), wrapped(value, value_w.w));
                let count = names.len().max(values.len());
                names.resize_with(count, String::new);
                values.resize_with(count, String::new);
                for (i, (name, value)) in names.into_iter().zip(values).enumerate() {
                    lines.push((if i == 0 { t.mm(ROW_GAP_MM) } else { 0 }, Line::Value(name, value)));
                }
            }
        }
        lines
    }

    pub(super) fn draw(&self, cx: &mut DrawCx, page: usize) {
        let Some((area, pages)) = &self.laid_out else { return };
        let t = cx.theme;
        let mut y = area.y;
        for (i, (gap, line)) in pages.get(page).into_iter().flatten().enumerate() {
            y += if i == 0 { 0 } else { *gap };
            let rect = Rect { y, h: line_h(line, t), ..*area };
            match line {
                Line::Heading(heading) => cx.label(heading, t.text.row_title, INK, rect, HAlign::Left),
                Line::Value(name, value) => {
                    let (left, right) = self.columns.split(rect);
                    cx.label(name, t.text.author, INK_SOFT, left, HAlign::Left);
                    cx.label(value, t.text.author, INK, right, HAlign::Left);
                }
            }
            y = rect.bottom();
        }
    }
}

fn line_h(line: &Line, t: &Theme) -> i32 {
    match line {
        Line::Heading(_) => t.text.row_title.line,
        Line::Value(..) => t.text.author.line,
    }
}

/// `lines` on pages `h` high. A heading isn't left alone at the end of one.
fn paged(lines: &[(i32, Line)], h: i32, t: &Theme) -> Vec<Page> {
    let mut pages: Vec<Page> = Vec::new();
    let mut left = 0;
    for (i, (gap, line)) in lines.iter().enumerate() {
        let next = lines.get(i + 1).filter(|_| matches!(line, Line::Heading(_)));
        let needed = line_h(line, t) + next.map_or(0, |(gap, next)| gap + line_h(next, t));
        if pages.is_empty() || gap + needed > left {
            pages.push(Vec::new());
            left = h;
        } else {
            left -= gap;
        }
        left -= line_h(line, t);
        pages.last_mut().expect("just added").push((*gap, line.clone()));
    }
    pages
}

#[cfg(test)]
impl Layout {
    /// The room of each name beside the cover, and what it needs.
    pub(super) fn name_fits(&self, text: &mut TextRenderer, names: &[String], t: &Theme) -> Vec<(Rect, i32)> {
        let columns = Columns::of(text, names.iter().map(String::as_str), self.column.w, t);
        let room = columns.split(self.column).0;
        names.iter().map(|name| (room, text.width(name, t.text.author.style).ceil() as i32)).collect()
    }
}

#[cfg(test)]
impl Facts {
    /// The headings and the lines of values on `page`, and where it ends.
    pub(super) fn shown(&self, page: usize, t: &Theme) -> (Vec<String>, i32) {
        let (area, pages) = self.laid_out.as_ref().expect("laid out");
        let mut y = area.y;
        let mut shown = Vec::new();
        for (i, (gap, line)) in pages[page].iter().enumerate() {
            y += line_h(line, t) + if i == 0 { 0 } else { *gap };
            shown.push(match line {
                Line::Heading(heading) => heading.clone(),
                Line::Value(_, value) => value.clone(),
            });
        }
        (shown, y)
    }
}
