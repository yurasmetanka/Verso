//! The buttons of the redesign's panels: white on `BAR`, black when on.
//!
//! - an action or quick setting: the icon above its label, which takes two
//!   lines where one has no room;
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
use crate::ui::gesture::Gesture;
use crate::ui::press::{Held, Look, Target};
use crate::ui::theme::{INK, INK_FILL, INK_OFF, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::button::shrink_to;

/// Between the icon and the label of a tile alone in its row.
const WIDE_GAP_MM: f32 = 1.7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Stacked(Icon),
    Wide(Icon),
    /// Like `Wide`, with a small icon.
    Small(Icon),
    /// Like `Wide`, a small icon after the label.
    Leading(Icon),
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
    /// Drawn gray: it has nowhere to go, or not yet. A press doesn't show on
    /// it, unless it `says_why`.
    pub dimmed: bool,
    /// A tap says why it is gray.
    pub says_why: bool,
    /// Holding it goes on doing what a tap does.
    pub repeats: bool,
    /// What it is for is off: gray, but still marked when chosen, for when it
    /// is on again.
    pub idle: bool,
    /// A dot at its icon: something waits behind it.
    pub dot: bool,
    /// What it is filled with when off: white, on a panel.
    pub ground: u8,
    rect: Rect,
    /// Where touches count, when that is more than what is drawn.
    reach: Option<Rect>,
    press: Press,
}

impl Tile {
    /// The width its shortest label needs and the one it has, for
    /// `screens/fit_tests.rs`.
    #[cfg(test)]
    pub fn label_fit(&self, t: &Theme, text: &mut TextRenderer) -> (i32, i32) {
        let label = self.labels.last().map_or("", String::as_str);
        let style = &t.text;
        let (fitted, lines) = match self.shape {
            Shape::Stacked(_) => stacked_lines(text, label, style.tile_label, self.rect, t),
            Shape::Wide(_) | Shape::Small(_) | Shape::Leading(_) => {
                let room = self.wide_room(self.rect.w, t);
                let style = choice_lines(text, label, style.tile_wide.style, room, t).0;
                return (text.width(label, style).ceil() as i32, room);
            }
            _ => choice_lines(text, label, style.option.style, self.rect.w, t),
        };
        let longest = lines.into_iter().map(|line| text.width(line, fitted).ceil() as i32).max();
        (longest.unwrap_or(0), self.rect.w)
    }

    /// Whether the label of a tile alone in its row has room at its full size
    /// in a tile `w` wide.
    pub fn has_room(&self, text: &mut TextRenderer, w: i32, t: &Theme) -> bool {
        let label = self.labels.first().map_or("", String::as_str);
        text.width(label, t.text.tile_wide.style) <= self.wide_room(w, t) as f32
    }

    /// The room for the label beside the icon in a tile `w` wide.
    fn wide_room(&self, w: i32, t: &Theme) -> i32 {
        (w - 2 * t.sizes.gap - self.side_icon(t) - t.mm(WIDE_GAP_MM)).max(0)
    }

    /// The width with which the label of a tile with its icon beside it just
    /// has room.
    pub fn wide_width(&self, text: &mut TextRenderer, t: &Theme) -> i32 {
        let label = self.labels.first().map_or("", String::as_str);
        let w = text.width(label, t.text.tile_wide.style).ceil() as i32;
        w + 2 * t.sizes.gap + self.side_icon(t) + t.mm(WIDE_GAP_MM)
    }

