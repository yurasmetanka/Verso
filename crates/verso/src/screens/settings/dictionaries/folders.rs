//! Where Verso looks for StarDict dictionaries. Verso's own folder and
//! Downloads (where Get more installs) are always searched; others can be
//! added, through the folder picker, and removed in a folder's panel. Saves
//! are immediate, and the page always shows what is on disk.

use std::borrow::Cow;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::dictionary::sets::DEFAULT;
use crate::dictionary::{Dictionary, Source, SourceStatus};
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::library::collections::normalize;
use crate::screens::folders::{FolderPicker, FolderTarget, display_folder};
use crate::screens::settings::model::{Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use crate::screens::settings::overlay::Overlay;
use crate::screens::settings::{Env, PageId, SettingsScreen};
use crate::screens::{Action, EventCx};
use crate::store::{
    MAX_DICTIONARY_FOLDERS, Store, find_dictionary_folder, koreader_dictionary_folder, with_dictionary_folder,
    without_dictionary_folder,
};
use crate::ui::widgets::ButtonKind;

use super::shelf::{Item, Shared, Shelf};
use super::{problem_row, read_problems};

const FOLDER: &str = "folder";
/// The keys of the two that are always there; an added one's is its path.
const VERSO: &str = "verso";
const DOWNLOADS: &str = "downloads";

/// A short name for a configured folder: **KOReader** for its standard
/// folder (`preset`), otherwise the folder's own name (rows show the path
/// below it).
fn folder_label(folder: &Path, preset: Option<&Path>, l10n: L10n) -> String {
    if preset == Some(folder) {
        "KOReader".into()
    } else {
        folder.file_name().map_or_else(|| display_folder(folder, l10n), |n| n.to_string_lossy().into_owned())
    }
}

/// Same folder by spelling, or by real directory when both exist.
fn same_folder(a: &Path, b: &Path) -> bool {
    normalize(a) == normalize(b)
        || std::fs::canonicalize(a).is_ok_and(|a| std::fs::canonicalize(b).is_ok_and(|b| a == b))
}

/// Adds a dictionary folder from the picker. Starts from the list the screen
/// shows and rereads the file before saving.
pub(super) struct DictionaryTarget {
    store: Store,
    folders: Vec<PathBuf>,
    preset: Option<PathBuf>,
}
impl DictionaryTarget {
    /// Why `folder` can't be added, if it can't.
    fn refusal(&self, folder: &Path, l10n: L10n) -> Option<String> {
        if same_folder(folder, &self.store.dictionary_dir()) {
            return Some(l10n.t("dict-folder-verso-always").into_owned());
        }
        if let Some(i) = find_dictionary_folder(&self.folders, folder) {
            let name = folder_label(&self.folders[i], self.preset.as_deref(), l10n);
            return Some(l10n.fmt("dict-folder-already", &[("name", name.into())]));
        }
        (self.folders.len() >= MAX_DICTIONARY_FOLDERS)
            .then(|| l10n.fmt("dict-folder-max", &[("max", MAX_DICTIONARY_FOLDERS.into())]))
    }
}
impl FolderTarget for DictionaryTarget {
    fn check(&self, folder: &Path, l10n: L10n) -> (bool, String) {
        match self.refusal(folder, l10n) {
            Some(why) => (false, why),
            None => (true, l10n.t("dict-folder-search-note").into_owned()),
        }
    }
    fn add(&mut self, folder: &Path, l10n: L10n) -> Result<String, String> {
        // Build on what is on disk, not on what the picker opened with.
        self.folders = self.store.dictionary_folders().folders;
        if let Some(why) = self.refusal(folder, l10n) {
            return Err(why);
        }
        let Ok(folders) = with_dictionary_folder(&self.folders, folder) else {
            return Err(l10n.t("dict-folder-already-simple").into_owned());
        };
        match self.store.save_dictionary_folders(&folders) {
            Ok(()) => {
                self.folders = folders;
                let name = folder_label(folder, self.preset.as_deref(), l10n);
                Ok(l10n.fmt("folder-added", &[("name", name.into())]))
            }
            Err(e) => {
                log::error!("saving dictionary folders: {e:#}");
                Err(l10n.t("dict-folder-save-error").into_owned())
            }
        }
    }
}

/// The folders, as saved and as the last scan found them.
pub(super) struct Places {
    env: Env,
    pub(super) shelf: Shared,
    /// Added folders as saved on disk.
    added: Vec<PathBuf>,
    config_error: Option<String>,
    /// `Store::dictionary_folder_saves` when `added` was read.
    saves_seen: u64,
    /// KOReader's folder, offered by a button while it isn't added.
    preset: Option<PathBuf>,
}

impl Places {
    pub(super) fn new(env: Env, opened: bool, preset: Option<PathBuf>) -> Rc<RefCell<Self>> {
        let shelf = Shelf::new(env.clone(), DEFAULT, opened);
        let mut this = Self { env, shelf, added: Vec::new(), config_error: None, saves_seen: 0, preset };
        if opened {
            this.reload();
        }
        Rc::new(RefCell::new(this))
    }

    /// Reads the list again from disk.
    fn reload(&mut self) {
        self.saves_seen = Store::dictionary_folder_saves();
        let config = self.env.store.dictionary_folders();
        self.added = config.folders;
        self.config_error = config.error;
    }

    /// The list may have changed on disk: reads it again and, if it did, looks
    /// through the new folders.
    fn changed(&mut self) {
        let before = (self.added.clone(), self.config_error.clone());
        self.reload();
        if (self.added.clone(), self.config_error.clone()) != before {
            self.shelf.borrow_mut().catalog(true);
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        if Store::dictionary_folder_saves() != self.saves_seen {
            self.changed();
        }
        self.shelf.borrow_mut().on_background(cx);
    }

    pub(super) fn preset_offered(&self) -> bool {
        self.preset.as_ref().is_some_and(|p| find_dictionary_folder(&self.added, p).is_none())
            && self.added.len() < MAX_DICTIONARY_FOLDERS
    }

    pub(super) fn keys(&self) -> Vec<String> {
        let added = self.added.iter().map(|folder| folder.to_string_lossy().into_owned());
        [VERSO.to_owned(), DOWNLOADS.to_owned()].into_iter().chain(added).collect()
    }

    /// The added folder of this key.
    fn folder(&self, key: &str) -> Option<&PathBuf> {
        self.added.iter().find(|folder| folder.to_string_lossy() == key)
    }

    fn path(&self, key: &str) -> PathBuf {
        match key {
            VERSO => self.env.store.dictionary_dir(),
            DOWNLOADS => self.env.store.dictionary_downloads_dir(),
            _ => PathBuf::from(key),
        }
    }

    pub(super) fn label(&self, key: &str, l10n: L10n) -> String {
        match key {
            VERSO => "Verso".into(),
            DOWNLOADS => l10n.t("dict-folders-downloads").into_owned(),
            _ => folder_label(Path::new(key), self.preset.as_deref(), l10n),
        }
    }

    /// The state, then where an added folder is.
    pub(super) fn status(&self, key: &str, l10n: L10n) -> String {
        let shelf = self.shelf.borrow();
        match self.folder(key) {
            Some(folder) => format!("{} · {}", self.state(&shelf, key, l10n), display_folder(folder, l10n)),
            None => self.state(&shelf, key, l10n),
        }
    }

    /// What the last scan made of a folder.
    fn source<'a>(&self, shelf: &'a Shelf, key: &str) -> Option<(usize, &'a Source)> {
        let folder = self.folder(key).map(|folder| normalize(folder));
        shelf.sources.iter().enumerate().find(|(_, s)| match (&folder, key) {
            (Some(folder), _) => !s.native && !s.downloads && normalize(&s.root) == *folder,
            (None, VERSO) => s.native,
            (None, DOWNLOADS) => s.downloads,
            _ => false,
        })
    }

    /// Dictionaries in a folder, also those an overlapping folder found.
    fn found<'a>(&self, shelf: &'a Shelf, key: &str) -> Vec<&'a Dictionary> {
        let Some((index, source)) = self.source(shelf, key) else { return Vec::new() };
        let inside = |d: &Dictionary| {
            if d.source == index || d.path.starts_with(&source.root) {
                return true;
            }
            let Some(real_root) = &source.real_root else { return false };
            if d.path.starts_with(real_root) {
                return true;
            }
            // Native dictionaries can retain a symlinked configured path
            // even though the covered source was compared by real path.
            shelf.sources.get(d.source).is_some_and(|origin| {
                origin.real_root.as_ref().is_some_and(|origin_real| {
                    d.path
                        .strip_prefix(&origin.root)
                        .is_ok_and(|relative| origin_real.join(relative).starts_with(real_root))
                })
            })
        };
        let all = shelf.items.iter().filter_map(|item| match item {
            Item::Found(d) => Some(d),
            Item::Missing { .. } => None,
        });
        all.filter(|d| inside(d)).collect()
    }

    /// Whether a folder is there, and how many dictionaries are in it.
    fn state(&self, shelf: &Shelf, key: &str, l10n: L10n) -> String {
        let status = match self.source(shelf, key) {
            None => l10n.t("drawer-checking").into_owned(),
            Some((_, source)) => {
                let count = match self.found(shelf, key).len() {
                    0 => l10n.t("dict-folders-zero").into_owned(),
                    n => l10n.count("dict-folders-count", n),
                };
                match &source.status {
                    SourceStatus::Available => count,
                    SourceStatus::Absent if source.native || source.downloads => count,
                    SourceStatus::Absent if self.preset.as_deref() == Some(source.root.as_path()) => {
                        l10n.t("dict-folders-not-installed").into_owned()
                    }
                    SourceStatus::Absent => l10n.t("dict-folders-not-found").into_owned(),
                    SourceStatus::Unreadable(_) => l10n.fmt("dict-folders-unreadable", &[("count", count.into())]),
                    SourceStatus::LimitReached => l10n.fmt("dict-folders-limit", &[("count", count.into())]),
                }
            }
        };
        match self.folder(key) {
            Some(_) => status,
            None => l10n.fmt("dict-folders-always-included", &[("status", status.into())]),
        }
    }

    /// The full path, the state and the dictionaries.
    pub(super) fn details(&self, key: &str, l10n: L10n) -> String {
        let shelf = self.shelf.borrow();
        let mut text = format!("{}\n\n{}", self.path(key).display(), self.state(&shelf, key, l10n));
        let mut add = |more: &str| text.push_str(&format!("\n\n{more}"));
        match self.source(&shelf, key).map(|(_, s)| &s.status) {
            Some(SourceStatus::Unreadable(e)) => add(e),
            Some(SourceStatus::LimitReached) => add(&l10n.t("dict-folders-limit-detail")),
            _ => {}
        }
        match key {
            VERSO => add(&l10n.t("dict-folders-verso-detail")),
            DOWNLOADS => add(&l10n.t("dict-folders-get-more-detail")),
            _ => {}
        }
        let found = self.found(&shelf, key);
        if !found.is_empty() {
            let isolate = crate::gfx::isolate_bidi;
            let line =
                |d: &&Dictionary| format!("\n• {} ({})", isolate(&d.name), isolate(&d.relative.display().to_string()));
            add(&(l10n.t("dict-folders-list-heading").into_owned() + &found.iter().map(line).collect::<String>()));
        }
        text
    }

    /// Saves `folders`, then shows what is on disk and looks through them.
    fn save(&mut self, folders: &[PathBuf], done: String, cx: &mut EventCx) {
        match self.env.store.save_dictionary_folders(folders) {
            Ok(()) => cx.toast(done, None),
            Err(e) => {
                log::error!("saving dictionary folders: {e:#}");
                cx.toast(cx.l10n.t("dict-folder-save-error"), None);
            }
        }
        self.changed();
    }

    pub(super) fn remove(&mut self, key: &str, cx: &mut EventCx) {
        let Some(folder) = self.folder(key).cloned() else { return };
        let name = self.label(key, cx.l10n);
        let folders = without_dictionary_folder(&self.added, &folder);
        self.save(&folders, cx.l10n.fmt("dict-folder-removed", &[("name", name.into())]), cx);
    }

    pub(super) fn add_preset(&mut self, cx: &mut EventCx) {
        let Some(preset) = self.preset.clone() else { return };
        if let Ok(folders) = with_dictionary_folder(&self.added, &preset) {
            self.save(&folders, cx.l10n.fmt("folder-added", &[("name", "KOReader".into())]), cx);
        }
    }

    pub(super) fn target(&self) -> DictionaryTarget {
        DictionaryTarget { store: self.env.store.clone(), folders: self.added.clone(), preset: self.preset.clone() }
    }
}

