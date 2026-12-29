//! Reading Stats: a page for the week, the month, the year, all time and the
//! books, under tabs that sit on the page right above the bottom bar. A tap
//! on a day or a book, or a swipe up for the daily goal, opens a panel at the
//! side of the hand (`panels`).
//!
//! Everything is read once, when the screen opens, the day changes under
//! it, or a screen opened over it (Settings, Wi-Fi transfer) closes
//! (`stats::aggregate::History`), with how far each book is read, on a
//! short-lived thread that wakes the UI when it is done (`on_background`
//! takes it in). The page Stats was opened from stays on screen until it
//! arrives, so that the screen changes once, but for no longer than
//! `OPEN_WAIT`: then the tabs show over an empty page. A reload keeps showing
//! the old figures until the new ones replace them. Switching tabs, periods or
//! pages, or picking a goal, reads no statistics from disk. Covers come later
//! still, from a thread of their own (`covers`): a page shows at once and its
//! covers fill in.
//!
//! Each change redraws the whole scene and `FrameDiff` refreshes only what
//! changed; nothing here forces a refresh. A goal picked is saved at once, or,
//! while − or + is held, when it lifts (`goal`, which Settings uses too).
//!
//! A book's Reset asks first, then resets its statistics on a short-lived
//! thread (`Resets`, which Settings uses to reset every book's) and
//! reads the files again once it is done.

mod all_time;
mod books;
mod covers;
mod goal;
mod month;
mod page;
mod panels;
mod sentence;
mod shelf;
mod tabs;
mod week;
mod words;
mod year;

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use crate::geom::Rect;
use crate::gfx::{StyledParagraph, TextRenderer};
use crate::i18n::L10n;
use crate::platform::Waker;
use crate::screens::nav::{self, Place};
use crate::screens::question::{Question, Reply, Title};
use crate::screens::searched::draw_nothing;
use crate::screens::{Action, EventCx, RelayoutState, Screen, unheard};
use crate::stats::Day;
use crate::stats::aggregate::{Filter, History, Period, Span};
use crate::stats::store::Books;
use crate::store::Store;
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::press::{Look, Target};
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::page_header::{Dates, HeaderEvent, PageHeader};
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::{BottomBar, StatusBar};
pub(crate) use covers::Covers;
pub(crate) use goal::{GoalControl, GoalPick};
use page::{Hit, View};
use panels::{Do, Kind, OpenDay, Panel};
pub(crate) use shelf::draw_picture;
use shelf::{Marks, Shelf, read_marks};
pub use tabs::Tab;
use tabs::Tabs;
pub use words::{grouped, long_date, short_mins};

/// What an open Reading Stats screen shows, kept across a turn of the
/// display.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resume {
    tab: Tab,
    week: Period,
    month: Period,
    year: Period,
    filter: Filter,
    /// The first book on the page of Books shown.
    first_book: usize,
    /// The panel open, its side, its page and where its Back leads.
    panel: Option<(Kind, Side, usize, Option<OpenDay>)>,
}

/// What a read brings: the history, and how far its books are read.
type Loaded = (History, Marks);

/// How long opening keeps the page before it on screen, for the history to
/// arrive: longer would feel like a tap that did nothing.
const OPEN_WAIT: Duration = Duration::from_millis(80);

type DayNow = Box<dyn Fn() -> Option<Day>>;

/// The history being read on its own thread.
struct Loading {
    rx: Receiver<Loaded>,
    /// The day it was asked for; None while the clock isn't set.
    today: Option<Day>,
    /// The opening read: there is nothing to show before it. Else a reload
    /// under the old figures.
    opening: bool,
    /// What the opening read puts back, after a turn of the display.
    restore: Option<Resume>,
}

/// Asks before resetting the statistics of book `id`; Library asks it too.
pub(crate) fn ask_reset(id: String, title: &str, l10n: L10n) -> Question<String> {
    let message = l10n.fmt("stats-reset-book-message", &[("title", crate::gfx::isolate_bidi(title).into())]);
    Question::removing(id, Title::plain(l10n.t("stats-reset-book-title")), message, "stats-reset", l10n)
}

