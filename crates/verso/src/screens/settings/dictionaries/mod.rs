//! The dictionary pages: the list of a set in the order used (`SetPage`; the
//! Default set's is Dictionaries, which has the settings for looking up under
//! it), the panel of one dictionary (`panel`), the sets (`sets`), the
//! lookup's text size (`text_size`), word forms (`forms`), the folders
//! (`folders`), where a pack's dictionary is in the list (`places`), and the
//! details of one of these (`details`). What they know comes from the
//! dictionary worker (`shelf`).

mod details;
mod folders;
mod forms;
mod panel;
mod places;
mod sets;
mod shelf;
mod text_size;

use std::borrow::Cow;

use crate::dictionary::sets::{DEFAULT, Edit};
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::screens::{Action, EventCx};
use crate::store::Store;
use crate::ui::widgets::SearchField;

use super::model::{End, Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use super::overlay::{Answer, Overlay};
use super::typing::Typing;
use super::{Env, PageId, SettingsScreen};

pub use details::About;
pub(super) use details::DetailsPage;
pub(super) use folders::{DictionaryTarget, FolderPanel, FoldersPage};
pub(super) use forms::FormsPage;
pub(super) use panel::DictionaryPanel;
pub(super) use places::{Place, Places};
pub(super) use sets::{LanguagesPage, SetsPage};
pub(in crate::screens) use shelf::set_display_name;
use shelf::{Shared, Shelf};
pub(super) use text_size::{TextSizePage, summary as text_size_summary};

/// A dictionary's row.
const DICTIONARY: &str = "dictionary";
/// The row that says something couldn't be read.
const PROBLEMS: RowId = "problems";
/// The longest name of a set.
const NAME_LIMIT: usize = 80;

/// The row of a dictionary in its set's list.
pub(super) fn row_of(dictionary: &str) -> RowId {
    row_for(DICTIONARY, dictionary)
}

/// How many dictionaries there are; nothing until they were counted.
pub(super) fn summary(store: &Store) -> String {
    store.dictionaries_found().map(|count| count.to_string()).unwrap_or_default()
}

/// The first row where something couldn't be read; a tap says what.
fn problem_row(shelf: &Shelf, l10n: L10n) -> Option<Row> {
    let row = || Row::link(PROBLEMS, l10n.t("dicts-problems-title")).sub(l10n.t("dicts-problems-sub"));
    (!shelf.warnings.is_empty()).then(row)
}

/// The page it opens, `from` this one.
fn problems_page(env: &Env, shelf: &Shared, from: impl Into<SettingsScreen>) -> Next {
    let about = About::Problems(Box::new(from.into()));
    Next::Page(Box::new(DetailsPage::new(env.clone(), shelf.clone(), about)))
}

/// The field for a set's name, called `label`, with `name` in it.
fn name_field(label: &str, name: &str, env: &Env) -> Typing {
    let field = SearchField::named(env.store.l10n().t(label)).limited(NAME_LIMIT);
    Typing::new(&env.store, field, name)
}

/// What the page's overlay is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asking {
    Name,
    Delete,
}

/// A set's dictionaries: tap a switch to turn one on or off, its name for its
/// panel, and drag it for another place. Those that are on come first, in the
/// order looked up; only they can move.
pub(super) struct SetPage {
    env: Env,
    /// Dictionaries, not one of the sets.
    main: bool,
    shelf: Shared,
    over: Overlay,
    asking: Asking,
    next: Option<Next>,
}

impl SetPage {
    /// Dictionaries.
    pub(super) fn main(env: Env, opened: bool) -> Self {
        Self::with_shelf(Shelf::new(env.clone(), DEFAULT, opened), env, true)
    }

    pub(super) fn of_set(env: Env, set: &str, opened: bool) -> Self {
        Self::with_shelf(Shelf::new(env.clone(), set, opened), env, false)
    }

    fn with_shelf(shelf: Shared, env: Env, main: bool) -> Self {
        shelf.borrow_mut().find_removals();
        Self { env, main, shelf, over: Overlay::default(), asking: Asking::Name, next: None }
    }

