//! Get dictionaries, behind Dictionaries' Get more: the packs of the signed
//! dictionary catalog (`dictionary::downloads`). Packs for the languages of the
//! library's books come first, most books first, then the others A–Z by
//! language. A row shows the pack's size, and at its end what can be done or
//! how far it is; it opens the pack's panel (`panel`). 🔍 opens a field that
//! finds packs by English and native language names and pair codes (`de-en`).
//!
//! Opening the page fetches the catalog (Automatic Wi-Fi); the saved one
//! shows meanwhile, and offline with a line above it saying so. Jobs run on
//! `verso-dict-download`: the page only queues them and follows
//! `Status::revision`. Counting the books' languages reads saved book
//! states, so it runs on a short-lived thread.
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use verso_update::Pack;

use crate::dictionary::downloads::{Downloads, InstallError, Status, Step};
use crate::dictionary::languages::{language_name, native_name, normalize_language};
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::library::search::fold;
use crate::screens::format::{install_error_plain, rough_size};
use crate::screens::format::{language_label, language_name as localized_name};
use crate::screens::update::release_date;
use crate::screens::{Action, EventCx};
use crate::store::Store;
use crate::ui::widgets::SearchField;

use super::finder::Finder;
use super::model::{End, Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use super::{Env, PageId, SettingsScreen};

mod panel;
pub(super) use panel::PackPanel;

/// Downloads of this many bytes or more ask for the charger first.
pub const LARGE: u64 = 100_000_000;
const BOOKS_HEADING: &str = "get-dicts-heading-books";
const OTHERS_HEADING: &str = "get-dicts-heading-others";
/// A pack's row.
const PACK: &str = "pack";

/// The row of a pack.
pub(super) fn row_of(pack: &str) -> RowId {
    row_for(PACK, pack)
}

/// Where a pack stands: from the catalog, `installed.json` and the queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowState {
    Available,
    Installed,
    /// Installed, and the catalog has another version.
    Update,
    /// Queued behind another pack's job.
    Waiting,
    /// Being installed, updated or removed.
    Working(Step),
}

/// Pack `id`'s state; `offered` is the catalog's entry for it.
pub fn row_state(id: &str, offered: Option<&Pack>, status: &Status) -> RowState {
    if let Some((working, step)) = &status.working
        && working == id
    {
        return RowState::Working(step.clone());
    }
    if status.queued.iter().any(|q| q.pack() == Some(id)) {
        return RowState::Waiting;
    }
    match status.installed.pack(id) {
        Some(installed) if offered.is_some_and(|p| p.version != installed.version) => RowState::Update,
        Some(_) => RowState::Installed,
        None => RowState::Available,
    }
}

/// What a row and a panel say of a pack.
struct Standing<'a> {
    state: RowState,
    /// It needs a newer Verso to install or update.
    too_new: bool,
    /// Why its last job failed.
    failure: Option<&'a InstallError>,
}

impl<'a> Standing<'a> {
    fn of(pack: &Pack, status: &'a Status) -> Self {
        let offered = status.catalog.as_ref().and_then(|c| c.pack(&pack.id));
        let state = row_state(&pack.id, offered, status);
        let resting = matches!(state, RowState::Available | RowState::Update | RowState::Installed);
        let failure = status.failed.iter().find(|(id, _)| *id == pack.id).map(|(_, error)| error);
        Self {
            too_new: matches!(state, RowState::Available | RowState::Update)
                && pack.min_app > crate::update::upstream_version(),
            failure: failure.filter(|_| resting),
            state,
        }
    }
}

/// What a job is at, in a word.
fn step_word(step: &Step, l10n: L10n) -> Cow<'static, str> {
    l10n.t(match step {
        Step::Preparing | Step::Downloading { .. } => "get-dicts-state-preparing",
        Step::Unpacking => "get-dicts-state-unpacking",
        Step::Installing => "get-dicts-state-installing",
        Step::Removing => "get-dicts-state-removing",
    })
}

