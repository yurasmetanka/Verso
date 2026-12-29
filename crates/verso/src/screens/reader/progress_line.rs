//! The line on the page that shows how far the book is read: one piece per
//! chapter, the current one thicker, or one plain line without chapter marks
//! and in books without chapters.
//!
//! Every chapter has a piece here, unlike on the reading bar
//! (`ui::widgets::progress`), which joins short ones. A piece is as wide as
//! its part of the book, but never under `LEAST`: beside a short one the gaps
//! get narrower first, then its neighbours make room. With more chapters than
//! fit even so, the deepest contents level goes, and with no level left the
//! line is plain.

use std::ops::Range;

use crate::geom::Rect;
use crate::page_layout::LINE_MM;
use crate::reader::bars::BarData;
use crate::ui::theme::{INK, INK2, LINE, TRACK};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::progress::{Mark, starts};

/// The gap between pieces.
const GAP_MM: f32 = 0.5;
/// The narrowest piece and gap, in pixels.
const LEAST: i32 = 2;
const LEAST_GAP: i32 = 1;

/// A chapter on the line: its part of the book, and where that is drawn, from
/// the end reading starts at.
#[derive(Clone, Debug, PartialEq)]
struct Piece {
    book: Range<f32>,
    x: Range<i32>,
}

/// The pieces for `marks` on a line `width` wide with `gap` between them where
/// there is room for it. None for a plain line.
fn pieces(marks: &[Mark], width: i32, gap: i32) -> Option<Vec<Piece>> {
    let mut levels: Vec<usize> = marks.iter().map(|m| m.level).collect();
    levels.sort_unstable();
    levels.dedup();
    levels.iter().rev().find_map(|&deepest| {
        let starts: Vec<f32> = starts(marks.iter().filter(|m| m.level <= deepest)).iter().map(|m| m.at).collect();
        let fit = starts.len() as i32 * (LEAST + LEAST_GAP) - LEAST_GAP <= width;
        (fit && starts.len() > 1).then(|| placed(&starts, width, gap))
    })
}

/// A piece from each of `starts` to the next. They must fit.
fn placed(starts: &[f32], width: i32, gap: i32) -> Vec<Piece> {
    let least = LEAST + LEAST_GAP;
    // The ends of the pieces' parts of the line, gaps included: at their true
    // places, then moved on, and back from the end, to leave each its least.
    let mut ends: Vec<i32> = starts[1..].iter().map(|at| (at * width as f32).round() as i32).collect();
    ends.push(width);
    let mut from = LEAST;
    for end in &mut ends {
        *end = (*end).max(from);
        from = *end + least;
    }
    let mut to = width;
    for end in ends.iter_mut().rev() {
        *end = (*end).min(to);
        to = *end - least;
    }
    let start = |i: usize| if i == 0 { 0 } else { ends[i - 1] };
    // Each side of a gap leaves its piece `LEAST`.
    let room = |i: usize| ends[i] - start(i) - LEAST;
    // The gap before piece `i`, half of it on each side of its start.
    let gap_before = |i: usize| match i {
        0 => 0,
        i if i == starts.len() => 0,
        i => gap.min(room(i - 1)).min(room(i)).max(LEAST_GAP),
    };
    (0..starts.len())
        .map(|i| {
            let (before, after) = (gap_before(i), gap_before(i + 1));
            let book = starts[i]..starts.get(i + 1).copied().unwrap_or(1.0);
            Piece { book, x: start(i) + before - before / 2..ends[i] - after / 2 }
        })
        .collect()
}

