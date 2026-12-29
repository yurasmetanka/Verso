//! Translate in the block: languages, paging, retries, the DeepL switch and
//! late replies.

use super::*;

/// The languages of the last request, from and into.
fn asked_between(server: &Server) -> (String, String) {
    let requests = server.requests.lock().unwrap();
    let last = requests.last().unwrap();
    (last.param("sl").unwrap(), last.param("tl").unwrap())
}

#[test]
fn translate_waits_for_a_language_and_translates_between_the_chosen_ones() {
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let (server, link) = (translator(), Arc::new(AtomicU64::new(2)));
    let hits = || server.requests.lock().unwrap().len();
    let between = |from: &str, into: &str| assert_eq!(asked_between(&server), (from.into(), into.into()));
    let mut text = TextRenderer::new();
    // First use: the choice is in the field, and nothing is sent until it's made.
    let mut lookup = translate_card("renard", &server, &link, None, &t, screen);
    draw_hints(&mut lookup, &t, screen, &mut text);
    let low = lookup.block;
    assert!(!lookup.busy() && lookup.foot.is_empty());
    submit(&mut lookup, "un renard", &t, screen);
    draw_hints(&mut lookup, &t, screen, &mut text);
    let rows = &lookup.list.as_ref().unwrap().rows;
    let first: Vec<_> = rows[..3].iter().map(|r| (r.label.as_str(), r.value.as_deref().unwrap_or(""))).collect();
    assert_eq!(first, [("English", ""), ("French", "This book"), ("Afrikaans", "")]);
    // One Norwegian: no Nynorsk, and Bokmål isn't another.
    let norwegian: Vec<_> = rows.iter().map(|r| r.label.as_str()).filter(|l| l.starts_with("Norwegian")).collect();
    assert_eq!(norwegian, ["Norwegian"]);
    let bokmal = Languages::for_test(Some("nb"), None);
    assert_eq!(translate::sources(&bokmal, Some("no"))[..3], [None, Some("no"), Some("af")]);
    assert_eq!(hits(), 0);
    lookup.place(&t);
    let p = lookup.list.as_ref().unwrap().row_rect(0).center();
    assert!(matches!(tap(&mut lookup, p, &t, screen), Some(LookupEvent::Target("en"))));
    answered(&mut lookup, &t, screen);
    draw_hints(&mut lookup, &t, screen, &mut text);
    assert_eq!((hits(), lookup.block), (1, low));
    between("auto", "en");
    assert_eq!((online_text(&lookup, &t).as_str(), lookup.foot.note()), ("un renard in en.", "Google"));
    assert_eq!(lookup.foot.label(Act::Source), Some("Auto (French)"));
    // Another source is only this lookup's; another target is every book's.
    tap_foot(&mut lookup, Act::Source, &t, screen);
    let rows = choices(&lookup);
    let first = [("Detect automatically", "", true), ("French", "This book", false), ("Afrikaans", "", false)];
    assert_eq!(rows[..3], first.map(|(title, sub, on)| choice(title, sub, on)));
    assert!(tap_choice(&mut lookup, 1, &t, screen).is_none());
    settle(&mut lookup, &t, &mut text);
    assert_eq!(lookup.foot.label(Act::Source), Some("French"));
    answered(&mut lookup, &t, screen);
    between("fr", "en");
    assert!(matches!(pick(&mut lookup, Act::Target, 2, &t, screen), Some(LookupEvent::Target("af"))));
    answered(&mut lookup, &t, screen);
    between("fr", "af");
    assert!(pick(&mut lookup, Act::Target, 0, &t, screen).is_none(), "the one in use");
    assert_eq!(hits(), 3);
    // Into the language picked by hand: nothing is sent, another is one tap away.
    assert!(matches!(pick(&mut lookup, Act::Target, 2, &t, screen), Some(LookupEvent::Target("fr"))));
    draw_hints(&mut lookup, &t, screen, &mut text);
    assert!(online_text(&lookup, &t).starts_with("Both languages are the same"));
    assert_eq!(lookup.foot.acts(), [Act::Language, Act::Source, Act::Target]);
    assert!(!lookup.busy());
    assert_eq!(hits(), 3);
    // Detected, it's known only from the reply.
    pick(&mut lookup, Act::Source, 0, &t, screen);
    answered(&mut lookup, &t, screen);
    draw_hints(&mut lookup, &t, screen, &mut text);
    between("auto", "fr");
    assert!(online_text(&lookup, &t).starts_with("Already in this language: French\n"));
    tap_foot(&mut lookup, Act::Language, &t, screen);
    assert_eq!(choices(&lookup)[..2], [choice("French", "This book", true), choice("English", "", false)]);
    tap_choice(&mut lookup, 1, &t, screen);
    answered(&mut lookup, &t, screen);
    between("auto", "en");
    // The words edited earlier weren't translated into this language yet.
    let sent = hits();
    let back = lookup.back.rect().center();
    tap(&mut lookup, back, &t, screen);
    answered(&mut lookup, &t, screen);
    assert_eq!((hits(), online_text(&lookup, &t).as_str()), (sent + 1, "renard in en."));
    submit(&mut lookup, "chat", &t, screen);
    answered(&mut lookup, &t, screen);
    pick(&mut lookup, Act::Target, 2, &t, screen);
    answered(&mut lookup, &t, screen);
    tap(&mut lookup, back, &t, screen);
    answered(&mut lookup, &t, screen);
    assert_eq!(online_text(&lookup, &t), "renard in af.");
}

