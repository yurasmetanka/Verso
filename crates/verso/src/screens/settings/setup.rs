//! First-time setup: up to five pages over Home on the first launch (Welcome,
//! Turning pages, Your books, From your other readers, Ready), and again from
//! Settings → General → Help. The bottom bar has Back, "2 of 5", Skip setup and
//! Next, which is under the thumb (`bar`). A swipe to the side goes to the page
//! before or after too, but never ends setup. Every choice is saved the moment it
//! is made, through the same settings as Settings; only Skip and Start set
//! `Settings::setup_done`, so closing midway shows setup again from Welcome
//! with the choices in place.
//!
//! The pages are lists of rows as in Settings with blocks of their own between
//! them (`pages`, `pictures`). What doesn't fit, in a long language or on a low
//! screen, first gets less air and smaller pictures, down to half; then the
//! page has parts, and page buttons at its top.
//!
//! Your books is a [`FolderChoice`] that ticks the folders it finds with books
//! on a first setup (the walk starts when setup opens). From your other
//! readers shows only where KOReader is installed or this is a Kindle, decided
//! when setup opens, so the page count stays (`readers`).

mod bar;
mod pages;
mod pictures;
mod readers;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(in crate::screens) use tests::fills;

use std::sync::Arc;
use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::TextRenderer;
use crate::i18n::L10n;
use crate::koreader::bulk::Origin;
use crate::platform::{DeviceModel, KeyAction, Waker};
use crate::reader::Zone;
use crate::screens::folder_choice::FolderChoice;
use crate::screens::koreader_import::{ImportPanel, Outcome};
use crate::screens::top_drawer::{DeviceNet, DrawerWorker};
use crate::screens::{Action, EventCx, RelayoutState, Screen, nav, untested};
use crate::store::{Settings, Store};
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::Theme;
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::page_header::HeaderEvent;
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::{PageHeader, StatusBar};

use super::add_folder::AddTo;
use super::general::LanguagePage;
use super::library_folders::switch_folder;
use super::panel::{PanelEvent, PanelView};
use super::rows::{Columns, ListEvent, RowItem, RowList, items};
use super::{Env, PageId, SettingsScreen, save};
use bar::{Bar, Go};
use pages::{Column, Shown, Target};
pub use readers::Imports;
use readers::{Brought, Readers};

/// Between the two columns of a screen on its side.
const COLUMNS_MM: f32 = 4.1;
/// How much of their height the blocks give up, step by step, before a page
/// has parts.
const SCALES: [f32; 11] = [1.0, 0.95, 0.9, 0.85, 0.8, 0.75, 0.7, 0.65, 0.6, 0.55, 0.5];

/// True until setup was finished or skipped once.
pub fn due(settings: &Settings) -> bool {
    !settings.setup_done
}

/// Whether Welcome should show the untested-model line (replacing the
/// startup notice): the model counts as seen once setup shows it.
pub fn take_untested(store: &Store, model: &DeviceModel) -> bool {
    if !untested::due(&store.settings(), model) {
        return false;
    }
    if let Err(e) = untested::mark_seen(store, &model.key) {
        log::warn!("couldn't remember the untested-model notice: {e:#}");
    }
    true
}

/// Where setup was before the display turned.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SetupResume {
    pub page: usize,
    /// The untested-model line on Welcome.
    pub untested: bool,
    pub imports: Imports,
    pub brought: Brought,
    /// How many screens of Settings are under it. Those over it, opened from
    /// a page of setup or from the Top Drawer, don't come back.
    pub under: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Welcome,
    Turning,
    Books,
    Readers,
    Ready,
}

impl Page {
    /// None where the page's first words are its title.
    fn title(self) -> Option<&'static str> {
        match self {
            Page::Welcome => None,
            Page::Turning => Some("setup-page-turning"),
            Page::Books => Some("setup-page-books"),
            Page::Readers => Some("setup-page-readers"),
            Page::Ready => Some("setup-page-ready"),
        }
    }

    /// From the top of the screen to its first words, or its first row.
    fn top_mm(self) -> f32 {
        match self {
            Page::Welcome => 9.31,
            Page::Turning | Page::Books => 12.7,
            Page::Readers => 13.89,
            Page::Ready => 11.85,
        }
    }
}

/// What stands over the page.
enum Over {
    Language(PanelView),
    Import(Origin, Box<ImportPanel>),
}

/// What the page shows besides its own state.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    settings: u64,
    catalogs: u64,
    font: u32,
    light: bool,
}

