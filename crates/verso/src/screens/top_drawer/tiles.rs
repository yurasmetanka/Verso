//! The tiles: their names, pictures, and which of the saved ones a device
//! shows.

use std::borrow::Cow;

use crate::i18n::L10n;
use crate::screens::settings::PageId;

use super::*;

impl TileSupport {
    /// Whether this device shows `tile`.
    pub fn has(self, tile: Tile) -> bool {
        match tile {
            Tile::Bluetooth => self.bluetooth,
            Tile::PageAnimation => self.page_animation,
            Tile::SwipeFlashes => self.swipe_flashes,
            Tile::SwapPageButtons => self.page_buttons,
            Tile::DeepBlacks => self.deep_blacks,
            Tile::Sync => self.sync,
            _ => true,
        }
    }
}

/// The saved tiles (`Settings::drawer_tiles`) the drawer shows, in order:
/// those the device can't show left out. A saved list can hold more than
/// fit when it has tiles only some Kindles show (`store::fix_drawer_tiles`):
/// the last ones before Settings give way.
pub fn shown_tiles(saved: &[Tile], support: TileSupport) -> Vec<Tile> {
    let mut shown: Vec<Tile> = saved.iter().copied().filter(|&k| support.has(k)).collect();
    if shown.len() > MAX_DRAWER_TILES {
        shown.drain(MAX_DRAWER_TILES - 1..shown.len() - 1);
    }
    shown
}

impl Tile {
    /// Every tile, in the order the Top Drawer editor lists those not shown.
    pub const ALL: [Tile; 20] = [
        Tile::Wifi,
        Tile::Bluetooth,
        Tile::Ssh,
        Tile::DarkMode,
        Tile::Orientation,
        Tile::Refresh,
        Tile::TapTurns,
        Tile::PageAnimation,
        Tile::SwapPageButtons,
        Tile::SwipeFlashes,
        Tile::DeepBlacks,
        Tile::Sync,
        Tile::Screenshot,
        Tile::Transfer,
        Tile::Calibre,
        Tile::Sleep,
        Tile::Exit,
        Tile::Report,
        Tile::About,
        Tile::Settings,
    ];

    /// Its localized name in the Top Drawer editor.
    pub fn label(self, l10n: L10n) -> Cow<'static, str> {
        match self {
            Tile::Wifi => "Wi-Fi".into(),
            Tile::Bluetooth => "Bluetooth".into(),
            Tile::Ssh => "SSH".into(),
            Tile::DarkMode => l10n.t("tile-dark-mode"),
            Tile::Orientation => l10n.t("tile-orientation"),
            Tile::Refresh => l10n.t("tile-refresh"),
            Tile::Transfer => l10n.t("tile-transfer"),
            Tile::Calibre => l10n.t("tile-calibre"),
            Tile::Settings => l10n.t("tile-settings"),
            Tile::Sleep => l10n.t("tile-sleep"),
            Tile::Exit => l10n.t("tile-exit"),
            Tile::Report => l10n.t("tile-report"),
            Tile::PageAnimation => l10n.t("tile-page-animation"),
            Tile::SwapPageButtons => l10n.t("tile-swap-page-buttons"),
            // As their switches in Settings.
            Tile::TapTurns => l10n.t("zones-tap-turns"),
            Tile::SwipeFlashes => l10n.t("refresh-swipe-flashes"),
            Tile::DeepBlacks => l10n.t("interface-deep-blacks"),
            Tile::Sync => l10n.t("tile-sync"),
            Tile::Screenshot => l10n.t("tile-screenshot"),
            Tile::About => l10n.t("tile-about"),
        }
    }

    /// Its name in the drawer, short enough for a tile.
    pub fn short_label(self, l10n: L10n) -> Cow<'static, str> {
        match self {
            Tile::DarkMode => l10n.t("drawer-tile-dark"),
            Tile::Orientation => l10n.t("drawer-tile-rotate"),
            Tile::Transfer => l10n.t("tile-transfer-short"),
            Tile::PageAnimation => l10n.t("drawer-tile-animation"),
            Tile::SwapPageButtons => l10n.t("drawer-tile-swap-keys"),
            Tile::TapTurns => l10n.t("drawer-tile-tap-turns"),
            Tile::SwipeFlashes => l10n.t("drawer-tile-swipe-flashes"),
            Tile::DeepBlacks => l10n.t("drawer-tile-deep-blacks"),
            Tile::Sync => l10n.t("drawer-tile-sync"),
            _ => self.label(l10n),
        }
    }

    /// The settings page a long press opens, if it has one of its own.
    pub fn settings_page(self) -> Option<PageId> {
        match self {
            // Wi-Fi & transfer holds the SSH and transfer rows.
            Tile::Wifi | Tile::Ssh | Tile::Transfer => Some(PageId::Wifi),
            Tile::Calibre => Some(PageId::Calibre),
            Tile::DarkMode => Some(PageId::DarkMode),
            // Auto-rotate and Page turn animation rows.
            Tile::Orientation | Tile::PageAnimation => Some(PageId::Display),
            Tile::Refresh | Tile::SwipeFlashes => Some(PageId::Refresh),
            Tile::DeepBlacks => Some(PageId::Interface),
            Tile::Sleep => Some(PageId::SleepScreen),
            Tile::SwapPageButtons => Some(PageId::Reading),
            Tile::TapTurns => Some(PageId::TapZones),
            Tile::Sync => Some(PageId::ProgressSync),
            // Bluetooth pairs in Amazon's Settings, which Verso doesn't open.
            Tile::Bluetooth | Tile::Screenshot | Tile::Report | Tile::About | Tile::Exit | Tile::Settings => None,
        }
    }

    /// Its picture.
    pub fn icon(self) -> Icon {
        match self {
            Tile::Wifi => Icon::Wifi,
            Tile::Bluetooth => Icon::Bluetooth,
            Tile::Ssh => Icon::Terminal,
            Tile::DarkMode => Icon::Moon,
            Tile::Orientation => Icon::Rotate,
            // Two arrows around for the whole screen, one for the place in a book.
            Tile::Refresh => Icon::Sync,
            Tile::Transfer => Icon::Transfer,
            Tile::Calibre => Icon::Library,
            Tile::Settings => Icon::Settings,
            Tile::Sleep => Icon::Power,
            Tile::Exit => Icon::Exit,
            Tile::Report => Icon::Report,
            Tile::PageAnimation => Icon::BookOpen,
            Tile::SwapPageButtons => Icon::Sort,
            Tile::TapTurns => Icon::Pointer,
            Tile::SwipeFlashes => Icon::Zap,
            Tile::DeepBlacks => Icon::Contrast,
            Tile::Sync => Icon::Refresh,
            Tile::Screenshot => Icon::Camera,
            Tile::About => Icon::Info,
        }
    }
}
