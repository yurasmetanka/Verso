//! Search: what is found and in which order, by today's names, the names
//! settings had before and English ones, and results that work where they are.
use super::super::model::End;
use super::super::search::{Entry, find, index};
use super::*;
use crate::platform::TextInput;
use crate::screens::SEARCH_DEBOUNCE;

const SCREEN: Rect = Rect { x: 0, y: 0, w: 1236, h: 1648 };

fn entries(store: &Store) -> Vec<Entry> {
    index(&Theme::for_dpi(300), SCREEN, &env(store))
}

/// What `query` finds, as (page, row).
fn found(index: &[Entry], query: &str) -> Vec<(PageId, Option<RowId>)> {
    find(index, query).into_iter().map(|i| (index[i].page, index[i].row)).collect()
}

fn names<'a>(index: &'a [Entry], query: &str) -> Vec<&'a str> {
    find(index, query).into_iter().map(|i| index[i].name.as_str()).collect()
}

/// Every page and every named row is found by its own name, with every row kind
/// among them. Developer mode, page buttons, a motion sensor and DeepL without a
/// key show the most rows.
#[test]
fn every_page_and_row_is_found_by_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir).with_page_buttons(true).with_accelerometer(true).with_page_animation(true);
    store.update_settings(|s| (s.developer, s.translate_provider) = (true, TranslateProvider::DeepL)).unwrap();
    let index = entries(&store);
    let l10n = L10n::default();
    let mut kinds = Vec::new();
    for id in PageId::ALL {
        for name in [id.title(l10n), id.row_name(l10n)] {
            assert!(found(&index, &name).contains(&(id, None)), "{id:?} {name}");
        }
        for row in id.sections(&Theme::for_dpi(300), SCREEN, &env(&store)).iter().flat_map(|s| &s.rows) {
            kinds.push(std::mem::discriminant(&row.kind));
            let Some(name) = row.search_name().filter(|_| row.opens.is_none()) else { continue };
            // A panel's only row is found as the panel.
            let row = index.iter().any(|e| (e.page, e.row) == (id, Some(row.id))).then_some(row.id);
            assert!(row.is_some() || id.shape() == Shape::Panel, "{id:?} {name:?}");
            assert!(found(&index, name).contains(&(id, row)), "{id:?} {name:?}");
        }
    }
    let rows = [
        Kind::Choice { options: vec![], selected: None },
        Kind::Switch { on: false },
        Kind::Stepper { value: String::new(), less: false, more: false },
        Kind::Button,
        Kind::Link { value: None, sub: None },
        Kind::Custom,
    ];
    for kind in &rows {
        assert!(kinds.contains(&std::mem::discriminant(kind)), "a row of every kind");
    }
}

