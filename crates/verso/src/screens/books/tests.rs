//! Shared helpers and fixtures for the Books tests: the test `impl Books`
//! accessors, `with_cx`, `tap`, `wait_warm` and the `*_fixture` libraries.
//! The tests are in `tests/`.
use super::home::HomeMessage;
use super::jump::JumpEvent;
use super::move_page::{MoveAction, Note};
use super::panels::HeldText;
use super::selection::SelectAction;
use super::*;
use crate::library::selection_tests::book;
use crate::platform::KeyAction;
use crate::ui::widgets::tile::Tile;

mod book_actions;
mod catalogs;
mod covers_warm;
mod fits;
mod home;
mod lifecycle;
mod moving;
mod navigating;
mod news;
mod places;
mod searching;
mod selecting;

/// The open overlay, when it is the one asked for.
impl Books {
    /// A held book's, folder's or group's panel.
    pub(super) fn menu(&self) -> Option<&HeldPanel> {
        match &self.overlay {
            Some(Overlay::Menu(_, menu)) => Some(menu),
            _ => None,
        }
    }
    /// Opens Search, or goes back to where it was opened.
    pub(super) fn toggle_search(&mut self, cx: &mut EventCx) {
        if self.search.is_none() {
            return self.open_search(cx);
        }
        self.end_selection(cx);
        self.leave_search();
        self.refresh(cx.theme);
        self.save_navigation();
    }
    /// Types `words` in the open Search and puts the keyboard away. "Title"
    /// finds every book of the fixtures.
    pub(super) fn search_for(&mut self, words: &str, cx: &mut EventCx) {
        self.edit_search(&TextInput::Clear, cx);
        self.edit_search(&TextInput::Insert(words.into()), cx);
        self.edit_search(&TextInput::Submit, cx);
    }
    #[track_caller]
    pub(super) fn menu_labels(&self) -> Vec<&str> {
        self.menu().unwrap().tiles.iter().map(Tile::label).collect()
    }
    #[track_caller]
    pub(super) fn menu_tile(&self, label: &str) -> &Tile {
        self.menu().unwrap().tiles.iter().find(|tile| tile.label() == label).unwrap_or_else(|| panic!("no {label}"))
    }
    #[track_caller]
    pub(super) fn tap_menu(&mut self, label: &str, cx: &mut EventCx) {
        let at = self.menu_tile(label).rect().center();
        tap(self, at, cx);
    }
    pub(super) fn browse_panel(&self) -> Option<&BrowsePanel> {
        match &self.overlay {
            Some(Overlay::Browse(it)) => Some(it),
            _ => None,
        }
    }
    /// Taps a tile of the browse panel, opened from the title.
    pub(super) fn choose(&mut self, choice: BrowseChoice, cx: &mut EventCx) -> Action {
        if self.browse_panel().is_none() {
            let head = self.frame.head.rect();
            tap(self, Point::new(head.x + 5, head.center().y), cx);
        }
        let tile = self.browse_panel().expect("the title opens the panel").tile(choice);
        let at = tile.unwrap_or_else(|| panic!("no {choice:?}")).rect().center();
        self.on_gesture(Gesture::Down(at), cx);
        self.on_gesture(Gesture::Tap(at), cx)
    }
    /// The title row's ›.
    pub(super) fn next_button(&self, t: &Theme) -> Point {
        let head = self.frame.head.rect();
        Point::new(head.right() - t.target / 2, head.center().y)
    }
    /// The title row's "1 of 2".
    pub(super) fn page_count(&self, t: &Theme) -> Point {
        let next = self.next_button(t);
        Point::new(next.x - (t.target + t.sizes.nav_h) / 2, next.y)
    }
    pub(super) fn back_button(&self) -> Point {
        self.frame.back.as_ref().expect("Back shows").tile.rect().center()
    }
    pub(super) fn name_field(&self) -> Option<&NameField> {
        match &self.overlay {
            Some(Overlay::Name(it)) => Some(it),
            _ => None,
        }
    }
    /// What the panel of something that stopped halfway says.
    pub(super) fn stopped(&self) -> Option<(String, &str)> {
        match &self.overlay {
            Some(Overlay::Stopped(panel)) => Some((panel.title(L10n::english()), panel.text())),
            _ => None,
        }
    }
    /// What Details says about book `id`.
    pub(super) fn known(&mut self, id: &str, t: &Theme) -> about::Known {
        self.details_page(id, t).expect("a book").known().clone()
    }
    /// The question open in a side panel.
    pub(super) fn ask(&self) -> Option<&Question<ConfirmRequest>> {
        match &self.overlay {
            Some(Overlay::Ask(it)) => Some(it),
            _ => None,
        }
    }
    /// Answers the open question: does what it asks, or leaves things.
    #[track_caller]
    pub(super) fn answer(&mut self, accept: bool, cx: &mut EventCx) {
        let screen = self.screen;
        let Some(Overlay::Ask(question)) = &mut self.overlay else { panic!("a question is open") };
        let at = question.stand(screen, cx.theme)[usize::from(!accept)];
        tap(self, at, cx);
    }
    pub(super) fn same_name(&self) -> Option<&SameNamePanel> {
        match &self.overlay {
            Some(Overlay::SameName(it)) => Some(it),
            _ => None,
        }
    }
    #[track_caller]
    pub(super) fn selected(&self) -> &HashSet<Target> {
        &self.selection.as_ref().expect("selecting").items
    }
    /// An action's place in the bar while selecting, and whether it is off.
    #[track_caller]
    pub(super) fn select_action(&self, action: SelectAction) -> (Rect, bool) {
        self.selection.as_ref().expect("selecting").bar.action(action)
    }
    #[track_caller]
    pub(super) fn tap_select(&mut self, action: SelectAction, cx: &mut EventCx) {
        let at = self.select_action(action).0.center();
        tap(self, at, cx);
    }
    #[track_caller]
    pub(super) fn tap_move(&mut self, action: MoveAction, cx: &mut EventCx) {
        let at = self.moving.as_ref().expect("the page Move to").bar.action(action).0.center();
        tap(self, at, cx);
    }
    /// Taps `folder` on the page "Move to", on whatever page of it that is.
    #[track_caller]
    pub(super) fn tap_folder(&mut self, folder: &std::path::Path, cx: &mut EventCx) {
        let moving = self.moving.as_ref().expect("the page Move to");
        let row = moving.rows.iter().position(|row| row.path == folder).expect("a folder of the page");
        self.go_to_page(self.moving.as_ref().unwrap().grid.page_of(row), cx);
        let cells = self.moving.as_ref().unwrap().grid.cells();
        let at = cells.into_iter().find(|&(i, _)| i == row).unwrap().1.center();
        tap(self, at, cx);
    }
    pub(super) fn jump(&self) -> Option<&JumpPanel> {
        match &self.overlay {
            Some(Overlay::Jump(it)) => Some(it),
            _ => None,
        }
    }
    /// `Screen::open_book` (a catalogue book's *Open*), as the app
    /// calls it on Books after popping back to it.
    pub(super) fn open_book_via_screen(&mut self, book: &Book, cx: &mut EventCx) -> bool {
        <Self as Screen>::open_book(self, book, cx)
    }
}

