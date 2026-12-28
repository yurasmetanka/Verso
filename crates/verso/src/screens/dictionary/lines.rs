//! Where the lines of a book page are, read from its pixels: the engine
//! doesn't say. The lookup's block starts between two of them, and the page
//! moves up by whole ones when the block would hide the word.
use crate::{
    geom::Rect,
    ui::{
        theme::{PAPER, Theme},
        widget::DrawCx,
    },
};
use std::ops::Range;

/// How far below a line of text the block starts, at most.
const CLEAR_MM: f32 = 0.8;
/// A band of ink higher than this is a picture, or lines that touch.
const LINE_MM: f32 = 12.0;

/// The rows of a page that have ink, from its pixels.
#[derive(Default)]
pub struct PageLines {
    /// How much of each row is ink.
    ink: Vec<u32>,
    /// Rows with ink that follow each other: a line of text, or a picture.
    bands: Vec<Range<i32>>,
}

impl PageLines {
    /// Reads the columns `x` of a page of `bytes` per pixel. What the corner
    /// has is the page's ground: text may be light on dark.
    pub fn read(pixels: &[u8], width: usize, bytes: usize, x: Range<i32>) -> Self {
        let (Some(ground), true) = (pixels.first(), width > 0 && bytes > 0) else { return Self::default() };
        let column = |x: i32| usize::try_from(x).unwrap_or(0).min(width) * bytes;
        let columns = column(x.start)..column(x.end).max(column(x.start));
        let ink: Vec<u32> = pixels
            .chunks_exact(width * bytes)
            // The first channel stands for the others: text is gray.
            .map(|row| row[columns.clone()].iter().step_by(bytes).filter(|v| *v != ground).count() as u32)
            .collect();
        let mut bands: Vec<Range<i32>> = Vec::new();
        for (y, _) in ink.iter().enumerate().filter(|(_, ink)| **ink > 0) {
            let y = y as i32;
            match bands.last_mut() {
                Some(band) if band.end == y => band.end = y + 1,
                _ => bands.push(y..y + 1),
            }
        }
        Self { ink, bands }
    }

    /// The rows from `from` to `to` where the page can be cut without cutting
    /// a line: a little below the band `after`, up to the one that follows.
    fn between(&self, after: Option<usize>, t: &Theme) -> Range<i32> {
        let end = after.map_or(0, |i| self.bands[i].end);
        let next = self.bands.get(after.map_or(0, |i| i + 1)).map_or(self.ink.len() as i32, |b| b.start);
        let clear = ((next - end) / 2).min(t.mm(CLEAR_MM));
        end + clear..(next - clear).max(end + clear)
    }

    /// The place to cut the page nearest to `y`, no higher than `least`.
    pub fn nearest(&self, y: i32, least: i32, t: &Theme) -> i32 {
        if self.bands.is_empty() {
            return y.max(least);
        }
        let gaps = std::iter::once(None).chain((0..self.bands.len()).map(Some)).map(|after| self.between(after, t));
        let nearest = gaps
            .filter(|gap| gap.end >= least)
            .map(|gap| y.clamp(gap.start.max(least), gap.end))
            .min_by_key(|cut| (cut - y).abs());
        match nearest {
            Some(cut) if (cut - y).abs() <= t.mm(LINE_MM) => cut,
            // Lines too close for a gap, or a picture: where it has the least.
            _ => self.lightest(y - t.mm(2.5)..y + t.mm(2.5), y).max(least),
        }
    }

    /// The last place to cut the page that is no lower than `y`, not far over
    /// it.
    pub fn above(&self, y: i32, t: &Theme) -> i32 {
        if self.bands.is_empty() {
            return y;
        }
        let gaps = (0..self.bands.len()).rev().map(Some).chain([None]).map(|after| self.between(after, t));
        let cut = gaps.into_iter().find(|gap| gap.start <= y).map_or(y, |gap| y.min(gap.end));
        // As in `nearest`: lines too close for a gap, or a picture.
        if y - cut <= t.mm(LINE_MM) { cut } else { self.lightest(y - t.mm(5.0)..y + 1, y) }
    }

