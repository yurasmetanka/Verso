//! Library search: scope, snapshots, typing, where it starts, what the page
//! takes while the keyboard is open, and the searches kept.

use super::*;
use crate::store::SearchedIn;

#[test]
fn search_preserves_scope_query_result_page_and_underlying_navigation() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("search-return")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction".into()), cx);
        let before = books.navigation.clone();
        books.toggle_search(cx);
        assert_eq!(
            books.search.as_ref().unwrap().scope,
            Scope::Collection { folder: "/books/Fiction".into(), store_books: None }
        );
        assert!(books.on_text_input(&TextInput::Insert("Title".into()), cx));
        assert!(books.on_text_input(&TextInput::Submit, cx));
        assert_eq!(books.books.len(), 20, "folder search includes nested books");
        assert!(books.folders.is_empty());
        let next = books.next_button(&t);
        tap(&mut books, next, cx);
        assert_eq!(books.pager.page, 1);
        books.after_present();
        let id = books.grid_book(books.grid.cells()[0].0).unwrap().id.clone();
        books.open(id.clone(), cx);
        store
            .save_book(
                &id,
                &BookState {
                    progress: 4321,
                    position: crate::document::Position("anchor".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        books.returned(cx);
        assert_eq!(books.pager.page, 1);
        let search = books.search.as_ref().unwrap();
        assert_eq!(search.field.value(), "Title");
        assert_eq!(search.scope, Scope::Collection { folder: "/books/Fiction".into(), store_books: None });
        assert_eq!(books.states[&id].progress, 4321);
        // The writer thread persists asynchronously; make the newest
        // snapshot durable so the file read below cannot race it.
        books.navigation_writer.flush().unwrap();
        assert_eq!(store.navigation(), before, "search paging never overwrites library navigation");
        books.open(id, cx);
        let reader = books.reader.as_mut().unwrap();
        reader.receive(Reply::Error { generation: books.generation, message: "fixture open failure".into() }, cx);
        assert!(reader.open_error().is_some());
        books.returned(cx);
        assert_eq!(books.pager.page, 1, "failed opens preserve the search too");
        books.toggle_search(cx);
        assert_eq!(books.navigation, before);
        assert_eq!(books.pager.page, before.page());
        assert_eq!(books.folders, [PathBuf::from("/books/Fiction/Nested")]);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn search_snapshots_capture_touches_update_matches_and_never_broaden_missing_scope() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("search-scan")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction".into()), cx);
        books.toggle_search(cx);
        books.edit_search(&TextInput::Insert("Needle".into()), cx);
        cx.now = books.deadline().expect("typing arms search debounce");
        books.on_tick(cx);
        assert!(books.books.is_empty());
        let mut index = (*books.index).clone();
        index.books[0].metadata.title = "NEEDLE".into();
        books.pending = Some(Snapshot { index: Arc::new(index.clone()), ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.books.len(), 1, "an open keyboard does not block updates");
        books.search_for("epub", cx);
        assert_eq!(books.books.len(), 20);
        books.go_to_page(2, cx);
        let p = books.grid.cells()[0].1.center();
        books.on_gesture(Gesture::Down(p), cx);
        index.books.retain(|b| b.id == "0");
        books.pending = Some(Snapshot { index: Arc::new(index), ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.books.len(), 20);
        books.on_gesture(Gesture::Cancel(p), cx);
        assert_eq!(books.books.len(), 1);
        assert_eq!(books.pager.page, 0);
        // Menus and sheets retain the old identity until dismissed.
        books.open_menu("0".into(), p, &t);
        books.pending = Some(Snapshot::default());
        books.apply_pending(cx);
        assert!(books.pending.is_some());
        books.overlay = None;
        books.open_browse_panel(crate::ui::widgets::side_panel::Side::Right, &t);
        books.apply_pending(cx);
        assert!(books.pending.is_some());
        books.overlay = None;
        books.apply_pending(cx);
        assert!(books.books.is_empty());
        assert_eq!(
            books.search.as_ref().unwrap().scope,
            Scope::Collection { folder: "/books/Fiction".into(), store_books: None }
        );
        assert!(books.navigation.folder.is_none());
        books.toggle_search(cx);
        assert!(books.navigation.folder.is_none());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn search_typing_debounces_and_flushes_on_clear_submit_or_dismiss() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("search-debounce")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    books.working = false;
    with_cx(&t, screen, |cx| {
        books.toggle_search(cx);
        books.edit_search(&TextInput::Insert("Title".into()), cx);
        books.apply_search(cx);
        books.status = Default::default();
        assert_eq!(books.books.len(), 22);
        assert!(books.deadline().is_none());
        assert!(!books.busy());

        // Rapid typing updates the field immediately but defers matching/sorting.
        let t0 = cx.now;
        books.edit_search(&TextInput::Insert("N".into()), cx);
        let d1 = books.deadline().expect("first keystroke arms debounce");
        assert_eq!(d1, t0 + SEARCH_DEBOUNCE);
        assert!(books.busy());
        assert_eq!(books.search.as_ref().unwrap().field.value(), "TitleN");
        assert_eq!(books.books.len(), 22, "results wait for the debounce");

        cx.now = t0 + std::time::Duration::from_millis(50);
        books.edit_search(&TextInput::Insert("eedle".into()), cx);
        let d2 = books.deadline().expect("subsequent keystroke extends debounce");
        assert_eq!(d2, cx.now + SEARCH_DEBOUNCE);
        assert_eq!(books.books.len(), 22);

        // Ticking just before the deadline does not apply yet.
        cx.now = d2 - std::time::Duration::from_millis(1);
        books.on_tick(cx);
        assert!(books.busy());
        assert_eq!(books.books.len(), 22);

        // Ticking at the deadline applies the folded query once.
        cx.now = d2;
        books.on_tick(cx);
        assert!(books.deadline().is_none());
        assert!(!books.busy());
        assert!(books.books.is_empty());

        // Trailing whitespace does not change the folded query, so no debounce is armed.
        books.edit_search(&TextInput::Insert(" ".into()), cx);
        assert!(books.deadline().is_none());
        assert!(!books.busy());

        // Clear applies immediately without waiting for a debounce tick.
        books.edit_search(&TextInput::Clear, cx);
        assert!(books.deadline().is_none());
        assert!(!books.busy());
        assert!(books.asks_nothing() && !books.frame.head.menu, "nothing to sort");

        // Typing then backspacing back to the committed query cancels the pending debounce.
        books.edit_search(&TextInput::Insert("x".into()), cx);
        assert!(books.deadline().is_some());
        books.edit_search(&TextInput::Backspace, cx);
        assert!(books.deadline().is_none());
        assert!(!books.busy());

        // Submit flushes a pending debounced edit immediately.
        books.edit_search(&TextInput::Insert("Needle".into()), cx);
        assert!(books.deadline().is_some());
        books.edit_search(&TextInput::Submit, cx);
        assert!(books.deadline().is_none());
        assert!(!books.busy());
        assert!(!books.typing());
        assert!(books.books.is_empty());

        // Dismiss also flushes a pending debounced edit immediately.
        books.show_keyboard(true, &t);
        books.edit_search(&TextInput::Clear, cx);
        books.edit_search(&TextInput::Insert("Missing".into()), cx);
        assert!(books.deadline().is_some());
        books.edit_search(&TextInput::Dismiss, cx);
        assert!(books.deadline().is_none());
        assert!(!books.busy());
        assert!(books.books.is_empty());

        // Closing search drops any pending debounce.
        books.show_keyboard(true, &t);
        books.edit_search(&TextInput::Insert("!".into()), cx);
        assert!(books.deadline().is_some());
        books.toggle_search(cx);
        assert!(books.deadline().is_none());
        assert!(!books.busy());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn typing_uses_local_updates_and_input_without_the_keyboard_isnt_taken() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("search-refresh")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| books.toggle_search(cx));
    let mut app = crate::app::App::new(&paperwhite(), t.clone(), Box::new(books));
    app.frame();
    for text in ["q", "s", "p", "v", "ГРЕЦИЯ"] {
        assert!(app.on_text_input(&TextInput::Insert(text.into())));
        assert!(!app.wants_exit());
        let updates = app.frame();
        assert!(!updates.is_empty());
        assert!(updates.iter().all(|u| u.mode < RefreshMode::Clean && u.rect.y >= t.sizes.title_y));
    }
    assert!(app.on_text_input(&TextInput::Clear));
    assert!(app.frame().iter().all(|u| u.mode < RefreshMode::Clean));
    assert!(app.on_text_input(&TextInput::Submit));
    app.frame();
    assert!(!app.on_text_input(&TextInput::Insert("q".into())), "unfocused input can reach simulator shortcuts");
    app.on_sleep();
    assert!(!app.on_text_input(&TextInput::Insert("x".into())));
    drop(app);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn search_starts_where_it_was_opened_and_names_the_place() -> anyhow::Result<()> {
    let (store, root) = browse_fixture("search-here")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    // Opens the tile named `name` in the current view of groups.
    fn open(b: &mut Books, name: &str, cx: &mut EventCx) {
        let tile = b.tiles.iter().find(|t| t.name == name).unwrap_or_else(|| panic!("no tile {name}"));
        let group = tile.group.clone();
        b.open_group(Some(group), cx);
    }
    let everything: Vec<String> = (0..17).map(|i| i.to_string()).collect();
    type Place = fn(&mut Books, &mut EventCx);
    let cases: [(&str, Place, Option<&str>, Vec<String>); 7] = [
        ("Home", |b, cx| b.open_home(cx), None, everything.clone()),
        ("a subfolder", |b, cx| b.navigate(Some("/books/Leckie".into()), cx), Some("Leckie"), vec!["16".into()]),
        (
            "an author",
            |b, cx| {
                b.set_browse(Browse::Authors, cx);
                open(b, "Ann Leckie", cx);
            },
            Some("Ann Leckie"),
            vec!["16".into()],
        ),
        (
            "books in no series",
            |b, cx| {
                b.set_browse(Browse::Series, cx);
                open(b, "Not in a series", cx);
            },
            Some("Not in a series"),
            (0..14).chain([16]).map(|i| i.to_string()).collect(),
        ),
        (
            "a genre",
            |b, cx| {
                b.set_browse(Browse::Genres, cx);
                open(b, "Fantasy", cx);
            },
            Some("Fantasy"),
            (0..16).map(|i| i.to_string()).collect(),
        ),
        ("the Authors top", |b, cx| b.set_browse(Browse::Authors, cx), None, everything.clone()),
        ("the single-root Folders top", |b, cx| b.set_browse(Browse::Folders, cx), None, everything.clone()),
    ];
    with_cx(&t, screen, |cx| {
        for (place, go, here, ids) in cases {
            books.set_browse(Browse::Folders, cx);
            books.navigate(Some("/books".into()), cx);
            go(&mut books, cx);
            books.toggle_search(cx);
            books.search_for("Title", cx);
            let mut shown: Vec<_> = books.shown_books().map(|b| b.id.clone()).collect();
            shown.sort_by_key(|id| id.parse::<usize>().unwrap());
            assert_eq!(shown, ids, "{place}: starts in here when there is one");
            // The panel offers that place and everything, or neither.
            books.open_browse_panel(books.hand(), &t);
            let tile = books.browse_panel().unwrap().tile(BrowseChoice::Here);
            assert_eq!(tile.map(|tile| (tile.label(), tile.on)), here.map(|name| (name, true)), "{place}");
            if here.is_some() {
                books.choose(BrowseChoice::AllBooks, cx);
                assert_eq!(books.books.len(), everything.len(), "{place}: All books");
                books.choose(BrowseChoice::Here, cx);
                assert_eq!(books.books.len(), ids.len(), "{place}: back in here");
            }
            books.overlay = None;
            // Nothing in one place says where.
            books.search_for("Title no book has", cx);
            assert_eq!(books.nothing_in(cx.l10n).as_deref(), here, "{place}");
            books.toggle_search(cx);
        }
        books.navigate(Some("/books/Leckie".into()), cx);
        books.toggle_search(cx);
        books.search_for("Title 3", cx);
        assert!(books.books.is_empty());
    });
    // Its button looks everywhere.
    let (mut canvas, mut text, mut icons) = renderers(screen.w, screen.h);
    books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
    let button = books.search.as_ref().unwrap().everywhere.rect();
    with_cx(&t, screen, |cx| {
        tap(&mut books, button.center(), cx);
        assert_eq!((books.nothing_in(cx.l10n), books.books.is_empty()), (None, false));
        assert!(!books.search.as_ref().unwrap().typing());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn folder_search_picks_the_store_folders_books_by_the_tree() -> anyhow::Result<()> {
    let (store, root) = store_books_fixture("search-store")?;
    let _kobo = crate::platform::storage::override_store_books("/store");
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| {
        // The root's counts include the store folder's books, which are not
        // beneath it on disk: its own scope picks them the same way.
        books.navigate(Some("/books".into()), cx);
        assert_eq!(books.collections.book_count(Some("/books".as_ref())), 22);
        let scope = books.collection_scope("/books".into());
        let mut cache = SearchCache::default();
        cache.sync(&books.index);
        let found: Vec<_> =
            books.index.books.iter().filter(|b| cache.matches(b, "", &scope)).map(|b| b.id.clone()).collect();
        assert_eq!(found.len(), 22, "the root's scope picks the store books its counts include");
        // Searching inside the store folder finds exactly its books.
        books.navigate(Some("/store".into()), cx);
        books.toggle_search(cx);
        books.search_for("Title", cx);
        let mut ids: Vec<_> = books.shown_books().map(|b| b.id.clone()).collect();
        ids.sort_by_key(|id| id.parse::<usize>().unwrap());
        assert_eq!(ids, ["20", "21"]);
        books.toggle_search(cx);
        // An ordinary folder stays prefix-only: the store's books don't
        // count in it and don't show in its search.
        books.navigate(Some("/books/Fiction".into()), cx);
        assert_eq!(books.collections.book_count(Some("/books/Fiction".as_ref())), 10);
        books.toggle_search(cx);
        books.search_for("Title", cx);
        assert_eq!(books.books.len(), 10);
        books.toggle_search(cx);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn the_page_works_beside_the_keyboard_and_a_tap_on_nothing_puts_it_away() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("search-page")?;
    store.update_settings(|s| s.library_view = LibraryView::Tiles)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1236, 1648);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| {
        books.toggle_search(cx);
        let nothing = Point::new(600, 900);
        assert!(!books.frame.head.menu, "nothing to sort");
        books.edit_search(&TextInput::Insert("Title".into()), cx);
        books.apply_search(cx);
        assert_eq!(books.grid.cells().len(), 5, "rows, whatever Library shows");
        // Books found while a finger is on a key don't take its letter.
        let block = books.search.as_ref().unwrap().keyboard.rect();
        let space = Point::new(600, block.bottom() - t.mm(1.85) - t.target / 2);
        books.on_gesture(Gesture::Down(space), cx);
        books.edit_search(&TextInput::Insert(" 1".into()), cx);
        books.apply_search(cx);
        assert_eq!(books.books.len(), 11, "Title 1 and 10 to 19");
        books.on_gesture(Gesture::Tap(space), cx);
        assert_eq!(books.search.as_ref().unwrap().field.value(), "Title 1 ");
        for _ in 0..3 {
            books.edit_search(&TextInput::Backspace, cx);
        }
        books.apply_search(cx);
        let next = books.next_button(&t);
        tap(&mut books, next, cx);
        assert!(books.typing() && books.pager.page == 1, "the arrows turn pages");
        // The first book on the page stays on it.
        let first = books.visible_book_ids()[0].clone();
        books.go_to_page(3, cx);
        tap(&mut books, next, cx);
        tap(&mut books, Point::new(600, 900 + 100), cx);
        assert!(!books.typing());
        assert_eq!(books.grid.cells().len(), 22 - 16);
        books.go_to_page(0, cx);
        assert_eq!(books.grid.cells().len(), 8);
        assert!(books.visible_book_ids().contains(&first));

        // The field in the bar types again, or empties itself.
        let field = books.search.as_ref().unwrap().field.rect();
        assert_eq!(field, books.nav.strip().unwrap());
        tap(&mut books, field.center(), cx);
        assert!(books.typing());
        assert_eq!(books.search.as_ref().unwrap().field.rect(), Rect::new(26, 1040, 1184, 112));
        books.edit_search(&TextInput::Submit, cx);
        let clear = books.search.as_ref().unwrap().field.clear_rect(&t).unwrap().center();
        tap(&mut books, clear, cx);
        assert!(books.asks_nothing() && !books.typing());

        // The title puts the keyboard away for its panel; so does a book.
        books.show_keyboard(true, &t);
        books.edit_search(&TextInput::Insert("Title".into()), cx);
        books.apply_search(cx);
        books.choose(BrowseChoice::Sort(Sort::Author), cx);
        assert!(!books.typing() && books.browse_panel().is_some());
        books.overlay = None;
        books.show_keyboard(true, &t);
        books.edit_search(&TextInput::Insert("Nope".into()), cx);
        books.apply_search(cx);
        assert!(books.books.is_empty());
        tap(&mut books, nothing, cx);
        assert!(!books.typing(), "a tap on nothing");
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn searches_are_kept_for_the_search_key_or_an_opened_book_and_run_again_from_the_empty_page() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("searched-before")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1236, 1648);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    let row = |books: &Books, i: usize| books.search.as_ref().unwrap().rows().cells()[i].1.center();
    with_cx(&t, screen, |cx| {
        books.toggle_search(cx);
        assert!(books.search.as_ref().unwrap().rows().cells().is_empty(), "none yet");
        books.edit_search(&TextInput::Insert("Title 1".into()), cx);
        books.apply_search(cx);
        books.edit_search(&TextInput::Dismiss, cx);
        assert!(store.typed().searches(SearchedIn::Library).is_empty(), "only typed");
        books.search_for("Title 2", cx);
        assert_eq!(store.typed().searches(SearchedIn::Library), ["Title 2"], "the Search key");
        books.show_keyboard(true, &t);
        books.edit_search(&TextInput::Clear, cx);
        books.edit_search(&TextInput::Insert("title 3".into()), cx);
        books.apply_search(cx);
        let book = books.grid.cells()[0].1.center();
        tap(&mut books, book, cx);
        assert!(books.reader.is_some(), "a book opens beside the keyboard");
        assert_eq!(store.typed().searches(SearchedIn::Library), ["title 3", "Title 2"], "a book from it");
        books.returned(cx);
        assert_eq!((books.books.len(), books.typing()), (1, false), "coming back keeps the search");

        books.edit_search(&TextInput::Clear, cx);
        books.show_keyboard(true, &t);
        let second = row(&books, 1);
        tap(&mut books, second, cx);
        assert_eq!(books.search.as_ref().unwrap().field.value(), "Title 2");
        assert!(!books.typing() && books.books.len() == 3, "Title 2, 20 and 21");
        assert_eq!(
            store.typed().searches(SearchedIn::Library),
            ["Title 2", "title 3"],
            "the last one searched for is first"
        );

        // Held: one goes, or all.
        books.edit_search(&TextInput::Clear, cx);
        let hold = |books: &mut Books, cx: &mut EventCx| {
            let at = row(books, 0);
            books.on_gesture(Gesture::Down(at), cx);
            books.on_gesture(Gesture::LongPress(at), cx);
            books.on_gesture(Gesture::End(at), cx);
        };
        hold(&mut books, cx);
        assert_eq!(books.menu_labels(), ["Remove", "Remove all"]);
        assert_eq!(books.search.as_ref().unwrap().rows().pressed(), None, "not left pressed under the panel");
        books.tap_menu("Remove", cx);
        assert_eq!(store.typed().searches(SearchedIn::Library), ["title 3"]);
        hold(&mut books, cx);
        books.tap_menu("Remove all", cx);
        assert!(store.typed().searches(SearchedIn::Library).is_empty());
        assert!(books.search.as_ref().unwrap().rows().cells().is_empty());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn the_empty_page_shows_the_newest_books_of_the_place_searched_in() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("search-lately")?;
    let mut index = store.library();
    // Book 3 is the newest, then the one in the other folder; 7 and 5 were
    // copied together, so their titles order them.
    for (id, added) in [(3, 90), (21, 80), (7, 70), (5, 70), (20, 60)] {
        index.books[id].stamp.modified_secs = 2_000_000_000 + added;
    }
    store.save_library(&index)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1236, 1648);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    with_cx(&t, screen, |cx| {
        let library = library_grid(screen, library_area(screen, &t), Items::Count(4), LibraryView::Tiles, &t);
        books.toggle_search(cx);
        assert_eq!(books.visible_book_ids(), ["3", "21", "5", "7"], "whatever Library's order and view are");
        let sizes = |grid: &Grid| grid.cells().iter().map(|(_, c)| (c.x, c.w, c.h)).collect::<Vec<_>>();
        assert_eq!(sizes(&books.grid), sizes(&library), "Library's covers, so its cached pictures");
        assert!(books.search.as_ref().unwrap().rows().cells().is_empty(), "only the covers");

        // Held and tapped as in Library.
        let cover = books.grid.cells()[1].1.center();
        for g in [Gesture::Down(cover), Gesture::LongPress(cover), Gesture::End(cover)] {
            books.on_gesture(g, cx);
        }
        assert!(matches!(&books.overlay, Some(Overlay::Menu(MenuTarget::Book(id, _), _)) if id == "21"));
        books.overlay = None;
        tap(&mut books, cover, cx);
        assert_eq!(books.open_book_id(), Some("21"));
        assert!(store.typed().searches(SearchedIn::Library).is_empty());
        books.returned(cx);
        assert_eq!((books.visible_book_ids().len(), books.typing()), (4, false), "back on the covers");

        // The earlier searches go under them; what is found takes their place.
        books.search_for("Title 2", cx);
        assert_eq!((books.books.len(), books.list()), (3, true));
        books.show_keyboard(true, &t);
        books.edit_search(&TextInput::Clear, cx);
        let first = books.search.as_ref().unwrap().rows().cells()[0].1;
        assert!(first.y > books.grid.rect().bottom() && books.visible_book_ids().len() == 4);
        books.toggle_search(cx);

        // In a folder, those in it, until everything is searched.
        books.navigate(Some("/books/Fiction".into()), cx);
        books.toggle_search(cx);
        assert_eq!(books.visible_book_ids()[..3], ["3", "5", "7"]);
        books.set_scope(true, cx);
        assert_eq!(books.visible_book_ids()[..2], ["3", "21"]);
        books.toggle_search(cx);

        books.pending = Some(Snapshot::default());
        books.apply_pending(cx);
        books.toggle_search(cx);
        assert!(books.books.is_empty() && books.grid.cells().is_empty(), "no books, no row");
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}
