use std::sync::Arc;
use std::time::Duration;

use super::goal::{goal_label, stepped_goal};
use super::*;
use crate::geom::Point;
use crate::gfx::{Canvas, IconRenderer, TextRenderer};
use crate::library::{Book, LibraryIndex};
use crate::platform::{KeyAction, RefreshMode, Update};
use crate::stats::aggregate::{Goal, Measure, Years};
use crate::stats::store::{self as files, ReadingSession, Year};
use crate::store::{GoalKind, Hand};
use crate::ui::damage::{FrameDiff, plan};
use crate::ui::theme::PAPER;

mod fit;
pub(in crate::screens) use fit::fit_samples;

const PORTRAIT: Rect = Rect::new(0, 0, 1236, 1648);
const LANDSCAPE: Rect = Rect::new(0, 0, 1648, 1236);

/// A waker for screens whose reads the test takes in itself.
fn no_wake() -> Waker {
    Waker::new(|| {})
}

fn day(text: &str) -> Day {
    Day::parse(text).unwrap()
}

/// A Reading Stats screen on Tuesday 1 December 2026 over sessions of
/// `(book, date, minutes)` and `books.json` records of `(book, title,
/// finished dates)`; books whose title starts with "Gone" have no reading
/// state, as if deleted in Verso.
struct Test {
    s: StatsScreen,
    t: Theme,
    screen: Rect,
    canvas: Canvas,
    text: TextRenderer,
    icons: IconRenderer,
    hints: Vec<Update>,
    /// Whether the last event asked for a redraw, and what its toast said.
    redrawn: bool,
    toast: Option<String>,
    _dir: tempfile::TempDir,
}

type Session<'a> = (&'a str, &'a str, u64);
type Record<'a> = (&'a str, &'a str, &'a [&'a str]);

impl Test {
    fn new(sessions: &[Session], records: &[Record]) -> Self {
        Self::on(PORTRAIT, sessions, records)
    }

    fn on(screen: Rect, sessions: &[Session], records: &[Record]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().to_path_buf());
        write_files(&store, sessions, records);
        let t = Theme::for_dpi(300);
        let today = Some(day("2026-12-01"));
        let s = StatsScreen::load_l10n(&t, screen, store, no_wake(), today, L10n::default());
        let canvas = Canvas::new(screen.w as u32, screen.h as u32);
        let (text, icons) = (TextRenderer::new(), IconRenderer::default());
        let mut test =
            Self { s, t, screen, canvas, text, icons, hints: Vec::new(), redrawn: false, toast: None, _dir: dir };
        test.draw();
        test
    }

    fn draw(&mut self) {
        self.canvas.fill(PAPER);
        self.hints.clear();
        let Self { s, t, canvas, text, icons, hints, .. } = self;
        s.draw(&mut DrawCx::english(canvas, text, icons, t, hints));
    }

    fn with_cx<R>(&mut self, now: Instant, f: impl FnOnce(&mut StatsScreen, &mut EventCx) -> R) -> R {
        let mut toast = None;
        self.redrawn = false;
        let mut cx = EventCx {
            theme: &self.t,
            screen: self.screen,
            now,
            toast: &mut toast,
            forced: &mut Vec::new(),
            needs_redraw: &mut self.redrawn,
            swipe: &mut None,
            battery: None,
            dark: false,
            l10n: L10n::default(),
        };
        let out = f(&mut self.s, &mut cx);
        self.toast = toast.map(|toast| toast.text);
        out
    }

    /// Takes in what the threads that wake the UI through `woke` bring, until
    /// nothing is read or reset. What the toasts said.
    fn settle(&mut self, woke: &Receiver<()>) -> Vec<String> {
        let mut toasts = Vec::new();
        while self.s.loading.is_some() || self.s.resetting.running() {
            woke.recv_timeout(Duration::from_secs(10)).expect("the thread wakes the UI when done");
            self.with_cx(Instant::now(), |s, cx| s.on_background(cx));
            toasts.extend(self.toast.take());
        }
        toasts
    }

    fn gesture(&mut self, g: Gesture) -> Action {
        self.with_cx(Instant::now(), |s, cx| s.on_gesture(g, cx))
    }

    /// A tap, and the drawing that lays out what it opened.
    fn tap(&mut self, p: Point) -> Action {
        self.gesture(Gesture::Down(p));
        let action = self.gesture(Gesture::Tap(p));
        self.draw();
        action
    }

    fn swipe(&mut self, dir: Direction, x: i32) {
        let from = Point::new(x, 900);
        let to = match dir {
            Direction::Left => Point::new(x - 300, 900),
            Direction::Right => Point::new(x + 300, 900),
            _ => Point::new(x, 500),
        };
        self.gesture(Gesture::Down(from));
        self.gesture(Gesture::Swipe { dir, from, to });
        // Long after the swipe, so its panel takes touches.
        if let Some(panel) = &mut self.s.panel {
            panel.settle();
        }
        self.draw();
    }

    fn key(&mut self, key: KeyAction) {
        self.with_cx(Instant::now(), |s, cx| s.on_key(key, cx));
        self.draw();
    }

    fn open(&mut self, tab: Tab) {
        self.tap(self.s.tabs.tab_rect(tab).center());
        assert_eq!(self.s.tabs.open, tab);
    }

    /// Taps ‹ or ›.
    fn arrow(&mut self, later: bool) {
        let arrows = self.s.header.arrow_rects(&self.t);
        self.tap(arrows[usize::from(later)].center());
    }

    fn targets(&self) -> Vec<(Rect, Hit)> {
        let (v, t) = (self.s.view(), &self.t);
        match self.s.tabs.open {
            Tab::Week => week::targets(t, &v, self.s.week),
            Tab::Month => month::targets(t, &v, self.s.month),
            Tab::Year => year::targets(t, &v, self.s.year),
            Tab::AllTime => all_time::targets(t, &v),
            Tab::Books => books::targets(t, &v, self.s.page),
        }
    }

    /// Taps what opens `hit` on the page.
    fn tap_hit(&mut self, hit: &Hit) {
        let found = self.targets().into_iter().find(|(_, h)| h == hit);
        self.tap(found.unwrap_or_else(|| panic!("{hit:?} on the page")).0.center());
    }

    fn panel(&self) -> &Panel {
        self.s.panel.as_ref().expect("a panel")
    }

    /// The middle of the open question's answers.
    fn answers(&self) -> [Point; 2] {
        let question = self.s.confirm.as_ref().expect("asks first");
        [0, 1].map(|i| question.answers()[i].rect().center())
    }

    fn tap_tile(&mut self, what: &Do) -> Action {
        let tile = self.panel().tile(what).unwrap_or_else(|| panic!("a tile for {what:?}"));
        self.tap(tile.center())
    }

    fn kind(&self) -> Option<Kind> {
        self.s.panel.as_ref().map(|p| p.kind.clone())
    }

    fn title(&mut self) -> String {
        self.draw();
        self.s.header.title.clone()
    }

    fn set_library(&mut self, books: Vec<Book>) {
        let index = LibraryIndex { version: LibraryIndex::VERSION, books, empty_folders: Vec::new() };
        self.s.shelf.set_library(Some(Arc::new(index)));
        self.draw();
    }

    fn saved_goal(&self) -> (GoalKind, u32, u32) {
        let s = Store::at(self.s.store.root()).settings();
        (s.daily_goal_kind, s.daily_reading_goal_mins, s.daily_reading_goal_pages)
    }
}

