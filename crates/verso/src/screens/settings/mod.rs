//! Settings: five pages under tabs in the bottom bar (`frame`), each a list of
//! rows (`rows`). A row switches something, opens a panel with its choices
//! (`panel`), or opens a page one step deeper: in the same frame, or in the old
//! look (`screen`) those that still have it, which are screens on the app
//! stack. All of them are data
//! (`model`): sections of rows built from the stored settings, so a panel is
//! the same rows in another shape. 🔍 opens `search` in the same frame; it
//! indexes the pages by building them, so every row is found with no list of
//! settings to keep in step.
//!
//! After the screen turns, or the language or font changed, Settings comes
//! back as it was, the open panel too: each screen notes itself in
//! `RelayoutState::settings` and `rebuild` makes them again. Settings opens on
//! the tab used last since Verso started (`Store::settings_tab`). Links from
//! elsewhere (a long press on a quick settings tile, a notice) open the page or
//! panel they are about: `PageId::open` finds its tab.
mod about;
mod advanced;
mod calibre;
mod catalogs;
mod dark_mode;
mod display;
mod downloads;
mod drawer;
mod frame;
mod general;
mod help;
mod input_panel;
mod keyboard;
mod layout;
mod library;
mod lookup;
mod model;
mod notes;
mod page_layout;
mod panel;
mod picker;
mod progress_sync;
mod reading;
mod refresh;
mod report;
mod rows;
mod screen;
mod search;
mod sleep;
mod sync;
mod text;
mod text_files;
mod transfer;
mod translate;
mod typing;
mod ui_font;
mod updates;
mod wifi;

use std::borrow::Cow;

use verso_update::Version;

use crate::geom::Rect;
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::platform::Waker;
use crate::screens::{EventCx, Screen};
use crate::store::{Settings, Store};
use crate::ui::theme::Theme;

pub(super) use layout::{draw_zones, switch_row};
use model::{Page, Row, RowId, Section};
use notes::{NotesPage, Subject};
use screen::SettingsPage;

/// Every settings page and panel: the five tabs, the pages behind their rows,
/// the panels, then the pages in the old look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PageId {
    Reading,
    Library,
    Screen,
    Sync,
    General,
    Advanced,
    SleepPicture,
    ServerSettings,
    Updates,
    Downloads,
    Help,
    About,
    Pages,
    Highlights,
    TapZones,
    Covers,
    Home,
    TextFiles,
    DarkMode,
    Refresh,
    Rotation,
    Hand,
    Wifi,
    Language,
    KeyboardLayouts,
    InterfaceFont,
    Shaping,
    Prelayout,
    SleepShow,
    SleepCover,
    SleepPictures,
    SyncServer,
    SyncWhen,
    SyncSend,
    SyncMatch,
    Text,
    PageLayout,
    Lookup,
    Translate,
    LibraryFolders,
    Transfer,
    Calibre,
    CalibreFolder,
    Catalogs,
    CatalogFolder,
    TopDrawer,
}

/// How a page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// One of the five, under its tab.
    Tab,
    /// In the same frame, one step deeper: the last button is Back.
    Deeper,
    /// A panel over the page its row is on.
    Panel,
    /// A screen of its own, in the old look.
    Page,
}

impl PageId {
    /// The tabs, in order.
    pub const TABS: [PageId; 5] = [Self::Reading, Self::Library, Self::Screen, Self::Sync, Self::General];

    /// One catalogue's editor and its preset picker stay out: they need the
    /// catalogue's id, which `PageId` cannot carry (`SettingsScreen::Catalog` /
    /// `CatalogPreset`), so generic walks (search, the turn sweep) never
    /// meet them; the Catalogs list stays searchable instead.
    pub const ALL: [PageId; 46] = [
        Self::Reading,
        Self::Library,
        Self::Screen,
        Self::Sync,
        Self::General,
        Self::Advanced,
        Self::SleepPicture,
        Self::ServerSettings,
        Self::Updates,
        Self::Downloads,
        Self::Help,
        Self::About,
        Self::Pages,
        Self::Highlights,
        Self::TapZones,
        Self::Covers,
        Self::Home,
        Self::TextFiles,
        Self::DarkMode,
        Self::Refresh,
        Self::Rotation,
        Self::Hand,
        Self::Wifi,
        Self::Language,
        Self::KeyboardLayouts,
        Self::InterfaceFont,
        Self::Shaping,
        Self::Prelayout,
        Self::SleepShow,
        Self::SleepCover,
        Self::SleepPictures,
        Self::SyncServer,
        Self::SyncWhen,
        Self::SyncSend,
        Self::SyncMatch,
        Self::Text,
        Self::PageLayout,
        Self::Lookup,
        Self::Translate,
        Self::LibraryFolders,
        Self::Transfer,
        Self::Calibre,
        Self::CalibreFolder,
        Self::Catalogs,
        Self::CatalogFolder,
        Self::TopDrawer,
    ];