pub struct StatsScreen {
    store: Store,
    l10n: L10n,
    /// Called by the reading thread once its history is sent.
    waker: Waker,
    history: History,
    shelf: Shelf,
    covers: Covers,
    loading: Option<Loading>,
    /// Until when the page before this one stays on screen (`OPEN_WAIT`).
    held_until: Option<Instant>,
    /// The day the history was loaded on; None while the clock isn't set.
    today: Option<Day>,
    /// The day it is now, by the clock; tests give their own.
    day_now: DayNow,
    status: StatusBar,
    /// When the time in the status bar is due to change.
    clock_due: Option<Instant>,
    header: PageHeader,
    tabs: Tabs,
    nav: BottomBar,
    /// The page: everything between the title and the tabs.
    body: Rect,
    week: Period,
    month: Period,
    year: Period,
    filter: Filter,
    /// The page of Books, and how many books are on one.
    page: usize,
    per_page: usize,
    goal: GoalControl,
    panel: Option<Panel>,
    /// The week's sentence, once it is laid out: it takes several tries.
    said: Option<(Period, Option<StyledParagraph>)>,
    /// "Reset reading stats?" for a book, by id.
    confirm: Option<Question<String>>,
    resetting: Resets,
    /// The page last counted (`Screen::take_page_change`).
    counted: Shown,
}

/// A tab, and its period or its books and their page.
type ShownPage = (Tab, Option<Period>, Option<(Filter, usize)>);

/// The page that shows, and the open panel's page.
#[derive(Clone, Default, PartialEq, Eq)]
struct Shown {
    page: Option<ShownPage>,
    panel: Option<(Kind, usize)>,
}

/// The resets of reading statistics a page started. Those still running when it
/// goes are the app's to tell of (`unheard`).
#[derive(Default)]
pub(crate) struct Resets(Running);

impl Drop for Resets {
    fn drop(&mut self) {
        if self.running() {
            unheard::leave_resets(std::mem::take(&mut self.0));
        }
    }
}

/// Resets still running, each on a thread of its own that wakes the UI with the
/// outcome.
#[derive(Default)]
pub(crate) struct Running {
    running: Vec<Receiver<anyhow::Result<()>>>,
    /// One failed since any was running: the others' success doesn't take
    /// its message away.
    failed: bool,
}

impl Resets {
    /// Resets the statistics of `book`, or of every book.
    pub(crate) fn start(&mut self, store: &Store, book: Option<String>, waker: &Waker) {
        let (tx, rx) = mpsc::channel();
        let (store, waker) = (store.clone(), waker.clone());
        let spawned = std::thread::Builder::new().name("verso-stats-reset".into()).spawn(move || {
            let result = store.reset_stats(book.as_deref());
            match tx.send(result) {
                Ok(()) => waker.wake(),
                // Its page has closed.
                Err(mpsc::SendError(Err(e))) => log::error!("resetting reading stats: {e:#}"),
                Err(_) => {}
            }
        });
        match spawned {
            Ok(_) => self.0.running.push(rx),
            Err(e) => log::error!("resetting reading stats: {e}"),
        }
    }

    pub(crate) fn running(&self) -> bool {
        self.0.any()
    }

    /// `Running::ended`.
    pub(crate) fn ended(&mut self, cx: &mut EventCx) -> bool {
        self.0.ended(cx)
    }
}

impl Running {
    pub(crate) fn any(&self) -> bool {
        !self.running.is_empty()
    }

    pub(crate) fn add(&mut self, more: Self) {
        self.running.extend(more.running);
        self.failed |= more.failed;
    }

    /// Takes in the outcomes that are here, with a toast. Whether a reset
    /// ended.
    pub(crate) fn ended(&mut self, cx: &mut EventCx) -> bool {
        let (mut ended, mut failed) = (false, false);
        self.running.retain(|rx| {
            let result = match rx.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => Err(anyhow::anyhow!("the reset thread ended without a result")),
            };
            ended = true;
            if let Err(e) = result {
                log::error!("resetting reading stats: {e:#}");
                failed = true;
            }
            false
        });
        self.failed |= failed;
        if failed {
            cx.toast_error(cx.l10n.t("stats-reset-error"));
        } else if ended && !self.failed {
            cx.toast(cx.l10n.t("stats-reset-done"), None);
        }
        self.failed &= self.any();
        ended
    }
}

/// Saves what `goal` picked, with a toast when it can't.
pub(crate) fn save_goal(goal: &mut GoalControl, pick: GoalPick, store: &Store, cx: &mut EventCx) {
    if let Err(e) = goal.save(pick, store) {
        log::error!("saving the daily reading goal: {e:#}");
        cx.toast_error(cx.l10n.t("stats-save-goal-error"));
    }
}

impl StatsScreen {
    pub fn new(t: &Theme, screen: Rect, store: Store, waker: Waker) -> Self {
        let mut s = Self::open(t, screen, store, waker, Box::new(Day::today), None);
        s.held_until = s.opening().then(|| Instant::now() + OPEN_WAIT);
        s
    }

