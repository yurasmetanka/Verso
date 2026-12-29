//! Folders of the storage: how they are named, what is in them, and what
//! adding one means ([`FolderTarget`]: for the library, a folder inside a listed
//! one replaces it instead). Settings' page for it is `settings/add_folder.rs`.
use std::borrow::Cow;
use std::path::{Path, PathBuf};

use crate::i18n::L10n;
use crate::screens::folder_choice::chosen_folders;
use crate::store::{Store, narrowed_to, with_folder};

/// A folder as people know it: relative to the device's storage
/// ("documents/Tolkien"), or with `~` for the desktop home folder.
pub fn display_folder(path: &Path, l10n: L10n) -> String {
    // On the desktop, `VERSO_STORAGE` plays the device's storage.
    let storage = l10n.fmt("folder-storage", &[("device", crate::platform::device_name().into())]);
    let base: Option<(PathBuf, &str)> = crate::store::storage_root().map(|root| (root, storage.as_str()));
    #[cfg(feature = "desktop")]
    let base = base.or_else(|| std::env::var_os("HOME").map(|home| (PathBuf::from(home), "~")));
    display_relative(path, base.as_ref().map(|(p, name)| (p.as_path(), *name)))
}

fn display_relative(path: &Path, base: Option<(&Path, &str)>) -> String {
    let Some((base, name)) = base else { return path.display().to_string() };
    match path.strip_prefix(base) {
        Ok(rest) if rest.as_os_str().is_empty() => name.to_owned(),
        Ok(rest) if name == "~" => format!("~/{}", rest.display()),
        Ok(rest) => rest.display().to_string(),
        Err(_) => path.display().to_string(),
    }
}

/// Visible subfolders, sorted by name. Hidden folders and symlinked
/// directories are left out, matching library and dictionary discovery.
pub fn subfolders(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut folders: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    folders.sort_by_cached_key(|p| p.file_name().unwrap_or_default().to_string_lossy().to_lowercase());
    Ok(folders)
}

/// What a chosen folder is added to. It reads what is saved each time, which can
/// change while the reader looks for a folder.
pub trait FolderTarget {
    /// Whether `folder` can be added, and the note beside the button.
    fn check(&self, folder: &Path, l10n: L10n) -> (bool, String);
    /// Saves `folder`. `Ok` carries the toast, and the reader is done; `Err`
    /// carries the toast, and they choose on.
    fn add(&self, folder: &Path, l10n: L10n) -> Result<String, String>;
    /// The button's label for `folder`.
    fn action(&self, _folder: &Path, l10n: L10n) -> Cow<'static, str> {
        l10n.t("folder-add-action")
    }
}

/// Library folders, saved in `settings.json`.
pub struct LibraryFolders {
    pub store: Store,
}

/// What choosing a folder does to the library folders.
enum Change {
    /// A new folder (absorbing any listed inside it).
    Add(Vec<PathBuf>),
    /// A folder inside a listed one takes its place: the only way out of a
    /// library set to the whole storage, since every folder is inside it.
    Narrow { outer: PathBuf, folders: Vec<PathBuf> },
}
impl LibraryFolders {
    /// None when `folder` is listed already (or `VERSO_BOOKS` sets them).
    fn change(&self, folder: &Path) -> Option<Change> {
        if Store::library_folders_overridden() {
            return None;
        }
        let saved = chosen_folders(&self.store);
        if let Some(folders) = with_folder(&saved, folder) {
            return Some(Change::Add(folders));
        }
        let folders = narrowed_to(&saved, folder)?;
        let outer = saved.iter().find(|f| !folders.contains(f))?.clone();
        Some(Change::Narrow { outer, folders })
    }
}
impl FolderTarget for LibraryFolders {
    fn check(&self, folder: &Path, l10n: L10n) -> (bool, String) {
        match self.change(folder) {
            _ if Store::library_folders_overridden() => (false, l10n.t("folder-overridden").into_owned()),
            Some(Change::Add(_)) => (true, l10n.t("folder-library-add-note").into_owned()),
            Some(Change::Narrow { outer, .. }) => {
                let outer = display_folder(&outer, l10n);
                (true, l10n.fmt("folder-library-narrow-note", &[("outer", outer.into())]))
            }
            None => (false, l10n.t("folder-library-already").into_owned()),
        }
    }
    fn action(&self, folder: &Path, l10n: L10n) -> Cow<'static, str> {
        match self.change(folder) {
            Some(Change::Narrow { .. }) => l10n.t("folder-use-instead"),
            _ => l10n.t("folder-add-action"),
        }
    }
    fn add(&self, folder: &Path, l10n: L10n) -> Result<String, String> {
        let (folders, toast) = match self.change(folder) {
            Some(Change::Add(folders)) => {
                (folders, l10n.fmt("folder-added", &[("name", display_folder(folder, l10n).into())]))
            }
            Some(Change::Narrow { folders, .. }) => {
                (folders, l10n.fmt("folder-library-uses", &[("name", display_folder(folder, l10n).into())]))
            }
            None => return Err(l10n.t("folder-library-already").into_owned()),
        };
        match self.store.save_library_folders(folders) {
            Ok(()) => Ok(toast),
            Err(e) => {
                log::error!("saving library folders: {e:#}");
                Err(l10n.t("folder-save-library-error").into_owned())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_display_relative_to_storage_or_home() {
        let kindle = Some((Path::new("/mnt/us"), "Kindle storage"));
        assert_eq!(display_relative(Path::new("/mnt/us/documents/Tolkien"), kindle), "documents/Tolkien");
        assert_eq!(display_relative(Path::new("/mnt/us"), kindle), "Kindle storage");
        assert_eq!(display_relative(Path::new("/mnt/usb/books"), kindle), "/mnt/usb/books");
        let home = Some((Path::new("/home/reader"), "~"));
        assert_eq!(display_relative(Path::new("/home/reader/Books"), home), "~/Books");
        assert_eq!(display_relative(Path::new("/srv/books"), None), "/srv/books");
    }
}
