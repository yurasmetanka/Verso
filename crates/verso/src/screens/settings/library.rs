//! The Library tab, its panels Covers and Home, and the Library folders screen,
//! the one settings page that pages, since it's a list rather than settings.
//! Home also has the daily goal, as Reading Stats' own panel sets it, and Reset
//! stats, which asks, then resets every book's on a thread. `Books` picks the
//! changes up when Settings closes.
use std::borrow::Cow;

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::platform::Waker;
use crate::screens::books::ConfirmDelete;
use crate::screens::folder_choice::{FolderChoice, chosen_folders};
use crate::screens::folders::FolderPicker;
use crate::screens::stats::{GoalControl, GoalPick, reset_ended, save_goal, start_reset};
use crate::screens::{Action, EventCx, RelayoutState, Screen};
use crate::store::{FolderPreview, GoalKind, ProgressStyle, Settings, Store};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK2, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{Button, ButtonKind, TopBar};

use super::layout::CONTROL_MM;
use super::model::{Page, Row, RowEvent, RowId, Section};
use super::{Env, PageId, SettingsScreen, listed, save};

fn folders_note(l10n: L10n) -> String {
    let dev = crate::platform::device_name();
    l10n.fmt("library-folders-note", &[("device", dev.into())])
}

/// The DRM-protected store books the library hides, from the index the worker
/// last published: read without touching the disk, and 0 while no worker runs
/// (nothing has been scanned yet).
fn hidden_store_books(store: &Store) -> usize {
    store.running_library_worker().map_or(0, |worker| worker.hidden_store_books())
}

/// What covers show: "Stacks, series numbers".
pub(super) fn covers_summary(s: &Settings, l10n: L10n) -> String {
    let previews = match s.folder_preview {
        FolderPreview::Covers | FolderPreview::Stack => "covers-value-stacks",
        FolderPreview::Latest => "covers-value-latest",
        FolderPreview::Icon => "covers-value-icons",
    };
    listed([
        Some(l10n.t(previews).into_owned()),
        s.series_badges.then(|| l10n.t("library-covers-series").into_owned()),
        s.format_tags.then(|| l10n.t("library-covers-formats").into_owned()),
    ])
}

/// "Recent books, stats", one of them, or "Current book only".
pub(super) fn home_summary(s: &Settings, l10n: L10n) -> String {
    let shown = listed([
        s.home_recent_books.then(|| l10n.t("home-recent-books-summary").into_owned()),
        s.home_reading_stats.then(|| l10n.t("home-value-stats").into_owned()),
    ]);
    if shown.is_empty() { l10n.t("home-current-only").into_owned() } else { shown }
}

pub(super) struct LibraryPage {
    env: Env,
    /// The hidden store-book count the page last drew; a new one redraws the
    /// note. The rows read the worker's current count.
    hidden_store_books: usize,
}

impl LibraryPage {
    pub(super) fn new(env: Env) -> Self {
        let hidden_store_books = hidden_store_books(&env.store);
        Self { env, hidden_store_books }
    }

    /// The device store's folder exists only on devices with a store; the switch
    /// lists its books in the library. The Kindle's own (`library::amazon`) has
    /// a switch of its own.
    fn store_row(&self) -> Option<Row> {
        let store = &self.env.store;
        let (s, l10n) = (store.settings(), store.l10n());
        if crate::library::amazon::is_store() {
            return Some(
                Row::switch("amazon_books", l10n.t("library-amazon-books"), s.amazon_books)
                    .keywords(l10n.keywords("library-kw-amazon-books"))
                    .note(l10n.t("library-amazon-books-line")),
            );
        }
        crate::platform::storage::store_books()?;
        let row = Row::switch("store_books", l10n.t("library-store-books"), s.show_store_books)
            .keywords(l10n.keywords("library-kw-store-books"));
        Some(match hidden_store_books(store) {
            0 => row,
            hidden => row.note(l10n.count("library-store-books-note", hidden)),
        })
    }
}