/// Draws the line in `rect`, its strip on the page: in pieces if `marks`, else
/// plain along the strip's edge towards the text. From the right if `rtl`.
pub(super) fn draw(cx: &mut DrawCx, rect: Rect, on_top_edge: bool, marks: bool, rtl: bool, data: &BarData) {
    let t = cx.theme;
    let computed;
    let marks = match data.chapter_starts {
        _ if !marks => &[][..],
        Some(marks) => marks,
        None => {
            computed = data.chapter_starts();
            &computed[..]
        }
    };
    let Some(pieces) = pieces(marks, rect.w, t.mm(GAP_MM)) else {
        let h = t.mm(LINE_MM).max(2);
        let y = if on_top_edge { rect.y } else { rect.bottom() - h };
        cx.fill(Rect::new(rect.x, y, rect.w, h), LINE);
        let read = (rect.w as f32 * data.fraction()).round() as i32;
        return cx.fill(Rect::new(if rtl { rect.right() - read } else { rect.x }, y, read, h), INK2);
    };
    let read = data.fraction();
    // Not by `read`, which is rounded: on a chapter's first page that may still
    // be in the one before.
    let chapter = if read < 1.0 { data.chapter_start() } else { read };
    let current = pieces.iter().rposition(|p| p.book.start <= chapter).unwrap_or(0);
    let thin = t.sizes.bar_line.min(rect.h);
    for (i, Piece { book, x }) in pieces.into_iter().enumerate() {
        let w = x.end - x.start;
        let share = match i.cmp(&current) {
            std::cmp::Ordering::Less => 1.0,
            std::cmp::Ordering::Equal => ((read - book.start) / (book.end - book.start)).clamp(0.0, 1.0),
            std::cmp::Ordering::Greater => 0.0,
        };
        let read = (w as f32 * share).round() as i32;
        let h = if i == current { rect.h } else { thin };
        let left = if rtl { rect.right() - x.end } else { rect.x + x.start };
        let piece = Rect::new(left, rect.y + (rect.h - h) / 2, w, h);
        let (dark, rest) = if rtl {
            (Rect { x: piece.right() - read, w: read, ..piece }, Rect { w: w - read, ..piece })
        } else {
            (Rect { w: read, ..piece }, Rect { x: piece.x + read, w: w - read, ..piece })
        };
        let mask = pill(w, h);
        for (part, gray) in [(dark, INK), (rest, TRACK)] {
            cx.canvas.blend_mask(piece.x, piece.y, w as u32, h as u32, &mask, gray, part);
        }
    }
}

