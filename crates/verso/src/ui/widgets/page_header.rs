//! The top of a page in the redesign: its title at the left, with a ⌄ when a
//! tap on it opens something, and page buttons with "1 of 2" at the right.
//!
//! At the first or last page the arrow goes gray and stays in place; unlike
//! `Pager`'s, the arrows don't wrap around. With one page there are none.

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::platform::{KeyAction, RefreshMode};
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{BAR, INK, INK_FILL, INK_OFF, INK_SOFT, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::tile::first_fitting;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderEvent {
    /// The title was tapped (only with `menu`).
    Title,
    /// An arrow moved to this page.
    Changed(usize),
    /// "1 of 2" was tapped: offer Go to page.
    Jump,
}

pub struct PageHeader {
    pub title: String,
    /// The title opens something, and shows a ⌄.
    pub menu: bool,
    /// Beside the page buttons, in gray: "16 books".
    pub note: String,
    pub page: usize,
    pub pages: usize,
    rect: Rect,
    /// The title's touch area, as wide as the last drawing made it.
    title_hit: Rect,
    title_press: Press,
    prev: Press,
    next: Press,
    count: Press,
}

/// Where the page buttons and the count between them are.
struct Buttons {
    prev: Rect,
    count: Rect,
    next: Rect,
}

impl PageHeader {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            menu: false,
            note: String::new(),
            page: 0,
            pages: 1,
            rect: Rect::default(),
            title_hit: Rect::default(),
            title_press: Press::default(),
            prev: Press::default(),
            next: Press::default(),
            count: Press::default(),
        }
    }

    pub fn place(&mut self, screen: Rect, t: &Theme) {
        let row = screen.inset_xy(t.sizes.margin_page, 0);
        self.rect = Rect::new(row.x, screen.y + t.sizes.title_y, row.w, t.target);
        // Until it is drawn, the half of the row the title starts in.
        self.title_hit = self.rect.split_left(self.rect.w / 2).0;
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// What shows pressed: the title, ‹, the count, ›.
    pub fn pressed(&self) -> [bool; 4] {
        [self.title_press, self.prev, self.count, self.next].map(|p| p.is_down())
    }

    fn buttons(&self, t: &Theme) -> Option<Buttons> {
        if self.pages < 2 {
            return None;
        }
        let (next, rest) = self.rect.split_right(t.target);
        let (count, rest) = rest.split_right(t.sizes.nav_h);
        Some(Buttons { prev: rest.split_right(t.target).0, count, next })
    }

    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> Option<HeaderEvent> {
        let tapped = |press: &mut Press, area: Rect, on: bool| {
            if !on {
                // Not tappable now: don't keep a press from when it was.
                *press = Press::default();
                return false;
            }
            matches!(press.on_gesture(g, area), Some(PressEvent::Tap | PressEvent::LongPressEnd))
        };
        if tapped(&mut self.title_press, self.title_hit, self.menu) {
            return Some(HeaderEvent::Title);
        }
        self.clamp();
        let Some(b) = self.buttons(t) else {
            (self.prev, self.next, self.count) = Default::default();
            return None;
        };
        let (back, on) = (self.page > 0, self.page + 1 < self.pages);
        if tapped(&mut self.prev, b.prev, back) {
            return self.go(-1).map(HeaderEvent::Changed);
        }
        if tapped(&mut self.next, b.next, on) {
            return self.go(1).map(HeaderEvent::Changed);
        }
        tapped(&mut self.count, b.count, true).then_some(HeaderEvent::Jump)
    }

    /// A sideways swipe does the same as the buttons.
    #[allow(dead_code)] // for the pages still to be redesigned
    pub fn on_swipe(&mut self, dir: Direction) -> Option<usize> {
        match dir {
            Direction::Left => self.go(1),
            Direction::Right => self.go(-1),
            _ => None,
        }
    }

    #[allow(dead_code)] // for the pages still to be redesigned
    pub fn on_key(&mut self, key: KeyAction) -> Option<usize> {
        self.go(key.step())
    }

    /// Back to the last page when a filter has left fewer of them.
    fn clamp(&mut self) {
        self.page = self.page.min(self.pages.saturating_sub(1));
    }

    fn go(&mut self, delta: isize) -> Option<usize> {
        self.clamp();
        self.page = self.page.checked_add_signed(delta).filter(|&p| p < self.pages)?;
        Some(self.page)
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        self.clamp();
        let t = cx.theme;
        let mut right = self.rect.right();
        if let Some(b) = self.buttons(t) {
            self.draw_buttons(cx, &b);
            right = b.prev.x - t.mm(2.7);
        }
        if !self.note.is_empty() {
            let style = t.text.detail;
            let w = cx.text.width(&self.note, style.style).ceil() as i32;
            let note = Rect::new(right - w, self.rect.y, w, self.rect.h);
            // The title goes first: a note with too little room beside it is
            // left out.
            if w <= self.rect.w / 3 {
                cx.label(&self.note, style, INK_SOFT, note, HAlign::Left);
                right = note.x - t.mm(2.7);
            }
        }
        self.draw_title(cx, right);
    }

    fn draw_title(&mut self, cx: &mut DrawCx, right: i32) {
        let t = cx.theme;
        let (style, pad) = (t.text.page_title, t.mm(2.05));
        let (icon, gap) = if self.menu { (t.sizes.icon_small, t.mm(1.2)) } else { (0, 0) };
        let room = (right - self.rect.x - icon - gap).max(0);
        let w = (cx.text.width(&self.title, style.style).ceil() as i32).min(room);
        let text = Rect::new(self.rect.x, self.rect.y, w, self.rect.h);
        self.title_hit = Rect::new(text.x - pad, text.y, w + gap + icon + 2 * pad, text.h);
        let ink = if self.title_press.is_down() {
            cx.canvas.fill_rounded_rect(self.title_hit, t.sizes.radius_tile as f32, INK_FILL);
            cx.hint(self.title_hit, RefreshMode::Fast);
            PAPER
        } else {
            INK
        };
        cx.label(&self.title, style, ink, text, HAlign::Left);
        if self.menu {
            cx.icon(Icon::ChevronDown, Rect::new(text.right() + gap, text.y, icon, text.h), icon, ink);
        }
    }

    fn draw_buttons(&self, cx: &mut DrawCx, b: &Buttons) {
        let t = cx.theme;
        let radius = t.sizes.radius_tile as f32;
        let ends = [
            (b.prev, Icon::ChevronLeft, self.prev, self.page > 0),
            (b.next, Icon::ChevronRight, self.next, self.page + 1 < self.pages),
        ];
        for (area, icon, press, on) in ends {
            // The fill is lower than the area a finger can hit.
            let fill = area.inset_xy(0, t.mm(1.0));
            cx.canvas.fill_rounded_rect(fill, radius, if press.is_down() { INK_FILL } else { BAR });
            let ink = match (press.is_down(), on) {
                (true, _) => PAPER,
                (false, true) => INK,
                (false, false) => INK_OFF,
            };
            if press.is_down() {
                cx.hint(fill, RefreshMode::Fast);
            }
            cx.icon(icon, fill, t.sizes.icon_small, ink);
        }
        let (page, pages) = (self.page + 1, self.pages);
        let full =
            cx.l10n.fmt("pager-counter", &[("current", page.to_string().into()), ("total", pages.to_string().into())]);
        let forms = [full, format!("{page}/{pages}")];
        let style = t.text.detail;
        let label = first_fitting(cx.text, &forms, style.style, b.count.w);
        let ink = if self.count.is_down() {
            let fill = b.count.inset_xy(0, t.mm(1.0));
            cx.canvas.fill_rounded_rect(fill, radius, INK_FILL);
            cx.hint(fill, RefreshMode::Fast);
            PAPER
        } else {
            INK
        };
        cx.label(label, style, ink, b.count, HAlign::Center);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;

    #[test]
    fn arrows_stop_at_the_ends_and_the_count_jumps() {
        let t = Theme::for_dpi(300);
        let mut h = PageHeader::new("All books");
        (h.menu, h.pages) = (true, 2);
        h.place(Rect::new(0, 0, 1236, 1648), &t);
        let mut tap = |x: i32| {
            let p = Point::new(x, 103);
            h.on_gesture(&Gesture::Down(p), &t);
            h.on_gesture(&Gesture::Tap(p), &t)
        };
        let (prev, count, next) = (905, 1020, 1135);
        assert_eq!(tap(prev), None, "the first page");
        assert_eq!(tap(next), Some(HeaderEvent::Changed(1)));
        assert_eq!(tap(next), None, "the last page: no wrapping");
        assert_eq!(tap(prev), Some(HeaderEvent::Changed(0)));
        assert_eq!(tap(count), Some(HeaderEvent::Jump));
        assert_eq!(tap(100), Some(HeaderEvent::Title));
        // A filter leaves two of six pages while the last one shows.
        (h.page, h.pages) = (5, 2);
        assert_eq!(h.on_swipe(Direction::Right), Some(0), "from the last page there is");
        // And then one, with a finger on an arrow.
        h.on_gesture(&Gesture::Down(Point::new(next, 103)), &t);
        (h.menu, h.pages) = (false, 1);
        h.on_gesture(&Gesture::Move(Point::new(next, 103)), &t);
        assert_eq!(h.pressed(), [false; 4]);
        for x in [100, prev, count, next] {
            h.on_gesture(&Gesture::Down(Point::new(x, 103)), &t);
            assert_eq!(h.on_gesture(&Gesture::Tap(Point::new(x, 103)), &t), None, "nothing to tap at {x}");
        }
    }
}