/// A pack's row: what it is, its size, and where it stands.
fn pack_row(pack: &Pack, status: &Status, l10n: L10n) -> Row {
    let row = Row::link(row_of(&pack.id), &pack.name).sub(rough_size(pack.download, l10n)).low();
    let word = |row: Row, word: Cow<'static, str>| row.value(word).end(End::Nothing);
    let standing = Standing::of(pack, status);
    match standing.state {
        _ if standing.too_new => word(row, l10n.t("get-dicts-row-needs-newer")),
        _ if standing.failure.is_some() => word(row, l10n.t("get-dicts-failed")),
        RowState::Available => row.end(End::Icon(Icon::Download)),
        RowState::Installed => word(row, l10n.t("get-dicts-state-installed")),
        RowState::Update => word(row, l10n.t("get-dicts-state-update")),
        RowState::Waiting => word(row, l10n.t("get-dicts-state-waiting")),
        RowState::Working(Step::Downloading { done, total }) => {
            let percent = (done.saturating_mul(100) / total.max(1)).min(100);
            row.value(l10n.fmt("get-dicts-row-percent", &[("percent", percent.into())]))
                .end(End::Progress(percent as u8))
        }
        RowState::Working(step) => word(row, step_word(&step, l10n)),
    }
}

pub fn is_large(pack: &Pack) -> bool {
    pack.download >= LARGE
}

/// `German → English`, `German` for a monolingual dictionary,
/// `Thesaurus: English`.
pub fn languages(pack: &Pack, l10n: L10n) -> String {
    let (from, to) = (&pack.languages.from, &pack.languages.to);
    match (from == to, pack.kind == "thesaurus") {
        (true, true) => {
            l10n.fmt("get-dicts-thesaurus", &[("language", localized_name(from, l10n).into_owned().into())])
        }
        (true, false) => language_label(from, l10n).into_owned(),
        _ => format!("{} → {}", language_label(from, l10n), localized_name(to, l10n)),
    }
}

/// The words a pack is found by, folded: its name, the English and native
/// names of its languages and their names in the interface language, their
/// codes and the pair code (`de-en`).
fn search_words(pack: &Pack, l10n: L10n) -> Vec<String> {
    let l = &pack.languages;
    let mut text = vec![pack.name.clone()];
    for code in [&l.from, &l.to] {
        text.push(language_name(code).to_owned());
        text.push(localized_name(code, l10n).into_owned());
        text.extend(native_name(code).map(str::to_owned));
        text.push(code.clone());
    }
    let mut words: Vec<String> = text
        .iter()
        .flat_map(|t| fold(t).split(|c: char| !c.is_alphanumeric()).map(str::to_owned).collect::<Vec<_>>())
        .filter(|w| !w.is_empty())
        .collect();
    words.push(format!("{}-{}", l.from, l.to));
    words
}

/// Every word typed starts one of the pack's words.
pub fn matches(pack: &Pack, query: &str, l10n: L10n) -> bool {
    let words = search_words(pack, l10n);
    fold(query)
        .split_whitespace()
        .map(|q| q.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|q| !q.is_empty())
        .all(|q| words.iter().any(|w| w.starts_with(q)))
}

/// One line of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Heading(&'static str),
    /// An index into the packs.
    Pack(usize),
}

/// The packs `query` finds, in the page's order: those for
/// `book_languages` (most books first) under their heading, then the
/// others A–Z by language. Without packs for the books' languages there
/// are no headings.
pub fn arrange(packs: &[Pack], book_languages: &[String], query: &str, l10n: L10n) -> Vec<Item> {
    let rank = |p: &Pack| book_languages.iter().position(|l| *l == p.languages.from);
    // Within a language: its own dictionaries, then thesauri, then
    // translations, each by name.
    let key = |p: &Pack| {
        let l = &p.languages;
        (
            localized_name(&l.from, l10n).to_lowercase(),
            l.from != l.to,
            localized_name(&l.to, l10n).to_lowercase(),
            p.name.clone(),
        )
    };
    let (mut ours, mut others): (Vec<usize>, Vec<usize>) =
        (0..packs.len()).filter(|&i| matches(&packs[i], query, l10n)).partition(|&i| rank(&packs[i]).is_some());
    ours.sort_by_key(|&i| (rank(&packs[i]), key(&packs[i])));
    others.sort_by_key(|&i| key(&packs[i]));
    if ours.is_empty() {
        return others.into_iter().map(Item::Pack).collect();
    }
    let mut items = vec![Item::Heading(BOOKS_HEADING)];
    items.extend(ours.into_iter().map(Item::Pack));
    if !others.is_empty() {
        items.push(Item::Heading(OTHERS_HEADING));
        items.extend(others.into_iter().map(Item::Pack));
    }
    items
}

