//! Browse by: Library's Folders, All books, Authors, Series, Genres and Status
//! views. Authors, Series, Genres and Status list the worker's `Groups`, always
//! as rows (`GroupTile`s, where folders go in Folders), and are browsed like
//! folders: Back, pages, Sort, Search in a group. Folder-only actions (Move,
//! except in All books, and Rename) are absent.
//!
//! An author's or genre's page lists its books in parts (`Part`): each series
//! of two or more of them, then the other books. With one part there are no
//! headings. Series were sub-folders here once: a place saved in one
//! (`Navigation::series`) opens the page where its part starts.
//!
//! All books is a view of groups with no groups: its top lists every book of
//! `groups::members` (available, beneath a library folder) in Sort order.
//!
//! Search opened inside a folder or group starts scoped to it, named by the
//! place (*This folder*, *This author*, *This series*…); at the top of a view
//! the place is the whole library, so it starts on All books.
//!
//! A location is `Navigation::browse` with its `group` key; `group_pages`
//! keep each one's page. Group order is the groups' own (by name); Sort
//! orders books inside a group, except a series', which are always in series
//! order.
//!
//! Status groups are built here from `states` once every book's state is
//! loaded: a large library asks the worker for them (a warm-up for the Status
//! view), a few missing ones are read here. Until then the view shows the
//! loading message. A state change drops them, so a book marked finished
//! moves at the next refresh.
use super::opening::load_states;
use super::*;
use crate::i18n::L10n;
use crate::library::groups::{self, Group, ReadingStatus};
use crate::screens::format;

/// A group shown as a row.
pub(super) struct GroupTile {
    /// Where tapping goes: the group's key.
    pub(super) group: String,
    /// `collections::group_place` of that place, for previews and pages.
    pub(super) place: String,
    pub(super) name: String,
    /// A series' author, when it has one (`Group::author`).
    author: String,
    /// The group's sort text (`Group::sort`), for Go to a letter.
    pub(super) sort: String,
    /// Every book inside, as index positions.
    pub(super) books: Vec<usize>,
}
impl GroupTile {
    fn new(browse: Browse, group: &Group, l10n: L10n) -> Self {
        Self {
            place: collections::group_place(browse, Some(&group.key), None),
            group: group.key.clone(),
            name: format::group_display_name(browse, group, l10n).into_owned(),
            author: group.author.clone(),
            sort: group.sort.clone(),
            books: group.all_books().collect(),
        }
    }
}

/// The books of an author's or genre's page under one heading.
pub(super) struct Part {
    /// A series' key and name; None for the other books, which come last.
    pub(super) series: Option<(String, String)>,
    pub(super) books: usize,
}
impl Part {
    pub(super) fn name(&self, l10n: L10n) -> String {
        self.series.as_ref().map_or_else(|| l10n.t("library-other-books").into_owned(), |(_, name)| name.clone())
    }
}

/// What a location shows: tiles, or books as index positions.
#[derive(Default)]
pub(super) struct GroupView {
    pub(super) tiles: Vec<GroupTile>,
    pub(super) books: Vec<usize>,
    /// How many of `books`, from the first, are in series order already:
    /// Sort orders only the rest.
    pub(super) in_series: usize,
    /// `books` under headings; empty when there is nothing to tell apart.
    pub(super) parts: Vec<Part>,
}