    /// As it was before the display turned.
    pub fn resume(t: &Theme, screen: Rect, store: Store, waker: Waker, resume: &Resume) -> Self {
        Self::open(t, screen, store, waker, Box::new(Day::today), Some(resume.clone()))
    }

    /// Laid out over no history at all, which is being read.
    fn open(t: &Theme, screen: Rect, store: Store, waker: Waker, day_now: DayNow, restore: Option<Resume>) -> Self {
        let today = day_now();
        let l10n = store.l10n();
        let empty = (History::new(Vec::new(), Books::default(), today), Marks::default());
        let mut s = Self::with_history(t, screen, store, waker, empty, today, l10n);
        s.day_now = day_now;
        if let Some(resume) = &restore {
            // Its title is right from the start.
            s.tabs.open = resume.tab;
            (s.week, s.month, s.year, s.filter) = (resume.week, resume.month, resume.year, resume.filter);
        }
        s.start_loading(today, true, restore.clone());
        if s.loading.is_none() {
            // No thread to read in: read here, once.
            let loaded = read(&s.store, today);
            s.opened(loaded, today, restore);
        }
        s.counted = s.shown();
        s
    }

    fn with_history(
        t: &Theme,
        screen: Rect,
        store: Store,
        waker: Waker,
        (history, marks): Loaded,
        today: Option<Day>,
        l10n: L10n,
    ) -> Self {
        let mut shelf = Shelf::default();
        shelf.set_marks(marks);
        let mut s = Self {
            nav: nav::bar(Place::Stats, &store),
            goal: GoalControl::new(&store.settings()),
            covers: Covers::new(&store, waker.clone()),
            week: history.period(Span::Week),
            month: history.period(Span::Month),
            year: history.period(Span::Year),
            store,
            l10n,
            waker,
            history,
            shelf,
            loading: None,
            held_until: None,
            today,
            day_now: Box::new(move || today),
            status: StatusBar::default(),
            clock_due: None,
            // Books are few enough to turn through: the count isn't a button.
            header: PageHeader::new("").without_jump(),
            tabs: Tabs::default(),
            body: Rect::default(),
            filter: Filter::All,
            page: 0,
            per_page: 1,
            panel: None,
            said: None,
            confirm: None,
            resetting: Resets::default(),
            counted: Shown::default(),
        };
        s.sync_library();
        s.place(t, screen);
        s.counted = s.shown();
        s
    }

    fn place(&mut self, t: &Theme, screen: Rect) {
        self.status.place(screen, t);
        self.header.place(screen, t);
        self.nav.place(screen, false, t);
        self.tabs.place(self.nav.rect(), t);
        let top = self.header.rect().bottom();
        self.body = Rect::new(self.header.rect().x, top, self.header.rect().w, self.tabs.rect().y - top);
        self.per_page = books::Layout::new(t, self.body).len();
    }

    /// The first history is here: shows it, as `restore` says.
    fn opened(&mut self, (history, marks): Loaded, today: Option<Day>, restore: Option<Resume>) {
        self.history = history;
        self.shelf.set_marks(marks);
        self.today = today;
        (self.week, self.month) = (self.history.period(Span::Week), self.history.period(Span::Month));
        self.year = self.history.period(Span::Year);
        self.said = None;
        if let Some(resume) = restore {
            self.restore(resume);
        }
        self.counted = self.shown();
    }

    fn shown(&self) -> Shown {
        let books = (self.tabs.open == Tab::Books).then_some((self.filter, self.page));
        Shown {
            page: Some((self.tabs.open, self.period(), books)),
            panel: self.panel.as_ref().map(|p| (p.kind.clone(), p.page)),
        }
    }

    /// Puts back what a screen showed once its history is here.
    fn restore(&mut self, resume: Resume) {
        self.tabs.open = resume.tab;
        (self.week, self.month, self.year) = (resume.week, resume.month, resume.year);
        self.filter = resume.filter;
        self.page = resume.first_book / self.per_page;
        self.panel = resume.panel.filter(|(kind, ..)| self.exists(kind)).map(|(kind, side, page, from)| {
            let mut panel = Panel::new(kind, side);
            (panel.page, panel.from) = (page, from);
            panel
        });
    }

    /// Whether there is anything for a panel to show.
    fn exists(&self, kind: &Kind) -> bool {
        match kind {
            Kind::Day(day) => self.history.totals_on(*day).secs > 0,
            Kind::Book(id) => self.history.book(id).is_some(),
            Kind::Goal | Kind::Filter => !self.history.is_empty(),
        }
    }

