//! What holds across Settings: the tabs, Close and Back, every row's way in,
//! links from elsewhere, the rebuild after a turn, and the fit of every page
//! and panel on every screen in every language. What a panel saves is in
//! `tests/panels.rs`, search in `tests/search.rs`, both hands in
//! `tests/hands.rs`.
mod hands;
mod panels;
mod search;

use std::path::PathBuf;
use std::sync::Arc;

use super::frame::SettingsFrame;
use super::model::{Kind, RowEvent, RowId};
use super::screen::tests::{back, draw, env, tap, with_cx};
use super::*;
use crate::gfx::{ColorMode, TextRenderer};
use crate::screens::top_drawer::DrawerWorker;
use crate::screens::top_drawer::tests::FakeNet;
use crate::screens::{Action, RelayoutState};
use crate::store::{Hand, SleepShow, TranslateProvider};
use crate::ui::fit::SCREENS;
use crate::ui::gesture::Gesture;
use crate::ui::widgets::Step;

fn store(dir: &tempfile::TempDir) -> Store {
    Store::at(dir.path().join("data"))
}

/// Settings open on one screen, for tests to touch.
pub(super) struct Bench {
    pub(super) t: Theme,
    pub(super) screen: Rect,
    pub(super) frame: SettingsFrame,
}

impl Bench {
    /// Page or panel `id` on the Paperwhite 5.
    pub(super) fn new(store: &Store, at: impl Into<SettingsScreen>) -> Self {
        Self::with_env(env(store), at)
    }

    pub(super) fn with_env(env: Env, at: impl Into<SettingsScreen>) -> Self {
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
        let frame = SettingsFrame::at(&t, screen, env, at);
        let mut this = Self { t, screen, frame };
        this.draw();
        this
    }

    /// The frame with `page`, which a test made.
    pub(super) fn of_page(store: &Store, page: impl Page + 'static) -> Self {
        let mut this = Self::new(store, PageId::Reading);
        this.frame = SettingsFrame::of_page(&this.t, this.screen, env(store), Box::new(page));
        this.draw();
        this
    }

    fn searching(store: &Store, query: &str) -> Self {
        let mut this = Self::new(store, PageId::Reading);
        this.frame = SettingsFrame::searching(&this.t, this.screen, env(store), PageId::Reading, query, None);
        this.draw();
        this
    }

    pub(super) fn draw(&mut self) {
        draw(&mut self.frame, &self.t, self.screen);
    }

    /// A tap in the middle of `rect`: what it asked for, and its toast.
    pub(super) fn tap(&mut self, rect: Rect) -> (Action, Option<String>) {
        let done = tap(&mut self.frame, &self.t, self.screen, rect);
        self.draw();
        done
    }

    /// A tap on the row or tile `id`.
    pub(super) fn press(&mut self, id: &str) -> Action {
        let rect = self.frame.control(id);
        self.tap(rect).0
    }

    /// A tap on option `i` of the panel's choice `row`.
    pub(super) fn choose(&mut self, row: RowId, i: usize) -> Action {
        let tile = self.frame.panel().and_then(|panel| panel.tile(row, i)).expect(row).rect();
        self.tap(tile).0
    }

    /// Whether option `i` of the panel's choice `row` is black.
    pub(super) fn chosen(&self, row: RowId) -> Option<usize> {
        let page = self.frame.top_page().expect("a page");
        let sections = page.sections();
        let found = sections.iter().flat_map(|s| &s.rows).find(|r| r.id == row).expect(row);
        let Kind::Choice { selected, .. } = found.kind else { panic!("{row} is a choice") };
        selected
    }

    /// Waits for the workers' answers; the last toast.
    pub(super) fn settle(&mut self) -> Option<String> {
        let toast = super::screen::tests::settle(&mut self.frame, &self.t, self.screen);
        self.draw();
        toast
    }

    /// Types `value` in the open field in place of what is there, and saves it.
    pub(super) fn type_and_save(&mut self, value: &str) -> Option<String> {
        use crate::platform::TextInput;
        let mut toast = None;
        for input in [TextInput::Clear, TextInput::Insert(value.into()), TextInput::Submit] {
            let (taken, said) = super::screen::tests::type_text(&mut self.frame, &self.t, self.screen, input);
            assert!(taken, "a field is open");
            toast = said;
        }
        self.draw();
        toast
    }