/// The one in use, the reader's own, English and the book's come before the
/// rest, each once.
#[test]
fn the_readers_own_languages_come_first() {
    let own = vec!["uk", "sv"];
    let languages = Languages { own, ..Languages::for_test(Some("fr"), Some("sv")) };
    assert_eq!(super::super::translate::targets(&languages)[..5], ["sv", "uk", "en", "fr", "af"]);
}

#[test]
fn translate_pages_long_answers_and_retries_errors() {
    let (server, link) = (translator(), Arc::new(AtomicU64::new(2)));
    let hits = || server.requests.lock().unwrap().len();
    for (w, h, dpi) in [(1272, 1696, 300), (800, 600, 167)] {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let mut text = TextRenderer::new();
        // Over 4,000 characters, nothing is sent and there's nothing to retry.
        let sent = hits();
        let passage = "x".repeat(crate::online::translate::TEXT_LIMIT + 1);
        let mut lookup = translate_card(&passage, &server, &link, Some("de"), &t, screen);
        draw_hints(&mut lookup, &t, screen, &mut text);
        assert!(!lookup.busy() && !lookup.foot.acts().contains(&Act::Retry));
        assert_eq!(online_text(&lookup, &t), "Too long to translate\nSelect up to 4,000 characters at a time.");
        // A long answer is laid out while idle, paragraph by paragraph.
        let mut lookup = translate_card("long", &server, &link, Some("de"), &t, screen);
        answered(&mut lookup, &t, screen);
        draw_hints(&mut lookup, &t, screen, &mut text);
        assert_eq!(online_text(&lookup, &t).lines().count(), 6);
        while lookup.paginating() {
            lookup.on_idle(&mut text);
        }
        assert!(lookup.paged && lookup.pager.pages > 2 && !lookup.busy());
        assert_eq!(hits(), sent + 1);
        let retry = |lookup: &mut Lookup, act| {
            tap_foot(lookup, act, &t, screen);
            answered(lookup, &t, screen);
        };
        let mut sent = hits();
        for (query, error) in [("busy", "Google Translate is busy\n"), ("slow", "Google Translate took too long")] {
            submit(&mut lookup, query, &t, screen);
            answered(&mut lookup, &t, screen);
            assert!(online_text(&lookup, &t).starts_with(error), "{query}");
            retry(&mut lookup, Act::Retry);
            assert!(online_text(&lookup, &t).starts_with(&format!("{query} in de.")));
            settle(&mut lookup, &t, &mut text);
            assert_eq!(lookup.foot.acts(), [Act::Source, Act::Target]);
            sent += 2;
            assert_eq!(hits(), sent);
        }
        for (state, error, act) in [(0, "Wi-Fi is off", Act::WifiOn), (1, "Wi-Fi is still connecting\n", Act::Retry)] {
            link.store(state, Ordering::Relaxed);
            submit(&mut lookup, error, &t, screen);
            answered(&mut lookup, &t, screen);
            assert!(online_text(&lookup, &t).starts_with(error));
            assert_eq!(hits(), sent);
            link.store(2, Ordering::Relaxed);
            retry(&mut lookup, act);
            sent += 1;
            assert_eq!(hits(), sent);
        }
    }
}

