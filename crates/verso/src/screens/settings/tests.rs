//! What holds across Settings: the tabs, Close and Back, every row's way in,
//! links from elsewhere, the rebuild after a turn, and the fit of every page
//! and panel on every screen in every language. What a panel saves is in
//! `tests/panels.rs`, search in `tests/search.rs`, both hands in
//! `tests/hands.rs`, typing a value in `tests/typing.rs`, and the user guide in
//! `tests/guide.rs`.
mod guide;
mod hands;
mod panels;
mod redraw;
mod search;
mod typing;

use std::path::PathBuf;
use std::sync::Arc;

use super::dictionaries::About;
use super::frame::SettingsFrame;
use super::model::{Kind, RowEvent, RowId};
use super::testing::{draw, env, tap, with_cx};
use super::*;
use crate::gfx::{ColorMode, TextRenderer};
use crate::screens::top_drawer::DrawerWorker;
use crate::screens::top_drawer::tests::FakeNet;
use crate::screens::{Action, RelayoutState};
use crate::store::{Hand, SleepShow, TranslateProvider};
use crate::ui::fit::SCREENS;
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::widget::DrawCx;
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
        this.frame = SettingsFrame::showing(&this.t, this.screen, env(store), Box::new(page));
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
        self.shown();
    }

    /// What the screen shows, drawn anew.
    pub(super) fn shown(&mut self) -> crate::gfx::Canvas {
        draw(&mut self.frame, &self.t, self.screen)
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
        let toast = super::testing::settle(&mut self.frame, &self.t, self.screen);
        self.draw();
        toast
    }

    /// Types `value` in the open field in place of what is there, and saves it.
    pub(super) fn type_and_save(&mut self, value: &str) -> Option<String> {
        use crate::platform::TextInput;
        let mut toast = None;
        for input in [TextInput::Clear, TextInput::Insert(value.into()), TextInput::Submit] {
            let (taken, said) = super::testing::type_text(&mut self.frame, &self.t, self.screen, input);
            assert!(taken, "a field is open");
            toast = said;
        }
        self.draw();
        toast
    }

    /// Types `words` in the field that finds something, and waits for what it
    /// finds.
    pub(super) fn type_words(&mut self, words: &str) {
        with_cx(&self.t, self.screen, &mut false, |cx| {
            assert!(self.frame.on_text_input(&crate::platform::TextInput::Insert(words.into()), cx));
            cx.now += crate::screens::SEARCH_DEBOUNCE;
            self.frame.on_tick(cx);
        });
        self.draw();
    }

    /// The next part of the list, or the first after the last.
    pub(super) fn turn_page(&mut self) {
        self.frame.turn_list();
        self.draw();
    }

    pub(super) fn close_panel(&mut self) {
        let beside = self.frame.panel().expect("a panel").rect();
        let x = if beside.x > self.screen.x { self.screen.x + 1 } else { self.screen.right() - 2 };
        self.tap(Rect::new(x, beside.y, 1, 1));
        assert!(self.frame.panel().is_none());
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
        self.frame.row_ids()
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
    // It opens again on the tab chosen last, not on one a link or Search led to.
    let opens = |b: &Bench| open_last(&b.t, b.screen, &env(&store)).name();
    assert_eq!(opens(&b), "General settings");
    b = Bench::new(&store, PageId::DarkMode);
    assert_eq!((b.frame.tab(), opens(&b)), (PageId::Screen, "General settings"));
    b.close_panel();
    b.tap(b.frame.nav_button(2));
    assert_eq!(opens(&b), PageId::Screen.log_name(), "a tap on the white tab counts");
    b.tap(b.frame.nav_button(4));
    b = Bench::searching(&store, "advanced");
    b.tap(b.frame.list().rect_of(|row| row.name == "Advanced").unwrap());
    b = Bench::searching(&store, "sync");
    b.tap(b.frame.list().rect_of(|row| row.name == "Sync").unwrap());
    assert_eq!((b.frame.tab(), opens(&b)), (PageId::Sync, "General settings"));
}

