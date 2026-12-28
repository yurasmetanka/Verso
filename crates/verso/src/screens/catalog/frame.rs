//! What every page of a catalog has around it: the status bar, the title with
//! its page buttons, and Library's bottom bar with Back in the place of the
//! current book, at the edge where the hand is. The page puts its own buttons
//! in the room Back leaves (`Frame::place`'s answer).

use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::screens::Action;
use crate::screens::nav::{self, Place};
use crate::store::Store;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_FILL, INK_SOFT, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::page_header::PageHeader;
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::tile::Tile;
use crate::ui::widgets::{BottomBar, StatusBar};

/// Back's width beside other buttons, as in Library.
const BACK_W_MM: f32 = 16.6;
/// Left of the magnifier on the search tile, and between it and the words.
const SEARCH_PAD_MM: f32 = 2.37;
const SEARCH_GAP_MM: f32 = 1.86;

/// Whether a touch ended as a tap, a slow one too.
pub(in crate::screens) fn tapped(event: Option<PressEvent>) -> bool {
    matches!(event, Some(PressEvent::Tap | PressEvent::LongPressEnd))
}

/// What a touch on the frame asks for.
pub(in crate::screens) enum FrameEvent {
    /// One step up.
    Back,
    /// The bottom bar, or the battery.
    Leave(Action),
}

pub(in crate::screens) struct Frame {
    store: Store,
    pub(in crate::screens) side: Side,
    status: StatusBar,
    /// When the time in the status bar is due to change.
    clock_due: Option<Instant>,
    pub(in crate::screens) head: PageHeader,
    nav: BottomBar,
    back: Tile,
    /// Back has the row to itself.
    back_wide: bool,
}

impl Frame {
    pub(in crate::screens) fn new(store: &Store, title: String) -> Self {
        Self {
            store: store.clone(),
            side: Side::of_hand(store.settings().hand()),
            status: StatusBar::default(),
            clock_due: None,
            head: PageHeader::new(title).without_jump(),
            nav: nav::bar(Place::Library, store),
            back: Tile::new(Icon::ArrowLeft, store.l10n().t("library-back")),
            back_wide: false,
        }
    }

    /// The frame of a page over `place`, whose button in the bar is white.
    pub(in crate::screens) fn at(self, place: Place) -> Self {
        Self { nav: nav::bar(place, &self.store), ..self }
    }

    /// Lays it out; `beside`: other buttons share Back's row. Where they go.
    pub(in crate::screens) fn place(&mut self, screen: Rect, beside: bool, t: &Theme) -> Rect {
        self.status.place(screen, t);
        self.head.place(screen, t);
        self.nav.place(screen, true, t);
        if self.back_wide == beside {
            let label = self.store.l10n().t("library-back");
            self.back = if beside { Tile::new } else { Tile::wide }(Icon::ArrowLeft, label);
            self.back_wide = !beside;
        }
        let row = self.nav.strip().unwrap_or_default();
        if !beside {
            self.back.place(row);
            return Rect::default();
        }
        let (w, gap) = (t.mm(BACK_W_MM), t.sizes.gap);
        let (back, rest) = match self.side {
            Side::Right => {
                let (back, rest) = row.split_right(w);
                (back, Rect { w: rest.w - gap, ..rest })
            }
            Side::Left => {
                let (back, rest) = row.split_left(w);
                (back, Rect { x: rest.x + gap, w: rest.w - gap, ..rest })
            }
        };
        self.back.place(back);
        rest
    }

    /// The page's column between the title and the bottom bar.
    pub(in crate::screens) fn area(&self, screen: Rect, t: &Theme) -> Rect {
        let page = screen.inset_xy(t.sizes.margin_page, 0);
        let y = screen.y + t.sizes.content_y;
        Rect { y, h: self.nav.rect().y - y, ..page }
    }

    /// The screen between its two bars, where panels stand.
    pub(in crate::screens) fn page(&self, screen: Rect) -> Rect {
        let y = self.status.rect().bottom();
        Rect { y, h: self.nav.rect().y - y, ..screen }
    }