    fn shape(self) -> Shape {
        match self {
            Self::Reading | Self::Library | Self::Screen | Self::Sync | Self::General => Shape::Tab,
            Self::Advanced
            | Self::SleepPicture
            | Self::ServerSettings
            | Self::Updates
            | Self::Downloads
            | Self::Help
            | Self::About => Shape::Deeper,
            Self::Pages
            | Self::Highlights
            | Self::TapZones
            | Self::Covers
            | Self::Home
            | Self::TextFiles
            | Self::DarkMode
            | Self::Refresh
            | Self::Rotation
            | Self::Hand
            | Self::Wifi
            | Self::Language
            | Self::KeyboardLayouts
            | Self::InterfaceFont
            | Self::Shaping
            | Self::Prelayout
            | Self::SleepShow
            | Self::SleepCover
            | Self::SleepPictures
            | Self::SyncServer
            | Self::SyncWhen
            | Self::SyncSend
            | Self::SyncMatch => Shape::Panel,
            _ => Shape::Page,
        }
    }

    /// Whether it shows in the frame, not as a screen of its own.
    fn in_frame(self) -> bool {
        self.shape() != Shape::Page
    }

    /// The tab it is under.
    pub fn tab(self) -> PageId {
        self.path()[0]
    }

    /// Fixed English page name for logs, screen stacks, and diagnostics.
    pub fn log_name(self) -> &'static str {
        match self {
            Self::About => match crate::platform::device_name() {
                "Kobo" => "About this Kobo",
                "Tolino" => "About this Tolino",
                _ => "About this Kindle",
            },
            Self::Reading => "Reading settings",
            Self::Library => "Library settings",
            Self::Screen => "Screen settings",
            Self::Sync => "Sync settings",
            Self::General => "General settings",
            Self::Advanced => "Advanced",
            Self::Pages => "Page numbers",
            Self::Highlights => "Highlights and marks",
            Self::TapZones => "Turn pages by tap",
            Self::Covers => "Covers",
            Self::Home => "Home settings",
            Self::TextFiles => "Text files",
            Self::DarkMode => "Dark mode",
            Self::Refresh => "Clear the page",
            Self::Rotation => "Rotation",
            Self::Hand => "Your hand",
            Self::Wifi => "Wi-Fi",
            Self::Language => "Language",
            Self::KeyboardLayouts => "Keyboard languages",
            Self::InterfaceFont => "Interface font",
            Self::Shaping => "Text shaping",
            Self::Prelayout => "Prepare books ahead",
            Self::Text => "Text",
            Self::PageLayout => "Page layout",
            Self::Lookup => "Dictionaries & translation",
            Self::Translate => "Translate",
            Self::LibraryFolders => "Library folders",
            Self::Transfer => "Wi-Fi transfer settings",
            Self::Calibre => "Calibre",
            Self::CalibreFolder => "Send books to",
            Self::Catalogs => "Catalogs",
            Self::CatalogFolder => "Save books to",
            Self::SleepShow => "Sleep screen shows",
            Self::SleepCover => "Sleep cover",
            Self::SleepPictures => "Sleep pictures",
            Self::SleepPicture => "Sleep picture",
            Self::ServerSettings => "Sync server",
            Self::SyncServer => "Server",
            Self::SyncWhen => "When to sync",
            Self::SyncSend => "What to send",
            Self::SyncMatch => "Find books by",
            Self::TopDrawer => "Top Drawer",
            Self::Updates => "Updates",
            Self::Downloads => "Downloads",
            Self::Help => "Help",
        }
    }

    pub fn title(self, l10n: L10n) -> Cow<'static, str> {
        let key = match self {
            Self::About => {
                return Cow::Owned(
                    l10n.fmt("settings-page-about", &[("device", crate::platform::device_name().into())]),
                );
            }
            Self::Reading => "settings-page-reading",
            Self::Library => "settings-page-library",
            Self::Screen => "settings-page-screen",
            Self::Sync => "settings-page-sync",
            Self::General => "settings-page-general",
            Self::Advanced => "settings-page-advanced",
            Self::Pages => "pages-numbers",
            Self::Highlights => "settings-page-highlights-marks",
            Self::TapZones => "settings-page-by-tap",
            Self::Covers => "settings-page-covers",
            Self::Home => "settings-page-home",
            Self::TextFiles => "settings-page-text-files",
            Self::DarkMode => "settings-page-dark-mode",
            Self::Refresh => "settings-page-clear",
            Self::Rotation => "drawer-rotation",
            Self::Hand => "settings-page-hand",
            Self::Wifi => "settings-page-wi-fi",
            Self::Language => "settings-page-language",
            Self::KeyboardLayouts => "settings-page-keyboard-languages",
            Self::InterfaceFont => "settings-page-interface-font",
            Self::Shaping => "advanced-shaping",
            Self::Prelayout => "settings-page-prepare",
            Self::Text => "settings-page-text",
            Self::PageLayout => "settings-page-page-layout",
            Self::Lookup => "settings-page-lookup",
            Self::Translate => "settings-page-translate",
            Self::LibraryFolders => "settings-page-library-folders",
            Self::Transfer => "wifi-transfer",
            Self::Calibre => "settings-page-calibre",
            Self::CalibreFolder => "settings-page-calibre-folder",
            Self::Catalogs => "settings-page-catalogs",
            Self::CatalogFolder => "settings-page-catalog-folder",
            Self::SleepShow => "sleep-show",
            Self::SleepCover => "sleep-cover",
            Self::SleepPictures => "sleep-show-pictures",
            Self::SleepPicture => "settings-page-sleep-picture",
            Self::ServerSettings => "sync-server-title",
            Self::SyncServer => "settings-page-sync-server",
            Self::SyncWhen => "sync-when",
            Self::SyncSend => "sync-what-to-send",
            Self::SyncMatch => "sync-find-books-by",
            Self::TopDrawer => "settings-page-top-drawer",
            Self::Updates => "settings-short-updates",
            Self::Downloads => "downloads-title",
            Self::Help => "settings-page-help",
        };
        l10n.t(key)
    }

    /// The title of a page in the frame: "Reading settings".
    fn heading(self, l10n: L10n) -> Cow<'static, str> {
        match self {
            Self::Reading => l10n.t("settings-head-reading"),
            Self::Library => l10n.t("settings-head-library"),
            Self::Screen => l10n.t("settings-head-screen"),
            Self::Sync => l10n.t("settings-head-sync"),
            Self::General => l10n.t("settings-head-general"),
            other => other.title(l10n),
        }
    }

    /// Its name on the row that opens it, and in search.
    pub(super) fn row_name(self, l10n: L10n) -> Cow<'static, str> {
        match self {
            Self::TapZones => l10n.t("settings-row-by-tap"),
            Self::PageLayout => l10n.t("reader-menu-layout"),
            Self::LibraryFolders => l10n.t("dicts-folders"),
            Self::Calibre => l10n.t("settings-row-calibre"),
            Self::ServerSettings => l10n.t("settings-row-server"),
            Self::TopDrawer => l10n.t("settings-row-quick-settings"),
            other => other.short_title(l10n),
        }
    }

    /// Its name among search results, where the one on its row says too little
    /// without the page around it.
    fn found_name(self, l10n: L10n) -> Cow<'static, str> {
        match self {
            Self::SleepShow => l10n.t("sleep-show-search"),
            Self::SleepCover => l10n.t("sleep-cover-search"),
            Self::SleepPictures => l10n.t("sleep-pictures-search"),
            Self::SyncWhen => l10n.t("sync-when-search"),
            Self::SyncSend => l10n.t("sync-what-to-send-search"),
            Self::SyncMatch => l10n.t("sync-find-books-by-search"),
            other => other.row_name(l10n),
        }
    }

    /// The tab's picture in the bottom bar.
    fn tab_icon(self) -> Icon {
        match self {
            Self::Reading => Icon::BookOpen,
            Self::Library => Icon::Library,
            Self::Screen => Icon::Portrait,
            Self::Sync => Icon::Refresh,
            _ => Icon::Settings,
        }
    }

    /// The title in the top bar of a narrow screen, where the long ones
    /// don't fit beside the battery.
    fn short_title(self, l10n: L10n) -> Cow<'static, str> {
        match self {
            Self::Lookup => l10n.t("settings-short-lookup"),
            other => other.title(l10n),
        }
    }

    /// The page with the link to this one; None for the tabs.
    pub fn parent(self) -> Option<PageId> {
        match self {
            Self::Reading | Self::Library | Self::Screen | Self::Sync | Self::General => None,
            Self::Text | Self::PageLayout | Self::Pages | Self::Highlights | Self::Lookup | Self::TapZones => {
                Some(Self::Reading)
            }
            Self::Translate => Some(Self::Lookup),
            Self::LibraryFolders
            | Self::Covers
            | Self::Home
            | Self::TextFiles
            | Self::Transfer
            | Self::Calibre
            | Self::Catalogs => Some(Self::Library),
            Self::CalibreFolder => Some(Self::Calibre),
            Self::CatalogFolder => Some(Self::Catalogs),
            Self::DarkMode
            | Self::Refresh
            | Self::Rotation
            | Self::SleepShow
            | Self::SleepCover
            | Self::SleepPictures
            | Self::SleepPicture => Some(Self::Screen),
            Self::ServerSettings => Some(Self::Sync),
            Self::SyncServer | Self::SyncWhen | Self::SyncSend | Self::SyncMatch => Some(Self::ServerSettings),
            Self::Hand
            | Self::TopDrawer
            | Self::Wifi
            | Self::Language
            | Self::KeyboardLayouts
            | Self::InterfaceFont
            | Self::Advanced
            | Self::Updates
            | Self::Help => Some(Self::General),
            Self::Shaping | Self::Prelayout => Some(Self::Advanced),
            Self::Downloads => Some(Self::Updates),
            Self::About => Some(Self::Help),
        }
    }

    /// The page and the pages above it, top first.
    fn path(self) -> Vec<PageId> {
        let mut path = vec![self];
        while let Some(parent) = path[0].parent() {
            path.insert(0, parent);
        }
        path
    }

    /// Words search finds the page by that its title doesn't use.
    fn keywords(self, l10n: L10n) -> Vec<String> {
        let key = match self {
            Self::Reading | Self::Sync | Self::General | Self::Advanced => return Vec::new(),
            Self::Screen => "settings-kw-display",
            Self::Library | Self::LibraryFolders => "settings-kw-library",
            Self::Pages => "settings-kw-pages",
            Self::Highlights => "settings-kw-highlights",
            Self::TapZones => "settings-kw-tap-zones",
            Self::Covers => "settings-kw-covers",
            Self::Home => "settings-kw-home",
            Self::TextFiles => "settings-kw-text-files",
            Self::DarkMode => "settings-kw-dark-mode",
            Self::Refresh => "settings-kw-refresh",
            Self::Rotation => "settings-kw-rotation",
            Self::Hand => "settings-kw-hand",
            Self::Wifi => "settings-kw-wifi",
            Self::Language => "settings-kw-language",
            Self::KeyboardLayouts => "settings-kw-keyboard-layouts",
            Self::InterfaceFont => "settings-kw-interface-font",
            Self::Shaping => "advanced-kw-shaping",
            Self::Prelayout => "advanced-kw-prelayout",
            Self::Text => "settings-kw-text",
            Self::PageLayout => "settings-kw-page-layout",
            Self::Lookup => "settings-kw-lookup",
            Self::Translate => "settings-kw-translate",
            Self::Transfer => "wifi-kw-transfer",
            Self::Calibre => "settings-kw-calibre",
            Self::CalibreFolder => "settings-kw-calibre-folder",
            Self::Catalogs => "settings-kw-catalogs",
            Self::CatalogFolder => "settings-kw-catalog-folder",
            Self::SleepShow => "sleep-kw-show",
            Self::SleepCover => "sleep-kw-cover",
            Self::SleepPictures => "sleep-kw-pictures",
            Self::SleepPicture => "settings-kw-sleep-picture",
            Self::ServerSettings => "settings-kw-server-settings",
            Self::SyncServer => "settings-kw-sync-server",
            Self::SyncWhen => "sync-kw-when",
            Self::SyncSend => "sync-kw-what",
            Self::SyncMatch => "sync-kw-match",
            Self::TopDrawer => "settings-kw-top-drawer",
            Self::Updates => "settings-kw-updates",
            Self::Downloads => "settings-kw-downloads",
            Self::Help => "settings-kw-help",
            Self::About => "settings-kw-about",
        };
        l10n.keywords(key)
    }

    /// Its name for `--screen settings/<name>` in the simulator.
    fn slug(self) -> &'static str {
        match self {
            Self::Reading => "reading",
            Self::Library => "library",
            Self::Screen => "screen",
            Self::Sync => "sync",
            Self::General => "general",
            Self::Advanced => "advanced",
            Self::Pages => "page-numbers",
            Self::Highlights => "highlights",
            Self::TapZones => "by-tap",
            Self::Covers => "covers",
            Self::Home => "home",
            Self::TextFiles => "text-files",
            Self::DarkMode => "dark-mode",
            Self::Refresh => "clear-the-page",
            Self::Rotation => "rotation",
            Self::Hand => "hand",
            Self::Wifi => "wifi",
            Self::Language => "language",
            Self::KeyboardLayouts => "keyboard-languages",
            Self::InterfaceFont => "interface-font",
            Self::Shaping => "text-shaping",
            Self::Prelayout => "prepare-books",
            Self::Text => "text",
            Self::PageLayout => "page-layout",
            Self::Lookup => "dictionaries",
            Self::Translate => "translate",
            Self::LibraryFolders => "library-folders",
            Self::Transfer => "transfer",
            Self::Calibre => "calibre",
            Self::CalibreFolder => "calibre-folder",
            Self::Catalogs => "catalogs",
            Self::CatalogFolder => "catalog-folder",
            Self::SleepShow => "sleep-show",
            Self::SleepCover => "sleep-cover",
            Self::SleepPictures => "sleep-pictures",
            Self::SleepPicture => "sleep-picture",
            Self::ServerSettings => "server-settings",
            Self::SyncServer => "sync-server",
            Self::SyncWhen => "sync-when",
            Self::SyncSend => "sync-send",
            Self::SyncMatch => "sync-match",
            Self::TopDrawer => "top-drawer",
            Self::Updates => "updates",
            Self::Downloads => "downloads",
            Self::Help => "help",
            Self::About => "about",
        }
    }

    /// The page's current values in a line, for the row that opens it.
    /// Reads the store's cached state only: no page is made.
    pub fn summary(self, store: &Store) -> String {
        let s = store.settings();
        let l10n = store.l10n();
        match self {
            // What they hold is on their rows, or says enough by itself.
            Self::Reading
            | Self::Library
            | Self::Screen
            | Self::Sync
            | Self::General
            | Self::Advanced
            | Self::Highlights
            | Self::SleepPicture
            | Self::Help
            | Self::About => String::new(),
            Self::Pages => reading::pages_summary(&s, l10n),
            Self::TapZones => l10n.t(if s.tap_turns { "switch-on" } else { "switch-off" }).into_owned(),
            Self::Covers => library::covers_summary(&s, l10n),
            Self::Home => library::home_summary(&s, l10n),
            Self::TextFiles => text_files::summary(&s, l10n),
            Self::DarkMode => l10n.t(if s.dark_mode { "switch-on" } else { "switch-off" }).into_owned(),
            Self::Refresh => refresh::summary(&s, l10n),
            Self::Rotation => display::rotation_summary(store),
            Self::Hand => general::hand_label(s.hand(), l10n).into_owned(),
            Self::Wifi => wifi::summary(&s, store),
            Self::Language => general::language_name(l10n).to_owned(),
            Self::KeyboardLayouts => keyboard::summary(&s),
            Self::InterfaceFont => ui_font::summary(&s),
            Self::Shaping => advanced::shaping_label(s.text_shaping, l10n).into_owned(),
            Self::Prelayout => advanced::prelayout_label(s.prelayout, l10n).into_owned(),
            Self::Text => text::summary(&s, l10n),
            Self::PageLayout => page_layout::summary(&s, l10n),
            Self::Lookup => lookup::summary(store),
            Self::Translate => translate::translate_summary(&s, l10n),
            Self::LibraryFolders => store.library_folders().len().to_string(),
            Self::Transfer => l10n.t("settings-value-transfer").into_owned(),
            Self::Calibre => l10n.t("settings-value-calibre").into_owned(),
            Self::CalibreFolder => catalogs::calibre_folder_summary(store),
            Self::Catalogs => catalogs::catalogs_summary(store),
            Self::CatalogFolder => catalogs::catalog_folder_summary(store),
            Self::SleepShow => sleep::show_summary(&s, l10n),
            Self::SleepCover => sleep::cover_summary(&s, l10n),
            Self::SleepPictures => sleep::pictures_summary(&s, l10n),
            Self::ServerSettings | Self::SyncServer => progress_sync::server_value(&s, l10n),
            Self::SyncWhen => progress_sync::when_summary(&s, l10n),
            Self::SyncSend => progress_sync::send_summary(&s, l10n),
            Self::SyncMatch => progress_sync::match_summary(&s, l10n),
            Self::TopDrawer => drawer::summary(store),
            Self::Updates => updates::summary(store),
            Self::Downloads => downloads::summary(store),
        }
    }

    /// A row that opens it, with its name and value.
    fn link(self, id: RowId, store: &Store) -> Row {
        let row = Row::link(id, self.row_name(store.l10n())).opens(self);
        match self.summary(store) {
            value if value.is_empty() => row,
            value => row.value(value),
        }
    }

    /// The page as a screen to push: in the frame, under its tab, or by
    /// itself.
    pub fn open(self, t: &Theme, screen: Rect, env: &Env) -> Box<dyn Screen> {
        self.open_marked(t, screen, env, None)
    }

    /// The page with a bar beside row `mark` until the next touch, for a
    /// search result. In the frame nothing is marked.
    fn open_marked(self, t: &Theme, screen: Rect, env: &Env, mark: Option<RowId>) -> Box<dyn Screen> {
        if let Some(frame) = frame::SettingsFrame::new(t, screen, env.clone(), &SettingsScreen::Page(self)) {
            return Box::new(frame);
        }
        // A macro, not a closure: each page is its own type.
        macro_rules! page {
            ($page:expr) => {{
                let mut page = SettingsPage::new(t, screen, env.store.clone(), $page);
                page.mark = mark;
                Box::new(page)
            }};
        }
        let store = env.store.clone();
        match self {
            Self::Text => Box::new(text::TextScreen::new(t, screen, env.clone())),
            Self::PageLayout => Box::new(page_layout::PageLayoutScreen::new(t, screen, store)),
            Self::Lookup => page!(lookup::LookupPage::new(env.clone())),
            Self::Translate => page!(translate::TranslatePage::new(t, screen, store, env.waker.clone())),
            Self::LibraryFolders => Box::new(library::FoldersScreen::new(t, screen, store, env.waker.clone())),
            Self::Transfer => page!(transfer::TransferPage::new(env.clone())),
            Self::Calibre => page!(calibre::CalibrePage::new(screen, env.clone())),
            Self::CatalogFolder | Self::CalibreFolder => {
                Box::new(catalogs::CatalogFolderScreen::new(self, t, screen, store, env.library.clone()))
            }
            Self::Catalogs => page!(catalogs::CatalogsPage::new(env.clone())),
            Self::TopDrawer => Box::new(drawer::DrawerScreen::new(t, screen, store)),
            _ => unreachable!("{self:?} is a page of the frame"),
        }
    }

    /// A page of the frame; None for one that is a screen of its own.
    /// `opened`: it shows, and may start reading what it needs (Wi-Fi's
    /// state); search only builds its rows.
    fn frame_page(self, t: &Theme, screen: Rect, env: &Env, opened: bool) -> Option<Box<dyn Page>> {
        let store = env.store.clone();
        Some(match self {
            Self::Reading => Box::new(reading::ReadingPage::new(env.clone(), opened)),
            Self::Library => Box::new(library::LibraryPage::new(env.clone())),
            Self::Screen => Box::new(display::ScreenPage::new(store)),
            Self::Sync => Box::new(sync::SyncPage::new(env.clone())),
            Self::General => Box::new(general::GeneralPage::new(store)),
            Self::Advanced => Box::new(advanced::AdvancedPage::new(env.clone(), opened)),
            Self::Pages => Box::new(reading::PagesPage::new(store)),
            Self::Highlights => Box::new(reading::HighlightsPage::new(store)),
            Self::TapZones => Box::new(reading::TapZonesPage::new(store)),
            Self::Covers => Box::new(library::CoversPage::new(store)),
            Self::Home => Box::new(library::HomePage::new(env.clone())),
            Self::TextFiles => Box::new(text_files::TextFilesPage::new(t, screen, store)),
            Self::DarkMode => Box::new(dark_mode::DarkModePage::new(store)),
            Self::Refresh => Box::new(refresh::RefreshPage::new(store)),
            Self::Rotation => Box::new(display::RotationPage::new(store)),
            Self::Hand => Box::new(general::HandPage::new(store)),
            Self::Wifi => Box::new(wifi::WifiPage::new(env.clone(), opened)),
            Self::Language => Box::new(general::LanguagePage::new(store)),
            Self::KeyboardLayouts => Box::new(keyboard::KeyboardLayoutsPage::new(store)),
            Self::InterfaceFont => Box::new(ui_font::InterfaceFontPage::new(env.clone())),
            Self::Shaping => Box::new(advanced::ShapingPage::new(store)),
            Self::Prelayout => Box::new(advanced::PrelayoutPage::new(store)),
            Self::SleepShow => Box::new(sleep::SleepShowPage::new(store)),
            Self::SleepCover => Box::new(sleep::SleepCoverPage::new(store)),
            Self::SleepPictures => Box::new(sleep::SleepPicturesPage::new(env.clone())),
            Self::SleepPicture => Box::new(sleep::SleepPicturePage::new(env.clone())),
            Self::ServerSettings => Box::new(progress_sync::ServerSettingsPage::new(screen, env.clone())),
            Self::SyncServer => Box::new(progress_sync::ServerPage::new(store)),
            Self::SyncWhen => Box::new(progress_sync::WhenPage::new(store)),
            Self::SyncSend => Box::new(progress_sync::SendPage::new(store)),
            Self::SyncMatch => Box::new(progress_sync::MatchPage::new(store)),
            Self::Updates if opened => Box::new(updates::UpdatesPage::new(env.clone()).opened()),
            Self::Updates => Box::new(updates::UpdatesPage::new(env.clone())),
            Self::Downloads => Box::new(downloads::DownloadsPage::new(env.clone(), opened)),
            Self::Help => Box::new(help::HelpPage::new(env.clone())),
            Self::About if opened => Box::new(about::AboutPage::new(env.clone()).opened()),
            Self::About => Box::new(about::AboutPage::new(env.clone())),
            _ => return None,
        })
    }

    /// The page's rows as it would show them now, for search. Builds the
    /// page without opening it; the Library folders and Top Drawer pages
    /// are lists, not settings, and have none.
    fn sections(self, t: &Theme, screen: Rect, env: &Env) -> Vec<Section> {
        if let Some(page) = self.frame_page(t, screen, env, false) {
            return page.sections();
        }
        let store = env.store.clone();
        match self {
            Self::Lookup => lookup::LookupPage::new(env.clone()).sections(),
            Self::Translate => translate::TranslatePage::new(t, screen, store, env.waker.clone()).sections(),
            Self::Transfer => transfer::TransferPage::new(env.clone()).sections(),
            Self::Calibre => calibre::CalibrePage::new(screen, env.clone()).sections(),
            Self::Catalogs => catalogs::CatalogsPage::new(env.clone()).sections(),
            _ => Vec::new(),
        }
    }
}