/// The words of the settings before the five tabs, and others for the same
/// things, still find them. "wifi", "Wi-Fi" and "wí fi" are the same, and the
/// middle of a word nothing.
#[test]
fn old_names_and_other_words_find_the_new_places() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir).with_page_animation(true).with_accelerometer(true);
    let index = entries(&store);
    use PageId::*;
    for (query, page) in [
        ("full refresh", Refresh),
        ("ghosting", Refresh),
        ("tap zones", TapZones),
        ("left-handed", Hand),
        ("top drawer", TopDrawer),
        ("drawer", TopDrawer),
        ("quick settings", TopDrawer),
        ("prelayout", Prelayout),
        ("progress bars", Covers),
        ("keyboard layouts", KeyboardLayouts),
        ("danish", KeyboardLayouts),
        ("appearance", InterfaceFont),
        ("add folder", LibraryFolders),
        ("full refresh of book pages", Refresh),
        ("interface font", InterfaceFont),
        ("typeface", InterfaceFont),
        ("dictionaries & translation", Lookup),
        ("library folders", LibraryFolders),
        ("night", DarkMode),
        ("orientation", Rotation),
        ("screensaver", SleepShow),
        ("sleep screen", SleepCover),
        ("sleep screen", SleepPictures),
        ("sleep", SleepLine),
        ("screensaver", SleepLine),
        ("progress", SleepLine),
        ("time left", SleepLine),
        ("minutes", SleepLine),
        ("percent", SleepLine),
        ("pages", SleepLine),
        ("txt", Library),
        ("sync options", SyncWhen),
        ("server settings", ServerSettings),
        ("updates & downloads", Updates),
        ("landscape", PageLayout),
        ("bars", PageLayout),
        // The names on their tiles, and the ones before those.
        ("fit one more line", PageLayout),
        ("extend text", PageLayout),
        ("keep from the book", Text),
        ("a server", ServerSettings),
        ("find books by", SyncMatch),
        ("text shaping", Shaping),
    ] {
        let hits = found(&index, query);
        assert!(hits.iter().any(|(id, _)| *id == page), "{query}: {hits:?}");
    }
    for (query, row) in [
        ("terminal", (Advanced, "ssh")),
        ("import", (Sync, "import_koreader")),
        ("bookmark", (Highlights, "corner")),
        ("daily goal", (Home, "daily_goal")),
        ("confirm exit", (General, "confirm_exit")),
        ("quit", (General, "exit")),
        ("require code", (Transfer, "transfer_code")),
        ("create problem report", (Help, "report")),
        ("send my position", (SyncWhen, "send")),
    ] {
        let hits = found(&index, query);
        assert!(hits.contains(&(row.0, Some(row.1))), "{query}: {hits:?}");
    }
    let text = ["text", "weight", "line spacing", "contrast", "alignment", "paragraphs", "hyphenation", "book styles"];
    for query in text {
        assert_eq!(names(&index, query)[0], "Text", "{query}");
    }
    for query in ["margins", "page layout", "header", "footer", "progress line", "two pages"] {
        assert_eq!(found(&index, query)[0], (PageLayout, None), "{query}");
    }
    let wifi = names(&index, "wifi");
    assert!(wifi.contains(&"Wi-Fi") && wifi.contains(&"Wi-Fi transfer"), "{wifi:?}");
    for query in ["Wi-Fi", "wí fi", "WIFI"] {
        assert_eq!(names(&index, query), wifi, "{query}");
    }
    assert!(names(&index, "ifi").is_empty() && names(&index, "").is_empty());
}

/// Exit leaves from the results too, and has no arrow: nothing opens.
#[test]
fn exit_is_done_among_the_results() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::searching(&store(&dir), "quit");
    assert!(b.frame.list().rows().any(|row| row.id == Some("exit") && row.end == End::Nothing));
    assert!(matches!(b.press("exit"), Action::Exit));
}

/// A page opened from outside Settings has Back to where it was, also after the
/// screen turned, until the reader goes elsewhere in Settings.
#[test]
fn a_page_from_outside_goes_back_there_until_the_reader_goes_elsewhere() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::About);
    // Folders too, which is behind Library when opened in Settings.
    for id in [PageId::LibraryFolders, PageId::About] {
        b.frame = SettingsFrame::at(&b.t, b.screen, env(&store), id).alone();
        b.draw();
        let mut state = RelayoutState::default();
        b.frame.relayout_state(&mut state);
        assert_eq!(state.settings, [SettingsScreen::Alone(Box::new(id.into()))]);
        let mut turned = rebuild(&state.settings, &b.t, b.screen, &env(&store)).remove(0);
        draw(turned.as_mut(), &b.t, b.screen);
        assert!(matches!(tap(turned.as_mut(), &b.t, b.screen, b.frame.back_button()).0, Action::Pop), "{id:?}");
    }

    b.tap(b.frame.nav_button(4));
    b.tap(b.frame.find_button(&b.t));
    with_cx(&b.t, b.screen, &mut false, |cx| {
        b.frame.on_text_input(&TextInput::Insert("updates".into()), cx);
        cx.now += SEARCH_DEBOUNCE;
        b.frame.on_tick(cx);
        b.frame.on_text_input(&TextInput::Submit, cx);
    });
    b.draw();
    b.tap(b.frame.list().rect_of(|row| row.name == "Updates").unwrap());
    assert_eq!(b.frame.name(), "Updates");
    for name in ["Settings search", "General settings"] {
        assert!(matches!(b.tap(b.frame.back_button()).0, Action::None));
        assert_eq!(b.frame.name(), name);
    }
}

