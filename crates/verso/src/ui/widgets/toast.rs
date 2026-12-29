//! A short message: a tab in the bars' gray that grows out of the bottom bar,
//! out of the keyboard, or out of the screen's edge where there is neither. It
//! goes away by itself after a few seconds, or when tapped.
//!
//! It asks the frame it is drawn over (`DrawCx::ground`, `DrawCx::hand`) where
//! it goes: across from the hand, where no finger covers it, or under the thumb
//! when it can be stopped (`stoppable`). With a panel open it is on the other
//! side of that panel, never over it.

use std::time::{Duration, Instant};

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextRenderer};
use crate::ui::press::Look;
use crate::ui::theme::{INK, LineStyle, PAPER, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};

pub const TOAST_TIME: Duration = Duration::from_millis(2500);
/// An error takes longer to read, and to find out what to do about.
pub const ERROR_TIME: Duration = Duration::from_secs(6);

/// The most a message is wide, whatever the screen.
const MOST_W_MM: f32 = 80.0;
/// Beside its text: 36 px at 300 dpi.
const SIDE_MM: f32 = 3.05;
/// Over and under text on more than one line.
const LINES_PAD_MM: f32 = 2.1;
/// The least height of one on two lines: 136 px.
const TWO_LINES_MM: f32 = 11.5;
/// What happened, over why: 46 px.
const TITLE_LINE_MM: f32 = 3.9;
/// The most lines a long sentence takes.
const MOST_LINES: usize = 3;
/// Where an open panel leaves less than this beside it, a message goes above
/// the panel.
const LEAST_W_MM: f32 = 30.0;
/// From a tab's tiles to the screen's edge, and over and under them.
pub const TILE_EDGE_MM: f32 = 0.93;

/// The height of a tab at the screen's edge, 128 px at 300 dpi: its top falls
/// between two lines of a page. One with tiles is as high everywhere.
pub fn edge_h(t: &Theme) -> i32 {
    t.target + 2 * t.mm(TILE_EDGE_MM)
}

pub struct Toast {
    pub text: String,
    /// Why, under what happened.
    pub detail: Option<String>,
    pub icon: Option<Icon>,
    /// None: until another message takes its place.
    pub until: Option<Instant>,
    /// It has a cross: a tap stops what it tells of.
    pub stoppable: bool,
}

/// A message laid out for the frame it is drawn over.
struct Placed {
    panel: SidePanel,
    title: Option<(LineStyle, Rect)>,
    /// The lines under the title, or of a sentence too long for one.
    body: Option<Rect>,
    icon: Option<Rect>,
    stop: Option<Rect>,
}

impl Toast {
    pub fn new(text: impl Into<String>, icon: Option<Icon>, now: Instant) -> Self {
        Self { text: text.into(), detail: None, icon, until: Some(now + TOAST_TIME), stoppable: false }
    }

    /// Something didn't work: it stays longer.
    pub fn error(text: impl Into<String>, now: Instant) -> Self {
        Self { until: Some(now + ERROR_TIME), ..Self::new(text, None, now) }
    }

