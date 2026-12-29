//! Home, a list to read from: the current book large, up to four more under
//! it, and the bottom bar. A wide screen has a second column with four more,
//! or, where two don't fit, all of them beside the large book (`HomePlaces`).
//! Without a book to show, the same places say why and offer the ways to get
//! some (`Way`).
//!
//! `refresh_home` decides what goes where, `draw_home` draws it. The books
//! come from `Books::home`, the summary; what the lines say about them is in
//! `Reading`, worded from the details saved with each position. The rows are
//! cells of the shared `Grid`, so covers, touches and menus work as in Library.
use std::borrow::Cow;

use super::cover_draw::draw_cover_fit;
use super::*;
use crate::clock::LocalDateTime;
use crate::i18n::L10n;
use crate::library::home::{Entry, Status};
use crate::screens::format;
use crate::screens::nav::{self, Place};
use crate::ui::layout::list_columns;
use crate::ui::theme::{BAR, INK_OFF, INK_SOFT, LineStyle};
use crate::ui::widgets::{BarLook, Mark, draw_chapter_bar, draw_progress, first_fitting};

/// Most rows in a column.
const ROWS: usize = 4;
/// The rows a synopsis takes the place of in the second column.
const SYNOPSIS_ROWS: usize = 2;
/// How much higher than the large cover the second column starts.
const COLUMN_UP_MM: f32 = 1.2;
/// The large cover's height; every cover is 2:3.
const LEAD_COVER_MM: f32 = 38.6;
/// A row's cover, and the square behind a way's icon as wide as it.
const ROW_COVER_MM: f32 = 14.73;
/// Under a synopsis, at least.
const SYNOPSIS_BELOW_MM: f32 = 1.7;
/// The large book's share of a wide screen without room for two columns.
const LEAD_SHARE: i32 = 55;
/// Between two texts at the ends of a line.
const ENDS_GAP_MM: f32 = 2.7;

/// A way to get books, offered while there are none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Transfer,
    Folders,
    Catalogs,
}

#[derive(Debug)]
pub(super) struct WayRow {
    pub way: Way,
    pub rect: Rect,
    pub press: Press,
}

/// Home's layout and touch state.
#[derive(Default)]
pub(super) struct HomeView {
    /// The large book.
    pub lead_id: Option<String>,
    /// All of it, which opens it.
    pub lead: Rect,
    pub lead_cover: Rect,
    pub lead_press: Press,
    /// Where its synopsis is, when that isn't beside its cover.
    pub synopsis: Option<Rect>,
    /// What Home says in place of a book, as it is laid out.
    pub message: Option<HomeMessage>,
    pub ways: Vec<WayRow>,
    /// The news (`news`), a row of its own while there is some.
    pub news: Option<Rect>,
    pub news_press: Press,
}
impl HomeView {
    /// What is pressed, for `NormalVisual`.
    pub fn visual_state(&self) -> (bool, bool, Option<usize>) {
        (self.lead_press.is_down(), self.news_press.is_down(), self.ways.iter().position(|w| w.press.is_down()))
    }
}

/// Where Home's parts go.
struct HomePlaces {
    lead: Rect,
    synopsis: Option<Rect>,
    /// Under the large book, then from the top of the second column; beside it
    /// where there is only one.
    rows: Vec<Rect>,
}
impl HomePlaces {
    /// In `page`, whose large cover is `cover_h` high. `synopsis`: the large
    /// book has one, which a second column starts with.
    fn new(screen: Rect, page: Rect, cover_h: i32, synopsis: bool, t: &Theme) -> Self {
        let s = &t.sizes;
        let columns = page.columns(list_columns(screen, page.w, t), s.margin_page);
        let beside = columns.len() == 1 && screen.w > screen.h;
        // One row at least, so there is a place for what to do next.
        let rows = |column: Rect, y: i32| {
            let fit = ((page.bottom() - y) / s.row_h).clamp(1, ROWS as i32);
            (0..fit).map(move |i| Rect { y: y + i * s.row_h, h: s.row_h, ..column })
        };
        if beside {
            // Under the large book there is one row at most.
            let lead = Rect { w: page.w * LEAD_SHARE / 100, h: cover_h, ..page };
            let x = lead.right() + s.margin_page;
            // The first one's cover starts level with the large one.
            let y = page.y - (s.row_h - t.mm(ROW_COVER_MM)) / 2;
            return Self { lead, synopsis: None, rows: rows(Rect { x, w: page.right() - x, ..page }, y).collect() };
        }
        let lead = Rect { h: cover_h, ..columns[0] };
        let mut places: Vec<Rect> = rows(columns[0], lead.bottom() + s.margin_page).collect();
        let mut text = None;
        if let Some(&second) = columns.get(1) {
            let taken = if synopsis { SYNOPSIS_ROWS } else { 0 };
            let top = page.y - t.mm(COLUMN_UP_MM);
            places.extend(rows(second, top).skip(taken));
            let line = LeadText::synopsis_style(t).line;
            let lines = (top + SYNOPSIS_ROWS as i32 * s.row_h - t.mm(SYNOPSIS_BELOW_MM) - page.y) / line;
            text = synopsis.then_some(Rect { h: lines * line, ..second });
        }
        Self { lead, synopsis: text, rows: places }
    }
}

