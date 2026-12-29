//! A settings page as a panel: the same rows as tiles, on the bottom bar, at
//! the side of the hand that holds the device.
//!
//! A choice is a line of tiles (or several, `Look::columns`), a switch one
//! tile, black when on, and a stepper − value +, which repeat while held. What
//! a tap changes is saved at once and the panel stays; it closes with a tap
//! anywhere outside it, and that tap does nothing else. A panel never opens
//! another.
//!
//! It is as high as its rows. Where the page is too low for them (a
//! translation, a screen on its side) they go in two columns, and only then
//! without the small print, and last without the explanations and pictures.

use std::borrow::Cow;

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon, TextRenderer, TextStyle, Weight, WrappedLine};
use crate::screens::{Action, EventCx};
use crate::ui::gesture::Gesture;
use crate::ui::press::{Held, Look, Target};
use crate::ui::theme::{BAR, INK, INK_OFF, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::button::shrink_to;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::choice_lines;
use crate::ui::widgets::{SideLabel, Step, Stepper, Tile};

use super::model::{Face, Kind, Page, Row, RowEvent, RowId, Section};

/// The widths, in the design 500, 544 (what shows while it sleeps), 580 (a
/// dictionary to download) and 660 px at 300 dpi.
pub(super) const NARROW_MM: f32 = 42.3;
pub(super) const SLEEP_MM: f32 = 46.0;
pub(super) const PACK_MM: f32 = 49.1;
pub(super) const WIDE_MM: f32 = 55.9;
const TITLE_MM: f32 = 4.75;
/// A tile with a picture of the tap areas, and the picture.
const TAPS_MM: f32 = 25.4;
const PAGE_W_MM: f32 = 11.7;
const PAGE_H_MM: f32 = 15.6;
const PAGE_LINE_MM: f32 = 0.25;
const PAGE_RADIUS_MM: f32 = 0.85;
const PAGE_ARROW_MM: f32 = 2.9;
const PAGE_GAP_MM: f32 = 1.5;
/// The tiles of − and +, and the bars they are drawn with.
const STEP_W_MM: f32 = 12.7;
const SIGN_LONG_MM: f32 = 2.9;
const SIGN_THICK_MM: f32 = 0.34;
/// Beside the words that aren't on a tile, and above an explanation.
const WORDS_PAD_MM: f32 = 0.7;
const NOTE_TOP_MM: f32 = 0.34;
/// Under a note that is `Look::airy`.
const NOTE_FOOT_MM: f32 = 0.68;
const NOTE_LEAST_MM: f32 = 4.05;
const FONT_NAME_MM: f32 = 3.2;
/// The line of a value under its name on a tile.
const VALUE_LINE_MM: f32 = 3.05;

/// A tile as the rows ask for it, not placed yet.
struct Slot {
    row: RowId,
    event: RowEvent,
    label: String,
    face: Face,
    icon: Option<Icon>,
    on: bool,
    enabled: bool,
    waiting: bool,
}

/// One line of the panel.
enum Part {
    Title(String),
    Label(String),
    Tiles {
        slots: Vec<Slot>,
        columns: usize,
        fills: bool,
        first_mm: f32,
    },
    Stepper {
        row: RowId,
        value: String,
        less: bool,
        more: bool,
        types: bool,
        enabled: bool,
    },
    /// An explanation, with the other texts it keeps room for, gray lines
    /// close under it, and whether it is `Look::airy`.
    Note(String, Vec<String>, Option<String>, bool),
    /// What the page draws itself, this high.
    Picture(RowId, f32),
}

/// Something placed and drawn.
enum Shown {
    Words { lines: Vec<WrappedLine>, style: LineStyle, gray: u8, rect: Rect },
    Tile { row: RowId, event: RowEvent, enabled: bool, tile: Tile, label: String, face: Face },
    Stepper { row: RowId, steps: Stepper, value: Press, types: bool },
    Picture { row: RowId, rect: Rect },
}

/// What a touch on the panel comes to.
pub(super) enum PanelEvent {
    /// Nothing that shows.
    None,
    /// A press came or went.
    Pressed,
    /// The page took it, and may show something else.
    Did(Action),
    Close,
}

pub(super) struct PanelView {
    pub(super) page: Box<dyn Page>,
    frame: Option<SidePanel>,
    shown: Vec<Shown>,
    /// The touch started outside.
    outside: bool,
    /// The stepper whose value isn't saved yet: the finger is still on it.
    stepping: Option<RowId>,
    /// The rows may have changed since they were laid out.
    pub(super) stale: bool,
}

impl PanelView {
    pub(super) fn new(page: Box<dyn Page>) -> Self {
        Self { page, frame: None, shown: Vec::new(), outside: false, stepping: None, stale: true }
    }

    fn blocks(&self, l10n: crate::i18n::L10n) -> (Option<Part>, Vec<Vec<Part>>) {
        let title = self.page.panel_title(l10n).map(|title| Part::Title(title.into_owned()));
        (title, blocks(self.page.sections()))
    }

    /// Lays the rows out again on `side` of `area`, the page between the bars.
    pub(super) fn lay_out(
        &mut self,
        side: Side,
        area: Rect,
        text: &mut TextRenderer,
        t: &Theme,
        l10n: crate::i18n::L10n,
    ) {
        self.stale = false;
        let (title, blocks) = self.blocks(l10n);
        let w = t.mm(self.page.panel_mm()).min(area.w);
        let (panel, mut shown) = place(title, blocks, (side, area, w), text, t);
        for new in &mut shown {
            self.shown.iter_mut().for_each(|old| keep_touch(new, old));
        }
        (self.frame, self.shown) = (Some(panel), shown);
    }

    /// Forgets the touch under way, which sleep has cut off.
    pub(super) fn let_go(&mut self) {
        self.stepping = None;
        self.shown.clear();
        self.stale = true;
    }

    /// No stepper is held: what it was stepped to is saved.
    pub(super) fn is_settled(&self) -> bool {
        self.stepping.is_none()
    }

    /// What shows pressed.
    fn pressed(&self) -> Option<(usize, Option<Step>)> {
        self.shown.iter().enumerate().find_map(|(i, shown)| match shown {
            Shown::Tile { tile, .. } => tile.is_pressed().then_some((i, None)),
            Shown::Stepper { steps, value, .. } => match steps.pressed() {
                None if value.is_down() => Some((i, None)),
                step => step.map(|step| (i, Some(step))),
            },
            Shown::Words { .. } | Shown::Picture { .. } => None,
        })
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> PanelEvent {
        if self.page.has_overlay() {
            self.stale = true;
            return PanelEvent::Did(self.page.overlay_gesture(g, cx));
        }
        if let Gesture::Down(p) = g {
            self.outside = !self.contains(*p);
        }
        // What follows a cancelled touch is another one's: of a tile held in
        // quick settings, which can lead here.
        if matches!(g, Gesture::Cancel(_)) {
            self.outside = false;
        }
        if self.outside {
            return if matches!(g, Gesture::Tap(_) | Gesture::End(_)) { PanelEvent::Close } else { PanelEvent::None };
        }
        let before = self.pressed();
        let mut events = Vec::new();
        for shown in &mut self.shown {
            match shown {
                Shown::Tile { row, event, enabled, tile, .. } if *enabled => {
                    if matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                        events.push((*row, *event));
                    }
                }
                Shown::Stepper { row, steps, value, types } => {
                    if let Some(step) = steps.on_gesture(g) {
                        self.stepping = Some(row);
                        events.push((*row, RowEvent::Step(step)));
                    }
                    if self.stepping == Some(row) && steps.deadline().is_none() {
                        self.stepping = None;
                        events.push((*row, RowEvent::Release));
                    }
                    let tapped = value.on_gesture(g, steps.parts().1);
                    if *types && steps.enabled && matches!(tapped, Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                        events.push((*row, RowEvent::Tap));
                    }
                }
                _ => {}
            }
        }
        if events.is_empty() {
            return if self.pressed() == before { PanelEvent::None } else { PanelEvent::Pressed };
        }
        PanelEvent::Did(self.hand_over(events, cx))
    }

    /// Gives `events` to the page; the last thing it asks for.
    fn hand_over(&mut self, events: Vec<(RowId, RowEvent)>, cx: &mut EventCx) -> Action {
        self.stale = true;
        let mut asked = Action::None;
        for (row, event) in events {
            match self.page.on_row(row, event, cx) {
                Action::None => {}
                action => asked = action,
            }
        }
        asked
    }

    /// When the stepper held down steps again.
    pub(super) fn deadline(&self) -> Option<std::time::Instant> {
        let steps = self.shown.iter().filter_map(|shown| match shown {
            Shown::Stepper { steps, .. } => steps.deadline(),
            _ => None,
        });
        steps.chain(self.page.deadline()).min()
    }

    pub(super) fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        let mut events = Vec::new();
        for shown in &mut self.shown {
            let Shown::Stepper { row, steps, .. } = shown else { continue };
            if let Some(step) = steps.on_tick(cx.now) {
                events.push((*row, RowEvent::Step(step)));
            } else if self.stepping == Some(row) && steps.deadline().is_none() {
                // The end of its range.
                self.stepping = None;
                events.push((*row, RowEvent::Release));
            }
        }
        if !events.is_empty() {
            cx.redraw();
            return self.hand_over(events, cx);
        }
        self.stale |= self.page.deadline().is_some_and(|at| cx.now >= at);
        self.page.on_tick(cx)
    }

    fn contains(&self, p: Point) -> bool {
        self.frame.as_ref().is_some_and(|panel| panel.contains(p))
    }

    pub(super) fn draw(&mut self, cx: &mut DrawCx) {
        let Some(panel) = &self.frame else { return };
        if self.page.asks() {
            let hand = std::mem::replace(&mut cx.hand, panel.side());
            cx.take_touches();
            self.page.draw_overlay(cx);
            cx.hand = hand;
            return;
        }
        // A tap beside it closes it.
        cx.take_touches();
        panel.draw(cx);
        for shown in &self.shown {
            match shown {
                Shown::Words { lines, style, gray, rect } => {
                    for (line, y) in lines.iter().zip((rect.y..).step_by(style.line.max(1) as usize)) {
                        cx.label(&line.text, *style, *gray, Rect { y, h: style.line, ..*rect }, line.align());
                    }
                }
                Shown::Tile { tile, label, face, enabled, .. } => {
                    tile.draw(cx);
                    if !enabled {
                        cx.cover_touches(tile.rect());
                    }
                    match face {
                        Face::Taps { half, right } => draw_taps(cx, tile, label, *half, *right),
                        Face::Font(file) => draw_font(cx, tile, label, file.as_deref()),
                        Face::Value(value) => draw_value(cx, tile, label, value.as_deref()),
                        _ => {}
                    }
                }
                Shown::Stepper { steps, types, .. } => draw_stepper(cx, steps, *types),
                Shown::Picture { row, rect } => self.page.draw_custom(row, *rect, cx),
            }
        }
        if self.page.has_overlay() {
            cx.take_touches();
            self.page.draw_overlay(cx);
        }
    }
}