/// What every settings screen may need to open the next one.
#[derive(Clone)]
pub struct Env {
    pub store: Store,
    /// For the workers of the screens it opens (dictionaries, Wi-Fi
    /// transfer, the update check).
    pub waker: Waker,
    /// Shared Wi-Fi / Bluetooth / SSH worker owned by the app (shared with
    /// the Top Drawer).
    pub net: std::sync::Arc<crate::screens::top_drawer::DrawerWorker>,
    /// The book open under Settings, which the KOReader import leaves out
    /// and setup is told about.
    pub open_book: Option<String>,
    /// Books' library index snapshot, shared as-is: *Save books to* reads
    /// it instead of the saved index, so opening Settings never reads
    /// `library.json` or waits on the library worker. `None` where no
    /// Books is under Settings (the simulator's settings stack, tests):
    /// the choice page then offers the library folders alone.
    pub library: Option<std::sync::Arc<crate::library::LibraryIndex>>,
}

/// One settings screen on the app stack, as `RelayoutState` remembers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsScreen {
    /// A page; one in the frame comes with its tab, and a panel with its page.
    Page(PageId),
    /// One opened from outside Settings, where Back returns.
    Alone(Box<SettingsScreen>),
    /// What's new in these versions of the ones this build knows.
    WhatsNew(Vec<Version>),
    /// What's new in the version that can be installed.
    AllChanges,
    /// The log of the start after which the launcher went back.
    RollbackLog,
    /// One catalogue's editor, by the catalogue's id: the editor is a
    /// screen of its own (a `PageId` cannot carry the id).
    Catalog(String),
    /// The preset picker for one catalogue, by its id.
    CatalogPreset(String),
    /// Search, with what was typed, the tab it was opened on, and the panel
    /// open over its results.
    Search { query: String, tab: PageId, panel: Option<PageId> },
}

