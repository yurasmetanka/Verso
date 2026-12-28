//! What the dictionary pages know: one set's dictionaries in the order used,
//! every set, the folders and the word forms, as the dictionary worker last
//! said. A page and the panel over it share one shelf.
//!
//! An edit shows at once and goes to the worker, which works through them in
//! order; its reply to the newest one replaces what shows. While the worker
//! deletes a dictionary nothing else can be changed: a newer request would take
//! the place of the delete's reply and lose its failure. One from Get more is
//! removed by the downloads instead, after what they do now, which can take
//! minutes: only that dictionary can't be changed meanwhile.

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use verso_update::Pack;
use verso_update::check::Module;

use crate::dictionary::downloads::{Folder, Installed};
use crate::dictionary::sets::{DEFAULT, Edit, InvalidLanguageTag, Preferences, Set};
use crate::dictionary::worker::{FLUSH_WAIT, Flushed, Reply, Warning, Worker};
use crate::dictionary::{Dictionary, Source, WordFormsSource, WordFormsStatus};
use crate::i18n::L10n;
use crate::screens::EventCx;
use crate::screens::format::install_error_plain;
use crate::screens::settings::Env;

/// The module with Russian word forms.
pub(super) const RUSSIAN_FORMS: &str = "wordforms-ru";
/// The first draw waits this long for the worker, which mostly has the list
/// already: the page then opens once, not empty first.
const FIRST_WAIT: Duration = Duration::from_millis(80);

pub(in crate::screens) fn set_display_name<'a>(set: &'a Set, l10n: L10n) -> Cow<'a, str> {
    if set.id == DEFAULT && set.name == "Default" { l10n.t("dicts-set-default") } else { Cow::Borrowed(&set.name) }
}

/// One dictionary of a set: a discovered one, or saved preferences for one
/// that is not on disk now. Only a found one has a path or source.
#[derive(Clone)]
pub(super) enum Item {
    Found(Dictionary),
    Missing { id: String, disabled: bool },
}

impl Item {
    pub(super) fn id(&self) -> &str {
        match self {
            Item::Found(d) => &d.id,
            Item::Missing { id, .. } => id,
        }
    }

    pub(super) fn name(&self) -> &str {
        match self {
            Item::Found(d) => &d.name,
            Item::Missing { id, .. } => id,
        }
    }

    pub(super) fn is_on(&self) -> bool {
        match self {
            Item::Found(d) => !d.disabled,
            Item::Missing { disabled, .. } => !disabled,
        }
    }

    fn set_disabled(&mut self, value: bool) {
        match self {
            Item::Found(d) => d.disabled = value,
            Item::Missing { disabled, .. } => *disabled = value,
        }
    }
}

/// A dictionary whose files the worker deletes; `request` answers.
struct Deleting {
    dictionary: String,
    request: u64,
}

/// A pack the downloads remove, as in Get more.
struct Removing {
    pack: String,
    name: String,
}

pub(super) type Shared = Rc<RefCell<Shelf>>;

pub(super) struct Shelf {
    pub(super) env: Env,
    /// None where a page only lists its rows for search.
    worker: Option<Worker>,
    /// The set whose dictionaries `items` are.
    pub(super) set: String,
    pub(super) sets: Vec<Set>,
    pub(super) items: Vec<Item>,
    unprepared: Vec<String>,
    pub(super) sources: Vec<Source>,
    pub(super) warnings: Vec<Warning>,
    pub(super) word_forms: Vec<WordFormsStatus>,
    /// The Russian word-forms pack, when it isn't installed, a set covers
    /// Russian and Downloads can install it.
    pub(super) offer: Option<Module>,
    /// The packs from Get more.
    packs: Installed,
    request: u64,
    /// The worker's revision when it was last asked.
    revision: u64,
    pending: bool,
    pub(super) loaded: bool,
    deleting: Option<Deleting>,
    removing: Vec<Removing>,
    /// The dictionaries deleted since the page opened.
    deleted: Vec<String>,
    /// What was done and what failed, to say in toasts: from a reply taken
    /// before there was one.
    say: Vec<Result<String, String>>,
}

