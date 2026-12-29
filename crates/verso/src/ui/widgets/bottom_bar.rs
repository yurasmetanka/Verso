//! The bottom bar of the redesign: buttons that share its width, the open one
//! white, and room for a strip (the current book) above them. Home's has four;
//! an open book's (`screens::book_page`) leaves out what the book doesn't have.
//! Library's while selecting and moving has actions (`screens::books`).
//!
//! A button never changes size and its label never shrinks: give a label that
//! varies (today's reading) its shorter forms, and the first that fits shows.

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::platform::RefreshMode;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{BAR, INK, INK_FILL, INK_OFF, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::tile::{draw_stacked, first_fitting, stacked_style};

pub struct NavButton {
    pub icon: Icon,
    /// The label, longest form first.
    pub labels: Vec<String>,
    /// Gray, and takes no touches: there is nothing for it to act on.
    pub off: bool,
    /// White: what it switches is on, on a bar that isn't of places.
    pub on: bool,
    /// In place of the icon: "2×".
    pub value: Option<String>,
    rect: Rect,
    press: Press,
}

impl NavButton {
    pub fn new(icon: Icon, labels: Vec<String>) -> Self {
        Self { icon, labels, off: false, on: false, value: None, rect: Rect::default(), press: Press::default() }
    }

    pub fn place(&mut self, rect: Rect) {
        self.rect = rect;
    }

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn is_pressed(&self) -> bool {
        self.press.is_down()
    }

    /// True when it was tapped.
    pub fn on_gesture(&mut self, g: &Gesture) -> bool {
        if self.off {
            self.press = Press::default();
            return false;
        }
        matches!(self.press.on_gesture(g, self.rect), Some(PressEvent::Tap | PressEvent::LongPressEnd))
    }

    /// The room its label has: it keeps clear of the rounded sides.
    pub fn label_width(&self, t: &Theme) -> i32 {
        self.rect.w - 2 * t.sizes.gap
    }

    /// `open`: white, for the page that is on.
    pub fn draw(&self, cx: &mut DrawCx, open: bool) {
        let t = cx.theme;
        let pressed = self.press.is_down();
        let fill = if pressed { Some(INK_FILL) } else { (open || self.on).then_some(PAPER) };
        if let Some(fill) = fill {
            cx.canvas.fill_rounded_rect(self.rect, t.sizes.radius_tile as f32, fill);
        }
        if pressed {
            cx.hint(self.rect, RefreshMode::Fast);
        }
        let ink = match (pressed, self.off) {
            (true, _) => PAPER,
            (false, true) => INK_OFF,
            (false, false) => INK,
        };
        let room = self.label_width(t);
        let icon = self.value.is_none().then_some(self.icon);
        let (name, gap) = (t.text.nav_label, t.mm(0.7));
        let label = first_fitting(cx.text, &self.labels, name.style, room);
        let name = LineStyle { style: stacked_style(cx.text, label, name.style, room, gap), ..name };
        let at = draw_stacked(cx, self.rect, icon, &[label], name, gap, ink);
        if let Some(value) = &self.value {
            let line = Rect { x: self.rect.x, w: self.rect.w, ..at };
            cx.label(value, t.text.level_small, ink, line, HAlign::Center);
        }
    }
}

pub struct BottomBar {
    pub buttons: Vec<NavButton>,
    /// The page the bar is on.
    pub open: Option<usize>,
    rect: Rect,
    strip: Option<Rect>,
}

impl BottomBar {
    pub fn new(buttons: impl Into<Vec<NavButton>>, open: Option<usize>) -> Self {
        Self { buttons: buttons.into(), open, rect: Rect::default(), strip: None }
    }

    /// Places the bar across the bottom of `screen`, taller when it also
    /// holds a strip.
    pub fn place(&mut self, screen: Rect, strip: bool, t: &Theme) {
        let s = &t.sizes;
        self.rect = screen.split_bottom(if strip { s.reading_bar_h } else { s.nav_bar_h }).0;
        let inner = self.rect.inset_xy(s.pad_panel, 0);
        let edge = t.mm(1.2);
        self.strip = strip.then(|| Rect::new(inner.x, self.rect.y + edge, inner.w, s.strip_h));
        let row = match self.strip {
            Some(_) => Rect::new(inner.x, self.rect.bottom() - edge - s.nav_h, inner.w, s.nav_h),
            None => Rect::new(inner.x, self.rect.y + (self.rect.h - s.nav_h) / 2, inner.w, s.nav_h),
        };
        let columns = row.columns(self.buttons.len(), s.gap);
        for (button, rect) in self.buttons.iter_mut().zip(columns) {
            button.place(rect);
        }
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// Where the strip goes, when the bar has one.
    pub fn strip(&self) -> Option<Rect> {
        self.strip
    }

    /// Where button `index` is.
    #[cfg(test)]
    pub fn button_rect(&self, index: usize) -> Rect {
        self.buttons[index].rect
    }

    /// The button held down.
    pub fn pressed(&self) -> Option<usize> {
        self.buttons.iter().position(NavButton::is_pressed)
    }

    /// The button tapped, the open one too.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<usize> {
        let mut tapped = None;
        for (i, b) in self.buttons.iter_mut().enumerate() {
            if b.on_gesture(g) {
                tapped = Some(i);
            }
        }
        tapped
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        cx.fill(self.rect, BAR);
        cx.page_ends(self.rect.y);
        for (i, b) in self.buttons.iter().enumerate() {
            b.draw(cx, self.open == Some(i));
        }
    }

    /// The room a label has, for choosing or checking its forms.
    #[cfg(test)]
    pub fn label_width(&self, t: &Theme) -> i32 {
        self.buttons[0].label_width(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;

    fn bar(strip: bool) -> (BottomBar, Theme) {
        let t = Theme::for_dpi(300);
        let button = |icon, label: &str| NavButton::new(icon, vec![label.into()]);
        let mut bar = BottomBar::new(
            [
                button(Icon::Home, "Home"),
                button(Icon::Library, "Library"),
                button(Icon::Search, "Search"),
                button(Icon::BarChart, "Stats"),
            ],
            Some(0),
        );
        bar.place(Rect::new(0, 0, 1236, 1648), strip, &t);
        (bar, t)
    }

    #[test]
    fn it_sits_where_the_design_puts_it() {
        let (plain, t) = bar(false);
        assert_eq!(plain.rect(), Rect::new(0, 1484, 1236, 164));
        assert_eq!(plain.buttons[0].rect, Rect::new(26, 1504, 287, 124));
        assert_eq!(plain.buttons[3].rect.right(), 1210);
        assert_eq!(plain.label_width(&t), 263);
        let (tall, _) = bar(true);
        assert_eq!(tall.rect(), Rect::new(0, 1372, 1236, 276));
        assert_eq!(tall.strip(), Some(Rect::new(26, 1386, 1184, 112)));
        assert_eq!(tall.buttons[1].rect, Rect::new(325, 1510, 287, 124));
    }

    #[test]
    fn a_tap_names_its_button() {
        let (mut bar, _) = bar(false);
        let p = Point::new(700, 1560);
        bar.on_gesture(&Gesture::Down(p));
        assert_eq!(bar.pressed(), Some(2));
        assert_eq!(bar.on_gesture(&Gesture::Tap(p)), Some(2));
        assert_eq!(bar.pressed(), None);
        bar.buttons[2].off = true;
        bar.on_gesture(&Gesture::Down(p));
        assert_eq!((bar.pressed(), bar.on_gesture(&Gesture::Tap(p))), (None, None));
    }
}