#[test]
fn the_service_switches_in_the_block_once_a_deepl_key_is_saved() {
    let t = Theme::for_dpi(300);
    let (server, link) = (translator(), Arc::new(AtomicU64::new(2)));
    // Without a key there is nothing to switch to.
    for (screen, key) in [(Rect::new(0, 0, 1272, 1696), None), (Rect::new(0, 0, 1696, 1272), Some("k:fx"))] {
        let mut lookup = translate_card("renard", &server, &link, Some("en"), &t, screen);
        lookup.tabs.set_languages(Languages {
            deepl_api_key: key.map(Into::into),
            ..Languages::for_test(Some("fr"), Some("en"))
        });
        answered(&mut lookup, &t, screen);
        draw_hints(&mut lookup, &t, screen, &mut TextRenderer::new());
        assert_eq!(lookup.foot.rect(Act::Service).is_some(), key.is_some());
        if key.is_none() {
            continue;
        }
        tap_foot(&mut lookup, Act::Service, &t, screen);
        let rows = choices(&lookup);
        assert_eq!(
            rows.iter().map(|r| (r.0.as_str(), r.2)).collect::<Vec<_>>(),
            [("Google Translate", true), ("DeepL Free", false)]
        );
        // Chosen, it translates again at once and is saved for every book.
        let event = tap_choice(&mut lookup, 1, &t, screen);
        assert!(matches!(event, Some(LookupEvent::Provider(Provider::DeepL))));
        answered(&mut lookup, &t, screen);
        assert_eq!(online_text(&lookup, &t), "renard in EN-US by DeepL.");
        assert!(server.requests.lock().unwrap().last().unwrap().path.starts_with("/deepl/free"));
        // So does one saved in Settings, opened over the lookup.
        assert!(!lookup.set_service(Provider::DeepL, Some("k:fx".into())), "it has them");
        assert!(lookup.set_service(Provider::Google, Some("k:fx".into())));
        answered(&mut lookup, &t, screen);
        assert_eq!(online_text(&lookup, &t), "renard in en.");
        assert!(lookup.set_service(Provider::DeepL, Some("k:fx".into())));
        answered(&mut lookup, &t, screen);
        // Its row says beforehand when Google answers instead.
        lookup.tabs.set_target("hy");
        tap_foot(&mut lookup, Act::Service, &t, screen);
        assert_eq!(choices(&lookup)[1].1, "Google answers. DeepL doesn’t translate into: Armenian");
    }
}

#[test]
fn paragraphs_are_translated_apart_but_edited_as_one_line() {
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let (server, link) = (translator(), Arc::new(AtomicU64::new(2)));
    let mut lookup = translate_card("Un renard.\nUn chat.", &server, &link, Some("de"), &t, screen);
    answered(&mut lookup, &t, screen);
    assert_eq!(server.requests.lock().unwrap()[0].param("q").as_deref(), Some("Un renard.\nUn chat."));
    cx(&t, screen, |_| lookup.start_editing());
    assert_eq!(lookup.typed.value(), "Un renard. Un chat.");
    lookup.stop_typing();
    // In a book of unknown language no source is the book's.
    let source = Some("fr");
    lookup.tabs.set_languages(Languages { source, ..Languages::for_test(None, Some("de")) });
    lookup.choose_source();
    assert_eq!(choices(&lookup)[0], choice("Detect automatically", "", false));
    assert!(choices(&lookup).iter().all(|row| row.1.is_empty()));
    lookup.choices = None;
    // Submitted as it is, it's the same passage.
    cx(&t, screen, |cx| {
        lookup.start_editing();
        lookup.on_text_input(&TextInput::Submit, cx);
    });
    assert_eq!((depth(&lookup), lookup.tabs.waiting()), (0, false));
    submit(&mut lookup, "chat", &t, screen);
    let back = lookup.back.rect().center();
    tap(&mut lookup, back, &t, screen);
    assert_eq!(content::one_line(&lookup.query), "Un renard. Un chat.");
}

#[test]
fn a_late_translation_never_replaces_newer_words_or_languages() {
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let (server, link) = (translator(), Arc::new(AtomicU64::new(2)));
    let arrived = |count| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while server.requests.lock().unwrap().len() < count {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        // It's in the lookup's mailbox, or about to be.
        std::thread::sleep(Duration::from_millis(50));
    };
    let shows = |lookup: &mut Lookup, text: &str| {
        answered(lookup, &t, screen);
        assert_eq!(online_text(lookup, &t), text);
    };
    let mut lookup = translate_card("renard", &server, &link, Some("de"), &t, screen);
    arrived(1);
    submit(&mut lookup, "chat", &t, screen);
    arrived(2);
    pick(&mut lookup, Act::Target, 1, &t, screen);
    shows(&mut lookup, "chat in en.");
    // Back asks: the first reply never counted.
    let back = lookup.back.rect().center();
    tap(&mut lookup, back, &t, screen);
    arrived(4);
    // Nor does the one for a source changed meanwhile.
    pick(&mut lookup, Act::Source, 1, &t, screen);
    assert!(lookup.tabs.waiting());
    shows(&mut lookup, "renard in en.");
    assert_eq!(asked_between(&server).0, "fr");
}
