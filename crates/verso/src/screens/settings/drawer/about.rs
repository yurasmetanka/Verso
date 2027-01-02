//! What the picked tile does, and the button that puts it in the panel or takes
//! it out. They stand on the block, the button on the side of the hand. Where a
//! low screen has no room for that they take the place of the text at the top,
//! or the one under the panel.
use crate::geom::Rect;
use crate::gfx::{Family, HAlign, TextRenderer, TextStyle, Weight};
use crate::i18n::L10n;
use crate::screens::top_drawer::Tile;
use crate::ui::press::Look;
use crate::ui::theme::{BAR, INK, INK_SOFT, LineStyle, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::side_panel::Side;

use super::layout::{Block, Layout};
use super::order::Order;

/// Down to the block.
const ABOVE_BLOCK_MM: f32 = 2.4;
/// Between the text and the button.
const BEFORE_BUTTON_MM: f32 = 2.0;
/// Above the line that says that the panel is full.
const ABOVE_FULL_MM: f32 = 0.5;
/// How wide the button is at least, and the space beside its label.
const BUTTON_W_MM: f32 = 21.2;
const BUTTON_PAD_MM: f32 = 3.0;

fn style(size: f32, line: f32, weight: Weight, t: &Theme) -> LineStyle {
    LineStyle { style: TextStyle::new(t.pt(size), weight, Family::Sans), line: t.pt(line) as i32 }
}

fn name_style(t: &Theme) -> LineStyle {
    style(9.6, 12.0, Weight::SemiBold, t)
}

fn line_style(t: &Theme) -> LineStyle {
    style(7.2, 10.1, Weight::Regular, t)
}

fn full_style(t: &Theme) -> LineStyle {
    style(7.7, 10.1, Weight::Regular, t)
}

fn button_style(t: &Theme) -> LineStyle {
    style(8.2, 10.1, Weight::Regular, t)
}

/// The height it takes on the block, with its text on two lines.
pub(super) fn room(t: &Theme) -> i32 {
    name_style(t).line + 2 * line_style(t).line + t.mm(ABOVE_BLOCK_MM)
}

/// What can be done with the tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    PutIn,
    TakeOut,
    /// Settings: it can't leave.
    Stays,
    /// No tile comes in until one leaves.
    Full,
}

impl End {
    pub(super) fn of(tile: Tile, order: &Order) -> Self {
        match order.shown().contains(&tile) {
            _ if tile == Tile::Settings => End::Stays,
            true => End::TakeOut,
            false if order.is_full() => End::Full,
            false => End::PutIn,
        }
    }

    fn label(self) -> &'static str {
        match self {
            End::PutIn => "drawer-edit-put-in",
            End::TakeOut => "drawer-edit-take-out",
            End::Stays => "drawer-edit-stays",
            End::Full => "drawer-edit-full",
        }
    }
}

/// What a tile does, in a line.
pub(super) fn line(tile: Tile, l10n: L10n) -> String {
    let id = match tile {
        Tile::Wifi => "drawer-about-wifi",
        Tile::Bluetooth => "drawer-about-bluetooth",
        Tile::DarkMode => "drawer-about-dark",
        Tile::Orientation => "drawer-about-rotate",
        Tile::Refresh => "drawer-about-refresh",
        Tile::Transfer => "drawer-about-transfer",
        Tile::TapTurns => "drawer-about-page-taps",
        Tile::Exit => "drawer-about-exit",
        Tile::Settings => "drawer-about-settings",
        Tile::Sleep => "drawer-about-sleep",
        Tile::Sync => "drawer-about-sync",
        Tile::Calibre => "drawer-about-calibre",
        Tile::PageAnimation => "drawer-about-animation",
        Tile::SwipeFlashes => "drawer-about-slide-flash",
        Tile::DeepBlacks => "drawer-about-deep-blacks",
        Tile::Screenshot => "drawer-about-screenshot",
        Tile::Report => "drawer-about-report",
        Tile::About => "drawer-about-about",
        Tile::Ssh => "drawer-about-ssh",
        Tile::SwapPageButtons => "drawer-about-swap-keys",
    };
    l10n.fmt(id, &[("device", crate::platform::device_name().into())])
}