/// A sideways swipe turns the pages of a tab, then goes on to the tab beside
/// it, and stops at both ends.
#[test]
fn a_swipe_goes_on_to_the_next_tab() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    // Too small for some tabs.
    let mut b = Bench::new(&store, PageId::Reading);
    (b.t, b.screen) = (Theme::for_dpi(167), Rect::new(0, 0, 800, 600));
    b.frame = SettingsFrame::at(&b.t, b.screen, env(&store), PageId::Reading);
    b.draw();
    let swipe = |b: &mut Bench, dir| {
        let at = b.screen.center();
        b.gesture(Gesture::Swipe { dir, from: at, to: at });
    };
    let at = |b: &Bench| (b.frame.tab(), b.frame.list().page, b.frame.list().pages());
    let mut there = vec![at(&b)];
    for _ in 0..30 {
        swipe(&mut b, Direction::Left);
        there.push(at(&b));
    }
    there.dedup();
    let every: Vec<_> = PageId::TABS
        .into_iter()
        .flat_map(|tab| {
            let pages = there.iter().find(|(shown, ..)| *shown == tab).expect("each tab").2;
            (0..pages).map(move |page| (tab, page, pages))
        })
        .collect();
    assert_eq!(there, every, "each page of each tab, once");
    assert!(every.len() > PageId::TABS.len(), "a tab has more than one page");
    assert_eq!(open_last(&b.t, b.screen, &env(&store)).name(), PageId::General.log_name());
    let mut back = vec![at(&b)];
    for _ in 0..30 {
        swipe(&mut b, Direction::Right);
        back.push(at(&b));
    }
    back.dedup();
    back.reverse();
    assert_eq!(back, every, "and all of them back");

    // A quick one has no move before it: the row it began on lets go.
    let mut b = Bench::new(&store, PageId::Reading);
    let still = b.frame.list().pressed();
    b.gesture(Gesture::Down(b.frame.control("by_tap").center()));
    assert!(b.frame.list().pressed() != still);
    swipe(&mut b, Direction::Right);
    assert!(b.frame.list().pressed() == still, "stopped at the first tab");

    // Not beside a panel, on a page behind a row, or on a tab that Search found.
    b.press("by_tap");
    swipe(&mut b, Direction::Left);
    assert_eq!((b.frame.name(), b.frame.tab()), (PageId::TapZones.log_name(), PageId::Reading));
    let mut found = Bench::searching(&store, "sync");
    found.tap(found.frame.list().rect_of(|row| row.name == "Sync").unwrap());
    for (b, tab) in [(&mut Bench::new(&store, PageId::Advanced), PageId::General), (&mut found, PageId::Sync)] {
        let name = b.frame.name();
        for dir in [Direction::Left, Direction::Right] {
            (0..5).for_each(|_| swipe(b, dir));
            assert_eq!((b.frame.name(), b.frame.tab()), (name, tab));
        }
    }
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
    assert_eq!(b.frame.name(), "Tapping the page");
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

/// Every page and panel opens from the row that links to it.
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
    for id in PageId::ALL {
        assert_eq!(id.parent().is_none(), PageId::TABS.contains(&id), "{id:?}");
        let Some(parent) = id.parent() else { continue };
        let mut b = Bench::new(&store, parent);
        // The pictures to choose from open from a panel's tile.
        if id == PageId::SleepPicture {
            b.press("sleep_pictures");
        }
        let row = b.frame.list().rect_of(|row| row.opens == Some(id));
        let action = match row {
            None if id == PageId::SleepPicture => b.press("picture"),
            row => b.tap(row.unwrap_or_else(|| panic!("no row for {id:?}"))).0,
        };
        assert!(matches!(action, Action::None), "{id:?}");
        assert_eq!(b.frame.name(), id.log_name());
        assert_eq!(b.frame.panel().is_some(), id.shape() == Shape::Panel, "{id:?}");
    }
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
        (Tile::Sleep, PageId::Screen, Some(PageId::SleepShow)),
        (Tile::Ssh, PageId::General, None),
    ] {
        let id = tile.settings_page().unwrap();
        let frame = SettingsFrame::at(&t, screen, env.clone(), id);
        assert_eq!((frame.tab(), frame.panel().map(|p| p.page.id())), (tab, panel), "{tile:?}");
        if tile == Tile::Ssh {
            assert_eq!(frame.name(), "Advanced");
        }
    }
    for tile in [Tile::Transfer, Tile::Calibre] {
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
        SettingsScreen::DictionaryPack("en-wordnet".into()),
        SettingsScreen::Guide("home".into()),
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
    assert_eq!(simulator_stack("settings/sleep-picture"), pages(&[SleepPicture]));
    assert_eq!(simulator_stack("settings/guide/home"), Some(vec![SettingsScreen::Guide("home".into())]));
    let search = SettingsScreen::Search { query: String::new(), tab: Reading, panel: None };
    assert_eq!(simulator_stack("settings/search"), Some(vec![search]));
    assert_eq!(simulator_stack("settings/nowhere"), None);
}