    /// Answers the question asked.
    pub(super) fn answer(&mut self, yes: bool) -> (Action, Option<String>) {
        let over = self.frame.top_page().and_then(|page| page.over()).expect("something asks");
        let button = if yes { over.yes() } else { over.cancel() };
        self.tap(button)
    }

    /// The rows of the list: their names, the lines under them, and values.
    pub(super) fn rows(&self) -> Vec<(String, String, String)> {
        let rows = self.frame.list().rows();
        rows.map(|r| (r.name.clone(), r.sub.clone().unwrap_or_default(), r.value.clone().unwrap_or_default())).collect()
    }

    pub(super) fn gesture(&mut self, g: Gesture) {
        with_cx(&self.t, self.screen, &mut false, |cx| {
            self.frame.on_gesture(g, cx);
        });
        self.draw();
    }

    /// The rows shown, or the open panel's.
    pub(super) fn ids(&self) -> Vec<RowId> {
        let sections = self.frame.top_page().expect("a page").sections();
        sections.iter().flat_map(|s| s.rows.iter().map(|r| r.id)).collect()
    }

    /// The value on the row `id`.
    pub(super) fn value(&self, id: RowId) -> Option<String> {
        self.frame.list().rows().find(|row| row.id == Some(id)).and_then(|row| row.value.clone())
    }

    /// The names of the rows, as search lists them.
    fn names(&self) -> Vec<String> {
        self.frame.list().rows().map(|row| row.name.clone()).collect()
    }

    fn state(&self) -> Vec<SettingsScreen> {
        let mut state = RelayoutState::default();
        self.frame.relayout_state(&mut state);
        state.settings
    }
}

/// Close, or Back, for `nav_button`.
const LAST: usize = PageId::TABS.len();

#[test]
fn tabs_open_their_pages_and_close_closes_or_goes_back() {
    for hand in [Hand::Right, Hand::Left] {
        tabs_and_close(hand);
    }
}

fn tabs_and_close(hand: Hand) {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    store.update_settings(|s| s.set_hand(hand)).unwrap();
    let mut b = Bench::new(&store, PageId::Reading);
    for (i, tab) in PageId::TABS.into_iter().enumerate() {
        let button = b.frame.nav_button(i);
        b.frame.take_page_change();
        assert!(matches!(b.tap(button).0, Action::None));
        assert_eq!((b.frame.name(), b.frame.tab()), (tab.log_name(), tab));
        // Counts for "Clear the page in lists and menus", as a screen would.
        assert_eq!(b.frame.take_page_change(), i > 0);
        assert_eq!(b.state(), [SettingsScreen::Page(tab)]);
    }
    // One step deeper the tab stays white, and Back or the tab returns.
    for button in [LAST, 4] {
        b.press("advanced");
        assert_eq!((b.frame.name(), b.frame.tab()), ("Advanced", PageId::General));
        let button = b.frame.nav_button(button);
        assert!(matches!(b.tap(button).0, Action::None));
        assert_eq!(b.frame.name(), "General settings");
    }
    // Search, too, is one step deeper.
    let find = b.frame.find_button(&b.t);
    b.tap(find);
    assert_eq!((b.frame.name(), b.frame.tab()), ("Settings search", PageId::General));
    with_cx(&b.t, b.screen, &mut false, |cx| {
        b.frame.on_text_input(&crate::platform::TextInput::Dismiss, cx);
    });
    b.draw();
    let last = b.frame.nav_button(LAST);
    b.tap(last);
    assert_eq!(b.frame.name(), "General settings");
    assert!(matches!(b.tap(last).0, Action::Pop), "Close leaves Settings");
    // It opens again on the tab used last.
    assert_eq!(open_last(&b.t, b.screen, &env(&store)).name(), "General settings");
}