/// The statistics files and reading states a screen reads.
fn write_files(store: &Store, sessions: &[Session], records: &[Record]) {
    let dir = store.root();
    let mut books = files::Books::default();
    for &(id, title, dates) in records {
        let finished_dates = dates.iter().map(|d| d.to_string()).collect();
        let finished = !dates.is_empty();
        let record = files::BookRecord { title: title.into(), finished, finished_dates, ..Default::default() };
        books.books.insert(id.into(), record);
        if !title.starts_with("Gone") {
            store.save_book(id, &crate::store::BookState { progress: 6_400, ..Default::default() }).unwrap();
        }
    }
    std::fs::create_dir_all(files::dir(&dir)).unwrap();
    crate::store::atomic(&files::dir(&dir).join("books.json"), &books).unwrap();
    let mut years: std::collections::BTreeMap<i32, Year> = Default::default();
    for (i, &(book, date, mins)) in sessions.iter().enumerate() {
        let start = day(date).start(0) + 9 * 3600 + i as u64 * 60;
        let session = ReadingSession {
            id: i as u64,
            book_id: book.into(),
            date: date.into(),
            start,
            end: start + mins * 60,
            secs: mins * 60,
            pages: mins,
            ..Default::default()
        };
        years.entry(day(date).year()).or_default().sessions.push(session);
    }
    for (year, file) in years {
        crate::store::atomic(&files::dir(&dir).join(format!("{year}.json")), &file).unwrap();
    }
}

/// An empty screen laid out for `screen`, for fit checks: nothing is ever
/// read or written in its folder.
fn sample(t: &Theme, screen: Rect, l10n: L10n) -> StatsScreen {
    let store = Store::at(std::env::temp_dir().join("verso-stats-fit-never-written"));
    StatsScreen::load_l10n(t, screen, store, no_wake(), Some(day("2026-12-01")), l10n)
}

#[test]
fn periods_step_back_to_the_first_day_read_and_never_past_today() {
    let mut x = Test::new(&[("a", "2025-06-15", 45), ("a", "2026-11-29", 60), ("a", "2026-12-01", 20)], &[]);
    let dates = |x: &Test| x.s.header.dates.clone().map(|d| (d.label, d.earlier, d.later));
    assert_eq!((x.title(), dates(&x)), ("This week".into(), Some(("30 Nov – 6 Dec".into(), true, false))));
    x.arrow(true);
    assert_eq!(x.title(), "This week", "never past it");
    x.arrow(false);
    assert_eq!((x.title(), dates(&x)), ("Last week".into(), Some(("23 – 29 Nov".into(), true, true))));
    // A swipe and the page buttons do what the arrows do.
    x.swipe(Direction::Right, 600);
    assert_eq!(x.title(), "2 weeks ago");
    x.key(KeyAction::PageNext);
    x.swipe(Direction::Left, 800);
    assert_eq!(x.title(), "This week");
    x.open(Tab::Month);
    assert_eq!((x.title(), dates(&x)), ("December".into(), Some(("2026".into(), true, false))));
    assert_eq!(words::month_name(x.s.month, crate::i18n::locale("uk")), "Грудень", "a capital in a title");
    x.open(Tab::Year);
    x.arrow(false);
    assert_eq!((x.title(), dates(&x)), ("Last year".into(), Some(("2025".into(), false, true))), "the first year read");
    x.arrow(false);
    assert_eq!(x.title(), "Last year");
    x.open(Tab::AllTime);
    assert_eq!((x.title(), dates(&x)), ("All time".into(), None));
    x.open(Tab::Year);
    assert_eq!(x.title(), "Last year", "each tab keeps its place");
}

