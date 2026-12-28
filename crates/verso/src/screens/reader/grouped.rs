//! Rows under the names of their chapters, cut into pages: what the lists of
//! Notes and of the results of a search share. A page has the columns of a list,
//! one filled after the other. Rows have different heights, so
//! `Pages` works each one's place out once, when it is added. Rows added later
//! go after the ones there and never move them.

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, starts_rtl};
use crate::ui::layout::column_at;
use crate::ui::theme::{INK, LINE, Theme};
use crate::ui::widget::DrawCx;

/// The room for a row's page number, and the gap before it.
pub(super) fn number_column(t: &Theme) -> (i32, i32) {
    (t.mm(8.1), t.mm(1.7))
}

/// The heights of a chapter's name, with the space around it: at the top of a
/// column, and under the rows of another chapter.
#[derive(Clone, Copy, Debug)]
struct Heads {
    top: i32,
    later: i32,
    /// From the top of either to the name.
    top_pad: i32,
    later_pad: i32,
}

impl Heads {
    fn of(t: &Theme) -> Self {
        let line = t.text.bar_title.line;
        let small = t.mm(0.35);
        let later_pad = t.sizes.gap + t.sizes.divider + t.mm(1.85);
        Self { top: 2 * small + line + small, later: later_pad + line + small, top_pad: 2 * small, later_pad }
    }
}

/// Where a row is on its page: its column, and from the top of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    pub row: usize,
    column: usize,
    y: i32,
    h: i32,
    /// The top of its chapter's name, on the first row under it.
    pub head: Option<i32>,
}

/// The pages of a list. A row is never split, and never parted from the name
/// above it. The name is there again in every column.
pub(super) struct Pages {
    /// The list's (`row_columns`).
    columns: Vec<Rect>,
    heads: Heads,
    pages: Vec<Vec<Spot>>,
    rows: usize,
    /// The column being filled, and where: under the last row.
    column: usize,
    y: i32,
}

impl Pages {
    pub fn new(columns: Vec<Rect>, t: &Theme) -> Self {
        Self::with_heads(columns, Heads::of(t))
    }
    fn with_heads(columns: Vec<Rect>, heads: Heads) -> Self {
        Self { columns, heads, pages: vec![Vec::new()], rows: 0, column: 0, y: 0 }
    }

    /// Adds a row `h` high. `starts`: it is the first of its chapter.
    pub fn push(&mut self, starts: bool, h: i32) {
        let head = if starts { self.heads.later } else { 0 };
        if self.y > 0 && self.y + head + h > self.columns[self.column].h {
            (self.column, self.y) = (self.column + 1, 0);
            if self.column == self.columns.len() {
                self.column = 0;
                self.pages.push(Vec::new());
            }
        }
        let first = self.y == 0;
        let head = if first { self.heads.top } else { head };
        let head_y = (first || starts).then_some(self.y);
        let spot = Spot { row: self.rows, column: self.column, y: self.y + head, h, head: head_y };
        self.pages.last_mut().expect("one page").push(spot);
        self.y += head + h;
        self.rows += 1;
    }

    /// The rows added.
    pub fn rows(&self) -> usize {
        self.rows
    }
    pub fn count(&self) -> usize {
        self.pages.len()
    }
    pub fn page_of(&self, row: usize) -> usize {
        self.pages.partition_point(|page| page.last().is_some_and(|spot| spot.row < row)).min(self.pages.len() - 1)
    }
    /// The first row on `page`.
    pub fn first(&self, page: usize) -> Option<usize> {
        Some(self.pages.get(page)?.first()?.row)
    }
    /// The rows of `page`.
    pub fn spots(&self, page: usize) -> &[Spot] {
        self.pages.get(page).map_or(&[], Vec::as_slice)
    }
    pub fn rect(&self, spot: &Spot) -> Rect {
        let column = self.columns[spot.column];
        Rect { y: column.y + spot.y, h: spot.h, ..column }
    }
    /// The row at `p` on `page`.
    pub fn row_at(&self, page: usize, p: Point) -> Option<usize> {
        let column = column_at(&self.columns, p)?;
        let mut spots = self.spots(page).iter().filter(|spot| spot.column == column);
        spots.find(|spot| self.rect(spot).contains(p)).map(|spot| spot.row)
    }
    /// Where `row` is, when it is on `page`.
    pub fn row_rect(&self, page: usize, row: usize) -> Option<Rect> {
        self.spots(page).iter().find(|spot| spot.row == row).map(|spot| self.rect(spot))
    }

