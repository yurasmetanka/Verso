//! The buttons of the redesign's panels: white on `BAR`, black when on.
//!
//! - an action or quick setting: the icon above its label;
//! - one alone in its row: full width, the icon beside its label;
//! - a choice: only its label;
//! - an arrow: only its icon;
//! - a highlight colour: only a square of it.
//!
//! A press inverts the tile, as it does every button. A tile that waits (Wi-Fi
//! turning on) has a dashed outline and takes no touches. Switching a tile
//! changes its colour, never its size, its place or the weight of its label.

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextRenderer, TextStyle, Tint};
use crate::platform::RefreshMode;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_FILL, INK_OFF, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::button::shrink_to;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Stacked(Icon),
    Wide(Icon),
    Choice,
    Bare(Icon),
    Swatch(Tint),
}

pub struct Tile {
    shape: Shape,
    /// The label, longest form first: the first that fits shows.
    labels: Vec<String>,
    /// Switched on, or chosen.
    pub on: bool,
    /// Switching: touches do nothing.
    pub waiting: bool,
    /// Drawn gray: it has nowhere to go, or not yet. It still takes touches,
    /// for tiles that say why.
    pub dimmed: bool,
    /// A dot at its icon: something waits behind it.
    pub dot: bool,
    rect: Rect,
    press: Press,
}

impl Tile {
    /// The width its shortest label needs and the one it has, for
    /// `screens/fit_tests.rs`.
    #[cfg(test)]
    pub fn label_fit(&self, t: &Theme, text: &mut TextRenderer) -> (i32, i32) {
        let label = self.labels.last().map_or("", String::as_str);
        let (s, style) = (&t.sizes, &t.text);
        let (style, room) = match self.shape {
            Shape::Stacked(_) => (stacked_style(text, label, style.tile_label.style, self.rect.w, s.gap), self.rect.w),
            Shape::Wide(_) => (style.tile_wide.style, self.rect.w - 2 * s.gap - s.icon - t.mm(1.7)),
            _ => (style.option.style, self.rect.w),
        };
        (text.width(label, style).ceil() as i32, room)
    }

    /// How wide a choice that isn't in a panel is, with room beside its label.
    pub fn choice_width(&self, text: &mut TextRenderer, t: &Theme) -> i32 {
        let label = self.labels.first().map_or("", String::as_str);
        text.width(label, t.text.option.style).ceil() as i32 + 2 * t.mm(3.0)
    }

    fn with_shape(shape: Shape, label: impl Into<String>) -> Self {
        Self {
            shape,
            labels: vec![label.into()],
            on: false,
            waiting: false,
            dimmed: false,
            dot: false,
            rect: Rect::default(),
            press: Press::default(),
        }
    }

    pub fn new(icon: Icon, label: impl Into<String>) -> Self {
        Self::with_shape(Shape::Stacked(icon), label)
    }

    /// A tile alone in its row.
    pub fn wide(icon: Icon, label: impl Into<String>) -> Self {
        Self::with_shape(Shape::Wide(icon), label)
    }

    /// A choice in a list of them: no icon.
    pub fn choice(label: impl Into<String>) -> Self {
        Self::with_shape(Shape::Choice, label)
    }

    /// An icon with no label: an arrow.
    pub fn icon(icon: Icon) -> Self {
        Self::with_shape(Shape::Bare(icon), "")
    }

    /// A highlight colour.
    pub fn swatch(tint: Tint) -> Self {
        Self::with_shape(Shape::Swatch(tint), "")
    }

    /// A shorter label for where the ones before it don't fit.
    pub fn or_short(mut self, label: impl Into<String>) -> Self {
        self.labels.push(label.into());
        self
    }