impl Page for LibraryPage {
    fn id(&self) -> PageId {
        PageId::Library
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let l10n = store.l10n();
        let looks = [
            PageId::LibraryFolders.link("folders", store),
            PageId::Covers.link("covers", store),
            PageId::Home.link("home", store),
        ];
        let text_files = PageId::TextFiles.link("text_files", store);
        vec![
            Section::new(looks.into_iter().chain(self.store_row()).chain([text_files]).collect()),
            Section::labelled(
                l10n.t("library-add-books"),
                vec![
                    PageId::Transfer.link("transfer", store),
                    PageId::Calibre.link("calibre", store),
                    PageId::Catalogs.link("catalogs", store),
                ],
            ),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.env.store;
        match (id, event) {
            ("store_books", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-store-books", |s| s.show_store_books = on);
            }
            ("amazon_books", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-amazon-books", |s| s.amazon_books = on);
            }
            _ => {}
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let hidden = hidden_store_books(&self.env.store);
        if hidden != self.hidden_store_books {
            self.hidden_store_books = hidden;
            cx.redraw();
        }
    }
}

/// What Home shows besides the current book, the daily goal, and resetting the
/// reading stats.
pub(super) struct HomePage {
    env: Env,
    goal: GoalControl,
    /// The goal's kind and value show under its tile.
    goal_open: bool,
    /// "Reset all reading stats?"
    confirm_reset: Option<ConfirmDelete<()>>,
    /// The reset running on its thread.
    resetting: Option<std::sync::mpsc::Receiver<anyhow::Result<()>>>,
}

impl HomePage {
    pub(super) fn new(env: Env) -> Self {
        let goal = GoalControl::new(&env.store.settings());
        Self { env, goal, goal_open: false, confirm_reset: None, resetting: None }
    }

    fn save_goal(&mut self, pick: GoalPick, cx: &mut EventCx) {
        save_goal(&mut self.goal, pick, &self.env.store, cx);
        cx.redraw();
    }
}

impl Page for HomePage {
    fn id(&self) -> PageId {
        PageId::Home
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.env.store.settings();
        let l10n = self.env.store.l10n();
        let goal = self.goal.label(l10n);
        let mut rows = vec![
            Row::switch("home_recent_books", l10n.t("home-recent-books"), s.home_recent_books)
                .keywords(l10n.keywords("home-kw-recent")),
            Row::switch("home_reading_stats", l10n.t("home-today"), s.home_reading_stats)
                .search(l10n.t("home-today-search"))
                .keywords(l10n.keywords("home-kw-stats")),
            Row::button(
                "daily_goal",
                l10n.fmt("home-goal-tile", &[("goal", goal.as_str().into())]),
                ButtonKind::Secondary,
            )
            .icon(Icon::Flame)
            .search(l10n.t("stats-daily-goal-label"))
            .keywords(l10n.keywords("home-kw-goal")),
        ];
        if self.goal_open {
            let kinds = GoalControl::KINDS.map(|kind| match kind {
                GoalKind::Time => l10n.t("stats-goal-kind-time"),
                GoalKind::Pages => l10n.t("stats-goal-kind-pages"),
            });
            let ends = (self.goal.steps.can_less, self.goal.steps.can_more);
            rows.extend([
                Row::choice("goal_kind", "", kinds, GoalControl::KINDS.iter().position(|&kind| kind == self.goal.kind)),
                Row::stepper("goal", "", goal, ends),
            ]);
        }
        rows.push(
            Row::button("reset_stats", l10n.t("home-reset-stats"), ButtonKind::Secondary)
                .icon(Icon::Trash)
                .enabled(self.resetting.is_none())
                .search(l10n.t("library-reset-stats"))
                .keywords(l10n.keywords("library-kw-reset-stats")),
        );
        vec![Section::new(rows)]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.env.store;
        match (id, event) {
            ("home_recent_books", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-home", |s| s.home_recent_books = on);
            }
            ("home_reading_stats", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-home", |s| s.home_reading_stats = on);
            }
            ("daily_goal", RowEvent::Tap) => self.goal_open = !self.goal_open,
            ("goal_kind", RowEvent::Choose(i)) => {
                if let Some(pick) = self.goal.choose(GoalControl::KINDS[i]) {
                    self.save_goal(pick, cx);
                }
            }
            ("goal", RowEvent::Step(step)) => self.goal.step(step),
            ("goal", RowEvent::Release) if self.goal.is_unsaved() => self.save_goal(GoalPick::Value, cx),
            ("reset_stats", RowEvent::Tap) if self.resetting.is_none() => {
                self.confirm_reset = Some(ConfirmDelete::with_action(
                    cx.theme,
                    cx.screen,
                    (),
                    cx.l10n.t("library-reset-stats-title"),
                    cx.l10n.t("library-reset-stats-message").into_owned(),
                    cx.l10n.t("stats-reset"),
                    Icon::Trash,
                    cx.l10n,
                ));
            }
            _ => {}
        }
        Action::None
    }

    fn on_sleep(&mut self) {
        if let Err(e) = self.goal.save_held(&self.env.store) {
            log::error!("saving the daily reading goal: {e:#}");
        }
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        match cx {
            Some(cx) if self.goal.is_unsaved() => {
                self.save_goal(GoalPick::Value, cx);
                Ok(())
            }
            Some(_) => Ok(()),
            None => self.goal.save_held(&self.env.store),
        }
    }

    fn can_auto_turn(&self) -> bool {
        !self.goal.is_unsaved()
    }

    fn has_overlay(&self) -> bool {
        self.confirm_reset.is_some()
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        if let Some(confirm) = &self.confirm_reset {
            confirm.draw(cx);
        }
    }

    fn overlay_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        if let Some(confirm) = &mut self.confirm_reset {
            match confirm.on_gesture(g) {
                Some(true) => {
                    self.confirm_reset = None;
                    self.resetting = start_reset(&self.env.store, None, &self.env.waker);
                }
                Some(false) => self.confirm_reset = None,
                None => {}
            }
            cx.redraw();
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        if reset_ended(&mut self.resetting, cx) {
            cx.redraw();
        }
    }

    fn busy(&self) -> bool {
        self.resetting.is_some()
    }
}

const PROGRESS_STYLES: [ProgressStyle; 2] = [ProgressStyle::Solid, ProgressStyle::Dotted];

/// Folder previews, what covers show, and the bars under them.
pub(super) struct CoversPage {
    store: Store,
}

impl CoversPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for CoversPage {
    fn id(&self) -> PageId {
        PageId::Covers
    }

    fn panel_title(&self, _l10n: L10n) -> Option<Cow<'static, str>> {
        None
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.store.settings();
        let l10n = self.store.l10n();
        let preview = |preview| match preview {
            FolderPreview::Latest => l10n.t("covers-last-read"),
            FolderPreview::Icon => l10n.t("library-preview-icon"),
            _ => l10n.t("library-preview-stack"),
        };
        // `Stack`, `Icon`, then `Latest` in a line of its own. The grid of
        // covers isn't offered now (`FolderPreview::OFFERED`).
        let bar = PROGRESS_STYLES.iter().position(|&p| p == s.library_progress_style);
        vec![
            Section::labelled(
                l10n.t("covers-folders"),
                vec![
                    Row::choice(
                        "previews",
                        "",
                        PREVIEWS.map(preview),
                        PREVIEWS.iter().position(|&p| p == s.folder_preview),
                    )
                    .columns(2)
                    .last_fills()
                    .search(l10n.t("covers-folder-previews"))
                    .keywords(l10n.keywords("covers-kw-previews")),
                ],
            ),
            Section::labelled(
                l10n.t("covers-on"),
                vec![
                    Row::switch("series", l10n.t("browse-series"), s.series_badges)
                        .half()
                        .search(l10n.t("covers-series-badges"))
                        .keywords(l10n.keywords("covers-kw-series")),
                    Row::switch("formats", l10n.t("covers-format"), s.format_tags)
                        .half()
                        .search(l10n.t("covers-format-tags"))
                        .keywords(l10n.keywords("covers-kw-formats")),
                    Row::switch("stretch_covers", l10n.t("covers-stretch-tile"), s.stretch_covers)
                        .search(l10n.t("covers-stretch"))
                        .keywords(l10n.keywords("covers-kw-stretch")),
                ],
            ),
            Section::labelled(
                l10n.t("covers-progress"),
                vec![
                    Row::choice("progress_style", "", [l10n.t("covers-bar-line"), l10n.t("covers-bar-dots")], bar)
                        .search(l10n.t("progress-style-search"))
                        .keywords(l10n.keywords("progress-kw-style")),
                    Row::switch("progress_length", l10n.t("covers-bar-longer"), s.library_progress_by_length)
                        .search(l10n.t("progress-length"))
                        .keywords(l10n.keywords("progress-kw-length")),
                ],
            ),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.store;
        match (id, event) {
            ("previews", RowEvent::Choose(i)) => {
                save(store, cx, "settings-what-folder-previews", |s| s.folder_preview = PREVIEWS[i]);
            }
            ("stretch_covers", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-stretch-covers", |s| s.stretch_covers = on);
            }
            ("series", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-series-numbers", |s| s.series_badges = on);
            }
            ("formats", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-format-tags", |s| s.format_tags = on);
            }
            ("progress_style", RowEvent::Choose(i)) => {
                save(store, cx, "settings-what-progress-bars", |s| s.library_progress_style = PROGRESS_STYLES[i]);
            }
            ("progress_length", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-progress-bars", |s| s.library_progress_by_length = on);
            }
            _ => {}
        }
        Action::None
    }
}

/// The folder previews, in the panel's order.
const PREVIEWS: [FolderPreview; 3] = [FolderPreview::Stack, FolderPreview::Icon, FolderPreview::Latest];

/// The folders as switches with their
/// book counts, and the folders found with books to switch on
/// ([`FolderChoice`]), a page at a time; then Add folder and the note.
pub(super) struct FoldersScreen {
    top: TopBar,
    store: Store,
    content: Rect,
    choice: FolderChoice,
    add: Button,
    /// `Store::settings_saves` when the folders were read.
    settings_seen: u64,
}

impl FoldersScreen {
    pub(super) fn new(t: &Theme, screen: Rect, store: Store, waker: Waker) -> Self {
        let l10n = store.l10n();
        let mut top = TopBar::new(PageId::LibraryFolders.title(l10n), true);
        top.show_battery = true;
        top.place(screen, t);
        let content = screen.split_top(t.top_bar).1.inset(t.margin);
        let pager = Rect::new(content.x, content.bottom() - t.mm(11.0), content.w, t.mm(11.0));
        // Add folder and the note go under the rows.
        let below = t.mm(3.0) + t.mm(CONTROL_MM) + t.mm(2.0) + t.mm(14.0);
        let rows = Rect::new(content.x, content.y, content.w, pager.y - below - content.y);
        let mut choice = FolderChoice::new(t, store.clone(), waker, false, l10n);
        choice.place(rows, pager, 0, t);
        Self {
            top,
            settings_seen: store.settings_saves(),
            store,
            content,
            choice,
            add: Button::new(l10n.t("folders-add"), ButtonKind::Secondary).with_icon(Icon::Folder),
        }
    }
}

impl Screen for FoldersScreen {
    fn name(&self) -> &'static str {
        PageId::LibraryFolders.log_name()
    }

    fn relayout_state(&self, state: &mut RelayoutState) {
        state.settings.push(SettingsScreen::Page(PageId::LibraryFolders));
    }

    fn can_auto_turn(&self) -> bool {
        true
    }

    /// The folder picker may have added one: count again.
    fn on_return(&mut self, cx: &mut EventCx) {
        self.settings_seen = self.store.settings_saves();
        self.choice.reload(cx.theme);
        cx.redraw();
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.top.draw(cx);
        self.choice.draw(cx);
        let c = self.content;
        let y = self.choice.bottom(t) + t.mm(3.0);
        self.add.place(Rect::new(c.x, y, c.w, t.mm(CONTROL_MM)), t);
        self.add.enabled = !Store::library_folders_overridden();
        self.add.draw(cx);
        let y = self.add.rect().bottom() + t.mm(2.0);
        cx.paragraph(&folders_note(cx.l10n), t.small.gray(INK2), Rect::new(c.x, y, c.w, t.mm(14.0)), HAlign::Left);
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let before = self.visual_state();
        let action = self.gesture(g, cx);
        if !matches!(g, Gesture::Move(_)) || !matches!(action, Action::None) || self.visual_state() != before {
            cx.redraw();
        }
        action
    }

    fn on_key(&mut self, key: crate::platform::KeyAction, cx: &mut EventCx) -> Action {
        if self.choice.on_key(key) {
            cx.redraw();
        }
        Action::None
    }

    /// Follows the walk, and folders changed elsewhere (not the switches'
    /// own saves).
    fn on_background(&mut self, cx: &mut EventCx) {
        if self.choice.on_background(cx) {
            cx.redraw();
        }
        if self.store.settings_saves() != self.settings_seen {
            self.settings_seen = self.store.settings_saves();
            if chosen_folders(&self.store) != self.choice.folders() {
                self.choice.reload(cx.theme);
                cx.redraw();
            }
        }
    }

    fn busy(&self) -> bool {
        self.choice.busy()
    }
}

impl FoldersScreen {
    /// What shows pressed: the back arrow, the folder switches and pager,
    /// and Add folder.
    #[allow(clippy::type_complexity)]
    fn visual_state(&self) -> (bool, ((usize, Option<usize>, bool), (usize, usize, bool, bool)), bool) {
        (self.top.is_pressed(), self.choice.visual_state(), self.add.is_pressed())
    }