/// The coverage of a `w` × `h` bar with round ends. A mask, so the read part
/// can end straight inside it.
fn pill(w: i32, h: i32) -> Vec<u8> {
    let r = w.min(h) as f32 / 2.0;
    // How far a pixel's middle is into the round part on its axis.
    let into = |i: i32, len: i32| {
        let at = i as f32 + 0.5;
        (r - at).max(at - (len as f32 - r)).max(0.0)
    };
    let cover = |x, y| ((r + 0.5 - into(x, w).hypot(into(y, h))).clamp(0.0, 1.0) * 255.0).round() as u8;
    (0..h).flat_map(|y| (0..w).map(move |x| cover(x, y))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Position, TocEntry};
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    use crate::ui::theme::{PAPER, Theme};

    const GAP: i32 = 6;

    fn marks(places: &[(f32, usize)]) -> Vec<Mark> {
        places.iter().map(|&(at, level)| Mark { at, level }).collect()
    }

    fn places(marks: &[Mark], width: i32) -> Vec<Range<i32>> {
        pieces(marks, width, GAP).unwrap_or_default().into_iter().map(|p| p.x).collect()
    }

    #[test]
    fn gaps_get_narrower_before_a_short_chapter_does() {
        let short = |at: f32| places(&marks(&[(0.5, 1), (at, 1)]), 1000);
        assert_eq!(short(0.511), [0..497, 503..508, 514..1000], "11 px: a piece of 5");
        assert_eq!(short(0.505), [0..499, 502..504, 507..1000], "5 px: gaps of 3");
        assert_eq!(short(0.503), [0..500, 501..503, 504..1000], "3 px: the least");
        // Under that, the next chapter gives way.
        assert_eq!(short(0.5001), [0..500, 501..503, 504..1000]);
        // At the ends too.
        assert_eq!(places(&marks(&[(0.0001, 1), (0.9999, 1)]), 1000), [0..2, 3..997, 998..1000]);
    }

    #[test]
    fn too_many_chapters_leave_their_parts_or_a_plain_line() {
        // 3 px for each piece with its gap, but for the last gap.
        let flat = |n: usize| marks(&(1..n).map(|i| (i as f32 / n as f32, 2)).collect::<Vec<_>>());
        assert_eq!(places(&flat(100), 299).len(), 100);
        assert_eq!(pieces(&flat(100), 298, GAP), None);
        let mut parts = flat(100);
        parts.extend(marks(&[(0.25, 1), (0.5, 1)]));
        assert_eq!(places(&parts, 298).len(), 3);
        assert_eq!(pieces(&[], 298, GAP), None, "no chapters");
    }

    /// Whatever the contents, every place a chapter starts at has a piece.
    #[tear_pbt::test]
    fn every_chapter_has_a_piece() {
        use tear_pbt::prelude::*;
        let inputs = r#gen::tuple((r#gen::vec(r#gen::i32_range(1..=9_999), 1..=150), r#gen::i32_range(460..=1200)));
        tear_pbt::property(inputs, |cx, (raw, width)| {
            let _ = cx;
            let all: Vec<_> = raw.iter().map(|&at| Mark { at: at as f32 / 10_000.0, level: 1 }).collect();
            let mut distinct = raw.clone();
            distinct.sort_unstable();
            distinct.dedup();
            let p = places(&all, width);
            prop_assert_eq!(p.len(), distinct.len() + 1);
            prop_assert_eq!((p[0].start, p[p.len() - 1].end), (0, width));
            prop_assert!(p.iter().all(|x| x.end - x.start >= LEAST), "{p:?}");
            prop_assert!(p.windows(2).all(|x| (LEAST_GAP..=GAP).contains(&(x[1].start - x[0].end))), "{p:?}");
        })
        .check();
    }

    /// The strip of a book with chapters at pages 5 and 10 of 20, drawn 400 px
    /// wide at 300 dpi: rows of pixels.
    fn strip(page: usize, progress: u32, rtl: bool) -> Vec<Vec<u8>> {
        let t = Theme::for_dpi(300);
        let (w, h) = (400, t.mm(crate::page_layout::PIECES_MM));
        let entry = |page| TocEntry { title: String::new(), level: 1, page, position: Position::default(), y: None };
        let toc = [entry(5), entry(10)];
        let data = BarData { toc: &toc, page, pages: 20, progress, ..BarData::default() };
        let mut canvas = Canvas::new(w, h as u32);
        canvas.fill(PAPER);
        let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
        let mut hints = vec![];
        let cx = &mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints);
        draw(cx, Rect::new(0, 0, w as i32, h), true, true, rtl, &data);
        canvas.gray_data().chunks(w as usize).map(<[u8]>::to_vec).collect()
    }

    #[test]
    fn what_is_read_is_dark_and_the_current_chapter_thicker() {
        let rows = strip(7, 3_750, false);
        let middle = &rows[rows.len() / 2];
        assert_eq!([50, 100, 120, 170, 200, 300].map(|x| middle[x]), [INK, PAPER, INK, TRACK, PAPER, TRACK]);
        // Only the current piece fills the strip.
        for row in [&rows[0], &rows[rows.len() - 1]] {
            assert_eq!([50, 120, 170, 300].map(|x| row[x]), [PAPER, INK, TRACK, PAPER]);
        }
        let mirrored: Vec<Vec<u8>> = rows.iter().map(|row| row.iter().rev().copied().collect()).collect();
        assert!(strip(7, 3_750, true) == mirrored, "right to left is the mirror image");
    }

    #[test]
    fn a_chapters_first_page_is_in_it_and_the_last_page_fills_the_line() {
        // The progress is rounded down, here to just before the chapter.
        let rows = strip(5, 2_499, false);
        assert_eq!([50, 150].map(|x| rows[0][x]), [PAPER, TRACK]);
        assert_eq!(rows[rows.len() / 2][50], INK, "the chapter before is read");
        let rows = strip(19, 9_500, false);
        assert_eq!([50, 150, 390].map(|x| rows[rows.len() / 2][x]), [INK; 3]);
        assert_eq!([150, 300].map(|x| rows[0][x]), [PAPER, INK]);
    }
}
