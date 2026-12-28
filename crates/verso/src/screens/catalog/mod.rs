//! One catalog open: its lists as pages of rows, a search, and a book's page
//! (`book`). `Catalogs` is the page that lists the catalogs.
//!
//! The lists are a stack of `Level`s: a tap on a folder or a search adds one,
//! Back takes one off, and from the first it leaves. A page of the server's
//! and the pages it fills here are one row of pages (`pages`), and turning past
//! the end asks the server for the next.
//!
//! What is on the page stays until the answer is there (`Pending`), and a
//! request that failed is shown over it (`Failed`) and goes away with Back.
//! Fetches run on short-lived threads (`worker`); only the newest request's
//! answer counts, so a late one never lands on another page.
//!
//! Downloads run on [`crate::opds::downloads::Downloads`], shared through the
//! store; the page wakes it when it opens and follows its `Status::revision`.
//! An open catalog holds Wi-Fi in Automatic mode, but not asleep.
//!
//! Levels keep their parsed feeds until those pass [`STACK_BYTES`]; then the
//! first ones keep only their address, and Back asks for it again. Turning the
//! screen goes back to the Library: the page is not in `RelayoutState`.
mod book;
mod files;
pub(in crate::screens) mod frame;
mod pages;
mod picker;
mod rows;
mod worker;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use crate::geom::{Point, Rect};
use crate::i18n::L10n;
use crate::opds::downloads::{Download, Downloads, Key, Status};
use crate::opds::feed::{Acquisition, ENTRY_LIMIT, Entry, EntryKind, Feed, Search};
use crate::opds::opensearch::Template;
use crate::platform::wifi::Hold;
use crate::platform::{KeyAction, TextInput, Waker};
use crate::screens::about_book::cover_size;
use crate::screens::books::list_grid;
use crate::screens::searched::draw_nothing;
use crate::screens::{Action, EventCx, Screen};
use crate::store::{Catalog as SavedCatalog, Store};
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{BAR, INK_SOFT, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::page_header::{Dates, HeaderEvent};
use crate::ui::widgets::{Grid, GridEvent, Keyboard, SearchField, SearchFieldEvent, Tile};

use book::{Act, BookPage, BookState};
use frame::{Frame, FrameEvent, SearchTile, tapped};
pub use picker::Catalogs;
use rows::Row;
pub use worker::FetchFail;
use worker::{Ask, Got, Service, Worker};

/// The most parsed-feed bytes the levels keep: titles, entries and the links
/// they retain.
const STACK_BYTES: usize = 2 * 1024 * 1024;
/// Try again under what went wrong: its place, its height, and the room beside
/// its label.
const RETRY_TOP_MM: f32 = 15.07;
const RETRY_H_MM: f32 = 6.94;

/// The bytes a parsed feed retains: titles, authors, summaries and every
/// retained link's href, plus the `Vec` storage
/// behind them (capacity, not length: a vector that grew then shrank still
/// holds its allocation) and each entry's own storage.
fn feed_bytes(feed: &Feed) -> usize {
    let mut bytes = std::mem::size_of::<Feed>();
    bytes += feed.title.len();
    bytes += feed.next.as_deref().map_or(0, str::len);
    bytes += feed.previous.as_deref().map_or(0, str::len);
    bytes += feed.up.as_deref().map_or(0, str::len);
    bytes += feed.start.as_deref().map_or(0, str::len);
    bytes += match &feed.search {
        Some(Search::Template(t)) => t.as_str().len() + std::mem::size_of::<Template>(),
        Some(Search::Description(u)) => u.capacity(),
        None => 0,
    };
    bytes += feed.entries.capacity() * std::mem::size_of::<Entry>();
    for entry in &feed.entries {
        bytes += std::mem::size_of::<Entry>();
        bytes += entry.id.capacity() + entry.title.capacity();
        bytes += entry.summary.as_deref().map_or(0, str::len);
        bytes += entry.series.as_deref().map_or(0, str::len);
        bytes += entry.language.as_deref().map_or(0, str::len);
        bytes += entry.cover.as_deref().map_or(0, str::len);
        bytes += entry.thumbnail.as_deref().map_or(0, str::len);
        bytes += entry.authors.capacity() * std::mem::size_of::<String>();
        bytes += entry.subjects.capacity() * std::mem::size_of::<String>();
        bytes += entry.authors.iter().chain(&entry.subjects).map(String::capacity).sum::<usize>();
        match &entry.kind {
            EntryKind::Navigation { href } => bytes += href.capacity(),
            EntryKind::Publication { acquisitions } => {
                bytes += acquisitions.capacity() * std::mem::size_of::<Acquisition>();
                for acquisition in acquisitions {
                    bytes += std::mem::size_of::<Acquisition>();
                    bytes += acquisition.href.capacity();
                    bytes += acquisition.title.as_deref().map_or(0, str::len);
                }
            }
        }
    }
    bytes
}

/// A list on the way to the page that shows.
struct Level {
    url: String,
    /// The feed's name, unless `named`.
    title: String,
    /// The title is not the server's: the catalog's own name, or the words
    /// searched for.
    named: bool,
    /// It lists what a search found.
    found: bool,
    /// None before the first answer, and when the levels grew too big.
    feed: Option<Arc<Feed>>,
    /// The feed's rows, built once.
    rows: Vec<Row>,
    /// The first entry on the page shown.
    first: usize,
    /// The screens turned before this page of the server's, when known.
    before: Option<usize>,
    /// How to search from here.
    search: Option<Search>,
}

impl Level {
    fn new(url: String, title: String, named: bool) -> Self {
        Self { url, title, named, found: false, feed: None, rows: Vec::new(), first: 0, before: None, search: None }
    }

    fn take(&mut self, feed: Feed) {
        let title = feed.title.trim();
        if !self.named && !title.is_empty() {
            self.title = title.to_owned();
        }
        self.rows = feed.entries.iter().map(Row::of).collect();
        // A template that makes no address is no search.
        self.search = feed.search.clone().filter(|search| match search {
            Search::Template(template) => template.search_url("x").is_some(),
            Search::Description(_) => true,
        });
        self.feed = Some(Arc::new(feed));
    }

    fn bytes(&self) -> usize {
        let rows = self.rows.iter().map(|row| std::mem::size_of::<Row>() + row.name.capacity() + row.line.capacity());
        self.feed.as_ref().map_or(0, |feed| feed_bytes(feed)) + rows.sum::<usize>()
    }
}

/// Where the answer to a request goes.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    /// A level deeper: a folder, or what a search `found`.
    Into { title: String, found: bool },
    /// The server's next page of the same list, or the one before.
    Turn { later: bool },
    /// The level that shows, for the first time or again.
    Here,
}