/// The catalog's packs, and installed packs it no longer lists (so they
/// can still be removed).
fn packs(status: &Status) -> Vec<Pack> {
    let mut packs: Vec<Pack> = status.catalog.as_ref().map_or_else(Vec::new, |c| c.packs.clone());
    for installed in &status.installed.packs {
        if !packs.iter().any(|p| p.id == installed.id) {
            packs.push(installed.clone());
        }
    }
    packs
}

/// The languages of the library's books, most books first: each book's
/// reliable detection, else its tag.
fn book_languages(store: &Store) -> Vec<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let saved = store.saved_book_ids();
    for book in store.library().books.iter().filter(|b| b.available) {
        let detected = saved.book(store, &book.id).language;
        let code = normalize_language(&crate::library::language::resolve(&book.metadata.language, detected.as_ref()));
        if !code.is_empty() {
            *counts.entry(code).or_default() += 1;
        }
    }
    let mut languages: Vec<(String, usize)> = counts.into_iter().collect();
    languages.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    languages.into_iter().map(|(code, _)| code).collect()
}

/// A pack's licence, attribution and source, for its dictionary's details.
pub fn credits(pack: &Pack, l10n: L10n) -> String {
    let attribution = pack.attribution.trim();
    let mut text = l10n.fmt("get-dicts-licence", &[("licence", pack.licence.trim_end_matches('.').into())]);
    if !attribution.is_empty() {
        text.push(' ');
        text.push_str(attribution);
    }
    let source = l10n.fmt("get-dicts-source", &[("url", pack.source_url.as_str().into())]);
    format!("{text} {source}")
}

/// Counts them on a thread that wakes the page.
fn count_languages(env: &Env) -> Option<Receiver<Vec<String>>> {
    let (tx, rx) = mpsc::channel();
    let (store, waker) = (env.store.clone(), env.waker.clone());
    let spawned = std::thread::Builder::new().name("verso-book-languages".into()).spawn(move || {
        let _ = tx.send(book_languages(&store));
        waker.wake();
    });
    if let Err(e) = &spawned {
        log::warn!("counting the books' languages: {e}");
    }
    spawned.ok().map(|_| rx)
}

pub(super) struct GetMorePage {
    env: Env,
    /// It shows. Search in Settings lists no packs.
    opened: bool,
    downloads: Arc<Downloads>,
    status: Status,
    packs: Vec<Pack>,
    book_languages: Vec<String>,
    /// The books' languages, while they're counted.
    counting: Option<Receiver<Vec<String>>>,
    finder: Option<Finder>,
    items: Vec<Item>,
    next: Option<Next>,
}

impl GetMorePage {
    /// `opened`: it shows, so the catalog is fetched.
    pub(super) fn new(env: Env, opened: bool) -> Self {
        let downloads = env.store.dictionary_downloads();
        let counting = opened.then(|| {
            downloads.fetch_catalog(&env.waker);
            count_languages(&env)
        });
        let mut this = Self {
            env,
            opened,
            status: downloads.status(),
            downloads,
            packs: Vec::new(),
            book_languages: Vec::new(),
            counting: counting.flatten(),
            finder: None,
            items: Vec::new(),
            next: None,
        };
        this.arrange();
        this
    }

    /// The list for the packs, the books' languages and what was typed now.
    fn arrange(&mut self) {
        let query = self.finder.as_ref().map_or("", Finder::query);
        self.packs = packs(&self.status);
        self.items = arrange(&self.packs, &self.book_languages, query, self.env.store.l10n());
    }

    /// The line above the list: that there is none yet, or why it is an old
    /// one.
    fn note(&self, l10n: L10n) -> Option<String> {
        let s = &self.status;
        match (&s.catalog, &s.catalog_error) {
            (None, _) if s.fetching => Some(l10n.t("get-dicts-note-fetching").into_owned()),
            (None, Some(error)) => Some(install_error_plain(error, l10n)),
            (Some(catalog), Some(error)) if !s.fresh => Some(l10n.fmt(
                "get-dicts-note-stale",
                &[
                    ("date", release_date(&catalog.generated, l10n).into()),
                    ("error", install_error_plain(error, l10n).into()),
                ],
            )),
            _ if self.packs.is_empty() && !s.fetching => Some(l10n.t("get-dicts-empty").into_owned()),
            _ => None,
        }
    }

