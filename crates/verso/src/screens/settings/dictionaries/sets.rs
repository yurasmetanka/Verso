//! Sets for languages: each has its own dictionaries and their order, for
//! books in its languages; Default is for every other book. A tap opens a
//! set's list (`SetPage`), and its languages are a page of their own.

use std::borrow::Cow;

use crate::dictionary::languages::all_languages;
use crate::dictionary::sets::{DEFAULT, Edit, Set};
use crate::i18n::L10n;
use crate::screens::format::{language_label, language_name};
use crate::screens::settings::input_panel::InputPanel;
use crate::screens::settings::model::{Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use crate::screens::settings::overlay::{Answer, Overlay};
use crate::screens::settings::{Env, PageId, SettingsScreen};
use crate::screens::{Action, EventCx};
use crate::ui::widgets::ButtonKind;

use super::shelf::{Shared, Shelf, set_display_name};
use super::{NAME_LIMIT, SetPage, name_field};

const SET: &str = "set";
const LANGUAGE: &str = "language";
/// Verso has its own word forms for these: they come first.
const FIRST_LANGUAGES: [&str; 2] = ["en", "ru"];
/// The longest list of language codes.
const CODES_LIMIT: usize = 400;

/// "English, Russian".
pub(super) fn languages(set: &Set, l10n: L10n) -> String {
    let mut codes = set.languages.iter();
    let Some(first) = codes.next() else { return l10n.t("dicts-set-no-languages").into_owned() };
    let rest = codes.map(|code| language_name(code, l10n));
    std::iter::once(language_label(first, l10n)).chain(rest).collect::<Vec<_>>().join(", ")
}

pub(in crate::screens::settings) struct SetsPage {
    env: Env,
    shelf: Shared,
    over: Overlay,
    next: Option<Next>,
}

impl SetsPage {
    pub(in crate::screens::settings) fn new(env: Env, opened: bool) -> Self {
        Self { shelf: Shelf::new(env.clone(), DEFAULT, opened), env, over: Overlay::default(), next: None }
    }

    /// Makes the set called `name` and opens it: its dictionaries are all off.
    fn create(&mut self, name: String, cx: &mut EventCx) {
        if name.trim().is_empty() {
            return cx.toast(cx.l10n.t("dicts-enter-set-name"), None);
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        let id = format!("set-{}", now.as_nanos());
        if self.shelf.borrow_mut().edit(Edit::Create { id: id.clone(), name }, cx) {
            self.over.close();
            self.open(&id);
        }
    }

    fn open(&mut self, set: &str) {
        self.next = Some(Next::Page(Box::new(SetPage::of_set(self.env.clone(), set, true))));
    }
}

impl Page for SetsPage {
    fn id(&self) -> PageId {
        PageId::DictionarySets
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let shelf = self.shelf.borrow();
        let mut rows: Vec<Row> = shelf
            .sets
            .iter()
            .map(|set| {
                let about = if set.id == DEFAULT {
                    l10n.t("dicts-sets-default-sub").into_owned()
                } else {
                    languages(set, l10n)
                };
                let on = set.dictionaries.iter().filter(|d| !d.disabled).count();
                Row::link(row_for(SET, &set.id), set_display_name(set, l10n))
                    .sub(about)
                    .value(l10n.fmt("dicts-sets-on", &[("count", on.into())]))
            })
            .collect();
        if !shelf.loaded {
            rows.push(Row::text("checking", l10n.t("dicts-note-checking")));
        }
        rows.push(
            Row::button("new_set", l10n.t("dicts-new-set"), ButtonKind::Secondary)
                .enabled(shelf.loaded)
                .search(l10n.t("dicts-new-set-search")),
        );
        rows.push(Row::text("note", l10n.t("dicts-sets-note")));
        vec![Section::new(rows)]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, cx: &mut EventCx) -> Action {
        if let Some(set) = row_key(id, SET) {
            self.open(set);
        } else if id == "new_set" {
            self.over.type_in(name_field("dicts-title-new-set", &self.env, cx), "", NAME_LIMIT, cx);
        }
        Action::None
    }

    fn over(&self) -> Option<&Overlay> {
        Some(&self.over)
    }

    fn over_mut(&mut self) -> Option<&mut Overlay> {
        Some(&mut self.over)
    }

    fn answer(&mut self, answer: Answer, cx: &mut EventCx) {
        if let Answer::Typed(name) = answer {
            self.create(name, cx);
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.shelf.borrow_mut().on_background(cx);
    }

    fn on_return(&mut self, _cx: &mut EventCx) {
        self.shelf.borrow_mut().refresh();
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        if cx.is_some() { Ok(()) } else { self.shelf.borrow().on_quit() }
    }

    fn busy(&self) -> bool {
        self.shelf.borrow().is_pending()
    }
}

/// The languages whose books use a set. A language has one set: switching it
/// on here takes it from the other.
pub(in crate::screens::settings) struct LanguagesPage {
    env: Env,
    shelf: Shared,
    over: Overlay,
    next: Option<Next>,
}

impl LanguagesPage {
    pub(super) fn new(env: Env, shelf: Shared) -> Self {
        Self { env, shelf, over: Overlay::default(), next: None }
    }

    /// Of `set`, with nothing under it to share.
    pub(in crate::screens::settings) fn alone(env: Env, set: &str, opened: bool) -> Self {
        Self::new(env.clone(), Shelf::new(env, set, opened))
    }

    /// Codes and names, by name in the interface language, with the set's own
    /// that Verso has no name for at the end.
    fn choices(shelf: &Shelf, l10n: L10n) -> Vec<(String, String)> {
        let label = |code: &str| language_label(code, l10n).into_owned();
        let mut rest: Vec<_> = all_languages()
            .filter(|(code, _)| !FIRST_LANGUAGES.contains(code))
            .map(|(code, _)| (code.to_owned(), label(code)))
            .collect();
        rest.sort_by_cached_key(|(_, name)| name.to_lowercase());
        let mut choices: Vec<_> = FIRST_LANGUAGES.iter().map(|code| ((*code).to_owned(), label(code))).collect();
        choices.extend(rest);
        for code in shelf.current_set().iter().flat_map(|set| &set.languages) {
            if !choices.iter().any(|(c, _)| c == code) {
                choices.push((code.clone(), code.clone()));
            }
        }
        choices
    }

    /// The codes typed, separated by commas or spaces.
    fn save_codes(&mut self, typed: &str, cx: &mut EventCx) {
        let set = self.shelf.borrow().set.clone();
        let codes = typed.split(|c: char| c == ',' || c.is_whitespace()).filter(|code| !code.is_empty());
        let languages = codes.map(str::to_owned).collect();
        if self.shelf.borrow_mut().edit(Edit::Languages { set, languages }, cx) {
            self.over.close();
        }
    }
}

impl Page for LanguagesPage {
    fn id(&self) -> PageId {
        PageId::DictionarySets
    }

    fn screen_name(&self) -> &'static str {
        "Dictionary set languages"
    }

    fn relayout_screen(&self) -> SettingsScreen {
        SettingsScreen::SetLanguages(self.shelf.borrow().set.clone())
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(SettingsScreen::DictionarySet(self.shelf.borrow().set.clone()))
    }

    fn heading(&self, l10n: L10n) -> Cow<'static, str> {
        l10n.t("dicts-title-set-languages")
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let shelf = self.shelf.borrow();
        let mut rows = vec![
            Row::button("codes", l10n.t("dicts-edit-language-codes"), ButtonKind::Secondary).enabled(shelf.loaded),
            Row::text("note", l10n.t("dicts-languages-note")),
        ];
        rows.extend(Self::choices(&shelf, l10n).into_iter().map(|(code, name)| {
            let owner = shelf.sets.iter().find(|set| set.languages.contains(&code));
            let own = owner.is_some_and(|set| set.id == shelf.set);
            let row = Row::switch(row_for(LANGUAGE, &code), format!("{name} · {code}"), own).enabled(shelf.loaded);
            match owner.filter(|_| !own) {
                Some(other) => {
                    let name = set_display_name(other, l10n).into_owned();
                    row.note(l10n.fmt("dicts-assigned-to", &[("name", name.into())]))
                }
                None => row,
            }
        }));
        vec![Section::new(rows)]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let current = self.shelf.borrow().current_set().cloned();
        let Some(set) = current else { return Action::None };
        if id == "codes" {
            let field = InputPanel::new(
                cx.theme,
                cx.screen,
                &self.env.store,
                cx.l10n.t("dicts-title-set-languages"),
                cx.l10n.t("dicts-editor-languages-placeholder"),
                cx.l10n,
            );
            self.over.type_in(field, &set.languages.join(", "), CODES_LIMIT, cx);
        }
        if let (Some(code), RowEvent::Switch(on)) = (row_key(id, LANGUAGE), event) {
            let others = set.languages.into_iter().filter(|l| l != code);
            let languages = others.chain(on.then(|| code.to_owned())).collect();
            self.shelf.borrow_mut().edit(Edit::Languages { set: set.id, languages }, cx);
        }
        Action::None
    }

    fn over(&self) -> Option<&Overlay> {
        Some(&self.over)
    }

    fn over_mut(&mut self) -> Option<&mut Overlay> {
        Some(&mut self.over)
    }

    fn answer(&mut self, answer: Answer, cx: &mut EventCx) {
        if let Answer::Typed(codes) = answer {
            self.save_codes(&codes, cx);
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.shelf.borrow_mut().on_background(cx);
        let shelf = self.shelf.borrow();
        if shelf.loaded && shelf.current_set().is_none() {
            self.next = Some(Next::Back);
        }
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        if cx.is_some() { Ok(()) } else { self.shelf.borrow().on_quit() }
    }

    fn busy(&self) -> bool {
        self.shelf.borrow().is_pending()
    }
}