struct Pending {
    id: u64,
    url: String,
    step: Step,
}

/// A request that failed, shown over the level it was made from.
struct Failed {
    fail: FetchFail,
    url: String,
    step: Step,
}

/// Search while its keyboard is open.
struct Typing {
    field: SearchField,
    keyboard: Keyboard,
}

/// The page of a catalog that shows: how deep its list is, that list and its
/// first row, or a book's text and its page.
type Shown = (usize, String, usize, Option<usize>);

pub struct Catalog {
    screen: Rect,
    store: Store,
    service: Arc<Service>,
    feeds: Worker,
    descriptions: Worker,
    covers: Worker,
    /// As it was when the page opened. Its id keys the downloads.
    saved: SavedCatalog,
    /// What the catalog is called.
    name: String,
    downloads: Arc<Downloads>,
    /// The downloads as the page shows them.
    status: Status,
    /// The first list first; never empty.
    levels: Vec<Level>,
    pending: Option<Pending>,
    failed: Option<Failed>,
    /// The search description being fetched, and the level it is for.
    asking: Option<(u64, usize)>,
    typing: Option<Box<Typing>>,
    book: Option<BookPage>,
    pending_cover: Option<u64>,
    /// The file last asked for of each book, for Try again.
    chosen: HashMap<String, usize>,
    frame: Frame,
    search: SearchTile,
    retry: Tile,
    grid: Grid,
    /// The page last counted (`Screen::take_page_change`).
    counted: Shown,
    /// Wi-Fi is held while the page is open.
    hold: Option<Hold>,
    waker: Waker,
}

impl Catalog {
    pub fn new(t: &Theme, screen: Rect, store: Store, waker: Waker, catalog: SavedCatalog) -> Self {
        let (service, downloads) = (Service::new(&store, &catalog), store.catalog_downloads());
        Self::with(t, screen, store, waker, service, catalog, downloads)
    }