    fn dictionaries(&self, l10n: L10n) -> Vec<Row> {
        let shelf = self.shelf.borrow();
        let mut rows: Vec<Row> = problem_row(&shelf, l10n).into_iter().collect();
        if self.main {
            rows.push(PageId::GetMore.link("get_more", &self.env.store).sub(l10n.t("lookup-get-dictionaries-sub")));
        }
        if shelf.items.is_empty() {
            let text = if shelf.loaded { "dicts-note-empty-set" } else { "dicts-note-checking" };
            rows.push(Row::text("empty", l10n.t(text)));
        }
        rows.extend(shelf.items.iter().map(|item| {
            let row = Row::switch(row_of(item.id()), item.name(), item.is_on()).enabled(shelf.can_change(item));
            // One that is off has no place in the order.
            let row = if item.is_on() { row.in_order() } else { row.split().indented() };
            let deleting = shelf.deletes(item).then(|| l10n.t("dicts-deleting").into_owned());
            match deleting.or_else(|| shelf.trouble(item, l10n)) {
                Some(trouble) => row.note(trouble),
                None => row,
            }
        }));
        rows
    }

    fn looking_up(&self, l10n: L10n) -> Section {
        let shelf = self.shelf.borrow();
        let link = |id: RowId, page: PageId| page.link(id, &self.env.store);
        let sets = shelf.sets.len().saturating_sub(1);
        let (forms, more) = forms::summary(&shelf, l10n);
        let mut word_forms = link("word_forms", PageId::WordForms).value(forms);
        if let Some(more) = more {
            word_forms = word_forms.sub(more);
        }
        let count = |n: usize| if shelf.loaded { n.to_string() } else { String::new() };
        Section::labelled(
            l10n.t("dicts-looking-up"),
            vec![
                link("translate", PageId::Translate),
                link("text_size", PageId::LookupSize),
                link("sets", PageId::DictionarySets).value(count(sets)),
                word_forms,
                link("folders", PageId::DictionaryFolders).value(count(shelf.sources.len())),
            ],
        )
    }

    /// The rows of the set itself.
    fn about_set(&self, l10n: L10n) -> Vec<Row> {
        let shelf = self.shelf.borrow();
        let Some(set) = shelf.current_set() else { return Vec::new() };
        let still = !shelf.is_locked();
        let mut rows = vec![
            Row::link("name", l10n.t("dicts-set-name"))
                .value(set_display_name(set, l10n))
                .end(End::Nothing)
                .enabled(still),
        ];
        if set.id != DEFAULT {
            rows.push(
                Row::link("languages", l10n.t("dicts-languages")).value(sets::languages(set, l10n)).enabled(still),
            );
            rows.push(Row::link("delete", l10n.t("dicts-delete-set-title")).end(End::Icon(Icon::Trash)).enabled(still));
        }
        rows
    }

    /// The set was deleted elsewhere: nothing is left to show.
    fn leave_a_lost_set(&mut self) {
        let shelf = self.shelf.borrow();
        if shelf.loaded && shelf.current_set().is_none() {
            self.next = Some(Next::Back);
        }
    }
}

impl Page for SetPage {
    fn id(&self) -> PageId {
        if self.main { PageId::Lookup } else { PageId::DictionarySets }
    }

