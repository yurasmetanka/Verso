//! Folders, behind Library: the folders with books as switches, those chosen
//! and those a walk of the storage finds ([`FolderChoice`], which setup shows
//! too), with how many books each holds; then Add a folder (`add_folder`).
use std::path::Path;

use crate::i18n::L10n;
use crate::library::discovery::COUNT_CAP;
use crate::screens::folder_choice::{FolderChoice, Listed, chosen_folders};
use crate::screens::folders::display_folder;
use crate::screens::{Action, EventCx};
use crate::store::Store;

use super::add_folder::{AddFolderPage, AddTo};
use super::model::{Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use super::{Env, PageId};

/// The kind of the folders' row ids (`row_for`).
const FOLDER: &str = "folder";

/// A folder's own name, without where it is.
pub(super) fn name(path: &Path, l10n: L10n) -> String {
    // The storage itself has a name of its own.
    if crate::store::storage_root().is_some_and(|root| root == path) {
        return display_folder(path, l10n);
    }
    path.file_name().map_or_else(|| display_folder(path, l10n), |name| name.to_string_lossy().into_owned())
}

/// A folder's switch, with how many books it holds: for setup's page too.
pub(super) fn folder_row(choice: &FolderChoice, folder: &Listed, l10n: L10n) -> Row {
    let on = choice.ticked(&folder.path);
    let name_of = |folder: &Listed| name(&folder.path, l10n);
    let name = name_of(folder);
    let mut line = match folder.books {
        None => String::new(),
        Some(_) if folder.missing => l10n.t("dict-folders-not-found").into_owned(),
        Some(0) => l10n.t("folder-choice-zero-books").into_owned(),
        Some(n) if n >= COUNT_CAP => l10n.t("folder-choice-cap-books").into_owned(),
        Some(n) => l10n.count("folder-choice-books-count", n),
    };
    if !on && folder.books.is_some_and(|n| n > 0) {
        line = l10n.fmt("library-folders-hidden", &[("books", line.into())]);
    }
    let parent = folder.path.parent().filter(|_| name != display_folder(&folder.path, l10n));
    let same_name = choice.rows().iter().filter(|other| name_of(other) == name).count() > 1;
    // Where it is, when its name doesn't say: another has the same, or
    // it is inside a folder of the storage.
    let inside = parent.is_some_and(|parent| Some(parent) != crate::store::storage_root().as_deref());
    if let Some(parent) = folder.path.parent().filter(|_| same_name || inside) {
        let place = parent.display().to_string();
        line = if line.is_empty() {
            place
        } else {
            l10n.fmt("library-folders-place", &[("books", line.into()), ("place", place.into())])
        };
    }
    if folder.koreader_home {
        line = l10n.fmt("library-folders-koreader", &[("books", line.into())]);
    }
    Row::switch(row_for(FOLDER, &folder.path.to_string_lossy()), name, on)
        .note(line)
        .enabled(!Store::library_folders_overridden())
}

/// The switch `id` of one of `choice`'s folders was tapped. Whether it is one.
pub(super) fn switch_folder(choice: &mut FolderChoice, id: RowId, cx: &mut EventCx) -> bool {
    let Some(path) = row_key(id, FOLDER) else { return false };
    if let Some(i) = choice.rows().iter().position(|row| row.path == Path::new(path)) {
        choice.toggle(i, cx);
    }
    true
}

pub(super) struct LibraryFoldersPage {
    env: Env,
    /// None where the page only lists its rows for search.
    choice: Option<FolderChoice>,
    /// `Store::settings_saves` when the folders were read.
    settings_seen: u64,
    next: Option<Next>,
}

impl LibraryFoldersPage {
    pub(super) fn new(env: Env, opened: bool) -> Self {
        let l10n = env.store.l10n();
        let choice = opened.then(|| FolderChoice::new(env.store.clone(), env.waker.clone(), false, l10n));
        Self { settings_seen: env.store.settings_saves(), env, choice, next: None }
    }
}

impl Page for LibraryFoldersPage {
    fn id(&self) -> PageId {
        PageId::LibraryFolders
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let mut rows = Vec::new();
        if let Some(choice) = &self.choice {
            rows.extend(choice.rows().iter().map(|folder| folder_row(choice, folder, l10n)));
        }
        let add = Row::button("add", l10n.t("folders-add"));
        rows.push(add.enabled(!Store::library_folders_overridden()));
        rows.push(Row::text("note", l10n.t("library-folders-about")));
        // Under the note, so that nothing moves when the walk ends.
        if let Some(status) = self.choice.as_ref().and_then(FolderChoice::status_text) {
            rows.push(Row::text("status", status));
        }
        vec![Section::new(rows)]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, cx: &mut EventCx) -> Action {
        let Some(choice) = &mut self.choice else { return Action::None };
        if switch_folder(choice, id, cx) {
            return Action::None;
        }
        if id == "add" {
            self.next = Some(Next::Page(Box::new(AddFolderPage::new(self.env.clone(), AddTo::Library, None))));
        }
        Action::None
    }

    /// Follows the walk, and folders changed elsewhere (not the switches'
    /// own saves).
    fn on_background(&mut self, cx: &mut EventCx) {
        let Some(choice) = &mut self.choice else { return };
        choice.on_background(cx);
        if self.env.store.settings_saves() != self.settings_seen {
            self.settings_seen = self.env.store.settings_saves();
            if chosen_folders(&self.env.store) != choice.folders() {
                choice.reload();
            }
        }
    }

    /// A folder may have been added: count again.
    fn on_return(&mut self, _cx: &mut EventCx) {
        self.settings_seen = self.env.store.settings_saves();
        if let Some(choice) = &mut self.choice {
            choice.reload();
        }
    }

    fn busy(&self) -> bool {
        self.choice.as_ref().is_some_and(FolderChoice::busy)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::super::tests::Bench;
    use super::*;
    use crate::geom::Rect;
    use crate::screens::Screen as _;

    impl Bench {
        fn folder(&self, path: &Path) -> Rect {
            self.frame.control(row_for(FOLDER, &path.to_string_lossy()))
        }
    }

    /// Each folder is a switch with its books, "hidden" while it is off; two of
    /// one name say where they are, one that is gone says so, and the last one
    /// that is on stays on.
    #[test]
    fn folders_are_switched_named_and_added() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let root = std::fs::canonicalize(dir.path()).unwrap();
        let [docs, books, backup] = ["documents", "books", "backup/books"].map(|name| root.join(name));
        for (folder, n) in [(&docs, 2), (&books, 1)] {
            std::fs::create_dir_all(folder).unwrap();
            (0..n).for_each(|i| std::fs::write(folder.join(format!("{i}.epub")), b"").unwrap());
        }
        let save = |folders: &[&PathBuf]| {
            let folders = folders.iter().map(|&f| f.clone()).collect();
            store.update_settings(|s| s.library_folders = Some(folders)).unwrap();
        };
        save(&[&docs, &books, &backup]);
        assert_eq!(PageId::LibraryFolders.summary(&store), "3");
        let mut b = Bench::new(&store, PageId::LibraryFolders);
        b.settle();
        let line = |b: &Bench, path: &Path| {
            let id = row_for(FOLDER, &path.to_string_lossy());
            b.frame.list().rows().find(|row| row.id == Some(id)).map(|row| (row.name.clone(), row.sub.clone().unwrap()))
        };
        let place = |path: &Path| path.parent().unwrap().display().to_string();
        let same = |what: &str, path: &Path| Some(("books".to_owned(), format!("{what}, in {}", place(path))));
        assert_eq!(line(&b, &books), same("1 book", &books));
        assert_eq!(line(&b, &backup), same("Not found", &backup));

        let row = b.folder(&docs);
        b.tap(row);
        assert_eq!(store.library_folders(), [books.clone(), backup.clone()]);
        assert!(line(&b, &docs).unwrap().1.starts_with("2 books, hidden"));
        let row = b.folder(&books);
        b.tap(row);
        let row = b.folder(&backup);
        assert_eq!(b.tap(row).1.as_deref(), Some("Keep at least one folder"));
        assert_eq!(store.library_folders(), std::slice::from_ref(&backup));

        let add = b.frame.control("add");
        b.tap(add);
        assert_eq!(b.frame.name(), "Add folder");
        // One was saved there: it shows on the way back.
        save(&[&backup, &docs]);
        let back = b.frame.back_button();
        b.tap(back);
        b.settle();
        assert!(b.frame.list().rows().any(|row| row.name == "documents" && row.switch == Some(true)));
    }
}