/// The rows as lines. A block isn't parted between two columns: it is a row
/// with its label and explanation, or two half switches.
fn blocks(sections: Vec<Section>) -> Vec<Vec<Part>> {
    let mut blocks: Vec<Vec<Part>> = Vec::new();
    for section in sections {
        let mut label = section.label.map(Cow::into_owned);
        let mut half_before = false;
        for mut row in section.rows {
            let note = row
                .note
                .take()
                .map(|note| Part::Note(note, std::mem::take(&mut row.variants), row.small_print.take(), row.look.airy));
            let half = row.look.half;
            let mut parts = row_parts(row);
            if half
                && std::mem::take(&mut half_before)
                && let Some(Part::Tiles { slots, .. }) = blocks.last_mut().and_then(|block| block.last_mut())
                && let Some(Part::Tiles { slots: second, .. }) = parts.first_mut()
            {
                slots.append(second);
                continue;
            }
            half_before = half;
            if parts.is_empty()
                && label.is_none()
                && let Some(block) = blocks.last_mut()
            {
                block.extend(note);
                continue;
            }
            blocks.push(label.take().map(Part::Label).into_iter().chain(parts).chain(note).collect());
        }
    }
    blocks
}

/// A row's own lines, without its note.
fn row_parts(row: Row) -> Vec<Part> {
    let look = row.look;
    let slot = |event, label, face, on| Slot {
        row: row.id,
        event,
        label,
        face,
        icon: look.icon,
        on,
        enabled: row.enabled,
        waiting: look.waiting,
    };
    let line = |slots, columns| Part::Tiles { slots, columns, fills: look.fills, first_mm: look.first_mm };
    match row.kind {
        Kind::Choice { options, selected, .. } => {
            let mut parts = Vec::new();
            for (i, option) in options.into_iter().enumerate() {
                let on = option.on || selected == Some(i);
                let mut new = slot(RowEvent::Choose(i), option.name.into_owned(), option.face, on);
                // Only the one that is being chosen.
                new.waiting &= on;
                match parts.last_mut() {
                    Some(Part::Tiles { slots, .. }) if option.note.is_none() => slots.push(new),
                    _ => parts.push(line(vec![new], look.columns)),
                }
                parts.extend(option.note.map(|note| Part::Note(note.into_owned(), Vec::new(), None, false)));
            }
            parts
        }
        Kind::Switch { on } => {
            let columns = if look.half { 2 } else { 1 };
            vec![line(vec![slot(RowEvent::Switch(!on), row.label, Face::Text, on)], columns)]
        }
        Kind::Link { .. } | Kind::Button => {
            let columns = if look.half { 2 } else { 1 };
            vec![line(vec![slot(RowEvent::Tap, row.label, Face::Text, look.on)], columns)]
        }
        Kind::Stepper { value, less, more, types } => {
            vec![Part::Stepper { row: row.id, value, less, more, types, enabled: row.enabled }]
        }
        Kind::Custom if look.high_mm > 0.0 => vec![Part::Picture(row.id, look.high_mm)],
        Kind::Note | Kind::Custom => Vec::new(),
    }
}