    fn with(
        t: &Theme,
        screen: Rect,
        store: Store,
        waker: Waker,
        service: Arc<Service>,
        catalog: SavedCatalog,
        downloads: Arc<Downloads>,
    ) -> Self {
        let l10n = store.l10n();
        let name = picker::name_of(&catalog);
        let url = catalog.url.trim().to_owned();
        let worker = || Worker::new(service.clone(), waker.clone());
        let mut retry = Tile::choice(l10n.t("common-try-again"));
        retry.ground = BAR;
        let mut this = Self {
            screen,
            feeds: worker(),
            descriptions: worker(),
            covers: worker(),
            saved: catalog,
            status: downloads.status(),
            downloads,
            levels: vec![Level::new(url.clone(), name.clone(), true)],
            pending: None,
            failed: None,
            asking: None,
            typing: None,
            book: None,
            pending_cover: None,
            chosen: HashMap::new(),
            frame: Frame::new(&store, name.clone()),
            search: SearchTile::new(l10n.fmt("catalog-search-in", &[("name", name.as_str().into())])),
            retry,
            grid: Grid::new(0, 1, 1),
            counted: Shown::default(),
            hold: service.hold_wifi(),
            name,
            store,
            service,
            waker,
        };
        // The records of finished downloads load on the download thread.
        this.downloads.activate(&this.waker);
        this.request(url, Step::Here, t);
        this.counted = this.shown();
        this
    }

    /// Which page shows. Not the grid's: that has fewer rows over a keyboard.
    fn shown(&self) -> Shown {
        let top = self.top();
        (self.levels.len(), top.url.clone(), top.first, self.book.as_ref().map(BookPage::page))
    }

    fn top(&self) -> &Level {
        self.levels.last().expect("a level")
    }

    fn top_mut(&mut self) -> &mut Level {
        self.levels.last_mut().expect("a level")
    }

    /// The level whose search is used here: a list without one of its own is
    /// searched from the one above it.
    fn search_level(&self) -> Option<usize> {
        self.levels.iter().rposition(|level| level.search.is_some())
    }

    fn is_loading(&self) -> bool {
        self.pending.is_some() || self.asking.is_some()
    }

    fn place(&mut self, t: &Theme) {
        let l10n = self.store.l10n();
        if let Some(book) = &mut self.book {
            book.place(&mut self.frame, self.screen, t, l10n);
            return;
        }
        let row = self.frame.place(self.screen, self.search_level().is_some(), t);
        self.search.place(row);
        let mut area = self.frame.area(self.screen, t);
        if let Some(typing) = &mut self.typing {
            typing.keyboard.place(self.screen, t);
            typing.field.place(typing.keyboard.head(t));
            area.h = typing.keyboard.rect().y - area.y;
        }
        let level = self.levels.last().expect("a level");
        if level.feed.as_ref().is_some_and(|feed| feed.truncated) {
            area.h -= 2 * t.text.detail.line + t.sizes.gap;
        }
        self.grid = list_grid(self.screen, area, level.rows.len(), t.sizes.list_row_h, t);
        self.grid.page = self.grid.page_of(level.first);
        self.sync_head(t);
    }

    /// The title, and the page buttons with where the list is.
    fn sync_head(&mut self, _t: &Theme) {
        let l10n = self.store.l10n();
        let loading = self.is_loading();
        let level = self.levels.last().expect("a level");
        let title = match self.failed.as_ref().map(|failed| &failed.step) {
            Some(Step::Into { title, .. }) => title.clone(),
            _ => level.title.clone(),
        };
        let mut dates = None;
        if self.failed.is_none()
            && self.typing.is_none()
            && let Some(feed) = &level.feed
        {
            let (at, here) = (self.grid.page, self.grid.pages().max(1));
            let (earlier, later) = (at > 0 || feed.previous.is_some(), at + 1 < here || feed.next.is_some());
            if earlier || later {
                let label = match pages::spot(feed, level.before, at, self.per_page()) {
                    _ if loading => l10n.t("catalog-loading").into_owned(),
                    Some(spot) => count(spot, l10n),
                    None => String::new(),
                };
                // Nothing to turn while a page is on its way.
                dates = Some(Dates::of_pages(label, earlier && !loading, later && !loading));
            }
        }
        let note = if loading && dates.is_none() { l10n.t("catalog-loading").into_owned() } else { String::new() };
        let head = &mut self.frame.head;
        (head.title, head.dates, head.note) = (title, dates, note);
    }

    /// The rows a screen has.
    fn per_page(&self) -> usize {
        self.grid.paging().per_page.max(1)
    }

