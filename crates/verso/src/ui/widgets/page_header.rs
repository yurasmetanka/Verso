//! The top of a page in the redesign: its title at the left, with a ⌄ when a
//! tap on it opens something, and page buttons with "1 of 2" at the right.
//!
//! At the first or last page the arrow goes gray and stays in place; unlike
//! `Pager`'s, the arrows don't wrap around. With one page there are none.
//!
//! A page about a stretch of time has `dates` in place of the count: the same
//! arrows go to the one before and after, and the text between isn't a button.
//! A page whose number only its owner knows (a catalog's, which come from a
//! server) says it the same way, in the count's own room (`Dates::of_pages`).

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextRenderer};
use crate::platform::{KeyAction, RefreshMode};
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{BAR, INK, INK_FILL, INK_OFF, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::button::shrink_to;
use crate::ui::widgets::tile::first_fitting;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderEvent {
    /// The title was tapped (only with `menu`).
    Title,
    /// An arrow moved to this page.
    Changed(usize),
    /// "1 of 2" was tapped: offer Go to page.
    Jump,
    /// An arrow beside `dates`: later, or earlier.
    Step { later: bool },
}

/// What a page shows between the arrows in place of the count: dates, or a
/// count of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dates {
    pub label: String,
    pub earlier: bool,
    pub later: bool,
    /// As narrow as the count.
    narrow: bool,
}

impl Dates {
    pub fn new(label: String, earlier: bool, later: bool) -> Self {
        Self { label, earlier, later, narrow: false }
    }

    /// "1 of 9", "3" or "Loading…", where the count goes.
    pub fn of_pages(label: String, earlier: bool, later: bool) -> Self {
        Self { narrow: true, ..Self::new(label, earlier, later) }
    }

    fn room(&self, t: &Theme) -> i32 {
        if self.narrow { t.sizes.nav_h } else { dates_w(t) }
    }
}