impl Books {
    /// What Home says when it has no book to show. The worker marks the Home
    /// of an unscanned, empty index complete, and the Library counts include
    /// empty folders: only a finished scan of these folders says there are no
    /// books.
    pub(super) fn home_message(&self) -> Option<HomeMessage> {
        if self.home_view.lead_id.is_some() || !self.books.is_empty() {
            return None;
        }
        if !self.home.books.is_empty() {
            return Some(HomeMessage::OpenLibrary);
        }
        // Building Home failed: nothing is known either way.
        if !self.home.complete && !self.scanning {
            return Some(HomeMessage::OpenLibrary);
        }
        let scanned = !self.scanning && self.scanned.as_ref() == Some(&self.roots);
        let unapplied = self.changes.last().is_some_and(|(revision, _)| *revision > self.worker_home_revision);
        Some(if scanned && self.pending_home.is_none() && !unapplied {
            if self.missing_roots.is_empty() { HomeMessage::NoBooks } else { HomeMessage::FolderMissing }
        } else {
            HomeMessage::Finding
        })
    }
    /// Scan results can change Home's message without changing its books.
    pub(super) fn redraw_home_message(&mut self, cx: &mut EventCx) {
        if self.is_home() && self.reader.is_none() && self.home_message() != self.home_view.message {
            self.refresh(cx.theme);
            cx.redraw();
        }
    }
    /// The bottom bar for the page Books is on; `upper`: with a row for the
    /// strip.
    pub(super) fn place_nav(&mut self, open: Place, upper: bool, t: &Theme) {
        self.nav.open = Some(open.index());
        self.nav.place(self.screen, upper, t);
    }
    /// Takes today's reading in again for the Stats button. Not while a book
    /// is open: its writer updates the summary when it goes idle, so it is
    /// current only once the reader is dropped.
    pub(super) fn reload_stats_label(&mut self) -> bool {
        self.reader.is_none() && nav::reload_stats(&mut self.nav, &self.store)
    }
    /// The large book: the one in progress, else the first of those under it.
    pub(super) fn home_lead(&self) -> Option<&Entry> {
        self.home.resume().or_else(|| self.home_others(1).into_iter().next())
    }
    /// The recent books, or the ones to start with while there are none.
    fn home_others(&self, limit: usize) -> Vec<&Entry> {
        if !self.home_recent_books {
            return Vec::new();
        }
        let recents = self.home.recents(limit);
        if recents.is_empty() { self.home.shelf(limit) } else { recents }
    }
    pub(super) fn refresh_home(&mut self, t: &Theme) {
        let s = &t.sizes;
        self.status.place(self.screen, t);
        self.place_nav(Place::Home, false, t);
        self.folders.clear();
        self.shared_names.clear();
        self.tiles.clear();

        let top = self.status.rect().bottom() + t.mm(3.45);
        let page =
            Rect::new(self.screen.x + s.margin_page, top, self.screen.w - 2 * s.margin_page, self.nav.rect().y - top);
        let cover_h = t.mm(LEAD_COVER_MM).min(page.h);
        let HomePlaces { lead, synopsis, rows } =
            HomePlaces::new(self.screen, page, cover_h, self.lead_synopsis().is_some(), t);
        let fit = rows.len();
        let told = self.news.first().is_some();
        // The news takes the last row's place, or the one after the last.
        let room = if told { fit - 1 } else { fit };

        let lead_id = self.home_lead().map(|e| e.book.id.clone());
        let mut others: Vec<Book> = Vec::new();
        for entry in self.home_others(fit + 1) {
            if others.len() < room && Some(&entry.book.id) != lead_id.as_ref() {
                others.push(entry.book.clone());
            }
        }
        self.home_view.lead_id = lead_id;
        self.books = ShownBooks::Home(others);
        self.grid = Grid::new(self.books.len(), 1, self.books.len());
        self.grid.place_cells(rows[..self.books.len()].to_vec());

        self.home_view.message = self.home_message();
        let ways: &[Way] = match self.home_view.message {
            Some(HomeMessage::NoBooks) if self.has_catalogs => &[Way::Transfer, Way::Folders, Way::Catalogs],
            Some(HomeMessage::NoBooks) => &[Way::Transfer, Way::Folders],
            // Books can't be sent to a folder that isn't there.
            Some(HomeMessage::FolderMissing) => &[Way::Folders],
            _ => &[],
        };
        self.home_view.ways = ways
            .iter()
            .take(room)
            .enumerate()
            // Without books the news is over the ways to get some.
            .map(|(i, &way)| WayRow { way, rect: rows[i + usize::from(told)], press: Press::default() })
            .collect();
        self.home_view.news = told.then(|| rows[self.books.len()]);
        // Alone, with all rows beside it, it has the width.
        let alone = self.books.is_empty() && self.home_view.ways.is_empty() && !told && rows[0].y < lead.bottom();
        self.home_view.lead = if alone { Rect { w: page.w, ..lead } } else { lead };
        self.home_view.synopsis = synopsis;
        self.home_view.lead_cover = Rect::new(page.x, page.y, cover_h * 2 / 3, cover_h);
        self.prioritize();
    }
    /// The covers Home's first draw will load: the large one first, then the
    /// rows'. Shared geometry with `draw_home` guarantees cache hits.
    pub(super) fn home_covers(&self, t: &Theme) -> Vec<CoverSpec> {
        if !self.is_home() {
            return Vec::new();
        }
        let mut specs = Vec::new();
        if let Some(book) = self.home_view.lead_id.as_ref().and_then(|id| self.book(id)) {
            let cover = self.home_view.lead_cover;
            specs.extend(CoverSpec::of(&book.id, &book.cover, cover, lead_cover_fit(cover)));
        }
        for (i, cell) in self.grid.cells() {
            if let Some(book) = self.grid_book(i) {
                specs.extend(CoverSpec::of(&book.id, &book.cover, home_row_cover(cell, t), Fit::Cover));
            }
        }
        specs
    }
    /// The saved synopsis excerpt, when it is the large book's at its
    /// current file stamp: any other record waits for a read.
    pub(super) fn lead_synopsis(&self) -> Option<&str> {
        let entry = self.home_lead()?;
        let saved = self.home_synopsis.as_ref()?;
        (saved.id == entry.book.id && saved.stamp == entry.book.stamp && !saved.text.is_empty())
            .then_some(saved.text.as_str())
    }