    fn screen_name(&self) -> &'static str {
        if self.main { PageId::Lookup.log_name() } else { "Dictionary set" }
    }

    fn relayout_screen(&self) -> SettingsScreen {
        if self.main { PageId::Lookup.into() } else { SettingsScreen::DictionarySet(self.shelf.borrow().set.clone()) }
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(if self.main { PageId::Reading } else { PageId::DictionarySets }.into())
    }

    fn heading(&self, l10n: L10n) -> Cow<'static, str> {
        if self.main {
            return PageId::Lookup.title(l10n);
        }
        let shelf = self.shelf.borrow();
        let name = |set| set_display_name(set, l10n).into_owned().into();
        shelf.current_set().map_or_else(|| l10n.t("dicts-title-set"), name)
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let mut rows = self.dictionaries(l10n);
        if self.main {
            return vec![Section::new(rows), self.looking_up(l10n)];
        }
        let none_on = {
            let shelf = self.shelf.borrow();
            !shelf.items.is_empty() && !shelf.items.iter().any(|item| item.is_on())
        };
        if none_on {
            rows.push(Row::text("all_off", l10n.t("dicts-hint-new")));
        }
        vec![Section::new(rows), Section::labelled(l10n.t("dicts-title-set"), self.about_set(l10n))]
    }

    fn panel_at(&mut self, at: &SettingsScreen) -> Option<Box<dyn Page>> {
        let SettingsScreen::Dictionary { dictionary, .. } = at else { return None };
        Some(Box::new(DictionaryPanel::new(self.env.clone(), self.shelf.clone(), dictionary)))
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if let Some(dictionary) = row_key(id, DICTIONARY) {
            let mut shelf = self.shelf.borrow_mut();
            match event {
                RowEvent::Switch(on) => {
                    let (set, dictionary) = (shelf.set.clone(), dictionary.to_owned());
                    shelf.edit(Edit::Disabled { set, dictionary, disabled: !on }, cx);
                }
                RowEvent::Move(to) => shelf.place(dictionary, to, cx),
                _ => {
                    let panel = DictionaryPanel::new(self.env.clone(), self.shelf.clone(), dictionary);
                    self.next = Some(Next::Panel(Box::new(panel)));
                }
            }
            return Action::None;
        }
        match id {
            PROBLEMS => self.next = Some(problems_page(&self.env, &self.shelf, self.relayout_screen())),
            "name" => {
                let shelf = self.shelf.borrow();
                let Some(set) = shelf.current_set() else { return Action::None };
                self.asking = Asking::Name;
                self.over.type_in(name_field("dicts-set-name", &set.name, &self.env));
            }
            "languages" => {
                let page = LanguagesPage::new(self.env.clone(), self.shelf.clone());
                self.next = Some(Next::Page(Box::new(page)));
            }
            "delete" => {
                let shelf = self.shelf.borrow();
                let Some(set) = shelf.current_set() else { return Action::None };
                let name = set_display_name(set, cx.l10n).into_owned();
                let message = cx.l10n.fmt("dicts-delete-set-message", &[("name", name.into())]);
                self.asking = Asking::Delete;
                self.over.ask_removal(cx.l10n.t("dicts-delete-set-title"), message, "common-delete", cx);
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

    fn answer(&mut self, answer: Answer, cx: &mut EventCx) {
        let set = self.shelf.borrow().set.clone();
        match (self.asking, answer) {
            (Asking::Name, Answer::Typed(name)) => {
                if name.trim().is_empty() {
                    return cx.toast(cx.l10n.t("dicts-enter-set-name"), None);
                }
                if self.shelf.borrow_mut().edit(Edit::Rename { set, name }, cx) {
                    self.over.close();
                }
            }
            (Asking::Delete, Answer::Yes) => {
                let deleted = self.shelf.borrow_mut().edit(Edit::Delete { set }, cx);
                self.next = deleted.then_some(Next::Back);
            }
            _ => {}
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.shelf.borrow_mut().on_background(cx);
        self.leave_a_lost_set();
    }

    fn on_return(&mut self, _cx: &mut EventCx) {
        let mut shelf = self.shelf.borrow_mut();
        shelf.find_removals();
        shelf.refresh();
        drop(shelf);
        self.leave_a_lost_set();
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        if cx.is_some() { Ok(()) } else { self.shelf.borrow().on_quit() }
    }

    fn busy(&self) -> bool {
        self.shelf.borrow().is_pending()
    }

    fn can_auto_turn(&self) -> bool {
        self.shelf.borrow().can_turn()
    }
}

#[cfg(test)]
pub(super) mod tests;
