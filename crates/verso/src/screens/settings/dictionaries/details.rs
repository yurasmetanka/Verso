//! What there is to know of one dictionary, of a folder with dictionaries or
//! of a language's word forms, and what couldn't be read: pages of rows that
//! only say something. They tell what the panel or the list they are opened
//! from doesn't, and nothing where there is nothing to tell. They share its
//! shelf, so they follow what the worker finds meanwhile.

use std::borrow::Cow;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use crate::dictionary::sets::DEFAULT;
use crate::dictionary::{Dictionary, WordFormsSource, WordFormsStatus};
use crate::gfx::isolate_bidi;
use crate::i18n::L10n;
use crate::screens::folders::display_folder;
use crate::screens::format::language_name;
use crate::screens::settings::get_more::credits;
use crate::screens::settings::model::{End, Next, Page, Row, RowEvent, RowId, Section, row_for};
use crate::screens::settings::{Env, PageId, SettingsScreen};
use crate::screens::{Action, EventCx};
use crate::store::koreader_dictionary_folder;

use super::folders::Places;
use super::forms;
use super::row_of;
use super::shelf::{Item, Shared, Shelf};

/// What a page of details is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum About {
    /// A dictionary, opened from its panel in a set.
    Dictionary { set: String, dictionary: String },
    /// A folder, by its key (`folders::Places`).
    Folder(String),
    /// The word forms of a language, by its code.
    WordForms(String),
    /// What couldn't be read, opened from this page.
    Problems(Box<SettingsScreen>),
}

impl About {
    /// The row it was opened from.
    pub(in crate::screens::settings) fn row(&self) -> Option<RowId> {
        match self {
            About::Dictionary { dictionary, .. } => Some(row_of(dictionary)),
            About::Folder(key) => Some(super::folders::row_of(key)),
            About::WordForms(language) => Some(forms::row_of(language)),
            About::Problems(_) => Some(super::PROBLEMS),
        }
    }
}

pub(in crate::screens::settings) struct DetailsPage {
    env: Env,
    about: About,
    shelf: Shared,
    /// For a folder.
    places: Option<Rc<RefCell<Places>>>,
    next: Option<Next>,
}

impl DetailsPage {
    pub(super) fn new(env: Env, shelf: Shared, about: About) -> Self {
        Self { env, about, shelf, places: None, next: None }
    }

    pub(super) fn of_folder(env: Env, places: Rc<RefCell<Places>>, key: &str) -> Self {
        let shelf = places.borrow().shelf.clone();
        Self { env, about: About::Folder(key.to_owned()), shelf, places: Some(places), next: None }
    }

    /// The page with nothing under it to share.
    pub(in crate::screens::settings) fn alone(env: Env, about: &About, opened: bool) -> Self {
        let set = match about {
            About::Folder(key) => {
                let places = Places::new(env.clone(), opened, koreader_dictionary_folder());
                return Self::of_folder(env, places, key);
            }
            About::Dictionary { set, .. } => set,
            About::WordForms(_) | About::Problems(_) => DEFAULT,
        };
        Self::new(env.clone(), Shelf::new(env, set, opened), about.clone())
    }
}

/// A row that only says something: what, and under it the words.
pub(super) fn line(id: RowId, what: impl Into<String>, words: impl Into<String>) -> Row {
    Row::link(id, what).sub(words).still().end(End::Nothing)
}

/// "The file oxford.ifo, in the folder verso/dictionaries/Oxford."
fn place_of(file: &Path, l10n: L10n) -> String {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let folder = file.parent().map(|folder| display_folder(folder, l10n)).unwrap_or_default();
    let args =
        [("file", isolate_bidi(&name).into_owned().into()), ("folder", isolate_bidi(&folder).into_owned().into())];
    l10n.fmt("dicts-details-file-in-folder", &args)
}

fn of_dictionary(shelf: &Shelf, d: &Dictionary, l10n: L10n) -> Vec<Row> {
    let error = d.error.as_ref().map(|e| line("error", l10n.t("dicts-details-not-read"), e.as_str()));
    let place = line("place", l10n.t("dicts-details-place"), place_of(&d.path, l10n));
    let pack = shelf.pack(d).map(|pack| {
        let credits = credits(pack, l10n);
        // A dictionary can call itself something else than Get more does.
        let words = if pack.name == d.name { credits } else { format!("{}. {credits}", isolate_bidi(&pack.name)) };
        line("pack", l10n.t("dicts-details-from-get-more"), words)
    });
    error.into_iter().chain([place]).chain(pack).collect()
}

