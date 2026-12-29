//! Library around its grid: the title row (`PageHeader`, which Search has
//! too), and in the bottom bar's upper row the current book's strip and Back
//! inside a folder or group. Selecting has a bar of its own (`selection`), as
//! high as this one. Also what Library says when there is nothing to show
//! (`Empty`), with Home's ways to get books.
//!
//! The grid never moves with that row: `rows::library_area` leaves its room
//! whether it is there or not.
use super::cover_draw::draw_cover_fit;
use super::home::{Reading, draw_divider, draw_name};
use super::panels::draw_strip_tile;
use super::*;
use crate::screens::nav::{self, Place};
use crate::ui::press::{Look, Target};
use crate::ui::theme::INK_SOFT;
use crate::ui::widgets::page_header::PageHeader;
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::tile::Tile;

/// Back's width beside the strip.
const BACK_W_MM: f32 = 16.6;
/// The strip's cover, 2:3.
const STRIP_COVER_MM: f32 = 7.37;
/// Around the strip's cover, and between it and the text.
const STRIP_PAD_MM: f32 = 1.2;
const STRIP_GAP_MM: f32 = 2.03;
/// Right of the strip's arrow.
const STRIP_END_MM: f32 = 2.7;
/// The rows of ways to get books, below a line of text at the top.
const WAYS_GAP_MM: f32 = 4.4;
/// The most lines a message has under its title.
const LONG_LINES: i32 = 5;

/// The title row and the bottom bar's upper row.
pub(super) struct Frame {
    pub head: PageHeader,
    /// The strip's place.
    pub strip: Rect,
    /// The current book, while the strip shows it.
    pub book: Option<String>,
    pub press: Press,
    /// One level up. None at a view's top.
    pub back: Option<Tile>,
    back_wide: bool,
}
impl Default for Frame {
    fn default() -> Self {
        Self {
            head: PageHeader::new(""),
            strip: Rect::default(),
            book: None,
            press: Press::default(),
            back: None,
            back_wide: false,
        }
    }
}
impl Frame {
    /// What is pressed, for `NormalVisual`.
    pub fn visual_state(&self) -> ([bool; 4], bool, bool) {
        (self.head.pressed(), self.press.is_down(), self.back.as_ref().is_some_and(Tile::is_pressed))
    }
}

/// What Library says in place of a grid with nothing in it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Empty {
    pub title: String,
    /// Under the title, in gray. Empty for none.
    pub line: String,
    pub ways: &'static [Way],
}
impl Empty {
    /// A message of one or two sentences: the first is the title.
    fn split(text: &str) -> Self {
        let (title, line) = match text.split_once(". ") {
            Some((title, line)) => (title, line),
            None => (text.strip_suffix('.').unwrap_or(text), ""),
        };
        Self { title: title.to_owned(), line: line.to_owned(), ways: &[] }
    }
}