impl Shelf {
    /// `opened`: the page shows, so the worker is asked for the list.
    pub(super) fn new(env: Env, set: &str, opened: bool) -> Shared {
        let worker = opened.then(|| Worker::new(env.store.clone(), env.waker.clone()));
        let mut this = Self {
            env,
            worker,
            set: set.to_owned(),
            sets: Vec::new(),
            items: Vec::new(),
            unprepared: Vec::new(),
            sources: Vec::new(),
            warnings: Vec::new(),
            word_forms: Vec::new(),
            offer: None,
            packs: Installed::default(),
            request: 0,
            revision: 0,
            pending: false,
            loaded: false,
            deleting: None,
            removing: Vec::new(),
            deleted: Vec::new(),
            say: Vec::new(),
        };
        this.catalog(false);
        if let Some(reply) = this.worker.as_ref().and_then(|worker| worker.receive_wait(FIRST_WAIT)) {
            this.take(reply);
        }
        Rc::new(RefCell::new(this))
    }

    pub(super) fn is_pending(&self) -> bool {
        self.pending
    }

    /// Asks for the list; `rescan` looks through the folders again.
    pub(super) fn catalog(&mut self, rescan: bool) {
        let set = self.set.clone();
        self.ask(|worker| worker.catalog_in(&set, rescan));
    }

    /// The same, if something changed since.
    pub(super) fn refresh(&mut self) {
        if self.worker.as_ref().is_some_and(|worker| worker.revision() != self.revision) {
            self.catalog(false);
        }
    }

    fn ask(&mut self, request: impl FnOnce(&Worker) -> u64) {
        let Some(worker) = &self.worker else { return };
        self.request = request(worker);
        self.revision = worker.revision();
        self.pending = true;
    }

    pub(super) fn current_set(&self) -> Option<&Set> {
        self.sets.iter().find(|s| s.id == self.set)
    }

