//! The choices with a picture: which hand holds the device, and what a tap
//! does; and the field that shows what a tap there would do in a book.

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon, TextRenderer};
use crate::i18n::L10n;
use crate::reader::{BOOKMARK_CORNER_MM, Zone, bookmark_corner, tap_zone};
use crate::store::{Hand, Settings, TapZones};
use crate::ui::press::Look;
use crate::ui::theme::{BAR, INK, INK_FILL, LINE, LineStyle, PAPER, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::tile::choice_lines;

use super::super::sketch::{Lines, Page, Sketch};

/// Between two choices, and between the picture and its name.
pub(super) const BETWEEN_MM: f32 = 2.03;
/// The least around what a choice shows.
const PAD_MM: f32 = 1.2;
/// The field's edge.
const EDGE_MM: f32 = 0.34;
/// Between what a tap does and "You tapped here".
const HERE_MM: f32 = 0.85;
/// The panel under the thumb.
const PANEL: u8 = 0x88;

const HAND_H_MM: f32 = 25.06;
const HAND_PAGE: Page = Page { w: 222.0, h: 296.0, line: 6.0, radius: 19.0 };
const HAND_TEXT: Lines = Lines { count: 10, x: 24.0, top: 30.0, step: 24.0, w: 174.0, last: 110.0, h: 7.0 };

const TURN_H_MM: f32 = 20.24;
const TURN_PAGE: Page = Page { w: 138.0, h: 184.0, line: 4.0, radius: 12.0 };
const TURN_TEXT: Lines = Lines { count: 7, x: 20.0, top: 24.0, step: 20.0, w: 98.0, last: 60.0, h: 6.0 };

/// What turns pages besides a swipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Turn {
    Side,
    Half,
    Swipes,
}

impl Turn {
    pub(super) const ALL: [Turn; 3] = [Turn::Side, Turn::Half, Turn::Swipes];

    pub(super) fn of(settings: &Settings) -> Self {
        match settings.tap_zones {
            _ if !settings.tap_turns => Turn::Swipes,
            TapZones::Halves => Turn::Half,
            TapZones::Standard | TapZones::Mirrored => Turn::Side,
        }
    }

    /// Only swipes keeps the areas, for when taps are on again.
    pub(super) fn set(self, settings: &mut Settings) {
        settings.tap_turns = self != Turn::Swipes;
        match self {
            Turn::Side => settings.set_tap_zones(settings.hand().side_zones()),
            Turn::Half => settings.set_tap_zones(TapZones::Halves),
            Turn::Swipes => {}
        }
    }

    fn name(self) -> &'static str {
        match self {
            Turn::Side => "setup-tap-side",
            Turn::Half => "setup-tap-half",
            Turn::Swipes => "setup-only-swipes",
        }
    }
}

/// A choice with a picture `mm` high over its name, black when it is `chosen`.
fn draw_choice(
    cx: &mut DrawCx,
    rect: Rect,
    name: &str,
    chosen: bool,
    (page, mm): (&Page, f32),
    draw: impl FnOnce(&mut Sketch),
) {
    let t = cx.theme;
    let (fill, ink) = if chosen { (INK_FILL, PAPER) } else { (BAR, INK) };
    cx.canvas.fill_rounded_rect(rect, t.sizes.radius_tile as f32, fill);
    let (style, lines) = name_lines(name, rect.w, cx.text, t);
    let (gap, pad, words) = (t.mm(BETWEEN_MM), t.mm(PAD_MM), lines.len() as i32 * style.line);
    let widest = (rect.w - 2 * pad) as f32 * page.h / page.w;
    let h = t.mm(mm).min(rect.h - gap - words - 2 * pad).min(widest as i32).max(0);
    let w = (h as f32 * page.w / page.h).round() as i32;
    let top = rect.y + (rect.h - h - gap - words) / 2;
    let mut sketch = Sketch::new(cx, Rect::new(rect.x + (rect.w - w) / 2, top, w, h), page.w);
    sketch.paper(page);
    draw(&mut sketch);
    sketch.outline(page);
    let mut y = top + h + gap;
    for line in lines {
        cx.label(line, style, ink, Rect { y, h: style.line, ..rect }, HAlign::Center);
        y += style.line;
    }
}