    /// Asks for `url`, in place of anything asked for before.
    fn request(&mut self, url: String, step: Step, t: &Theme) {
        self.stop_asking();
        let id = self.feeds.request(Ask::Feed(url.clone()));
        self.pending = Some(Pending { id, url, step });
        self.place(t);
    }

    /// A level that was let go has nothing to show once what stood in the way
    /// of its list is gone: asks for it again.
    fn ask_again(&mut self, t: &Theme) {
        if self.top().feed.is_none() && self.failed.is_none() && !self.is_loading() {
            let url = self.top().url.clone();
            self.request(url, Step::Here, t);
        }
    }

    fn stop_asking(&mut self) {
        self.feeds.cancel();
        self.descriptions.cancel();
        (self.pending, self.asking) = (None, None);
    }

    fn receive_feed(&mut self, t: &Theme) -> bool {
        let Some((id, answer)) = self.feeds.receive() else { return false };
        let Some(Pending { url, step, .. }) = self.pending.take_if(|pending| pending.id == id) else { return false };
        match answer {
            Ok(Got::Feed(feed)) => {
                self.failed = None;
                self.arrive(*feed, url, step);
            }
            Ok(_) => return false,
            Err(fail) => self.failed = Some(Failed { fail, url, step }),
        }
        self.place(t);
        true
    }

    /// A list is here: a level deeper, or in place of the one that shows.
    fn arrive(&mut self, feed: Feed, url: String, step: Step) {
        let rows = self.per_page();
        let known = feed.previous.is_none().then_some(0);
        match step {
            Step::Into { title, found } => {
                let level = Level { found, before: known, ..Level::new(url, title, found) };
                self.levels.push(level);
            }
            Step::Turn { later } => {
                let new = pages::screens(feed.entries.len(), rows);
                let level = self.top_mut();
                let old = level.feed.as_ref().map_or(0, |feed| pages::screens(feed.entries.len(), rows));
                let turned = if later {
                    level.before.map(|before| before + old)
                } else {
                    level.before.and_then(|before| before.checked_sub(new))
                };
                level.before = known.or(turned);
                // Going back, its last screen comes first.
                level.first = if later { 0 } else { usize::MAX };
                level.url = url;
            }
            Step::Here => {
                let level = self.top_mut();
                level.before = known.or(level.before);
            }
        }
        let level = self.top_mut();
        level.take(feed);
        self.shed();
    }

    /// Drops feeds from the first level on until the rest fit [`STACK_BYTES`].
    /// The one that shows stays.
    fn shed(&mut self) {
        let mut total: usize = self.levels.iter().map(Level::bytes).sum();
        let last = self.levels.len() - 1;
        for level in &mut self.levels[..last] {
            if total <= STACK_BYTES {
                return;
            }
            total -= level.bytes();
            (level.feed, level.rows) = (None, Vec::new());
        }
    }

    /// One step up: out of the panel of files, a book, a page that didn't
    /// answer or a list; from the first list, out of the catalog. A folder still on its way
    /// isn't opened, and the page stays.
    fn back(&mut self, t: &Theme) -> Action {
        let l10n = self.store.l10n();
        if self.book.as_mut().is_some_and(|book| book.close_panel(l10n)) {
            return Action::None;
        }
        if self.book.take().is_some() {
            self.covers.cancel();
            self.pending_cover = None;
            self.place(t);
            return Action::None;
        }
        let opening = self.pending.as_ref().map(|pending| &pending.step);
        let deeper = self.failed.as_ref().map(|failed| &failed.step).or(opening);
        // What was let go of the list it came from is asked for again.
        let deeper = matches!(deeper, Some(Step::Into { .. }));
        let stays = deeper || (self.failed.is_some() && self.top().feed.is_some());
        self.failed = None;
        self.stop_asking();
        if stays {
            self.ask_again(t);
            self.place(t);
            return Action::None;
        }
        if self.levels.len() == 1 {
            return Action::Pop;
        }
        self.levels.pop();
        self.ask_again(t);
        self.place(t);
        Action::None
    }

