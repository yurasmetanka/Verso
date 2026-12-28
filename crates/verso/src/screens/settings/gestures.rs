//! The gestures of a book, each with a small picture of it: the last page of
//! setup, and General → Help → *Gestures*, which is the same list to come back
//! to. On a device without a light the one that slides it is left out.

use crate::geom::Rect;
use crate::gfx::{HAlign, TextRenderer};
use crate::i18n::L10n;
use crate::screens::{Action, EventCx};
use crate::store::{Hand, Store};
use crate::ui::theme::{INK, INK_SOFT, LINE, LineStyle, PAPER, Theme};
use crate::ui::widget::DrawCx;

use super::PageId;
use super::model::{Page, Row, RowEvent, RowId, Section};
use super::sketch::{self, Lines, Sketch};

/// A row, and its picture.
const ROW_MM: f32 = 17.61;
const PICTURE_H_MM: f32 = 12.95;
/// The least above and below a row's words, or its picture.
const PAD_MM: f32 = 1.0;
/// Between the picture and the words.
const GAP_MM: f32 = 3.39;
/// The word under the finger.
const WORD: u8 = 0x88;

const PAGE: sketch::Page = sketch::Page { w: 130.0, h: 170.0, line: 5.0, radius: 14.0 };
const TEXT: Lines = Lines { count: 7, x: 20.0, top: 24.0, step: 18.0, w: 90.0, last: 56.0, h: 6.0 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Touch {
    Menu,
    Drawer,
    Word,
    Mark,
    Light,
}

impl Touch {
    const ALL: [Touch; 5] = [Touch::Menu, Touch::Drawer, Touch::Word, Touch::Mark, Touch::Light];

    /// Those that do something on this device.
    pub(super) fn all(store: &Store) -> impl Iterator<Item = Touch> {
        let light = store.has_light();
        Self::ALL.into_iter().filter(move |&touch| light || touch != Touch::Light)
    }

    pub(super) fn id(self) -> RowId {
        match self {
            Touch::Menu => "menu",
            Touch::Drawer => "drawer",
            Touch::Word => "word",
            Touch::Mark => "mark",
            Touch::Light => "light",
        }
    }

    fn named(id: RowId) -> Option<Touch> {
        Self::ALL.into_iter().find(|touch| touch.id() == id)
    }

    fn words(self, light: bool, l10n: L10n) -> (String, String) {
        let (name, line) = match self {
            Touch::Menu => ("gesture-menu", "gesture-menu-line"),
            Touch::Drawer if light => ("gesture-drawer", "gesture-drawer-line"),
            Touch::Drawer => ("gesture-drawer", "gesture-drawer-no-light"),
            Touch::Word => ("gesture-word", "gesture-word-line"),
            Touch::Mark => ("gesture-mark", "gesture-mark-line"),
            Touch::Light => ("gesture-light", "gesture-light-line"),
        };
        (l10n.t(name).into_owned(), l10n.t(line).into_owned())
    }
}

/// How the rows are shown: the store says what the device has, and `scale`
/// how much of their full height they get.
#[derive(Clone, Copy)]
pub(super) struct Rows<'a> {
    pub(super) store: &'a Store,
    pub(super) scale: f32,
}

/// A row's words as they wrap.
fn wrapped(rows: Rows, touch: Touch, w: i32, text: &mut TextRenderer, t: &Theme) -> Vec<(String, LineStyle, u8)> {
    let (name, line) = touch.words(rows.store.has_light(), rows.store.l10n());
    let room = w - t.mm(PICTURE_H_MM * PAGE.w / PAGE.h) - t.mm(GAP_MM);
    let mut lines = Vec::new();
    for (words, style, gray) in [(name, t.text.row_title, INK), (line, t.text.author, INK_SOFT)] {
        let wrapped = text.wrap(&words, style.style, room, usize::MAX).lines;
        lines.extend(wrapped.into_iter().map(|line| (line.text, style, gray)));
    }
    lines
}

pub(super) fn height(rows: Rows, touch: Touch, w: i32, text: &mut TextRenderer, t: &Theme) -> i32 {
    let words: i32 = wrapped(rows, touch, w, text, t).iter().map(|(_, style, _)| style.line).sum();
    t.mm(ROW_MM * rows.scale).max(words + 2 * t.mm(PAD_MM))
}

