//! The list of results: lines of the book under the names of their chapters,
//! up to three each, with the page number at the right.
//!
//! Results arrive in parts and a book can have hundreds, so each one's lines
//! are counted once, when it is new, and its place never changes after that.
//! Only the ones on the page are laid out to be drawn.

use super::Session;
use super::snippet::{Piece, Room, snippet_lines};
use crate::document::{PageNumbering, SearchHit, TocEntry};
use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, TextRenderer, TextStyle, Weight};
use crate::platform::RefreshMode;
use crate::reader;
use crate::screens::book_page::mirrored;
use crate::screens::reader::grouped::{Pages, number_column};
use crate::ui::theme::{INK, INK_FILL, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::DrawCx;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

const LINES: usize = 3;
/// Above and below a result's lines.
const PAD_MM: f32 = 1.5;
/// Beside the match, in its black fill.
const MATCH_PAD_MM: f32 = 0.5;

/// A result's text: the book's own font for passages, in closer lines than
/// Notes has.
fn passage(t: &Theme) -> LineStyle {
    LineStyle { line: t.pt(13.0) as i32, ..t.text.quote }
}

/// What the rows depend on besides the results.
#[derive(Clone)]
struct Of {
    /// The search the results are of.
    request: u64,
    toc: Arc<[TocEntry]>,
    width: i32,
}

/// The lines a result takes, and what they are the lines of. A search that
/// runs again, after a new layout of the book, finds the same text.
struct Counted {
    text: u64,
    lines: i32,
}

impl Counted {
    fn text_of(hit: &SearchHit) -> u64 {
        let mut hasher = DefaultHasher::new();
        (&hit.before, &hit.matched, &hit.after).hash(&mut hasher);
        hasher.finish()
    }
}

struct Row {
    /// The contents entry it is under; None before the first.
    chapter: Option<usize>,
    lines: i32,
}

#[derive(Default)]
pub(super) struct Results {
    of: Option<Of>,
    rows: Vec<Row>,
    /// By result, for the same width. Outlives the rows.
    counted: Vec<Counted>,
    pages: Option<Pages>,
    /// The list's (`Shell::columns`).
    columns: Vec<Rect>,
    /// The book is right-to-left.
    rtl: bool,
}

impl Results {
    pub fn set_rtl(&mut self, rtl: bool) {
        if rtl != self.rtl {
            *self = Self { rtl, ..Self::default() };
        }
    }

    /// Lays out the results that are new, or all of them when they are of
    /// another search or go in other `columns`.
    pub fn sync(
        &mut self,
        session: &Session,
        toc: &Arc<[TocEntry]>,
        columns: Vec<Rect>,
        text: &mut TextRenderer,
        t: &Theme,
    ) {
        let room = self.room(columns[0].w, text, t);
        let same = |of: &Of| of.request == session.next_id && Arc::ptr_eq(&of.toc, toc) && of.width == room.width;
        if !self.of.as_ref().is_some_and(same) || session.hits.len() < self.rows.len() {
            if self.of.as_ref().is_some_and(|of| of.width != room.width) {
                self.counted.clear();
            }
            self.of = Some(Of { request: session.next_id, toc: Arc::clone(toc), width: room.width });
            (self.rows, self.pages) = (Vec::new(), None);
        }
        if self.columns != columns {
            (self.pages, self.columns) = (None, columns);
        }
        for hit in &session.hits[self.rows.len()..] {
            let lines = self.count(self.rows.len(), hit, &room, text, t);
            self.rows.push(Row { chapter: reader::chapter(toc, hit.page), lines });
        }
        let pages = self.pages.get_or_insert_with(|| Pages::new(self.columns.clone(), t));
        for i in pages.rows()..self.rows.len() {
            let starts = i == 0 || self.rows[i - 1].chapter != self.rows[i].chapter;
            pages.push(starts, self.rows[i].lines * passage(t).line + 2 * t.mm(PAD_MM));
        }
    }

    /// The lines of result `i`: laying one out is the slow part.
    fn count(&mut self, i: usize, hit: &SearchHit, room: &Room, text: &mut TextRenderer, t: &Theme) -> i32 {
        let of = Counted::text_of(hit);
        if let Some(known) = self.counted.get(i).filter(|known| known.text == of) {
            return known.lines;
        }
        let lines = lay_out(hit, room, text, t).len().max(1) as i32;
        self.counted.truncate(i);
        self.counted.push(Counted { text: of, lines });
        lines
    }

    /// The room for a result's text in a column `w` wide.
    fn room(&self, w: i32, text: &mut TextRenderer, t: &Theme) -> Room {
        let (number, gap) = number_column(t);
        let style = passage(t).style;
        let space = (text.width("x x", style) - text.width("xx", style)).round().max(1.0) as i32;
        let width = w - 2 * t.sizes.margin_page - number - gap;
        Room { width, lines: LINES, space, pad: t.mm(MATCH_PAD_MM), rtl: self.rtl }
    }

    pub fn rtl(&self) -> bool {
        self.rtl
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    pub fn pages(&self) -> usize {
        self.pages.as_ref().map_or(1, Pages::count)
    }
    pub fn page_of(&self, hit: usize) -> usize {
        self.pages.as_ref().map_or(0, |pages| pages.page_of(hit))
    }
    /// The first result on `page`.
    pub fn first(&self, page: usize) -> Option<usize> {
        self.pages.as_ref()?.first(page)
    }
    pub fn at(&self, page: usize, p: Point) -> Option<usize> {
        self.pages.as_ref()?.row_at(page, p)
    }
    /// Where a result is, when it is on `page`.
    pub fn rect(&self, page: usize, hit: usize) -> Option<Rect> {
        self.pages.as_ref()?.row_rect(page, hit)
    }

    /// The results of `page`. `numbers`: None while a new layout of the book
    /// is on its way, which moves its pages.
    pub fn draw(
        &self,
        cx: &mut DrawCx,
        session: &Session,
        page: usize,
        pressed: Option<usize>,
        numbers: Option<PageNumbering<'_>>,
    ) {
        let (Some(pages), Some(of)) = (&self.pages, &self.of) else { return };
        let t = cx.theme;
        let room = self.room(self.columns[0].w, cx.text, t);
        for spot in pages.spots(page) {
            let Some(hit) = session.hits.get(spot.row) else { return };
            let rect = pages.rect(spot);
            if spot.head.is_some() {
                let chapter = self.rows[spot.row].chapter.map(|i| reader::chapter_name(&of.toc, i).full());
                let chapter = chapter.unwrap_or_else(|| cx.l10n.t("reader-book-fallback"));
                pages.draw_head(cx, spot, &chapter, self.rtl);
            }
            let pressed = pressed == Some(spot.row);
            if pressed {
                let fill = rect.inset_xy(t.mm(1.85), t.mm(0.35));
                cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, INK_FILL);
                cx.hint(fill, RefreshMode::Fast);
            }
            let lines = lay_out(hit, &room, cx.text, t);
            // Text that starts at the right has its number at the left.
            let rtl = self.rtl || lines.iter().flatten().all(|p| crate::gfx::starts_rtl(&p.text));
            let place = |r: Rect| mirrored(r, rect, rtl);
            let inner = rect.inset_xy(t.sizes.margin_page, t.mm(PAD_MM));
            let (number, gap) = number_column(t);
            let (ink, soft) = if pressed { (PAPER, PAPER) } else { (INK, INK_SOFT) };
            if let Some(label) = numbers.as_ref().and_then(|n| n.point_label(hit.page, hit.offset)) {
                // A long number of the publisher's goes on into the gap.
                let w = number + gap / 2;
                let at = Rect::new(inner.right() - w, inner.y, w, passage(t).line);
                let align = if rtl { HAlign::Left } else { HAlign::Right };
                cx.label(&label, t.text.author, soft, place(at), align);
            }
            if session.current == Some(spot.row) && !pressed {
                // The one opened last.
                let mark = Rect::new(inner.x - t.mm(2.5), inner.y, t.mm(0.8), inner.h);
                cx.fill(place(mark), INK);
            }
            draw_lines(cx, &lines, place(Rect { w: room.width, ..inner }), ink, !pressed);
        }
    }
}

/// The styles of the text and the match in it.
fn styles(t: &Theme) -> [TextStyle; 2] {
    let regular = passage(t).style;
    [regular, regular.weight(Weight::SemiBold)]
}

fn lay_out(hit: &SearchHit, room: &Room, text: &mut TextRenderer, t: &Theme) -> Vec<Vec<Piece>> {
    let styles = styles(t);
    let mut measure = |words: &str, matched: bool| -> Vec<i32> {
        text.word_widths(words, styles[matched as usize]).into_iter().map(|w| w.ceil() as i32).collect()
    };
    snippet_lines(hit, room, &mut measure)
}

/// `invert`: the match is white on black. In a pressed row all is.
fn draw_lines(cx: &mut DrawCx, lines: &[Vec<Piece>], area: Rect, ink: u8, invert: bool) {
    let t = cx.theme;
    let (style, [_, bold]) = (passage(t), styles(t));
    let (pad, over) = (t.mm(MATCH_PAD_MM), t.mm(0.15));
    for (n, line) in lines.iter().enumerate() {
        let y = area.y + n as i32 * style.line;
        // The words of a phrase are in one fill. It goes under them all, so it
        // covers none.
        for phrase in line.chunk_by(|a, b| a.matched && b.matched).filter(|p| invert && p[0].matched) {
            let (first, last) = (&phrase[0], &phrase[phrase.len() - 1]);
            let (x, right) = (first.x - pad, last.x + last.w + pad);
            let fill = Rect::new(area.x + x, y - over, right - x, style.line + 2 * over);
            cx.canvas.fill_rounded_rect(fill, t.mm(0.35) as f32, INK);
        }
        for piece in line {
            let at = Rect::new(area.x + piece.x, y, piece.w + pad, style.line);
            let (style, ink) = match piece.matched {
                true => (LineStyle { style: bold, ..style }, if invert { PAPER } else { ink }),
                false => (style, ink),
            };
            cx.label(&piece.text, style, ink, at, HAlign::Left);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::hit;
    use super::*;

    /// Laying out hundreds of results takes seconds on a Kindle, so a search
    /// that runs again doesn't do it for the ones with the same text.
    #[test]
    fn a_search_that_runs_again_counts_only_the_lines_of_new_text() {
        let (t, mut text) = (Theme::for_dpi(150), TextRenderer::new());
        let toc: Arc<[TocEntry]> = Arc::from([]);
        let mut session = Session { hits: vec![hit("a ", "Ada", " b"), hit("c ", "Ada", " d")], ..Session::default() };
        let mut results = Results::default();
        let mut sync = |results: &mut Results, session: &Session, w| {
            results.sync(session, &toc, vec![Rect::new(0, 0, w, 700)], &mut text, &t);
            results.rows.iter().map(|row| row.lines).collect::<Vec<_>>()
        };
        assert_eq!(sync(&mut results, &session, 600), [1, 1]);
        results.counted.iter_mut().for_each(|known| known.lines = 3);
        session.next_id += 1;
        let all = std::mem::take(&mut session.hits);
        assert!(sync(&mut results, &session, 600).is_empty());
        session.hits = all;
        assert_eq!(sync(&mut results, &session, 600), [3, 3]);
        session.next_id += 1;
        session.hits[1].after = " e".into();
        assert_eq!(sync(&mut results, &session, 600), [3, 1]);
        assert_eq!(sync(&mut results, &session, 500), [1, 1], "of another width");
    }
}
