//! The rows of Notes: entries in reading order under the names of their
//! chapters, cut into pages. Entries have different heights, so the pages
//! depend on the text: `Layout::new` works them out once, and drawing only
//! reads them. A quotation shows as in the book: filled, underlined or struck
//! out, line by line.

use super::*;
use crate::{
    gfx::{TextRenderer, Wrapped, starts_rtl},
    screens::book_page::{draw_ring, mirrored},
    ui::theme::{INK, INK_SOFT, LINE, LineStyle},
};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    rc::Rc,
};

const QUOTE_LINES: usize = 3;
const NOTE_LINES: usize = 2;

/// An entry as the list shows it.
#[derive(Clone, Debug)]
pub(in crate::screens::reader) struct Row {
    /// The saved entry's index.
    pub index: usize,
    pub kind: Kind,
    pub style: Style,
    pub color: Color,
    pub chapter: String,
    /// The quotation, or the first words of a bookmarked page, on one line.
    pub quote: String,
    pub note: Option<String>,
    /// Its page in this layout, and the number that shows; None while it is
    /// being located, and for an entry the book no longer has.
    pub page: Option<usize>,
    pub label: Option<String>,
    /// The page was looked for: without one the entry is unresolved.
    pub known: bool,
}

/// A row's text cut into lines, with their widths.
pub(super) struct Lines {
    pub quote: Wrapped,
    widths: Vec<i32>,
    pub note: Option<Wrapped>,
}

/// The lines of rows wrapped before, by their text and width: a page number
/// that arrives doesn't wrap the list again.
#[derive(Default)]
pub(super) struct LineCache(HashMap<u64, Rc<Lines>>);

impl LineCache {
    fn lines(&mut self, row: &Row, width: i32, text: &mut TextRenderer, t: &Theme) -> Rc<Lines> {
        let mut key = DefaultHasher::new();
        (width, row.kind == Kind::Bookmark, &row.quote, &row.note).hash(&mut key);
        let entry = self.0.entry(key.finish());
        Rc::clone(entry.or_insert_with(|| {
            let sizes = Sizes::of(t);
            let max = if row.kind == Kind::Bookmark { 1 } else { QUOTE_LINES };
            let style = t.text.quote.style;
            let quote = text.wrap(&row.quote, style, width - sizes.ribbon(row.kind), max);
            let widths = quote.lines.iter().map(|l| text.width(&l.text, style).ceil() as i32).collect();
            let room = width - sizes.pencil - sizes.pencil_gap;
            let note = row.note.as_ref().map(|note| text.wrap(note, t.text.author.style, room, NOTE_LINES));
            Rc::new(Lines { quote, widths, note })
        }))
    }
}

struct Sizes {
    /// Above and below an entry's text.
    pad: i32,
    number: i32,
    number_gap: i32,
    note_gap: i32,
    pencil: i32,
    pencil_gap: i32,
    ribbon: i32,
    ribbon_gap: i32,
    heads: Heads,
}

/// The heights of a chapter's name, with the space around it: at the top of a
/// page, and under the entries of another chapter.
#[derive(Clone, Copy, Debug)]
struct Heads {
    top: i32,
    later: i32,
    /// From the top of either to the name.
    top_pad: i32,
    later_pad: i32,
}

impl Sizes {
    fn of(t: &Theme) -> Self {
        let line = t.text.bar_title.line;
        let (small, big) = (t.mm(0.35), t.mm(1.85));
        let later_pad = t.sizes.gap + t.sizes.divider + big;
        Self {
            pad: big,
            number: t.mm(8.1),
            number_gap: t.mm(1.7),
            note_gap: t.mm(0.85),
            pencil: t.mm(2.9),
            pencil_gap: t.mm(1.2),
            ribbon: t.sizes.icon_small,
            ribbon_gap: t.mm(1.7),
            heads: Heads {
                top: 2 * small + line + small,
                later: later_pad + line + small,
                top_pad: 2 * small,
                later_pad,
            },
        }
    }
    /// The room a bookmark's ribbon takes from its line.
    fn ribbon(&self, kind: Kind) -> i32 {
        if kind == Kind::Bookmark { self.ribbon + self.ribbon_gap } else { 0 }
    }
}

/// Where a row is on its page, from the top of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    pub row: usize,
    y: i32,
    h: i32,
    /// The top of its chapter's name, on the first row under it.
    head: Option<i32>,
}