/// Back from what was found returns to the results, on the part of the list they
/// were on: from a tab too, and also after the screen turned.
#[test]
fn back_from_something_found_returns_to_the_results() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let turned = |b: &mut Bench| {
        let state = b.state();
        assert_eq!(state.len(), 1);
        b.frame = SettingsFrame::at(&b.t, b.screen, env(&store), state[0].clone());
        b.draw();
        assert_eq!(b.state(), state);
    };
    for (query, name, page) in [("sync", "Sync", PageId::Sync), ("advanced", "Advanced", PageId::Advanced)] {
        for turns in [false, true] {
            let mut b = Bench::searching(&store, query);
            let results = b.names();
            b.tap(b.frame.list().rect_of(|row| row.name == name).unwrap());
            assert_eq!((b.frame.name(), b.frame.tab()), (page.log_name(), page.tab()));
            if turns {
                turned(&mut b);
            }
            assert!(matches!(b.tap(b.frame.back_button()).0, Action::None));
            assert_eq!((b.frame.name(), b.names()), ("Settings search", results));
            b.tap(b.frame.back_button());
            assert_eq!(b.frame.name(), PageId::Reading.log_name(), "the tab Search was opened on");
        }
    }
    // The white tab is the way to it with nothing under it.
    let mut b = Bench::searching(&store, "sync");
    b.tap(b.frame.list().rect_of(|row| row.name == "Sync").unwrap());
    b.tap(b.frame.nav_button(3));
    assert!(matches!(b.tap(b.frame.back_button()).0, Action::Pop));

    // Pages opened from the one found go back through it, and the list is where
    // it was, though the keyboard went.
    for turns in [false, true] {
        let mut b = Bench::searching(&store, "");
        b.type_words("s");
        let is_deeper = |b: &Bench, row: &super::super::rows::RowItem| {
            row.opens.is_some_and(|id| id.shape() == Shape::Deeper) && b.frame.list().rect_of(|r| r == row).is_some()
        };
        let found = loop {
            b.turn_page();
            assert!(b.frame.list().page > 0, "a page behind a row is further on");
            if let Some(row) = b.frame.list().rows().find(|row| is_deeper(&b, row)) {
                break row.clone();
            }
        };
        let top = b.frame.list().top_row();
        b.tap(b.frame.list().rect_of(|row| *row == found).unwrap());
        assert_eq!(b.frame.name(), found.opens.unwrap().log_name());
        if turns {
            turned(&mut b);
        }
        b.tap(b.frame.back_button());
        let list = b.frame.list();
        assert!(list.page > 0 && list.rect_of(|row| top.unwrap().is(row)).is_some(), "{turns}");
    }
    let mut b = Bench::searching(&store, "dictionaries");
    b.tap(b.frame.list().rect_of(|row| row.opens == Some(PageId::Lookup)).unwrap());
    b.tap(b.frame.list().rect_of(|row| row.opens == Some(PageId::GetMore)).unwrap());
    turned(&mut b);
    for name in [PageId::Lookup.log_name(), "Settings search"] {
        b.tap(b.frame.back_button());
        assert_eq!(b.frame.name(), name);
    }
}

/// What has the words in its name comes first, and a panel's choices found only
/// by other words are left out beside the panel itself.
#[test]
fn names_come_before_other_words() {
    let dir = tempfile::tempdir().unwrap();
    let index = entries(&store(&dir).with_page_animation(true));
    let flash = names(&index, "flash");
    assert_eq!(
        flash,
        [
            "Flashes in dark mode",
            "Flash at the start of a chapter",
            "Slide instead of flash (experiment)",
            "Fast page turns",
            "Clear the page"
        ]
    );
}

