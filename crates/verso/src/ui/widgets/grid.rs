//! A paged grid of cells (book covers, or a list's rows in columns). The
//! screen draws each cell; the grid does the layout, paging and touch
//! handling. Cells go along the lines, or down the columns (`down_first`).
//!
//! Its items can come in parts with a heading over each (`place_parts`): a
//! part starts on a new line, a heading never stands alone at the bottom of a
//! page, and a part that goes on over a page repeats it. Down the columns each
//! column does the same. Pages then hold
//! different numbers of items: ask `pages`, `page_of` and `first_item`, not
//! `paging`, which is only for grids without parts.

use std::ops::Range;

use crate::geom::{Point, Rect};
use crate::ui::gesture::Gesture;
use crate::ui::layout::Paging;
use crate::ui::widget::{DrawCx, Press, PressEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridEvent {
    Tapped(usize),
    LongPressed(usize),
    /// The heading of this part was held.
    HeadingHeld(usize),
}

/// The room over a part's first line of cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Headings {
    /// The heading, down to the cells.
    pub h: i32,
    /// More above it where another part ends on the same page, or column.
    pub gap: i32,
}

/// The pages of a grid laid out by `place_parts` or `place_cells`.
#[derive(Default)]
struct Parted {
    cell_h: i32,
    pages: Vec<PartedPage>,
}

#[derive(Default)]
struct PartedPage {
    /// The first item, and the cells from it on.
    start: usize,
    cells: Vec<Rect>,
    /// Which part, and all the room over its cells.
    headings: Vec<(usize, Rect)>,
}

pub struct Grid {
    pub count: usize,
    pub page: usize,
    cols: usize,
    rows: usize,
    down: bool,
    rect: Rect,
    gap_x: i32,
    gap_y: i32,
    parted: Option<Parted>,
    pressed: Option<usize>,
    press: Press,
    /// The heading a finger is on.
    held: Option<usize>,
    held_press: Press,
}

impl Grid {
    pub fn new(count: usize, cols: usize, rows: usize) -> Self {
        Self {
            count,
            page: 0,
            cols: cols.max(1),
            rows: rows.max(1),
            down: false,
            rect: Rect::default(),
            gap_x: 0,
            gap_y: 0,
            parted: None,
            pressed: None,
            press: Press::default(),
            held: None,
            held_press: Press::default(),
        }
    }

    /// Fills the first column before the next one, as lists do.
    pub fn down_first(self) -> Self {
        Self { down: true, ..self }
    }

    pub fn place(&mut self, rect: Rect, gap_x: i32, gap_y: i32) {
        self.parted = None;
        self.rect = rect;
        self.gap_x = gap_x;
        self.gap_y = gap_y;
        self.page = self.paging().clamp(self.page);
    }

    /// Places rows `row_h` high, as many as fit in `rect` and at least one,
    /// from its top.
    pub fn place_rows(&mut self, rect: Rect, row_h: i32) {
        self.rows = (rect.h / row_h.max(1)).max(1) as usize;
        self.place(Rect { h: self.rows as i32 * row_h, ..rect }, 0, 0);
    }