#[test]
fn days_months_and_years_open_from_the_pages() {
    let sessions = [("a", "2025-06-15", 45), ("b", "2026-11-26", 30), ("a", "2026-11-26", 20), ("a", "2026-12-01", 15)];
    let mut x = Test::new(&sessions, &[("a", "Emma", &[]), ("b", "Kim", &[])]);
    // All time → 2025 → June → the 15th → its book.
    x.open(Tab::AllTime);
    x.tap_hit(&Hit::Year(day("2025-01-01")));
    assert_eq!(x.title(), "Last year");
    // A finger is taller than the row: just above it is still June.
    let row = x.targets()[0].0;
    assert_eq!(x.targets()[0].1, Hit::Month(day("2025-06-01")));
    x.tap(Point::new(row.center().x, row.y - 2));
    assert_eq!(x.title(), "June");
    let days: Vec<_> = x.targets().into_iter().map(|(_, hit)| hit).collect();
    assert_eq!(days, [Hit::Day(day("2025-06-15"))], "days without reading open nothing");
    x.tap_hit(&days[0]);
    assert_eq!(x.kind(), Some(Kind::Day(day("2025-06-15"))));
    // Under a panel the page's buttons only turn the panel's pages, and a tap
    // beside it only closes it.
    x.key(KeyAction::PagePrev);
    assert_eq!(x.title(), "June");
    x.tap(x.s.tabs.tab_rect(Tab::Week).center());
    assert_eq!((x.kind(), x.s.tabs.open), (None, Tab::Month));
    // A day with two books lists them by time.
    x.open(Tab::Week);
    x.arrow(false);
    x.tap_hit(&Hit::Day(day("2026-11-26")));
    let second = x.panel().row(1).center();
    x.tap(second);
    assert_eq!(x.kind(), Some(Kind::Book("a".into())));
}

/// Back is in the corner at the hand and leads to the day as it was; a book
/// opened from the page has none.
#[test]
fn a_days_book_goes_back_to_the_day() {
    let ids: Vec<String> = (0..6).map(|i| format!("b{i}")).collect();
    let sessions: Vec<_> = ids.iter().map(|id| (id.as_str(), "2026-12-01", 20)).collect();
    let the_day = Some(Kind::Day(day("2026-12-01")));
    for (screen, hand, tab) in [
        (PORTRAIT, Hand::Right, Tab::Week),
        (PORTRAIT, Hand::Left, Tab::Month),
        (LANDSCAPE, Hand::Right, Tab::Month),
        (LANDSCAPE, Hand::Left, Tab::Week),
    ] {
        let at = format!("{screen:?} {hand:?} {tab:?}");
        let mut x = Test::on(screen, &sessions, &[]);
        x.s.store.update_settings(|s| s.set_hand(hand)).unwrap();
        if x.s.tabs.open != tab {
            x.open(tab);
        }
        x.tap_hit(&Hit::Day(day("2026-12-01")));
        x.key(KeyAction::PageNext);
        let (page, side) = (x.panel().page, x.panel().side);
        assert_eq!((page, side), (1, Side::of_hand(hand)), "{at}");
        x.tap(x.panel().row(0).center());
        assert!(matches!(x.kind(), Some(Kind::Book(_))), "{at}");
        let (back, reset, panel) =
            (x.panel().tile(&Do::Back).expect(&at), x.panel().tile(&Do::Reset).expect(&at), x.panel().rect());
        let pad = x.t.sizes.pad_panel;
        match side {
            Side::Left => assert!(back.x == panel.x + pad && back.right() < reset.x, "{at}"),
            Side::Right => assert!(back.right() == panel.right() - pad && reset.right() < back.x, "{at}"),
        }
        // A turn of the screen keeps the way back.
        let mut state = RelayoutState::default();
        x.s.relayout_state(&mut state);
        x.s.panel = None;
        x.s.restore(state.in_stats.unwrap());
        x.draw();
        x.tap_tile(&Do::Back);
        assert_eq!((x.kind(), x.panel().page, x.panel().side), (the_day.clone(), page, side), "{at}");
    }
    let mut x = Test::new(&sessions, &[]);
    x.open(Tab::Books);
    x.tap_hit(&Hit::Book("b0".into()));
    assert_eq!(x.panel().tile(&Do::Back), None, "it opened from the page");
}

/// Quick settings take a panel's place, not a question's.
#[test]
fn quick_settings_open_over_a_panel_and_close_it() {
    let mut x = Test::new(&[("a", "2026-12-01", 20)], &[]);
    for kind in [Kind::Day(day("2026-12-01")), Kind::Book("a".into()), Kind::Goal, Kind::Filter] {
        x.s.panel = Some(Panel::new(kind.clone(), Side::Right));
        assert!(x.s.allows_top_drawer(), "{kind:?}");
        x.with_cx(Instant::now(), |s, cx| s.top_drawer_opened(cx));
        assert!(x.s.panel.is_none() && x.redrawn, "{kind:?}");
    }
    x.s.panel = Some(Panel::new(Kind::Book("a".into()), Side::Right));
    x.draw();
    x.tap_tile(&Do::Reset);
    assert!(x.s.confirm.is_some() && !x.s.allows_top_drawer());
}

#[test]
fn a_day_with_many_books_and_a_book_with_many_sessions_have_pages() {
    let ids: Vec<String> = (0..6).map(|i| format!("b{i}")).collect();
    let mut sessions: Vec<_> = ids.iter().map(|id| (id.as_str(), "2026-12-01", 20)).collect();
    let days: Vec<String> = (1..=7).map(|d| format!("2026-11-{d:02}")).collect();
    sessions.extend(days.iter().map(|d| ("b0", d.as_str(), 10)));
    let mut x = Test::new(&sessions, &[]);
    x.tap_hit(&Hit::Day(day("2026-12-01")));
    let pages = |x: &mut Test| {
        let mut seen = vec![x.panel().page];
        for _ in 0..3 {
            x.key(KeyAction::PageNext);
            seen.push(x.panel().page);
        }
        seen
    };
    assert_eq!(pages(&mut x), [0, 1, 1, 1], "four books, then two");
    let first = x.panel().row(0).center();
    x.swipe(Direction::Right, 1000);
    assert_eq!(x.panel().page, 0, "a swipe turns them too");
    x.tap(first);
    assert_eq!(x.kind(), Some(Kind::Book("b0".into())));
    assert_eq!(pages(&mut x), [0, 1, 2, 2], "eight sessions, three to a page");
    // Turned, both fit the lower screen.
    let mut x = Test::on(LANDSCAPE, &sessions, &[]);
    for kind in [Kind::Day(day("2026-12-01")), Kind::Book("b0".into())] {
        x.s.panel = Some(Panel::new(kind, Side::Right));
        x.draw();
        let page = Rect::new(0, x.s.status.rect().bottom(), LANDSCAPE.w, x.s.nav.rect().y);
        assert!(page.contains_rect(&x.panel().rect()), "{:?}", x.panel().rect());
    }
}

