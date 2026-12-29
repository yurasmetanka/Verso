//! The lists: up and down the levels, pages, what comes late, and what
//! doesn't come at all.

use super::*;
use crate::net::tests::Gate;
use crate::screens::nav::Place;

/// Root, Fiction, Classics, Austen, and a book.
fn shelves(req: &Request) -> Http {
    Http::Ok(match req.path.as_str() {
        "/fiction" => feed("Fiction", &folder("Classics", "/classics")),
        "/classics" => feed("Classics", &folder("Austen", "/austen")),
        "/austen" => feed("Austen", &book("emma")),
        _ => feed("The server", &folder("Fiction", "/fiction")),
    })
}

#[test]
fn back_goes_one_step_up_from_a_book_to_the_first_list_and_out() {
    let server = Server::answering(shelves);
    let mut test = Test::open(&server);
    // The first list has the catalog's own name.
    let titles = ["Home", "Fiction", "Classics", "Austen"];
    for title in titles {
        assert_eq!(test.title(), title);
        test.row(0);
    }
    assert_eq!(test.book().entry.title, "Book emma");
    let asked = server.paths().len();
    for title in titles.iter().rev() {
        assert!(matches!(test.back(), Action::None));
        test.settle();
        assert!(test.page.book.is_none());
        assert_eq!(test.title(), *title);
    }
    assert_eq!(server.paths().len(), asked, "nothing is asked for again");
    assert!(matches!(test.back(), Action::Pop));

    // A list that was let go is asked for again.
    test.row(0);
    (test.page.levels[0].feed, test.page.levels[0].rows) = (None, Vec::new());
    test.back();
    assert_eq!((test.title(), test.count()), ("Home", "Loading…"));
    test.settle();
    assert_eq!(test.names(), ["Fiction"]);

    // Library leaves from any level.
    test.row(0);
    let library = test.page.frame.buttons()[1];
    assert!(matches!(test.tap(library), Action::OpenPlace(Place::Library)));
}

#[test]
fn a_late_answer_never_lands_on_another_page() {
    let gate = Gate::new();
    let held = gate.clone();
    let server = Server::answering(move |req| {
        if req.path == "/classics" {
            held.wait();
        }
        shelves(req)
    });
    let mut test = Test::open(&server);
    test.row(0);
    // The page stays while the next is on its way, and Back stops that.
    test.tap(test.page.grid.cell_rect(0).unwrap());
    assert_eq!((test.title(), test.count(), test.names()), ("Fiction", "Loading…", vec!["Classics"]));
    test.until(|_| server.paths().iter().any(|path| path == "/classics"));
    test.back();
    assert_eq!((test.title(), test.count()), ("Fiction", ""));
    test.back();
    assert_eq!(test.title(), "Home");
    assert!(!test.page.service.is_idle(), "the answer is still to come");
    gate.open();
    test.until(|test| test.page.service.is_idle());
    test.background();
    assert_eq!((test.title(), test.names()), ("Home", vec!["Fiction"]));
}

