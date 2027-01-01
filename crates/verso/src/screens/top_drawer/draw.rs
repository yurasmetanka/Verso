//! Drawing the drawer, and how each tile looks.

use super::*;

impl TopDrawer {
    /// How a tile looks: whether what it switches is on.
    pub fn tile_state(&self, tile: Tile) -> TileState {
        let switch = |on: bool| if on { TileState::On } else { TileState::Off };
        match tile {
            Tile::Wifi => match (self.net.wifi_pending, self.net.wifi) {
                (Some(_), _) => TileState::Pending,
                (None, Some(on)) => switch(on),
                // Not read yet, or it couldn't be.
                (None, None) => TileState::Unknown,
            },
            Tile::Bluetooth => match (self.net.bluetooth_pending, self.net.bluetooth) {
                (Some(true), _) => TileState::Pending,
                // Turning off shows as off at once: the firmware can take
                // 20 s over it, and a failure turns the tile back on.
                (pending, now) => switch(pending.or(now) == Some(true)),
            },
            Tile::Ssh => match self.net.ssh_pending {
                Some(_) => TileState::Pending,
                None if self.net.ssh.running => TileState::On,
                None if self.net.ssh.unavailable.is_some() => TileState::Unknown,
                None => TileState::Off,
            },
            Tile::DarkMode => switch(self.dark),
            // On while the screen turns by itself.
            Tile::Orientation => switch(self.auto_rotate.is_some_and(AutoRotate::is_on)),
            Tile::PageAnimation => switch(self.page_animation == Some(true)),
            Tile::SwapPageButtons => switch(self.swap_page_buttons == Some(true)),
            Tile::TapTurns => switch(self.tap_turns),
            Tile::SwipeFlashes => switch(self.swipe_flashes == Some(true)),
            Tile::DeepBlacks => switch(self.deep_blacks == Some(true)),
            Tile::Refresh
            | Tile::Transfer
            | Tile::Calibre
            | Tile::Settings
            | Tile::Sleep
            | Tile::Exit
            | Tile::Report
            | Tile::About
            | Tile::Sync
            | Tile::Screenshot => TileState::Off,
        }
    }

    /// Takes the states into the placed tiles.
    pub(super) fn mark_states(&mut self) {
        let states: Vec<TileState> = self.tiles.iter().map(|(kind, _)| self.tile_state(*kind)).collect();
        for ((kind, tile), state) in self.tiles.iter_mut().zip(states) {
            tile.on = state == TileState::On;
            tile.waiting = state == TileState::Pending;
            (tile.dimmed, tile.says_why) = (state == TileState::Unknown, true);
            tile.dot = *kind == Tile::Settings && self.update_ready;
        }
        if let Some(rotation) = &mut self.rotation {
            // While it turns by itself, no side is chosen.
            let turns_itself = self.auto_rotate.is_some_and(AutoRotate::is_on);
            for (side, tile) in &mut rotation.sides {
                tile.on = *side == self.orientation && !turns_itself;
            }
            for (mode, tile) in &mut rotation.modes {
                tile.on = self.auto_rotate == Some(*mode);
            }
        }
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        self.set_light(cx.light, cx.theme);
        self.status.draw(cx, self.twelve_hours);
        self.panel.draw(cx);
        self.tiles.iter().for_each(|(_, tile)| tile.draw(cx));
        if let Some(rotation) = &self.rotation {
            rotation.draw(cx);
        }
        if self.light_placed {
            self.light.draw(cx);
        }
    }
}

impl RotationPanel {
    fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.back.draw(cx);
        self.sides.iter().for_each(|(_, tile)| tile.draw(cx));
        let device = crate::platform::device_name();
        let note = cx.l10n.fmt("rotation-left-up-note", &[("device", device.into())]);
        cx.lines(&note, t.text.detail, INK_SOFT, self.note);
        if !self.modes.is_empty() {
            cx.label(&cx.l10n.t("rotation-auto-rotate"), t.text.status, INK, self.modes_label, HAlign::Left);
        }
        self.modes.iter().for_each(|(_, tile)| tile.draw(cx));
    }
}
