//! The Screen tab, whose second part is what shows while the Kindle sleeps
//! (`sleep`), and its Rotation panel: the four sides (on Kindles with a
//! motion sensor also which of them it turns to by itself).
use std::borrow::Cow;

use crate::gfx::{ColorMode, Icon};
use crate::i18n::L10n;
use crate::platform::Orientation;
use crate::screens::format;
use crate::screens::{Action, EventCx};
use crate::store::{AutoRotate, Store};

use super::model::{Face, Page, Row, RowEvent, RowId, Section};
use super::{PageId, save};

pub(super) struct ScreenPage {
    store: Store,
}

impl ScreenPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for ScreenPage {
    fn id(&self) -> PageId {
        PageId::Screen
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.store;
        let l10n = store.l10n();
        let mut rows = vec![PageId::DarkMode.link("dark_mode", store), PageId::Refresh.link("refresh", store)];
        if store.color_mode() == ColorMode::Gray8 {
            rows.push(
                Row::switch("deep_blacks", l10n.t("interface-deep-blacks"), store.settings().deep_blacks)
                    .note(l10n.t("interface-deep-blacks-note"))
                    .keywords(l10n.keywords("interface-kw-deep-blacks")),
            );
        }
        rows.extend([PageId::Rotation.link("rotation", store)]);
        vec![Section::new(rows), super::sleep::section(store)]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if let ("deep_blacks", RowEvent::Switch(on)) = (id, event) {
            save(&self.store, cx, "settings-what-deep-blacks", |s| s.deep_blacks = on);
        }
        Action::None
    }
}

/// The sides, in the order of the panel here and the one in quick settings.
pub(in crate::screens) const SIDES: [(Orientation, &str, Icon); 4] = [
    (Orientation::Portrait, "orientation-portrait", Icon::Portrait),
    (Orientation::PortraitFlipped, "rotation-upside-down", Icon::PortraitFlipped),
    (Orientation::Landscape, "rotation-left-up", Icon::LandscapeFlipped),
    (Orientation::LandscapeFlipped, "rotation-right-up", Icon::Landscape),
];

/// The side that is up, or that the Kindle turns by itself.
pub(super) fn rotation_summary(store: &Store) -> String {
    let l10n = store.l10n();
    if store.has_accelerometer() && store.settings().auto_rotate.is_on() {
        return l10n.t("rotation-auto-rotate").into_owned();
    }
    let shown = store.orientation();
    SIDES.iter().find(|side| side.0 == shown).map(|side| l10n.t(side.1).into_owned()).unwrap_or_default()
}

pub(super) struct RotationPage {
    store: Store,
}

impl RotationPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }

    fn turns_itself(&self) -> bool {
        self.store.has_accelerometer() && self.store.settings().auto_rotate.is_on()
    }
}

fn auto_rotate_names(l10n: L10n) -> [Cow<'static, str>; 4] {
    AutoRotate::ALL.map(|mode| format::auto_rotate_label(mode, l10n))
}

impl Page for RotationPage {
    fn id(&self) -> PageId {
        PageId::Rotation
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let shown = self.store.orientation();
        // While it turns by itself, no side is chosen.
        let selected = SIDES.iter().position(|side| side.0 == shown && !self.turns_itself());
        let device = crate::platform::device_name();
        let mut sections = vec![Section::new(vec![
            Row::choice("orientation", "", SIDES.map(|side| l10n.t(side.1)), selected)
                .faces(SIDES.map(|side| Face::Icon(side.2)))
                .columns(2)
                .note(l10n.fmt("rotation-left-up-note", &[("device", device.into())]))
                .search(l10n.t("display-orientation"))
                .keywords(l10n.keywords("display-kw-orientation")),
        ])];
        if self.store.has_accelerometer() {
            let mode = self.store.settings().auto_rotate;
            sections.push(Section::labelled(
                l10n.t("rotation-auto-rotate"),
                vec![
                    Row::choice(
                        "auto_rotate",
                        "",
                        auto_rotate_names(l10n),
                        AutoRotate::ALL.iter().position(|&m| m == mode),
                    )
                    .columns(2)
                    .note(l10n.t("display-auto-rotate-note"))
                    .search(l10n.t("rotation-auto-rotate"))
                    .keywords(l10n.keywords("display-kw-auto-rotate")),
                ],
            ));
        }
        sections
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.store;
        match (id, event) {
            // A side locks the screen that way.
            ("orientation", RowEvent::Choose(i)) => {
                let orientation = SIDES[i].0;
                if orientation == store.orientation() && !self.turns_itself() {
                    return Action::None;
                }
                let saved = save(store, cx, "settings-what-orientation", |s| {
                    s.orientation = orientation;
                    s.auto_rotate = AutoRotate::Off;
                });
                if saved { Action::Orientation(orientation) } else { Action::None }
            }
            ("auto_rotate", RowEvent::Choose(i)) => {
                // Off locks the screen where it is now.
                let (mode, shown) = (AutoRotate::ALL[i], store.orientation());
                let saved = save(store, cx, "settings-what-auto-rotate", |s| {
                    s.auto_rotate = mode;
                    if !mode.is_on() {
                        s.orientation = shown;
                    }
                });
                if saved { Action::AutoRotate(mode) } else { Action::None }
            }
            _ => Action::None,
        }
    }
}