fn browsing_books(t: &Theme, screen: Rect, worker: Rc<Worker>, store: Store) -> Books {
    // The stubbed library worker never scans or saves, so synthetic
    // fixtures cannot be rewritten mid-test by its startup pass.
    let mut books = Books::with_library(t, screen, worker, store, Some(LibraryWorker::stub()));
    books.home_active = false;
    books.refresh(t);
    books
}

/// Like [`browsing_books`], but with the real background worker, for tests
/// that wait for its saves, snapshots or status replies.
fn browsing_books_live(t: &Theme, screen: Rect, worker: Rc<Worker>, store: Store) -> Books {
    let mut books = Books::with_store(t, screen, worker, store);
    books.home_active = false;
    books.refresh(t);
    books
}

pub(super) fn with_cx(t: &Theme, screen: Rect, f: impl FnOnce(&mut EventCx)) {
    f(&mut EventCx {
        theme: t,
        screen,
        l10n: L10n::default(),
        now: std::time::Instant::now(),
        toast: &mut None,
        forced: &mut Vec::new(),
        needs_redraw: &mut false,
        swipe: &mut None,
        battery: None,
        dark: false,
    });
}

/// [`with_cx`], returning what `f` does.
fn with_cx_ret<R>(t: &Theme, screen: Rect, f: impl FnOnce(&mut EventCx) -> R) -> R {
    let mut out = None;
    with_cx(t, screen, |cx| out = Some(f(cx)));
    out.unwrap()
}