pub struct SetupScreen {
    store: Store,
    waker: Waker,
    l10n: L10n,
    screen: Rect,
    pages: Vec<Page>,
    page: usize,
    untested: bool,
    status: StatusBar,
    clock_due: Option<Instant>,
    header: PageHeader,
    bar: Bar,
    folders: FolderChoice,
    readers: Readers,
    /// What a tap on the field did, until the choice changes.
    tried: Option<Zone>,
    over: Option<Over>,
    // The page shown, a column for each list, as it was laid out last.
    columns: Vec<Column>,
    lists: Vec<RowList>,
    scale: f32,
    targets: Vec<(Target, Rect)>,
    held: Option<Target>,
    press: Press,
    key: Option<Key>,
    /// The page may have changed since then.
    stale: bool,
    /// Another page shows since the app last asked.
    page_changed: bool,
}

impl SetupScreen {
    pub fn new(t: &Theme, screen: Rect, store: Store, waker: Waker, untested: bool) -> Self {
        Self::build(
            t,
            screen,
            store,
            waker,
            &SetupResume { untested, imports: Imports::on_this_device(), ..SetupResume::default() },
        )
    }

    /// Setup rebuilt after the display turned, on the page it showed.
    pub fn resume(t: &Theme, screen: Rect, store: Store, waker: Waker, state: &SetupResume) -> Self {
        Self::build(t, screen, store, waker, state)
    }

    /// The book open in the reader underneath, which the imports leave out.
    pub fn with_open_book(mut self, open: Option<String>) -> Self {
        self.readers.leave_out(open);
        self.sync_readers();
        self
    }

    fn build(t: &Theme, screen: Rect, store: Store, waker: Waker, state: &SetupResume) -> Self {
        let l10n = store.l10n();
        let mut pages = vec![Page::Welcome, Page::Turning, Page::Books];
        pages.extend(state.imports.any().then_some(Page::Readers));
        pages.push(Page::Ready);
        let mut this = Self {
            page: 0,
            untested: state.untested,
            status: StatusBar::default(),
            clock_due: None,
            header: PageHeader::new("").without_jump(),
            bar: Bar::default(),
            folders: FolderChoice::new(store.clone(), waker.clone(), true, l10n),
            readers: Readers::new(state.imports, state.brought.clone(), store.clone(), waker.clone()),
            tried: None,
            over: None,
            columns: Vec::new(),
            lists: Vec::new(),
            scale: 1.0,
            targets: Vec::new(),
            held: None,
            press: Press::default(),
            key: None,
            stale: true,
            page_changed: false,
            store,
            waker,
            l10n,
            screen,
            pages,
        };
        this.status.place(screen, t);
        this.go(state.page, t);
        this
    }

    fn current(&self) -> Page {
        self.pages[self.page]
    }

    fn wide(&self) -> bool {
        self.screen.w > self.screen.h
    }

    fn go(&mut self, page: usize, t: &Theme) {
        self.page = page.min(self.pages.len() - 1);
        self.header.title = self.current().title().map_or_else(String::new, |title| self.l10n.t(title).into_owned());
        self.header.page = 0;
        self.tried = None;
        self.page_changed = true;
        self.lists.clear();
        self.let_go();
        self.place_bar(t);
        self.sync_readers();
    }

    /// The bar for the page, and for the hand that holds the device now.
    fn place_bar(&mut self, t: &Theme) {
        let hand = self.store.settings().hand();
        self.bar = Bar::new((self.page, self.pages.len()), hand, self.screen, t, self.l10n);
        self.bar.set_off(self.importing());
        self.stale = true;
    }

    /// Forgets the touch under way.
    fn let_go(&mut self) {
        (self.held, self.press) = Default::default();
        self.bar.let_go();
        self.lists.iter_mut().for_each(RowList::let_go);
        self.stale = true;
    }

    fn importing(&self) -> bool {
        matches!(&self.over, Some(Over::Import(_, panel)) if panel.importing())
    }

    fn sync_readers(&mut self) {
        if !matches!(self.over, Some(Over::Import(..))) {
            self.readers.sync(self.current() == Page::Readers);
        }
    }

    /// Skip setup or Start: setup is done.
    fn finish(&mut self, cx: &mut EventCx) -> Action {
        self.folders.save(cx);
        if !self.store.settings().setup_done {
            save(&self.store, cx, "settings-what-settings", |s| s.setup_done = true);
        }
        Action::Pop
    }

    /// The page between the bars, where a panel stands.
    fn between(&self) -> Rect {
        let top = self.status.rect().bottom();
        Rect { y: top, h: self.bar.rect().y - top, ..self.screen }
    }

