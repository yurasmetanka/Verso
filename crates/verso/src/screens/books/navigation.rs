//! Moving between Home, Library, folders and Search, applying published
//! indexes, settings changes and update status, and rebuilding the stack
//! after a relayout.
use super::*;
use crate::screens::nav::Place;

impl Books {
    pub(super) fn open_library(&mut self, cx: &mut EventCx) {
        self.end_selection(cx);
        self.leave_search();
        self.home_active = false;
        self.prepare_browsing();
        self.pager.page = self.navigation.page();
        self.refresh(cx.theme);
        self.sync_scanning_dots(cx.now);
        self.save_navigation();
        cx.refresh(self.screen, RefreshMode::Clean);
    }
    pub(super) fn open_home(&mut self, cx: &mut EventCx) {
        if self.is_home() {
            return;
        }
        self.end_selection(cx);
        self.save_navigation();
        self.leave_search();
        self.home_active = true;
        self.refresh(cx.theme);
        self.sync_scanning_dots(cx.now);
        cx.refresh(self.screen, RefreshMode::Clean);
    }
    /// A button of the bottom bar. The one for the page that is open does
    /// nothing.
    pub(super) fn go_to(&mut self, place: Place, cx: &mut EventCx) -> Action {
        if self.nav.open == Some(place.index()) {
            return Action::None;
        }
        self.reload_stats_label();
        match place {
            Place::Home => self.open_home(cx),
            Place::Library => self.open_library(cx),
            Place::Search => self.open_search(cx),
            Place::Stats => {
                self.end_selection(cx);
                if self.search.is_some() {
                    // Coming back finds the page Search was opened from.
                    self.leave_search();
                    self.refresh(cx.theme);
                }
                self.flush_navigation();
                let (store, waker) = (self.store.clone(), self.worker.waker());
                let stats = crate::screens::stats::StatsScreen::new(cx.theme, self.screen, store, waker);
                return Action::Push(Box::new(stats));
            }
        }
        self.apply_pending(cx);
        Action::None
    }
    /// The Library button while Library is open: to the top of the view shown,
    /// and there to its first page.
    pub(super) fn go_to_top(&mut self, cx: &mut EventCx) {
        if !self.is_top_level() {
            if self.in_groups() { self.open_group(None, cx) } else { self.navigate(None, cx) }
        } else if self.pager.page > 0 {
            self.go_to_page(0, cx);
        }
    }
    pub(super) fn navigate(&mut self, folder: Option<PathBuf>, cx: &mut EventCx) {
        self.end_selection(cx);
        let started = std::time::Instant::now();
        let old_grid = self.grid.rect();
        self.home_active = false;
        self.prepare_browsing();
        self.navigation.set_page(self.pager.page);
        self.navigation.folder =
            folder.or_else(|| self.collections.single_root(&self.roots).map(std::path::Path::to_owned));
        self.pager.page = self.navigation.page();
        self.refresh(cx.theme);
        self.sync_scanning_dots(cx.now);
        self.save_navigation();
        self.page_changed |= !self.has_pictures();
        self.refresh_grid(cx, old_grid);
        log::info!("collection switch {:?}: prepared in {:?}", self.navigation.folder, started.elapsed());
    }
    /// Library folders or the text-file rule edited in Settings: scan again.
    /// The index that scan publishes rebuilds collections and restores
    /// navigation as usual.
    #[cfg(test)]
    pub(super) fn apply_folder_changes(&mut self, cx: &mut EventCx) {
        self.apply_settings_changes(cx);
    }
    /// Takes a catalogue added or removed in Settings or the web app while
    /// Books was under it: the ways to get books change. Cheap when nothing
    /// changed (`catalog_saves` is a counter).
    pub(super) fn sync_catalogs_action(&mut self, cx: &mut EventCx) {
        if self.store.catalog_saves() == self.catalogs_seen {
            return;
        }
        self.catalogs_seen = self.store.catalog_saves();
        let has = self.store.has_catalogs();
        if has == self.has_catalogs {
            return;
        }
        self.has_catalogs = has;
        if self.is_home() {
            self.refresh(cx.theme);
        } else if self.search.is_none() {
            self.place_ways(cx.theme);
        }
        cx.redraw();
    }
    /// Applies Settings changes and returns whether a new library scan started.
    pub(super) fn apply_settings_changes(&mut self, cx: &mut EventCx) -> bool {
        self.drain_sort_saves();
        // A catalogue save is not a settings save, so it is taken in
        // before the early return below: the way to it follows the flag even
        // when nothing in settings.json changed.
        self.sync_catalogs_action(cx);
        let saves = self.store.settings_saves();
        if saves == self.settings_seen {
            return false;
        }
        let mut started_scan = false;
        self.settings_seen = saves;
        self.prelayout_due = true;
        let settings = self.store.settings();
        let mode = settings.folder_preview;
        if mode != self.folder_preview {
            log::info!("folder previews: {mode:?}");
            self.folder_preview = mode;
            self.warm_seq = self.warm_seq.wrapping_add(1);
            if self.is_home() {
                self.warm_due = true;
            }
            // Picks don't depend on the mode; each mode shows a prefix.
            self.clear_thumbnails();
            if !self.is_home() {
                self.refresh(cx.theme);
                cx.refresh(self.screen, RefreshMode::Clean);
            }
        }
        // Badges and progress bars are lines and text over still covers: the
        // tiles' own hints refresh what changed, without a flash.
        if settings.series_badges != self.series_badges {
            self.series_badges = settings.series_badges;
            cx.redraw();
        }
        if settings.format_tags != self.format_tags {
            self.format_tags = settings.format_tags;
            cx.redraw();
        }
        if progress::Look::of(&settings) != self.progress {
            self.progress = progress::Look::of(&settings);
            cx.redraw();
        }
        if settings.home_recent_books != self.home_recent_books
            || settings.home_reading_stats != self.home_reading_stats
        {
            self.home_recent_books = settings.home_recent_books;
            self.home_reading_stats = settings.home_reading_stats;
            self.reload_stats_label();
            if self.is_home() {
                self.refresh(cx.theme);
                cx.refresh(self.screen, RefreshMode::Clean);
            }
        }
        if settings.library_view != self.view {
            self.choices_unsaved = false;
            self.switch_view(settings.library_view, cx.theme);
            if !self.is_home() {
                cx.refresh(self.screen, RefreshMode::Clean);
            }
        }
        if settings.library_sort != self.sort {
            log::info!("library sort: {:?}", settings.library_sort);
            self.sort = settings.library_sort;
            self.choices_unsaved = false;
            self.warm_seq = self.warm_seq.wrapping_add(1);
            self.pager.page = 0;
            if !self.navigation.folder_pages.is_empty() || !self.navigation.group_pages.is_empty() {
                self.navigation.folder_pages.clear();
                self.navigation.group_pages.clear();
                self.navigation_unsaved = true;
            }
            if self.is_home() {
                self.warm_due = true;
            } else {
                self.refresh(cx.theme);
                cx.refresh(self.screen, RefreshMode::Clean);
            }
        }
        let roots = self.store.library_folders();
        if roots != self.roots {
            log::info!("library folders changed: {roots:?}");
            self.end_selection(cx);
            self.roots = roots.clone();
            self.warm_seq = self.warm_seq.wrapping_add(1);
            if self.is_home() {
                self.warm_due = true;
            }
            // Setup may have asked for this list already: its pass's status
            // is still in the mailbox.
            if self.library.set_roots(roots) {
                self.scanning = true;
                self.working = true;
                self.library_counts_scanning = true;
                started_scan = true;
            } else if self.scanning || self.scanned.as_ref() != Some(&self.roots) {
                self.library_counts_scanning = true;
            }
            if self.browsing_ready {
                // Folders outside the new list leave Collections at once.
                self.rebuild_collections();
                self.navigation.folder = self.collections.restore_for(self.navigation.folder.as_deref(), &self.roots);
                self.home.set_library_counts(self.collections.top_level_counts(&self.roots));
            } else {
                self.home.set_library_counts((0, 0, 0));
            }
            self.refresh(cx.theme);
            cx.redraw();
        }
        // The text-file rule changed: the pass's index adds or drops the
        // `.txt` books like any other.
        let text_files = settings.text_files();
        if self.library.set_text_files(text_files) {
            log::info!("text files changed: {text_files:?}");
            self.scanning = true;
            self.working = true;
            self.library_counts_scanning = true;
            started_scan = true;
        }
        // The store-books setting changed: the pass adds or hides the device
        // store's books, like the text-file rule's.
        let store_books = settings.store_books_shown();
        if self.library.set_show_store_books(store_books) {
            log::info!("store books shown: {store_books}");
            self.scanning = true;
            self.working = true;
            self.library_counts_scanning = true;
            started_scan = true;
        }
        if self.library.set_stretch_covers(settings.stretch_covers) {
            log::info!("stretch covers: {}", settings.stretch_covers);
            self.working = true;
        }
        self.sync_scanning_dots(cx.now);
        started_scan
    }
    /// A published index waits for touches and overlays in `pending`. The
    /// saved index, unchanged, is only of use before browsing has read one.
    pub(super) fn receive(&mut self, snapshot: Snapshot, cx: &mut EventCx) {
        self.prelayout_due = true;
        if snapshot.cached && self.browsing_ready {
            return;
        }
        if !snapshot.partial
            && let (Some(reader), Some(path)) = (&mut self.reader, &self.reader_path)
        {
            let next = crate::document::prelayout::next_in_folder(&snapshot.index, path).cloned();
            reader.next_book(next);
        }
        self.pending = Some(snapshot);
        self.apply_pending(cx);
    }
    /// A menu, sheet or dialog is open over the screen.
    pub(super) fn overlay_open(&self) -> bool {
        self.overlay.is_some()
    }
    /// A panel is open that only offers things: closing it loses nothing.
    pub(super) fn panel_open(&self) -> bool {
        match &self.overlay {
            Some(Overlay::Menu(..) | Overlay::Browse(_) | Overlay::Jump(_)) => true,
            Some(
                Overlay::Ask(_) | Overlay::SameName(_) | Overlay::Name(_) | Overlay::News(_) | Overlay::Stopped(_),
            )
            | None => false,
        }
    }
    /// Returns whether applying the updates rebuilt the current view.
    pub(super) fn apply_pending(&mut self, cx: &mut EventCx) -> bool {
        if self.touching || self.overlay_open() || self.reader.is_some() {
            return false;
        }
        let mut refreshed = false;
        self.apply_update_status(cx);
        if let Some(mut home) = self.pending_home.take()
            && {
                let settings = self.store.settings();
                let text_files = settings.text_files();
                let stale = home.library_counts_stale(&settings.library_scope(&self.roots));
                if stale {
                    home.set_library_counts((0, 0, 0));
                }
                let mut replayed = false;
                for (revision, change) in &self.changes {
                    if *revision > self.pending_home_revision {
                        change.apply_home(&mut home, &self.roots, &text_files);
                        replayed = true;
                    }
                }
                if replayed && self.browsing_ready && !stale {
                    home.set_library_counts(self.collections.top_level_counts(&self.roots));
                }
                self.home != home
            }
        {
            self.home = home;
            if self.is_home() {
                self.refresh(cx.theme);
                refreshed = true;
                cx.redraw();
            } else if self.search.is_none() {
                // Another current book, or another place in it.
                self.place_frame(cx.theme);
                cx.redraw();
            }
        }
        if !self.scanning && self.pending_home.is_none() && self.scanned.as_ref() == Some(&self.roots) {
            self.library_counts_scanning = false;
        }
        self.redraw_home_message(cx);
        // Retain only the newest index while Home is visible. Do not prepare it.
        if self.is_home() {
            return refreshed;
        }
        let opened_changed = std::mem::take(&mut self.pending_opened);
        let old_grid = self.grid.rect();
        let before_visible = (opened_changed && self.sort == Sort::RecentlyRead).then(|| self.visible_book_ids());
        let mut grid_flashed = false;
        if let Some(mut snapshot) = self.pending.take() {
            let mut replayed = false;
            for (revision, change) in &self.changes {
                if *revision > snapshot.revision {
                    // A publication older than a queued edit must not undo
                    // it: replay the edit over the snapshot, as below.
                    change.apply(Arc::make_mut(&mut snapshot.index));
                    replayed = true;
                }
            }
            let started = std::time::Instant::now();
            cx.redraw();
            self.sort_keys.index_changed(&self.index.books, &snapshot.index.books);
            self.index = snapshot.index;
            self.books.clear_indexed();
            self.index_revision = snapshot.revision;
            self.prune_changes();
            self.use_collections(snapshot.collections.take(), snapshot.groups.take(), replayed);
            if let Some(search) = &mut self.search {
                search.cache.sync(&self.index);
            }
            let old_navigation = self.navigation.clone();
            let place = |n: &Navigation| (n.folder.clone(), n.group.clone(), n.series.clone());
            let old_folder = place(&self.navigation);
            // Initial metadata checkpoints may not yet contain the saved folder.
            if !snapshot.partial {
                self.navigation.folder = self.collections.restore_for(self.navigation.folder.as_deref(), &self.roots);
                self.navigation.folder_pages.retain(|p, _| self.collections.folders.contains_key(p));
                self.restore_group();
                self.home.set_library_counts(self.collections.top_level_counts(&self.roots));
            }
            if old_folder != place(&self.navigation) && self.moving.is_none() {
                self.end_selection(cx);
            }
            let page = self.pager.page;
            self.pager.page = self.search.as_ref().map_or_else(|| self.navigation.page(), |s| s.page);
            self.refresh(cx.theme);
            refreshed = true;
            if !snapshot.partial {
                if self.search.is_none() {
                    self.navigation.set_page(self.pager.page);
                }
                self.navigation_unsaved |= old_navigation != self.navigation;
            }
            if self.search.is_none() && (self.pager.page != page || old_folder != place(&self.navigation)) {
                self.refresh_grid(cx, old_grid);
                grid_flashed = true;
            }
            log::info!(
                "startup stage: snapshot application books={} elapsed_us={}",
                self.index.books.len(),
                started.elapsed().as_micros()
            );
        }
        if let Some(before) = before_visible {
            if !refreshed {
                self.refresh(cx.theme);
                refreshed = true;
            }
            if !grid_flashed && self.visible_book_ids() != before {
                self.refresh_grid(cx, old_grid);
            }
        } else if opened_changed && !refreshed && self.browsing_ready {
            self.prioritize();
        }
        refreshed
    }
    /// The search scope of `folder`: its path's subtree, plus the store
    /// folder's books when the tree hangs the store folder from it (the
    /// folder's counts include them, but they are not beneath it on disk).
    pub(super) fn collection_scope(&self, folder: PathBuf) -> Scope {
        let store_books = self.collections.store_books_under(&folder, &self.index);
        Scope::Collection { folder, store_books }
    }
    /// A check finished, or the Updates page was left or skipped a version:
    /// Home's news follows, once no finger or overlay is on it (see
    /// `apply_pending`).
    fn apply_update_status(&mut self, cx: &mut EventCx) {
        if self.updates.revision() == self.update_revision {
            return;
        }
        let status = self.updates.status();
        self.update_revision = status.revision;
        let update = News::update_of(&status);
        if update != self.news.update {
            self.news.update = update;
            if self.is_home() {
                self.refresh(cx.theme);
            }
            cx.redraw();
        }
    }
    /// Reload status changes from Store without accepting older cached paths.
    pub(super) fn reload_home(&mut self) {
        // A summary the worker left (while another screen was on top, or
        // before a book opened) is in `home.json` already and may predate
        // writes since: it would replace what's read here. Keep its revision.
        if let Some((_, revision)) = self.library.take_home() {
            self.worker_home_revision = revision;
            self.prune_changes();
        }
        self.pending_home = self.store.home_summary().map(|mut summary| {
            if self.browsing_ready {
                summary.books.retain_mut(|e| {
                    if let Some(book) = self.index.books.iter().find(|b| b.id == e.book.id && b.available) {
                        e.book.path = book.path.clone();
                        true
                    } else {
                        false
                    }
                });
                summary.set_library_counts(self.collections.top_level_counts(&self.roots));
            }
            summary
        });
        // Browsing patched paths from the index, which has every edit. Before
        // browsing, the saved summary may predate a Home deletion: replay the
        // ones the worker's summaries don't have. A removal's count isn't
        // idempotent, so one the worker saved must not be replayed again.
        self.pending_home_revision =
            if self.browsing_ready { self.changes.last().map_or(0, |(r, _)| *r) } else { self.worker_home_revision };
    }
    pub(super) fn prune_changes(&mut self) {
        let acknowledged = self.index_revision.min(self.worker_home_revision);
        self.changes.retain(|(r, _)| *r > acknowledged);
    }
}

