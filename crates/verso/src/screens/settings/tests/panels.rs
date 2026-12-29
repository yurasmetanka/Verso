//! What the pages' rows and the panels save and ask the app for, where it is more
//! than one setting to one row (`every_setting_can_still_be_changed`).
use super::*;
use crate::annotations::{Color, Mark, Style};
use crate::geom::Point;
use crate::platform::Orientation;
use crate::store::{AutoRotate, DarkPictures, GoalKind, PrelayoutMode, TapZones, UiFont};

fn is_saved(dir: &tempfile::TempDir, check: impl Fn(&Settings) -> bool) -> bool {
    check(&Store::at(dir.path().join("data")).settings())
}

/// Rows for what only some devices have.
#[test]
fn device_switches_show_with_their_hardware() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let b = Bench::new(&store, PageId::Reading);
    assert_eq!(
        b.ids(),
        ["text", "page_layout", "pages", "highlights", "lookup", "by_tap", "fast_turns", "rtl_page_turns"]
    );
    let all = store.clone().with_page_buttons(true).with_frame_tap(true).with_page_animation(true);
    let b = Bench::new(&all, PageId::Reading);
    assert_eq!(b.ids()[7..], ["animation", "rtl_page_turns", "swap", "double_tap"]);
    assert!(!Bench::new(&store, PageId::Refresh).ids().contains(&"swipe_flashes"));
    assert!(Bench::new(&all, PageId::Refresh).ids().contains(&"swipe_flashes"));
    assert!(!Bench::new(&store, PageId::Rotation).ids().contains(&"auto_rotate"));
    let colour = store.with_color(ColorMode::Color32);
    assert!(!Bench::new(&colour, PageId::Screen).ids().contains(&"deep_blacks"));
}

/// The stepper goes by 100 between its ends. Held, it shows each value, keeps the
/// screen from turning, and saves once: on lift, sleep, quit, or as the panel
/// closes.
#[test]
fn a_held_stepper_saves_once_however_it_ends() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::Pages);
    let (less, _, more) = b.frame.panel().unwrap().steps("page_chars").unwrap();
    b.tap(more);
    assert_eq!(store.settings().page_chars(), 1_900);
    b.tap(less);
    b.tap(less);
    assert_eq!(store.settings().page_chars(), 1_700);
    assert!(b.frame.can_auto_turn());

    let hold = |b: &mut Bench| {
        let (saves, from) = (store.settings_saves(), store.settings().page_chars());
        b.gesture(Gesture::Down(more.center()));
        b.gesture(Gesture::LongPress(more.center()));
        assert_eq!(store.settings_saves(), saves, "not while it is held");
        assert!(!b.frame.can_auto_turn());
        (saves + 1, from)
    };
    let ended = |b: &Bench, (saves, chars): (u64, u32), how: &str| {
        assert_eq!((store.settings_saves(), store.settings().page_chars()), (saves, chars), "{how}");
        assert!(b.frame.can_auto_turn(), "{how}");
    };
    let (saves, from) = hold(&mut b);
    let repeat = b.frame.deadline().expect("it repeats");
    let mut redraw = false;
    with_cx(&b.t, b.screen, &mut redraw, |cx| {
        cx.now = repeat;
        b.frame.on_tick(cx);
    });
    assert!(redraw);
    b.draw();
    let shown = |b: &Bench| {
        let sections = b.frame.top_page().unwrap().sections();
        let row = sections.into_iter().flat_map(|s| s.rows).find(|r| r.id == "page_chars").unwrap();
        row.current(L10n::default()).unwrap()
    };
    assert_eq!(shown(&b), "1,900");
    b.gesture(Gesture::End(more.center()));
    ended(&b, (saves, from + 200), "lifted");

    let (saves, from) = hold(&mut b);
    b.frame.on_sleep();
    ended(&b, (saves, from + 100), "asleep");
    assert_eq!(b.frame.panel().unwrap().deadline(), None, "nothing repeats");
    b.draw();
    b.gesture(Gesture::End(more.center()));
    let (saves, from) = hold(&mut b);
    b.frame.on_quit().unwrap();
    assert_eq!((store.settings_saves(), store.settings().page_chars()), (saves, from + 100), "quit");
    b.gesture(Gesture::End(more.center()));
    let (saves, from) = hold(&mut b);
    let outside = Point::new(b.t.mm(3.0), b.t.mm(30.0));
    b.gesture(Gesture::Down(outside));
    b.gesture(Gesture::Tap(outside));
    assert!(b.frame.panel().is_none());
    assert_eq!((store.settings_saves(), store.settings().page_chars()), (saves, from + 100), "closed");

    // Quick settings take the panel's place.
    let mut b = Bench::new(&store, PageId::Pages);
    let (saves, from) = hold(&mut b);
    assert!(b.frame.allows_top_drawer());
    let mut redraw = false;
    with_cx(&b.t, b.screen, &mut redraw, |cx| b.frame.top_drawer_opened(cx));
    assert!(redraw && b.frame.panel().is_none());
    assert_eq!((store.settings_saves(), store.settings().page_chars()), (saves, from + 100), "swiped down over");

    for (chars, end) in [(500, less), (5_000, more)] {
        store.update_settings(|s| s.page_chars = Some(chars)).unwrap();
        let mut b = Bench::new(&store, PageId::Pages);
        b.tap(end);
        assert_eq!(store.settings().page_chars(), chars);
    }
}