    fn shown(&self) -> Shown<'_> {
        Shown { store: &self.store, scale: self.scale, held: self.held, tried: self.tried }
    }

    // ---- What shows ----

    /// Builds the page again when it may have changed, and finds how much air
    /// it can have.
    fn lay_out(&mut self, text: &mut TextRenderer, t: &Theme) {
        let key = Key {
            settings: self.store.settings_saves(),
            catalogs: self.store.catalog_saves(),
            font: text.ui_font_changes(),
            light: self.store.has_light(),
        };
        if self.key != Some(key) {
            if self.key.is_some_and(|old| old.font != key.font) {
                self.lists.clear();
            }
            self.key = Some(key);
            self.stale = true;
            // Chosen in Settings, over setup.
            if !self.bar.is_for(self.store.settings().hand()) {
                self.place_bar(t);
            }
        }
        let area = self.between();
        if let Some(Over::Language(panel)) = &mut self.over
            && (panel.stale || self.stale)
        {
            let side = Side::of_hand(self.store.settings().hand());
            panel.lay_out(side, area, text, t, self.l10n);
        }
        if !std::mem::take(&mut self.stale) {
            return;
        }
        self.columns = self.content(t);
        self.lists.resize_with(self.columns.len(), RowList::default);
        for (list, column) in self.lists.iter_mut().zip(&self.columns) {
            list.set(items(PageId::Help, &column.sections));
        }
        let own_top = self.screen.y + t.mm(self.current().top_mm());
        let fits = SCALES.into_iter().find(|&scale| self.place_lists(own_top, scale, text, t) == 1);
        let parts = fits.map_or_else(|| self.place_lists(self.screen.y + t.sizes.content_y, 1.0, text, t), |_| 1);
        self.header.pages = parts;
        self.header.place(self.screen, t);
        self.header.page = self.header.page.min(parts - 1);
        self.find_targets(text, t);
    }

    /// Lays the lists out from `top`. How many parts the longest takes.
    fn place_lists(&mut self, top: i32, scale: f32, text: &mut TextRenderer, t: &Theme) -> usize {
        self.scale = scale;
        let bottom = self.bar.rect().y - t.sizes.gap;
        let row = self.screen.inset_xy(t.sizes.margin_page, 0);
        let area = Rect { y: top, h: bottom - top, ..row };
        let shown = Shown { store: &self.store, scale, held: None, tried: None };
        let places = area.columns(self.lists.len(), t.mm(COLUMNS_MM));
        for ((list, column), place) in self.lists.iter_mut().zip(&self.columns).zip(places) {
            list.place(place, Columns::One);
            list.page = self.header.page;
            list.lay_out(text, t, &|id, w, text| column.named(id).map_or(0, |block| block.height(shown, w, text, t)));
        }
        self.lists.iter().map(RowList::pages).max().unwrap_or(1)
    }

    /// The blocks that show, with their places.
    fn blocks(&self) -> impl Iterator<Item = (&pages::Block, Rect)> {
        let lists = self.lists.iter().zip(&self.columns);
        lists.flat_map(|(list, column)| {
            list.customs().into_iter().filter_map(|(id, rect)| Some((column.named(id)?, rect)))
        })
    }

    fn find_targets(&mut self, text: &mut TextRenderer, t: &Theme) {
        let shown = self.shown();
        self.targets = self.blocks().flat_map(|(block, rect)| block.targets(shown, rect, text, t)).collect();
    }

    /// Another part of the page.
    fn turn(&mut self, part: Option<usize>, cx: &mut EventCx) {
        if part.is_some() {
            self.page_changed = true;
            self.stale = true;
            cx.redraw();
        }
    }

    /// What a touch can change besides what it does.
    fn pressed(&self) -> impl PartialEq + use<> {
        let lists: Vec<_> = self.lists.iter().map(RowList::pressed).collect();
        (self.bar.pressed(), self.header.pressed(), self.held.filter(|_| self.press.is_down()), lists)
    }

    // ---- What a touch does ----

    fn tapped(&mut self, target: Target, g: &Gesture, cx: &mut EventCx) -> Action {
        self.stale = true;
        match target {
            Target::Hand(hand) => {
                save(&self.store, cx, "settings-what-hand", |s| s.set_hand(hand));
                self.place_bar(cx.theme);
            }
            Target::Turn(turn) => {
                let what =
                    if turn == pictures::Turn::Swipes { "settings-what-page-taps" } else { "settings-what-tap-zones" };
                save(&self.store, cx, what, |s| turn.set(s));
                self.tried = None;
            }
            Target::Try => {
                let shown = self.shown();
                let field = self.blocks().find_map(|(block, rect)| block.field(shown, rect, cx.theme));
                self.tried = field.map(|field| field.zone(g.pos(), cx.theme));
            }
            Target::AddFolder => {
                return self.open(&SettingsScreen::AddFolder { to: AddTo::Library, at: None }, cx);
            }
            Target::BringOver(origin) => self.bring_over(origin),
        }
        Action::None
    }

    fn bring_over(&mut self, origin: Origin) {
        if let Some(flow) = self.readers.lend(origin, self.l10n) {
            self.over = Some(Over::Import(origin, Box::new(ImportPanel::of(flow, self.l10n))));
        }
    }

    fn on_row(&mut self, event: ListEvent, cx: &mut EventCx) -> Action {
        let (ListEvent::Tap(row) | ListEvent::Switch(row) | ListEvent::Move(row, _)) = event;
        let RowItem { id: Some(id), switch, .. } = row else { return Action::None };
        self.stale = true;
        let on = switch == Some(false);
        let store = &self.store;
        match id {
            "language" => {
                self.over = Some(Over::Language(PanelView::new(Box::new(LanguagePage::new(store.clone())))));
            }
            "corner" => {
                save(store, cx, "settings-what-corner-tap", |s| s.bookmark_corner = on);
                self.tried = None;
            }
            "amazon" => {
                save(store, cx, "settings-what-amazon", |s| s.amazon_progress = on);
            }
            "amazon_books" => {
                save(store, cx, "settings-what-amazon-books", |s| s.amazon_books = on);
            }
            "updates" => {
                save(store, cx, "settings-what-update-checks", |s| s.check_updates = on);
            }
            "bring-amazon" => self.bring_over(Origin::Amazon),
            "transfer" => return self.open(&PageId::Transfer.into(), cx),
            "catalogs" => return self.open(&PageId::Catalogs.into(), cx),
            _ => {
                switch_folder(&mut self.folders, id, cx);
            }
        }
        Action::None
    }

    /// A page of Settings, with only Back in its bar.
    fn open(&mut self, page: &SettingsScreen, cx: &mut EventCx) -> Action {
        self.folders.save(cx);
        let (store, waker) = (self.store.clone(), self.waker.clone());
        let net = Arc::new(DrawerWorker::new(Arc::new(DeviceNet), store.wifi(), waker.clone()));
        let env = Env { store, waker, net, open_book: None, library: None, book: None };
        Action::Push(super::open_in_setup(page, cx.theme, self.screen, &env))
    }

    /// A touch while something stands over the page is for that.
    fn over_gesture(&mut self, over: Over, g: &Gesture, cx: &mut EventCx) -> Action {
        match over {
            Over::Language(mut panel) => match panel.on_gesture(g, cx) {
                PanelEvent::Close => cx.redraw(),
                // Setup is built again in the language chosen.
                PanelEvent::Did(Action::Language) => return Action::Language,
                event => {
                    if !matches!(event, PanelEvent::None) {
                        cx.redraw();
                    }
                    self.over = Some(Over::Language(panel));
                }
            },
            Over::Import(origin, mut panel) => {
                let (changed, outcome) = panel.on_gesture(g);
                if changed || outcome.is_some() {
                    cx.redraw();
                }
                self.over = Some(Over::Import(origin, panel));
                self.follow_import(outcome);
            }
        }
        Action::None
    }

    /// What came of the import's panel.
    fn follow_import(&mut self, outcome: Option<Outcome>) {
        if let Some(outcome) = outcome
            && let Some(Over::Import(origin, panel)) = self.over.take()
        {
            match outcome {
                Outcome::Close => self.readers.put_back(origin, panel.into_flow()),
                Outcome::Imported(what) => self.readers.brought(origin, what),
            }
            self.sync_readers();
            self.stale = true;
        }
        self.bar.set_off(self.importing());
    }

    fn gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        if let Some(over) = self.over.take() {
            return self.over_gesture(over, &g, cx);
        }
        let t = cx.theme;
        if let Some(go) = self.bar.on_gesture(&g) {
            match go {
                Go::Back => self.go(self.page.saturating_sub(1), t),
                Go::Next if self.page + 1 < self.pages.len() => self.go(self.page + 1, t),
                Go::Skip | Go::Next => return self.finish(cx),
            }
            cx.redraw();
            return Action::None;
        }
        if let Some(HeaderEvent::Changed(part)) = self.header.on_gesture(&g, t) {
            self.turn(Some(part), cx);
            return Action::None;
        }
        if let Gesture::Swipe { dir: dir @ (Direction::Left | Direction::Right), .. } = g {
            let part = self.header.on_swipe(dir);
            // Past the page's parts, the page Back or Next goes to.
            if part.is_none()
                && let Some((by, _)) = g.sideways()
                && let Some(page) = self.page.checked_add_signed(by).filter(|&page| page < self.pages.len())
            {
                self.go(page, t);
                cx.redraw();
                return Action::None;
            }
            self.turn(part, cx);
        }
        if let Gesture::Down(p) = g {
            self.held = self.targets.iter().find(|(_, rect)| rect.contains(p)).map(|(target, _)| *target);
        }
        if let Some(held) = self.held
            && let Some(&(_, rect)) = self.targets.iter().find(|(target, _)| *target == held)
            && matches!(self.press.on_gesture(&g, rect), Some(PressEvent::Tap | PressEvent::LongPressEnd))
        {
            self.held = None;
            cx.redraw();
            return self.tapped(held, &g, cx);
        }
        let event = self.lists.iter_mut().find_map(|list| list.on_gesture(&g, t));
        match event {
            Some(event) => {
                cx.redraw();
                self.on_row(event, cx)
            }
            None => Action::None,
        }
    }
}

