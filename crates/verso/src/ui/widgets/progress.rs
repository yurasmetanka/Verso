//! How far a book is read: a plain bar for rows and covers, and a bar with
//! one piece per chapter for the current book and the reading bar. The line on
//! the page itself has rules of its own (`screens::reader::progress_line`).
//!
//! `ChapterBar` decides the pieces and knows nothing of drawing them:
//!
//! - One piece per contents entry, as wide as its part of the book, with a gap
//!   between pieces. The first piece starts at the beginning of the book, even
//!   when the first entry comes later.
//! - Text that only leads up to a chapter (a cover, a part's title page) is no
//!   chapter: under 2 mm it joins the entry after it.
//! - No piece is narrower than 2 mm. When at most a quarter of them are, those
//!   join a neighbour.
//! - When more are, entries of the deepest contents level go, and the same
//!   rule is tried again: one piece per part of the book. With no level left
//!   the bar is plain, and the caller writes the count ("1,204 of 2,400").
//! - Without entries the bar is plain.
//!
//! Pieces keep their true places (each gives up half a gap on a side it
//! shares), so a position is at the same spot whatever the pieces.

use std::iter;
use std::ops::Range;

use crate::geom::Rect;
use crate::ui::theme::{INK, PAPER, TRACK, TRACK_ON_BAR, Theme};
use crate::ui::widget::DrawCx;

/// A contents entry on the bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    /// Where it starts, as a fraction of the book.
    pub at: f32,
    /// Its contents level, from 1: a part's is lower than its chapters'.
    pub level: usize,
}

/// What the pieces of a bar stand for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pieces {
    /// The book has no chapters.
    None,
    Chapters,
    /// Too many chapters: a piece per part.
    Parts,
    /// Too many chapters and no parts: one piece, and the count belongs in
    /// the text beside the bar.
    Count,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChapterBar {
    pub kind: Pieces,
    width: i32,
    /// From the left end of the bar, gaps left out. Never empty.
    pieces: Vec<Range<i32>>,
}

impl ChapterBar {
    /// The pieces of a bar `width` wide with `gap` between them, none
    /// narrower than `least` (unless the bar is).
    pub fn new(marks: &[Mark], width: i32, gap: i32, least: i32) -> Self {
        let width = width.max(0);
        let mut levels: Vec<usize> = marks.iter().map(|m| m.level).collect();
        levels.sort_unstable();
        levels.dedup();
        let whole = |kind| Self { kind, width, pieces: iter::once(0..width).collect() };
        let mut chapters = 0;
        for (tried, &deepest) in levels.iter().rev().enumerate() {
            let starts = starts(marks.iter().filter(|m| m.level <= deepest));
            chapters = chapters.max(starts.len() - 1);
            if let Some(pieces) = joined(&starts, width, gap, least) {
                // One part is no parts: the bar would say nothing.
                if tried > 0 && pieces.len() == 1 {
                    break;
                }
                let kind = if tried == 0 { Pieces::Chapters } else { Pieces::Parts };
                return Self { kind, width, pieces };
            }
        }
        whole(if chapters > 0 { Pieces::Count } else { Pieces::None })
    }

    /// A bar in one piece.
    pub fn plain(width: i32) -> Self {
        Self::new(&[], width, 0, 0)
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn pieces(&self) -> &[Range<i32>] {
        &self.pieces
    }

    /// `at`, a fraction of the book, as pixels from the left end.
    pub fn x_of(&self, at: f32) -> i32 {
        // NaN (nothing read of nothing) is the start.
        let at = if at > 0.0 { at.min(1.0) } else { 0.0 };
        (at * self.width as f32).round() as i32
    }

    /// The piece `x` is in. In a gap it is the one after, where a chapter
    /// starts, once past the middle.
    pub fn piece_at(&self, x: i32) -> usize {
        let after = |pair: &[Range<i32>]| x >= (pair[0].end + pair[1].start) / 2;
        self.pieces.windows(2).take_while(|pair| after(pair)).count()
    }
}

/// Where each piece starts and its level: in order, each place once, the first
/// at the start of the book.
pub(crate) fn starts<'a>(marks: impl Iterator<Item = &'a Mark>) -> Vec<Mark> {
    // Level 0 is the book itself, for the text before the first entry.
    let mut starts = vec![Mark { at: 0.0, level: 0 }];
    starts.extend(marks.filter(|m| m.at < 1.0).map(|m| Mark { at: m.at.max(0.0), ..*m }));
    starts.sort_unstable_by(|a, b| a.at.total_cmp(&b.at).then(a.level.cmp(&b.level)));
    // Entries that start at the same place (a part and its first chapter) are
    // one piece, the deepest one's.
    starts.dedup_by(|next, kept| {
        let same = next.at == kept.at;
        if same {
            kept.level = next.level;
        }
        same
    });
    starts
}