    /// Takes in the library as it is now, when a page that opened this one,
    /// or anything else, still runs its worker. Whether a book of the history
    /// shows differently for it: a scan publishes several times a second.
    fn sync_library(&mut self) -> bool {
        let library = self.store.running_library_worker().and_then(|w| w.current_nowait());
        let Some(library) = library.filter(|library| !self.shelf.has(library)) else { return false };
        let books = self.history.books(Filter::All);
        let shown = |shelf: &Shelf| -> Vec<_> { books.iter().map(|b| shelf.shown(&b.id)).collect() };
        let before = shown(&self.shelf);
        self.shelf.set_library(Some(library));
        shown(&self.shelf) != before
    }

    /// Reads the files in a thread of their own; `loading` stays empty when
    /// there is none.
    fn start_loading(&mut self, today: Option<Day>, opening: bool, restore: Option<Resume>) {
        let (tx, rx) = mpsc::channel();
        let (store, waker) = (self.store.clone(), self.waker.clone());
        let started = Instant::now();
        let spawned = std::thread::Builder::new().name("verso-stats".into()).spawn(move || {
            let loaded = read(&store, today);
            log::debug!("reading stats loaded in {:?}", started.elapsed());
            // The screen may be gone, or have asked again.
            if tx.send(loaded).is_ok() {
                waker.wake();
            }
        });
        match spawned {
            Ok(_) => self.loading = Some(Loading { rx, today, opening, restore }),
            Err(e) => log::error!("reading stats: {e}"),
        }
    }

    /// Takes the history in from its thread, waiting for it when `block`
    /// (tests). Whether the screen changed.
    fn poll(&mut self, block: bool) -> bool {
        let Some(loading) = &self.loading else { return false };
        let received = match block {
            true => loading.rx.recv().map_err(|_| TryRecvError::Disconnected),
            false => loading.rx.try_recv(),
        };
        match received {
            Ok(loaded) => {
                let Some(loading) = self.loading.take() else { return false };
                self.sync_library();
                if loading.opening {
                    self.opened(loaded, loading.today, loading.restore);
                } else {
                    self.reloaded(loaded, loading.today);
                }
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                log::error!("reading stats: the thread ended without the history");
                // Shows what there is: nothing, or the figures from before.
                self.loading = None;
                true
            }
        }
    }

    /// Read in on the spot, for tests.
    #[cfg(test)]
    fn load_l10n(t: &Theme, screen: Rect, store: Store, waker: Waker, today: Option<Day>, l10n: L10n) -> Self {
        let loaded = read(&store, today);
        Self::with_history(t, screen, store, waker, loaded, today, l10n)
    }

    /// Still waiting for the first read: nothing to show yet.
    fn opening(&self) -> bool {
        self.loading.as_ref().is_some_and(|l| l.opening)
    }

    /// The page before this one is still on screen.
    fn is_held(&self) -> bool {
        self.held_until.is_some() && self.opening()
    }

    /// Asks for the files again. Not while the opening read is still out:
    /// it brings the same.
    fn reload(&mut self) {
        if !self.opening() {
            self.start_loading((self.day_now)(), false, None);
        }
    }

    /// Reads the files again once the day isn't the one they were read for,
    /// or are being read for.
    fn follow_day(&mut self) {
        let read_for = self.loading.as_ref().map_or(self.today, |loading| loading.today);
        if (self.day_now)() != read_for {
            self.reload();
        }
    }

    /// The files read again, keeping what each tab shows; after midnight,
    /// back to the current periods: "today" moved.
    fn reloaded(&mut self, (history, marks): Loaded, today: Option<Day>) {
        self.history = history;
        self.shelf.set_marks(marks);
        self.said = None;
        nav::reload_stats(&mut self.nav, &self.store);
        self.goal.reload(&self.store.settings());
        if today != self.today {
            self.today = today;
            self.week = self.history.period(Span::Week);
            self.month = self.history.period(Span::Month);
            self.year = self.history.period(Span::Year);
            if self.panel.as_ref().is_some_and(|p| p.day().is_some() || p.from.is_some()) {
                self.panel = None;
            }
        }
        if self.panel.as_ref().is_some_and(|p| !self.exists(&p.kind)) {
            self.panel = None;
        }
        if let Some(panel) = &mut self.panel {
            panel.from = panel.from.filter(|from| self.history.totals_on(from.day).secs > 0);
        }
    }

    /// The side of the hand holding the device.
    fn hand(&self) -> Side {
        Side::of_hand(self.store.settings().hand())
    }