/// A tap outside a panel only closes it: the row under it does nothing.
#[test]
fn a_tap_outside_a_panel_only_closes_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::Reading);
    let fast = b.frame.control("fast_turns");
    let fast = Rect { w: fast.w / 4, ..fast };
    b.press("by_tap");
    assert_eq!(b.frame.name(), "Turn pages by tap");
    assert!(b.frame.panel().unwrap().rect().intersect(&fast).is_none(), "the row shows beside the panel");
    let before = store.settings_saves();
    b.tap(fast);
    assert!(b.frame.panel().is_none());
    assert_eq!(store.settings_saves(), before);
    let nav = b.frame.nav_button(1);
    b.press("by_tap");
    b.tap(nav);
    assert!(b.frame.panel().is_none());
    assert_eq!(b.frame.tab(), PageId::Reading, "the bar too");
}

/// Every page and panel opens from the row that links to it, and one in the old
/// look goes back by its arrow.
#[test]
fn every_page_opens_from_its_row() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    store
        .update_settings(|s| {
            s.progress_sync.on = true;
            (s.sleep_show, s.sleep_order) = (SleepShow::Pictures, crate::store::SleepOrder::Selected);
        })
        .unwrap();
    let env = env(&store);
    for id in PageId::ALL {
        assert_eq!(id.parent().is_none(), PageId::TABS.contains(&id), "{id:?}");
        let Some(parent) = id.parent() else { continue };
        if parent.in_frame() {
            let mut b = Bench::new(&store, parent);
            let row =
                b.frame.list().rect_of(|row| row.opens == Some(id)).unwrap_or_else(|| panic!("no row for {id:?}"));
            let action = b.tap(row).0;
            if id.in_frame() {
                assert!(matches!(action, Action::None), "{id:?}");
                assert_eq!(b.frame.name(), id.log_name());
                assert_eq!(b.frame.panel().is_some(), id.shape() == Shape::Panel, "{id:?}");
                continue;
            }
            let Action::Push(page) = action else { panic!("{id:?} is pushed") };
            assert_eq!(page.name(), id.log_name());
        }
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
        let mut page = id.open(&t, screen, &env);
        assert_eq!(page.name(), id.log_name());
        draw(page.as_mut(), &t, screen);
        assert!(matches!(tap(page.as_mut(), &t, screen, back(&t)).0, Action::Pop), "{id:?}'s Back");
    }
    // The links between pages in the old look.
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    fn opens<P: Page>(page: P, row: RowId, id: PageId, store: &Store, (t, screen): (&Theme, Rect)) {
        let mut page = SettingsPage::new(t, screen, store.clone(), page);
        draw(&mut page, t, screen);
        let rect = page.control(row);
        let (Action::Push(opened), _) = tap(&mut page, t, screen, rect) else { panic!("{row} opens {id:?}") };
        assert_eq!(opened.name(), id.log_name());
    }
    let on = (&t, screen);
    opens(sleep::SleepPage::new(env.clone()), "pictures", PageId::SleepOptions, &store, on);
    opens(sleep::SleepOptionsPage::new(env.clone()), "picture", PageId::SleepPicture, &store, on);
    opens(help::HelpPage::new(env.clone()), "about", PageId::About, &store, on);
    opens(progress_sync::ServerSettingsPage::new(env.clone()), "server", PageId::SyncServer, &store, on);
    opens(progress_sync::ServerSettingsPage::new(env.clone()), "options", PageId::ProgressSyncOptions, &store, on);
    let mut help = SettingsPage::new(&t, screen, store.clone(), help::HelpPage::new(env.clone()));
    draw(&mut help, &t, screen);
    let guide = help.control("guide");
    let (action, _) = tap(&mut help, &t, screen, guide);
    assert!(matches!(action, Action::OpenUserGuide), "Help's guide row asks the app to open the guide");
}

