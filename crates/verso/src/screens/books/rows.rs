//! Library's grid (`library_grid`): covers with their titles, or in List rows
//! of one height, one column of them (two in landscape), which Search always
//! has (`list_grid`). A row has a small cover, title over author · series · format
//! tag, and at the right how far the book is read; a folder's or group's has
//! its icon, name and count.
use super::cover_draw::{draw_cover, format_tag, labels_h};
use super::home::{draw_divider, draw_press};
use super::progress::{self, Fill};
use super::text::{CountNoun, counted, folder_name, folder_subtitle, path_tail};
use super::{Books, Target};
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::library::{self, Book, collections};
use crate::platform::RefreshMode;
use crate::store::LibraryView;
use crate::ui::theme::{BAR, INK, INK_FILL, INK_SOFT, PAPER, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::Grid;

/// A cover's width where there is room for it: 222 px at 300 dpi.
const COVER_W_MM: f32 = 18.8;
/// Between covers, at least, and between their rows.
const COLUMN_GAP_MM: f32 = 3.05;
const ROW_GAP_MM: f32 = 1.02;
/// A list row's cover.
const ROW_COVER_MM: f32 = 10.67;
/// Between a row's cover and its text.
const ROW_GAP_X_MM: f32 = 2.71;
/// The right end of a book's row: the percentage and its bar.
const STATUS_W_MM: f32 = 16.93;
/// Between the percentage and its bar.
const STATUS_GAP_MM: f32 = 0.6;

/// Where Library's grid goes. The bottom bar's upper row keeps its room even
/// when it is hidden, so a page holds the same books either way.
pub(super) fn library_area(screen: Rect, t: &Theme) -> Rect {
    let s = &t.sizes;
    let top = screen.y + s.content_y;
    Rect::new(screen.x + s.margin_page, top, screen.w - 2 * s.margin_page, screen.bottom() - s.reading_bar_h - top)
}

/// The rows of covers that fit `h`, and a cover's width in them: smaller than
/// `COVER_W_MM` where three rows (two in landscape) wouldn't fit otherwise.
fn cover_rows(screen: Rect, h: i32, t: &Theme) -> (i32, i32) {
    let (labels, gap) = (labels_h(t), t.mm(ROW_GAP_MM));
    let w = t.mm(COVER_W_MM);
    let least = if screen.w > screen.h { 2 } else { 3 };
    let rows = ((h + gap) / (w * 3 / 2 + labels + gap)).max(least);
    let cover_h = (h - (rows - 1) * gap) / rows - labels;
    (rows, w.min(cover_h * 2 / 3).max(1))
}

/// Library's grid of `count` items in `area`: covers, or rows in List. Shared
/// by `refresh` and Home's off-thread warm-up, so a warmed page is the page
/// `refresh` shows.
pub(super) fn library_grid(screen: Rect, area: Rect, count: usize, view: LibraryView, t: &Theme) -> Grid {
    match view {
        LibraryView::Tiles => {
            let least = t.mm(COLUMN_GAP_MM);
            let (rows, w) = cover_rows(screen, area.h, t);
            let cols = ((area.w + least) / (w + least)).max(2);
            let w = w.min((area.w - (cols - 1) * least) / cols);
            // Cells are exactly as wide as covers, so all covers on a page
            // have one size.
            let gap_x = (area.w - cols * w) / (cols - 1);
            let (cell_h, gap_y) = (w * 3 / 2 + labels_h(t), t.mm(ROW_GAP_MM));
            let mut grid = Grid::new(count, cols as usize, rows as usize);
            let (w, h) = (cols * w + (cols - 1) * gap_x, rows * cell_h + (rows - 1) * gap_y);
            grid.place(Rect { w, h, ..area }, gap_x, gap_y);
            grid
        }
        LibraryView::List => {
            // The first divider is a little above where covers start.
            let up = t.mm(0.34);
            list_grid(screen, Rect { y: area.y - up, h: area.h + up, ..area }, count, t.sizes.list_row_h, t)
        }
    }
}

/// Rows of `row_h`, as many as fit `area`, from its top.
pub(super) fn list_grid(screen: Rect, area: Rect, count: usize, row_h: i32, t: &Theme) -> Grid {
    // One column of 120+ mm rows would waste a landscape screen.
    let cols = if screen.w > screen.h { 2 } else { 1 };
    let rows = (area.h / row_h).max(1);
    let mut grid = Grid::new(count, cols, rows as usize);
    grid.place(Rect { h: rows * row_h, ..area }, t.sizes.margin_page, 0);
    grid
}

/// The cover in a list row.
pub(super) fn row_cover(cell: Rect, t: &Theme) -> Rect {
    let h = t.mm(ROW_COVER_MM);
    Rect::new(cell.x, cell.y + (cell.h - h) / 2, h * 2 / 3, h)
}

/// The square behind a folder's icon in a list row, as wide as covers are.
pub(super) fn row_icon(cell: Rect, t: &Theme) -> Rect {
    let cover = row_cover(cell, t);
    cover.center_box(cover.w, cover.w)
}

/// A book row's second line: author, series and number, then the format
/// tag if any: `Brandon Sanderson · Mistborn · Book 3 · PDF`.
fn byline(book: &Book, l10n: L10n, tag: Option<&str>) -> String {
    let line = author_series(book, l10n);
    match tag {
        Some(tag) if line.is_empty() => tag.to_owned(),
        Some(tag) => format!("{line} · {tag}"),
        None => line,
    }
}

fn author_series(book: &Book, l10n: L10n) -> String {
    let m = &book.metadata;
    let authors = m.authors.trim();
    let series = m.series.trim();
    if series.is_empty() {
        return authors.to_owned();
    }
    let number = library::series_number(&m.series_index);
    let series_part = if !number.is_empty() {
        let iso_series = crate::gfx::isolate_bidi(series);
        l10n.fmt("book-series-number", &[("series", iso_series.into()), ("number", number.into())])
    } else if !authors.is_empty() {
        crate::gfx::isolate_bidi(series).into_owned()
    } else {
        series.to_owned()
    };
    if authors.is_empty() { series_part } else { format!("{} · {series_part}", crate::gfx::isolate_bidi(authors)) }
}

impl Books {
    /// The grid has rows: always in Search, never on Home.
    pub(super) fn list(&self) -> bool {
        self.search.is_some() || self.view == LibraryView::List && !self.is_home()
    }

    /// Item `i` as a row in `cell`, with a line above it, but not above
    /// Search's first ones. A pressed book's
    /// cover gets an outline, as in the grid; a folder's icon turns black.
    pub(super) fn draw_row(&mut self, cx: &mut DrawCx, i: usize, cell: Rect) {
        let t = cx.theme;
        if self.search.is_none() || cell.y > self.grid.rect().y {
            draw_divider(cx, cell);
        }
        let pressed = self.grid.pressed() == Some(i);
        let cover = row_cover(cell, t);
        let x = cover.right() + t.mm(ROW_GAP_X_MM);
        let text = Rect { x, w: cell.right() - x, ..cell };
        let target = if let Some(path) = self.folders.get(i) {
            let Some(folder) = self.collections.folders.get(path) else { return };
            let mut line = folder_subtitle(folder, cx.l10n);
            if self.shared_names.contains(&collections::name(path)) {
                // Two roots with one name: the parent tells them apart.
                let parent = path.parent().map(|p| p.display().to_string()).unwrap_or_default();
                let used = cx.text.width(&format!("{line} · "), t.text.detail.style).ceil() as i32;
                let parent = path_tail(cx.text, &parent, t.text.detail.style, (text.w - used).max(0));
                line = format!("{line} · {parent}");
            }
            draw_named_row(cx, &folder_name(path, cx.l10n), &line, cell, text, pressed);
            Target::Folder(path.clone())
        } else if let Some(tile) = self.tile(i) {
            // Groups aren't selected: no tick.
            let count = counted(tile.books.len(), CountNoun::Book, cx.l10n);
            draw_named_row(cx, &tile.name, &count, cell, text, pressed);
            return;
        } else if let Some(book) = i.checked_sub(self.lead()).and_then(|i| self.books.get(&self.index.books, i)) {
            draw_cover(cx, book, cover, &self.store, &mut self.thumbnails, None);
            if self.selection.is_none() || pressed {
                draw_press(cx, cover, pressed);
            }
            self.draw_book_row(cx, book, text);
            // Store books take no tick (see `draw_tick`).
            if library::format::is_store_book(&book.path) {
                return;
            }
            Target::Book(book.id.clone())
        } else {
            return;
        };
        if self.selection.is_some() {
            self.draw_tick(cx, target, cell, cover);
        }
    }

    fn draw_book_row(&self, cx: &mut DrawCx, book: &Book, r: Rect) {
        let t = cx.theme;
        let state = self.shown_state(book);
        let state = state.as_deref();
        // How far it is read, or how it ended; nothing while unopened.
        let status = match state {
            Some(s) if s.done() => Some(cx.l10n.t("status-finished").into_owned()),
            Some(s) if s.did_not_finish => Some(cx.l10n.t("library-gave-up").into_owned()),
            Some(s) if !s.position.0.is_empty() => Some(format!("{}%", s.progress.min(10000) / 100)),
            _ => None,
        };
        let fill = Fill::of(state, self.progress).filter(|_| !state.is_some_and(|s| s.did_not_finish));
        let mut w = r.w;
        if status.is_some() || fill.is_some() {
            let status = status.unwrap_or_default();
            let style = t.text.detail;
            let (gap, bar_h) = (t.mm(STATUS_GAP_MM), progress::height(t));
            let y = r.y + (r.h - style.line - gap - bar_h) / 2;
            let status_w = (cx.text.width(&status, style.style).ceil() as i32 + 1).max(t.mm(STATUS_W_MM));
            let end = Rect::new(r.right() - status_w, y, status_w, style.line);
            cx.label(&status, style, INK, end, HAlign::Right);
            if let Some(fill) = fill {
                let bar_w = t.mm(STATUS_W_MM);
                let bar = Rect::new(r.right() - bar_w, end.bottom() + gap, bar_w, bar_h);
                progress::draw(cx, bar, book.metadata.length, fill, self.progress);
            }
            w = end.x - t.mm(ROW_GAP_X_MM) - r.x;
        }
        let tag = format_tag(book).filter(|_| self.format_tags);
        draw_two_lines(cx, &book.metadata.title, &byline(book, cx.l10n, tag), Rect { w, ..r });
    }
}

/// A folder's or group's row: its icon, its name and `line`.
fn draw_named_row(cx: &mut DrawCx, name: &str, line: &str, cell: Rect, text: Rect, pressed: bool) {
    let t = cx.theme;
    let square = row_icon(cell, t);
    let (fill, ink) = if pressed { (INK_FILL, PAPER) } else { (BAR, INK) };
    cx.canvas.fill_rounded_rect(square, t.sizes.radius_tile as f32, fill);
    if pressed {
        cx.hint(square, RefreshMode::Fast);
    }
    cx.icon(Icon::FolderTile, square, t.sizes.icon_small, ink);
    draw_two_lines(cx, name, line, text);
}

/// A row's title over its second line, centred together in `r`.
fn draw_two_lines(cx: &mut DrawCx, title: &str, line: &str, r: Rect) {
    let t = cx.theme;
    // A little closer than their line heights.
    let (title_h, line_h, up) = (t.text.row_title.line, t.text.detail.line, t.mm(0.25));
    let first = Rect { y: r.y + (r.h - title_h - line_h + up) / 2, h: title_h, ..r };
    cx.label(title, t.text.row_title, INK, first, HAlign::Left);
    cx.label(line, t.text.detail, INK_SOFT, Rect { y: first.bottom() - up, h: line_h, ..r }, HAlign::Left);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bylines_join_author_series_number_and_format() {
        let l10n = L10n::default();
        let mut book = crate::library::selection_tests::book(0);
        let m = &mut book.metadata;
        (m.authors, m.series, m.series_index) = ("Brandon Sanderson".into(), "Mistborn".into(), "3".into());
        assert_eq!(byline(&book, l10n, None), "Brandon Sanderson · Mistborn · Book 3");
        assert_eq!(byline(&book, l10n, Some("PDF")), "Brandon Sanderson · Mistborn · Book 3 · PDF");
        book.metadata.series_index.clear();
        assert_eq!(byline(&book, l10n, None), "Brandon Sanderson · Mistborn");
        book.metadata.authors.clear();
        book.metadata.series.clear();
        book.metadata.series_index = "3".into();
        assert_eq!(byline(&book, l10n, None), "");
        assert_eq!(byline(&book, l10n, Some("PDF")), "PDF");
        // Only books that aren't EPUB are tagged.
        book.path = "a/Saga.cbt".into();
        assert_eq!(format_tag(&book), Some("CBT"));
        book.path = "a/Saga.epub".into();
        assert_eq!(format_tag(&book), None);
        (book.metadata.authors, book.metadata.series, book.metadata.series_index) =
            ("نجيب محفوظ".into(), "الثلاثية".into(), "1".into());
        assert_eq!(byline(&book, l10n, None), "\u{2068}نجيب محفوظ\u{2069} · \u{2068}الثلاثية\u{2069} · Book 1");
        book.metadata.authors.clear();
        book.metadata.series_index.clear();
        assert_eq!(byline(&book, l10n, None), "الثلاثية");
    }
}