impl Books {
    /// Nothing is in the grid.
    pub(super) fn shows_nothing(&self) -> bool {
        self.books.is_empty() && self.folders.is_empty() && self.tiles.is_empty()
    }
    /// There is no book in any library folder, as far as the index knows.
    pub(super) fn no_books(&self) -> bool {
        library::groups::members(&self.collections).is_empty()
    }
    /// What Library says when it has nothing to show, and no scan is on that
    /// may find something (`showing_finding_notice`).
    pub(super) fn empty_library(&self, l10n: L10n) -> Option<Empty> {
        if self.search.is_some() || self.is_home() || !self.shows_nothing() {
            return None;
        }
        let text = |key: &str| l10n.t(key).into_owned();
        if self.missing_shown() {
            // Books can't be sent to a folder that isn't there.
            let line = missing_message(&self.missing_roots, l10n);
            return Some(Empty { title: text("home-empty-title"), line, ways: &[Way::Folders] });
        }
        if self.status_waiting() {
            return Some(Empty { title: text("library-loading-states"), line: String::new(), ways: &[] });
        }
        if self.is_top_level() && self.no_books() {
            let ways: &[Way] = if self.has_catalogs {
                &[Way::Transfer, Way::Folders, Way::Catalogs]
            } else {
                &[Way::Transfer, Way::Folders]
            };
            return Some(Empty { title: text("home-empty-title"), line: text("home-empty-formats"), ways });
        }
        if self.in_groups() {
            return Some(Empty::split(&self.groups_empty_message(l10n)));
        }
        // Nothing can be moved into the store's folder.
        let folder = self.navigation.folder.as_deref();
        let line = if folder.is_none_or(files::is_store_books_folder) {
            String::new()
        } else {
            text("library-empty-folder-line")
        };
        Some(Empty { title: text("library-empty-folder"), line, ways: &[] })
    }
    /// Where Library is: a folder's or group's name, or the view's at its top.
    pub(super) fn library_heading(&self, l10n: L10n) -> String {
        if self.in_groups() {
            return self.breadcrumb_with(l10n).pop().unwrap_or_default();
        }
        match self.navigation.folder.as_deref().filter(|_| !self.is_top_level()) {
            Some(path) => folder_name(path, l10n),
            None => crate::screens::format::browse_label(Browse::Folders, l10n).into_owned(),
        }
    }
    /// Lays out the title row, and the bar's upper row for what is shown now.
    /// Back hides while selecting: Cancel is the way out of that.
    pub(super) fn place_frame(&mut self, t: &Theme) {
        self.status.place(self.screen, t);
        self.frame.head.place(self.screen, t);
        self.frame.head.menu = !self.choosing();
        self.sync_pages();
        // Selecting has a bar as high as this one with its upper row.
        let choosing = self.choosing();
        let back = !self.is_top_level() && !choosing;
        self.frame.book = self.home.resume().filter(|_| !choosing).map(|entry| entry.book.id.clone());
        let beside = self.frame.book.is_some();
        self.place_nav(Place::Library, back || beside || choosing, t);
        let mut row = self.nav.strip().unwrap_or_default();
        if back {
            let (w, gap) = (t.mm(BACK_W_MM), t.sizes.gap);
            let place;
            (place, row) = match self.hand() {
                _ if !beside => (row, Rect::default()),
                Side::Right => {
                    let (back, rest) = row.split_right(w);
                    (back, Rect { w: (rest.w - gap).max(0), ..rest })
                }
                Side::Left => {
                    let (back, rest) = row.split_left(w);
                    (back, Rect { x: rest.x + gap, w: (rest.w - gap).max(0), ..rest })
                }
            };
            if self.frame.back.is_none() || self.frame.back_wide == beside {
                let label = self.l10n.t("library-back");
                let tile = if beside { Tile::new } else { Tile::wide }(Icon::ArrowLeft, label);
                (self.frame.back, self.frame.back_wide) = (Some(tile), !beside);
            }
            self.frame.back.as_mut().unwrap().place(place);
        } else {
            self.frame.back = None;
        }
        self.frame.strip = row;
        self.place_selection(t);
    }
    /// The title row's page buttons follow the pager.
    pub(super) fn sync_pages(&mut self) {
        (self.frame.head.page, self.frame.head.pages) = (self.pager.page, self.pager.pages);
    }
    /// The rows of ways to get books, under what `empty_library` says.
    pub(super) fn place_ways(&mut self, t: &Theme) {
        let Some(empty) = self.empty_library(self.l10n) else {
            self.home_view.ways.clear();
            return;
        };
        let lines = if self.missing_shown() { LONG_LINES } else { 1 };
        let text = self.empty_text(t);
        let y = text[1].y + lines * t.text.detail.line + t.mm(WAYS_GAP_MM);
        let row = Rect { y, h: t.sizes.row_h, ..text[0] };
        let fit = ((self.nav.rect().y - y) / row.h.max(1)).max(1) as usize;
        self.home_view.ways = (0..)
            .zip(empty.ways)
            .take(fit)
            .map(|(i, &way)| WayRow { way, rect: row.moved(0, i * row.h), press: Press::default() })
            .collect();
    }
    /// The title's line and the room under it for the rest.
    fn empty_text(&self, t: &Theme) -> [Rect; 2] {
        let page = self.screen.inset_xy(t.sizes.margin_page, 0);
        let title = Rect { y: self.screen.y + t.sizes.content_y + t.mm(2.7), h: t.text.row_title.line, ..page };
        let y = title.bottom() + t.mm(0.35);
        [title, Rect { y, h: LONG_LINES * t.text.detail.line, ..page }]
    }

