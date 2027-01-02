//! The app: owns the canvas and the screen stack, turns gestures and timers
//! into redraws, and works out which parts of the display to refresh.
//!
//! App-wide overlays draw in fixed z-order over the active screen: `TopDrawer`,
//! `UsbPrompt`, `ExitPrompt` (only with Confirm before exiting on) and `Toast`.
//! `fast_debt` queues areas last refreshed with `RefreshMode::Fast` (1-bit DU)
//! for an automatic `Tidy` pass once the finger lifts, and `turn_debt` a page
//! turned with it for a `Page` pass once the reader pauses.
//! What a finger is on is marked by `app/marks.rs`, until its result shows.
//! Live orientation changes save screens via `prepare_orientation`, drop
//! the old stack so workers stop cleanly, and rebuild from `RelayoutState`.

use std::time::{Duration, Instant};

use crate::geom::Rect;
use crate::gfx::{Canvas, HAlign, IconRenderer, TextRenderer};
use crate::platform::ambient::{Sample, Window};
use crate::platform::{
    Battery, DarkRefresh, DeviceInfo, Frontlight, KeyAction, KeyFrom, LightRange, Orientation, RefreshMode,
    SleepRefusal, StartupLight, TextInput, TurnDirection, Update,
};
use crate::reader::FAST_TURN_PAUSE;
use crate::screens::prompts::{ExitChoice, ExitPrompt, UsbPrompt};
use crate::screens::top_drawer::{DrawerWorker, TopDrawer};
use crate::screens::{Action, EventCx, LightStep, RelayoutState, Screen, SleepArt, unheard};
use crate::store::{AutoRotate, SleepBackground};
use crate::ui::damage::{self, FrameDiff};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK2, PAPER, Theme};
use crate::ui::widget::{DrawCx, Ground, LightState};
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::{LightPart, Step, Toast};

mod drawer;
mod marks;
mod screenshot;
pub use drawer::Services;
pub use marks::{BUSY_AFTER, MARK_TIME};

const DARK_SWITCH_WAIT: Duration = Duration::from_millis(500);

/// How long after a brightness step with auto brightness on the light's
/// samples are skipped: one read before the level was written would move the
/// level back. A held `+` or `−` steps faster than this.
const AUTO_STEP_SETTLE: Duration = Duration::from_millis(500);

pub struct App {
    canvas: Canvas,
    text: TextRenderer,
    icons: IconRenderer,
    theme: Theme,
    diff: FrameDiff,
    stack: Vec<Box<dyn Screen>>,
    toast: Option<Toast>,
    /// Where the toast was drawn last.
    toast_rect: Rect,
    /// What the screen on top drew that messages keep clear of: a kept canvas
    /// still shows it.
    ground: Option<Ground>,
    /// The current touch started on the toast.
    toast_touch: bool,
    /// The countdown whose message that touch started on: a finish that replaces
    /// the message before the lift mustn't turn the cancel into a dismiss.
    toast_touch_countdown: Option<Instant>,
    /// Refreshes asked for regardless of what changed.
    forced: Vec<Update>,
    /// Areas last refreshed with `Fast` (black and white only). They get a
    /// clean `Tidy` refresh once the finger lifts, even if nothing changed.
    fast_debt: Vec<Rect>,
    /// The panels, sheets, keyboards and messages in the frame on the panel
    /// (`DrawCx::panels`).
    panels: Vec<Rect>,
    /// What is tapped or about to be, on the panel (`app/marks.rs`).
    marks: marks::Marks,
    /// When a page turned with `Fast`, while the page on screen still owes its
    /// clean-up: one full-screen `Page` refresh. The next frame that isn't
    /// another fast turn pays it, whatever it is for (a menu, a closed book);
    /// with no such frame, `turn_clean_up_due` asks for one.
    turn_debt: Option<Instant>,
    /// The canvas a screen keeps (`keeps_canvas`) was drawn over by an
    /// overlay or the sleep screen, so it no longer shows the kept frame.
    kept_dirty: bool,
    /// A screen opened or closed since the last frame (`Settings::screen_flash`).
    screen_changed: bool,
    /// Screen changes since the last large flash, outside the reader.
    screen_changes: u32,
    touch_down: bool,
    needs_redraw: bool,
    asleep: bool,
    exit: bool,
    exit_prompt: Option<ExitPrompt>,
    /// The exit code a screen asked for (`Action::ExitWith`).
    exit_code: Option<i32>,
    stop_ssh_on_exit: bool,
    pub frontlight: Option<Frontlight>,
    light_request: Option<Frontlight>,
    /// The drawer or a screen that shows the light changed it: once neither
    /// shows, the level is saved where the store keeps it
    /// (`Store::keeps_light`).
    light_changed: bool,
    /// The light's and the warmth's top step on this model.
    light_range: LightRange,
    /// Auto brightness is on (`Settings::auto_brightness`, off by default):
    /// the Kindle picks the brightness and `on_auto_light` follows it. A
    /// step of the brightness leaves it on.
    auto_brightness: bool,
    /// Auto brightness switched on or off, for the platform.
    auto_brightness_request: Option<bool>,
    /// The word Auto just turned it off: the level it left the light at is
    /// still to come (`on_light_level`).
    auto_settling: bool,
    /// A brightness stepped with auto brightness on, for the platform.
    auto_level_request: Option<u8>,
    /// Those steps, until a sample shows what the Kindle made of them: the
    /// level before them, and when the last one was.
    auto_stepped: Option<(u8, Instant)>,
    /// The samples for the next `ambient:` summary line, and when the last
    /// line went out.
    ambient: Window,
    ambient_last_summary: Option<Instant>,
    pub battery: Option<Battery>,
    usb_prompt: Option<UsbPrompt>,
    usb_connected: bool,
    wake_cleanup: Option<Instant>,
    dark_pending: Option<(bool, Instant)>,
    dark_refresh_request: Option<DarkRefresh>,
    /// The page turn animation a screen asked for (`EventCx::swipe`), for
    /// the platform before the next `present`.
    swipe: Option<TurnDirection>,
    /// Which turns auto-rotate follows (Off without the sensor).
    auto_rotate: AutoRotate,
    /// Auto-rotate switched on or off, for the platform.
    auto_rotate_request: Option<bool>,
    /// The way the sensor last said the device is held, a turn auto-rotate
    /// doesn't follow included; `None` while auto-rotate is off.
    held: Option<Orientation>,
    orientation: Orientation,
    /// A screen asked to turn the display; see `prepare_orientation`.
    orientation_request: Option<Orientation>,
    /// A saved interface font to apply; see `prepare_rebuild`.
    ui_font_request: Option<Option<crate::store::UiFont>>,
    /// A saved language to show; see `prepare_rebuild`.
    language_request: bool,
    /// The language the screens were built in (`Store::l10n` when they were).
    l10n: crate::i18n::L10n,
    /// Auto-rotate's latest turn, waiting while a finger is down or a book
    /// is being laid out.
    turn: Option<Orientation>,
    /// The save before the pending turn failed (and was shown): no retry
    /// until the next touch ends or a new turn is asked for.
    relayout_blocked: bool,
    services: Option<Services>,
    /// The quick-settings drawer while it's open, over the top screen and
    /// under the prompts and toasts.
    drawer: Option<TopDrawer>,
    /// Switches Wi-Fi, Bluetooth and SSH for the Top Drawer and Settings →
    /// General; made on first use and kept, so a switch finishes
    /// (and its result is kept) after either screen closes.
    net: Option<std::sync::Arc<DrawerWorker>>,
    /// `NetState::finished` when the claimed SSH name was last checked.
    net_seen: u64,
    /// The drawer's Sleep tile, for the platform (`take_sleep_request`).
    sleep_request: bool,
    /// The area the drawer covered when its Sleep tile asked: a refusal
    /// returns to the screen and flashes it.
    sleep_drawer: Option<Rect>,
    /// A problem report the drawer's Report tile is building.
    report: Option<crate::report::Building>,
    /// The drawer's Sync tile sent *Sync now* and waits for the answer
    /// with this id.
    syncing: Option<u64>,
    /// `screenshot()` asked: the next drawn frame copies the canvas (after
    /// a dark-mode switch, if one holds frames back).
    screenshot_pending: bool,
    /// The save of the last copy, on its own thread.
    screenshot: Option<screenshot::Saving>,
    /// A delayed capture (the Screenshot tile's tap) fires at this time.
    screenshot_due: Option<Instant>,
}

/// Whether `flash` is over at least half of `rect`.
fn covers_most(flash: &Rect, rect: &Rect) -> bool {
    let area = |r: Rect| i64::from(r.w) * i64::from(r.h);
    2 * area(flash.intersect(rect).unwrap_or_default()) >= area(*rect)
}

impl App {
    pub fn new(info: &DeviceInfo, theme: Theme, screen: Box<dyn Screen>) -> Self {
        let canvas = Canvas::with_mode(info.width, info.height, info.color);
        Self {
            diff: FrameDiff::new(&canvas),
            canvas,
            text: TextRenderer::new(),
            icons: IconRenderer::default(),
            theme,
            stack: vec![screen],
            toast: None,
            toast_rect: Rect::default(),
            ground: None,
            toast_touch: false,
            toast_touch_countdown: None,
            forced: Vec::new(),
            fast_debt: Vec::new(),
            panels: Vec::new(),
            marks: marks::Marks::default(),
            turn_debt: None,
            kept_dirty: false,
            screen_changed: false,
            screen_changes: 0,
            touch_down: false,
            needs_redraw: true,
            asleep: false,
            exit: false,
            exit_prompt: None,
            exit_code: None,
            stop_ssh_on_exit: false,
            frontlight: None,
            light_request: None,
            light_changed: false,
            light_range: LightRange::default(),
            auto_brightness: false,
            auto_brightness_request: None,
            auto_settling: false,
            auto_level_request: None,
            auto_stepped: None,
            ambient: Window::default(),
            ambient_last_summary: None,
            battery: None,
            usb_prompt: None,
            usb_connected: false,
            wake_cleanup: None,
            dark_pending: None,
            dark_refresh_request: None,
            swipe: None,
            auto_rotate: AutoRotate::Off,
            auto_rotate_request: None,
            held: None,
            orientation: Orientation::Portrait,
            orientation_request: None,
            ui_font_request: None,
            language_request: false,
            l10n: crate::i18n::L10n::default(),
            turn: None,
            relayout_blocked: false,
            services: None,
            drawer: None,
            net: None,
            net_seen: 0,
            sleep_request: false,
            sleep_drawer: None,
            report: None,
            syncing: None,
            screenshot_pending: false,
            screenshot: None,
            screenshot_due: None,
        }
    }