/// The pieces from `starts`, the narrow ones joined to a neighbour; None when
/// more than a quarter are narrow.
fn joined(starts: &[Mark], width: i32, gap: i32, least: i32) -> Option<Vec<Range<i32>>> {
    let mut edges: Vec<i32> = starts.iter().map(|m| (m.at * width as f32).round() as i32).collect();
    edges.push(width);
    // Each piece gives up its half of the gap on a side it shares.
    let piece = |edges: &[i32], i: usize| {
        let last = edges.len() - 2;
        let start = edges[i] + if i > 0 { gap - gap / 2 } else { 0 };
        let end = edges[i + 1] - if i < last { gap / 2 } else { 0 };
        start..end
    };
    let pieces = |edges: &[i32]| (0..edges.len() - 1).map(|i| piece(edges, i)).collect::<Vec<_>>();
    let narrow = |p: &Range<i32>| p.end - p.start < least;
    // Text before a deeper entry only leads up to it. From the end, so the
    // pieces still to look at keep their numbers.
    for i in (0..starts.len() - 1).rev() {
        if starts[i].level < starts[i + 1].level && narrow(&piece(&edges, i)) {
            edges.remove(i + 1);
        }
    }
    let count = pieces(&edges).iter().filter(|p| narrow(p)).count();
    if edges.len() > 2 && count * 4 > edges.len() - 1 {
        return None;
    }
    // The narrowest goes first, to its narrower neighbour, so short chapters
    // side by side join each other before they join a long one.
    while edges.len() > 2 {
        let all = pieces(&edges);
        let Some(i) = (0..all.len()).filter(|&i| narrow(&all[i])).min_by_key(|&i| all[i].end - all[i].start) else {
            break;
        };
        let len = |k: usize| edges[k + 1] - edges[k];
        let with_next = i == 0 || i + 1 < all.len() && len(i + 1) < len(i - 1);
        edges.remove(if with_next { i + 1 } else { i });
    }
    Some(pieces(&edges))
}

/// How a chapter bar is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarLook {
    /// It lies on `BAR`, and its empty part is darker.
    pub on_bar: bool,
    /// It can be dragged: a knob, and the read part of the current piece
    /// thicker.
    pub knob: bool,
    /// Read from right to left.
    pub rtl: bool,
    /// A finger is on the knob. The bar then goes out in `Fast`, which has
    /// only black and white: the empty part is a thin black line.
    pub dragged: bool,
}

impl BarLook {
    /// The gap between pieces: wider on the bar to drag.
    pub fn gap(&self, t: &Theme) -> i32 {
        if self.knob { t.mm(0.7) } else { t.mm(0.5) }
    }

    /// The narrowest piece.
    pub fn least(t: &Theme) -> i32 {
        t.mm(2.0)
    }

    /// The pieces for `marks` on a bar `width` wide drawn like this.
    pub fn pieces(&self, marks: &[Mark], width: i32, t: &Theme) -> ChapterBar {
        ChapterBar::new(marks, width, self.gap(t), Self::least(t))
    }
}

/// Draws a plain bar as wide as `rect` and centred in its height, read up to
/// `at`, a fraction.
pub fn draw_progress(cx: &mut DrawCx, rect: Rect, at: f32, look: BarLook) {
    draw_chapter_bar(cx, rect, &ChapterBar::new(&[], rect.w, 0, 0), at, look);
}

