//! The Top Drawer: quick settings in a side panel that hangs from the status
//! bar, over Home, Library, Reading Stats, setup and the reader.
//!
//! The app owns the drawer (`App`), drawn above the screen stack and below
//! its prompts and toasts. A swipe down opens it, from anywhere on a page
//! that allows it (`Screen::allows_top_drawer`), on the side of the hand
//! (`Side::for_swipe`). It has the status bar, a grid of up to 12 tiles the
//! reader chooses in Settings → General → Quick settings
//! (`Settings::drawer_tiles`, read each time the drawer opens), and light and
//! warmth under them (`LightColumns`, as in the Reader Menu; none without a
//! light). Up to 8 tiles are in two columns and more in three; a wide screen
//! always has three (`layout`).
//!
//! Some tiles show only where they do something (`TileSupport`): Bluetooth
//! once a reading finds the device has it, Page turn animation and Swipe flash
//! where the display can animate, Swap page buttons with page buttons, Deep
//! black on black and white screens, and Sync while progress sync isn't Off.
//! A tile is black while what it switches is on, dashed while it switches and
//! gray while that isn't known (`TileState`). Settings has a dot while an
//! update waits.
//!
//! The Orientation tile puts the rotation panel in the place of the tiles, with
//! the same four sides as in Settings; on devices with a motion sensor it has
//! Auto-rotate's modes too. Its Back is under the light, in the corner where
//! the hand is. Wi-Fi and SSH switch on [`DrawerWorker`]'s thread, so opening
//! the drawer or tapping a tile never waits on `lipc` or the mDNS responder.
//! Bluetooth switches on a thread of its own: it can take tens of seconds,
//! and mustn't hold up the others.
//!
//! A long press on a tile (finger still down) opens the settings page behind
//! it as `DrawerEvent::OpenSettings` (`Tile::settings_page`; Bluetooth, Screenshot,
//! Report, About, Exit and Settings have none) instead of switching it. The
//! page is pushed alone, so Back returns to the screen under the drawer, and
//! the movements and lift that follow reach the new page, which ignores them
//! because it saw no `Down`.

mod draw;
mod input;
mod layout;
mod ssh_recheck;
mod state;
mod tiles;
mod worker;

pub use layout::{columns, width};
pub use tiles::shown_tiles;

use crate::lock::MutexExt;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::platform::{NetError, Orientation, Waker, bluetooth, ssh, wifi};
use crate::screens::light_columns::{LightColumns, LightEvent};
use crate::screens::settings::SIDES;
use crate::screens::{LightStep, format, nav};
use crate::store::{AutoRotate, MAX_DRAWER_TILES};
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{INK, INK_SOFT, Theme};
use crate::ui::widget::{DrawCx, LightState, PressEvent};
use crate::ui::widgets::level_column::{LevelColumn, LevelEvent};
use crate::ui::widgets::side_panel::{From, Settle, Side, SidePanel};
use crate::ui::widgets::{StatusBar, Tile as TileButton};

/// While the server runs and Wi-Fi is on but the SSH address or name isn't
/// there yet (Wi-Fi still connecting), the status is read again this often,
/// for this long. Shared by the Top Drawer and Settings → General.
pub const SSH_RECHECK: Duration = Duration::from_secs(2);
pub const SSH_RECHECK_FOR: Duration = Duration::from_secs(90);
/// How long the Screenshot tile's tap waits before capturing.
pub const SCREENSHOT_DELAY: Duration = Duration::from_secs(5);

/// State machine for re-reading an incomplete SSH status (running with Wi-Fi
/// on, no switch pending, and missing address or hostname), plus a one-shot
/// re-read after sleep.
#[derive(Clone, Debug)]
pub struct SshRecheck {
    read_at: Instant,
    until: Instant,
    on_wake: bool,
}