    /// Gives the app what the Top Drawer needs. Without it the drawer stays closed.
    pub fn set_services(&mut self, services: Services) {
        self.l10n = services.store.l10n();
        self.services = Some(services);
    }

    /// The orientation the canvas is drawn in (set at startup or by `relayout`).
    pub fn set_orientation(&mut self, orientation: Orientation) {
        self.orientation = orientation;
    }

    /// Draws the interface in `font` instead of Inter (`None`); false when
    /// its file can't be read and Inter stays, which the store notes for
    /// Settings → General → Interface font. Call before screens measure text: at startup
    /// (after `set_services`), before the first frame, or in `prepare_rebuild`.
    pub fn set_ui_font(&mut self, font: Option<&crate::store::UiFont>) -> bool {
        let loaded = self.text.set_ui_font(font.map(|f| (f.name.as_str(), f.file.as_path())));
        if let Some(services) = &self.services {
            services.store.set_ui_font_failed(!loaded);
        }
        loaded
    }

    /// Sets whether the canvas copies out inverted for dark mode.
    pub fn set_dark(&mut self, dark: bool) {
        self.dark_pending = None;
        self.canvas.set_dark(dark);
    }

    /// Pictures are drawn with the saved `Settings::deep_blacks`.
    fn sync_deep_blacks(&mut self) {
        if let Some(services) = &self.services {
            self.canvas.set_deep_blacks(services.store.settings().deep_blacks);
        }
    }

    fn dark_mode(&self) -> bool {
        self.dark_pending.map_or(self.canvas.is_dark(), |(dark, _)| dark)
    }

    fn commit_dark_switch(&mut self, dark: bool) {
        self.dark_pending = None;
        self.canvas.set_dark(dark);
        self.refresh_all(RefreshMode::Full);
    }

    /// Tells every screen about a saved dark mode switch, and shows it once
    /// the top one has re-rendered.
    fn switch_dark(&mut self, dark: bool) {
        self.with_event_cx(dark, |cx, stack| {
            for screen in stack {
                screen.set_dark(dark, cx);
            }
        });
        if self.stack.last().is_some_and(|s| s.waiting_for_dark()) {
            self.dark_pending = Some((dark, Instant::now() + DARK_SWITCH_WAIT));
        } else {
            self.commit_dark_switch(dark);
        }
    }

    fn finish_dark_wait_if_ready(&mut self) {
        if let Some((dark, _)) = self.dark_pending
            && !self.stack.last().is_some_and(|s| s.waiting_for_dark())
        {
            self.commit_dark_switch(dark);
        }
    }

    /// Auto-rotate at startup (the platform was told already).
    pub fn set_auto_rotate(&mut self, mode: AutoRotate) {
        self.auto_rotate = mode;
    }

    /// The sensor says the device is held another way. Auto-rotate follows
    /// the turns its mode allows (portrait only keeps 180° turns). The turn
    /// waits while a finger is down, while a screen says no (see
    /// [`Screen::can_auto_turn`]) and while a prompt is up; the latest one
    /// wins, and turning back cancels it.
    pub fn on_turned(&mut self, orientation: Orientation) {
        if self.auto_rotate.is_on() {
            self.held = Some(orientation);
            self.follow_held();
        }
    }

    /// Turns where auto-rotate's mode puts the screen (`AutoRotate::pick`).
    fn follow_held(&mut self) {
        let to = self.auto_rotate.pick(self.held, self.orientation);
        self.relayout_blocked = false;
        self.turn = (to != self.orientation).then_some(to);
    }

    /// Saves the screens before handing the pending orientation to the
    /// platform, with what they showed so `relayout` can rebuild the same.
    /// A failed save leaves the request pending, and it's tried again only
    /// after the next touch or a new turn, not on every loop iteration.
    pub fn prepare_orientation(&mut self) -> Option<(Orientation, RelayoutState)> {
        if self.relayout_blocked {
            return None;
        }
        let orientation = match (self.orientation_request, self.turn) {
            (Some(o), _) => o,
            (None, Some(o)) if self.can_auto_turn() => o,
            _ => return None,
        };
        let state = self.relayout_state();
        if !self.prepare_relayout() {
            self.relayout_blocked = true;
            return None;
        }
        (self.orientation_request, self.turn) = (None, None);
        // The new screens read the saved language (see `prepare_rebuild`).
        self.take_language();
        Some((orientation, state))
    }

    /// Saves the screens and applies a saved interface font or language (a
    /// screen returned `Action::UiFont` or `Action::Language`), with what
    /// they showed so `rebuild` can build the same in the new font or
    /// language. A failed save leaves it pending like `prepare_orientation`.
    ///
    /// This is the only place the shown language changes: screens take it
    /// when they're built and never re-sync it. A language change waits
    /// while the exit prompt is up (it isn't rebuilt), and drops a toast
    /// already shown in the old language.
    pub fn prepare_rebuild(&mut self) -> Option<RelayoutState> {
        let saved = self.services.as_ref().map_or(self.l10n, |s| s.store.l10n());
        if self.language_request && saved == self.l10n {
            // Switched back before the rebuild, or saved again unchanged.
            self.language_request = false;
        }
        let language_waits = self.language_request && self.exit_prompt.is_some();
        if self.relayout_blocked || language_waits || (self.ui_font_request.is_none() && !self.language_request) {
            return None;
        }
        let state = self.relayout_state();
        if !self.prepare_relayout() {
            self.relayout_blocked = true;
            return None;
        }
        if let Some(font) = self.ui_font_request.take() {
            self.set_ui_font(font.as_ref());
        }
        self.take_language();
        Some(state)
    }

    /// Shows the saved language from here on, for the screens about to be
    /// built in it; a toast in the old language goes.
    fn take_language(&mut self) {
        if !std::mem::take(&mut self.language_request) {
            return;
        }
        if let Some(services) = &self.services {
            let saved = services.store.l10n();
            if saved != self.l10n {
                log::info!("interface language: {}", saved.code());
                self.l10n = saved;
                self.toast = None;
            }
        }
    }

    /// A held auto-rotate turn may happen now. The exit prompt isn't
    /// rebuilt, so it'd keep the old layout; the USB prompt is.
    fn can_auto_turn(&self) -> bool {
        !self.touch_down && self.exit_prompt.is_none() && self.stack.iter().all(|s| s.can_auto_turn())
    }

    /// Saves auto-rotate's mode. Off saves the current orientation as the
    /// manual one, so the screen stays where it is.
    fn switch_auto_rotate(&mut self, mode: AutoRotate) -> bool {
        let Some(services) = &self.services else { return false };
        let orientation = self.orientation;
        let saved = services.store.update_settings(|s| {
            s.auto_rotate = mode;
            if !mode.is_on() {
                s.orientation = orientation;
            }
        });
        if let Err(e) = saved {
            log::error!("saving auto-rotate: {e:#}");
            self.toast = Some(Toast::error(self.l10n.t("toast-save-auto-rotate-failed"), Instant::now()));
            self.needs_redraw = true;
            return false;
        }
        self.auto_rotate_changed(mode);
        true
    }

    /// Auto-rotate's mode changed (saved already). Switching on starts the
    /// sensor, which reports the way the device is held; a change between
    /// modes turns the screen onto the newly kept side at once.
    fn auto_rotate_changed(&mut self, mode: AutoRotate) {
        let was = self.auto_rotate;
        self.auto_rotate = mode;
        if was != mode {
            log::info!("auto-rotate: {mode:?}");
        }
        if was.is_on() != mode.is_on() {
            self.auto_rotate_request = Some(mode.is_on());
        }
        if mode.is_on() {
            if !mode.allows(self.orientation) {
                // Explicit axis switch (e.g. Portrait <-> Landscape): turn
                // like a manual arrow rather than waiting on `can_auto_turn`.
                self.relayout_blocked = false;
                self.orientation_request = Some(mode.pick(self.held, self.orientation));
                self.turn = None;
            } else {
                self.follow_held();
            }
        } else {
            (self.held, self.turn) = (None, None);
        }
    }

    /// Seeds `held` from a synchronous sensor read when turning auto-rotate
    /// on, so an axis switch goes straight to the flipped side in one relayout.
    pub fn seed_held(&mut self, held: Option<Orientation>) {
        let Some(o) = held else { return };
        if !self.auto_rotate.is_on() || self.held.is_some() {
            return;
        }
        self.held = Some(o);
        if self.orientation_request.is_some() {
            let want = self.auto_rotate.pick(self.held, self.orientation);
            self.orientation_request = (want != self.orientation).then_some(want);
        } else {
            self.follow_held();
        }
    }