/// The panel around `blocks` and everything in it, on `side` of `area`, with
/// one column of width `w`, or two where one is too high.
fn place(
    title: Option<Part>,
    mut blocks: Vec<Vec<Part>>,
    (side, area, w): (Side, Rect, i32),
    text: &mut TextRenderer,
    t: &Theme,
) -> (SidePanel, Vec<Shown>) {
    let (pad, gap) = (t.sizes.pad_panel, t.sizes.gap);
    let panel = |w: i32, h: i32| SidePanel::new(side, From::Bottom, w, h, area, t).with_pad_below(pad);
    let inner = w - 2 * pad;
    let column = |blocks: &[Vec<Part>], w: i32, text: &mut TextRenderer| {
        let parts = blocks.iter().flatten();
        parts.map(|part| height(part, w, text, t) + gap).sum::<i32>() - gap
    };
    let head = |w: i32, text: &mut TextRenderer| title.as_ref().map_or(0, |title| height(title, w, text, t) + gap);
    let mut shown = Vec::new();

    let mut one = 2 * pad + head(inner, text) + column(&blocks, inner, text);
    if one > area.h && blocks.len() == 1 {
        // One choice parts between its tiles.
        blocks = by_tiles(blocks.remove(0));
        for drop_all in [false, true] {
            if one <= area.h || blocks.len() > 1 {
                break;
            }
            if drop_all {
                drop_notes(&mut blocks)
            } else {
                drop_small_print(&mut blocks)
            }
            one = 2 * pad + head(inner, text) + column(&blocks, inner, text);
        }
    }
    if one <= area.h || blocks.len() < 2 {
        let panel = panel(w, one);
        let parts: Vec<Part> = title.into_iter().chain(blocks.into_iter().flatten()).collect();
        fill(parts, panel.content(), text, t, &mut shown);
        return (panel, shown);
    }
    let both = (2 * inner + gap).min(area.w - 2 * pad);
    let half = (both - gap) / 2;
    let mut split = 1;
    let mut high = 0;
    for less in 0..3 {
        match less {
            1 => drop_small_print(&mut blocks),
            2 => drop_notes(&mut blocks),
            _ => {}
        }
        let mut higher = |at: usize| {
            let (first, second) = blocks.split_at(at.min(blocks.len()));
            column(first, half, text).max(column(second, half, text))
        };
        (high, split) = (1..blocks.len().max(2)).map(|at| (higher(at), at)).min().unwrap_or((0, 1));
        high += 2 * pad + head(both, text);
        if high <= area.h {
            break;
        }
    }
    let panel = panel(both + 2 * pad, high);
    let mut content = panel.content();
    if let Some(title) = title {
        let h = height(&title, both, text, t);
        let (top, rest) = content.split_top(h + gap);
        fill(vec![title], Rect { h, ..top }, text, t, &mut shown);
        content = rest;
    }
    let second = blocks.split_off(split.min(blocks.len()));
    for (blocks, rect) in [blocks, second].into_iter().zip(content.columns(2, gap)) {
        fill(blocks.into_iter().flatten().collect(), rect, text, t, &mut shown);
    }
    (panel, shown)
}