/// 20 books in two pages of the server's, each two screens high here.
fn paged(counts: &'static str) -> impl Fn(&Request) -> Http + Send + Sync + 'static {
    move |req| {
        Http::Ok(match req.path.as_str() {
            "/feed?page=2" => feed("Two", &(link("previous", XML, "/feed") + &books(12..24))),
            _ => feed("One", &(link("next", XML, "/feed?page=2") + counts + &books(0..12))),
        })
    }
}

/// For `screen_flash`: each page of a list, a list opened or left, and each
/// page of a book's text, once.
#[test]
fn every_page_counts_once() {
    let server = Server::answering(|req| {
        let text = format!("<content type=\"text\">{}</content>", "Long words about this book. ".repeat(400));
        let long = entry("long", "Long", &(file("application/epub+zip", "/long.epub") + &text));
        Http::Ok(match req.path.as_str() {
            "/feed?page=2" => feed("Two", &(link("previous", XML, "/feed") + &books(0..2))),
            _ => feed("One", &(link("next", XML, "/feed?page=2") + &long + &books(0..11))),
        })
    });
    let mut test = Test::open(&server);
    assert!(!test.page.take_page_change(), "opening it is a screen change already");
    let mut counts = |what: &str, step: &mut dyn FnMut(&mut Test)| {
        step(&mut test);
        test.settle();
        assert!(test.page.take_page_change(), "{what}");
        assert!(!test.page.take_page_change(), "{what}, only once");
    };
    let later = |test: &mut Test| test.swipe(Direction::Left);
    let earlier = |test: &mut Test| test.swipe(Direction::Right);
    counts("a page of the list", &mut { later });
    counts("the server's next page", &mut { later });
    counts("back to the page before it", &mut { earlier });
    counts("the first page", &mut { earlier });
    counts("a book", &mut |test| test.row(0));
    counts("a page of its text", &mut { later });
    counts("Back to the list", &mut |test| {
        test.back();
    });
    test.touch(Gesture::Down(SCREEN.center()));
    assert!(!test.page.take_page_change(), "a touch alone");
    test.touch(Gesture::Cancel(SCREEN.center()));
    test.swipe(Direction::Right);
    assert!(!test.page.take_page_change(), "nothing before the first page");
}

#[test]
fn pages_here_and_pages_from_the_server_are_one_row() {
    let counts = "<o:totalResults>24</o:totalResults><o:itemsPerPage>12</o:itemsPerPage><o:startIndex>1</o:startIndex>";
    for (counts, labels) in [(counts, ["1 of 4", "2 of 4", "3 of 4", "4 of 4"]), ("", ["1", "2", "3 of 4", "4 of 4"])] {
        let server = Server::answering(paged(counts));
        let mut test = Test::open(&server);
        assert_eq!(test.page.per_page(), 8, "eight rows a page");
        let mut seen = vec![test.names()[0].to_owned()];
        assert_eq!(test.count(), labels[0]);
        for label in &labels[1..] {
            let later = test.page.frame.head.arrow_rects(&test.t)[1];
            test.tap(later);
            if test.page.busy() {
                // The old page stays, and nothing turns twice.
                assert_eq!((test.count(), test.names()[0]), ("Loading…", "Book b8"));
                test.swipe(Direction::Left);
            }
            test.settle();
            assert_eq!(test.count(), *label);
            seen.push(test.names()[0].to_owned());
        }
        assert_eq!(seen, ["Book b0", "Book b8", "Book b12", "Book b20"]);
        let asked = server.paths().len();
        test.swipe(Direction::Left);
        assert_eq!((test.count(), server.paths().len()), (labels[3], asked), "the end is the end");
        // The other way, over the server's page to its last screen.
        for first in ["Book b12", "Book b8", "Book b0"] {
            test.swipe(Direction::Right);
            test.settle();
            assert_eq!(test.names()[0], first);
        }
        assert_eq!(test.count(), labels[0]);
        assert!(matches!(test.back(), Action::Pop), "turning goes no level deeper");
    }
}

#[test]
fn a_list_comes_back_on_the_page_it_was_left_on() {
    let server = Server::answering(|req| {
        Http::Ok(match req.path.as_str() {
            "/in" => feed("In", &book("one")),
            _ => feed("Long", &(0..30).map(|i| folder(&format!("Folder {i}"), "/in")).collect::<String>()),
        })
    });
    let mut test = Test::open(&server);
    for kept in [true, false] {
        test.page.turn(true, &test.t);
        let first = test.names()[0].to_owned();
        let i = test.page.grid.first_item(test.page.grid.page);
        test.row(i);
        assert_eq!(test.title(), "In");
        if !kept {
            test.page.levels[0].feed = None;
        }
        test.back();
        test.settle();
        assert_eq!(test.names()[0], first, "kept: {kept}");
    }
}

#[test]
fn a_catalog_that_refuses_the_login_says_what_to_check() {
    let server =
        Server::answering(|_| Http::Answer(401, "WWW-Authenticate: Basic realm=\"books\"\r\n".into(), b"no".to_vec()));
    let mut test = Test::open(&server);
    let failed = test.page.failed.as_ref().expect("it says so");
    assert_eq!(failed.fail, FetchFail::Login);
    let (title, line) = failed.fail.explain("Home", &failed.url, L10n::english());
    assert_eq!(title, "Wrong username or password");
    assert!(line.contains("127.0.0.1") && line.contains("Settings"), "{line}");
    assert!(!line.contains("/feed") && !line.contains(PASSWORD), "never the whole address: {line}");
    // Try again asks again, and Back leaves.
    let asked = server.paths().len();
    test.tap(test.page.retry.rect());
    test.settle();
    assert!(server.paths().len() > asked);
    assert!(test.page.failed.is_some());
    // The login was changed in Settings: the page starts over with it.
    test.store.update_catalogs(|catalogs| catalogs[0].password = "right".into()).unwrap();
    let before = test.page.saved.clone();
    test.event(|page, cx| page.on_return(cx));
    assert!(test.page.saved != before && test.page.failed.is_none() && test.page.is_loading());
    assert!(matches!(test.back(), Action::Pop));
}

#[test]
fn a_folder_that_didnt_answer_is_tried_again_or_left() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let broken = Arc::new(AtomicBool::new(true));
    let still = broken.clone();
    let server = Server::answering(move |req| match req.path.as_str() {
        "/fiction" if still.load(Ordering::SeqCst) => Http::Status(500),
        _ => shelves(req),
    });
    let mut test = Test::open(&server);
    test.row(0);
    assert_eq!(test.page.failed.as_ref().unwrap().fail, FetchFail::Status(500));
    assert_eq!(test.title(), "Fiction", "the page is the folder's");
    test.back();
    assert_eq!((test.title(), test.names()), ("Home", vec!["Fiction"]));
    test.row(0);
    broken.store(false, Ordering::SeqCst);
    test.tap(test.page.retry.rect());
    test.settle();
    assert_eq!((test.title(), test.names()), ("Fiction", vec!["Classics"]));
    assert_eq!(test.page.levels.len(), 2);
}

