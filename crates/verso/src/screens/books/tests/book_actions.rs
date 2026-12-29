//! Book and folder actions: deleting, naming folders, marking finished,
//! the pages Details and Synopsis.

use super::*;
use crate::screens::about_book::synopsis_html;
use crate::screens::books::text::reading_stats;
use crate::store::Hand;

#[test]
fn book_actions_hide_inapplicable_removal_and_keep_delete_routing() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("conditional-actions")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    // Browsing in Library never offers the removal.
    let reading = BookState { position: crate::document::Position("saved-position".into()), ..Default::default() };
    store.save_book("0", &reading).unwrap();
    books.set_book_state("0".into(), reading);
    books.open_menu("0".into(), Point::new(600, 600), &t);
    assert!(!books.menu_labels().contains(&"Off Home"));
    assert!(books.menu_labels().contains(&"Gave up"));
    books.overlay = None;
    books.home_active = true;
    with_cx(&t, screen, |cx| {
        // Details, Finished and Delete always; Pin but for a book given up.
        for (position, hidden, finished, dnf, more) in [
            ("", false, false, false, &["Pin"][..]),
            ("saved-position", false, false, false, &["Gave up", "Pin", "Off Home"]),
            ("saved-position", true, false, false, &["Gave up", "Pin"]),
            ("saved-position", false, true, false, &["Pin"]),
            ("saved-position", false, false, true, &["Gave up"]),
        ] {
            let state = BookState {
                position: crate::document::Position(position.into()),
                hidden_from_continue: hidden,
                finished,
                did_not_finish: dnf,
                ..Default::default()
            };
            store.save_book("0", &state).unwrap();
            // The menu reads the screen's cached state, kept in step with saves.
            books.set_book_state("0".into(), state);
            books.open_menu("0".into(), Point::new(600, 600), &t);
            assert_eq!(books.menu_labels(), [&["Details", "Finished"], more, &["Delete"]].concat());
            // What the book is already is black.
            assert_eq!(books.menu_tile("Finished").on, finished);
            assert!(!dnf || books.menu_tile("Gave up").on);
            books.tap_menu("Delete", cx);
            assert!(books.ask().is_some(), "asks to delete");
            assert_eq!(store.book("0").hidden_from_continue, hidden);
            books.overlay = None;
        }
        let state = BookState { position: crate::document::Position("saved-position".into()), ..Default::default() };
        store.save_book("0", &state).unwrap();
        books.set_book_state("0".into(), state);
        books.open_menu("0".into(), Point::new(600, 600), &t);
        books.tap_menu("Off Home", cx);
        assert!(store.book("0").hidden_from_continue);
        assert!(books.ask().is_none());
        // Marking did not finish persists and clears on another tap.
        let state = BookState { position: crate::document::Position("saved-position".into()), ..Default::default() };
        store.save_book("0", &state).unwrap();
        books.set_book_state("0".into(), state);
        books.open_menu("0".into(), Point::new(600, 600), &t);
        books.tap_menu("Gave up", cx);
        assert!(store.book("0").did_not_finish && !store.book("0").finished);
        books.open_menu("0".into(), Point::new(600, 600), &t);
        books.tap_menu("Gave up", cx);
        assert!(!store.book("0").did_not_finish && !store.book("0").finished);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn details_reset_asks_then_clears_the_books_stats_off_the_ui_thread() -> anyhow::Result<()> {
    use crate::stats::store::{ReadingSession, Year};
    let (store, _root) = collection_fixture("reset-stats")?;
    let stats = crate::stats::BookStats { read_secs: 600, sessions: 1, ..Default::default() };
    store.save_book("0", &BookState { finished: true, stats: Some(stats), ..Default::default() })?;
    let year = crate::stats::store::dir(&store.root()).join("2026.json");
    std::fs::create_dir_all(year.parent().unwrap())?;
    let session = |id: u64, book: &str| ReadingSession {
        id,
        book_id: book.into(),
        date: "2026-12-01".into(),
        secs: 600,
        ..Default::default()
    };
    let sessions = vec![session(1, "0"), session(2, "1")];
    crate::store::atomic(&year, &Year { sessions, ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    let press = |page: &mut about::About, p: Point, cx: &mut EventCx| {
        page.on_gesture(Gesture::Down(p), cx);
        page.on_gesture(Gesture::Tap(p), cx);
    };
    // Taps Reset and its answer, 0 to do it.
    let answer = |page: &mut about::About, i: usize, cx: &mut EventCx| {
        press(page, page.reset().expect("time to reset").center(), cx);
        let answer = page.question().expect("asks first").stand(screen, &t)[i];
        press(page, answer, cx);
        assert!(page.question().is_none(), "back on Details");
    };
    with_cx(&t, screen, |cx| {
        let mut page = books.details_page("0", &t).unwrap();
        answer(&mut page, 1, cx);
        assert!(!page.busy(), "Keep keeps everything");
        answer(&mut page, 0, cx);
        assert!(page.busy() && books.busy(), "resets on a thread of its own");
        // Closed before it is done: Books takes it in.
    });
    let toasts = wait_while(&mut books, &t, screen, |b| b.stats_reset.borrow().running());
    assert_eq!(toasts, ["Reading stats reset"]);
    assert_eq!((store.book("0").stats, store.book("0").finished), (None, true));
    assert!(books.states.get("0").is_none_or(|state| state.stats.is_none()), "the cached state is read again");
    let left: Year = serde_json::from_slice(&std::fs::read(&year)?)?;
    assert_eq!(left.sessions.iter().map(|s| s.book_id.as_str()).collect::<Vec<_>>(), ["1"]);
    // Without time recorded, Details has no Reset.
    assert!(books.details_page("0", &t).unwrap().reset().is_none());
    // Open, it shows what is left.
    let stats = crate::stats::BookStats { read_secs: 600, ..Default::default() };
    store.save_book("1", &BookState { stats: Some(stats), ..Default::default() })?;
    let mut page = books.details_page("1", &t).unwrap();
    assert!(!page.known().stats.is_empty());
    with_cx(&t, screen, |cx| answer(&mut page, 0, cx));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while page.busy() {
        assert!(std::time::Instant::now() < deadline, "the reset never ended");
        std::thread::sleep(std::time::Duration::from_millis(5));
        with_cx(&t, screen, |cx| page.on_background(cx));
    }
    assert!(page.reset().is_none() && page.known().stats.is_empty());
    // They can be reset in Settings over it, too.
    let stats = crate::stats::BookStats { read_secs: 600, ..Default::default() };
    store.save_book("1", &BookState { stats: Some(stats), ..Default::default() })?;
    let mut page = books.details_page("1", &t).unwrap();
    assert!(page.reset().is_some());
    store.reset_stats(None)?;
    with_cx(&t, screen, |cx| page.on_return(cx));
    assert!(page.reset().is_none() && page.known().stats.is_empty());
    Ok(())
}

#[test]
fn delete_asks_first_then_removes_file_state_index_and_cover() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("delete")?;
    // The book lives in a library folder with its real stamp and a ready
    // cover under its real key, so the library worker's startup pass
    // finds nothing to change. Otherwise, if that pass finished before
    // the test, the book would be unavailable and gone from the view.
    let library = root.join("Library");
    std::fs::create_dir_all(&library)?;
    let mut settings = store.settings();
    settings.library_folders.get_or_insert_default().push(library.clone());
    store.save_settings(&settings)?;
    let file = library.join("doomed.epub");
    std::fs::write(&file, b"not really an epub")?;
    let mut index = store.library();
    index.books[0].path = file.clone();
    index.books[0].stamp = library::worker::stamp(&std::fs::metadata(&file)?)?;
    let cover = library::covers::key(&index.books[0], crate::gfx::ColorMode::Gray8, false);
    index.books[0].cover = Cover::Ready(cover.clone());
    store.save_library(&index)?;
    std::fs::create_dir_all(store.cover_path("x").parent().unwrap())?;
    std::fs::write(crate::library::covers::in_shard(store.cover_path(&cover)), b"png")?;
    std::fs::write(crate::library::covers::in_shard(store.small_cover_path(&cover)), b"png")?;
    store.save_book("0", &BookState { progress: 1234, ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books_live(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.navigation.folder = Some(library.clone());
    books.refresh(&t);
    with_cx(&t, screen, |cx| {
        assert!(books.shown_books().any(|b| b.id == "0"));
        // Cancel keeps everything.
        books.open_menu("0".into(), Point::new(600, 600), &t);
        books.tap_menu("Delete", cx);
        let question = books.ask().unwrap();
        assert_eq!(question.title(cx.l10n), "Delete “Title 0”?");
        assert_eq!(question.text(), "The book goes from this Kindle, with your place in it.");
        books.answer(false, cx);
        assert!(books.ask().is_none() && file.exists());
        // Delete removes the file and reading state, and the view updates at once.
        books.open_menu("0".into(), Point::new(600, 600), &t);
        books.tap_menu("Delete", cx);
        books.answer(true, cx);
        assert!(books.ask().is_none());
        assert!(!file.exists());
        assert_eq!(store.book("0").progress, 0);
        assert!(!books.shown_books().any(|b| b.id == "0"));
        assert!(!books.index.books.iter().any(|b| b.id == "0"));
        // An index published before the worker dropped the book doesn't bring it back.
        books.pending = Some(Snapshot { index: Arc::new(index.clone()), ..Default::default() });
        books.apply_pending(cx);
        assert!(!books.shown_books().any(|b| b.id == "0"));
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while store.library().books.iter().any(|b| b.path == file)
        || store.cover_path(&cover).exists()
        || store.small_cover_path(&cover).exists()
    {
        assert!(std::time::Instant::now() < deadline, "the library worker drops the deleted book");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn folder_name_errors_root_menu_and_stale_publications() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("folder-actions")?;
    let library = root.join("library");
    std::fs::create_dir_all(&library)?;
    let mut settings = store.settings();
    settings.library_folders = Some(vec![library.clone()]);
    store.save_settings(&settings)?;
    store.save_library(&LibraryIndex { empty_folders: vec![library.clone()], ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books_live(&t, screen, Rc::new(Worker::stub()), store.clone());
    wait_while(&mut books, &t, screen, |b| b.scanning || b.working);
    with_cx(&t, screen, |cx| {
        books.navigate(Some(library.clone()), cx);
        books.open_folder_menu(library.clone(), Point::new(200, 600), &t);
        books.tap_menu("Rename", cx);
        assert!(books.menu().is_some() && books.name_field().is_none(), "root rename is disabled");
        books.tap_menu("Delete", cx);
        assert!(books.menu().is_some() && books.ask().is_none(), "root delete is disabled");
        books.overlay = None;
        // A folder that only contains a library folder lies outside every
        // root: nothing there could be created and ever shown.
        let parent = root.clone();
        assert!(!books.folder_creatable(&parent) && books.folder_creatable(&library));
        books.start_name(NameOperation::Create(parent.clone()), &t);
        books.on_text_input(&TextInput::Insert("Lost".into()), cx);
        books.on_text_input(&TextInput::Submit, cx);
        assert!(!parent.join("Lost").exists());
        books.overlay = None;
        books.choose(BrowseChoice::NewFolder, cx);
        assert!(books.name_field().is_some());
        books.on_text_input(&TextInput::Insert(".hidden".into()), cx);
        books.on_text_input(&TextInput::Submit, cx);
        assert!(!books.name_field().unwrap().error.is_empty());
        books.on_text_input(&TextInput::Clear, cx);
        books.on_text_input(&TextInput::Insert("Old".into()), cx);
        books.on_text_input(&TextInput::Submit, cx);
        assert!(books.name_field().is_none());
        let old = library.join("Old");
        assert!(books.folders.contains(&old));
        let before = (*books.index).clone();
        books.navigate(Some(old.clone()), cx);
        books.start_name(NameOperation::Rename(old.clone()), &t);
        books.on_text_input(&TextInput::Clear, cx);
        books.on_text_input(&TextInput::Insert("New".into()), cx);
        books.on_text_input(&TextInput::Submit, cx);
        let new = library.join("New");
        assert!(new.exists() && !old.exists());
        assert_eq!(books.navigation.folder, Some(new.clone()));
        books.pending = Some(Snapshot { index: Arc::new(before), ..Default::default() });
        books.apply_pending(cx);
        assert!(books.index.empty_folders.contains(&new));
        assert!(!books.index.empty_folders.contains(&old));
        let revision = books.changes.last().unwrap().0;
        let acknowledged = (*books.index).clone();
        books.pending = Some(Snapshot { index: Arc::new(acknowledged), revision, ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.navigation.folder, Some(new.clone()));
        // Submitting the unchanged name closes the field and queues nothing.
        let queued = books.changes.len();
        books.start_name(NameOperation::Rename(new.clone()), &t);
        books.on_text_input(&TextInput::Submit, cx);
        assert!(books.name_field().is_none() && books.changes.len() == queued);
        let counting = |books: &Books| matches!(books.ask().unwrap().stage, Stage::Counting(_));
        // Reuse Old after rename. An acknowledged snapshot must keep it.
        books.start_name(NameOperation::Create(library.clone()), &t);
        books.on_text_input(&TextInput::Insert("Old".into()), cx);
        books.on_text_input(&TextInput::Submit, cx);
        let revision = books.changes.last().unwrap().0;
        books.pending = Some(Snapshot { index: books.index.clone(), revision, ..Default::default() });
        books.apply_pending(cx);
        assert!(books.index.empty_folders.contains(&old));
        books.ask_delete(vec![Target::Folder(new.clone())], &t);
        assert!(counting(&books) && new.exists());
        books.run_pending_work(cx);
        assert!(!books.has_pending_work() && new.exists(), "counting does not delete or redispatch");
        // A quick count waits for the panel's refresh.
        std::thread::sleep(std::time::Duration::from_millis(50));
        books.on_background(cx);
        assert!(counting(&books) && books.deadline().is_some_and(|at| at <= cx.now + COUNT_SETTLE));
        wait_deleting(&mut books, cx);
        assert!(!counting(&books) && new.exists());
        assert_eq!(books.ask().unwrap().text(), "The folder is empty. It goes from this Kindle.");
        books.answer(false, cx);
        assert!(new.exists());
        books.ask_delete(vec![Target::Folder(new.clone())], &t);
        books.run_pending_work(cx);
        wait_deleting(&mut books, cx);
        books.answer(true, cx);
        assert!(books.has_pending_work() && new.exists(), "a folder tree deletes after its progress frame");
        books.run_pending_work(cx);
        // The worker may already be deleting, so the folder can be gone here.
        assert!(!books.has_pending_work());
        assert!(books.ask().unwrap().stage == Stage::Working, "the panel stays open while deleting");
        books.run_pending_work(cx);
        assert_eq!(books.pending_deletes.len(), 1, "a confirmed delete dispatches only once");
        wait_deleting(&mut books, cx);
        assert!(books.ask().is_none());
        assert!(!new.exists());
        assert_eq!(books.navigation.folder, Some(library.clone()));
        assert!(books.folders.contains(&old));
        // Once the index and a worker Home both carry the edits, drop them.
        let latest = books.changes.last().unwrap().0;
        books.worker_home_revision = latest - 1;
        books.pending = Some(Snapshot { index: books.index.clone(), revision: latest, ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.changes.iter().map(|(r, _)| *r).collect::<Vec<_>>(), [latest]);
        books.worker_home_revision = latest;
        books.prune_changes();
        assert!(books.changes.is_empty());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn deleting_the_last_book_keeps_its_empty_folder() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("last-book")?;
    let folder = root.join("Only");
    std::fs::create_dir_all(&folder)?;
    let path = folder.join("book.epub");
    std::fs::write(&path, b"book")?;
    // KOReader's sidecar would otherwise keep the folder non-empty.
    std::fs::create_dir(folder.join("book.sdr"))?;
    std::fs::write(folder.join("book.sdr/metadata.epub.lua"), b"progress")?;
    let mut b = book(0);
    b.path = path;
    store.save_library(&LibraryIndex { books: vec![b], ..Default::default() })?;
    let mut settings = store.settings();
    settings.library_folders = Some(vec![root.clone()]);
    store.save_settings(&settings)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| {
        books.navigate(Some(folder.clone()), cx);
        books.delete("0", cx);
        assert!(!folder.join("book.sdr").exists(), "the sidecar goes with its book");
        assert_eq!(books.navigation.folder, Some(folder.clone()));
        assert_eq!(books.collections.folders[&folder].count, 0);
        assert!(books.index.empty_folders.contains(&folder));
        assert!(books.books.is_empty());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn home_delete_before_browsing_defers_the_index_and_replays_on_load() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("home-delete")?;
    let book = store.library().books.into_iter().find(|b| b.id == "20").unwrap();
    store.select_home_book(&book);
    store.save_book(&book.id, &BookState { last_opened: 7, progress: 1000, ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books =
        Books::with_library(&t, screen, Rc::new(Worker::stub()), store.clone(), Some(LibraryWorker::stub()));
    let on_home = |books: &Books| books.home.books.iter().any(|e| e.book.id == book.id);
    with_cx(&t, screen, |cx| {
        assert!(on_home(&books));
        books.delete(&book.id, cx);
        assert!(!books.browsing_ready && books.index.books.is_empty(), "Home deletes don't load the index");
        assert!(!on_home(&books));
        // The stubbed library worker never saves, like one that hasn't caught up.
        assert!(store.library().books.iter().any(|b| b.id == book.id));
        books.reload_home();
        books.apply_pending(cx);
        assert!(!on_home(&books), "a saved summary predating the delete is patched");
        // The worker catches up: its saved summary has the delete, counted once.
        let mut index = store.library();
        index.books.retain(|b| b.id != book.id);
        let caught_up = store.rebuild_home_summary(&index).unwrap();
        books.library.post_home(caught_up.clone(), books.changes.last().unwrap().0);
        books.reload_home();
        assert!(books.library.take_home().is_none(), "the older summary is dropped");
        books.apply_pending(cx);
        assert_eq!(books.home.library_books, caught_up.library_books, "the delete isn't replayed");
        books.prepare_browsing();
        assert!(books.browsing_ready);
        assert!(!books.index.books.iter().any(|b| b.id == book.id));
        assert_eq!(books.index.books.len(), 21);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn delete_messages_and_folder_subtitles_name_what_is_inside() {
    let l10n = L10n::default();
    let folder =
        |books, folders, other_files| folder_delete_message(&files::Contents { books, folders, other_files }, l10n);
    let several = |books, folders, other_files| {
        selection::selection_delete_message(&files::Contents { books, folders, other_files }, l10n)
    };
    for (message, expected) in [
        (folder(0, 0, 0), "The folder is empty. It goes from this Kindle."),
        (folder(0, 1, 0), "The folder and the empty folder in it go from this Kindle."),
        (folder(0, 3, 0), "The folder and the 3 empty folders in it go from this Kindle."),
        (folder(1, 0, 0), "The folder and the book in it go from this Kindle, with your place in it."),
        (folder(4, 0, 0), "The folder and the 4 books in it go from this Kindle, with your place in each."),
        (
            folder(12, 2, 3),
            "The folder and the 12 books in it go from this Kindle, with your place in each. \
             Also in it: 2 folders and 3 other files.",
        ),
        (folder(0, 1, 1), "The folder and everything in it go from this Kindle: 1 folder and 1 other file."),
        (several(3, 0, 0), "These go from this Kindle, with your place in each book: 3 books."),
        (several(0, 2, 0), "These go from this Kindle: 2 folders."),
        (several(4, 1, 0), "These go from this Kindle, with your place in each book: 1 folder and 4 books."),
        (
            several(1, 1, 3),
            "These go from this Kindle, with your place in the book: 1 folder, 1 book and 3 other files.",
        ),
    ] {
        assert_eq!(message, expected);
    }
    let mut folder = collections::Folder::default();
    assert_eq!(folder_subtitle(&folder, l10n), "No books", "it may hold other files");
    folder.children.insert("/books/Tolkien/nested".into());
    assert_eq!(folder_subtitle(&folder, l10n), "1 folder");
    folder.count = 2;
    assert_eq!(folder_subtitle(&folder, l10n), "2 books");
}

#[test]
fn synopsis_html_keeps_markup_and_plain_paragraphs() {
    assert_eq!(synopsis_html("<p>A <i>saga</i>.</p>"), "<p>A <i>saga</i>.</p>");
    assert_eq!(
        synopsis_html("One & two\nlines.\r\n\r\n  Next 1 < 2.\n\n\n"),
        "<p>One &amp; two<br>lines.</p><p>Next 1 &lt; 2.</p>"
    );
    let blocks = crate::dictionary::html_blocks(&synopsis_html("First.\n\nSecond."));
    let texts: Vec<_> = blocks.iter().filter(|b| !b.text.is_empty()).map(|b| b.text.as_str()).collect();
    assert_eq!(texts, ["First.", "Second."]);
}

#[test]
fn synopsis_shows_from_the_menu_only_for_books_that_have_one() -> anyhow::Result<()> {
    let root = temp_root("library-synopsis");
    std::fs::create_dir_all(root.join("books-folder"))?;
    let store = Store::at(root.join("state"));
    let mut settings = store.settings();
    settings.library_folder = Some(root.join("books-folder"));
    store.save_settings(&settings)?;
    let with = root.join("books-folder/0.epub");
    crate::library::epub::tests::fixture(
        &with,
        r#"<package><metadata><title>T</title><description>&lt;p&gt;A &lt;i&gt;sweeping&lt;/i&gt; saga.&lt;/p&gt;</description></metadata></package>"#,
        &[],
    )?;
    let md_with = root.join("books-folder/2.md");
    std::fs::write(&md_with, "---\ntitle: Field Notes\ndescription: Plain Markdown synopsis.\n---\n\nBody\n")?;
    let mut shelf: Vec<_> = (0..2)
        .map(|i| {
            let mut b = book(i);
            b.path = root.join(format!("books-folder/{i}.epub"));
            b.metadata.synopsis = Some(i == 0);
            b
        })
        .collect();
    let mut md_book = book(2);
    md_book.path = md_with;
    md_book.metadata = library::read_metadata(&md_book.path)?;
    shelf.push(md_book);
    store.save_library(&LibraryIndex { books: shelf, ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    books.pager.page = 1;
    books.refresh(&t);
    books.open_menu("1".into(), Point::new(600, 800), &t);
    assert!(!books.menu_labels().contains(&"Synopsis"));
    books.open_menu("0".into(), Point::new(600, 800), &t);
    assert_eq!(books.menu_labels()[..3], ["Details", "Synopsis", "Finished"]);
    with_cx(&t, screen, |cx| {
        let page = books.synopsis_page("0", cx).expect("the synopsis opens");
        let crate::gfx::StyledBlock::Paragraph(p) = &page.text().blocks()[0] else { panic!() };
        assert_eq!(p.text, "A sweeping saga.");
        assert!(
            p.spans
                .iter()
                .any(|s| &p.text[s.bytes.clone()] == "sweeping" && s.style.contains(crate::gfx::SpanStyle::ITALIC))
        );
        // The items after it still do what they say.
        books.open_menu("0".into(), Point::new(600, 800), &t);
        books.tap_menu("Finished", cx);
        // Markdown synopsis dispatches through library::read_synopsis.
        let page = books.synopsis_page("2", cx).expect("markdown synopsis opens");
        let crate::gfx::StyledBlock::Paragraph(p) = &page.text().blocks()[0] else { panic!() };
        assert_eq!(p.text, "Plain Markdown synopsis.");
    });
    assert!(books.store.book("0").finished);
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn status_waits_for_states_then_follows_marking_finished() -> anyhow::Result<()> {
    // 36 books: more states than are read on the UI thread.
    let (store, root) = warm_fixture("status", 0)?;
    let reading = BookState { position: crate::document::Position("p".into()), last_opened: 5, ..Default::default() };
    store.save_book("0", &reading)?;
    store.save_book("1", &BookState { finished: true, ..reading })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books_live(&t, screen, Rc::new(Worker::stub()), store);
    wait_while(&mut books, &t, screen, |b| b.scanning);
    let shown = |b: &Books| b.tiles.iter().map(|t| (t.name.clone(), t.books.len())).collect::<Vec<_>>();
    with_cx(&t, screen, |cx| books.set_browse(Browse::Status, cx));
    assert!(books.status_waiting() && books.tiles.is_empty());
    assert_eq!(books.empty_library(L10n::default()).unwrap().title, "Loading reading states…");
    wait_while(&mut books, &t, screen, |b| b.status_waiting());
    assert_eq!(shown(&books), [("Reading".into(), 1), ("Not started".into(), 34), ("Finished".into(), 1)]);

    with_cx(&t, screen, |cx| {
        books.open_group(Some("reading".into()), cx);
        assert_eq!(books.shown_books().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["0"]);
        // Marked finished off-thread, the book moves and its emptied group goes.
        books.mark_books(&held_place::Marked::Named("Reading".into()), &["0".into()], true);
        wait_marking(&mut books, cx);
    });
    assert!(books.is_top_level());
    assert_eq!(shown(&books), [("Not started".into(), 34), ("Finished".into(), 2)]);
    // Returning to Home clears group tiles so Recent books aren't displaced by them.
    with_cx(&t, screen, |cx| books.open_home(cx));
    assert!(books.is_home() && books.tiles.is_empty() && books.tile(0).is_none());
    assert!(!books.books.is_empty());
    assert_eq!(books.grid_book(0).map(|b| b.id.as_str()), Some(books.shown_book(0).unwrap().id.as_str()));
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn book_details_show_reading_stats_once_recorded() {
    use crate::reader::speed::ReadingSpeed;
    let l10n = L10n::default();
    let established = ReadingSpeed { chars_per_sec: 20.0, samples: 40 };
    let none: [(String, String); 0] = [];
    assert_eq!(reading_stats(&BookState::default(), l10n), none, "nothing read");
    let young = BookState { reading_speed: Some(ReadingSpeed { samples: 1, ..established }), ..Default::default() };
    assert_eq!(reading_stats(&young, l10n), none, "a speed not yet established");
    // Speed only: the pace falls back to it.
    let speed = BookState { reading_speed: Some(established), ..Default::default() };
    let fact = |name: &str, value: &str| (name.to_owned(), value.to_owned());
    assert_eq!(reading_stats(&speed, l10n), [fact("Reading pace", "240 words/min")]);
    // Recorded time: the pace comes from timed turns, not the estimate.
    let stats = crate::stats::BookStats {
        read_secs: 6 * 3600 + 12 * 60,
        read_pages: 248,
        read_chars: 250 * 60 * 5,
        timed_secs: 3600,
        days_read: 8,
        first_read: 1_795_000_000,
        ..Default::default()
    };
    let read = BookState { stats: Some(stats.clone()), ..speed.clone() };
    let first = crate::screens::format::date(crate::clock::LocalDateTime::at(1_795_000_000).unwrap(), l10n);
    // The day it was recorded on, after travel to another zone.
    let recorded = crate::stats::BookStats { first_read_day: "2026-11-17".into(), ..stats };
    let travelled = reading_stats(&BookState { stats: Some(recorded), ..speed }, l10n);
    assert_eq!(travelled.last(), Some(&fact("First read", "17 Nov 2026")));
    let all = [
        fact("Time read", "6 h 12 min"),
        fact("Reading pace", "250 words/min"),
        fact("Pages read", "248"),
        fact("Days read", "8"),
        fact("First read", &first),
    ];
    assert_eq!(reading_stats(&read, l10n), all);
}

/// Whatever is too long for its place beside the cover is under the line, in
/// pages, on every screen and for both hands.
#[test]
fn details_show_all_of_what_is_too_long_beside_the_cover() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("long-details")?;
    let mut index = store.library();
    let book = index.books.iter_mut().find(|b| b.id == "0").unwrap();
    book.metadata.title = "A title that is far too long for the room it has. ".repeat(6).trim().into();
    book.metadata.series = "A series with a name of many words that goes on for lines and lines".into();
    book.path = format!("/books/Fiction/Nested/{}.epub", "Папка 世界 ".repeat(200)).into();
    let (title, path) = (book.metadata.title.clone(), book.path.display().to_string());
    store.save_library(&index)?;
    let stats = crate::stats::BookStats { read_secs: 600, ..Default::default() };
    store.save_book("0", &BookState { stats: Some(stats), ..Default::default() })?;
    let joined = |lines: &[String]| lines.concat().split_whitespace().collect::<String>();
    for (w, h, dpi) in [(1236, 1648, 300), (1648, 1236, 300), (600, 800, 167), (800, 600, 167)] {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        for hand in [Hand::Right, Hand::Left] {
            store.update_settings(|settings| settings.set_hand(hand))?;
            let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
            books.navigation.folder = Some("/books/Fiction/Nested".into());
            books.refresh(&t);
            let mut page = books.details_page("0", &t).unwrap();
            let fills = crate::ui::fit::drawn("Details", &t, screen, |cx| page.draw(cx));
            assert_eq!(crate::ui::fit::crowded(&t, screen, &fills), Vec::<String>::new(), "{w}x{h} {hand:?}");
            assert_eq!(page.frame().back_rect().center().x > w / 2, hand == Hand::Right);
            let (pages, bottom) = (page.turns().pages, page.frame().area(screen, &t).bottom());
            assert!(pages > 1, "{w}x{h}");
            let mut lines = Vec::new();
            for i in 0..pages {
                let (shown, end) = page.rest().shown(i, &t);
                assert!(end <= bottom - t.target, "{w}x{h}: page {i} ends at {end}, the buttons are under it");
                lines.extend(shown);
            }
            let all = joined(&lines);
            for whole in [&title, &path] {
                assert!(all.contains(&joined(std::slice::from_ref(whole))), "{w}x{h}: {whole} is cut");
            }
            let beside: Vec<_> = page.beside().iter().map(|(name, _)| name.as_str()).collect();
            assert_eq!(beside.last(), Some(&"Status"), "the short ones stay beside the cover");
            assert!(beside.contains(&"Series") || lines.iter().any(|line| line.contains("A series with")));
            with_cx(&t, screen, |cx| {
                page.on_key(crate::platform::KeyAction::PageNext, cx);
            });
            assert_eq!(page.turns().page, 1);
        }
    }
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn status_text_names_new_progress_finished_and_rereading() {
    let l10n = L10n::default();
    let reading = BookState { position: crate::document::Position("p".into()), progress: 3456, ..Default::default() };
    assert_eq!(status(&BookState::default(), l10n), "Not started");
    assert_eq!(status(&reading, l10n), "34%");
    let finished = BookState { finished: true, ..reading };
    assert_eq!(status(&finished, l10n), "Finished", "no date for books marked before dates were kept");
    let rereading = BookState { rereading: true, ..finished.clone() };
    assert_eq!(status(&rereading, l10n), "Finished · re-reading 34%");
    let at = crate::screens::format::date(crate::clock::LocalDateTime::at(1_795_000_000).unwrap(), l10n);
    assert_eq!(
        status(&BookState { status_at: 1_795_000_000, ..rereading }, l10n),
        format!("Finished · {at} · re-reading 34%")
    );
    let dnf = BookState { did_not_finish: true, finished: false, rereading: false, ..finished };
    assert_eq!(status(&dnf, l10n), "Gave up · 34%");
    assert_eq!(status(&BookState { status_at: 1_795_000_000, ..dnf }, l10n), format!("Gave up · {at} · 34%"));
    assert_eq!(status(&BookState { did_not_finish: true, ..Default::default() }, l10n), "Gave up");
}

#[test]
fn large_folder_menus_leave_state_reads_to_the_worker() -> anyhow::Result<()> {
    let (store, root) = warm_fixture("menu-states", 40)?;
    let index = store.library();
    let ids_in = |folder: &std::path::Path| {
        index.books.iter().filter(|b| b.path.starts_with(folder)).map(|b| b.id.clone()).collect::<Vec<_>>()
    };
    let folder = PathBuf::from("/books/F0");
    let small_folder = PathBuf::from("/books/F1");
    let large = ids_in(&folder);
    let small = ids_in(&small_folder);
    assert!(large.len() > LISTED_STATES && small.len() <= LISTED_STATES);
    for id in &large {
        store.save_book(id, &BookState { finished: true, ..Default::default() })?;
    }
    store.save_book("4", &BookState { finished: true, ..Default::default() })?;
    // A saved record outside both folders reveals a whole-library listing.
    store.save_book("8", &BookState { finished: true, ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books_live(&t, screen, Rc::new(Worker::stub()), store.clone());
    wait_while(&mut books, &t, screen, |b| b.scanning);
    // Black offers to mark them all unfinished.
    let all_finished = |books: &Books| books.menu_tile("Finished").on;
    assert!(books.states.is_empty());

    let warm_seq = books.warm_seq;
    books.open_folder_menu(small_folder, Point::new(200, 600), &t);
    assert!(!all_finished(&books));
    assert_eq!(books.warm_seq, warm_seq);
    assert!(books.states_seq.is_none() && !books.states_loaded);
    assert_eq!(books.states.len(), small.len());
    assert!(small.iter().all(|id| books.states.contains_key(id)));
    assert!(!books.states.contains_key("8"));

    books.overlay = None;
    books.open_folder_menu(folder.clone(), Point::new(200, 600), &t);
    assert!(!all_finished(&books), "provisional until the worker's states land");
    assert!(books.warm_seq > warm_seq);
    assert_eq!(books.states_seq, Some(books.warm_seq));
    assert!(!books.states_loaded);
    assert_eq!(books.states.len(), small.len(), "a large folder's records are not read on the UI thread");
    assert!(!books.relabel_mark_all());

    // The live worker handles the state-only request even though the current
    // folder (/books) has no direct books, completing the library cache.
    let warm = wait_warm(&mut books);
    assert!(warm.states_complete);
    books.apply_warm(warm, &t);
    assert!(books.states_loaded && books.states.contains_key("8"));
    assert!(books.relabel_mark_all(), "the open menu is corrected when the states land");
    assert!(all_finished(&books));
    assert!(!books.relabel_mark_all());
    books.open_folder_menu(folder, Point::new(200, 600), &t);
    assert!(all_finished(&books));

    // An incomplete state reply must clear `states_seq` so later requests aren't wedged.
    books.states_loaded = false;
    books.states_seq = Some(books.warm_seq);
    books.apply_warm(
        WarmResult {
            seq: books.warm_seq,
            page: 0,
            total_items: 0,
            tiles: Vec::new(),
            states: Some(HashMap::new()),
            states_complete: false,
            opened_ranks: None,
            reads: 0,
            listed: false,
            elapsed: std::time::Duration::ZERO,
        },
        &t,
    );
    assert!(books.states_seq.is_none());
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn finishing_and_unfinishing_books_and_folders() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("mark-finished")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books_live(&t, screen, Rc::new(Worker::stub()), store.clone());
    wait_while(&mut books, &t, screen, |b| b.scanning);
    let nested = std::path::PathBuf::from("/books/Fiction/Nested");
    let ids = books.folder_book_ids(&nested);
    assert_eq!(ids.len(), 20);
    // Black offers to mark them all unfinished.
    let all_finished = |books: &Books| books.menu_tile("Finished").on;
    with_cx(&t, screen, |cx| {
        books.navigate(Some(nested.clone()), cx);
        // A partly finished folder offers to finish the rest; the book panel follows each book.
        books.mark_book(&ids[0], true, cx);
        assert!(store.book(&ids[0]).finished && books.is_finished(&ids[0]));
        assert!(store.book(&ids[0]).status_at > 0, "Mark finished dates the book");
        assert!(status(&store.book(&ids[0]), L10n::default()).starts_with("Finished · "), "Details shows the date");
        assert!(crate::stats::store::read_books(&store.root()).books[&ids[0]].finished, "and the statistics");
        books.open_menu(ids[0].clone(), Point::new(200, 600), &t);
        assert!(books.menu_tile("Finished").on);
        books.open_menu(ids[1].clone(), Point::new(200, 600), &t);
        assert!(!books.menu_tile("Finished").on);
        books.open_folder_menu(nested.clone(), Point::new(200, 600), &t);
        assert!(!all_finished(&books));
        books.overlay = None;
        // Marking the folder finishes every book in it and its subfolders, and nothing else.
        books.open_folder_menu("/books/Fiction".into(), Point::new(200, 600), &t);
        books.tap_menu("Finished", cx);
        let question = books.ask().expect("it asks first");
        assert_eq!(question.title(L10n::default()), "Finish “Fiction”?");
        let text = "The 19 books not finished yet will be marked as finished. Your place in each stays.";
        assert_eq!(question.text(), text);
        let page = Rect { h: books.nav.rect().y, ..screen };
        let Some(Overlay::Ask(question)) = &mut books.overlay else { unreachable!() };
        let leave = question.stand(page, &t)[1];
        assert_eq!((question.rect().w, question.rect().bottom()), (500, page.h), "the design's panel");
        tap(&mut books, leave, cx);
        assert!(books.overlay.is_none() && !books.has_pending_work(), "Leave as is changes nothing");
        books.open_folder_menu("/books/Fiction".into(), Point::new(200, 600), &t);
        books.tap_menu("Finished", cx);
        books.answer(true, cx);
        assert!(books.has_pending_work() && books.ask().unwrap().stage == Stage::Working);
        cx.toast.take();
        let reads = crate::store::book_edit_reads();
        books.run_pending_work(cx);
        assert!(!books.has_pending_work());
        assert!(!books.pending_marks.is_empty(), "the confirmed batch is pending its worker reply");
        assert!(books.ask().is_some_and(|q| q.stage == Stage::Working), "the panel stays open while marking");
        tap(&mut books, leave, cx);
        assert!(books.ask().is_some(), "and takes no touches");
        assert!(cx.toast.is_none(), "dispatch does not report completion early");
        assert_eq!(crate::store::book_edit_reads(), reads, "dispatch performs no record reads on the UI thread");
        wait_marking(&mut books, cx);
        assert!(books.ask().is_none(), "the panel closes once the reply lands");
        assert_eq!(cx.toast.as_ref().map(|t| t.text.as_str()), Some("Marked 19 books in “Fiction” as finished"));
        assert!(books.folder_book_ids("/books/Fiction".as_ref()).iter().all(|id| store.book(id).finished));
        assert!(!store.book("20").finished, "a book outside the folder is untouched");
        assert!(ids.iter().all(|id| store.book(id).status_at > 0), "Mark all finished dates every book");
        let named = crate::stats::store::read_books(&store.root());
        assert!(
            ids[1..].iter().all(|id| named.books.get(id).is_some_and(|b| !b.title.is_empty())),
            "statistics name subfolders' books"
        );
        books.open_folder_menu(nested.clone(), Point::new(200, 600), &t);
        assert!(all_finished(&books));
        books.tap_menu("Finished", cx);
        let question = books.ask().expect("the other way round it asks too");
        assert_eq!(question.title(L10n::default()), "Not finished any more?");
        assert_eq!(question.answers()[0].label(), "Not finished");
        books.overlay = None;
        // Unmarking one book turns the folder's tile white again; positions stay.
        let before = store.book(&ids[3]).position.clone();
        store.save_book(&ids[3], &BookState { status_at: 1, rereading: true, ..store.book(&ids[3]) }).unwrap();
        books.mark_book(&ids[3], false, cx);
        let unmarked = store.book(&ids[3]);
        assert!(!unmarked.finished && !unmarked.rereading && unmarked.status_at > 1);
        assert_eq!(store.book(&ids[3]).position, before);
        books.open_folder_menu(nested.clone(), Point::new(200, 600), &t);
        assert!(!all_finished(&books));
        books.overlay = None;
        books.mark_books(&held_place::Marked::Named("Nested".into()), &ids, false);
        wait_marking(&mut books, cx);
        assert_eq!(cx.toast.as_ref().map(|t| t.text.as_str()), Some("Marked 19 books in “Nested” as not finished"));
        assert!(ids.iter().all(|id| !store.book(id).finished));

        // A record that can't be read stops the batch, but the earlier durable
        // change is still absorbed and the panel says what is left.
        let blocked = store.root().join("books").join(format!("{}.json", ids[1]));
        std::fs::remove_file(&blocked).unwrap();
        std::fs::create_dir(&blocked).unwrap();
        books.mark_books(&held_place::Marked::Named("Nested".into()), &ids, true);
        wait_marking(&mut books, cx);
        let (title, text) = books.stopped().unwrap();
        assert_eq!(title, "Marked 1 of 20 as finished");
        assert!(text.contains("couldn’t be marked, so marking stopped. It and 18 more stay as they were."), "{text}");
        assert!(store.book(&ids[0]).finished && books.is_finished(&ids[0]));
        assert!(ids[2..].iter().all(|id| !store.book(id).finished));
        assert!(!books.is_finished(&ids[1]), "the failed record keeps its last UI state");
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn folder_mark_all_picks_the_store_folders_books_by_the_tree() -> anyhow::Result<()> {
    let (store, root) = store_books_fixture("mark-store")?;
    let _kobo = crate::platform::storage::override_store_books("/store");
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    let mut ids = books.folder_book_ids("/books".as_ref());
    ids.sort_by_key(|id| id.parse::<usize>().unwrap());
    assert_eq!(
        ids,
        (0..22).map(|i| i.to_string()).collect::<Vec<_>>(),
        "the root's counts include the store folder's books"
    );
    assert_eq!(books.folder_book_ids("/store".as_ref()), ["20", "21"]);
    assert_eq!(books.folder_book_ids("/books/Fiction".as_ref()).len(), 10, "an ordinary folder stays prefix-only");
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn an_amazon_book_only_opens_and_shows_its_details() -> anyhow::Result<()> {
    use crate::library::amazon::{AmazonBook, FOLDER};
    let (store, root) = store_books_fixture("amazon")?;
    let _kindle = crate::platform::storage::override_store_books(FOLDER);
    let mut index = store.library();
    let file = PathBuf::from("/mnt/us/documents/Пік 1.kfx");
    for b in index.books.iter_mut().filter(|b| b.path.starts_with("/store")) {
        b.path = PathBuf::from(FOLDER).join(&b.id);
        b.metadata.amazon = Some(Box::new(AmazonBook { location: file.clone(), progress: Some(4200) }));
    }
    store.save_library(&index)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    assert_eq!(books.folder_book_ids("/books".as_ref()).len(), 20, "marking a folder leaves them out");
    with_cx(&t, screen, |cx| {
        books.navigate(Some(FOLDER.into()), cx);
        books.open_menu("20".into(), Point::new(200, 600), &t);
        assert_eq!(books.menu_labels(), ["Details"]);
        books.overlay = None;
        let known = books.known("20", &t);
        assert_eq!(known.file, [("File".to_owned(), "Opens in Amazon’s reader.".to_owned())]);
        assert!(known.about.contains(&("Status".to_owned(), "42%".to_owned())), "{known:?}");
        let action = books.book_menu_chosen("20".into(), BookAction::Details, cx);
        assert!(matches!(action, Action::Push(_)) && books.overlay.is_none(), "a page of its own");

        // A launcher that can't open one (none here) isn't asked to.
        books.open("20".into(), cx);
        assert!(cx.toast.is_some() && !books.has_pending_work() && books.reader.is_none());

        // The message is drawn first, then Verso leaves with the request.
        let dir = tempfile::tempdir().unwrap();
        books.amazon_open = Some(file.clone());
        assert!(books.has_pending_work());
        let action = books.leave_for_amazon(dir.path(), &file, cx);
        assert!(matches!(action, Action::ExitWith(verso_update::launcher::EXIT_AMAZON_BOOK)));
        assert_eq!(
            std::fs::read_to_string(dir.path().join("verso-amazon-book")).unwrap(),
            "file:///mnt/us/documents/%D0%9F%D1%96%D0%BA%201.kfx\n"
        );
        assert!(resume::take(dir.path()).is_some_and(|s| s.library_open), "and comes back to the library");
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn the_store_folder_shows_its_name_and_blocks_folder_actions() -> anyhow::Result<()> {
    let (store, root) = store_books_fixture("store-folder")?;
    let _kobo = crate::platform::storage::override_store_books("/store");
    // Fiction's books hide, so the store folder leads the grid.
    let mut index = store.library();
    index.books.retain(|b| !b.path.starts_with("/books/Fiction"));
    store.save_library(&index)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    let store_folder = PathBuf::from("/store");
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books".into()), cx);
        assert_eq!(books.folders.first(), Some(&store_folder));
        assert_eq!(folder_name(&store_folder, cx.l10n), "Store books");

        // The folder panel's Select, Move, Rename and Delete are off, exactly
        // like a library root's, and its real path stays hidden.
        assert!(books.folder_protected(&store_folder) && !books.folder_creatable(&store_folder));
        books.open_folder_menu(store_folder.clone(), Point::new(200, 600), &t);
        let within = |books: &Books| match books.menu().map(HeldPanel::text) {
            Some(HeldText::Place { within, .. }) => within.clone(),
            text => panic!("{text:?}"),
        };
        assert_eq!(within(&books), ["books"], "it hangs from the library folder");
        for label in ["Select", "Move", "Rename", "Delete"] {
            books.tap_menu(label, cx);
            assert!(books.menu().is_some(), "tapping {label} keeps the panel open");
        }
        assert!(
            books.selection.is_none()
                && books.moving.is_none()
                && books.name_field().is_none()
                && books.ask().is_none()
        );
        books.overlay = None;
        books.start_selection(Target::Folder(store_folder.clone()), cx);
        books.start_move(vec![Target::Folder(store_folder.clone())], cx);
        assert!(books.selection.is_none() && books.moving.is_none(), "the folder cannot be selected or moved");

        // Bulk selection leaves the store folder out: a tap cannot tick it
        // and All skips it.
        books.start_selection(Target::Book("0".into()), cx);
        books.toggle_selection(0);
        assert!(!books.selected().contains(&Target::Folder(store_folder.clone())));
        books.tap_select(SelectAction::All, cx);
        assert!(!books.selected().contains(&Target::Folder(store_folder.clone())));
        books.end_selection(cx);

        // Nothing moves into it, and no New folder is offered.
        books.start_move(vec![Target::Book("0".into())], cx);
        assert!(books.moving.as_ref().unwrap().rows.iter().all(|row| row.path != store_folder));
        books.end_selection(cx);
        books.navigate(Some(store_folder.clone()), cx);
        assert!(books.new_folder_parent().is_none());
        books.navigate(Some("/books".into()), cx);

        // The title shows the name too, not .kobo/kepub.
        books.navigate(Some(store_folder.clone()), cx);
        assert_eq!(books.library_heading(cx.l10n), "Store books");
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn pinning_books_respects_limit_and_status_rules() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("pinning")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    with_cx(&t, screen, |cx| {
        // Pin four books from Library (including an unopened one).
        for id in ["0", "1", "2", "3"] {
            books.set_pinned(id, true, cx);
            assert!(store.book(id).pinned(), "book {id} should be pinned");
        }
        assert_eq!(books.pinned_count(), 4);
        // A fifth pin is rejected.
        books.set_pinned("4", true, cx);
        assert!(!store.book("4").pinned(), "5th pin must be blocked by the cap");
        // Marking finished keeps the pin.
        books.mark_book("1", true, cx);
        assert!(store.book("1").finished && store.book("1").pinned());
        // Marking did-not-finish clears the pin and frees a slot.
        books.mark_did_not_finish("2", cx);
        assert!(store.book("2").did_not_finish && store.book("2").pinned_at == 0);
        assert_eq!(books.pinned_count(), 3);
        // A did-not-finish book isn't offered a pin, and pinning it changes nothing.
        books.open_menu("2".into(), Point::new(600, 600), &t);
        assert!(!books.menu_labels().contains(&"Pin"));
        books.overlay = None;
        books.set_pinned("2", true, cx);
        assert!(store.book("2").did_not_finish && store.book("2").pinned_at == 0);
        books.set_pinned("4", true, cx);
        assert!(store.book("4").pinned());
        // Remove from Home clears the pin.
        books.hide_from_continue("3", cx);
        assert!(store.book("3").hidden_from_continue && store.book("3").pinned_at == 0);
        // Unpinning clears the pin and turns the tile white.
        books.open_menu("0".into(), Point::new(600, 600), &t);
        assert!(books.menu_tile("Pin").on);
        books.overlay = None;
        books.set_pinned("0", false, cx);
        assert!(!store.book("0").pinned());
        books.open_menu("0".into(), Point::new(600, 600), &t);
        assert!(!books.menu_tile("Pin").on);
        books.overlay = None;
        // With Recent books off a pin would show nowhere, so none is offered.
        books.home_recent_books = false;
        books.open_menu("0".into(), Point::new(600, 600), &t);
        assert!(!books.menu_labels().contains(&"Pin"));
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}