    /// The screen after this one or before it, of this page of the server's or
    /// the next.
    fn turn(&mut self, later: bool, t: &Theme) {
        if self.is_loading() || self.failed.is_some() {
            return;
        }
        let to = if later { self.grid.page + 1 } else { self.grid.page.wrapping_sub(1) };
        if to < self.grid.pages() {
            self.top_mut().first = self.grid.first_item(to);
            self.grid.page = to;
            self.sync_head(t);
            return;
        }
        let Some(feed) = &self.top().feed else { return };
        let link = if later { feed.next.clone() } else { feed.previous.clone() };
        if let Some(url) = link {
            self.request(url, Step::Turn { later }, t);
        }
    }

    /// A row was tapped.
    fn open(&mut self, index: usize, t: &Theme) {
        let Some(entry) = self.top().feed.as_ref().and_then(|feed| feed.entries.get(index)).cloned() else { return };
        self.typing = None;
        if let Some(href) = entry.navigation_href() {
            let title = entry.title.trim().to_owned();
            self.request(href.to_owned(), Step::Into { title, found: false }, t);
            return;
        }
        self.stop_asking();
        let id = entry.record_id();
        let state = BookState::of(&self.status, &self.saved.id, &id);
        let picture = entry.thumbnail.clone().or_else(|| entry.cover.clone());
        self.pending_cover = picture.map(|url| self.covers.request(Ask::Cover(url, cover_size(t))));
        self.book = Some(BookPage::new(&entry, state, self.chosen.get(&id).copied(), t, self.store.l10n()));
        self.place(t);
    }

    /// A button of the book's page.
    fn act(&mut self, act: Act, cx: &mut EventCx) -> Action {
        let Some(book) = &mut self.book else { return Action::None };
        let entry = book.entry.record_id();
        match act {
            Act::Download(acquisition) => {
                book.chose(acquisition);
                if let Some(file) = book.entry.acquisitions().get(acquisition) {
                    let job = Download::from_entry(&self.saved.id, &book.entry, file);
                    self.chosen.insert(entry, acquisition);
                    self.downloads.download(job, &self.waker);
                    self.receive_status(cx.theme);
                }
                Action::None
            }
            Act::Stop => {
                self.downloads.cancel(&Key { catalog: self.saved.id.clone(), entry });
                self.receive_status(cx.theme);
                Action::None
            }
            Act::Open => self.open_downloaded(cx),
        }
    }

    /// Opens the downloaded book as the library has it now: it may have been
    /// renamed or deleted since. Right after a download the library may not
    /// have published it yet, and then it is the book the download added. The
    /// page stays until `App` has opened it, which it may refuse.
    fn open_downloaded(&mut self, cx: &mut EventCx) -> Action {
        let Some(page) = &mut self.book else { return Action::None };
        let entry = page.entry.record_id();
        let status = self.downloads.status();
        let added = status.downloaded_book(&self.saved.id, &entry);
        let id = status.book(&self.saved.id, &entry).or(added.map(|book| book.id.as_str()));
        let published = self.store.running_library_worker().and_then(|worker| worker.current_nowait());
        let book = match &published {
            Some(library) => library.books.iter().find(|book| Some(book.id.as_str()) == id && book.available),
            None => added.filter(|book| Some(book.id.as_str()) == id),
        };
        if let Some(book) = book {
            return Action::OpenBook(Box::new(book.clone()));
        }
        if published.is_some() {
            // Without its record a new download shows how it goes.
            self.downloads.forget_entry(&Key { catalog: self.saved.id.clone(), entry });
            page.set_state(BookState::Gone);
            self.place(cx.theme);
        }
        cx.redraw();
        Action::None
    }

    fn receive_cover(&mut self) -> bool {
        let Some((id, answer)) = self.covers.receive() else { return false };
        if self.pending_cover.take_if(|pending| *pending == id).is_none() {
            return false;
        }
        let (Some(book), Ok(Got::Cover(Some(cover)))) = (&mut self.book, answer) else { return false };
        book.cover = Some(cover);
        true
    }

    /// How far the books on the page are, at the end of their rows.
    fn ends(&self) -> Vec<String> {
        self.grid.cells().iter().map(|&(i, _)| self.end(i)).collect()
    }

    fn end(&self, index: usize) -> String {
        let entry = self.top().feed.as_ref().and_then(|feed| feed.entries.get(index));
        match entry.filter(|entry| matches!(entry.kind, EntryKind::Publication { .. })) {
            Some(entry) => BookState::of(&self.status, &self.saved.id, &entry.record_id()).label(self.store.l10n()),
            None => String::new(),
        }
    }