impl From<PageId> for SettingsScreen {
    fn from(id: PageId) -> Self {
        Self::Page(id)
    }
}

impl SettingsScreen {
    /// It as a page of the frame, on its own or in a panel; None for a screen
    /// of its own.
    fn frame_page(&self, t: &Theme, screen: Rect, env: &Env, opened: bool) -> Option<Box<dyn Page>> {
        match self {
            Self::Page(id) => id.frame_page(t, screen, env, opened),
            Self::Alone(at) => at.frame_page(t, screen, env, opened),
            Self::WhatsNew(versions) => Some(Self::notes_page(Subject::WhatsNew(versions.clone()), env, t)),
            Self::AllChanges => Some(Self::notes_page(Subject::AllChanges, env, t)),
            Self::RollbackLog => Some(Self::notes_page(Subject::RollbackLog, env, t)),
            Self::Catalog(_) | Self::CatalogPreset(_) | Self::Search { .. } => None,
        }
    }

    fn notes_page(subject: Subject, env: &Env, t: &Theme) -> Box<dyn Page> {
        Box::new(NotesPage::new(subject, env, t))
    }

    /// Its kind, for the log: never a name.
    pub fn log_name(&self) -> String {
        match self {
            Self::Page(id) => format!("{id:?}"),
            Self::Alone(at) => at.log_name(),
            Self::WhatsNew(_) => "WhatsNew".into(),
            Self::AllChanges => "AllChanges".into(),
            Self::RollbackLog => "RollbackLog".into(),
            Self::Catalog(_) => "Catalog".into(),
            Self::CatalogPreset(_) => "CatalogPreset".into(),
            Self::Search { .. } => "Search".into(),
        }
    }

