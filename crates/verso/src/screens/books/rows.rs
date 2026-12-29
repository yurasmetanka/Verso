//! Library's grid (`library_grid`): covers with their titles, or in List rows
//! of one height, in one column or two on a wide screen, which Search has for
//! what it finds (`list_grid`). A row has a small cover, title over author · series ·
//! format tag, and at the right how far the book is read; a folder's or
//! group's has its picture (`folder_tile`) small, its name and count, and a ›.
//! Groups are always rows, whatever the view (`Books::list`). While selecting,
//! every row starts with its circle and has no ›.
//!
//! An author's or genre's series are parts of the grid with a heading over
//! each (`headings`, `Books::draw_headings`).
use super::cover_draw::{draw_cover, format_tag, labels_h};
use super::folder_tile;
use super::home::draw_divider;
use super::progress::{self, Fill};
use super::selection::{book_protected, row_circle};
use super::text::{CountNoun, counted, folder_name, folder_subtitle, path_tail};
use super::{Books, Target};
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::library::{self, Book, collections};
use crate::platform::RefreshMode;
use crate::store::LibraryView;
use crate::ui::layout::list_columns;
use crate::ui::press::Look;
use crate::ui::theme::{BAR, INK, INK_SOFT, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{Grid, Headings};

/// A cover's width where there is room for it: 222 px at 300 dpi.
const COVER_W_MM: f32 = 18.8;
/// And on a screen on its side.
const COVER_W_WIDE_MM: f32 = 17.53;
/// Between covers, at least, and between their rows.
const COLUMN_GAP_MM: f32 = 3.05;
const ROW_GAP_MM: f32 = 1.02;
/// A list row's cover.
const ROW_COVER_MM: f32 = 10.67;
/// The width of a folder's or group's picture in a row, as high as a cover.
const ROW_STACK_MM: f32 = 8.47;
/// Before the › of a row, and between its text and what stands before that.
const ROW_END_GAP_MM: f32 = 1.2;
/// Over a series heading at the top of a page, more where another part ends
/// above it, and under it.
const HEADING_ABOVE_MM: f32 = 0.68;
const HEADING_MORE_MM: f32 = 1.69;
const HEADING_BELOW_MM: f32 = 1.69;
/// Between a heading and its count.
const HEADING_COUNT_MM: f32 = 1.69;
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
/// the design's where three rows (two in landscape) wouldn't fit otherwise.
fn cover_rows(screen: Rect, h: i32, t: &Theme) -> (i32, i32) {
    let (labels, gap) = (labels_h(t), t.mm(ROW_GAP_MM));
    let wide = screen.w > screen.h;
    let (w, least) = if wide { (t.mm(COVER_W_WIDE_MM), 2) } else { (t.mm(COVER_W_MM), 3) };
    let rows = ((h + gap) / (w * 3 / 2 + labels + gap)).max(least);
    let cover_h = (h - (rows - 1) * gap) / rows - labels;
    (rows, w.min(cover_h * 2 / 3).max(1))
}

/// The cells of Library's covers, all of one size.
pub(super) struct CoverCells {
    pub cols: i32,
    rows: i32,
    w: i32,
    pub cell_h: i32,
    pub gap_x: i32,
}

impl CoverCells {
    /// How wide `cols` of them are.
    pub fn width(&self, cols: i32) -> i32 {
        cols * self.w + (cols - 1) * self.gap_x
    }
}

/// The covers that fill `area`, Library's.
pub(super) fn cover_cells(screen: Rect, area: Rect, t: &Theme) -> CoverCells {
    let least = t.mm(COLUMN_GAP_MM);
    let (rows, w) = cover_rows(screen, area.h, t);
    let cols = ((area.w + least) / (w + least)).max(2);
    let w = w.min((area.w - (cols - 1) * least) / cols);
    // Cells are exactly as wide as covers, so all covers on a page have one
    // size.
    let gap_x = (area.w - cols * w) / (cols - 1);
    CoverCells { cols, rows, w, cell_h: w * 3 / 2 + labels_h(t), gap_x }
}

/// What a grid holds: so many items, or parts with a heading over each.
#[derive(Clone, Copy)]
pub(super) enum Items<'a> {
    Count(usize),
    Parts(&'a [usize]),
}

/// The room over a part's first line.
fn headings(t: &Theme) -> Headings {
    let h = t.mm(HEADING_ABOVE_MM) + t.text.bar_title.line + t.mm(HEADING_BELOW_MM);
    Headings { h, gap: t.mm(HEADING_MORE_MM) }
}

/// Library's grid of `items` in `area`: covers, or rows in List. Shared by
/// `refresh` and Home's off-thread warm-up, so a warmed page is the page
/// `refresh` shows.
pub(super) fn library_grid(screen: Rect, area: Rect, items: Items, view: LibraryView, t: &Theme) -> Grid {
    let count = if let Items::Count(count) = items { count } else { 0 };
    match view {
        LibraryView::Tiles => {
            let covers = cover_cells(screen, area, t);
            let CoverCells { cols, rows, cell_h, gap_x, .. } = covers;
            let gap_y = t.mm(ROW_GAP_MM);
            let mut grid = Grid::new(count, cols as usize, rows as usize);
            let (w, h) = (covers.width(cols), rows * cell_h + (rows - 1) * gap_y);
            if let Items::Parts(parts) = items {
                grid.place_parts(Rect { w, ..area }, gap_x, gap_y, cell_h, parts.iter().copied(), headings(t));
                return grid;
            }
            grid.place(Rect { w, h, ..area }, gap_x, gap_y);
            grid
        }
        LibraryView::List => {
            let mut grid = list_grid(screen, area, count, t.sizes.list_row_h, t);
            if let Items::Parts(parts) = items {
                let (parts, row_h) = (parts.iter().copied(), t.sizes.list_row_h);
                grid.place_parts(area, t.sizes.margin_page, 0, row_h, parts, headings(t));
            }
            grid
        }
    }
}

/// Rows of `row_h`, as many as fit `area`, from its top, in the columns of a
/// list (`list_columns`), one after the other.
pub(in crate::screens) fn list_grid(screen: Rect, area: Rect, count: usize, row_h: i32, t: &Theme) -> Grid {
    let rows = (area.h / row_h).max(1);
    let mut grid = Grid::new(count, list_columns(screen, area.w, t), rows as usize).down_first();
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

/// A folder's or group's picture in a list row.
pub(super) fn row_stack(cell: Rect, t: &Theme) -> Rect {
    Rect { w: t.mm(ROW_STACK_MM), ..row_cover(cell, t) }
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

/// A folder's or group's row, but its picture.
struct NamedRow<'a> {
    name: &'a str,
    line: &'a str,
    /// Before the ›: "1 of 4 finished".
    end: &'a str,
    /// Whether it has a ›: a tap opens it.
    opens: bool,
}

impl Books {
    /// The grid has rows (Home always shows covers): for what Search finds, in
    /// List, and at the top of a view of groups, where Show only decides how
    /// the books inside look.
    pub(super) fn list(&self) -> bool {
        !self.is_home() && self.shown_view() == LibraryView::List
    }
    /// The view the grid is laid out in.
    pub(super) fn shown_view(&self) -> LibraryView {
        match &self.search {
            Some(search) if search.asks_nothing() => LibraryView::Tiles,
            None if !self.at_groups() => self.view,
            _ => LibraryView::List,
        }
    }

    /// Item `i` as a row in `cell`, with a line above it, but not above the
    /// first ones or under a heading. Pressed, it keeps its picture.
    pub(super) fn draw_row(&mut self, cx: &mut DrawCx, i: usize, cell: Rect) {
        let t = cx.theme;
        let under_heading = self.grid.headings().iter().any(|(_, room)| (room.x, room.bottom()) == (cell.x, cell.y));
        if cell.y > self.grid.rect().y && !under_heading {
            draw_divider(cx, cell);
        }
        let (row, opens) = (cell, self.selection.is_none());
        // Rows that can't be selected keep the room, so all start alike.
        let (circle, cell) = if opens { (Rect::default(), cell) } else { row_circle(cell, t) };
        let cover = row_cover(cell, t);
        // Books among folders have their text under the folders' names.
        let picture = if self.lead() > 0 { row_stack(cell, t) } else { cover };
        let x = picture.right() + t.mm(ROW_GAP_X_MM);
        let text = Rect { x, w: cell.right() - x, ..cell };
        let target = if let Some(path) = self.folders.get(i) {
            let Some(folder) = self.collections.folders.get(path) else { return };
            let mut line = folder_subtitle(folder, cx.l10n);
            if self.shared_names.contains(&collections::name(path)) {
                // Two roots with one name: the parent tells them apart.
                let parent = path.parent().map(|p| p.display().to_string()).unwrap_or_default();
                let used = cx.text.width(&format!("{line} · "), t.text.detail.style).ceil() as i32;
                let end = if opens { t.sizes.icon_small + t.mm(ROW_END_GAP_MM) } else { 0 };
                let parent = path_tail(cx.text, &parent, t.text.detail.style, (text.w - end - used).max(0));
                line = format!("{line} · {parent}");
            }
            let path = path.clone();
            let name = folder_name(&path, cx.l10n);
            draw_named_row(cx, NamedRow { name: &name, line: &line, end: "", opens }, text);
            let picks = self.previews.get(&path).unwrap_or_default().to_vec();
            let picture = self.draw_row_picture(cx, &picks, cell);
            if opens || !self.folder_protected(&path) {
                cx.tap_row_with(row, picture);
            }
            Target::Folder(path)
        } else if let Some(tile) = self.tile(i) {
            // Groups aren't selected.
            let (line, end) = self.group_line(tile, cx.l10n);
            draw_named_row(cx, NamedRow { name: &tile.name, line: &line, end: &end, opens: true }, text);
            let picks = self.previews.get_group(&tile.place).unwrap_or_default().to_vec();
            let picture = self.draw_row_picture(cx, &picks, cell);
            if opens {
                cx.tap_row_with(row, picture);
            }
            return;
        } else if let Some(book) = i.checked_sub(self.lead()).and_then(|i| self.books.get(&self.index.books, i)) {
            draw_cover(cx, book, cover, &self.store, &mut self.thumbnails, None);
            cx.hint(cover, RefreshMode::Ui);
            if opens || !book_protected(book) {
                cx.tap_row_with(row, cover);
            }
            self.draw_book_row(cx, book, text);
            if book_protected(book) {
                return;
            }
            Target::Book(book.id.clone())
        } else {
            return;
        };
        if !opens {
            self.draw_target_circle(cx, &target, cover, Some(circle));
        }
    }

    /// The picture of a folder or group whose books to show are `picks`, or
    /// its icon. Returns the picture's place, empty for the icon.
    fn draw_row_picture(&mut self, cx: &mut DrawCx, picks: &[usize], cell: Rect) -> Rect {
        let t = cx.theme;
        let mode = self.folder_preview;
        let books: Vec<&Book> = picks.iter().take(mode.slots()).filter_map(|&i| self.index.books.get(i)).collect();
        let place = row_stack(cell, t);
        if let Some(bounds) = folder_tile::draw(cx, mode, &books, None, place, &self.store, &mut self.thumbnails) {
            cx.hint(bounds, RefreshMode::Ui);
            return bounds;
        }
        let square = row_icon(cell, t);
        cx.canvas.fill_rounded_rect(square, t.sizes.radius_tile as f32, BAR);
        cx.icon(Icon::FolderTile, square, t.sizes.icon_small, INK);
        Rect::default()
    }

    /// The headings of the series on the page: each one's name and how many
    /// books it has.
    pub(super) fn draw_headings(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        for &(part, room) in self.grid.headings() {
            let Some(part) = self.parts.get(part) else { continue };
            let name = part.name(cx.l10n);
            let count = counted(part.books, CountNoun::Book, cx.l10n);
            let (title, detail) = (t.text.bar_title, t.text.detail);
            let line = heading_line(room, t);
            if self.selection.is_none() {
                cx.tap(room, Look::Inverted, line.inset_xy(-t.mm(1.2), 0), t.sizes.radius_tile);
            }
            let count_w = cx.text.width(&count, detail.style).ceil() as i32 + 1;
            let gap = t.mm(HEADING_COUNT_MM);
            let w = (cx.text.width(&name, title.style).ceil() as i32 + 1).min((line.w - gap - count_w).max(0));
            cx.label(&name, title, INK, Rect { w, ..line }, HAlign::Left);
            // On the name's baseline: its smaller line ends a little higher.
            let count_line = Rect { x: line.x + w + gap, y: line.y + t.mm(0.17), w: count_w, ..line };
            cx.label(&count, detail, INK_SOFT, count_line, HAlign::Left);
        }
    }

    fn draw_book_row(&self, cx: &mut DrawCx, book: &Book, r: Rect) {
        let t = cx.theme;
        let state = self.shown_state(book);
        let state = state.as_deref();
        // How far it is read, or how it ended; nothing while unopened.
        let status = match state {
            Some(s) if s.done() => Some(cx.l10n.t("library-row-finished").into_owned()),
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

/// A heading's own line in the room it has over its part.
pub(super) fn heading_line(room: Rect, t: &Theme) -> Rect {
    let h = t.text.bar_title.line;
    Rect { y: room.bottom() - t.mm(HEADING_BELOW_MM) - h, h, ..room }
}

/// A folder's or group's name, count and ›, in what its picture leaves.
fn draw_named_row(cx: &mut DrawCx, row: NamedRow, r: Rect) {
    let t = cx.theme;
    let mut rest = r;
    if row.opens {
        let icon = t.sizes.icon_small;
        let (chevron, text) = r.split_right(icon);
        cx.icon(Icon::ChevronRight, chevron, icon, INK);
        rest = Rect { w: text.w - t.mm(ROW_END_GAP_MM), ..text };
    }
    if !row.end.is_empty() {
        let style = t.text.detail;
        // A long name is cut, not this.
        let w = (cx.text.width(row.end, style.style).ceil() as i32 + 1).min(rest.w / 2);
        let (end, text) = rest.split_right(w);
        cx.label(row.end, style, INK_SOFT, end, HAlign::Right);
        rest = Rect { w: (text.w - t.mm(ROW_GAP_X_MM)).max(0), ..text };
    }
    draw_two_lines(cx, row.name, row.line, rest);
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
