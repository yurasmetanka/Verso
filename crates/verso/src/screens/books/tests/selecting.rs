//! Selecting: across pages, the circles, what ends it, and finishing and
//! deleting several.

use super::*;

#[test]
fn selection_across_pages_and_ending_rules() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("selection")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
        let first = Target::Book(books.shown_book(0).unwrap().id.clone());
        books.open_menu(books.shown_book(0).unwrap().id.clone(), Point::new(190, 650), &t);
        books.tap_menu("Select", cx);
        assert!(books.selected().contains(&first));
        books.tap_select(SelectAction::All, cx);
        assert_eq!(books.selected().len(), 20);
        // Again when all are: nothing, and nothing to do with it.
        books.tap_select(SelectAction::All, cx);
        assert!(books.selected().is_empty());
        for action in [SelectAction::Finished, SelectAction::Move, SelectAction::Delete] {
            assert!(books.select_action(action).1, "{action:?} is off");
            books.tap_select(action, cx);
        }
        assert!(books.overlay.is_none() && books.moving.is_none());
        books.tap_select(SelectAction::All, cx);
        books.go_to_page(1, cx);
        assert_eq!(books.selected().len(), 20);
        let p = books.grid.cells()[0].1.center();
        tap(&mut books, p, cx);
        assert_eq!(books.selected().len(), 19);
        books.on_gesture(Gesture::Down(p), cx);
        books.on_gesture(Gesture::LongPress(p), cx);
        books.on_gesture(Gesture::End(p), cx);
        assert!(books.menu().is_none() && books.reader.is_none());
        assert_eq!(books.selected().len(), 19);
        books.navigate(None, cx);
        assert!(books.selection.is_none());
        books.start_selection(Target::Folder("/books".into()), cx);
        assert!(books.selection.is_none(), "library roots cannot be selected");
        books.navigate(Some("/books".into()), cx);
        books.start_selection(Target::Book("20".into()), cx);
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
        assert!(books.selection.is_none());
        books.start_selection(Target::Book("0".into()), cx);
        books.toggle_search(cx);
        assert!(books.selection.is_none());
        books.edit_search(&TextInput::Insert("Titl".into()), cx);
        books.apply_search(cx);
        books.start_selection(Target::Book("0".into()), cx);
        assert!(!books.typing(), "the controls are where the keyboard was");
        books.edit_search(&TextInput::Insert("e".into()), cx);
        assert!(books.selection.is_none(), "query changes end selection");
        books.start_selection(Target::Book("0".into()), cx);
        books.tap_select(SelectAction::All, cx);
        assert_eq!(books.selected().len(), 20, "All takes the whole scoped result");
        books.tap_select(SelectAction::Cancel, cx);
        assert!(books.selection.is_none());
        assert_eq!((books.search.is_some(), books.shown_books().count()), (true, 20), "back to the results");
        books.toggle_search(cx);
        books.home_active = true;
        books.refresh(&t);
        books.start_selection(Target::Book("0".into()), cx);
        assert!(books.selection.is_none(), "Home has no selection");
        // A folder holding a library folder can be neither deleted nor
        // moved, so it is never selectable, by menu, tap or All.
        books.home_active = false;
        books.navigate(Some("/books/Fiction".into()), cx);
        let nested = PathBuf::from("/books/Fiction/Nested");
        assert!(books.folders.contains(&nested));
        books.roots.push(nested.join("Deep"));
        books.open_folder_menu(nested.clone(), Point::new(190, 650), &t);
        books.tap_menu("Select", cx);
        assert!(books.menu().is_some() && books.selection.is_none(), "Select is disabled");
        books.overlay = None;
        books.start_selection(Target::Folder(nested.clone()), cx);
        assert!(books.selection.is_none());
        books.roots.pop();
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn scans_end_selection_only_when_they_move_the_folder() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("selection-scan")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
        books.start_selection(Target::Book("0".into()), cx);
        books.toggle_selection(1);
        assert_eq!(books.selected().len(), 2);
        // A scan that drops one selected book keeps the rest selected.
        let mut index = store.library();
        index.books.retain(|b| b.id != "0");
        books.pending = Some(Snapshot { index: Arc::new(index.clone()), ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.navigation.folder, Some("/books/Fiction/Nested".into()));
        assert_eq!(books.selected().len(), 1);
        // A scan that removes the folder moves to the nearest shown ancestor
        // (the emptied Fiction root is hidden too) and ends selection.
        index.books.retain(|b| !b.path.starts_with("/books/Fiction/Nested"));
        books.pending = Some(Snapshot { index: Arc::new(index), ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.navigation.folder, Some("/books".into()));
        assert!(books.selection.is_none());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn selection_circles_refresh_in_grayscale_at_the_covers_corner() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("selection-hints")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    let (mut canvas, mut text, mut icons) = renderers(1272, 1696);
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    let cell0 = books.grid.cells()[0].1;
    let cell1 = books.grid.cells()[1].1;
    let cover0 = books.cover_rect(cell0, &t);
    let cover1 = books.cover_rect(cell1, &t);
    let badge0 = selection::circle_rect(cover0, &t);
    let badge1 = selection::circle_rect(cover1, &t);
    assert_eq!(badge0, Rect::new(cover0.x + 10, cover0.y + 10, 62, 62), "the design's place and size");
    let mut draw = |books: &mut Books| {
        let mut hints = Vec::new();
        canvas.fill(PAPER);
        books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints));
        let mode = |p: Point| hints.iter().filter(|h| h.rect.contains(p)).map(|h| h.mode).max();
        (mode(cover0.center()), mode(badge0.center()))
    };
    assert_eq!(draw(&mut books).0, Some(RefreshMode::Ui));
    with_cx(&t, screen, |cx| books.start_selection(Target::Book(books.shown_book(0).unwrap().id.clone()), cx));
    // The circle hints no mode of its own: a Fast one would stay black and
    // white for the whole selection.
    assert_ne!(draw(&mut books).1, Some(RefreshMode::Fast));
    let px = |x: i32, y: i32| canvas.gray_data()[y as usize * 1272 + x as usize];
    // Selected: a filled circle with a white tick, in a white ring.
    assert_eq!(px(badge0.center().x, badge0.y + 8), INK_FILL, "a selected circle is filled");
    assert_eq!(px(badge0.center().x, badge0.y + 2), PAPER, "its ring stands out on a dark cover");
    let check_white = (badge0.y + 10..badge0.bottom() - 10)
        .flat_map(|y| (badge0.x + 10..badge0.right() - 10).map(move |x| px(x, y)))
        .any(|g| g > 200);
    assert!(check_white, "a selected circle has a white tick");
    // Unselected: white with a 4 px line.
    assert_eq!(px(badge1.center().x, badge1.center().y), PAPER, "one not selected is white");
    assert_eq!(px(badge1.center().x, badge1.y + 2), INK, "with a line around it");
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn selecting_has_a_bar_as_high_as_the_librarys_and_nothing_moves() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("selection-bar")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    books.scanning = false;
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
        let normal = (books.grid.rect(), books.frame.strip, books.back_button());

        // Its bar takes the place of the whole bottom bar; the title opens
        // nothing.
        let bar = books.nav.rect();
        books.start_selection(Target::Book(books.shown_book(0).unwrap().id.clone()), cx);
        assert_eq!(books.grid.rect(), normal.0, "covers stay in place");
        assert!(books.frame.back.is_none());
        assert_eq!(books.selection.as_ref().unwrap().bar.rect(), bar);
        assert_eq!(bar.h, 276, "the design's height");
        assert!(books.nav.on_gesture(&Gesture::Tap(bar.center())).is_none());
        let head = books.frame.head.rect();
        tap(&mut books, Point::new(head.x + 5, head.center().y), cx);
        assert!(books.overlay.is_none() && books.selection.is_some());

        // The page buttons stay for selecting across pages.
        let next = books.next_button(&t);
        tap(&mut books, next, cx);
        assert_eq!(books.pager.page, 1);
        let p = books.grid.cells()[0].1.center();
        tap(&mut books, p, cx);
        assert_eq!(books.selected().len(), 2);

        // Cancel brings them back without leaving the folder.
        books.tap_select(SelectAction::Cancel, cx);
        assert!(books.selection.is_none());
        assert_eq!(books.navigation.folder, Some("/books/Fiction/Nested".into()));
        assert_eq!((books.grid.rect(), books.frame.strip, books.back_button()), normal);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn batch_lookup_prefers_listing_then_home_then_optional_index() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("batch-lookup")?;
    let t = Theme::for_dpi(300);
    let mut books = browsing_books(&t, Rect::new(0, 0, 1272, 1696), Rc::new(Worker::stub()), store);
    books.books = ShownBooks::Home(vec![book(0), book(0)]);
    books.home.books = [0, 1].map(|id| library::home::Entry::new(&book(id), &BookState::default())).into();
    for count in [1, 3] {
        let lookup = books.batch_books(count, &books.index.books);
        assert!(std::ptr::eq(lookup("0").unwrap(), books.shown_book(0).unwrap()));
        assert!(std::ptr::eq(lookup("1").unwrap(), &books.home.books[1].book));
        assert!(std::ptr::eq(lookup("2").unwrap(), &books.index.books[2]));
        assert!(books.batch_books(count, &[])("2").is_none());
    }
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn mixed_selection_delete_confirms_once_and_batches_updates() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("selection-delete")?;
    let library = root.join("Library");
    let folder = library.join("Folder");
    std::fs::create_dir_all(folder.join("Empty"))?;
    std::fs::write(folder.join("nested.epub"), b"book")?;
    std::fs::write(folder.join("notes.docx"), b"other")?;
    std::fs::write(library.join("loose.epub"), b"book")?;
    std::fs::write(library.join("another.epub"), b"book")?;
    let mut nested = book(0);
    nested.path = folder.join("nested.epub");
    let mut loose = book(1);
    loose.path = library.join("loose.epub");
    let mut another = book(3);
    another.path = library.join("another.epub");
    store.save_library(&LibraryIndex {
        books: vec![nested, loose, another],
        empty_folders: vec![folder.join("Empty")],
        ..Default::default()
    })?;
    let mut settings = store.settings();
    settings.library_folders = Some(vec![library.clone()]);
    store.save_settings(&settings)?;
    for id in ["0", "1", "3"] {
        store.save_book(id, &BookState { progress: 3500, ..Default::default() })?;
    }
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books_live(&t, screen, Rc::new(Worker::stub()), store.clone());
    wait_while(&mut books, &t, screen, |b| b.scanning || b.working);
    with_cx(&t, screen, |cx| {
        books.navigate(Some(library.clone()), cx);
        let mut targets = vec![Target::Book("3".into()), Target::Folder(folder.clone()), Target::Book("1".into())];
        use files::DeleteItem;
        assert!(matches!(
            books.delete_items(&targets).as_slice(),
            [DeleteItem::Book { id: a, .. }, DeleteItem::Folder(p), DeleteItem::Book { id: b, .. }]
                if a == "3" && p == &folder && b == "1"
        ));
        targets.push(Target::Folder(library.clone()));
        books.start_move(targets.clone(), cx);
        books.delete_selection(targets.clone(), cx);
        assert!(books.moving.is_none() && books.pending_deletes.is_empty());
        targets.pop();
        targets.push(Target::Book("missing".into()));
        books.start_move(targets, cx);
        assert!(books.moving.is_none());
        assert_eq!(cx.toast.take().unwrap().text, cx.l10n.t("library-selection-changed"));
        books.start_selection(Target::Folder(folder.clone()), cx);
        books.tap_select(SelectAction::All, cx);
        let extra = books.folders.len() + books.shown_books().position(|b| b.id == "3").unwrap();
        books.toggle_selection(extra);
        books.tap_select(SelectAction::Delete, cx);
        let counting = |books: &Books| matches!(books.ask().unwrap().stage, Stage::Counting(_));
        assert!(counting(&books) && folder.exists());
        assert_eq!(books.ask().unwrap().text(), "Counting…");
        books.answer(true, cx);
        assert!(counting(&books), "Delete waits for the count");
        books.run_pending_work(cx);
        assert!(!books.has_pending_work() && folder.exists(), "counting does not delete or redispatch");
        wait_deleting(&mut books, cx);
        let question = books.ask().unwrap();
        assert_eq!(question.title(cx.l10n), "Delete 2 items?");
        assert_eq!(
            question.text(),
            "These go from this Kindle, with your place in each book: 2 folders, 2 books and 1 other file."
        );
        books.answer(false, cx);
        assert!(folder.exists() && books.selection.is_some());
        books.toggle_selection(extra);
        Arc::make_mut(&mut books.index).books.iter_mut().find(|b| b.id == "3").unwrap().path = library.join("old.epub");
        books.tap_select(SelectAction::Delete, cx);
        books.run_pending_work(cx);
        wait_deleting(&mut books, cx);
        // Confirmation resolves paths again after the count.
        Arc::make_mut(&mut books.index).books.iter_mut().find(|b| b.id == "3").unwrap().path =
            library.join("another.epub");
        books.answer(true, cx);
        // The panel says so first; deleting waits for that frame.
        let deleting =
            |books: &Books| books.ask().is_some_and(|q| q.stage == Stage::Working && q.text() == "Deleting…");
        assert!(deleting(&books) && books.has_pending_work() && folder.exists());
        books.answer(false, cx);
        assert!(deleting(&books), "the panel ignores touches while deleting");
        books.run_pending_work(cx);
        // The worker may already be deleting, so the folder can be gone here.
        assert!(!books.has_pending_work() && books.pending_deletes.len() == 1, "a confirmed delete dispatches once");
        assert!(deleting(&books), "it stays open while deleting");
        books.answer(false, cx);
        assert!(deleting(&books), "and keeps ignoring touches");
        wait_deleting(&mut books, cx);
        assert!(books.selection.is_none() && books.ask().is_none());
        assert!(!folder.exists() && !library.join("loose.epub").exists() && !library.join("another.epub").exists());
        assert!(books.index.books.is_empty());
        assert_eq!(store.book("0").progress, 0);
        assert_eq!(store.book("1").progress, 0);
        assert_eq!(store.book("3").progress, 0);
        assert!(books.index.empty_folders.contains(&library));
        let stale = store.library();
        books.pending = Some(Snapshot { index: Arc::new(stale), ..Default::default() });
        books.apply_pending(cx);
        assert!(books.index.books.is_empty(), "older snapshots cannot restore a batch delete");
        // The worker doesn't know the book added below: what it still sends
        // about the delete would take it away.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !books.changes.is_empty() {
            assert!(std::time::Instant::now() < deadline, "the worker never caught up with the delete");
            std::thread::sleep(std::time::Duration::from_millis(5));
            books.on_background(cx);
        }
        let blocked = library.join("blocked.epub");
        std::fs::create_dir(&blocked).unwrap();
        let mut survivor = book(2);
        survivor.path = blocked;
        let mut index = (*books.index).clone();
        index.books.push(survivor);
        books.index = Arc::new(index);
        books.collections = Arc::new(Collections::from_index(&books.index, &books.roots));
        books.refresh(&t);
        books.start_selection(Target::Book("2".into()), cx);
        books.delete_selection(vec![Target::Book("2".into())], cx);
        wait_deleting(&mut books, cx);
        let (title, text) = books.stopped().unwrap();
        assert_eq!(title, "Deleted 0 of 1");
        assert!(text.ends_with("couldn’t be deleted. It is still there."), "{text}");
        assert!(books.index.books.iter().any(|b| b.id == "2"));
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// Finished marks the books selected and those in the folders selected, once
/// asked; when all are finished already, the other way round.
#[test]
fn finishing_several_counts_the_books_in_folders_and_ends_the_selection() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("selection-finish")?;
    let mut settings = store.settings();
    settings.library_folders = Some(vec!["/books".into()]);
    store.save_settings(&settings)?;
    store.save_book("3", &BookState { finished: true, ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books_live(&t, screen, Rc::new(Worker::stub()), store.clone());
    // The first scan says /books isn't there, over any other toast.
    wait_while(&mut books, &t, screen, |b| b.missing_roots.is_empty());
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books".into()), cx);
        for (title, text, done, toast) in [
            (
                "Finish 2 items?",
                "The 20 books not finished yet will be marked as finished. Your place in each stays.",
                true,
                "Marked 20 books as finished",
            ),
            (
                "Not finished any more?",
                "The 21 books will be marked as not finished.",
                false,
                "Marked 21 books as not finished",
            ),
        ] {
            books.start_selection(Target::Book("20".into()), cx);
            books.tap_select(SelectAction::All, cx);
            books.tap_select(SelectAction::Finished, cx);
            let question = books.ask().expect("it asks first");
            assert_eq!(question.title(cx.l10n), title);
            assert!(question.text().starts_with(text), "{}", question.text());
            books.answer(false, cx);
            assert_eq!(books.selected().len(), 2, "Leave as is goes back to the selection");
            books.tap_select(SelectAction::Finished, cx);
            books.answer(true, cx);
            books.run_pending_work(cx);
            wait_marking(&mut books, cx);
            assert!(books.ask().is_none() && books.selection.is_none());
            assert_eq!(cx.toast.take().unwrap().text, toast);
            assert!((0..21).all(|id| store.book(&id.to_string()).finished == done));
        }
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// `id` names a store book shown in the current view: its context menu
/// hides Select, Move and Delete, and neither the menu nor a bulk selection
/// takes it.
fn assert_store_book_protected(books: &mut Books, id: &str, t: &Theme, cx: &mut EventCx) {
    books.open_menu(id.into(), Point::new(600, 600), t);
    let labels = books.menu_labels();
    for hidden in ["Select", "Move", "Delete"] {
        assert!(!labels.contains(&hidden), "{labels:?}");
    }
    books.overlay = None;
    let store = Target::Book(id.into());
    books.start_selection(store.clone(), cx);
    assert!(books.selection.is_none(), "the menu cannot select a store book");
    // With an ordinary book selected, tapping the store book's cell and
    // All both leave it out.
    let normal = books
        .shown_books()
        .find(|b| b.id != id && !crate::library::format::is_store_book(&b.path))
        .map(|b| b.id.clone());
    if let Some(normal) = normal {
        books.start_selection(Target::Book(normal), cx);
        let index = books.lead() + books.shown_books().position(|b| b.id == id).unwrap();
        books.toggle_selection(index);
        assert!(!books.selected().contains(&store), "a tap selects no store book");
        books.tap_select(SelectAction::All, cx);
        assert!(!books.selected().contains(&store), "All skips store books");
        books.end_selection(cx);
    }
}

#[test]
fn store_books_hide_actions_and_stay_out_of_bulk_selection() -> anyhow::Result<()> {
    let (store, root) = store_books_fixture("store-protected")?;
    let _kobo = crate::platform::storage::override_store_books("/store");
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| {
        // Folders: inside the store folder, where its books show.
        books.navigate(Some("/store".into()), cx);
        assert_eq!(books.shown_books().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["20", "21"]);
        assert_store_book_protected(&mut books, "20", &t, cx);
        // The book's details name its file without the hidden folder path.
        let book = books.index.books.iter().find(|b| b.id == "20").unwrap().clone();
        let known = about::Known::of(&book, &BookState::default(), cx.l10n);
        assert_eq!(known.file, [("File".into(), "20".into())]);

        // Groups: the Unknown author group holds every fixture book.
        books.set_browse(Browse::Authors, cx);
        books.open_group(Some(String::new()), cx);
        assert!(books.shown_books().any(|b| b.id == "20"));
        assert_store_book_protected(&mut books, "20", &t, cx);

        // Search: "Title 2" matches store and ordinary books alike.
        books.toggle_search(cx);
        books.edit_search(&TextInput::Insert("Title 2".into()), cx);
        cx.now = books.deadline().expect("typing arms the search debounce");
        books.on_tick(cx);
        assert!(books.shown_books().any(|b| b.id == "20") && books.shown_books().any(|b| b.id == "2"));
        assert_store_book_protected(&mut books, "20", &t, cx);

        // Home: a stripped summary entry of the store book.
        books.toggle_search(cx);
        let book = books.index.books.iter().find(|b| b.id == "20").unwrap().clone();
        books.home_active = true;
        books.books = ShownBooks::Home(vec![book]);
        assert_store_book_protected(&mut books, "20", &t, cx);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}
