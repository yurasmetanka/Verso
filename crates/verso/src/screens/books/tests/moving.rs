//! Moving: the page "Move to", the answers about a name that is taken, and
//! what is kept when a move stops halfway.

use super::*;
use files::ClashChoice;

/// `Library` with Source (three books and the folder Tree, with a book and the
/// empty folder Child), Destination and Other, open at Source. Book 0 has a
/// reading place and KOReader data.
fn fixture(label: &str) -> anyhow::Result<(Books, Store, PathBuf, Theme, Rect)> {
    let root = std::env::temp_dir().join(format!(
        "verso-move-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    let library = root.join("Library");
    for folder in ["Source/Tree/Child", "Destination", "Other"] {
        std::fs::create_dir_all(library.join(folder))?;
    }
    let store = Store::at(root.join("state"));
    let mut settings = store.settings();
    settings.library_folders = Some(vec![library.clone()]);
    store.save_settings(&settings)?;
    let mut entries = Vec::new();
    for (i, name) in
        ["Source/A.epub", "Source/B.epub", "Source/C.epub", "Source/Tree/Nested.epub"].into_iter().enumerate()
    {
        let mut b = book(i);
        b.path = library.join(name);
        std::fs::copy(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/library3.epub"), &b.path)?;
        // The real stamp keeps the library worker's startup scan from
        // reading the copies as changed books and giving them new IDs,
        // which would orphan book 0's saved position.
        b.stamp = crate::library::worker::stamp(&std::fs::metadata(&b.path)?)?;
        entries.push(b);
    }
    std::fs::create_dir(library.join("Source/A.sdr"))?;
    std::fs::write(library.join("Source/A.sdr/metadata.epub.lua"), b"original metadata")?;
    store.save_library(&LibraryIndex {
        books: entries,
        empty_folders: vec![library.join("Destination"), library.join("Other"), library.join("Source/Tree/Child")],
        ..Default::default()
    })?;
    store.save_book(
        "0",
        &BookState {
            position: crate::document::Position("exact-anchor".into()),
            progress: 3700,
            last_opened: 1,
            ..Default::default()
        },
    )?;
    store.rebuild_home_summary(&store.library())?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = Books::with_store(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.home_active = false;
    books.navigation.folder = Some(library.join("Source"));
    books.refresh(&t);
    Ok((books, store, root, t, screen))
}
fn path_of(books: &Books, id: &str) -> PathBuf {
    books.index.books.iter().find(|book| book.id == id).unwrap().path.clone()
}
/// Where Home says the book read last is, the next time Verso starts. Closing
/// can cut the summary's rebuild short, which deletes it; the start then makes
/// it again.
#[track_caller]
fn home_path(store: &Store, t: &Theme, screen: Rect) -> PathBuf {
    let _books = Books::with_store(t, screen, Rc::new(Worker::stub()), store.clone());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        if let Some(summary) = store.home_summary() {
            return summary.resume().expect("a book was read").book.path.clone();
        }
        assert!(std::time::Instant::now() < deadline, "Home never gets its summary");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
fn some_books<const N: usize>(ids: [&str; N]) -> Vec<Target> {
    ids.map(|id| Target::Book(id.into())).into()
}
/// Moves `targets` to `folder` through the page.
#[track_caller]
fn move_to(b: &mut Books, targets: Vec<Target>, folder: &std::path::Path, cx: &mut EventCx) {
    b.start_move(targets, cx);
    b.tap_folder(folder, cx);
    b.tap_move(MoveAction::Here, cx);
}
/// What the page's bar says: at the left, and at the right.
fn wording(b: &Books, t: &Theme) -> (String, String) {
    let moving = b.moving.as_ref().unwrap();
    moving.wording(&mut crate::gfx::TextRenderer::new(), moving.bar.line(t).w, t, b.l10n)
}

#[test]
fn the_page_lists_every_folder_and_grays_where_nothing_can_go() -> anyhow::Result<()> {
    let (mut b, _, root, t, screen) = fixture("page")?;
    let library = root.join("Library");
    let (source, tree) = (library.join("Source"), library.join("Source/Tree"));
    b.scanning = false;
    let rows = |b: &Books| {
        let rows = &b.moving.as_ref().unwrap().rows;
        rows.iter().map(|row| (row.name.clone(), row.level, row.note)).collect::<Vec<_>>()
    };
    let listed = |notes: [Note; 6]| {
        let names = [("Library", 0), ("Destination", 1), ("Other", 1), ("Source", 1), ("Tree", 2), ("Child", 3)];
        names.into_iter().zip(notes).map(|((name, level), note)| (name.to_owned(), level, note)).collect::<Vec<_>>()
    };
    let here = |b: &Books| b.moving.as_ref().unwrap().bar.action(MoveAction::Here).1;
    with_cx(&t, screen, |cx| {
        // Three books of one folder: nothing to do there.
        b.start_selection(Target::Book("0".into()), cx);
        b.toggle_selection(2);
        b.toggle_selection(3);
        let selected = b.selected().clone();
        b.tap_select(SelectAction::Move, cx);
        let count = Note::Books;
        assert_eq!(rows(&b), listed([count(4), count(0), count(0), Note::Here, count(1), count(0)]));
        assert_eq!(wording(&b, &t), ("Choose a folder".into(), "3 books".into()));
        assert!(here(&b), "no folder is chosen yet");
        b.tap_move(MoveAction::Here, cx);
        // They are in this one: it can only get a new folder.
        b.tap_folder(&source, cx);
        assert_eq!(b.moving.as_ref().unwrap().chosen.as_ref(), Some(&source));
        assert_eq!(wording(&b, &t), ("New folder in Source".into(), String::new()));
        b.tap_move(MoveAction::Here, cx);
        assert!(here(&b) && !b.pasting());
        b.tap_move(MoveAction::NewFolder, cx);
        b.on_text_input(&TextInput::Insert("Beside".into()), cx);
        b.on_text_input(&TextInput::Submit, cx);
        assert_eq!(b.moving.as_ref().unwrap().chosen, Some(source.join("Beside")));
        assert!(!here(&b) && source.join("Beside").is_dir());
        b.tap_folder(&library.join("Other"), cx);
        assert_eq!(wording(&b, &t), ("Move 3 items to Other".into(), "3 books".into()));
        assert!(!here(&b));

        // New folder makes one in the folder chosen, and chooses that.
        b.tap_move(MoveAction::NewFolder, cx);
        b.on_text_input(&TextInput::Insert("Mine".into()), cx);
        b.on_text_input(&TextInput::Submit, cx);
        let mine = library.join("Other/Mine");
        assert!(mine.is_dir() && b.name_field().is_none());
        assert_eq!(b.moving.as_ref().unwrap().chosen, Some(mine));
        assert_eq!(b.navigation.folder, Some(source.clone()), "Library stays where it was");

        // Cancel goes back to the selection, and nothing moved.
        b.tap_move(MoveAction::Cancel, cx);
        assert!(b.moving.is_none() && b.selected() == &selected);
        b.tap_select(SelectAction::Cancel, cx);
        assert!(library.join("Source/A.epub").exists());

        // A held folder: neither it nor what is in it takes itself.
        b.start_move(vec![Target::Folder(tree.clone())], cx);
        let notes = rows(&b).into_iter().skip(4).map(|row| row.2).collect::<Vec<_>>();
        assert_eq!(notes, [Note::Here, count(0), Note::Moving, Note::Moving]);
        assert_eq!(wording(&b, &t), ("Move Tree".into(), "Choose a folder".into()));
        b.tap_folder(&tree.join("Child"), cx);
        assert!(here(&b));
        // Without a folder chosen, New folder is for the library folder.
        b.tap_move(MoveAction::NewFolder, cx);
        b.on_text_input(&TextInput::Insert("Top".into()), cx);
        b.on_text_input(&TextInput::Submit, cx);
        assert!(library.join("Top").is_dir());
        assert_eq!(wording(&b, &t).0, "Move Tree to Top");
        b.tap_move(MoveAction::Cancel, cx);
        assert!(!b.choosing(), "nothing was selected before");
    });
    drop(b);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// Wherever it starts, a move ends there, with the books that weren't in the
/// folder yet moved and no question about those that were.
#[test]
fn a_move_from_any_view_ends_where_it_started() -> anyhow::Result<()> {
    for view in ["folder", "books", "authors", "search", "search-author"] {
        let (mut b, store, root, t, screen) = fixture(view)?;
        let library = root.join("Library");
        let tree = library.join("Source/Tree");
        with_cx(&t, screen, |cx| {
            match view {
                "books" => b.set_browse(Browse::Books, cx),
                "authors" => {
                    b.set_browse(Browse::Authors, cx);
                    b.open_group(Some(b.tiles[0].group.clone()), cx);
                }
                "search" => {
                    b.toggle_search(cx);
                    b.search_for("Title", cx);
                }
                "search-author" => {
                    b.set_browse(Browse::Authors, cx);
                    b.open_group(Some(b.tiles[0].group.clone()), cx);
                    b.open_search(cx);
                    b.search_for("Title", cx);
                    assert!(matches!(b.search.as_ref().unwrap().scope, Scope::Group(..)));
                }
                _ => {}
            }
            let before = (b.navigation.clone(), b.search.is_some());
            let mut targets = some_books(["0", "1"]);
            targets.extend((view != "folder").then(|| Target::Book("3".into())));
            b.start_selection(targets[0].clone(), cx);
            for id in ["1", "3"] {
                let i = b.shown_books().position(|book| book.id == id);
                if let Some(i) = i {
                    b.toggle_selection(b.lead() + i);
                }
            }
            assert_eq!(b.selected().len(), targets.len(), "{view}");
            b.tap_select(SelectAction::Move, cx);
            b.tap_folder(&tree, cx);
            assert_eq!(wording(&b, &t).0, "Move 2 items to Tree", "{view}: book 3 is there");
            b.tap_move(MoveAction::Here, cx);
            assert!(b.same_name().is_none() && !b.choosing(), "{view}");
            assert_eq!(cx.toast.take().unwrap().text, "Moved: 2 items");
            assert_eq!((b.navigation.clone(), b.search.is_some()), before, "{view}");
            assert_eq!(path_of(&b, "0"), tree.join("A.epub"));
            assert!(tree.join("A.sdr/metadata.epub.lua").is_file(), "KOReader's data goes along");
            assert_eq!(b.shown_books().any(|book| book.id == "0"), view != "folder", "{view}");
        });
        drop(b);
        let state = store.book("0");
        assert_eq!((state.progress, state.position.0.as_str()), (3700, "exact-anchor"));
        std::fs::remove_dir_all(root)?;
    }
    Ok(())
}

#[test]
fn answers_about_a_taken_name_count_once_or_for_the_rest() -> anyhow::Result<()> {
    for (label, first, all) in [
        ("skip-one", ClashChoice::Skip, false),
        ("skip-all", ClashChoice::Skip, true),
        ("keep-one", ClashChoice::KeepBoth, false),
        ("keep-all", ClashChoice::KeepBoth, true),
    ] {
        let (mut b, store, root, t, screen) = fixture(label)?;
        let library = root.join("Library");
        let dest = library.join("Destination");
        for name in ["A.epub", "A (2).epub", "B.epub", "C.sdr"] {
            std::fs::write(dest.join(name), b"existing")?;
        }
        let a_path =
            if first == ClashChoice::KeepBoth { dest.join("A (3).epub") } else { library.join("Source/A.epub") };
        with_cx(&t, screen, |cx| {
            let original = (*b.index).clone();
            move_to(&mut b, some_books(["0", "1", "2"]), &dest, cx);
            let panel = b.same_name().unwrap();
            assert_eq!((panel.name(), panel.line().as_str()), ("Title 0", "0 of 3 moved"));
            let (skip, keep, others, _) = panel.places();
            if all {
                tap(&mut b, others.unwrap().center(), cx);
            }
            tap(&mut b, if first == ClashChoice::Skip { skip } else { keep }.center(), cx);
            if all {
                assert!(b.same_name().is_none() && b.moving.is_none());
            } else {
                assert_eq!(b.same_name().expect("the second asks again").name(), "Title 1");
                tap(&mut b, keep.center(), cx);
                let line = b.same_name().expect("KOReader's data alone also asks").line();
                assert!(line.starts_with("Only its KOReader data"), "{line}");
                tap(&mut b, skip.center(), cx);
            }
            assert!(!b.choosing());
            assert_eq!(std::fs::read(dest.join("A.epub")).unwrap(), b"existing");
            let moved_a = first == ClashChoice::KeepBoth;
            assert_eq!(dest.join("A (3).epub").exists(), moved_a);
            assert_eq!(dest.join("A (3).sdr/metadata.epub.lua").exists(), moved_a);
            let moved_b = !all || first == ClashChoice::KeepBoth;
            assert_eq!(dest.join("B (2).epub").exists(), moved_b);
            assert_eq!(dest.join("C (2).epub").exists(), all && first == ClashChoice::KeepBoth);
            assert_eq!(store.book("0").progress, 3700);
            assert!(path_of(&b, "0").is_file(), "a rewritten book path must open as a file, without a trailing slash");
            assert_eq!(store.book("0").position.0, "exact-anchor");
            assert_eq!(path_of(&b, "0"), a_path);
            // Replaying an older in-flight publication cannot undo paths.
            b.pending = Some(Snapshot { index: Arc::new(original), ..Default::default() });
            b.apply_pending(cx);
            assert_eq!(path_of(&b, "0"), a_path);
        });
        drop(b);
        let saved = store.library();
        assert_eq!(home_path(&store, &t, screen), saved.books.iter().find(|e| e.id == "0").unwrap().path);
        std::fs::remove_dir_all(root)?;
    }
    Ok(())
}

#[test]
fn a_move_stops_after_a_failure_and_keeps_what_is_moved() -> anyhow::Result<()> {
    let (mut b, store, root, t, screen) = fixture("partial")?;
    let dest = root.join("Library/Destination");
    with_cx(&t, screen, |cx| {
        std::fs::remove_file(root.join("Library/Source/B.epub")).unwrap();
        move_to(&mut b, some_books(["0", "1", "2"]), &dest, cx);
        assert!(!b.choosing());
        assert!(dest.join("A.epub").is_file() && dest.join("A.sdr").is_dir());
        assert!(root.join("Library/Source/C.epub").is_file());
        let (title, text) = b.stopped().unwrap();
        assert_eq!(title, "Moved 1 of 3");
        assert_eq!(text, "“Title 1” couldn’t be moved, so moving stopped. It and “Title 2” are still where they were.");
        assert_eq!(path_of(&b, "0"), dest.join("A.epub"));
        assert_eq!(store.book("0").progress, 3700);
        assert!(cx.forced.iter().any(|update| update.mode == RefreshMode::Clean));
    });
    drop(b);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// Stop here leaves the rest, and so does all else that ends it; a tap outside
/// the panel does nothing.
#[test]
fn stopping_halfway_keeps_what_is_moved() -> anyhow::Result<()> {
    for stop in [true, false] {
        let (mut b, store, root, t, screen) = fixture(if stop { "stop-here" } else { "end-mid-move" })?;
        let dest = root.join("Library/Destination");
        std::fs::create_dir(dest.join("Tree"))?;
        std::fs::write(dest.join("B.epub"), b"existing")?;
        with_cx(&t, screen, |cx| {
            let tree = root.join("Library/Source/Tree");
            let mut targets = some_books(["0", "1", "2"]);
            targets.insert(2, Target::Folder(tree.clone()));
            move_to(&mut b, targets, &dest, cx);
            assert_eq!(b.same_name().expect("B.epub is taken").line(), "1 of 4 moved");
            b.continue_paste(Some((ClashChoice::Skip, false)), cx);
            let panel = b.same_name().expect("the folder is taken");
            assert_eq!((panel.name(), panel.line().as_str()), ("Tree", "A folder with that name · 1 of 4 moved"));
            let place = panel.places().3;
            tap(&mut b, Point::new(screen.x + 4, screen.h / 2), cx);
            b.tap_move(MoveAction::Cancel, cx);
            assert!(b.same_name().is_some() && b.pasting(), "only its tiles close it");
            if stop {
                tap(&mut b, place.center(), cx);
            } else {
                b.end_selection(cx);
            }
            assert!(b.same_name().is_none() && !b.choosing());
            assert!(b.overlay.is_none(), "stopping is not reported as a failure");
            assert_eq!(cx.toast.as_ref().unwrap().text, "Moved: 1 of 4 · Skipped: 1 · The rest stayed in place");
            assert!(tree.is_dir() && root.join("Library/Source/C.epub").is_file());
            assert_eq!(path_of(&b, "0"), dest.join("A.epub"));
        });
        drop(b);
        assert_eq!(store.library().books.iter().find(|e| e.id == "0").unwrap().path, dest.join("A.epub"));
        std::fs::remove_dir_all(root)?;
    }
    Ok(())
}

/// A single item: no others to count, or to give the same answer. Here a
/// plain file has the folder's name.
#[test]
fn a_single_taken_name_asks_only_about_itself() -> anyhow::Result<()> {
    let (mut b, _store, root, t, screen) = fixture("file-name")?;
    let dest = root.join("Library/Destination");
    std::fs::write(dest.join("Tree"), b"a file, not a folder")?;
    with_cx(&t, screen, |cx| {
        assert_eq!(b.frame.book.as_deref(), Some("0"));
        move_to(&mut b, vec![Target::Folder(root.join("Library/Source/Tree"))], &dest, cx);
        let panel = b.same_name().unwrap();
        assert_eq!(panel.line(), "A file with that name");
        let (skip, _, others, _) = panel.places();
        assert!(others.is_none());
        tap(&mut b, skip.center(), cx);
        assert!(!b.choosing());
        assert_eq!(b.frame.book.as_deref(), Some("0"), "the strip is back though nothing moved");
    });
    drop(b);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn what_is_moved_is_saved_if_quitting_or_sleeping_during_a_question() -> anyhow::Result<()> {
    for sleep in [false, true] {
        let (mut b, store, root, t, screen) = fixture(if sleep { "sleep-asking" } else { "quit-asking" })?;
        let dest = root.join("Library/Destination");
        std::fs::write(dest.join("B.epub"), b"existing")?;
        let saved_path = || store.library().books.iter().find(|e| e.id == "0").map(|e| e.path.clone());
        with_cx(&t, screen, |cx| {
            move_to(&mut b, some_books(["0", "1"]), &dest, cx);
            assert!(b.same_name().is_some() && dest.join("A.epub").exists());
            if !sleep {
                b.on_quit().unwrap();
                return;
            }
            b.on_sleep();
            // Saved while the question still waits.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while saved_path() != Some(dest.join("A.epub")) && std::time::Instant::now() < deadline {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            assert_eq!(saved_path(), Some(dest.join("A.epub")));
            // Ending the move afterwards still shows the earlier part.
            b.continue_paste(Some((ClashChoice::Skip, false)), cx);
            assert!(!b.choosing());
            assert_eq!(path_of(&b, "0"), dest.join("A.epub"));
        });
        drop(b);
        assert_eq!(saved_path(), Some(dest.join("A.epub")));
        assert_eq!(home_path(&store, &t, screen), dest.join("A.epub"));
        std::fs::remove_dir_all(root)?;
    }
    Ok(())
}