/// A link from elsewhere (a quick settings tile's long press, a notice) opens the
/// right tab, with the right panel on it.
#[test]
fn links_from_elsewhere_open_the_tab_and_the_panel() {
    use crate::screens::top_drawer::Tile;
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let env = env(&store);
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    for (tile, tab, panel) in [
        (Tile::Wifi, PageId::General, Some(PageId::Wifi)),
        (Tile::DarkMode, PageId::Screen, Some(PageId::DarkMode)),
        (Tile::Orientation, PageId::Screen, Some(PageId::Rotation)),
        (Tile::Refresh, PageId::Screen, Some(PageId::Refresh)),
        (Tile::SwipeFlashes, PageId::Screen, Some(PageId::Refresh)),
        (Tile::TapTurns, PageId::Reading, Some(PageId::TapZones)),
        (Tile::DeepBlacks, PageId::Screen, None),
        (Tile::PageAnimation, PageId::Reading, None),
        (Tile::SwapPageButtons, PageId::Reading, None),
        (Tile::Sync, PageId::Sync, None),
        (Tile::Ssh, PageId::General, None),
    ] {
        let id = tile.settings_page().unwrap();
        let frame = SettingsFrame::at(&t, screen, env.clone(), id);
        assert_eq!((frame.tab(), frame.panel().map(|p| p.page.id())), (tab, panel), "{tile:?}");
        if tile == Tile::Ssh {
            assert_eq!(frame.name(), "Advanced");
        }
    }
    for tile in [Tile::Transfer, Tile::Calibre, Tile::Sleep] {
        let id = tile.settings_page().unwrap();
        assert_eq!(id.open(&t, screen, &env).name(), id.log_name(), "{tile:?}: a page of its own");
    }
}

/// Every settings screen notes itself for the rebuild after the screen turns
/// (search with its query, a panel over its page), and with nothing open or
/// pending lets it happen. (A dialog or pending work holds it: the Wi-Fi,
/// Updates and Translate pages' tests.)
#[test]
fn settings_screens_turn_with_the_screen() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let (t, screen) = (Theme::for_dpi(167), Rect::new(0, 0, 600, 800));
    let env = env(&store);
    let search = |panel| SettingsScreen::Search { query: "sleep".into(), tab: PageId::Library, panel };
    let mut stack = vec![
        search(None),
        search(Some(PageId::Refresh)),
        SettingsScreen::Catalog("cat-1".into()),
        SettingsScreen::CatalogKind(Some("cat-1".into())),
        SettingsScreen::CatalogKind(None),
    ];
    stack.extend(PageId::ALL.map(SettingsScreen::Page));
    let screens = rebuild(&stack, &t, screen, &env);
    let mut state = RelayoutState::default();
    for s in &screens {
        // Turned, Wi-Fi transfer would start again.
        assert_eq!(s.can_auto_turn(), s.name() != PageId::Transfer.log_name(), "{}", s.name());
        s.relayout_state(&mut state);
    }
    assert_eq!(state.settings, stack);
    // The simulator's names: pages in the frame are one screen, others stand on
    // the tab they are from.
    let pages = |ids: &[PageId]| Some(ids.iter().copied().map(SettingsScreen::Page).collect::<Vec<_>>());
    use PageId::*;
    assert_eq!(simulator_stack("settings"), pages(&[Reading]));
    assert_eq!(simulator_stack("settings/dark-mode"), pages(&[DarkMode]));
    assert_eq!(simulator_stack("settings/text-shaping"), pages(&[Shaping]));
    assert_eq!(simulator_stack("settings/text"), pages(&[Text]));
    assert_eq!(simulator_stack("settings/sleep-picture"), pages(&[Screen, SleepScreen, SleepOptions, SleepPicture]));
    let search = SettingsScreen::Search { query: String::new(), tab: Reading, panel: None };
    assert_eq!(simulator_stack("settings/search"), Some(vec![search]));
    assert_eq!(simulator_stack("settings/nowhere"), None);
}