    /// Starts Home's synopsis read for `book`: only when the book has one,
    /// nothing saved matches and no read is already running (at most one at
    /// a time). The book file is never read on the UI thread.
    pub(super) fn start_synopsis_read(&mut self, book: &Book) {
        if self.synopsis_read.is_some() || book.metadata.synopsis != Some(true) {
            return;
        }
        if self.home_synopsis.as_ref().is_some_and(|s| s.id == book.id && s.stamp == book.stamp) {
            return;
        }
        self.synopsis_read = synopsis::start(&self.store, book, &self.worker.waker());
    }

    /// Starts a read for the large book, when one is needed: on every
    /// refresh of Home.
    pub(super) fn ensure_synopsis_read(&mut self) {
        let Some(book) = self.home_lead().map(|e| e.book.clone()) else { return };
        self.start_synopsis_read(&book);
    }

    /// Takes a finished read: remembers it (the thread saved the record
    /// too), redraws Home when the text is for the large book, and starts
    /// the next book's read. A result for a book that is no longer the large
    /// one is dropped from the screen, not from the file.
    pub(super) fn take_synopsis(&mut self, cx: &mut EventCx) {
        let Some(read) = &mut self.synopsis_read else { return };
        let Some(text) = read.take() else { return };
        let (id, stamp) = (read.id.clone(), read.stamp.clone());
        self.synopsis_read = None;
        self.home_synopsis = Some(crate::store::Synopsis { id, stamp, text });
        if self.is_home() && self.reader.is_none() && self.lead_synopsis().is_some() {
            cx.redraw();
            self.place_synopsis(cx);
        }
        self.ensure_synopsis_read();
    }
    /// Gives a synopsis that came later its place in the second column, where
    /// it takes that of some rows: not while a touch or a panel is on one.
    pub(super) fn place_synopsis(&mut self, cx: &mut EventCx) {
        let waits = self.touching || self.overlay_open() || self.reader.is_some() || !self.is_home();
        if waits || self.home_view.synopsis.is_some() || !self.has_columns(cx.theme) || self.lead_synopsis().is_none() {
            return;
        }
        self.refresh(cx.theme);
        cx.redraw();
    }
    /// Home has a second column.
    pub(super) fn has_columns(&self, t: &Theme) -> bool {
        list_columns(self.screen, self.screen.w - 2 * t.sizes.margin_page, t) > 1
    }