/// Singular and plural find the same, and each thing is there once: a panel and
/// its only row are one, and no two results look alike.
#[test]
fn both_forms_find_a_thing_once() {
    let dir = tempfile::tempdir().unwrap();
    let index = entries(&store(&dir).with_page_buttons(true).with_accelerometer(true).with_page_animation(true));
    for (one, many, name) in [
        ("dictionary", "dictionaries", "Dictionaries"),
        ("font", "fonts", "Interface font"),
        ("page number", "pages numbers", "Page numbers"),
        ("set", "sets", "Sets for languages"),
    ] {
        assert!(names(&index, one).contains(&name), "{one}: {:?}", names(&index, one));
        assert_eq!(names(&index, one), names(&index, many));
    }
    let l10n = L10n::default();
    let mut seen = std::collections::HashSet::new();
    for entry in &index {
        assert!(seen.insert((&entry.name, entry.place(l10n))), "twice: {} in {:?}", entry.name, entry.place(l10n));
    }
    // Their switch or choice has no name but the panel's.
    for page in [PageId::Prelayout, PageId::Shaping, PageId::SleepShow] {
        assert_eq!(index.iter().filter(|entry| entry.page == page).count(), 1, "{page:?}");
    }
}

/// Under Russian, the English names and keywords still find their pages and rows,
/// which keep their Russian names.
#[test]
fn english_words_find_entries_in_another_language() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let english = entries(&store);
    store.update_settings(|s| s.language = "ru".into()).unwrap();
    let index = entries(&store);
    for query in ["language", "dark mode", "screensaver", "flashes in dark mode", "tap zones"] {
        assert_eq!(found(&index, query)[0], found(&english, query)[0], "{query}");
    }
    assert!(found(&index, "верхняя шторка").contains(&(PageId::TopDrawer, None)), "its old name there");
    let dark = index.iter().find(|e| (e.page, e.row) == (PageId::DarkMode, None)).unwrap();
    assert_eq!(dark.name, PageId::DarkMode.title(crate::i18n::locale("ru")));
    assert_ne!(dark.name, "Dark mode");
}

/// The grid of sleep pictures is found as a page, even while its tile is gray
/// (Book cover).
#[test]
fn the_sleep_picture_picker_is_a_page_entry_not_a_row() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    for order in [crate::store::SleepOrder::Shuffle, crate::store::SleepOrder::Selected] {
        store.update_settings(|s| s.sleep_order = order).unwrap();
        let index = entries(&store);
        assert!(found(&index, "Sleep picture").contains(&(PageId::SleepPicture, None)));
        assert!(found(&index, "photo").contains(&(PageId::SleepPicture, None)), "by its keywords");
    }
}

/// Rows their page hides now aren't found.
#[test]
fn hidden_rows_are_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let rows = |query| found(&entries(&store), query).into_iter().filter_map(|(_, row)| row).collect::<Vec<_>>();
    assert!(!rows("developer").contains(&"developer"));
    assert!(!rows("deepl api key").contains(&"type_key"));
    assert!(!rows("auto-rotate").contains(&"auto_rotate"));
    store.update_settings(|s| (s.developer, s.translate_provider) = (true, TranslateProvider::DeepL)).unwrap();
    assert!(rows("developer").contains(&"developer"));
    assert!(rows("deepl api key").contains(&"type_key"));
}

/// Results work where they are: a switch switches, a choice of a panel opens the
/// panel over the results, and the results say what is set now. Under each name
/// is its place.
#[test]
fn results_work_where_they_are() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::searching(&store, "fast page turns");
    let row = |b: &Bench| b.frame.list().rows().next().unwrap().clone();
    assert_eq!((row(&b).name.as_str(), row(&b).sub.as_deref()), ("Fast page turns", Some("Reading, Turning pages")));
    let was = store.settings().fast_page_turns;
    assert_eq!(row(&b).switch, Some(was));
    b.press("fast_turns");
    assert_eq!((store.settings().fast_page_turns, row(&b).switch), (!was, Some(!was)));

    let mut b = Bench::searching(&store, "after how many pages");
    assert_eq!(b.frame.name(), "Settings search");
    drop(b);
    b = Bench::searching(&store, "flashes in dark mode");
    let first = row(&b);
    assert_eq!((first.name.as_str(), first.sub.as_deref()), ("Flashes in dark mode", Some("Screen, Dark mode")));
    let rect = b.frame.list().rect_of(|row| row.name == "Flashes in dark mode").unwrap();
    assert!(matches!(b.tap(rect).0, Action::None));
    assert_eq!(b.frame.name(), "Dark mode");
    b.press("dark_mode");
    b.choose("preset", 0);
    b.gesture(Gesture::Down(crate::geom::Point::new(5, 200)));
    b.gesture(Gesture::Tap(crate::geom::Point::new(5, 200)));
    assert_eq!((b.frame.name(), b.frame.panel().is_none()), ("Settings search", true));
    assert_eq!(row(&b).value.as_deref(), Some("Fewer"));
}