impl Books {
    /// Library shows a view of groups rather than folders (Search aside).
    pub(super) fn in_groups(&self) -> bool {
        self.navigation.browse != Browse::Folders
    }
    /// Library shows the groups themselves: the top of a view that has them.
    pub(super) fn at_groups(&self) -> bool {
        self.in_groups() && self.navigation.browse != Browse::Books && self.navigation.group.is_none()
    }
    /// Books shown here can be moved: in Folders, All books and Search. Moving
    /// goes on in Folders.
    pub(super) fn can_move(&self) -> bool {
        self.search.is_some() || matches!(self.navigation.browse, Browse::Folders | Browse::Books)
    }
    /// The groups of the index shown, built here only when the worker's
    /// couldn't be used (edits replayed over its index, another folder list).
    pub(super) fn groups(&mut self) -> Arc<Groups> {
        if let Some(groups) = &self.groups {
            return groups.clone();
        }
        let started = std::time::Instant::now();
        let groups = Arc::new(Groups::build(&self.index, &self.collections));
        log::debug!("groups built on the UI thread in {:?}", started.elapsed());
        self.groups = Some(groups.clone());
        groups
    }
    /// The groups of the view shown; None while Status waits for states.
    pub(super) fn view_groups(&mut self) -> Option<Arc<Groups>> {
        if self.navigation.browse == Browse::Status { self.status_groups() } else { Some(self.groups()) }
    }
    /// The groups of the view shown, if built already.
    fn built_groups(&self) -> Option<&Arc<Groups>> {
        if self.navigation.browse == Browse::Status { self.status_groups.as_ref() } else { self.groups.as_ref() }
    }
    /// Status is waiting for reading states.
    pub(super) fn status_waiting(&self) -> bool {
        self.navigation.browse == Browse::Status && self.status_groups.is_none()
    }
    /// The Status groups, once every book's state is loaded. Asks the worker
    /// for them when many are missing; reads a few missing ones here.
    fn status_groups(&mut self) -> Option<Arc<Groups>> {
        if let Some(groups) = &self.status_groups {
            return Some(groups.clone());
        }
        let members = groups::members(&self.collections);
        if !self.states_loaded {
            let books = &self.index.books;
            let missing = members.iter().filter(|&&i| !self.states.contains_key(&books[i].id)).count();
            if missing > LISTED_STATES {
                self.request_states(missing);
                return None;
            }
            load_states(
                &self.store,
                &mut self.states,
                &mut self.states_loaded,
                members.iter().map(|&i| books[i].id.as_str()),
            );
        }
        let started = std::time::Instant::now();
        let default = BookState::default();
        let status = Groups::status(&members, |i| {
            ReadingStatus::of(self.shown_state(&self.index.books[i]).as_deref().unwrap_or(&default))
        });
        log::debug!("status groups built in {:?}", started.elapsed());
        self.previews.forget_groups(Browse::Status.place_key());
        let groups = Arc::new(Groups { status, ..Groups::default() });
        self.status_groups = Some(groups.clone());
        Some(groups)
    }
    /// Tiles and books of the current location in a view of groups.
    pub(super) fn group_view(&mut self) -> GroupView {
        if self.navigation.browse == Browse::Books {
            return GroupView { books: groups::members(&self.collections), ..GroupView::default() };
        }
        let Some(groups) = self.view_groups() else { return GroupView::default() };
        let browse = self.navigation.browse;
        let Some(key) = &self.navigation.group else {
            let tiles = groups.view(browse).iter().map(|g| GroupTile::new(browse, g, self.l10n)).collect();
            return GroupView { tiles, ..GroupView::default() };
        };
        let Some(group) = groups.find(browse, key, None) else { return GroupView::default() };
        // The hierarchy was built from this index, so all of these are there.
        let shown = |books: &[usize]| -> Vec<usize> {
            books.iter().copied().filter(|&i| self.index.books.get(i).is_some_and(|b| b.available)).collect()
        };
        let (mut books, mut parts) = (Vec::new(), Vec::new());
        for series in &group.series {
            let list = shown(&series.books);
            parts.push(Part { series: Some((series.key.clone(), series.name.clone())), books: list.len() });
            books.extend(list);
        }
        let mut in_series = books.len();
        let others = shown(&group.books);
        parts.push(Part { series: None, books: others.len() });
        books.extend(others);
        parts.retain(|part| part.books > 0);
        if parts.len() < 2 {
            parts.clear();
        }
        if self.in_series() {
            in_series = books.len();
        }
        GroupView { books, in_series, parts, ..GroupView::default() }
    }
    /// Inside a series, books keep series order and Sort is hidden.
    pub(super) fn in_series(&self) -> bool {
        let nav = &self.navigation;
        nav.browse == Browse::Series && nav.group.as_ref().is_some_and(|key| !key.is_empty())
    }
    /// The first item of the series a place saved inside one names, where its
    /// part starts now.
    pub(super) fn old_series_start(&self) -> Option<usize> {
        let key = self.navigation.series.as_ref()?;
        let of_series = |part: &Part| part.series.as_ref().is_some_and(|(k, _)| k == key);
        let part = self.parts.iter().position(of_series)?;
        Some(self.parts[..part].iter().map(|part| part.books).sum())
    }
    /// A group that a rescan (or for Status, a state change) removed falls
    /// back to its view's top, and a saved series to its group.
    pub(super) fn restore_group(&mut self) {
        if !self.in_groups() || self.navigation.group.is_none() {
            return;
        }
        // Status keeps its place until the states are in.
        let Some(groups) = self.view_groups() else { return };
        let nav = &mut self.navigation;
        let key = nav.group.as_deref().unwrap_or_default();
        if groups.find(nav.browse, key, None).is_none() {
            log::info!("browse: {:?} group gone, back to the top", nav.browse);
            (nav.group, nav.series) = (None, None);
        } else if nav.series.is_some() && groups.find(nav.browse, key, nav.series.as_deref()).is_none() {
            nav.series = None;
        }
    }
    /// The location's names, from the view's: `Authors › Le Guin, Ursula K.`.
    #[cfg(test)]
    pub(super) fn breadcrumb(&self) -> Vec<String> {
        self.breadcrumb_with(self.l10n)
    }
    pub(super) fn breadcrumb_with(&self, l10n: L10n) -> Vec<String> {
        let nav = &self.navigation;
        let mut parts = vec![format::browse_label(nav.browse, l10n).into_owned()];
        if let (Some(groups), Some(key)) = (self.built_groups(), &nav.group) {
            parts.extend(
                groups
                    .find(nav.browse, key, None)
                    .map(|g| format::group_display_name(nav.browse, g, l10n).into_owned()),
            );
        }
        parts
    }
    /// The header's count in a view of groups: none in Status, whose groups
    /// are always the same few, and Not in a series isn't a series.
    pub(super) fn group_subtitle(&self, l10n: L10n) -> String {
        if self.status_waiting() {
            return l10n.t("library-loading-states").into_owned();
        }
        if !self.at_groups() {
            return match self.books.len() {
                0 if self.scanning && self.navigation.group.is_none() => l10n.t("library-scanning").into_owned(),
                0 => String::new(),
                books => counted(books, CountNoun::Book, l10n),
            };
        }
        let browse = self.navigation.browse;
        let count = self.tiles.iter().filter(|tile| browse != Browse::Series || !tile.group.is_empty()).count();
        match count {
            0 if self.tiles.is_empty() && self.scanning => l10n.t("library-scanning").into_owned(),
            0 => String::new(),
            _ => format::browse_counted(browse, count, l10n),
        }
    }
    /// A group row's second line, and how many of a series' books are
    /// finished, if any are. Nothing is said while states are missing.
    pub(super) fn group_line(&self, tile: &GroupTile, l10n: L10n) -> (String, String) {
        let count = counted(tile.books.len(), CountNoun::Book, l10n);
        if self.navigation.browse != Browse::Series || tile.group.is_empty() {
            return (count, String::new());
        }
        let line = if tile.author.is_empty() {
            count
        } else {
            let author = crate::gfx::isolate_bidi(&tile.author);
            l10n.fmt("library-series-line", &[("author", author.into()), ("books", count.into())])
        };
        let finished = self.finished_among(&tile.books).filter(|&n| n > 0).map(|n| {
            // As text: a count in digits doesn't need grouping.
            let (n, all) = (n.to_string(), tile.books.len().to_string());
            l10n.fmt("library-finished-of", &[("finished", n.into()), ("books", all.into())])
        });
        (line, finished.unwrap_or_default())
    }
    /// How many of `books` are finished; None until every one's state is
    /// known. Never reads one.
    pub(super) fn finished_among(&self, books: &[usize]) -> Option<usize> {
        let mut finished = 0;
        for book in books.iter().filter_map(|&i| self.index.books.get(i)) {
            match self.shown_state(book) {
                Some(state) => finished += usize::from(state.finished),
                None if self.states_loaded => {}
                None => return None,
            }
        }
        Some(finished)
    }
    /// Shown when a view of groups has nothing in it though there are books.
    pub(super) fn groups_empty_message(&self, l10n: L10n) -> String {
        let key = match (self.navigation.browse, self.navigation.group.is_some()) {
            (_, true) => "library-empty-group",
            (Browse::Series, _) => "library-empty-series",
            (Browse::Genres, _) => "library-empty-genres",
            _ => "home-empty-title",
        };
        l10n.t(key).into_owned()
    }
    /// Goes to the top of `browse`, keeping each place's page.
    pub(super) fn set_browse(&mut self, browse: Browse, cx: &mut EventCx) {
        if browse == self.navigation.browse && self.is_top_level() {
            return;
        }
        log::info!("browse by: {browse:?}");
        self.end_selection(cx);
        let old_grid = self.grid.rect();
        self.navigation.set_page(self.pager.page);
        self.navigation.browse = browse;
        (self.navigation.group, self.navigation.series) = (None, None);
        if browse == Browse::Folders {
            self.navigation.folder = self.collections.single_root(&self.roots).map(std::path::Path::to_owned);
        }
        self.pager.page = self.navigation.page();
        self.refresh(cx.theme);
        self.sync_scanning_dots(cx.now);
        self.save_navigation();
        self.refresh_grid(cx, old_grid);
    }
    /// Opens a place in the current view of groups: `None` is its top.
    pub(super) fn open_group(&mut self, group: Option<String>, cx: &mut EventCx) {
        self.end_selection(cx);
        let started = std::time::Instant::now();
        let old_grid = self.grid.rect();
        self.navigation.set_page(self.pager.page);
        (self.navigation.group, self.navigation.series) = (group, None);
        self.pager.page = self.navigation.page();
        self.refresh(cx.theme);
        self.sync_scanning_dots(cx.now);
        self.save_navigation();
        self.refresh_grid(cx, old_grid);
        log::info!("group switch: prepared in {:?}", started.elapsed());
    }
    pub(super) fn tile(&self, i: usize) -> Option<&GroupTile> {
        i.checked_sub(self.folders.len()).and_then(|i| self.tiles.get(i))
    }
    /// The books `tile` previews: the prefix of its pick the mode uses.
    pub(super) fn tile_previews(&self, tile: &GroupTile) -> Vec<&Book> {
        let picks = self.previews.get_group(&tile.place).unwrap_or_default();
        picks.iter().take(self.folder_preview.slots()).filter_map(|&i| self.index.books.get(i)).collect()
    }
    /// The search scope of the location shown: its books.
    pub(super) fn group_scope(&self) -> Option<Scope> {
        self.navigation.group.as_ref()?;
        let paths = self.shown_books().map(|b| b.path.clone()).collect();
        let name = self.breadcrumb_with(self.l10n).pop().unwrap_or_default();
        Some(Scope::Group(name, Arc::new(paths)))
    }
    /// The ids of `books`, to mark them finished: not Amazon's, whose status
    /// isn't Verso's to change.
    pub(super) fn markable_ids(&self, books: &[usize]) -> Vec<String> {
        let books = books.iter().filter_map(|&i| self.index.books.get(i));
        books.filter(|b| b.metadata.amazon.is_none()).map(|b| b.id.clone()).collect()
    }
}