    fn view(&self) -> View<'_> {
        View {
            history: &self.history,
            shelf: &self.shelf,
            goal: self.goal.goal(),
            filter: self.filter,
            body: self.body,
            day: self.panel.as_ref().and_then(Panel::day),
            book: self.panel.as_ref().and_then(Panel::book),
        }
    }

    /// The period the open tab shows, if it shows one of several.
    fn period(&self) -> Option<Period> {
        match self.tabs.open {
            Tab::Week => Some(self.week),
            Tab::Month => Some(self.month),
            Tab::Year => Some(self.year),
            Tab::AllTime | Tab::Books => None,
        }
    }

    fn show_period(&mut self, period: Period) {
        match period.span {
            Span::Week => self.week = period,
            Span::Month => self.month = period,
            Span::Year => self.year = period,
            Span::AllTime => {}
        }
    }

    /// To the period, or the page of Books, before or after.
    fn step(&mut self, later: bool) {
        if let Some(period) = self.period() {
            if let Some(next) = self.history.step(period, later) {
                self.show_period(next);
            }
        } else if self.tabs.open == Tab::Books {
            let pages = self.book_pages();
            self.page = if later { (self.page + 1).min(pages - 1) } else { self.page.saturating_sub(1) };
        }
    }

    fn book_pages(&self) -> usize {
        self.history.books(self.filter).len().div_ceil(self.per_page).max(1)
    }

    /// The title and what is beside it, for what shows now.
    fn sync_header(&mut self) {
        let (l10n, opening) = (self.l10n, self.opening());
        let header = &mut self.header;
        (header.menu, header.dates, header.page, header.pages) = (false, None, 0, 1);
        if self.history.is_empty() && !opening {
            header.title = l10n.t("stats-title").into_owned();
            return;
        }
        let today = self.history.today();
        if let Some(period) = self.period() {
            let year = period.first.year().to_string();
            let (title, label) = match period.span {
                Span::Week => {
                    let n = ((today.monday().0 - period.first.0) / 7) as i32;
                    (
                        page::ago(n, ["stats-week-this", "stats-week-last", "stats-weeks-ago"], l10n),
                        words::week_dates(period, l10n),
                    )
                }
                Span::Month => (words::month_name(period, l10n), year),
                _ => {
                    let n = today.year() - period.first.year();
                    (page::ago(n, ["stats-year-this", "stats-year-last", "stats-years-ago"], l10n), year)
                }
            };
            let goes = |later| self.history.step(period, later).is_some();
            self.header.dates = Some(Dates::new(label, goes(false), goes(true)));
            self.header.title = title;
            return;
        }
        if self.tabs.open == Tab::AllTime {
            self.header.title = Tab::AllTime.name(l10n).into_owned();
            return;
        }
        let pages = self.book_pages();
        self.page = self.page.min(pages - 1);
        let title = if self.filter == Filter::All { "browse-all-books" } else { "stats-books-finished-title" };
        let header = &mut self.header;
        (header.title, header.menu) = (l10n.t(title).into_owned(), true);
        (header.page, header.pages) = (self.page, pages);
    }

    /// Room between the arrows for any week's dates, once for this screen.
    fn measure_dates(&mut self, text: &mut TextRenderer, t: &Theme) {
        if self.header.dates_w == 0 {
            self.header.dates_w = words::week_dates_w(text, t.text.detail.style, self.l10n);
        }
    }

    /// Asks before resetting the statistics of book `id`, in the place of its
    /// panel.
    fn ask_reset(&mut self, id: String, l10n: L10n) {
        let Some(book) = self.history.book(&id) else { return };
        let question = ask_reset(id, &words::title(book, l10n), l10n);
        self.confirm = Some(question.on_side(self.panel.as_ref().map_or_else(|| self.hand(), |p| p.side)));
    }

    fn draw_page(&mut self, cx: &mut DrawCx) {
        if self.tabs.open == Tab::Week && self.said.as_ref().is_none_or(|(week, _)| *week != self.week) {
            let said = week::sentence(cx.text, cx.theme, &self.view(), self.week, cx.l10n);
            self.said = Some((self.week, said));
        }
        // Apart from `self`, which the covers and the panel change.
        let (covers, goal) = (&mut self.covers, self.goal.goal());
        let (day, book) = self.panel.as_ref().map_or((None, None), |p| (p.day(), p.book().map(str::to_owned)));
        let view = View {
            history: &self.history,
            shelf: &self.shelf,
            goal,
            filter: self.filter,
            body: self.body,
            day,
            book: book.as_deref(),
        };
        covers.begin();
        let at = At { week: self.week, month: self.month, year: self.year, page: self.page };
        match self.tabs.open {
            Tab::Week => {
                let said = self.said.as_ref().and_then(|(_, said)| said.as_ref());
                week::draw(cx, &view, covers, self.week, said);
            }
            Tab::Month => month::draw(cx, &view, covers, self.month),
            Tab::Year => year::draw(cx, &view, covers, self.year),
            Tab::AllTime => all_time::draw(cx, &view),
            Tab::Books => books::draw(cx, &view, covers, self.page),
        }
        add_targets(cx, &view, self.tabs.open, at);
        self.tabs.draw(cx);
        if let Some(panel) = self.panel.as_mut().filter(|_| self.confirm.is_none() && !cx.bare) {
            let top = self.status.rect().bottom();
            let nav = self.nav.rect();
            let page = Rect::new(nav.x, top, nav.w, nav.y - top);
            // A tap beside it only closes it.
            cx.cover_touches(Rect { y: 0, h: nav.y, ..page });
            panel.draw(cx, &view, covers, &mut self.goal, page);
        }
        covers.finish();
    }
}