#[test]
fn a_panel_opens_on_the_side_of_the_hand_or_of_the_swipe() {
    let mut x = Test::new(&[("a", "2026-12-01", 20)], &[]);
    let side = |x: &Test| x.s.panel.as_ref().map(|p| p.side);
    x.tap_hit(&Hit::Day(day("2026-12-01")));
    assert_eq!(side(&x), Some(Side::Right));
    x.tap(Point::new(100, 900));
    x.swipe(Direction::Up, 100);
    assert_eq!((x.kind(), side(&x)), (Some(Kind::Goal), Some(Side::Left)), "a swipe at the far side opens it there");
    x.tap(Point::new(1200, 900));
    x.s.store.update_settings(|s| s.set_hand(Hand::Left)).unwrap();
    x.tap_hit(&Hit::Day(day("2026-12-01")));
    assert_eq!(side(&x), Some(Side::Left));
}

/// Over a panel the battery is only a place beside it.
#[test]
fn the_battery_opens_quick_settings_only_without_a_panel() {
    let mut x = Test::new(&[("a", "2026-12-01", 20)], &[]);
    let battery = x.s.status.battery_rect().center();
    x.tap_hit(&Hit::Day(day("2026-12-01")));
    assert!(matches!(x.tap(battery), Action::None));
    assert!(x.s.panel.is_none(), "closed, as by any tap beside it");
    assert!(matches!(x.tap(battery), Action::OpenTopDrawer));
}

#[test]
fn the_goal_steps_from_off_to_its_most() {
    use crate::ui::widgets::Step::{Less, More};
    let steps = [(0, More), (15, Less), (60, More), (465, More), (480, More), (20, More), (20, Less), (999, Less)];
    assert_eq!(steps.map(|(goal, step)| stepped_goal(GoalKind::Time, goal, step)), [15, 0, 75, 480, 480, 30, 15, 465]);
    // 5 up to 50, 10 up to 200, 50 beyond; ends and off-grid values step to
    // the grid's next one that way.
    let more = [0, 5, 50, 60, 200, 1000, 55, 7].map(|goal| stepped_goal(GoalKind::Pages, goal, More));
    assert_eq!(more, [5, 10, 60, 70, 250, 1000, 60, 10]);
    let less = [250, 1050, 5, 55, 7, 1, 2].map(|goal| stepped_goal(GoalKind::Pages, goal, Less));
    assert_eq!(less, [200, 950, 0, 50, 5, 0, 0]);
    let label = |kind, goal| goal_label(kind, goal, L10n::default());
    assert_eq!([0, 45, 60, 75].map(|m| label(GoalKind::Time, m)), ["Off", "45 min", "1 h", "1 h 15 min"]);
    assert_eq!([0, 1, 1000].map(|p| label(GoalKind::Pages, p)), ["Off", "1 page", "1,000 pages"]);
}

#[test]
fn the_goal_panel_saves_each_kind_and_a_held_button_once() {
    let mut x = Test::new(&[("a", "2026-12-01", 20)], &[]);
    x.s.store.update_settings(|s| (s.daily_reading_goal_mins, s.daily_reading_goal_pages) = (45, 50)).unwrap();
    x.s.goal.reload(&x.s.store.settings());
    x.swipe(Direction::Up, 600);
    let more = |x: &Test| x.s.goal.steps.parts().2.center();
    // To Pages, whose own value shows; a step saves only that.
    x.tap_tile(&Do::Save(GoalPick::Kind(GoalKind::Pages)));
    assert_eq!(
        (x.s.goal.goal(), x.saved_goal()),
        (Goal { measure: Measure::Pages, target: 50 }, (GoalKind::Pages, 45, 50))
    );
    x.tap(more(&x));
    assert_eq!(x.saved_goal(), (GoalKind::Pages, 45, 60));
    x.tap_tile(&Do::Save(GoalPick::Kind(GoalKind::Time)));
    assert_eq!((x.s.goal.value(), x.saved_goal()), (45, (GoalKind::Time, 45, 60)));
    // Holding + repeats on the screen and saves once it lifts.
    let p = more(&x);
    x.gesture(Gesture::Down(p));
    x.gesture(Gesture::LongPress(p));
    let at = x.s.goal.deadline().expect("the held button repeats");
    x.with_cx(at, |s, cx| s.on_tick(cx));
    assert_eq!((x.s.goal.value(), x.saved_goal().1), (75, 45));
    assert!(!x.s.can_auto_turn(), "a turn would lose it");
    x.gesture(Gesture::End(p));
    assert_eq!((x.saved_goal(), x.s.goal.deadline()), ((GoalKind::Time, 75, 60), None));
    assert!(x.s.can_auto_turn());
    // Quitting saves it before it lifts.
    x.gesture(Gesture::Down(p));
    x.gesture(Gesture::LongPress(p));
    let at = x.s.goal.deadline().expect("the held button repeats");
    x.with_cx(at, |s, cx| s.on_tick(cx));
    x.s.on_quit().unwrap();
    assert_eq!(x.saved_goal().1, 105);
}

#[test]
fn a_goal_in_pages_counts_pages_and_no_goal_counts_time() {
    let mut x = Test::new(&[("a", "2026-11-30", 40), ("a", "2026-12-01", 20)], &[]);
    let amount = |x: &Test| {
        let goal = x.s.goal.goal();
        words::bar_amount(&x.s.history.totals_on(day("2026-11-30")), goal.measure, L10n::default())
    };
    x.s.store.update_settings(|s| (s.daily_goal_kind, s.daily_reading_goal_pages) = (GoalKind::Pages, 25)).unwrap();
    x.s.goal.reload(&x.s.store.settings());
    assert_eq!(amount(&x), "40p");
    assert_eq!(x.s.history.streaks(x.s.goal.goal()).current, 1);
    x.s.store.update_settings(|s| s.daily_reading_goal_pages = 0).unwrap();
    x.s.goal.reload(&x.s.store.settings());
    assert_eq!(amount(&x), "40m", "a page goal of 0 is no goal");
}

