//! What the other readers on the device have: KOReader's places and marks, and
//! the places of Amazon's reader. Both are read while their page shows, once the
//! library has scanned the folders chosen before (the bulk scan reads its
//! index), one after the other. While a book is open the library is paused, so
//! they read the saved index as it is.

use std::path::PathBuf;

use crate::i18n::L10n;
use crate::koreader::bulk::Origin;
use crate::library::worker::Worker as LibraryWorker;
use crate::platform::Waker;
use crate::screens::koreader_import::Flow;
use crate::store::Store;

/// The readers that are there, as found when setup opened, so that its pages
/// stay the same.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Imports {
    pub koreader: bool,
    pub amazon: bool,
}

impl Imports {
    pub(super) fn on_this_device() -> Self {
        Self {
            koreader: crate::koreader::bulk::koreader_dir().is_some_and(|k| k.is_dir()),
            amazon: crate::library::amazon::is_store(),
        }
    }

    pub(super) fn any(self) -> bool {
        self.koreader || self.amazon
    }

    pub(super) fn has(self, origin: Origin) -> bool {
        match origin {
            Origin::Koreader => self.koreader,
            Origin::Amazon => self.amazon,
        }
    }
}

/// What was brought over from each reader, for when the screen turns: the
/// language it is said in, and the text.
pub(super) type Brought = [Option<(&'static str, String)>; 2];

const ORIGINS: [Origin; 2] = [Origin::Koreader, Origin::Amazon];

#[derive(Default)]
struct Source {
    /// The scan, and what it found; None before it starts and while the
    /// panel has it.
    flow: Option<Flow>,
    /// What it had found, while the panel has it.
    lent: Option<String>,
    /// What was brought over.
    done: Option<String>,
}

pub(super) struct Readers {
    pub(super) imports: Imports,
    store: Store,
    waker: Waker,
    /// The one its texts are in: another may be saved before setup is built
    /// again in it.
    language: &'static str,
    /// Only with one of them.
    library: Option<LibraryWorker>,
    /// The book open in the reader under Settings: it is left out.
    open: Option<String>,
    /// The folders that were scanned for them.
    folders: Vec<PathBuf>,
    sources: [Source; 2],
}

impl Readers {
    pub(super) fn new(imports: Imports, brought: Brought, store: Store, waker: Waker) -> Self {
        let library = imports.any().then(|| store.library_worker(waker.clone()));
        let (folders, language) = (store.library_folders(), store.l10n().code());
        let sources = brought.map(|said| Source {
            done: said.filter(|(said_in, _)| *said_in == language).map(|(_, text)| text),
            ..Source::default()
        });
        Self { imports, store, waker, language, library, open: None, folders, sources }
    }

    pub(super) fn all_brought(&self) -> Brought {
        ORIGINS.map(|origin| self.source(origin).done.clone().map(|text| (self.language, text)))
    }

    fn source(&self, origin: Origin) -> &Source {
        &self.sources[origin as usize]
    }

    fn source_mut(&mut self, origin: Origin) -> &mut Source {
        &mut self.sources[origin as usize]
    }

    /// Reads them again without the book now open.
    pub(super) fn leave_out(&mut self, open: Option<String>) {
        self.open = open;
        self.read_others_again();
    }

    /// Hands the chosen folders to the library, and while the page `shows`
    /// starts what it waits for. Not while a panel has one of them.
    pub(super) fn sync(&mut self, shows: bool) {
        let Some(library) = &self.library else { return };
        let folders = self.store.library_folders();
        library.set_roots(folders.clone());
        if !shows {
            // A scan of a whole library would slow the other pages, and one
            // that failed is tried again.
            for source in &mut self.sources {
                source.flow.take_if(|flow| !flow.found());
            }
            return;
        }
        if self.folders != folders {
            self.sources = Default::default();
        }
        if library.scanned().as_ref() != Some(&folders) && !library.paused() {
            return;
        }
        self.folders = folders;
        for origin in ORIGINS.into_iter().filter(|&origin| self.imports.has(origin)) {
            let source = &mut self.sources[origin as usize];
            if source.flow.is_none() && source.done.is_none() {
                let (store, waker) = (self.store.clone(), self.waker.clone());
                source.flow = Some(Flow::scan(origin, store, waker, self.open.clone()));
            }
            if source.flow.as_ref().is_some_and(Flow::scanning) {
                return;
            }
        }
    }

    /// Takes the scans' news. Whether something was found, or not.
    pub(super) fn on_background(&mut self, l10n: L10n) -> bool {
        let mut changed = false;
        for flow in self.sources.iter_mut().filter_map(|source| source.flow.as_mut()) {
            changed |= flow.on_background(l10n).0 && !flow.scanning();
        }
        changed
    }

    /// What it has, or that it is still looking.
    pub(super) fn says(&self, origin: Origin, l10n: L10n) -> String {
        let source = self.source(origin);
        match (source.done.as_ref().or(source.lent.as_ref()), &source.flow) {
            (Some(said), _) => said.clone(),
            (None, Some(flow)) if !flow.scanning() => flow.summary(l10n),
            _ => l10n.t("import-looking").into_owned(),
        }
    }

    /// Whether there is something to bring over.
    pub(super) fn offers(&self, origin: Origin) -> bool {
        let source = self.source(origin);
        source.lent.is_some() || source.flow.as_ref().is_some_and(Flow::importable)
    }

    /// What was found, for the panel.
    pub(super) fn lend(&mut self, origin: Origin, l10n: L10n) -> Option<Flow> {
        let source = self.source_mut(origin);
        let flow = source.flow.take_if(|flow| flow.importable())?;
        source.lent = Some(flow.summary(l10n));
        Some(flow)
    }

    /// The panel closed over `flow`. One that failed is read again.
    pub(super) fn put_back(&mut self, origin: Origin, flow: Flow) {
        let kept = flow.importable();
        *self.source_mut(origin) = Source { flow: kept.then_some(flow), ..Source::default() };
        if !kept {
            self.read_others_again();
        }
    }

    /// It was brought over.
    pub(super) fn brought(&mut self, origin: Origin, what: String) {
        *self.source_mut(origin) = Source { done: Some(what), ..Source::default() };
        self.read_others_again();
    }

    /// An import wrote: what the others found was held against the places
    /// before it.
    fn read_others_again(&mut self) {
        self.sources.iter_mut().for_each(|source| source.flow = None);
    }

    /// Not all of them were read yet.
    pub(super) fn busy(&self) -> bool {
        let reads = |origin: &Origin| {
            let source = self.source(*origin);
            source.done.is_none() && source.lent.is_none() && source.flow.as_ref().is_none_or(Flow::busy)
        };
        ORIGINS.iter().filter(|&&origin| self.imports.has(origin)).any(reads)
    }

    #[cfg(test)]
    pub(super) fn set(&mut self, origin: Origin, flow: Flow) {
        self.source_mut(origin).flow = Some(flow);
    }
}
