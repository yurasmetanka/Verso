//! One dictionary: on or off, a step up or down for those who don't drag it,
//! where it is from, and Delete. It shares the shelf of the page it is over.

use std::borrow::Cow;

use crate::dictionary::Dictionary;
use crate::dictionary::sets::{DEFAULT, Edit};
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::screens::settings::get_more::{credits, languages};
use crate::screens::settings::model::{Next, Page, Row, RowEvent, RowId, Section};
use crate::screens::settings::overlay::{Answer, Overlay};
use crate::screens::settings::{Env, PageId, SettingsScreen};
use crate::screens::stats::grouped;
use crate::screens::{Action, EventCx};
use crate::ui::widgets::ButtonKind;

use super::row_of;
use super::shelf::{Item, Shared, Shelf};

pub(in crate::screens::settings) struct DictionaryPanel {
    env: Env,
    shelf: Shared,
    dictionary: String,
    over: Overlay,
    /// It is being deleted from here, so going is no news.
    deleting: bool,
    next: Option<Next>,
}

impl DictionaryPanel {
    pub(super) fn new(env: Env, shelf: Shared, dictionary: &str) -> Self {
        let dictionary = dictionary.to_owned();
        Self { env, shelf, dictionary, over: Overlay::default(), deleting: false, next: None }
    }

    /// The panel of `dictionary` in `set`, with nothing under it to share.
    pub(in crate::screens::settings) fn alone(env: Env, set: &str, dictionary: &str, opened: bool) -> Self {
        Self::new(env.clone(), Shelf::new(env, set, opened), dictionary)
    }

    /// "English. 147,306 words. From Get more."
    fn about(&self, shelf: &Shelf, d: &Dictionary, l10n: L10n) -> String {
        let pack = shelf.pack(d);
        let words = d.word_count.map(|count| {
            let shown = grouped(count.into(), l10n);
            l10n.fmt("dicts-words", &[("count", (count as usize).into()), ("shown", shown.into())])
        });
        let from = if shelf.is_downloaded(d) {
            l10n.t("dicts-from-get-more").into_owned()
        } else {
            l10n.fmt("dicts-in-folder", &[("folder", d.location(&shelf.sources).into())])
        };
        let language = pack.map(|pack| format!("{}.", languages(pack, l10n)));
        language.into_iter().chain(words).chain([from]).collect::<Vec<_>>().join(" ")
    }

    fn details(&self, l10n: L10n) -> Option<(String, String)> {
        let shelf = self.shelf.borrow();
        let d = match shelf.item(&self.dictionary)? {
            Item::Found(d) => d,
            Item::Missing { id, .. } => {
                let text = format!("{id}\n\n{}", l10n.t("dicts-missing-details"));
                return Some((l10n.t("dicts-missing-title").into_owned(), text));
            }
        };
        let read = match &d.error {
            None => l10n.t("dicts-no-read-error").into_owned(),
            Some(e) => format!("{}\n{e}", l10n.t("dicts-detail-read-error")),
        };
        let mut text = format!(
            "{}\n\n{}\n{}\n\n{}\n{}\n\n{read}",
            d.name,
            l10n.t("dicts-detail-source"),
            d.location(&shelf.sources),
            l10n.t("dicts-detail-source-path"),
            d.path.display(),
        );
        if let Some(pack) = shelf.pack(d) {
            let from = l10n.fmt("dicts-detail-from-get-more", &[("name", pack.name.as_str().into())]);
            text.push_str(&format!("\n\n{from}\n\n{}", credits(pack, l10n)));
        }
        Some((l10n.t("dicts-details-title").into_owned(), text))
    }

    fn ask_delete(&mut self, cx: &EventCx) {
        let shelf = self.shelf.borrow();
        let Some(Item::Found(d)) = shelf.item(&self.dictionary) else { return };
        let message =
            if shelf.is_downloaded(d) { "dicts-delete-pack-message" } else { "dicts-delete-dictionary-message" };
        let message = cx.l10n.fmt(message, &[("name", d.name.as_str().into())]);
        self.over.ask_removal(cx.l10n.t("dicts-delete-dictionary-title"), message, "common-delete", cx);
    }

    /// Closes once its dictionary is gone.
    fn follow(&mut self, cx: &mut EventCx) {
        let shelf = self.shelf.borrow();
        if !shelf.is_deleting() && shelf.loaded && shelf.item(&self.dictionary).is_none() {
            if !self.deleting {
                cx.toast(cx.l10n.t("dicts-unavailable"), None);
            }
            self.next = Some(Next::Back);
        }
        self.deleting &= shelf.is_deleting() || shelf.is_pending();
    }
}

impl Page for DictionaryPanel {
    fn id(&self) -> PageId {
        PageId::Lookup
    }