/// A choice's name as it fits: on one line, or on two smaller ones.
pub(super) fn name_lines<'a>(name: &'a str, w: i32, text: &mut TextRenderer, t: &Theme) -> (LineStyle, Vec<&'a str>) {
    let style = t.text.tile_wide;
    let (fitted, lines) = choice_lines(text, name, style.style, w - 2 * t.sizes.gap, t);
    (LineStyle { style: fitted, ..style }, lines)
}

pub(super) fn hand_name(hand: Hand, l10n: L10n) -> String {
    l10n.t(if hand == Hand::Left { "setup-hand-left" } else { "setup-hand-right" }).into_owned()
}

/// A page with a menu open where that thumb reaches it.
pub(super) fn draw_hand(cx: &mut DrawCx, rect: Rect, hand: Hand, chosen: bool) {
    let name = hand_name(hand, cx.l10n);
    draw_choice(cx, rect, &name, chosen, (&HAND_PAGE, HAND_H_MM), |sketch| {
        sketch.lines(&HAND_TEXT);
        let x = if hand == Hand::Left { 6.0 } else { 108.0 };
        sketch.fill((x, 128.0), 108.0, 162.0, PANEL);
        for (column, row) in (0..6).map(|i| ((i % 2) as f32, (i / 2) as f32)) {
            sketch.tile((x + 12.0 + 46.0 * column, 140.0 + 48.0 * row), 38.0, 38.0, 8.0, PAPER);
        }
    });
}

pub(super) fn turn_name(turn: Turn, l10n: L10n) -> String {
    l10n.t(turn.name()).into_owned()
}

/// A page with the areas a tap turns it by. For the left hand the sides change
/// places; the halves are the same for both.
pub(super) fn draw_turn(cx: &mut DrawCx, rect: Rect, turn: Turn, hand: Hand, chosen: bool) {
    let name = turn_name(turn, cx.l10n);
    draw_choice(cx, rect, &name, chosen, (&TURN_PAGE, TURN_H_MM), |sketch| {
        // Back's area, then the middle of each arrow.
        let (x, w, back, forward) = match (turn, hand) {
            (Turn::Swipes, _) => return sketch.lines(&TURN_TEXT),
            (Turn::Half, _) => (4.0, 65.0, 34.5, 103.5),
            (Turn::Side, Hand::Right) => (4.0, 42.0, 23.0, 92.0),
            (Turn::Side, Hand::Left) => (92.0, 42.0, 115.0, 46.0),
        };
        // Round with the page outside, straight inside.
        sketch.tile((x, 4.0), w, 176.0, 8.0, LINE);
        sketch.fill((if x > 4.0 { x } else { x + w / 2.0 }, 4.0), w / 2.0, 176.0, LINE);
        sketch.arrow((back + 12.0, 92.0), (back - 12.0, 92.0), 10.0, 4.0);
        sketch.arrow((forward - 12.0, 92.0), (forward + 12.0, 92.0), 10.0, 4.0);
    });
}

/// The field as a page of a book: its areas are those the reader has, in
/// proportion.
#[derive(Clone, Copy)]
pub(super) struct Field {
    pub(super) rect: Rect,
    pub(super) turn: Turn,
    pub(super) zones: TapZones,
    pub(super) corner: bool,
}

impl Field {
    fn inside(&self, t: &Theme) -> Rect {
        self.rect.inset(t.mm(EDGE_MM).max(1))
    }

    fn corner(&self, t: &Theme) -> Option<i32> {
        self.corner.then(|| t.mm(BOOKMARK_CORNER_MM))
    }

    /// What a tap at `p` would do.
    pub(super) fn zone(&self, p: Point, t: &Theme) -> Zone {
        tap_zone(self.inside(t), p, self.zones, self.corner(t), false)
    }