#[test]
fn books_list_how_far_each_is_and_finished_ones_alone() {
    let records: [Record; 3] =
        [("a", "Emma", &[]), ("gone", "Gone to Sea", &["2026-11-20"]), ("kim", "Kim", &["2026-10-14"])];
    let mut x = Test::new(&[("a", "2026-11-24", 90), ("gone", "2026-11-20", 60)], &records);
    x.open(Tab::Books);
    let status = |x: &Test, filter| -> Vec<String> {
        x.s.history.books(filter).iter().map(|b| books::status(b, &x.s.shelf, L10n::default())).collect()
    };
    assert_eq!(status(&x, Filter::All), ["64%", "Removed", "Finished"]);
    let title = Point::new(x.s.header.rect().x + 20, x.s.header.rect().center().y);
    x.tap(title);
    assert_eq!(x.kind(), Some(Kind::Filter));
    x.tap_tile(&Do::List(Filter::Finished));
    assert_eq!((x.title(), x.kind(), x.s.filter), ("Finished".into(), None, Filter::Finished));
    let rows: Vec<_> = x.targets().into_iter().map(|(_, hit)| hit).collect();
    assert_eq!(rows, ["gone", "kim"].map(|id| Hit::Book(id.into())));
}

#[test]
fn a_book_opens_from_its_panel_unless_it_was_removed() {
    let records: [Record; 3] = [("1", "Emma", &[]), ("gone", "Gone to Sea", &[]), ("kim", "Kim", &["2026-10-14"])];
    let mut x = Test::new(&[("1", "2026-12-01", 20), ("gone", "2026-12-01", 30)], &records);
    x.set_library(vec![crate::library::selection_tests::book(1)]);
    x.open(Tab::Books);
    x.tap_hit(&Hit::Book("1".into()));
    assert!(matches!(x.tap_tile(&Do::Open), Action::OpenBook(book) if book.id == "1"));
    for (id, reset) in [("gone", true), ("kim", false)] {
        x.s.panel = None;
        x.tap_hit(&Hit::Book(id.into()));
        assert_eq!(x.panel().tile(&Do::Open), None);
        assert_eq!(x.panel().tile(&Do::Reset).is_some(), reset, "{id}: nothing to reset without time");
    }
}

/// The author and the state share a line where both fit; else the state has its
/// own, so a long author never cuts the date.
#[test]
fn a_finish_date_is_never_cut_by_the_author() {
    let mut x = Test::new(&[], &[("kim", "Kim", &["2026-10-24"])]);
    let mut book = x.s.view().history.book("kim").unwrap().clone();
    let mut note = |author: &str| {
        book.authors = author.into();
        super::panels::book_note(&mut x.text, &x.s.view(), &book, L10n::default(), 512, &x.t)
    };
    assert_eq!(note(""), ["Finished: 24 Oct"]);
    assert_eq!(note("Rudyard Kipling"), ["Rudyard Kipling, Finished: 24 Oct"]);
    assert_eq!(note("Robert Louis Stevenson"), ["Robert Louis Stevenson", "Finished: 24 Oct"]);
}

#[test]
fn more_than_five_books_finished_in_a_year_open_the_finished_ones() {
    let ids: Vec<String> = (0..7).map(|i| format!("b{i}")).collect();
    let dates: Vec<[String; 1]> = (0..7).map(|i| [format!("2026-0{}-05", i + 1)]).collect();
    let dates: Vec<[&str; 1]> = dates.iter().map(|d| [d[0].as_str()]).collect();
    let records: Vec<Record> = ids.iter().zip(&dates).map(|(id, d)| (id.as_str(), "Emma", &d[..])).collect();
    let mut x = Test::new(&[], &records[..5]);
    x.open(Tab::Year);
    let books = |x: &Test| x.targets().iter().filter(|(_, h)| matches!(h, Hit::Book(_))).count();
    assert_eq!(books(&x), 5, "five fill the row");
    let mut x = Test::new(&[], &records);
    x.open(Tab::Year);
    assert_eq!(books(&x), 4);
    x.tap_hit(&Hit::Finished);
    assert_eq!((x.s.tabs.open, x.s.filter), (Tab::Books, Filter::Finished));
}

#[test]
fn turning_the_display_keeps_what_each_tab_shows() {
    let ids: Vec<String> = (0..12).map(|i| format!("b{i:02}")).collect();
    let mut sessions: Vec<_> = ids.iter().map(|id| (id.as_str(), "2026-12-01", 20)).collect();
    sessions.push(("b00", "2025-06-15", 45));
    let mut x = Test::new(&sessions, &[]);
    x.open(Tab::Year);
    x.arrow(false);
    x.open(Tab::Month);
    x.arrow(false);
    x.open(Tab::Books);
    x.key(KeyAction::PageNext);
    let shown = x.s.first_book();
    assert!(shown > 0);
    x.s.panel = Some(Panel::new(Kind::Book("b03".into()), Side::Left));
    let mut state = RelayoutState::default();
    x.s.relayout_state(&mut state);
    let resume = state.in_stats.clone().unwrap();
    let today = Box::new(|| Some(day("2026-12-01")));
    let mut turned = StatsScreen::open(&x.t, LANDSCAPE, x.s.store.clone(), no_wake(), today, Some(resume));
    assert!(turned.opening() && turned.busy(), "the tabs show over an empty page until the files are read");
    let mut again = RelayoutState::default();
    turned.relayout_state(&mut again);
    assert_eq!(again, state, "turned again before the files came");
    assert!(turned.poll(true));
    assert_eq!((turned.tabs.open, turned.month, turned.year), (Tab::Books, x.s.month, x.s.year));
    assert!((turned.first_book()..turned.first_book() + turned.per_page).contains(&shown));
    let panel = turned.panel.as_ref().unwrap();
    assert_eq!((panel.kind.clone(), panel.side), (Kind::Book("b03".into()), Side::Left));
}