    pub fn switched(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn place(&mut self, rect: Rect) {
        self.rect = rect;
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    #[cfg(test)]
    pub fn label(&self) -> &str {
        &self.labels[0]
    }

    pub fn is_pressed(&self) -> bool {
        self.press.is_down() && !self.waiting
    }

    /// A tap, or a hold for tiles that open something on one.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<PressEvent> {
        if self.waiting {
            // A press under way must not act once the wait is over.
            self.press = Press::default();
            return None;
        }
        self.press.on_gesture(g, self.rect)
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let radius = t.sizes.radius_tile as f32;
        let pressed = self.is_pressed();
        let dark = !self.waiting && self.on != pressed;
        let (fill, ink) = if dark { (INK_FILL, PAPER) } else { (PAPER, if self.dimmed { INK_OFF } else { INK }) };
        cx.canvas.fill_rounded_rect(self.rect, radius, fill);
        if self.waiting {
            cx.canvas.stroke_dashed_rounded_rect(self.rect, radius, t.border as f32, t.mm(1.2) as f32, INK_SOFT);
        }
        if pressed {
            cx.hint(self.rect, RefreshMode::Fast);
        }
        match self.shape {
            Shape::Stacked(icon) => {
                let at =
                    draw_stacked(cx, self.rect, icon, &self.labels, t.text.tile_label, t.sizes.gap, self.rect.w, ink);
                self.draw_dot(cx, at, fill, ink);
            }
            Shape::Wide(icon) => {
                let at = self.draw_wide(cx, icon, ink);
                self.draw_dot(cx, at, fill, ink);
            }
            Shape::Bare(icon) => cx.icon(icon, self.rect, t.sizes.icon, ink),
            Shape::Swatch(tint) => cx.swatch(self.rect.center_box(t.sizes.icon, t.sizes.icon), tint, ink),
            Shape::Choice => {
                let (option, room) = (t.text.option, self.rect.w);
                let label = first_fitting(cx.text, &self.labels, option.style, room);
                let style = stacked_style(cx.text, label, option.style, room, t.sizes.gap);
                cx.label(label, LineStyle { style, ..option }, ink, self.rect, HAlign::Center);
            }
        }
    }

    fn draw_dot(&self, cx: &mut DrawCx, icon: Rect, fill: u8, ink: u8) {
        if self.dot {
            draw_dot(cx, icon, fill, ink);
        }
    }

    /// The icon and its label side by side, centred together. Where the icon
    /// went.
    fn draw_wide(&self, cx: &mut DrawCx, icon: Icon, ink: u8) -> Rect {
        let t = cx.theme;
        let (size, gap, style) = (t.sizes.icon, t.mm(1.7), t.text.tile_wide);
        let room = (self.rect.w - 2 * t.sizes.gap - size - gap).max(0);
        let label = first_fitting(cx.text, &self.labels, style.style, room);
        let w = (cx.text.width(label, style.style).ceil() as i32).min(room);
        let x = self.rect.x + (self.rect.w - size - gap - w) / 2;
        let at = Rect::new(x, self.rect.y + (self.rect.h - size) / 2, size, size);
        cx.icon(icon, at, size, ink);
        cx.label(label, style, ink, Rect::new(x + size + gap, self.rect.y, w, self.rect.h), HAlign::Left);
        at
    }
}

/// An icon with a one-line label under it, centred together in `rect`: a
/// tile, or a button of the bottom bar. `room` is the label's width. Where the
/// icon went.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_stacked(
    cx: &mut DrawCx,
    rect: Rect,
    icon: Icon,
    labels: &[String],
    style: LineStyle,
    gap: i32,
    room: i32,
    ink: u8,
) -> Rect {
    let size = cx.theme.sizes.icon;
    let y = rect.y + (rect.h - size - gap - style.line) / 2;
    let at = Rect::new(rect.x + (rect.w - size) / 2, y, size, size);
    cx.icon(icon, at, size, ink);
    let label = first_fitting(cx.text, labels, style.style, room);
    let line = Rect::new(rect.x + (rect.w - room) / 2, y + size + gap, room, style.line);
    let style = LineStyle { style: stacked_style(cx.text, label, style.style, room, gap), ..style };
    cx.label(label, style, ink, line, HAlign::Center);
    at
}

/// The dot at the corner of an icon (`icon`, its square) for something that
/// waits behind it. A ring of the button's own `fill` keeps it apart from the
/// icon's lines.
pub fn draw_dot(cx: &mut DrawCx, icon: Rect, fill: u8, ink: u8) {
    let t = cx.theme;
    let r = t.mm(0.9) as f32;
    let (x, y) = (icon.right() as f32 - r * 0.4, icon.y as f32 + r * 0.4);
    cx.canvas.fill_circle(x, y, r + t.hairline as f32 * 2.0, fill);
    cx.canvas.fill_circle(x, y, r, ink);
}

/// `style` for a label alone on its line: smaller, down to 80%, where a translation has
/// no form that fits (French "Marque-page").
pub fn stacked_style(text: &mut TextRenderer, label: &str, style: TextStyle, room: i32, gap: i32) -> TextStyle {
    if text.width(label, style) <= room as f32 { style } else { shrink_to(text, label, style, room - gap, 0.8) }
}

/// The first of `forms` (longest first) that fits `width` on one line; the
/// last when none does. This replaces shrinking and cutting text wherever the
/// redesign has a shorter way to say it.
pub fn first_fitting<'a>(text: &mut TextRenderer, forms: &'a [String], style: TextStyle, width: i32) -> &'a str {
    let fits = forms.iter().find(|f| text.width(f, style) <= width as f32);
    fits.or(forms.last()).map_or("", String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;

    #[test]
    fn a_waiting_tile_takes_no_touches_and_drops_a_held_one() {
        let mut tile = Tile::new(Icon::Wifi, "Wi-Fi");
        tile.place(Rect::new(0, 0, 156, 136));
        let p = Point::new(80, 60);
        tile.on_gesture(&Gesture::Down(p));
        assert!(tile.is_pressed());
        tile.waiting = true;
        assert!(!tile.is_pressed());
        assert_eq!(tile.on_gesture(&Gesture::Move(p)), None);
        // The switch finished while the finger was still down.
        tile.waiting = false;
        assert_eq!(tile.on_gesture(&Gesture::Tap(p)), None);
        tile.on_gesture(&Gesture::Down(p));
        assert_eq!(tile.on_gesture(&Gesture::Tap(p)), Some(PressEvent::Tap));
    }

    #[test]
    fn the_longest_label_that_fits_shows() {
        let mut text = TextRenderer::new();
        let style = Theme::for_dpi(300).text.nav_label.style;
        let forms = ["4h 40m of 4h 45m", "4h 40m/4h 45m", "98%"].map(String::from);
        let mut shown = |width| first_fitting(&mut text, &forms, style, width).to_owned();
        assert_eq!(shown(263), "4h 40m of 4h 45m", "the English form fits its button");
        assert_eq!(shown(220), "4h 40m/4h 45m");
        assert_eq!(shown(100), "98%");
        assert_eq!(shown(10), "98%", "the last form has to do");
        assert_eq!(first_fitting(&mut text, &[], style, 100), "");
    }
}