    /// The row with the least ink in `rows`, the nearest to `y` of several.
    fn lightest(&self, rows: Range<i32>, y: i32) -> i32 {
        rows.filter(|row| (0..self.ink.len() as i32).contains(row))
            .min_by_key(|&row| (self.ink[row as usize], (row - y).abs()))
            .unwrap_or(y)
    }

    /// Where to cut the page below the line at `line` (its rows) and the one
    /// after it.
    pub fn below_next(&self, line: Range<i32>, t: &Theme) -> i32 {
        let middle = (line.start + line.end) / 2;
        let band = self.bands.iter().position(|b| b.end > middle);
        let Some(band) = band.filter(|&i| self.bands[i].start < line.end) else { return 2 * line.end - line.start };
        let height = |i: usize| self.bands[i].end - self.bands[i].start;
        if height(band) > t.mm(LINE_MM) {
            // Lines that touch: about one more.
            let y = line.end + (line.end - line.start);
            return self.lightest(y - t.mm(1.5)..y + t.mm(1.5), y);
        }
        // A mark over the next line (an accent on a capital) is part of it.
        let next = (band + 1..self.bands.len()).find(|&i| height(i) >= height(band) / 4);
        match next {
            Some(next) if height(next) <= t.mm(LINE_MM) => self.between(Some(next), t).start,
            // No line to show, and a picture may go under the block: as much
            // room, for the selection's handle.
            _ => 2 * line.end - line.start,
        }
    }

    /// Where to cut the page above the line at `line` (its rows) and the one
    /// before it.
    pub fn above_previous(&self, line: Range<i32>, t: &Theme) -> i32 {
        let middle = (line.start + line.end) / 2;
        let band = self.bands.iter().position(|b| b.end > middle).filter(|&i| self.bands[i].start < line.end);
        let height = |i: usize| self.bands[i].end - self.bands[i].start;
        // Marks over a line (an accent on a capital) are part of it.
        let line_before = |band: usize| (0..band).rev().find(|&i| height(i) >= height(band) / 4);
        match band.filter(|&i| height(i) <= t.mm(LINE_MM)).and_then(line_before) {
            Some(before) if height(before) <= t.mm(LINE_MM) => self.between(line_before(before), t).end,
            // As in `below_next`: a line's height for the selection's handle.
            _ => 2 * line.start - line.end,
        }
    }

    /// How far the page goes up for the line at `line` (its rows) to stay above
    /// `top`, with the one after it.
    pub fn lift_over(&self, line: Range<i32>, top: i32, t: &Theme) -> i32 {
        (self.below_next(line, t) - top).max(0)
    }

    /// The same for a passage at `rects`, whose first line has to stay in view
    /// on a page of `screen` when the rest can't.
    pub fn lift_to_show(&self, rects: &[Rect], top: i32, screen: Rect, t: &Theme) -> i32 {
        let first = rects.iter().map(|r| r.y).min();
        let (Some(first), Some(last)) = (first, rects.iter().max_by_key(|r| r.bottom())) else { return 0 };
        // An accent may stand out of the selection's rectangle.
        let most = self.whole_above(first, t) - screen.y;
        self.lift_over(last.y..last.bottom(), top, t).min(most).max(0)
    }

    /// Clears the lines that only a part of would show of, on a page of
    /// `screen` about to be moved up by `lift`: at its top, and in the
    /// rows `end`, down to where something begins that hides the rest. The page's
    /// own `bars` that are cut go too.
    pub fn clear_cut_lines(&self, screen: Rect, bars: &[Rect], lift: i32, end: Range<i32>, cx: &mut DrawCx) {
        let cut = |y: i32| bars.iter().find(|bar| bar.y < y && y < bar.bottom());
        if lift > 0 {
            let line = lift + self.cut_line(screen.y + lift, cx.theme);
            let h = cut(screen.y + lift).map_or(line, |bar| line.max(bar.bottom() - screen.y));
            cx.fill(Rect { h, ..screen }, PAPER);
        }
        let from = cut(end.end).map_or(end.start, |bar| end.start.min(bar.y));
        cx.fill(Rect { y: from, h: end.end - from, ..screen }, PAPER);
    }

