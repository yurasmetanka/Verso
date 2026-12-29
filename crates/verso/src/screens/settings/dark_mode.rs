//! The Dark mode panel: the switch, how often it flashes, in three presets,
//! and the choices they set.
use std::borrow::Cow;

use crate::i18n::L10n;
use crate::screens::{Action, EventCx};
use crate::store::{DarkPictures, Settings, Store};

use super::PageId;
use super::model::{Page, Row, RowEvent, RowId, Section};

/// After how many pages a page is cleared in dark mode (`None` = as in light
/// mode, 0 = never).
const DARK_FLASH_CHOICES: [Option<u32>; 5] = [None, Some(6), Some(12), Some(24), Some(0)];
/// The width of Same as light mode, the one choice in words.
const AS_LIGHT_MM: f32 = 12.7;

const DARK_PICTURES: [DarkPictures; 3] = [DarkPictures::NoFlash, DarkPictures::Changed, DarkPictures::Full];

/// The dark mode page's settings, as it shows and changes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DarkSettings {
    page_flash: Option<u32>,
    chapter_flash: bool,
    pictures: DarkPictures,
    /// Set by the presets only: no row of its own.
    full_updates: bool,
}

impl DarkSettings {
    fn of(s: &Settings) -> Self {
        Self {
            page_flash: s.dark_page_flash,
            chapter_flash: s.dark_chapter_flash,
            pictures: s.dark_pictures,
            full_updates: s.dark_full_updates,
        }
    }

    fn apply(self, s: &mut Settings) {
        s.dark_page_flash = self.page_flash;
        s.dark_chapter_flash = self.chapter_flash;
        s.dark_pictures = self.pictures;
        s.dark_full_updates = self.full_updates;
    }

    /// The preset these settings match, if any. Full updates count only
    /// where they change something, with eclipse waveforms.
    fn preset(self, eclipse: bool) -> Option<usize> {
        let key = |s: Self| Self { full_updates: eclipse && s.full_updates, ..s };
        DARK_PRESETS.iter().position(|p| key(p.settings()) == key(self))
    }
}

/// A preset sets every field, full updates included.
struct DarkPreset {
    name_key: &'static str,
    page_flash: Option<u32>,
    chapter_flash: bool,
    pictures: DarkPictures,
    full_updates: bool,
}

impl DarkPreset {
    fn settings(&self) -> DarkSettings {
        DarkSettings {
            page_flash: self.page_flash,
            chapter_flash: self.chapter_flash,
            pictures: self.pictures,
            full_updates: self.full_updates,
        }
    }

    fn label(&self, l10n: L10n) -> Cow<'static, str> {
        l10n.t(self.name_key)
    }
}

const DARK_PRESETS: [DarkPreset; 3] = [
    DarkPreset {
        name_key: "dark-fewer",
        page_flash: Some(0),
        chapter_flash: false,
        pictures: DarkPictures::NoFlash,
        full_updates: false,
    },
    DarkPreset {
        name_key: "dark-preset-balanced",
        page_flash: None,
        chapter_flash: false,
        pictures: DarkPictures::Changed,
        full_updates: false,
    },
    DarkPreset {
        name_key: "dark-cleaner",
        page_flash: Some(12),
        chapter_flash: true,
        pictures: DarkPictures::Full,
        full_updates: true,
    },
];

/// Dark mode and how it refreshes the e-ink display: the switch, the preset the
/// choices match, and the choices. They wait, gray, while dark mode is off.
pub(super) struct DarkModePage {
    store: Store,
}

impl DarkModePage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for DarkModePage {
    fn id(&self) -> PageId {
        PageId::DarkMode
    }

    fn panel_mm(&self) -> f32 {
        super::panel::WIDE_MM
    }

    fn panel_title(&self, _l10n: L10n) -> Option<Cow<'static, str>> {
        None
    }

    fn sections(&self) -> Vec<Section> {
        let settings = self.store.settings();
        let l10n = self.store.l10n();
        let on = settings.dark_mode;
        let dark = DarkSettings::of(&settings);
        let preset = dark.preset(self.store.has_eclipse_waveforms());
        let clear = DARK_FLASH_CHOICES.map(|every| match every {
            None => l10n.t("dark-refresh-as-light"),
            Some(0) => l10n.t("dark-refresh-never"),
            Some(n) => n.to_string().into(),
        });
        vec![
            Section::new(vec![
                Row::switch("dark_mode", PageId::DarkMode.title(l10n), on)
                    .search(l10n.t("dark-use"))
                    .keywords(l10n.keywords("dark-kw-use")),
            ]),
            Section::labelled(
                l10n.t("dark-flashes"),
                vec![
                    Row::choice("preset", "", DARK_PRESETS.iter().map(|p| p.label(l10n)), preset)
                        .enabled(on)
                        .note(l10n.t("dark-flashes-note"))
                        .search(l10n.t("dark-flashes"))
                        .keywords(l10n.keywords("dark-kw-flashes")),
                ],
            ),
            Section::labelled(
                l10n.t("dark-clear-after"),
                vec![
                    // A number from a settings file edited by hand has no tile.
                    Row::choice(
                        "page_flash",
                        "",
                        clear,
                        DARK_FLASH_CHOICES.iter().position(|&every| every == dark.page_flash),
                    )
                    .first_wide(AS_LIGHT_MM)
                    .enabled(on)
                    .search(l10n.t("dark-clear-search"))
                    .keywords(l10n.keywords("dark-kw-refresh")),
                ],
            ),
            Section::labelled(
                l10n.t("dark-pictures"),
                vec![
                    Row::choice(
                        "pictures",
                        "",
                        [l10n.t("dark-pictures-no-flash"), l10n.t("dark-only-picture"), l10n.t("dark-pictures-screen")],
                        DARK_PICTURES.iter().position(|&p| p == dark.pictures),
                    )
                    .enabled(on)
                    .search(l10n.t("dark-pictures-search"))
                    .keywords(l10n.keywords("dark-kw-pictures")),
                    Row::switch("chapter_flash", l10n.t("dark-chapter-tile"), dark.chapter_flash)
                        .enabled(on)
                        .search(l10n.t("dark-chapter-flash-search")),
                ],
            ),
        ]
    }

    /// The switch sends the app to the other polarity. Of the refresh
    /// settings only a waveform change goes to the platform: the reader
    /// reads the cadence from the settings.
    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if let ("dark_mode", RowEvent::Switch(on)) = (id, event) {
            let saved = super::save(&self.store, cx, "settings-what-dark-mode", |s| s.dark_mode = on);
            return if saved { Action::DarkMode(on) } else { Action::None };
        }
        let before = self.store.settings();
        let mut dark = DarkSettings::of(&before);
        match (id, event) {
            ("preset", RowEvent::Choose(i)) => dark = DARK_PRESETS[i].settings(),
            ("page_flash", RowEvent::Choose(i)) => dark.page_flash = DARK_FLASH_CHOICES[i],
            ("chapter_flash", RowEvent::Switch(on)) => dark.chapter_flash = on,
            ("pictures", RowEvent::Choose(i)) => dark.pictures = DARK_PICTURES[i],
            _ => return Action::None,
        }
        let saved = super::save(&self.store, cx, "settings-what-dark-mode", |s| dark.apply(s));
        let after = self.store.settings().dark_refresh();
        if saved && after != before.dark_refresh() { Action::DarkRefresh(after) } else { Action::None }
    }
}