/// Text and Layout look like panels over a book's page, so they make room for quick
/// settings too.
#[test]
fn quick_settings_take_the_place_of_text_and_layout() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    for row in ["text", "page_layout"] {
        let mut b = Bench::new(&store, PageId::Reading);
        let reading = b.frame.name();
        b.press(row);
        assert_ne!(b.frame.name(), reading, "{row}");
        assert!(b.frame.allows_top_drawer(), "{row}");
        let mut redraw = false;
        with_cx(&b.t, b.screen, &mut redraw, |cx| b.frame.top_drawer_opened(cx));
        b.draw();
        assert!(redraw, "{row}");
        assert_eq!(b.frame.name(), reading, "{row}");
        assert!(b.ids().contains(&row), "{row}");
        // A page of rows stays.
        with_cx(&b.t, b.screen, &mut false, |cx| b.frame.top_drawer_opened(cx));
        assert_eq!(b.frame.name(), reading, "{row}");
    }
}

/// Choosing saves the default at once; the colours are there only on colour
/// screens.
#[test]
fn highlights_save_the_default_and_colours_show_only_on_colour_screens() {
    let dir = tempfile::tempdir().unwrap();
    let gray = store(&dir);
    let colour = gray.clone().with_color(ColorMode::Color32);
    let mut b = Bench::new(&colour, PageId::Highlights);
    b.choose("style", 1);
    b.choose("color", 2);
    assert_eq!(colour.settings().highlight, Mark { style: Style::ALL[1], color: Color::ALL[2] });
    assert_eq!(Bench::new(&gray, PageId::Highlights).ids(), ["style", "reading_mark", "corner"]);
}

/// The switch sends the app to the other polarity; a preset writes its four
/// fields and matches again once they do; a mix of one's own has no black tile.
/// Everything waits while dark mode is off.
#[test]
fn dark_mode_applies_presets_and_shows_none_for_a_mix() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir).with_eclipse_waveforms(true);
    let mut b = Bench::new(&store, PageId::DarkMode);
    let saves = store.settings_saves();
    b.choose("preset", 0);
    assert_eq!(store.settings_saves(), saves, "gray while it is off");
    assert!(matches!(b.press("dark_mode"), Action::DarkMode(true)));
    assert_eq!(b.value("dark_mode").as_deref(), Some("On"));
    assert!(matches!(b.press("dark_mode"), Action::DarkMode(false)));
    b.press("dark_mode");
    assert_eq!(b.chosen("preset"), Some(1), "Balanced");

    let action = b.choose("preset", 2);
    let s = store.settings();
    assert_eq!(
        (s.dark_page_flash, s.dark_chapter_flash, s.dark_pictures, s.dark_full_updates),
        (Some(12), true, DarkPictures::Full, true)
    );
    assert!(matches!(action, Action::DarkRefresh(d) if d == s.dark_refresh()));
    // How often is the reader's: no waveform changes.
    assert!(matches!(b.choose("page_flash", 1), Action::None));
    assert_eq!((store.settings().dark_page_flash, b.chosen("preset")), (Some(6), None));
    b.choose("page_flash", 2);
    assert_eq!(b.chosen("preset"), Some(2));
    // Full updates count only where they change something.
    store.update_settings(|s| *s = Settings { dark_full_updates: true, ..Settings::default() }).unwrap();
    assert_eq!(Bench::new(&store, PageId::DarkMode).chosen("preset"), None);
    let plain = store.clone().with_eclipse_waveforms(false);
    assert_eq!(Bench::new(&plain, PageId::DarkMode).chosen("preset"), Some(1));
}