    /// Where the line that `y` cuts begins, at the bottom of what shows of
    /// the page; `y` itself when it cuts none.
    pub fn whole_above(&self, y: i32, t: &Theme) -> i32 {
        self.cut_band(y, t).map_or(y, |b| b.start)
    }

    fn cut_band(&self, y: i32, t: &Theme) -> Option<&Range<i32>> {
        self.bands.iter().find(|b| b.start < y && y < b.end && b.end - b.start <= t.mm(LINE_MM))
    }

    /// The rest of a line that `y` cuts, at the top of a page moved up by
    /// `y`: how many rows to leave empty there.
    fn cut_line(&self, y: i32, t: &Theme) -> i32 {
        self.cut_band(y, t).map_or(0, |b| b.end - y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page 100 × 400 with lines 20 rows high every 40, from 30 on.
    fn page(ground: u8, ink: u8, lines: &[Range<usize>]) -> Vec<u8> {
        let mut pixels = vec![ground; 100 * 400];
        for y in lines.iter().cloned().flatten() {
            pixels[y * 100 + 20..y * 100 + 60].fill(ink);
        }
        pixels
    }

    #[test]
    fn a_page_is_cut_between_its_lines() {
        let t = Theme::for_dpi(300);
        let text: Vec<Range<usize>> = (0..8).map(|i| 30 + i * 40..50 + i * 40).collect();
        for (ground, ink) in [(0xff, 0x00), (0x00, 0xcc)] {
            let lines = PageLines::read(&page(ground, ink, &text), 100, 1, 0..100);
            // Lines at 110..130 and 150..170: the gap's middle, 9 clear.
            assert_eq!(lines.nearest(120, 0, &t), 101);
            assert_eq!(lines.nearest(128, 0, &t), 139);
            assert_eq!(lines.nearest(140, 0, &t), 140, "between them already");
            assert_eq!(lines.nearest(100, 105, &t), 139, "no higher than asked");
            // Below the line at 110 and the one after it.
            assert_eq!(lines.below_next(108..134, &t), 179);
            // The last line has none after it, but its handle.
            assert_eq!(lines.below_next(308..334, &t), 360);
            assert_eq!((lines.cut_line(120, &t), lines.cut_line(135, &t)), (10, 0));
            // The same the other way: above the line at 190 and the one before.
            assert_eq!((lines.above(140, &t), lines.above(128, &t), lines.above(5, &t)), (140, 101, 5));
            assert_eq!((lines.above_previous(188..214, &t), lines.above_previous(28..54, &t)), (141, 2));
            assert_eq!((lines.lift_over(108..134, 150, &t), lines.lift_over(108..134, 200, &t)), (29, 0));
            assert_eq!((lines.whole_above(120, &t), lines.whole_above(135, &t)), (110, 135));
        }
        // A picture is cut near where it was asked, not over all of it.
        let picture = PageLines::read(&page(0xff, 0, std::slice::from_ref(&(30..350))), 100, 1, 0..100);
        assert!((281..=340).contains(&picture.above(340, &t)), "{}", picture.above(340, &t));
        // Columns apart from each other: only those asked for.
        let half = PageLines::read(&page(0xff, 0, &text), 100, 1, 60..100);
        assert_eq!(half.nearest(120, 0, &t), 120);
        // A picture is cut where it must be, and never makes the page move
        // past it.
        let lines = PageLines::read(&page(0xff, 0, &[30..50, 70..390]), 100, 1, 0..100);
        assert_eq!(lines.nearest(250, 0, &t), 250);
        assert_eq!((lines.below_next(28..52, &t), lines.cut_line(100, &t)), (76, 0));
        // Without a page there is nothing to keep to.
        assert_eq!(PageLines::default().nearest(120, 0, &t), 120);
    }
}