    /// Places the items as `parts` (how many each has, in order) with a
    /// heading over each, in cells `cell_h` high. Fills `rect` from the top.
    pub fn place_parts(
        &mut self,
        rect: Rect,
        gap_x: i32,
        gap_y: i32,
        cell_h: i32,
        parts: impl IntoIterator<Item = usize>,
        headings: Headings,
    ) {
        (self.rect, self.gap_x, self.gap_y) = (rect, gap_x, gap_y);
        let columns = Rect { h: cell_h, ..rect }.columns(self.cols, gap_x);
        // What fills up from the top before the next: each column, or the page.
        let lanes = if self.down { rect.columns(self.cols, gap_x) } else { vec![rect] };
        let cells = |lane: usize| if self.down { &columns[lane..=lane] } else { &columns[..] };
        let mut pages = vec![PartedPage::default()];
        let (mut lane, mut y, mut item) = (0, rect.y, 0);
        let next = |pages: &mut Vec<PartedPage>, lane: &mut usize, item: usize| {
            *lane = (*lane + 1) % lanes.len();
            if *lane == 0 {
                pages.push(PartedPage { start: item, ..PartedPage::default() });
            }
            rect.y
        };
        for (part, mut left) in parts.into_iter().enumerate().filter(|&(_, len)| len > 0) {
            while left > 0 {
                let started = y > rect.y;
                let over = headings.h + if started { headings.gap } else { 0 };
                if started && y + over + cell_h > rect.bottom() {
                    y = next(&mut pages, &mut lane, item);
                    continue;
                }
                let Some(page) = pages.last_mut() else { break };
                page.headings.push((part, Rect { y, h: over, ..lanes[lane] }));
                y += over;
                // At least one line, even on a screen too low for it.
                loop {
                    let line = left.min(cells(lane).len());
                    page.cells.extend(cells(lane).iter().take(line).map(|cell| Rect { y, ..*cell }));
                    (item, left) = (item + line, left - line);
                    y += cell_h;
                    if left == 0 || y + gap_y + cell_h > rect.bottom() {
                        break;
                    }
                    y += gap_y;
                }
                if left > 0 {
                    y = next(&mut pages, &mut lane, item);
                }
            }
        }
        self.count = item;
        self.page = self.page.min(pages.len() - 1);
        self.parted = Some(Parted { cell_h, pages });
    }

    /// Places the items in `cells`, on one page: rows that don't make a
    /// regular grid.
    pub fn place_cells(&mut self, cells: Vec<Rect>) {
        (self.count, self.page) = (cells.len(), 0);
        self.rect = cells.iter().fold(Rect::default(), |all, cell| all.union(cell));
        let cell_h = cells.first().map_or(0, |cell| cell.h);
        self.parted = Some(Parted { cell_h, pages: vec![PartedPage { cells, ..PartedPage::default() }] });
    }

    /// How many pages there are, at least one.
    pub fn pages(&self) -> usize {
        self.parted.as_ref().map_or_else(|| self.paging().pages(), |parted| parted.pages.len())
    }

    /// The items on `page`; none past the last.
    fn range(&self, page: usize) -> Range<usize> {
        match &self.parted {
            Some(parted) => parted.pages.get(page).map_or(0..0, |p| p.start..p.start + p.cells.len()),
            None => self.paging().range(page),
        }
    }

    /// The first item on `page`.
    pub fn first_item(&self, page: usize) -> usize {
        self.range(page).start
    }

    /// The page with item `i`; the last for one past the end.
    pub fn page_of(&self, i: usize) -> usize {
        match &self.parted {
            Some(parted) => parted.pages.partition_point(|p| p.start <= i).saturating_sub(1),
            None => (i / self.paging().per_page.max(1)).min(self.pages().saturating_sub(1)),
        }
    }

    /// The headings on the current page: which part, and the room over its
    /// cells. None without parts.
    pub fn headings(&self) -> &[(usize, Rect)] {
        self.parted.as_ref().and_then(|parted| parted.pages.get(self.page)).map_or(&[], |p| &p.headings)
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn paging(&self) -> Paging {
        Paging::new(self.count, self.cols * self.rows)
    }

    /// The cells on `page`: (item index, rect).
    pub fn cells_for_page(&self, page: usize) -> Vec<(usize, Rect)> {
        self.page_cells(page).collect()
    }

    /// The cells on the current page: (item index, rect).
    pub fn cells(&self) -> Vec<(usize, Rect)> {
        self.cells_for_page(self.page)
    }

    fn page_cells(&self, page: usize) -> impl Iterator<Item = (usize, Rect)> + '_ {
        let range = self.range(page);
        range.clone().map(move |i| (i, self.slot(page, i - range.start)))
    }

    fn slot(&self, page: usize, slot: usize) -> Rect {
        match &self.parted {
            Some(parted) => parted.pages[page].cells[slot],
            None => {
                let slot = if self.down { slot % self.rows * self.cols + slot / self.rows } else { slot };
                self.rect.grid_cell(self.cols, self.rows, self.gap_x, self.gap_y, slot)
            }
        }
    }

    /// Item `i`'s cell, if it is on the current page.
    pub fn cell_rect(&self, i: usize) -> Option<Rect> {
        let range = self.range(self.page);
        range.contains(&i).then(|| self.slot(self.page, i - range.start))
    }