/// `block` as one block for each line of tiles, with what is under it.
fn by_tiles(block: Vec<Part>) -> Vec<Vec<Part>> {
    let lines = block.into_iter().flat_map(|part| match part {
        Part::Tiles { slots, columns: 1, fills, first_mm } => {
            let line = |slot| Part::Tiles { slots: vec![slot], columns: 1, fills, first_mm };
            slots.into_iter().map(line).collect()
        }
        part => vec![part],
    });
    let mut blocks: Vec<Vec<Part>> = Vec::new();
    for part in lines {
        let tiles = |part: &Part| matches!(part, Part::Tiles { .. });
        match blocks.last_mut() {
            Some(block) if !(tiles(&part) && block.iter().any(tiles)) => block.push(part),
            _ => blocks.push(vec![part]),
        }
    }
    blocks
}

fn drop_small_print(blocks: &mut [Vec<Part>]) {
    for part in blocks.iter_mut().flatten() {
        if let Part::Note(_, _, small_print, _) = part {
            *small_print = None;
        }
    }
}

/// Not where there is nothing else.
fn drop_notes(blocks: &mut Vec<Vec<Part>>) {
    if blocks.iter().flatten().all(|part| matches!(part, Part::Note(..))) {
        return;
    }
    blocks.iter_mut().for_each(|block| block.retain(|part| !matches!(part, Part::Note(..) | Part::Picture(..))));
    blocks.retain(|block| !block.is_empty());
}