/// Shares rows, each `(it starts a chapter, its height)`, over pages `room`
/// high. A row is never split, and never parted from the name above it. The
/// name is there again on every page.
fn paginate(rows: &[(bool, i32)], heads: Heads, room: i32) -> Vec<Vec<Spot>> {
    let mut pages: Vec<Vec<Spot>> = vec![Vec::new()];
    let mut y = 0;
    for (row, &(starts, h)) in rows.iter().enumerate() {
        let head = if starts { heads.later } else { 0 };
        let mut page = pages.last_mut().expect("one page");
        if !page.is_empty() && y + head + h > room {
            pages.push(Vec::new());
            page = pages.last_mut().expect("one page");
            y = 0;
        }
        let first = page.is_empty();
        let head = if first { heads.top } else { head };
        page.push(Spot { row, y: y + head, h, head: (first || starts).then_some(y) });
        y += head + h;
    }
    pages
}

pub(super) struct Layout {
    area: Rect,
    pages: Vec<Vec<Spot>>,
    lines: Vec<Rc<Lines>>,
    screen_w: i32,
    rtl: bool,
}

impl Layout {
    /// `area` is the list's, the full width of the screen.
    pub fn new(rows: &[Row], area: Rect, rtl: bool, cache: &mut LineCache, text: &mut TextRenderer, t: &Theme) -> Self {
        let s = Sizes::of(t);
        let width = area.w - 2 * t.sizes.margin_page - s.number - s.number_gap;
        let lines: Vec<_> = rows.iter().map(|row| cache.lines(row, width, text, t)).collect();
        let heights: Vec<(bool, i32)> = rows
            .iter()
            .zip(&lines)
            .enumerate()
            .map(|(i, (row, lines))| {
                let quote = lines.quote.lines.len().max(1) as i32 * t.text.quote.line;
                let note = |n: &Wrapped| s.note_gap + n.lines.len() as i32 * t.text.author.line;
                let starts = i == 0 || rows[i - 1].chapter != row.chapter;
                (starts, 2 * s.pad + quote + lines.note.as_ref().map_or(0, note))
            })
            .collect();
        Self { area, pages: paginate(&heights, s.heads, area.h), lines, screen_w: area.right(), rtl }
    }

    pub fn pages(&self) -> usize {
        self.pages.len()
    }
    pub fn page_of(&self, row: usize) -> usize {
        self.pages.partition_point(|page| page.last().is_some_and(|spot| spot.row < row)).min(self.pages.len() - 1)
    }
    /// The first row on `page`.
    pub fn first(&self, page: usize) -> Option<usize> {
        Some(self.pages.get(page)?.first()?.row)
    }
    pub fn lines(&self, row: usize) -> &Lines {
        &self.lines[row]
    }

    fn rect(&self, spot: &Spot) -> Rect {
        Rect::new(self.area.x, self.area.y + spot.y, self.area.w, spot.h)
    }
    /// The row at `p` on `page`.
    pub fn row_at(&self, page: usize, p: crate::geom::Point) -> Option<usize> {
        self.pages.get(page)?.iter().find(|spot| self.rect(spot).contains(p)).map(|spot| spot.row)
    }
    /// Where `row` is, when it is on `page`.
    pub fn row_rect(&self, page: usize, row: usize) -> Option<Rect> {
        self.pages.get(page)?.iter().find(|spot| spot.row == row).map(|spot| self.rect(spot))
    }

    /// The rows of `page`, with a ring around the one `picked`.
    pub fn draw(&self, cx: &mut DrawCx, rows: &[Row], page: usize, picked: Option<usize>) {
        let t = cx.theme;
        let heads = Sizes::of(t).heads;
        for spot in self.pages.get(page).into_iter().flatten() {
            let row = &rows[spot.row];
            let rect = self.rect(spot);
            if let Some(head) = spot.head {
                let line = Rect { y: self.area.y + head, ..self.area.inset_xy(t.sizes.margin_page, 0) };
                let pad = if head == 0 { heads.top_pad } else { heads.later_pad };
                if head > 0 {
                    cx.fill(Rect { y: line.y + t.sizes.gap, h: t.sizes.divider, ..line }, LINE);
                }
                let style = t.text.bar_title;
                let align = if self.rtl || starts_rtl(&row.chapter) { HAlign::Right } else { HAlign::Left };
                cx.label(&row.chapter, style, INK, Rect { y: line.y + pad, h: style.line, ..line }, align);
            }
            self.draw_row(cx, row, &self.lines[spot.row], rect);
            if picked == Some(spot.row) {
                draw_ring(cx, rect.inset_xy(t.mm(1.85), t.mm(0.5)));
            }
        }
    }