/// The page before Stats stays on screen until there is something to show, or
/// for `OPEN_WAIT`; a touch meant for that page does nothing here.
#[test]
fn opening_waits_a_moment_for_the_figures() {
    for comes in [true, false] {
        let mut x = Test::new(&[("a", "2026-12-01", 20)], &[]);
        x.s = StatsScreen::new(&x.t, PORTRAIT, x.s.store.clone(), no_wake());
        let until = x.s.held_until.expect("it waits");
        assert!(x.s.keeps_canvas() && !x.s.allows_top_drawer() && x.s.deadline().unwrap() <= until);
        let month = x.s.tabs.rect().center();
        x.gesture(Gesture::Down(month));
        x.gesture(Gesture::Tap(month));
        assert_eq!((x.s.tabs.open, x.redrawn), (Tab::Week, false));
        // A message still up is drawn on the page kept.
        x.draw();
        assert!(x.s.fills_canvas() && x.canvas.gray_data().iter().all(|&px| px == PAPER));
        if comes {
            assert!(x.s.poll(true));
        } else {
            x.with_cx(until, |s, cx| s.on_tick(cx));
            assert!(x.redrawn && x.s.opening(), "the tabs over an empty page");
        }
        assert!(!x.s.keeps_canvas() && x.s.allows_top_drawer());
    }
}

#[test]
fn a_tab_an_arrow_and_a_panel_refresh_only_what_changed() {
    let mut x = Test::new(&[("a", "2026-11-26", 50), ("a", "2026-11-30", 30), ("a", "2026-12-01", 20)], &[]);
    let mut diff = FrameDiff::new(&x.canvas);
    diff.commit_full(&x.canvas);
    let mut updates = |x: &Test| {
        let tiles = diff.changed(&x.canvas);
        diff.commit(&x.canvas, &tiles);
        let updates = plan(&tiles, PORTRAIT, &x.hints, RefreshMode::Ui, &[]);
        assert!(!updates.is_empty() && updates.iter().all(|u| u.mode == RefreshMode::Ui), "{updates:?}");
        updates
    };
    let (tabs, nav, status) = (x.s.tabs.rect(), x.s.nav.rect(), x.s.status.rect());
    x.open(Tab::Month);
    let changed = updates(&x);
    assert!(changed.iter().all(|u| u.rect.intersect(&nav).is_none() && u.rect.intersect(&status).is_none()));
    x.arrow(false);
    let changed = updates(&x);
    assert!(changed.iter().all(|u| u.rect.intersect(&tabs).is_none()), "{changed:?}");
    x.tap_hit(&Hit::Day(day("2026-11-26")));
    let changed = updates(&x);
    assert!(changed.iter().all(|u| u.rect.intersect(&x.s.header.rect()).is_none()), "{changed:?}");
}

#[test]
fn returning_over_the_screen_reads_the_files_again() {
    let records: [Record; 1] = [("a", "Emma", &[])];
    let mut x = Test::new(&[("a", "2026-12-01", 20)], &records);
    x.open(Tab::Books);
    x.tap_hit(&Hit::Book("a".into()));
    // Over it, Settings sets a page goal and imports a day; Wi-Fi transfer
    // deletes the book.
    x.s.store.update_settings(|s| (s.daily_goal_kind, s.daily_reading_goal_pages) = (GoalKind::Pages, 25)).unwrap();
    write_files(&x.s.store, &[("a", "2026-11-30", 40), ("a", "2026-12-01", 20)], &records);
    x.s.store.remove_book("a").unwrap();
    let woke = wakes(&mut x);
    x.with_cx(Instant::now(), |s, cx| s.on_return(cx));
    assert!(x.s.busy(), "read on a thread of its own");
    assert_eq!(x.s.history.book("a").unwrap().totals.secs, 1200, "the old figures stay until it arrives");
    woke.recv_timeout(Duration::from_secs(10)).expect("the thread wakes the UI when done");
    x.with_cx(Instant::now(), |s, cx| s.on_background(cx));
    assert!(!x.s.busy());
    assert_eq!(x.s.history.book("a").unwrap().totals.secs, 3600);
    assert_eq!(x.s.goal.goal(), Goal { measure: Measure::Pages, target: 25 });
    assert_eq!((x.s.tabs.open, x.kind()), (Tab::Books, Some(Kind::Book("a".into()))), "what it showed stays");
    assert!(x.s.shelf.is_removed("a"));
}

/// Hears the screen's threads wake the UI.
fn wakes(x: &mut Test) -> Receiver<()> {
    let (tx, woke) = mpsc::channel();
    x.s.waker = Waker::new(move || {
        let _ = tx.send(());
    });
    woke
}

#[test]
fn a_reload_takes_a_held_row_and_an_empty_panel_away() {
    let records: [Record; 2] = [("a", "Emma", &[]), ("b", "Kim", &[])];
    let mut x = Test::new(&[("a", "2026-12-01", 20), ("b", "2026-11-30", 10)], &records);
    x.open(Tab::Books);
    let second = x.targets()[1].0.center();
    x.gesture(Gesture::Down(second));
    // The second book goes while the row is held.
    write_files(&x.s.store, &[("a", "2026-12-01", 20)], &records[..1]);
    std::fs::remove_file(files::dir(&x.s.store.root()).join("2026.json")).unwrap();
    write_files(&x.s.store, &[("a", "2026-12-01", 20)], &records[..1]);
    let today = x.s.today;
    let loaded = read(&x.s.store, today);
    x.s.reloaded(loaded, today);
    x.gesture(Gesture::Tap(second));
    assert_eq!(x.kind(), None, "the lift opens nothing");
    // Midnight closes a day's panel and shows the new week.
    x.s.panel = Some(Panel::new(Kind::Day(day("2026-12-01")), Side::Right));
    let monday = Some(day("2026-12-07"));
    let loaded = read(&x.s.store, monday);
    x.s.reloaded(loaded, monday);
    assert_eq!((x.kind(), x.s.week.first), (None, day("2026-12-07")));
    // Everything reset in Settings: there is no page for the goal's panel.
    x.s.panel = Some(Panel::new(Kind::Goal, Side::Right));
    x.s.reloaded((History::new(vec![], Default::default(), monday), Default::default()), monday);
    assert_eq!(x.kind(), None);
}