/// Puts `parts` under each other from the top of `rect`, lower than they
/// want to be where they don't fit it.
fn fill(parts: Vec<Part>, rect: Rect, text: &mut TextRenderer, t: &Theme, out: &mut Vec<Shown>) {
    let gap = t.sizes.gap;
    let heights: Vec<i32> = parts.iter().map(|part| height(part, rect.w, text, t)).collect();
    let room = rect.h - gap * (parts.len() as i32 - 1).max(0);
    let total = heights.iter().sum::<i32>().max(1);
    let mut y = rect.y;
    for (part, h) in parts.into_iter().zip(heights) {
        let h = if total > room { h * room / total } else { h };
        show(part, Rect { y, h, ..rect }, text, t, out);
        y += h + gap;
    }
}

fn title_style(t: &Theme) -> LineStyle {
    t.text.row_title
}

fn words_w(w: i32, t: &Theme) -> i32 {
    w - 2 * t.mm(WORDS_PAD_MM)
}

fn note_lines(note: &str, w: i32, text: &mut TextRenderer, t: &Theme) -> Vec<WrappedLine> {
    if note.is_empty() {
        return Vec::new();
    }
    text.wrap(note, t.text.detail.style, words_w(w, t), usize::MAX).lines
}

fn height(part: &Part, w: i32, text: &mut TextRenderer, t: &Theme) -> i32 {
    let lines = |words: &str, style: LineStyle, text: &mut TextRenderer| {
        text.wrap(words, style.style, words_w(w, t), usize::MAX).lines.len() as i32
    };
    match part {
        Part::Title(words) => t.mm(TITLE_MM) + (lines(words, title_style(t), text) - 1) * title_style(t).line,
        Part::Label(words) => lines(words, t.text.status, text) * t.text.status.line,
        Part::Note(note, variants, small_print, airy) => {
            let most = std::iter::once(note).chain(variants).map(|n| note_lines(n, w, text, t).len()).max();
            let lines = most.unwrap_or(0) + note_lines(small_print.as_deref().unwrap_or(""), w, text, t).len();
            let foot = if *airy { t.mm(NOTE_FOOT_MM) } else { 0 };
            (t.mm(NOTE_TOP_MM) + lines as i32 * t.text.detail.line + foot).max(t.mm(NOTE_LEAST_MM))
        }
        Part::Stepper { .. } => t.target,
        Part::Picture(_, mm) => t.mm(*mm),
        Part::Tiles { slots, columns, fills, first_mm } => {
            let columns = fitting_columns(slots, *columns, *fills, *first_mm, w, text, t).0;
            let rows = slots.len().div_ceil(columns) as i32;
            rows * (tile_h(slots, t) + t.sizes.gap) - t.sizes.gap
        }
    }
}

fn tile_h(slots: &[Slot], t: &Theme) -> i32 {
    match slots.first() {
        Some(Slot { face: Face::Icon(_), .. }) => t.sizes.tile_h_quick,
        Some(Slot { face: Face::Taps { .. }, .. }) => t.mm(TAPS_MM),
        Some(Slot { icon: Some(_), .. }) => t.sizes.nav_h,
        _ => t.target,
    }
}

/// How many tiles go beside each other: `columns` (all of them for 0), or
/// fewer where a label doesn't fit its tile. Whether it had to be fewer.
fn fitting_columns(
    slots: &[Slot],
    columns: usize,
    fills: bool,
    first_mm: f32,
    w: i32,
    text: &mut TextRenderer,
    t: &Theme,
) -> (usize, bool) {
    let n = slots.len().max(1);
    let wanted = if columns == 0 { n } else { columns };
    let tries: Vec<usize> =
        if columns == 0 { (1..=n).map(|k| n.div_ceil(k)).collect() } else { (1..=columns).rev().collect() };
    for tried in tries {
        let grid = widths(tried, if tried == wanted { first_mm } else { 0.0 }, w, t);
        // The tiles left over share the last line (`show`).
        let last = if fills || tried != wanted { n % tried } else { 0 };
        let shared = widths(last.max(1), 0.0, w, t);
        let width = |i: usize| if i >= n - last { shared[i - (n - last)] } else { grid[i % tried] };
        if slots.iter().enumerate().all(|(i, slot)| label_fits(slot, width(i), text, t)) {
            return (tried, tried != wanted);
        }
    }
    (1, wanted != 1)
}

/// The widths of `columns` tiles in a line `w` wide, the first `first_mm`.
fn widths(columns: usize, first_mm: f32, w: i32, t: &Theme) -> Vec<i32> {
    let gap = t.sizes.gap;
    if first_mm == 0.0 || columns < 2 {
        return Rect::new(0, 0, w, 1).columns(columns, gap).into_iter().map(|c| c.w).collect();
    }
    let first = t.mm(first_mm);
    let rest = Rect::new(0, 0, w - first - gap, 1).columns(columns - 1, gap);
    std::iter::once(first).chain(rest.into_iter().map(|c| c.w)).collect()
}