/// A quick-settings tile. Saved by name in `Settings::drawer_tiles`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tile {
    Wifi,
    Bluetooth,
    Ssh,
    DarkMode,
    Orientation,
    Refresh,
    Transfer,
    /// Connects to calibre as a wireless device.
    Calibre,
    Settings,
    Sleep,
    Exit,
    Report,
    PageAnimation,
    SwapPageButtons,
    /// Taps on a book's page (`Settings::tap_turns`).
    TapTurns,
    /// Swipe full refreshes (`Settings::swipe_flashes`).
    SwipeFlashes,
    /// Deeper blacks in pictures (`Settings::deep_blacks`).
    DeepBlacks,
    Sync,
    Screenshot,
    /// Opens the About page. Saved as `system_info`, its first name, so
    /// drawers that already show it keep it.
    #[serde(rename = "system_info")]
    About,
}

/// The tiles only some Kindles can show: Bluetooth once a reading finds
/// it, Page turn animation and Swipe flash where the display can (`Store::has_page_animation`),
/// Swap page buttons where there are some (`Store::has_page_buttons`),
/// Deep black on black and white screens (`Store::color_mode`),
/// and Sync while progress sync isn't Off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileSupport {
    pub bluetooth: bool,
    pub page_animation: bool,
    pub swipe_flashes: bool,
    pub page_buttons: bool,
    pub deep_blacks: bool,
    pub sync: bool,
}

/// How a tile looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileState {
    /// White: off, or an action.
    Off,
    /// Black: Wi-Fi or Bluetooth on, SSH running, Dark mode or another
    /// setting's tile on.
    On,
    /// A dashed outline: switching; taps are ignored.
    Pending,
    /// Gray: not read yet, or SSH that can't run here.
    Unknown,
}

/// What a touch on the drawer asks the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawerEvent {
    Close,
    /// A step of the brightness or the warmth.
    Light(LightStep),
    /// The word Auto: follow the ambient light sensor or don't.
    AutoBrightness(bool),
    /// Turn Wi-Fi on or off.
    Wifi(bool),
    /// Turn Bluetooth on or off.
    Bluetooth(bool),
    /// Read the Wi-Fi state again (it couldn't be read).
    Probe,
    /// Start or stop the SSH server.
    Ssh(bool),
    /// Switch dark mode on or off.
    DarkMode(bool),
    /// Switch the page turn animation on or off.
    PageAnimation(bool),
    /// Swap the page buttons or put them back.
    SwapPageButtons(bool),
    /// Switch taps on the page of a book on or off.
    TapTurns(bool),
    /// Switch swiped full refreshes on or off.
    SwipeFlashes(bool),
    /// Switch deeper blacks in pictures on or off.
    DeepBlacks(bool),
    /// Progress sync's *Sync now*.
    Sync,
    /// A tap on Screenshot: save one after a short delay.
    Screenshot,
    /// Turn the screen.
    Orientation(Orientation),
    /// The rotation panel's Auto-rotate choice.
    AutoRotate(AutoRotate),
    /// Flash the whole screen to clear ghosting.
    Refresh,
    /// Open Wi-Fi transfer.
    Transfer,
    /// Open the Calibre screen.
    Calibre,
    /// Open Settings.
    Settings,
    /// Put the Kindle to sleep, as the power button does.
    Sleep,
    /// Leave Verso for the Kindle's home.
    Exit,
    /// Save a problem report.
    Report,
    /// Open a settings page alone over whatever is showing: the About tile,
    /// or a long press on a tile with a page of its own
    /// (`Tile::settings_page`).
    OpenSettings(crate::screens::settings::PageId),
}

/// The rotation panel, in place of the tiles while open: the sides with a note
/// under them, and in the panel's lowest row the arrow that leads back to the
/// tiles. With a motion sensor, Auto-rotate's modes under the note.
struct RotationPanel {
    back: TileButton,
    sides: Vec<(Orientation, TileButton)>,
    note: Rect,
    /// Empty without the sensor.
    modes: Vec<(AutoRotate, TileButton)>,
    modes_label: Rect,
}