/// Home or Library and any open book after the display turned (or the
/// interface font changed, `kept` holding the open book's reader), with the
/// settings screens (and setup) on top as they were.
pub fn relayout_stack(
    state: &RelayoutState,
    t: &Theme,
    screen: Rect,
    worker: Rc<Worker>,
    store: Store,
    net: std::sync::Arc<crate::screens::top_drawer::DrawerWorker>,
    kept: Option<KeptReader>,
) -> Vec<Box<dyn Screen>> {
    let waker = worker.waker();
    let books = Books::with_store(t, screen, worker, store.clone());
    relayout_stack_from(books, state, t, store, waker, net, kept)
}
/// [`relayout_stack`] with `Books` made by the caller (tests stub its library worker).
pub(super) fn relayout_stack_from(
    mut books: Books,
    state: &RelayoutState,
    t: &Theme,
    store: Store,
    waker: crate::platform::Waker,
    net: std::sync::Arc<crate::screens::top_drawer::DrawerWorker>,
    kept: Option<KeptReader>,
) -> Vec<Box<dyn Screen>> {
    let screen = books.screen;
    let library = books.library_snapshot();
    books.reopen_after_relayout(state, t, kept);
    let book = books.book_thread();
    // The KOReader import leaves out the book open under Settings.
    let open = books.open_book_id().map(str::to_owned);
    let mut screens: Vec<Box<dyn Screen>> = vec![Box::new(books)];
    if let Some(stats) = &state.in_stats {
        screens.push(Box::new(crate::screens::stats::StatsScreen::resume(
            t,
            screen,
            store.clone(),
            waker.clone(),
            stats,
        )));
    }
    let env = crate::screens::settings::Env {
        store: store.clone(),
        waker: waker.clone(),
        net,
        open_book: open.clone(),
        library,
        book,
    };
    let settings = match &state.setup {
        Some(setup) => &state.settings[..setup.under.min(state.settings.len())],
        None => &state.settings,
    };
    screens.extend(crate::screens::settings::rebuild(settings, t, screen, &env));
    if let Some(setup) = &state.setup {
        let setup = crate::screens::setup::SetupScreen::resume(t, screen, store, waker, setup);
        screens.push(Box::new(setup.with_open_book(open)));
    }
    screens
}
