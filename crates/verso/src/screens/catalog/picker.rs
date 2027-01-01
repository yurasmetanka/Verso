//! The catalogs there are, when there is more than one: each by its name over
//! its host, never its whole address, which can hold a login. "Add a catalog"
//! asks for the kind of the new one, which then opens in Settings.

use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::Icon;
use crate::opds::client::shown_host;
use crate::platform::{KeyAction, Waker};
use crate::screens::books::list_grid;
use crate::screens::searched::NOTHING_TOP_MM;
use crate::screens::settings::{PageId, SettingsScreen};
use crate::screens::{Action, EventCx, Screen};
use crate::store::{Catalog as SavedCatalog, MAX_CATALOGS, Store};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK_SOFT, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::page_header::HeaderEvent;
use crate::ui::widgets::{Grid, GridEvent, Tile};

use super::Catalog;
use super::frame::{Frame, FrameEvent};
use super::rows::{self, Row};

pub struct Catalogs {
    screen: Rect,
    store: Store,
    waker: Waker,
    catalogs: Vec<SavedCatalog>,
    frame: Frame,
    rows: Vec<Row>,
    grid: Grid,
    add: Tile,
}

/// What a catalog is called: its name, or its host where it has none.
pub(super) fn name_of(catalog: &SavedCatalog) -> String {
    let name = catalog.name.trim();
    if name.is_empty() { shown_host(&catalog.url).unwrap_or_default() } else { name.to_owned() }
}

impl Catalogs {
    pub fn new(t: &Theme, screen: Rect, store: Store, waker: Waker) -> Self {
        let l10n = store.l10n();
        let mut this = Self {
            screen,
            frame: Frame::new(&store, l10n.t("settings-page-catalogs").into_owned()),
            add: Tile::wide(Icon::ZoomIn, l10n.t("catalogs-add")),
            store,
            waker,
            catalogs: Vec::new(),
            rows: Vec::new(),
            grid: Grid::new(0, 1, 1),
        };
        this.reload(t);
        this
    }

    fn reload(&mut self, t: &Theme) {
        self.catalogs = self.store.openable_catalogs();
        let row = |catalog: &SavedCatalog| Row {
            name: name_of(catalog),
            line: shown_host(&catalog.url).filter(|_| !catalog.name.trim().is_empty()).unwrap_or_default(),
            opens: true,
        };
        self.rows = self.catalogs.iter().map(row).collect();
        self.place(t);
    }

    fn place(&mut self, t: &Theme) {
        let row = self.frame.place(self.screen, true, t);
        self.add.place(row);
        let area = self.frame.area(self.screen, t);
        let page = self.frame.head.page;
        self.grid = list_grid(self.screen, area, self.rows.len(), t.sizes.list_row_h, t);
        self.grid.page = page.min(self.grid.pages().saturating_sub(1));
        (self.frame.head.page, self.frame.head.pages) = (self.grid.page, self.grid.pages());
    }

    fn pressed(&self) -> impl PartialEq + use<> {
        (self.frame.pressed(), self.add.is_pressed(), self.grid.pressed(), self.grid.page)
    }

    fn gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        match self.frame.on_gesture(&g) {
            Some(FrameEvent::Back) => return Action::Pop,
            Some(FrameEvent::Leave(action)) => return action,
            None => {}
        }
        if self.add.tapped(&g) {
            // The page in Settings says that there is no room for another.
            let full = self.store.catalogs().len() >= MAX_CATALOGS;
            let at = if full { PageId::Catalogs.into() } else { SettingsScreen::CatalogKind(None) };
            return Action::OpenSettings(Some(at));
        }
        if let Some(HeaderEvent::Changed(page)) = self.frame.head.on_gesture(&g, cx.theme) {
            self.grid.page = page;
        }
        if let Gesture::Swipe { dir, .. } = g
            && let Some(page) = self.frame.head.on_swipe(dir)
        {
            self.grid.page = page;
        }
        if let Some(GridEvent::Tapped(i) | GridEvent::LongPressed(i)) = self.grid.on_gesture(&g)
            && let Some(catalog) = self.catalogs.get(i)
        {
            let (store, waker) = (self.store.clone(), self.waker.clone());
            return Action::Push(Box::new(Catalog::new(cx.theme, self.screen, store, waker, catalog.clone())));
        }
        Action::None
    }
}

impl Screen for Catalogs {
    fn fills_canvas(&self) -> bool {
        true
    }

    fn take_page_change(&mut self) -> bool {
        self.frame.head.take_turned()
    }

    fn allows_top_drawer(&self) -> bool {
        true
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        self.frame.draw_top(cx);
        self.frame.head.draw(cx);
        if self.rows.is_empty() {
            let t = cx.theme;
            let area = self.frame.area(self.screen, t);
            let note = cx.l10n.t("catalog-none-note");
            cx.lines(&note, t.text.detail, INK_SOFT, Rect { y: area.y + t.mm(NOTHING_TOP_MM), h: area.h / 2, ..area });
        }
        rows::draw(cx, &self.grid, &self.rows, |_| String::new());
        self.frame.draw_bar(cx);
        self.add.draw(cx);
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let before = self.pressed();
        let action = self.gesture(g, cx);
        if self.pressed() != before {
            cx.redraw();
        }
        action
    }

    fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) -> Action {
        if let Some(page) = self.frame.head.on_key(key) {
            self.grid.page = page;
            cx.redraw();
        }
        Action::None
    }

    /// Today's reading is in the bottom bar.
    fn stats_were_reset(&mut self, cx: &mut EventCx) {
        self.frame.reload();
        cx.redraw();
    }

    /// Back from a catalog, or from Settings with one more or less.
    fn on_return(&mut self, cx: &mut EventCx) {
        self.frame.reload();
        self.reload(cx.theme);
        cx.redraw();
    }

    fn deadline(&self) -> Option<Instant> {
        self.frame.deadline()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if self.frame.on_tick(cx.now) {
            cx.redraw();
        }
        Action::None
    }

    fn on_wake(&mut self, _now: Instant) {
        self.frame.reload();
    }
}

#[cfg(test)]
impl Catalogs {
    pub(super) fn cell(&self, i: usize) -> Rect {
        self.grid.cell_rect(i).expect("a row on this page")
    }

    pub(super) fn frame(&self) -> &Frame {
        &self.frame
    }

    pub(super) fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub(super) fn add(&self) -> &Tile {
        &self.add
    }
}
