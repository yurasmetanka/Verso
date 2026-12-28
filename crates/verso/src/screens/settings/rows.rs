//! The rows of a Settings page in the redesign: a name, sometimes a line
//! under it, and on the right a switch, or a value with an arrow for what
//! opens something. The five pages, Advanced and the search results are all
//! this list.
//!
//! A tap anywhere on a row counts. Rows that don't fit go on the next page
//! (the frame's page buttons), never a heading without a row under it. A long
//! value is cut short; a name never is: it gets smaller, then a second line.

use crate::geom::Rect;
use crate::gfx::{HAlign, TextRenderer, WrappedLine};
use crate::platform::RefreshMode;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{BAR, INK, INK_FILL, INK_OFF, INK_SOFT, LINE, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::search_field::quiet_words;
use crate::ui::widgets::tile::choice_lines;

use super::PageId;
use super::model::{Kind, Row, RowId, Section};

/// A heading's row, and how far down its words start.
const HEADING_MM: f32 = 7.1;
const HEADING_TOP_MM: f32 = 2.85;
/// What a heading at the top of a page has less above it.
const HEADING_FIRST_MM: f32 = 1.7;
/// Between a name, its value and its switch.
const GAP_MM: f32 = 2.7;
/// Between a value and its arrow.
const VALUE_GAP_MM: f32 = 1.2;
/// The most a value takes, and the least it keeps beside a long name.
const VALUE_MOST_MM: f32 = 44.0;
const VALUE_LEAST_MM: f32 = 15.0;
/// How far the arrow reaches into the margin, so its tip is on the edge.
const ARROW_OUT_MM: f32 = 0.7;
/// Around a pressed row's words.
const PRESS_PAD_MM: f32 = 1.2;
/// A name's second line of explanation, below the name.
const SUB_TOP_MM: f32 = 0.2;

const SWITCH_W_MM: f32 = 9.5;
const SWITCH_H_MM: f32 = 5.1;
const SWITCH_RADIUS_MM: f32 = 1.7;
const KNOB_W_MM: f32 = 4.25;
const KNOB_RADIUS_MM: f32 = 1.2;
const KNOB_INSET_MM: f32 = 0.6;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Item {
    Heading(String),
    Row(RowItem),
}

impl Item {
    /// The same heading, or a row for the same setting or page, whatever it
    /// says now.
    fn is_same(&self, other: &Item) -> bool {
        match (self, other) {
            (Item::Heading(a), Item::Heading(b)) => a == b,
            (Item::Row(a), Item::Row(b)) => (a.page, a.id, a.opens) == (b.page, b.id, b.opens),
            _ => false,
        }
    }
}

/// A row as it shows, and whose it is.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct RowItem {
    pub(super) page: PageId,
    /// None for what stands for a whole page, in the search results.
    pub(super) id: Option<RowId>,
    pub(super) name: String,
    pub(super) sub: Option<String>,
    pub(super) value: Option<String>,
    /// The switch; None for a row that opens something.
    pub(super) switch: Option<bool>,
    pub(super) enabled: bool,
    pub(super) dot: bool,
    /// The settings page it opens.
    pub(super) opens: Option<PageId>,
}

impl RowItem {
    pub(super) fn new(page: PageId, row: &Row) -> Self {
        let (switch, value) = match &row.kind {
            Kind::Switch { on } => (Some(*on), None),
            Kind::Link { value, .. } => (None, value.clone()),
            _ => (None, None),
        };
        Self {
            page,
            id: Some(row.id),
            name: row.label.clone(),
            sub: row.line().map(str::to_owned),
            value,
            switch,
            enabled: row.enabled && !row.look.waiting,
            dot: row.look.dot,
            opens: row.opens,
        }
    }
}

/// `sections` of `page` as a list.
pub(super) fn items(page: PageId, sections: &[Section]) -> Vec<Item> {
    let rows = |s: &Section| s.rows.iter().map(|row| Item::Row(RowItem::new(page, row))).collect::<Vec<_>>();
    let heading = |s: &Section| s.label.as_ref().map(|label| Item::Heading(label.clone().into_owned()));
    sections.iter().flat_map(|s| heading(s).into_iter().chain(rows(s))).collect()
}