    /// The hand, today's reading and the time may be others now.
    pub(in crate::screens) fn reload(&mut self) {
        self.side = Side::of_hand(self.store.settings().hand());
        nav::reload_stats(&mut self.nav, &self.store);
        self.clock_due = Some(Instant::now());
    }

    pub(in crate::screens) fn on_gesture(&mut self, g: &Gesture) -> Option<FrameEvent> {
        if self.status.on_gesture(g) {
            return Some(FrameEvent::Leave(Action::OpenTopDrawer));
        }
        if let Some(i) = self.nav.on_gesture(g) {
            return Some(FrameEvent::Leave(Action::OpenPlace(Place::ALL[i])));
        }
        tapped(self.back.on_gesture(g)).then_some(FrameEvent::Back)
    }

    pub(in crate::screens) fn pressed(&self) -> impl PartialEq + use<> {
        (self.head.pressed(), self.nav.pressed(), self.back.is_pressed())
    }

    pub(in crate::screens) fn deadline(&self) -> Option<Instant> {
        self.clock_due
    }

    /// Whether the time in the status bar is another now.
    pub(in crate::screens) fn on_tick(&mut self, now: Instant) -> bool {
        let due = self.clock_due.is_some_and(|at| now >= at);
        if due {
            self.clock_due = None;
        }
        due
    }

    /// The page's ground and the status bar.
    pub(in crate::screens) fn draw_top(&mut self, cx: &mut DrawCx) {
        cx.canvas.fill(PAPER);
        self.status.time = nav::clock(&self.store);
        self.clock_due = Some(nav::next_minute(Instant::now()));
        self.status.draw(cx);
    }

    /// The bottom bar and Back. The page's own buttons go over it.
    pub(in crate::screens) fn draw_bar(&self, cx: &mut DrawCx) {
        self.nav.draw(cx);
        self.back.draw(cx);
    }

    /// Everything on it that takes a tap, for the test of the room between
    /// buttons.
    #[cfg(test)]
    pub(in crate::screens) fn buttons(&self) -> Vec<Rect> {
        let nav = (0..Place::ALL.len()).map(|i| self.nav.button_rect(i));
        nav.chain([self.back.rect()]).collect()
    }

    #[cfg(test)]
    pub(in crate::screens) fn battery_rect(&self) -> Rect {
        self.status.battery_rect()
    }

    #[cfg(test)]
    pub(in crate::screens) fn back_rect(&self) -> Rect {
        self.back.rect()
    }
}

/// The button that opens Search: a magnifier and "Search Standard Ebooks".
pub(in crate::screens) struct SearchTile {
    pub(in crate::screens) label: String,
    rect: Rect,
    press: Press,
}

impl SearchTile {
    pub(in crate::screens) fn new(label: String) -> Self {
        Self { label, rect: Rect::default(), press: Press::default() }
    }

    pub(in crate::screens) fn place(&mut self, rect: Rect) {
        self.rect = rect;
    }

    #[cfg(test)]
    pub(in crate::screens) fn rect(&self) -> Rect {
        self.rect
    }

    pub(in crate::screens) fn is_pressed(&self) -> bool {
        self.press.is_down()
    }

    pub(in crate::screens) fn on_gesture(&mut self, g: &Gesture) -> bool {
        tapped(self.press.on_gesture(g, self.rect))
    }

    pub(in crate::screens) fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let down = self.press.is_down();
        let (fill, ink, soft) = if down { (INK_FILL, PAPER, PAPER) } else { (PAPER, INK, INK_SOFT) };
        cx.canvas.fill_rounded_rect(self.rect, t.sizes.radius_tile as f32, fill);
        if down {
            cx.hint(self.rect, crate::platform::RefreshMode::Fast);
        }
        let (r, icon, pad) = (self.rect, t.sizes.icon_small, t.mm(SEARCH_PAD_MM));
        cx.icon(Icon::Search, Rect::new(r.x + pad, r.y, icon, r.h), icon, ink);
        let x = r.x + pad + icon + t.mm(SEARCH_GAP_MM);
        cx.label(&self.label, t.text.author, soft, Rect { x, w: r.right() - pad - x, ..r }, HAlign::Left);
    }
}