/// Draws a row, with a line above it unless it is the first of its page.
pub(super) fn draw(rows: Rows, touch: Touch, first: bool, rect: Rect, cx: &mut DrawCx) {
    let t = cx.theme;
    if !first {
        cx.fill(Rect { h: t.sizes.divider, ..rect }, LINE);
    }
    let area = Rect { y: rect.y + t.sizes.divider, h: rect.h - t.sizes.divider, ..rect };
    let h = t.mm(PICTURE_H_MM).min(area.h - 2 * t.mm(PAD_MM));
    let w = (h as f32 * PAGE.w / PAGE.h).round() as i32;
    let column = t.mm(PICTURE_H_MM * PAGE.w / PAGE.h);
    let picture = Rect::new(area.x + (column - w) / 2, area.y + (area.h - h) / 2, w, h);
    draw_picture(touch, rows.store.settings().hand(), picture, cx);

    let lines = wrapped(rows, touch, rect.w, cx.text, t);
    let x = rect.x + column + t.mm(GAP_MM);
    let mut y = area.y + (area.h - lines.iter().map(|(_, style, _)| style.line).sum::<i32>()) / 2;
    for (line, style, gray) in &lines {
        cx.label(line, *style, *gray, Rect::new(x, y, rect.right() - x, style.line), HAlign::Left);
        y += style.line;
    }
}

fn draw_picture(touch: Touch, hand: Hand, rect: Rect, cx: &mut DrawCx) {
    const ARROW: (f32, f32) = (13.0, 7.0);
    let mut sketch = Sketch::new(cx, rect, PAGE.w);
    sketch.paper(&PAGE);
    sketch.lines(&TEXT);
    let slide = |sketch: &mut Sketch, x: f32, dot: f32, from: f32, to: f32| {
        sketch.dot((x, dot), 13.0, INK);
        sketch.arrow((x, from), (x, to), ARROW.0, ARROW.1);
    };
    match touch {
        Touch::Menu => slide(&mut sketch, 65.0, 150.0, 128.0, 82.0),
        Touch::Drawer => slide(&mut sketch, 65.0, 20.0, 42.0, 88.0),
        Touch::Word => {
            sketch.fill((42.0, 66.0), 50.0, 22.0, WORD);
            sketch.dot((67.0, 86.0), 13.0, INK);
            sketch.ring((67.0, 86.0), 23.0, 4.0);
        }
        Touch::Mark => {
            sketch.fill((42.0, 66.0), 50.0, 22.0, WORD);
            sketch.dot((60.0, 84.0), 12.0, INK);
            sketch.dot((80.0, 84.0), 14.5, INK);
            sketch.dot((80.0, 84.0), 9.5, PAPER);
        }
        // On the edge under the thumb.
        Touch::Light => slide(&mut sketch, if hand == Hand::Left { 18.0 } else { 112.0 }, 120.0, 98.0, 52.0),
    }
    sketch.outline(&PAGE);
}

pub(super) struct GesturesPage {
    store: Store,
}

impl GesturesPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }

    fn rows(&self) -> Rows<'_> {
        Rows { store: &self.store, scale: 1.0 }
    }
}

impl Page for GesturesPage {
    fn id(&self) -> PageId {
        PageId::Gestures
    }

    fn sections(&self) -> Vec<Section> {
        vec![Section::new(Touch::all(&self.store).map(|touch| Row::custom(touch.id(), "")).collect())]
    }

    fn on_row(&mut self, _id: RowId, _event: RowEvent, _cx: &mut EventCx) -> Action {
        Action::None
    }

    fn custom_height(&self, id: RowId, w: i32, t: &Theme, text: &mut TextRenderer) -> i32 {
        Touch::named(id).map_or(0, |touch| height(self.rows(), touch, w, text, t))
    }

    fn draw_custom(&mut self, id: RowId, rect: Rect, cx: &mut DrawCx) {
        if let Some(touch) = Touch::named(id) {
            let first = rect.y <= cx.theme.sizes.content_y;
            draw(self.rows(), touch, first, rect, cx);
        }
    }
}