    /// The uniform base cell size `(width, height)`, ignoring 1 px remainder
    /// pixels distributed to the first columns/rows so every tile on a page
    /// shares one exact cover size.
    pub fn base_cell_size(&self) -> (i32, i32) {
        let w = (self.rect.w - self.gap_x * (self.cols as i32 - 1)).max(0) / self.cols as i32;
        if let Some(parted) = &self.parted {
            return (w, parted.cell_h);
        }
        let h = (self.rect.h - self.gap_y * (self.rows as i32 - 1)).max(0) / self.rows as i32;
        (w, h)
    }

    fn cell_at(&self, p: Point) -> Option<usize> {
        self.page_cells(self.page).find(|(_, r)| r.contains(p)).map(|(i, _)| i)
    }

    /// The item a finger is on, if any (draw it pressed).
    pub fn pressed(&self) -> Option<usize> {
        self.pressed.filter(|_| self.press.is_down())
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<GridEvent> {
        if let Gesture::Down(p) = *g {
            self.pressed = self.cell_at(p);
            self.held = self.headings().iter().position(|(_, r)| r.contains(p));
        }
        if let Some(&(part, area)) = self.held.and_then(|i| self.headings().get(i)) {
            let event = self.held_press.on_gesture(g, area);
            if !self.held_press.is_down() {
                self.held = None;
            }
            return matches!(event, Some(PressEvent::LongPress)).then_some(GridEvent::HeadingHeld(part));
        }
        let i = self.pressed?;
        let area = self.cell_rect(i).unwrap_or_default();
        let event = match self.press.on_gesture(g, area) {
            Some(PressEvent::Tap) => Some(GridEvent::Tapped(i)),
            Some(PressEvent::LongPress) => Some(GridEvent::LongPressed(i)),
            _ => None,
        };
        if !self.press.is_down() {
            self.pressed = None;
        }
        event
    }

    /// Calls `cell(cx, index, rect)` for each cell on the page, which also
    /// says how it shows a press.
    pub fn draw(&self, cx: &mut DrawCx, mut cell: impl FnMut(&mut DrawCx, usize, Rect)) {
        for (i, r) in self.page_cells(self.page) {
            cell(cx, i, r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_and_hits() {
        let mut g = Grid::new(11, 4, 2);
        g.place(Rect::new(0, 0, 400, 200), 0, 0);
        assert_eq!(g.paging().pages(), 2);
        g.page = 1;
        assert_eq!(g.cells().len(), 3);
        let p = Point::new(150, 50); // second cell → item 9
        g.on_gesture(&Gesture::Down(p));
        assert_eq!(g.pressed(), Some(9));
        assert_eq!(g.on_gesture(&Gesture::Tap(p)), Some(GridEvent::Tapped(9)));
        assert_eq!(g.pressed(), None);
        let empty = Point::new(350, 150);
        g.on_gesture(&Gesture::Down(empty));
        assert_eq!(g.on_gesture(&Gesture::Tap(empty)), None);
    }

    #[test]
    fn cell_rect_equals_cells() {
        // Uneven sizes and gaps, so leftover pixels go to the first cells.
        let mut g = Grid::new(11, 3, 2);
        g.place(Rect::new(7, 9, 403, 211), 5, 3);
        for page in 0..2 {
            g.page = page;
            let cells = g.cells();
            for (i, r) in &cells {
                assert_eq!(g.cell_rect(*i), Some(*r), "item {i}");
            }
            let on_page = |i: &usize| cells.iter().any(|(j, _)| j == i);
            assert!((0..12).filter(|i| !on_page(i)).all(|i| g.cell_rect(i).is_none()), "page {page}");
        }
        assert_eq!(g.cells_for_page(0).iter().map(|(_, r)| *r).collect::<Vec<_>>(), g.rect.grid(3, 2, 5, 3));
    }

    /// 4 columns, three lines of covers on a page without headings.
    fn parted(parts: &[usize]) -> Grid {
        let mut g = Grid::new(0, 4, 3);
        let area = Rect::new(48, 164, 1140, 1208);
        g.place_parts(area, 84, 0, 400, parts.iter().copied(), Headings { h: 72, gap: 20 });
        g
    }

    #[test]
    fn parts_start_on_new_lines_and_repeat_their_heading() {
        // (parts, each page's first item, items and headings' parts)
        type Page = (usize, usize, &'static [usize]);
        let cases: [(&[usize], &[Page]); 6] = [
            // Two short series, as in the design: the third heading has no
            // room for a line under it, so it goes over with its books.
            (&[3, 2, 1], &[(0, 5, &[0, 1]), (5, 1, &[2])]),
            // One part.
            (&[6], &[(0, 6, &[0])]),
            // Eight fill the page's two lines: the next part starts the next.
            (&[8, 2], &[(0, 8, &[0]), (8, 2, &[1])]),
            // A part that goes on repeats its heading, and the next follows.
            (&[11, 2], &[(0, 8, &[0]), (8, 5, &[0, 1])]),
            // Five.
            (&[2, 2, 2, 2, 2], &[(0, 4, &[0, 1]), (4, 4, &[2, 3]), (8, 2, &[4])]),
            // An empty part has no heading.
            (&[0, 2], &[(0, 2, &[1])]),
        ];
        for (parts, pages) in cases {
            let mut g = parted(parts);
            assert_eq!(g.pages(), pages.len(), "{parts:?}");
            for (page, &(start, len, headings)) in pages.iter().enumerate() {
                g.page = page;
                let cells = g.cells();
                assert_eq!((g.first_item(page), cells.len()), (start, len), "{parts:?} page {page}");
                assert_eq!(g.headings().iter().map(|h| h.0).collect::<Vec<_>>(), headings, "{parts:?} page {page}");
                assert!(cells.iter().all(|&(i, r)| g.page_of(i) == page && g.cell_rect(i) == Some(r)));
                assert!(cells.iter().all(|(_, r)| g.rect().contains_rect(r)));
                // Every heading stands right over cells.
                assert!(g.headings().iter().all(|(_, h)| cells.iter().any(|(_, c)| c.y == h.bottom() && c.x == h.x)));
            }
        }
        // The exact places of the design's page with two series.
        let g = parted(&[3, 2]);
        assert_eq!(g.headings(), [(0, Rect::new(48, 164, 1140, 72)), (1, Rect::new(48, 636, 1140, 92))]);
        assert_eq!(g.cells().iter().map(|(_, r)| (r.x, r.y)).collect::<Vec<_>>()[2..4], [(660, 236), (48, 728)]);
        assert_eq!(g.base_cell_size(), (222, 400));
    }

    #[test]
    fn down_first_fills_a_column_before_the_next() {
        let mut g = Grid::new(9, 2, 3).down_first();
        let area = Rect::new(48, 164, 1552, 450);
        g.place(area, 48, 0);
        let at = |g: &Grid| g.cells().iter().map(|&(i, r)| (i, r.x, r.y)).collect::<Vec<_>>();
        assert_eq!(at(&g)[1..4], [(1, 48, 314), (2, 48, 464), (3, 848, 164)]);
        // Two parts of four rows and one: the first goes on in the second
        // column under its heading again, and the next part follows there.
        g.place_parts(area, 48, 0, 100, [4, 1, 3], Headings { h: 72, gap: 20 });
        assert_eq!(
            g.headings(),
            [(0, Rect::new(48, 164, 752, 72)), (0, Rect::new(848, 164, 752, 72)), (1, Rect::new(848, 336, 752, 92))]
        );
        assert_eq!(at(&g), [(0, 48, 236), (1, 48, 336), (2, 48, 436), (3, 848, 236), (4, 848, 428)]);
        g.page = g.page_of(5);
        assert_eq!((g.page, g.headings().len(), g.cells().len()), (1, 1, 3));
    }

    #[test]
    fn only_a_held_heading_answers() {
        let mut g = parted(&[3, 2]);
        let p = Point::new(300, 690);
        g.on_gesture(&Gesture::Down(p));
        assert_eq!((g.pressed(), g.on_gesture(&Gesture::Tap(p))), (None, None));
        g.on_gesture(&Gesture::Down(p));
        assert_eq!(g.on_gesture(&Gesture::LongPress(p)), Some(GridEvent::HeadingHeld(1)));
    }
}
