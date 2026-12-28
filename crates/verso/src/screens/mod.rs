//! Screens: what fills the display. One screen is active at a time (the top
//! of a stack); a screen owns its widgets and any sheet or pop-up it opens.
//! Toasts are app-wide.

mod about_book;
pub mod book_page;
pub mod books;
pub mod catalog;
pub mod contents;
pub mod developer;
pub mod dictionary;
pub mod downloads;
#[cfg(test)]
mod fit_tests;
pub mod folder_choice;
pub mod folders;
pub mod footnote;
pub mod format;
pub mod gallery;
pub mod koreader_import;
pub mod light_columns;
pub mod nav;
pub mod page_block;
pub mod paged_text;
pub mod progress;
pub mod prompts;
pub(crate) mod question;
pub mod reader;
pub mod reader_menu;
pub mod release_notes;
pub mod searched;
pub mod settings;
pub mod sleep_line;
pub mod stats;
pub mod text_choices;
pub mod top_drawer;
pub(crate) mod unheard;
pub mod untested;
pub mod update;

/// First-time setup shares the rows, panels and pages of Settings.
pub use settings::setup;

use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::Icon;
use crate::platform::{Battery, DarkRefresh, KeyAction, Orientation, RefreshMode, TextInput, TurnDirection, Update};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{LightPart, Step, Toast};

/// After the last key typed in a search, the wait before results update,
/// so each key redraws only the field.
pub const SEARCH_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(180);

/// What a screen wants to happen next.
pub enum Action {
    None,
    /// Open another screen on top of this one.
    Push(Box<dyn Screen>),
    /// Open several, the last on top: a page with the pages it's under.
    PushAll(Vec<Box<dyn Screen>>),
    /// Close this screen and go back to the one below.
    Pop,
    /// Leave Verso.
    Exit,
    /// Leave Verso at once with this exit code, for the launcher: install
    /// the staged update or go back (`verso_update::launcher`). Saves like
    /// any exit, and leaves a running SSH server running.
    ExitWith(i32),
    /// Turn the screen. The app saves like on exit and rebuilds its screens
    /// at the new size as they were (see [`RelayoutState`]).
    Orientation(Orientation),
    /// Switch every screen and the panel to the saved dark mode setting.
    DarkMode(bool),
    /// Apply new dark-mode waveform settings (and flash if dark mode is on).
    DarkRefresh(DarkRefresh),
    /// Auto-rotate's mode changed (and was saved): start or stop following
    /// the sensor, or keep another side.
    AutoRotate(crate::store::AutoRotate),
    /// Apply a saved background prelayout mode to the library under Settings.
    PrelayoutChanged,
    /// Open the Top Drawer (quick settings) over this screen.
    OpenTopDrawer,
    /// Open Settings on the tab used last, or at a page of it: Back then
    /// returns to this screen.
    OpenSettings(Option<settings::SettingsScreen>),
    /// Open the user guide as a book, from Help: Settings pops back to the
    /// Books screen, leaving any book open under it through the normal
    /// leave path, and the guide opens there. If the guide is already the
    /// open book, Settings just pops back to it.
    OpenUserGuide,
    /// Another button of the bottom bar, tapped on Stats: back to the Books
    /// screen, on Home, in Library or in Search.
    OpenPlace(nav::Place),
    /// Open a downloaded book from its page in a catalogue: the app pops back
    /// to the Books screen and it opens the `Book` there. The carried
    /// `Book` is the one `add_book` returned (or the library index's, for
    /// a download recorded in an earlier session), because Books under
    /// the catalogue hasn't taken the worker's new snapshot yet.
    OpenBook(Box<crate::library::Book>),
    /// The interface font was saved: draw the interface in it (`None`:
    /// Inter). The app saves like on exit and rebuilds its screens as they
    /// were, keeping the open book's reader.
    UiFont(Option<crate::store::UiFont>),
    /// The interface language changed: rebuild the screens in the new language.
    Language,
    /// One step of the brightness or the warmth, from a screen that shows
    /// them (`Screen::shows_light`). The app holds the levels and hands them
    /// back in `DrawCx::light`.
    StepLight(LightStep),
    /// The brightness or the warmth moved `by` levels under a finger, from
    /// such a screen. The light is saved once, when the finger is `lifted`.
    SlideLight {
        part: LightPart,
        by: i32,
        lifted: bool,
    },
    /// Auto brightness switched on or off, from such a screen.
    AutoBrightness(bool),
}

