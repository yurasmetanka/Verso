//! Top Drawer coordination: opens the drawer over the top screen, routes its
//! touches and events to the app, and keeps the Wi-Fi/SSH worker and the
//! drawer's tiles in step.

use std::borrow::Cow;
use std::sync::Arc;
use std::time::Instant;

use super::App;
use crate::geom::{Point, Rect};
use crate::gfx::ColorMode;
use crate::platform::{RefreshMode, SleepRefusal, Update, Waker, wifi};
use crate::screens::Action;
use crate::screens::nav;
use crate::screens::prompts::ExitPrompt;
use crate::screens::top_drawer::{self, DrawerEvent, DrawerWorker, NetOps, TopDrawer};
use crate::store::{AutoRotate, Settings, Store};
use crate::sync::service::{Ask, Asker};
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::widgets::Toast;
use crate::ui::widgets::side_panel::Side;

/// What the Top Drawer needs from the rest of Verso: settings, screens to
/// open, Wi-Fi, and a way to wake the UI when Wi-Fi or SSH finishes switching.
pub struct Services {
    pub store: Store,
    pub waker: Waker,
    pub net: Arc<dyn NetOps>,
    /// The store's keeper (`Store::wifi`); the app tells it about sleep.
    pub wifi: Arc<wifi::Keeper>,
}

impl Services {
    /// The device's controls. Wi-Fi is read now, in the background.
    pub fn device(store: Store, waker: Waker) -> Self {
        let wifi = store.wifi();
        wifi.set_waker(waker.clone());
        wifi.refresh();
        Self { store, waker, net: Arc::new(top_drawer::DeviceNet), wifi }
    }

    pub fn drawer_worker(&self) -> Arc<DrawerWorker> {
        Arc::new(DrawerWorker::new(self.net.clone(), self.wifi.clone(), self.waker.clone()))
    }
}

impl App {
    /// Routes a touch to the open drawer, or opens it on a swipe down,
    /// wherever it starts. False when the touch is the screen's: a page that
    /// needs the movement itself doesn't allow the drawer meanwhile.
    pub(super) fn drawer_takes(&mut self, g: Gesture) -> bool {
        if self.drawer.is_some() {
            self.drawer_gesture(g);
            return true;
        }
        if let Gesture::Swipe { dir: Direction::Down, from, .. } = g
            && self.stack.last().is_some_and(|s| s.allows_top_drawer())
        {
            // The screen saw this touch start: end it there without acting on it.
            self.with_screen(|screen, cx| screen.on_gesture(Gesture::Cancel(g.pos()), cx));
            self.open_drawer(Some(from));
            return true;
        }
        false
    }

    /// Attaches a pre-built network/SSH worker (shared with screens created
    /// before `App` at startup).
    pub fn set_net(&mut self, net: Arc<DrawerWorker>) {
        self.net = Some(net);
    }

    /// Reads Wi-Fi and Bluetooth ahead of the first Top Drawer, so it opens
    /// with the tiles this device has.
    pub fn probe_net(&mut self) {
        let Some(services) = &self.services else { return };
        self.net.get_or_insert_with(|| services.drawer_worker()).probe();
    }

    /// Opens Settings, on the tab used last or at a page Back returns from,
    /// with the app's shared network/SSH worker.
    pub(super) fn open_settings(&mut self, at: Option<crate::screens::settings::SettingsScreen>) {
        let Some(services) = &self.services else { return };
        let (store, waker) = (services.store.clone(), services.waker.clone());
        let net = self.net.get_or_insert_with(|| services.drawer_worker()).clone();
        // The KOReader import leaves out a book open under Settings.
        let open_book = self.relayout_state().open_book;
        // Books' index snapshot, for *Save books to*: read here, once,
        // shared as-is, never cloned or waited on.
        let library = self.stack.first().and_then(|s| s.library_snapshot());
        let book = self.stack.first().and_then(|s| s.book_thread());
        let env = crate::screens::settings::Env { store, waker, net, open_book, library, book };
        let bounds = self.canvas.bounds();
        let screen = match at {
            None => crate::screens::settings::open_last(&self.theme, bounds, &env),
            Some(at) => crate::screens::settings::open_alone(&at, &self.theme, bounds, &env),
        };
        self.apply(crate::screens::Action::Push(screen));
    }

    /// Goes to Settings for a tile of the drawer that was over `area`: in the
    /// one on the screen if there is one, or else in a new one on top.
    fn go_to_settings(&mut self, at: Option<crate::screens::settings::SettingsScreen>, area: Rect) {
        let dark = self.dark_mode();
        let went = self.with_event_cx(dark, |cx, stack| {
            stack.last_mut().is_some_and(|screen| screen.go_to_settings(at.as_ref(), cx))
        });
        if went {
            self.flash_drawer_area(area);
        } else {
            self.open_settings(at);
        }
    }

    /// Opens the Top Drawer over the top screen, unless a prompt is up: on the
    /// side of the hand, or on the other one after a swipe from its outer
    /// third.
    pub(super) fn open_drawer(&mut self, swiped_from: Option<Point>) {
        if self.drawer.is_some() || self.asleep || self.exit_prompt.is_some() || self.usb_prompt.is_some() {
            return;
        }
        if self.services.is_none() {
            log::warn!("Top Drawer: no services");
            return;
        }
        // First: closing a panel can save what the tiles show.
        self.with_screen(|screen, cx| {
            screen.top_drawer_opened(cx);
            Action::None
        });
        let Some(services) = &self.services else { return };
        let net = self.net.get_or_insert_with(|| services.drawer_worker());
        // SSH is read here (no subprocess); Wi-Fi and Bluetooth in the background.
        net.read_ssh();
        net.probe();
        let net_state = net.state();
        let settings = services.store.settings();
        let tiles = settings.drawer_tiles.clone();
        let now = Instant::now();
        let screen = self.canvas.bounds();
        let hand = Side::of_hand(settings.hand());
        let side = swiped_from.map_or(hand, |from| hand.for_swipe(from, screen));
        let mut drawer = TopDrawer::new(
            &self.theme,
            screen,
            side,
            self.orientation,
            self.dark_mode(),
            net_state,
            tiles,
            nav::twelve_hours(&settings.page_layout),
            now,
            self.l10n,
        )
        .with_auto_rotate(&self.theme, services.store.has_accelerometer().then_some(self.auto_rotate))
        .with_page_animation(&self.theme, services.store.has_page_animation().then_some(settings.page_animation))
        .with_swap_page_buttons(&self.theme, services.store.has_page_buttons().then_some(settings.swap_page_buttons))
        .with_tap_turns(settings.tap_turns)
        .with_swipe_flashes(&self.theme, services.store.has_page_animation().then_some(settings.swipe_flashes))
        .with_deep_blacks(
            &self.theme,
            (services.store.color_mode() == ColorMode::Gray8).then_some(settings.deep_blacks),
        )
        .with_sync(&self.theme, settings.progress_sync.on)
        .with_update(services.store.updates().status().update().is_some());
        drawer.set_light(self.light_state(), &self.theme);
        if swiped_from.is_some() {
            drawer.opened_by_swipe(now);
        }
        self.drawer = Some(drawer);
        self.needs_redraw = true;
    }

    /// Closes the drawer back to the screen below and flashes the area it
    /// covered: the normal `Ui` pass leaves its ghost there (#38).
    pub(super) fn close_drawer(&mut self) {
        if let Some(drawer) = self.drawer.take() {
            self.forced.push(Update { rect: drawer.rect(), mode: RefreshMode::Full });
            self.needs_redraw = true;
        }
        self.keep_light();
    }

    /// Flashes the area a dropped drawer covered, once its tile turned out
    /// to stay on this screen after all, as `close_drawer` would have.
    pub(super) fn flash_drawer_area(&mut self, area: Rect) {
        self.forced.push(Update { rect: area, mode: RefreshMode::Full });
        self.needs_redraw = true;
    }

    /// Closes the drawer without its flash, for a new screen, a full-screen
    /// refresh or sleep that repaints the whole screen anyway.
    pub(super) fn drop_drawer(&mut self) {
        if self.drawer.take().is_some() {
            self.needs_redraw = true;
        }
        self.keep_light();
    }

    /// Saves a light the drawer or a slide along the page's edge changed, once
    /// that is over (not on every step), where the hardware can't report it.
    pub(super) fn keep_light(&mut self) {
        if !std::mem::take(&mut self.light_changed) {
            return;
        }
        let (Some(services), Some(light)) = (&self.services, self.frontlight) else { return };
        if !services.store.keeps_light() {
            return;
        }
        let kept = crate::store::KeptLight { brightness: light.brightness, warmth: light.warmth };
        if let Err(e) = services.store.update_settings(|s| s.light = Some(kept)) {
            log::error!("saving the light: {e:#}");
        }
    }

    /// Saves a setting its tile switched; the drawer stays open. The screen
    /// below takes it at once, so an open book's pictures change behind the
    /// drawer and its next page turn follows it. A failed save shows the
    /// `failed` message and puts the tile back with `restore`.
    fn save_drawer_switch(
        &mut self,
        failed: Cow<'static, str>,
        save: impl FnOnce(&mut Settings),
        restore: impl FnOnce(&mut TopDrawer),
    ) {
        let Some(services) = &self.services else { return };
        if let Err(e) = services.store.update_settings(save) {
            log::error!("saving a Top Drawer tile's setting: {e:#}");
            self.toast = Some(Toast::error(failed, Instant::now()));
            if let Some(drawer) = &mut self.drawer {
                restore(drawer);
            }
            return;
        }
        self.with_screen(|screen, cx| {
            screen.on_background(cx);
            Action::None
        });
    }

