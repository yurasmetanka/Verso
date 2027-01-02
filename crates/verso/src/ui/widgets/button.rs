//! A screen's main button, black with a label, and icon-only buttons. Only pages
//! that aren't redesigned use them: the others have tiles (`tile`).
//! Pressed means inverted (`ui/press.rs`); it acts when the finger lifts.

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextRenderer, TextStyle};
use crate::ui::gesture::Gesture;
use crate::ui::press::Look;
use crate::ui::theme::{INK, INK_FILL, INK3, LINE, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press};

/// The style and side padding for a button label in a button `width` wide.
/// A label that doesn't fit first gives up some padding, then shrinks to
/// 85% (four buttons on a 6" screen), before it's cut short.
pub fn fit_label(
    text: &mut TextRenderer,
    label: &str,
    mut style: TextStyle,
    width: i32,
    t: &Theme,
) -> (TextStyle, i32) {
    let w = text.width(label, style);
    let mut pad = t.mm(2.0);
    if w > (width - 2 * pad) as f32 {
        pad = t.mm(1.0);
        style = shrink_to_fit(text, label, style, width - 2 * pad);
    }
    (style, pad)
}

/// `style`, shrunk to at most 85% so `label` fits `width`, as button
/// labels are; past that the label is cut short.
pub fn shrink_to_fit(text: &mut TextRenderer, label: &str, style: TextStyle, width: i32) -> TextStyle {
    shrink_to(text, label, style, width, 0.85)
}

/// [`shrink_to_fit`] down to `least` of the size.
pub fn shrink_to(text: &mut TextRenderer, label: &str, mut style: TextStyle, width: i32, least: f32) -> TextStyle {
    let fit = width as f32 / text.width(label, style).max(1.0);
    if fit < 1.0 {
        style.size = (style.size * fit.max(least)).floor();
    }
    style
}

pub struct Button {
    pub label: String,
    pub enabled: bool,
    rect: Rect,
    hit: Rect,
    press: Press,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            rect: Rect::default(),
            hit: Rect::default(),
            press: Press::default(),
        }
    }

    pub fn place(&mut self, rect: Rect, theme: &Theme) {
        self.rect = rect;
        self.hit = rect.at_least(theme.target, theme.target);
    }

    pub fn is_pressed(&self) -> bool {
        self.press.is_down()
    }

    /// True when the button was tapped (or long-pressed and released).
    pub fn on_gesture(&mut self, g: &Gesture) -> bool {
        if !self.enabled {
            // A press that was under way must not outlive being disabled.
            self.press = Press::default();
            return false;
        }
        self.press.tapped(g, self.hit)
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let (r, radius) = (self.rect, t.radius);
        let fg = if self.enabled {
            cx.canvas.fill_rounded_rect(r, radius, INK_FILL);
            cx.tap(self.hit, Look::Outlined(t.border), r, radius as i32);
            PAPER
        } else {
            cx.canvas.stroke_rounded_rect(r, radius, t.border as f32, LINE);
            INK3
        };
        let (style, pad) = fit_label(cx.text, &self.label, t.button.gray(fg), r.w, t);
        cx.line(&self.label, style, r.inset_xy(pad, 0), HAlign::Center);
    }
}

/// A 5 mm icon in a 9 mm touch target.
pub struct IconButton {
    pub icon: Icon,
    rect: Rect,
    press: Press,
}

impl IconButton {
    pub fn new(icon: Icon) -> Self {
        Self { icon, rect: Rect::default(), press: Press::default() }
    }

    pub fn is_pressed(&self) -> bool {
        self.press.is_down()
    }

    /// Places a target-sized button centred on `center`.
    pub fn place_at(&mut self, center: crate::geom::Point, theme: &Theme) {
        self.rect = Rect::centered(center, theme.target, theme.target);
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> bool {
        self.press.tapped(g, self.rect)
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        cx.tap(self.rect, Look::Inverted, self.rect, cx.theme.radius as i32);
        cx.icon(self.icon, self.rect, cx.theme.icon, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;

    #[test]
    fn button_clicks_on_lift_not_on_touch() {
        let theme = Theme::for_dpi(300);
        let mut b = Button::new("Continue");
        b.place(Rect::new(0, 0, 400, 118), &theme);
        let p = Point::new(200, 50);
        assert!(!b.on_gesture(&Gesture::Down(p)));
        assert!(b.is_pressed());
        assert!(b.on_gesture(&Gesture::Tap(p)));
        assert!(!b.is_pressed());
    }

    #[test]
    fn swiping_off_a_button_doesnt_click() {
        let theme = Theme::for_dpi(300);
        let mut b = Button::new("Continue");
        b.place(Rect::new(0, 0, 400, 118), &theme);
        b.on_gesture(&Gesture::Down(Point::new(200, 50)));
        b.on_gesture(&Gesture::Move(Point::new(600, 50)));
        assert!(!b.on_gesture(&Gesture::Cancel(Point::new(600, 50))));
    }

    #[test]
    fn disabling_mid_press_drops_the_press() {
        let theme = Theme::for_dpi(300);
        let mut b = Button::new("Go");
        b.place(Rect::new(0, 0, 400, 118), &theme);
        let p = Point::new(200, 50);
        b.on_gesture(&Gesture::Down(p));
        assert!(b.is_pressed());
        b.enabled = false;
        // The next touch's Down arrives while disabled.
        b.on_gesture(&Gesture::Down(Point::new(900, 50)));
        assert!(!b.is_pressed());
        b.enabled = true;
        assert!(!b.on_gesture(&Gesture::Tap(Point::new(900, 50))), "no ghost tap");
    }

    #[test]
    fn small_buttons_get_a_full_size_touch_target() {
        let theme = Theme::for_dpi(300);
        let mut b = Button::new("Ok");
        b.place(Rect::new(100, 100, 60, 40), &theme);
        // 40 px tall, but a finger 30 px below the top edge still hits it.
        b.on_gesture(&Gesture::Down(Point::new(130, 70)));
        assert!(b.on_gesture(&Gesture::Tap(Point::new(130, 70))));
    }
}