/// A list turned to a later part comes back at the row that was on top, under
/// an open panel and in Search too, and turning there and back again ends
/// where it began.
#[test]
fn a_turned_list_stays_at_its_row() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let env = env(&store);
    // A 6" Kindle, and one that shows less.
    for dpi in [167, 230] {
        turned_lists_stay(&env, &Theme::for_dpi(dpi));
    }
}

fn turned_lists_stay(env: &Env, t: &Theme) {
    let (upright, wide) = (Rect::new(0, 0, 600, 800), Rect::new(0, 0, 800, 600));
    let frame = |at: &SettingsScreen, screen| {
        let mut frame = SettingsFrame::new(t, screen, env.clone(), at);
        draw(&mut frame, t, screen);
        frame
    };
    let state = |frame: &SettingsFrame| {
        let mut state = RelayoutState::default();
        frame.relayout_state(&mut state);
        state.settings.remove(0)
    };
    let search = SettingsScreen::Search { query: "e".into(), tab: PageId::Library, panel: None };
    let alone = SettingsScreen::Alone(Box::new(PageId::Advanced.into()));
    let pages = PageId::ALL.into_iter().filter(|id| id.shape() != Shape::Panel);
    let mut turned = 0;
    for at in pages.map(SettingsScreen::Page).chain([search, alone]) {
        let mut before = frame(&at, upright);
        for _ in 1..before.list().pages() {
            before.turn_list();
            draw(&mut before, t, upright);
            let page = before.list().page;
            let Some(top) = before.list().top_row() else { panic!("{at:?}: no row on page {page}") };
            let there = frame(&state(&before), wide);
            assert!(there.list().rect_of(|row| top.is(row)).is_some(), "{at:?}: page {page}, turned");
            let back = frame(&state(&there), upright);
            assert_eq!(back.list().page, page, "{at:?}: turned back");
            turned += 1;
        }
    }
    assert!(turned > 1, "only {turned} lists had more than one part");
    // Under a panel: a row further on opened it.
    let mut b = frame(&PageId::Advanced.into(), upright);
    while b.list().rect_of(|row| row.opens == Some(PageId::Prelayout)).is_none() {
        b.turn_list();
        draw(&mut b, t, upright);
    }
    let row = b.list().rect_of(|row| row.opens == Some(PageId::Prelayout)).unwrap();
    tap(&mut b, t, upright, row);
    assert!(b.panel().is_some());
    let there = frame(&state(&b), wide);
    assert!(there.panel().is_some() && there.list().rect_of(|row| row.opens == Some(PageId::Prelayout)).is_some());
}

