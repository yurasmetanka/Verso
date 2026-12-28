//! Selecting books and folders: a circle on each, and what can be done with
//! those chosen in the bottom bar (`action_bar`). A selection belongs to one
//! browsing list; only its page may change.
use super::action_bar::ActionBar;
use super::held_place::Marked;
use super::question::{Title, Wording};
use super::*;
use crate::i18n::L10n;
use crate::ui::theme::{INK_FILL, PAPER};

/// A circle, its distance from the corner of the picture it is on, the lines
/// it is drawn with and its tick: 62, 10, 4 and 38 px at 300 dpi.
const CIRCLE_MM: f32 = 5.25;
const CIRCLE_INSET_MM: f32 = 0.85;
const CIRCLE_LINE_MM: f32 = 0.34;
const TICK_MM: f32 = 3.2;
/// Between a row's circle and its picture.
const ROW_CIRCLE_GAP_MM: f32 = 2.71;

/// The circle at the top left of a cover's or folder's `picture`.
pub(super) fn circle_rect(picture: Rect, t: &Theme) -> Rect {
    let (size, inset) = (t.mm(CIRCLE_MM), t.mm(CIRCLE_INSET_MM));
    Rect::new(picture.x + inset, picture.y + inset, size, size)
}

/// The circle at the start of a list row, and what it leaves of the row.
pub(super) fn row_circle(cell: Rect, t: &Theme) -> (Rect, Rect) {
    let size = t.mm(CIRCLE_MM);
    let circle = Rect::new(cell.x, cell.y + (cell.h - size) / 2, size, size);
    let taken = size + t.mm(ROW_CIRCLE_GAP_MM);
    (circle, Rect { x: cell.x + taken, w: cell.w - taken, ..cell })
}