/// A save that fails says so, and the panel shows what is stored.
#[test]
fn a_failed_save_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    store.update_settings(|s| s.dark_mode = true).unwrap();
    let file = dir.path().join("data/settings.json");
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir_all(file.join("in-the-way")).unwrap();
    let mut b = Bench::new(&store, PageId::DarkMode);
    let fewer = b.frame.panel().unwrap().tile("preset", 0).unwrap().rect();
    let (action, toast) = b.tap(fewer);
    assert!(matches!(action, Action::None));
    assert_eq!(toast.as_deref(), Some("Couldn’t save this setting"));
    assert_eq!(b.chosen("preset"), Some(1));
}

/// A count from a file edited by hand shows on the row, with no black tile.
#[test]
fn a_count_that_is_no_choice_has_no_tile() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    store.update_settings(|s| s.page_flash = 7).unwrap();
    let mut b = Bench::new(&store, PageId::Refresh);
    assert_eq!((b.value("refresh").as_deref(), b.chosen("pages")), (Some("Every 7 pages"), None));
    b.choose("pages", 4);
    assert_eq!((b.value("refresh").as_deref(), b.chosen("pages")), (Some("Never"), Some(4)));
}

/// A side locks the screen that way. While it turns by itself no side is black,
/// and switching that off keeps the side that is up.
#[test]
fn a_side_and_turning_by_itself_take_turns() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir).with_accelerometer(true);
    let mut b = Bench::new(&store, PageId::Rotation);
    let up = b.chosen("orientation");
    assert!(up.is_some());
    assert!(matches!(b.choose("orientation", up.unwrap()), Action::None), "it is that way up");
    let on = AutoRotate::ALL.iter().position(|mode| mode.is_on()).unwrap();
    assert!(matches!(b.choose("auto_rotate", on), Action::AutoRotate(mode) if mode.is_on()));
    assert_eq!((b.chosen("orientation"), b.value("rotation").as_deref()), (None, Some("Auto-rotate")));
    assert!(matches!(b.choose("orientation", 2), Action::Orientation(Orientation::Landscape)));
    let s = store.settings();
    assert_eq!((s.orientation, s.auto_rotate), (Orientation::Landscape, AutoRotate::Off));
}

/// A tap saves the font's name and file, Inter saves none; the fonts come five at
/// a time, from where the one in use is, and after the last the first again.
#[test]
fn a_font_saves_its_name_and_file_and_inter_none() {
    let dir = tempfile::tempdir().unwrap();
    let names = ["Amasis", "Bookerly", "Caecilia", "Inter", "Literata", "Palatino", "Verdana"];
    let face =
        |name: &str| crate::document::FontFace { name: name.into(), file: Some(format!("/fonts/{name}.ttf").into()) };
    let fonts = Arc::new(std::sync::Mutex::new(Some(names.map(face).to_vec())));
    let store = store(&dir).with_fonts(fonts);
    let shown = |b: &Bench| -> Vec<String> {
        let sections = b.frame.top_page().unwrap().sections();
        let Kind::Choice { options, .. } = &sections[0].rows[0].kind else { panic!("the fonts") };
        options.iter().map(|o| o.name.clone().into_owned()).collect()
    };
    let mut b = Bench::new(&store, PageId::InterfaceFont);
    // Inter first, once: not the installed copy too.
    assert_eq!(shown(&b), ["Inter", "Amasis", "Bookerly", "Caecilia", "Literata"]);
    b.press("more");
    assert_eq!(shown(&b), ["Palatino", "Verdana"]);
    let Action::UiFont(chosen) = b.choose("fonts", 1) else { panic!("no UiFont action") };
    let expected = UiFont { name: "Verdana".into(), file: PathBuf::from("/fonts/Verdana.ttf") };
    assert_eq!((chosen.as_ref(), store.settings().ui_font.as_ref()), (Some(&expected), Some(&expected)));
    assert_eq!(b.value("ui_font").as_deref(), Some("Verdana"));
    // Rebuilt in the new font, it opens where the font is.
    let mut b = Bench::new(&store, PageId::InterfaceFont);
    assert_eq!((shown(&b).len(), b.chosen("fonts")), (2, Some(1)));
    assert!(matches!(b.choose("fonts", 1), Action::None), "the same font");
    // The row says when its file couldn't be loaded.
    store.set_ui_font_failed(true);
    let general = Bench::new(&store, PageId::General);
    let row = general.frame.list().rows().find(|row| row.id == Some("ui_font")).unwrap();
    assert_eq!(row.sub.as_deref(), Some("Verdana not found, using Inter"));
    b.press("more");
    assert!(matches!(b.choose("fonts", 0), Action::UiFont(None)));
    assert_eq!(store.settings().ui_font, None);
}

