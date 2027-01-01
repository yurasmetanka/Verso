//! A gray block at the foot of the page being read, with a white field and
//! tiles beside it by the hand: the lookup (`dictionary`) and a footnote
//! (`footnote`). It is about something on the page, a word or a note's number,
//! which stays in view: the block starts between two lines and the page moves
//! up by whole ones, or in landscape, where it is as wide as one of two
//! columns, it goes to the other side.
use super::dictionary::PageLines;
use crate::{
    geom::Rect,
    ui::{
        theme::{BAR, PAPER, Theme},
        widget::DrawCx,
        widgets::side_panel::{From, Side, SidePanel},
    },
};

/// The block's width in landscape.
const WIDTH_MM: f32 = 69.8;
/// At least this much of the page shows above the block, and two lines.
const PAGE_MM: f32 = 12.0;
const PAGE_LANDSCAPE_MM: f32 = 8.0;
/// The tiles beside the field.
const TILE_MM: f32 = 16.6;
const TILE_LANDSCAPE_MM: f32 = 16.1;
/// Around what is in the field: above, beside and below.
pub const FIELD_TOP_MM: f32 = 1.86;
const FIELD_SIDE_MM: f32 = 3.05;
const FIELD_SIDE_LANDSCAPE_MM: f32 = 2.2;
pub const FIELD_BOTTOM_MM: f32 = 0.85;

/// What the block's place follows from.
#[derive(Clone, Copy)]
pub struct PageBlock<'a> {
    pub screen: Rect,
    /// Where it stands: the top of a bar under it, or the screen's edge.
    pub foot: i32,
    pub hand: Side,
    /// What it is about, by line. Empty when that isn't known.
    pub word: &'a [Rect],
    pub lines: &'a PageLines,
}

impl PageBlock<'_> {
    pub fn landscape(&self) -> bool {
        self.screen.w > self.screen.h
    }

    /// What there is of the page over its foot.
    fn page(&self) -> Rect {
        Rect { h: self.foot - self.screen.y, ..self.screen }
    }

    /// The highest it may start.
    fn least(&self, t: &Theme) -> i32 {
        let page = self.page();
        let line = self.word.iter().map(|r| r.h).max().unwrap_or(0).min(page.h / 4);
        page.y + if self.landscape() { t.mm(PAGE_LANDSCAPE_MM) } else { t.mm(PAGE_MM).max(2 * line) }
    }

    /// The block at `height`, or about that: it starts between two lines of
    /// the page.
    pub fn about(&self, height: i32, t: &Theme) -> Rect {
        // The lines as they stand once the page is moved up for its bar.
        let (up, least) = (self.bar_lift(t), self.least(t));
        let top = self.lines.nearest((self.foot - height).max(least) + up, least + up, t) - up;
        self.from(top, t)
    }

    /// The block at `height` or a little more, for what needs that much, but
    /// not over `most`: then about that.
    pub fn at_least(&self, height: i32, most: i32, t: &Theme) -> Rect {
        let highest = (self.foot - most).max(self.least(t));
        let top = self.lines.above(self.foot - height, t);
        if top >= highest {
            return self.from(top, t);
        }
        self.from(self.lines.nearest(highest, highest, t), t)
    }

    fn from(&self, top: i32, t: &Theme) -> Rect {
        let top = top.min(self.foot - t.target);
        self.on_side(Rect { y: top, h: self.foot - top, ..self.page() }, self.hand, t)
    }

    /// `block` on `side` in landscape: the hand's, unless it would hide the
    /// word there, or the line under it.
    fn on_side(&self, block: Rect, hand: Side, t: &Theme) -> Rect {
        if !self.landscape() {
            return block;
        }
        let w = t.mm(WIDTH_MM).min(self.screen.w * 2 / 3);
        let place = |side| match side {
            Side::Left => block.split_left(w).0,
            Side::Right => block.split_right(w).0,
        };
        let hidden = |side| {
            let up = self.bar_lift(t);
            let word = self.word.iter().map(|line| Rect { h: 2 * line.h, ..line.moved(0, -up) });
            let hidden = word.filter_map(|line| line.intersect(&place(side)));
            hidden.map(|r| i64::from(r.w) * i64::from(r.h)).sum::<i64>()
        };
        place(if hidden(hand) > hidden(hand.across()) { hand.across() } else { hand })
    }

    /// How far up the page is drawn under `block`: as far as the word's line
    /// and the one under it need, and no further than its first line goes.
    /// In landscape the block goes to the other side instead.
    pub fn lift(&self, block: Rect, t: &Theme) -> i32 {
        if self.landscape() { self.bar_lift(t) } else { self.lift_over(block.y, t) }
    }

    /// In landscape: 0 unless a bar, which is on both sides, hides the word.
    fn bar_lift(&self, t: &Theme) -> i32 {
        if self.landscape() && self.word.iter().any(|r| r.bottom() > self.foot) {
            self.lift_over(self.foot, t)
        } else {
            0
        }
    }

    /// How far the page goes up for the word to stay above `top`.
    pub fn lift_over(&self, top: i32, t: &Theme) -> i32 {
        self.lines.lift_to_show(self.word, top, self.screen, t)
    }

    /// The column for tiles in `inner` by the hand, and the field beside it.
    pub fn split(&self, inner: Rect, t: &Theme) -> (Rect, Rect) {
        let (w, gap) = (t.mm(if self.landscape() { TILE_LANDSCAPE_MM } else { TILE_MM }), t.sizes.gap);
        match self.hand {
            Side::Left => {
                let (column, field) = inner.split_left(w);
                (column, Rect { x: field.x + gap, w: field.w - gap, ..field })
            }
            Side::Right => {
                let (column, field) = inner.split_right(w);
                (column, Rect { w: field.w - gap, ..field })
            }
        }
    }

    /// What is in `field` keeps this far from its sides.
    pub fn field_side(&self, t: &Theme) -> i32 {
        t.mm(if self.landscape() { FIELD_SIDE_LANDSCAPE_MM } else { FIELD_SIDE_MM })
    }

    /// Leaves out the lines that `lift` cuts at the top, on the page before it
    /// is moved up, and the page's own `bars` where they are cut.
    pub fn clear_cut_lines(&self, block: Rect, bars: &[Rect], cx: &mut DrawCx) {
        let lift = self.lift(block, cx.theme);
        let end = lift + if self.landscape() { self.foot } else { block.y };
        self.lines.clear_cut_lines(self.screen, bars, lift, end..end, cx);
    }

    /// The page as it is, moved up so that the word stays in view, and the
    /// block with its `field`.
    pub fn draw(&self, block: Rect, field: Rect, cx: &mut DrawCx) {
        let t = cx.theme;
        let lift = self.lift(block, t);
        if lift > 0 {
            cx.canvas.shift_up(lift, PAPER);
        }
        if self.landscape() {
            let side = if block.x > self.screen.x { Side::Right } else { Side::Left };
            SidePanel::new(side, From::Bottom, block.w, block.h, self.page(), t).draw(cx);
        } else {
            // Nothing of the page shows beside the round corners.
            cx.fill(Rect { y: block.y, h: self.screen.bottom() - block.y, ..self.screen }, PAPER);
            let radius = t.sizes.radius_panel;
            cx.canvas.fill_rounded_rect(Rect { h: block.h + radius, ..block }, radius as f32, BAR);
            cx.ground.sheet = Some(block.y);
            cx.panels.push(block);
        }
        cx.canvas.fill_rounded_rect(field, t.sizes.radius_tile as f32, PAPER);
    }
}