/// A line of text and where it is.
struct Line {
    text: String,
    style: LineStyle,
    rect: Rect,
}

/// All of it in its place.
pub(super) struct About {
    lines: Vec<Line>,
    end: End,
    /// The button, or the words in its place. None when the panel is full.
    end_rect: Option<Rect>,
    /// The text at the top gives way to it.
    pub(super) hides_text: bool,
    /// What it covers.
    pub(super) rect: Rect,
}

impl About {
    /// `text_bottom` is where the text at the top ends.
    pub(super) fn new(
        (tile, end): (Tile, End),
        layout: &Layout,
        area: Rect,
        text_bottom: i32,
        text: &mut TextRenderer,
        t: &Theme,
        l10n: L10n,
    ) -> Self {
        let words = Words { name: tile.label(l10n).into_owned(), line: line(tile, l10n), end, l10n };
        let (gap, margin) = (t.sizes.gap, t.sizes.margin_page);
        let (panel, block) = (layout.panel.rect(), layout.block.rect());

        let row = block.inset_xy(margin, 0);
        let about = words.beside(row, layout.side, text, t);
        let down = block.y - t.mm(ABOVE_BLOCK_MM) - about.rect.bottom();
        let on_block = about.moved(down);
        let is_clear = on_block.rect.inset(-gap).intersect(&panel).is_none();
        if is_clear && on_block.rect.y >= text_bottom + gap {
            return on_block;
        }
        if is_clear && on_block.rect.y >= layout.title.bottom() {
            return Self { hides_text: true, ..on_block };
        }
        let at_top = words.stacked(layout.text, layout.side, text, t);
        if at_top.rect.bottom() <= layout.text.bottom() || matches!(layout.block, Block::Across(_)) {
            return Self { hides_text: true, ..at_top };
        }
        let y = panel.bottom() + t.sizes.gap_row;
        let under = Rect { y, h: area.bottom() - y, ..panel }.inset_xy(t.sizes.pad_panel, 0);
        words.stacked(under, layout.side, text, t)
    }

    fn moved(self, dy: i32) -> Self {
        let lines = self.lines.into_iter().map(|line| Line { rect: line.rect.moved(0, dy), ..line }).collect();
        let end_rect = self.end_rect.map(|rect| rect.moved(0, dy));
        Self { lines, end_rect, rect: self.rect.moved(0, dy), ..self }
    }

    /// Where the button takes touches, if there is one.
    pub(super) fn button(&self) -> Option<Rect> {
        self.end_rect.filter(|_| matches!(self.end, End::PutIn | End::TakeOut))
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        for line in &self.lines {
            cx.label(&line.text, line.style, INK, line.rect, HAlign::Left);
        }
        let Some(rect) = self.end_rect else { return };
        let label = cx.l10n.t(self.end.label());
        if self.button().is_none() {
            return cx.label(&label, t.text.author, INK_SOFT, rect, HAlign::Left);
        }
        let radius = t.sizes.radius_tile;
        cx.canvas.fill_rounded_rect(rect, radius as f32, BAR);
        cx.label(&label, button_style(t), INK, rect, HAlign::Center);
        cx.tap(rect, Look::Inverted, rect, radius);
    }

    #[cfg(test)]
    pub(super) fn words(&self) -> Vec<&str> {
        self.lines.iter().map(|line| line.text.as_str()).collect()
    }