/// A reset or a report whose page closed before it was done is told of all the
/// same.
#[test]
fn what_a_closed_page_started_is_told_of() {
    use crate::screens::unheard;
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let told = |b: &Bench| {
        assert!(unheard::any(), "left to the app");
        for _ in 0..1000 {
            let toast = with_cx(&b.t, b.screen, &mut false, |cx| {
                unheard::tell(cx);
            });
            if !unheard::any() {
                return toast.expect("a toast");
            }
            assert_eq!(toast, None);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("it ends");
    };
    let mut b = Bench::new(&store, PageId::Home);
    b.press("reset_stats");
    let page: &dyn std::any::Any = b.frame.panel().expect("a panel").page.as_ref();
    let question = page.downcast_ref::<library::HomePage>().and_then(|home| home.question()).expect("it asks");
    let yes = question.answers()[0].rect();
    b.tap(yes);
    b.close_panel();
    assert_eq!(told(&b), "Reading stats reset");
    let mut b = Bench::new(&store, PageId::Help);
    b.press("report");
    crate::report::platform_logged();
    b.tap(b.frame.back_button());
    assert!(told(&b).starts_with("Report saved: "));
    // Without an answer yet to wait for, nothing is left.
    b.frame = SettingsFrame::at(&b.t, b.screen, env(&store), PageId::Help);
    drop(b);
    assert!(!unheard::any());
}

/// A saved report says which file to send, where, and that it is public there,
/// until OK.
#[test]
fn a_saved_report_says_where_to_send_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(&store(&dir), PageId::Help);
    b.press("report");
    crate::report::platform_logged();
    assert_eq!(b.settle(), None, "no toast");
    let saved = |b: &Bench| {
        let page: &dyn std::any::Any = b.frame.top_page().expect("a page");
        page.downcast_ref::<help::HelpPage>().expect("Help").saved().map(|saved| (saved.words().clone(), saved.ok()))
    };
    let ([_, address, attach], ok) = saved(&b).expect("the panel");
    assert_eq!(address, "github.com/yurasmetanka/Verso/issues/new");
    assert!(attach.contains("verso/reports/report-"), "{attach}");
    assert!(attach.contains("anyone can read"), "it is public: {attach}");
    b.tap(ok);
    assert!(saved(&b).is_none());
}

/// The names of everything `settings.json` can hold, also what is left out of
/// it while it isn't set.
fn setting_names() -> &'static [&'static str] {
    use serde::de::{Deserialize, Deserializer, Visitor, value::Error};
    struct Names<'a>(&'a mut &'static [&'static str]);
    impl<'de> Deserializer<'de> for Names<'_> {
        type Error = Error;
        fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
            Err(serde::de::Error::custom("only the names"))
        }
        fn deserialize_struct<V: Visitor<'de>>(
            self,
            _: &'static str,
            names: &'static [&'static str],
            visitor: V,
        ) -> Result<V::Value, Error> {
            *self.0 = names;
            self.deserialize_any(visitor)
        }
        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit
            unit_struct newtype_struct seq tuple tuple_struct map enum identifier ignored_any
        }
    }
    let mut names: &[&str] = &[];
    Settings::deserialize(Names(&mut names)).unwrap_err();
    assert!(!names.is_empty(), "`Settings` doesn't read as a struct with fields any more");
    names
}

/// The names of the settings that `store` has saved since `before`.
fn changed_since(before: &serde_json::Value, store: &Store) -> Vec<String> {
    let after = serde_json::to_value(store.settings()).unwrap();
    let new = after.as_object().unwrap().iter().filter(|(key, value)| before.get(key.as_str()) != Some(value));
    new.map(|(key, _)| key.clone()).collect()
}

/// Taps all over `area`, down and back up, until a tap saves a setting: what
/// it saved. Up as well, since the button for a picked quick settings tile is
/// between those in the panel and the others.
fn tap_until_saved(store: &Store, t: &Theme, area: Rect, mut touch: impl FnMut(Gesture, &mut EventCx)) -> Vec<String> {
    let before = serde_json::to_value(store.settings()).unwrap();
    let step = t.target as usize / 2;
    let down = (area.y..area.bottom())
        .step_by(step)
        .flat_map(|y| (area.x..area.right()).step_by(step).map(move |x| crate::geom::Point::new(x, y)));
    let spots: Vec<_> = down.collect();
    for &at in spots.iter().chain(spots.iter().rev()) {
        with_cx(t, area, &mut false, |cx| {
            touch(Gesture::Down(at), cx);
            touch(Gesture::Tap(at), cx);
        });
        let changed = changed_since(&before, store);
        if !changed.is_empty() {
            return changed;
        }
    }
    Vec::new()
}

