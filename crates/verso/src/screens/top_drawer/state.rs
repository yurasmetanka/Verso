//! The open drawer's state: building it, and what changes it apart from
//! touches (settings, the light, the network and the clock).

use super::*;

impl TopDrawer {
    /// The drawer on `side` of `screen`, without a light until `set_light`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        t: &Theme,
        screen: Rect,
        side: Side,
        orientation: Orientation,
        dark: bool,
        net: NetState,
        tiles: Vec<Tile>,
        twelve_hours: bool,
        now: Instant,
        l10n: L10n,
    ) -> Self {
        let mut status = StatusBar::default();
        status.place(screen, t);
        let mut drawer = Self {
            screen,
            side,
            orientation,
            dark,
            status,
            twelve_hours,
            clock_due: now,
            panel: SidePanel::new(side, From::Top, 0, 0, screen, t),
            light: LightColumns::new(l10n),
            light_placed: false,
            chosen: tiles,
            tiles: Vec::new(),
            rotation: None,
            auto_rotate: None,
            page_animation: None,
            swap_page_buttons: None,
            tap_turns: true,
            swipe_flashes: None,
            deep_blacks: None,
            sync: false,
            update_ready: false,
            net,
            outside: false,
            settle: Settle::default(),
            l10n,
            press_net: None,
            ssh_recheck: SshRecheck::new(now),
        };
        drawer.read_clock(now);
        drawer.place(t);
        drawer
    }

    /// On devices with a motion sensor: auto-rotate's mode.
    pub fn with_auto_rotate(mut self, t: &Theme, auto_rotate: Option<AutoRotate>) -> Self {
        self.auto_rotate = auto_rotate;
        self.place(t);
        self
    }

    /// Where the display can: whether the page turn animation is on.
    pub fn with_page_animation(mut self, t: &Theme, page_animation: Option<bool>) -> Self {
        self.page_animation = page_animation;
        self.place(t);
        self
    }

    /// Puts the tile back after a failed save.
    pub fn set_page_animation(&mut self, on: bool) {
        self.page_animation = self.page_animation.map(|_| on);
        self.mark_states();
    }

    /// With page buttons: whether they are swapped.
    pub fn with_swap_page_buttons(mut self, t: &Theme, swapped: Option<bool>) -> Self {
        self.swap_page_buttons = swapped;
        self.place(t);
        self
    }

    /// Whether taps on the page of a book do something.
    pub fn with_tap_turns(mut self, on: bool) -> Self {
        self.set_tap_turns(on);
        self
    }

    /// Puts the tile back after a failed save.
    pub fn set_tap_turns(&mut self, on: bool) {
        self.tap_turns = on;
        self.mark_states();
    }

    /// Where the display can animate: whether full refreshes swipe too.
    pub fn with_swipe_flashes(mut self, t: &Theme, swipe_flashes: Option<bool>) -> Self {
        self.swipe_flashes = swipe_flashes;
        self.place(t);
        self
    }

    /// Puts the tile back after a failed save.
    pub fn set_swipe_flashes(&mut self, on: bool) {
        self.swipe_flashes = self.swipe_flashes.map(|_| on);
        self.mark_states();
    }

    /// On a black and white screen: whether deeper blacks are on.
    pub fn with_deep_blacks(mut self, t: &Theme, deep_blacks: Option<bool>) -> Self {
        self.deep_blacks = deep_blacks;
        self.place(t);
        self
    }

    /// Puts the tile back after a failed save.
    pub fn set_deep_blacks(&mut self, on: bool) {
        self.deep_blacks = self.deep_blacks.map(|_| on);
        self.mark_states();
    }

    /// Shows the Sync tile: progress sync isn't Off.
    pub fn with_sync(mut self, t: &Theme, sync: bool) -> Self {
        self.sync = sync;
        self.place(t);
        self
    }

    /// A dot on Settings: an update waits there.
    pub fn with_update(mut self, ready: bool) -> Self {
        self.update_ready = ready;
        self.mark_states();
        self
    }

    /// Puts the tile back after a failed save.
    pub fn set_swap_page_buttons(&mut self, on: bool) {
        self.swap_page_buttons = self.swap_page_buttons.map(|_| on);
        self.mark_states();
    }

    /// Puts the choice back after a failed save.
    pub fn set_auto_rotate(&mut self, mode: AutoRotate) {
        self.auto_rotate = self.auto_rotate.map(|_| mode);
        self.mark_states();
    }

    /// Takes in the light as the app has it now. The first reading, or one
    /// that shows a device has no warmth, moves the tiles.
    pub fn set_light(&mut self, state: Option<LightState>, t: &Theme) {
        if self.light.set(state) {
            self.place(t);
        }
    }

    /// What the drawer covers under the status bar: its panel and the curve
    /// beside it.
    pub fn rect(&self) -> Rect {
        self.panel.covers()
    }

    pub fn net(&self) -> &NetState {
        &self.net
    }

    /// Snapshot of visible control state that `on_gesture` can change without
    /// emitting an event: the pressed tile, `+`, `−` or Auto, and the
    /// rotation panel (open, its way back, a side or a mode pressed).
    #[allow(clippy::type_complexity)]
    pub(crate) fn visual_state(
        &self,
    ) -> (Option<usize>, [Option<LevelEvent>; 2], Option<(bool, Option<usize>, Option<usize>)>) {
        let tile = self.tiles.iter().position(|(_, tile)| tile.is_pressed());
        let rotation = self.rotation.as_ref().map(|r| {
            let mode = r.modes.iter().position(|(_, tile)| tile.is_pressed());
            (r.back.is_pressed(), r.sides.iter().position(|(_, tile)| tile.is_pressed()), mode)
        });
        (tile, self.light.pressed(), rotation)
    }

    /// The saved tiles in their order, without those the device can't use
    /// (Bluetooth until a reading finds it), as `shown_tiles`.
    pub fn tile_kinds(&self) -> Vec<Tile> {
        let support = TileSupport {
            bluetooth: self.net.bluetooth.is_some(),
            page_animation: self.page_animation.is_some(),
            swipe_flashes: self.swipe_flashes.is_some(),
            page_buttons: self.swap_page_buttons.is_some(),
            deep_blacks: self.deep_blacks.is_some(),
            sync: self.sync,
        };
        shown_tiles(&self.chosen, support)
    }

    /// New Wi-Fi/SSH state from the worker.
    pub fn set_net(&mut self, t: &Theme, net: NetState, now: Instant) {
        let finished = net.finished != self.net.finished;
        let before = self.tile_kinds();
        self.net = net;
        if self.tile_kinds() != before {
            self.place(t);
        }
        self.mark_states();
        if finished {
            // A switch just finished: Wi-Fi may still be connecting.
            self.ssh_recheck.reset(now);
        }
    }

    fn read_clock(&mut self, now: Instant) {
        self.status.time = nav::clock_in(self.twelve_hours, self.l10n);
        self.clock_due = nav::next_minute(now);
    }

    /// The next minute (for the clock), the next step of a held `+` or `−`,
    /// or the next SSH re-read.
    pub fn deadline(&self) -> Instant {
        let due = [self.light.deadline(), self.ssh_recheck.due(&self.net)];
        due.into_iter().flatten().fold(self.clock_due, Instant::min)
    }

    /// Updates the clock and re-reads an incomplete SSH status when due.
    /// True if anything visible changed; the event is a held button's.
    pub fn on_tick(&mut self, now: Instant, worker: &DrawerWorker) -> (bool, Option<DrawerEvent>) {
        let mut changed = false;
        if now >= self.clock_due {
            let before = self.status.time.clone();
            self.read_clock(now);
            changed |= self.status.time != before;
        }
        if self.ssh_recheck.take_due(now, &self.net) {
            // Its name goes to the settings, and the SSH tile may change.
            let ssh = worker.read_ssh();
            if ssh != self.net.ssh {
                self.net.ssh = ssh;
                self.mark_states();
                changed = true;
            }
        }
        (changed, self.light.on_tick(now).map(input::light_event))
    }
}