/// The settings that rows of the five pages and their panels change. A setting
/// that a row no longer reaches is missing from what they changed.
#[test]
fn every_setting_can_still_be_changed() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = vec![crate::document::FontFace { name: "Bookerly".into(), file: Some("/fonts/Bookerly.ttf".into()) }];
    let store = store(&dir)
        .with_page_buttons(true)
        .with_frame_tap(true)
        .with_accelerometer(true)
        .with_page_animation(true)
        .with_eclipse_waveforms(true)
        .with_fonts(Arc::new(std::sync::Mutex::new(Some(fonts))));
    let colour = store.clone().with_color(ColorMode::Color32);
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    let saved = |store: &Store| serde_json::to_value(store.settings()).unwrap();
    let mut changed = std::collections::BTreeSet::new();
    let mut walk = |store: &Store, goal_kind| {
        let env = env(store);
        for id in PageId::ALL {
            let Some(mut page) = id.frame_page(&t, screen, &env, false) else { continue };
            if id == PageId::Home {
                with_cx(&t, screen, &mut false, |cx| {
                    page.on_row("daily_goal", RowEvent::Tap, cx);
                });
            }
            let rows: Vec<_> = page.sections().into_iter().flat_map(|s| s.rows).collect();
            for row in rows {
                let events = match row.kind {
                    // The device's own, not saved here.
                    Kind::Switch { .. } if matches!(row.id, "wifi" | "ssh") => continue,
                    Kind::Switch { on } => vec![RowEvent::Switch(!on), RowEvent::Switch(on)],
                    // Each kind of goal has its own amount.
                    Kind::Choice { .. } if row.id == "goal_kind" => vec![RowEvent::Choose(goal_kind)],
                    Kind::Choice { options, .. } => (0..options.len()).map(RowEvent::Choose).collect(),
                    Kind::Stepper { .. } => vec![RowEvent::Step(Step::More), RowEvent::Release],
                    _ => continue,
                };
                let mut any = false;
                for event in events {
                    let before = saved(store);
                    with_cx(&t, screen, &mut false, |cx| {
                        page.on_row(row.id, event, cx);
                    });
                    let after = saved(store);
                    for (key, value) in after.as_object().unwrap() {
                        if before.get(key) != Some(value) {
                            changed.insert(key.clone());
                            any = true;
                        }
                    }
                }
                assert!(any, "{id:?}'s row {} changes nothing", row.id);
            }
        }
        store.update_settings(|s| s.language = "en".into()).unwrap();
    };
    {
        let _kindle = crate::platform::storage::override_store_books(crate::library::amazon::FOLDER);
        walk(&store, 1);
    }
    walk(&colour, 0);
    let kepub = dir.path().join("kepub");
    std::fs::create_dir_all(&kepub).unwrap();
    let _kobo = crate::platform::storage::override_store_books(&kepub);
    walk(&store, 1);
    let expected = "amazon_books amazon_progress auto_rotate bookmark_corner confirm_exit daily_goal_kind \
         daily_reading_goal_mins daily_reading_goal_pages dark_chapter_flash dark_full_updates dark_mode \
         dark_page_flash dark_pictures deep_blacks double_tap_turn fast_page_turns folder_preview font_hinting \
         format_tags hand hanging_punctuation hide_notes highlight home_reading_stats home_recent_books \
         keyboard_layouts koreader_progress language library_progress_by_length library_progress_style orientation \
         page_animation page_chars page_flash page_numbers prelayout reading_mark rtl_page_turns screen_flash \
         series_badges show_store_books skip_hidden stop_kindle_store stretch_covers swap_page_buttons swipe_flashes \
         tap_turns tap_zones text_files text_files_min_kb text_shaping ui_font wifi_auto";
    let changed: Vec<_> = changed.iter().map(String::as_str).collect();
    let missing: Vec<_> = expected.split_whitespace().filter(|key| !changed.contains(key)).collect();
    assert_eq!(missing, Vec::<&str>::new(), "changed: {changed:?}");
}

/// What doesn't fit of old-look `page` on `screen`.
fn fit<P: Page>(t: &Theme, screen: Rect, store: &Store, page: P) -> Vec<String> {
    SettingsPage::new(t, screen, store.clone(), page).fit_errors(t, screen)
}