/// A key leaves the results as they are until the pause after it, and the screen
/// doesn't turn while typing. A button found on a page behind a row opens that
/// page; nothing is done until it is tapped there.
#[test]
fn results_wait_for_a_pause_and_a_button_found_opens_its_page() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::Screen);
    let find = b.frame.find_button(&b.t);
    b.tap(find);
    assert!(!b.frame.can_auto_turn() && !b.frame.allows_top_drawer(), "the keyboard is up");
    let mut redraw = false;
    with_cx(&b.t, SCREEN, &mut redraw, |cx| {
        assert!(b.frame.on_text_input(&TextInput::Insert("problem report".into()), cx));
    });
    b.draw();
    assert!(b.frame.busy() && b.names().is_empty(), "the results wait for a pause");
    with_cx(&b.t, SCREEN, &mut redraw, |cx| {
        cx.now += SEARCH_DEBOUNCE;
        b.frame.on_tick(cx);
        b.frame.on_text_input(&TextInput::Submit, cx);
    });
    b.draw();
    assert!(!b.frame.busy() && b.frame.can_auto_turn());
    assert!(matches!(b.press("report"), Action::None));
    assert_eq!(b.frame.name(), PageId::Help.log_name());
    assert!(b.frame.can_auto_turn() && b.ids().contains(&"report"), "nothing opened over the page");
    b.tap(b.frame.back_button());
    assert_eq!(b.frame.name(), "Settings search");
}

/// Something nothing matches shows no rows, and a tap on nothing puts the
/// keyboard away.
#[test]
fn nothing_found_and_the_keyboard_put_away() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    assert!(Bench::searching(&store, "zzz").names().is_empty());
    let mut b = Bench::searching(&store, "");
    assert!(!b.frame.can_auto_turn());
    b.tap(Rect::new(SCREEN.w / 2, 500, 1, 1));
    assert!(b.frame.can_auto_turn());
}

/// New results come under a finger, or before a touch and the next draw: the
/// touch does nothing to them, or to a row that isn't there any more.
#[test]
fn a_touch_doesnt_reach_results_that_came_under_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    for held in [false, true] {
        let mut b = Bench::searching(&store, "");
        let write = |b: &mut Bench, words: &str, cx: &mut EventCx| {
            assert!(b.frame.on_text_input(&TextInput::Insert(words.into()), cx));
            cx.now += SEARCH_DEBOUNCE;
            b.frame.on_tick(cx);
        };
        let t = b.t.clone();
        with_cx(&t, SCREEN, &mut false, |cx| write(&mut b, "page", cx));
        b.draw();
        let names = b.names();
        let shown: Vec<Rect> =
            names.iter().filter_map(|name| b.frame.list().rect_of(|row| row.name == *name)).collect();
        let at = if held { shown[0] } else { *shown.last().unwrap() }.center();
        if held {
            b.gesture(Gesture::Down(at));
        }
        let was = serde_json::to_string(&store.settings()).unwrap();
        with_cx(&t, SCREEN, &mut false, |cx| {
            write(&mut b, " turn", cx);
            if !held {
                b.frame.on_gesture(Gesture::Down(at), cx);
                assert!(matches!(b.frame.on_gesture(Gesture::Tap(at), cx), Action::None));
            }
        });
        b.draw();
        if held {
            b.gesture(Gesture::Tap(at));
        }
        assert_ne!(b.names()[..2], names[..2]);
        assert_eq!((b.frame.name(), b.frame.panel().is_none()), ("Settings search", true));
        assert_eq!(serde_json::to_string(&store.settings()).unwrap(), was);
    }
}