/// One step of the light (`Action::StepLight`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightStep {
    Brightness(Step),
    Warmth(Step),
}

/// What the screens were showing before the display turned, so the screens
/// rebuilt at the new size show the same: Home or the Library folder and
/// page (saved in `Navigation`), the open book at its saved position,
/// Reading Stats, the settings screens, and setup on top.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RelayoutState {
    /// The open book's id.
    pub open_book: Option<String>,
    /// The open book's next-in-folder book, preserved across relayout.
    pub next_book: Option<crate::library::Book>,
    /// Library (its saved folder and page) rather than Home.
    pub library_open: bool,
    /// The first item on Library's page: another layout has other pages.
    pub library_first: Option<usize>,
    /// The screen the saved pages of Library's other places are for.
    pub library_screen: Option<Rect>,
    /// The settings screens open over the other screens, bottom first.
    pub settings: Vec<settings::SettingsScreen>,
    /// Reading Stats was open over Home, showing this.
    pub in_stats: Option<stats::Resume>,
    /// First-time setup was open on top, on this page.
    pub setup: Option<setup::SetupResume>,
    /// The last book generation used, so the reopened book's replies never
    /// mix with ones still on their way to the old reader.
    pub book_generation: u64,
}

impl RelayoutState {
    /// For the log: ids and flags only. `Debug` would print the next book's
    /// title, authors and series, and a settings search's text, which the
    /// problem report's path redaction can't catch.
    pub fn summary(&self) -> String {
        let settings: Vec<String> = self.settings.iter().map(settings::SettingsScreen::log_name).collect();
        format!(
            "book {}, next {}, library {}, settings [{}], stats {}, setup {}, generation {}",
            self.open_book.as_deref().unwrap_or("-"),
            self.next_book.as_ref().map_or("-", |b| b.id.as_str()),
            self.library_open,
            settings.join(", "),
            self.in_stats.is_some(),
            self.setup.is_some(),
            self.book_generation,
        )
    }
}