impl Screen for SetupScreen {
    fn allows_top_drawer(&self) -> bool {
        self.over.is_none()
    }

    fn take_page_change(&mut self) -> bool {
        std::mem::take(&mut self.page_changed)
    }

    /// Takes the folders the walk found and saves the ticked ones when it
    /// ends; follows the library scan, the readers' and the import.
    fn on_background(&mut self, cx: &mut EventCx) {
        if let Some(Over::Import(_, panel)) = &mut self.over {
            let (changed, outcome) = panel.on_background();
            if changed || outcome.is_some() {
                cx.redraw();
            }
            self.follow_import(outcome);
        }
        self.sync_readers();
        let read = self.readers.on_background(self.l10n);
        // The next one's turn.
        self.sync_readers();
        let walked = self.folders.on_background(cx);
        let page = self.current();
        if read && page == Page::Readers || walked && page == Page::Books {
            self.stale = true;
            cx.redraw();
        }
        if self.key.is_some_and(|key| key.settings != self.store.settings_saves()) {
            cx.redraw();
        }
    }

    /// Back from the folder picker or a page of Settings: count again.
    fn on_return(&mut self, cx: &mut EventCx) {
        self.folders.reload();
        self.stale = true;
        cx.redraw();
    }

    /// Scripted screenshots wait for the walk, and for what the other readers
    /// have.
    fn busy(&self) -> bool {
        let importing = matches!(&self.over, Some(Over::Import(_, panel)) if panel.busy());
        self.folders.busy() || importing || self.current() == Page::Readers && self.readers.busy()
    }