    fn gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        if self.top.on_gesture(&g) {
            return Action::Pop;
        }
        if self.choice.on_gesture(&g, cx) {
            return Action::None;
        }
        if self.add.on_gesture(&g) {
            let folders = self.choice.folders().to_vec();
            return Action::Push(Box::new(FolderPicker::new(
                cx.theme,
                cx.screen,
                self.store.clone(),
                folders,
                cx.l10n,
            )));
        }
        Action::None
    }
}

#[cfg(test)]
mod tests {
    use super::super::screen::SettingsPage;
    use super::super::screen::tests::{draw, env, settle, tap};
    use super::*;
    use crate::library::worker::Worker;
    use crate::ui::theme::PAPER;
    use std::path::PathBuf;

    fn folders(store: &Store, names: &[&str]) {
        store.update_settings(|s| s.library_folders = Some(names.iter().map(PathBuf::from).collect())).unwrap();
    }

    /// The row says how many folders there are. On their screen each is a switch and the last one stays on, Add folder opens
    /// the picker, and many folders page above the bottom margin.
    #[test]
    fn folders_are_linked_switched_and_added() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        folders(&store, &["/a", "/b"]);
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
        assert_eq!(PageId::LibraryFolders.summary(&store), "2");
        let open = |store: &Store, t: &Theme, screen| {
            let mut s = FoldersScreen::new(t, screen, store.clone(), Waker::new(|| {}));
            settle(&mut s, t, screen);
            s
        };
        let mut s = open(&store, &t, screen);
        draw(&mut s, &t, screen);
        let first = s.choice.row_rect(0);
        tap(&mut s, &t, screen, first);
        assert_eq!(store.library_folders(), [PathBuf::from("/b")]);
        draw(&mut s, &t, screen);
        let second = s.choice.row_rect(1);
        let (_, toast) = tap(&mut s, &t, screen, second);
        assert_eq!(toast.as_deref(), Some("Keep at least one folder"));
        assert_eq!(store.library_folders(), [PathBuf::from("/b")]);
        let add = s.add.rect();
        let (Action::Push(picker), _) = tap(&mut s, &t, screen, add) else { panic!("Add folder opens the picker") };
        assert_eq!(picker.name(), "FolderPicker");