    /// Home, up to the bottom bar.
    pub(super) fn draw_home(&mut self, cx: &mut DrawCx) {
        self.draw_status_bar(cx);
        if self.home_view.lead_id.is_some() {
            self.draw_lead(cx);
        } else if let Some(message) = self.home_view.message {
            draw_message(cx, message, self.home_view.lead, self.home_view.lead_cover);
        }
        for (i, cell) in self.grid.cells() {
            self.draw_home_row(cx, i, cell);
        }
        let lead_top = self.home_view.lead.y;
        for row in &self.home_view.ways {
            if row.rect.y > lead_top {
                draw_divider(cx, row.rect);
            }
        }
        self.draw_ways(cx);
        if let Some((rect, news)) = self.home_view.news.zip(self.news.row(cx.l10n)) {
            if rect.y > lead_top {
                draw_divider(cx, rect);
            }
            let look = IconRow { icon: news.icon, titles: &news.titles, line: &news.line, on: true, opens: true };
            look.draw(cx, rect, self.home_view.news_press.is_down());
        }
    }

    /// The rows that get books, on Home and in an empty Library, without the
    /// dividers above them.
    pub(super) fn draw_ways(&self, cx: &mut DrawCx) {
        for row in &self.home_view.ways {
            let (icon, title, line) = match row.way {
                Way::Transfer => (Icon::Wifi, "home-send-books", "home-send-books-line"),
                Way::Folders => (Icon::FolderTile, "home-choose-folders", "home-choose-folders-line"),
                Way::Catalogs => (Icon::Library, "settings-page-catalogs", "home-catalogs-line"),
            };
            let on = row.way != Way::Folders || !Store::library_folders_overridden();
            let line = cx.l10n.fmt(line, &[("device", crate::platform::device_name().into())]);
            let look = IconRow { icon, titles: &[cx.l10n.t(title).into_owned()], line: &line, on, opens: false };
            look.draw(cx, row.rect, row.press.is_down());
        }
    }

    /// The large book: its cover, and beside it the title, the author and
    /// the synopsis from the top, the place in it at the bottom.
    fn draw_lead(&mut self, cx: &mut DrawCx) {
        let Some(entry) = self.home_lead() else { return };
        let (book, status) = (entry.book.clone(), entry.status.clone());
        let pinned = entry.is_pinned() && self.home.resume().is_none();
        let t = cx.theme;
        let cover = self.home_view.lead_cover;
        draw_cover_fit(cx, &book, cover, lead_cover_fit(cover), &self.store, &mut self.thumbnails);
        draw_press(cx, cover, self.home_view.lead_press.is_down());
        if pinned {
            draw_pinned_badge(cx, cover);
        }
        let text = LeadText::area(self.home_view.lead, cover, t);
        let lines = cx.text.line_starts(&book.metadata.title, t.text.book_title.style, text.w).len();
        let author = author_line(&book, cx.l10n);
        let reading = Reading::of(&book, &status, cx.l10n);
        let at = LeadText::at(text, lines, author.is_some(), reading.is_some(), t);
        cx.lines(&book.metadata.title, t.text.book_title, INK, at.title);
        if let Some(author) = author {
            cx.label(&author, t.text.author, INK_SOFT, at.author, HAlign::Left);
        }
        if let Some(synopsis) = self.lead_synopsis() {
            let place = self.home_view.synopsis.unwrap_or(at.synopsis);
            cx.lines(synopsis, LeadText::synopsis_style(t), INK_SOFT, place);
        }
        let Some(reading) = reading else {
            cx.label(&cx.l10n.t("home-start-reading"), t.text.row_title, INK, at.place, HAlign::Left);
            if let Some(added) = added_text(&book, cx.l10n) {
                cx.label(&added, t.text.detail, INK_SOFT, at.left, HAlign::Left);
            }
            return;
        };
        let place = draw_ends(cx, at.place, t.text.row_title, INK, &reading.percent());
        draw_name(cx, &reading.place, t.text.row_title, INK, place);
        let look = BarLook::default();
        let bar = look.pieces(&reading.marks, at.bar.w, t);
        draw_chapter_bar(cx, at.bar, &bar, reading.at(), look);
        cx.label(&reading.left, t.text.detail, INK_SOFT, at.left, HAlign::Left);
    }