#[test]
fn a_year_ahead_of_today_has_a_bar_but_doesnt_open() {
    let mut x = Test::new(&[("a", "2026-12-01", 20), ("a", "2027-01-02", 30)], &[]);
    x.open(Tab::AllTime);
    let years: Vec<_> = x.s.history.year_lines().iter().map(|y| y.years).collect();
    assert_eq!(years, [Years::One(2027), Years::One(2026)]);
    let hits: Vec<_> = x.targets().into_iter().map(|(_, hit)| hit).collect();
    assert_eq!(hits, [Hit::Year(day("2026-01-01"))]);
}

#[test]
fn midnight_shows_the_new_day() {
    let mut x = Test::new(&[("a", "2026-12-01", 20), ("a", "2026-12-06", 30)], &[]);
    let woke = wakes(&mut x);
    x.s.day_now = Box::new(|| Some(day("2026-12-06")));
    x.with_cx(Instant::now(), |s, _| s.on_wake(Instant::now()));
    x.settle(&woke);
    assert_eq!((x.s.today, x.s.week.first), (Some(day("2026-12-06")), day("2026-11-30")));
    let minute = |x: &mut Test| {
        x.draw();
        let due = x.s.status.deadline().expect("the clock's next minute");
        x.with_cx(due, |s, cx| s.on_tick(cx));
    };
    minute(&mut x);
    assert!(!x.s.busy(), "the same day: nothing to read");
    // Sunday's midnight passes with the screen open.
    x.s.day_now = Box::new(|| Some(day("2026-12-07")));
    minute(&mut x);
    minute(&mut x);
    x.settle(&woke);
    assert_eq!((x.s.today, x.s.week.first), (Some(day("2026-12-07")), day("2026-12-07")));
    assert_eq!(x.s.history.today(), day("2026-12-07"));
}

/// Over Home the library's worker goes on; Stats takes in every version.
#[test]
fn covers_and_books_found_while_it_is_open_show() {
    use crate::library::{Cover, PathChange};
    let mut x = Test::new(&[("1", "2026-12-01", 20)], &[("1", "Emma", &[])]);
    let (tx, woke) = mpsc::channel();
    let store = x.s.store.clone();
    store.save_library_folders(vec![store.root().join("books-folder")]).unwrap();
    let worker = store.library_worker(Waker::new(move || {
        let _ = tx.send(());
    }));
    // The first scan, of no folder.
    while worker.scanned().is_none() {
        woke.recv_timeout(Duration::from_secs(10)).expect("a scan");
    }
    x.with_cx(Instant::now(), |s, cx| s.on_background(cx));
    assert_eq!(x.s.shelf.shown("1"), None);
    woke.try_iter().for_each(drop);
    let book = |cover| Book { cover, ..crate::library::selection_tests::book(1) };
    for (cover, shown) in [(Cover::Pending, None), (Cover::Ready("key".into()), Some("key".to_owned()))] {
        worker.apply_sync(vec![PathChange::Add(Box::new(book(cover)))]);
        woke.recv_timeout(Duration::from_secs(10)).expect("each version wakes the UI");
        x.with_cx(Instant::now(), |s, cx| s.on_background(cx));
        assert_eq!(x.s.shelf.shown("1"), Some((shown, true)));
        assert!(x.redrawn);
    }
    x.with_cx(Instant::now(), |s, cx| s.on_background(cx));
    assert!(!x.redrawn, "nothing new");
}

#[test]
fn a_touch_that_changes_nothing_draws_nothing() {
    let mut x = Test::new(&[("a", "2026-12-01", 20)], &[]);
    let title = Point::new(x.s.header.rect().x + 20, x.s.header.rect().center().y);
    for g in [Gesture::Down(title), Gesture::Tap(title)] {
        x.gesture(g);
        assert!(!x.redrawn, "{g:?} on the title, which opens nothing here");
    }
    let tab = x.s.tabs.tab_rect(Tab::Month).center();
    x.gesture(Gesture::Down(tab));
    assert!(x.redrawn, "it shows pressed");
    x.gesture(Gesture::Tap(tab));
    assert!(x.redrawn);
}

/// For `screen_flash`: a tab, a period, a page of books or of a panel, but not
/// a panel, which leaves the page as it is.
#[test]
fn every_page_counts_once() {
    let ids: Vec<String> = (0..12).map(|i| format!("b{i:02}")).collect();
    let mut sessions: Vec<_> = ids.iter().map(|id| (id.as_str(), "2026-12-01", 20)).collect();
    sessions.push(("b00", "2025-06-15", 45));
    let mut x = Test::new(&sessions, &[]);
    assert!(!x.s.take_page_change(), "opening it is a screen change already");
    let mut check = |what: &str, counts: bool, step: &mut dyn FnMut(&mut Test)| {
        step(&mut x);
        assert_eq!(x.s.take_page_change(), counts, "{what}");
        assert!(!x.s.take_page_change(), "{what}, only once");
    };
    check("last week", true, &mut |x| x.arrow(false));
    check("this week", true, &mut |x| x.key(KeyAction::PageNext));
    check("nothing after it", false, &mut |x| x.key(KeyAction::PageNext));
    check("a day's panel", false, &mut |x| x.tap_hit(&Hit::Day(day("2026-12-01"))));
    check("its next page", true, &mut |x| x.key(KeyAction::PageNext));
    check("a book from it", false, &mut |x| {
        let row = x.panel().row(0).center();
        x.tap(row);
    });
    check("closing it", false, &mut |x| {
        x.tap(x.s.tabs.tab_rect(Tab::Week).center());
    });
    check("a tab", true, &mut |x| x.open(Tab::Books));
    check("a page of books", true, &mut |x| x.key(KeyAction::PageNext));
}

