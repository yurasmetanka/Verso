//! Selection belongs to one browsing list; only the page may change. Its
//! controls take the strip's place in Library's bottom bar, and the top bar's
//! in Search.
use super::*;
use crate::i18n::L10n;
use crate::ui::theme::{INK_FILL, PAPER};

/// Circular selection badge (`52 × 52` at 300 dpi, `12 px` inset) anchored to
/// the top-left of `front` (book cover, folder front cover, or Icon tile).
pub(super) fn badge_rect(front: Rect, t: &Theme) -> Rect {
    let size = t.mm(4.4);
    let inset = t.mm(1.0);
    Rect::new(front.x + inset, front.y + inset, size, size)
}

pub(super) struct Selection {
    pub(super) items: HashSet<Target>,
    /// Where the controls are, buttons and count.
    area: Rect,
    count: Rect,
    pub(super) all: Button,
    pub(super) delete: Button,
    pub(super) move_items: Button,
    pub(super) paste: Button,
    pub(super) carrying: bool,
    pub(super) cancel: Button,
    /// False in Browse by's groups, where nothing moves.
    pub(super) can_move: bool,
}
impl Selection {
    /// Carrying, the count and the bar's buttons, for `NormalVisual`.
    pub(super) fn visual_state(&self) -> (bool, usize, [bool; 5]) {
        let buttons = [&self.cancel, &self.paste, &self.move_items, &self.all, &self.delete];
        (self.carrying, self.items.len(), buttons.map(Button::is_pressed))
    }
    #[cfg(test)]
    pub(super) fn new_for_test(t: &Theme, area: Rect, l10n: L10n) -> Self {
        let mut selection = Self::new(Target::Book("0".into()), l10n);
        selection.place(area, t);
        selection
    }
    fn new(target: Target, l10n: L10n) -> Self {
        let button = |key: &str, kind| Button::new(l10n.t(key), kind);
        Self {
            items: HashSet::from([target]),
            area: Rect::default(),
            count: Rect::default(),
            all: button("library-action-select-all", ButtonKind::Secondary),
            delete: button("library-action-delete", ButtonKind::Secondary),
            move_items: button("library-action-move", ButtonKind::Secondary),
            paste: button("library-action-paste", ButtonKind::Primary),
            carrying: false,
            cancel: button("common-cancel", ButtonKind::Secondary),
            can_move: true,
        }
    }
    /// Lays the controls out in `area`, the count at its left. The buttons
    /// shrink alike where they leave the count no room.
    pub(super) fn place(&mut self, area: Rect, t: &Theme) {
        let gap = t.mm(if area.w < t.mm(90.0) { 1.4 } else { 1.7 });
        let mut widths = vec![t.mm(18.0)];
        if self.carrying {
            widths.push(t.mm(18.0));
        } else {
            widths.push(t.mm(17.5));
            if self.can_move {
                widths.push(t.mm(13.5));
            }
            widths.push(t.mm(17.5));
        }
        let total = widths.iter().sum::<i32>() + (widths.len() as i32 - 1) * gap;
        let most = (area.w - t.mm(10.5)).max(1);
        let h = t.mm(8.5).min(area.h);
        let y = area.y + (area.h - h) / 2;
        let mut right = area.right();
        let mut places = widths.into_iter().map(|w| {
            let w = if total > most { w * most / total } else { w };
            right -= w + gap;
            Rect::new(right + gap, y, w, h)
        });
        let mut put = |button: &mut Button| button.place(places.next().unwrap_or_default(), t);
        put(&mut self.cancel);
        if self.carrying {
            put(&mut self.paste);
        } else {
            put(&mut self.delete);
            if self.can_move {
                put(&mut self.move_items);
            }
            put(&mut self.all);
        }
        self.count = Rect { w: (right - area.x).max(0), ..area };
        self.area = area;
    }
    /// `reason` says why nothing can be pasted here, under the count.
    pub(super) fn draw(&mut self, cx: &mut DrawCx, reason: Option<&str>) {
        self.delete.enabled = !self.items.is_empty();
        self.move_items.enabled = !self.items.is_empty();
        let t = cx.theme;
        let label = if self.carrying {
            let items = counted(self.items.len(), CountNoun::Item, cx.l10n);
            cx.l10n.fmt("library-selection-moving", &[("items", items.into())])
        } else {
            cx.l10n.count("library-selection-count", self.items.len())
        };
        let count = self.count;
        let fits = |cx: &mut DrawCx, style| cx.text.width(&label, style) <= count.w as f32;
        let style = [t.heading, t.button, t.caption].into_iter().find(|&s| fits(cx, s));
        if let Some(reason) = reason {
            // Two lines, centred together.
            let (top, bottom) = count.split_top(count.h / 2);
            let small = if cx.text.width(reason, t.small) <= count.w as f32 { t.small } else { t.caption };
            let (up, line) = (t.mm(0.4), t.mm(3.8));
            cx.line(&label, style.unwrap_or(t.caption), top.split_bottom(t.mm(4.6)).0.moved(0, up), HAlign::Left);
            cx.line(reason, small.gray(INK2), bottom.split_top(line).0.moved(0, up), HAlign::Left);
        } else if let Some(style) = style.or(self.carrying.then_some(t.caption)) {
            cx.line(&label, style, count, HAlign::Left);
        } else {
            let stacked = format!("{}\n{}", self.items.len(), cx.l10n.t("library-selection-word"));
            cx.paragraph(&stacked, t.caption, count.center_box(count.w, t.mm(7.0)), HAlign::Left);
        }
        if self.carrying {
            self.paste.draw(cx);
        } else {
            self.all.draw(cx);
            if self.can_move {
                self.move_items.draw(cx);
            }
            self.delete.draw(cx);
        }
        self.cancel.draw(cx);
    }
}
impl Books {
    /// Targets bulk selection never takes: a folder that holds a library
    /// root or is the store books folder, and a store book.
    fn selection_protected(&self, target: &Target) -> bool {
        match target {
            Target::Folder(p) => self.folder_protected(p),
            Target::Book(id) => self.book(id).is_some_and(|b| crate::library::format::is_store_book(&b.path)),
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
            .chain(
                self.shown_books()
                    .filter(|b| !crate::library::format::is_store_book(&b.path))
                    .map(|b| Target::Book(b.id.clone())),
            )
            .collect()
    }
    pub(super) fn retain_selection(&mut self) {
        if self.selection.as_ref().is_none_or(|s| s.carrying) {
            return;
        }
        let available: HashSet<_> = self.selectable().into_iter().collect();
        if let Some(selection) = &mut self.selection {
            selection.items.retain(|item| available.contains(item));
        }
    }
    pub(super) fn start_selection(&mut self, target: Target, cx: &mut EventCx) {
        if !self.selectable().contains(&target) {
            return;
        }
        if let Some(search) = &mut self.search {
            search.field.focused = false;
            search.keyboard.visible = false;
        }
        let mut selection = Selection::new(target, cx.l10n);
        selection.can_move = self.can_move();
        self.selection = Some(selection);
        self.place_controls(cx.theme);
        cx.refresh(self.screen, RefreshMode::Ui);
    }
    /// The controls' place: in Library the bar's upper row, which
    /// `place_frame` set, clear of its round corners.
    pub(super) fn place_selection(&mut self, t: &Theme) {
        let area = if self.search.is_some() {
            self.screen.split_top(t.top_bar).0.inset_xy(t.margin, 0)
        } else {
            self.frame.strip.inset_xy(t.mm(1.2), 0)
        };
        if let Some(selection) = &mut self.selection {
            selection.place(area, t);
        }
    }
    pub(super) fn end_selection(&mut self, cx: &mut EventCx) {
        // Never drop a paste midway: its finished moves must reach the index
        // and the paused library worker must resume.
        if self.pasting() {
            self.finish_paste(PasteEnd::Cancelled, cx);
            return;
        }
        self.carry = None;
        if self.selection.take().is_some() {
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
    }
    /// Draws `target`'s tick while selecting. Callers skip store books
    /// themselves: they hold the book, and finding it again by id here would
    /// scan the shown books for every tile drawn.
    pub(super) fn draw_tick(&self, cx: &mut DrawCx, target: Target, cell: Rect, front: Rect) {
        let Some(selection) = &self.selection else { return };
        if matches!(&target, Target::Folder(p) if self.folder_protected(p)) {
            return;
        }
        if selection.carrying {
            if selection.items.contains(&target) {
                cx.canvas.fade_rect(cell);
            }
            return;
        }
        let t = cx.theme;
        let badge = badge_rect(front, t);
        let r = badge.w as f32 / 2.0;
        let (cx_f, cy_f) = (badge.x as f32 + r, badge.y as f32 + r);
        if selection.items.contains(&target) {
            cx.canvas.fill_circle(cx_f, cy_f, r, INK_FILL);
            cx.icon(Icon::Check, badge, t.mm(2.5), PAPER);
        } else {
            cx.canvas.fill_circle(cx_f, cy_f, r, PAPER);
            cx.canvas.stroke_circle(cx_f, cy_f, r, t.border as f32, INK);
        }
    }
    pub(super) fn selection_controls(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
        let paste_enabled = self.paste_reason().is_none();
        let Some(selection) = &mut self.selection else { return false };
        if selection.cancel.on_gesture(g) {
            self.end_selection(cx);
            return true;
        }
        if selection.carrying {
            selection.paste.enabled = paste_enabled;
            if selection.paste.on_gesture(g) {
                self.start_paste(cx);
                return true;
            }
            return selection.area.contains(g.pos());
        }
        selection.move_items.enabled = !selection.items.is_empty();
        if selection.can_move && selection.move_items.on_gesture(g) {
            let targets = self.selected_targets();
            self.start_move(targets, cx);
            return true;
        }
        if selection.all.on_gesture(g) {
            self.selection.as_mut().unwrap().items = self.selectable().into_iter().collect();
            return true;
        }
        // Enabled state also follows input before the next draw (scripted input).
        selection.delete.enabled = !selection.items.is_empty();
        if selection.delete.on_gesture(g) {
            self.ask_delete_selection(cx);
            return true;
        }
        // What the controls hide must never receive this touch.
        self.selection.as_ref().is_some_and(|s| s.area.contains(g.pos()))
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
    fn ask_delete_selection(&mut self, cx: &mut EventCx) {
        let targets = self.selected_targets();
        if targets.is_empty() {
            return;
        }
        let mut confirm = ConfirmDelete::new(
            cx.theme,
            self.screen,
            ConfirmRequest::CountSelection(targets),
            cx.l10n.t("library-delete-selection-title"),
            String::new(),
            cx.l10n,
        );
        confirm.start_counting();
        self.overlay = Some(Overlay::Confirm(confirm));
    }
    pub(super) fn delete_selection(&mut self, targets: Vec<Target>, cx: &mut EventCx) {
        // Selection already excludes these; roots can't change during a confirmation.
        if targets.iter().any(|t| matches!(t, Target::Folder(p) if self.folder_protected(p))) {
            if self.overlay.take().is_some() {
                cx.redraw();
            }
            return;
        }
        self.request_delete(DeleteOperation::Selection(self.delete_items(&targets)));
    }
    pub(super) fn apply_selection_delete(&mut self, item_count: usize, result: files::BatchDeletion, cx: &mut EventCx) {
        self.overlay.take_if(
            |o| matches!(o, Overlay::Confirm(c) if c.working && matches!(c.target, ConfirmRequest::Selection(_))),
        );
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

/// Names what a selection delete removes, counting what is inside its folders.
pub(super) fn selection_delete_message(contents: &files::Contents, has_folders: bool, l10n: L10n) -> String {
    let mut parts = Vec::new();
    if contents.books > 0 {
        parts.push(l10n.count("library-delete-books-with-progress", contents.books));
    }
    if contents.folders > 0 {
        parts.push(counted(contents.folders, CountNoun::Folder, l10n));
    }
    if contents.other_files > 0 {
        parts.push(counted(contents.other_files, CountNoun::OtherFile, l10n));
    }
    let items = parts.join(", ");
    if has_folders {
        l10n.fmt("library-delete-selection-with-folders", &[("items", items.into())])
    } else {
        l10n.fmt("library-delete-selection-body", &[("items", items.into())])
    }
}
