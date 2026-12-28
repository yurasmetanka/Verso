//! Paginated library, engine-independent discovery, and the existing reader flow.
//!
//! Library shows covers or, in List, rows (`rows`), which Search has too; Home
//! has its own rows. Grid changes refresh with `Clean`, which cleans the
//! old covers away, and with `Ui` where there are none.
//!
//! Children: `refreshing` (what Library and Search show), `search_page`,
//! `frame` (Library around its grid), `panels` (its two side panels),
//! `held_place` (what held folders and groups offer), `question` and `jump`
//! (two more panels), `selection`, `moving` with its page `move_page`,
//! `navigation`, `opening` (books and the reader's replies), `actions` (what
//! held books offer, naming with `name_field`, deleting), `gesture`,
//! `screen` (`impl Screen`, `draw`), `sheets`, `text` and `cover_draw`;
//! `rg -n '^//!'` lists the rest.
use crate::document::{
    FontFace, Layout, Typography,
    thread::{Command, Reply, Worker},
};
use crate::geom::{Point, Rect};
use crate::gfx::{Family, HAlign, Icon, TextStyle, Weight};
use crate::i18n::L10n;
use crate::library::{
    self, Book, Cover, LibraryIndex, PathChange,
    collections::{self, Collections, Navigation},
    covers, files,
    groups::{Browse, Groups},
    home::Summary,
    previews::Previews,
    search::{self, Scope, SearchCache},
    sleep,
    sort::{self, Ranks, Sort},
    worker::{
        DeleteOperation, DeleteRequest, DeleteResult, LISTED_STATES, MarkFinishedRequest, MarkFinishedResult, Snapshot,
        WarmRequest, WarmResult, WarmTile, Worker as LibraryWorker,
    },
};
use crate::page_layout::PageLayout;
use crate::platform::{RefreshMode, TextInput};
use crate::screens::reader::{Leave, Reader};
use crate::screens::styled_sheet::StyledSheet;
use crate::screens::update::{OfferEvent, OfferSheet, UpdateScreen};
use crate::screens::{Action, EventCx, RelayoutState, SEARCH_DEBOUNCE, Screen, SleepArt};
use crate::store::{
    BookState, FolderPreview, LibraryView, SleepOrder, SleepShow, Store,
    navigation::{Choices, Writer as NavigationWriter},
};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_FILL, INK2, LINE, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::{
    BottomBar, BusyDots, Button, ButtonKind, Grid, GridEvent, Keyboard, KeyboardState, MenuEvent, Pager, PopupMenu,
    Sheet, StatusBar,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use verso_update::check::Offer;

mod action_bar;
mod actions;
pub mod amazon;
mod browse;
mod cover_draw;
mod folder_tile;
mod frame;
mod gesture;
mod held_place;
mod home;
mod jump;
mod move_page;
mod moving;
mod name_field;
mod navigation;
mod opening;
pub(in crate::screens) use opening::book_layout;
mod panels;
mod progress;
mod question;
mod refreshing;
pub mod resume;
mod rows;
mod same_name;
mod screen;
mod search_page;
mod selection;
mod sheets;
mod synopsis;
mod text;
mod thumbnails;
use browse::{GroupTile, Part};
pub(crate) use cover_draw::cover_title_style;
use cover_draw::{
    cover_labels, draw_cover, draw_finished_badge, draw_number_badge, draw_pinned_badge, format_tag, grid_cover_rect,
    grid_folder_rect,
};
pub(in crate::screens) use cover_draw::{cover_outline, draw_title_card};
use frame::Frame;
use home::{CrashSheet, HomeView, Way, WayRow};
pub(in crate::screens) use home::{draw_divider, draw_lines};
use jump::{JumpEvent, JumpPanel};
use move_page::MoveVisual;
use moving::{Moving, PasteEnd};
use name_field::{NameEvent, NameField, NameOperation};
pub use navigation::relayout_stack;
pub use opening::KeptReader;
use panels::{BrowseChoice, BrowsePanel, HeldPanel, HeldTile, PanelEvent};
use question::{ConfirmRequest, Question, Stage};
pub(in crate::screens) use rows::list_grid;
use rows::{Items, library_area, library_grid};
use same_name::{SameName, SameNamePanel};
use search_page::SearchSession;
use selection::Selection;
#[cfg(test)]
pub(super) use sheets::fit_samples;
use sheets::refresh_sheet_page;
pub(crate) use sheets::{Choice, ConfirmDelete, Details, synopsis_html};
use text::{
    CountNoun, counted, folder_delete_message, folder_name, folder_subtitle, listed, missing_message, path_tail,
    smart_counts, status,
};
use thumbnails::{CoverSpec, Fit, Thumbnails};

/// Untouched this long with the library settled, books likely to be opened
/// next are laid out in the background.
const PRELAYOUT_IDLE: std::time::Duration = std::time::Duration::from_secs(5);
/// Idle time on Home before the library's first page is prepared.
const WARM_IDLE: std::time::Duration = std::time::Duration::from_secs(1);
/// Below this charge, unless charging, nothing is laid out in the background.
const PRELAYOUT_MIN_BATTERY: u8 = 20;
/// How long a "Counting…" panel stays before the count replaces it, even when
/// the count takes a few milliseconds. The panel is drawn over the cleanup of
/// the menu row or button just pressed; a third refresh of that area while
/// those two run can leave the panel's grayed-out Delete tile on the screen.
const COUNT_SETTLE: std::time::Duration = std::time::Duration::from_millis(750);
/// What a touch on Home, Library or Search changed, compared before and
/// after it (see `Books::normal_visual_state`).
#[derive(PartialEq)]
struct NormalVisual {
    frame: ([bool; 4], bool, bool),
    home: (bool, bool, Option<usize>),
    nav: Option<usize>,
    scanning: bool,
    overlay: bool,
    selection: Option<(usize, Option<usize>)>,
    moving: Option<MoveVisual>,
    search: Option<(KeyboardState, bool, Option<usize>)>,
    page: usize,
    grid: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Target {
    Book(String),
    Folder(PathBuf),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BookAction {
    Details,
    Synopsis,
    MarkFinished,
    MarkUnfinished,
    MarkDidNotFinish,
    PinToHome,
    UnpinFromHome,
    RemoveFromHome,
    Select,
    Move,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FolderAction {
    Search,
    Select,
    MarkAll(bool),
    Rename,
    Move,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroupAction {
    Search,
    MarkAll(bool),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum MenuTarget {
    Book(String, Vec<BookAction>),
    Folder(PathBuf, Vec<FolderAction>),
    /// A group's key, and that of a series whose heading was held in it.
    Group(String, Option<String>, Vec<GroupAction>),
    /// The words of an earlier search.
    Search(String),
}

/// A menu or sheet over Home, Library or Search; one at a time, and it
/// takes every touch until it closes.
// Books holds one, so the variants' sizes don't matter.
#[allow(clippy::large_enum_variant)]
enum Overlay {
    /// A held book's, folder's, group's or earlier search's actions.
    Menu(MenuTarget, HeldPanel),
    /// What Library shows, in what order and how; Search's sort and scope.
    Browse(BrowsePanel),
    /// Which catalogue to open, when several exist.
    Catalogs(Vec<crate::store::Catalog>, PopupMenu),
    /// Go to a letter or a page.
    Jump(JumpPanel),
    Details(Details),
    /// A book's synopsis, opened from its menu.
    Synopsis(StyledSheet),
    /// Whether to reset the reading statistics of a book (its id).
    ResetStats(ConfirmDelete<String>),
    /// Something asked in a side panel.
    Ask(Question<ConfirmRequest>),
    /// A move found a name taken.
    SameName(SameNamePanel),
    /// A folder's name, being typed.
    Name(NameField),
    Offer(OfferSheet),
    Crash(CrashSheet),
}

/// The books currently shown in the grid: Home holds its summary's copies,
/// while Library and Search index `Books::index.books` without cloning.
///
/// Any write to `Books::index` clears `Indexed` via [`ShownBooks::clear_indexed`]
/// so stale positions are never read before `refresh()` rebuilds them.
enum ShownBooks {
    Home(Vec<Book>),
    Indexed(Vec<usize>),
}

impl Default for ShownBooks {
    fn default() -> Self {
        Self::Home(Vec::new())
    }
}

impl ShownBooks {
    fn len(&self) -> usize {
        match self {
            Self::Home(books) => books.len(),
            Self::Indexed(indices) => indices.len(),
        }
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn clear_indexed(&mut self) {
        if let Self::Indexed(indices) = self {
            indices.clear();
        }
    }
    fn get<'a>(&'a self, index: &'a [Book], i: usize) -> Option<&'a Book> {
        match self {
            Self::Home(books) => books.get(i),
            Self::Indexed(indices) => indices.get(i).and_then(|&idx| index.get(idx)),
        }
    }
    fn iter<'a>(&'a self, index: &'a [Book]) -> impl DoubleEndedIterator<Item = &'a Book> + 'a {
        (0..self.len()).filter_map(move |i| self.get(index, i))
    }
}

pub struct Books {
    screen: Rect,
    worker: Rc<Worker>,
    library: LibraryWorker,
    store: Store,
    l10n: L10n,
    roots: Vec<PathBuf>,
    /// `Store::settings_saves` when `roots` was last checked.
    settings_seen: u64,
    /// The index Books shows, shared so a screen opened over Books
    /// (Settings) can read the same snapshot without cloning it.
    index: Arc<LibraryIndex>,
    browsing_ready: bool,
    home_active: bool,
    home: Summary,
    pending_home: Option<Summary>,
    pending_home_revision: u64,
    books: ShownBooks,
    /// Shared with the library worker, which builds it (see `use_collections`).
    collections: Arc<Collections>,
    /// Preview picks for folder tiles shown so far.
    previews: Previews,
    /// What folder tiles show; changes when Settings closes.
    folder_preview: FolderPreview,
    /// The order of books in the library and search.
    sort: Sort,
    /// Series numbers on covers (Settings → Library → Covers).
    series_badges: bool,
    /// Format tags on non-EPUB books (Settings → Library → Covers).
    format_tags: bool,
    /// How progress bars look (Settings → Library → Covers).
    progress: progress::Look,
    /// Show other books under the current one on Home (Settings → Library → Home).
    home_recent_books: bool,
    /// The saved synopsis excerpt for Home's large book (`home-synopsis.json`),
    /// loaded at startup so Home's first frame can show it.
    home_synopsis: Option<crate::store::Synopsis>,
    /// The synopsis read running on its thread; one at a time.
    synopsis_read: Option<synopsis::Read>,
    /// Today's reading on the Stats button (Settings → Library → Home).
    home_reading_stats: bool,
    /// Covers or rows in Library, chosen in the browse panel.
    view: LibraryView,
    /// Every book's key in `sort`; cleared with preview picks.
    sort_keys: sort::Keys,
    folders: Vec<PathBuf>,
    /// Names two top-level `folders` share; those tiles and rows show their
    /// parent. Set with `folders`. Folders inside a folder share its parent,
    /// already shown in the path row, so this is empty there.
    shared_names: HashSet<String>,
    /// The page or what it shows changed since the neighbouring pages'
    /// covers were last handed to the prefetcher (set by `prioritize`).
    neighbours_due: bool,
    /// The worker's groups for `index` (see `use_collections`); built
    /// here when needed if it couldn't send them.
    groups: Option<Arc<Groups>>,
    /// The Status view's groups, built here from `states`; dropped when a
    /// state or the index changes.
    status_groups: Option<Arc<Groups>>,
    /// The warm-up that asks the worker for every reading state (for Status
    /// or a large list), by its `warm_seq`; None when none is under way.
    states_seq: Option<u64>,
    /// Groups shown at the top of a view of them, where `folders` go in
    /// Folders.
    tiles: Vec<GroupTile>,
    /// The headings `books` are under; empty for none.
    parts: Vec<Part>,
    navigation: Navigation,
    /// Navigation changed since it was last sent to the writer; see `persist_navigation`.
    navigation_unsaved: bool,
    /// A page of the List view or a folder shown without a flash since the
    /// app last asked (`Screen::take_page_change`).
    page_changed: bool,
    /// Sort or view changed since they were last sent to the writer; see `persist_navigation`.
    choices_unsaved: bool,
    /// The grid last drawn showed pictures (`has_pictures`).
    pictures_drawn: bool,
    navigation_writer: NavigationWriter,
    navigation_error: Option<(std::time::Instant, String)>,
    /// The status bar.
    status: StatusBar,
    /// When the time in it is due to change.
    clock_due: Option<std::time::Instant>,
    /// The title row of Library and Search, the current book's strip and Back.
    frame: Frame,
    states: HashMap<String, BookState>,
    /// True once every saved record in `books/` has been loaded, so ids absent
    /// from `states` are known to have default state without storing them.
    states_loaded: bool,
    /// An Amazon book tapped, its file: Verso exits for it once the frame
    /// saying so is up (`amazon`).
    amazon_open: Option<PathBuf>,
    /// `Store::bulk_saves` when `states` was last known current: the
    /// KOReader import in Settings writes many states at once.
    bulk_saves_seen: u64,
    fonts: Vec<FontFace>,
    /// Whether any catalogue exists, as last laid out.
    has_catalogs: bool,
    /// `Store::catalog_saves` when `has_catalogs` was last checked.
    catalogs_seen: u64,
    search: Option<SearchSession>,
    grid: Grid,
    /// The page shown, and how many there are.
    pager: Pager,
    home_view: HomeView,
    /// The bottom bar. Search's keyboard takes its place.
    nav: BottomBar,
    /// The one menu or sheet open over Home, Library or Search.
    overlay: Option<Overlay>,
    selection: Option<Selection>,
    /// The page "Move to" is on, over Library or Search.
    moving: Option<Moving>,
    /// Edits after a publication's revision are replayed in order. Acknowledged
    /// publications are never patched twice, including rename chains and reuse.
    changes: Vec<(u64, PathChange)>,
    /// Worker revisions behind the applied index and the newest worker Home.
    /// Edits at or below both are acknowledged and dropped from `changes`.
    index_revision: u64,
    worker_home_revision: u64,
    touching: bool,
    pending: Option<Snapshot>,
    /// `opened.json` changed in the background while browsing; consumed in `apply_pending`.
    pending_opened: bool,
    scanning: bool,
    /// Delayed animated dots for Library's `"Finding books…"`.
    scanning_dots: BusyDots,
    working: bool,
    /// Library folders, text-file rules, or a manual rescan invalidated the
    /// summary's Library counts until the new scan finishes.
    library_counts_scanning: bool,
    /// The folders of the last finished scan (`LibraryWorker::scanned`).
    scanned: Option<Vec<PathBuf>>,
    /// The manual rescan whose finished pass toasts, by [`library::worker::Status::rescan`].
    manual_rescan: Option<u64>,
    /// The rescan a wake asked for, by [`library::worker::Status::rescan`],
    /// with the errors already shown then: its pass doesn't toast them again.
    wake_rescan: Option<(u64, Vec<String>)>,
    /// Search's folded fields, kept between searches and updated per book.
    search_cache: SearchCache,
    errors: Vec<String>,
    /// The library folders the last finished scan couldn't find
    /// (`library::worker::Status::missing`).
    missing_roots: Vec<PathBuf>,
    thumbnails: Thumbnails,
    reader: Option<Reader>,
    /// Picks each sleep picture.
    sleep_chooser: sleep::Chooser,
    /// The picture shown in order this sleep, saved once it's on the panel.
    sleep_shown: Option<String>,
    /// The open book's file, checked when a screen over the book closes
    /// (Wi-Fi transfer can delete it).
    reader_path: Option<PathBuf>,
    generation: u64,
    engine_error: Option<String>,
    // The update notice on Home.
    updates: Arc<crate::update::Updates>,
    /// `Updates::revision` when the notice was last taken.
    update_revision: u64,
    /// The update Home's notice offers, and the file it comes from, if any.
    notice: Option<(Offer, Option<Arc<crate::update::FileOffer>>)>,
    /// Unseen crash report from the previous run, shown in Home's notice spot.
    crash_notice: Option<crate::report::CrashNotice>,
    /// Background pre-layout should run at the next idle moment: set on start,
    /// on returning from a book, on settings and library changes and on sleep.
    prelayout_due: bool,
    /// The last touch, for the idle delay.
    last_input: std::time::Instant,
    /// Home should prepare the library's first page in the background at the
    /// next idle moment: set on start and on coming back from a book.
    warm_due: bool,
    /// Bumped for each warm-up request and on actions that invalidate it.
    warm_seq: u64,
    /// Sequence for finished-state batches, and the requests awaiting replies.
    /// Replies arrive in this order; stale or duplicate ones are ignored.
    mark_seq: u64,
    pending_marks: VecDeque<u64>,
    /// A book's reading stats reset running on its thread, and the book.
    stats_reset: Option<std::sync::mpsc::Receiver<anyhow::Result<()>>>,
    stats_reset_book: String,
    /// Sequence for recursive counts and deletes, and the requests awaiting replies.
    delete_seq: u64,
    pending_deletes: VecDeque<u64>,
    /// Until when a count's reply waits in the queue (`COUNT_SETTLE`).
    count_held_until: Option<std::time::Instant>,
    /// Book ids whose reading state changed or was deleted since the last warm
    /// request, so off-thread reads never overwrite newer writes.
    warm_touched: HashSet<String>,
    /// True when the opened order was invalidated since the last warm request.
    opened_touched: bool,
}
impl Books {
    pub fn new(t: &Theme, screen: Rect, worker: Rc<Worker>) -> Self {
        Self::with_store(t, screen, worker, Store::new())
    }
    /// Screens sharing one Store also share its dictionary service.
    pub fn with_store(t: &Theme, screen: Rect, worker: Rc<Worker>, store: Store) -> Self {
        Self::with_library(t, screen, worker, store, None)
    }
    /// [`Books::with_store`]'s setup with the library worker supplied by the
    /// caller, so tests can pass `LibraryWorker::stub` and run without the
    /// background thread; `None` starts the real worker where `with_store`
    /// always has.
    fn with_library(t: &Theme, screen: Rect, worker: Rc<Worker>, store: Store, library: Option<LibraryWorker>) -> Self {
        let l10n = store.l10n();
        let roots = store.library_folders();
        let settings_seen = store.settings_saves();
        let bulk_saves_seen = store.bulk_saves();
        let settings = store.settings();
        let started = std::time::Instant::now();
        let home = store.home_summary();
        log::info!(
            "startup stage: Home summary books={} valid={} elapsed_us={}",
            home.as_ref().map_or(0, |summary| summary.books.len()),
            home.is_some(),
            started.elapsed().as_micros()
        );
        let mut home = home.unwrap_or_default();
        let library_counts_scanning = home.library_counts_stale(&settings.library_scope(&roots));
        if library_counts_scanning {
            home.set_library_counts((0, 0, 0));
        }
        let t_nav = std::time::Instant::now();
        let navigation = store.navigation();
        let nav_us = t_nav.elapsed().as_micros();
        let t_lib = std::time::Instant::now();
        let library = library.unwrap_or_else(|| store.library_worker(worker.waker()));
        let worker_us = t_lib.elapsed().as_micros();
        let navigation_writer = NavigationWriter::new(store.clone(), worker.waker());
        // Loaded before the first draw, so Home's first frame has it.
        let home_synopsis = store.home_synopsis();
        let has_catalogs = store.has_catalogs();
        let catalogs_seen = store.catalog_saves();
        let fonts = worker.fonts();
        // Read with the first frame: a notice saved by an earlier check is
        // drawn at once (two small files).
        let t_upd = std::time::Instant::now();
        let updates = store.updates();
        let update_status = updates.status();
        let updates_us = t_upd.elapsed().as_micros();
        let t_crash = std::time::Instant::now();
        let crash_notice = crate::report::newest_unseen_crash(&store.root());
        let crash_us = t_crash.elapsed().as_micros();
        let thumbnails = Thumbnails::new(store.clone());
        let nav = crate::screens::nav::bar(crate::screens::nav::Place::Home, &store);
        let mut s = Self {
            screen,
            worker,
            library,
            store,
            l10n,
            roots,
            settings_seen,
            index: Arc::new(LibraryIndex::default()),
            browsing_ready: false,
            home_active: true,
            home,
            pending_home: None,
            pending_home_revision: 0,
            books: ShownBooks::default(),
            collections: Arc::default(),
            previews: Previews::default(),
            folder_preview: settings.folder_preview,
            sort: settings.library_sort,
            series_badges: settings.series_badges,
            format_tags: settings.format_tags,
            progress: progress::Look::of(&settings),
            home_recent_books: settings.home_recent_books,
            home_synopsis,
            synopsis_read: None,
            home_reading_stats: settings.home_reading_stats,
            view: settings.library_view,
            sort_keys: sort::Keys::default(),
            folders: Vec::new(),
            shared_names: HashSet::new(),
            neighbours_due: false,
            groups: None,
            status_groups: None,
            states_seq: None,
            tiles: Vec::new(),
            parts: Vec::new(),
            navigation,
            navigation_unsaved: false,
            page_changed: false,
            choices_unsaved: false,
            pictures_drawn: false,
            navigation_writer,
            navigation_error: None,
            status: StatusBar::default(),
            clock_due: None,
            frame: Frame::default(),
            states: HashMap::new(),
            states_loaded: false,
            amazon_open: None,
            bulk_saves_seen,
            fonts,
            has_catalogs,
            catalogs_seen,
            search: None,
            grid: Grid::new(0, 4, 3),
            pager: Pager::new(1),
            home_view: HomeView::default(),
            nav,
            overlay: None,
            selection: None,
            moving: None,
            changes: Vec::new(),
            index_revision: 0,
            worker_home_revision: 0,
            touching: false,
            pending: None,
            pending_opened: false,
            scanning: true,
            scanning_dots: BusyDots::default(),
            working: true,
            library_counts_scanning,
            scanned: None,
            manual_rescan: None,
            wake_rescan: None,
            search_cache: SearchCache::default(),
            errors: Vec::new(),
            missing_roots: Vec::new(),
            thumbnails,
            reader: None,
            sleep_chooser: sleep::Chooser::default(),
            sleep_shown: None,
            reader_path: None,
            generation: 0,
            engine_error: None,
            notice: update_status.notice_with_file().map(|(offer, file)| (offer.clone(), file)),
            update_revision: update_status.revision,
            updates,
            crash_notice,
            prelayout_due: true,
            last_input: std::time::Instant::now(),
            warm_due: true,
            warm_seq: 0,
            mark_seq: 0,
            pending_marks: VecDeque::new(),
            stats_reset: None,
            stats_reset_book: String::new(),
            delete_seq: 0,
            pending_deletes: VecDeque::new(),
            count_held_until: None,
            warm_touched: HashSet::new(),
            opened_touched: false,
        };
        s.pager.page = s.navigation.page();
        let t_ref = std::time::Instant::now();
        s.refresh(t);
        s.sync_scanning_dots(std::time::Instant::now());
        let refresh_us = t_ref.elapsed().as_micros();
        let t_pre = std::time::Instant::now();
        if s.is_home() {
            let covers = s.home_covers(t);
            s.thumbnails.prefetch(covers);
        }
        let prefetch_us = t_pre.elapsed().as_micros();
        log::debug!(
            "startup stage: books init nav_us={nav_us} worker_us={worker_us} updates_us={updates_us} crash_us={crash_us} refresh_us={refresh_us} prefetch_us={prefetch_us}"
        );
        s.library.prepare_last_sleep_cover();
        s
    }
    fn is_home(&self) -> bool {
        self.home_active && self.search.is_none()
    }
    /// True when Library shows its `"Finding books…"` notice, whose dots
    /// animate after 5 seconds.
    pub(super) fn showing_finding_notice(&self) -> bool {
        let up = self.reader.is_none() && self.search.is_none() && self.overlay.is_none() && !self.is_home();
        up && self.finding_books()
    }
    /// Keeps `scanning_dots` aligned with `showing_finding_notice()`.
    pub(super) fn sync_scanning_dots(&mut self, now: std::time::Instant) {
        if self.showing_finding_notice() {
            self.scanning_dots.ensure_started(now);
        } else {
            self.scanning_dots.stop();
        }
    }
    /// True when Library is at its top level (either the single active root or
    /// the multi-root chooser `None`).
    fn is_top_level(&self) -> bool {
        if self.in_groups() {
            return self.navigation.group.is_none();
        }
        self.navigation.folder.as_deref() == self.collections.single_root(&self.roots)
    }
    /// A view's top has nothing in it and a library folder is missing: it says
    /// so and offers Choose folders.
    pub(super) fn missing_shown(&self) -> bool {
        !self.is_home()
            && self.search.is_none()
            && self.is_top_level()
            && !self.missing_roots.is_empty()
            && self.shows_nothing()
            && self.no_books()
    }
    /// Where the browse panel's New folder makes one: in the folder shown, or
    /// from another view in the first library folder. None among several
    /// library folders, and in the store's, which is read-only.
    pub(super) fn new_folder_parent(&self) -> Option<PathBuf> {
        let folder = if self.in_groups() {
            self.roots.iter().find(|root| self.folder_creatable(root))
        } else {
            self.navigation.folder.as_ref().filter(|path| self.folder_creatable(path))
        };
        folder.cloned()
    }
}

#[cfg(test)]
mod tests;