/// Wi-Fi, Bluetooth and SSH as the drawer shows them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetState {
    /// Whether Wi-Fi is on. None until the first reading arrives, or when it
    /// couldn't be read.
    pub wifi: Option<bool>,
    /// A Wi-Fi reading is on its way ("Checking…" until the first one).
    pub probing: bool,
    /// Turning Wi-Fi on (true) or off.
    pub wifi_pending: Option<bool>,
    /// Automatic Wi-Fi mode, and whether the reader's manual hold is on in it.
    pub wifi_auto: bool,
    pub wifi_manual: bool,
    /// Whether Bluetooth is on. None until a reading succeeds, so for good on
    /// a device without it.
    pub bluetooth: Option<bool>,
    /// Turning Bluetooth on (true) or off.
    pub bluetooth_pending: Option<bool>,
    pub ssh: ssh::Status,
    /// Starting (true) or stopping the SSH server.
    pub ssh_pending: Option<bool>,
    /// Counts finished switches and readings.
    pub finished: u64,
}

/// What the worker calls: the device, or a fake in tests. Wi-Fi goes
/// through the `wifi::Keeper`.
pub trait NetOps: Send + Sync {
    fn bluetooth_enabled(&self) -> Option<bool>;
    fn set_bluetooth(&self, on: bool) -> anyhow::Result<()>;
    fn ssh_status(&self) -> ssh::Status;
    fn ssh_start(&self, hostname: &str) -> anyhow::Result<()>;
    fn ssh_stop(&self) -> anyhow::Result<()>;
}

/// The real Wi-Fi and SSH controls.
pub struct DeviceNet;

enum Job {
    Probe,
    /// Turns Wi-Fi off by hand with Automatic mode off, stopping SSH first.
    WifiOff,
    Ssh {
        on: bool,
        hostname: String,
    },
}

struct Shared {
    state: NetState,
    /// Failures to show as toasts.
    errors: Vec<NetError>,
}

struct WorkerThread {
    tx: mpsc::Sender<Job>,
    join: JoinHandle<()>,
}

/// Reads Bluetooth and switches SSH on one background thread, one job at a
/// time, so quick taps or closing the drawer or Wi-Fi page mid-switch can't
/// race. Wi-Fi switches go to the keeper, after stopping SSH on this thread
/// where that comes first. Owned by the app (shared by the Top Drawer and
/// Settings → General), so a switch carries on and its result is kept
/// after either screen closes. The thread starts with the first job.
pub struct DrawerWorker {
    ops: Arc<dyn NetOps>,
    wifi: Arc<wifi::Keeper>,
    shared: Arc<Mutex<Shared>>,
    waker: Waker,
    worker: Mutex<Option<WorkerThread>>,
}

/// The open drawer. Created when it opens and dropped when it closes.
pub struct TopDrawer {
    screen: Rect,
    side: Side,
    orientation: Orientation,
    dark: bool,
    status: StatusBar,
    /// The status bar's time is in 12 hours (`nav::twelve_hours`).
    twelve_hours: bool,
    /// The next minute, for the clock.
    clock_due: Instant,
    panel: SidePanel,
    light: LightColumns,
    /// The panel has room for the light: not on a low screen under the
    /// rotation panel.
    light_placed: bool,
    /// The saved tiles (`Settings::drawer_tiles`); `tiles` is what shows.
    chosen: Vec<Tile>,
    tiles: Vec<(Tile, TileButton)>,
    /// The rotation panel while it's open. The drawer always opens on the
    /// tiles.
    rotation: Option<RotationPanel>,
    /// Auto-rotate's mode; `None` without a motion sensor.
    auto_rotate: Option<AutoRotate>,
    /// Page turn animation on or off; `None` where the display can't.
    page_animation: Option<bool>,
    /// Swap page buttons on or off; `None` without page buttons.
    swap_page_buttons: Option<bool>,
    /// Taps on the page of a book do something.
    tap_turns: bool,
    /// Swipe full refreshes on or off; `None` where the display can't.
    swipe_flashes: Option<bool>,
    /// Deeper blacks in pictures on or off; `None` on a color screen.
    deep_blacks: Option<bool>,
    /// Progress sync isn't Off: the Sync tile shows.
    sync: bool,
    /// An update waits: a dot on Settings.
    update_ready: bool,
    net: NetState,
    /// The current touch started beside or below the drawer.
    outside: bool,
    settle: Settle,
    /// Active UI locale.
    l10n: L10n,
    /// The network state when the current touch went down: a tile acts on
    /// what the finger saw, even if a switch finished while it was held.
    press_net: Option<NetState>,
    ssh_recheck: SshRecheck,
}

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
pub(super) use tests::wide_fills;