/// Where one item is on its page.
#[derive(Clone, Copy, Debug)]
struct Placed {
    item: usize,
    page: usize,
    rect: Rect,
    /// A line above it.
    line: bool,
}

#[derive(Default)]
pub(super) struct RowList {
    items: Vec<Item>,
    area: Rect,
    placed: Vec<Placed>,
    pub(super) page: usize,
    pages: usize,
    press: Press,
    held: Option<usize>,
    /// The items or their place changed since they were laid out.
    stale: bool,
}

impl RowList {
    /// Shows `items`. Whether they differ from what showed.
    pub(super) fn set(&mut self, items: Vec<Item>) -> bool {
        if self.items == items {
            return false;
        }
        // Until the next layout a touch must not reach another row than the
        // one it is on.
        let same = self.items.len() == items.len() && self.items.iter().zip(&items).all(|(a, b)| a.is_same(b));
        if !same {
            (self.press, self.held) = Default::default();
            self.placed.clear();
        }
        self.items = items;
        self.stale = true;
        true
    }

    pub(super) fn place(&mut self, area: Rect) {
        if self.area != area {
            self.area = area;
            self.stale = true;
        }
    }

    pub(super) fn pages(&self) -> usize {
        self.pages.max(1)
    }

    /// The item held down.
    pub(super) fn pressed(&self) -> Option<usize> {
        self.held.filter(|_| self.press.is_down())
    }

    /// Goes to the page with the row that opens `opened`, or is `row`.
    pub(super) fn reveal(&mut self, found: impl Fn(&RowItem) -> bool) {
        let at = self.placed.iter().find(|p| matches!(&self.items[p.item], Item::Row(row) if found(row)));
        if let Some(at) = at {
            self.page = at.page;
        }
    }

    /// Places the items from the top of the area, over as many pages as they
    /// take.
    pub(super) fn lay_out(&mut self, text: &mut TextRenderer, t: &Theme) {
        if !std::mem::take(&mut self.stale) {
            return;
        }
        self.placed.clear();
        let (mut page, mut y) = (0, self.area.y);
        for i in 0..self.items.len() {
            let first = if y == self.area.y { t.mm(HEADING_FIRST_MM) } else { 0 };
            let heading = matches!(self.items[i], Item::Heading(_));
            let h = self.height(i, text, t) - if heading { first } else { 0 };
            // A heading needs room for the row under it too.
            let needs = if heading && i + 1 < self.items.len() { h + self.height(i + 1, text, t) } else { h };
            if y + needs > self.area.bottom() && y > self.area.y {
                (page, y) = (page + 1, self.area.y);
            }
            let after_heading = i > 0 && matches!(self.items[i - 1], Item::Heading(_));
            let rect = Rect::new(self.area.x, y, self.area.w, h);
            self.placed.push(Placed { item: i, page, rect, line: y > self.area.y && !after_heading });
            y += h;
        }
        self.pages = page + 1;
        self.page = self.page.min(page);
    }

    fn height(&self, i: usize, text: &mut TextRenderer, t: &Theme) -> i32 {
        match &self.items[i] {
            Item::Heading(_) => t.mm(HEADING_MM),
            Item::Row(row) => {
                let parts = parts(row, self.area.w, text, t);
                let names = (parts.name.len() as i32 - 1).max(0) * parts.name_line;
                let base = if parts.sub.is_empty() { t.sizes.strip_h } else { t.sizes.list_row_h };
                base + names + (parts.sub.len() as i32 - 1).max(0) * t.text.detail.line
            }
        }
    }

    fn shown(&self) -> impl Iterator<Item = &Placed> {
        self.placed.iter().filter(|p| p.page == self.page)
    }