fn label_fits(slot: &Slot, w: i32, text: &mut TextRenderer, t: &Theme) -> bool {
    match slot.face {
        Face::Icon(_) | Face::Taps { .. } => {
            let style = t.text.tile_label.style;
            text.width(&slot.label, style.size(style.size * 0.8)) <= (w - t.sizes.gap) as f32
        }
        Face::Swatch(_) | Face::Font(_) => true,
        Face::Value(_) => {
            let style = t.text.option.style;
            text.width(&slot.label, style.size(style.size * 0.8)) <= (w - t.sizes.gap) as f32
        }
        Face::Text if slot.icon.is_some() => true,
        Face::Text => {
            let (style, lines) = choice_lines(text, &slot.label, t.text.option.style, w, t);
            lines.into_iter().all(|line| text.width(line, style) <= (w - 2 * t.mm(0.3)) as f32)
        }
    }
}

fn show(part: Part, rect: Rect, text: &mut TextRenderer, t: &Theme, out: &mut Vec<Shown>) {
    let words = |words: &str, style: LineStyle, gray: u8, top: i32, text: &mut TextRenderer| {
        let rect = Rect::new(rect.x + t.mm(WORDS_PAD_MM), rect.y + top, words_w(rect.w, t), rect.h - top);
        Shown::Words { lines: text.wrap(words, style.style, rect.w, usize::MAX).lines, style, gray, rect }
    };
    match part {
        Part::Title(title) => {
            out.push(words(&title, title_style(t), INK, (t.mm(TITLE_MM) - title_style(t).line) / 2, text))
        }
        Part::Label(label) => out.push(words(&label, t.text.status, INK_SOFT, 0, text)),
        Part::Picture(row, _) => out.push(Shown::Picture { row, rect }),
        Part::Note(note, _, small_print, _) => {
            let top = t.mm(NOTE_TOP_MM);
            let below = top + note_lines(&note, rect.w, text, t).len() as i32 * t.text.detail.line;
            if !note.is_empty() {
                out.push(words(&note, t.text.detail, INK, top, text));
            }
            if let Some(small_print) = small_print {
                out.push(words(&small_print, t.text.detail, INK_SOFT, below, text));
            }
        }
        Part::Stepper { row, value, less, more, types, enabled } => {
            let side = || SideLabel { text: String::new(), style: t.text.bar_title.style };
            let mut steps = Stepper::new(side(), side(), value);
            (steps.can_less, steps.can_more, steps.enabled) = (less, more, enabled);
            steps.place(rect, t.mm(STEP_W_MM));
            out.push(Shown::Stepper { row, steps, value: Press::default(), types });
        }
        Part::Tiles { slots, columns, fills, first_mm } => {
            let (columns, fewer) = fitting_columns(&slots, columns, fills, first_mm, rect.w, text, t);
            let gap = t.sizes.gap;
            let rows = slots.len().div_ceil(columns) as i32;
            let h = (rect.h - (rows - 1) * gap) / rows;
            let last = slots.len() % columns;
            let count = slots.len();
            let grid = widths(columns, if fewer { 0.0 } else { first_mm }, rect.w, t);
            for (i, slot) in slots.into_iter().enumerate() {
                let (line, at) = (i / columns, i % columns);
                let y = rect.y + line as i32 * (h + gap);
                // The tiles left over share the last line, or keep to the columns.
                let alone = (fills || fewer) && last > 0 && i >= count - last;
                let shared = if alone { widths(last, 0.0, rect.w, t) } else { Vec::new() };
                let widths = if alone { &shared } else { &grid };
                let x = rect.x + widths[..at].iter().map(|w| w + gap).sum::<i32>();
                out.push(tile(slot, Rect::new(x, y, widths[at], h)));
            }
        }
    }
}

fn tile(slot: Slot, rect: Rect) -> Shown {
    let Slot { row, event, label, face, icon, on, enabled, waiting } = slot;
    let mut tile = match (&face, icon) {
        (Face::Icon(icon), _) => Tile::new(*icon, label.as_str()),
        (Face::Swatch(tint), _) => Tile::swatch(*tint),
        // Drawn here, on an empty tile.
        (Face::Taps { .. } | Face::Font(_) | Face::Value(_), _) => Tile::choice(""),
        (Face::Text, Some(icon)) => Tile::wide(icon, label.as_str()),
        (Face::Text, None) => Tile::choice(label.as_str()),
    }
    .switched(on);
    (tile.idle, tile.waiting) = (!enabled, waiting);
    tile.place(rect);
    Shown::Tile { row, event, enabled, tile, label, face }
}

