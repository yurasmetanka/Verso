//! The panels beside the page that change how the book reads: `text` (with
//! its font list and More), `layout` (with what a part of a bar shows) and
//! `view` for PDFs and comics. They open on the menu's side.
//!
//! A panel edits the settings it is given and says so (`PanelEvent::Changed`);
//! the reader shows each change on the page at once, and the panel stays. A
//! touch that starts beside the panel and the bars is the page's: a tap closes
//! the panel, a hold shows the bare page (`Reader::peek`), and anything else
//! does nothing.

pub(super) mod layout;
pub(super) mod text;
pub(super) mod view;

use crate::geom::{Point, Rect};
use crate::gfx::HAlign;
use crate::screens::reader_menu::MenuEvent;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK_SOFT, Theme};
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::Tile;

pub(super) enum PanelEvent {
    Close,
    /// A hold on the page: show it bare until the finger lifts.
    Peek,
    /// The settings given to the panel were changed.
    Changed,
    /// More fonts…: open Downloads.
    MoreFonts,
    /// The status bar or the reading bar was used.
    Bars(MenuEvent),
}

/// Heights in the panels: a row of choices, a column of a number, a caption.
const CHOICE_MM: f32 = 9.0;
const COLUMN_MM: f32 = 29.8;
const CAPTION_MM: f32 = 2.9;
/// The width of the panels with four choices in a row, 620 px at 300 dpi.
const WIDE_MM: f32 = 52.5;

/// Whether the touch under way began on the page.
#[derive(Default)]
struct PageTouch(bool);

impl PageTouch {
    /// None: `g` is for the panel or the bars, which `ours` knows by where
    /// the touch began.
    fn take(&mut self, g: &Gesture, ours: impl Fn(Point) -> bool) -> Option<Option<PanelEvent>> {
        if let Gesture::Down(p) = g {
            self.0 = !ours(*p);
        }
        self.0.then_some(match g {
            Gesture::Tap(_) => Some(PanelEvent::Close),
            Gesture::LongPress(_) => Some(PanelEvent::Peek),
            _ => None,
        })
    }
}

/// A panel's tiles, by what they do, and the captions over them.
struct Controls<C> {
    tiles: Vec<(C, Tile)>,
    captions: Vec<(String, Rect)>,
}

impl<C: Copy> Controls<C> {
    fn new() -> Self {
        Self { tiles: Vec::new(), captions: Vec::new() }
    }

    /// Tiles that share `row` equally.
    fn row<const N: usize>(&mut self, row: Rect, gap: i32, tiles: [(C, Tile); N]) {
        for ((control, mut tile), cell) in tiles.into_iter().zip(row.columns(N, gap)) {
            tile.place(cell);
            self.tiles.push((control, tile));
        }
    }

    fn caption(&mut self, row: Rect, text: impl Into<String>, t: &Theme) {
        let inset = t.mm(0.5);
        self.captions.push((text.into(), Rect::new(row.x + inset, row.y, row.w - inset, row.h)));
    }

    /// The control tapped. A gray one takes no touches.
    fn on_gesture(&mut self, g: &Gesture) -> Option<C> {
        let tapped = |tile: &mut Tile| matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd));
        self.tiles.iter_mut().filter(|(_, tile)| !tile.dimmed).find_map(|(c, tile)| tapped(tile).then_some(*c))
    }

    fn pressed(&self) -> Option<usize> {
        self.tiles.iter().position(|(_, tile)| tile.is_pressed())
    }

    fn draw(&self, cx: &mut DrawCx) {
        let style = cx.theme.text.status;
        for (text, rect) in &self.captions {
            cx.label(text, style, INK_SOFT, *rect, HAlign::Left);
        }
        self.tiles.iter().for_each(|(_, tile)| tile.draw(cx));
    }
}

/// What a panel needs on a screen, for `screens/fit_tests.rs`: each label's
/// width against its tile's.
#[cfg(test)]
fn fit_parts<C>(
    name: &'static str,
    panel: Rect,
    controls: &Controls<C>,
    t: &Theme,
    text: &mut crate::gfx::TextRenderer,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    let mut parts: Vec<Parts> = Vec::new();
    for (_, tile) in &controls.tiles {
        let (needed, room) = tile.label_fit(t, text);
        parts.push(Parts::new(name, panel, []).title(Rect { w: room, ..tile.rect() }, needed));
    }
    for (caption, rect) in &controls.captions {
        let needed = text.width(caption, t.text.status.style).ceil() as i32;
        parts.push(Parts::new(name, panel, []).title(*rect, needed));
    }
    parts
}

/// All the panels in this language, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: crate::i18n::L10n,
) -> Vec<crate::ui::fit::Parts> {
    let mut samples = text::fit_samples(t, screen, text, l10n);
    samples.extend(layout::fit_samples(t, screen, text, l10n));
    samples.extend(view::fit_samples(t, screen, text, l10n));
    samples
}
