//! Typing a value of a page or a panel: the field over the keys, and what it
//! leaves of the rest of the frame.
use super::*;
use crate::platform::TextInput;
use crate::store::Catalog;

fn typed(b: &Bench) -> Option<String> {
    b.frame.top_page()?.typing().map(|typing| typing.value().to_owned())
}

/// Everywhere a value is typed, the page's rows stay in sight over the keys, a
/// panel it is opened from is away meanwhile, and a tap beside the field puts
/// it away with nothing saved.
#[test]
fn a_field_keeps_the_page_in_sight_and_a_tap_beside_it_saves_nothing() {
    let catalog = || SettingsScreen::Catalog("home".into());
    let page = SettingsScreen::Page;
    for (at, row) in [
        (page(PageId::TextFiles), "min_size"),
        (page(PageId::Translate), "type_key"),
        (page(PageId::Calibre), "address"),
        (page(PageId::Calibre), "password"),
        (page(PageId::DictionarySets), "new_set"),
        (page(PageId::ServerSettings), "address"),
        (catalog(), "name"),
        (catalog(), "address"),
        (catalog(), "login"),
    ] {
        for screen in [Rect::new(0, 0, 1236, 1648), Rect::new(0, 0, 1648, 1236)] {
            let what = format!("{at:?} {row} at {}", screen.w);
            let dir = tempfile::tempdir().unwrap();
            let store = store(&dir);
            store.update_settings(|s| s.translate_provider = TranslateProvider::DeepL).unwrap();
            store.update_settings(|s| s.progress_sync.on = true).unwrap();
            store
                .update_catalogs(|all| {
                    all.push(Catalog { id: "home".into(), name: "Home".into(), ..Catalog::default() })
                })
                .unwrap();
            let mut b = Bench::new(&store, at.clone());
            b.screen = screen;
            b.frame = SettingsFrame::at(&b.t, screen, env(&store), at.clone());
            b.draw();
            b.settle();
            let saves = (store.settings_saves(), store.catalog_saves());
            let (name, panel, before) = (b.frame.name(), b.frame.panel().map(|panel| panel.rect()), b.shown());

            // A panel's stepper is typed in by its value.
            let stepper = b.frame.panel().and_then(|panel| panel.steps(row));
            let target = stepper.map_or_else(|| b.frame.control(row), |(_, value, _)| value);
            b.tap(target);
            assert!(typed(&b).is_some(), "{what}");
            assert!(!b.frame.can_auto_turn() && !b.frame.allows_top_drawer(), "{what}: typed text would be lost");
            let keys = b.frame.top_page().unwrap().typing().unwrap().rect();
            assert!(b.frame.list().rows_shown().any(|rect| rect.bottom() <= keys.y), "{what}: no row over {keys:?}");
            if let Some(panel) = panel {
                let shown = b.shown();
                let at = ((panel.y + 2) * screen.w + panel.center().x) as usize;
                assert_ne!(shown.gray_data()[at], before.gray_data()[at], "{what}: the panel is away");
            }

            super::super::testing::type_text(&mut b.frame, &b.t, screen, TextInput::Insert("1".into()));
            b.tap(Rect::new(screen.w / 2, keys.y - 4, 1, 1));
            assert_eq!((typed(&b), b.frame.name()), (None, name), "{what}");
            assert_eq!(b.frame.panel().map(|panel| panel.rect()), panel, "{what}: the panel is back");
            assert_eq!((store.settings_saves(), store.catalog_saves()), saves, "{what}: nothing is saved");
        }
    }
}

/// Over Search's results, too: the panel a result opens is back once its value
/// is saved, and the results are under it.
#[test]
fn a_value_is_typed_from_a_panel_over_the_results_of_a_search() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    store.update_settings(|s| s.translate_provider = TranslateProvider::DeepL).unwrap();
    let mut b = Bench::searching(&store, "deepl api key");
    b.press("type_key");
    assert_eq!((b.frame.name(), typed(&b)), ("Translate with", None), "a button found opens its panel");
    b.press("type_key");
    assert_eq!(typed(&b).as_deref(), Some(""));
    assert_eq!(b.type_and_save("abc-123:fx").as_deref(), Some("DeepL API key saved"));
    assert_eq!(store.settings().deepl_api_key.as_deref(), Some("abc-123:fx"));
    assert_eq!((b.frame.name(), typed(&b)), ("Translate with", None));
    b.close_panel();
    assert_eq!(b.frame.name(), "Settings search");
}