/// The touch under way on `old` goes on on `new`, the same control.
fn keep_touch(new: &mut Shown, old: &mut Shown) {
    match (new, old) {
        (Shown::Tile { row, event, tile, .. }, Shown::Tile { row: was, event: did, tile: old, .. }) => {
            let same = match (*event, *did) {
                (RowEvent::Choose(a), RowEvent::Choose(b)) => a == b,
                (a, b) => std::mem::discriminant(&a) == std::mem::discriminant(&b),
            };
            if same && row == was && !tile.idle {
                tile.keep_press(old);
            }
        }
        (Shown::Stepper { row, steps, value, .. }, Shown::Stepper { row: was, steps: old, value: held, .. })
            if row == was =>
        {
            steps.keep_press(old);
            *value = *held;
        }
        _ => {}
    }
}

/// − value +. A value that can be typed takes a tap.
fn draw_stepper(cx: &mut DrawCx, steps: &Stepper, types: bool) {
    let t = cx.theme;
    let radius = t.sizes.radius_tile as f32;
    let (less, value, more) = steps.parts();
    for (rect, step, on) in [(less, Step::Less, steps.can_less), (more, Step::More, steps.can_more)] {
        let on = on && steps.enabled;
        let ink = if on { INK } else { INK_OFF };
        cx.canvas.fill_rounded_rect(rect, radius, PAPER);
        if on {
            cx.targets.push(Target::new(rect, Look::Inverted, rect, t.sizes.radius_tile).held(Held::Repeats));
        }
        let (long, thick) = (t.mm(SIGN_LONG_MM), t.mm(SIGN_THICK_MM).max(1));
        cx.fill(Rect::centered(rect.center(), long, thick), ink);
        if step == Step::More {
            cx.fill(Rect::centered(rect.center(), thick, long), ink);
        }
    }
    let hit = value;
    let value = value.inset_xy(t.sizes.gap, 0);
    if types && steps.enabled {
        cx.tap(hit, Look::Inverted, value, t.sizes.radius_tile);
    }
    let ink = if steps.enabled { INK } else { INK_OFF };
    let line = t.text.bar_title;
    let style = shrink_to(cx.text, &steps.value, line.style, value.w - 2 * t.mm(0.3), 0.7);
    cx.label(&steps.value, LineStyle { style, ..line }, ink, value, HAlign::Center);
}

/// A small page with the area that turns back shaded, and the label under it.
fn draw_taps(cx: &mut DrawCx, tile: &Tile, label: &str, half: bool, right: bool) {
    let t = cx.theme;
    let (r, ink) = (tile.rect(), tile.ink());
    let words = t.text.tile_label;
    let (gap, border) = (t.mm(PAGE_GAP_MM), t.mm(PAGE_LINE_MM).max(1));
    let h = t.mm(PAGE_H_MM).min(r.h - words.line - gap - 2 * t.sizes.gap);
    let w = t.mm(PAGE_W_MM) * h / t.mm(PAGE_H_MM);
    let page = Rect::new(r.x + (r.w - w) / 2, r.y + (r.h - h - gap - words.line) / 2, w, h);
    let (zone, rest) = {
        let size = if half { w / 2 } else { w / 3 };
        if right {
            page.split_left(size)
        } else {
            let (zone, rest) = page.split_right(size);
            (zone, rest)
        }
    };
    let radius = t.mm(PAGE_RADIUS_MM) as f32;
    let shade = if ink == PAPER { INK_SOFT } else { BAR };
    cx.canvas.fill_rounded_rect(zone, radius, shade);
    let edge = zone.w / 2;
    cx.fill(if right { zone.split_right(edge).0 } else { zone.split_left(edge).0 }, shade);
    cx.canvas.stroke_rounded_rect(page, radius, border as f32, ink);
    let arrow = t.mm(PAGE_ARROW_MM);
    cx.icon(Icon::ArrowLeft, zone, arrow, ink);
    cx.icon(Icon::ArrowRight, rest, arrow, ink);
    let style = crate::ui::widgets::tile::stacked_style(cx.text, label, words.style, r.w, t.sizes.gap);
    let line = Rect::new(r.x, page.bottom() + gap, r.w, words.line);
    cx.label(label, LineStyle { style, ..words }, ink, line, HAlign::Center);
}

/// A choice's name over what it says now.
fn draw_value(cx: &mut DrawCx, tile: &Tile, name: &str, value: Option<&str>) {
    let t = cx.theme;
    let (words, under) = (t.text.option, t.text.detail);
    let r = tile.rect();
    let style = crate::ui::widgets::tile::stacked_style(cx.text, name, words.style, r.w, t.sizes.gap);
    let words = LineStyle { style, ..words };
    let Some(value) = value else { return cx.label(name, words, tile.ink(), r, HAlign::Center) };
    let line = t.mm(VALUE_LINE_MM);
    let top = r.y + (r.h - words.line - line) / 2;
    cx.label(name, words, tile.ink(), Rect::new(r.x, top, r.w, words.line), HAlign::Center);
    // Gray only on a white tile that can be tapped.
    let gray = if tile.ink() == INK { INK_SOFT } else { tile.ink() };
    let room = Rect::new(r.x, top + words.line, r.w, line).inset_xy(t.mm(WORDS_PAD_MM), 0);
    let cut = cx.text.wrap(value, under.style, room.w, 1).lines.pop().map_or_else(String::new, |line| line.text);
    cx.label(&cut, under, gray, room, HAlign::Center);
}