    /// Whether it is a panel over another page.
    fn is_panel(&self) -> bool {
        matches!(self, Self::Page(id) if id.shape() == Shape::Panel)
    }
}

/// Settings on the tab used last since Verso started.
pub fn open_last(t: &Theme, screen: Rect, env: &Env) -> Box<dyn Screen> {
    PageId::TABS[env.store.settings_tab().min(PageId::TABS.len() - 1)].open(t, screen, env)
}

/// `at`, for a screen outside Settings: Back returns there.
pub fn open_alone(at: &SettingsScreen, t: &Theme, screen: Rect, env: &Env) -> Box<dyn Screen> {
    match frame::SettingsFrame::new(t, screen, env.clone(), at) {
        Some(frame) => Box::new(frame.alone()),
        None => rebuild(std::slice::from_ref(at), t, screen, env).remove(0),
    }
}

/// The settings screens as they were before the screen turned.
pub fn rebuild(stack: &[SettingsScreen], t: &Theme, screen: Rect, env: &Env) -> Vec<Box<dyn Screen>> {
    stack
        .iter()
        .map(|shown| match shown {
            SettingsScreen::Page(id) => id.open(t, screen, env),
            SettingsScreen::Alone(at) => open_alone(at, t, screen, env),
            SettingsScreen::WhatsNew(_) | SettingsScreen::AllChanges | SettingsScreen::RollbackLog => {
                match frame::SettingsFrame::new(t, screen, env.clone(), shown) {
                    Some(frame) => Box::new(frame),
                    None => PageId::Updates.open(t, screen, env),
                }
            }
            SettingsScreen::Catalog(id) => Box::new(catalogs::CatalogPage::screen(t, screen, env.clone(), id.clone())),
            SettingsScreen::CatalogPreset(id) => {
                Box::new(catalogs::CatalogPresetScreen::new(t, screen, env.clone(), id.clone()))
            }
            SettingsScreen::Search { query, tab, panel } => {
                Box::new(frame::SettingsFrame::searching(t, screen, env.clone(), *tab, query, *panel))
            }
        })
        .collect()
}

