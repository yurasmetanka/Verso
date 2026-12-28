//! Touches on the drawer, and the [`DrawerEvent`]s they ask for.

use super::*;
use crate::screens::settings::PageId;

impl TopDrawer {
    /// The swipe that opened it was at `now`: touches count a moment later.
    pub fn opened_by_swipe(&mut self, now: Instant) {
        self.settle = Settle::from(now);
    }

    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme, now: Instant) -> Option<DrawerEvent> {
        if self.settle.ignores(g, now) {
            return None;
        }
        if let Gesture::Down(p) = *g {
            // The status bar is the drawer's too, and nothing on it acts.
            self.outside = !self.panel.contains(p) && !self.status.rect().contains(p);
            self.press_net = Some(self.net.clone());
        }
        if matches!(g, Gesture::Swipe { dir: Direction::Up, .. }) || self.outside && matches!(g, Gesture::Tap(_)) {
            return Some(DrawerEvent::Close);
        }
        if self.outside {
            return None;
        }
        if self.light_placed
            && let Some(event) = self.light.on_gesture(g)
        {
            return Some(light_event(event));
        }
        if self.rotation.is_some() {
            return self.rotation_gesture(g, t);
        }
        // A long press opens the tile's page while the finger is still down,
        // as the library's long-press menu does; the Moves and lift that
        // follow reach that page, whose widgets saw no Down. Not through
        // `activate`: it would open the rotation panel for Orientation. A
        // tile that is switching takes no taps but still has its page.
        if let Gesture::LongPress(p) = g {
            let held = self.tiles.iter_mut().find(|(_, tile)| tile.rect().contains(*p));
            let (kind, tile) = held?;
            // Holding it on does nothing more.
            tile.on_gesture(&Gesture::Cancel(*p));
            return kind.settings_page().map(DrawerEvent::OpenSettings);
        }
        let mut tapped = None;
        for (kind, tile) in &mut self.tiles {
            if tile.on_gesture(g) == Some(PressEvent::Tap) {
                tapped = Some(*kind);
            }
        }
        let event = self.activate(tapped?, t);
        self.mark_states();
        event
    }

    fn rotation_gesture(&mut self, g: &Gesture, t: &Theme) -> Option<DrawerEvent> {
        let rotation = self.rotation.as_mut()?;
        let taps = |event| matches!(event, Some(PressEvent::Tap | PressEvent::LongPressEnd));
        if taps(rotation.back.on_gesture(g)) {
            self.rotation = None;
            self.place(t);
            return None;
        }
        let mut chosen = None;
        for (mode, tile) in &mut rotation.modes {
            if taps(tile.on_gesture(g)) {
                chosen = Some(*mode);
            }
        }
        if let Some(mode) = chosen {
            self.auto_rotate = Some(mode);
            self.mark_states();
            return Some(DrawerEvent::AutoRotate(mode));
        }
        let mut side = None;
        for (orientation, tile) in &mut rotation.sides {
            if taps(tile.on_gesture(g)) {
                side = Some(*orientation);
            }
        }
        side.map(DrawerEvent::Orientation)
    }

    fn activate(&mut self, tile: Tile, t: &Theme) -> Option<DrawerEvent> {
        let net = &self.press_net.take().unwrap_or_else(|| self.net.clone());
        match tile {
            Tile::Wifi if net.wifi_pending.is_some() => None,
            Tile::Wifi => match net.wifi {
                // In Automatic mode this takes the manual hold or drops it, and
                // Wi-Fi stays on after that only while something needs it.
                Some(on) => Some(DrawerEvent::Wifi(!on)),
                None if net.probing => None,
                None => Some(DrawerEvent::Probe),
            },
            Tile::Bluetooth => match net.bluetooth_pending {
                Some(true) => None,
                Some(false) => Some(DrawerEvent::Bluetooth(true)),
                None => net.bluetooth.map(|on| DrawerEvent::Bluetooth(!on)),
            },
            Tile::Ssh if net.ssh_pending.is_some() => None,
            Tile::Ssh if !net.ssh.running && net.ssh.unavailable.is_some() => None,
            Tile::Ssh => Some(DrawerEvent::Ssh(!net.ssh.running)),
            Tile::DarkMode => Some(DrawerEvent::DarkMode(!self.dark)),
            Tile::Orientation => {
                self.rotation = Some(RotationPanel::new(self.auto_rotate.is_some(), self.l10n));
                self.place(t);
                None
            }
            Tile::Refresh => Some(DrawerEvent::Refresh),
            Tile::Transfer => Some(DrawerEvent::Transfer),
            Tile::Calibre => Some(DrawerEvent::Calibre),
            Tile::Settings => Some(DrawerEvent::Settings),
            Tile::Sleep => Some(DrawerEvent::Sleep),
            Tile::Exit => Some(DrawerEvent::Exit),
            Tile::Report => Some(DrawerEvent::Report),
            Tile::About => Some(DrawerEvent::OpenSettings(PageId::About)),
            Tile::PageAnimation => {
                let on = !self.page_animation?;
                self.page_animation = Some(on);
                Some(DrawerEvent::PageAnimation(on))
            }
            Tile::SwapPageButtons => {
                let on = !self.swap_page_buttons?;
                self.swap_page_buttons = Some(on);
                Some(DrawerEvent::SwapPageButtons(on))
            }
            Tile::TapTurns => {
                self.tap_turns = !self.tap_turns;
                Some(DrawerEvent::TapTurns(self.tap_turns))
            }
            Tile::SwipeFlashes => {
                let on = !self.swipe_flashes?;
                self.swipe_flashes = Some(on);
                Some(DrawerEvent::SwipeFlashes(on))
            }
            Tile::DeepBlacks => {
                let on = !self.deep_blacks?;
                self.deep_blacks = Some(on);
                Some(DrawerEvent::DeepBlacks(on))
            }
            Tile::Sync => Some(DrawerEvent::Sync),
            Tile::Screenshot => Some(DrawerEvent::Screenshot),
        }
    }
}

pub(super) fn light_event(event: LightEvent) -> DrawerEvent {
    match event {
        LightEvent::Step(step) => DrawerEvent::Light(step),
        LightEvent::Auto(on) => DrawerEvent::AutoBrightness(on),
    }
}