    /// Something that is under way, until another message says it is done.
    pub fn working(text: impl Into<String>) -> Self {
        Self { text: text.into(), detail: None, icon: None, until: None, stoppable: false }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    fn side(&self, cx: &DrawCx) -> Side {
        match cx.ground.panel {
            Some((side, _)) => side.across(),
            None if self.stoppable => cx.hand,
            None => cx.hand.across(),
        }
    }

    /// Where it stands, and the room it has there: the page beside an open
    /// panel, or above one that leaves too little.
    fn room(&self, cx: &DrawCx) -> Rect {
        let (t, screen) = (cx.theme, cx.bounds());
        let bar = cx.ground.bottom.min(cx.ground.sheet.unwrap_or(i32::MAX));
        // Over a sheet that leaves nothing of the page, at the screen's edge.
        let bottom = if bar - screen.y < screen.h / 4 { screen.bottom() } else { bar };
        let page = Rect { h: bottom - screen.y, ..screen };
        let Some((side, covers)) = cx.ground.panel else { return page };
        let w = page.w - covers.w - t.sizes.radius_join;
        if w >= t.mm(LEAST_W_MM) {
            let x = if side == Side::Left { page.right() - w } else { page.x };
            return Rect { x, w, ..page };
        }
        let above = covers.y - page.y;
        if above < page.h / 4 { page } else { Rect { h: above.min(page.h), ..page } }
    }

    fn place(&self, cx: &mut DrawCx) -> Placed {
        let t = cx.theme;
        let (room, side) = (self.room(cx), self.side(cx));
        let at_edge = room.bottom() >= cx.bounds().bottom();
        let (pad, gap) = (t.mm(SIDE_MM), t.sizes.gap);
        let icon_w = if self.icon.is_some() { t.sizes.icon_small + gap } else { 0 };
        let stop_w = if self.stoppable { gap + t.target } else { 0 };
        let end = if self.stoppable { t.mm(TILE_EDGE_MM) } else { pad };
        let around = pad + icon_w + stop_w + end;
        let most = (room.w.min(t.mm(MOST_W_MM)) - around).max(1);
        let (one, small) = (t.text.bar_title, t.text.detail);
        let plain = LineStyle { style: one.style.weight(crate::gfx::Weight::Regular), ..one };
        let width = |text: &mut TextRenderer, s: &str, style: LineStyle| text.width(s, style.style).ceil() as i32;
        let title_w = width(cx.text, &self.text, if self.detail.is_some() { one } else { plain });
        // The lines of `detail`, the title's among them where it is alone and
        // too long.
        let small_text = self.detail.as_deref().or_else(|| (title_w > most).then_some(self.text.as_str()));
        let lines = small_text.map_or(0, |s| cx.text.line_starts(s, small.style, most).len().min(MOST_LINES)) as i32;
        let titled = self.detail.is_some() || small_text.is_none();
        let small_w = small_text.map_or(0, |s| if lines > 1 { most } else { width(cx.text, s, small) });
        let w = small_w.max(if titled { title_w } else { 0 }).min(most);
        // A title with something under it has the wider line of the two.
        let title_h = match () {
            _ if !titled => 0,
            _ if lines > 0 => t.mm(TITLE_LINE_MM),
            _ => one.line,
        };
        let text_h = title_h + lines * small.line;
        let one_line = if self.stoppable || at_edge { edge_h(t) } else { t.target };
        let h = match lines + i32::from(titled) {
            1 => one_line,
            _ => one_line.max(t.mm(TWO_LINES_MM)).max(text_h + 2 * t.mm(LINES_PAD_MM)),
        };
        let panel = SidePanel::new(side, From::Bottom, around + w, h, room, t);
        let r = panel.rect();
        // From the page's side: the text, then the cross at the screen's edge.
        let from_edge = |x: i32, w: i32| match side {
            Side::Left => r.x + x,
            Side::Right => r.right() - x - w,
        };
        let stop = self.stoppable.then(|| {
            let y = r.y + (r.h - t.target) / 2;
            Rect::new(from_edge(end, t.target), y, t.target, t.target)
        });
        let text_x = from_edge(end + stop_w, icon_w + w);
        let icon = (self.icon.is_some()).then(|| Rect::new(text_x, r.y, t.sizes.icon_small, r.h));
        let text = Rect::new(text_x + icon_w, r.y + (r.h - text_h) / 2, w, text_h);
        let (title, body) = text.split_top(title_h);
        let style = if self.detail.is_some() { one } else { plain };
        Placed {
            panel,
            title: titled.then_some((LineStyle { line: title_h, ..style }, title)),
            body: (lines > 0).then_some(body),
            icon,
            stop,
        }
    }

    /// Where it goes on what is drawn so far.
    pub fn rect(&self, cx: &mut DrawCx) -> Rect {
        self.place(cx).panel.rect()
    }

    /// `draw`, for a message that a tap takes away or stops.
    pub fn draw_to_tap(&self, cx: &mut DrawCx) -> Rect {
        let placed = self.place(cx);
        let rect = self.draw(cx);
        // All of it takes a tap, and its cross shows it if it has one.
        let radius = cx.theme.sizes.radius_tile;
        match placed.stop {
            Some(stop) => cx.tap(rect, Look::Inverted, stop, radius),
            None => cx.tap(rect, Look::Inverted, rect.inset(radius / 2), radius),
        }
        rect
    }

    /// Draws the message; returns where it is.
    pub fn draw(&self, cx: &mut DrawCx) -> Rect {
        let t = cx.theme;
        let placed = self.place(cx);
        placed.panel.draw(cx);
        if let (Some(icon), Some(at)) = (self.icon, placed.icon) {
            cx.icon(icon, at, t.sizes.icon_small, INK);
        }
        if let Some((style, rect)) = placed.title {
            cx.label(&self.text, style, INK, rect, HAlign::Left);
        }
        if let Some(body) = placed.body {
            cx.lines(self.detail.as_deref().unwrap_or(&self.text), t.text.detail, INK, body);
        }
        if let Some(stop) = placed.stop {
            cx.canvas.fill_rounded_rect(stop, t.sizes.radius_tile as f32, PAPER);
            cx.icon(Icon::Close, stop, t.sizes.icon, INK);
        }
        placed.panel.rect()
    }
}
