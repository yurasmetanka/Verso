//! Search in a catalog.

use super::*;

const DESCRIPTION: &str = "application/opensearchdescription+xml";

fn description(template: &str) -> Vec<u8> {
    format!(
        r#"<OpenSearchDescription xmlns="http://a9.com/-/spec/opensearch/1.1/"><ShortName>S</ShortName><Description>d</Description><Url type="application/atom+xml" template="{template}"/></OpenSearchDescription>"#
    )
    .into_bytes()
}

/// A long list that is searched as `search` says.
fn searched(search: String) -> impl Fn(&Request) -> Http + Send + Sync + 'static {
    move |req| {
        Http::Ok(match req.path.as_str() {
            path if path.starts_with("/none") => feed("The server's words", ""),
            path if path.starts_with("/search/") => feed("The server's words", &books(0..2)),
            _ => feed("Root", &(search.clone() + &books(0..20))),
        })
    }
}

fn template() -> String {
    link("search", XML, "/search/{searchTerms}")
}

#[test]
fn a_search_is_a_page_with_its_words_and_back_returns_to_the_list() {
    let server = Server::answering(searched(template()));
    let mut test = Test::open(&server);
    test.swipe(Direction::Left);
    let list = test.names()[0].to_owned();
    let asked = server.paths().len();

    test.tap(test.page.search.rect());
    assert!(!test.page.allows_top_drawer());
    // A key goes to the keyboard, and nothing is looked for while typing.
    let keys = test.page.typing.as_ref().expect("the keyboard").keyboard.rect();
    let at = Point::new(keys.x + keys.w / 10, keys.y + keys.h / 2);
    test.touch(Gesture::Down(at));
    test.touch(Gesture::Tap(at));
    assert_ne!(test.page.typing.as_ref().unwrap().field.value(), "");
    assert_eq!(server.paths().len(), asked);
    test.event(|page, cx| page.on_text_input(&TextInput::Clear, cx));

    test.type_words(" dune  & more ");
    assert_eq!((test.count(), test.names()[0]), ("Loading…", list.as_str()));
    test.settle();
    assert_eq!(server.paths().last().map(String::as_str), Some("/search/dune%20%26%20more"));
    assert_eq!((test.title(), test.names().len()), ("“dune & more”", 2));
    // The results can be searched again, as their list can.
    assert!(test.page.search_level().is_some());
    test.row(0);
    test.back();
    assert_eq!(test.title(), "“dune & more”");
    test.back();
    assert_eq!((test.title(), test.names()[0]), ("Home", list.as_str()));
}

#[test]
fn the_keyboard_closes_without_asking() {
    let server = Server::answering(searched(template()));
    let mut test = Test::open(&server);
    let asked = server.paths().len();
    let open = |test: &mut Test| test.tap(test.page.search.rect());
    // Done without words, Back on a keyboard, and a tap on nothing.
    open(&mut test);
    test.type_words("  ");
    assert!(test.page.typing.is_none());
    open(&mut test);
    assert!(test.event(|page, cx| page.on_text_input(&TextInput::Dismiss, cx)).0);
    assert!(test.page.typing.is_none());
    open(&mut test);
    let title = Rect::new(test.t.sizes.margin_page, test.t.sizes.status_h + 10, 2, 2);
    test.tap(title);
    assert!(test.page.typing.is_none());
    assert_eq!((test.page.levels.len(), server.paths().len()), (1, asked));
}

/// The keyboard stops a list that is asked for again, so closing it asks once
/// more: the page is never left without a list.
#[test]
fn a_list_that_was_let_go_comes_back_when_the_keyboard_closes() {
    let server = Server::answering(searched(template()));
    let mut test = Test::open(&server);
    for close in [TextInput::Submit, TextInput::Dismiss] {
        (test.page.levels[0].feed, test.page.levels[0].rows) = (None, Vec::new());
        test.tap(test.page.search.rect());
        assert!(test.page.typing.is_some() && !test.page.is_loading());
        test.event(|page, cx| page.on_text_input(&close, cx));
        test.settle();
        assert_eq!(test.names().len(), 8, "after {close:?}");
    }
    // Back while a search looks returns to the list, not past it.
    (test.page.levels[0].feed, test.page.levels[0].rows) = (None, Vec::new());
    test.tap(test.page.search.rect());
    test.type_words("dune");
    assert!(matches!(test.back(), Action::None));
    test.settle();
    assert_eq!((test.title(), test.names().len()), ("Home", 8));
}

#[test]
fn a_catalog_that_cant_be_searched_has_no_search() {
    // None at all, and one Verso can't use.
    for search in [String::new(), link("search", XML, "/search?q={unknown}")] {
        let server = Server::answering(searched(search));
        let test = Test::open(&server);
        assert_eq!(test.page.search_level(), None);
        let page = SCREEN.w - 2 * test.t.sizes.margin_page;
        let back = test.page.frame.back_rect();
        assert!(back.w > page * 9 / 10, "Back takes the whole width: {back:?}");
    }
}

#[test]
fn a_catalog_says_how_it_is_searched_when_search_is_tapped() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // It doesn't answer the first time.
    let asked = Arc::new(AtomicUsize::new(0));
    for (template, opens) in [("/search/{searchTerms}", true), ("/search?q={unknown}", false)] {
        asked.store(0, Ordering::SeqCst);
        let (count, lists) = (asked.clone(), searched(link("search", DESCRIPTION, "/how")));
        let server = Server::answering(move |req| match req.path.as_str() {
            "/how" if count.fetch_add(1, Ordering::SeqCst) == 0 => Http::Status(500),
            "/how" => Http::Ok(description(template)),
            _ => lists(req),
        });
        let mut test = Test::open(&server);
        assert_eq!(asked.load(Ordering::SeqCst), 0);
        test.tap(test.page.search.rect());
        test.settle();
        assert!(
            test.toast.take().is_some_and(|toast| toast.starts_with("Couldn't fetch search")),
            "it says that it failed"
        );
        assert!(test.page.typing.is_none());
        test.tap(test.page.search.rect());
        assert_eq!(test.count(), "Loading…");
        test.settle();
        assert_eq!(test.page.typing.is_some(), opens);
        assert_eq!(test.page.search_level().is_some(), opens, "without a way to search it goes");
    }
}

#[test]
fn a_search_that_finds_nothing_is_a_page_too() {
    let server = Server::answering(searched(link("search", XML, "/none?q={searchTerms}")));
    let mut test = Test::open(&server);
    test.tap(test.page.search.rect());
    test.type_words("xyz");
    test.settle();
    assert_eq!((test.title(), test.names().len()), ("“xyz”", 0));
    assert!(test.page.top().found);
}