    /// Takes in how the downloads go. Whether that changes what shows. Rows
    /// stay as they are, so a touch on one goes on.
    fn receive_status(&mut self, t: &Theme) -> bool {
        if self.downloads.revision() == self.status.revision {
            return false;
        }
        let before = self.ends();
        self.status = self.downloads.status();
        let Some(book) = &mut self.book else { return self.ends() != before };
        let state = BookState::of(&self.status, &self.saved.id, &book.entry.record_id());
        // Its record is only being forgotten.
        let gone = book.state == BookState::Gone && matches!(state, BookState::Available | BookState::InLibrary);
        if gone || book.state == state {
            return false;
        }
        book.set_state(state);
        self.place(t);
        true
    }

    /// Search was tapped: the keyboard, or first what the catalog says about
    /// how to search it.
    fn ask_search(&mut self, t: &Theme) {
        let Some(at) = self.search_level() else { return };
        match self.levels[at].search.clone() {
            Some(Search::Description(url)) => {
                if self.asking.is_none() {
                    self.stop_asking();
                    self.asking = Some((self.descriptions.request(Ask::Description(url)), at));
                    self.sync_head(t);
                }
            }
            _ => self.type_words(t),
        }
    }

    fn receive_description(&mut self, cx: &mut EventCx) -> bool {
        let Some((id, answer)) = self.descriptions.receive() else { return false };
        let Some((_, at)) = self.asking.take_if(|(asked, _)| *asked == id) else { return false };
        match answer {
            Ok(Got::Description(template)) => {
                let usable = template.filter(|template| template.search_url("x").is_some());
                let found = usable.is_some();
                if let Some(level) = self.levels.get_mut(at) {
                    level.search = usable.map(Search::Template);
                }
                if found && self.book.is_none() {
                    self.type_words(cx.theme);
                }
            }
            Ok(_) => {}
            Err(fail) => {
                let what = cx.l10n.t("catalog-search-failed");
                cx.toast_error(format!("{what}. {}", fail.message(cx.l10n)));
            }
        }
        if self.typing.is_none() {
            self.ask_again(cx.theme);
        }
        self.place(cx.theme);
        true
    }

    fn type_words(&mut self, t: &Theme) {
        // A list on its way would take the keyboard's place.
        self.stop_asking();
        // The keyboard takes the rest of a touch that is on a button.
        let end = Gesture::Cancel(Point::default());
        self.frame.on_gesture(&end);
        self.search.on_gesture(&end);
        self.retry.on_gesture(&end);
        self.failed = self.failed.take().filter(|_| self.top().feed.is_none());
        let mut keyboard = Keyboard::new(&self.store);
        keyboard.set_head(t.sizes.strip_h);
        keyboard.visible = true;
        self.typing = Some(Box::new(Typing { field: SearchField::new(self.search.label.clone()), keyboard }));
        self.place(t);
    }

    fn stop_typing(&mut self, t: &Theme) {
        self.typing = None;
        self.ask_again(t);
        self.place(t);
    }

    fn edit(&mut self, input: &TextInput, t: &Theme) {
        match input {
            TextInput::Submit => self.submit(t),
            TextInput::Dismiss => self.stop_typing(t),
            _ => {
                if let Some(typing) = &mut self.typing {
                    typing.field.edit(input);
                }
            }
        }
    }

    /// Looks for the words typed; without any the keyboard only closes.
    fn submit(&mut self, t: &Theme) {
        let Some(typing) = self.typing.take() else { return };
        let words = typing.field.value().split_whitespace().collect::<Vec<_>>().join(" ");
        let template = self.search_level().and_then(|at| match &self.levels[at].search {
            Some(Search::Template(template)) => Some(template),
            _ => None,
        });
        let url = template.filter(|_| !words.is_empty()).and_then(|template| template.search_url(&words));
        match url {
            Some(url) => {
                let title = self.store.l10n().fmt("catalog-search-for", &[("words", words.into())]);
                self.request(url, Step::Into { title, found: true }, t);
            }
            None => self.stop_typing(t),
        }
    }

    /// Everything a touch can change without an action.
    fn pressed(&self) -> impl PartialEq + use<> {
        let typing = self.typing.as_ref().map(|typing| {
            let field = (typing.field.is_pressed(), typing.field.value().to_owned());
            (typing.keyboard.visual_state(), typing.keyboard.rect(), field)
        });
        let shown = (self.levels.len(), self.grid.page, self.is_loading(), self.failed.is_some());
        (
            self.frame.pressed(),
            (self.search.is_pressed(), self.retry.is_pressed(), self.grid.pressed()),
            shown,
            typing,
            self.book.as_ref().map(BookPage::pressed),
        )
    }