        let many: Vec<String> = (0..12).map(|i| format!("/folder-{i}")).collect();
        folders(&store, &many.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(PageId::LibraryFolders.summary(&store), "12");
        for (w, h, dpi) in crate::ui::fit::SCREENS {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            let mut s = open(&store, &t, screen);
            let canvas = draw(&mut s, &t, screen);
            let margin = &canvas.gray_data()[(s.content.bottom() * w) as usize..];
            assert!(margin.iter().all(|&g| g == PAPER), "{w}x{h}: the folders reach the bottom margin");
            let pager = s.choice.pager();
            assert!(pager.pages > 1 && s.add.rect().bottom() < pager.rect().y, "{w}x{h}");
        }
    }

    /// The Store books switch: shown only where a store folder is configured,
    /// with a note counting the DRM-protected store books the worker hides.
    #[test]
    fn store_books_switch_shows_the_hidden_count() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
        // No store folder (a Kindle, or desktop without one): no row.
        let mut page = SettingsPage::new(&t, screen, store.clone(), LibraryPage::new(env(&store)));
        draw(&mut page, &t, screen);
        assert!(!page.row_ids().contains(&"store_books"));
        // A store folder: the switch follows the setting, and the note counts
        // what the worker hides.
        let kepub = dir.path().join("kepub");
        std::fs::create_dir_all(&kepub).unwrap();
        let _kobo = crate::platform::storage::override_store_books(&kepub);
        let worker = Worker::stub();
        worker.post_hidden_store_books(2);
        store.install_library_worker(&worker);
        let note = |page: &SettingsPage<LibraryPage>| {
            page.page
                .sections()
                .into_iter()
                .flat_map(|section| section.rows)
                .find(|row| row.id == "store_books")
                .and_then(|row| row.note)
        };
        let mut page = SettingsPage::new(&t, screen, store.clone(), LibraryPage::new(env(&store)));
        draw(&mut page, &t, screen);
        assert!(page.row_ids().contains(&"store_books"));
        assert_eq!(note(&page).as_deref(), Some("2 DRM-protected books are hidden."));
        // Toggling off saves the setting.
        let switch = page.control("store_books");
        tap(&mut page, &t, screen, switch);
        assert!(!store.settings().show_store_books);
        // Nothing hidden: the note goes, the switch stays.
        worker.post_hidden_store_books(0);
        draw(&mut page, &t, screen);
        assert!(page.row_ids().contains(&"store_books"));
        assert_eq!(note(&page), None);
    }

    /// The Kindle has a switch for Amazon's books in its place, on at first.
    #[test]
    fn amazon_books_switch_starts_on() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
        let _kindle = crate::platform::storage::override_store_books(crate::library::amazon::FOLDER);
        let mut page = SettingsPage::new(&t, screen, store.clone(), LibraryPage::new(env(&store)));
        draw(&mut page, &t, screen);
        assert!(!page.row_ids().contains(&"store_books") && store.settings().store_books_shown());
        let switch = page.control("amazon_books");
        tap(&mut page, &t, screen, switch);
        assert!(!store.settings().amazon_books && !store.settings().store_books_shown());
    }
}
