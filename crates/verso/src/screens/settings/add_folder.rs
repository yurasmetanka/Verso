//! Add a folder, one step behind Folders of the library and of the
//! dictionaries: the folder the reader is in, with the row that adds it, and
//! the folders inside, which open in its place. What adding means is up to a
//! `FolderTarget`. Back leaves the page from any folder; its first row goes up
//! one.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use crate::i18n::L10n;
use crate::screens::folders::{FolderTarget, LibraryFolders, display_folder, subfolders};
use crate::screens::{Action, EventCx};
use crate::store::Store;

use super::dictionaries::DictionaryTarget;
use super::library_folders::name;
use super::model::{End, Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use super::{Env, PageId, SettingsScreen};

/// The kind of the folders' row ids (`row_for`).
const FOLDER: &str = "folder";

/// Which folders one is added to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddTo {
    Library,
    Dictionaries,
}

impl AddTo {
    fn target(self, store: &Store) -> Box<dyn FolderTarget> {
        let store = store.clone();
        match self {
            Self::Library => Box::new(LibraryFolders { store }),
            Self::Dictionaries => Box::new(DictionaryTarget { store }),
        }
    }

    /// The page with the folders, which this one is opened from.
    fn list(self) -> PageId {
        match self {
            Self::Library => PageId::LibraryFolders,
            Self::Dictionaries => PageId::DictionaryFolders,
        }
    }
}

pub(super) struct AddFolderPage {
    env: Env,
    to: AddTo,
    target: Box<dyn FolderTarget>,
    /// The reader stays inside it.
    root: PathBuf,
    /// The folder they are in, and the folders inside; None where it can't be
    /// read.
    current: PathBuf,
    inside: Option<Vec<PathBuf>>,
    /// Whether it can be added, and the note that says so.
    check: (bool, String),
    /// `saves` when that was asked.
    saves_seen: (u64, u64),
    next: Option<Next>,
}

fn saves(store: &Store) -> (u64, u64) {
    (store.settings_saves(), Store::dictionary_folder_saves())
}

impl AddFolderPage {
    /// In folder `at`, or where the storage's folders with books start.
    pub(super) fn new(env: Env, to: AddTo, at: Option<&Path>) -> Self {
        let paths = crate::platform::storage::paths();
        Self::within(env, to, &paths.browse_root, at.unwrap_or(&paths.browse_start))
    }

    fn within(env: Env, to: AddTo, root: &Path, at: &Path) -> Self {
        let mut this = Self {
            to,
            target: to.target(&env.store),
            root: root.to_owned(),
            current: PathBuf::new(),
            inside: None,
            check: Default::default(),
            saves_seen: Default::default(),
            next: None,
            env,
        };
        this.open(if at.starts_with(root) { at } else { root });
        this
    }

    fn open(&mut self, folder: &Path) {
        self.inside = subfolders(folder).inspect_err(|e| log::warn!("listing a folder: {e}")).ok();
        self.current = folder.to_owned();
        self.ask();
    }

    fn ask(&mut self) {
        self.saves_seen = saves(&self.env.store);
        self.check = self.target.check(&self.current, self.env.store.l10n());
    }

    /// The folder this one is in, while that is inside the root.
    fn parent(&self) -> Option<&Path> {
        self.current.parent().filter(|_| self.current != self.root)
    }

    fn add(&mut self, cx: &mut EventCx) {
        match self.target.add(&self.current, cx.l10n) {
            Ok(toast) => {
                cx.toast(toast, None);
                self.next = Some(Next::Back);
            }
            Err(toast) => {
                cx.toast_error(toast);
                // It says why, e.g. that the folder was added meanwhile.
                self.ask();
            }
        }
    }
}

impl Page for AddFolderPage {
    fn id(&self) -> PageId {
        self.to.list()
    }