pub trait Screen {
    /// The screen's name in the log: the type's, or a fixed word. Never
    /// anything about a book or folder.
    fn name(&self) -> &'static str {
        let path = std::any::type_name::<Self>();
        path.rsplit("::").next().unwrap_or(path)
    }

    /// True when drawing replaces every pixel, so the app can skip its clear.
    fn fills_canvas(&self) -> bool {
        false
    }

    /// True while drawing leaves the canvas as it is (the previous screen
    /// stays up while a book or Stats opens), so the app skips drawing and
    /// diffing.
    fn keeps_canvas(&self) -> bool {
        false
    }

    /// True for a panel that stands on the screen below it, which is drawn
    /// under it as it was.
    fn over(&self) -> bool {
        false
    }

    /// True for a screen with its own flash cadence (the reader's
    /// `page_flash`): the app's `screen_flash` count skips opening and
    /// closing it, but not the lists in it (`take_page_change`).
    fn paces_flashes(&self) -> bool {
        false
    }

    /// True once after the screen showed another page of a list without a
    /// flash, which counts towards `screen_flash` like a screen change.
    fn take_page_change(&mut self) -> bool {
        false
    }

    /// Power or the prelayout setting changed, even under another screen.
    fn update_prelayout(&mut self, _battery: Option<Battery>) {}

    /// True while a drawing shows the current battery reading, so a battery
    /// change redraws. The Top Drawer shows it on its own.
    fn shows_live_battery(&self) -> bool {
        true
    }

    /// True while a drawing shows the light's levels (`DrawCx::light`), so a
    /// level the Kindle's auto brightness picks redraws.
    fn shows_light(&self) -> bool {
        false
    }

    /// True while a finger slides the light (`Action::SlideLight`), also while
    /// it rests: a level the Kindle's auto brightness picks waits for the lift.
    fn sliding_light(&self) -> bool {
        false
    }

    /// True in the states where a swipe down, from anywhere, opens the Top
    /// Drawer: no question, keyboard or selection open, no work that a page
    /// shows, and nothing under the finger that follows it. The drawer takes
    /// the place of a panel (`top_drawer_opened`). The app cancels the touch
    /// this screen saw start.
    fn allows_top_drawer(&self) -> bool {
        false
    }

    /// Leaves an open book the way closing it does and opens the user guide
    /// in its place (`Action::OpenUserGuide`); False, with the reader's
    /// error shown, when saving the book failed and it stays open.
    fn open_user_guide(&mut self, _cx: &mut EventCx) -> bool {
        false
    }

    /// Shows `place` (`Action::OpenPlace`): the app has popped back to this
    /// screen, and does what it returns.
    fn open_place(&mut self, _place: nav::Place, _cx: &mut EventCx) -> Action {
        Action::None
    }

    /// Opens `book` (`Action::OpenBook`): the app has popped back to this
    /// screen, so Books opens the book the normal way. False where this
    /// screen opens no books; the app then shows the book as gone.
    fn open_book(&mut self, _book: &crate::library::Book, _cx: &mut EventCx) -> bool {
        false
    }

    /// The reading statistics were reset by a page that has closed: reads again
    /// what it shows of them. The screens below do so when they are back on top
    /// (`on_return`).
    fn stats_were_reset(&mut self, _cx: &mut EventCx) {}

    /// Settings, for a quick settings tile that opens them (`at`; None: just
    /// Settings): goes there itself. False on every other screen, and where it
    /// can't; the app then opens them on top.
    fn go_to_settings(&mut self, _at: Option<&settings::SettingsScreen>, _cx: &mut EventCx) -> bool {
        false
    }

    /// The Top Drawer opens over this screen: close what it replaces (a panel,
    /// the Reader Menu), as a tap beside it would.
    fn top_drawer_opened(&mut self, _cx: &mut EventCx) {}

    /// The screen pushed over this one closed; this one is on top again.
    fn on_return(&mut self, _cx: &mut EventCx) {}

    /// The screen is being popped or dropped without a rebuild: leaving it.
    fn on_leave(&mut self) {}

    /// Whether the app shows something over this screen: the Top Drawer, a
    /// prompt, or a screen pushed on top. Set before each
    /// `after_present` and when a screen is pushed, so the reader's timer
    /// pauses under them and frames drawn under them never restart it.
    fn set_covered(&mut self, _covered: bool) {}

    /// Notes what this screen shows, before the display turns.
    fn relayout_state(&self, _state: &mut RelayoutState) {}

    /// Hands over the open book's reader before a rebuild that keeps the
    /// screen size (an interface font change), so the book isn't opened
    /// and laid out again.
    fn take_reader(&mut self) -> Option<books::KeptReader> {
        None
    }

    /// The library index this screen already holds, for a screen opened
    /// over it (Settings' *Save books to*). Shared, never cloned, and
    /// never waited on: `None` where no index is held yet, so the caller
    /// falls back to the library folders alone.
    fn library_snapshot(&self) -> Option<std::sync::Arc<crate::library::LibraryIndex>> {
        None
    }

    /// The book thread, and the book open in it, for a screen opened over
    /// this one that shows a page (Settings' Text and Layout).
    fn book_thread(&self) -> Option<crate::document::thread::BookThread> {
        None
    }

    /// Draws the whole screen. Called whenever anything may have changed;
    /// only what actually changed reaches the display.
    fn draw(&mut self, cx: &mut DrawCx);

    /// Request `cx.redraw()` for visual changes, including pressed controls.
    /// Stack actions, toasts and explicit refreshes invalidate automatically.
    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action;

    /// Called before draining a batch of already-queued events.
    fn begin_batch(&mut self) {}
    /// Called after draining a batch of already-queued events, before drawing.
    fn finish_batch(&mut self, _cx: &mut EventCx) {}

    /// A page-turn button was pressed: the reader turns a page, and screens
    /// with a `Pager` move to the next or previous page as a swipe would.
    fn on_key(&mut self, _key: KeyAction, _cx: &mut EventCx) -> Action {
        Action::None
    }

    /// True if a focused field or its text-entry overlay consumed the input.
    fn on_text_input(&mut self, _input: &TextInput, _cx: &mut EventCx) -> bool {
        false
    }

    /// When `on_tick` wants to be called (timers, e.g. a held stepper).
    fn deadline(&self) -> Option<Instant> {
        None
    }

    fn on_tick(&mut self, _cx: &mut EventCx) -> Action {
        Action::None
    }

    /// Bounded layout work after presentation, interleaved with input. Returns
    /// whether visible state changed; cache-only progress needs no redraw.
    fn has_idle_work(&self) -> bool {
        false
    }
    fn on_idle(&mut self, _text: &mut crate::gfx::TextRenderer) -> bool {
        false
    }

    /// Used by scripted screenshots to wait for asynchronous screen changes.
    fn busy(&self) -> bool {
        false
    }

    /// Slow work to do once the current frame is on screen (so a "please
    /// wait" message shows first).
    fn has_pending_work(&self) -> bool {
        false
    }

    fn run_pending_work(&mut self, _cx: &mut EventCx) -> Action {
        Action::None
    }

    /// A worker has new results. Request `cx.redraw()` only for visual changes;
    /// consuming cache-only or stale results does not invalidate the screen.
    fn on_background(&mut self, _cx: &mut EventCx) {}
    /// Called after pixels reach the platform, before waiting for input.
    fn after_present(&mut self) {}
    /// True while a page turn waits for its page: the page on screen is about
    /// to go, so it isn't cleaned up now (`App::turn_debt`).
    fn turning(&self) -> bool {
        false
    }
    /// True once after a frame that showed a page turn (for the exit
    /// performance line).
    fn take_page_turn(&mut self) -> bool {
        false
    }
    /// The exit was refused (see `on_quit`): drop any pending exit intent, or
    /// the main loop would ask again before it reads another touch.
    fn exit_refused(&mut self) {}
    /// Save before a normal shutdown.
    fn on_quit(&mut self) -> anyhow::Result<()> {
        self.on_sleep();
        Ok(())
    }

    /// The device is going to sleep.
    fn on_sleep(&mut self) {}
    /// The device woke up.
    fn on_wake(&mut self, _now: Instant) {}
    /// Switching dark mode live from the Top Drawer.
    fn set_dark(&mut self, _dark: bool, _cx: &mut EventCx) {}
    /// True when an auto-rotate turn may rebuild the screens now: nothing
    /// this one shows or does is lost, because [`RelayoutState`] brings it
    /// back. Any screen saying no holds the turn, which is why that's the
    /// default: a rebuild drops sheets and typed text, and quits whatever
    /// else is on the stack (it would stop a Wi-Fi transfer).
    fn can_auto_turn(&self) -> bool {
        false
    }
    /// True while re-rendering the current view for a new polarity.
    fn waiting_for_dark(&self) -> bool {
        false
    }
    /// What the sleep screen shows, with bounded cover decoding; `None`
    /// means Verso's own title page.
    fn sleep_art(&mut self, _width: u32, _height: u32) -> Option<SleepArt> {
        None
    }
    /// The sleep screen reached the panel.
    fn after_sleep_present(&mut self) {}
}

