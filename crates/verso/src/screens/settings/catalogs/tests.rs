use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::connection::TestService;
use super::*;
use crate::geom::Rect;
use crate::net::tests::{Reply as Http, Server};
use crate::platform::wifi::tests::FakeRadio;
use crate::platform::wifi::{Keeper, Radio as _};
use crate::screens::Screen as _;
use crate::screens::settings::SettingsScreen;
use crate::screens::settings::testing::{draw, env, tap, with_cx};
use crate::screens::settings::tests::Bench;
use crate::ui::theme::Theme;

const SCREEN: Rect = Rect { x: 0, y: 0, w: 1236, h: 1648 };

fn sample(id: &str) -> Catalog {
    Catalog {
        id: id.into(),
        name: "Home".into(),
        url: "http://192.168.1.50:8080/opds".into(),
        username: "reader".into(),
        password: "test-only-password".into(),
        preset: "calibre".into(),
    }
}

fn store_with(dir: &Path, catalogs: impl IntoIterator<Item = Catalog>) -> Store {
    let store = Store::at(dir.join("data"));
    store.update_catalogs(|saved| saved.extend(catalogs)).unwrap();
    store
}

/// A catalog's feed, for *Test the connection*.
fn feed() -> Vec<u8> {
    br#"<feed xmlns="http://www.w3.org/2005/Atom"><title>Home</title><id>urn:1</id><updated>2026-01-01T00:00:00Z</updated></feed>"#
        .to_vec()
}

/// The page of the only catalog, at `url`, on Wi-Fi that joins, or is off and
/// stays off.
fn at_url(dir: &Path, url: String, wifi: bool) -> (Bench, Store) {
    let store = store_with(dir, [Catalog { url, ..sample("home") }]);
    let radio = FakeRadio::new(wifi);
    *radio.wifi.lock().unwrap() = wifi;
    let keeper = Arc::new(Keeper::new(radio.clone(), wifi));
    let service = TestService::for_test(keeper, Box::new(move || radio.link()), Duration::from_millis(50));
    let page = CatalogPage::with_service(env(&store), "home", service);
    (Bench::of_page(&store, page), store)
}

/// The value and the line of *Test the connection*.
fn tested(b: &Bench) -> (String, String) {
    let (_, sub, value) = b.rows().into_iter().find(|(name, ..)| name == "Test the connection").unwrap();
    (value, sub)
}

#[test]
fn a_row_shows_the_server_and_nothing_secret() {
    for (url, shown) in [
        ("https://standardebooks.org/feeds/opds", Some("standardebooks.org")),
        ("https://www.gutenberg.org/ebooks/search.opds/", Some("gutenberg.org")),
        ("http://192.168.1.20:8083/opds", Some("192.168.1.20:8083")),
        ("http://kavita.local/api/opds/secret-key", Some("kavita.local")),
        ("http://me:secret@nas.local?key=secret", Some("nas.local")),
        ("nas.local/opds", Some("nas.local")),
        ("http://", None),
        ("", None),
    ] {
        assert_eq!(host(url), shown, "{url}");
    }
}

/// The list: a catalog's name and server, Add, and Save books to. A name that
/// isn't typed is the kind's.
#[test]
fn the_list_opens_a_catalog_and_adds_one_from_its_kind() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(dir.path(), []);
    let mut b = Bench::new(&store, PageId::Catalogs);
    assert_eq!(b.ids(), ["add", "empty", "save_to"]);

    // A new one starts with its kind, and nothing is saved before that.
    b.press("add");
    assert_eq!((b.frame.name(), b.chosen("kinds")), ("Catalog kind", None));
    assert!(store.catalogs().is_empty());
    b.choose("kinds", 6);
    assert_eq!((b.frame.name(), b.frame.panel().is_none()), ("Catalog", true));
    let added = store.catalogs();
    assert_eq!((added.len(), added[0].url.as_str()), (1, "https://standardebooks.org/feeds/opds"));

    let back = b.frame.back_button();
    b.tap(back);
    assert_eq!(b.rows()[0], ("Standard Ebooks".into(), "standardebooks.org".into(), String::new()));
    assert_eq!(b.ids().len(), 3, "the note about an empty list went");
    b.press(row_for(CATALOG, &added[0].id));
    assert_eq!(b.frame.name(), "Catalog");
}