    /// The status bar and the title row.
    pub(super) fn draw_head(&mut self, cx: &mut DrawCx) {
        self.draw_status_bar(cx);
        self.frame.head.title = self.library_heading(cx.l10n);
        // An empty place says so below.
        let nothing = self.shows_nothing() && !self.status_waiting();
        self.frame.head.note = if nothing { String::new() } else { self.library_subtitle_with(cx.l10n) };
        // Without the folders.
        let books_only = !self.folders.is_empty() && !self.books.is_empty();
        self.frame.head.note_short =
            if books_only { counted(self.books.len(), CountNoun::Book, cx.l10n) } else { String::new() };
        self.frame.head.draw(cx);
    }
    /// The status bar, and when its time changes.
    pub(super) fn draw_status_bar(&mut self, cx: &mut DrawCx) {
        self.status.time = nav::clock(&self.store);
        self.clock_due = Some(nav::next_minute(std::time::Instant::now()));
        self.status.draw(cx);
    }
    /// `empty_library`'s text and rows.
    pub(super) fn draw_empty(&mut self, cx: &mut DrawCx) {
        let Some(empty) = self.empty_library(cx.l10n) else { return };
        let t = cx.theme;
        let [title, rest] = self.empty_text(t);
        cx.label(&empty.title, t.text.row_title, INK, title, HAlign::Left);
        // Up to the first row.
        let bottom = self.home_view.ways.first().map_or(rest.bottom(), |way| way.rect.y);
        cx.lines(&empty.line, t.text.detail, INK_SOFT, Rect { h: bottom - rest.y, ..rest });
        for row in &self.home_view.ways {
            draw_divider(cx, row.rect);
        }
        self.draw_ways(cx);
    }
    /// The bottom bar's upper row, over the bar.
    pub(super) fn draw_upper_row(&mut self, cx: &mut DrawCx) {
        if let Some(back) = &self.frame.back {
            back.draw(cx);
        }
        let strip = self.frame.strip;
        let Some(entry) = self.home.resume().filter(|_| self.frame.book.is_some()) else { return };
        let (book, status) = (entry.book.clone(), entry.status.clone());
        let t = cx.theme;
        draw_strip_tile(cx, strip);
        let h = t.mm(STRIP_COVER_MM);
        let pad = t.mm(STRIP_PAD_MM);
        let cover = Rect::new(strip.x + pad, strip.y + (strip.h - h) / 2, h * 2 / 3, h);
        draw_cover_fit(cx, &book, cover, Fit::Cover, &self.store, &mut self.thumbnails);
        cx.targets.push(Target::new(strip, Look::Inverted, strip, t.sizes.radius_tile).keeping(cover));

        let reading = Reading::of(&book, &status, cx.l10n);
        let arrow = t.sizes.icon_small;
        let right = strip.right() - t.mm(STRIP_END_MM) - arrow;
        cx.icon(Icon::ChevronRight, Rect::new(right, strip.y, arrow, strip.h), arrow, INK);
        let x = cover.right() + t.mm(STRIP_GAP_MM);
        let (title_h, line_h) = (t.text.strip_title.line, t.text.status.line);
        let title = Rect::new(x, strip.y + (strip.h - title_h - line_h) / 2, right - t.mm(STRIP_GAP_MM) - x, title_h);
        let percent = reading.as_ref().map(Reading::percent).unwrap_or_default();
        // The percentage is centred in the strip, not on the title's line.
        let w = cx.text.width(&percent, t.text.strip_title.style).ceil() as i32 + 1;
        let end = Rect { x: title.right() - w, y: strip.y, w, h: strip.h };
        cx.label(&percent, t.text.strip_title, INK, end, HAlign::Right);
        let title = Rect { w: end.x - t.mm(STRIP_GAP_MM) - x, ..title };
        cx.label(&book.metadata.title, t.text.strip_title, INK, title, HAlign::Left);
        let line = Rect { y: title.bottom(), h: line_h, ..title };
        match reading.map(|r| r.place).filter(|(head, tail)| !head.is_empty() || !tail.is_empty()) {
            Some(place) => draw_name(cx, &place, t.text.status, INK_SOFT, line),
            None => cx.label(&book.metadata.authors, t.text.status, INK_SOFT, line, HAlign::Left),
        }
    }
    /// The strip's cover, for the warm-up.
    pub(super) fn strip_cover(&self, t: &Theme) -> Option<CoverSpec> {
        let book = &self.home.resume()?.book;
        let h = t.mm(STRIP_COVER_MM);
        CoverSpec::of(&book.id, &book.cover, Rect::new(0, 0, h * 2 / 3, h), Fit::Cover)
    }
}