    fn drawer_gesture(&mut self, g: Gesture) {
        let Some(drawer) = &mut self.drawer else { return };
        let before = drawer.visual_state();
        let event = drawer.on_gesture(&g, &self.theme, Instant::now());
        if event.is_some() || drawer.visual_state() != before {
            self.needs_redraw = true;
        }
        if let Some(event) = event {
            self.drawer_event(event);
        }
    }

    fn drawer_event(&mut self, event: DrawerEvent) {
        let Some(drawer) = &self.drawer else { return };
        // Tiles that close the drawer but stay on this screen flash it.
        let area = drawer.rect();
        match event {
            DrawerEvent::Close => self.close_drawer(),
            DrawerEvent::Light(step) => self.step_light(step),
            DrawerEvent::AutoBrightness(on) => self.choose_auto_brightness(on),
            DrawerEvent::Wifi(on) => {
                if let Some(net) = &mut self.net {
                    net.set_wifi(on);
                }
                self.sync_drawer();
            }
            DrawerEvent::Bluetooth(on) => {
                if let Some(net) = &mut self.net {
                    net.set_bluetooth(on);
                }
                self.sync_drawer();
            }
            DrawerEvent::Probe => {
                if let Some(net) = &mut self.net {
                    net.probe();
                }
                self.sync_drawer();
            }
            DrawerEvent::Ssh(on) => {
                if let (Some(net), Some(services)) = (&mut self.net, &self.services) {
                    net.set_ssh(on, services.store.settings().hostname);
                }
                self.sync_drawer();
            }
            DrawerEvent::DarkMode(dark) => {
                self.drop_drawer();
                let Some(services) = &self.services else { return self.flash_drawer_area(area) };
                if let Err(e) = services.store.update_settings(|s| s.dark_mode = dark) {
                    log::error!("saving dark mode: {e:#}");
                    self.flash_drawer_area(area);
                    self.toast = Some(Toast::error(self.l10n.t("toast-save-dark-mode-failed"), Instant::now()));
                    self.needs_redraw = true;
                    return;
                }
                self.switch_dark(dark);
            }
            DrawerEvent::PageAnimation(on) => self.save_drawer_switch(
                self.l10n.t("toast-save-page-animation-failed"),
                |s| s.page_animation = on,
                |d| d.set_page_animation(!on),
            ),
            DrawerEvent::SwapPageButtons(on) => self.save_drawer_switch(
                self.l10n.t("toast-save-page-buttons-failed"),
                |s| s.swap_page_buttons = on,
                |d| d.set_swap_page_buttons(!on),
            ),
            DrawerEvent::TapTurns(on) => {
                self.save_drawer_switch(
                    self.l10n.t("toast-save-page-taps-failed"),
                    |s| s.tap_turns = on,
                    |d| d.set_tap_turns(!on),
                );
                // How to reach the menu now. A failed save has said so itself.
                let only_swipes = self.l10n.t("toast-only-swipes");
                let off = self.services.as_ref().is_some_and(|s| !s.store.settings().tap_turns);
                if off && !on {
                    self.toast = Some(Toast::new(only_swipes, None, Instant::now()));
                } else if !off && self.toast.as_ref().is_some_and(|toast| toast.text == only_swipes) {
                    self.toast = None;
                }
            }
            DrawerEvent::SwipeFlashes(on) => self.save_drawer_switch(
                self.l10n.t("toast-save-swipe-flashes-failed"),
                |s| s.swipe_flashes = on,
                |d| d.set_swipe_flashes(!on),
            ),
            DrawerEvent::DeepBlacks(on) => self.save_drawer_switch(
                self.l10n.t("toast-save-deep-blacks-failed"),
                |s| s.deep_blacks = on,
                |d| d.set_deep_blacks(!on),
            ),
            DrawerEvent::Orientation(orientation) => {
                self.drop_drawer();
                // The way it already is only locks it when auto-rotate is on.
                // The screen stays unless it turns: those close with a flash.
                let turns = orientation != self.orientation;
                if !turns && !self.auto_rotate.is_on() {
                    return self.flash_drawer_area(area);
                }
                let Some(services) = &self.services else { return self.flash_drawer_area(area) };
                let saved = services.store.update_settings(|s| {
                    s.orientation = orientation;
                    s.auto_rotate = AutoRotate::Off;
                });
                match saved {
                    Ok(_) => {
                        self.lock_orientation(orientation);
                        if !turns {
                            self.flash_drawer_area(area);
                        }
                    }
                    Err(e) => {
                        log::error!("saving orientation: {e:#}");
                        self.flash_drawer_area(area);
                        self.toast = Some(Toast::error(self.l10n.t("toast-save-orientation-failed"), Instant::now()));
                    }
                }
            }
            DrawerEvent::AutoRotate(mode) => {
                let was = self.auto_rotate;
                if !self.switch_auto_rotate(mode)
                    && let Some(drawer) = &mut self.drawer
                {
                    drawer.set_auto_rotate(was);
                }
            }
            DrawerEvent::Refresh => {
                self.drop_drawer();
                self.refresh_all(RefreshMode::Full);
            }
            DrawerEvent::Sleep => {
                self.drop_drawer();
                if self.services.as_ref().is_some_and(|s| s.store.updates().keeping_awake()) {
                    // powerd would ignore the request.
                    self.flash_drawer_area(area);
                    self.on_sleep_refused(SleepRefusal::KeptAwake);
                } else {
                    // Sleep repaints the screen; a refusal flashes it then.
                    self.sleep_request = true;
                    self.sleep_drawer = Some(area);
                }
            }
            DrawerEvent::Exit => {
                let side = self.drawer.as_ref().map(TopDrawer::side);
                self.drop_drawer();
                self.request_exit();
                if let Some(prompt) = &mut self.exit_prompt {
                    // In the drawer's place.
                    *prompt = ExitPrompt::new(prompt.ssh, side, self.l10n);
                    self.flash_drawer_area(area);
                }
            }
            DrawerEvent::Report => {
                self.close_drawer();
                let Some(services) = &self.services else { return };
                if self.report.is_none() {
                    let data = services.store.root();
                    self.report = Some(crate::report::Building::start(data, services.waker.clone()));
                }
                self.toast = Some(Toast::new(self.l10n.t("toast-creating-report"), None, Instant::now()));
            }
            DrawerEvent::Sync => {
                self.close_drawer();
                self.sync_now();
            }
            DrawerEvent::Screenshot => {
                self.close_drawer();
                self.arm_screenshot();
            }
            DrawerEvent::Settings => {
                self.drop_drawer();
                self.go_to_settings(None, area);
            }
            DrawerEvent::OpenSettings(page) => {
                self.drop_drawer();
                // Straight over the open book or library, alone: Back returns
                // there, and About's figures reflect the open book.
                self.go_to_settings(Some(page.into()), area);
            }
            DrawerEvent::Transfer => {
                self.drop_drawer();
                self.go_to_settings(Some(crate::screens::settings::PageId::Transfer.into()), area);
            }
            DrawerEvent::Calibre => {
                self.drop_drawer();
                self.go_to_settings(Some(crate::screens::settings::SettingsScreen::ConnectCalibre), area);
            }
        }
    }

    /// The Sync tile: sends *Sync now* (pushing the open book's page on
    /// screen and what is pending, and checking the open book, as in
    /// Settings) unless one is on its way;
    /// `finish_sync` shows the result.
    fn sync_now(&mut self) {
        let Some(services) = &self.services else { return };
        let message = if !services.store.settings().progress_sync.has_login() {
            self.l10n.t("toast-sync-setup-first")
        } else {
            if self.syncing.is_none() {
                let sync = services.store.sync();
                sync.set_waker(services.waker.clone());
                self.syncing = Some(sync.ask(Asker::Drawer, Ask::SyncNow));
            }
            self.l10n.t("toast-syncing")
        };
        self.toast = Some(Toast::new(message, None, Instant::now()));
        self.needs_redraw = true;
    }

    /// The Sync tile's result, as a toast; Settings' answers stay for it. A
    /// pull for the open book goes to the reader (`take_pulls`).
    pub(super) fn finish_sync(&mut self) {
        let (Some(id), Some(services)) = (self.syncing, &self.services) else { return };
        let Some(result) = services.store.sync().answer(id) else { return };
        self.syncing = None;
        let now = Instant::now();
        self.toast = Some(match result {
            Ok(()) => Toast::new(self.l10n.t("toast-synced"), None, now),
            Err(e) => {
                let preset = services.store.settings().progress_sync.preset;
                Toast::error(crate::screens::format::sync_error_for(&e, preset, self.l10n), now)
            }
        });
        self.needs_redraw = true;
    }

    /// Takes the worker's latest Wi-Fi/SSH state: into the open drawer,
    /// failures as a toast, a newly claimed SSH name into the settings, and
    /// a Bluetooth radio found into the store (for the Top Drawer editor).
    pub(super) fn sync_drawer(&mut self) {
        let Some(net) = &self.net else { return };
        let now = Instant::now();
        if let Some(message) = net.take_errors().pop() {
            self.toast = Some(Toast::error(crate::screens::format::net_error(message, self.l10n), now));
            self.needs_redraw = true;
        }
        let state = net.state();
        if state.finished != self.net_seen {
            self.net_seen = state.finished;
            if let Some(services) = &self.services {
                services.store.remember_hostname(state.ssh.hostname.as_deref());
                if state.bluetooth.is_some() {
                    services.store.set_has_bluetooth();
                }
            }
        }
        if let Some(drawer) = &mut self.drawer
            && drawer.net() != &state
        {
            drawer.set_net(&self.theme, state, now);
            self.needs_redraw = true;
        }
    }