    /// A book under the large one, in the grid's cell `cell`.
    fn draw_home_row(&mut self, cx: &mut DrawCx, i: usize, cell: Rect) {
        let t = cx.theme;
        let Some(book) = self.books.get(&self.index.books, i) else { return };
        let Some(entry) = self.home.books.iter().find(|e| e.book.id == book.id) else { return };
        if cell.y > self.home_view.lead.y {
            draw_divider(cx, cell);
        }
        let cover = home_row_cover(cell, t);
        draw_cover(cx, book, cover, &self.store, &mut self.thumbnails, None);
        draw_press(cx, cover, self.grid.pressed() == Some(i));
        if entry.status.finished {
            draw_finished_badge(cx, cover);
        }
        if entry.is_pinned() {
            draw_pinned_badge(cx, cover);
        }
        let title = &book.metadata.title;
        let author = author_line(book, cx.l10n).unwrap_or_default();
        let Some(reading) = Reading::of(book, &entry.status, cx.l10n) else {
            let [first, second, _] = row_lines(cell, false, t);
            cx.label(title, t.text.row_title, INK, first, HAlign::Left);
            cx.label(&author, t.text.detail, INK_SOFT, second, HAlign::Left);
            return;
        };
        let [first, second, bar] = row_lines(cell, true, t);
        let rest = draw_ends(cx, first, t.text.row_title, INK, &reading.percent());
        cx.label(title, t.text.row_title, INK, rest, HAlign::Left);
        let rest = draw_ends(cx, second, t.text.detail, INK_SOFT, &reading.left);
        if reading.place.0.is_empty() && reading.place.1.is_empty() {
            cx.label(&author, t.text.detail, INK_SOFT, rest, HAlign::Left);
        } else {
            draw_name(cx, &reading.place, t.text.detail, INK_SOFT, rest);
        }
        draw_progress(cx, bar, reading.at(), BarLook::default());
    }
}

/// What Home says in place of books.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HomeMessage {
    /// No book known yet, and a scan is due or running.
    Finding,
    /// A finished scan found nothing.
    NoBooks,
    /// A finished scan found nothing, and a library folder is missing.
    FolderMissing,
    /// There are books, but none for Home.
    OpenLibrary,
}
impl HomeMessage {
    /// Its title, the line under it and the text under that.
    pub(super) fn texts(self, l10n: L10n) -> [Cow<'static, str>; 3] {
        let keys = match self {
            Self::Finding => ["home-looking-title", "home-looking-line", "home-looking-note"],
            Self::NoBooks => ["home-empty-title", "home-empty-line", "home-empty-formats"],
            Self::FolderMissing => ["home-empty-title", "", "home-folder-missing"],
            Self::OpenLibrary => ["home-open-library-prompt", "", ""],
        };
        keys.map(|key| if key.is_empty() { Cow::Borrowed("") } else { l10n.t(key) })
    }
}

/// Home's message, in the large book's places.
fn draw_message(cx: &mut DrawCx, message: HomeMessage, lead: Rect, cover: Rect) {
    let t = cx.theme;
    cx.fill(cover, BAR);
    cx.icon(Icon::BookOpenLarge, cover, t.mm(8.6), INK_SOFT);
    let [title, line, note] = message.texts(cx.l10n);
    let area = LeadText::area(lead, cover, t);
    let lines = cx.text.line_starts(&title, t.text.book_title.style, area.w).len();
    let at = LeadText::at(area, lines, !line.is_empty(), true, t);
    cx.lines(&title, t.text.book_title, INK, at.title);
    cx.label(&line, t.text.author, INK_SOFT, at.author, HAlign::Left);
    // Nothing is at the bottom, so the note has all the room.
    let note_rect = Rect { h: area.bottom() - at.synopsis_y, y: at.synopsis_y, ..area };
    cx.lines(&note, LeadText::synopsis_style(t), INK_SOFT, note_rect);
}