    /// The size of the icon beside the label.
    fn side_icon(&self, t: &Theme) -> i32 {
        if matches!(self.shape, Shape::Small(_) | Shape::Leading(_)) { t.sizes.icon_small } else { t.sizes.icon }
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
            says_why: false,
            repeats: false,
            idle: false,
            dot: false,
            ground: PAPER,
            rect: Rect::default(),
            reach: None,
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

    /// `wide` with a small icon.
    pub fn small(icon: Icon, label: impl Into<String>) -> Self {
        Self::with_shape(Shape::Small(icon), label)
    }

    /// A tile alone in its row that leads to what its label names.
    pub fn leading(label: impl Into<String>, icon: Icon) -> Self {
        Self::with_shape(Shape::Leading(icon), label)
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

    /// Takes touches in all of `area`: for a low tile by the screen's edge.
    pub fn reach(&mut self, area: Rect) {
        self.reach = Some(area);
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
        self.press.on_gesture(g, self.reach.unwrap_or(self.rect))
    }

    /// Whether a touch ended as a tap on it, a slow one too.
    pub fn tapped(&mut self, g: &Gesture) -> bool {
        matches!(self.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd))
    }

    /// Takes over the touch under way on `other`, the same tile in a panel
    /// laid out again.
    pub fn keep_press(&mut self, other: &Tile) {
        self.press = other.press;
    }

    fn is_dark(&self) -> bool {
        !self.waiting && self.on
    }

    /// The gray of what is on it, for a screen that draws that itself on a
    /// tile without a label.
    pub fn ink(&self) -> u8 {
        match () {
            _ if self.is_dark() => PAPER,
            _ if self.dimmed || self.idle => INK_OFF,
            _ => INK,
        }
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let radius = t.sizes.radius_tile as f32;
        let fill = match self.is_dark() {
            true if self.idle => INK_OFF,
            true => INK_FILL,
            false => self.ground,
        };
        let ink = self.ink();
        cx.canvas.fill_rounded_rect(self.rect, radius, fill);
        if self.waiting {
            cx.canvas.stroke_dashed_rounded_rect(self.rect, radius, t.border as f32, t.mm(1.2) as f32, INK_SOFT);
        }
        if !self.waiting && (!self.dimmed || self.says_why || self.repeats && self.press.is_down()) {
            let held = if self.repeats { Held::Repeats } else { Held::Once };
            let hit = self.reach.unwrap_or(self.rect);
            cx.targets.push(Target::new(hit, Look::Inverted, self.rect, t.sizes.radius_tile).held(held));
        }
        match self.shape {
            Shape::Stacked(icon) => {
                let name = t.text.tile_label;
                let label = first_fitting(cx.text, &self.labels, name.style, self.rect.w - 2 * t.sizes.gap);
                let (style, lines) = stacked_lines(cx.text, label, name, self.rect, t);
                let (gap, line) = stacked_spacing(lines.len(), name.line, t);
                let at = draw_stacked(cx, self.rect, Some(icon), &lines, LineStyle { style, line }, gap, ink);
                self.draw_dot(cx, at, fill, ink);
            }
            Shape::Wide(icon) => {
                let at = self.draw_wide(cx, icon, ink);
                self.draw_dot(cx, at, fill, ink);
            }
            Shape::Small(icon) | Shape::Leading(icon) => {
                self.draw_wide(cx, icon, ink);
            }
            Shape::Bare(icon) => cx.icon(icon, self.rect, t.sizes.icon, ink),
            Shape::Swatch(tint) => cx.swatch(self.rect.center_box(t.sizes.icon, t.sizes.icon), tint, ink),
            Shape::Choice => self.draw_choice(cx, ink),
        }
    }

    /// The label alone: smaller where it doesn't fit, down to `CHOICE_LEAST_MM`,
    /// and then on two lines.
    fn draw_choice(&self, cx: &mut DrawCx, ink: u8) {
        let t = cx.theme;
        let option = t.text.option;
        let label = first_fitting(cx.text, &self.labels, option.style, self.rect.w);
        let (style, lines) = choice_lines(cx.text, label, option.style, self.rect.w, t);
        let line = if lines.len() > 1 { option.line * 9 / 10 } else { option.line };
        let top = self.rect.y + (self.rect.h - line * lines.len() as i32) / 2;
        for (y, text) in (top..).step_by(line.max(1) as usize).zip(lines) {
            let rect = Rect::new(self.rect.x, y, self.rect.w, line);
            cx.label(text, LineStyle { style, line }, ink, rect, HAlign::Center);
        }
    }

    fn draw_dot(&self, cx: &mut DrawCx, icon: Rect, fill: u8, ink: u8) {
        if self.dot {
            draw_dot(cx, icon, fill, ink);
        }
    }

    /// The icon and its label side by side, centred together, the label smaller
    /// where it doesn't fit. Where the icon went.
    fn draw_wide(&self, cx: &mut DrawCx, icon: Icon, ink: u8) -> Rect {
        let t = cx.theme;
        let (size, gap, style) = (self.side_icon(t), t.mm(WIDE_GAP_MM), t.text.tile_wide);
        let room = self.wide_room(self.rect.w, t);
        let label = first_fitting(cx.text, &self.labels, style.style, room);
        let style = LineStyle { style: choice_lines(cx.text, label, style.style, room, t).0, ..style };
        let w = (cx.text.width(label, style.style).ceil() as i32).min(room);
        let x = self.rect.x + (self.rect.w - size - gap - w) / 2;
        let after = matches!(self.shape, Shape::Leading(_));
        let (icon_x, text_x) = if after { (x + w + gap, x) } else { (x, x + size + gap) };
        let at = Rect::new(icon_x, self.rect.y + (self.rect.h - size) / 2, size, size);
        cx.icon(icon, at, size, ink);
        cx.label(label, style, ink, Rect::new(text_x, self.rect.y, w, self.rect.h), HAlign::Left);
        at
    }
}

/// The smallest text of a choice, 24 px at 300 dpi.
pub const CHOICE_LEAST_MM: f32 = 2.03;

/// A choice's label in `width`: on one line, smaller where it must be, or on
/// two at the smallest size.
pub(crate) fn choice_lines<'a>(
    text: &mut TextRenderer,
    label: &'a str,
    style: TextStyle,
    width: i32,
    t: &Theme,
) -> (TextStyle, Vec<&'a str>) {
    if text.width(label, style) <= width as f32 {
        return (style, vec![label]);
    }
    let least = (t.mm(CHOICE_LEAST_MM) as f32 / style.size).min(1.0);
    let style = shrink_to(text, label, style, width - 2 * t.mm(0.3), least);
    if text.width(label, style) <= width as f32 {
        return (style, vec![label]);
    }
    (style, two_lines(text, label, style).unwrap_or_else(|| vec![label]))
}