    fn screen_name(&self) -> &'static str {
        "Add folder"
    }

    fn relayout_screen(&self) -> SettingsScreen {
        SettingsScreen::AddFolder { to: self.to, at: Some(self.current.clone()) }
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(self.to.list().into())
    }

    fn heading(&self, l10n: L10n) -> Cow<'static, str> {
        l10n.t("folders-add")
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let (can_add, note) = &self.check;
        let add = Row::add("add", self.target.action(&self.current, l10n)).note(note.clone()).enabled(*can_add);
        let mut rows = vec![add];
        if let Some(parent) = self.parent() {
            let up = l10n.fmt("folder-up-to", &[("folder", display_folder(parent, l10n).into())]);
            rows.push(Row::link("up", up).end(End::Nothing));
        }
        match self.inside.as_deref() {
            None => rows.push(Row::text("status", l10n.t("folder-open-error"))),
            Some([]) => rows.push(Row::text("status", l10n.t("folder-no-subfolders"))),
            Some(inside) => rows.extend(
                inside.iter().map(|folder| Row::link(row_for(FOLDER, &folder.to_string_lossy()), name(folder, l10n))),
            ),
        }
        vec![Section::labelled(name(&self.current, l10n), rows)]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, cx: &mut EventCx) -> Action {
        let folder = match id {
            "add" => {
                self.add(cx);
                return Action::None;
            }
            "up" => self.parent().map(Path::to_owned),
            _ => row_key(id, FOLDER)
                .and_then(|key| self.inside.iter().flatten().find(|folder| folder.to_string_lossy() == key))
                .cloned(),
        };
        if let Some(folder) = folder {
            self.open(&folder);
            // From the first of the folders in it.
            self.next = Some(Next::Show("add"));
        }
        Action::None
    }

    /// Folders were added elsewhere (the web app).
    fn on_background(&mut self, _cx: &mut EventCx) {
        if self.saves_seen != saves(&self.env.store) {
            self.ask();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::env;
    use super::super::tests::Bench;
    use super::*;
    use crate::screens::Screen as _;

    impl Bench {
        /// The folder it is in, whether that can be added, and the rows under
        /// the one that adds it.
        fn shown_folder(&self) -> (&Path, bool, Vec<String>) {
            let page = self.frame.page::<AddFolderPage>().expect("the page");
            let rows = self.rows().into_iter().skip(1).map(|(name, ..)| name).collect();
            (&page.current, page.check.0, rows)
        }

        fn enter(&mut self, folder: &Path) {
            self.press(row_for(FOLDER, &folder.to_string_lossy()));
        }
    }

    /// The reader stays inside the storage, sees its folders alone, and adds the
    /// one they are in, or takes it in place of the one around it.
    #[test]
    fn folders_open_in_place_and_the_one_shown_is_added() {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(dir.path()).unwrap().join("storage");
        let [documents, tolkien, books] = ["documents", "documents/Tolkien", "books"].map(|name| root.join(name));
        for name in ["documents/Tolkien", "books/b", "books/A", ".hidden"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
        }
        std::fs::write(root.join("file.epub"), b"").unwrap();
        std::os::unix::fs::symlink(&books, documents.join("linked")).unwrap();
        let store = Store::at(dir.path().join("data"));
        store.save_library_folders(vec![documents.clone()]).unwrap();
        let at =
            |folder: &Path| Bench::of_page(&store, AddFolderPage::within(env(&store), AddTo::Library, &root, folder));
        let button = |b: &Bench| b.frame.list().rows().next().unwrap().name.clone();

        let mut b = at(Path::new("/elsewhere"));
        let top = vec!["books".to_owned(), "documents".into()];
        assert_eq!(b.shown_folder(), (root.as_path(), true, top.clone()), "the root would take documents in");
        b.enter(&documents);
        let (now, can_add, rows) = b.shown_folder();
        assert_eq!((now, can_add, rows.len()), (documents.as_path(), false, 2), "in the library: {rows:?}");
        assert!(rows[0].starts_with("Up to ") && rows[1] == "Tolkien", "no symlinked folder: {rows:?}");
        b.press("up");
        assert_eq!(b.shown_folder().2, top);
        b.enter(&books);
        assert_eq!(b.shown_folder().2[1..], ["A", "b"], "sorted");
        assert_eq!(button(&b), "Add this folder");
        // The web app adds it first.
        store.save_library_folders(vec![documents.clone(), books.clone()]).unwrap();
        b.settle();
        assert!(!b.shown_folder().1);
        store.save_library_folders(vec![documents.clone()]).unwrap();
        b.settle();
        let add = b.frame.control("add");
        assert!(b.tap(add).1.unwrap().starts_with("Added "));
        assert_eq!(b.frame.name(), PageId::LibraryFolders.log_name());
        assert_eq!(store.library_folders(), [documents, books.clone()]);

        let mut b = at(&tolkien);
        assert_eq!((button(&b), b.shown_folder().2.len()), ("Use this folder instead".into(), 2), "and No subfolders");
        b.press("add");
        assert!(store.library_folders().contains(&tolkien) && store.library_folders().len() == 2);
        assert_eq!(at(&root.join("missing")).shown_folder().2[1..], ["Couldn’t open this folder."]);
    }

    /// The screen turns: the same folder shows, and Back still leads to the
    /// page it was opened from.
    #[test]
    fn a_turn_keeps_the_folder() {
        use crate::screens::RelayoutState;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let paths = crate::platform::storage::paths();
        for to in [AddTo::Library, AddTo::Dictionaries] {
            let at = SettingsScreen::AddFolder { to, at: Some(paths.browse_root.clone()) };
            let mut b = Bench::new(&store, at.clone());
            let mut state = RelayoutState::default();
            b.frame.relayout_state(&mut state);
            assert_eq!(state.settings, [at]);
            let back = b.frame.back_button();
            b.tap(back);
            assert_eq!(b.frame.name(), to.list().log_name());
        }
    }
}
