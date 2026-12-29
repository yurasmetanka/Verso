//! Moving through the library: sorting, paging, page jumps, collections
//! and browse by.

use super::*;
use crate::screens::books::opening::load_states;
use crate::screens::nav::Place;
use crate::store::Hand;
use crate::ui::gesture::Direction;
use crate::ui::widgets::side_panel::Side;

#[test]
fn top_drawer_opens_from_the_battery_only_in_a_pages_normal_state() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("top-drawer")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    let opens = |books: &mut Books| {
        let battery = Point::new(screen.right() - 10, books.status.rect().center().y);
        let mut opened = false;
        with_cx(&t, screen, |cx| {
            books.on_gesture(Gesture::Down(battery), cx);
            opened = matches!(books.on_gesture(Gesture::Tap(battery), cx), Action::OpenTopDrawer);
        });
        opened
    };
    assert!(books.allows_top_drawer(), "Library");
    assert!(opens(&mut books));
    with_cx(&t, screen, |cx| books.open_home(cx));
    assert!(books.allows_top_drawer(), "Home");
    assert!(opens(&mut books));
    with_cx(&t, screen, |cx| books.open_library(cx));
    with_cx(&t, screen, |cx| books.toggle_search(cx));
    assert!(!books.allows_top_drawer() && !opens(&mut books), "a key's touch can slide down");
    with_cx(&t, screen, |cx| books.edit_search(&TextInput::Submit, cx));
    assert!(books.allows_top_drawer() && opens(&mut books), "Search");
    assert!(!books.can_auto_turn(), "a turn would lose the search");
    with_cx(&t, screen, |cx| books.toggle_search(cx));
    assert!(books.allows_top_drawer());
    let id = books.shown_book(0).unwrap().id.clone();
    // A panel makes room for the drawer, and still holds the screen's turn; a
    // tap beside it on the battery only closes it.
    let panels: [fn(&mut Books, &Theme, &mut EventCx); 3] = [
        |books, t, _| books.open_menu(books.shown_book(0).unwrap().id.clone(), Point::new(600, 800), t),
        |books, t, _| books.open_browse_panel(Side::Right, t),
        |books, _, cx| books.open_jump(cx),
    ];
    for (i, open) in panels.into_iter().enumerate() {
        with_cx(&t, screen, |cx| open(&mut books, &t, cx));
        assert!(books.overlay_open() && books.allows_top_drawer() && !books.can_auto_turn(), "panel {i}");
        assert!(!opens(&mut books) && !books.overlay_open(), "panel {i}");
        with_cx(&t, screen, |cx| open(&mut books, &t, cx));
        with_cx(&t, screen, |cx| books.top_drawer_opened(cx));
        assert!(!books.overlay_open(), "panel {i}");
    }
    // A question stays, and quick settings stay closed.
    books.ask_delete(vec![Target::Book(id.clone())], &t);
    assert!(!books.allows_top_drawer(), "a question is open");
    books.overlay = None;
    with_cx(&t, screen, |cx| books.start_selection(Target::Book(id.clone()), cx));
    assert!(!books.allows_top_drawer(), "Selecting");
    books.selection = None;
    with_cx(&t, screen, |cx| books.start_move(vec![Target::Book(id)], cx));
    assert!(!books.allows_top_drawer(), "Move to");
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn browsing_takes_the_worker_hierarchy_unless_folders_or_edits_changed() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("prebuilt")?;
    let index = store.library();
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = Books::with_store(&t, screen, Rc::new(Worker::stub()), store.clone());
    // An empty marker: taken as it is, while a tree built here has folders.
    let tree = Arc::new(Collections::default());
    let snapshot = |roots: Vec<PathBuf>, cached: bool| Snapshot {
        index: Arc::new(index.clone()),
        collections: Some((roots, tree.clone())),
        cached,
        ..Default::default()
    };
    books.pending = Some(snapshot(books.roots.clone(), true));
    books.prepare_browsing();
    assert!(Arc::ptr_eq(&books.collections, &tree) && *books.index == index);
    books.home_active = false;
    with_cx(&t, screen, |cx| {
        // Browsing has an index now; the unchanged copy is dropped.
        books.receive(snapshot(books.roots.clone(), true), cx);
        assert!(books.pending.is_none());
        // A tree built for another folder list is rebuilt for this one.
        books.receive(snapshot(vec!["/elsewhere".into()], false), cx);
        assert!(!Arc::ptr_eq(&books.collections, &tree) && !books.collections.folders.is_empty());
        books.receive(snapshot(books.roots.clone(), false), cx);
        assert!(Arc::ptr_eq(&books.collections, &tree));
        // So is one under edits made since its index was published.
        let removed = index.books[0].path.clone();
        books.changes.push((1, PathChange::Remove(removed.clone())));
        books.receive(snapshot(books.roots.clone(), false), cx);
        assert!(!Arc::ptr_eq(&books.collections, &tree));
        assert!(!books.index.books.iter().any(|b| b.path == removed));
        let folder = removed.parent().unwrap();
        assert!(
            books
                .collections
                .folders
                .get(folder)
                .is_none_or(|f| !f.indices.iter().any(|&i| books.index.books[i].path == removed))
        );
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn page_jump_moves_browsing_and_search_pages_and_defers_updates() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("page-jump")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    assert_eq!(books.pager.pages, 2);
    let counter = books.page_count(&t);
    let forward = |books: &Books| books.jump().unwrap().steps()[1].center();
    with_cx(&t, screen, |cx| {
        // Page buttons page like a swipe, stopping at the ends, but not under a panel.
        books.on_key(KeyAction::PageNext, cx);
        assert_eq!((books.pager.page, books.grid.page), (1, 1));
        books.on_key(KeyAction::PageNext, cx);
        assert_eq!(books.pager.page, 1);
        books.on_key(KeyAction::PagePrev, cx);
        assert_eq!((books.pager.page, books.grid.page), (0, 0));
        // A tap outside the panel closes it without moving.
        tap(&mut books, counter, cx);
        assert!(books.jump().is_some());
        books.on_key(KeyAction::PageNext, cx);
        assert_eq!(books.pager.page, 0);
        books.pending = Some(Snapshot { index: books.index.clone(), ..Default::default() });
        books.apply_pending(cx);
        assert!(books.pending.is_some(), "library updates wait for the panel");
        tap(&mut books, Point::new(600, 400), cx);
        assert!(books.jump().is_none());
        assert_eq!(books.pager.page, 0);
        // + turns the page behind the panel, up to the last.
        tap(&mut books, counter, cx);
        let p = forward(&books);
        for _ in 0..2 {
            tap(&mut books, p, cx);
            assert_eq!(books.jump().map(JumpPanel::page), Some(1));
            assert_eq!((books.pager.page, books.grid.page), (1, 1));
        }
        books.overlay = None;
        // Navigation goes to the writer once the frame showing it is presented.
        assert_ne!(store.navigation().page(), 1);
        books.after_present();
        books.navigation_writer.flush().unwrap();
        assert_eq!(store.navigation().page(), 1);
        // Search results keep their own page.
        books.toggle_search(cx);
        books.search_for("Title", cx);
        assert_eq!((books.pager.page, books.pager.pages), (0, 3), "eight rows to a page");
        // The panel stands on the bottom bar, so the keyboard goes first.
        books.show_keyboard(true, &t);
        assert!(books.pager.pages > 3, "fewer rows over the keyboard");
        let search_counter = books.page_count(&t);
        tap(&mut books, search_counter, cx);
        assert!(!books.typing());
        assert_eq!(books.jump().unwrap().rect().bottom(), books.nav.rect().y);
        let p = forward(&books);
        for page in 1..=2 {
            tap(&mut books, p, cx);
            assert_eq!(books.search.as_ref().unwrap().page, page);
        }
        tap(&mut books, p, cx);
        assert_eq!(books.pager.page, 2, "the last of the three pages without the keyboard");
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn a_sort_is_marked_and_persists_on_page_one() -> anyhow::Result<()> {
    let sort_is_on =
        |books: &Books, sort: Sort| books.browse_panel().unwrap().tile(BrowseChoice::Sort(sort)).unwrap().on;
    let (store, root) = collection_fixture("sort-menu")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
        books.go_to_page(1, cx);
        books.open_browse_panel(books.hand(), &t);
        assert!(sort_is_on(&books, Sort::Title), "Title is the default");
        books.choose(BrowseChoice::Sort(Sort::Author), cx);
        assert_eq!(books.sort, Sort::Author);
        assert!(sort_is_on(&books, Sort::Author) && !sort_is_on(&books, Sort::Title), "the panel stays open");
        assert_eq!(store.settings().library_sort, Sort::Title, "sort write waits for after_present");
        assert_eq!((books.pager.page, books.grid.page), (0, 0));
        books.after_present();
        books.navigation_writer.flush().unwrap();
        assert_eq!(store.settings().library_sort, Sort::Author);
        assert_eq!(store.navigation().page(), 0);
        // Search has a panel of its own, and shares the choice.
        books.overlay = None;
        books.toggle_search(cx);
        books.open_browse_panel(books.hand(), &t);
        assert!(sort_is_on(&books, Sort::Author));
        assert!(books.browse_panel().unwrap().tile(BrowseChoice::Rescan).is_none());
    });
    drop(books);
    // A new start takes the saved sort.
    let books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    assert_eq!(books.sort, Sort::Author);
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn sort_save_avoids_prelayout_flushes_for_settings_and_toasts_on_error() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("sort-off-thread")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.prelayout_due = false;
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
        books.set_sort(Sort::Author, cx);
        assert!(books.choices_unsaved);
        assert_eq!(store.settings().library_sort, Sort::Title);
        books.after_present();
        books.navigation_writer.flush().unwrap();
        assert_eq!(store.settings().library_sort, Sort::Author);
        // Draining our own sort-save counter advances settings_seen without re-arming prelayout.
        books.on_background(cx);
        assert!(!books.prelayout_due, "own sort write must not trigger prelayout_due");

        // The Top Drawer, the way to Settings, flushes a pending sort write before Settings reads settings.
        books.set_sort(Sort::Series, cx);
        assert_eq!(store.settings().library_sort, Sort::Author);
        books.top_drawer_opened(cx);
        assert_eq!(store.settings().library_sort, Sort::Series);
        books.on_background(cx);
        assert!(!books.prelayout_due);

        // Another screen opened from here flushes one too.
        books.set_sort(Sort::RecentlyRead, cx);
        assert_eq!(store.settings().library_sort, Sort::Series);
        assert!(matches!(books.go_to(Place::Stats, cx), Action::Push(_)));
        assert_eq!(store.settings().library_sort, Sort::RecentlyRead);
        books.on_background(cx);
        assert!(!books.prelayout_due);

        // An external settings change still triggers prelayout_due (even interleaved with a sort write).
        books.set_sort(Sort::RecentlyAdded, cx);
        store.update_settings(|s| s.page_flash = 6).unwrap();
        books.after_present();
        books.navigation_writer.flush().unwrap();
        books.on_background(cx);
        assert!(books.prelayout_due, "external settings change must still trigger prelayout_due");
        assert_eq!(store.settings().page_flash, 6);
        assert_eq!(store.settings().library_sort, Sort::RecentlyAdded);

        // A failed background sort write wakes the UI and shows a toast.
        let tmp = root.join("settings.json.tmp");
        std::fs::create_dir(&tmp).unwrap();
        books.set_sort(Sort::Title, cx);
        books.after_present();
        let started = std::time::Instant::now();
        while books.navigation_error.is_none() && started.elapsed() < std::time::Duration::from_secs(5) {
            std::thread::yield_now();
            books.on_background(cx);
        }
        cx.now = std::time::Instant::now();
        assert!(books.deadline().is_some_and(|at| at <= cx.now));
        books.on_tick(cx);
        assert!(books.navigation_error.is_none());
        assert!(cx.toast.as_ref().unwrap().text.starts_with("Couldn't save the sort"));
        std::fs::remove_dir(&tmp).unwrap();
        books.flush_navigation();
        assert_eq!(store.settings().library_sort, Sort::Title);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn sort_change_resets_folder_pages_without_redundant_writes_and_mirrors_external_changes() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("sort-pages")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    let nested = PathBuf::from("/books/Fiction/Nested");
    let fiction = PathBuf::from("/books/Fiction");
    with_cx(&t, screen, |cx| {
        // Save non-zero pages across multiple folders.
        books.navigation.folder_pages.insert(fiction.clone(), 2);
        books.navigate(Some(nested.clone()), cx);
        books.go_to_page(1, cx);
        books.flush_navigation();
        assert_eq!(store.navigation().folder_pages.get(&fiction), Some(&2));
        assert_eq!(store.navigation().folder_pages.get(&nested), Some(&1));

        // Changing sort in a folder clears every folder's saved page to 1.
        books.set_sort(Sort::Author, cx);
        assert_eq!((books.pager.page, books.grid.page), (0, 0));
        assert!(books.navigation.folder_pages.is_empty());
        assert!(books.navigation_unsaved);
        books.flush_navigation();
        assert!(store.navigation().folder_pages.is_empty());
        assert_eq!(store.navigation().page(), 0);

        // A second sort change when folder_pages is already empty skips redundant navigation writes.
        books.set_sort(Sort::Series, cx);
        assert!(!books.navigation_unsaved, "empty folder_pages needs no navigation write");
        books.flush_navigation();

        // Changing sort from Search also clears every folder's saved page, and only writes once.
        books.navigation.folder_pages.insert(fiction.clone(), 2);
        books.navigation.folder_pages.insert(nested.clone(), 1);
        books.navigation_unsaved = true;
        books.flush_navigation();
        books.toggle_search(cx);
        books.search_for("Title", cx);
        books.go_to_page(1, cx);
        assert_eq!(books.search.as_ref().unwrap().page, 1);
        books.set_sort(Sort::RecentlyAdded, cx);
        assert_eq!((books.pager.page, books.grid.page), (0, 0));
        assert_eq!(books.search.as_ref().unwrap().page, 0);
        assert!(books.navigation.folder_pages.is_empty());
        assert!(books.navigation_unsaved);
        books.flush_navigation();
        assert!(store.navigation().folder_pages.is_empty());
        // Repeated sort change in Search avoids a redundant navigation write.
        books.set_sort(Sort::RecentlyRead, cx);
        assert!(!books.navigation_unsaved, "repeated sort change in Search needs no navigation write");
        books.flush_navigation();
        // Leaving Search lands back on page 1.
        books.toggle_search(cx);
        assert_eq!((books.pager.page, books.grid.page), (0, 0));

        // An external library_sort change mirrors page reset and folder_pages clearing.
        books.navigation.folder_pages.insert(fiction.clone(), 2);
        books.go_to_page(1, cx);
        books.flush_navigation();
        books.prelayout_due = false;
        store.update_settings(|s| s.library_sort = Sort::Title).unwrap();
        books.on_background(cx);
        assert_eq!(books.sort, Sort::Title);
        assert_eq!((books.pager.page, books.grid.page), (0, 0));
        assert!(books.navigation.folder_pages.is_empty());
        assert!(books.navigation_unsaved);
        assert!(books.prelayout_due);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn folder_views_read_no_states_and_large_folders_list_saved_states_once() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("lazy-states")?;
    let mut index = store.library();
    index.books.extend((22..60).map(|i| {
        let mut b = book(i);
        b.path = format!("/books/Fiction/Nested/{i}.epub").into();
        b
    }));
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/library3.epub");
    index.books[5].path = path.clone();
    index.books[5].metadata = library::epub::read(&path)?;
    store.save_library(&index)?;
    store.save_book("40", &BookState { last_opened: 900, progress: 2500, ..Default::default() })?;
    store.save_book("5", &BookState { last_opened: 1000, ..Default::default() })?;
    store.rebuild_home_summary(&index)?;
    store.save_navigation(&Navigation::default())?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    // The multi-root top level shows only folders: no book needs a state.
    assert!(!books.folders.is_empty() && books.books.is_empty());
    assert!(books.states.is_empty());
    // The Home summary holds the newest books, so the sleep cover still
    // finds the last one without any cached state.
    assert!(books.sleep_art(600, 800).is_some());
    // Opening a large folder lists saved states once and keeps only saved records.
    let mut loaded = false;
    let ids = || books.index.books.iter().map(|b| b.id.as_str());
    let (reads, listed) = load_states(&store, &mut HashMap::new(), &mut loaded, ids());
    assert_eq!((reads, listed, loaded), (2, true, true));
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    // Opening it reads the page's states here and asks the worker for the rest.
    assert!(!books.states_loaded);
    assert!(books.visible_book_ids().iter().all(|id| books.states.contains_key(id)));
    assert_eq!(books.states_seq, Some(books.warm_seq));
    // Once listed, later refreshes read nothing.
    let (reads, listed) = load_states(
        &store,
        &mut books.states,
        &mut books.states_loaded,
        books.index.books.iter().map(|b| b.id.as_str()),
    );
    assert_eq!((reads, listed), (2, true));
    let (reads, listed) = load_states(
        &store,
        &mut books.states,
        &mut books.states_loaded,
        books.index.books.iter().map(|b| b.id.as_str()),
    );
    assert_eq!((reads, listed), (0, false));
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn paging_sorting_and_folder_navigation_flash_only_the_grid() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("grid-only-refresh")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    let grid_rect = books.grid.rect();
    let next_pos = books.next_button(&t);
    let back_pos = books.back_button();
    let title_pos = Point::new(books.frame.head.rect().x + 5, next_pos.y);
    books.open_browse_panel(books.hand(), &t);
    let panel = books.browse_panel().unwrap().rect();
    let tile = |choice| books.browse_panel().unwrap().tile(choice).unwrap().rect().center();
    let author_pos = tile(BrowseChoice::Sort(Sort::Author));
    let list_pos = tile(BrowseChoice::View(LibraryView::List));
    books.overlay = None;
    // Back at /books/Fiction, Nested is its only child: the first cell.
    books.navigation.folder = Some("/books/Fiction".into());
    books.refresh(&t);
    let child_pos = books.grid.cells()[0].1.center();
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    let mut app = crate::app::App::new(&paperwhite(), t.clone(), Box::new(books));
    app.frame();

    // Paging a folder: the bars stay untouched; Clean is confined to the
    // grid and ordered last (after the page buttons' Ui cleanup).
    app.on_gesture(Gesture::Down(next_pos));
    app.frame();
    app.on_gesture(Gesture::Tap(next_pos));
    let updates = app.answer_frame();
    assert!(!updates.is_empty());
    assert_eq!(updates.last(), Some(&crate::platform::Update { rect: grid_rect, mode: RefreshMode::Clean }));
    assert!(
        updates[..updates.len() - 1].iter().all(|u| u.mode < RefreshMode::Clean),
        "non-flashing updates must precede Clean: {updates:?}"
    );
    // Between the status bar and the bottom bar.
    let bars = (t.sizes.status_h - 16, screen.bottom() - t.sizes.reading_bar_h + 16);
    assert!(updates.iter().all(|u| u.rect.y >= bars.0 && u.rect.bottom() <= bars.1), "the bars stay: {updates:?}");

    // A sort change: one Clean, of the covers beside the open panel. In the
    // panel only the two sorts' tiles change, and nothing above it but the
    // page buttons.
    app.on_gesture(Gesture::Down(title_pos));
    app.on_gesture(Gesture::Tap(title_pos));
    app.answer_frame();
    app.on_gesture(Gesture::Down(author_pos));
    app.on_gesture(Gesture::Tap(author_pos));
    let updates = app.answer_frame();
    let beside = Rect { w: panel.x - grid_rect.x, ..grid_rect };
    assert_eq!(updates.last(), Some(&crate::platform::Update { rect: beside, mode: RefreshMode::Clean }));
    assert!(updates[..updates.len() - 1].iter().all(|u| u.mode < RefreshMode::Clean), "one Clean: {updates:?}");
    assert!(updates.iter().all(|u| u.rect.y >= bars.0 && u.rect.bottom() <= bars.1), "the bars stay: {updates:?}");
    let in_panel: i32 = updates.iter().filter_map(|u| u.rect.intersect(&panel)).map(|r| r.w * r.h).sum();
    assert!(in_panel < panel.w * t.target * 3, "the rest of the panel stays: {updates:?}");
    // A tap outside only closes it: the covers under it come back.
    app.on_gesture(Gesture::Down(child_pos));
    app.on_gesture(Gesture::Tap(child_pos));
    let updates = app.answer_frame();
    assert!(updates.iter().all(|u| u.rect.x >= panel.x - t.sizes.radius_join - 16), "only the panel: {updates:?}");

    // Back to the folder around it: the status bar stays, Clean is confined to the grid.
    app.on_gesture(Gesture::Down(back_pos));
    app.frame();
    app.on_gesture(Gesture::Tap(back_pos));
    let updates = app.answer_frame();
    let cleans: Vec<_> = updates.iter().filter(|u| u.mode == RefreshMode::Clean).collect();
    assert_eq!(cleans.len(), 1);
    assert_eq!(updates.last().map(|u| u.mode), Some(RefreshMode::Clean));
    assert!(cleans[0].rect.bottom() <= bars.1 && cleans[0].rect.y >= grid_rect.y, "{cleans:?}");
    assert!(updates.iter().all(|u| u.rect.y >= bars.0), "the status bar stays: {updates:?}");

    // List flashes its covers like the grid's, once a page.
    app.on_gesture(Gesture::Down(child_pos));
    app.on_gesture(Gesture::Tap(child_pos));
    app.answer_frame();
    app.on_gesture(Gesture::Down(title_pos));
    app.on_gesture(Gesture::Tap(title_pos));
    app.answer_frame();
    app.on_gesture(Gesture::Down(list_pos));
    app.on_gesture(Gesture::Tap(list_pos));
    let updates = app.answer_frame();
    let cleans: Vec<_> = updates.iter().filter(|u| u.mode == RefreshMode::Clean).collect();
    assert!(
        cleans.len() == 1 && cleans[0].rect.right() <= panel.x,
        "a view change stays beside the panel: {updates:?}"
    );

    drop(app);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn collections_share_state_and_restore_folder_pages_after_reader_and_restart() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("resume")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let worker = Rc::new(Worker::stub());
    let mut books = browsing_books(&t, screen, worker.clone(), store.clone());
    with_cx(&t, screen, |cx| {
        assert_eq!(books.folders, [PathBuf::from("/books"), PathBuf::from("/other/books")]);
        let p = books.grid.cells()[0].1.center();
        tap(&mut books, p, cx);
        assert_eq!(books.folders, [PathBuf::from("/books/Fiction")]);
        assert_eq!(books.shown_book(0).unwrap().id, "20", "loose root book stays directly in the root");
        let p = books.grid.cells()[0].1.center();
        tap(&mut books, p, cx);
        let p = books.grid.cells()[0].1.center();
        tap(&mut books, p, cx);
        assert_eq!(books.books.len(), 20);
        let next = books.next_button(&t);
        tap(&mut books, next, cx);
        assert_eq!(books.pager.page, 1);
        let id = books.grid_book(books.grid.cells()[0].0).unwrap().id.clone();
        books.open(id.clone(), cx);
        assert!(books.reader.is_some());
        assert!(books.thumbnails.images.is_empty());
        let saved = BookState {
            position: crate::document::Position("same-anchor".into()),
            progress: 4321,
            ..Default::default()
        };
        store.save_book(&id, &saved).unwrap();
        books.returned(cx);
        assert_eq!(books.pager.page, 1);
        assert_eq!(books.navigation.folder, Some("/books/Fiction/Nested".into()));
        assert_eq!(books.states[&id].progress, 4321);
        let back = books.back_button();
        tap(&mut books, back, cx);
        assert_eq!(books.navigation.folder, Some("/books/Fiction".into()));
        let p = books.grid.cells()[0].1.center();
        tap(&mut books, p, cx);
        assert_eq!(books.pager.page, 1, "Back and reenter retain the folder page");
        // Home, then Library again: the exact folder and page.
        let home_btn = books.nav.rect().columns(4, 0)[Place::Home.index()].center();
        tap(&mut books, home_btn, cx);
        assert!(books.is_home());
        let card = books.nav.rect().columns(4, 0)[Place::Library.index()].center();
        tap(&mut books, card, cx);
        assert!(!books.is_home());
        assert_eq!(books.navigation.folder, Some("/books/Fiction/Nested".into()));
        assert_eq!(books.pager.page, 1);
        books.after_present();
        books.navigation_writer.flush().unwrap();
        // Reader settings saves cannot overwrite library navigation.
        store.save_settings(&store.settings()).unwrap();
        assert_eq!(store.navigation(), books.navigation);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn collection_snapshots_defer_under_touch_and_overlays_then_fall_back_safely() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("updates")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
        books.pager.page = 1;
        books.save_navigation();
        books.after_present();
        books.navigation_writer.flush().unwrap();
        let old = (*books.index).clone();
        books.pending = Some(Snapshot { partial: true, ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.navigation.folder, Some("/books/Fiction/Nested".into()));
        assert_eq!(store.navigation().page(), 1, "incomplete checkpoints cannot erase saved pages");
        books.pending = Some(Snapshot { index: Arc::new(old), ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.pager.page, 1);
        let p = books.grid.cells()[0].1.center();
        books.on_gesture(Gesture::Down(p), cx);
        books.on_gesture(Gesture::LongPress(p), cx);
        let mut kept = book(0);
        kept.path = "/books/Fiction/Nested/0.epub".into();
        books.pending = Some(Snapshot {
            index: Arc::new(LibraryIndex { books: vec![kept], ..Default::default() }),
            ..Default::default()
        });
        books.apply_pending(cx);
        assert_eq!(books.books.len(), 20);
        books.on_gesture(Gesture::End(p), cx);
        books.apply_pending(cx);
        assert_eq!(books.books.len(), 20, "menu captures the old book identity");
        books.overlay = None;
        books.open_browse_panel(crate::ui::widgets::side_panel::Side::Right, &t);
        books.apply_pending(cx);
        assert!(books.pending.is_some());
        let outside = Point::new(1, 1);
        books.on_gesture(Gesture::Down(outside), cx);
        assert!(matches!(books.on_gesture(Gesture::Tap(outside), cx), Action::None));
        assert!(books.overlay.is_none());
        assert_eq!(books.books.len(), 1, "closing a panel applies the waiting update");
        assert_eq!((books.pager.page, books.grid.cells().len()), (0, 1), "the page clamps");
        books.pending = Some(Snapshot { index: books.index.clone(), ..Default::default() });
        books.open_menu("0".into(), p, &t);
        books.tap_menu("Select", cx);
        assert!(books.pending.is_none(), "so does a book's action that stays here");
        books.end_selection(cx);
        books.pending = Some(Snapshot {
            index: Arc::new(LibraryIndex { books: vec![book(0)], ..Default::default() }),
            ..Default::default()
        });
        books.apply_pending(cx);
        books.after_present();
        books.navigation_writer.flush().unwrap();
        assert_eq!(books.navigation.folder, Some("/books".into()));
        assert_eq!(books.pager.page, 0);
        assert!(!store.navigation().folder_pages.contains_key(std::path::Path::new("/books/Fiction/Nested")));
        books.pending = Some(Snapshot::default());
        books.apply_pending(cx);
        assert!(books.navigation.folder.is_none());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn a_single_root_library_skips_the_chooser() -> anyhow::Result<()> {
    let root = temp_root("single-root");
    let library = root.join("My Library");
    std::fs::create_dir_all(&library)?;
    let store = Store::at(root.join("data"));
    store.save_library_folders(vec![root.join("documents"), library.clone()])?;
    let mut b0 = book(0);
    b0.path = library.join("loose.epub");
    let mut b1 = book(1);
    b1.path = library.join("Tolkien/hobbit.epub");
    let index = LibraryIndex { books: vec![b0, b1], ..Default::default() };
    store.save_library(&index)?;
    store.rebuild_home_summary(&index)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books =
        Books::with_library(&t, screen, Rc::new(Worker::stub()), store.clone(), Some(LibraryWorker::stub()));
    // Library skips the root chooser because only My Library has books.
    with_cx(&t, screen, |cx| {
        let card = books.nav.rect().columns(4, 0)[Place::Library.index()].center();
        tap(&mut books, card, cx);
        assert!(!books.is_home());
        assert_eq!(books.navigation.folder, Some(library.clone()));
        assert!(books.is_top_level());
        assert!(books.scanning);
        assert_eq!(books.library_subtitle(), "1 folder, 1 book", "a scan isn't told here");
        books.scanning = false;
        assert!(books.frame.back.is_none(), "no Back at single-root top level");
        assert!(books.new_folder_parent().is_some(), "New folder at single-root top level");
        // Entering a subfolder shows Back.
        books.navigate(Some(library.join("Tolkien")), cx);
        assert!(!books.is_top_level());
        assert_eq!(books.library_subtitle(), "1 book");
        assert!(books.frame.back.is_some());
        let home = books.nav.rect().columns(4, 0)[Place::Home.index()].center();
        tap(&mut books, home, cx);
        assert!(books.is_home());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// The browse panel ends under the page buttons, in a folder too, where its path
/// makes the panel longer. Where it can't (Catalogs, a low screen) it goes up to
/// the status bar; it never cuts the buttons.
#[test]
fn the_browse_panel_never_cuts_the_page_buttons() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("browse-under-header")?;
    let upright = [(1236, 1648, 300), (1272, 1696, 300), (1072, 1448, 300), (1860, 2480, 300), (600, 800, 167)];
    for (w, h, dpi) in upright.into_iter().flat_map(|(w, h, dpi)| [(w, h, dpi), (h, w, dpi)]) {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
        let next = Rect::centered(books.next_button(&t), t.target, t.target);
        let buttons = crate::ui::widgets::page_header::page_button_fill(next, &t);
        for (folder, catalogs) in [(false, false), (true, false), (false, true), (true, true)] {
            books.navigation.folder = folder.then(|| "/books/Fiction/Nested".into());
            books.has_catalogs = catalogs;
            books.refresh(&t);
            books.open_browse_panel(books.hand(), &t);
            let (panel, at) = (books.browse_panel().unwrap(), format!("{w}x{h}, folder {folder}, catalogs {catalogs}"));
            let (rect, tile) = (panel.rect(), panel.tile(BrowseChoice::Rescan).unwrap().rect());
            let covers = rect.y == books.page_area().y;
            assert!(covers || rect.y > buttons.bottom(), "{at}: {rect:?} over {buttons:?}");
            if (w, catalogs) == (1236, false) {
                assert_eq!((rect.w, rect.h, tile.h), (500, 1220, t.target), "{at}: as designed");
            }
            books.overlay = None;
        }
    }
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// The browse panel opens on the hand's side, or on the other one after a swipe
/// from its outer third; a tap outside closes it and does nothing else.
#[test]
fn swiping_up_opens_the_browse_panel_on_the_side_of_the_swipe() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("browse-side")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1236, 1648);
    let swipe = |books: &mut Books, from: i32, dir: Direction, cx: &mut EventCx| {
        let from = Point::new(from, 900);
        books.on_gesture(Gesture::Down(from), cx);
        books.on_gesture(Gesture::Swipe { dir, from, to: Point::new(from.x, 600) }, cx);
    };
    for (hand, sides) in
        [(Hand::Right, [Side::Left, Side::Right, Side::Right]), (Hand::Left, [Side::Left, Side::Left, Side::Right])]
    {
        store.update_settings(|s| s.set_hand(hand))?;
        let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
        with_cx(&t, screen, |cx| {
            books.navigate(Some("/books/Fiction/Nested".into()), cx);
            for (from, side) in [100, 618, 1136].into_iter().zip(sides) {
                swipe(&mut books, from, Direction::Up, cx);
                let panel = books.browse_panel().expect("a swipe up opens it");
                assert_eq!(panel.side, side, "{hand:?} from {from}");
                let rect = panel.rect();
                assert_eq!((rect.w, rect.bottom()), (500, 1372), "the design's panel, on the bar");
                let outside = Point::new(if side == Side::Left { 1100 } else { 100 }, 900);
                tap(&mut books, outside, cx);
                assert!(books.overlay.is_none() && books.reader.is_none());
            }
            // Sideways turns the page, as the title row's buttons do.
            swipe(&mut books, 618, Direction::Left, cx);
            assert_eq!((books.pager.page, books.frame.head.page), (1, 1));
            swipe(&mut books, 618, Direction::Left, cx);
            assert_eq!(books.pager.page, 1, "stops at the last page");
        });
    }
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn browse_by_groups_navigate_like_folders_without_folder_actions() -> anyhow::Result<()> {
    let (store, root) = browse_fixture("navigate")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    let names = |b: &Books| b.tiles.iter().map(|t| t.name.clone()).collect::<Vec<_>>();
    let ids = |b: &Books| b.shown_books().map(|b| b.id.clone()).collect::<Vec<_>>();
    with_cx(&t, screen, |cx| {
        books.choose(BrowseChoice::By(Browse::Authors), cx);
        assert_eq!(books.navigation.browse, Browse::Authors);
        assert!(books.browse_panel().unwrap().tile(BrowseChoice::By(Browse::Authors)).unwrap().on);
        books.overlay = None;
        assert_eq!(names(&books), ["Hobb, Robin", "Ann Leckie"]);
        assert!(books.is_top_level() && books.books.is_empty());

        let hobb = books.grid.cells()[0].1.center();
        tap(&mut books, hobb, cx);
        assert_eq!(books.breadcrumb(), ["Authors", "Hobb, Robin"]);
        // Her series comes first, in its order whatever the sort, then the rest.
        let headings = |b: &Books| b.grid.headings().iter().map(|&(i, _)| b.parts[i].name(b.l10n)).collect::<Vec<_>>();
        assert_eq!(headings(&books), ["Farseer", "Other books"]);
        assert_eq!((books.tiles.len(), books.books.len(), books.pager.pages), (0, 16, 3));
        assert_eq!(ids(&books)[..3], ["15", "14", "0"]);
        assert_eq!(books.library_subtitle(), "16 books");
        // Book actions: all of them, as in a folder.
        books.open_menu("0".into(), Point::new(600, 600), &t);
        let labels = books.menu_labels();
        assert!(labels.contains(&"Select") && labels.contains(&"Move"), "{labels:?}");
        books.overlay = None;

        let next = books.next_button(&t);
        tap(&mut books, next, cx);
        assert_eq!(books.pager.page, 1);
        assert_eq!(headings(&books), ["Other books"], "a part that goes on repeats its heading");
        let back = books.back_button();
        tap(&mut books, back, cx);
        assert!(books.is_top_level());
        tap(&mut books, hobb, cx);
        assert_eq!(books.pager.page, 1, "each place keeps its page");
        // The Library button goes to the view's top, and from there nowhere.
        let library = books.nav.rect().columns(4, 0)[Place::Library.index()].center();
        for _ in 0..2 {
            tap(&mut books, library, cx);
            assert!(books.is_top_level() && books.navigation.browse == Browse::Authors);
        }

        // A group's menu: no folder actions; its search finds only its books.
        books.open_group_menu(1, Point::new(600, 600), &t);
        assert_eq!(books.menu_labels(), ["Search", "Finished"]);
        books.tap_menu("Search", cx);
        books.search_for("Title", cx);
        assert_eq!(ids(&books), ["16"]);
        books.choose(BrowseChoice::AllBooks, cx);
        assert_eq!(books.books.len(), 17);
        books.overlay = None;
        books.go_to(Place::Library, cx);
        assert_eq!(books.breadcrumb(), ["Authors", "Ann Leckie"]);

        // A rescan without her book: back to the view's top.
        let mut index = store.library();
        index.books.retain(|b| b.id != "16");
        books.receive(Snapshot { index: Arc::new(index), revision: 1, ..Default::default() }, cx);
        assert!(books.is_top_level());
        assert_eq!(names(&books), ["Hobb, Robin"]);
        books.after_present();
        books.navigation_writer.flush().unwrap();
    });
    drop(books);
    // The view is remembered across restarts.
    let books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    assert_eq!(books.navigation.browse, library::groups::Browse::Authors);
    assert_eq!(names(&books), ["Hobb, Robin", "Ann Leckie"], "the saved index still has her");
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn all_books_lists_every_library_book_in_sort_order_and_is_remembered() -> anyhow::Result<()> {
    let root = temp_root("all-books");
    let store = Store::at(root.clone());
    store.save_library_folders(vec!["/books".into()])?;
    // 16 library books, some nested, titled against index order and by
    // authors in it; then one gone from disk, one in a folder no longer in
    // the list, and one outside every library folder.
    let index: Vec<Book> = (0..19)
        .map(|i| {
            let mut b = book(i);
            (b.metadata.title, b.metadata.authors) = (format!("Title {:02}", 18 - i), format!("Author {i:02}"));
            b.path = match i {
                16 => "/books/gone.epub".into(),
                17 => "/off/17.epub".into(),
                18 => "/elsewhere/18.epub".into(),
                _ if i % 3 == 0 => format!("/books/Nested/Deeper/{i}.epub").into(),
                _ => format!("/books/{i}.epub").into(),
            };
            b.available = i != 16;
            b
        })
        .collect();
    store.save_library(&LibraryIndex { books: index, ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    let all: Vec<String> = (0..16).map(|i| i.to_string()).collect();
    let mut ids: Vec<String> = Vec::new();
    with_cx(&t, screen, |cx| {
        books.set_browse(Browse::Books, cx);
        assert!(books.is_top_level() && books.tiles.is_empty() && books.folders.is_empty());
        assert_eq!((books.breadcrumb(), books.library_subtitle()), (vec!["All books".into()], "16 books".into()));
        ids = books.shown_books().map(|b| b.id.clone()).collect();
        assert_eq!(ids, all.iter().rev().cloned().collect::<Vec<_>>(), "by Title");
        books.set_sort(Sort::Author, cx);
        ids = books.shown_books().map(|b| b.id.clone()).collect();
        assert_eq!(ids, all, "by Author");
        assert_eq!(books.pager.pages, 2);
        let next = books.next_button(&t);
        tap(&mut books, next, cx);
        books.after_present();
        books.navigation_writer.flush().unwrap();
    });
    drop(books);
    let books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    assert_eq!((books.navigation.browse, books.pager.page), (Browse::Books, 1), "view and page remembered");
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn letters_are_of_alphabetical_listings_only_and_fold_accents() {
    // Every letter counts, however many start on one page.
    let texts = ["Apple", "Apricot", "Banana", "Cherry", "Fig", "Grape", "Tango"];
    assert_eq!(Books::letters(texts), [('A', 0), ('B', 2), ('C', 3), ('F', 4), ('G', 5), ('T', 6)]);

    // Accents fold as search folds them, digits share `#` (a shorter number
    // sorts first, so 300 before 2001 is in order). In the sort's own byte
    // order ASCII Z comes before É, so the accented titles after Zebra add
    // no second E and the letters stay.
    let texts = ["300", "2001", "Eel", "Zebra", "Éclair", "Émile", "Ωmega"];
    assert_eq!(Books::letters(texts), [('#', 0), ('E', 2), ('Z', 3), ('Ω', 6)]);

    // A text starting with neither a letter nor a digit sorts ahead of the
    // letters and gets none, not the letter after its quote.
    assert_eq!(Books::letters(["\"Quoted\"", "Apple", "Quince"]), [('A', 1), ('Q', 2)]);

    // A listing whose first characters go backwards has none. (The Recently
    // sorts are covered at screen level: every text is empty.)
    for texts in [["Zoo", "Apple"], ["b", "A"]] {
        assert!(Books::letters(texts).is_empty(), "{texts:?}");
    }
    assert!(Books::letters([""; 0]).is_empty());
}

/// The panel has a button for every letter on every screen, up to two
/// alphabets, inside the page and big enough to hit: a seventh in a row where
/// ten rows would make them lower.
#[test]
fn every_letter_has_a_button_that_goes_to_its_page() {
    let l10n_letters = |n: usize| ('A'..='Z').chain('А'..='Я').chain(['#', 'Ω']).take(n).zip(0..).collect::<Vec<_>>();
    for (w, h, dpi) in [(1236, 1648, 300), (1648, 1236, 300), (600, 800, 167), (800, 600, 167)] {
        let t = Theme::for_dpi(dpi);
        let area = Rect::new(0, 0, w, h - t.sizes.reading_bar_h);
        for (n, columns, width) in [(0, 4, 500), (12, 4, 500), (24, 4, 500), (25, 6, 660), (54, 6, 660), (60, 7, 763)] {
            for side in [Side::Left, Side::Right] {
                let mut panel = JumpPanel::new(side, area, l10n_letters(n), (3, 60), &t);
                let letters: Vec<_> =
                    panel.letters().into_iter().map(|(label, page, r)| (label.to_owned(), page, r)).collect();
                assert_eq!(letters.len(), n, "{w}x{h}: {n} letters");
                assert!(area.contains_rect(&panel.rect()), "{w}x{h}: {n} letters leave the page: {:?}", panel.rect());
                assert!(letters.iter().all(|(_, _, r)| panel.rect().contains_rect(r)));
                if (w, h) == (1236, 1648) {
                    let lines = letters.iter().filter(|(_, _, r)| r.y == letters[0].2.y).count();
                    assert_eq!((panel.rect().w, lines), (width, n.min(columns)), "{n} letters");
                    assert!(letters.iter().all(|(_, _, r)| r.h == t.target), "{n} letters");
                    if n == 12 {
                        assert_eq!((panel.rect().y, panel.rect().h), (768, 604), "the design's panel");
                    }
                }
                let now = std::time::Instant::now();
                for (label, page, r) in letters {
                    panel.on_gesture(&Gesture::Down(r.center()), now);
                    let event = panel.on_gesture(&Gesture::Tap(r.center()), now);
                    assert_eq!(event, Some(PanelEvent::Chosen(JumpEvent::Go(page))), "{label}");
                }
            }
        }
        // A script with no alphabet: as many as fit, from the first on.
        let many: Vec<_> = (0x4e00..0x5000).filter_map(char::from_u32).zip(0..).collect();
        let panel = JumpPanel::new(Side::Right, area, many, (0, 9), &t);
        assert!(area.contains_rect(&panel.rect()) && panel.letters().len() > 24, "{w}x{h}");
        assert_eq!(panel.letters()[0].1, 0);
    }
}

/// While + or − is held only the number changes; the page turns on release,
/// also when the finger slid off, and both stop at the ends.
#[test]
fn a_held_step_turns_the_page_on_release() {
    let t = Theme::for_dpi(300);
    let mut panel = JumpPanel::new(Side::Right, Rect::new(0, 0, 1236, 1372), Vec::new(), (3, 7), &t);
    let mut now = std::time::Instant::now();
    let [less, more] = panel.steps().map(|r| r.center());
    let off = Point::new(20, 20);
    for (at, end, page) in [(more, Gesture::End(more), 6), (less, Gesture::End(less), 0), (more, Gesture::End(off), 6)]
    {
        panel.on_gesture(&Gesture::Down(at), now);
        assert_eq!(panel.on_gesture(&Gesture::LongPress(at), now), None);
        while let Some(due) = panel.deadline() {
            now = due;
            assert!(panel.on_tick(now));
        }
        assert_eq!(panel.page(), page, "as far as it goes");
        assert_eq!(panel.on_gesture(&end, now), Some(PanelEvent::Chosen(JumpEvent::Turn(page))));
    }
    // At the end there is nothing to press.
    panel.on_gesture(&Gesture::Down(more), now);
    assert_eq!(panel.on_gesture(&Gesture::Tap(more), now), None);
    // A swipe on the panel is a tap on − or +, wherever it starts there.
    let turned = |page| Some(PanelEvent::Chosen(JumpEvent::Turn(page)));
    let mut swipe = |from, dir| {
        panel.on_gesture(&Gesture::Down(from), now);
        panel.on_gesture(&Gesture::Swipe { dir, from, to: off }, now)
    };
    assert_eq!(swipe(more, Direction::Left), None, "nothing after the last page");
    assert_eq!([swipe(more, Direction::Right), swipe(less, Direction::Right)], [turned(5), turned(4)]);
    assert_eq!(swipe(less, Direction::Left), turned(5));
    assert_eq!(swipe(off, Direction::Right), None, "beside the panel");
}

#[test]
fn letters_follow_the_listing_and_tapping_one_goes_to_its_page() -> anyhow::Result<()> {
    let root = temp_root("jump-letters");
    let store = Store::at(root.clone());
    store.save_library_folders(vec!["/books".into()])?;
    // One author per letter run, titles against index order; 24 books give
    // two tiles pages in Author sort (12 per page at 300 dpi).
    let books: Vec<Book> = (0..24)
        .map(|i| {
            let mut b = book(i);
            b.path = format!("/books/{i}.epub").into();
            let letter = ['A', 'B', 'F', 'T'][i / 6];
            b.metadata.title = format!("Title {i:02}");
            b.metadata.authors = format!("Test {letter}uthor {i:02}");
            b.metadata.author_sort = format!("{letter}uthor {i:02}, Test");
            b
        })
        .collect();
    store.save_library(&LibraryIndex { books, ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books".into()), cx);
        books.set_sort(Sort::Author, cx);
        assert_eq!(books.pager.pages, 2, "24 books at 12 per page");
        let counter = books.page_count(&t);
        tap(&mut books, counter, cx);
        let jump = books.jump().expect("the panel opens");
        let letters: Vec<_> = jump.letters().into_iter().map(|(letter, page, _)| (letter, page)).collect();
        assert_eq!(letters, [("A", 0), ("B", 0), ("F", 1), ("T", 1)]);
        let f = jump.letters()[2].2.center();
        tap(&mut books, f, cx);
        assert_eq!(books.pager.page, 1, "tapping F jumps to its page");
        assert!(books.jump().is_none());

        // The Recently sorts have no text to show.
        books.set_sort(Sort::RecentlyAdded, cx);
        assert!(books.listing_letters().is_empty());
        books.set_sort(Sort::RecentlyRead, cx);
        assert!(books.listing_letters().is_empty());

        // With a folder ahead of them, the books, which are more.
        let mut index = store.library();
        let mut folder_book = book(24);
        folder_book.path = "/books/Zoo/z.epub".into();
        folder_book.metadata.authors = "Test Zoo".into();
        folder_book.metadata.author_sort = "Zoo, Test".into();
        index.books.push(folder_book);
        store.save_library(&index).unwrap();
        books.receive(Snapshot { index: Arc::new(index), ..Default::default() }, cx);
        books.set_sort(Sort::Author, cx);
        assert_eq!(books.listing_letters(), [('A', 0), ('B', 0), ('F', 1), ('T', 1)]);

        // The Authors view orders by surname, not the displayed name: every
        // tile displays "Test …uthor NN" but sorts by "…uthor NN, Test".
        books.set_browse(Browse::Authors, cx);
        assert_eq!(books.listing_letters(), [('A', 0), ('B', 0), ('F', 1), ('T', 2), ('Z', 3)]);

        // Status groups have no order of letters.
        books.set_browse(Browse::Status, cx);
        assert!(books.listing_letters().is_empty(), "Status shows none");
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn shared_folder_names_follow_the_folders_and_navigation() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("shared-names")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    let shared = HashSet::from(["books".to_owned()]);
    assert_eq!(books.shared_names, shared, "two top-level roots are named books");
    with_cx(&t, screen, |cx| books.navigate(Some("/books".into()), cx));
    assert!(books.shared_names.is_empty(), "only the top level shows two roots together");
    with_cx(&t, screen, |cx| books.navigate(None, cx));
    assert_eq!(books.shared_names, shared, "back at the top level");
    books.roots.retain(|r| r != std::path::Path::new("/other/books"));
    books.rebuild_collections();
    books.refresh(&t);
    assert!(books.shared_names.is_empty(), "one root left with that name");
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn library_change_on_shown_page_updates_indexed_books() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("change-on-shown-page")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
        books.pager.page = 1;
        books.refresh(&t);
        let before: Vec<String> = books.shown_books().map(|b| b.id.clone()).collect();
        assert_eq!(before.len(), 20);
        // Remove the first book (shifting every later index in `self.index.books`)
        // and add a new one sorting onto the shown page.
        let removed_path = books.shown_book(0).unwrap().path.clone();
        let removed_id = books.shown_book(0).unwrap().id.clone();
        let mut added = book(99);
        added.path = "/books/Fiction/Nested/99.epub".into();
        books.apply_changes(vec![(1, PathChange::Remove(removed_path)), (2, PathChange::Add(Box::new(added)))], cx);
        assert_eq!(books.pager.page, 1);
        let mut expected = before;
        expected.retain(|id| id != &removed_id);
        expected.push("99".into());
        let visible = books.visible_book_ids();
        assert_eq!(visible, expected[12..]);
        for (i, _) in books.grid.cells() {
            let shown = books.grid_book(i).unwrap();
            let in_index = books.index.books.iter().find(|b| b.id == shown.id).unwrap();
            assert!(std::ptr::eq(shown, in_index), "grid borrows from self.index without cloning");
        }
        // A snapshot replacing `self.index` with reversed entries keeps page 1 accurate too.
        let mut next = (*books.index).clone();
        next.books.reverse();
        next.books.retain(|b| b.id != expected[12]);
        expected.remove(12);
        books.pending = Some(Snapshot { index: Arc::new(next), revision: 3, ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.visible_book_ids(), expected[12..]);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}
