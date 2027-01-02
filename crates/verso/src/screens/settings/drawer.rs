//! Settings → General → Quick settings: which tiles the panel has and in what
//! order (`Settings::drawer_tiles`). The panel stands where it opens, without
//! the light, and the tiles that aren't in it are in a block at the bottom.
//!
//! A tap picks a tile: it is black, and above the block the page says what it
//! does, with a button that puts it in the panel or takes it out (`about.rs`).
//! A tile also follows the finger (`drag.rs`): the page shows at every moment
//! what lifting the finger would keep, and saves only then. Tiles this device
//! can't use aren't listed (`order.rs`).
mod about;
mod drag;
mod layout;
mod order;
#[cfg(test)]
mod tests;

use crate::geom::{Point, Rect};
use crate::gfx::{Corner, HAlign, TextRenderer, TextStyle};
use crate::platform::RefreshMode;
use crate::screens::top_drawer::Tile;
use crate::screens::{Action, EventCx};
use crate::store::Store;
use crate::ui::gesture::Gesture;
use crate::ui::press;
use crate::ui::theme::{BAR, INK, INK_SOFT, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::tile::Tile as TileButton;

use super::model::{Fill, Page, RowEvent, RowId, Section};
use super::{PageId, save};
use about::{About, End};
use drag::Drag;
use layout::{Block, Layout};
use order::Order;

/// The panel's tiles on this device: the count on General's row.
pub(super) fn summary(store: &Store) -> String {
    store.l10n().count("drawer-tiles-count", Order::read(store).shown().len())
}

/// What the page says at the top: each from a line of its own, its gray, and
/// the space above it.
const WORDS: [(&str, u8, f32); 3] =
    [("drawer-edit-tap", INK, 0.0), ("drawer-edit-drag", INK, 0.0), ("drawer-edit-hold-there", INK_SOFT, 1.7)];

/// The lines of `words` in a place `w` wide.
fn wrapped(words: &str, style: TextStyle, w: i32, text: &mut TextRenderer) -> Vec<String> {
    let starts = text.line_starts(words, style, w);
    let ends = starts.iter().skip(1).copied().chain([words.len()]);
    starts.iter().zip(ends).map(|(&from, to)| words[from..to].trim().to_owned()).collect()
}

pub(super) struct DrawerPage {
    store: Store,
    screen: Rect,
    area: Rect,
    /// As saved.
    order: Order,
    /// None before it is first placed.
    layout: Option<Layout>,
    /// The panel's tiles, then the others.
    tiles: Vec<(Tile, TileButton)>,
    /// The black one.
    picked: Option<Tile>,
    /// The tile a finger came down on, until it moves.
    pressed: Option<Tile>,
    drag: Option<Drag>,
    /// Where the dragged tile was drawn: black leaves a shadow.
    stains: Vec<Rect>,
    /// The button beside what the picked tile does, as drawn last.
    button: Option<Rect>,
    button_press: Press,
}

impl DrawerPage {
    pub(super) fn new(store: &Store) -> Self {
        Self {
            order: Order::read(store),
            store: store.clone(),
            screen: Rect::default(),
            area: Rect::default(),
            layout: None,
            tiles: Vec::new(),
            picked: None,
            pressed: None,
            drag: None,
            stains: Vec::new(),
            button: None,
            button_press: Press::default(),
        }
    }

    /// The tiles as they show: where a dragged one would stay now.
    fn now(&self) -> &Order {
        self.drag.as_ref().and_then(Drag::now).unwrap_or(&self.order)
    }

    fn layout_for(&self, inside: usize, outside: usize, t: &Theme) -> Layout {
        let side = Side::of_hand(self.store.settings().hand());
        Layout::new(side, self.area, self.screen, inside, outside, t)
    }

    fn lay_out(&mut self, t: &Theme) {
        let (shown, others) = (self.now().shown(), self.now().others());
        let layout = self.layout_for(shown.len(), others.len(), t);
        let l10n = self.store.l10n();
        let button = |(&tile, &cell): (&Tile, &Rect), is_alone: bool| {
            let (icon, label) = (tile.icon(), tile.label(l10n));
            let mut button = if is_alone { TileButton::wide(icon, label) } else { TileButton::new(icon, label) };
            button.place(cell);
            (tile, button)
        };
        let row_of = |cell: &Rect| layout.cells.iter().filter(|other| other.y == cell.y).count();
        let inside = shown.iter().zip(&layout.cells).map(|at| button(at, row_of(at.1) == 1));
        let outside = others.iter().zip(&layout.block_cells).map(|at| button(at, false));
        self.tiles = inside.chain(outside).collect();
        self.layout = Some(layout);
    }

    /// Reads the tiles again. A finger that is down lets go of what may have
    /// moved under it.
    fn reload(&mut self, cx: &mut EventCx) {
        let order = Order::read(&self.store);
        if order != self.order {
            self.order = order;
            self.picked = self.picked.filter(|&tile| self.order.can_show(tile));
            let stains = std::mem::take(&mut self.stains);
            self.let_go();
            self.lay_out(cx.theme);
            cx.redraw();
            self.clean(stains, cx);
        }
    }

    /// The finger has nothing any more, and everything is as saved.
    fn let_go(&mut self) {
        (self.pressed, self.drag) = (None, None);
        self.button_press = Press::default();
        self.stains.clear();
    }

    fn save(&mut self, order: &Order, cx: &mut EventCx) {
        save(&self.store, cx, |s| s.drawer_tiles = order.saved().to_vec());
        self.order = Order::read(&self.store);
        self.lay_out(cx.theme);
        cx.redraw();
    }

    fn tile_at(&self, p: Point) -> Option<Tile> {
        self.tiles.iter().find(|(_, button)| button.rect().contains(p)).map(|&(tile, _)| tile)
    }

    /// The button's: the picked tile goes in, after the last one, or out.
    fn switch_picked(&mut self, cx: &mut EventCx) {
        let Some(tile) = self.picked else { return };
        let order = match End::of(tile, &self.order) {
            End::PutIn => self.order.placed(tile, self.order.shown().len()),
            End::TakeOut => self.order.without(tile),
            End::Stays | End::Full => None,
        };
        if let Some(order) = order {
            self.save(&order, cx);
        }
    }

    /// The finger on `tile` has moved: from now on the tile follows it.
    fn start_drag(&mut self, tile: Tile, cx: &mut EventCx) {
        let (inside, outside) = (self.order.shown(), self.order.others());
        let was_in_panel = inside.contains(&tile);
        let rest = inside.len() - usize::from(was_in_panel);
        let all = inside.len() + outside.len();
        let layout = |inside: usize| self.layout_for(inside, all - inside, cx.theme);
        self.drag = Some(Drag::new(tile, was_in_panel, layout(rest + 1), layout(rest)));
        self.picked = Some(tile);
        cx.redraw();
    }

    /// The finger is at `p`. Draws only when that changes where the tile is.
    fn follow(&mut self, p: Point, cx: &mut EventCx) {
        let Some(drag) = &mut self.drag else { return };
        if drag.follow(p, &self.order) {
            self.lay_out(cx.theme);
            cx.redraw();
        }
    }

    /// The finger lifted: what shows stays, or all goes back.
    fn end_drag(&mut self, keeps: bool, cx: &mut EventCx) {
        let Some(drag) = self.drag.take() else { return };
        let stains = std::mem::take(&mut self.stains);
        match drag.now().filter(|_| keeps) {
            Some(now) => self.save(now, cx),
            None => {
                self.lay_out(cx.theme);
                cx.redraw();
            }
        }
        self.clean(stains, cx);
    }

    /// Takes away the shadows of a tile that was black at `stains`.
    fn clean(&self, stains: Vec<Rect>, cx: &mut EventCx) {
        for rect in stains.into_iter().filter(|rect| Some(*rect) != self.black()) {
            cx.refresh(rect, RefreshMode::Tidy);
        }
    }

    /// Where the black tile is.
    fn black(&self) -> Option<Rect> {
        self.tiles.iter().find(|(tile, _)| Some(*tile) == self.picked).map(|(_, button)| button.rect())
    }

    fn gesture(&mut self, g: &Gesture, cx: &mut EventCx) {
        let button = self.button.unwrap_or_default();
        if matches!(self.button_press.on_gesture(g, button), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
            return self.switch_picked(cx);
        }
        match *g {
            Gesture::Down(p) => {
                self.end_drag(false, cx);
                self.pressed = self.tile_at(p);
            }
            // A hold is only a press that takes longer.
            Gesture::LongPress(_) => {}
            Gesture::Move(p) => {
                if let Some(tile) = self.pressed.take() {
                    self.start_drag(tile, cx);
                }
                self.follow(p, cx);
            }
            Gesture::Tap(_) | Gesture::End(_) if self.drag.is_none() => {
                if let Some(tile) = self.pressed.take() {
                    self.picked = (self.picked != Some(tile)).then_some(tile);
                    cx.redraw();
                }
            }
            // The app ends the touch at no place of its own (USB, a turn): the
            // finger never let go of the tile.
            Gesture::Cancel(p) if p == Point::default() => {
                self.pressed = None;
                self.end_drag(false, cx);
            }
            Gesture::Tap(p) | Gesture::End(p) | Gesture::Cancel(p) | Gesture::Swipe { to: p, .. } => {
                // So quick that only its end was seen.
                if let Some(tile) = self.pressed.take() {
                    self.start_drag(tile, cx);
                    self.follow(p, cx);
                }
                self.end_drag(true, cx);
            }
        }
    }

    /// The lines of the page's text and where each is. A part without room for
    /// all of it is left out, and what comes after it.
    fn text_lines(&self, text: &mut TextRenderer, t: &Theme, layout: &Layout) -> Vec<(String, u8, Rect)> {
        let mut y = layout.text.y;
        let mut lines = Vec::new();
        for (words, gray, above) in WORDS {
            let words = wrapped(&self.store.l10n().t(words), t.text.author.style, layout.text.w, text);
            y += t.mm(above);
            if y + words.len() as i32 * layout.text_line > layout.text.bottom() {
                break;
            }
            for line in words {
                lines.push((line, gray, Rect { y, h: layout.text_line, ..layout.text }));
                y += layout.text_line;
            }
        }
        lines
    }

    /// What it says: the text at the top, unless what the tile `picked` does
    /// takes its place, and that.
    fn words(
        &self,
        picked: Option<Tile>,
        text: &mut TextRenderer,
        t: &Theme,
        layout: &Layout,
    ) -> (Vec<(String, u8, Rect)>, Option<About>) {
        let lines = self.text_lines(text, t, layout);
        let bottom = lines.last().map_or(layout.title.bottom(), |(_, _, rect)| rect.bottom());
        let about = picked.map(|tile| {
            let end = End::of(tile, self.now());
            About::new((tile, end), layout, self.area, bottom, text, t, self.store.l10n())
        });
        let hidden = about.as_ref().is_some_and(|about| about.hides_text);
        (if hidden { Vec::new() } else { lines }, about)
    }

    fn draw_block(cx: &mut DrawCx, layout: &Layout) {
        let t = cx.theme;
        match &layout.block {
            Block::Across(rect) => {
                let (left, right) = rect.split_left(rect.w / 2);
                cx.canvas.fill_rect_round_corner(left, Corner::TopLeft, t.sizes.radius_panel, BAR);
                cx.canvas.fill_rect_round_corner(right, Corner::TopRight, t.sizes.radius_panel, BAR);
            }
            Block::Beside(panel) => panel.draw(cx),
        }
        let label = cx.l10n.t("drawer-edit-out");
        cx.label(&label, t.text.status, INK_SOFT, layout.block_label, HAlign::Left);
    }

    /// The tiles, the picked one black. While one is dragged everything is
    /// refreshed in `Ui`: around a tile that moved there is gray, which `Fast`
    /// would show as white until the finger lifts.
    fn draw_tiles(&mut self, cx: &mut DrawCx) {
        let others = cx.targets.len();
        for (tile, button) in &mut self.tiles {
            button.on = self.picked == Some(*tile);
            button.draw(cx);
        }
        cx.targets[others..].iter_mut().for_each(|target| target.held = press::Held::Follows);
        if self.drag.is_some()
            && let Some(black) = self.black()
            && !self.stains.contains(&black)
        {
            self.stains.push(black);
        }
    }
}

impl Page for DrawerPage {
    fn id(&self) -> PageId {
        PageId::TopDrawer
    }

    fn sections(&self) -> Vec<Section> {
        Vec::new()
    }

    fn on_row(&mut self, _id: RowId, _event: RowEvent, _cx: &mut EventCx) -> Action {
        Action::None
    }

    fn fill(&self) -> Option<Fill> {
        Some(Fill::All)
    }

    fn place_fill(&mut self, screen: Rect, area: Rect, t: &Theme) {
        (self.screen, self.area) = (screen, area);
        self.let_go();
        self.lay_out(t);
    }

    fn draw_fill(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        if self.layout.is_none() {
            self.lay_out(t);
        }
        let Some(layout) = &self.layout else { return };
        let (lines, about) = self.words(self.picked, cx.text, t, layout);
        cx.label(&PageId::TopDrawer.heading(cx.l10n), t.text.page_title, INK, layout.title, HAlign::Left);
        for (line, gray, rect) in &lines {
            cx.label(line, t.text.author, *gray, *rect, HAlign::Left);
        }
        layout.panel.draw(cx);
        Self::draw_block(cx, layout);
        self.button = about.as_ref().and_then(About::button);
        if let Some(about) = about {
            about.draw(cx);
        }
        self.draw_tiles(cx);
    }

    fn fill_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        self.gesture(g, cx);
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.reload(cx);
    }

    /// A swipe down from the panel drags a tile.
    fn allows_drawer(&self) -> bool {
        false
    }

    fn on_sleep(&mut self) {
        self.let_go();
        // Back where they were, in the next frame.
        self.layout = None;
        self.tiles.clear();
    }

    #[cfg(test)]
    fn fill_fit_errors(&self, text: &mut TextRenderer, t: &Theme) -> Vec<String> {
        self.fit_errors(text, t)
    }
}