    /// The row tapped.
    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<RowItem> {
        if let Gesture::Down(p) = g {
            let live = |at: &&Placed| matches!(&self.items[at.item], Item::Row(row) if row.enabled);
            let held = self.shown().filter(live).find(|at| at.rect.contains(*p)).map(|at| at.item);
            self.held = held;
        }
        let i = self.held?;
        let rect = self.shown().find(|at| at.item == i)?.rect;
        let tapped = matches!(self.press.on_gesture(g, rect), Some(PressEvent::Tap | PressEvent::LongPressEnd));
        match &self.items[i] {
            Item::Row(row) if tapped && row.enabled => Some(row.clone()),
            _ => None,
        }
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        for at in self.shown() {
            if at.line {
                cx.fill(Rect { h: t.sizes.divider, ..at.rect }, LINE);
            }
            match &self.items[at.item] {
                Item::Heading(label) => {
                    let style = t.text.bar_title;
                    let first = at.rect.y == self.area.y;
                    let y = at.rect.y + t.mm(HEADING_TOP_MM) - if first { t.mm(HEADING_FIRST_MM) } else { 0 };
                    cx.label(label, style, INK, Rect { y, h: style.line, ..at.rect }, HAlign::Left);
                }
                Item::Row(row) => draw_row(cx, row, at.rect, self.pressed() == Some(at.item)),
            }
        }
    }

    /// Where the row is, for tests.
    #[cfg(test)]
    pub(super) fn rect_of(&self, found: impl Fn(&RowItem) -> bool) -> Option<Rect> {
        self.shown().find(|at| matches!(&self.items[at.item], Item::Row(row) if found(row))).map(|at| at.rect)
    }

    #[cfg(test)]
    pub(super) fn rows(&self) -> impl Iterator<Item = &RowItem> {
        self.items.iter().filter_map(|item| match item {
            Item::Row(row) => Some(row),
            Item::Heading(_) => None,
        })
    }

    /// Every row with what its texts need and the room they have, for the
    /// sweeps.
    #[cfg(test)]
    pub(super) fn fit_errors(&self, text: &mut TextRenderer, t: &Theme) -> Vec<String> {
        let mut errors = Vec::new();
        for at in &self.placed {
            if at.rect.bottom() > self.area.bottom() {
                errors.push(format!("{:?} ends below the page", self.items[at.item]));
            }
            match &self.items[at.item] {
                Item::Heading(label) => {
                    if text.width(label, t.text.bar_title.style) > at.rect.w as f32 {
                        errors.push(format!("the heading {label:?} is cut"));
                    }
                }
                Item::Row(row) => {
                    let parts = parts(row, self.area.w, text, t);
                    if parts.name.iter().any(|line| text.width(line, parts.name_style.style) > parts.words as f32) {
                        errors.push(format!("the name {:?} is cut", row.name));
                    }
                }
            }
        }
        errors
    }
}

/// A row's texts as they fit it.
struct Parts<'a> {
    name: Vec<&'a str>,
    name_style: LineStyle,
    name_line: i32,
    /// The width of the name and the line under it.
    words: i32,
    /// The lines of explanation.
    sub: Vec<WrappedLine>,
    value: i32,
}

fn parts<'a>(row: &'a RowItem, w: i32, text: &mut TextRenderer, t: &Theme) -> Parts<'a> {
    let style = quiet_words(t);
    let gap = t.mm(GAP_MM);
    let dot = if row.dot { dot_w(t) } else { 0 };
    let name_w = text.width(&row.name, style.style).ceil() as i32 + dot;
    let room = match row.switch {
        Some(_) => w - t.mm(SWITCH_W_MM) - gap,
        None => w - t.sizes.icon_small + t.mm(ARROW_OUT_MM),
    };
    let value = row.value.as_deref().filter(|v| !v.is_empty()).map_or(0, |value| {
        let wants = (text.width(value, t.text.author.style).ceil() as i32 + 1).min(t.mm(VALUE_MOST_MM));
        let left = room - name_w - gap - t.mm(VALUE_GAP_MM);
        wants.min(left.max(t.mm(VALUE_LEAST_MM)))
    });
    let words = if value > 0 { room - value - gap - t.mm(VALUE_GAP_MM) } else { room };
    let (fitted, name) = choice_lines(text, &row.name, style.style, words - dot, t);
    let name_line = if name.len() > 1 { style.line * 9 / 10 } else { style.line };
    let sub = match row.sub.as_deref() {
        Some(sub) if !sub.is_empty() => text.wrap(sub, t.text.detail.style, words, usize::MAX).lines,
        _ => Vec::new(),
    };
    Parts { name, name_style: LineStyle { style: fitted, line: name_line }, name_line, words, sub, value }
}