/// What each tab shows.
#[derive(Clone, Copy)]
struct At {
    week: Period,
    month: Period,
    year: Period,
    page: usize,
}

/// What can be tapped on a tab's page, the first one on top.
fn targets(t: &Theme, view: &View, tab: Tab, at: At) -> Vec<(Rect, Hit)> {
    match tab {
        Tab::Week => week::targets(t, view, at.week),
        Tab::Month => month::targets(t, view, at.month),
        Tab::Year => year::targets(t, view, at.year),
        Tab::AllTime => all_time::targets(t, view),
        Tab::Books => books::targets(t, view, at.page),
    }
}

/// How each of them shows a press: a cover gets a frame, all else turns black
/// but for the covers in it.
fn add_targets(cx: &mut DrawCx, view: &View, tab: Tab, at: At) {
    let t = cx.theme;
    let targets = targets(t, view, tab, at);
    let kept = match tab {
        Tab::Week => week::bars(t, view, at.week),
        Tab::Books => books::covers(t, view),
        _ => Vec::new(),
    };
    for (i, (rect, hit)) in targets.iter().enumerate().rev() {
        // The row itself, where a touch beside it counts too.
        let shown = targets.iter().find(|(_, other)| other == hit).map_or(*rect, |(shown, _)| *shown);
        match (tab, hit) {
            (Tab::Month, _) | (Tab::Year, Hit::Book(_)) => cx.tap_cover(*rect, shown),
            _ => {
                let target = match tab {
                    Tab::Books => cx.row_target(*rect),
                    _ => Target::new(*rect, Look::Inverted, shown, t.sizes.radius_tile),
                };
                cx.targets.push(kept.iter().skip(i).take(1).fold(target, |target, &cover| target.keeping(cover)));
            }
        }
    }
}

impl Screen for StatsScreen {
    fn keeps_canvas(&self) -> bool {
        self.is_held()
    }

    /// A message over the page kept is drawn on it.
    fn fills_canvas(&self) -> bool {
        self.is_held()
    }

    fn allows_top_drawer(&self) -> bool {
        self.confirm.is_none() && !self.is_held()
    }

    fn top_drawer_opened(&mut self, cx: &mut EventCx) {
        if self.panel.take().is_some() {
            cx.redraw();
        }
    }

    /// Another page of what a tab lists, or of what the open panel does. The
    /// panel itself opens over the page, which stays.
    fn take_page_change(&mut self) -> bool {
        let shown = self.shown();
        let was = std::mem::replace(&mut self.counted, shown.clone());
        let turned = match (was.panel, &shown.panel) {
            (Some((was, from)), Some((now, to))) => was == *now && from != *to,
            _ => false,
        };
        was.page != shown.page || turned
    }

    fn can_auto_turn(&self) -> bool {
        !self.goal.is_unsaved()
    }

    fn on_sleep(&mut self) {
        if let Err(e) = self.goal.save_held(&self.store) {
            log::error!("saving the daily reading goal: {e:#}");
        }
    }

    fn on_quit(&mut self) -> anyhow::Result<()> {
        self.goal.save_held(&self.store)
    }