    pub(super) fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.id() == id)
    }

    fn source(&self, d: &Dictionary) -> Option<&Source> {
        self.sources.get(d.source)
    }

    /// What is wrong with it, in a line; where it is, if another in the list
    /// has its name.
    pub(super) fn trouble(&self, item: &Item, l10n: L10n) -> Option<String> {
        let d = match item {
            Item::Missing { .. } => return Some(l10n.t("dicts-missing").into_owned()),
            Item::Found(d) => d,
        };
        if self.unprepared.contains(&d.id) {
            Some(l10n.t("dicts-needs-preparation").into_owned())
        } else if d.error.is_some() {
            Some(l10n.t("dicts-not-read").into_owned())
        } else {
            let same = self.items.iter().filter(|other| other.name() == d.name).count();
            (same > 1).then(|| d.location(&self.sources))
        }
    }

    /// The pack a dictionary came from, as `installed.json` recorded it.
    pub(super) fn pack(&self, d: &Dictionary) -> Option<&Pack> {
        self.packs.pack(self.pack_id(d)?)
    }

    fn pack_id<'a>(&self, d: &'a Dictionary) -> Option<&'a str> {
        self.source(d).filter(|source| source.downloads)?;
        d.path.parent()?.file_name()?.to_str()
    }

    pub(super) fn is_downloaded(&self, d: &Dictionary) -> bool {
        self.source(d).is_some_and(|source| source.downloads)
    }

    /// Whether it can be deleted here: one from Get more, or in Verso's own
    /// folder. Another folder's dictionary can only be turned off.
    pub(super) fn can_delete(&self, d: &Dictionary) -> bool {
        self.source(d).is_some_and(|source| source.native) || self.pack(d).is_some()
    }

    /// Whether the downloads have something to do for it, such as an update:
    /// it can't be deleted until that is done or stopped.
    pub(super) fn is_downloading(&self, d: &Dictionary) -> bool {
        self.pack(d).is_some_and(|pack| self.env.store.dictionary_downloads().status().has_job(&pack.id))
    }

    /// Whether the worker is deleting files, which nothing may interrupt.
    pub(super) fn is_locked(&self) -> bool {
        self.deleting.is_some()
    }

    /// Whether this one is being deleted, or waits for it.
    pub(super) fn deletes(&self, item: &Item) -> bool {
        let Item::Found(d) = item else { return false };
        self.deleting.as_ref().is_some_and(|deleting| deleting.dictionary == d.id)
            || self.pack_id(d).is_some_and(|id| self.removing.iter().any(|removing| removing.pack == id))
    }

    pub(super) fn can_change(&self, item: &Item) -> bool {
        !self.is_locked() && !self.deletes(item)
    }

    /// Whether `id` was deleted, so that it is gone is no news.
    pub(super) fn has_deleted(&self, id: &str) -> bool {
        self.deleted.iter().any(|deleted| deleted == id)
    }

    /// Whether the page can be rebuilt: it would lose how a delete went that
    /// runs or just ended, but finds one that waits again (`find_removals`).
    pub(super) fn can_turn(&self) -> bool {
        if self.is_locked() {
            return false;
        }
        if self.removing.is_empty() {
            return true;
        }
        let status = self.env.store.dictionary_downloads().status();
        self.removing.iter().all(|removing| status.waits_for_removal(&removing.pack))
    }

    pub(super) fn delete(&mut self, d: &Dictionary) {
        if self.is_locked() {
            return;
        }
        if let Some(pack) = self.pack(d) {
            let removing = Removing { pack: pack.id.clone(), name: pack.name.clone() };
            if self.env.store.dictionary_downloads().remove(&removing.pack, &self.env.waker) {
                self.removing.push(removing);
            }
            return;
        }
        let set = self.set.clone();
        self.ask(|worker| worker.delete(&set, &d.id));
        self.deleting = Some(Deleting { dictionary: d.id.clone(), request: self.request });
    }

    /// Follows the removals asked for before this page was built, or in Get
    /// more.
    pub(super) fn find_removals(&mut self) {
        if self.worker.is_none() {
            return;
        }
        let status = self.env.store.dictionary_downloads().status();
        let mut new = status.removals().filter(|id| !self.removing.iter().any(|r| r.pack == *id)).peekable();
        if new.peek().is_none() {
            return;
        }
        let installed = Installed::read(&Folder::new(self.env.store.dictionary_downloads_dir()));
        let found = new.filter_map(|id| installed.pack(id));
        let found: Vec<_> = found.map(|pack| Removing { pack: pack.id.clone(), name: pack.name.clone() }).collect();
        self.removing.extend(found);
    }

    /// Reads a dictionary again after it failed.
    pub(super) fn retry(&mut self, id: &str) {
        let set = self.set.clone();
        self.ask(|worker| worker.retry(&set, id));
    }

    /// Applies an edit here first, so the page answers each tap at once, then
    /// saves it through the worker. False, with a toast, for one that can't be.
    pub(super) fn edit(&mut self, edit: Edit, cx: &mut EventCx) -> bool {
        if !self.loaded || self.is_locked() {
            return false;
        }
        let mut preferences = Preferences { sets: self.sets.clone() };
        if let Err(error) = preferences.edit(edit.clone()) {
            let why = if error.is::<InvalidLanguageTag>() {
                cx.l10n.t("dicts-invalid-language-tag").into_owned()
            } else {
                error.to_string()
            };
            cx.toast_error(why);
            return false;
        }
        self.sets = preferences.sets;
        match &edit {
            Edit::Disabled { dictionary, disabled, .. } => {
                if let Some(item) = self.items.iter_mut().find(|item| item.id() == dictionary) {
                    item.set_disabled(*disabled);
                }
            }
            Edit::Forget { dictionary, .. } => self.items.retain(|item| item.id() != dictionary),
            _ => {}
        }
        self.order_items();
        self.ask(|worker| worker.edit(edit));
        true
    }

    /// Moves a dictionary to be the `to`th of the list, dragged there or a
    /// step at a time. Its place in the set also counts those the list doesn't
    /// show.
    pub(super) fn place(&mut self, dictionary: &str, to: usize, cx: &mut EventCx) {
        let position = self
            .items
            .get(to)
            .and_then(|neighbour| self.current_set()?.dictionaries.iter().position(|p| p.id == neighbour.id()));
        let Some(position) = position else {
            return cx.toast_error(cx.l10n.t("dicts-cannot-move"));
        };
        let (set, dictionary) = (self.set.clone(), dictionary.to_owned());
        self.edit(Edit::MoveDictionary { set, dictionary, position }, cx);
    }

    /// Where `id` is among those that are on, and how many are.
    pub(super) fn rank(&self, id: &str) -> Option<(usize, usize)> {
        let mut on = self.items.iter().filter(|item| item.is_on());
        let count = on.clone().count();
        on.position(|item| item.id() == id).map(|at| (at, count))
    }

    fn order_items(&mut self) {
        let Some(set) = self.sets.iter().find(|s| s.id == self.set) else { return };
        let position = |id: &str| set.dictionaries.iter().position(|p| p.id == id).unwrap_or(usize::MAX);
        self.items.sort_by_key(|item| position(item.id()));
    }

    fn take(&mut self, reply: Reply) {
        if reply.id != self.request {
            return;
        }
        self.pending = false;
        self.loaded = true;
        self.sets = reply.sets;
        self.unprepared = reply.unprepared;
        let going = self.items.iter().filter(|item| self.deletes(item)).map(|item| item.id().to_owned());
        let going: Vec<_> = going.collect();
        // The worker applied the set to the found dictionaries; missing ones
        // take their saved place and state.
        self.items = reply.dictionaries.into_iter().map(Item::Found).collect();
        if let Some(set) = self.sets.iter().find(|s| s.id == reply.active_set) {
            let disabled = |id: &str| set.dictionaries.iter().find(|p| p.id == id).is_none_or(|p| p.disabled);
            let missing = reply.missing.into_iter().map(|id| Item::Missing { disabled: disabled(&id), id });
            self.items.extend(missing);
            self.order_items();
        }
        self.sources = reply.sources;
        self.warnings = reply.warnings;
        self.word_forms = reply.word_forms;
        let store = &self.env.store;
        self.packs = Installed::read(&Folder::new(store.dictionary_downloads_dir()));
        self.offer =
            wants_russian_forms(&self.sets, &self.word_forms).then(|| store.updates().offer(RUSSIAN_FORMS)).flatten();
        // The delete's reply, or a newer one: the worker answers in order.
        self.deleting.take_if(|deleting| reply.id >= deleting.request);
        self.deleted.extend(going.into_iter().filter(|id| !self.items.iter().any(|item| item.id() == id)));
        let l10n = store.l10n();
        self.say.extend(reply.change_error.map(Err));
        self.say.extend(
            reply
                .save_error
                .map(|error| Err(l10n.fmt("dicts-save-prefs-error", &[("error", error.text(l10n).into())]))),
        );
    }

    /// The worker's news, and the downloads' about packs being removed.
    pub(super) fn on_background(&mut self, cx: &mut EventCx) {
        if let Some(reply) = self.worker.as_ref().and_then(Worker::receive) {
            self.take(reply);
        }
        self.follow_removals(cx);
        for text in std::mem::take(&mut self.say) {
            match text {
                Ok(done) => cx.toast(done, None),
                Err(why) => cx.toast_error(why),
            }
        }
    }

    /// Says how the removals that ended went. One that was stopped in Get more
    /// is no news.
    fn follow_removals(&mut self, cx: &EventCx) {
        // Asking for the list now would lose the reply to an edit or a delete.
        if self.removing.is_empty() || self.pending {
            return;
        }
        let downloads = self.env.store.dictionary_downloads();
        let status = downloads.status();
        let (still, ended): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.removing).into_iter().partition(|r| status.removals().any(|id| id == r.pack));
        self.removing = still;
        for Removing { pack, name } in &ended {
            if let Some((_, error)) = status.failed.iter().find(|(id, _)| id == pack) {
                self.say.push(Err(install_error_plain(error, cx.l10n)));
            } else if !downloads.is_installed(pack) {
                self.say.push(Ok(cx.l10n.fmt("get-dicts-toast-removed", &[("name", name.as_str().into())])));
                self.take_out(pack);
            }
        }
        if !ended.is_empty() {
            self.catalog(false);
        }
    }

    /// Takes the dictionaries of a removed pack out of the list, before the
    /// worker's answer.
    fn take_out(&mut self, pack: &str) {
        let of_pack = |item: &Item| matches!(item, Item::Found(d) if self.pack_id(d) == Some(pack));
        let (gone, rest) = self.items.iter().cloned().partition::<Vec<_>, _>(of_pack);
        self.items = rest;
        self.deleted.extend(gone.iter().map(|item| item.id().to_owned()));
    }

    /// The app exits next and the worker with it, so an edit still queued
    /// behind a pack install or a scan keeps the app open until it's saved.
    pub(super) fn on_quit(&self) -> anyhow::Result<()> {
        let Some(worker) = &self.worker else { return Ok(()) };
        match worker.flush_within(FLUSH_WAIT)? {
            Flushed::Saved => Ok(()),
            Flushed::StillSaving => Err(anyhow::anyhow!(self.env.store.l10n().t("exit-dictionary-busy"))),
        }
    }

    /// Waits for the worker's answer.
    #[cfg(test)]
    pub(super) fn wait(&mut self) {
        while self.pending {
            let reply = self.worker.as_ref().and_then(|worker| worker.receive_wait(Duration::from_secs(5)));
            self.take(reply.expect("no answer"));
        }
    }
}

/// Whether Russian word forms are worth offering: a set covers Russian and
/// the pack isn't installed.
pub(super) fn wants_russian_forms(sets: &[Set], forms: &[WordFormsStatus]) -> bool {
    sets.iter().any(|s| s.languages.iter().any(|l| l == "ru"))
        && forms.iter().any(|f| f.language == "ru" && f.source == WordFormsSource::NotInstalled)
}