/// The simulator's `--screen settings` (the Reading tab), `settings/<page>`
/// (the page over its tab and the pages between), `settings/search` (search
/// with the keyboard up), or the id-keyed catalogue editor
/// (`settings/catalogue`, its first catalogue) and preset picker
/// (`settings/catalog-preset`); None for another name.
pub fn simulator_stack(name: &str) -> Option<Vec<SettingsScreen>> {
    let under = |tab: PageId, last| vec![SettingsScreen::Page(tab), last];
    Some(match name.strip_prefix("settings")? {
        "" => vec![SettingsScreen::Page(PageId::Reading)],
        "/search" => vec![SettingsScreen::Search { query: String::new(), tab: PageId::Reading, panel: None }],
        "/catalogue" => under(PageId::Library, SettingsScreen::Catalog(String::new())),
        "/catalog-preset" => under(PageId::Library, SettingsScreen::CatalogPreset(String::new())),
        slug => {
            let slug = slug.strip_prefix('/')?;
            let path = PageId::ALL.into_iter().find(|id| id.slug() == slug)?.path();
            // The frame shows the deepest of its own pages; the rest stand on it.
            let frame = path.iter().rposition(|id| id.in_frame()).unwrap_or(0);
            path[frame..].iter().copied().map(SettingsScreen::Page).collect()
        }
    })
}

