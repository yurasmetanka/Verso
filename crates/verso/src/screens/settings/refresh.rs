//! Clear the page: how often the whole screen flashes to clear ghosting,
//! counted in book pages (`page_flash`, the reader's own cadence) and in screen
//! changes outside the reader (`screen_flash`, the app's: a screen opened or
//! closed, a page of a list).
use std::borrow::Cow;

use crate::i18n::L10n;
use crate::screens::{Action, EventCx};
use crate::store::{Settings, Store};

use super::model::{Page, Row, RowEvent, RowId, Section};
use super::{PageId, save};

/// Full-flash intervals offered for both counts (0 = never).
const FLASH_CHOICES: [u32; 5] = [1, 3, 6, 12, 0];

/// `choices` as their tiles say them.
pub(super) fn flash_names(choices: &[u32], l10n: L10n) -> Vec<Cow<'static, str>> {
    let name = |&every: &u32| match every {
        0 => l10n.t("dark-refresh-never"),
        n => n.to_string().into(),
    };
    choices.iter().map(name).collect()
}

/// The row's value: "Every 6 pages", whatever number is saved.
pub(super) fn summary(s: &Settings, l10n: L10n) -> String {
    match s.page_flash {
        0 => l10n.t("dark-refresh-never").into_owned(),
        1 => l10n.t("display-refresh-every-page").into_owned(),
        n => l10n.count("refresh-every-pages", n as usize),
    }
}

pub(super) struct RefreshPage {
    store: Store,
}

impl RefreshPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for RefreshPage {
    fn id(&self) -> PageId {
        PageId::Refresh
    }

    fn panel_mm(&self) -> f32 {
        super::panel::WIDE_MM
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.store.settings();
        let l10n = self.store.l10n();
        // A number from a settings file edited by hand has no tile.
        let choice = |id, every: u32| {
            Row::choice(id, "", flash_names(&FLASH_CHOICES, l10n), FLASH_CHOICES.iter().position(|&n| n == every))
                .keywords(l10n.keywords("display-kw-flash"))
        };
        let mut sections = vec![
            Section::new(vec![Row::text("note", l10n.t("refresh-clear-note"))]),
            Section::labelled(
                l10n.t("refresh-books-label"),
                vec![choice("pages", s.page_flash).search(l10n.t("refresh-books-search"))],
            ),
            Section::labelled(
                l10n.t("refresh-lists-label"),
                vec![choice("screens", s.screen_flash).search(l10n.t("refresh-lists-search"))],
            ),
        ];
        if self.store.has_page_animation() {
            sections.push(Section::new(vec![
                Row::switch("swipe_flashes", l10n.t("refresh-swipe-tile"), s.swipe_flashes)
                    .search(l10n.t("refresh-swipe-search"))
                    .keywords(l10n.keywords("refresh-kw-swipe-flashes")),
            ]));
        }
        sections
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("pages", RowEvent::Choose(i)) => {
                save(&self.store, cx, "settings-what-page-refresh", |s| s.page_flash = FLASH_CHOICES[i]);
            }
            ("swipe_flashes", RowEvent::Switch(on)) => {
                save(&self.store, cx, "settings-what-swipe-flashes", |s| s.swipe_flashes = on);
            }
            ("screens", RowEvent::Choose(i)) => {
                save(&self.store, cx, "settings-what-screen-refresh", |s| s.screen_flash = FLASH_CHOICES[i]);
            }
            _ => {}
        }
        Action::None
    }
}