    fn relayout_state(&self, state: &mut RelayoutState) {
        // Turned again before the history came: what it was to put back.
        if let Some(Loading { opening: true, restore: Some(resume), .. }) = &self.loading {
            state.in_stats = Some(resume.clone());
            return;
        }
        state.in_stats = Some(Resume {
            tab: self.tabs.open,
            week: self.week,
            month: self.month,
            year: self.year,
            filter: self.filter,
            first_book: self.first_book(),
            panel: self.panel.as_ref().map(|p| (p.kind.clone(), p.side, p.page, p.from)),
        });
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        if self.is_held() {
            return;
        }
        self.sync_header();
        self.status.time = nav::clock(&self.store);
        self.clock_due = Some(nav::next_minute(Instant::now()));
        self.status.draw(cx);
        self.measure_dates(cx.text, cx.theme);
        self.header.draw(cx);
        self.nav.draw(cx);
        if self.opening() {
            self.tabs.draw(cx);
            return;
        }
        if self.history.is_empty() {
            let (title, note) = (cx.l10n.t("stats-empty-title"), cx.l10n.t("stats-empty-note"));
            draw_nothing(cx, self.body, &title, &note);
            return;
        }
        self.draw_page(cx);
        if let Some(confirm) = &mut self.confirm {
            confirm.draw(cx);
        }
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        // It was meant for the page that still shows.
        if self.is_held() {
            return Action::None;
        }
        let before = self.visual_state();
        let action = self.gesture(g, cx);
        if !matches!(action, Action::None) || self.visual_state() != before {
            cx.redraw();
        }
        action
    }

    fn on_key(&mut self, key: crate::platform::KeyAction, cx: &mut EventCx) -> Action {
        if self.history.is_empty() || self.opening() || self.confirm.is_some() {
            return Action::None;
        }
        let before = self.shown();
        match &mut self.panel {
            Some(panel) => {
                panel.turn(key.step());
            }
            None => self.step(key.step() > 0),
        }
        if self.shown() != before {
            cx.redraw();
        }
        Action::None
    }

    fn deadline(&self) -> Option<Instant> {
        let held = self.held_until.filter(|_| self.opening());
        self.goal.deadline().into_iter().chain(self.clock_due).chain(held).min()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if self.goal.on_tick(cx.now) {
            cx.redraw();
        }
        if self.held_until.is_some_and(|until| cx.now >= until) {
            self.held_until = None;
            cx.redraw();
        }
        if self.clock_due.is_some_and(|at| cx.now >= at) {
            self.clock_due = None;
            self.follow_day();
            cx.redraw();
        }
        Action::None
    }

    /// The reading thread woke the UI, or the one that decodes covers.
    fn on_background(&mut self, cx: &mut EventCx) {
        if self.resetting.ended(cx) {
            self.reload();
        }
        let library = self.sync_library();
        let covers = self.covers.arrived();
        if self.poll(false) || covers || library {
            cx.redraw();
        }
    }

    /// What is being read now can be from before it.
    fn stats_were_reset(&mut self, _cx: &mut EventCx) {
        let read = self.loading.take();
        let opening = read.as_ref().is_some_and(|read| read.opening);
        self.start_loading((self.day_now)(), opening, read.and_then(|read| read.restore));
    }

    fn busy(&self) -> bool {
        self.loading.is_some() || self.resetting.running() || self.covers.busy()
    }

    fn on_wake(&mut self, _now: Instant) {
        nav::reload_stats(&mut self.nav, &self.store);
        self.clock_due = Some(Instant::now());
        self.follow_day();
    }

    /// Settings (a KOReader import, the goal) or Wi-Fi transfer (a book
    /// deleted) may have changed what it shows.
    fn on_return(&mut self, cx: &mut EventCx) {
        // A read that finished under the screen on top woke only that one.
        self.poll(false);
        self.sync_library();
        self.reload();
        cx.redraw();
    }
}

impl StatsScreen {
    fn first_book(&self) -> usize {
        self.page * self.per_page
    }

    /// What shows pressed or open.
    fn visual_state(&self) -> impl PartialEq + use<> {
        (
            (self.header.pressed(), self.nav.pressed(), self.tabs.pressed(), self.tabs.open),
            (self.week, self.month, self.year, self.filter, self.page),
            (self.goal.kind, self.goal.value(), self.goal.steps.pressed()),
            self.panel.as_ref().map(|p| (p.kind.clone(), p.side, p.page, p.pressed())),
            self.confirm.as_ref().map(|c| c.pressed()),
        )
    }