    /// Draws it, with what a tap at `tried` did in black.
    pub(super) fn draw(&self, tried: Option<Zone>, cx: &mut DrawCx) {
        let t = cx.theme;
        let inside = self.inside(t);
        let radius = t.sizes.radius_tile as f32;
        let edge = t.mm(EDGE_MM).max(1);
        // Tighter than the edge's own corner, so no paper shows between them.
        let under_edge = (t.sizes.radius_tile - 2 * edge).max(0) as f32;
        cx.canvas.fill_rounded_rect(self.rect, radius, PAPER);
        let menu = TapZones::menu(inside);
        // As `tap_zone` finds them: the topmost last.
        let press = |cx: &mut DrawCx, area: Rect| cx.tap(area, Look::Inverted, area, t.sizes.radius_tile);
        if self.turn == Turn::Swipes {
            press(cx, self.rect);
            let tapped = tried.is_some();
            if tapped {
                cx.canvas.fill_rounded_rect(self.rect, radius, INK_FILL);
            }
            self.say("setup-try-off", inside, tapped, cx);
        } else {
            let back = self.zones.back(inside, false);
            let left = back.x == inside.x;
            let forward = if left { inside.split_left(back.w).1 } else { inside.split_right(back.w).1 };
            for (zone, area, name) in [(Zone::Back, back, "tap-zone-back"), (Zone::Forward, forward, "setup-try-next")]
            {
                press(cx, area);
                let tapped = tried == Some(zone);
                let fill = match zone {
                    _ if tapped => INK_FILL,
                    Zone::Back => BAR,
                    _ => PAPER,
                };
                // Round with the field outside, straight inside.
                let at_left = area.x == inside.x;
                cx.canvas.fill_rounded_rect(area, under_edge, fill);
                cx.fill(if at_left { area.split_right(area.w / 2).0 } else { area.split_left(area.w / 2).0 }, fill);
                // Beside the menu's part, while that shows.
                let clear = match (tried == Some(Zone::Menu), at_left) {
                    (false, _) => area,
                    (true, true) => Rect { w: menu.x.min(area.right()) - area.x, ..area },
                    (true, false) => {
                        let x = menu.right().max(area.x);
                        Rect { x, w: area.right() - x, ..area }
                    }
                };
                self.say(name, clear, tapped, cx);
            }
        }
        if self.turn != Turn::Swipes {
            press(cx, menu);
            self.corner(t).into_iter().for_each(|size| press(cx, bookmark_corner(inside, size)));
        }
        if tried == Some(Zone::Menu) && self.turn != Turn::Swipes {
            cx.canvas.fill_rounded_rect(menu, radius, INK_FILL);
            self.say("tap-zone-menu", menu, true, cx);
        }
        if let (Some(size), Some(Zone::Bookmark)) = (self.corner(t), tried) {
            let corner = bookmark_corner(inside, size);
            cx.canvas.fill_rounded_rect(corner, under_edge, INK_FILL);
            cx.icon(Icon::BookmarkFilled, corner, t.sizes.icon, PAPER);
        }
        cx.canvas.stroke_rounded_rect(self.rect, radius, edge as f32, INK);
    }

    /// What a tap in `area` does, and that there was one.
    fn say(&self, key: &str, area: Rect, tapped: bool, cx: &mut DrawCx) {
        let t = cx.theme;
        let area = area.inset_xy(t.sizes.gap, 0);
        let name = cx.l10n.t(key);
        let ink = if tapped { PAPER } else { INK };
        let mut lines = Vec::new();
        for (words, style) in [(name, t.text.row_title), (cx.l10n.t("setup-try-here"), t.text.author)] {
            if lines.is_empty() || tapped {
                let (style, words) = {
                    let (fitted, lines) = choice_lines(cx.text, &words, style.style, area.w, t);
                    (LineStyle { style: fitted, ..style }, lines.into_iter().map(str::to_owned).collect::<Vec<_>>())
                };
                lines.push((style, words));
            }
        }
        let gap = t.mm(HERE_MM);
        let h: i32 = lines.iter().map(|(style, words)| style.line * words.len() as i32).sum();
        let mut y = area.y + (area.h - h - gap * (lines.len() as i32 - 1)) / 2;
        for (style, words) in lines {
            for words in words {
                cx.label(&words, style, ink, Rect { y, h: style.line, ..area }, HAlign::Center);
                y += style.line;
            }
            y += gap;
        }
    }
}
