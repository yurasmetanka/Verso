//! Save books to, and calibre's Send books to (`page`): a choice of the
//! library folders. They come from Books' index snapshot (`Env::library`,
//! shared as-is when Settings opened over Books; never read from disk or
//! waited on here, and none means the library folders alone); each is a row
//! with its label, a check where chosen, and the built-in default first.

use std::path::PathBuf;
use std::sync::Arc;

use crate::geom::Rect;
use crate::screens::settings::picker::{ChecklistEvent, PagedChecklist};
use crate::screens::settings::{PageId, SettingsScreen, save};
use crate::screens::{Action, EventCx, RelayoutState, Screen};
use crate::store::Store;
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::list;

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

pub(in crate::screens::settings) struct CatalogFolderScreen {
    /// `CatalogFolder`, or `CalibreFolder` for where calibre sends books.
    page: PageId,
    store: Store,
    /// Books' index snapshot (`Env::library`), shared as-is; the
    /// subfolders it names are the ones offered. Held for the screen's
    /// life, so a reload after `on_return` offers the same folders.
    library: Option<Arc<crate::library::LibraryIndex>>,
    picker: PagedChecklist,
    /// The offered folders in row order (the default row is first and
    /// has no entry here).
    folders: Vec<PathBuf>,
    /// `Store::settings_saves` when the folders were read.
    settings_seen: u64,
}

impl CatalogFolderScreen {
    pub(in crate::screens::settings) fn new(
        page: PageId,
        t: &Theme,
        screen: Rect,
        store: Store,
        library: Option<Arc<crate::library::LibraryIndex>>,
    ) -> Self {
        let l10n = store.l10n();
        let picker = PagedChecklist::new(page.title(l10n), t, screen);
        let settings_seen = store.settings_saves();
        let mut this = Self { page, store, library, picker, folders: Vec::new(), settings_seen };
        this.reload(t);
        this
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
    fn offered(&self, roots: &[PathBuf]) -> Vec<PathBuf> {
        let tree =
            self.library.as_deref().map(|index| crate::library::collections::Collections::from_index(index, roots));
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

    fn reload(&mut self, t: &Theme) {
        let l10n = self.store.l10n();
        // One settings read: it holds both the choice and the roots
        // (`library_folders()` would read settings again per folder list,
        // and once per row before).
        let settings = self.store.settings();
        let roots = crate::store::folder_paths(&settings);
        let calibre = self.page == PageId::CalibreFolder;
        let chosen = if calibre { settings.calibre.folder } else { settings.catalog_folder };
        self.folders = self.offered(&roots);
        let (label, sub) = match roots.first() {
            Some(first) if calibre => (
                crate::calibre::DEFAULT_FOLDER.into(),
                l10n.fmt("calibre-folder-default-sub", &[("folder", folder_label(first, &roots).into())]),
            ),
            _ if calibre => (crate::calibre::DEFAULT_FOLDER.into(), l10n.t("calibre-folder-default").into_owned()),
            _ => (l10n.t("catalog-folder-default-row"), l10n.t("catalog-folder-auto").into_owned()),
        };
        let mut rows = vec![{
            let mut row = list::Row::new(label);
            if chosen.is_none() {
                row = row.check();
            }
            row.sub(sub)
        }];
        for folder in &self.folders {
            let mut row = list::Row::new(folder_label(folder, &roots));
            if chosen.as_deref() == Some(folder.as_path()) {
                row = row.check();
            }
            rows.push(row);
        }
        self.picker.set_rows(rows, t);
    }

    /// Saves the choice and pops back to the page with its link.
    fn choose(&mut self, index: usize, cx: &mut EventCx) -> Action {
        let folder = if index == 0 { None } else { self.folders.get(index - 1).cloned() };
        let store = self.store.clone();
        if self.page == PageId::CalibreFolder {
            save(&store, cx, "settings-what-calibre-folder", |s| s.calibre.folder = folder);
        } else {
            save(&store, cx, "settings-what-catalog-folder", |s| s.catalog_folder = folder);
        }
        self.settings_seen = self.store.settings_saves();
        Action::Pop
    }

    #[cfg(test)]
    pub(super) fn row_rect(&self, i: usize) -> Rect {
        self.picker.list.row_rect(i)
    }

    #[cfg(test)]
    pub(super) fn offered_folders(&self) -> &[PathBuf] {
        &self.folders
    }
}

impl Screen for CatalogFolderScreen {
    fn name(&self) -> &'static str {
        self.page.log_name()
    }

    fn relayout_state(&self, state: &mut RelayoutState) {
        state.settings.push(SettingsScreen::Page(self.page));
    }

    fn take_page_change(&mut self) -> bool {
        self.picker.take_turned()
    }

    fn can_auto_turn(&self) -> bool {
        true
    }

    fn on_return(&mut self, cx: &mut EventCx) {
        self.reload(cx.theme);
        cx.redraw();
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        self.picker.draw(cx);
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        match self.picker.on_gesture(&g, cx) {
            ChecklistEvent::Back => Action::Pop,
            ChecklistEvent::Tapped(i) => self.choose(i, cx),
            ChecklistEvent::None => Action::None,
        }
    }

    fn on_key(&mut self, key: crate::platform::KeyAction, cx: &mut EventCx) -> Action {
        self.picker.on_key(key, cx);
        Action::None
    }

    /// The choice saved elsewhere (the web app) shows on return; a
    /// settings save since the folders were read reloads them.
    fn on_background(&mut self, cx: &mut EventCx) {
        if self.store.settings_saves() != self.settings_seen {
            self.settings_seen = self.store.settings_saves();
            self.reload(cx.theme);
            cx.redraw();
        }
    }
}