/// How far a started book is read, in words.
pub(super) struct Reading {
    /// The chapter as the reader's bars split it (the head gives way first),
    /// or the page. Empty when the book was only read elsewhere.
    pub place: (String, String),
    /// "7 h 30 min left", or in pages.
    pub left: String,
    /// In hundredths of a percent.
    progress: u32,
    marks: Vec<Mark>,
}
impl Reading {
    /// None for a book that isn't started.
    pub(super) fn of(book: &Book, status: &Status, l10n: L10n) -> Option<Self> {
        if status.finished && !status.rereading {
            let place = (l10n.t("home-book-finished").into_owned(), String::new());
            return Some(Self { place, left: String::new(), progress: 10_000, marks: Vec::new() });
        }
        if !status.has_position {
            return None;
        }
        let mut reading = Self {
            place: Default::default(),
            left: String::new(),
            progress: status.progress.min(10_000),
            marks: Vec::new(),
        };
        let Some(info) = &status.reading_info else { return Some(reading) };
        let chapter = info.chapter(&book.metadata.title);
        let pages = info.pages();
        if let Some((head, tail)) = chapter {
            reading.place = (head.to_owned(), tail.to_owned());
        } else if let Some((page, pages)) = pages {
            let args = [("page", grouped(page, l10n).into()), ("pages", grouped(pages, l10n).into())];
            reading.place.0 = l10n.fmt("home-page-of", &args);
        }
        // A comic has no reading speed, and its pages say more.
        let has_chapters = chapter.is_some() || !info.marks.is_empty();
        let time = info.book_minutes.filter(|_| has_chapters).map(|minutes| {
            let time = format::minutes_left(minutes, info.estimated, l10n);
            l10n.fmt("home-time-left", &[("time", time.into())])
        });
        let in_pages = || pages.map(|(page, pages)| l10n.count("reader-bar-pages-left", pages - page));
        reading.left = time.or_else(in_pages).unwrap_or_default();
        let mark = |&(at, level): &(u16, u8)| Mark { at: f32::from(at) / 10_000.0, level: level.into() };
        reading.marks = info.marks.iter().map(mark).collect();
        Some(reading)
    }
    pub(super) fn percent(&self) -> String {
        format!("{}%", self.progress / 100)
    }
    /// The same as a fraction, for the bar.
    pub(super) fn at(&self) -> f32 {
        self.progress as f32 / 10_000.0
    }
}

fn grouped(n: usize, l10n: L10n) -> String {
    crate::screens::stats::grouped(n as u64, l10n)
}

/// The author, or for a book without one (a comic often) its number in its
/// series.
fn author_line(book: &Book, l10n: L10n) -> Option<String> {
    let authors = book.metadata.authors.trim();
    if !authors.is_empty() {
        return Some(authors.to_owned());
    }
    let number = library::series_number(&book.metadata.series_index);
    (!number.is_empty()).then(|| l10n.fmt("home-volume", &[("number", number.into())]))
}

/// "Added: today", by the file's date as Recently added sorts. None without one.
fn added_text(book: &Book, l10n: L10n) -> Option<String> {
    let added = Some(book.stamp.modified_secs).filter(|&s| s > 0).and_then(LocalDateTime::at)?;
    let when = format::ago(added, LocalDateTime::now()?, l10n);
    Some(l10n.fmt("home-added", &[("when", when.into())]))
}

