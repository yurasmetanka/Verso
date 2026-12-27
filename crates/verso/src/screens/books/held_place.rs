//! A held folder, author, series, genre or status, and a series' held
//! heading: the panel with what can be done with it, and the question
//! Finished asks before it marks them all.
use super::actions::held;
use super::panels::HeldText;
use super::question::{NamedTitle, Wording};
use super::*;

/// The books of a held group, or of a series under a heading.
struct HeldGroup {
    name: String,
    /// Index positions.
    books: Vec<usize>,
}

impl Books {
    /// The tile that marks every book of a held folder or group, `ids`, and
    /// whether as finished. Black when all are, once their states are known.
    fn mark_all_tile(&mut self, ids: &[String]) -> (bool, HeldTile) {
        let all = self.ensure_states(ids) && !ids.is_empty() && ids.iter().all(|id| self.is_finished(id));
        (!all, HeldTile { on: all, off: ids.is_empty(), ..held(Icon::Check, &self.l10n.t("book-status-finished")) })
    }
    /// Corrects the open panel's `mark_all_tile` once every state is loaded,
    /// and what it says about a group; true when it changed.
    pub(super) fn relabel_mark_all(&mut self) -> bool {
        if !self.states_loaded {
            return false;
        }
        let (ids, text) = match &self.overlay {
            Some(Overlay::Menu(MenuTarget::Folder(path, _), _)) => (self.folder_book_ids(path), None),
            Some(Overlay::Menu(MenuTarget::Group(group, series, _), _)) => {
                let Some(held) = self.held_group(group, series.as_deref()) else { return false };
                (self.markable_ids(&held.books), Some(self.group_text(&held)))
            }
            _ => return false,
        };
        let (finished, tile) = self.mark_all_tile(&ids);
        let Some(Overlay::Menu(target, panel)) = &mut self.overlay else { return false };
        let slot = match target {
            MenuTarget::Folder(_, actions) => {
                let slot = actions.iter().position(|a| matches!(a, FolderAction::MarkAll(_)));
                slot.inspect(|&i| actions[i] = FolderAction::MarkAll(finished))
            }
            MenuTarget::Group(_, _, actions) => {
                let slot = actions.iter().position(|a| matches!(a, GroupAction::MarkAll(_)));
                slot.inspect(|&i| actions[i] = GroupAction::MarkAll(finished))
            }
            MenuTarget::Book(..) => None,
        };
        let relabelled = text.is_some_and(|text| panel.set_text(text));
        slot.is_some_and(|i| std::mem::replace(&mut panel.tiles[i].on, tile.on) != tile.on) || relabelled
    }

    pub(super) fn open_folder_menu(&mut self, path: PathBuf, anchor: Point, t: &Theme) {
        let ids = self.folder_book_ids(&path);
        let (finished, mark_all) = self.mark_all_tile(&ids);
        let fixed = self.folder_protected(&path);
        let tile = |icon, key: &str, off| HeldTile { off, ..held(icon, &self.l10n.t(key)) };
        let (actions, tiles) = [
            (FolderAction::Search, tile(Icon::Search, "library-search-title", false)),
            (FolderAction::Select, tile(Icon::SquareCheck, "library-action-select", fixed)),
            (FolderAction::MarkAll(finished), mark_all),
            (FolderAction::Rename, tile(Icon::Pencil, "library-rename", fixed)),
            (FolderAction::Move, tile(Icon::FolderInput, "library-action-move", fixed)),
            (FolderAction::Delete, tile(Icon::Trash, "library-action-delete", fixed)),
        ]
        .into_iter()
        .unzip();
        let count = self.collections.book_count(Some(&path));
        let count = if count == 0 {
            self.l10n.t("library-no-books-short").into_owned()
        } else {
            counted(count, CountNoun::Book, self.l10n)
        };
        let text = HeldText::Place {
            name: folder_name(&path, self.l10n),
            lines: vec![count],
            within: self.folder_within(&path),
        };
        self.open_held(MenuTarget::Folder(path, actions), text, tiles, anchor, t);
    }
    /// The folders around `path`, from the outermost: for a top folder where
    /// it is on the device, and nothing for the store's, whose real place
    /// stays hidden.
    fn folder_within(&self, path: &std::path::Path) -> Vec<String> {
        let parent = self.collections.folders.get(path).and_then(|folder| folder.parent.clone());
        match parent {
            Some(parent) => self.folder_trail(&parent),
            None if files::is_store_books_folder(path) || path == std::path::Path::new(library::amazon::FOLDER) => {
                Vec::new()
            }
            None => path.parent().map(|parent| parent.display().to_string()).into_iter().collect(),
        }
    }
    /// The names from a top folder down to `path`. Where another top folder
    /// has the same name, its whole path tells them apart.
    pub(super) fn folder_trail(&self, path: &std::path::Path) -> Vec<String> {
        let mut trail = Vec::new();
        let mut next = Some(path.to_owned());
        while let Some(path) = next {
            next = self.collections.folders.get(&path).and_then(|folder| folder.parent.clone());
            let shared = next.is_none()
                && self.collections.shared_names(&self.collections.children(None)).contains(&collections::name(&path));
            trail.push(if shared { path.display().to_string() } else { folder_name(&path, self.l10n) });
        }
        trail.reverse();
        trail
    }
    pub(super) fn folder_menu_chosen(&mut self, path: PathBuf, action: FolderAction, cx: &mut EventCx) {
        match action {
            FolderAction::Search => {
                self.navigate(Some(path), cx);
                self.toggle_search(cx);
            }
            FolderAction::Select => self.start_selection(Target::Folder(path), cx),
            FolderAction::MarkAll(finished) => {
                let ids = self.folder_book_ids(&path);
                self.ask_mark_books(folder_name(&path, self.l10n), ids, finished, cx.theme);
            }
            FolderAction::Rename => self.start_name(NameOperation::Rename(path), cx.theme),
            FolderAction::Move => self.start_move(vec![Target::Folder(path)], cx),
            FolderAction::Delete => self.ask_delete_folder(path, cx),
        }
    }