/// Draws a circle. `ringed`: over a picture, where one that is chosen needs a
/// white line around it to stand out.
fn draw_circle(cx: &mut DrawCx, circle: Rect, chosen: bool, ringed: bool) {
    let t = cx.theme;
    let line = t.mm(CIRCLE_LINE_MM) as f32;
    let r = circle.w as f32 / 2.0;
    let (x, y) = (circle.x as f32 + r, circle.y as f32 + r);
    if !chosen {
        cx.canvas.fill_circle(x, y, r, INK);
        cx.canvas.fill_circle(x, y, r - line, PAPER);
        return;
    }
    let mut fill = r;
    if ringed {
        cx.canvas.fill_circle(x, y, r + line, INK);
        cx.canvas.fill_circle(x, y, r, PAPER);
        fill = r - line;
    }
    cx.canvas.fill_circle(x, y, fill, INK_FILL);
    cx.icon(Icon::Check, circle, t.mm(TICK_MM), PAPER);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SelectAction {
    All,
    Finished,
    Move,
    Delete,
    Cancel,
}

pub(super) struct Selection {
    pub(super) items: HashSet<Target>,
    pub(super) bar: ActionBar<SelectAction>,
}
impl Selection {
    pub(super) fn new(target: Target, side: crate::ui::widgets::side_panel::Side, l10n: L10n) -> Self {
        let action = |action, icon, key: &str| (action, icon, l10n.t(key).into_owned());
        let actions = vec![
            action(SelectAction::All, Icon::SquareCheck, "library-action-all"),
            action(SelectAction::Finished, Icon::Check, "book-status-finished"),
            action(SelectAction::Move, Icon::FolderInput, "library-action-move"),
            action(SelectAction::Delete, Icon::Trash, "library-action-delete"),
        ];
        let bar = ActionBar::new(side, actions, action(SelectAction::Cancel, Icon::Close, "common-cancel"));
        Self { items: HashSet::from([target]), bar }
    }
    /// How many are selected and the bar's pressed button, for `NormalVisual`.
    pub(super) fn visual_state(&self) -> (usize, Option<usize>) {
        (self.items.len(), self.bar.pressed())
    }
    pub(super) fn draw(&self, cx: &mut DrawCx) {
        let title = cx.l10n.count("library-selection-count", self.items.len());
        self.bar.draw(cx, &title, &cx.l10n.t("library-selection-hint"));
    }
}
impl Books {
    /// Targets a selection never takes: a folder that holds a library root or
    /// is the store books folder, and the device's store's own books.
    pub(super) fn selection_protected(&self, target: &Target) -> bool {
        match target {
            Target::Folder(p) => self.folder_protected(p),
            Target::Book(id) => self.book(id).is_some_and(book_protected),
        }
    }
    fn selectable(&self) -> Vec<Target> {
        if self.is_home() {
            return Vec::new();
        }
        self.folders
            .iter()
            .filter(|p| !self.folder_protected(p))
            .cloned()
            .map(Target::Folder)
            .chain(self.shown_books().filter(|b| !book_protected(b)).map(|b| Target::Book(b.id.clone())))
            .collect()
    }
    /// Drops what is no longer in the list. What is being moved stays until
    /// that is over (`cancel_move`).
    pub(super) fn retain_selection(&mut self) {
        if self.selection.is_none() || self.moving.is_some() {
            return;
        }
        let available: HashSet<_> = self.selectable().into_iter().collect();
        if let Some(selection) = &mut self.selection {
            selection.items.retain(|item| available.contains(item));
        }
        self.selection_changed();
    }
    pub(super) fn start_selection(&mut self, target: Target, cx: &mut EventCx) {
        let selectable = self.selectable();
        if !selectable.contains(&target) {
            return;
        }
        self.show_keyboard(false, cx.theme);
        // Finished needs to know which way it goes, in the folders too: many
        // states take the worker a moment.
        let mut books: Vec<String> = self.shown_books().map(|b| b.id.clone()).collect();
        for target in &selectable {
            if let Target::Folder(path) = target {
                books.extend(self.folder_book_ids(path));
            }
        }
        self.ensure_states(&books);
        self.selection = Some(Selection::new(target, self.hand(), cx.l10n));
        self.selection_changed();
        self.place_controls(cx.theme);
        cx.refresh(self.screen, RefreshMode::Ui);
    }
    /// The bar follows what is selected: with nothing there is nothing to do,
    /// and a folder without books has none to finish.
    fn selection_changed(&mut self) {
        let Some(selection) = &mut self.selection else { return };
        let nothing = selection.items.is_empty();
        let collections = &self.collections;
        let markable = selection.items.iter().any(|item| match item {
            Target::Book(_) => true,
            Target::Folder(path) => collections.book_count(Some(path)) > 0,
        });
        selection.bar.set_off(SelectAction::Finished, !markable);
        selection.bar.set_off(SelectAction::Move, nothing);
        selection.bar.set_off(SelectAction::Delete, nothing);
    }
    /// The bar takes the place of the nav bar, which `place_frame` or
    /// `place_search` set.
    pub(super) fn place_selection(&mut self, t: &Theme) {
        let screen = self.screen;
        if let Some(selection) = &mut self.selection {
            selection.bar.place(screen, t);
        }
    }
    pub(super) fn end_selection(&mut self, cx: &mut EventCx) {
        // Never drop a move midway: its finished part must reach the index
        // and the paused library worker must resume.
        if self.pasting() {
            self.finish_paste(PasteEnd::Cancelled, cx);
            return;
        }
        let moving = self.moving.take().is_some();
        if self.selection.take().is_some() || moving {
            self.place_controls(cx.theme);
            cx.refresh(self.screen, RefreshMode::Ui);
        }
    }
    pub(super) fn toggle_selection(&mut self, index: usize) {
        let target = self
            .folders
            .get(index)
            .cloned()
            .map(Target::Folder)
            .or_else(|| self.grid_book(index).map(|b| Target::Book(b.id.clone())));
        if let Some(target) = target.filter(|item| !self.selection_protected(item))
            && let Some(selection) = &mut self.selection
            && !selection.items.remove(&target)
        {
            selection.items.insert(target);
        }
        self.selection_changed();
    }
    /// Everything in the list, on every page, or nothing when that is
    /// selected already.
    fn toggle_all(&mut self) {
        let all = self.selectable();
        let Some(selection) = &mut self.selection else { return };
        let had_all = selection.items.len() == all.len();
        selection.items = if had_all { HashSet::new() } else { all.into_iter().collect() };
        self.selection_changed();
    }
    /// Draws `target`'s circle in the corner of its `picture`, or in `circle`,
    /// at the start of its row. Callers skip protected books themselves: they
    /// hold the book, and finding it again by id here would scan the shown
    /// books for every tile drawn.
    pub(super) fn draw_target_circle(&self, cx: &mut DrawCx, target: &Target, picture: Rect, circle: Option<Rect>) {
        let Some(selection) = &self.selection else { return };
        if matches!(target, Target::Folder(p) if self.folder_protected(p)) {
            return;
        }
        let place = circle.unwrap_or_else(|| circle_rect(picture, cx.theme));
        draw_circle(cx, place, selection.items.contains(target), circle.is_none());
    }
    /// The bar's part of a touch.
    pub(super) fn selection_controls(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
        let Some(action) = self.selection.as_mut().and_then(|s| s.bar.on_gesture(g)) else { return false };
        match action {
            SelectAction::All => self.toggle_all(),
            SelectAction::Finished => self.ask_finish_selection(cx.theme),
            SelectAction::Move => self.start_move(self.selected_targets(), cx),
            SelectAction::Delete => self.ask_delete(self.selected_targets(), cx.theme),
            SelectAction::Cancel => self.end_selection(cx),
        }
        true
    }
    /// What a target is called.
    pub(super) fn target_name(&self, target: &Target) -> String {
        match target {
            Target::Book(id) => self.book(id).map(|b| b.metadata.title.clone()).unwrap_or_default(),
            Target::Folder(path) => folder_name(path, self.l10n),
        }
    }
    /// Asks before marking the books selected and those in the folders
    /// selected: finished, or not any more when all of them are.
    fn ask_finish_selection(&mut self, t: &Theme) {
        let targets = self.selected_targets();
        let mut ids = Vec::new();
        for target in &targets {
            match target {
                Target::Book(id) => ids.push(id.clone()),
                Target::Folder(path) => ids.extend(self.folder_book_ids(path)),
            }
        }
        if ids.is_empty() {
            return;
        }
        let finished = !self.all_finished(&ids);
        let marked = match &targets[..] {
            [one @ Target::Book(_)] => Marked::Book(self.target_name(one)),
            [one] => Marked::Named(self.target_name(one)),
            several => Marked::Several(several.len()),
        };
        self.ask_mark_books(marked, ids, finished, t);
    }
    fn selected_targets(&self) -> Vec<Target> {
        // Use list order, not hash order, for reproducible deletion and reports.
        self.selectable()
            .into_iter()
            .filter(|item| self.selection.as_ref().is_some_and(|s| s.items.contains(item)))
            .collect()
    }
    pub(super) fn delete_items(&self, targets: &[Target]) -> Vec<files::DeleteItem> {
        self.target_items(targets, files::DeleteItem::book, files::DeleteItem::Folder)
    }
    pub(super) fn target_items<T>(
        &self,
        targets: &[Target],
        book: impl Fn(&Book) -> T,
        folder: impl Fn(PathBuf) -> T,
    ) -> Vec<T> {
        let books = targets.iter().filter(|t| matches!(t, Target::Book(_))).take(2).count();
        let lookup = self.batch_books(books, &[]);
        targets
            .iter()
            .filter_map(|target| match target {
                Target::Book(id) => lookup(id).map(&book),
                Target::Folder(path) => Some(folder(path.clone())),
            })
            .collect()
    }
    /// Asks before deleting `targets`: a held book or folder, or those
    /// selected. A folder's contents are counted meanwhile.
    pub(super) fn ask_delete(&mut self, targets: Vec<Target>, t: &Theme) {
        if targets.is_empty() || targets.iter().any(|target| self.selection_protected(target)) {
            return;
        }
        self.show_keyboard(false, t);
        let l10n = self.l10n;
        let title = match &targets[..] {
            [one] => Title::Named { key: "library-delete-title", name: self.target_name(one) },
            several => Title::Plain(l10n.count("library-delete-several-title", several.len())),
        };
        // One book is all there is to it.
        let book = matches!(&targets[..], [Target::Book(_)]);
        let text = if book {
            l10n.fmt("library-delete-book-text", &[("device", crate::platform::device_name().into())])
        } else {
            l10n.t("library-counting").into_owned()
        };
        let ring = match &targets[..] {
            [one] if self.selection.is_none() => self.target_ring(one, t),
            _ => None,
        };
        let answer = (Icon::Trash, l10n.t("library-action-delete").into_owned());
        let wording = Wording { title, text, answer, leave: l10n.t("library-keep").into_owned() };
        let request = ConfirmRequest::Delete(targets);
        let question = Question::new(self.hand(), self.page_area(), request, wording, t).with_ring(ring);
        self.overlay = Some(Overlay::Ask(if book { question } else { question.counting() }));
    }
    pub(super) fn delete_selection(&mut self, targets: Vec<Target>, cx: &mut EventCx) {
        // Selection already excludes these; roots can't change during a confirmation.
        if targets.iter().any(|t| self.selection_protected(t)) {
            if self.overlay.take().is_some() {
                cx.redraw();
            }
            return;
        }
        self.request_delete(DeleteOperation::Selection(self.delete_items(&targets)));
    }
    pub(super) fn apply_selection_delete(&mut self, item_count: usize, result: files::BatchDeletion, cx: &mut EventCx) {
        self.close_deleting();
        self.selection = None;
        for id in &result.removed_books {
            self.forget_deleted(id);
        }
        if !result.changes.is_empty() {
            let changes = self.library.change_paths(result.changes);
            self.apply_changes(changes, cx);
        } else {
            self.place_controls(cx.theme);
            cx.refresh(self.screen, RefreshMode::Clean);
        }
        let sidecars = result.sidecar_errors.len();
        if result.errors.is_empty() {
            let items = counted(result.deleted, CountNoun::Item, cx.l10n);
            let msg = match sidecars {
                0 => cx.l10n.fmt("library-deleted-items", &[("items", items.into())]),
                n => cx.l10n.fmt(
                    "library-deleted-items-sidecars",
                    &[("items", items.into()), ("books", counted(n, CountNoun::Book, cx.l10n).into())],
                ),
            };
            cx.toast(msg, None);
        } else {
            // Rescan also settles empty subfolders left by partial remove_dir_all.
            self.library.rescan();
            let header = cx.l10n.fmt(
                "library-deleted-partial-header",
                &[("deleted", result.deleted.into()), ("total", item_count.into())],
            );
            let mut report = format!("{header}\n\n{}", result.errors.join("\n\n"));
            if sidecars > 0 {
                report.push_str("\n\n");
                report.push_str(&cx.l10n.t("library-deleted-sidecars-stayed"));
                report.push_str("\n\n");
                report.push_str(&result.sidecar_errors.join("\n\n"));
            }
            self.overlay = Some(Overlay::Details(Details::from_text(
                cx.theme,
                self.screen,
                &cx.l10n.t("library-deletion-incomplete-title"),
                report,
            )));
        }
    }
}

/// The device's store's own books, which Verso never moves or deletes.
pub(super) fn book_protected(book: &Book) -> bool {
    book.metadata.amazon.is_some() || library::format::is_store_book(&book.path)
}

/// What deleting several things takes with it, the folders' contents too.
pub(super) fn selection_delete_message(contents: &files::Contents, l10n: L10n) -> String {
    let counts = [
        (contents.folders, CountNoun::Folder),
        (contents.books, CountNoun::Book),
        (contents.other_files, CountNoun::OtherFile),
    ];
    let parts = counts.into_iter().filter(|&(n, _)| n > 0).map(|(n, noun)| counted(n, noun, l10n));
    let items = listed(parts.collect(), l10n);
    let device = crate::platform::device_name();
    let args = [("items", items.into()), ("books", contents.books.into()), ("device", device.into())];
    l10n.fmt("library-delete-several-text", &args)
}

/// The bar's labels, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let side = crate::ui::widgets::side_panel::Side::Right;
    let mut selection = Selection::new(Target::Book(String::new()), side, l10n);
    selection.bar.place(screen, t);
    selection.bar.fit_samples(text, t)
}