    /// The parts that are wider than their place.
    #[cfg(test)]
    pub(super) fn cut(&self, text: &mut TextRenderer, t: &Theme, l10n: L10n) -> Vec<String> {
        let parts = self.lines.iter().map(|line| (line.text.clone(), line.style, line.rect));
        let end = self.end_rect.map(|rect| {
            let style = if self.button().is_some() { button_style(t) } else { t.text.author };
            (l10n.t(self.end.label()).into_owned(), style, rect)
        });
        let is_cut = |(words, style, rect): &(String, LineStyle, Rect)| text.width(words, style.style) > rect.w as f32;
        parts.chain(end).filter(is_cut).map(|(words, ..)| words).collect()
    }
}

/// What it says, not placed yet.
struct Words {
    name: String,
    line: String,
    end: End,
    l10n: L10n,
}

impl Words {
    /// The text from the top of `area`, wrapped to its width; and its bottom.
    fn lines(&self, area: Rect, text: &mut TextRenderer, t: &Theme) -> (Vec<Line>, i32) {
        let full = (self.end == End::Full).then(|| self.l10n.t(self.end.label()).into_owned());
        let parts = [(self.name.clone(), name_style(t), 0), (self.line.clone(), line_style(t), 0)];
        let mut y = area.y;
        let mut lines = Vec::new();
        for (words, style, above) in parts.into_iter().chain(full.map(|f| (f, full_style(t), t.mm(ABOVE_FULL_MM)))) {
            y += above;
            for line in super::wrapped(&words, style.style, area.w, text) {
                lines.push(Line { text: line, style, rect: Rect { y, h: style.line, ..area } });
                y += style.line;
            }
        }
        (lines, y)
    }

    /// How wide the button is, or what stands in its place.
    fn end_w(&self, text: &mut TextRenderer, t: &Theme) -> Option<i32> {
        let label = self.l10n.t(self.end.label());
        let mut width = |style: LineStyle| text.width(&label, style.style).ceil() as i32;
        match self.end {
            End::PutIn | End::TakeOut => {
                Some((width(button_style(t)) + 2 * t.mm(BUTTON_PAD_MM)).max(t.mm(BUTTON_W_MM)))
            }
            End::Stays => Some(width(t.text.author) + 1),
            End::Full => None,
        }
    }

    /// In a row at the top of `area`, the button on `side`.
    fn beside(&self, area: Rect, side: Side, text: &mut TextRenderer, t: &Theme) -> About {
        let end_w = self.end_w(text, t);
        let taken = end_w.map_or(0, |w| w + t.mm(BEFORE_BUTTON_MM));
        let (words, end) = match side {
            Side::Left => (area.split_left(taken).1, area.split_left(end_w.unwrap_or(0)).0),
            Side::Right => (area.split_right(taken).1, area.split_right(end_w.unwrap_or(0)).0),
        };
        let (lines, bottom) = self.lines(words, text, t);
        let text_h = bottom - area.y;
        let h = text_h.max(t.target);
        let middle = |h: i32, of: i32| area.y + (h - of) / 2;
        let down = middle(h, text_h) - area.y;
        About {
            lines: lines.into_iter().map(|line| Line { rect: line.rect.moved(0, down), ..line }).collect(),
            end: self.end,
            end_rect: end_w.map(|_| Rect { y: middle(h, t.target), h: t.target, ..end }),
            hides_text: false,
            rect: Rect { h, ..area },
        }
    }

    /// From the top of `area`, the button under the text.
    fn stacked(&self, area: Rect, side: Side, text: &mut TextRenderer, t: &Theme) -> About {
        let (lines, bottom) = self.lines(area, text, t);
        let end_rect = self.end_w(text, t).map(|w| {
            let x = if side == Side::Left { area.x } else { area.right() - w };
            Rect::new(x, bottom + t.sizes.gap, w, t.target)
        });
        let bottom = end_rect.map_or(bottom, |rect| rect.bottom());
        About { lines, end: self.end, end_rect, hides_text: false, rect: Rect { h: bottom - area.y, ..area } }
    }
}