    /// The group with `key` at the top of its view, or the part of the page
    /// of group `key` that is `series`.
    fn held_group(&self, key: &str, series: Option<&str>) -> Option<HeldGroup> {
        let Some(series) = series else {
            let tile = self.tiles.iter().find(|tile| tile.group == key)?;
            return Some(HeldGroup { name: tile.name.clone(), books: tile.books.clone() });
        };
        let mut start = 0;
        for part in &self.parts {
            match &part.series {
                Some((key, name)) if key == series => {
                    let ShownBooks::Indexed(shown) = &self.books else { return None };
                    let books = shown.get(start..start + part.books)?.to_vec();
                    return Some(HeldGroup { name: name.clone(), books });
                }
                _ => start += part.books,
            }
        }
        None
    }
    /// What the panel of a held group says: how many books it has, and how
    /// many are finished, if any are.
    fn group_text(&self, held: &HeldGroup) -> HeldText {
        let mut lines = vec![counted(held.books.len(), CountNoun::Book, self.l10n)];
        let finished = self.finished_among(&held.books).filter(|&n| n > 0);
        lines.push(finished.map(|n| self.l10n.count("library-count-finished", n)).unwrap_or_default());
        HeldText::Place { name: held.name.clone(), lines, within: Vec::new() }
    }
    /// Opens the panel of row `i`, a group.
    pub(super) fn open_group_menu(&mut self, i: usize, anchor: Point, t: &Theme) {
        let Some(tile) = self.tile(i) else { return };
        self.open_group_held(tile.group.clone(), None, anchor, t);
    }
    /// Opens the panel of the series whose heading is part `part` of the page.
    pub(super) fn open_series_menu(&mut self, part: usize, anchor: Point, t: &Theme) {
        let series = self.parts.get(part).and_then(|part| part.series.as_ref()).map(|(key, _)| key.clone());
        if let (Some(series), Some(group)) = (series, self.navigation.group.clone()) {
            self.open_group_held(group, Some(series), anchor, t);
        }
    }
    fn open_group_held(&mut self, group: String, series: Option<String>, anchor: Point, t: &Theme) {
        let Some(held_group) = self.held_group(&group, series.as_deref()) else { return };
        let ids = self.markable_ids(&held_group.books);
        // First, as it reads a few missing states.
        let (finished, mark_all) = self.mark_all_tile(&ids);
        let tiles = vec![held(Icon::Search, &self.l10n.t("library-search-title")), mark_all];
        let actions = vec![GroupAction::Search, GroupAction::MarkAll(finished)];
        let text = self.group_text(&held_group);
        self.open_held(MenuTarget::Group(group, series, actions), text, tiles, anchor, t);
    }
    /// A group's menu choice; its books are found again by its keys.
    pub(super) fn group_menu_chosen(
        &mut self,
        group: String,
        series: Option<String>,
        action: GroupAction,
        cx: &mut EventCx,
    ) {
        let Some(held) = self.held_group(&group, series.as_deref()) else { return };
        match action {
            GroupAction::MarkAll(finished) => {
                let ids = self.markable_ids(&held.books);
                self.ask_mark_books(held.name, ids, finished, cx.theme);
            }
            GroupAction::Search if series.is_some() => {
                let paths = held.books.iter().filter_map(|&i| self.index.books.get(i)).map(|b| b.path.clone());
                let scope = Scope::Group(held.name, Arc::new(paths.collect()));
                self.toggle_search_in(Some((scope, "library-scope-series")), cx);
            }
            GroupAction::Search => {
                self.open_group(Some(group), cx);
                self.toggle_search(cx);
            }
        }
    }

    /// Asks before marking `ids`, the books of the folder or group `name`
    /// (a folder's include its subfolders'). It says how many change, unless
    /// the worker is still loading their states.
    pub(super) fn ask_mark_books(&mut self, name: String, ids: Vec<String>, finished: bool, t: &Theme) {
        let change = self.ensure_states(&ids).then(|| ids.iter().filter(|id| self.is_finished(id) != finished).count());
        let l10n = self.l10n;
        let text = match (finished, change) {
            (true, Some(count)) => l10n.count("library-finish-body", count),
            (true, None) => l10n.t("library-finish-body-uncounted").into_owned(),
            (false, Some(count)) => l10n.count("library-unfinish-body", count),
            (false, None) => l10n.t("library-unfinish-body-uncounted").into_owned(),
        };
        let (key, answer) = if finished {
            ("library-finish-title", (Icon::Check, l10n.t("book-status-finished").into_owned()))
        } else {
            ("library-unfinish-title", (Icon::Close, l10n.t("library-not-finished").into_owned()))
        };
        let wording = Wording { title: NamedTitle { key, name: name.clone() }, text, answer };
        let request = ConfirmRequest::Mark(name, ids, finished);
        let question = Question::new(self.hand(), self.page_area(t), request, wording, l10n, t);
        self.overlay = Some(Overlay::Ask(question));
    }
    /// The question was answered: say so first, then act in
    /// `run_pending_work` once that frame is on screen.
    pub(super) fn accept_question(&mut self) {
        let l10n = self.l10n;
        let Some(Overlay::Ask(question)) = &mut self.overlay else { return };
        if let ConfirmRequest::Mark(name, ..) = &question.request {
            let text = l10n.fmt("library-marking-progress", &[("name", name.as_str().into())]);
            question.start_working(text);
        }
    }
}