#[test]
fn a_books_reset_asks_then_forgets_only_its_sessions_and_reads_again() {
    let records: [Record; 2] = [("a", "Emma", &[]), ("b", "Persuasion", &[])];
    let mut x = Test::new(&[("a", "2026-12-01", 20), ("b", "2026-12-01", 30), ("a", "2026-11-30", 10)], &records);
    let woke = wakes(&mut x);
    x.open(Tab::Books);
    x.tap_hit(&Hit::Book("a".into()));
    x.tap_tile(&Do::Reset);
    let [_, keep] = x.answers();
    x.tap(keep);
    assert!(x.s.confirm.is_none() && x.s.panel.is_some() && !x.s.busy(), "Keep keeps everything");
    x.tap_tile(&Do::Reset);
    let [delete, _] = x.answers();
    x.tap(delete);
    assert!(x.s.confirm.is_none() && x.s.panel.is_none() && x.s.busy(), "resets on a thread of its own");
    // The reset wakes the UI, then the read it starts does.
    assert_eq!(x.settle(&woke), ["Reading stats reset"]);
    let left = |x: &Test, id| x.s.history.book(id).map_or(0, |b| b.totals.secs);
    assert_eq!((left(&x, "a"), left(&x, "b")), (0, 1800), "only that book's time is gone");

    // Another before the first has ended: that one's failure is still told,
    // and stays when a third then succeeds.
    let (first, outcome) = mpsc::channel();
    x.s.resetting.0.running.push(outcome);
    x.draw();
    x.tap_hit(&Hit::Book("b".into()));
    x.tap_tile(&Do::Reset);
    let [delete, _] = x.answers();
    x.tap(delete);
    while x.s.resetting.0.running.len() > 1 {
        woke.recv_timeout(Duration::from_secs(10)).expect("the thread wakes the UI when done");
        x.with_cx(Instant::now(), |s, cx| s.on_background(cx));
    }
    assert!(x.s.busy(), "the first is still running");
    let (third, outcome) = mpsc::channel();
    x.s.resetting.0.running.push(outcome);
    first.send(Err(anyhow::anyhow!("no room"))).unwrap();
    x.with_cx(Instant::now(), |s, cx| s.on_background(cx));
    assert_eq!(x.toast.take().as_deref(), Some("Couldn’t reset the reading stats"));
    third.send(Ok(())).unwrap();
    x.s.waker.wake();
    assert_eq!(x.settle(&woke), [""; 0]);
    assert_eq!(left(&x, "b"), 0);
}

/// The app says that a page which has closed reset them: what was read before is
/// thrown away, also where the screen is only opening.
#[test]
fn a_reset_from_elsewhere_reads_the_history_again() {
    for opening in [false, true] {
        let mut x = Test::new(&[("a", "2026-12-01", 20)], &[]);
        let today = Some(day("2026-12-01"));
        let (tx, rx) = mpsc::channel();
        tx.send(read(&x.s.store, today)).unwrap();
        x.s.store.reset_stats(None).unwrap();
        x.s.loading = Some(Loading { rx, today, opening, restore: None });
        x.with_cx(Instant::now(), |s, cx| s.stats_were_reset(cx));
        x.s.poll(true);
        assert!(x.s.history.is_empty(), "opening: {opening}");
    }
}

#[test]
fn before_anything_is_read_there_are_no_tabs_to_tap() {
    let mut x = Test::new(&[], &[("a", "Emma", &[])]);
    assert_eq!((x.title(), x.s.header.dates.clone()), ("Reading stats".into(), None));
    x.tap(x.s.tabs.tab_rect(Tab::Books).center());
    x.swipe(Direction::Up, 600);
    assert_eq!((x.s.tabs.open, x.kind()), (Tab::Week, None));
    // The bottom bar still leads away.
    let home = x.s.nav.rect().columns(4, 0)[0].center();
    assert!(matches!(x.tap(home), Action::OpenPlace(Place::Home)));
}

/// Every tab after some reading, and the panel of a book.
pub(in crate::screens) fn wide_fills(t: &Theme, screen: Rect, hand: crate::store::Hand) -> Vec<crate::ui::fit::Fills> {
    let ids: Vec<String> = (0..12).map(|i| format!("b{i:02}")).collect();
    let mut sessions: Vec<_> = ids.iter().map(|id| (id.as_str(), "2026-12-01", 20)).collect();
    sessions.push(("b00", "2025-06-15", 45));
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().to_path_buf());
    store.update_settings(|settings| settings.set_hand(hand)).unwrap();
    write_files(&store, &sessions, &[("b03", "Emma", &["2026-11-30"])]);
    let mut s = StatsScreen::load_l10n(t, screen, store, no_wake(), Some(day("2026-12-01")), L10n::default());
    let mut all = Vec::new();
    for tab in Tab::ALL {
        s.tabs.open = tab;
        all.push(crate::ui::fit::drawn(&format!("Stats {tab:?}"), t, screen, |cx| s.draw(cx)));
    }
    s.panel = Some(Panel::new(Kind::Book("b03".into()), Side::of_hand(hand)));
    all.push(crate::ui::fit::drawn("Stats panel", t, screen, |cx| s.draw(cx)));
    s.panel = Some(Panel::new(Kind::Day(day("2026-12-01")), Side::of_hand(hand)).show_book("b03".into()));
    all.push(crate::ui::fit::drawn("Stats panel of a day's book", t, screen, |cx| s.draw(cx)));
    all
}
