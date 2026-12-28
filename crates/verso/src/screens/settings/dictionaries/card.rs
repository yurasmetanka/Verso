//! The small card that opens over a page with a word's definition: where it
//! opens, and the size of its text.

use crate::i18n::L10n;
use crate::screens::dictionary::TextSize;
use crate::screens::settings::model::{Page, Row, RowEvent, RowId, Section};
use crate::screens::settings::{PageId, PendingSave, save};
use crate::screens::{Action, EventCx};
use crate::store::{Settings, Store};
use crate::ui::widgets::Step;

fn place_name(at_bottom: bool, l10n: L10n) -> std::borrow::Cow<'static, str> {
    l10n.t(if at_bottom { "dicts-card-bottom" } else { "dicts-card-by-word" })
}

/// Its row's value: where it opens.
pub(in crate::screens::settings) fn summary(s: &Settings, l10n: L10n) -> String {
    place_name(s.dictionary_at_bottom, l10n).into_owned()
}

pub(in crate::screens::settings) struct CardPage {
    store: Store,
    /// The size stepped to while − or + is held.
    size: PendingSave<i32>,
}

fn save_size(pt: i32, s: &mut Settings) {
    s.dictionary_size_pt = Some(pt);
}

impl CardPage {
    pub(in crate::screens::settings) fn new(store: Store) -> Self {
        Self { size: PendingSave::new(&store), store }
    }

    fn size(&self) -> TextSize {
        let s = self.store.settings();
        let fixed = self.size.pending().copied().or(s.dictionary_size_pt);
        TextSize { fixed, automatic: s.typography.companion_pt() }
    }
}

impl Page for CardPage {
    fn id(&self) -> PageId {
        PageId::SmallCard
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let at_bottom = self.store.settings().dictionary_at_bottom;
        let (size, range) = (self.size(), Settings::DICTIONARY_SIZE);
        let value = l10n.fmt("text-sheet-pt", &[("value", size.pt().into())]);
        let places = [false, true].map(|bottom| place_name(bottom, l10n));
        vec![
            Section::new(vec![
                Row::choice("place", l10n.t("dicts-small-card"), places, Some(usize::from(at_bottom)))
                    .search(l10n.t("dicts-card-place-search")),
            ]),
            Section::labelled(
                l10n.t("dicts-card-text-size"),
                vec![
                    Row::switch("same_size", l10n.t("dicts-card-same-size"), size.fixed.is_none())
                        .search(l10n.t("dicts-card-same-search")),
                    Row::stepper(
                        "size",
                        l10n.t("dicts-card-text-size"),
                        value,
                        (size.pt() > range.min, size.pt() < range.max),
                    )
                    .search(l10n.t("dicts-card-size-search")),
                ],
            ),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("place", RowEvent::Choose(i)) => {
                save(&self.store, cx, "settings-what-small-card", |s| s.dictionary_at_bottom = i == 1);
            }
            ("same_size", RowEvent::Switch(same)) => {
                let fixed = (!same).then(|| self.size().pt());
                save(&self.store, cx, "settings-what-small-card", |s| s.dictionary_size_pt = fixed);
            }
            ("size", RowEvent::Step(step)) => {
                self.size.mark(Settings::DICTIONARY_SIZE.next(self.size().pt(), step == Step::More));
            }
            ("size", RowEvent::Release) => {
                self.size.flush(&self.store, cx, "settings-what-small-card", save_size);
            }
            _ => {}
        }
        Action::None
    }

    fn on_sleep(&mut self) {
        self.size.flush_on_sleep(&self.store, "small card text size", save_size);
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        match cx {
            Some(cx) => {
                self.size.flush(&self.store, cx, "settings-what-small-card", save_size);
                Ok(())
            }
            None => self.size.flush_on_quit(&self.store, save_size),
        }
    }

    fn can_auto_turn(&self) -> bool {
        !self.size.is_pending()
    }
}
