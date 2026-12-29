//! Advanced, one step behind General: how text is shaped (a panel, `ShapingPage`)
//! and hinted, hanging punctuation, when books are prepared ahead (a panel,
//! `PrelayoutPage`), stopping the Kindle Store (on Kindles; the launcher reads
//! it), SSH, and in developer mode the Developer screen.
use std::borrow::Cow;
use std::time::Instant;

use crate::document::{FontHinting, TextShaping};
use crate::i18n::L10n;
use crate::screens::developer::DeveloperScreen;
use crate::screens::{Action, EventCx};
use crate::store::{PrelayoutMode, Store};

use super::model::{Page, Row, RowEvent, RowId, Section};
use super::wifi::Net;
use super::{Env, PageId, save};

const PRELAYOUT_MODES: [PrelayoutMode; 3] = [PrelayoutMode::Automatic, PrelayoutMode::ChargingOnly, PrelayoutMode::Off];

pub(super) fn shaping_label(shaping: TextShaping, l10n: L10n) -> Cow<'static, str> {
    l10n.t(match shaping {
        TextShaping::Full => "letters-best",
        TextShaping::Light => "letters-normal",
        TextShaping::FreeType => "letters-fast",
    })
}

pub(super) fn prelayout_label(mode: PrelayoutMode, l10n: L10n) -> Cow<'static, str> {
    l10n.t(match mode {
        PrelayoutMode::Automatic => "advanced-prelayout-auto",
        PrelayoutMode::ChargingOnly => "advanced-prelayout-charging",
        PrelayoutMode::Off => "switch-off",
    })
}

/// The Kindle Store setting only means something to the Kindle launcher.
fn on_kindle() -> bool {
    crate::platform::device_name() == "Kindle"
}

pub(super) struct AdvancedPage {
    env: Env,
    net: Net,
}

impl AdvancedPage {
    pub(super) fn new(env: Env, opened: bool) -> Self {
        Self { net: Net::new(env.clone(), opened), env }
    }

    #[cfg(test)]
    pub(super) fn net(&self) -> &Net {
        &self.net
    }
}

impl Page for AdvancedPage {
    fn id(&self) -> PageId {
        PageId::Advanced
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let s = store.settings();
        let l10n = store.l10n();
        let mut rows = vec![
            Row::text("note", l10n.t("advanced-note")),
            PageId::Shaping.link("shaping", store),
            Row::switch("hinting", l10n.t("advanced-sharper"), s.font_hinting == FontHinting::FontsOwn)
                .note(l10n.t("advanced-sharper-note"))
                .keywords(l10n.keywords("display-kw-hinting")),
            Row::switch("hanging", l10n.t("advanced-hanging"), s.hanging_punctuation)
                .note(l10n.t("advanced-hanging-line"))
                .keywords(l10n.keywords("advanced-kw-hanging")),
            PageId::Prelayout.link("prelayout", store),
        ];
        if on_kindle() {
            rows.push(
                Row::switch("stop_kindle_store", l10n.t("advanced-kindle-store"), s.stop_kindle_store)
                    .note(l10n.t("advanced-kindle-store-line"))
                    .keywords(l10n.keywords("advanced-kw-kindle-store")),
            );
        }
        rows.push(
            Row::switch("ssh", "SSH", self.net.ssh_on())
                .note(self.net.ssh_note(l10n))
                .enabled(self.net.ssh_available())
                .keywords(l10n.keywords("wifi-kw-ssh")),
        );
        if s.developer {
            rows.push(
                Row::link("developer", l10n.t("advanced-developer")).keywords(l10n.keywords("advanced-kw-developer")),
            );
        }
        vec![Section::new(rows)]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.env.store;
        match (id, event) {
            ("hinting", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-sharper", |s| {
                    s.font_hinting = if on { FontHinting::FontsOwn } else { FontHinting::Automatic }
                });
            }
            ("hanging", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-hanging", |s| s.hanging_punctuation = on);
            }
            ("stop_kindle_store", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-kindle-store", |s| s.stop_kindle_store = on);
            }
            ("ssh", RowEvent::Switch(on)) => self.net.set_ssh(on, cx),
            ("developer", RowEvent::Tap) => {
                return Action::Push(Box::new(DeveloperScreen::new(cx.theme, cx.screen, cx.l10n)));
            }
            _ => {}
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.net.on_background(cx);
    }

    fn deadline(&self) -> Option<Instant> {
        self.net.deadline()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        self.net.on_tick(cx);
        Action::None
    }

    fn on_sleep(&mut self) {
        self.net.on_sleep();
    }

    fn busy(&self) -> bool {
        self.net.switching()
    }

    fn can_auto_turn(&self) -> bool {
        !self.net.switching()
    }
}

pub(super) struct ShapingPage {
    store: Store,
}

impl ShapingPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for ShapingPage {
    fn id(&self) -> PageId {
        PageId::Shaping
    }

    fn panel_mm(&self) -> f32 {
        super::panel::WIDE_MM
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let current = self.store.settings().text_shaping;
        let names = TextShaping::ALL.map(|shaping| shaping_label(shaping, l10n));
        let notes = TextShaping::ALL.map(|shaping| {
            l10n.t(match shaping {
                TextShaping::Full => "letters-best-note",
                TextShaping::Light => "letters-normal-note",
                TextShaping::FreeType => "letters-fast-note",
            })
        });
        vec![Section::new(vec![
            Row::choice("shaping", "", names, TextShaping::ALL.iter().position(|&shaping| shaping == current))
                .option_notes(notes),
            Row::text("next_book", l10n.t("shaping-next-book")),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if let ("shaping", RowEvent::Choose(i)) = (id, event) {
            save(&self.store, cx, "settings-what-letters", |s| s.text_shaping = TextShaping::ALL[i]);
        }
        Action::None
    }
}

pub(super) struct PrelayoutPage {
    store: Store,
}

impl PrelayoutPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for PrelayoutPage {
    fn id(&self) -> PageId {
        PageId::Prelayout
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let current = self.store.settings().prelayout;
        vec![Section::new(vec![
            Row::choice(
                "prelayout",
                "",
                PRELAYOUT_MODES.map(|mode| prelayout_label(mode, l10n)),
                PRELAYOUT_MODES.iter().position(|&mode| mode == current),
            )
            .columns(1)
            .note(l10n.t("advanced-prepare-note")),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("prelayout", RowEvent::Choose(i))
                if save(&self.store, cx, "settings-what-prelayout", |s| s.prelayout = PRELAYOUT_MODES[i]) =>
            {
                Action::PrelayoutChanged
            }
            _ => Action::None,
        }
    }
}
