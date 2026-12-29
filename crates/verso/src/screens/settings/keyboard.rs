//! The Keyboard languages panel: a tile per layout, as the keyboard's own globe
//! key shows them. The last one on can't be switched off.
use crate::i18n::L10n;
use crate::screens::{Action, EventCx};
use crate::store::{Settings, Store};
use crate::ui::widgets::{KeyboardLayout, with_layout};

use super::model::{Page, Row, RowEvent, RowId, Section};
use super::{PageId, save};

/// The layouts' names, in the keyboard's order.
pub(super) fn summary(s: &Settings, l10n: L10n) -> String {
    crate::screens::format::comma_list(s.keyboard_layouts.iter().map(|l| l.name().to_owned()), l10n)
}

pub(super) struct KeyboardLayoutsPage {
    store: Store,
}

impl KeyboardLayoutsPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

/// A layout's row.
fn layout_row(layout: KeyboardLayout) -> RowId {
    match layout {
        KeyboardLayout::En => "en",
        KeyboardLayout::De => "de",
        KeyboardLayout::Es => "es",
        KeyboardLayout::Da => "da",
        KeyboardLayout::No => "no",
        KeyboardLayout::Sv => "sv",
        KeyboardLayout::Ru => "ru",
        KeyboardLayout::Uk => "uk",
        KeyboardLayout::Ar => "ar",
        KeyboardLayout::He => "he",
    }
}

impl Page for KeyboardLayoutsPage {
    fn id(&self) -> PageId {
        PageId::KeyboardLayouts
    }

    fn panel_mm(&self) -> f32 {
        super::panel::WIDE_MM
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let on = self.store.settings().keyboard_layouts;
        let words = l10n.keywords("keyboard-kw-layout");
        let tiles = KeyboardLayout::LISTED.map(|layout| {
            Row::switch(layout_row(layout), layout.name(), on.contains(&layout)).half().keywords(words.clone())
        });
        let note = Row::text("note", l10n.t("keyboard-languages-note"));
        vec![Section::new(tiles.into_iter().chain([note]).collect())]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let layout = KeyboardLayout::LISTED.into_iter().find(|&layout| layout_row(layout) == id);
        if let (Some(layout), RowEvent::Switch(on)) = (layout, event) {
            save(&self.store, cx, |s| {
                s.keyboard_layouts = with_layout(&s.keyboard_layouts, layout, on);
            });
        }
        Action::None
    }
}
