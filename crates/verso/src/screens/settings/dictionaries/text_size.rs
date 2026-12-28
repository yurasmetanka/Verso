//! The size of the text in a lookup: the book's, or one of its own.

use crate::i18n::L10n;
use crate::screens::dictionary::TextSize;
use crate::screens::settings::model::{Page, Row, RowEvent, RowId, Section};
use crate::screens::settings::{PageId, PendingSave, save};
use crate::screens::{Action, EventCx};
use crate::store::{Settings, Store};
use crate::ui::widgets::Step;

/// Its row's value: the size chosen, if one is.
pub(in crate::screens::settings) fn summary(s: &Settings, l10n: L10n) -> String {
    match s.dictionary_size_pt {
        Some(pt) => l10n.fmt("text-sheet-pt", &[("value", pt.into())]),
        None => l10n.t("dicts-lookup-same-size").into_owned(),
    }
}

pub(in crate::screens::settings) struct TextSizePage {
    store: Store,
    /// The size stepped to while − or + is held.
    size: PendingSave<i32>,
}

fn save_size(pt: i32, s: &mut Settings) {
    s.dictionary_size_pt = Some(pt);
}

impl TextSizePage {
    pub(in crate::screens::settings) fn new(store: Store) -> Self {
        Self { size: PendingSave::new(&store), store }
    }

    fn size(&self) -> TextSize {
        let s = self.store.settings();
        let fixed = self.size.pending().copied().or(s.dictionary_size_pt);
        TextSize { fixed, automatic: s.typography.companion_pt() }
    }
}

impl Page for TextSizePage {
    fn id(&self) -> PageId {
        PageId::LookupSize
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let (size, range) = (self.size(), Settings::DICTIONARY_SIZE);
        let value = l10n.fmt("text-sheet-pt", &[("value", size.pt().into())]);
        let can = (size.pt() > range.min, size.pt() < range.max);
        vec![Section::new(vec![
            Row::switch("same_size", l10n.t("dicts-lookup-same-size"), size.fixed.is_none())
                .search(l10n.t("dicts-lookup-same-search")),
            // The panel itself is found by this name.
            Row::stepper("size", l10n.t("dicts-card-text-size"), value, can).search(""),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("same_size", RowEvent::Switch(same)) => {
                let fixed = (!same).then(|| self.size().pt());
                save(&self.store, cx, "settings-what-lookup-size", |s| s.dictionary_size_pt = fixed);
            }
            ("size", RowEvent::Step(step)) => {
                self.size.mark(Settings::DICTIONARY_SIZE.next(self.size().pt(), step == Step::More));
            }
            ("size", RowEvent::Release) => {
                self.size.flush(&self.store, cx, "settings-what-lookup-size", save_size);
            }
            _ => {}
        }
        Action::None
    }

    fn on_sleep(&mut self) {
        self.size.flush_on_sleep(&self.store, "lookup text size", save_size);
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        match cx {
            Some(cx) => {
                self.size.flush(&self.store, cx, "settings-what-lookup-size", save_size);
                Ok(())
            }
            None => self.size.flush_on_quit(&self.store, save_size),
        }
    }

    fn can_auto_turn(&self) -> bool {
        !self.size.is_pending()
    }
}