    fn gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let t = cx.theme;
        if self.typing.is_some() {
            self.touch_typing(&g, t);
            return Action::None;
        }
        match self.frame.on_gesture(&g) {
            Some(FrameEvent::Back) => return self.back(t),
            // Over a panel the battery is only a place beside it.
            Some(FrameEvent::Leave(Action::OpenTopDrawer)) if self.book.as_ref().is_some_and(BookPage::has_panel) => {}
            Some(FrameEvent::Leave(action)) => return action,
            None => {}
        }
        if let Some(book) = &mut self.book {
            let act = book.on_gesture(&g, &self.frame, t, self.store.l10n());
            return act.map_or(Action::None, |act| self.act(act, cx));
        }
        if self.search_level().is_some() && self.search.on_gesture(&g) {
            self.ask_search(t);
            return Action::None;
        }
        if let Some(failed) = &self.failed {
            if tapped(self.retry.on_gesture(&g)) && self.pending.is_none() {
                let (url, step) = (failed.url.clone(), failed.step.clone());
                self.request(url, step, t);
            }
            return Action::None;
        }
        if let Some(HeaderEvent::Step { later }) = self.frame.head.on_gesture(&g, t) {
            self.turn(later, t);
        }
        if let Gesture::Swipe { dir: dir @ (Direction::Left | Direction::Right), .. } = g {
            self.turn(dir == Direction::Left, t);
        }
        if let Some(GridEvent::Tapped(i) | GridEvent::LongPressed(i)) = self.grid.on_gesture(&g) {
            self.open(i, t);
        }
        Action::None
    }

    /// The keyboard and its field take what starts on them. The rows still
    /// open, and a tap on nothing closes the keyboard.
    fn touch_typing(&mut self, g: &Gesture, t: &Theme) {
        let Some(typing) = &mut self.typing else { return };
        if !typing.keyboard.is_listing() && typing.field.on_gesture(g, t) == Some(SearchFieldEvent::Clear) {
            typing.field.edit(&TextInput::Clear);
        }
        let before = typing.keyboard.rect();
        if let Some(input) = typing.keyboard.on_gesture_inside(g, t) {
            if typing.keyboard.rect() != before {
                self.place(t);
            }
            if let Some(input) = input {
                self.edit(&input, t);
            }
            return;
        }
        if let Some(GridEvent::Tapped(i) | GridEvent::LongPressed(i)) = self.grid.on_gesture(g) {
            self.open(i, t);
        } else if matches!(g, Gesture::Tap(_)) {
            self.stop_typing(t);
        }
    }

    fn draw_list(&mut self, cx: &mut DrawCx, area: Rect) {
        let t = cx.theme;
        let level = self.levels.last().expect("a level");
        let Some(feed) = &level.feed else { return };
        if feed.entries.is_empty() {
            let (title, line) = match level.found {
                true => (cx.l10n.t("library-search-nothing"), cx.l10n.t("search-nothing-line")),
                false => (cx.l10n.t("library-empty-folder"), "".into()),
            };
            draw_nothing(cx, area, &title, &line);
            return;
        }
        rows::draw(cx, &self.grid, &level.rows, |i| self.end(i));
        if feed.truncated && self.typing.is_none() {
            let note = cx.l10n.fmt("catalog-truncated", &[("limit", ENTRY_LIMIT.into())]);
            let h = 2 * t.text.detail.line;
            cx.lines(&note, t.text.detail, INK_SOFT, Rect { y: area.bottom() - h - t.sizes.gap, h, ..area });
        }
    }

    /// What happened, what to check, and Try again.
    fn draw_failed(&mut self, cx: &mut DrawCx, area: Rect) {
        let Some(failed) = &self.failed else { return };
        let t = cx.theme;
        let (title, line) = failed.fail.explain(&self.name, &failed.url, cx.l10n);
        draw_nothing(cx, area, &title, &line);
        if self.typing.is_some() {
            return;
        }
        let more = cx.text.line_starts(&line, t.text.detail.style, area.w).len().clamp(1, 3) as i32 - 1;
        let (y, h) = (area.y + t.mm(RETRY_TOP_MM) + more * t.text.detail.line, t.mm(RETRY_H_MM));
        let w = self.retry.choice_width(cx.text, t);
        self.retry.place(Rect::new(area.x, y, w, h));
        // Lower than a finger needs.
        let out = (t.target - h).max(0) / 2;
        self.retry.reach(Rect::new(area.x, y - out, w, h + 2 * out));
        self.retry.draw(cx);
    }
}