/// The sleep screen: the book's cover, a sleep picture over its background,
/// or the book's title and authors when it has no cover that decodes.
pub enum SleepArt {
    /// The cover, with the line to draw under it.
    Cover(crate::library::covers::CoverImage, Option<(sleep_line::SleepLine, sleep_line::Under)>),
    Picture(crate::library::sleep::Picture, crate::store::SleepBackground),
    Title {
        title: String,
        authors: String,
        line: Option<sleep_line::SleepLine>,
    },
}

/// What a screen can use while handling an event.
pub struct EventCx<'a> {
    pub theme: &'a Theme,
    /// The whole screen.
    pub screen: Rect,
    pub now: Instant,
    /// The last battery reading (None: no battery, or unknown).
    pub battery: Option<Battery>,
    /// Dark mode, counting a switch still waiting to commit. Screens use it
    /// only for cadence (whether a cleanup flash is worth it); the waveform
    /// is `plan_refresh`'s choice.
    pub dark: bool,
    pub l10n: crate::i18n::L10n,
    pub(crate) toast: &'a mut Option<Toast>,
    pub(crate) forced: &'a mut Vec<Update>,
    pub(crate) needs_redraw: &'a mut bool,
    /// The page turn animation the next frame asks for (`EventCx::swipe`).
    pub(crate) swipe: &'a mut Option<TurnDirection>,
}