pub(super) fn tap(books: &mut Books, p: Point, cx: &mut EventCx) {
    books.on_gesture(Gesture::Down(p), cx);
    books.on_gesture(Gesture::Tap(p), cx);
}

/// A fresh folder under the system temp dir.
fn temp_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "verso-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ))
}

/// A blank canvas with text and icon renderers, for drawing Books.
fn renderers(w: i32, h: i32) -> (crate::gfx::Canvas, crate::gfx::TextRenderer, crate::gfx::IconRenderer) {
    (crate::gfx::Canvas::new(w as u32, h as u32), crate::gfx::TextRenderer::new(), crate::gfx::IconRenderer::default())
}

/// The Paperwhite, for tests that run Books inside the app.
fn paperwhite() -> crate::platform::DeviceInfo {
    crate::platform::DeviceInfo {
        name: "test".into(),
        width: 1272,
        height: 1696,
        dpi: 300,
        color: crate::gfx::ColorMode::Gray8,
    }
}

/// Passes on the library worker's replies while `busy` holds (30 s at
/// most: a first scan takes over 4 s in a debug build, longer under a loaded
/// full suite), and returns the toasts they raised.
fn wait_while(books: &mut Books, t: &Theme, screen: Rect, busy: impl Fn(&Books) -> bool) -> Vec<String> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut toasts = Vec::new();
    while busy(books) {
        assert!(std::time::Instant::now() < deadline, "the library worker never finished");
        std::thread::sleep(std::time::Duration::from_millis(5));
        with_cx(t, screen, |cx| {
            books.on_background(cx);
            toasts.extend(cx.toast.take().map(|t| t.text));
        });
    }
    toasts
}

/// Passes on library replies until the finished-state batch is applied.
fn wait_marking(books: &mut Books, cx: &mut EventCx) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !books.pending_marks.is_empty() {
        assert!(std::time::Instant::now() < deadline, "finished-state worker never replied");
        std::thread::sleep(std::time::Duration::from_millis(5));
        books.on_background(cx);
    }
}