/// `label` on two lines, where the longer of them is shortest. None for a
/// single word.
fn two_lines<'a>(text: &mut TextRenderer, label: &'a str, style: TextStyle) -> Option<Vec<&'a str>> {
    let halves = label.match_indices(' ').map(|(i, _)| [&label[..i], &label[i + 1..]]);
    let longest = |text: &mut TextRenderer, [a, b]: [&str; 2]| text.width(a, style).max(text.width(b, style));
    halves.min_by(|&a, &b| longest(text, a).total_cmp(&longest(text, b))).map(Vec::from)
}

/// A name under the icon of the tile `rect`: in its full size, on one line with
/// a gap at both sides or else on two. It gets smaller only where that doesn't
/// help: a single word wider than the tile, or a tile too low for two lines.
fn stacked_lines<'a>(
    text: &mut TextRenderer,
    label: &'a str,
    name: LineStyle,
    rect: Rect,
    t: &Theme,
) -> (TextStyle, Vec<&'a str>) {
    let (style, gap) = (name.style, t.sizes.gap);
    if text.width(label, style) <= (rect.w - 2 * gap) as f32 {
        return (style, vec![label]);
    }
    let (between, line) = stacked_spacing(2, name.line, t);
    let is_high = t.sizes.icon + between + 2 * line <= rect.h;
    let lines = if is_high { two_lines(text, label, style) } else { None }.unwrap_or_else(|| vec![label]);
    let smallest = lines.iter().map(|line| stacked_style(text, line, style, rect.w, gap));
    (smallest.min_by(|a, b| a.size.total_cmp(&b.size)).unwrap_or(style), lines)
}