/// "2 of 9", "12/123" where that is too long, or "2" when only that is known.
fn count(spot: pages::Spot, l10n: L10n) -> String {
    let page = spot.page.saturating_add(1);
    match spot.pages {
        Some(pages) if pages < 100 => {
            l10n.fmt("pager-counter", &[("current", page.to_string().into()), ("total", pages.to_string().into())])
        }
        Some(pages) => format!("{page}/{pages}"),
        None => page.to_string(),
    }
}

impl Screen for Catalog {
    fn name(&self) -> &'static str {
        "Catalogue"
    }

    fn fills_canvas(&self) -> bool {
        true
    }

    fn take_page_change(&mut self) -> bool {
        let shown = self.shown();
        let changed = shown != self.counted;
        self.counted = shown;
        self.book.as_mut().is_some_and(BookPage::take_panel_turned) || changed
    }

    fn allows_top_drawer(&self) -> bool {
        self.typing.is_none()
    }

    fn top_drawer_opened(&mut self, cx: &mut EventCx) {
        if self.book.as_mut().is_some_and(|book| book.close_panel(cx.l10n)) {
            cx.redraw();
        }
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        if let Some(book) = &mut self.book {
            book.draw(cx, &mut self.frame);
            return;
        }
        self.frame.draw_top(cx);
        self.frame.head.draw(cx);
        let area = self.frame.area(self.screen, cx.theme);
        if self.failed.is_some() {
            self.draw_failed(cx, area);
        } else {
            self.draw_list(cx, area);
        }
        match &self.typing {
            Some(typing) => {
                typing.keyboard.draw(cx);
                typing.field.draw(cx, true, "");
            }
            None => {
                self.frame.draw_bar(cx);
                if self.search_level().is_some() {
                    self.search.draw(cx);
                }
            }
        }
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let before = self.pressed();
        let action = self.gesture(g, cx);
        // What a tap does can change more than what shows pressed.
        if g.ends_touch() || self.pressed() != before {
            cx.redraw();
        }
        action
    }

    fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) -> Action {
        match &mut self.book {
            Some(book) => book.on_key(key),
            None if self.typing.is_some() => return Action::None,
            None => self.turn(key.step() > 0, cx.theme),
        }
        cx.redraw();
        Action::None
    }

    fn on_text_input(&mut self, input: &TextInput, cx: &mut EventCx) -> bool {
        if self.typing.is_none() {
            return false;
        }
        self.edit(input, cx.theme);
        cx.redraw();
        true
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let mut changed = self.receive_feed(cx.theme);
        changed |= self.receive_description(cx);
        changed |= self.receive_cover();
        changed |= self.receive_status(cx.theme);
        if changed {
            cx.redraw();
        }
    }

    fn busy(&self) -> bool {
        self.is_loading() || self.pending_cover.is_some()
    }

    fn deadline(&self) -> Option<Instant> {
        self.frame.deadline()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if self.frame.on_tick(cx.now) {
            cx.redraw();
        }
        Action::None
    }

    fn on_sleep(&mut self) {
        self.hold = None;
    }

    fn on_wake(&mut self, _now: Instant) {
        self.frame.reload();
        if self.hold.is_none() {
            self.hold = self.service.hold_wifi();
        }
    }

    /// Today's reading is in the bottom bar.
    fn stats_were_reset(&mut self, cx: &mut EventCx) {
        self.frame.reload();
        cx.redraw();
    }

    /// Back from Settings, where the hand or the catalog's login may have
    /// changed, or from a book that didn't open.
    fn on_return(&mut self, cx: &mut EventCx) {
        let saved = self.store.catalogs().iter().find(|catalog| catalog.id == self.saved.id).cloned();
        if let Some(saved) = saved.filter(|saved| *saved != self.saved) {
            // Its address and login are in every request: start over.
            *self = Self::new(cx.theme, self.screen, self.store.clone(), self.waker.clone(), saved);
        }
        self.frame.reload();
        self.place(cx.theme);
        self.on_background(cx);
        cx.redraw();
    }
}

#[cfg(test)]
mod tests;