    /// An arrow chose this orientation (saved already, with auto-rotate
    /// off): auto-rotate stops, and the screen turns unless it's there.
    fn lock_orientation(&mut self, orientation: Orientation) {
        self.auto_rotate_changed(AutoRotate::Off);
        if orientation != self.orientation {
            self.relayout_blocked = false;
            self.orientation_request = Some(orientation);
        }
    }

    /// What the screens show, bottom to top.
    pub fn relayout_state(&self) -> RelayoutState {
        let mut state = RelayoutState::default();
        for s in &self.stack {
            s.relayout_state(&mut state);
        }
        state
    }

    /// Saves every screen like a normal exit, before a relayout. On failure
    /// the error is shown and the screens stay as they are.
    fn prepare_relayout(&mut self) -> bool {
        if let Some((dark, _)) = self.dark_pending.take() {
            self.commit_dark_switch(dark);
        }
        self.on_gesture(Gesture::Cancel(crate::geom::Point::default()));
        self.drop_drawer();
        for s in &mut self.stack {
            if let Err(e) = s.on_quit() {
                log::error!("before turning the screen: {e:#}");
                self.toast = Some(Toast::error(e.to_string(), Instant::now()));
                self.needs_redraw = true;
                return false;
            }
        }
        true
    }

    /// Replaces the screens with ones built for a new screen size (after
    /// `prepare_orientation`, whose `RelayoutState` says what to rebuild).
    /// The old screens are dropped first, so their workers stop before the
    /// new ones start.
    pub fn relayout(
        &mut self,
        info: &DeviceInfo,
        orientation: Orientation,
        build: impl FnOnce(&Theme, Rect) -> Vec<Box<dyn Screen>>,
    ) {
        self.stack.clear();
        self.drawer = None;
        self.orientation = orientation;
        let dark = self.dark_mode();
        self.dark_pending = None;
        self.canvas = Canvas::with_mode(info.width, info.height, info.color);
        self.canvas.set_dark(dark);
        self.diff = FrameDiff::new(&self.canvas);
        let stack = build(&self.theme, self.canvas.bounds());
        self.replace_stack(stack);
    }

    /// Replaces the screens with ones built at the same size in the new
    /// interface font (after `prepare_rebuild`). The open book's reader is
    /// taken from the old screens and handed to `build`, so the book isn't
    /// laid out again; the rest are dropped first, as in `relayout`.
    pub fn rebuild(
        &mut self,
        build: impl FnOnce(&Theme, Rect, Option<crate::screens::books::KeptReader>) -> Vec<Box<dyn Screen>>,
    ) {
        let kept = self.stack.iter_mut().find_map(|s| s.take_reader());
        self.stack.clear();
        self.drawer = None;
        let stack = build(&self.theme, self.canvas.bounds(), kept);
        self.replace_stack(stack);
    }

    /// The tail of `relayout` and `rebuild`: the new screens, a fresh USB
    /// prompt and a full refresh.
    fn replace_stack(&mut self, stack: Vec<Box<dyn Screen>>) {
        self.stack = stack;
        assert!(!self.stack.is_empty(), "relayout needs at least one screen");
        if self.usb_prompt.is_some() {
            self.usb_prompt = Some(UsbPrompt::new(self.l10n));
        }
        // Its screen is gone, and with it who would say that it is done.
        self.end_working_toast();
        self.ground = None;
        self.marks.clear();
        self.toast_touch = false;
        self.touch_down = false;
        // It can have ended before, and won't wake the app again.
        if !self.asleep {
            self.tell_unheard();
        }
        self.refresh_all(RefreshMode::Full);
    }

