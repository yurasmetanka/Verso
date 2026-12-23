//! Opening an Amazon book (`library::amazon`) in Amazon's reader: Verso says
//! so, notes where it was as for a passcode (`resume`), leaves the book's
//! address in a request file and exits with `EXIT_AMAZON_BOOK`. The launcher
//! does the rest and starts Verso again when the book is closed. All of it
//! goes through small files in the device's temporary folder.
use super::*;
use crate::library::amazon;
use std::borrow::Cow;
use std::path::Path;
use verso_update::launcher;

/// The book for the launcher to open, as one `file://` line. The launcher
/// removes it.
const REQUEST: &str = "verso-amazon-book";
/// Left by the launcher when the book didn't open.
const FAILED: &str = "verso-amazon-failed";

/// Whether Verso was started again because the book didn't open. True once.
pub fn take_failed(dir: &Path) -> bool {
    std::fs::remove_file(dir.join(FAILED)).is_ok()
}

/// Verso isn't leaving after all.
pub(super) fn forget_request(dir: &Path) {
    let _ = std::fs::remove_file(dir.join(REQUEST));
    // The note for the way back goes too, or a later restart would follow it.
    let _ = std::fs::remove_file(dir.join(resume::MARKER));
}

impl Books {
    /// A book's reading state as the library shows it: Amazon's own progress
    /// for its books, the cached state for others.
    pub(super) fn shown_state(&self, book: &Book) -> Option<Cow<'_, BookState>> {
        match &book.metadata.amazon {
            Some(amazon) => Some(Cow::Owned(amazon.state())),
            None => self.states.get(&book.id).map(Cow::Borrowed),
        }
    }

    pub(super) fn open_amazon(&mut self, location: PathBuf, cx: &mut EventCx) {
        // The launcher running can be older than Verso right after an update.
        if launcher::protocol() < 5 {
            cx.toast(cx.l10n.t("library-amazon-restart"), None);
            return;
        }
        cx.toast(cx.l10n.t("library-amazon-opening"), None);
        self.amazon_open = Some(location);
    }

    /// Exits for the book at `location`, once the message is on screen.
    /// `dir` is the device's temporary folder.
    pub(super) fn leave_for_amazon(&mut self, dir: &Path, location: &Path, cx: &mut EventCx) -> Action {
        let mut state = RelayoutState::default();
        self.relayout_state(&mut state);
        // Without this note Verso comes back on Home, which is no reason to
        // refuse the book.
        if let Err(e) = resume::save(dir, &state) {
            log::warn!("Amazon book: couldn't note the open screen: {e}");
        }
        if let Err(e) = std::fs::write(dir.join(REQUEST), format!("{}\n", amazon::file_uri(location))) {
            log::warn!("Amazon book: couldn't ask for it: {e}");
            forget_request(dir);
            cx.toast(cx.l10n.t("library-amazon-failed"), None);
            return Action::None;
        }
        log::info!("leaving for a book in Amazon's reader");
        Action::ExitWith(launcher::EXIT_AMAZON_BOOK)
    }
}