impl EventCx<'_> {
    /// Invalidate the screen after changing its visible state.
    pub fn redraw(&mut self) {
        *self.needs_redraw = true;
    }

    /// Shows a short message at the bottom of the screen.
    pub fn toast(&mut self, text: impl Into<String>, icon: Option<Icon>) {
        *self.toast = Some(Toast::new(text, icon, self.now));
        self.redraw();
    }

    /// Says that something didn't work: the message stays longer.
    pub fn toast_error(&mut self, text: impl Into<String>) {
        *self.toast = Some(Toast::error(text, self.now));
        self.redraw();
    }

    /// `toast_error` on two lines: what didn't work, and why.
    pub fn toast_error_why(&mut self, text: impl Into<String>, why: impl Into<String>) {
        *self.toast = Some(Toast::error(text, self.now).with_detail(why));
        self.redraw();
    }

    /// Says what is under way until `end_working_toast`, or another message.
    pub fn toast_working(&mut self, text: impl Into<String>) {
        *self.toast = Some(Toast::working(text));
        self.redraw();
    }

    /// Takes away a `toast_working` message.
    pub fn end_working_toast(&mut self) {
        if self.toast.take_if(|t| t.until.is_none()).is_some() {
            self.redraw();
        }
    }

    /// Refreshes `rect` with `mode` in the next frame, even if nothing changed
    /// there (e.g. a full flash to clear ghosting).
    pub fn refresh(&mut self, rect: Rect, mode: RefreshMode) {
        self.forced.push(Update { rect, mode });
        self.redraw();
    }

    /// Asks the display to swipe the next frame's full-screen `Page`
    /// refresh in as a page turn going `dir` (`Platform::set_next_swipe`).
    /// The display decides whether it can.
    pub fn swipe(&mut self, dir: TurnDirection) {
        *self.swipe = Some(dir);
    }
}

#[cfg(test)]
mod relayout_state_tests {
    use super::*;

    /// The log line carries no book metadata or typed text: problem reports
    /// redact paths only.
    #[test]
    fn summary_holds_ids_not_titles_or_typed_text() {
        let mut next = crate::library::selection_tests::book(7);
        next.metadata.authors = "Some Author".into();
        next.metadata.series = "Some Series".into();
        let state = RelayoutState {
            open_book: Some("abc".into()),
            next_book: Some(next),
            settings: vec![
                settings::SettingsScreen::Page(settings::PageId::Library),
                settings::SettingsScreen::Search {
                    query: "private words".into(),
                    tab: settings::PageId::Library,
                    panel: None,
                },
            ],
            book_generation: 2,
            ..Default::default()
        };
        let line = state.summary();
        assert_eq!(
            line,
            "book abc, next 7, library false, settings [Library, Search], stats false, setup false, generation 2"
        );
        for leak in ["Title 7", "Some Author", "Some Series", "private words", "/books/"] {
            assert!(!line.contains(leak), "{leak} in {line}");
        }
    }
}
