//! "Added lately" on Search's page while nothing is asked for: the newest
//! books of the place searched in, under a heading, as one row of Library's
//! covers in Library's size, so it draws the same cached pictures.
//!
//! They are `Books::books` in `Books::grid`, so a tap and a hold do what they
//! do in Library. Covers that aren't in memory yet are only outlined, and
//! `verso-thumb` decodes them: the keyboard never waits for them
//! (`decode_later`).
use super::*;
use crate::screens::searched;

/// The most books in the row; fewer where Library has fewer columns.
pub(super) const MOST: usize = 4;
/// Between the heading and the covers.
const HEADING_GAP_MM: f32 = 1.69;
/// Between the titles under the covers and the earlier searches.
const BELOW_MM: f32 = 2.37;

/// The row for `books` books at the top of `area`, and what is left under it.
/// None without books, or where the covers would leave less than `least`.
pub(super) fn place(screen: Rect, area: Rect, books: usize, least: i32, t: &Theme) -> Option<(Grid, Rect)> {
    let covers = rows::cover_cells(screen, library_area(screen, t), t);
    let cols = covers.cols.min(MOST as i32);
    let y = area.y + searched::heading_h(t) + t.mm(HEADING_GAP_MM);
    let mut grid = Grid::new(books.min(cols as usize), cols as usize, 1);
    grid.place(Rect::new(area.x, y, covers.width(cols), covers.cell_h), covers.gap_x, 0);
    let end = grid.rect().bottom();
    let top = if least > 0 { end + t.mm(BELOW_MM) } else { end };
    (books > 0 && top + least <= area.bottom()).then(|| (grid, Rect { y: top, h: area.bottom() - top, ..area }))
}

impl Books {
    /// Search is on its page without words, where the newest books show.
    pub(super) fn asks_nothing(&self) -> bool {
        self.search.as_ref().is_some_and(SearchSession::asks_nothing)
    }
    /// Has `verso-thumb` decode the row's covers, and wake this thread then.
    pub(super) fn decode_later(&mut self, t: &Theme) {
        if std::mem::take(&mut self.neighbours_due) {
            let covers = self.page_covers(t, [0]);
            self.thumbnails.prefetch(covers);
            self.thumbnails.wake_when_idle(self.worker.waker());
        }
    }
    /// Draws the row again once the covers it was drawn without are in memory.
    pub(super) fn show_decoded(&mut self, cx: &mut EventCx) {
        if self.covers_due && self.thumbnails.is_idle() {
            self.covers_due = false;
            cx.redraw();
        }
    }
}