    fn screen_name(&self) -> &'static str {
        "Dictionary"
    }

    fn relayout_screen(&self) -> SettingsScreen {
        let set = self.shelf.borrow().set.clone();
        SettingsScreen::Dictionary { set, dictionary: self.dictionary.clone() }
    }

    fn up(&self) -> Option<SettingsScreen> {
        let set = &self.shelf.borrow().set;
        Some(if set == DEFAULT { PageId::Lookup.into() } else { SettingsScreen::DictionarySet(set.clone()) })
    }

    fn panel_title(&self, _l10n: L10n) -> Option<Cow<'static, str>> {
        let shelf = self.shelf.borrow();
        Some(shelf.item(&self.dictionary).map_or(&*self.dictionary, Item::name).to_owned().into())
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let shelf = self.shelf.borrow();
        let Some(item) = shelf.item(&self.dictionary) else {
            return vec![Section::new(vec![Row::text("checking", l10n.t("dicts-note-checking"))])];
        };
        let still = !shelf.is_deleting();
        let on = item.is_on();
        let mut rows = Vec::new();
        let switch = Row::switch("on", l10n.t(if on { "switch-on" } else { "switch-off" }), on).enabled(still);
        match item {
            Item::Found(d) => {
                rows.push(switch.note(self.about(&shelf, d, l10n)));
                if d.error.is_some() {
                    let retry = l10n.t("dicts-retry-reading");
                    rows.push(Row::button("retry", retry, ButtonKind::Secondary).enabled(still && !shelf.is_pending()));
                }
            }
            Item::Missing { .. } => rows.push(switch.note(l10n.t("dicts-missing-note"))),
        }
        if let Some((at, count)) = shelf.rank(item.id()).filter(|(_, count)| *count > 1) {
            let step = |id, name: &str, can: bool| {
                Row::button(id, l10n.t(name), ButtonKind::Secondary).half().enabled(still && can)
            };
            rows.push(step("up", "dicts-move-up", at > 0));
            rows.push(step("down", "dicts-move-down", at + 1 < count));
        }
        let button =
            |id, name: &str, icon| Row::button(id, l10n.t(name), ButtonKind::Secondary).icon(icon).enabled(still);
        rows.push(button("details", "dicts-details", Icon::Info));
        match item {
            Item::Found(d) if shelf.can_delete(d) => {
                let name = if shelf.deletes(&d.id) { "dicts-deleting" } else { "dicts-delete" };
                rows.push(button("delete", name, Icon::Trash));
            }
            Item::Found(_) => {}
            Item::Missing { .. } => rows.push(button("forget", "dicts-forget-it", Icon::Trash)),
        }
        vec![Section::new(rows)]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let (set, dictionary) = (self.shelf.borrow().set.clone(), self.dictionary.clone());
        match (id, event) {
            ("on", RowEvent::Switch(on)) => {
                self.shelf.borrow_mut().edit(Edit::Disabled { set, dictionary, disabled: !on }, cx);
            }
            ("up" | "down", _) => {
                let mut shelf = self.shelf.borrow_mut();
                if let Some((at, _)) = shelf.rank(&dictionary) {
                    shelf.place(&dictionary, if id == "up" { at.saturating_sub(1) } else { at + 1 }, cx);
                    self.next = Some(Next::Show(row_of(&dictionary)));
                }
            }
            ("retry", _) => self.shelf.borrow_mut().retry(&dictionary),
            ("details", _) => {
                if let Some((title, text)) = self.details(cx.l10n) {
                    self.over.read(&title, text, cx);
                }
            }
            ("delete", _) => self.ask_delete(cx),
            ("forget", _) => {
                let forgotten = self.shelf.borrow_mut().edit(Edit::Forget { set, dictionary }, cx);
                self.next = forgotten.then_some(Next::Back);
            }
            _ => {}
        }
        Action::None
    }

    fn over(&self) -> Option<&Overlay> {
        Some(&self.over)
    }

    fn over_mut(&mut self) -> Option<&mut Overlay> {
        Some(&mut self.over)
    }

    fn answer(&mut self, answer: Answer, _cx: &mut EventCx) {
        let mut shelf = self.shelf.borrow_mut();
        if let (Answer::Yes, Some(Item::Found(d))) = (answer, shelf.item(&self.dictionary).cloned()) {
            shelf.delete(&d);
            self.deleting = true;
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.shelf.borrow_mut().on_background(cx);
        self.follow(cx);
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        if cx.is_some() { Ok(()) } else { self.shelf.borrow().on_quit() }
    }

    fn busy(&self) -> bool {
        self.shelf.borrow().is_pending()
    }

    /// Something being deleted holds the turn: a rebuilt page would lose how
    /// it went.
    fn can_auto_turn(&self) -> bool {
        !self.shelf.borrow().is_deleting()
    }
}