    /// Takes the books' languages once they're counted.
    fn receive_languages(&mut self) -> bool {
        let Some(rx) = &self.counting else { return false };
        match rx.try_recv() {
            Ok(languages) => {
                self.counting = None;
                self.book_languages = languages;
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                self.counting = None;
                false
            }
        }
    }

    /// A toast when a job this page shows ended well.
    fn finished(&self, before: &Status, cx: &mut EventCx) {
        let Some((id, step)) = &before.working else { return };
        let failed = self.status.failed.iter().any(|(f, _)| f == id);
        if failed || self.status.working.as_ref().is_some_and(|(w, _)| w == id) {
            return;
        }
        let Some(pack) = self.packs.iter().find(|p| &p.id == id).or_else(|| before.installed.pack(id)) else {
            return;
        };
        let installed = self.status.installed.pack(id).is_some();
        // An update that was stopped leaves the one there was.
        let current = row_state(id, Some(pack), &self.status) == RowState::Installed;
        let text = match step {
            Step::Removing if !installed => "get-dicts-toast-removed",
            Step::Removing => return,
            _ if current => "get-dicts-toast-ready",
            _ => return,
        };
        cx.toast(cx.l10n.fmt(text, &[("name", pack.name.as_str().into())]), None);
    }
}

impl Page for GetMorePage {
    fn id(&self) -> PageId {
        PageId::GetMore
    }

    fn short_heading(&self, l10n: L10n) -> Option<Cow<'static, str>> {
        Some(l10n.t("dicts-title"))
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let mut sections = Vec::new();
        if !self.opened {
            return sections;
        }
        if let Some(note) = self.note(l10n).filter(|_| self.finder.is_none()) {
            sections.push(Section::new(vec![Row::text("note", note)]));
        }
        for item in &self.items {
            match item {
                Item::Heading(heading) => sections.push(Section::labelled(l10n.t(heading), Vec::new())),
                Item::Pack(i) => {
                    let row = pack_row(&self.packs[*i], &self.status, l10n);
                    match sections.last_mut() {
                        Some(section) => section.rows.push(row),
                        None => sections.push(Section::new(vec![row])),
                    }
                }
            }
        }
        sections
    }

    fn panel_at(&mut self, at: &SettingsScreen) -> Option<Box<dyn Page>> {
        let SettingsScreen::DictionaryPack(pack) = at else { return None };
        Some(Box::new(PackPanel::new(self.env.clone(), pack, true)))
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn page_button(&self) -> Option<Icon> {
        self.finder.is_none().then_some(Icon::Search)
    }

    fn on_page_button(&mut self, _cx: &mut EventCx) {
        let field = SearchField::new(self.env.store.l10n().t("get-dicts-search-placeholder")).closing();
        self.finder = Some(Finder::new(&self.env.store, field, ""));
    }

    fn finder(&self) -> Option<&Finder> {
        self.finder.as_ref()
    }

    fn finder_mut(&mut self) -> Option<&mut Finder> {
        self.finder.as_mut()
    }

    fn on_find(&mut self) {
        self.arrange();
    }

    fn stop_finding(&mut self) {
        self.finder = None;
        self.arrange();
    }

    fn found(&self, l10n: L10n) -> (String, Option<Cow<'static, str>>) {
        let count = self.items.iter().filter(|item| matches!(item, Item::Pack(_))).count();
        let nothing = count == 0 && !self.packs.is_empty();
        (l10n.count("dict-folders-count", count), nothing.then(|| l10n.t("get-dicts-empty-search")))
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, _cx: &mut EventCx) -> Action {
        if let Some(pack) = row_key(id, PACK) {
            self.next = Some(Next::Panel(Box::new(PackPanel::new(self.env.clone(), pack, true))));
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let counted = self.receive_languages();
        let news = self.downloads.revision() != self.status.revision;
        if news {
            let before = std::mem::replace(&mut self.status, self.downloads.status());
            self.arrange();
            self.finished(&before, cx);
        } else if counted {
            self.arrange();
        }
    }

    /// Scripted screenshots wait for the catalog and the books' languages.
    fn busy(&self) -> bool {
        self.status.fetching || self.counting.is_some()
    }

    /// Not while searching: what was typed would be lost.
    fn can_auto_turn(&self) -> bool {
        self.finder.is_none()
    }
}

#[cfg(test)]
pub(super) mod tests;