/// Passes on library replies until the recursive count or delete is applied.
fn wait_deleting(books: &mut Books, cx: &mut EventCx) {
    if let Some(at) = books.count_held_until {
        cx.now = cx.now.max(at);
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !books.pending_deletes.is_empty() {
        assert!(std::time::Instant::now() < deadline, "delete worker never replied");
        std::thread::sleep(std::time::Duration::from_millis(5));
        books.on_background(cx);
    }
}

/// The off-thread warm-up's result (5 s at most).
fn wait_warm(books: &mut Books) -> crate::library::worker::WarmResult {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Some(warm) = books.library.take_warm() {
            return warm;
        }
        assert!(std::time::Instant::now() < deadline, "off-thread warm-up never finished");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn collection_fixture(label: &str) -> anyhow::Result<(Store, PathBuf)> {
    let root = temp_root(&format!("collections-{label}"));
    let store = Store::at(root.clone());
    let mut settings = store.settings();
    settings.library_folders = Some(vec!["/books".into(), "/books/Fiction".into(), "/other/books".into()]);
    store.save_settings(&settings)?;
    let mut books: Vec<_> = (0..20)
        .map(|i| {
            let mut b = book(i);
            b.path = format!("/books/Fiction/Nested/{i}.epub").into();
            b
        })
        .collect();
    let mut loose = book(20);
    loose.path = "/books/loose.epub".into();
    books.push(loose);
    let mut other = book(21);
    other.path = "/other/books/Nested/other.epub".into();
    books.push(other);
    store.save_library(&LibraryIndex { books, ..Default::default() })?;
    Ok((store, root))
}

/// One library folder `/books` whose tree hangs a store folder `/store`
/// outside it (a Kobo whose `.kobo/kepub` is not under the library root):
/// ids 0–19 are the folder's books, 20–21 the store's, and 22 lies outside
/// every root. Set `override_store_books(Path::new("/store"))` before
/// building Books.
fn store_books_fixture(label: &str) -> anyhow::Result<(Store, PathBuf)> {
    let root = temp_root(&format!("store-{label}"));
    let store = Store::at(root.clone());
    let mut settings = store.settings();
    settings.library_folders = Some(vec!["/books".into()]);
    store.save_settings(&settings)?;
    let mut books: Vec<_> = (0..20)
        .map(|i| {
            let mut b = book(i);
            b.path = if i < 10 { format!("/books/{i}.epub").into() } else { format!("/books/Fiction/{i}.epub").into() };
            b
        })
        .collect();
    for i in 20..23 {
        let mut b = book(i);
        b.path = if i < 22 { format!("/store/{i}").into() } else { "/other/stray.epub".into() };
        books.push(b);
    }
    store.save_library(&LibraryIndex { books, ..Default::default() })?;
    Ok((store, root))
}

/// Twelve folders of four books with art (ids 0–47, full covers gray 128
/// and small ones gray 50), and a thirteenth whose books have none.
fn preview_fixture(label: &str) -> anyhow::Result<(Store, PathBuf)> {
    let root = temp_root(&format!("previews-{label}"));
    let store = Store::at(root.clone());
    let mut settings = store.settings();
    settings.library_folders = Some(vec!["/books".into()]);
    store.save_settings(&settings)?;
    std::fs::create_dir_all(store.cover_path("0").parent().unwrap())?;
    let mut books: Vec<_> = (0..52)
        .map(|i| {
            let mut b = book(i);
            b.path = format!("/books/F{:02}/{i}.epub", i / 4).into();
            b.cover = Cover::Unavailable("no art".into());
            b
        })
        .collect();
    for b in &mut books[..48] {
        image::GrayImage::from_pixel(288, 432, image::Luma([136]))
            .save(crate::library::covers::in_shard(store.cover_path(&b.id)))?;
        image::GrayImage::from_pixel(144, 216, image::Luma([170]))
            .save(crate::library::covers::in_shard(store.small_cover_path(&b.id)))?;
        b.cover = Cover::Ready(b.id.clone());
    }
    store.save_library(&LibraryIndex { books, ..Default::default() })?;
    Ok((store, root))
}

/// Like `preview_fixture`, using real [`covers::key`] cache files so the
/// live `LibraryWorker` confirms every cover instead of replacing them.
fn warm_fixture(label: &str, extra: usize) -> anyhow::Result<(Store, PathBuf)> {
    let root = temp_root(&format!("warm-{label}"));
    let store = Store::at(root.clone());
    let mut settings = store.settings();
    settings.library_folders = Some(vec!["/books".into()]);
    store.save_settings(&settings)?;
    std::fs::create_dir_all(store.cover_path("0").parent().unwrap())?;
    let mut books: Vec<_> = (0..36 + extra)
        .map(|i| {
            let mut b = book(i);
            b.path = if i < 36 {
                format!("/books/F{}/{i}.epub", i / 4).into()
            } else {
                format!("/books/F0/extra-{i:02}.epub").into()
            };
            b.cover = Cover::Unavailable("no art".into());
            b
        })
        .collect();
    for (i, b) in books.iter_mut().enumerate() {
        if !(32..36).contains(&i) {
            let key = covers::key(b, crate::gfx::ColorMode::Gray8, false);
            image::GrayImage::from_pixel(288, 432, image::Luma([128]))
                .save(crate::library::covers::in_shard(store.cover_path(&key)))?;
            image::GrayImage::from_pixel(144, 216, image::Luma([50]))
                .save(crate::library::covers::in_shard(store.small_cover_path(&key)))?;
            b.cover = Cover::Ready(key);
        }
    }
    store.save_library(&LibraryIndex { books, ..Default::default() })?;
    Ok((store, root))
}

/// Robin Hobb: 14 loose books and a two-book series (two pages inside
/// her), all Fantasy; Ann Leckie: one book, in the folder `Leckie`.
fn browse_fixture(label: &str) -> anyhow::Result<(Store, PathBuf)> {
    let root = temp_root(&format!("browse-{label}"));
    let store = Store::at(root.clone());
    let mut settings = store.settings();
    settings.library_folders = Some(vec!["/books".into()]);
    store.save_settings(&settings)?;
    let books = (0..17)
        .map(|i| {
            let mut b = book(i);
            b.path = if i == 16 { "/books/Leckie/16.epub".into() } else { format!("/books/{i}.epub").into() };
            let m = &mut b.metadata;
            if i != 16 {
                m.subjects = vec!["Fantasy".into()];
            }
            m.creators = vec![if i == 16 {
                library::Creator { name: "Ann Leckie".into(), sort: String::new() }
            } else {
                library::Creator { name: "Robin Hobb".into(), sort: "Hobb, Robin".into() }
            }];
            if (14..16).contains(&i) {
                // Numbered against their order in the index.
                (m.series, m.series_index) = ("Farseer".into(), (16 - i).to_string());
            }
            b
        })
        .collect();
    store.save_library(&LibraryIndex { books, ..Default::default() })?;
    Ok((store, root))
}

/// The panels and pages of Books in their fullest state, for
/// `screens/fit_tests.rs`.
pub(in crate::screens) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let mut samples = about::fit_samples(t, screen, text, l10n);
    samples.extend(name_field::fit_samples(t, screen, text, l10n));
    samples.extend(selection::fit_samples(t, screen, side, text, l10n));
    samples.extend(move_page::fit_samples(t, screen, side, text, l10n));
    samples.extend(same_name::fit_samples(t, screen, side, text, l10n));
    samples.extend(panels::fit_samples(t, screen, side, text, l10n));
    samples.extend(question::fit_samples(t, screen, side, text, l10n));
    samples.extend(super::news::fit_samples(t, screen, side, text, l10n));
    samples.extend(stopped::fit_samples(t, screen, side, text, l10n));
    samples
}

/// Home, both views of the Library with their panels, Search and "Move to".
pub(in crate::screens) fn wide_fills(t: &Theme, screen: Rect, hand: crate::store::Hand) -> Vec<crate::ui::fit::Fills> {
    use crate::ui::fit::drawn;
    let (store, root) = browse_fixture("wide").unwrap();
    store.update_settings(|settings| settings.set_hand(hand)).unwrap();
    let index = store.library();
    for (i, b) in index.books.iter().take(8).enumerate() {
        let position = crate::document::Position("p1".into());
        let state = BookState { position, progress: 3400, last_opened: 100 - i as u64, ..Default::default() };
        store.save_book(&b.id, &state).unwrap();
    }
    store.rebuild_home_summary(&index).unwrap();
    let mut all = Vec::new();
    let worker = || Rc::new(Worker::stub());
    let mut home = Books::with_library(t, screen, worker(), store.clone(), Some(LibraryWorker::stub()));
    all.push(drawn("Home", t, screen, |cx| home.draw(cx)));
    let id = index.books[0].id.clone();
    for view in [LibraryView::Tiles, LibraryView::List] {
        store.update_settings(|settings| settings.library_view = view).unwrap();
        let mut books = browsing_books(t, screen, worker(), store.clone());
        books.scanning = false;
        with_cx(t, screen, |cx| {
            let side = crate::ui::widgets::side_panel::Side::of_hand(hand);
            let mut shows = |books: &mut Books, name: &str| {
                assert_eq!(books.overlay.is_some(), ["browse", "letters", "held"].contains(&name), "{name}");
                all.push(drawn(&format!("Library {view:?}, {name}"), t, screen, |cx| books.draw(cx)));
                books.overlay = None;
            };
            shows(&mut books, "books");
            books.open_browse_panel(side, t);
            shows(&mut books, "browse");
            books.open_jump(cx);
            shows(&mut books, "letters");
            books.open_menu(id.clone(), screen.center(), t);
            shows(&mut books, "held");
            books.start_selection(Target::Book(id.clone()), cx);
            shows(&mut books, "select");
            books.end_selection(cx);
            books.toggle_search(cx);
            shows(&mut books, "typing");
            books.search_for("Title", cx);
            shows(&mut books, "found");
            books.toggle_search(cx);
            books.start_move(vec![Target::Book(id.clone())], cx);
            shows(&mut books, "move");
        });
    }
    let mut page = home.details_page(&id, t).expect("a book");
    all.push(drawn("Details", t, screen, |cx| page.draw(cx)));
    std::fs::remove_dir_all(root).unwrap();
    all
}