/// Draws `bar` from the left of `rect`, centred in its height, read up to
/// `at`, a fraction of the book.
pub fn draw_chapter_bar(cx: &mut DrawCx, rect: Rect, bar: &ChapterBar, at: f32, look: BarLook) {
    let t = cx.theme;
    let read = bar.x_of(at);
    let current = bar.piece_at(read);
    let y = rect.center().y;
    // `x` from the end reading starts at, as a rectangle on the screen.
    let part = |from: i32, to: i32, h: i32| {
        let x = if look.rtl { bar.width - to } else { from };
        Rect::new(rect.x + x, y - h / 2, to - from, h)
    };
    let (thin, thick) = (t.sizes.bar_line, t.mm(1.2));
    for (i, piece) in bar.pieces.iter().enumerate() {
        let split = read.clamp(piece.start, piece.end);
        if look.dragged {
            cx.fill(part(split, piece.end, t.hairline.max(1)), INK);
        } else {
            cx.fill(part(split, piece.end, thin), if look.on_bar { TRACK_ON_BAR } else { TRACK });
        }
        let whole = bar.pieces.len() == 1;
        let h = if look.knob && i == current && !whole { thick } else { thin };
        cx.fill(part(piece.start, split, h), INK);
    }
    if look.knob {
        let x = rect.x + if look.rtl { bar.width - read } else { read };
        let r = t.mm(3.55) as f32 / 2.0;
        cx.canvas.fill_circle(x as f32, y as f32, r, PAPER);
        cx.canvas.stroke_circle(x as f32, y as f32, r, t.mm(0.42).max(1) as f32, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAP: i32 = 8;
    const LEAST: i32 = 24;

    /// Entries at `level` starting where chapters of these lengths would.
    fn marks(lengths: &[u32], level: usize) -> Vec<Mark> {
        let total: u32 = lengths.iter().sum();
        let mut sum = 0;
        let start = |&len: &u32| {
            let at = sum as f32 / total as f32;
            sum += len;
            Mark { at, level }
        };
        lengths.iter().map(start).collect()
    }

    fn bar(marks: &[Mark], width: i32) -> ChapterBar {
        ChapterBar::new(marks, width, GAP, LEAST)
    }

    fn widths(bar: &ChapterBar) -> Vec<i32> {
        bar.pieces().iter().map(|p| p.end - p.start).collect()
    }

    /// The pieces of the design's sample book, read off its picture.
    #[test]
    fn pieces_match_the_design() {
        let book = marks(&[50, 44, 25, 46, 39, 49, 43, 48, 43, 44, 48, 86], 1);
        let b = bar(&book, 1116);
        assert_eq!(b.kind, Pieces::Chapters);
        let want = [
            (60, 155),
            (163, 242),
            (250, 291),
            (299, 382),
            (390, 459),
            (467, 556),
            (564, 641),
            (649, 735),
            (743, 820),
            (828, 907),
            (915, 1002),
            (1010, 1176),
        ];
        assert_eq!(b.pieces().len(), want.len());
        for (piece, (x0, x1)) in b.pieces().iter().zip(want) {
            assert!((piece.start + 60 - x0).abs() <= 1 && (piece.end + 60 - x1).abs() <= 1, "{piece:?} for {x0}..{x1}");
        }
        assert_eq!(b.x_of(0.189) + 60, 271, "the knob");
    }

    #[test]
    fn without_a_chapter_to_cut_at_the_bar_is_whole() {
        assert_eq!(bar(&[], 500).kind, Pieces::None);
        for at in [f32::NAN, -0.5, 0.0, 1.0, 2.0] {
            assert_eq!(widths(&bar(&[Mark { at, level: 1 }], 500)), [500], "an entry at {at}");
        }
    }

    #[test]
    fn text_before_the_first_chapter_is_a_piece() {
        let b = bar(&[Mark { at: 0.25, level: 1 }], 400);
        assert_eq!(b.pieces(), [0..96, 104..400]);
    }

    #[test]
    fn a_part_and_its_first_chapter_are_one_piece() {
        let both = [Mark { at: 0.5, level: 1 }, Mark { at: 0.5, level: 2 }];
        assert_eq!(bar(&both, 400).pieces(), [0..196, 204..400]);
    }

    /// A cover or a part's title page is no short chapter, so it doesn't count
    /// towards the quarter.
    #[test]
    fn a_short_lead_up_joins_the_entry_after_it() {
        let entries = |list: &[(f32, usize)]| list.iter().map(|&(at, level)| Mark { at, level }).collect::<Vec<_>>();
        let b = bar(&entries(&[(0.01, 1), (0.5, 1)]), 1116);
        assert_eq!((b.kind, b.pieces()), (Pieces::Chapters, &[0..554, 562..1116][..]));
        assert_eq!(bar(&entries(&[(0.01, 1)]), 1116).kind, Pieces::Chapters);
        // Five parts of two chapters, each part with its title page.
        let parts: Vec<(f32, usize)> =
            (0..5).map(|p| p as f32 / 5.0).flat_map(|at| [(at, 1), (at + 0.003, 2), (at + 0.1, 2)]).collect();
        let b = bar(&entries(&parts), 1116);
        assert_eq!((b.kind, b.pieces().len()), (Pieces::Chapters, 10));
        assert_eq!(b.pieces()[2].start, 223 + GAP / 2, "at the part, not at its first chapter");
        // Two parts of hundreds of chapters, after a cover.
        let mut long = marks(&[1; 600], 2);
        long.retain(|m| m.at > 0.01);
        long.extend(entries(&[(0.01, 1), (0.5, 1)]));
        assert_eq!((bar(&long, 1116).kind, bar(&long, 1116).pieces().len()), (Pieces::Parts, 2));
        // One part after a cover is still no parts.
        long.pop();
        assert_eq!((bar(&long, 1116).kind, bar(&long, 1116).pieces().len()), (Pieces::Count, 1));
    }

    /// Exactly a quarter still joins; one more doesn't.
    #[test]
    fn up_to_a_quarter_of_short_chapters_join() {
        let b = bar(&marks(&[100, 100, 5, 100, 100, 5, 100, 100], 1), 1000);
        assert_eq!((b.kind, b.pieces().len()), (Pieces::Chapters, 6));
        let b = bar(&marks(&[100, 100, 5, 100, 5, 100, 5, 100], 1), 1000);
        assert_eq!((b.kind, b.pieces().len()), (Pieces::Count, 1));
    }

    #[test]
    fn a_short_chapter_joins_its_shorter_neighbour() {
        // 1000 px for 1000 units: edges are at the running sums.
        let joined = |lengths: &[u32]| {
            let b = bar(&marks(lengths, 1), 1000);
            assert_eq!(b.kind, Pieces::Chapters, "{lengths:?}");
            b.pieces().iter().skip(1).map(|p| p.start - GAP / 2).collect::<Vec<_>>()
        };
        assert_eq!(joined(&[300, 10, 200, 490]), [300, 510], "the next is shorter");
        assert_eq!(joined(&[200, 10, 300, 490]), [210, 510], "the one before is");
        assert_eq!(joined(&[10, 300, 200, 490]), [310, 510], "the first has only the next");
        assert_eq!(joined(&[490, 300, 200, 10]), [490, 790], "the last only the one before");
        // Two side by side join each other first, and are wide enough then.
        assert_eq!(joined(&[200, 18, 19, 200, 100, 100, 100, 263]), [200, 237, 437, 537, 637, 737]);
    }

    #[test]
    fn many_short_chapters_give_way_to_parts() {
        // 15 parts of 24 chapters.
        let mut book = Vec::new();
        for part in 0..15 {
            book.push(Mark { at: part as f32 / 15.0, level: 1 });
            book.extend((0..24).map(|c| Mark { at: (part as f32 + c as f32 / 24.0) / 15.0, level: 2 }));
        }
        let b = bar(&book, 1116);
        assert_eq!((b.kind, b.pieces().len()), (Pieces::Parts, 15));
        // Three levels: the middle one fits.
        book.iter_mut().for_each(|m| m.level += 1);
        book.extend([Mark { at: 0.0, level: 1 }, Mark { at: 0.4, level: 1 }]);
        assert_eq!(bar(&book, 1116).pieces().len(), 15);
        // And on a narrow bar only the outer one.
        assert_eq!((bar(&book, 200).kind, bar(&book, 200).pieces().len()), (Pieces::Parts, 2));
    }

    #[test]
    fn many_short_chapters_without_parts_are_counted() {
        let flat = marks(&[1; 2400], 1);
        assert_eq!((bar(&flat, 1116).kind, widths(&bar(&flat, 1116))), (Pieces::Count, vec![1116]));
        // A single part around them all is no help.
        let mut one = marks(&[1; 2400], 2);
        one.push(Mark { at: 0.0, level: 1 });
        assert_eq!((bar(&one, 1116).kind, bar(&one, 1116).pieces().len()), (Pieces::Count, 1));
    }

    #[test]
    fn a_position_falls_in_its_chapter() {
        let b = bar(&marks(&[100, 100, 200], 1), 400);
        assert_eq!(b.pieces(), [0..96, 104..196, 204..400]);
        let piece = |at: f32| b.piece_at(b.x_of(at));
        assert_eq!([piece(0.0), piece(0.2499), piece(0.25), piece(0.5), piece(1.0)], [0, 1, 1, 2, 2]);
        assert_eq!((b.x_of(-1.0), b.x_of(7.0), b.x_of(f32::NAN)), (0, 400, 0));
    }

    /// Whatever the contents: pieces are in order, a gap apart, cover the bar
    /// from end to end, and none is narrower than the least.
    #[tear_pbt::test]
    fn pieces_always_cover_the_bar() {
        use tear_pbt::prelude::*;
        let mark = r#gen::tuple((r#gen::i32_range(-10..=1010), r#gen::usize_range(1..=3)));
        let inputs = r#gen::tuple((r#gen::vec(mark, 0..=60), r#gen::i32_range(0..=1200)));
        tear_pbt::property(inputs, |cx, (raw, width)| {
            let _ = cx;
            let marks: Vec<Mark> = raw.iter().map(|&(at, level)| Mark { at: at as f32 / 1000.0, level }).collect();
            let b = bar(&marks, width);
            let p = b.pieces();
            prop_assert_eq!(p[0].start, 0);
            prop_assert_eq!(p[p.len() - 1].end, width);
            for pair in p.windows(2) {
                prop_assert_eq!(pair[1].start - pair[0].end, GAP);
            }
            if p.len() > 1 {
                for piece in p {
                    prop_assert!(piece.end - piece.start >= LEAST, "{piece:?} is too narrow");
                }
            }
            prop_assert!(p.len() == 1 || matches!(b.kind, Pieces::Chapters | Pieces::Parts));
        })
        .check();
    }
}