/// The five pages, Advanced and every panel, in every language, with Inter and
/// with a wider interface font, on every kind of screen both ways round; with
/// the most rows a device can have, a Kindle's, SSH running, and the daily goal
/// at its longest and unfolded.
#[test]
fn every_page_and_panel_fits_every_screen() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir).with_page_buttons(true).with_frame_tap(true).with_page_animation(true);
    let store = store.with_accelerometer(true).with_color(ColorMode::Color32);
    store.update_settings(|s| (s.developer, s.daily_reading_goal_mins) = (true, 5 * 60 + 55)).unwrap();
    let net = Arc::new(FakeNet::new(true, true));
    let waker = Waker::new(|| {});
    let env = Env { net: Arc::new(DrawerWorker::new(net.clone(), net.keeper(), waker.clone())), waker, ..env(&store) };
    let _kindle = crate::platform::storage::override_store_books(crate::library::amazon::FOLDER);
    let wide = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/font-packs/sans/AtkinsonHyperlegibleNext-Regular.ttf"
    ));
    let sizes = [(1236, 1648), (1648, 1236), (1860, 2480), (2480, 1860)].map(|(w, h)| (w, h, 300));
    // Pages of one thing: a set, a dictionary, a folder.
    super::dictionaries::tests::install(&store.dictionary_dir(), &["Oxford"]);
    let sets = r#"{"sets": [{"id": "default", "name": "Default", "languages": [], "dictionaries": []},
        {"id": "x", "name": "Ukrainian books", "languages": ["uk"], "dictionaries": []}]}"#;
    std::fs::write(store.dictionary_preferences(), sets).unwrap();
    let dictionary = SettingsScreen::Dictionary { set: "default".into(), dictionary: "Oxford.ifo".into() };
    let folder = SettingsScreen::DictionaryFolder("verso".into());
    let catalog = crate::store::Catalog {
        id: "home".into(),
        name: "Home server".into(),
        url: "http://192.168.100.200:8083/opds".into(),
        username: "reader".into(),
        password: "test-only".into(),
        preset: "calibre".into(),
    };
    store.update_catalogs(|catalogs| catalogs.push(catalog)).unwrap();
    let of_one = [
        SettingsScreen::DictionarySet("x".into()),
        dictionary,
        folder,
        SettingsScreen::Catalog("home".into()),
        SettingsScreen::CatalogKind(None),
    ];
    let pages = PageId::ALL.into_iter().filter(|id| id.in_frame()).map(SettingsScreen::from).chain(of_one);
    let pages: Vec<_> = pages.collect();
    let mut errors = Vec::new();
    for font in [None, Some(("Atkinson", wide.as_path()))] {
        let mut text = TextRenderer::new();
        if font.is_some() {
            assert!(text.set_ui_font(font));
        }
        for &l10n in crate::i18n::locales() {
            store.update_settings(|s| s.language = l10n.code().into()).unwrap();
            for (w, h, dpi) in SCREENS.into_iter().chain(sizes) {
                let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
                for at in &pages {
                    let mut frame = SettingsFrame::at(&t, screen, env.clone(), at.clone());
                    errors.extend(frame.fit_errors(&mut text, &t));
                    if *at == PageId::Home.into() {
                        let goal = frame.control("daily_goal");
                        tap(&mut frame, &t, screen, goal);
                        errors.extend(frame.fit_errors(&mut text, &t));
                    }
                }
            }
        }
    }
    assert!(errors.is_empty(), "{} errors:\n{}", errors.len(), errors.join("\n"));
}

/// A panel is as wide in millimetres on every screen, beside the hand.
#[test]
fn panels_keep_their_size_in_millimetres() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut text = TextRenderer::new();
    for (w, h) in [(1236, 1648), (1860, 2480), (2480, 1860)] {
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, w, h));
        for (id, width) in [(PageId::Hand, 500), (PageId::Refresh, 660)] {
            let mut frame = SettingsFrame::at(&t, screen, env(&store), id);
            assert_eq!(frame.fit_errors(&mut text, &t), Vec::<String>::new());
            let rect = frame.panel().unwrap().rect();
            assert!((rect.w - width).abs() <= 2, "{id:?} is {} wide on {w}x{h}", rect.w);
        }
    }
}

pub(super) fn offer() -> verso_update::check::Offer {
    verso_update::check::Offer {
        version: "99.0.0".parse().unwrap(),
        released: "2026-12-01".into(),
        notes: "Faster page turns.".into(),
        components: vec!["app".into()],
        download: 6_100_000,
        unpacked: 7_000_000,
    }
}

