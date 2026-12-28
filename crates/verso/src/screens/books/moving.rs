//! Moving books and folders: what is moved and where to, chosen on the page
//! "Move to" (`move_page`), and an ordered paste that waits only for the
//! answer about a name that is taken (`same_name`).
use std::path::Path;

use super::action_bar::ActionBar;
use super::move_page::{MoveAction, MoveRow, move_bar};
use super::same_name::{SameNamePanel, taken_by};
use super::stopped::{Stopped, Work};
use super::*;
use crate::ui::widgets::page_header::PageHeader;
use files::{ClashChoice, MoveItem, MoveOutcome};

/// Something is being moved: the page "Move to" is on.
pub(super) struct Moving {
    pub items: Vec<MoveItem>,
    /// What a single item is called. None for several.
    pub name: Option<String>,
    pub rows: Vec<MoveRow>,
    /// The folder it goes to.
    pub chosen: Option<PathBuf>,
    pub head: PageHeader,
    pub grid: Grid,
    pub bar: ActionBar<MoveAction>,
    paste: Option<Paste>,
}
impl Moving {
    pub(super) fn moves_folder(&self, path: &Path) -> bool {
        self.items.iter().any(|item| matches!(item, MoveItem::Folder(folder) if folder == path))
    }
    pub(super) fn all_in(&self, folder: &Path) -> bool {
        self.items.iter().all(|item| item.path().parent() == Some(folder))
    }
    /// The items that aren't in the chosen folder already.
    pub(super) fn leaving(&self) -> impl Iterator<Item = &MoveItem> {
        self.items.iter().filter(|item| self.chosen.is_none() || item.path().parent() != self.chosen.as_deref())
    }
}
struct Paste {
    items: Vec<MoveItem>,
    destination: PathBuf,
    next: usize,
    moved: usize,
    skipped: usize,
    choice: Option<ClashChoice>,
    changes: Vec<PathChange>,
    /// Moves `persist_paste` already handed to the library worker, with their
    /// revisions: `finish_paste` applies them to this view.
    sent: Vec<(u64, PathChange)>,
}
#[derive(Debug, PartialEq, Eq)]
pub(super) enum PasteEnd {
    Done,
    /// Stop here was tapped: the remaining items stay where they are.
    Cancelled,
    /// Why, and where the book is if it did move, without all of its data.
    Failed(String, Option<PathBuf>),
}
impl Books {
    /// Saves the moves a paste waiting on an answer has done so far (they're
    /// renamed on disk already) before sleep, quit or a relayout, which may
    /// never return to it. The paste goes on; emptied source folders wait for
    /// `finish_paste` or the next scan.
    pub(super) fn persist_paste(&mut self) {
        if let Some(paste) = self.moving.as_mut().and_then(|m| m.paste.as_mut())
            && !paste.changes.is_empty()
        {
            let sent = self.library.change_paths(std::mem::take(&mut paste.changes));
            paste.sent.extend(sent);
        }
    }
    /// Opens the page "Move to" for a held book or folder, or those selected.
    pub(super) fn start_move(&mut self, targets: Vec<Target>, cx: &mut EventCx) {
        if targets.is_empty() || targets.iter().any(|target| self.selection_protected(target)) {
            return;
        }
        let items = self.target_items(&targets, |b| MoveItem::Book(b.path.clone()), MoveItem::Folder);
        if items.len() != targets.len() {
            cx.toast(cx.l10n.t("library-selection-changed"), None);
            return;
        }
        self.show_keyboard(false, cx.theme);
        let name = if let [one] = &targets[..] { Some(self.target_name(one)) } else { None };
        self.moving = Some(Moving {
            items,
            name,
            rows: Vec::new(),
            chosen: None,
            head: PageHeader::new(""),
            grid: Grid::new(0, 1, 1),
            bar: move_bar(self.hand(), cx.l10n),
            paste: None,
        });
        self.place_controls(cx.theme);
        self.place_moving(cx.theme);
        self.refresh_move_page(cx);
    }
    /// The page "Move to" opens or closes over what was there.
    fn refresh_move_page(&self, cx: &mut EventCx) {
        cx.refresh(self.screen, if self.has_pictures() { RefreshMode::Clean } else { RefreshMode::Ui });
    }
    /// Back to where Move was tapped, with the selection as it was.
    pub(super) fn cancel_move(&mut self, cx: &mut EventCx) {
        if self.pasting() || self.moving.take().is_none() {
            return;
        }
        self.retain_selection();
        // What was selected can be gone meanwhile.
        self.selection.take_if(|selection| selection.items.is_empty());
        self.place_controls(cx.theme);
        self.refresh_move_page(cx);
    }
    /// Moves everything to the folder chosen, but what is there already.
    pub(super) fn start_paste(&mut self, cx: &mut EventCx) {
        if self.pasting() {
            return;
        }
        let Some(moving) = self.moving.as_mut().filter(|moving| moving.can_move()) else { return };
        let Some(destination) = moving.chosen.clone() else { return };
        let items = moving.leaving().cloned().collect();
        // Prevent a scan between a rename and its index edit, including while
        // the user is deciding a clash. Publications stay pending until done.
        self.library.pause(true);
        moving.paste = Some(Paste {
            items,
            destination,
            next: 0,
            moved: 0,
            skipped: 0,
            choice: None,
            changes: Vec::new(),
            sent: Vec::new(),
        });
        self.continue_paste(None, cx);
    }
    pub(super) fn continue_paste(&mut self, answer: Option<(ClashChoice, bool)>, cx: &mut EventCx) {
        let Some(paste) = self.moving.as_mut().and_then(|m| m.paste.as_mut()) else { return };
        if let Some((choice, true)) = answer {
            paste.choice = Some(choice);
        }
        let mut once = answer.map(|(choice, _)| choice);
        while let Some(item) = paste.items.get(paste.next) {
            match item.move_to(&paste.destination, once.take().or(paste.choice)) {
                Ok(MoveOutcome::Clash) => {
                    let taken = taken_by(item, &paste.destination, cx.l10n);
                    let (item, progress) = (item.clone(), (paste.moved, paste.items.len()));
                    self.ask_same_name(&item, taken, progress, cx.theme);
                    return;
                }
                Ok(MoveOutcome::Skipped) => paste.skipped += 1,
                Ok(MoveOutcome::Moved(to)) => {
                    paste.changes.push(PathChange::Move(item.path().to_owned(), to));
                    paste.moved += 1;
                }
                Err(e) => {
                    log::warn!("moving {}: {e:#}", item.path().display());
                    let at = e.downcast_ref::<files::MovedAlone>().map(|moved| moved.at.clone());
                    // The index follows the book, which keeps its place.
                    if let Some(at) = &at {
                        paste.changes.push(PathChange::Move(item.path().to_owned(), at.clone()));
                        paste.moved += 1;
                    }
                    self.finish_paste(PasteEnd::Failed(format!("{e:#}"), at), cx);
                    return;
                }
            }
            paste.next += 1;
        }
        self.finish_paste(PasteEnd::Done, cx);
    }
    fn ask_same_name(&mut self, item: &MoveItem, taken: String, progress: (usize, usize), t: &Theme) {
        let name = self.title_at(item.path());
        let panel = SameNamePanel::new(self.hand(), self.page_area(), name, taken, progress, t, self.l10n);
        self.overlay = Some(Overlay::SameName(panel));
    }
    /// A paste is underway, possibly waiting for an answer.
    pub(super) fn pasting(&self) -> bool {
        self.moving.as_ref().is_some_and(|m| m.paste.is_some())
    }
    /// The only way a paste ends: it saves the finished moves and resumes the
    /// library worker paused by `start_paste`.
    pub(super) fn finish_paste(&mut self, end: PasteEnd, cx: &mut EventCx) {
        self.overlay = None;
        let Some(mut paste) = self.moving.take().and_then(|moving| moving.paste) else { return };
        // Library or Search is on again as it was, without the selection.
        self.selection = None;
        // Recheck source parents once the entire batch has finished.
        let parents: std::collections::BTreeSet<_> = paste.items.iter().filter_map(|i| i.path().parent()).collect();
        paste
            .changes
            .extend(parents.into_iter().filter(|p| files::is_empty(p)).map(|p| PathChange::AddEmpty(p.to_owned())));
        // By their titles before the index changes.
        let left: Vec<String> = match end {
            PasteEnd::Failed(..) => paste.items[paste.next..].iter().map(|item| self.title_at(item.path())).collect(),
            PasteEnd::Done | PasteEnd::Cancelled => Vec::new(),
        };
        let mut changes = std::mem::take(&mut paste.sent);
        if !paste.changes.is_empty() {
            changes.extend(self.library.change_paths(std::mem::take(&mut paste.changes)));
        }
        if !changes.is_empty() {
            self.apply_changes(changes, cx);
        } else {
            self.place_controls(cx.theme);
        }
        self.library.pause(false);
        cx.refresh(self.screen, RefreshMode::Clean);
        let total = paste.items.len();
        if let PasteEnd::Failed(error, at) = end {
            // Whatever the failure left behind on the drive.
            self.library.rescan();
            let stopped = Stopped {
                work: Work::Move,
                done: paste.moved,
                total,
                left,
                went: at.and_then(|at| at.parent().map(collections::name)),
                also: (paste.skipped > 0)
                    .then(|| cx.l10n.count("stopped-skipped", paste.skipped))
                    .into_iter()
                    .collect(),
                why: error,
            };
            self.overlay = Some(Overlay::Stopped(stopped.panel(cx.l10n)));
        } else if end == PasteEnd::Cancelled {
            let msg = cx.l10n.fmt(
                "library-move-cancelled",
                &[("moved", paste.moved.into()), ("total", total.into()), ("skipped", paste.skipped.into())],
            );
            cx.toast(msg, None);
        } else {
            let items = counted(paste.moved, CountNoun::Item, cx.l10n);
            let msg = cx.l10n.fmt("library-moved-items", &[("items", items.into()), ("skipped", paste.skipped.into())]);
            cx.toast(msg, None);
        }
    }
}