pub(in crate::screens::settings) struct FoldersPage {
    env: Env,
    places: Rc<RefCell<Places>>,
    over: Overlay,
    next: Option<Next>,
}

impl FoldersPage {
    pub(in crate::screens::settings) fn new(env: Env, opened: bool) -> Self {
        Self::with_preset(env, opened, koreader_dictionary_folder())
    }

    pub(super) fn with_preset(env: Env, opened: bool, preset: Option<PathBuf>) -> Self {
        let places = Places::new(env.clone(), opened, preset);
        Self { env, places, over: Overlay::default(), next: None }
    }
}

impl Page for FoldersPage {
    fn id(&self) -> PageId {
        PageId::DictionaryFolders
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let places = self.places.borrow();
        let pending = {
            let shelf = places.shelf.borrow();
            shelf.is_pending()
        };
        let mut rows: Vec<Row> = problem_row(&places.shelf.borrow(), l10n).into_iter().collect();
        rows.extend(
            places
                .keys()
                .iter()
                .map(|key| Row::link(row_for(FOLDER, key), places.label(key, l10n)).sub(places.status(key, l10n))),
        );
        let button = |id, name: &str| Row::button(id, l10n.t(name), ButtonKind::Secondary);
        rows.push(button("add", "folder-picker-title").search(l10n.t("dict-folders-add-search")));
        if places.preset_offered() {
            rows.push(button("add_koreader", "dict-folders-add-koreader"));
        }
        rows.push(button("look_again", "dict-folders-look-again").enabled(!pending));
        rows.push(Row::text(
            "note",
            match &places.config_error {
                Some(e) => l10n.fmt("dict-folders-config-error", &[("error", e.as_str().into())]),
                None => l10n.t("dict-folders-note").into_owned(),
            },
        ));
        vec![Section::new(rows)]
    }