    /// Runs the drawer's timer: the clock, the SSH state it polls while open,
    /// and a held `+` or `−`.
    pub(super) fn drawer_tick(&mut self, now: Instant) {
        let (Some(drawer), Some(net)) = (&mut self.drawer, &self.net) else { return };
        if drawer.deadline().is_none_or(|due| now < due) {
            return;
        }
        let (changed, event) = drawer.on_tick(now, net);
        self.needs_redraw |= changed || event.is_some();
        if let Some(services) = &self.services {
            services.store.remember_hostname(drawer.net().ssh.hostname.as_deref());
        }
        if let Some(event) = event {
            self.drawer_event(event);
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::tests::*;
    use super::*;
    use crate::platform::DeviceInfo;
    use crate::screens::{Action, EventCx};
    use crate::ui::theme::Theme;
    use crate::ui::widget::DrawCx;
    use std::time::Duration;
    use std::{cell::Cell, rc::Rc};

    /// A screen that counts what reaches it and can ask for the drawer.
    struct Under {
        allows: bool,
        taps: Rc<Cell<usize>>,
        cancels: Rc<Cell<usize>>,
        swipes: Rc<Cell<usize>>,
        open_on_tap: bool,
        /// `on_background` calls.
        backgrounds: Rc<Cell<usize>>,
    }
    impl Screen for Under {
        fn draw(&mut self, cx: &mut DrawCx) {
            cx.canvas.fill(0xcc);
        }
        fn on_gesture(&mut self, g: Gesture, _: &mut EventCx) -> Action {
            match g {
                Gesture::Tap(_) if self.open_on_tap => return Action::OpenTopDrawer,
                Gesture::Tap(_) => self.taps.set(self.taps.get() + 1),
                Gesture::Cancel(_) => self.cancels.set(self.cancels.get() + 1),
                Gesture::Swipe { .. } => self.swipes.set(self.swipes.get() + 1),
                _ => {}
            }
            Action::None
        }
        fn on_text_input(&mut self, _: &TextInput, _: &mut EventCx) -> bool {
            true
        }
        fn on_background(&mut self, _: &mut EventCx) {
            self.backgrounds.set(self.backgrounds.get() + 1);
        }
        fn allows_top_drawer(&self) -> bool {
            self.allows
        }
        fn can_auto_turn(&self) -> bool {
            true
        }
    }
    pub(in crate::app) struct DrawerApp {
        pub app: App,
        taps: Rc<Cell<usize>>,
        cancels: Rc<Cell<usize>>,
        swipes: Rc<Cell<usize>>,
        backgrounds: Rc<Cell<usize>>,
        ops: Arc<top_drawer::tests::FakeNet>,
        pub store: Store,
        _dir: tempfile::TempDir,
    }
    pub(in crate::app) fn drawer_app(allows: bool, open_on_tap: bool) -> DrawerApp {
        let (taps, cancels, swipes) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let info =
            DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
        let backgrounds = Rc::new(Cell::new(0));
        let under = Under {
            allows,
            taps: taps.clone(),
            cancels: cancels.clone(),
            swipes: swipes.clone(),
            open_on_tap,
            backgrounds: backgrounds.clone(),
        };
        let mut app = App::new(&info, Theme::for_dpi(150), Box::new(under));
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().to_path_buf());
        let ops = Arc::new(top_drawer::tests::FakeNet::new(false, false));
        app.set_services(Services {
            store: store.clone(),
            waker: Waker::new(|| {}),
            net: ops.clone(),
            wifi: ops.keeper(),
        });
        app.frame();
        DrawerApp { app, taps, cancels, swipes, backgrounds, ops, store, _dir: dir }
    }
    fn swipe(app: &mut App, from: crate::geom::Point, to: crate::geom::Point) {
        app.on_gesture(Gesture::Down(from));
        app.on_gesture(Gesture::Move(to));
        let dir = if to.y > from.y { Direction::Down } else { Direction::Up };
        app.on_gesture(Gesture::Swipe { dir, from, to });
        // The tests don't wait for the moment it takes no touches.
        if let Some(drawer) = &mut app.drawer {
            drawer.settle();
        }
    }
    pub(in crate::app) fn tile(app: &App, kind: top_drawer::Tile) -> crate::geom::Point {
        app.drawer.as_ref().expect("drawer open").tile(kind).rect().center()
    }
    fn tile_state(app: &App, kind: top_drawer::Tile) -> top_drawer::TileState {
        app.drawer.as_ref().expect("drawer open").tile_state(kind)
    }
    /// The brightness's `+` in the open drawer, the word Auto and `−`; then
    /// the warmth's.
    pub(in crate::app) fn light_buttons(app: &App) -> [[Point; 3]; 2] {
        let columns = app.drawer.as_ref().expect("drawer open").columns();
        columns.map(|column| {
            let r = column.expect("a light").rect();
            [1, 3, 5].map(|part| Point::new(r.center().x, r.y + r.h * part / 6))
        })
    }
    fn settle(app: &mut App) {
        let started = Instant::now();
        while app.net.as_ref().is_some_and(|n| n.busy()) {
            assert!(started.elapsed() < Duration::from_secs(10), "worker finishes");
            std::thread::sleep(Duration::from_millis(5));
        }
        app.on_background();
    }
    use crate::geom::Point;

    #[test]
    fn a_swipe_down_anywhere_opens_the_drawer_and_cancels_the_touch_below() {
        let mut d = drawer_app(true, false);
        for y in [5, 300] {
            swipe(&mut d.app, Point::new(300, y), Point::new(300, y + 300));
            assert!(d.app.drawer.is_some(), "from {y}");
            d.app.drawer = None;
        }
        assert_eq!((d.cancels.get(), d.swipes.get()), (2, 0), "the screen sees its touch cancelled");
        d.app.frame();
        swipe(&mut d.app, Point::new(300, 300), Point::new(300, 600));
        let (bar, panel) = d.app.drawer.as_ref().map(|d| (d.status_rect(), d.rect())).unwrap();
        let updates = d.app.frame();
        assert!(!updates.is_empty() && updates.iter().all(|u| u.mode == RefreshMode::Ui), "{updates:?}");
        // The page beside and below it stays as it is (the diff works in 32 px).
        let near = |u: &Update| u.rect.bottom() <= bar.bottom() + 32 || u.rect.x >= panel.x - 32;
        assert!(updates.iter().all(|u| u.rect.bottom() < panel.bottom() + 32 && near(u)), "{updates:?}");
        // Touches on the drawer stay there; a tap below closes it without reaching the screen.
        tap(&mut d.app, bar.center());
        assert!(d.app.drawer.is_some());
        tap(&mut d.app, Point::new(300, 780));
        assert!(d.app.drawer.is_none());
        assert_eq!(d.taps.get(), 0);
        let updates = d.app.frame();
        let flashed: Vec<_> = updates.iter().filter(|u| u.mode == RefreshMode::Full).map(|u| u.rect).collect();
        assert_eq!(flashed, [panel], "closing flashes only the panel's area");
        assert!(updates.iter().all(|u| u.rect == panel || u.rect.bottom() <= bar.bottom() + 32), "{updates:?}");
        tap(&mut d.app, Point::new(300, 780));
        assert_eq!(d.taps.get(), 1);
        // Swipe up on the drawer closes it too.
        swipe(&mut d.app, Point::new(300, 10), Point::new(300, 400));
        swipe(&mut d.app, Point::new(300, 200), Point::new(300, 10));
        assert!(d.app.drawer.is_none());
    }

    /// The hand's side, and the other one after a swipe in its outer third.
    #[test]
    fn the_drawer_opens_on_the_side_of_the_hand_or_of_the_swipe() {
        use crate::store::Hand;
        let mut d = drawer_app(true, true);
        for (hand, x, side) in [
            (Hand::Right, 300, Side::Right),
            (Hand::Right, 590, Side::Right),
            (Hand::Right, 10, Side::Left),
            (Hand::Left, 300, Side::Left),
            (Hand::Left, 10, Side::Left),
            (Hand::Left, 590, Side::Right),
        ] {
            d.store.update_settings(|s| s.set_hand(hand)).unwrap();
            swipe(&mut d.app, Point::new(x, 300), Point::new(x, 600));
            assert_eq!(d.app.drawer.take().map(|d| d.side()), Some(side), "{hand:?} from {x}");
        }
        tap(&mut d.app, Point::new(590, 600));
        assert_eq!(d.app.drawer.map(|d| d.side()), Some(Side::Left), "a tap has no side");
    }

    #[test]
    fn screens_and_prompts_can_keep_the_drawer_closed() {
        let mut d = drawer_app(false, false);
        swipe(&mut d.app, Point::new(300, 10), Point::new(300, 500));
        assert!(d.app.drawer.is_none(), "this screen's state doesn't allow it");
        assert_eq!(d.swipes.get(), 1);
        let mut d = drawer_app(true, true);
        d.app.on_usb(true);
        swipe(&mut d.app, Point::new(300, 10), Point::new(300, 500));
        assert!(d.app.drawer.is_none(), "the USB prompt comes first");
        d.app.on_usb(false);
        // A screen can ask for the drawer (the battery tap).
        tap(&mut d.app, Point::new(300, 600));
        assert!(d.app.drawer.is_some());
        // Prompts that appear draw and take touches above it.
        d.app.on_usb(true);
        d.app.frame();
        tap(&mut d.app, Point::new(300, 100));
        assert!(d.app.usb_prompt.is_none(), "the tap dismissed the USB prompt");
        assert!(d.app.drawer.is_some(), "and didn't reach the drawer");
        let typed = TextInput::Insert("l".into());
        assert!(!d.app.on_text_input(&typed), "left to the simulator, not typed into the screen below");
        assert!(d.app.on_text_input(&TextInput::Dismiss));
        assert!(d.app.drawer.is_none());
        assert!(d.app.on_text_input(&typed), "the screen gets it again");
    }

    #[test]
    fn sleep_closes_the_drawer_and_a_late_frontlight_reading_fills_it() {
        let mut d = drawer_app(true, true);
        tap(&mut d.app, Point::new(300, 600));
        d.app.frame();
        assert!(d.app.drawer.as_ref().unwrap().columns()[0].is_none(), "no reading yet");
        d.app.set_initial_frontlight(crate::platform::StartupLight {
            light: Some(Frontlight { brightness: 9, warmth: Some(4) }),
            sensor: false,
        });
        d.app.frame();
        // Steps reach the hardware.
        let [[more, ..], [.., cooler]] = light_buttons(&d.app);
        tap(&mut d.app, more);
        let light = Some(Frontlight { brightness: 10, warmth: Some(4) });
        assert_eq!((d.app.light_request(), d.app.frontlight), (light, light));
        tap(&mut d.app, cooler);
        assert_eq!(d.app.light_request(), Some(Frontlight { brightness: 10, warmth: Some(3) }));
        // Held, `+` goes on stepping.
        d.app.on_gesture(Gesture::Down(more));
        d.app.on_gesture(Gesture::LongPress(more));
        let level = |app: &App| app.frontlight.unwrap().brightness;
        let before = level(&d.app);
        for _ in 0..2 {
            let due = d.app.drawer.as_ref().unwrap().deadline().unwrap();
            d.app.on_tick(due);
        }
        assert_eq!(level(&d.app), before + 2);
        d.app.on_gesture(Gesture::End(more));
        d.app.on_sleep();
        assert!(d.app.drawer.is_none());
        d.app.on_wake();
        assert!(d.app.drawer.is_none());
        assert_eq!(d.store.settings().light, None, "a light the hardware reports isn't kept");
    }

    #[test]
    fn closing_the_drawer_keeps_the_light_where_the_hardware_cant_report_it() {
        let mut d = drawer_app(true, true);
        let store = d.store.clone().with_keeps_light(true);
        d.app.set_services(Services {
            store: store.clone(),
            waker: Waker::new(|| {}),
            net: d.ops.clone(),
            wifi: d.ops.keeper(),
        });
        d.app.set_initial_frontlight(crate::platform::StartupLight {
            light: Some(Frontlight { brightness: 9, warmth: Some(4) }),
            sensor: false,
        });
        tap(&mut d.app, Point::new(300, 600));
        let p = light_buttons(&d.app)[0][0];
        tap(&mut d.app, p);
        assert_eq!(store.settings().light, None, "not saved while the drawer is open");
        let light = d.app.frontlight.unwrap();
        d.app.on_sleep();
        let kept = crate::store::KeptLight { brightness: light.brightness, warmth: Some(4) };
        assert_eq!(store.settings().light, Some(kept));
    }

    #[test]
    fn auto_rotate_waits_for_lift_off_keeps_its_side_and_locks_from_the_drawer() {
        use top_drawer::{Tile, TileState};
        let mut d = drawer_app(true, true);
        let store = d.store.clone().with_accelerometer(true);
        d.app.services.as_mut().unwrap().store = store.clone();
        store.update_settings(|s| s.auto_rotate = AutoRotate::All).unwrap();
        d.app.set_auto_rotate(AutoRotate::All);
        // A turn during a touch is applied after lift-off, and isn't saved.
        let p = Point::new(10, 10);
        d.app.on_gesture(Gesture::Down(p));
        d.app.on_turned(Orientation::Landscape);
        assert!(d.app.prepare_orientation().is_none());
        d.app.on_gesture(Gesture::End(p));
        assert_eq!(d.app.prepare_orientation().map(|(o, _)| o), Some(Orientation::Landscape));
        d.app.set_orientation(Orientation::Landscape);
        assert_eq!(store.settings().orientation, Orientation::Portrait);
        // The tile is on; Off in the panel saves where the
        // screen is.
        tap(&mut d.app, Point::new(300, 600));
        let state = |d: &DrawerApp| tile_state(&d.app, Tile::Orientation);
        assert_eq!(state(&d), TileState::On);
        let p = tile(&d.app, Tile::Orientation);
        tap(&mut d.app, p);
        let open_panel = |d: &mut DrawerApp| {
            tap(&mut d.app, Point::new(300, 600));
            let p = tile(&d.app, Tile::Orientation);
            tap(&mut d.app, p);
        };
        let pick = |d: &mut DrawerApp, mode| {
            let at = d.app.drawer.as_ref().unwrap().auto_rotate_choice(mode).unwrap().center();
            tap(&mut d.app, at);
        };
        pick(&mut d, AutoRotate::Off);
        let settings = store.settings();
        assert_eq!((settings.auto_rotate, settings.orientation), (AutoRotate::Off, Orientation::Landscape));
        assert_eq!(d.app.auto_rotate_request(), Some(false));
        assert_eq!(state(&d), TileState::Off);
        d.app.on_turned(Orientation::Portrait);
        assert!(d.app.prepare_orientation().is_none(), "off: turns are ignored");
        // Portrait turns a landscape screen upright at once, and seeding a
        // flipped held orientation goes straight there in a single relayout.
        pick(&mut d, AutoRotate::Portrait);
        assert_eq!((store.settings().auto_rotate, d.app.auto_rotate_request()), (AutoRotate::Portrait, Some(true)));
        assert_eq!(state(&d), TileState::On);
        assert_eq!(d.app.orientation_request, Some(Orientation::Portrait));
        d.app.seed_held(Some(Orientation::PortraitFlipped));
        assert_eq!(d.app.prepare_orientation().map(|(o, _)| o), Some(Orientation::PortraitFlipped));
        d.app.set_orientation(Orientation::PortraitFlipped);
        d.app.on_turned(Orientation::Landscape);
        assert!(d.app.prepare_orientation().is_none(), "lying on one side stays portrait");
        // Sleep drops `held`, so switching Portrait -> All after waking
        // doesn't rotate from a stale pre-sleep reading.
        d.app.on_sleep();
        d.app.on_wake();
        open_panel(&mut d);
        pick(&mut d, AutoRotate::All);
        assert!(d.app.prepare_orientation().is_none(), "sleep cleared held");
        // Switching back to Portrait, then Landscape turns sideways at once
        // and ignores portrait sensor turns.
        pick(&mut d, AutoRotate::Portrait);
        d.app.on_turned(Orientation::Portrait);
        assert_eq!(d.app.prepare_orientation().map(|(o, _)| o), Some(Orientation::Portrait));
        d.app.set_orientation(Orientation::Portrait);
        open_panel(&mut d);
        pick(&mut d, AutoRotate::Landscape);
        assert_eq!(state(&d), TileState::On);
        assert_eq!(d.app.prepare_orientation().map(|(o, _)| o), Some(Orientation::Landscape));
        d.app.set_orientation(Orientation::Landscape);
        d.app.on_turned(Orientation::PortraitFlipped);
        assert!(d.app.prepare_orientation().is_none(), "landscape ignores portrait turns");
        // All follows the way it's held now, without restarting the sensor
        // (the turn closed the drawer).
        d.app.on_turned(Orientation::Portrait);
        open_panel(&mut d);
        pick(&mut d, AutoRotate::All);
        assert_eq!(d.app.auto_rotate_request(), None);
        assert_eq!(d.app.prepare_orientation().map(|(o, _)| o), Some(Orientation::Portrait));
        d.app.set_orientation(Orientation::Portrait);
        // A side turns it off and saves that orientation.
        open_panel(&mut d);
        let left = d.app.drawer.as_ref().unwrap().rotation_side(Orientation::Landscape).unwrap();
        tap(&mut d.app, left.center());
        let settings = store.settings();
        assert_eq!((settings.auto_rotate, settings.orientation), (AutoRotate::Off, Orientation::Landscape));
        assert_eq!(d.app.auto_rotate_request(), Some(false));
        assert_eq!(d.app.orientation_request, Some(Orientation::Landscape));
    }

    #[test]
    fn drawer_tiles_flash_open_screens_turn_and_switch_wifi() {
        use top_drawer::Tile;
        let mut d = drawer_app(true, true);
        tap(&mut d.app, Point::new(300, 600));
        settle(&mut d.app);
        assert_eq!(d.app.drawer.as_ref().unwrap().net().wifi, Some(false), "Wi-Fi read in the background");
        assert!(!d.store.has_bluetooth(), "no radio");
        let p = tile(&d.app, Tile::Refresh);
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_none());
        assert_eq!(d.app.frame(), vec![Update { rect: Rect::new(0, 0, 600, 800), mode: RefreshMode::Full }]);
        // Wi-Fi switches in the background; the drawer shows it pending, then on.
        tap(&mut d.app, Point::new(300, 600));
        let gate = d.ops.gated();
        let p = tile(&d.app, Tile::Wifi);
        tap(&mut d.app, p);
        assert_eq!(d.app.drawer.as_ref().unwrap().net().wifi_pending, Some(true));
        assert!(d.app.busy());
        tap(&mut d.app, p);
        gate.send(()).unwrap();
        settle(&mut d.app);
        assert_eq!(d.ops.calls(), ["wifi true"], "the second tap was ignored while pending");
        let net = d.app.drawer.as_ref().unwrap().net().clone();
        assert_eq!((net.wifi, net.wifi_pending), (Some(true), None));
        drop(gate);
        // Orientation opens the rotation panel; a side saves the choice
        // and asks for the turn. The one that is up only closes the drawer.
        let p = tile(&d.app, Tile::Orientation);
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_some());
        assert!(d.app.drawer.as_ref().unwrap().auto_rotate_choice(AutoRotate::Off).is_none(), "no sensor, no choice");
        let up = d.app.drawer.as_ref().unwrap().rotation_side(Orientation::Portrait).unwrap();
        tap(&mut d.app, up.center());
        assert!(d.app.drawer.is_none());
        assert_eq!(d.app.orientation_request, None);
        tap(&mut d.app, Point::new(300, 600));
        tap(&mut d.app, p);
        let left = d.app.drawer.as_ref().unwrap().rotation_side(Orientation::Landscape).unwrap();
        tap(&mut d.app, left.center());
        assert!(d.app.drawer.is_none());
        assert_eq!(d.app.orientation_request, Some(Orientation::Landscape));
        assert_eq!(d.store.settings().orientation, Orientation::Landscape);
        d.app.orientation_request = None;
        // Settings opens over the screen.
        tap(&mut d.app, Point::new(300, 600));
        let p = tile(&d.app, Tile::Settings);
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_none());
        assert_eq!(d.app.stack.len(), 2);
        // A reading that finds Bluetooth tells the store, for the editor.
        *d.ops.bluetooth.lock().unwrap() = Some(false);
        d.app.probe_net();
        settle(&mut d.app);
        assert!(d.store.has_bluetooth());
    }

    #[test]
    fn ssh_tile_starts_the_server_with_the_saved_name_and_failures_show() {
        use top_drawer::Tile;
        let mut d = drawer_app(true, true);
        let mut settings = d.store.settings();
        settings.developer = true;
        settings.hostname = "reader".into();
        // The drawer shows the saved tiles, in their order.
        settings.drawer_tiles = vec![Tile::Refresh, Tile::Ssh, Tile::Settings];
        d.store.save_settings(&settings).unwrap();
        *d.ops.calls.lock().unwrap() = Vec::new();
        tap(&mut d.app, Point::new(300, 600));
        settle(&mut d.app);
        assert_eq!(d.app.drawer.as_ref().unwrap().tile_kinds(), settings.drawer_tiles);
        let p = tile(&d.app, Tile::Ssh);
        tap(&mut d.app, p);
        settle(&mut d.app);
        assert_eq!(d.ops.calls(), ["ssh start reader"]);
        assert!(d.app.drawer.as_ref().unwrap().net().ssh.running);
        d.ops.fail_stop.store(true, std::sync::atomic::Ordering::SeqCst);
        tap(&mut d.app, p);
        settle(&mut d.app);
        assert!(d.app.toast.is_some(), "a failed stop says so");
        assert!(d.app.drawer.as_ref().unwrap().net().ssh.running);
    }

    #[test]
    fn closes_that_stay_on_the_screen_flash_the_drawer_area() {
        use top_drawer::Tile;
        fn open(d: &mut DrawerApp, kind: Tile) -> Point {
            tap(&mut d.app, Point::new(300, 600));
            tile(&d.app, kind)
        }
        fn rotation_side(d: &mut DrawerApp, side: Orientation) -> Point {
            let p = open(d, Tile::Orientation);
            tap(&mut d.app, p);
            d.app.drawer.as_ref().unwrap().rotation_side(side).unwrap().center()
        }
        fn fail_saves(d: &DrawerApp) {
            let path = d._dir.path().join("settings.json");
            std::fs::remove_file(&path).unwrap();
            std::fs::create_dir_all(path.join("block-rename")).unwrap();
        }
        fn auto_rotate_on(d: &mut DrawerApp) {
            let store = d.store.clone().with_accelerometer(true);
            d.app.services.as_mut().unwrap().store = store.clone();
            store.update_settings(|s| s.auto_rotate = AutoRotate::All).unwrap();
            d.app.set_auto_rotate(AutoRotate::All);
        }
        /// Opens the drawer and gives the tap that closes it.
        type Prepare = fn(&mut DrawerApp) -> Point;
        let cases: [(&str, Prepare); 6] = [
            ("the way it is, auto-rotate off", |d| rotation_side(d, Orientation::Portrait)),
            ("the way it is, auto-rotate on", |d| {
                auto_rotate_on(d);
                rotation_side(d, Orientation::Portrait)
            }),
            ("a failed orientation save", |d| {
                let p = rotation_side(d, Orientation::Landscape);
                fail_saves(d);
                p
            }),
            ("a failed dark-mode save", |d| {
                let p = open(d, Tile::DarkMode);
                fail_saves(d);
                p
            }),
            ("sleep while kept awake", |d| {
                d.store.updates().set_keeping_awake(true);
                open(d, Tile::Sleep)
            }),
            ("the Exit prompt", |d| {
                d.store.update_settings(|s| s.confirm_exit = true).unwrap();
                open(d, Tile::Exit)
            }),
        ];
        let flashes =
            |d: &mut DrawerApp, area| d.app.answer_frame().contains(&Update { rect: area, mode: RefreshMode::Full });
        for (case, prepare) in cases {
            let mut d = drawer_app(true, true);
            d.store
                .update_settings(|s| s.drawer_tiles = vec![Tile::Orientation, Tile::DarkMode, Tile::Sleep, Tile::Exit])
                .unwrap();
            let p = prepare(&mut d);
            let area = d.app.drawer.as_ref().unwrap().rect();
            d.app.frame();
            tap(&mut d.app, p);
            assert!(d.app.drawer.is_none() && d.app.orientation_request.is_none(), "{case}: closed, on this screen");
            assert!(flashes(&mut d, area), "{case}");
        }
        // Asking the device to sleep doesn't flash; a refusal, back on the
        // screen, does.
        let mut d = drawer_app(true, true);
        d.store.update_settings(|s| s.drawer_tiles = vec![Tile::Sleep]).unwrap();
        let p = open(&mut d, Tile::Sleep);
        let area = d.app.drawer.as_ref().unwrap().rect();
        tap(&mut d.app, p);
        assert!(d.app.take_sleep_request());
        assert!(!flashes(&mut d, area));
        d.app.on_sleep_refused(SleepRefusal::Failed);
        assert!(flashes(&mut d, area), "a refused sleep");
        d.app.on_sleep_refused(SleepRefusal::Failed);
        assert!(!flashes(&mut d, area), "once");
    }

    #[test]
    fn sleep_exit_and_report_tiles_close_the_drawer_and_ask_for_their_actions() {
        use top_drawer::Tile;
        let mut d = drawer_app(true, true);
        let mut settings = d.store.settings();
        settings.drawer_tiles = vec![Tile::Sleep, Tile::Exit, Tile::Report, Tile::Settings];
        d.store.save_settings(&settings).unwrap();
        let open_and_tap = |d: &mut DrawerApp, kind: Tile| {
            tap(&mut d.app, Point::new(300, 600));
            let p = tile(&d.app, kind);
            tap(&mut d.app, p);
            assert!(d.app.drawer.is_none(), "{kind:?} closes the drawer");
        };
        // Sleep asks the platform once, after the frame that closed the drawer.
        open_and_tap(&mut d, Tile::Sleep);
        assert!(d.app.take_sleep_request());
        assert!(!d.app.take_sleep_request());
        // While a download keeps the Kindle awake powerd would ignore it.
        let updates = d.store.updates();
        updates.set_keeping_awake(true);
        open_and_tap(&mut d, Tile::Sleep);
        assert!(!d.app.take_sleep_request());
        assert_eq!(d.app.toast.take().unwrap().text, "Can’t sleep while an update downloads");
        updates.set_keeping_awake(false);
        d.app.on_sleep_refused(SleepRefusal::KeptAwake);
        assert_eq!(d.app.toast.take().unwrap().text, "Can’t sleep while Keep awake is on");
        // Exit asks nothing by default, even with SSH running.
        d.app.services.as_mut().unwrap().net = Arc::new(top_drawer::tests::FakeNet::new(false, true));
        open_and_tap(&mut d, Tile::Exit);
        assert!(d.app.exit_prompt.is_none() && d.app.wants_exit());
        d.app.exit = false;
        // With Confirm before exiting on it asks about a running SSH server…
        d.store.save_settings(&crate::store::Settings { confirm_exit: true, ..d.store.settings() }).unwrap();
        open_and_tap(&mut d, Tile::Exit);
        assert!(d.app.exit_prompt.as_ref().is_some_and(|p| p.ssh) && !d.app.wants_exit());
        assert!(d.app.on_text_input(&TextInput::Dismiss));
        // …or else just to confirm, whose first button exits.
        d.app.services.as_mut().unwrap().net = d.ops.clone();
        open_and_tap(&mut d, Tile::Exit);
        assert!(d.app.exit_prompt.as_ref().is_some_and(|p| !p.ssh) && !d.app.wants_exit());
        d.app.frame();
        let exit = d.app.exit_prompt.as_ref().unwrap().answers()[0].rect().center();
        tap(&mut d.app, exit);
        assert!(d.app.wants_exit() && !d.app.stop_ssh_on_exit);
        d.app.exit = false;
        // The drawers above asked the network's worker, which is busy too.
        settle(&mut d.app);
        // A finished report says where it went.
        d.app.report = Some(crate::report::Building::done(Ok("report-20261201-120000.txt".into())));
        assert!(d.app.busy());
        d.app.on_background();
        assert!(d.app.report.is_none());
        assert_eq!(d.app.toast.take().unwrap().text, "Report saved: report-20261201-120000.txt");
        // Also one of a page that closed.
        crate::screens::unheard::leave_report(crate::report::Building::done(Ok("report-20261201-120030.txt".into())));
        assert!(d.app.busy());
        d.app.on_background();
        assert_eq!(d.app.toast.take().unwrap().text, "Report saved: report-20261201-120030.txt");
        d.app.answer_frame();
        assert!(!d.app.busy());
        // One that finishes during sleep waits for the wake, so its toast is seen.
        d.app.report = Some(crate::report::Building::done(Ok("report-20261201-120100.txt".into())));
        d.app.on_sleep();
        d.app.on_background();
        assert!(d.app.report.is_some() && d.app.toast.is_none());
        d.app.on_wake();
        assert!(d.app.report.is_none());
        assert_eq!(d.app.toast.take().unwrap().text, "Report saved: report-20261201-120100.txt");
    }

    #[test]
    fn popping_tells_the_screen_below_and_the_drawer_tells_the_screen_it_covers() {
        struct Lower {
            returns: Rc<Cell<usize>>,
            covered: Rc<Cell<usize>>,
            /// What `set_covered` heard last.
            under: Rc<Cell<Option<bool>>>,
        }
        impl Screen for Lower {
            fn draw(&mut self, _: &mut DrawCx) {}
            fn on_gesture(&mut self, g: Gesture, _: &mut EventCx) -> Action {
                if matches!(g, Gesture::Tap(_)) { Action::Push(Box::new(Upper)) } else { Action::None }
            }
            fn allows_top_drawer(&self) -> bool {
                true
            }
            fn top_drawer_opened(&mut self, _: &mut EventCx) {
                self.covered.set(self.covered.get() + 1);
            }
            fn on_return(&mut self, _: &mut EventCx) {
                self.returns.set(self.returns.get() + 1);
            }
            fn set_covered(&mut self, covered: bool) {
                self.under.set(Some(covered));
            }
        }
        struct Upper;
        impl Screen for Upper {
            fn draw(&mut self, _: &mut DrawCx) {}
            fn on_gesture(&mut self, g: Gesture, _: &mut EventCx) -> Action {
                if matches!(g, Gesture::Tap(_)) { Action::Pop } else { Action::None }
            }
        }
        let (returns, covered) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let info =
            DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
        let under = Rc::new(Cell::new(None));
        let lower = Lower { returns: returns.clone(), covered: covered.clone(), under: under.clone() };
        let mut app = App::new(&info, Theme::for_dpi(150), Box::new(lower));
        let dir = tempfile::tempdir().unwrap();
        let ops = Arc::new(top_drawer::tests::FakeNet::new(false, false));
        let store = Store::at(dir.path().to_path_buf());
        // The drawer reads its tiles as it opens, so they are chosen before
        // the swipe below.
        store
            .save_settings(&crate::store::Settings {
                drawer_tiles: vec![top_drawer::Tile::DarkMode, top_drawer::Tile::Settings],
                ..store.settings()
            })
            .unwrap();
        app.set_services(Services {
            store: store.clone(),
            waker: Waker::new(|| {}),
            net: ops.clone(),
            wifi: ops.keeper(),
        });
        tap(&mut app, Point::new(300, 400));
        assert_eq!((app.stack.len(), returns.get(), under.get()), (2, 0, Some(true)));
        tap(&mut app, Point::new(300, 400));
        assert_eq!((app.stack.len(), returns.get()), (1, 1));
        app.after_present();
        assert_eq!((covered.get(), under.get()), (0, Some(false)));
        swipe(&mut app, Point::new(300, 5), Point::new(300, 500));
        assert!(app.drawer.is_some());
        assert_eq!(covered.get(), 1);
        // Frames drawn under the drawer say so.
        app.after_present();
        assert_eq!(under.get(), Some(true));
        // A long press on a tile opens its panel straight over the screen
        // below rather than replacing it: the drawer closes, the screen
        // underneath hears it is covered, and Settings opens on the tab with
        // the panel.
        under.set(None);
        let p = tile(&app, top_drawer::Tile::DarkMode);
        let dark = crate::screens::settings::PageId::DarkMode;
        let bounds = app.canvas.bounds();
        let switch = crate::screens::settings::control(&app.theme, bounds, &store, dark, "dark_mode").center();
        app.on_gesture(Gesture::Down(p));
        app.on_gesture(Gesture::LongPress(p));
        assert!(app.drawer.is_none(), "the long press closes the drawer");
        assert_eq!((app.stack.len(), under.get()), (2, Some(true)), "over the covered screen");
        assert_eq!(app.stack.last().unwrap().name(), dark.log_name());
        let alone = crate::screens::settings::SettingsScreen::Alone(Box::new(dark.into()));
        assert_eq!(app.relayout_state().settings, [alone]);
        // The rest of that touch slides onto the panel's switch and lifts
        // there: the panel saw no Down, so the setting stays.
        app.frame();
        app.on_gesture(Gesture::Move(switch));
        app.on_gesture(Gesture::Move(Point::new(switch.x + 1, switch.y)));
        app.on_gesture(Gesture::End(switch));
        assert!(!store.settings().dark_mode, "the lift doesn't switch it");
        tap(&mut app, switch);
        assert!(store.settings().dark_mode, "a tap there does");
        // And Close returns to that screen, with nothing in between: the first
        // tap there closes the panel.
        app.frame();
        let bounds = app.canvas.bounds();
        let close = Point::new(bounds.w * 11 / 12, bounds.bottom() - app.theme.sizes.nav_bar_h / 2);
        tap(&mut app, close);
        assert_eq!(app.stack.len(), 2);
        app.frame();
        tap(&mut app, close);
        assert_eq!((app.stack.len(), returns.get()), (1, 2));
        app.after_present();
        assert_eq!(under.get(), Some(false), "which is showing again");
    }

    #[test]
    fn dark_mode_tile_saves_relayouts_and_ignores_failed_save() {
        use top_drawer::Tile;
        let mut d = drawer_app(true, true);
        tap(&mut d.app, Point::new(300, 600));
        let p = tile(&d.app, Tile::DarkMode);
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_none());
        assert!(d.store.settings().dark_mode);
        assert!(d.app.canvas.is_dark());
        assert_eq!(d.app.frame(), vec![Update { rect: Rect::new(0, 0, 600, 800), mode: RefreshMode::Full }]);
        let landscape =
            DeviceInfo { name: "test".into(), width: 800, height: 600, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
        d.app.relayout(&landscape, Orientation::Landscape, |_, _| {
            vec![Box::new(Under {
                allows: true,
                taps: d.taps.clone(),
                cancels: d.cancels.clone(),
                swipes: d.swipes.clone(),
                open_on_tap: true,
                backgrounds: d.backgrounds.clone(),
            })]
        });
        assert!(d.app.canvas.is_dark(), "dark polarity survives relayout");

        // A failed settings save leaves polarity unchanged and shows a toast.
        let settings_path = d._dir.path().join("settings.json");
        std::fs::remove_file(&settings_path).unwrap();
        std::fs::create_dir_all(settings_path.join("block-rename")).unwrap();
        tap(&mut d.app, Point::new(300, 600));
        let p = tile(&d.app, Tile::DarkMode);
        tap(&mut d.app, p);
        assert!(d.app.canvas.is_dark(), "failed save leaves dark mode on");
        assert!(d.app.toast.is_some(), "failed save reports toast");
    }

    #[test]
    fn setting_tiles_save_and_keep_the_drawer_open() {
        use top_drawer::Tile;
        let mut d = drawer_app(true, true);
        let store = d.store.clone().with_page_animation(true).with_page_buttons(true);
        store
            .update_settings(|s| {
                s.tap_turns = false;
                s.drawer_tiles = vec![
                    Tile::PageAnimation,
                    Tile::SwapPageButtons,
                    Tile::TapTurns,
                    Tile::SwipeFlashes,
                    Tile::DeepBlacks,
                    Tile::Settings,
                ]
            })
            .unwrap();
        d.app.set_services(Services {
            store: store.clone(),
            waker: Waker::new(|| {}),
            net: d.ops.clone(),
            wifi: d.ops.keeper(),
        });
        tap(&mut d.app, Point::new(300, 600));
        let p = tile(&d.app, Tile::PageAnimation);
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_some() && store.settings().page_animation);
        tap(&mut d.app, p);
        assert!(!store.settings().page_animation);
        let p = tile(&d.app, Tile::SwapPageButtons);
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_some() && store.settings().swap_page_buttons);
        // Saved off, it opens off.
        let turns = |app: &App| tile_state(app, Tile::TapTurns);
        assert_eq!(turns(&d.app), top_drawer::TileState::Off);
        let p = tile(&d.app, Tile::TapTurns);
        tap(&mut d.app, p);
        assert!(turns(&d.app) == top_drawer::TileState::On && store.settings().tap_turns);
        // Off, it says how to reach the menu, and not once it is on again.
        assert!(d.app.toast.is_none());
        tap(&mut d.app, p);
        let says = |app: &App| app.toast.as_ref().map(|t| t.text.clone());
        assert_eq!(says(&d.app).as_deref(), Some("Only swipes now. Swipe up for the menu."));
        assert!(d.app.drawer.is_some() && !store.settings().tap_turns);
        tap(&mut d.app, p);
        assert_eq!((says(&d.app), store.settings().tap_turns), (None, true));
        let p = tile(&d.app, Tile::SwipeFlashes);
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_some() && store.settings().swipe_flashes);
        let p = tile(&d.app, Tile::DeepBlacks);
        let before = d.backgrounds.get();
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_some() && !store.settings().deep_blacks, "on by default");
        assert_eq!(d.backgrounds.get(), before + 1, "the screen below takes it at once");

        // A failed save puts the tile back and says so.
        let state = |app: &App| tile_state(app, Tile::DeepBlacks);
        assert_eq!(state(&d.app), top_drawer::TileState::Off);
        let settings_path = d._dir.path().join("settings.json");
        std::fs::remove_file(&settings_path).unwrap();
        std::fs::create_dir_all(settings_path.join("block-rename")).unwrap();
        tap(&mut d.app, p);
        assert_eq!(state(&d.app), top_drawer::TileState::Off);
        assert!(d.app.toast.is_some());
    }

    /// The Sync tile shows only while progress sync isn't Off; it closes the
    /// drawer and toasts *Sync now*'s result.
    #[test]
    fn sync_tile_shows_unless_off_and_toasts_the_result() {
        use crate::sync::{Config, Direction, service::tests::setup_with};
        use top_drawer::Tile;
        let mut d = drawer_app(true, true);
        let sync = setup_with(Some(Direction::Manual), Box::new(|_, _, _| Ok(None)));
        let store = d.store.clone().with_sync(sync.service.clone());
        store.update_settings(|s| s.drawer_tiles = vec![Tile::Sync, Tile::Settings]).unwrap();
        d.app.set_services(Services {
            store: store.clone(),
            waker: Waker::new(|| {}),
            net: d.ops.clone(),
            wifi: d.ops.keeper(),
        });
        tap(&mut d.app, Point::new(300, 600));
        assert_eq!(d.app.drawer.as_ref().unwrap().tile_kinds(), [Tile::Settings], "Off: no tile");
        d.app.close_drawer();
        let login = Config {
            on: true,
            check: Direction::Manual,
            send: Direction::Manual,
            address: "https://sync.example".into(),
            ..Config::default()
        };
        store
            .update_settings(|s| s.progress_sync = Config { username: "reader".into(), key: "5f4d".into(), ..login })
            .unwrap();
        tap(&mut d.app, Point::new(300, 600));
        let p = tile(&d.app, Tile::Sync);
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_none());
        assert_eq!(d.app.toast.as_ref().map(|t| t.text.as_str()), Some("Syncing…"));
        sync.service.wait_idle();
        d.app.on_background();
        assert_eq!(d.app.toast.as_ref().map(|t| t.text.as_str()), Some("Synced"));
    }

    /// Opens the drawer and returns the Screenshot tile's centre. The tile is
    /// opt-in, so insert it first.
    fn open_for_screenshot(d: &mut DrawerApp) -> Point {
        d.store
            .update_settings(|s| s.drawer_tiles.insert(s.drawer_tiles.len() - 1, top_drawer::Tile::Screenshot))
            .unwrap();
        tap(&mut d.app, Point::new(300, 600));
        tile(&d.app, top_drawer::Tile::Screenshot)
    }

    /// A tap arms the countdown and its toast; nothing is captured yet.
    #[test]
    fn screenshot_tile_tap_arms_a_delay() {
        let mut d = drawer_app(true, true);
        let p = open_for_screenshot(&mut d);
        let panel = d.app.drawer.as_ref().unwrap().rect();
        // Drain the drawer's net probe so `busy()` shows only the countdown.
        settle(&mut d.app);
        assert!(!d.app.busy());
        tap(&mut d.app, p);
        assert!(d.app.drawer.is_none(), "the drawer closes");
        let due = d.app.screenshot_due.expect("armed");
        let toast = d.app.toast.as_ref().unwrap();
        assert_eq!(toast.text, "Screenshot in 5 seconds");
        assert_eq!(toast.until, Some(due), "the message lasts as long as the countdown");
        assert!(!d.app.screenshot_pending && d.app.screenshot.is_none(), "nothing captured yet");
        assert_eq!(d.app.deadline(), Some(due));
        assert!(d.app.busy(), "a headless run waits for the timer");
        let full = Update { rect: panel, mode: RefreshMode::Full };
        assert!(d.app.frame().contains(&full), "the tap closes the drawer with its Full flash");

        d.app.on_tick(due - Duration::from_millis(1));
        assert!(d.app.screenshot_due.is_some() && d.app.toast.is_some() && !d.app.screenshot_pending);
        d.app.on_tick(due);
        assert!(d.app.screenshot_pending && d.app.screenshot_due.is_none() && d.app.toast.is_none());
        d.app.frame();
        assert!(d.app.screenshot.is_some(), "the frame took it");
    }

    /// Only tapping the countdown's own toast cancels it.
    #[test]
    fn only_a_tap_on_the_countdown_toast_cancels_it() {
        let arm = |d: &mut DrawerApp| {
            let p = open_for_screenshot(d);
            tap(&mut d.app, p);
            d.app.frame();
            d.app.screenshot_due.unwrap()
        };
        let toast_centre = |d: &DrawerApp| d.app.toast_rect.center();

        // Replaced by another toast.
        let mut d = drawer_app(true, true);
        let due = arm(&mut d);
        d.app.toast = Some(Toast::new("Syncing…", None, Instant::now()));
        d.app.frame();
        assert_eq!(d.app.screenshot_due, Some(due));
        d.app.on_tick(due);
        assert!(d.app.screenshot_pending, "the replacement didn't cancel it");

        // A capture with another toast up leaves that toast up.
        let mut d = drawer_app(true, true);
        arm(&mut d);
        let other = Toast::new("Synced", None, Instant::now());
        let other_until = other.until;
        d.app.toast = Some(other);
        d.app.screenshot();
        assert!(d.app.screenshot_due.is_none() && d.app.screenshot_pending);
        assert_eq!(d.app.toast.as_ref().map(|t| t.until), Some(other_until), "the replacement stays up");

        // The exit prompt clears the message.
        let mut d = drawer_app(true, true);
        let due = arm(&mut d);
        d.app.show_exit_prompt(false);
        assert!(d.app.toast.is_none());
        // The timer remains, so the loop must still wake for it.
        assert_eq!(d.app.deadline(), Some(due));
        d.app.on_tick(due);
        assert!(d.app.screenshot_pending);

        // Tapping another toast leaves it armed.
        let mut d = drawer_app(true, true);
        let due = arm(&mut d);
        d.app.toast = Some(Toast::new("Synced", None, Instant::now()));
        d.app.frame();
        let p = toast_centre(&d);
        tap(&mut d.app, p);
        assert!(d.app.toast.is_none(), "the tap dismissed it");
        assert_eq!(d.app.screenshot_due, Some(due));
        d.app.on_tick(due);
        assert!(d.app.screenshot_pending);

        // A press on the message cancels it even when a finish replaces the
        // pill before the lift.
        let mut d = drawer_app(true, true);
        let due = arm(&mut d);
        let p = toast_centre(&d);
        d.app.on_gesture(crate::ui::gesture::Gesture::Down(p));
        d.app.toast = Some(Toast::new("Synced", None, Instant::now()));
        d.app.on_gesture(crate::ui::gesture::Gesture::Tap(p));
        assert!(d.app.screenshot_due.is_none());
        d.app.on_tick(due);
        assert!(!d.app.screenshot_pending);

        // Tapping its own toast cancels it.
        let mut d = drawer_app(true, true);
        let due = arm(&mut d);
        let p = toast_centre(&d);
        tap(&mut d.app, p);
        assert!(d.app.toast.is_none() && d.app.screenshot_due.is_none());
        d.app.on_tick(due + Duration::from_secs(10));
        d.app.answer_frame();
        assert!(!d.app.screenshot_pending && d.app.screenshot.is_none());
        assert_eq!(d.app.deadline(), None);
        // Drain the net probe so `busy()` shows only the countdown.
        settle(&mut d.app);
        assert!(!d.app.busy(), "a cancelled countdown doesn't hold a headless run");
    }

    #[test]
    fn a_tap_while_armed_starts_the_countdown_again_and_sleep_ends_it() {
        let mut d = drawer_app(true, true);
        let p = open_for_screenshot(&mut d);
        tap(&mut d.app, p);
        let first = d.app.screenshot_due.unwrap();
        std::thread::sleep(Duration::from_millis(5));
        let p = open_for_screenshot(&mut d);
        tap(&mut d.app, p);
        let second = d.app.screenshot_due.unwrap();
        assert!(second > first, "re-armed, not stacked");
        assert_eq!(d.app.toast.as_ref().unwrap().until, Some(second));
        d.app.on_sleep();
        assert!(d.app.screenshot_due.is_none(), "sleep ends the countdown");
        assert!(d.app.toast.is_none(), "and takes the message down");
        // Wake first: only then do `deadline()` and `on_tick` use the timer.
        d.app.on_wake();
        d.app.on_tick(second + Duration::from_secs(10));
        d.app.frame();
        assert!(!d.app.screenshot_pending && d.app.screenshot.is_none(), "nothing fires into the wake frame");
    }

    #[test]
    fn dark_mode_wait_freezes_canvas_and_commits_on_reply_timeout_sleep_or_relayout() {
        use top_drawer::Tile;
        struct WaitingScreen {
            waiting: Rc<Cell<bool>>,
            calls: Rc<std::cell::RefCell<Vec<bool>>>,
        }
        impl Screen for WaitingScreen {
            fn draw(&mut self, cx: &mut DrawCx) {
                cx.canvas.fill(0xcc);
            }
            fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
                Action::None
            }
            fn allows_top_drawer(&self) -> bool {
                true
            }
            fn set_dark(&mut self, dark: bool, _: &mut EventCx) {
                self.calls.borrow_mut().push(dark);
            }
            fn waiting_for_dark(&self) -> bool {
                self.waiting.get()
            }
        }
        let info =
            DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
        let waiting = Rc::new(Cell::new(true));
        let calls = Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut app = App::new(
            &info,
            Theme::for_dpi(150),
            Box::new(WaitingScreen { waiting: waiting.clone(), calls: calls.clone() }),
        );
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().to_path_buf());
        let ops = Arc::new(top_drawer::tests::FakeNet::new(false, false));
        app.set_services(Services {
            store: store.clone(),
            waker: Waker::new(|| {}),
            net: ops.clone(),
            wifi: ops.keeper(),
        });
        app.frame();
        let light_pixels = app.canvas.raw().to_vec();

        // 1. Reply arriving within 500 ms commits cleanly.
        swipe(&mut app, Point::new(300, 5), Point::new(300, 500));
        settle(&mut app);
        let p = tile(&app, Tile::DarkMode);
        tap(&mut app, p);
        assert_eq!(*calls.borrow(), [true]);
        assert!(app.busy() && app.deadline().is_some());
        assert!(!app.canvas.is_dark(), "canvas stays light while waiting");
        assert!(app.frame().is_empty(), "closing the drawer must not draw a light frame during the wait");
        assert_eq!(app.canvas.raw(), light_pixels.as_slice(), "canvas pixels stay untouched during wait");
        waiting.set(false);
        app.on_background();
        assert!(app.canvas.is_dark() && !app.busy());
        assert_eq!(app.frame(), vec![Update { rect: Rect::new(0, 0, 600, 800), mode: RefreshMode::Full }]);

        // 2. Timeout (500 ms) commits canvas.dark even while screen still waits.
        waiting.set(true);
        swipe(&mut app, Point::new(300, 5), Point::new(300, 500));
        let p = tile(&app, Tile::DarkMode);
        tap(&mut app, p);
        let due = app.dark_pending.expect("wait started").1;
        assert!(app.canvas.is_dark()); // still dark while switching back to light
        app.on_tick(due);
        assert!(app.dark_pending.is_none() && !app.canvas.is_dark());
        assert_eq!(app.frame(), vec![Update { rect: Rect::new(0, 0, 600, 800), mode: RefreshMode::Full }]);

        // 3. Sleep mid-wait cancels wait and commits canvas.dark immediately.
        swipe(&mut app, Point::new(300, 5), Point::new(300, 500));
        let p = tile(&app, Tile::DarkMode);
        tap(&mut app, p);
        assert!(app.dark_pending.is_some());
        app.on_sleep();
        assert!(app.dark_pending.is_none() && app.canvas.is_dark());
        app.on_wake();

        // 4. Orientation preparation mid-wait cancels wait and commits canvas.dark immediately.
        swipe(&mut app, Point::new(300, 5), Point::new(300, 500));
        let p = tile(&app, Tile::DarkMode);
        tap(&mut app, p);
        assert!(app.dark_pending.is_some());
        app.orientation_request = Some(Orientation::Landscape);
        assert_eq!(app.prepare_orientation(), Some((Orientation::Landscape, RelayoutState::default())));
        assert!(app.dark_pending.is_none() && !app.canvas.is_dark());
    }

    #[test]
    fn dark_mode_broadcasts_across_stack_without_waiting_on_buried_screens() {
        use top_drawer::Tile;
        struct Stacked {
            calls: Rc<std::cell::RefCell<Vec<bool>>>,
            waiting: bool,
            allows: bool,
        }
        impl Screen for Stacked {
            fn draw(&mut self, _: &mut DrawCx) {}
            fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
                Action::None
            }
            fn allows_top_drawer(&self) -> bool {
                self.allows
            }
            fn set_dark(&mut self, dark: bool, _: &mut EventCx) {
                self.calls.borrow_mut().push(dark);
            }
            fn waiting_for_dark(&self) -> bool {
                self.waiting
            }
        }
        let info =
            DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
        let buried = Rc::new(std::cell::RefCell::new(Vec::new()));
        let top = Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut app = App::new(
            &info,
            Theme::for_dpi(150),
            Box::new(Stacked { calls: buried.clone(), waiting: true, allows: false }),
        );
        app.push_screen(Box::new(Stacked { calls: top.clone(), waiting: false, allows: true }));
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().to_path_buf());
        let ops = Arc::new(top_drawer::tests::FakeNet::new(false, false));
        app.set_services(Services { store, waker: Waker::new(|| {}), net: ops.clone(), wifi: ops.keeper() });
        app.frame();
        swipe(&mut app, Point::new(300, 5), Point::new(300, 500));
        let p = tile(&app, Tile::DarkMode);
        tap(&mut app, p);
        assert_eq!(*buried.borrow(), [true], "buried screen receives set_dark");
        assert_eq!(*top.borrow(), [true]);
        assert!(app.dark_pending.is_none() && app.canvas.is_dark(), "does not wait on buried screen");
    }

    #[test]
    fn a_battery_change_redraws_only_a_screen_or_drawer_that_shows_it() {
        /// Like the Reader with no overlay: its bars keep their reading.
        struct Bare;
        impl Screen for Bare {
            fn draw(&mut self, _: &mut DrawCx) {}
            fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
                Action::None
            }
            fn allows_top_drawer(&self) -> bool {
                true
            }
            fn shows_live_battery(&self) -> bool {
                false
            }
        }
        let battery = |percent| Some(crate::platform::Battery { percent, charging: false });
        // The Library header and the other screens show it by default.
        let mut d = drawer_app(true, true);
        d.app.set_battery(battery(80));
        assert!(d.app.needs_redraw);
        d.app.frame();
        d.app.set_battery(battery(80));
        assert!(!d.app.needs_redraw, "an unchanged reading");
        d.app.push_screen(Box::new(Bare));
        d.app.frame();
        d.app.set_battery(battery(79));
        assert!(!d.app.needs_redraw);
        assert_eq!(d.app.battery, battery(79), "kept for the next frame");
        swipe(&mut d.app, Point::new(300, 5), Point::new(300, 500));
        assert!(d.app.drawer.is_some());
        d.app.frame();
        d.app.set_battery(battery(78));
        assert!(d.app.needs_redraw, "the Top Drawer shows it");
    }

    #[test]
    fn drawer_ignores_noop_gestures_but_keeps_press_and_cancel_feedback() {
        use top_drawer::Tile;
        let mut d = drawer_app(true, true);
        tap(&mut d.app, Point::new(300, 600));
        d.app.frame();
        // Down outside the drawer changes nothing visually.
        d.app.on_gesture(Gesture::Down(Point::new(300, 780)));
        assert!(!d.app.needs_redraw);
        assert!(d.app.frame().is_empty());
        // Down on a tile marks only that at once; Cancel clears it.
        let (p, area) = (tile(&d.app, Tile::Refresh), d.app.drawer.as_ref().unwrap().tile(Tile::Refresh).rect());
        d.app.on_gesture(Gesture::Down(p));
        assert_eq!(d.app.frame(), [Update { rect: area, mode: RefreshMode::Fast }]);
        d.app.on_gesture(Gesture::Cancel(p));
        assert!(d.app.frame().iter().any(|u| u.mode == RefreshMode::Tidy && u.rect.contains_rect(&area)));
    }

    /// With Settings open, a tile goes to its page there: no second Settings
    /// comes on top of the first.
    #[test]
    fn tiles_go_to_their_page_in_the_settings_already_open() {
        use crate::screens::settings::PageId;
        use top_drawer::Tile;
        let mut d = drawer_app(true, false);
        d.store
            .update_settings(|s| {
                s.drawer_tiles = vec![Tile::Settings, Tile::Transfer, Tile::Calibre, Tile::Wifi, Tile::DarkMode]
            })
            .unwrap();
        let open = |d: &mut DrawerApp, kind, hold: bool| {
            // From beside an open panel.
            swipe(&mut d.app, Point::new(20, 100), Point::new(20, 500));
            let at = tile(&d.app, kind);
            d.app.on_gesture(Gesture::Down(at));
            d.app.on_gesture(if hold { Gesture::LongPress(at) } else { Gesture::Tap(at) });
            if hold {
                d.app.on_gesture(Gesture::End(at));
            }
            assert!(d.app.drawer.is_none(), "{kind:?}");
            settle(&mut d.app);
            d.app.answer_frame();
            (d.app.stack.len(), d.app.stack.last().unwrap().name())
        };
        assert_eq!(open(&mut d, Tile::Settings, false), (2, PageId::Reading.log_name()));
        assert_eq!(open(&mut d, Tile::Wifi, true), (2, PageId::Wifi.log_name()));
        assert_eq!(open(&mut d, Tile::Wifi, true), (2, PageId::Wifi.log_name()), "still open");
        assert_eq!(open(&mut d, Tile::DarkMode, true), (2, PageId::DarkMode.log_name()));
        assert_eq!(open(&mut d, Tile::Settings, false), (2, PageId::Screen.log_name()));
        assert_eq!(open(&mut d, Tile::Calibre, true), (2, PageId::Calibre.log_name()));
        assert_eq!(open(&mut d, Tile::Transfer, false), (2, PageId::Transfer.log_name()));
        // Close leaves them all at once.
        d.app.apply(Action::Pop);
        assert_eq!(d.app.stack.len(), 1);
    }

    #[test]
    fn open_settings_covers_underneath_and_marks_redraw() {
        struct Covered(Rc<Cell<bool>>);
        impl Screen for Covered {
            fn draw(&mut self, cx: &mut DrawCx) {
                cx.canvas.fill(0xff);
            }
            fn on_gesture(&mut self, g: Gesture, _: &mut EventCx) -> Action {
                if matches!(g, Gesture::Tap(_)) { Action::OpenSettings(None) } else { Action::None }
            }
            fn set_covered(&mut self, covered: bool) {
                self.0.set(covered);
            }
        }
        let covered = Rc::new(Cell::new(false));
        let mut d = drawer_app(true, false);
        d.app.push_screen(Box::new(Covered(covered.clone())));
        d.app.frame();
        assert!(!d.app.needs_redraw && !covered.get());
        d.app.on_gesture(Gesture::Tap(Point::new(300, 400)));
        assert!(covered.get(), "opening Settings covers the screen underneath");
        assert!(d.app.needs_redraw, "opening Settings schedules a redraw");
        assert_eq!(d.app.stack.len(), 3);
    }
}