pub struct PageHeader {
    pub title: String,
    /// The title opens something, and shows a ⌄.
    pub menu: bool,
    /// Beside the page buttons, in gray: "16 books".
    pub note: String,
    /// What the note says where all of it doesn't fit. Empty for nothing.
    pub note_short: String,
    pub page: usize,
    pub pages: usize,
    /// Whether a tap on the page count asks for Go to page.
    jumps: bool,
    /// The row has room for a gap at both sides of dates.
    wide: bool,
    /// Shown instead of the page count, whatever `pages` says.
    pub dates: Option<Dates>,
    rect: Rect,
    /// The title's touch area, as wide as the last drawing made it.
    title_hit: Rect,
    title_press: Press,
    prev: Press,
    next: Press,
    count: Press,
    turned: bool,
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
            note_short: String::new(),
            page: 0,
            pages: 1,
            jumps: true,
            dates: None,
            wide: false,
            rect: Rect::default(),
            title_hit: Rect::default(),
            title_press: Press::default(),
            prev: Press::default(),
            next: Press::default(),
            count: Press::default(),
            turned: false,
        }
    }

    /// The page count is only text: there are few pages to go through.
    pub fn without_jump(mut self) -> Self {
        self.jumps = false;
        self
    }

    pub fn place(&mut self, screen: Rect, t: &Theme) {
        self.wide = screen.w > screen.h;
        let row = screen.inset_xy(t.sizes.margin_page, 0);
        self.rect = Rect::new(row.x, screen.y + t.sizes.title_y, row.w, t.target);
        // Until it is drawn, the half of the row the title starts in.
        self.title_hit = self.rect.split_left(self.rect.w / 2).0;
    }

    /// Places only the page buttons, at the right of `row`: under a text.
    pub fn place_row(&mut self, row: Rect) {
        (self.rect, self.title_hit) = (row, Rect::default());
    }

    /// Leaves `w` at the right for a button of the page's own.
    pub fn leave_right(&mut self, w: i32) {
        self.rect.w -= w;
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// What shows pressed: the title, ‹, the count, ›.
    pub fn pressed(&self) -> [bool; 4] {
        [self.title_press, self.prev, self.count, self.next].map(|p| p.is_down())
    }

    /// Between dates and the arrow at each side of them.
    fn dates_gap(&self, t: &Theme) -> i32 {
        if self.wide && self.dates.as_ref().is_some_and(|dates| !dates.narrow) { t.sizes.gap } else { 0 }
    }

    fn buttons(&self, t: &Theme) -> Option<Buttons> {
        if self.pages < 2 && self.dates.is_none() {
            return None;
        }
        let (next, rest) = self.rect.split_right(t.target);
        let between = self.dates.as_ref().map_or(t.sizes.nav_h, |dates| dates.room(t) + 2 * self.dates_gap(t));
        let (count, rest) = rest.split_right(between);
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
        let (back, on) = self.ends();
        let dated = self.dates.is_some();
        if tapped(&mut self.prev, b.prev, back) {
            return if dated {
                Some(HeaderEvent::Step { later: false })
            } else {
                self.go(-1).map(HeaderEvent::Changed)
            };
        }
        if tapped(&mut self.next, b.next, on) {
            return if dated { Some(HeaderEvent::Step { later: true }) } else { self.go(1).map(HeaderEvent::Changed) };
        }
        tapped(&mut self.count, b.count, self.jumps && !dated).then_some(HeaderEvent::Jump)
    }

    /// A sideways swipe does the same as the buttons.
    pub fn on_swipe(&mut self, dir: Direction) -> Option<usize> {
        match dir {
            Direction::Left => self.go(1),
            Direction::Right => self.go(-1),
            _ => None,
        }
    }

    pub fn on_key(&mut self, key: KeyAction) -> Option<usize> {
        self.go(key.step())
    }

    /// Whether there is anything before and after what shows.
    fn ends(&self) -> (bool, bool) {
        match &self.dates {
            Some(dates) => (dates.earlier, dates.later),
            None => (self.page > 0, self.page + 1 < self.pages),
        }
    }

    /// Back to the last page when a filter has left fewer of them.
    fn clamp(&mut self) {
        self.page = self.page.min(self.pages.saturating_sub(1));
    }

    fn go(&mut self, delta: isize) -> Option<usize> {
        self.clamp();
        self.page = self.page.checked_add_signed(delta).filter(|&p| p < self.pages)?;
        self.turned = true;
        Some(self.page)
    }

    /// Whether a page was turned here since this was last asked, for
    /// `Screen::take_page_change`.
    pub fn take_turned(&mut self) -> bool {
        std::mem::take(&mut self.turned)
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
            // The title goes first: a note with too little room beside it is
            // shorter, or left out.
            let mut forms = [&self.note, &self.note_short].into_iter().filter(|form| !form.is_empty());
            let mut width = |form: &str| cx.text.width(form, style.style).ceil() as i32;
            let fits = forms.find_map(|form| Some((form, width(form))).filter(|&(_, w)| w <= self.rect.w / 3));
            if let Some((form, w)) = fits {
                let note = Rect::new(right - w, self.rect.y, w, self.rect.h);
                cx.label(form, style, INK_SOFT, note, HAlign::Left);
                right = note.x - t.mm(2.7);
            }
        }
        self.draw_title(cx, right);
    }

    /// ‹ and ›, when there are any.
    #[cfg(test)]
    pub fn arrow_rects(&self, t: &Theme) -> Vec<Rect> {
        self.buttons(t).map_or_else(Vec::new, |b| vec![b.prev, b.next])
    }

    /// What the title needs, and the room it has beside the page buttons.
    pub fn title_fit(&self, t: &Theme, text: &mut TextRenderer) -> (i32, i32) {
        let right = self.buttons(t).map_or(self.rect.right(), |b| b.prev.x - t.mm(2.7));
        (text.width(&self.title, t.text.page_title.style).ceil() as i32, right - self.rect.x)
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
        let (back, on) = self.ends();
        draw_page_button(cx, b.prev, Icon::ChevronLeft, self.prev.is_down(), back);
        draw_page_button(cx, b.next, Icon::ChevronRight, self.next.is_down(), on);
        if let Some(dates) = &self.dates {
            let room = b.count.inset_xy(self.dates_gap(t), 0);
            let style = dates_style(cx.text, &dates.label, room.w, t);
            cx.label(&dates.label, style, INK, room, HAlign::Center);
            return;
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

/// What is drawn of a button in the header's row: lower than the `area` a
/// finger can hit.
pub fn page_button_fill(area: Rect, t: &Theme) -> Rect {
    area.inset_xy(0, t.mm(1.0))
}

/// A gray button in the header's row, `area` being what a finger can hit; gray
/// too in its picture when it has nowhere to go.
pub fn draw_page_button(cx: &mut DrawCx, area: Rect, icon: Icon, down: bool, on: bool) {
    let t = cx.theme;
    let fill = page_button_fill(area, t);
    cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, if down { INK_FILL } else { BAR });
    let ink = match (down, on) {
        (true, _) => PAPER,
        (false, true) => INK,
        (false, false) => INK_OFF,
    };
    if down {
        cx.hint(fill, RefreshMode::Fast);
    }
    cx.icon(icon, fill, t.sizes.icon_small, ink);
}

/// Dates across two months, "28 Dec – 3 Jan", are a little too long for the
/// room between the arrows, and then smaller.
pub fn dates_style(text: &mut TextRenderer, label: &str, room: i32, t: &Theme) -> LineStyle {
    let style = t.text.detail;
    LineStyle { style: shrink_to(text, label, style.style, room, 0.8), ..style }
}

/// Room for the dates between the arrows: 196 px at 300 dpi. The arrows stay
/// where they are from one week to the next.
pub fn dates_w(t: &Theme) -> i32 {
    t.mm(16.6)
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
        // Dates have the arrows of their own ends, and aren't a button.
        h.dates = Some(Dates::new("21 – 27 Dec".into(), true, false));
        let mut tap = |x: i32| {
            let p = Point::new(x, 103);
            h.on_gesture(&Gesture::Down(p), &t);
            h.on_gesture(&Gesture::Tap(p), &t)
        };
        assert_eq!(tap(833), Some(HeaderEvent::Step { later: false }));
        assert_eq!((tap(985), tap(next)), (None, None));
        // A count of the page's own stands where the count does.
        h.dates = Some(Dates::of_pages("3".into(), true, false));
        h.on_gesture(&Gesture::Down(Point::new(prev, 103)), &t);
        assert_eq!(h.on_gesture(&Gesture::Tap(Point::new(prev, 103)), &t), Some(HeaderEvent::Step { later: false }));
    }
}