/// The dot after a name, with the space before it.
fn dot_w(t: &Theme) -> i32 {
    t.mm(1.35) + t.mm(1.5)
}

fn draw_row(cx: &mut DrawCx, row: &RowItem, rect: Rect, pressed: bool) {
    let t = cx.theme;
    let parts = parts(row, rect.w, cx.text, t);
    // A switch answers by switching; what opens something shows the press.
    let inverted = pressed && row.switch.is_none();
    if inverted {
        let pad = t.mm(PRESS_PAD_MM);
        let fill = Rect::new(rect.x - pad, rect.y + t.sizes.divider, rect.w + 2 * pad, rect.h - t.sizes.divider);
        cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, INK_FILL);
        cx.hint(fill, RefreshMode::Fast);
    }
    let (ink, soft) = match (inverted, row.enabled) {
        (true, _) => (PAPER, PAPER),
        (_, true) => (INK, INK_SOFT),
        _ => (INK_OFF, INK_OFF),
    };
    let detail = t.text.detail;
    let sub_h = if parts.sub.is_empty() { 0 } else { t.mm(SUB_TOP_MM) + parts.sub.len() as i32 * detail.line };
    let names_h = parts.name.len() as i32 * parts.name_line;
    let mut y = rect.y + (rect.h + t.sizes.divider - names_h - sub_h) / 2;
    for name in &parts.name {
        let line = Rect::new(rect.x, y, parts.words, parts.name_line);
        cx.label(name, parts.name_style, ink, line, HAlign::Left);
        y += parts.name_line;
    }
    if row.dot
        && let Some(last) = parts.name.last()
    {
        let r = t.mm(1.5) as f32 / 2.0;
        let x = rect.x as f32 + cx.text.width(last, parts.name_style.style) + t.mm(1.35) as f32 + r;
        cx.canvas.fill_circle(x, (y - parts.name_line / 2) as f32, r, ink);
    }
    y += t.mm(SUB_TOP_MM);
    for line in &parts.sub {
        cx.label(&line.text, detail, soft, Rect::new(rect.x, y, parts.words, detail.line), line.align());
        y += detail.line;
    }
    let middle = Rect { y: rect.y + t.sizes.divider, h: rect.h - t.sizes.divider, ..rect };
    let Some(on) = row.switch else {
        let icon = t.sizes.icon_small;
        let arrow = Rect::new(rect.right() - icon + t.mm(ARROW_OUT_MM), middle.y, icon, middle.h);
        cx.icon(crate::gfx::Icon::ChevronRight, arrow, icon, ink);
        if let Some(value) = row.value.as_deref().filter(|_| parts.value > 0) {
            let at = Rect::new(arrow.x - t.mm(VALUE_GAP_MM) - parts.value, middle.y, parts.value, middle.h);
            cx.label(value, t.text.author, soft, at, HAlign::Right);
        }
        return;
    };
    draw_switch(cx, on, row.enabled, middle);
}

/// A switch at the right of `area`.
fn draw_switch(cx: &mut DrawCx, on: bool, enabled: bool, area: Rect) {
    let t = cx.theme;
    let (w, h) = (t.mm(SWITCH_W_MM), t.mm(SWITCH_H_MM));
    let track = Rect::new(area.right() - w, area.y + (area.h - h) / 2, w, h);
    let fill = match (on, enabled) {
        (true, true) => INK_FILL,
        (true, false) => INK_OFF,
        _ => BAR,
    };
    cx.canvas.fill_rounded_rect(track, t.mm(SWITCH_RADIUS_MM) as f32, fill);
    let (knob_w, inset) = (t.mm(KNOB_W_MM), t.mm(KNOB_INSET_MM));
    let x = if on { track.right() - inset - knob_w } else { track.x + inset };
    let knob = Rect::new(x, track.y + inset, knob_w, h - 2 * inset);
    cx.canvas.fill_rounded_rect(knob, t.mm(KNOB_RADIUS_MM) as f32, PAPER);
}
