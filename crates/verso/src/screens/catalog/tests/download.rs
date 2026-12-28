//! Downloads as the list and the book's page show them.

use super::*;
use crate::net::tests::Gate;
use crate::opds::downloads::{DownloadError, Step};
use std::sync::atomic::{AtomicBool, Ordering};

/// Three books, of which the last isn't there.
fn shelf(req: &Request) -> Http {
    match req.path.as_str() {
        "/b0.epub" | "/b1.epub" => Http::Ok(EPUB.to_vec()),
        "/b2.epub" => Http::Status(404),
        _ => Http::Ok(feed("Root", &books(0..3))),
    }
}

/// How far each book is, by the list.
fn ends(test: &Test) -> Vec<String> {
    test.page.ends()
}

#[test]
fn a_book_waits_loads_stops_fails_and_is_there() {
    let gate = Gate::new();
    let held = gate.clone();
    let server = Server::answering(move |req| match req.path.as_str() {
        "/b0.epub" => Http::Gated(EPUB.to_vec(), EPUB.len() / 2, held.clone()),
        _ => shelf(req),
    });
    let mut test = Test::open(&server);
    // The first loads.
    test.row(0);
    assert_eq!(*test.state(), BookState::Available);
    test.act(Act::Download(0));
    test.until(|test| matches!(test.state(), BookState::Working(Step::Downloading { done, .. }) if *done > 0));
    assert!(test.state().label(L10n::english()).starts_with("Downloading, "));
    // The others wait, and the reader looks around meanwhile.
    for i in [1, 2] {
        test.back();
        test.row(i);
        test.act(Act::Download(0));
        assert_eq!(*test.state(), BookState::Waiting);
    }
    // One that waits is stopped, and that is no failure.
    test.back();
    test.row(1);
    test.act(Act::Stop);
    assert_eq!(*test.state(), BookState::Available);
    test.back();
    assert_eq!(ends(&test)[1..], ["", "Waiting"]);
    assert!(ends(&test)[0].starts_with("Downloading, "));

    // The first is there now, and the last failed.
    gate.open();
    test.until(|test| ends(test) == ["In Library", "", "Failed"]);
    test.row(2);
    assert_eq!(*test.state(), BookState::Failed(DownloadError::NotFound));
    let asked = server.paths().len();
    test.act(Act::Download(0));
    test.until(|test| matches!(test.state(), BookState::Failed(_)) && server.paths().len() > asked);
    test.back();
    test.row(0);
    let action = test.act(Act::Open);
    let added = test.downloads.status().downloaded_book("home", "b0").cloned().expect("the book it added");
    let Action::OpenBook(book) = action else { panic!("Open opens nothing, {:?}", test.state()) };
    // The library may know more of it by now, its cover for one.
    assert_eq!((book.id, book.path), (added.id, added.path));
    assert!(test.page.book.is_some(), "the page stays until the book has opened");
}

#[test]
fn stopping_a_book_that_loads_is_no_failure() {
    // Half of the book is here; or it still waits for Wi-Fi.
    for waits in [false, true] {
        let gate = Gate::new();
        let held = gate.clone();
        let server = Server::answering(move |req| match req.path.as_str() {
            "/b0.epub" => Http::Gated(EPUB.to_vec(), EPUB.len() / 2, held.clone()),
            _ => shelf(req),
        });
        let reaching = Arc::new(AtomicBool::new(false));
        let there = reaching.clone();
        let reach = move |cancelled: &dyn Fn() -> bool| {
            there.store(true, Ordering::SeqCst);
            while waits && !cancelled() {
                std::thread::sleep(Duration::from_millis(1));
            }
            if waits { Err(crate::update::CheckError::NoConnection) } else { Ok(None) }
        };
        let downloads = Device { reach: Box::new(reach) };
        let mut test = Test::with(&server, Setup { downloads, ..Setup::default() });
        test.row(0);
        test.act(Act::Download(0));
        test.until(|test| match test.state() {
            BookState::Working(Step::Preparing) => waits && reaching.load(Ordering::SeqCst),
            BookState::Working(Step::Downloading { done, .. }) => *done > 0,
            _ => false,
        });
        assert_eq!(test.state().label(L10n::english()) == "Waiting", waits);
        test.act(Act::Stop);
        gate.open();
        test.until(|test| *test.state() == BookState::Available);
        assert!(test.downloads.status().book("home", "b0").is_none());
    }
}