    fn panel_at(&mut self, at: &SettingsScreen) -> Option<Box<dyn Page>> {
        let SettingsScreen::DictionaryFolder(key) = at else { return None };
        Some(Box::new(FolderPanel {
            env: self.env.clone(),
            places: self.places.clone(),
            key: key.clone(),
            over: Overlay::default(),
            next: None,
        }))
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, cx: &mut EventCx) -> Action {
        if let Some(key) = row_key(id, FOLDER) {
            self.next = self.panel_at(&SettingsScreen::DictionaryFolder(key.to_owned())).map(Next::Panel);
            return Action::None;
        }
        let mut places = self.places.borrow_mut();
        match id {
            "problems" => read_problems(&places.shelf.borrow(), &mut self.over, cx),
            "add" => {
                let picker = FolderPicker::with_target(cx.theme, cx.screen, Box::new(places.target()), cx.l10n);
                return Action::Push(Box::new(picker));
            }
            "add_koreader" => places.add_preset(cx),
            "look_again" => places.shelf.borrow_mut().catalog(true),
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

    /// The picker closed (it may have saved), or the scan ended.
    fn on_background(&mut self, cx: &mut EventCx) {
        self.places.borrow_mut().on_background(cx);
    }

    fn on_return(&mut self, cx: &mut EventCx) {
        self.places.borrow_mut().on_background(cx);
    }

    fn busy(&self) -> bool {
        self.places.borrow().shelf.borrow().is_pending()
    }
}

/// One folder: what is in it, and Remove for one that was added.
pub(in crate::screens::settings) struct FolderPanel {
    env: Env,
    places: Rc<RefCell<Places>>,
    key: String,
    over: Overlay,
    next: Option<Next>,
}

impl FolderPanel {
    /// The panel of a folder, with nothing under it to share.
    pub(in crate::screens::settings) fn alone(env: Env, key: &str, opened: bool) -> Self {
        let places = Places::new(env.clone(), opened, koreader_dictionary_folder());
        Self { env, places, key: key.to_owned(), over: Overlay::default(), next: None }
    }
}

impl Page for FolderPanel {
    fn id(&self) -> PageId {
        PageId::DictionaryFolders
    }

    fn screen_name(&self) -> &'static str {
        "Dictionary folder"
    }

    fn relayout_screen(&self) -> SettingsScreen {
        SettingsScreen::DictionaryFolder(self.key.clone())
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(PageId::DictionaryFolders.into())
    }

    fn panel_title(&self, l10n: L10n) -> Option<Cow<'static, str>> {
        Some(self.places.borrow().label(&self.key, l10n).into())
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let places = self.places.borrow();
        let button = |id, name: &str, icon| Row::button(id, l10n.t(name), ButtonKind::Secondary).icon(icon);
        let mut rows =
            vec![Row::text("status", places.status(&self.key, l10n)), button("details", "dicts-details", Icon::Info)];
        if places.folder(&self.key).is_some() {
            rows.push(button("remove", "downloads-remove", Icon::Trash));
        }
        vec![Section::new(rows)]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, cx: &mut EventCx) -> Action {
        match id {
            "details" => {
                let places = self.places.borrow();
                self.over.read(&places.label(&self.key, cx.l10n), places.details(&self.key, cx.l10n), cx);
            }
            "remove" => {
                self.places.borrow_mut().remove(&self.key, cx);
                self.next = Some(Next::Back);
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

    fn on_background(&mut self, cx: &mut EventCx) {
        self.places.borrow_mut().on_background(cx);
    }
}