/// calibre has no address of its own to begin with. Left like that, the new
/// catalog goes again; with something typed it stays, for Settings only.
#[test]
fn a_new_catalog_is_dropped_when_nothing_was_typed_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(dir.path(), []);
    let mut b = Bench::new(&store, PageId::Catalogs);
    for (typed, left) in [(None, 0), (Some("Home"), 1)] {
        b.press("add");
        b.choose("kinds", 0);
        assert_eq!((b.frame.name(), store.catalogs().len()), ("Catalog", 1));
        if let Some(name) = typed {
            b.press("name");
            b.type_and_save(name);
        }
        let back = b.frame.back_button();
        b.tap(back);
        assert_eq!((b.frame.name(), store.catalogs().len()), ("Catalogs", left), "{typed:?}");
    }
    assert_eq!(b.rows()[0], ("Home".into(), "No address yet".into(), String::new()));
    assert!(!store.has_catalogs());
}

/// Opened from Library's own list, also after the screen turned: only the kinds
/// and the new catalog are between it and Back, not the same list in Settings.
#[test]
fn a_catalog_added_from_library_goes_back_there() {
    use crate::screens::{Action, RelayoutState};
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(dir.path(), [sample("home")]);
    let at = SettingsScreen::Alone(Box::new(SettingsScreen::CatalogKind(None)));
    let mut b = Bench::new(&store, at.clone());
    let mut state = RelayoutState::default();
    b.frame.relayout_state(&mut state);
    assert_eq!(state.settings, std::slice::from_ref(&at));
    let beside = Rect::new(1, b.screen.h / 2, 1, 1);
    assert!(matches!(b.tap(beside).0, Action::Pop), "nothing was added");

    let mut b = Bench::new(&store, at.clone());
    b.choose("kinds", 6);
    assert_eq!((b.frame.name(), store.catalogs().len()), ("Catalog", 2));
    let back = b.frame.back_button();
    assert!(matches!(b.tap(back).0, Action::Pop));

    // Quick settings close the panel: the list under it is a page like others.
    let mut b = Bench::new(&store, at);
    with_cx(&b.t, b.screen, &mut false, |cx| b.frame.top_drawer_opened(cx));
    b.draw();
    b.press(row_for(super::CATALOG, "home"));
    assert_eq!(b.frame.name(), "Catalog");
    let back = b.frame.back_button();
    assert!(matches!(b.tap(back).0, Action::None));
    assert_eq!(b.frame.name(), "Catalogs");
}

/// Another kind brings its address only where the reader has typed none.
#[test]
fn a_kind_fills_an_untouched_address() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(dir.path(), [Catalog { url: "http://".into(), ..sample("home") }]);
    let mut b = Bench::new(&store, SettingsScreen::Catalog("home".into()));
    let address = || find(&store, "home").unwrap().url;
    b.press("kind");
    assert_eq!(b.chosen("kinds"), Some(0));
    b.choose("kinds", 5);
    assert_eq!(address(), "https://www.gutenberg.org/ebooks/search.opds/");
    b.choose("kinds", 0);
    assert_eq!(address(), "", "a scheme alone is no address");
    assert_eq!(b.value("kind").as_deref(), Some("calibre"));
    b.tap(Rect::new(20, 1000, 10, 10));

    // Nothing to test yet.
    let test = || b.frame.list().rows().find(|row| row.id == Some("test")).unwrap().enabled;
    assert!(!test());
    b.press("address");
    assert!(b.type_and_save("not an address").is_some(), "it stays, with why");
    b.type_and_save("http://10.0.0.5:8080");
    assert_eq!(address(), "http://10.0.0.5:8080/opds", "calibre's own path is added");
    assert_eq!(b.value("address").as_deref(), Some("10.0.0.5:8080"));
    b.press("kind");
    b.choose("kinds", 5);
    assert_eq!(address(), "http://10.0.0.5:8080/opds");
}