    fn relayout_state(&self, state: &mut RelayoutState) {
        state.setup = Some(SetupResume {
            page: self.page,
            untested: self.untested,
            imports: self.readers.imports,
            brought: self.readers.all_brought(),
            under: state.settings.len(),
        });
    }

    /// Not with something over the page: a rebuild would end an import.
    fn can_auto_turn(&self) -> bool {
        self.over.is_none()
    }

    fn deadline(&self) -> Option<Instant> {
        self.clock_due
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if self.clock_due.is_some_and(|at| cx.now >= at) {
            self.clock_due = None;
            cx.redraw();
        }
        Action::None
    }

    fn on_sleep(&mut self) {
        self.let_go();
        if let Some(Over::Language(panel)) = &mut self.over {
            panel.let_go();
        }
    }

    fn on_wake(&mut self, now: Instant) {
        self.clock_due = Some(now);
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        self.lay_out(cx.text, cx.theme);
        self.status.time = nav::clock(&self.store);
        self.clock_due = Some(nav::next_minute(Instant::now()));
        self.status.draw(cx);
        self.header.draw(cx);
        self.lists.iter().for_each(|list| list.draw(cx));
        let shown = Shown { held: self.held.filter(|_| self.press.is_down()), ..self.shown() };
        self.blocks().for_each(|(block, rect)| block.draw(shown, rect, cx));
        self.bar.draw(cx);
        if cx.bare {
            return;
        }
        match &mut self.over {
            Some(Over::Language(panel)) => panel.draw(cx),
            Some(Over::Import(_, panel)) => panel.draw(cx),
            None => {}
        }
    }

    fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) -> Action {
        if self.over.is_none() {
            let part = self.header.on_key(key);
            self.turn(part, cx);
        }
        Action::None
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let before = self.pressed();
        let action = self.gesture(g, cx);
        if self.pressed() != before {
            cx.redraw();
        }
        action
    }
}