/// Every page still in the old look in its fullest state: an update and a
/// version to go back to (and Go back without the update), developer mode, many
/// sleep pictures.
#[test]
fn every_old_page_fits_every_screen() {
    use crate::library::sleep::{Pictures, Ready};
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    store.update_settings(|s| (s.developer, s.sleep_show) = (true, SleepShow::Pictures)).unwrap();
    let mut errors = Vec::new();
    for &l10n in crate::i18n::locales() {
        store.update_settings(|s| s.language = l10n.code().into()).unwrap();
        for (w, h, dpi) in SCREENS {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            let env = env(&store);
            let mut status = store.updates().status();
            let go_back = Some(("0.2.0".parse().unwrap(), "0.1.0".parse().unwrap()));
            for available in [Some(offer()), None] {
                status.state.available = available;
                let mut updates = updates::UpdatesPage::new(env.clone());
                updates.set_status(status.clone(), go_back.clone());
                errors.extend(fit(&t, screen, &store, updates));
            }
            // An update from a file, and one line for each kind of refused file.
            use verso_update::files::Reason::*;
            let refused = [OlderVersion, NotReleaseZip, NeedsNewer, NotSigned, Damaged]
                .map(|reason| ("verso-10.12.3-kobo-copy-of-the-release-zip.zip", reason));
            status.state.available = None;
            status.file = Some(crate::screens::update::sample_file(&[], &[], &refused));
            let mut updates = updates::UpdatesPage::new(env.clone());
            updates.set_status(status.clone(), go_back.clone());
            errors.extend(fit(&t, screen, &store, updates));
            status.file = None;
            errors.extend(fit(&t, screen, &store, help::HelpPage::new(env.clone())));
            // Its fullest state: the longest readings any supported Kindle gives.
            errors.extend(fit(&t, screen, &store, about::AboutPage::new(env.clone()).with_longest_readings()));
            // Progress sync, its Server page and Sync options with every row: an
            // http address shows its warning; both checks off shows its note;
            // status notes are checked with both the 401 stop and a long network error.
            let sync = store.clone();
            let sync_cfg = crate::sync::Config {
                on: true,
                check_on_open: false,
                check_on_wake: false,
                preset: crate::sync::Preset::BookOrbit,
                address: "http://192.168.100.200:3000".into(),
                username: "a-long-user-name@example.com".into(),
                key: "5f4dcc3b5aa765d61d8327deb882cf99".into(),
                ..Default::default()
            };
            sync.update_settings(|s| s.progress_sync = sync_cfg.clone()).unwrap();
            let long_net = crate::sync::SyncError::Network(
            "dns error: failed to lookup address information for very-long-hostname.local.example.com: Name or service not known".into(),
        );
            let login = sync_cfg.login();
            let statuses = [
                crate::sync::service::Status { stopped: Some(login.clone()), ..Default::default() },
                crate::sync::service::Status {
                    last: Some((0, Err(long_net.clone()))),
                    last_login: Some(login),
                    stopped: None,
                    ..Default::default()
                },
            ];
            for status in statuses {
                sync.sync().set_status(status);
                errors.extend(fit(&t, screen, &sync, progress_sync::ServerSettingsPage::new(env.clone())));
            }
            sync.sync().set_status(Default::default());
            let mut server = progress_sync::SyncServerPage::new(screen, env.clone());
            server.set_tested(Err(long_net.clone()));
            errors.extend(fit(&t, screen, &sync, server));
            errors.extend(fit(&t, screen, &sync, progress_sync::SyncOptionsPage::new(sync.clone())));
            sync.update_settings(|s| s.progress_sync = Default::default()).unwrap();
            // Readest signed out and signed in (with a long account label and
            // the longest test error).
            let readest = store.clone();
            readest
                .update_settings(|s| {
                    s.progress_sync =
                        crate::sync::Config { on: true, preset: crate::sync::Preset::Readest, ..Default::default() };
                })
                .unwrap();
            errors.extend(fit(
                &t,
                screen,
                &readest,
                progress_sync::SyncServerPage::new(screen, super::screen::tests::env(&readest)),
            ));
            readest
                .update_settings(|s| {
                    s.progress_sync.readest = crate::sync::ReadestLogin {
                        username: "a-very-long-readest-account-name@example.com".into(),
                        key: "5f4dcc3b5aa765d61d8327deb882cf99".into(),
                        key_id: "12345678-1234-5678-9abc-def012345678".into(),
                    };
                })
                .unwrap();
            let mut server = progress_sync::SyncServerPage::new(screen, super::screen::tests::env(&readest));
            server.set_tested(Err(long_net));
            errors.extend(fit(&t, screen, &readest, server));
            // Selected, with a long RTL name in the Picture row: the longest
            // untrusted string on the page.
            store
                .update_settings(|s| {
                    s.sleep_order = crate::store::SleepOrder::Selected;
                    s.sleep_picture = Some("صورة-ذات-اسم-عربي-طويل-جداً-للاختبار-في-صف-الصورة-المحددة.png".into());
                })
                .unwrap();
            let mut sleep = sleep::SleepPage::new(super::screen::tests::env(&store));
            let ready = Ready { name: "a.png".into(), path: PathBuf::new(), thumb: PathBuf::new() };
            sleep.pictures = Arc::new(Pictures { ready: vec![ready; 1000], skipped: 1000, subfolders: 0 });
            errors.extend(fit(&t, screen, &store, sleep));
            errors.extend(fit(&t, screen, &store, sleep::SleepOptionsPage::new(super::screen::tests::env(&store))));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn summaries_follow_the_settings() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let is = |id: PageId, value: &str| assert_eq!(id.summary(&store), value, "{id:?}");
    let set = |change: fn(&mut Settings)| {
        store.update_settings(change).unwrap();
    };
    is(PageId::Text, "Literata, 10 pt");
    set(|s| (s.typography.font, s.typography.size_pt) = ("Bookerly".into(), 12.0));
    is(PageId::Text, "Bookerly, 12 pt");
    is(PageId::TapZones, "On");
    set(|s| s.tap_turns = false);
    is(PageId::TapZones, "Off");
    is(PageId::DarkMode, "Off");
    is(PageId::Hand, "Right");
    set(|s| s.set_hand(crate::store::Hand::Left));
    is(PageId::Hand, "Left");
    is(PageId::Refresh, "Never");
    set(|s| s.page_flash = 1);
    is(PageId::Refresh, "Every page");
    set(|s| s.page_flash = 7);
    is(PageId::Refresh, "Every 7 pages");
    is(PageId::TextFiles, "Over 50 KB");
    is(PageId::Home, "Recent books, stats");
    set(|s| s.home_reading_stats = false);
    is(PageId::Home, "Recent books");
    set(|s| s.home_recent_books = false);
    is(PageId::Home, "Current book only");
    is(PageId::Prelayout, "Automatic");
    is(PageId::ServerSettings, "Off");
    set(|s| s.progress_sync.on = true);
    is(PageId::ServerSettings, "BookOrbit");
    is(PageId::SleepOptions, "Shuffle · Fill · Transparent");
}

#[test]
fn back_on_pickers_shows_pressed_and_pops_on_lift() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
    let env = env(&store);
    let back_pt = back(&t).center();

    let mut pickers: Vec<(&str, Box<dyn Screen>)> = vec![
        ("SleepPicture", Box::new(sleep::SleepPictureScreen::new(&t, screen, env.clone()))),
        (
            "CatalogFolder",
            Box::new(catalogs::CatalogFolderScreen::new(PageId::CatalogFolder, &t, screen, store.clone(), None)),
        ),
    ];

    for (label, picker) in &mut pickers {
        let before = draw(picker.as_mut(), &t, screen);
        let mut redraw = false;
        let mut action = Action::None;
        with_cx(&t, screen, &mut redraw, |cx| {
            action = picker.on_gesture(Gesture::Down(back_pt), cx);
        });
        assert!(matches!(action, Action::None), "{label}: Down should not pop");
        assert!(redraw, "{label}: Down on Back should redraw for pressed feedback");
        let pressed = draw(picker.as_mut(), &t, screen);
        assert_ne!(before.raw(), pressed.raw(), "{label}: Back should draw pressed");

        let mut lift_action = Action::None;
        with_cx(&t, screen, &mut redraw, |cx| {
            lift_action = picker.on_gesture(Gesture::Tap(back_pt), cx);
        });
        assert!(matches!(lift_action, Action::Pop), "{label}: Tap on Back should pop");
    }
}