/// The names `simulator_stack` knows, for its error.
pub fn simulator_names() -> String {
    let pages: Vec<_> = PageId::ALL.iter().map(|id| id.slug()).collect();
    format!("settings, settings/{{{},search,catalogue,catalog-preset}}", pages.join(","))
}

/// Saves a change to the settings. A failure is logged and shown in a
/// toast; the next draw shows the stored value again.
fn save(store: &Store, cx: &mut EventCx, what_key: &str, change: impl FnOnce(&mut Settings)) -> bool {
    match store.update_settings(change) {
        Ok(_) => true,
        Err(e) => {
            log::error!("saving {what_key}: {e:#}");
            let msg = cx.l10n.fmt("settings-save-failed", &[("what", cx.l10n.t(what_key).into())]);
            cx.toast_error(msg);
            false
        }
    }
}

/// Deferred settings save for screens with repeating steppers: holds an edit
/// while a stepper repeats and flushes it once on lift, sleep, pop or quit,
/// while tracking `Store::settings_saves` so external saves can be noticed
/// without clobbering an in-progress hold.
pub(super) struct PendingSave<T = ()> {
    pending: Option<T>,
    seen: u64,
}

impl<T> PendingSave<T> {
    pub(super) fn new(store: &Store) -> Self {
        Self { pending: None, seen: store.settings_saves() }
    }