#[test]
fn with_wifi_off_nothing_is_asked_for() {
    let server = Server::answering(shelves);
    let mut test = Test::with(&server, Setup { online: false, auto: false, ..Setup::default() });
    for _ in 0..2 {
        assert_eq!(test.page.failed.as_ref().map(|failed| &failed.fail), Some(&FetchFail::WifiOff));
        test.tap(test.page.retry.rect());
        test.settle();
    }
    assert_eq!(server.paths(), Vec::<String>::new());
}

#[test]
fn wifi_is_held_while_a_catalog_is_open_but_not_asleep() {
    let server = Server::answering(shelves);
    for auto in [true, false] {
        let mut test = Test::with(&server, Setup { auto, ..Setup::default() });
        assert_eq!(test.page.service.keeper.held(), auto);
        test.page.on_sleep();
        assert!(!test.page.service.keeper.held());
        test.page.on_wake(Instant::now());
        assert_eq!(test.page.service.keeper.held(), auto);
    }
}

#[test]
fn a_touch_redraws_only_when_it_changes_something() {
    let server = Server::answering(shelves);
    let mut test = Test::open(&server);
    let at = test.page.frame.back_rect().center();
    let off = Point::new(at.x, at.y - 500);
    let mut asks = |g| test.touch(g).1;
    assert!(!asks(Gesture::Move(at)), "nothing is held");
    assert!(asks(Gesture::Down(at)));
    assert!(asks(Gesture::Move(off)), "it slid off");
    assert!(!asks(Gesture::Move(off)));
}

#[test]
fn the_first_lists_are_let_go_when_they_are_too_big() {
    let big = |title: &str, href: &str| {
        let rows = (0..40).map(|i| {
            let summary = format!("<summary>{}</summary>", "x".repeat(60_000));
            entry(&format!("s{i}"), title, &(link("subsection", XML, href) + &summary))
        });
        feed(title, &rows.collect::<String>())
    };
    let (one, two) = (big("One", "/two"), big("Two", "/three"));
    let server = Server::answering(move |req| {
        Http::Ok(match req.path.as_str() {
            "/two" => two.clone(),
            "/three" => feed("Three", &book("b")),
            _ => one.clone(),
        })
    });
    let mut test = Test::open(&server);
    test.row(0);
    test.row(0);
    let kept: Vec<bool> = test.page.levels.iter().map(|level| level.feed.is_some()).collect();
    assert!(!kept[0] && kept[2], "{kept:?}");
    assert!(test.page.levels[..2].iter().map(Level::bytes).sum::<usize>() <= STACK_BYTES);
}

#[test]
fn the_list_of_catalogs_shows_hosts_and_never_a_login() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let catalog = |id: &str, name: &str, url: &str| SavedCatalog {
        id: id.into(),
        name: name.into(),
        url: url.into(),
        username: "reader".into(),
        password: PASSWORD.into(),
        preset: "other".into(),
    };
    store
        .update_catalogs(|catalogs| {
            catalogs.push(catalog("a", "Kavita", "http://me:secret@192.168.1.20:5000/api/opds/0123-key"));
            catalogs.push(catalog("b", "", "https://www.gutenberg.org/ebooks.opds/"));
            catalogs.push(catalog("c", "No address yet", ""));
        })
        .unwrap();
    let t = Theme::for_dpi(300);
    let mut page = Catalogs::new(&t, SCREEN, store, Waker::new(|| {}));
    let shown: Vec<(&str, &str)> = page.rows().iter().map(|row| (row.name.as_str(), row.line.as_str())).collect();
    assert_eq!(shown, [("Kavita", "192.168.1.20:5000"), ("gutenberg.org", "")]);
    let (add, back, row) = (page.add().rect(), page.frame().back_rect(), page.cell(1));
    let mut tap = |rect: Rect| {
        event(&mut page, &t, SCREEN, |page, cx| page.on_gesture(Gesture::Down(rect.center()), cx));
        event(&mut page, &t, SCREEN, |page, cx| page.on_gesture(Gesture::Tap(rect.center()), cx)).0
    };
    let kind = crate::screens::settings::SettingsScreen::CatalogKind(None);
    assert!(matches!(tap(add), Action::OpenSettings(Some(page)) if page == kind));
    assert!(matches!(tap(back), Action::Pop));
    let Action::Push(opened) = tap(row) else { panic!("a tap opens the catalog") };
    assert_eq!(opened.name(), "Catalogue");
}