    fn draw_row(&self, cx: &mut DrawCx, row: &Row, lines: &Lines, rect: Rect) {
        let t = cx.theme;
        let s = Sizes::of(t);
        let rtl = self.rtl || starts_rtl(&row.quote);
        let place = |r: Rect| mirrored(r, self.screen_w, rtl);
        let inner = rect.inset_xy(t.sizes.margin_page, s.pad);
        let style = t.text.quote;
        let (number, rest) = inner.split_right(s.number);
        if let Some(label) = &row.label {
            // A long number of the publisher's goes on into the gap.
            let number = Rect { x: number.x - s.number_gap / 2, w: number.w + s.number_gap / 2, ..number };
            let align = if rtl { HAlign::Left } else { HAlign::Right };
            cx.label(label, t.text.author, INK_SOFT, place(Rect { h: style.line, ..number }), align);
        }
        let text = Rect { w: rest.w - s.number_gap, ..rest };
        let mut line = Rect { h: style.line, ..text };
        let ribbon = s.ribbon(row.kind);
        if ribbon > 0 {
            cx.icon(Icon::BookmarkFilled, place(Rect { w: s.ribbon, ..line }), s.ribbon, INK);
            line = Rect { x: line.x + ribbon, w: line.w - ribbon, ..line };
        }
        let ink = if row.kind == Kind::Bookmark { INK_SOFT } else { INK };
        for (wrapped, &w) in lines.quote.lines.iter().zip(&lines.widths) {
            let shown = place(line);
            if row.kind == Kind::Highlight {
                let x = if wrapped.rtl { shown.right() - w } else { shown.x };
                mark_line(cx, row, Rect { x, w: w.min(shown.w), ..shown }, style);
            }
            cx.label(&wrapped.text, style, ink, shown, wrapped.align());
            line.y += line.h;
        }
        let Some(note) = &lines.note else { return };
        let style = t.text.author;
        // The note keeps its own direction, with its pencil in front.
        let area = place(Rect { y: line.y + s.note_gap, h: style.line, ..text });
        let front = note.lines.first().is_some_and(|l| l.rtl);
        let beside = s.pencil + s.pencil_gap;
        let (pencil, mut line) = if front { area.split_right(s.pencil) } else { area.split_left(s.pencil) };
        line = Rect { x: if front { area.x } else { area.x + beside }, w: area.w - beside, ..line };
        cx.icon(Icon::Pencil, pencil, s.pencil, INK);
        for wrapped in &note.lines {
            cx.label(&wrapped.text, style, INK, line, wrapped.align());
            line.y += line.h;
        }
    }
}

/// The highlight behind, under or through one line of its text.
fn mark_line(cx: &mut DrawCx, row: &Row, line: Rect, style: LineStyle) {
    let t = cx.theme;
    let tint = row.color.tint();
    // The middle of the capitals, and from there the baseline.
    let size = style.style.size;
    let baseline = line.y + line.h / 2 + style.drop() + (size * 0.35).round() as i32;
    let thickness = t.mm(0.25).max(1);
    match row.style {
        Style::Highlight => cx.canvas.highlight_rect(Rect { h: line.h - 1, ..line }, tint),
        Style::Underline => {
            cx.canvas.mark_line(Rect { y: baseline + t.mm(0.68), h: thickness, ..line }, tint);
        }
        Style::Strikethrough => {
            let y = baseline - (size * 0.25).round() as i32 - thickness / 2;
            cx.canvas.mark_line(Rect { y, h: thickness, ..line }, tint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However the heights fall: every row once and in order, none over the
    /// end of a page, and each page starts with its chapter's name.
    #[test]
    fn no_entry_splits_over_two_pages() {
        let heads = Heads { top: 52, later: 84, top_pad: 8, later_pad: 36 };
        let heights = [102, 160, 218, 262, 316, 156];
        for (count, per_chapter, room) in [(200, 7, 1268), (64, 1, 1268), (40, 40, 700), (3, 2, 300), (0, 1, 1268)] {
            let rows: Vec<(bool, i32)> =
                (0..count).map(|i| (i % per_chapter == 0, heights[(i * 5 + i / 3) % heights.len()])).collect();
            let pages = paginate(&rows, heads, room);
            let shown: Vec<usize> = pages.iter().flatten().map(|s| s.row).collect();
            assert_eq!(shown, (0..count).collect::<Vec<_>>());
            for page in &pages {
                assert!(page.first().is_none_or(|s| s.head == Some(0)));
                for pair in page.windows(2) {
                    let top = pair[1].head.unwrap_or(pair[1].y);
                    assert_eq!(pair[0].y + pair[0].h, top, "no gap and no overlap");
                    assert_eq!(pair[1].head.is_some(), rows[pair[1].row].0);
                }
                // A row higher than the page has one to itself.
                assert!(page.len() == 1 || page.last().is_none_or(|s| s.y + s.h <= room));
            }
        }
    }
}