    fn gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        if let Some(confirm) = &mut self.confirm {
            match confirm.on_gesture(&g).map(Reply::accepts) {
                Some(true) => {
                    let id = self.confirm.take().map(|c| c.request);
                    self.panel = None;
                    self.resetting.start(&self.store, id, &self.waker);
                }
                Some(false) => self.confirm = None,
                None => {}
            }
            return Action::None;
        }
        // The bars stay in use beside a panel.
        if let Some(i) = self.nav.on_gesture(&g) {
            return match Place::ALL[i] {
                Place::Stats => {
                    self.panel = None;
                    Action::None
                }
                place => Action::OpenPlace(place),
            };
        }
        // Over a panel the battery is only a place beside it.
        if self.status.on_gesture(&g) && self.panel.is_none() {
            return Action::OpenTopDrawer;
        }
        if let Some(panel) = &mut self.panel {
            return match panel.on_gesture(&g, &mut self.goal, cx.now) {
                Some(what) => self.panel_asked(what, cx),
                None => Action::None,
            };
        }
        let opening = self.opening();
        if self.history.is_empty() && !opening {
            return Action::None;
        }
        // The tap that picks a tab is only that.
        if let Some(tab) = self.tabs.on_gesture(&g) {
            self.tabs.open = tab;
            return Action::None;
        }
        if opening {
            return Action::None;
        }
        match self.header.on_gesture(&g, cx.theme) {
            Some(HeaderEvent::Title) => {
                self.panel = Some(Panel::new(Kind::Filter, self.hand()));
                return Action::None;
            }
            Some(HeaderEvent::Changed(page)) => {
                self.page = page;
                return Action::None;
            }
            Some(HeaderEvent::Step { later }) => {
                self.step(later);
                return Action::None;
            }
            Some(HeaderEvent::Jump) | None => {}
        }
        match g {
            Gesture::Swipe { dir: Direction::Up, from, .. } => {
                let side = self.hand().for_swipe(from, cx.screen);
                self.panel = Some(Panel::new(Kind::Goal, side).opened_by_swipe(cx.now));
            }
            Gesture::Swipe { dir: Direction::Left, .. } => self.step(true),
            Gesture::Swipe { dir: Direction::Right, .. } => self.step(false),
            Gesture::Tap(p) => {
                let targets = targets(cx.theme, &self.view(), self.tabs.open, self.at());
                if let Some(hit) = page::hit(targets, p) {
                    self.hit(hit);
                }
            }
            _ => {}
        }
        Action::None
    }

    fn at(&self) -> At {
        At { week: self.week, month: self.month, year: self.year, page: self.page }
    }

    /// Opens what was tapped on a page.
    fn hit(&mut self, hit: Hit) {
        match hit {
            Hit::Day(day) => self.panel = Some(Panel::new(Kind::Day(day), self.hand())),
            Hit::Book(id) => self.panel = Some(Panel::new(Kind::Book(id), self.hand())),
            Hit::Month(day) => {
                self.month = self.history.around(Span::Month, day);
                self.tabs.open = Tab::Month;
            }
            Hit::Year(day) => {
                self.year = self.history.around(Span::Year, day);
                self.tabs.open = Tab::Year;
            }
            Hit::Finished => {
                (self.filter, self.page) = (Filter::Finished, 0);
                self.tabs.open = Tab::Books;
            }
        }
    }

    fn panel_asked(&mut self, what: Do, cx: &mut EventCx) -> Action {
        match what {
            Do::Close => self.panel = None,
            Do::Show(id) => self.panel = self.panel.as_ref().map(|day| day.show_book(id)),
            Do::Back => self.panel = self.panel.as_ref().and_then(Panel::back),
            Do::List(filter) => {
                if self.filter != filter {
                    (self.filter, self.page) = (filter, 0);
                }
                self.panel = None;
            }
            Do::Save(pick) => {
                let pick = match pick {
                    GoalPick::Kind(kind) => self.goal.choose(kind),
                    GoalPick::Value => Some(pick),
                };
                if let Some(pick) = pick {
                    save_goal(&mut self.goal, pick, &self.store, cx);
                    nav::reload_stats(&mut self.nav, &self.store);
                }
            }
            Do::Open => {
                let book = self.panel.as_ref().and_then(Panel::book).and_then(|id| self.shelf.openable(id));
                if let Some(book) = book {
                    return Action::OpenBook(Box::new(book.clone()));
                }
            }
            Do::Reset => {
                if let Some(id) = self.panel.as_ref().and_then(Panel::book).map(str::to_owned) {
                    self.ask_reset(id, cx.l10n);
                }
            }
        }
        Action::None
    }
}

/// The history and how far its books are read, from disk.
fn read(store: &Store, today: Option<Day>) -> Loaded {
    let history = History::load(&store.root(), today);
    let marks = read_marks(store, &history);
    (history, marks)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(super) use tests::{fit_samples, wide_fills};