/// A font's name in the font itself.
fn draw_font(cx: &mut DrawCx, tile: &Tile, name: &str, file: Option<&std::path::Path>) {
    let t = cx.theme;
    let family = cx.text.book_family(name, file);
    let style = TextStyle::new(t.mm(FONT_NAME_MM) as f32, Weight::Regular, family);
    let r = tile.rect().inset_xy(t.sizes.gap, 0);
    let style = LineStyle { style: shrink_to(cx.text, name, style, r.w, 0.7), line: t.text.row_title.line };
    cx.label(name, style, tile.ink(), r, HAlign::Center);
}

#[cfg(test)]
impl PanelView {
    pub(super) fn rect(&self) -> Rect {
        self.frame.as_ref().expect("laid out").rect()
    }

    /// The tile of `row`'s option `index` (its only one for a switch or a
    /// link).
    pub(super) fn tile(&self, row: RowId, index: usize) -> Option<&Tile> {
        self.shown.iter().find_map(|shown| match shown {
            Shown::Tile { row: id, event, tile, .. } if *id == row => {
                (!matches!(event, RowEvent::Choose(i) if *i != index)).then_some(tile)
            }
            _ => None,
        })
    }

    /// Where the first tile of `row`, or its picture, is.
    pub(super) fn tile_named(&self, row: &str) -> Option<Rect> {
        self.shown.iter().find_map(|shown| match shown {
            Shown::Tile { row: id, tile, .. } if *id == row => Some(tile.rect()),
            Shown::Picture { row: id, rect } if *id == row => Some(*rect),
            _ => None,
        })
    }

    /// Where all its tiles are, and its words.
    pub(super) fn tiles(&self) -> impl Iterator<Item = Rect> {
        self.shown.iter().filter_map(|shown| match shown {
            Shown::Tile { tile, .. } => Some(tile.rect()),
            _ => None,
        })
    }

    pub(super) fn words(&self) -> impl Iterator<Item = Rect> {
        self.shown.iter().filter_map(|shown| match shown {
            Shown::Words { rect, lines, style, .. } => Some(Rect { h: lines.len() as i32 * style.line, ..*rect }),
            _ => None,
        })
    }

    /// What it says, without spaces: a line can break at one.
    pub(super) fn says(&self) -> String {
        let lines = self.shown.iter().filter_map(|shown| match shown {
            Shown::Words { lines, .. } => Some(lines),
            _ => None,
        });
        lines.flatten().flat_map(|line| line.text.split_whitespace()).collect()
    }

    /// Where `row`'s −, value and + are.
    pub(super) fn steps(&self, row: RowId) -> Option<(Rect, Rect, Rect)> {
        self.shown.iter().find_map(|shown| match shown {
            Shown::Stepper { row: id, steps, .. } if *id == row => Some(steps.parts()),
            _ => None,
        })
    }

    /// What doesn't fit: a row out of the panel, a label out of its tile.
    pub(super) fn fit_errors(&self, text: &mut TextRenderer, t: &Theme) -> Vec<String> {
        let content = self.frame.as_ref().expect("laid out").content();
        let mut errors = Vec::new();
        for shown in &self.shown {
            let (what, rect) = match shown {
                Shown::Words { lines, style, rect, .. } => {
                    let h = lines.len() as i32 * style.line;
                    if h > rect.h {
                        errors.push(format!("{:?} is higher than its place", lines[0].text));
                    }
                    if lines.iter().any(|line| text.width(&line.text, style.style) > rect.w as f32 + 1.0) {
                        errors.push(format!("{:?} is wider than the panel", lines[0].text));
                    }
                    (lines.first().map_or("", |line| line.text.as_str()), Rect { h, ..*rect })
                }
                Shown::Tile { tile, label, .. } => {
                    let (needs, room) = tile.label_fit(t, text);
                    if needs > room {
                        errors.push(format!("{label:?} needs {needs} of {room}"));
                    }
                    if tile.rect().h < t.mm(7.0) {
                        errors.push(format!("the tile {label:?} is too low"));
                    }
                    (label.as_str(), tile.rect())
                }
                Shown::Stepper { row, steps, .. } => (*row, steps.rect()),
                Shown::Picture { row, rect } => (*row, *rect),
            };
            if rect.bottom() > content.bottom() + 1 || rect.right() > content.right() + 1 {
                errors.push(format!("{what:?} leaves the panel: {rect:?} in {content:?}"));
            }
        }
        errors
    }
}
