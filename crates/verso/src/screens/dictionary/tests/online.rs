//! Wikipedia in the block: asking once per word, matches, misses, errors
//! and late replies.

use super::*;

#[test]
fn tabs_ask_when_first_shown_and_once_per_word() {
    let (root, store) = fixture();
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let server = online();
    let service = Service::for_test(&server.base, Duration::from_secs(5), Box::new(|| Ok(Link::Connected)));
    let tabs = |tab, translate| Tabs::new(tab, &service, Waker::new(|| {}), Languages::for_test(None, translate));
    let hits = || server.requests.lock().unwrap().len();
    let go = |lookup: &mut Lookup, tab| {
        let p = lookup.tab_point(tab);
        tap(lookup, p, &t, screen);
        assert_eq!(lookup.tabs.current(), tab);
        answered(lookup, &t, screen);
    };
    let mut lookup = opened("boxes", &worker, &t, screen, None, tabs(Tab::Dictionary, Some("de")));
    wait(&mut lookup, &t, screen);
    let mut text = TextRenderer::new();
    draw_hints(&mut lookup, &t, screen, &mut text);
    let swipe = Gesture::Swipe { dir: Direction::Left, from: screen.center(), to: screen.center() };
    cx(&t, screen, |cx| lookup.on_gesture(&swipe, cx));
    draw_hints(&mut lookup, &t, screen, &mut text);
    assert_eq!((lookup.pager.page, hits()), (1, 0), "Dictionary stays offline");
    let (low, request) = (lookup.block, lookup.request);
    // Wikipedia asks, and is taller; Dictionary comes back as it was.
    go(&mut lookup, Tab::Wikipedia);
    assert_eq!(hits(), 1);
    assert_eq!(online_text(&lookup, &t), "First match\nSecond match");
    lookup.place(&t);
    assert!(lookup.block.h > low.h && lookup.tools.iter().all(|tile| tile.rect().is_empty()));
    draw_hints(&mut lookup, &t, screen, &mut text);
    go(&mut lookup, Tab::Dictionary);
    draw_hints(&mut lookup, &t, screen, &mut text);
    assert_eq!((lookup.block, lookup.request, lookup.pager.page), (low, request, 1));
    go(&mut lookup, Tab::Translate);
    assert_eq!((lookup.block, hits()), (low, 2));
    assert!(online_text(&lookup, &t).starts_with("Übersetzung"));
    // Seen before: no request.
    go(&mut lookup, Tab::Wikipedia);
    go(&mut lookup, Tab::Translate);
    go(&mut lookup, Tab::Wikipedia);
    assert_eq!(hits(), 2);
    // An edited query is a step, asked only on the tab shown.
    cx(&t, screen, |cx| {
        lookup.start_editing();
        lookup.on_text_input(&TextInput::Clear, cx);
        lookup.on_text_input(&TextInput::Insert("fox".into()), cx);
        lookup.on_text_input(&TextInput::Submit, cx);
    });
    answered(&mut lookup, &t, screen);
    assert_eq!((depth(&lookup), hits(), lookup.tabs.current()), (1, 3, Tab::Wikipedia));
    assert!(!lookup.asked && lookup.request == request, "the dictionaries weren't asked");
    assert_eq!(server.requests.lock().unwrap()[2].param("srsearch").as_deref(), Some("fox"));
    lookup.place(&t);
    go(&mut lookup, Tab::Dictionary);
    wait(&mut lookup, &t, screen);
    assert_eq!(lookup.state, State::NoResult);
    // ← returns to the tab the word was on, without asking again.
    lookup.place(&t);
    let back = lookup.back.rect().center();
    tap(&mut lookup, back, &t, screen);
    assert_eq!((lookup.tabs.current(), lookup.query.as_str()), (Tab::Wikipedia, "boxes"));
    assert!(!lookup.tabs.waiting() && !online_text(&lookup, &t).is_empty());
    go(&mut lookup, Tab::Dictionary);
    wait(&mut lookup, &t, screen);
    draw_hints(&mut lookup, &t, screen, &mut text);
    assert_eq!(lookup.pager.page, 1);
    assert_eq!(hits(), 3);
    // Opened on Wikipedia, the dictionaries wait. Without a language chosen,
    // Translate asks for one and sends nothing.
    let mut lookup = opened("boxes", &worker, &t, screen, None, tabs(Tab::Wikipedia, None));
    assert!(!lookup.asked);
    answered(&mut lookup, &t, screen);
    go(&mut lookup, Tab::Translate);
    draw_hints(&mut lookup, &t, screen, &mut text);
    assert_eq!(lookup.list.as_ref().unwrap().rows[0].label, "English");
    assert_eq!(hits(), 4);
    go(&mut lookup, Tab::Dictionary);
    wait(&mut lookup, &t, screen);
    assert_eq!(lookup.matches.len(), 13);
    // Left before its answer, a request is cancelled (it holds Wi-Fi too)
    // and asked again if its tab shows again.
    let mut lookup = opened("fox", &worker, &t, screen, None, tabs(Tab::Dictionary, None));
    let p = lookup.tab_point(Tab::Wikipedia);
    tap(&mut lookup, p, &t, screen);
    assert!(lookup.tabs.wikipedia().waiting());
    let p = lookup.tab_point(Tab::Dictionary);
    tap(&mut lookup, p, &t, screen);
    assert!(lookup.tabs.wikipedia().is_unasked());
    worker.flush().unwrap();
    drop(lookup);
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn wikipedia_opens_a_clear_match_and_switches_matches_and_languages() {
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let (server, connected) = (wikipedias(), Arc::new(AtomicU64::new(2)));
    let hits = || server.requests.lock().unwrap().len();
    let mut text = TextRenderer::new();
    let mut lookup = wikipedia_card("usa", &server, &connected, &t, screen);
    answered(&mut lookup, &t, screen);
    let ends = |lookup: &Lookup, language: &str, code: &str, title: &str| {
        let end = format!("\nhttps://{code}.wikipedia.org/wiki/{title}\nWikipedia · {language} · CC BY-SA 4.0");
        online_text(lookup, &t).ends_with(&end)
    };
    assert!(online_text(&lookup, &t).starts_with("Redirected from “USA”\nAbout United States."));
    assert!(ends(&lookup, "English", "en", "United_States"));
    assert_eq!((lookup.tabs.wikipedia().title(), lookup.has_pencil()), (Some("United States"), false));
    // Headings keep with their text, and the rest is laid out while idle.
    let kept = lookup
        .tabs
        .content(&t, L10n::default())
        .iter()
        .filter(|b| matches!(b, StyledBlock::Paragraph(p) if p.keep))
        .count();
    assert_eq!(kept, 3, "two headings, and the address with the license");
    draw_hints(&mut lookup, &t, screen, &mut text);
    assert!(lookup.pager.incomplete && lookup.paginating());
    while lookup.paginating() {
        lookup.on_idle(&mut text);
    }
    assert!(lookup.pager.pages > 2 && !lookup.busy());
    // The article's words can't be looked up.
    let body = lookup.body;
    tap(&mut lookup, crate::geom::Point::new(body.x + t.mm(3.0), body.y + t.mm(2.0)), &t, screen);
    draw_hints(&mut lookup, &t, screen, &mut text);
    assert_eq!((depth(&lookup), hits()), (0, 2));
    // Another match opens on its first page; one seen before isn't asked for again.
    let swipe = Gesture::Swipe { dir: Direction::Left, from: screen.center(), to: screen.center() };
    cx(&t, screen, |cx| lookup.on_gesture(&swipe, cx));
    let other = |lookup: &mut Lookup, row: usize| {
        tap_foot(lookup, Act::Matches, &t, screen);
        let shown = choices(lookup);
        tap_choice(lookup, row, &t, screen);
        assert!(lookup.choices.is_none());
        answered(lookup, &t, screen);
        draw_hints(lookup, &t, screen, &mut TextRenderer::new());
        shown
    };
    let rows = other(&mut lookup, 2);
    let on = |rows: &[(String, String, bool)]| rows.iter().position(|row| row.2);
    assert_eq!(rows.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(), ["United States", "Gone", "USA Today"]);
    assert_eq!(on(&rows), Some(0));
    assert_eq!((hits(), lookup.pager.page), (3, 0));
    assert!(ends(&lookup, "English", "en", "USA_Today") && !online_text(&lookup, &t).contains("Redirected"));
    assert_eq!(on(&other(&mut lookup, 0)), Some(2));
    assert!(hits() == 3 && ends(&lookup, "English", "en", "United_States"));
    // Nothing to retry for an article that's gone; the others are still there.
    other(&mut lookup, 1);
    assert!(online_text(&lookup, &t).starts_with("No article found"));
    assert_eq!(lookup.foot.acts(), [Act::Edition, Act::Matches]);
    other(&mut lookup, 0);
    // Another language looks the words up again and is the lookup's from now on.
    submit(&mut lookup, "mercury", &t, screen);
    answered(&mut lookup, &t, screen);
    let before = hits();
    tap_foot(&mut lookup, Act::Edition, &t, screen);
    let rows = choices(&lookup);
    assert_eq!(
        rows[..3],
        [choice("French", "This book", false), choice("English", "", true), choice("Afrikaans", "", false)]
    );
    let event = tap_choice(&mut lookup, 0, &t, screen);
    assert!(matches!(event, Some(LookupEvent::Edition(e)) if e.code() == "fr"));
    answered(&mut lookup, &t, screen);
    assert_eq!(hits(), before + 1);
    assert!(server.requests.lock().unwrap().last().unwrap().path.starts_with("/fr/"));
    // The chain's earlier article was English.
    lookup.go_back();
    answered(&mut lookup, &t, screen);
    assert!(ends(&lookup, "French", "fr", "United_States"));
}

#[test]
fn wikipedia_lists_matches_and_reports_misses_and_errors() {
    let (server, link) = (wikipedias(), Arc::new(AtomicU64::new(0)));
    let hits = || server.requests.lock().unwrap().len();
    for (w, h, dpi) in [(1272, 1696, 300), (800, 600, 167)] {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let sent = hits();
        let shows = |lookup: &mut Lookup| {
            answered(lookup, &t, screen);
            draw_hints(lookup, &t, screen, &mut TextRenderer::new());
            assert!(!lookup.busy() && lookup.layout_error.is_none());
        };
        link.store(0, Ordering::Relaxed);
        let mut lookup = wikipedia_card("mercury", &server, &link, &t, screen);
        shows(&mut lookup);
        // One button that helps, in a low block.
        let low = lookup.block.h;
        assert!(online_text(&lookup, &t).starts_with("Wi-Fi is off"));
        assert_eq!(lookup.foot.acts(), [Act::WifiOn]);
        link.store(1, Ordering::Relaxed);
        tap_foot(&mut lookup, Act::WifiOn, &t, screen);
        shows(&mut lookup);
        assert!(online_text(&lookup, &t).starts_with("Wi-Fi is still connecting"));
        assert_eq!(lookup.foot.acts(), [Act::Retry]);
        tap_foot(&mut lookup, Act::Retry, &t, screen);
        shows(&mut lookup);
        assert_eq!(hits(), sent, "nothing is sent without Wi-Fi");
        link.store(2, Ordering::Relaxed);
        // Submitting the same words is a retry too.
        submit(&mut lookup, "mercury", &t, screen);
        shows(&mut lookup);
        assert_eq!((hits(), depth(&lookup)), (sent + 1, 0));
        assert!(lookup.block.h > low && lookup.foot.acts() == [Act::Edition]);
        let list = lookup.list.as_ref().unwrap();
        let per_page = list.paging().range(0).len();
        assert!(per_page >= 2 && lookup.paged && lookup.body.contains_rect(&list.row_rect(per_page - 1)));
        // The list keeps its page while another tab shows.
        let swipe = Gesture::Swipe { dir: Direction::Left, from: screen.center(), to: screen.center() };
        cx(&t, screen, |cx| lookup.on_gesture(&swipe, cx));
        for tab in [Tab::Translate, Tab::Wikipedia] {
            let p = lookup.tab_point(tab);
            tap(&mut lookup, p, &t, screen);
            draw_hints(&mut lookup, &t, screen, &mut TextRenderer::new());
        }
        assert_eq!(lookup.pager.page, 1);
        lookup.place(&t);
        let p = lookup.list.as_ref().unwrap().row_rect(0).center();
        tap(&mut lookup, p, &t, screen);
        answered(&mut lookup, &t, screen);
        draw_hints(&mut lookup, &t, screen, &mut TextRenderer::new());
        assert!(online_text(&lookup, &t).starts_with(&format!("About Mercury ({per_page})")));
        assert_eq!((hits(), lookup.pager.page), (sent + 2, 0));
        // Back from it to the matches.
        tap_foot(&mut lookup, Act::Matches, &t, screen);
        assert!(choices(&lookup)[per_page].2);
        while lookup.choices.as_ref().unwrap().1.row_rect(0).is_none() {
            assert!(lookup.on_key(crate::platform::KeyAction::PagePrev, &t));
        }
        tap_choice(&mut lookup, 0, &t, screen);
        answered(&mut lookup, &t, screen);
        assert!(online_text(&lookup, &t).starts_with("About Mercury (0)"));
        // Nothing found: the words can be changed, or the language.
        submit(&mut lookup, "nothing", &t, screen);
        shows(&mut lookup);
        assert!(online_text(&lookup, &t).starts_with("No article found"));
        assert!(lookup.has_pencil() && lookup.block.h == low && lookup.foot.acts() == [Act::Edition]);
    }
}

/// The page behind the block moves with its height, so that changes once: for
/// the answer, not while it is waited for.
#[test]
fn the_block_keeps_its_height_until_wikipedia_answers() {
    use placing::Size::{self, Brief, Low, Tall};
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let (server, link) = (wikipedias(), Arc::new(AtomicU64::new(2)));
    let size = |lookup: &mut Lookup| -> Size {
        lookup.place(&t);
        lookup.size
    };
    let mut lookup = wikipedia_card("nothing", &server, &link, &t, screen);
    assert!(lookup.tabs.waiting());
    assert_eq!(size(&mut lookup), Low, "as the dictionaries have it");
    for (query, was, then) in [("usa", Brief, Tall), ("nothing", Tall, Brief), ("mercury", Brief, Tall)] {
        answered(&mut lookup, &t, screen);
        assert_eq!(size(&mut lookup), was);
        submit(&mut lookup, query, &t, screen);
        assert!(lookup.tabs.waiting());
        assert_eq!(size(&mut lookup), was, "{query} is asked");
        answered(&mut lookup, &t, screen);
        assert_eq!(size(&mut lookup), then, "{query}");
    }
    // The reader can still change it meanwhile, and that counts for the answer.
    submit(&mut lookup, "usa", &t, screen);
    lookup.place(&t);
    let line = lookup.pull_reach(&t).unwrap().center();
    tap(&mut lookup, line, &t, screen);
    assert!(lookup.tabs.waiting());
    assert_eq!(size(&mut lookup), Low);
    answered(&mut lookup, &t, screen);
    assert_eq!(size(&mut lookup), Low);
    // One left pulled up opens so on Wikipedia too, but not in landscape.
    for (screen, opens) in [(screen, Tall), (Rect::new(0, 0, 1696, 1272), Low)] {
        let lookup = wikipedia_card("usa", &server, &link, &t, screen).pulled_up(true, &t);
        assert_eq!(lookup.size, opens);
    }
}

#[test]
fn a_late_wikipedia_reply_never_replaces_newer_words_or_languages() {
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let (server, link) = (wikipedias(), Arc::new(AtomicU64::new(2)));
    let searched = || {
        let requests = server.requests.lock().unwrap();
        requests.iter().filter(|r| r.param("srsearch").is_some()).count()
    };
    let arrived = |count| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while searched() < count {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        // It's in the lookup's mailbox, or about to be.
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut lookup = wikipedia_card("usa", &server, &link, &t, screen);
    arrived(1);
    submit(&mut lookup, "mercury", &t, screen);
    arrived(2);
    answered(&mut lookup, &t, screen);
    assert!(online_text(&lookup, &t).starts_with("Mercury (0)\n"), "the list, not the article");
    // Back asks again: the first reply never counted.
    lookup.go_back();
    arrived(3);
    tap_foot(&mut lookup, Act::Edition, &t, screen);
    tap_choice(&mut lookup, 0, &t, screen);
    answered(&mut lookup, &t, screen);
    assert!(online_text(&lookup, &t).ends_with("Wikipedia · French · CC BY-SA 4.0"));
}

#[test]
fn a_long_error_gets_the_usual_height_and_leaves_the_dictionaries_theirs() {
    let (t, screen) = (Theme::for_dpi(167), Rect::new(0, 0, 600, 800));
    let error = r#"{"error":{"code":"internal_api_error_Wikimedia\\RequestTimeout\\RequestTimeoutException"}}"#;
    let server = Server::answering(move |_| Http::Ok(error.into()));
    let mut lookup = wikipedia_card("usa", &server, &Arc::new(AtomicU64::new(2)), &t, screen);
    answered(&mut lookup, &t, screen);
    draw_hints(&mut lookup, &t, screen, &mut TextRenderer::new());
    assert!(lookup.grew && !lookup.is_tall() && !lookup.tall && !lookup.paged);
}