/// Fonts still registering show as they come, with the panel open.
#[test]
fn fonts_show_in_an_open_panel_once_they_are_ready() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Arc::new(std::sync::Mutex::new(None));
    let store = store(&dir).with_fonts(fonts.clone());
    let mut b = Bench::new(&store, PageId::InterfaceFont);
    assert!(b.ids().contains(&"loading") && b.frame.busy());
    let face = crate::document::FontFace { name: "Bookerly".into(), file: Some("/fonts/Bookerly.ttf".into()) };
    *fonts.lock().unwrap() = Some(vec![face]);
    let mut redraw = false;
    with_cx(&b.t, b.screen, &mut redraw, |cx| b.frame.on_background(cx));
    assert!(redraw && !b.ids().contains(&"loading"));
}

/// The last language on stays on. A language of the interface brings its
/// keyboard.
#[test]
fn keyboard_languages_switch_and_the_last_stays_on() {
    use crate::ui::widgets::KeyboardLayout::{Da, En, Ru};
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::KeyboardLayouts);
    let mut flip = |id| {
        b.press(id);
        store.settings().keyboard_layouts
    };
    assert_eq!(flip("da"), [En, Da]);
    assert_eq!(flip("en"), [Da]);
    assert_eq!(flip("da"), [Da], "the last one on can't go");
    assert_eq!(b.value("keyboard").as_deref(), Some("Dansk"));
    let mut b = Bench::new(&store, PageId::Language);
    assert!(matches!(b.choose("language", 1), Action::Language));
    assert_eq!(store.settings().language, "ru");
    assert!(store.settings().keyboard_layouts.contains(&Ru));
    assert!(matches!(b.choose("language", 1), Action::None), "the same language");
}

/// Every language of the interface has a tile.
#[test]
fn every_language_has_a_tile() {
    let dir = tempfile::tempdir().unwrap();
    let b = Bench::new(&store(&dir), PageId::Language);
    for i in 0..crate::i18n::locales().len() {
        assert!(b.frame.panel().unwrap().tile("language", i).is_some(), "{i}");
    }
}

/// The goal's kind and amount show under its tile when it is tapped, each kind
/// with its own amount.
#[test]
fn home_sets_the_daily_goal() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::Home);
    assert!(!b.ids().contains(&"goal"));
    b.press("daily_goal");
    b.choose("goal_kind", 1);
    let (_, _, more) = b.frame.panel().unwrap().steps("goal").unwrap();
    b.tap(more);
    let s = store.settings();
    assert_eq!(s.daily_goal_kind, GoalKind::Pages);
    assert!(s.daily_reading_goal_pages > 0);
    assert_eq!(s.daily_reading_goal_mins, Settings::default().daily_reading_goal_mins);
    b.press("daily_goal");
    assert!(!b.ids().contains(&"goal"));
}

/// The tap areas follow the hand only where they are at the side, and where taps
/// turn pages.
#[test]
fn the_hand_says_what_follows_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    for (on, zones, follow) in [
        (true, TapZones::Halves, false),
        (true, Hand::Right.side_zones(), true),
        (false, Hand::Right.side_zones(), false),
    ] {
        store.update_settings(|s| (s.tap_turns, s.tap_zones) = (on, zones)).unwrap();
        let b = Bench::new(&store, PageId::Hand);
        let sections = b.frame.top_page().unwrap().sections();
        let note = sections[0].rows[0].note.clone().expect("a note");
        assert_eq!(note.contains("tap areas"), follow, "{zones:?}, {on}");
    }
}

/// Reset asks before it resets, and Cancel leaves the panel open.
#[test]
fn reset_stats_asks_first() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::Home);
    b.press("reset_stats");
    assert!(!b.frame.can_auto_turn() && !b.frame.busy(), "it only asks");
    assert!(!b.frame.allows_top_drawer(), "quick settings wait for the answer");
    b.gesture(Gesture::Down(Point::new(5, 5)));
    b.gesture(Gesture::Tap(Point::new(5, 5)));
    assert!(b.frame.panel().is_some() && b.frame.can_auto_turn(), "the question goes, not the panel");
}

/// When books are prepared ahead changes at once.
#[test]
fn prepare_ahead_tells_the_app() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(&store(&dir), PageId::Prelayout);
    assert_eq!((b.frame.tab(), b.frame.list().rows().count() > 3), (PageId::General, true), "over Advanced");
    assert!(matches!(b.choose("prelayout", 1), Action::PrelayoutChanged));
    assert!(is_saved(&dir, |s| s.prelayout == PrelayoutMode::ChargingOnly));
    assert_eq!(b.value("prelayout").as_deref(), Some("Charging only"));
}
