//! Save books to, and calibre's Send books to (`page`): a choice of the
//! library folders. They come from Books' index snapshot (`Env::library`,
//! shared as-is when Settings opened over Books; never read from disk or
//! waited on here, and none means the library folders alone); each is a row
//! with its label, a check where chosen, and the built-in default first.
//! Choosing one goes back.

use std::path::PathBuf;

use crate::gfx::Icon;
use crate::library::LibraryIndex;
use crate::screens::settings::model::{End, Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use crate::screens::settings::{Env, PageId, save};
use crate::screens::{Action, EventCx};
use crate::store::Store;

/// The kind of the folders' row ids (`row_for`), and the default's id.
const FOLDER: &str = "folder";
pub(super) const DEFAULT: RowId = "default";

/// The *Save books to* row's value: the chosen folder's name, or the
/// built-in default where `catalog_folder` is unset.
pub(in crate::screens::settings) fn catalog_folder_summary(store: &Store) -> String {
    let l10n = store.l10n();
    match store.settings().catalog_folder.as_deref() {
        Some(folder) => folder_label(folder, &store.library_folders()),
        None => l10n.t("catalog-folder-default").into_owned(),
    }
}

/// Calibre's *Send books to* value: the chosen folder, or the default
/// Calibre folder in the first library folder.
pub(in crate::screens::settings) fn calibre_folder_summary(store: &Store) -> String {
    let roots = store.library_folders();
    match (store.settings().calibre.folder, roots.first()) {
        (Some(folder), _) => folder_label(&folder, &roots),
        (None, Some(first)) => folder_label(&first.join(crate::calibre::DEFAULT_FOLDER), &roots),
        (None, None) => crate::calibre::DEFAULT_FOLDER.to_owned(),
    }
}

/// A folder's label inside its library roots, as the web app's folder
/// lists spell them (`transfer::books::folder_label`; Phase 9 shares it).
fn folder_label(folder: &std::path::Path, roots: &[PathBuf]) -> String {
    let roots = crate::library::collections::distinct_roots(roots);
    for root in &roots {
        if let Ok(rel) = folder.strip_prefix(root) {
            if rel.as_os_str().is_empty() {
                return crate::library::collections::name(root);
            }
            let tail: String =
                rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join(" / ");
            return if roots.len() == 1 {
                tail
            } else {
                format!("{} / {tail}", crate::library::collections::name(root))
            };
        }
    }
    crate::library::collections::name(folder)
}

pub(in crate::screens::settings) struct CatalogFolderPage {
    /// `CatalogFolder`, or `CalibreFolder` for where calibre sends books.
    page: PageId,
    env: Env,
    /// It shows; search only finds the page itself, not each folder.
    opened: bool,
    /// The library folders, and those offered, in the order of their rows.
    roots: Vec<PathBuf>,
    folders: Vec<PathBuf>,
    /// `Store::settings_saves` when the folders were read.
    settings_seen: u64,
    next: Option<Next>,
}

impl CatalogFolderPage {
    pub(in crate::screens::settings) fn new(page: PageId, env: Env, opened: bool) -> Self {
        let (roots, folders) = Default::default();
        let mut this = Self { page, env, opened, roots, folders, settings_seen: 0, next: None };
        if opened {
            this.reload();
        }
        this
    }

    fn reload(&mut self) {
        self.settings_seen = self.env.store.settings_saves();
        self.roots = self.env.store.library_folders();
        self.folders = offered(self.env.library.as_deref(), &self.roots);
    }

    /// The chosen folder; None for the default.
    fn chosen(&self) -> Option<PathBuf> {
        let settings = self.env.store.settings();
        if self.page == PageId::CalibreFolder { settings.calibre.folder } else { settings.catalog_folder }
    }

    fn default_row(&self) -> Row {
        let l10n = self.env.store.l10n();
        if self.page != PageId::CalibreFolder {
            return Row::link(DEFAULT, l10n.t("catalog-folder-default-row")).sub(l10n.t("catalog-folder-auto"));
        }
        let place = match self.roots.first() {
            Some(first) => {
                l10n.fmt("calibre-folder-default-sub", &[("folder", folder_label(first, &self.roots).into())])
            }
            None => l10n.t("calibre-folder-default").into_owned(),
        };
        Row::link(DEFAULT, crate::calibre::DEFAULT_FOLDER).sub(place)
    }
}

/// The library folders to offer, from Books' index snapshot: the
/// configured library roots (read once, by the caller), then their
/// subfolders that hold books (from the snapshot's Collections).
/// No folder's existence is probed here: the snapshot's folders are
/// ones a scan found, and a root that has vanished since is still
/// offered — choosing it is checked at save, like any folder.
/// With no snapshot (no Books under Settings), the roots alone are
/// offered. A folder outside every library root is never offered, nor
/// the device store's folder (Collections' `store_books`), which belongs
/// to the store and isn't scanned for books saved there.
fn offered(library: Option<&LibraryIndex>, roots: &[PathBuf]) -> Vec<PathBuf> {
    let tree = library.map(|index| crate::library::collections::Collections::from_index(index, roots));
    let mut existing: Vec<PathBuf> = Vec::new();
    for root in roots {
        if !existing.contains(root) {
            existing.push(root.clone());
        }
    }
    let mut subs: Vec<PathBuf> = tree.as_ref().map_or_else(Vec::new, |tree| {
        tree.folders
            .keys()
            .filter(|p| !existing.contains(*p) && tree.store_books.as_ref() != Some(*p))
            .cloned()
            .collect()
    });
    subs.sort_by_cached_key(|p| {
        let root_pos = roots.iter().position(|r| p.starts_with(r)).unwrap_or(usize::MAX);
        (root_pos, folder_label(p, roots).to_lowercase(), p.clone())
    });
    let mut out = Vec::new();
    for root in &existing {
        out.push(root.clone());
        for sub in subs.iter().filter(|p| p.starts_with(root)) {
            out.push(sub.clone());
        }
    }
    out
}

impl Page for CatalogFolderPage {
    fn id(&self) -> PageId {
        self.page
    }

    fn sections(&self) -> Vec<Section> {
        if !self.opened {
            return Vec::new();
        }
        let chosen = self.chosen();
        let end = |on: bool| if on { End::Icon(Icon::Check) } else { End::Nothing };
        let row = |folder: &PathBuf| {
            Row::link(row_for(FOLDER, &folder.to_string_lossy()), folder_label(folder, &self.roots))
                .end(end(chosen.as_ref() == Some(folder)))
        };
        let default = self.default_row().end(end(chosen.is_none()));
        vec![Section::new(std::iter::once(default).chain(self.folders.iter().map(row)).collect())]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, cx: &mut EventCx) -> Action {
        let folder = match row_key(id, FOLDER) {
            Some(key) => match self.folders.iter().find(|folder| folder.to_string_lossy() == key) {
                Some(folder) => Some(folder.clone()),
                None => return Action::None,
            },
            None => None,
        };
        let store = &self.env.store;
        let saved = if self.page == PageId::CalibreFolder {
            save(store, cx, "settings-what-calibre-folder", |s| s.calibre.folder = folder)
        } else {
            save(store, cx, "settings-what-catalog-folder", |s| s.catalog_folder = folder)
        };
        if saved {
            self.next = Some(Next::Back);
        }
        Action::None
    }

    /// The library folders changed elsewhere (the web app).
    fn on_background(&mut self, _cx: &mut EventCx) {
        if self.opened && self.env.store.settings_saves() != self.settings_seen {
            self.reload();
        }
    }
}