/// The settings that the rows of the five pages and their panels change, and
/// the pages without rows. A setting they no longer reach is missing from what
/// they changed, and a new one from both lists.
#[test]
fn every_setting_can_still_be_changed() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = vec![crate::document::FontFace { name: "Bookerly".into(), file: Some("/fonts/Bookerly.ttf".into()) }];
    let folders = ["Books", "More"].map(|name| dir.path().join(name));
    folders.iter().for_each(|folder| std::fs::create_dir(folder).unwrap());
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
    store.update_settings(|s| s.library_folders = Some(folders.into())).unwrap();
    let mut changed = std::collections::BTreeSet::new();
    let mut walk = |store: &Store, goal_kind| {
        let env = env(store);
        // Off, the server's panel has only its servers to choose.
        store.update_settings(|s| s.progress_sync.on = true).unwrap();
        for id in PageId::ALL {
            // Closed, Folders lists none.
            let mut page = id.frame_page(&t, screen, &env, id == PageId::LibraryFolders);
            if id == PageId::Home {
                with_cx(&t, screen, &mut false, |cx| {
                    page.on_row("daily_goal", RowEvent::Tap, cx);
                });
            }
            let rows: Vec<_> = page.sections().into_iter().flat_map(|s| s.rows).collect();
            for row in rows {
                let events = match row.kind {
                    // The device's own, or the page's, not saved here.
                    Kind::Switch { .. } if matches!(row.id, "wifi" | "ssh" | "repeat") => continue,
                    Kind::Switch { on } => vec![RowEvent::Switch(!on), RowEvent::Switch(on)],
                    // Each kind of goal has its own amount.
                    Kind::Choice { .. } if row.id == "goal_kind" => vec![RowEvent::Choose(goal_kind)],
                    Kind::Choice { options, .. } => (0..options.len()).map(RowEvent::Choose).collect(),
                    Kind::Stepper { .. } => vec![RowEvent::Step(Step::More), RowEvent::Release],
                    _ => continue,
                };
                let mut any = false;
                for event in events {
                    // Wi-Fi switches in the background, and its row waits for it.
                    while page.busy() {
                        std::thread::sleep(std::time::Duration::from_millis(1));
                        with_cx(&t, screen, &mut false, |cx| page.on_background(cx));
                    }
                    let before = saved(store);
                    with_cx(&t, screen, &mut false, |cx| {
                        page.on_row(row.id, event, cx);
                    });
                    let new = changed_since(&before, store);
                    any |= !new.is_empty();
                    changed.extend(new);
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
    // The pages that draw their own controls, and the choices of a folder.
    let worker = crate::library::worker::Worker::stub();
    store.install_library_worker(&worker);
    let picture = crate::library::sleep::Ready { name: "a.png".into(), path: PathBuf::new(), thumb: PathBuf::new() };
    worker.set_sleep_pictures(crate::library::sleep::Pictures { ready: vec![picture], ..Default::default() });
    let env = env(&store);
    for id in PageId::ALL {
        // Closed, these list none.
        let folders = matches!(id, PageId::CatalogFolder | PageId::CalibreFolder);
        let mut page = id.frame_page(&t, screen, &env, folders);
        let new = if folders {
            let before = saved(&store);
            for row in page.sections().into_iter().flat_map(|s| s.rows) {
                with_cx(&t, screen, &mut false, |cx| {
                    page.on_row(row.id, RowEvent::Tap, cx);
                });
            }
            changed_since(&before, &store)
        } else if page.fill().is_some() {
            page.place_fill(screen, screen, &t);
            // Some know where their buttons are only when they are drawn.
            let mut canvas = crate::gfx::Canvas::new(screen.w as u32, screen.h as u32);
            let (mut text, mut icons) = (TextRenderer::new(), crate::gfx::IconRenderer::default());
            tap_until_saved(&store, &t, screen, |g, cx| {
                if matches!(g, Gesture::Down(_)) {
                    page.draw_fill(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut vec![]));
                }
                page.fill_gesture(&g, cx);
            })
        } else {
            continue;
        };
        assert!(!new.is_empty(), "nothing on {id:?} changes a setting");
        changed.extend(new);
    }
    let expected = "amazon_books amazon_progress auto_rotate bookmark_corner calibre catalog_folder check_updates \
         confirm_exit daily_goal_kind \
         daily_reading_goal_mins daily_reading_goal_pages dark_chapter_flash dark_full_updates dark_mode \
         dark_page_flash dark_pictures deep_blacks dictionary_size_pt double_tap_turn drawer_tiles fast_page_turns folder_preview font_hinting \
         format_tags hand hanging_punctuation hide_notes highlight home_reading_stats home_recent_books \
         keyboard_layouts koreader_progress language library_folders library_progress_by_length library_progress_style orientation \
         page_animation page_chars page_flash page_layout page_numbers prelayout progress_sync reading_mark rtl_page_turns screen_flash \
         series_badges show_store_books skip_hidden sleep_background sleep_cover_background sleep_cover_fit \
         sleep_fit sleep_line sleep_line_progress sleep_line_texts sleep_order sleep_picture sleep_show stop_kindle_store stretch_covers swap_page_buttons swipe_flashes \
         tap_turns tap_zones text_files text_shaping transfer_code translate_provider typography ui_font wifi_auto";
    let changed: Vec<_> = changed.iter().map(String::as_str).collect();
    let missing: Vec<_> = expected.split_whitespace().filter(|key| !changed.contains(key)).collect();
    assert_eq!(missing, Vec::<&str>::new(), "changed: {changed:?}");
    let elsewhere = [
        // Quick settings and the light beside a page.
        "auto_brightness",
        "light",
        // A lookup.
        "lookup_tall",
        "translate_language",
        // Library's own panels.
        "library_sort",
        "library_view",
        // Typed in Translate (`tests/typing.rs`).
        "deepl_api_key",
        // Five taps on the version in Updates.
        "developer",
        // Only in the file itself.
        "hostname",
        "text_files_min_kb",
        // What Verso notes for itself.
        "exit_tile_offered",
        "setup_done",
        "untested_seen",
        // Read from old files, never written.
        "footer",
        "library_folder",
    ];
    let listed = |name: &&str| expected.split_whitespace().chain(elsewhere).any(|known| known == *name);
    let unlisted: Vec<_> = setting_names().iter().copied().filter(|name| !listed(name)).collect();
    assert_eq!(unlisted, Vec::<&str>::new(), "a new setting: say above where the reader changes it");
    let both: Vec<_> = elsewhere.into_iter().filter(|name| changed.contains(name)).collect();
    assert_eq!(both, Vec::<&str>::new(), "a page changes them after all");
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
    let details = [
        About::Dictionary { set: "default".into(), dictionary: "Oxford.ifo".into() },
        About::Folder("verso".into()),
        About::WordForms("de".into()),
        About::WordForms("fr".into()),
        About::WordForms("it".into()),
        About::WordForms("ru".into()),
    ];
    crate::dictionary::install_hunspell_fixture(&store.hunspell_dir(), "de_DE");
    crate::dictionary::write_hunspell(&store.hunspell_dir(), "de_AT", "SET UTF-8\n", "1\nWort\n");
    crate::dictionary::write_hunspell(&store.hunspell_dir(), "fr_FR", "SET KOI8-R\n", "1\nmot\n");
    crate::dictionary::write_hunspell(&store.hunspell_dir(), "it_IT", "SET UTF-8\n", "no count\n");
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
        SettingsScreen::AddFolder { to: AddTo::Library, at: None },
        SettingsScreen::AddFolder { to: AddTo::Dictionaries, at: None },
    ];
    let pages = PageId::ALL.into_iter().map(SettingsScreen::from).chain(of_one);
    let pages = pages.chain(details.map(SettingsScreen::DictionaryDetails));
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

/// The pages of the frame in the states the walk above doesn't meet: an update
/// ready, one from a file with a line for each kind of refused file, the longest
/// readings a device gives, and a thousand sleep pictures with a long name.
#[test]
fn pages_fit_in_their_fullest_states() {
    use crate::library::sleep::{Pictures, Ready};
    use verso_update::files::Reason::*;
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let worker = crate::library::worker::Worker::stub();
    store.install_library_worker(&worker);
    let picture = Ready { name: "a.png".into(), path: PathBuf::new(), thumb: PathBuf::new() };
    worker.set_sleep_pictures(Pictures { ready: vec![picture; 1000], skipped: 1000, subfolders: 1 });
    store
        .update_settings(|s| {
            (s.sleep_show, s.sleep_order) = (SleepShow::Pictures, crate::store::SleepOrder::Selected);
            s.sleep_picture = Some("صورة-ذات-اسم-عربي-طويل-جداً-للاختبار-في-صف-الصورة-المحددة.png".into());
        })
        .unwrap();
    let refused = [OlderVersion, NotReleaseZip, NeedsNewer, NotSigned, Damaged]
        .map(|reason| ("verso-10.12.3-kobo-copy-of-the-release-zip.zip", reason));
    let mut text = TextRenderer::new();
    let mut errors = Vec::new();
    for &l10n in crate::i18n::locales() {
        store.update_settings(|s| s.language = l10n.code().into()).unwrap();
        for (w, h, dpi) in SCREENS {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            let env = env(&store);
            let mut pages: Vec<Box<dyn Page>> =
                vec![Box::new(about::AboutPage::new(env.clone()).with_longest_readings())];
            let mut status = store.updates().status();
            let go_back = Some(("0.2.0".parse().unwrap(), "0.1.0".parse().unwrap()));
            for (available, file) in [
                (Some(offer()), None),
                (None, Some(crate::screens::update::sample_file(&[], &[], &refused))),
                (None, None),
            ] {
                (status.state.available, status.file) = (available, file);
                let mut updates = updates::UpdatesPage::new(env.clone());
                updates.set_status(status.clone(), go_back.clone());
                pages.push(Box::new(updates));
            }
            let mut frames: Vec<_> =
                pages.into_iter().map(|page| SettingsFrame::showing(&t, screen, env.clone(), page)).collect();
            frames.extend(
                [PageId::Screen, PageId::SleepPictures].map(|id| SettingsFrame::at(&t, screen, env.clone(), id)),
            );
            for mut frame in frames {
                let found = frame.fit_errors(&mut text, &t);
                errors.extend(found.into_iter().map(|e| format!("[{}] {} {w}x{h}: {e}", l10n.code(), frame.name())));
            }
        }
    }
    assert!(errors.is_empty(), "{} errors:\n{}", errors.len(), errors.join("\n"));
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
    is(PageId::Home, "Recent books, stats");
    set(|s| s.home_reading_stats = false);
    is(PageId::Home, "Recent books");
    set(|s| s.home_recent_books = false);
    is(PageId::Home, "Current book only");
    is(PageId::Prelayout, "Automatic");
    is(PageId::ServerSettings, "Off");
    set(|s| s.progress_sync.on = true);
    is(PageId::ServerSettings, "BookOrbit");
}

/// Every page and panel, with all the rows a device can have, and Search.
pub(in crate::screens) fn wide_fills(t: &Theme, screen: Rect, hand: Hand) -> Vec<crate::ui::fit::Fills> {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir).with_page_buttons(true).with_frame_tap(true).with_page_animation(true);
    let store = store.with_accelerometer(true).with_color(ColorMode::Color32);
    store.update_settings(|s| (s.developer, _) = (true, s.set_hand(hand))).unwrap();
    super::dictionaries::tests::install(&store.dictionary_dir(), &["Oxford", "Webster", "Collins"]);
    let mut all = Vec::new();
    let mut add = |name: &str, mut frame: SettingsFrame| {
        let mut fills = crate::ui::fit::drawn(name, t, screen, |cx| frame.draw(cx));
        fills.buttons.sort_by_key(|r| (r.y, r.x));
        all.push(fills);
        all.push(frame.tappable_fills(name, &mut TextRenderer::new(), t));
    };
    for id in PageId::ALL {
        add(&format!("Settings {id:?}"), SettingsFrame::at(t, screen, env(&store), id));
    }
    add("Settings search", SettingsFrame::searching(t, screen, env(&store), PageId::Reading, "page", None));
    all
}