/// Where the large book's texts go, beside its cover.
#[derive(Clone, Copy, Debug)]
pub(super) struct LeadText {
    pub title: Rect,
    pub author: Rect,
    /// As many whole lines as fit, two at least, or empty.
    pub synopsis: Rect,
    synopsis_y: i32,
    /// The chapter and the percentage.
    pub place: Rect,
    pub bar: Rect,
    pub left: Rect,
}
impl LeadText {
    fn area(lead: Rect, cover: Rect, t: &Theme) -> Rect {
        let x = cover.right() + t.sizes.margin_page;
        Rect { x, w: lead.right() - x, ..lead }
    }
    /// A synopsis has lines a little closer than `detail` elsewhere.
    pub(super) fn synopsis_style(t: &Theme) -> LineStyle {
        LineStyle { line: t.mm(3.22), ..t.text.detail }
    }
    /// `reading`: with a bar under the chapter; else "Start reading" is there.
    pub(super) fn at(area: Rect, title_lines: usize, author: bool, reading: bool, t: &Theme) -> Self {
        let text = &t.text;
        // The title's capitals start level with the cover, the last line's
        // letters end level with it.
        let title_h = title_lines.clamp(1, 3) as i32 * text.book_title.line;
        let title = Rect { y: area.y - t.mm(1.0), h: title_h, ..area };
        let author_h = if author { t.mm(1.0) + text.author.line } else { 0 };
        let author = Rect { y: title.bottom() + t.mm(1.0), h: text.author.line, ..area };
        let left = Rect { y: area.bottom() + t.mm(0.7) - text.detail.line, h: text.detail.line, ..area };
        let bar = Rect { y: left.y - t.mm(1.0) - t.sizes.bar_line, h: t.sizes.bar_line, ..area };
        let under = if reading { bar.y - t.mm(1.2) } else { left.y - t.mm(0.4) };
        let place = Rect { y: under - text.row_title.line, h: text.row_title.line, ..area };
        let synopsis_y = title.bottom() + author_h + t.mm(1.35);
        let line = Self::synopsis_style(t).line;
        let lines = (place.y - t.mm(SYNOPSIS_BELOW_MM) - synopsis_y).max(0) / line;
        let lines = if lines < 2 { 0 } else { lines };
        let synopsis = Rect { y: synopsis_y, h: lines * line, ..area };
        Self { title, author, synopsis, synopsis_y, place, bar, left }
    }
}

/// The large cover is prepared in the size it has here.
pub(super) fn lead_cover_fit(rect: Rect) -> Fit {
    if crate::library::covers::needs_hero(rect.w.max(1) as u32, rect.h.max(1) as u32) { Fit::Hero } else { Fit::Cover }
}

/// A row under its divider.
fn row_inner(cell: Rect, t: &Theme) -> Rect {
    let d = t.sizes.divider;
    Rect { y: cell.y + d, h: cell.h - d, ..cell }
}

/// The cover in a row, or the square of its width behind an icon.
pub(super) fn home_row_cover(cell: Rect, t: &Theme) -> Rect {
    let inner = row_inner(cell, t);
    let h = t.mm(ROW_COVER_MM);
    Rect::new(inner.x, inner.y + (inner.h - h) / 2, h * 2 / 3, h)
}

/// A row's title, second line and bar, centred together; without a bar the
/// first two are.
fn row_lines(cell: Rect, bar: bool, t: &Theme) -> [Rect; 3] {
    let inner = row_inner(cell, t);
    let x = home_row_cover(cell, t).right() + t.sizes.gap_row;
    let w = inner.right() - x;
    let (first, second) = (t.text.row_title.line, t.text.detail.line);
    let (gap, bar_h) = (t.mm(1.2), t.sizes.bar_line);
    let h = first + second + if bar { gap + bar_h } else { 0 };
    let y = inner.y + (inner.h - h) / 2;
    [Rect::new(x, y, w, first), Rect::new(x, y + first, w, second), Rect::new(x, y + first + second + gap, w, bar_h)]
}

pub(in crate::screens) fn draw_divider(cx: &mut DrawCx, cell: Rect) {
    cx.fill(Rect { h: cx.theme.sizes.divider, ..cell }, LINE);
}

/// A pressed book: its cover's outline, thicker.
pub(super) fn draw_press(cx: &mut DrawCx, cover: Rect, pressed: bool) {
    if pressed {
        cx.canvas.stroke_rounded_rect(cover, 0.0, (2 * cx.theme.border) as f32, INK);
        cx.hint(cover, RefreshMode::Fast);
    } else {
        cx.hint(cover, RefreshMode::Ui);
    }
}

