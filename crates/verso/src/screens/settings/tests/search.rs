//! Search: what is found and in which order, by today's names, the names
//! settings had before and English ones, and results that work where they are.
use super::super::search::{Entry, find, index};
use super::*;
use crate::platform::TextInput;
use crate::screens::SEARCH_DEBOUNCE;
use crate::ui::widgets::KeyboardLayout;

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
            assert!(found(&index, name).contains(&(id, Some(row.id))), "{id:?} {name:?}");
        }
    }
    let rows = [
        Kind::Choice { options: vec![], selected: None },
        Kind::Switch { on: false },
        Kind::Stepper { value: String::new(), less: false, more: false, types: false },
        Kind::Button { kind: crate::ui::widgets::ButtonKind::Primary },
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
        ("txt", TextFiles),
        ("sync options", SyncWhen),
        ("server settings", ServerSettings),
        ("updates & downloads", Updates),
        ("landscape", PageLayout),
        ("bars", PageLayout),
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
        ("require code", (Transfer, "transfer_code")),
        ("create problem report", (Help, "report")),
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

/// A page opened from outside Settings has Back to where it was, also after the
/// screen turned, until the reader goes elsewhere in Settings.
#[test]
fn a_page_from_outside_goes_back_there_until_the_reader_goes_elsewhere() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::About);
    b.frame = SettingsFrame::at(&b.t, b.screen, env(&store), PageId::About).alone();
    b.draw();
    let mut state = RelayoutState::default();
    b.frame.relayout_state(&mut state);
    assert_eq!(state.settings, [SettingsScreen::Alone(PageId::About)]);
    let mut turned = rebuild(&state.settings, &b.t, b.screen, &env(&store)).remove(0);
    draw(turned.as_mut(), &b.t, b.screen);
    assert!(matches!(tap(turned.as_mut(), &b.t, b.screen, b.frame.back_button()).0, Action::Pop));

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
    assert!(matches!(b.tap(b.frame.back_button()).0, Action::None));
    assert_eq!(b.frame.name(), "General settings");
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
            "Flash chapter starts in dark mode",
            "Swipe instead of flash",
            "Fast page turns",
            "Clear the page"
        ]
    );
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
    assert!(!rows("deepl api key").contains(&"deepl_key"));
    assert!(!rows("auto-rotate").contains(&"auto_rotate"));
    store.update_settings(|s| (s.developer, s.translate_provider) = (true, TranslateProvider::DeepL)).unwrap();
    assert!(rows("developer").contains(&"developer"));
    assert!(rows("deepl api key").contains(&"deepl_key"));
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
    assert_eq!((row(&b).name.as_str(), row(&b).sub.as_deref()), ("Fast page turns", Some("Reading")));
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
/// doesn't turn while typing. A result in the old look opens over its parents
/// with the row marked until the next touch; Back finds the query kept.
#[test]
fn an_old_page_opens_at_its_row_and_back_keeps_the_query() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::Screen);
    let find = b.frame.find_button(&b.t);
    b.tap(find);
    assert!(!b.frame.can_auto_turn(), "the keyboard is up");
    let mut redraw = false;
    with_cx(&b.t, SCREEN, &mut redraw, |cx| {
        assert!(b.frame.on_text_input(&TextInput::Insert("require code".into()), cx));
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
    assert_eq!(b.names()[..1], ["Require code"]);
    let row = b.frame.list().rect_of(|row| row.name == "Require code").unwrap();
    let mut pages = match b.tap(row).0 {
        Action::PushAll(pages) => pages,
        Action::Push(page) => vec![page],
        _ => panic!("a result opens its page"),
    };
    let page = pages.last_mut().unwrap().as_mut();
    assert_eq!(page.name(), "Wi-Fi transfer settings");
    let t = &b.t;
    // Below the top bar's line.
    let margin = Rect::new(t.margin - t.mm(2.5), t.top_bar + t.mm(1.0), 1, SCREEN.h - t.top_bar - t.mm(1.0));
    let marked = |page: &mut dyn Screen| {
        let canvas = draw(page, t, SCREEN);
        let mut column = (margin.y..margin.bottom()).map(|y| canvas.gray_data()[(y * SCREEN.w + margin.x) as usize]);
        column.any(|g| g != crate::ui::theme::PAPER)
    };
    assert!(marked(page), "the row is marked");
    tap(page, t, SCREEN, Rect::new(SCREEN.w / 2, SCREEN.h - t.margin / 2, 1, 1));
    assert!(!marked(page), "until the next touch");

    store.update_settings(|s| s.keyboard_layouts = vec![KeyboardLayout::En, KeyboardLayout::Ru]).unwrap();
    with_cx(&b.t, SCREEN, &mut redraw, |cx| b.frame.on_return(cx));
    b.draw();
    assert_eq!(b.names()[..1], ["Require code"]);
    let query = "require code".to_owned();
    assert_eq!(b.state(), [SettingsScreen::Search { query, tab: PageId::Screen, panel: None }]);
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