impl TopDrawer {
    /// The side it opened on.
    pub fn side(&self) -> Side {
        self.side
    }
}

/// What the tests look at.
#[cfg(test)]
impl TopDrawer {
    /// The panel without the curve beside it.
    pub fn panel(&self) -> Rect {
        self.panel.rect()
    }

    pub fn status_rect(&self) -> Rect {
        self.status.rect()
    }

    pub fn tile(&self, kind: Tile) -> &TileButton {
        &self.tiles.iter().find(|(k, _)| *k == kind).expect("tile shown").1
    }

    /// The light's and the warmth's column, where the panel has them.
    pub fn columns(&self) -> [Option<&LevelColumn>; 2] {
        if self.light_placed { self.light.columns() } else { [None, None] }
    }

    /// As if the swipe that opened it was long ago.
    pub fn settle(&mut self) {
        self.settle = Settle::default();
    }

    /// The tile that puts this side up, while the rotation panel is open.
    pub fn rotation_side(&self, side: Orientation) -> Option<Rect> {
        self.rotation.as_ref()?.sides.iter().find(|(s, _)| *s == side).map(|(_, tile)| tile.rect())
    }

    pub fn rotation_back(&self) -> Option<Rect> {
        self.rotation.as_ref().map(|r| r.back.rect())
    }

    /// The Auto-rotate mode's tile, while the rotation panel is open.
    pub fn auto_rotate_choice(&self, mode: AutoRotate) -> Option<Rect> {
        self.rotation.as_ref()?.modes.iter().find(|(m, _)| *m == mode).map(|(_, tile)| tile.rect())
    }
}
