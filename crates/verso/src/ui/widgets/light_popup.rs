//! The light's level while a slide along the page's edge changes it: a large
//! number and a bar, and under them a button with the warmth's number that
//! puts the warmth up there instead (and the light down here). It lies on the
//! page's text, so it has a white edge. It doesn't show Auto.
//!
//! Only the bar's black part and the number change while sliding. The icon
//! keeps its place whatever the number's width, so that little is refreshed.

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon};
use crate::platform::{LightRange, RefreshMode};
use crate::ui::gesture::Gesture;
use crate::ui::press::Look;
use crate::ui::theme::{BAR, INK, INK_FILL, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, LightState, Press, PressEvent};
use crate::ui::widgets::side_panel::Side;

/// One of the light's two levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightPart {
    Brightness,
    Warmth,
}

impl LightPart {
    fn other(self) -> Self {
        match self {
            Self::Brightness => Self::Warmth,
            Self::Warmth => Self::Brightness,
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Brightness => Icon::Sun,
            Self::Warmth => Icon::Flame,
        }
    }

    fn max(self, range: LightRange) -> i32 {
        let max = match self {
            Self::Brightness => range.brightness,
            Self::Warmth => range.warmth,
        };
        i32::from(max).max(1)
    }

    fn level(self, state: &LightState) -> i32 {
        match self {
            Self::Brightness => state.light.brightness.into(),
            Self::Warmth => state.light.warmth.unwrap_or(0).into(),
        }
    }
}

/// From the screen's edge to the pop-up: beside a thumb on the edge.
const FROM_EDGE_MM: f32 = 19.65;
const WIDTH_MM: f32 = 16.25;
const PAD_MM: f32 = 1.5;
/// The white edge around it.
const EDGE_MM: f32 = 1.2;
/// The part with the bar, and the button under it.
const NOW_H_MM: f32 = 52.5;
const OTHER_H_MM: f32 = 9.3;
/// Above the number and under the bar.
const NOW_PAD_MM: f32 = 2.0;
const BAR_W_MM: f32 = 5.4;
const BAR_RADIUS_MM: f32 = 1.2;
/// Between the small icon and its number.
const OTHER_GAP_MM: f32 = 0.85;

pub struct LightPopup {
    side: Side,
    /// What the bar shows and a slide changes.
    part: LightPart,
    rect: Rect,
    /// The white edge's outer side.
    outer: Rect,
    now: Rect,
    bar: Rect,
    /// None without warm LEDs.
    other: Option<Rect>,
    press: Press,
    /// The level moved in the slide under way: its changes go out fast.
    pub sliding: bool,
}