/// A row that isn't a book: an icon on a square, a title and a line.
struct IconRow<'a> {
    icon: Icon,
    /// The first that fits shows.
    titles: &'a [String],
    line: &'a str,
    on: bool,
    /// Ends in ›.
    opens: bool,
}
impl IconRow<'_> {
    fn draw(&self, cx: &mut DrawCx, cell: Rect, pressed: bool) {
        let t = cx.theme;
        let place = home_row_cover(cell, t);
        let square = place.center_box(place.w, place.w);
        let (fill, ink) = if pressed { (INK_FILL, PAPER) } else { (BAR, if self.on { INK } else { INK_OFF }) };
        cx.canvas.fill_rounded_rect(square, t.sizes.radius_tile as f32, fill);
        if pressed {
            cx.hint(square, RefreshMode::Fast);
        }
        cx.icon(self.icon, square, t.sizes.icon, ink);
        let [mut first, mut second, _] = row_lines(cell, false, t);
        if self.opens {
            let arrow = t.sizes.icon_small;
            cx.icon(Icon::ChevronRight, Rect::new(first.right() - arrow, cell.y, arrow, cell.h), arrow, INK);
            first.w -= arrow + t.sizes.gap_row;
            second.w = first.w;
        }
        // More lines of either where the row is narrow, still centred.
        let shown = first_fitting(cx.text, self.titles, t.text.row_title.style, first.w);
        let [(title_style, title_h), (line_style, line_h)] = row_texts(cx.text, [shown, self.line], first.w, cell.h, t);
        let (title, line) = if self.on { (INK, INK_SOFT) } else { (INK_OFF, INK_OFF) };
        if title_h + line_h > t.text.row_title.line + t.text.detail.line {
            first = Rect { y: (first.y + second.bottom() - title_h - line_h) / 2, h: title_h, ..first };
            second = Rect { y: first.bottom(), h: line_h, ..second };
            cx.lines(shown, title_style, title, first);
        } else {
            cx.label(shown, title_style, title, first, HAlign::Left);
        }
        cx.lines(self.line, line_style, line, second);
    }
}

/// How the title and the line of a row are set, `w` wide, and how high each
/// is: closer together where that keeps them in a row `h` high.
pub(super) fn row_texts(
    text: &mut crate::gfx::TextRenderer,
    said: [&str; 2],
    w: i32,
    h: i32,
    t: &Theme,
) -> [(LineStyle, i32); 2] {
    let styles = [t.text.row_title, t.text.detail];
    let lines = [0, 1].map(|i| text.line_starts(said[i], styles[i].style, w).len().max(1) as i32);
    let set = |styles: [LineStyle; 2]| [0, 1].map(|i| (styles[i], lines[i] * styles[i].line));
    let normal = set(styles);
    if normal[0].1 + normal[1].1 <= h {
        return normal;
    }
    set(styles.map(|style| LineStyle { line: style.line * 9 / 10, ..style }))
}

/// Draws `end` at the right of `rect`; returns what is left of the line.
fn draw_ends(cx: &mut DrawCx, rect: Rect, style: LineStyle, gray: u8, end: &str) -> Rect {
    if end.is_empty() {
        return rect;
    }
    let w = (cx.text.width(end, style.style).ceil() as i32 + 1).min(rect.w);
    cx.label(end, style, gray, Rect { x: rect.right() - w, w, ..rect }, HAlign::Right);
    Rect { w: rect.w - w - cx.theme.mm(ENDS_GAP_MM), ..rect }
}

/// A chapter's name in one line: its head is cut short before its tail.
pub(super) fn draw_name(cx: &mut DrawCx, (head, tail): &(String, String), style: LineStyle, gray: u8, rect: Rect) {
    let tail_w = if tail.is_empty() { 0 } else { cx.text.width(tail, style.style).ceil() as i32 + 1 };
    let head_w = cx.text.width(head, style.style).ceil() as i32 + 1;
    if tail_w == 0 || head_w + tail_w <= rect.w || tail_w > rect.w * 3 / 4 {
        cx.label(&format!("{head}{tail}"), style, gray, rect, HAlign::Left);
        return;
    }
    // Shorten the head here, so the tail follows it without a gap.
    let cuts: Vec<usize> = head.char_indices().map(|(i, _)| i).collect();
    let line = |cut: usize| format!("{}…{tail}", head[..cut].trim_end());
    let fit = cuts.partition_point(|&cut| (cx.text.width(&line(cut), style.style).ceil() as i32) < rect.w);
    let cut = cuts.get(fit.saturating_sub(1)).copied().unwrap_or(0);
    cx.label(&line(cut), style, gray, rect, HAlign::Left);
}