    /// What the last frame showed on top, for the log.
    pub fn screen_name(&self) -> &'static str {
        if self.exit_prompt.is_some() {
            "ExitPrompt"
        } else if let Some(prompt) = &self.usb_prompt {
            prompt.name()
        } else if self.drawer.is_some() {
            "TopDrawer"
        } else {
            self.stack.last().map_or("", |s| s.name())
        }
    }

    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    pub fn wants_exit(&self) -> bool {
        self.exit
    }

    /// Leaves without asking, with `code` for the launcher.
    pub fn exit_with(&mut self, code: i32) {
        self.apply(Action::ExitWith(code));
    }

    /// The process exit code: 0, or what a screen asked the launcher for.
    pub fn exit_code(&self) -> i32 {
        self.exit_code.unwrap_or(0)
    }

    /// Opens a screen over the current one (first-time setup at startup).
    pub fn push_screen(&mut self, screen: Box<dyn Screen>) {
        self.apply(Action::Push(screen));
    }

    /// The model's light range, for the light's columns.
    pub fn set_light_range(&mut self, range: LightRange) {
        self.light_range = range;
    }

    /// User-requested exits ask first only with Confirm before exiting on:
    /// what to do with a running SSH server, or else just to confirm. System
    /// shutdown/recovery and headless capture completion bypass this prompt.
    pub fn request_exit(&mut self) {
        self.ask_exit(false);
    }

    /// `asked`: the reader already chose to exit (the USB prompt), so only a
    /// running SSH server is asked about.
    fn ask_exit(&mut self, asked: bool) {
        if self.exit_prompt.is_some() {
            return;
        }
        let services = self.services.as_ref();
        let confirm = services.is_some_and(|s| s.store.settings().confirm_exit);
        let ssh = confirm && services.is_some_and(|s| s.net.ssh_status().running);
        if confirm && (ssh || !asked) {
            self.show_exit_prompt(ssh);
        } else {
            self.exit = true;
        }
    }

    fn show_exit_prompt(&mut self, ssh: bool) {
        // Not `on_gesture`: what was tapped for it stays marked until it shows.
        self.route_gesture(Gesture::Cancel(crate::geom::Point::default()));
        self.toast = None;
        self.toast_touch = false;
        self.exit_prompt = Some(ExitPrompt::new(ssh, None, self.l10n));
        self.needs_redraw = true;
    }

    /// Refreshes the whole display in the next frame (first frame, wake).
    pub fn refresh_all(&mut self, mode: RefreshMode) {
        if mode == RefreshMode::Full {
            // A full refresh also satisfies queued layout refreshes and press cleanup.
            self.forced.clear();
            self.fast_debt.clear();
            self.turn_debt = None;
        }
        self.forced.push(Update { rect: self.canvas.bounds(), mode });
        self.needs_redraw = true;
    }

    /// Where in the stack the screen is that fills the display: the top one,
    /// or the one its panels stand on (`Screen::over`).
    fn page_index(&self) -> usize {
        self.stack.iter().rposition(|s| !s.over()).unwrap_or(0)
    }

    /// Whether something stands on the screen at `page`.
    fn has_overlays(&self, page: usize) -> bool {
        page + 1 < self.stack.len()
            || self.drawer.is_some()
            || self.usb_prompt.is_some()
            || self.exit_prompt.is_some()
            || self.toast.is_some()
    }

    /// Draws a new frame if anything changed, and returns the display updates.
    pub fn frame(&mut self) -> Vec<Update> {
        if self.asleep {
            return Vec::new();
        }
        // A mark is a frame of its own, and what follows waits until it can
        // be seen (`app/marks.rs`).
        if let Some(alone) = self.mark_frame() {
            return alone;
        }
        if self.dark_pending.is_some() || !self.needs_redraw || self.holds_frame().is_some() {
            return Vec::new();
        }
        self.needs_redraw = false;
        if !self.light_shown() {
            self.keep_light();
        }
        let screenshot = std::mem::take(&mut self.screenshot_pending);

        let mut forced = std::mem::take(&mut self.forced);
        // Where something black or a panel was, which leaves a shadow.
        let mut clean = Vec::new();
        if !self.touch_down {
            // Not where a mark is still to be seen.
            let marked = |rect: &mut Rect| self.marks.areas().any(|a| a.intersect(rect).is_some());
            clean = self.fast_debt.extract_if(.., |rect| !marked(rect)).collect();
        }
        let bounds = self.canvas.bounds();
        self.pace_screen_flash(&mut forced, bounds);
        let fast_turn = self.plan_turn(&mut forced, bounds);
        // A panel of its own (`Screen::over`) stands on the screen below it.
        let page = self.page_index();
        let keeps = self.stack.get(page).is_some_and(|s| s.keeps_canvas());
        let overlays = self.has_overlays(page);
        // Nothing draws over a kept canvas, so diffing it would find nothing:
        // only forced refreshes (a pressed cover's cleanup) go out.
        if keeps && !overlays && !self.kept_dirty {
            // The kept canvas is the frame on screen; drawing would blank it.
            if screenshot {
                self.start_screenshot(screenshot::Shot::of(&self.canvas));
            }
            forced.extend(clean.into_iter().map(|rect| Update { rect, mode: RefreshMode::Tidy }));
            let updates = damage::plan_forced(bounds, &forced);
            self.remember_fast_debt(&updates);
            log::trace!("frame: canvas kept, {} update(s)", updates.len());
            return updates;
        }
        // Check before drawing whether forced refreshes already guarantee a
        // full-screen bypass. DrawCx::hint only emits Fast or Ui, so any
        // full-screen forced refresh >= Ui with no stronger local forced rect
        // skips diffing and does not need diff.prev materialized beforehand.
        let bypass_mode = forced
            .iter()
            .filter(|u| u.rect == bounds)
            .map(|u| u.mode)
            .max()
            .filter(|&mode| mode >= RefreshMode::Ui && forced.iter().all(|u| u.mode <= mode));
        let sync_time = if bypass_mode.is_none() && !fast_turn {
            let sync_started = Instant::now();
            self.diff.sync_baseline(&self.canvas);
            sync_started.elapsed()
        } else {
            Duration::ZERO
        };

        let draw_started = Instant::now();
        self.sync_deep_blacks();
        // A kept canvas an overlay or the sleep screen drew over can't show
        // the kept frame again: it goes blank until the screen draws.
        if !self.stack.get(page).is_some_and(|s| s.fills_canvas()) || keeps && !overlays {
            self.canvas.fill(PAPER);
        }
        self.kept_dirty = keeps && overlays;
        if keeps {
            self.marks.uncover(&mut self.canvas);
        }
        let mut hints = Vec::new();
        let light = self.light_state();
        let hand = self.hand();
        self.text.trim_glyphs();
        let (shot, panels);
        {
            let mut cx =
                DrawCx::new(&mut self.canvas, &mut self.text, &mut self.icons, &self.theme, self.l10n, &mut hints);
            cx.battery = self.battery;
            cx.light = light;
            cx.hand = hand;
            cx.said = self.toast.is_some();
            // A question over everything takes the place of what is open.
            cx.bare = self.usb_prompt.is_some() || self.exit_prompt.is_some();
            let mut screens = self.stack.iter_mut().skip(page);
            if let Some(screen) = screens.next() {
                screen.draw(&mut cx);
            }
            match self.ground {
                Some(ground) if keeps => cx.ground = ground,
                _ => self.ground = Some(cx.ground),
            }
            for panel in screens {
                cx.take_touches();
                panel.draw(&mut cx);
            }
            if !std::mem::take(&mut cx.bare) {
                if let Some(drawer) = &mut self.drawer {
                    // A tap beside it closes it.
                    cx.take_touches();
                    drawer.draw(&mut cx);
                }
            } else if let Some(prompt) = &mut self.exit_prompt {
                prompt.draw(&mut cx);
            } else if let Some(prompt) = &mut self.usb_prompt {
                prompt.draw(&mut cx);
            }
            // Before the toast layer, so this frame's toast isn't in the shot.
            // A kept canvas under an overlay can still hold an earlier toast.
            shot = screenshot.then(|| screenshot::Shot::of(cx.canvas));
            if let Some(toast) = &self.toast {
                self.toast_rect = toast.draw_to_tap(&mut cx);
            }
            self.marks.targets = std::mem::take(&mut cx.targets);
            panels = std::mem::take(&mut cx.panels);
        }
        let closed = self.closed_panels(panels, keeps, &forced);
        // Once the finger lifts: what it drags now must show at once.
        if self.touch_down { &mut self.fast_debt } else { &mut clean }.extend(closed);
        self.marks.draw_again(&mut self.canvas, keeps);
        // Not where a tile has something beside the mark, a gray line perhaps.
        let marked = self.marks.areas().filter_map(|area| area.whole_tiles(damage::TILE));
        hints.extend(marked.map(|rect| Update { rect, mode: RefreshMode::Fast }));
        if let Some(shot) = shot {
            self.start_screenshot(shot);
        }
        let drawn = draw_started.elapsed();
        if fast_turn {
            // `Fast` shows only black and white (see `ui/damage.rs`). The
            // clean-up draws the grays again.
            self.canvas.binarize();
            self.diff.mark_canvas_as_baseline();
            self.turn_debt = Some(Instant::now());
            log::trace!("frame: fast page turn, drawn in {:?}", draw_started.elapsed());
            return vec![Update { rect: bounds, mode: RefreshMode::Fast }];
        }

        // All that this frame changes is cleaned along: beside a refresh of
        // another mode the panel would do one after the other where their
        // boxes overlap.
        clean.retain(|rect| !forced.iter().any(|f| f.mode >= RefreshMode::Clean && f.rect.contains_rect(rect)));
        let quiet = if clean.is_empty() { RefreshMode::Ui } else { RefreshMode::Tidy };
        for update in forced.iter_mut().chain(&mut hints).filter(|u| u.mode == RefreshMode::Ui) {
            update.mode = quiet;
        }
        // Over a `Fast` hint: nothing may have changed there.
        hints.extend(clean.iter().map(|&rect| Update { rect, mode: quiet }));

        let diff_started = Instant::now();
        // A known full-screen refresh already covers all changed pixels. Keep
        // its strongest mode (including wake/periodic flashes) and defer the
        // baseline copy until a partial frame actually needs to diff.
        let updates = if let Some(mode) = bypass_mode {
            let strongest = hints.iter().map(|u| u.mode).max().unwrap_or(mode).max(mode);
            self.diff.mark_canvas_as_baseline();
            vec![Update { rect: bounds, mode: strongest }]
        } else {
            // Pixels covered by a forced refresh of Ui or stronger (a List
            // page, a flash) go out at that mode anyway, since
            // DrawCx::hint only emits Fast or Ui: tile diffing neither reads
            // them (most of a library frame's diff time), nor binarizes a
            // `Fast` hint's grays there that would go out at Ui, nor emits a
            // redundant Ui update along unaligned edges of the forced rect.
            let skipped: Vec<Rect> = forced.iter().filter(|u| u.mode >= RefreshMode::Ui).map(|u| u.rect).collect();
            self.diff.present(&mut self.canvas, &skipped, &hints, quiet, &forced, &clean)
        };
        let diffed = sync_time + diff_started.elapsed();
        self.remember_fast_debt(&updates);
        log::trace!("frame: drawn in {drawn:?}, diffed in {diffed:?}, {} update(s)", updates.len());
        updates
    }

    /// Where a panel was in the last frame and isn't in this one, which has
    /// `panels`: a panel that closed, moved or changed its size. Not where a
    /// flash of its own cleans up (`close_drawer`). A frame that `keeps` the
    /// picture doesn't say which panels are in it.
    fn closed_panels(&mut self, mut panels: Vec<Rect>, keeps: bool, forced: &[Update]) -> Vec<Rect> {
        if keeps {
            panels.append(&mut self.panels);
        }
        let flashes = |rect: &Rect| forced.iter().any(|f| f.mode >= RefreshMode::Clean && covers_most(&f.rect, rect));
        let closed = self.panels.iter().filter(|rect| !panels.contains(rect) && !flashes(rect)).copied().collect();
        self.panels = panels;
        closed
    }

    /// Whether this frame is a fast page turn: `forced` asks for the whole
    /// screen at `Fast`, which nothing but the reader does. It then replaces
    /// the refreshes up to `Page`, which the page's own clean-up is. Under
    /// a drawer or prompt, or beside a flash, the page comes in as usual.
    /// Any other frame pays what the page on screen owes (`turn_debt`).
    ///
    /// Dark pages never come here. `Fast` leaves traces of the old text, and
    /// on black the clean-up can't remove them: `GLKW16` doesn't drive pixels
    /// that stay black, so they would show until a full flash.
    fn plan_turn(&mut self, forced: &mut Vec<Update>, bounds: Rect) -> bool {
        let debt = self.turn_debt.take();
        let is_turn = |u: &Update| u.mode == RefreshMode::Fast && u.rect == bounds;
        if forced.iter().any(is_turn) {
            let covered = self.drawer.is_some() || self.usb_prompt.is_some() || self.exit_prompt.is_some();
            if !covered && !self.canvas.is_dark() && forced.iter().all(|u| u.mode <= RefreshMode::Page) {
                if let Some(shown) = debt {
                    log::debug!("fast page turn: the page before was up {:?}, not cleaned up", shown.elapsed());
                }
                forced.clear();
                self.fast_debt.clear();
                return true;
            }
            forced.iter_mut().filter(|u| is_turn(u)).for_each(|u| u.mode = RefreshMode::Page);
        }
        if let Some(shown) = debt {
            log::debug!("fast page turn: clean-up {:?} after the page came up", shown.elapsed());
            forced.push(Update { rect: bounds, mode: RefreshMode::Page });
        }
        false
    }

    /// When the page a fast turn showed gets its clean-up if nothing else
    /// happens. Not while a finger is down or a turn waits for its page: the
    /// next turn would then have to wait for the panel to finish it.
    fn turn_clean_up_due(&self) -> Option<Instant> {
        let waits = self.touch_down || self.dark_pending.is_some() || self.stack.last().is_some_and(|s| s.turning());
        self.turn_debt.filter(|_| !waits).map(|shown| shown + FAST_TURN_PAUSE)
    }

    /// Counts a screen opened or closed, or a list's page shown without a
    /// flash, and flashes the whole screen on every `screen_flash`th
    /// (`Settings::screen_flash`; 0 never). A frame that already flashes
    /// most of the screen (library covers, a wake) starts the count over.
    /// The reader keeps its own count of the book's pages
    /// (`Screen::paces_flashes`), so only its lists count here.
    fn pace_screen_flash(&mut self, forced: &mut Vec<Update>, bounds: Rect) {
        // It counts once it shows: a flash now would be of the screen before.
        if self.stack.last().is_some_and(|s| s.keeps_canvas() && !s.paces_flashes()) {
            return;
        }
        let page = self.stack.last_mut().is_some_and(|s| s.take_page_change());
        let opened = std::mem::take(&mut self.screen_changed);
        let changed = page || opened && !self.stack.last().is_some_and(|s| s.paces_flashes());
        if forced.iter().any(|u| u.mode >= RefreshMode::Clean && covers_most(&u.rect, &bounds)) {
            self.screen_changes = 0;
            return;
        }
        if !changed {
            return;
        }
        let every = self.services.as_ref().map_or(0, |s| s.store.settings().screen_flash);
        if every == 0 {
            return;
        }
        self.screen_changes += 1;
        if self.screen_changes >= every {
            self.screen_changes = 0;
            // As `refresh_all(Full)`: the flash covers every queued refresh.
            forced.clear();
            self.fast_debt.clear();
            forced.push(Update { rect: bounds, mode: RefreshMode::Full });
        }
    }

    /// `Fast` updates leave debt that gets a `Tidy` pass once the finger lifts.
    /// Overlapping debt (a dragged slider thumb) is kept as one area.
    fn remember_fast_debt(&mut self, updates: &[Update]) {
        for u in updates.iter().filter(|u| u.mode == RefreshMode::Fast) {
            let mut rect = u.rect;
            while let Some(i) = self.fast_debt.iter().position(|d| d.intersect(&rect).is_some()) {
                rect = rect.union(&self.fast_debt.swap_remove(i));
            }
            self.fast_debt.push(rect);
        }
    }

    pub fn begin_batch(&mut self) {
        if !self.asleep
            && let Some(screen) = self.stack.last_mut()
        {
            screen.begin_batch();
        }
    }

    pub fn finish_batch(&mut self) {
        if self.asleep {
            return;
        }
        self.with_screen(|screen, cx| {
            screen.finish_batch(cx);
            Action::None
        });
    }

    pub fn on_gesture(&mut self, g: Gesture) {
        if self.asleep || self.mark_before(&g) {
            return;
        }
        let before =
            marks::Before { redraw: self.needs_redraw, pending: self.tap_pending(), toast: self.toast.is_some() };
        let layers = self.layers();
        self.route_gesture(g);
        self.marks.outdated |= self.layers() != layers;
        self.mark_after(&g, &before);
    }

    /// Which screen is on top, and what is over it.
    fn layers(&self) -> (usize, Option<*const ()>, [bool; 3]) {
        let top = self.stack.last().map(|s| std::ptr::from_ref(&**s).cast());
        let over = [self.drawer.is_some(), self.exit_prompt.is_some(), self.usb_prompt.is_some()];
        (self.stack.len(), top, over)
    }

    fn route_gesture(&mut self, g: Gesture) {
        if matches!(g, Gesture::Down(_)) {
            self.touch_down = true;
            self.toast_touch = self.toast.is_some() && self.toast_rect.contains(g.pos());
            self.toast_touch_countdown = self.screenshot_due.filter(|_| self.toast_touch && self.shows_countdown());
        } else if g.ends_touch() {
            self.touch_down = false;
            self.relayout_blocked = false;
            // Fast pressed/drag feedback needs a grayscale cleanup even when
            // the release itself changes no pixels.
            self.needs_redraw |= !self.fast_debt.is_empty();
        }
        if self.toast_touch {
            // Touches on a message are its own, whatever is under it, and
            // only take it away.
            if g.ends_touch() {
                self.toast_touch = false;
                if matches!(g, Gesture::Tap(_)) {
                    // Only a press on the countdown's own toast cancels it;
                    // another toast is just dismissed.
                    if self.toast_touch_countdown.is_some() && self.toast_touch_countdown == self.screenshot_due {
                        self.screenshot_due = None;
                    }
                    self.toast = None;
                    self.needs_redraw = true;
                }
            }
            return;
        }
        if let Some(mut prompt) = self.exit_prompt.take() {
            let choice = prompt.on_gesture(&g);
            self.needs_redraw = true;
            match choice {
                Some(ExitChoice::Stay) => {}
                Some(ExitChoice::Exit) => self.exit = true,
                Some(ExitChoice::StopSsh) => {
                    self.exit = true;
                    self.stop_ssh_on_exit = true;
                    prompt.set_stopping(true);
                    self.exit_prompt = Some(prompt);
                }
                None => self.exit_prompt = Some(prompt),
            }
            return;
        }
        if let Some(mut prompt) = self.usb_prompt.take() {
            let dark = self.dark_mode();
            let action = self.with_event_cx(dark, |cx, _stack| prompt.on_gesture(g, cx));
            match action {
                Action::Exit => self.ask_exit(true),
                Action::Pop => self.needs_redraw = true,
                _ => self.usb_prompt = Some(prompt),
            }
            return;
        }
        if self.drawer_takes(g) {
            return;
        }
        self.with_screen(|screen, cx| screen.on_gesture(g, cx));
    }

    /// A page key, from the device's own buttons, a remote or a frame
    /// double-tap. Prompts and the Top Drawer ignore it; the screen below
    /// them decides what it means.
    pub fn on_key(&mut self, key: KeyAction, from: KeyFrom) {
        if self.asleep
            || self.exit_prompt.is_some()
            || self.usb_prompt.is_some()
            || self.drawer.is_some()
            || self.touch_down
        {
            return;
        }
        let settings = self.services.as_ref().map(|s| s.store.settings());
        let setting = |pick: fn(&crate::store::Settings) -> bool| settings.as_ref().is_some_and(pick);
        let key = match from {
            KeyFrom::Button if setting(|s| s.swap_page_buttons) => key.reversed(),
            KeyFrom::FrameTap if !setting(|s| s.double_tap_turn) => return,
            _ => key,
        };
        self.with_screen(|screen, cx| screen.on_key(key, cx));
    }

    pub fn on_text_input(&mut self, input: &TextInput) -> bool {
        if self.asleep {
            return false;
        }
        if self.exit_prompt.is_some() {
            if matches!(input, TextInput::Dismiss) {
                self.exit_prompt = None;
                self.needs_redraw = true;
            }
            return true;
        }
        if self.usb_prompt.is_some() {
            if matches!(input, TextInput::Dismiss) {
                self.usb_prompt = None;
                self.needs_redraw = true;
            }
            return true;
        }
        if self.drawer.is_some() {
            // Nothing to type into, and the screen below doesn't get it: the
            // rest is left to the simulator's shortcuts.
            let dismiss = matches!(input, TextInput::Dismiss);
            if dismiss {
                self.close_drawer();
            }
            return dismiss;
        }
        let mut consumed = false;
        self.with_screen(|screen, cx| {
            consumed = screen.on_text_input(input, cx);
            Action::None
        });
        self.needs_redraw |= consumed;
        consumed
    }

    /// The next time `on_tick` should run, if any.
    pub fn deadline(&self) -> Option<Instant> {
        if self.asleep {
            return None;
        }
        // The next frame waits until a mark can be seen.
        if let Some(until) = self.marks.holds_until() {
            return Some(until);
        }
        let screen = self.stack.last().and_then(|s| s.deadline());
        let held = self.holds_frame();
        let idle = self.stack.last().filter(|s| held.is_none() && s.has_idle_work()).map(|_| Instant::now());
        let drawer = self.drawer.as_ref().and_then(TopDrawer::deadline);
        let dark = self.dark_pending.map(|(_, due)| due);
        let toast = self.toast.as_ref().and_then(|t| t.until);
        // Paid by a frame, which would have to wait.
        let turn = self.turn_clean_up_due().filter(|_| held.is_none());
        [screen, idle, drawer, toast, self.wake_cleanup, dark, self.screenshot_due, turn, held]
            .into_iter()
            .flatten()
            .min()
    }

    pub fn on_tick(&mut self, now: Instant) {
        if self.asleep {
            return;
        }
        // A pending redraw (usually input) is presented before more layout.
        if !self.needs_redraw
            && let Some(screen) = self.stack.last_mut().filter(|s| s.has_idle_work())
        {
            self.needs_redraw |= screen.on_idle(&mut self.text);
        }
        if self.wake_cleanup.is_some_and(|due| now >= due) {
            self.wake_cleanup = None;
            // The panel's bottom tenth, wherever it is on the canvas.
            let (cw, ch) = (self.canvas.width() as i32, self.canvas.height() as i32);
            let (pw, ph) = self.orientation.screen_size(cw as u32, ch as u32);
            let height = (ph as i32).div_euclid(10) + 1;
            let strip = Rect::new(0, ph as i32 - height, pw as i32, height);
            let rect = self.orientation.panel_to_canvas(strip, cw, ch);
            self.forced.push(Update { rect, mode: RefreshMode::Ui });
            self.needs_redraw = true;
        }
        // The frame pays the debt (`plan_turn`).
        self.needs_redraw |= self.turn_clean_up_due().is_some_and(|due| now >= due);
        // Fire before the toast expires, so the shot frame has neither
        // toast nor drawer.
        if self.screenshot_due.is_some_and(|due| now >= due) {
            self.screenshot();
        }
        if self.toast.take_if(|t| t.until.is_some_and(|until| now >= until)).is_some() {
            self.needs_redraw = true;
        }
        self.drawer_tick(now);
        if let Some((dark, due)) = self.dark_pending
            && (now >= due || !self.stack.last().is_some_and(|s| s.waiting_for_dark()))
        {
            self.commit_dark_switch(dark);
        }
        if self.stack.last().and_then(|s| s.deadline()).is_some_and(|d| now >= d) {
            self.with_screen(|screen, cx| screen.on_tick(cx));
        }
    }

    pub fn busy(&self) -> bool {
        self.dark_pending.is_some()
            || self.marks.is_waiting()
            || self.report.is_some()
            || unheard::any()
            || self.screenshot.is_some()
            || self.screenshot_due.is_some()
            || self.stack.last().is_some_and(|s| s.busy())
            || self.net.as_ref().is_some_and(|n| n.busy())
    }

    pub fn has_pending_work(&self) -> bool {
        // Once the frame that says so is on the panel.
        let shown = self.marks.holds_until().is_none();
        !self.asleep && shown && self.stack.last().is_some_and(|s| s.has_pending_work())
    }

    pub fn run_pending_work(&mut self) {
        self.needs_redraw = true;
        self.with_screen(|screen, cx| screen.run_pending_work(cx));
    }

    pub fn on_background(&mut self) {
        // Asleep, nothing is picked up: a finished report's toast would run
        // out unseen. `on_wake` calls this right after clearing `asleep`, so
        // a report that finished meanwhile shows its toast on waking.
        if self.asleep {
            return;
        }
        self.sync_drawer();
        self.finish_report();
        self.finish_screenshot();
        self.finish_sync();
        self.tell_unheard();
        self.with_screen(|screen, cx| {
            screen.on_background(cx);
            Action::None
        });
        self.finish_dark_wait_if_ready();
    }
    /// True once after a frame that showed a page turn.
    pub fn take_page_turn(&mut self) -> bool {
        self.stack.last_mut().is_some_and(|s| s.take_page_turn())
    }

    pub fn after_present(&mut self) {
        if self.marks.alone {
            return;
        }
        let covered = self.drawer.is_some() || self.exit_prompt.is_some() || self.usb_prompt.is_some();
        if let Some(s) = self.stack.last_mut() {
            s.set_covered(covered);
            s.after_present();
        }
    }
    /// Refuse a normal exit if durable saves failed, so the error remains
    /// visible and the reader can retry rather than silently losing its place.
    pub fn on_quit(&mut self) -> bool {
        self.keep_light();
        if let Some(e) = self.stack.iter_mut().find_map(|s| s.on_quit().err()) {
            log::error!("exit: {e:#}");
            self.refuse_exit(e.to_string());
            return false;
        }
        // Save first: a failed save must keep both the app and SSH available.
        if std::mem::take(&mut self.stop_ssh_on_exit)
            && let Err(e) = crate::platform::ssh::stop()
        {
            log::error!("stopping SSH on exit: {e:#}");
            self.refuse_exit(self.l10n.t("exit-ssh-off-failed").into_owned());
            return false;
        }
        true
    }

    /// Shows over the first screen what didn't work before it.
    pub fn notify_error(&mut self, message: String) {
        self.toast = Some(Toast::error(message, Instant::now()));
    }

    /// Best-effort flush before handing the screen to the Kindle's PIN dialog.
    /// Never refuses exit: the device is asleep (`app.asleep == true`), so a
    /// refused exit cannot draw a toast or accept input and would freeze wake.
    pub fn on_passcode_exit(&mut self, code: i32) {
        self.exit_with(code);
        for s in &mut self.stack {
            if let Err(e) = s.on_quit() {
                log::error!("passcode exit: {e:#}");
            }
        }
    }

    /// Undoes everything a confirmed exit set, whichever step refused it.
    fn refuse_exit(&mut self, message: String) {
        self.toast = Some(Toast::error(message, Instant::now()));
        self.exit = false;
        // A launcher code left behind would turn a later plain exit into it.
        self.exit_code = None;
        self.stop_ssh_on_exit = false;
        // Screens that were waiting to exit stop waiting, so input is read again.
        self.stack.iter_mut().for_each(|s| s.exit_refused());
        if let Some(prompt) = &mut self.exit_prompt {
            prompt.set_stopping(false);
        }
        self.needs_redraw = true;
    }
    pub fn light_request(&mut self) -> Option<Frontlight> {
        self.light_request.take()
    }

    pub fn dark_refresh_request(&mut self) -> Option<DarkRefresh> {
        self.dark_refresh_request.take()
    }

    /// The page turn animation for the frame just made of `updates`; taken
    /// every frame, so it never outlives it. A turn that became a flash on the
    /// way swipes only if flashes are to (`Settings::swipe_flashes`).
    pub fn take_swipe(&mut self, updates: &[Update]) -> Option<TurnDirection> {
        // Not for a mark, which goes out before the page, nor while the page
        // waits for one.
        let swipe = self.swipe.take_if(|_| !self.marks.alone && !self.needs_redraw)?;
        let flashes = updates.iter().any(|u| u.mode >= RefreshMode::Clean);
        let may = !flashes || self.services.as_ref().is_some_and(|s| s.store.settings().swipe_flashes);
        may.then_some(swipe)
    }

    pub fn auto_rotate_request(&mut self) -> Option<bool> {
        self.auto_rotate_request.take()
    }

    /// Auto brightness switched on or off, for the platform (`main.rs`).
    pub fn auto_brightness_request(&mut self) -> Option<bool> {
        self.auto_brightness_request.take()
    }

    /// A brightness stepped with auto brightness on, for the platform
    /// (`Platform::set_auto_level`).
    pub fn auto_level_request(&mut self) -> Option<u8> {
        self.auto_level_request.take()
    }

    /// Whether the light's level is on screen with auto brightness moving it:
    /// the platform then follows the level more closely.
    pub fn auto_light_shown(&self) -> bool {
        self.auto_brightness && self.light_shown()
    }

    /// Whether the drawer or the top screen shows the light's levels.
    fn light_shown(&self) -> bool {
        self.drawer.is_some() || self.stack.last().is_some_and(|s| s.shows_light())
    }

    /// The light for `DrawCx::light`.
    pub(super) fn light_state(&self) -> Option<LightState> {
        let sensor = self.services.as_ref().is_some_and(|s| s.store.has_light_sensor());
        Some(LightState {
            light: self.frontlight?,
            range: self.light_range,
            auto: sensor.then_some(self.auto_brightness),
        })
    }

    /// A level the user picked, for the platform. With auto brightness on, a
    /// new brightness gives the Kindle a level to work from and leaves it on.
    pub(super) fn change_light(&mut self, light: Frontlight) {
        if self.frontlight == Some(light) {
            return;
        }
        let from = self.frontlight.map_or(light.brightness, |now| now.brightness);
        self.frontlight = Some(light);
        self.light_request = Some(light);
        self.light_changed = true;
        self.needs_redraw = true;
        if from != light.brightness {
            self.brightness_stepped(from, light.brightness);
        }
    }

    /// The drawer's `+` or `−`, from the level the light has now.
    pub(super) fn step_light(&mut self, step: LightStep) {
        let (part, step) = match step {
            LightStep::Brightness(step) => (LightPart::Brightness, step),
            LightStep::Warmth(step) => (LightPart::Warmth, step),
        };
        self.move_light(part, if step == Step::More { 1 } else { -1 });
    }

    /// Moves one of the light's levels, as far as it goes.
    fn move_light(&mut self, part: LightPart, by: i32) {
        let Some(mut light) = self.frontlight else { return };
        let moved = |level: u8, max: u8| (i32::from(level) + by).clamp(0, max.into()) as u8;
        match part {
            LightPart::Brightness => light.brightness = moved(light.brightness, self.light_range.brightness),
            LightPart::Warmth => light.warmth = light.warmth.map(|w| moved(w, self.light_range.warmth)),
        }
        self.change_light(light);
    }

    /// Auto brightness at startup (the platform was told already, before the
    /// sensor probe lands; the backend gates on it). No save, no request:
    /// startup passes the saved value.
    pub fn set_auto_brightness(&mut self, on: bool) {
        self.auto_brightness = on;
    }

    /// The word Auto in the drawer: save the choice and tell the platform. A
    /// failed save puts it back, like the drawer's tiles.
    pub(super) fn choose_auto_brightness(&mut self, on: bool) {
        log::info!("auto brightness {} (chosen)", if on { "on" } else { "off" });
        self.needs_redraw = true;
        self.end_ambient_window();
        self.auto_brightness = on;
        self.auto_brightness_request = Some(on);
        self.auto_settling = !on;
        let saved = self
            .services
            .as_ref()
            .map_or(Ok(()), |services| services.store.update_settings(|s| s.auto_brightness = on).map(|_| ()));
        if let Err(e) = saved {
            log::error!("saving auto brightness: {e:#}");
            self.toast = Some(Toast::error(self.l10n.t("toast-save-auto-brightness-failed"), Instant::now()));
            self.needs_redraw = true;
            // The platform was told `on`, so tell it back.
            self.auto_brightness = !on;
            self.auto_brightness_request = Some(!on);
            self.auto_settling = on;
        }
    }

    /// Whether auto brightness is on.
    #[cfg(test)]
    pub fn auto_brightness(&self) -> bool {
        self.auto_brightness
    }

    /// A step moved the brightness. With auto brightness on, the platform gets
    /// the level apart from `light_request`, whose brightness it drops then.
    fn brightness_stepped(&mut self, from: u8, to: u8) {
        // A level of the user's own from here on.
        self.auto_settling = false;
        if self.auto_brightness {
            self.auto_level_request = Some(to);
            let from = self.auto_stepped.map_or(from, |(first, _)| first);
            self.auto_stepped = Some((from, Instant::now()));
        }
    }

    /// The Kindle didn't turn its auto brightness on: the word goes off again,
    /// saved so, and a message says why.
    pub fn on_auto_brightness_refused(&mut self) {
        if !self.auto_brightness {
            return;
        }
        log::info!("auto brightness off (the Kindle refused it)");
        self.auto_settling = false;
        self.end_ambient_window();
        self.auto_brightness = false;
        self.auto_brightness_request = Some(false);
        if let Some(services) = &self.services
            && let Err(e) = services.store.update_settings(|s| s.auto_brightness = false)
        {
            log::error!("saving auto brightness: {e:#}");
        }
        self.toast = Some(Toast::error(self.l10n.t("toast-auto-brightness-refused"), Instant::now()));
        self.needs_redraw = true;
    }

    /// The level auto brightness has the light at, every few seconds while
    /// it's on. Asleep or off it does nothing, nor just after a step: the
    /// sample may be from before the write. Nor while a finger slides the
    /// light, which would move under it; the next sample after that counts.
    /// (A queued sample after sleep is dropped here.)
    pub fn on_auto_light(&mut self, sample: Sample) {
        if self.asleep || !self.auto_brightness || self.stack.last().is_some_and(|s| s.sliding_light()) {
            return;
        }
        if self.auto_stepped.is_some_and(|(_, last)| last.elapsed() < AUTO_STEP_SETTLE) {
            return;
        }
        self.ambient.add(sample);
        if let Some((from, _)) = self.auto_stepped.take() {
            let to = self.frontlight.map_or(0, |light| light.brightness);
            log::info!("ambient: stepped {from}→{to} with auto on; the Kindle has it at {}", sample.level);
        }
        if let Some((from, to)) = self.follow_light(sample.level) {
            let lux = sample.lux.map_or_else(|| "?".into(), |lux| lux.to_string());
            log::info!("ambient: the Kindle moved the light {from}→{to} (lux {lux})");
        }
        let now = Instant::now();
        if self.ambient_last_summary.is_none_or(|last| now.duration_since(last) >= Duration::from_secs(60))
            && let Some(line) = self.ambient.take_line()
        {
            log::info!("{line}");
            self.ambient_last_summary = Some(now);
        }
    }

    /// The level the light was left at as auto brightness went off. Samples
    /// are seconds apart, so the last one may be older. Not once the user
    /// moved the light since.
    pub fn on_light_level(&mut self, level: u8) {
        if std::mem::take(&mut self.auto_settling) && !self.asleep {
            self.follow_light(level);
        }
    }

    /// Takes in a brightness the Kindle chose (warmth kept), for the drawer or
    /// a screen that shows it. Never asks for it back: a write would compete
    /// with the Kindle's auto brightness.
    /// Says what changed.
    fn follow_light(&mut self, level: u8) -> Option<(u8, u8)> {
        let light = self.frontlight.as_mut()?;
        let level = level.min(self.light_range.brightness);
        let from = std::mem::replace(&mut light.brightness, level);
        if from == level {
            return None;
        }
        self.needs_redraw |= self.light_shown();
        Some((from, level))
    }

    /// Logs the samples so far and starts a new `ambient:` summary window,
    /// whose first sample is logged at once: a short use of Auto still shows
    /// in a problem report.
    fn end_ambient_window(&mut self) {
        self.auto_stepped = None;
        if let Some(line) = self.ambient.take_line() {
            log::info!("{line}");
        }
        self.ambient = Window::default();
        self.ambient_last_summary = None;
    }

    /// True once after the Sleep tile: the platform should put the device
    /// to sleep (`Platform::request_sleep`).
    pub fn take_sleep_request(&mut self) -> bool {
        self.marks.holds_until().is_none() && std::mem::take(&mut self.sleep_request)
    }

    /// The device didn't go to sleep when the Sleep tile asked.
    pub fn on_sleep_refused(&mut self, why: SleepRefusal) {
        let downloading = self.services.as_ref().is_some_and(|s| s.store.updates().keeping_awake());
        let message = match why {
            SleepRefusal::KeptAwake if downloading => self.l10n.t("sleep-refused-downloading").into_owned(),
            SleepRefusal::KeptAwake => self.l10n.t("sleep-refused-kept-awake").into_owned(),
            SleepRefusal::Failed => {
                self.l10n.fmt("sleep-refused-failed", &[("device", crate::platform::device_name().into())])
            }
        };
        if let Some(area) = self.sleep_drawer.take() {
            self.flash_drawer_area(area);
        }
        self.toast = Some(Toast::error(message, Instant::now()));
        self.needs_redraw = true;
    }

    /// What pages that closed didn't hear the end of.
    fn tell_unheard(&mut self) {
        let dark = self.dark_mode();
        self.with_event_cx(dark, |cx, stack| {
            if unheard::tell(cx)
                && let Some(top) = stack.last_mut()
            {
                top.stats_were_reset(cx);
            }
        });
    }

    /// The drawer's problem report, once built: a toast names the file, in
    /// `verso/reports/` (the path doesn't fit a 6" toast).
    fn finish_report(&mut self) {
        let Some(result) = self.report.as_ref().and_then(crate::report::Building::finished) else { return };
        self.report = None;
        let dark = self.dark_mode();
        self.with_event_cx(dark, |cx, _| unheard::tell_report(result, cx));
    }

    pub fn on_sleep(&mut self) {
        // Cancel captures before dropping raw touch state, including overlays.
        self.on_gesture(Gesture::Cancel(crate::geom::Point::default()));
        // A transparent sleep picture shows the page around it.
        self.marks.wipe(&mut self.canvas);
        self.drop_drawer();
        self.sleep_drawer = None;
        // The requested frame never drew; the wake frame is a different screen.
        self.screenshot_pending = false;
        // `end_countdown` drops the message too: `Instant` doesn't advance across
        // suspend, so it would otherwise linger after waking.
        self.end_countdown();
        // First, because a pending switch keeps `frame` from drawing.
        if let Some((dark, _)) = self.dark_pending.take() {
            self.canvas.set_dark(dark);
        }
        if self.turn_debt.is_some() {
            // A transparent sleep picture shows the page around it, which is
            // still black and white: draw it with its grays. The sleep
            // screen's flash is its clean-up.
            self.forced.clear();
            self.needs_redraw = true;
            self.frame();
            self.turn_debt = None;
        }
        // Before the reader's send for sleep: that one waits for a *Sync now*
        // under way to stop.
        if let Some(sync) = self.services.as_ref().and_then(|services| services.store.sync_started()) {
            sync.sleeping();
        }
        for s in &mut self.stack {
            s.on_sleep();
        }
        if let Some(services) = &self.services {
            services.wifi.sleep();
        }
        self.asleep = true;
        self.auto_settling = false;
        self.end_ambient_window();
        self.touch_down = false;
        // Waking reads the sensor again.
        (self.held, self.turn) = (None, None);
        self.wake_cleanup = None;
    }

    /// Draws the sleep screen. Verso always draws its own: handing the
    /// screen to Amazon's sleep screen showed Amazon's UI for a moment,
    /// which looked like Verso had crashed.
    pub fn draw_sleep_screen(&mut self) {
        self.sync_deep_blacks();
        // The cover stays portrait, like Amazon's sleep screen. On a portrait
        // canvas it stands up the way the device is held (upside down on the
        // panel in `PortraitFlipped`); on a landscape one it is turned back
        // against the canvas's quarter turn, so it stands upright on the panel.
        let (cover_w, cover_h) = self.orientation.screen_size(self.canvas.width(), self.canvas.height());
        let art = self.stack.iter_mut().rev().find_map(|s| s.sleep_art(cover_w, cover_h));
        let bounds = self.canvas.bounds();
        match art {
            Some(SleepArt::Picture(picture, background)) => {
                // White and black as the panel shows them. Transparent keeps
                // the awake frame, still on the canvas, under the picture.
                let flip = if self.canvas.is_dark() { 0xff } else { 0 };
                match background {
                    SleepBackground::Transparent => {}
                    SleepBackground::White => self.canvas.fill(0xff ^ flip),
                    SleepBackground::Black => self.canvas.fill(flip),
                }
                let picture = match self.orientation {
                    Orientation::Landscape => picture.rotate90(),
                    Orientation::LandscapeFlipped => picture.rotate270(),
                    Orientation::Portrait | Orientation::PortraitFlipped => picture,
                };
                picture.draw(&mut self.canvas, bounds);
            }
            Some(SleepArt::Cover(cover, line)) => {
                self.canvas.fill(PAPER);
                let width = cover.width();
                let cover = match self.orientation {
                    Orientation::Landscape => cover.rotate90(),
                    Orientation::LandscapeFlipped => cover.rotate270(),
                    Orientation::Portrait | Orientation::PortraitFlipped => cover,
                };
                cover.blit(&mut self.canvas, bounds);
                if let Some((line, under)) = line {
                    let started = std::time::Instant::now();
                    let mut pens = crate::screens::sleep_line::Pens {
                        text: &mut self.text,
                        icons: &mut self.icons,
                        theme: &self.theme,
                        l10n: self.l10n,
                    };
                    let strip = line.strip(width, under, 1.0, &mut pens);
                    // It turns with the cover, whose lowest rows it takes.
                    let deep = strip.height() as i32;
                    let (strip, rect) = match self.orientation {
                        Orientation::Landscape => {
                            (image::imageops::rotate90(&strip), Rect::new(bounds.x, bounds.y, deep, bounds.h))
                        }
                        Orientation::LandscapeFlipped => {
                            let rect = Rect::new(bounds.right() - deep, bounds.y, deep, bounds.h);
                            (image::imageops::rotate270(&strip), rect)
                        }
                        Orientation::Portrait | Orientation::PortraitFlipped => {
                            (strip, Rect::new(bounds.x, bounds.bottom() - deep, bounds.w, deep))
                        }
                    };
                    self.canvas.blit_dithered_gray_picture(rect, strip.as_raw(), strip.width() as usize);
                    log::info!("sleep line drawn us={}", started.elapsed().as_micros());
                }
            }
            Some(SleepArt::Title { title, authors, line }) => {
                self.canvas.fill(PAPER);
                self.draw_sleep_title(&title, &authors);
                if let Some(line) = line {
                    let mut hints = Vec::new();
                    let (text, icons) = (&mut self.text, &mut self.icons);
                    let mut cx = DrawCx::new(&mut self.canvas, text, icons, &self.theme, self.l10n, &mut hints);
                    line.draw(&mut cx);
                }
            }
            None => {
                self.canvas.fill(PAPER);
                self.draw_sleep_title(crate::i18n::APP_NAME, "");
            }
        }
        self.diff.mark_canvas_as_baseline();
        self.kept_dirty = true;
    }

    /// The sleep screen is on the panel.
    pub fn after_sleep_present(&mut self) {
        for s in &mut self.stack {
            s.after_sleep_present();
        }
    }

    /// The title and authors, centred on the page as it is held.
    fn draw_sleep_title(&mut self, title: &str, authors: &str) {
        let t = &self.theme;
        let bounds = self.canvas.bounds();
        let w = bounds.w - 2 * t.mm(12.0);
        let (title_style, authors_style) = (t.title, t.body.gray(INK2));
        let mut height = |s: &str, style| self.text.measure(s, style, Some(w as f32)).1.ceil() as i32;
        let title_h = height(title, title_style);
        let gap = if authors.is_empty() { 0 } else { t.mm(4.0) };
        let authors_h = if authors.is_empty() { 0 } else { height(authors, authors_style) };
        let top = bounds.y + (bounds.h - title_h - gap - authors_h).max(0) / 2;
        let x = bounds.x + (bounds.w - w) / 2;
        let mut hints = Vec::new();
        let mut cx = DrawCx::new(&mut self.canvas, &mut self.text, &mut self.icons, t, self.l10n, &mut hints);
        cx.paragraph(title, title_style, Rect::new(x, top, w, title_h), HAlign::Center);
        if !authors.is_empty() {
            cx.paragraph(authors, authors_style, Rect::new(x, top + title_h + gap, w, authors_h), HAlign::Center);
        }
    }

    fn update_prelayout(&mut self) {
        for screen in &mut self.stack {
            screen.update_prelayout(self.battery);
        }
    }

    /// Keeps the reading for the next frame, and redraws only when something
    /// on screen shows it: a frame that changes nothing still copies the
    /// diff baseline.
    pub fn set_battery(&mut self, battery: Option<Battery>) {
        if self.battery != battery {
            let charging_changed = self.battery.map(|b| b.charging) != battery.map(|b| b.charging);
            self.battery = battery;
            if charging_changed {
                self.update_prelayout();
            }
            if self.drawer.is_some() || self.stack.last().is_none_or(|s| s.shows_live_battery()) {
                self.needs_redraw = true;
            }
        }
    }

    /// Delivers an asynchronous startup frontlight reading without overwriting
    /// a value already set by the user. The reading also says whether the
    /// device has a light and an ambient light sensor, recorded in the store
    /// either way.
    pub fn set_initial_frontlight(&mut self, reading: StartupLight) {
        self.needs_redraw |= self.light_shown();
        if reading.sensor
            && let Some(services) = &self.services
        {
            services.store.set_has_light_sensor();
        }
        if reading.light.is_some()
            && let Some(services) = &self.services
        {
            services.store.set_has_light();
        }
        if self.frontlight.is_none()
            && let Some(light) = reading.light
        {
            self.frontlight = Some(light);
            // The reader learns from a draw that there is a light to slide.
            self.needs_redraw = true;
            self.on_background();
        }
    }

    /// Returns true when connection state changes, so the caller can discard
    /// the raw gesture that may have started before this modal appeared/closed.
    pub fn on_usb(&mut self, connected: bool) -> bool {
        if connected == self.usb_connected {
            return false;
        }
        self.usb_connected = connected;
        if !self.asleep {
            self.on_gesture(Gesture::Cancel(crate::geom::Point::default()));
        }
        self.usb_prompt = connected.then(|| UsbPrompt::new(self.l10n));
        self.needs_redraw = true;
        true
    }

    pub fn schedule_wake_cleanup(&mut self) {
        if !self.asleep {
            self.wake_cleanup = Some(Instant::now() + Duration::from_millis(1500));
        }
    }

    pub fn on_wake(&mut self) {
        self.asleep = false;
        let now = Instant::now();
        for s in &mut self.stack {
            s.on_wake(now);
        }
        self.on_background();
        // A sleep with Wi-Fi off can leave positions waiting. With a book open
        // the reader's wake pull sends them; otherwise this does.
        if let Some(services) = &self.services
            && services.store.settings().progress_sync.sends_automatically()
            && services.store.sync().open().is_none()
        {
            use crate::sync::service::{Job, Trigger};
            services.store.sync().send(Job::Flush { trigger: Trigger::Wake, battery: self.battery });
        }
        // Sleep turned Wi-Fi off and its holds stopped counting; a running SSH
        // server holds it again, so the Kindle can still be reached.
        if let Some(services) = &self.services {
            services.wifi.keep(crate::platform::ssh::SSH_HOLD, services.net.ssh_status().running);
        }
        self.refresh_all(RefreshMode::Full);
        // Use a bounded cleanup on every wake; firmware hibernation detection is
        // inconsistent on PW6, and this avoids reading Amazon's private state.
        self.schedule_wake_cleanup();
    }

    /// The side of the hand that holds the device: everything drawn asks here
    /// each frame, so a change in Settings changes all of it at once.
    fn hand(&self) -> Side {
        self.services.as_ref().map_or(Side::Right, |s| Side::of_hand(s.store.settings().hand()))
    }

    /// Takes away the word that something is under way (`Toast::working`)
    /// when the screen it is about goes under another.
    fn end_working_toast(&mut self) {
        self.toast.take_if(|t| t.until.is_none());
    }

    /// A screen is about to go on top of the current one.
    fn cover_top(&mut self) {
        if let Some(screen) = self.stack.last_mut() {
            screen.set_covered(true);
        }
    }

    /// A bottom bar button on Stats (`Action::OpenPlace`): the Books screen at
    /// the stack's bottom comes back and shows that place.
    fn open_place(&mut self, place: crate::screens::nav::Place) {
        for screen in self.stack.iter_mut().skip(1) {
            screen.on_leave();
        }
        self.stack.truncate(1);
        self.screen_changed = true;
        self.with_screen(|screen, cx| {
            screen.on_return(cx);
            screen.open_place(place, cx)
        });
        self.on_background();
        self.needs_redraw = true;
    }

    /// A catalogue book's *Open* (`Action::OpenBook`): pop back to the
    /// Books screen at the stack's bottom and open the book there, the
    /// normal way. Books hasn't applied the worker's snapshot with the
    /// download yet, so the carried `Book` is what opens. When the book
    /// can't open (it's gone, or its saved state couldn't be read), the
    /// catalogue comes back on top with the gone message, and the page
    /// offers *Download* again.
    fn open_downloaded(&mut self, book: crate::library::Book) {
        if self.stack.len() < 2 {
            return;
        }
        // The catalogue stays under Books while it tries, so a failure
        // leaves the stack as it was (the book still open).
        let dark = self.dark_mode();
        let opened = self.with_event_cx(dark, |cx, stack| stack[0].open_book(&book, cx));
        if opened {
            for screen in self.stack.iter_mut().skip(1) {
                screen.on_leave();
            }
            self.stack.truncate(1);
            self.with_screen(|screen, cx| {
                screen.on_return(cx);
                Action::None
            });
            self.needs_redraw = true;
        } else {
            // Books couldn't open it (its toast already explains why,
            // where it has one): back on the catalogue, say it's gone so
            // the page's *Download* again is the way on.
            if self.toast.is_none() {
                let message = self.l10n.t("catalog-book-gone").into_owned();
                self.toast = Some(crate::ui::widgets::Toast::error(message, Instant::now()));
            }
            self.needs_redraw = true;
        }
    }

    /// Runs `f` with a fresh `EventCx` for `dark` and the screen stack, so
    /// a closure can reach a stack screen while holding the context (the
    /// fields the context borrows are disjoint from the stack).
    fn with_event_cx<R>(&mut self, dark: bool, f: impl FnOnce(&mut EventCx, &mut Vec<Box<dyn Screen>>) -> R) -> R {
        let mut cx = EventCx {
            theme: &self.theme,
            screen: self.canvas.bounds(),
            l10n: self.l10n,
            now: Instant::now(),
            battery: self.battery,
            toast: &mut self.toast,
            forced: &mut self.forced,
            needs_redraw: &mut self.needs_redraw,
            swipe: &mut self.swipe,
            dark,
        };
        f(&mut cx, &mut self.stack)
    }

    fn with_screen(&mut self, f: impl FnOnce(&mut dyn Screen, &mut EventCx) -> Action) {
        let dark = self.dark_mode();
        let action = self.with_event_cx(dark, |cx, stack| stack.last_mut().map(|screen| f(screen.as_mut(), cx)));
        if let Some(action) = action {
            self.apply(action);
        }
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::None => {}
            Action::Push(screen) => {
                self.end_working_toast();
                self.cover_top();
                self.screen_changed |= !screen.over();
                self.stack.push(screen);
                self.needs_redraw = true;
            }
            Action::Pop => {
                self.needs_redraw = true;
                if self.stack.len() == 1 {
                    self.request_exit();
                } else {
                    let mut gone = self.stack.pop().expect("popped screen");
                    gone.on_leave();
                    self.screen_changed |= !gone.over();
                    self.with_screen(|screen, cx| {
                        screen.on_return(cx);
                        Action::None
                    });
                    self.on_background();
                }
            }
            Action::Exit => self.request_exit(),
            Action::ExitWith(code) => {
                self.exit = true;
                self.exit_code = Some(code);
            }
            Action::Orientation(o) => self.lock_orientation(o),
            Action::DarkMode(dark) => self.switch_dark(dark),
            // Only the waveforms change, from the next frame: the pixels on
            // screen stay right, so nothing flashes.
            Action::DarkRefresh(dark) => self.dark_refresh_request = Some(dark),
            Action::PrelayoutChanged => self.update_prelayout(),
            Action::AutoRotate(mode) => self.auto_rotate_changed(mode),
            Action::UiFont(font) => {
                self.relayout_blocked = false;
                self.ui_font_request = Some(font);
            }
            Action::Language => {
                self.relayout_blocked = false;
                self.language_request = true;
            }
            Action::OpenTopDrawer => self.open_drawer(None),
            Action::OpenSettings(page) => self.open_settings(page),
            Action::SlideLight { part, by, lifted } => {
                self.move_light(part, by);
                if lifted {
                    self.keep_light();
                }
            }
            Action::OpenPlace(place) => self.open_place(place),
            Action::OpenBook(book) => self.open_downloaded(*book),
        }
        self.finish_dark_wait_if_ready();
    }
}

#[cfg(test)]
mod tests;