impl LightPopup {
    /// On `side` of `screen`, centred on a finger at `y` where there is room.
    pub fn new(t: &Theme, screen: Rect, side: Side, y: i32, warmth: bool) -> Self {
        let (w, pad, gap) = (t.mm(WIDTH_MM), t.mm(PAD_MM), t.sizes.gap);
        let (now_h, other_h) = (t.mm(NOW_H_MM), t.mm(OTHER_H_MM));
        let h = 2 * pad + now_h + if warmth { gap + other_h } else { 0 };
        let x = match side {
            Side::Left => screen.x + t.mm(FROM_EDGE_MM),
            Side::Right => screen.right() - t.mm(FROM_EDGE_MM) - w,
        };
        let highest = screen.y + t.sizes.margin_page;
        let lowest = (screen.bottom() - t.sizes.margin_page - h).max(highest);
        let rect = Rect::new(x, (y - h / 2).clamp(highest, lowest), w, h);
        let now = Rect::new(x + pad, rect.y + pad, w - 2 * pad, now_h);
        let top = now.y + t.mm(NOW_PAD_MM) + t.text.level_large.line + t.sizes.pad_panel;
        let bar_w = t.mm(BAR_W_MM);
        Self {
            side,
            part: LightPart::Brightness,
            rect,
            outer: rect.inset(-t.mm(EDGE_MM)),
            now,
            bar: Rect::new(now.x + (now.w - bar_w) / 2, top, bar_w, now.bottom() - t.mm(NOW_PAD_MM) - top),
            other: warmth.then(|| Rect::new(now.x, now.bottom() + gap, now.w, other_h)),
            press: Press::default(),
            sliding: false,
        }
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn part(&self) -> LightPart {
        self.part
    }

    /// All it covers, with its white edge.
    pub fn bounds(&self) -> Rect {
        self.outer
    }

    /// How far a finger slides for one level, in pixels: the bar's black part
    /// moves with it.
    pub fn level_height(&self, range: LightRange) -> f32 {
        self.bar.h as f32 / self.part.max(range) as f32
    }

    pub fn contains(&self, p: Point) -> bool {
        self.outer.contains(p)
    }

    /// Feeds a touch that began on the pop-up. True when it looks different.
    pub fn on_gesture(&mut self, g: &Gesture) -> bool {
        let Some(other) = self.other else { return false };
        let was_down = self.press.is_down();
        if let Some(PressEvent::Tap | PressEvent::LongPressEnd) = self.press.on_gesture(g, other) {
            self.part = self.part.other();
        }
        self.press.is_down() != was_down
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let Some(state) = cx.light else { return };
        let t = cx.theme;
        cx.cover_touches(self.outer);
        let (radius, tile) = (t.sizes.radius_panel, t.sizes.radius_tile as f32);
        cx.canvas.fill_rounded_rect(self.outer, (radius + t.mm(EDGE_MM)) as f32, PAPER);
        cx.canvas.fill_rounded_rect(self.rect, radius as f32, BAR);
        cx.canvas.fill_rounded_rect(self.now, tile, PAPER);

        let (max, level) = (self.part.max(state.range), self.part.level(&state));
        let style = t.text.level_large;
        let row = Rect::new(self.now.x, self.now.y + t.mm(NOW_PAD_MM), self.now.w, style.line);
        draw_level(cx, self.part, level, Some(max), row, (t.sizes.icon, t.sizes.gap, style), INK);
        self.draw_bar(cx, level, max);
        if self.sliding {
            cx.hint(self.bar, RefreshMode::Fast);
        }

        if let Some(rect) = self.other {
            cx.canvas.fill_rounded_rect(rect, tile, PAPER);
            cx.tap(rect, Look::Inverted, rect, t.sizes.radius_tile);
            let part = self.part.other();
            let look = (t.sizes.icon_small, t.mm(OTHER_GAP_MM), t.text.level_small);
            draw_level(cx, part, part.level(&state), None, rect, look, INK);
        }
    }

    /// The bar, black up to the level. Only the bar's own ends are round.
    fn draw_bar(&self, cx: &mut DrawCx, level: i32, max: i32) {
        let (bar, r) = (self.bar, cx.theme.mm(BAR_RADIUS_MM));
        let level = level.clamp(0, max);
        cx.canvas.fill_rounded_rect(bar, r as f32, if level == max { INK_FILL } else { BAR });
        if level == 0 || level == max {
            return;
        }
        // Between the round ends, so the lowest and highest levels still show.
        let h = ((bar.h * level + max / 2) / max).clamp(r, bar.h - r);
        let top = bar.bottom() - h;
        let end = bar.split_bottom(h.max(2 * r)).0;
        cx.canvas.fill_rounded_rect(end, r as f32, INK_FILL);
        cx.fill(Rect::new(bar.x, end.y, bar.w, top - end.y), BAR);
        cx.fill(Rect::new(bar.x, top, bar.w, h - r), INK_FILL);
    }
}

/// An icon and its number, centred together in `rect`. With `widest`, they
/// are centred as if the number were that one, and the icon stays put.
fn draw_level(
    cx: &mut DrawCx,
    part: LightPart,
    level: i32,
    widest: Option<i32>,
    rect: Rect,
    (icon, gap, style): (i32, i32, LineStyle),
    ink: u8,
) {
    let number = level.to_string();
    let mut width = |n: &str| cx.text.width(n, style.style).ceil() as i32;
    let w = width(&number);
    let room = widest.map_or(w, |n| width(&n.to_string()).max(w));
    let x = rect.x + (rect.w - icon - gap - room) / 2;
    cx.icon(part.icon(), Rect::new(x, rect.y, icon, rect.h), icon, ink);
    cx.label(&number, style, ink, Rect::new(x + icon + gap, rect.y, w, rect.h), HAlign::Left);
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect::new(0, 0, 1236, 1648);

    /// The design's pixels: the pop-up's place and its parts, on both sides.
    #[test]
    fn it_is_where_the_design_has_it() {
        let t = Theme::for_dpi(300);
        let p = LightPopup::new(&t, SCREEN, Side::Right, 823, true);
        assert_eq!(p.rect, Rect::new(812, 434, 192, 778));
        assert_eq!(p.outer, p.rect.inset(-14));
        assert_eq!(p.now, Rect::new(830, 452, 156, 620));
        assert_eq!(p.bar, Rect::new(876, 570, 64, 478));
        assert_eq!(p.other, Some(Rect::new(830, 1084, 156, 110)));
        assert_eq!(LightPopup::new(&t, SCREEN, Side::Left, 823, true).rect, Rect::new(232, 434, 192, 778));

        // Held near the top or the bottom it stays on the screen, and without
        // warm LEDs it ends under the bar.
        for (y, warmth) in [(0, true), (1647, true), (0, false), (1647, false)] {
            let p = LightPopup::new(&t, SCREEN, Side::Right, y, warmth);
            assert!(SCREEN.contains_rect(&p.outer), "{y}: {:?}", p.outer);
            assert_eq!(p.other.is_some(), warmth);
        }
    }

    #[test]
    fn only_its_button_shows_a_press_not_what_is_under_it() {
        use crate::ui::press::Target;
        let t = Theme::for_dpi(300);
        let p = LightPopup::new(&t, SCREEN, Side::Right, 823, true);
        let mut canvas = crate::gfx::Canvas::new(SCREEN.w as u32, SCREEN.h as u32);
        let (mut text, mut icons) = (crate::gfx::TextRenderer::new(), crate::gfx::IconRenderer::default());
        let mut hints = vec![];
        let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints);
        let range = LightRange { brightness: 24, warmth: 24 };
        let light = crate::platform::Frontlight { brightness: 10, warmth: Some(5) };
        cx.light = Some(LightState { light, range, auto: None });
        cx.tap(SCREEN, Look::Inverted, SCREEN, 0);
        p.draw(&mut cx);
        let shows = |at| Target::at(&cx.targets, at).map(|t| t.parts.iter().map(|&(rect, _)| rect).collect::<Vec<_>>());
        assert_eq!(shows(p.bar.center()), Some(vec![]));
        assert_eq!(shows(p.other.unwrap().center()), Some(vec![p.other.unwrap()]));
    }

    #[test]
    fn the_button_swaps_light_and_warmth() {
        let t = Theme::for_dpi(300);
        let mut p = LightPopup::new(&t, SCREEN, Side::Right, 823, true);
        let button = p.other.unwrap().center();
        assert!(p.on_gesture(&Gesture::Down(button)), "it shows it is pressed");
        assert!(p.on_gesture(&Gesture::Tap(button)));
        assert_eq!(p.part(), LightPart::Warmth);
        for lift in [Gesture::Tap(p.bar.center()), Gesture::Cancel(button)] {
            p.on_gesture(&Gesture::Down(lift.pos()));
            p.on_gesture(&lift);
        }
        assert_eq!(p.part(), LightPart::Warmth, "nothing else does");
        p.on_gesture(&Gesture::Down(button));
        p.on_gesture(&Gesture::LongPress(button));
        p.on_gesture(&Gesture::End(button));
        assert_eq!(p.part(), LightPart::Brightness);
    }
}
