//! The General tab, and its panels Your hand and Language.
use std::borrow::Cow;

use crate::i18n::{self, L10n};
use crate::screens::{Action, EventCx};
use crate::store::{Hand, Store, TapZones};

use super::model::{Page, Row, RowEvent, RowId, Section};
use super::{PageId, save};

pub(super) struct GeneralPage {
    store: Store,
}

impl GeneralPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for GeneralPage {
    fn id(&self) -> PageId {
        PageId::General
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.store;
        let s = store.settings();
        let l10n = store.l10n();
        let font_line = match s.ui_font.as_ref().filter(|_| store.ui_font_failed()) {
            Some(missing) => l10n.fmt("interface-font-not-found", &[("font", missing.name.as_str().into())]),
            None => l10n.t("interface-font-note").into_owned(),
        };
        vec![Section::new(vec![
            PageId::Hand.link("hand", store),
            PageId::TopDrawer.link("top_drawer", store),
            PageId::Wifi.link("wifi", store),
            PageId::Language.link("language", store),
            PageId::KeyboardLayouts.link("keyboard", store),
            PageId::InterfaceFont.link("ui_font", store).sub(font_line),
            Row::switch("confirm_exit", l10n.t("general-ask-exit"), s.confirm_exit)
                .keywords(l10n.keywords("advanced-kw-confirm-exit")),
            PageId::Advanced.link("advanced", store),
            PageId::Updates.link("updates", store).dot(store.updates().status().update().is_some()),
            PageId::Help.link("help", store),
            Row::action("exit", l10n.t("tile-exit")).keywords(l10n.keywords("general-kw-exit")),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("confirm_exit", RowEvent::Switch(on)) => {
                save(&self.store, cx, |s| s.confirm_exit = on);
            }
            // As the tile in quick settings, which can be taken out.
            ("exit", RowEvent::Tap) => return Action::Exit,
            _ => {}
        }
        Action::None
    }
}

const HANDS: [Hand; 2] = [Hand::Left, Hand::Right];

pub(super) fn hand_label(hand: Hand, l10n: L10n) -> Cow<'static, str> {
    l10n.t(match hand {
        Hand::Left => "hand-left",
        Hand::Right => "hand-right",
    })
}

/// The hand that holds the device: the side panels open on, and which way round
/// the tap areas are.
pub(super) struct HandPage {
    store: Store,
}

impl HandPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for HandPage {
    fn id(&self) -> PageId {
        PageId::Hand
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let s = self.store.settings();
        let names = HANDS.map(|hand| hand_label(hand, l10n));
        // Half is the same for both hands.
        let follow = s.tap_turns && s.tap_zones != TapZones::Halves;
        let note = l10n.t(if follow { "hand-note" } else { "hand-note-panels" });
        vec![Section::new(vec![Row::choice("hand", "", names, HANDS.iter().position(|&h| h == s.hand())).note(note)])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if let ("hand", RowEvent::Choose(i)) = (id, event) {
            save(&self.store, cx, |s| s.set_hand(HANDS[i]));
        }
        Action::None
    }
}

/// The order of the languages' tiles; one that isn't here comes after them.
const LANGUAGES: [&str; 11] = ["en", "uk", "de", "pl", "ca", "pt-BR", "pt-PT", "bg", "es", "fr", "tr"];

fn languages() -> Vec<L10n> {
    let mut all = i18n::locales().to_vec();
    all.sort_by_key(|language| LANGUAGES.iter().position(|&code| code == language.code()).unwrap_or(LANGUAGES.len()));
    all
}

/// A language's own name, short enough for half a panel.
pub(super) fn language_name(language: L10n) -> &'static str {
    match language.code() {
        "pt-BR" => "Português (BR)",
        "pt-PT" => "Português (PT)",
        _ => language.name(),
    }
}

/// The interface's languages, each in its own words. A tap changes everything
/// at once, and the app comes back to this panel.
pub(super) struct LanguagePage {
    store: Store,
}

impl LanguagePage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for LanguagePage {
    fn id(&self) -> PageId {
        PageId::Language
    }

    fn panel_mm(&self) -> f32 {
        super::panel::WIDE_MM
    }

    fn sections(&self) -> Vec<Section> {
        let current = self.store.l10n();
        let languages = languages();
        let names = languages.iter().map(|&language| language_name(language));
        vec![Section::new(vec![
            Row::choice("language", "", names, languages.iter().position(|&language| language == current)).columns(2),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if let ("language", RowEvent::Choose(i)) = (id, event)
            && let Some(&language) = languages().get(i)
            && language != self.store.l10n()
            && save(&self.store, cx, |s| s.set_language(language.code()))
        {
            return Action::Language;
        }
        Action::None
    }
}
