//! The rows of Notes: entries in reading order under the names of their
//! chapters, cut into pages (`grouped::Pages`). Entries have different heights,
//! so the pages depend on the text: `Layout::new` works them out once, and
//! drawing only reads them. A quotation shows as in the book: filled,
//! underlined or struck out, line by line.

use super::*;
use crate::ui::press::Look;
use crate::{
    gfx::{TextRenderer, Wrapped, starts_rtl},
    screens::book_page::{draw_ring, mirrored},
    screens::reader::grouped::{Pages, number_column},
    ui::theme::{INK, INK_SOFT, LineStyle},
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
}

impl Sizes {
    fn of(t: &Theme) -> Self {
        let (number, number_gap) = number_column(t);
        Self {
            pad: t.mm(1.85),
            number,
            number_gap,
            note_gap: t.mm(0.85),
            pencil: t.mm(2.9),
            pencil_gap: t.mm(1.2),
            ribbon: t.sizes.icon_small,
            ribbon_gap: t.mm(1.7),
        }
    }
    /// The room a bookmark's ribbon takes from its line.
    fn ribbon(&self, kind: Kind) -> i32 {
        if kind == Kind::Bookmark { self.ribbon + self.ribbon_gap } else { 0 }
    }
}

pub(super) struct Layout {
    pages: Pages,
    lines: Vec<Rc<Lines>>,
    rtl: bool,
}

impl Layout {
    /// `columns` are the list's (`Shell::columns`).
    pub fn new(
        rows: &[Row],
        columns: Vec<Rect>,
        rtl: bool,
        cache: &mut LineCache,
        text: &mut TextRenderer,
        t: &Theme,
    ) -> Self {
        let s = Sizes::of(t);
        let width = columns[0].w - 2 * t.sizes.margin_page - s.number - s.number_gap;
        let lines: Vec<_> = rows.iter().map(|row| cache.lines(row, width, text, t)).collect();
        let mut pages = Pages::new(columns, t);
        for (i, (row, lines)) in rows.iter().zip(&lines).enumerate() {
            let quote = lines.quote.lines.len().max(1) as i32 * t.text.quote.line;
            let note = |n: &Wrapped| s.note_gap + n.lines.len() as i32 * t.text.author.line;
            let starts = i == 0 || rows[i - 1].chapter != row.chapter;
            pages.push(starts, 2 * s.pad + quote + lines.note.as_ref().map_or(0, note));
        }
        Self { pages, lines, rtl }
    }

    pub fn pages(&self) -> usize {
        self.pages.count()
    }
    pub fn page_of(&self, row: usize) -> usize {
        self.pages.page_of(row)
    }
    /// The first row on `page`.
    pub fn first(&self, page: usize) -> Option<usize> {
        self.pages.first(page)
    }
    pub fn lines(&self, row: usize) -> &Lines {
        &self.lines[row]
    }
    /// The row at `p` on `page`.
    pub fn row_at(&self, page: usize, p: crate::geom::Point) -> Option<usize> {
        self.pages.row_at(page, p)
    }
    /// Where `row` is, when it is on `page`.
    pub fn row_rect(&self, page: usize, row: usize) -> Option<Rect> {
        self.pages.row_rect(page, row)
    }

    /// The rows of `page`, each after the name over it (`Pages::head_rect`).
    pub fn places(&self, page: usize) -> impl Iterator<Item = (Rect, Rect)> {
        self.pages.spots(page).iter().map(|spot| (self.pages.head_rect(spot), self.pages.rect(spot)))
    }

    /// The rows of `page`, with a ring around the one `picked`.
    pub fn draw(&self, cx: &mut DrawCx, rows: &[Row], page: usize, picked: Option<usize>) {
        let t = cx.theme;
        for spot in self.pages.spots(page) {
            let row = &rows[spot.row];
            let rect = self.pages.rect(spot);
            self.pages.draw_head(cx, spot, &row.chapter, self.rtl);
            self.draw_row(cx, row, &self.lines[spot.row], rect);
            cx.tap(rect, Look::Inverted, rect.inset_xy(t.mm(1.85), t.mm(0.5)), t.sizes.radius_tile);
            if picked == Some(spot.row) {
                draw_ring(cx, rect.inset_xy(t.mm(1.85), t.mm(0.5)));
            }
        }
    }

    fn draw_row(&self, cx: &mut DrawCx, row: &Row, lines: &Lines, rect: Rect) {
        let t = cx.theme;
        let s = Sizes::of(t);
        let rtl = self.rtl || starts_rtl(&row.quote);
        let place = |r: Rect| mirrored(r, rect, rtl);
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