/// Name and password are one row: the name, then the password, which is never
/// shown and stays when nothing is typed. No name is no login.
#[test]
fn the_login_is_typed_in_two_steps_and_the_password_never_shows() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(dir.path(), [sample("home")]);
    let mut b = Bench::new(&store, SettingsScreen::Catalog("home".into()));
    let login = || find(&store, "home").map(|c| (c.username, c.password)).unwrap();
    let shows = |b: &Bench| b.ids().contains(&"not_encrypted");
    assert_eq!(b.value("login").as_deref(), Some("reader"));
    assert!(shows(&b), "a password over http");
    assert!(!format!("{:?}", b.rows()).contains("test-only-password"));

    b.press("login");
    b.type_and_save("anna");
    b.type_and_save("");
    assert_eq!(login(), ("anna".into(), "test-only-password".into()));
    b.press("login");
    b.type_and_save("anna");
    b.type_and_save(" spaces stay ");
    assert_eq!(login(), ("anna".into(), " spaces stay ".into()));
    b.press("login");
    b.type_and_save("");
    assert_eq!(login(), (String::new(), String::new()));
    assert_eq!(b.value("login").as_deref(), Some("None"));
    assert!(!shows(&b));
    // One with a password alone keeps it past the empty name.
    b.press("login");
    b.type_and_save("anna");
    b.type_and_save("only this");
    store.update_catalogs(|catalogs| catalogs[0].username.clear()).unwrap();
    b.press("login");
    b.type_and_save("");
    b.type_and_save("");
    assert_eq!(login(), (String::new(), "only this".into()));
}

#[test]
fn remove_asks_first() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(dir.path(), [sample("home"), sample("other")]);
    let mut b = Bench::new(&store, PageId::Catalogs);
    b.press(row_for(CATALOG, "home"));
    b.press("remove");
    b.answer(false);
    assert_eq!(store.catalogs().len(), 2);
    b.press("remove");
    b.answer(true);
    assert_eq!(store.catalogs(), [sample("other")]);
    assert_eq!(b.frame.name(), "Catalogs", "back on the list");
}

/// What a server's answer says on *Test the connection*.
#[test]
fn the_connection_test_answers_on_its_row() {
    let html = || Http::Answer(200, "Content-Type: text/html\r\n".into(), b"<html>login</html>".to_vec());
    let refused = || Http::Answer(401, "WWW-Authenticate: Basic realm=\"catalog\"\r\n".into(), Vec::new());
    // chitanka.info calls its feed `text/html`: the body decides.
    let mislabelled = || Http::Answer(200, "Content-Type: text/html; charset=UTF-8\r\n".into(), feed());
    let answers: [(fn() -> Http, _, _); 4] = [
        (|| Http::Ok(feed()), "Works", ""),
        (mislabelled, "Works", ""),
        (refused, "", "Wrong username or password"),
        (html, "", "This address isn’t an OPDS catalog"),
    ];
    for (answer, value, sub) in answers {
        let dir = tempfile::tempdir().unwrap();
        let server = Server::answering(move |_| answer());
        let (mut b, _) = at_url(dir.path(), server.url("/opds"), true);
        b.press("test");
        assert_eq!(tested(&b).0, "Checking…");
        b.settle();
        assert_eq!(tested(&b), (value.into(), sub.into()));
    }
    // Nothing listens there: the server's fault, not the internet's.
    let dir = tempfile::tempdir().unwrap();
    let (mut b, _) = at_url(dir.path(), "http://127.0.0.1:1/opds".into(), true);
    b.press("test");
    b.settle();
    assert_eq!(tested(&b).1, "Couldn’t reach the server at this address.");

    let dir = tempfile::tempdir().unwrap();
    let server = Server::answering(|_| Http::Ok(feed()));
    let (mut b, _) = at_url(dir.path(), server.url("/opds"), false);
    b.press("test");
    b.settle();
    assert_eq!(tested(&b).1, "Wi-Fi is off. Turn it on and try again.");
    assert!(server.paths().is_empty(), "nothing was asked with Wi-Fi off");
}

/// A test asked before a save was of another catalog: its answer never shows.
#[test]
fn a_save_forgets_the_test_before_it() {
    let dir = tempfile::tempdir().unwrap();
    let gate = Arc::new(AtomicBool::new(false));
    let open = gate.clone();
    let server = Server::answering(move |_| {
        while !gate.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(5));
        }
        Http::Ok(feed())
    });
    let (mut b, _) = at_url(dir.path(), server.url("/opds"), true);
    b.press("test");
    assert!(!b.frame.can_auto_turn(), "its answer would be lost");
    b.press("name");
    b.type_and_save("Renamed");
    assert_eq!(tested(&b).0, "");
    open.store(true, Ordering::SeqCst);
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(5));
        b.settle();
    }
    assert_eq!(tested(&b), (String::new(), String::new()));
    // And one after it does show.
    b.press("test");
    b.settle();
    assert_eq!(tested(&b).0, "Works");
}