/// Where a language's word forms are from or why there are none, its Hunspell
/// files, and the Hunspell dictionaries it doesn't use.
fn of_word_forms(forms: &WordFormsStatus, l10n: L10n) -> Vec<Row> {
    let name = language_name(&forms.language, l10n);
    let language = || ("language", name.as_ref().into());
    let from = |words: String| line("from", l10n.t("dicts-details-forms-from"), words);
    let mut rows = match &forms.source {
        WordFormsSource::NotInstalled => {
            vec![Row::text("missing", l10n.fmt("dicts-wordforms-not-installed-detail-place", &[language()]))]
        }
        WordFormsSource::BuiltIn => vec![from(l10n.t("dicts-wordforms-builtin-detail").into_owned())],
        WordFormsSource::Pack(source) => vec![from(source.clone())],
        WordFormsSource::Hunspell { name: dictionary, encoding, .. } => vec![from(l10n.fmt(
            "dicts-details-hunspell",
            &[("dictionary", dictionary.as_str().into()), ("encoding", encoding.as_str().into())],
        ))],
        WordFormsSource::Unsupported { name: dictionary, encoding } => {
            let args = [("dictionary", dictionary.as_str().into()), ("encoding", encoding.as_str().into()), language()];
            vec![Row::text("unsupported", l10n.fmt("dicts-wordforms-unsupported-look-again", &args))]
        }
        WordFormsSource::Error(error) => vec![
            line("error", l10n.t("dicts-details-not-read"), error.as_str()),
            Row::text("until_read", l10n.fmt("dicts-details-no-base-forms", &[language()])),
        ],
    };
    if !forms.files.is_empty() {
        rows.push(line("files", l10n.t("dicts-details-hunspell-files"), forms.files.join(", ")));
    }
    if !forms.unused.is_empty() {
        let files = ("files", forms.unused.join(", ").into());
        let words = match forms.source {
            WordFormsSource::BuiltIn | WordFormsSource::Pack(_) => {
                l10n.fmt("dicts-details-unused-own", &[files, language()])
            }
            _ => l10n.fmt("dicts-details-unused-first", &[files]),
        };
        rows.push(line("unused", l10n.t("dicts-details-unused"), words));
    }
    rows
}

impl Page for DetailsPage {
    fn id(&self) -> PageId {
        fn page(at: &SettingsScreen) -> PageId {
            match at {
                SettingsScreen::Page(id) => *id,
                SettingsScreen::Alone(at) => page(at),
                _ => PageId::DictionarySets,
            }
        }
        match &self.about {
            About::Dictionary { set, .. } if set != DEFAULT => PageId::DictionarySets,
            About::Dictionary { .. } => PageId::Lookup,
            About::Folder(_) => PageId::DictionaryFolders,
            About::WordForms(_) => PageId::WordForms,
            About::Problems(from) => page(from),
        }
    }

    fn screen_name(&self) -> &'static str {
        match &self.about {
            About::Dictionary { .. } => "Dictionary details",
            About::Folder(_) => "Folder details",
            About::WordForms(_) => "Word forms of a language",
            About::Problems(_) => "Dictionary problems",
        }
    }

    fn relayout_screen(&self) -> SettingsScreen {
        SettingsScreen::DictionaryDetails(self.about.clone())
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(match &self.about {
            About::Dictionary { set, .. } => crate::screens::settings::dictionaries_of(Some(set)),
            About::Folder(_) => PageId::DictionaryFolders.into(),
            About::WordForms(_) => PageId::WordForms.into(),
            About::Problems(from) => (**from).clone(),
        })
    }

    fn heading(&self, l10n: L10n) -> Cow<'static, str> {
        match &self.about {
            About::Dictionary { dictionary, .. } => {
                let shelf = self.shelf.borrow();
                shelf.item(dictionary).map_or(&**dictionary, Item::name).to_owned().into()
            }
            About::Folder(key) => {
                let label = self.places.as_ref().map(|places| places.borrow().label(key, l10n));
                label.unwrap_or_default().into()
            }
            About::WordForms(language) => {
                let name = language_name(language, l10n).into_owned();
                l10n.fmt("dicts-wordforms-details-title", &[("language", name.into())]).into()
            }
            About::Problems(_) => l10n.t("dicts-problems-title"),
        }
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let shelf = self.shelf.borrow();
        let rows = match &self.about {
            About::Folder(key) => {
                return self.places.as_ref().map(|places| places.borrow().details(key, l10n)).unwrap_or_default();
            }
            _ if !shelf.loaded => vec![Row::text("checking", l10n.t("dicts-note-checking"))],
            About::Dictionary { dictionary, .. } => match shelf.item(dictionary) {
                Some(Item::Found(d)) => of_dictionary(&shelf, d, l10n),
                Some(Item::Missing { .. }) => vec![Row::text("missing", l10n.t("dicts-missing-details"))],
                None => Vec::new(),
            },
            About::WordForms(language) => {
                let forms = shelf.word_forms.iter().find(|forms| forms.language == *language);
                forms.map(|forms| of_word_forms(forms, l10n)).unwrap_or_default()
            }
            About::Problems(_) => {
                let row = |(i, warning): (usize, &crate::dictionary::worker::Warning)| {
                    Row::text(row_for("problem", &i.to_string()), warning.text(l10n))
                };
                shelf.warnings.iter().enumerate().map(row).collect()
            }
        };
        vec![Section::new(rows)]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, _id: RowId, _event: RowEvent, _cx: &mut EventCx) -> Action {
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        match &self.places {
            Some(places) => places.borrow_mut().on_background(cx),
            None => self.shelf.borrow_mut().on_background(cx),
        }
        let shelf = self.shelf.borrow();
        if let About::Dictionary { dictionary, .. } = &self.about
            && shelf.loaded
            && shelf.item(dictionary).is_none()
        {
            cx.toast(cx.l10n.t("dicts-unavailable"), None);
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