/// Between a tile's icon and its name, and the height of each of the name's
/// `lines`: closer together for two.
fn stacked_spacing(lines: usize, line: i32, t: &Theme) -> (i32, i32) {
    if lines > 1 { (t.sizes.gap / 2, line * 9 / 10) } else { (t.sizes.gap, line) }
}

/// An icon with the `lines` of its label under it, centred together in `rect`:
/// a tile, or a button of the bottom bar. Where the icon went, or where
/// something else goes in its place.
pub(super) fn draw_stacked(
    cx: &mut DrawCx,
    rect: Rect,
    icon: Option<Icon>,
    lines: &[&str],
    style: LineStyle,
    gap: i32,
    ink: u8,
) -> Rect {
    let size = cx.theme.sizes.icon;
    let y = rect.y + (rect.h - size - gap - style.line * lines.len() as i32) / 2;
    let at = Rect::new(rect.x + (rect.w - size) / 2, y, size, size);
    if let Some(icon) = icon {
        cx.icon(icon, at, size, ink);
    }
    let over = cx.theme.sizes.gap / 2;
    for (y, line) in (at.bottom() + gap..).step_by(style.line.max(1) as usize).zip(lines) {
        // Two lines are closer than their letters are high: with only its own
        // height, a line would lose the tails of "g" and "p".
        let whole = Rect::new(rect.x, y - over, rect.w, style.line + 2 * over);
        cx.label(line, style, ink, whole, HAlign::Center);
    }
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

/// The one of `tiles` that was tapped. One that is off takes no touch.
pub fn tapped_tile<'a, T>(tiles: impl Iterator<Item = (T, &'a mut Tile)>, g: &Gesture) -> Option<T> {
    let mut chosen = None;
    for (what, tile) in tiles.filter(|(_, tile)| !tile.dimmed) {
        if tile.tapped(g) {
            chosen = Some(what);
        }
    }
    chosen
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
    fn a_choice_too_long_for_its_tile_gets_smaller_and_then_two_lines() {
        let (mut text, t) = (TextRenderer::new(), Theme::for_dpi(300));
        let mut lines = |label, width| {
            let (style, lines) = choice_lines(&mut text, label, t.text.option.style, width, &t);
            (style.size, lines.join("/"))
        };
        let full = t.text.option.style.size;
        assert_eq!(lines("Indent", 133), (full, "Indent".into()));
        let (size, one) = lines("Com espaço", 150);
        assert!(size < full && size >= 24.0 && one == "Com espaço", "{size} {one}");
        assert_eq!(lines("Avec un long espace", 133), (24.0, "Avec un/long espace".into()));
    }

    #[test]
    fn a_name_without_room_beside_it_takes_two_lines_in_its_full_size() {
        let (mut text, t) = (TextRenderer::new(), Theme::for_dpi(300));
        let full = t.text.tile_label.style.size;
        let mut lines = |label, h| {
            let (style, lines) = stacked_lines(&mut text, label, t.text.tile_label, Rect::new(0, 0, 156, h), &t);
            (style.size == full, lines.join("/"))
        };
        assert_eq!(lines("New folder", t.sizes.tile_h_quick), (true, "New/folder".into()), "only 2 px beside it");
        assert_eq!(lines("Dark", t.sizes.tile_h_quick), (true, "Dark".into()));
        assert_eq!(lines("Swipe flash", t.sizes.tile_h_quick), (true, "Swipe/flash".into()));
        assert_eq!(lines("Bookmark", t.sizes.tile_h_quick), (true, "Bookmark".into()), "one word that fits");
        assert_eq!(lines("Marque-page", t.sizes.tile_h_quick), (false, "Marque-page".into()), "and one that doesn't");
        assert_eq!(lines("Supprimer la note", t.sizes.tile_h_quick), (true, "Supprimer/la note".into()));
        assert_eq!(lines("Swipe flash", 100), (false, "Swipe flash".into()), "too low for two");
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