    pub(super) fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    pub(super) fn pending(&self) -> Option<&T> {
        self.pending.as_ref()
    }

    pub(super) fn mark(&mut self, value: T) {
        self.pending = Some(value);
    }

    /// True if settings were saved elsewhere while nothing is pending here.
    pub(super) fn changed_elsewhere(&mut self, store: &Store) -> bool {
        if self.pending.is_some() {
            return false;
        }
        let saves = store.settings_saves();
        if saves == self.seen {
            return false;
        }
        self.seen = saves;
        true
    }

    /// Saves immediately (not deferred), clearing any pending state.
    pub(super) fn save_now(
        &mut self,
        store: &Store,
        cx: &mut EventCx,
        what_key: &str,
        change: impl FnOnce(&mut Settings),
    ) -> bool {
        let ok = save(store, cx, what_key, change);
        self.pending = None;
        self.seen = store.settings_saves();
        ok
    }

    /// Flushes a pending save with toast on error. Returns `true` if nothing
    /// was pending or the save succeeded; `false` if the save failed.
    pub(super) fn flush(
        &mut self,
        store: &Store,
        cx: &mut EventCx,
        what_key: &str,
        change: impl FnOnce(T, &mut Settings),
    ) -> bool {
        let Some(value) = self.pending.take() else { return true };
        let ok = save(store, cx, what_key, |s| change(value, s));
        self.seen = store.settings_saves();
        ok
    }

    /// Flushes a pending save on sleep, logging any error.
    pub(super) fn flush_on_sleep(&mut self, store: &Store, label: &str, change: impl FnOnce(T, &mut Settings)) {
        let Some(value) = self.pending.take() else { return };
        if let Err(e) = store.update_settings(|s| change(value, s)) {
            log::warn!("saving {label}: {e:#}");
        }
        self.seen = store.settings_saves();
    }

    /// Flushes a pending save on quit, returning any error.
    pub(super) fn flush_on_quit(&mut self, store: &Store, change: impl FnOnce(T, &mut Settings)) -> anyhow::Result<()> {
        let Some(value) = self.pending.take() else { return Ok(()) };
        let res = store.update_settings(|s| change(value, s));
        self.seen = store.settings_saves();
        res.map(|_| ())
    }
}

/// How long ago `at` was (Unix seconds, as is `now`): "just now", "5 minutes
/// ago", "2 hours ago", then by the day.
fn ago(at: u64, now: u64, l10n: L10n) -> String {
    use crate::clock::LocalDateTime;
    match now.saturating_sub(at) {
        0..60 => l10n.t("sync-ago-just-now").into_owned(),
        s @ 60..3600 => l10n.count("sync-ago-minutes", (s / 60) as usize),
        s @ 3600..86_400 => l10n.count("sync-ago-hours", (s / 3600) as usize),
        _ => LocalDateTime::at(at).zip(LocalDateTime::at(now)).map_or_else(
            || l10n.t("sync-ago-earlier").into_owned(),
            |(at, now)| crate::screens::format::ago(at, now, l10n),
        ),
    }
}

/// When a label saying how long ago `at` was (Unix seconds, as is `now`)
/// can next change: at the next whole minute since `at`. A page showing
/// one ticks then, as its rows are built again only after a call into it.
fn relabel_due(at: u64, now: u64) -> std::time::Instant {
    std::time::Instant::now() + std::time::Duration::from_secs(60 - now.saturating_sub(at) % 60)
}

/// `parts` that are there, as the value of a row: "Recent books, stats".
fn listed(parts: impl IntoIterator<Item = Option<String>>) -> String {
    capitalised(&parts.into_iter().flatten().collect::<Vec<_>>().join(", "))
}

fn capitalised(line: &str) -> String {
    let mut chars = line.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// The problem report sheet and the panels for typing a DeepL key and the
/// text files' minimum size, for
/// `screens/fit_tests.rs`. Pages have their own sweep
/// (`every_page_fits_every_screen`).
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let mut samples = report::fit_samples(t, screen, text, l10n);
    samples.extend(translate::fit_samples(t, screen, text, l10n));
    samples.extend(text_files::fit_samples(t, screen, text, l10n));
    samples.extend(progress_sync::fit_samples(t, screen, text, l10n));
    samples.extend(crate::screens::downloads::fit_samples(t, screen, text, l10n));
    samples
}

#[cfg(test)]
mod tests;

/// Where the Dark mode panel shows its switch, for tests outside Settings.
#[cfg(test)]
pub(crate) fn dark_mode_switch(t: &Theme, screen: Rect, store: &Store) -> Rect {
    let mut settings = frame::SettingsFrame::at(t, screen, screen::tests::env(store), PageId::DarkMode);
    screen::tests::draw(&mut settings, t, screen);
    settings.control("dark_mode")
}