/// With as many as Verso keeps, none can be added, and search has the list.
#[test]
fn a_full_list_takes_no_more() {
    let dir = tempfile::tempdir().unwrap();
    let all = (0..MAX_CATALOGS).map(|i| Catalog { name: format!("Catalog {i}"), ..sample(&format!("cat-{i}")) });
    let store = store_with(dir.path(), all);
    let b = Bench::new(&store, PageId::Catalogs);
    let rows: Vec<_> = b.frame.list().rows().collect();
    assert_eq!(rows.len(), MAX_CATALOGS + 2);
    assert!(!rows[MAX_CATALOGS].enabled);
}

/// *Save books to* lists only library folders: the saved roots and
/// their subfolders with books, each checkable where chosen, and the
/// built-in default first. The subfolders come from Books' index
/// snapshot, never from the saved index: an empty saved index still
/// offers the snapshot's subfolder, and a snapshot-less screen (no
/// Books under Settings) offers the roots alone. Choosing saves
/// `catalog_folder` and pops.
#[test]
fn save_books_to_lists_only_library_folders() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("lib");
    let sub = root.join("Novels");
    let other = dir.path().join("elsewhere");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(sub.join("a.epub"), b"").unwrap();
    // A Kobo's store folder, under the library folder, is never offered.
    let kepub = root.join(".kobo/kepub");
    let _kobo = crate::platform::storage::override_store_books(&kepub);

    let store = Store::at(dir.path().join("data"));
    store.update_settings(|s| s.library_folders = Some(vec![root.clone()])).unwrap();
    let mut book = crate::library::selection_tests::book(0);
    book.path = sub.join("a.epub");
    let mut store_book = crate::library::selection_tests::book(1);
    store_book.path = kepub.join("2edaaf40");
    let snapshot = Arc::new(crate::library::LibraryIndex { books: vec![book, store_book], ..Default::default() });
    // The saved index stays empty: under the old disk read the subfolder
    // would vanish, so offering it proves the snapshot is the source.
    store.save_library(&crate::library::LibraryIndex::default()).unwrap();

    let t = Theme::for_dpi(300);
    let mut screen = CatalogFolderScreen::new(PageId::CatalogFolder, &t, SCREEN, store.clone(), Some(snapshot));
    draw(&mut screen, &t, SCREEN);
    assert_eq!(screen.offered_folders(), &[root.clone(), sub.clone()], "only library folders, roots first");
    assert!(!screen.offered_folders().contains(&other));

    // No Books under Settings: the roots alone, from the saved folders.
    let mut screen = CatalogFolderScreen::new(PageId::CatalogFolder, &t, SCREEN, store.clone(), None);
    draw(&mut screen, &t, SCREEN);
    assert_eq!(screen.offered_folders(), std::slice::from_ref(&root), "no snapshot, no subfolders");

    // Default first: choosing it clears the setting.
    store.update_settings(|s| s.catalog_folder = Some(sub.clone())).unwrap();
    let snapshot = Arc::new(crate::library::LibraryIndex {
        books: {
            let mut book = crate::library::selection_tests::book(0);
            book.path = sub.join("a.epub");
            vec![book]
        },
        ..Default::default()
    });
    let mut screen = CatalogFolderScreen::new(PageId::CatalogFolder, &t, SCREEN, store.clone(), Some(snapshot));
    draw(&mut screen, &t, SCREEN);
    let first = screen.row_rect(0);
    let (action, _) = tap(&mut screen, &t, SCREEN, first);
    assert!(matches!(action, Action::Pop));
    assert_eq!(store.settings().catalog_folder, None, "the built-in default");

    // A folder row saves it.
    let snapshot = Arc::new(crate::library::LibraryIndex {
        books: {
            let mut book = crate::library::selection_tests::book(0);
            book.path = sub.join("a.epub");
            vec![book]
        },
        ..Default::default()
    });
    let mut screen = CatalogFolderScreen::new(PageId::CatalogFolder, &t, SCREEN, store.clone(), Some(snapshot));
    draw(&mut screen, &t, SCREEN);
    let third = screen.row_rect(2);
    let (action, _) = tap(&mut screen, &t, SCREEN, third);
    assert!(matches!(action, Action::Pop));
    assert_eq!(store.settings().catalog_folder, Some(sub.clone()));
}