    /// The name of the chapter over `spot` with the space around it, `h` 0
    /// without one.
    pub fn head_rect(&self, spot: &Spot) -> Rect {
        let (row, h) = (self.rect(spot), spot.head.map_or(0, |head| spot.y - head));
        Rect { y: row.y - h, h, ..row }
    }

    /// The name of the chapter over `spot`, if it has one (`Spot::head`), with a
    /// line over it when another chapter is above.
    pub fn draw_head(&self, cx: &mut DrawCx, spot: &Spot, chapter: &str, rtl: bool) {
        let Some(head) = spot.head else { return };
        let t = cx.theme;
        let column = self.columns[spot.column];
        let line = Rect { y: column.y + head, ..column.inset_xy(t.sizes.margin_page, 0) };
        let pad = if head == 0 { self.heads.top_pad } else { self.heads.later_pad };
        if head > 0 {
            cx.fill(Rect { y: line.y + t.sizes.gap, h: t.sizes.divider, ..line }, LINE);
        }
        let style = t.text.bar_title;
        let align = if rtl || starts_rtl(chapter) { HAlign::Right } else { HAlign::Left };
        cx.label(chapter, style, INK, Rect { y: line.y + pad, h: style.line, ..line }, align);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However the heights fall: every row once and in order, none over the
    /// end of a column, and each column starts with its chapter's name. Rows that
    /// come later leave the ones before them where they were.
    #[test]
    fn no_row_splits_over_two_pages_or_moves() {
        let heads = Heads { top: 52, later: 84, top_pad: 8, later_pad: 36 };
        let heights = [102, 160, 218, 262, 316, 156];
        for (count, per_chapter, room, columns) in [
            (2000, 7, 1268, 1),
            (2000, 7, 856, 2),
            (64, 1, 1268, 1),
            (40, 40, 700, 2),
            (3, 2, 300, 1),
            (1, 1, 1268, 2),
            (0, 1, 1268, 1),
        ] {
            let rows: Vec<(bool, i32)> =
                (0..count).map(|i| (i % per_chapter == 0, heights[(i * 5 + i / 3) % heights.len()])).collect();
            let areas = (0..columns).map(|c| Rect::new(c * 800, 164, 848, room)).collect();
            let mut list = Pages::with_heads(areas, heads);
            let mut half = Vec::new();
            for (i, &(starts, h)) in rows.iter().enumerate() {
                if i == count / 2 {
                    half = list.pages.clone();
                }
                list.push(starts, h);
            }
            let pages = &list.pages;
            for (early, late) in half.iter().zip(pages) {
                assert_eq!(*early, late[..early.len()], "rows added later move nothing");
            }
            let shown: Vec<usize> = pages.iter().flatten().map(|s| s.row).collect();
            assert_eq!(shown, (0..count).collect::<Vec<_>>());
            for (i, page) in pages.iter().enumerate() {
                let filled: Vec<_> = page.chunk_by(|a, b| a.column == b.column).collect();
                assert!(filled.iter().enumerate().all(|(c, column)| column[0].column == c));
                assert!(i + 1 == pages.len() || filled.len() == columns as usize, "all columns before the next page");
                for column in filled {
                    assert_eq!(column[0].head, Some(0));
                    for pair in column.windows(2) {
                        let top = pair[1].head.unwrap_or(pair[1].y);
                        assert_eq!(pair[0].y + pair[0].h, top, "no gap and no overlap");
                        assert_eq!(pair[1].head.is_some(), rows[pair[1].row].0);
                    }
                    // A row higher than the column has one to itself.
                    assert!(column.len() == 1 || column.last().is_none_or(|s| s.y + s.h <= room));
                }
            }
            for (i, page) in pages.iter().enumerate() {
                assert!(page.iter().all(|spot| list.page_of(spot.row) == i));
            }
        }
    }
}