/// How far a book is counts before what the library has.
#[test]
fn a_download_under_way_counts_before_the_record() {
    let key = |entry: &str| Key { catalog: "home".into(), entry: entry.into() };
    let step = Step::Downloading { done: 42, total: 100 };
    let status = Status {
        books: Arc::new([(key("a"), "1".into()), (key("b"), "2".into())].into_iter().collect()),
        working: Some((key("a"), step.clone())),
        failed: vec![(key("b"), DownloadError::SpaceFull), (key("c"), DownloadError::Cancelled)],
        ..Status::default()
    };
    let of = |entry| BookState::of(&status, "home", entry);
    assert_eq!(of("a"), BookState::Working(step));
    assert_eq!(of("a").label(L10n::english()), "Downloading, 42%");
    assert_eq!(of("b"), BookState::Failed(DownloadError::SpaceFull));
    assert_eq!(of("c"), BookState::Available);
    assert_eq!(BookState::of(&status, "other", "a"), BookState::Available);
}

#[test]
fn a_book_deleted_from_the_library_is_gone_and_downloads_again() {
    let server = Server::answering(shelf);
    // In the session that downloaded it, and in a later one.
    for later in [false, true] {
        let mut test = Test::open(&server);
        test.row(0);
        test.act(Act::Download(0));
        test.until(|test| *test.state() == BookState::InLibrary);
        let added = test.downloads.status().downloaded_book("home", "b0").cloned().unwrap();
        if later {
            let again = Arc::new(Downloads::with(test.store.clone(), Device { reach: Box::new(|_| Ok(None)) }));
            again.activate(&Waker::new(|| {}));
            test.downloads = again.clone();
            test.page.downloads = again;
            test.until(|test| test.downloads.status().book("home", "b0").is_some());
            test.until(|test| *test.state() == BookState::InLibrary);
            // The library knows the book by its record.
            let opened = test.act(Act::Open);
            assert!(matches!(opened, Action::OpenBook(book) if book.path == added.path));
        }
        std::fs::remove_file(&added.path).unwrap();
        let worker = test.store.running_library_worker().unwrap();
        worker.rescan();
        test.until(|_| {
            let library = worker.current_nowait();
            library.is_some_and(|now| now.books.iter().all(|book| book.id != added.id || !book.available))
        });
        assert!(matches!(test.act(Act::Open), Action::None));
        assert_eq!(*test.state(), BookState::Gone);
        // Its record goes, and the page still says why.
        test.until(|test| test.downloads.status().book("home", "b0").is_none());
        assert_eq!(*test.state(), BookState::Gone);
        test.act(Act::Download(0));
        test.until(|test| *test.state() == BookState::InLibrary);
        assert!(added.path.exists());
    }
}

#[test]
fn news_of_a_download_leaves_a_touch_on_a_row() {
    let gate = Gate::new();
    let held = gate.clone();
    let server = Server::answering(move |req| match req.path.as_str() {
        "/b0.epub" => Http::Gated(EPUB.to_vec(), EPUB.len() / 2, held.clone()),
        _ => shelf(req),
    });
    let mut test = Test::open(&server);
    test.row(0);
    test.act(Act::Download(0));
    test.back();
    let at = test.page.grid.cell_rect(1).unwrap().center();
    test.touch(Gesture::Down(at));
    gate.open();
    test.until(|test| ends(test)[0] == "In Library");
    test.touch(Gesture::Tap(at));
    assert_eq!(test.book().entry.title, "Book b1");
}
