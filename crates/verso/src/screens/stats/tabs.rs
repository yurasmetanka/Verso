//! Reading Stats' tabs: a row of names on the white page, right above the
//! bottom bar, with a thin line along its top and a black marker on the line
//! over the open one.

use std::borrow::Cow;

use crate::geom::Rect;
use crate::gfx::{HAlign, TextRenderer, Weight};
use crate::i18n::L10n;
use crate::platform::RefreshMode;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_FILL, INK_SOFT, LINE, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::button::shrink_to;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Week,
    Month,
    Year,
    AllTime,
    Books,
}

impl Tab {
    pub const ALL: [Tab; 5] = [Tab::Week, Tab::Month, Tab::Year, Tab::AllTime, Tab::Books];

    pub fn name(self, l10n: L10n) -> Cow<'static, str> {
        l10n.t(match self {
            Tab::Week => "stats-span-week",
            Tab::Month => "stats-span-month",
            Tab::Year => "stats-span-year",
            Tab::AllTime => "stats-span-all-time",
            Tab::Books => "stats-tab-books",
        })
    }
}

/// The open tab's name in a part `w` wide. All five are one size, smaller
/// where a long language's longest name needs it on a small screen.
pub fn name_style(text: &mut TextRenderer, w: i32, t: &Theme, l10n: L10n) -> LineStyle {
    let line = t.text.option;
    let bold = line.style.weight(Weight::SemiBold);
    let fitted = Tab::ALL.map(|tab| shrink_to(text, &tab.name(l10n), bold, w, 0.8));
    let size = fitted.iter().map(|style| style.size).fold(bold.size, f32::min);
    LineStyle { style: bold.size(size), ..line }
}

#[derive(Default)]
pub struct Tabs {
    pub open: Tab,
    rect: Rect,
    presses: [Press; 5],
}

impl Tabs {
    /// Right above `bar`, between the page's margins.
    pub fn place(&mut self, bar: Rect, t: &Theme) {
        let margin = t.sizes.margin_page;
        self.rect = Rect::new(bar.x + margin, bar.y - t.target, bar.w - 2 * margin, t.target);
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// Where `tab` is tapped.
    #[cfg(test)]
    pub fn tab_rect(&self, tab: Tab) -> Rect {
        self.rect.columns(Tab::ALL.len(), 0)[tab as usize]
    }

    pub fn pressed(&self) -> Option<usize> {
        self.presses.iter().position(Press::is_down)
    }

    /// The tab tapped, the open one too.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<Tab> {
        let mut tapped = None;
        for (tab, rect) in Tab::ALL.into_iter().zip(self.rect.columns(Tab::ALL.len(), 0)) {
            let event = self.presses[tab as usize].on_gesture(g, rect);
            if matches!(event, Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                tapped = Some(tab);
            }
        }
        tapped
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let line = t.sizes.divider;
        cx.fill(Rect { h: line, ..self.rect }, LINE);
        let bold = name_style(cx.text, self.rect.w / Tab::ALL.len() as i32, t, cx.l10n);
        for (tab, rect) in Tab::ALL.into_iter().zip(self.rect.columns(Tab::ALL.len(), 0)) {
            let (open, pressed) = (tab == self.open, self.presses[tab as usize].is_down());
            if pressed {
                let fill = rect.inset_xy(t.sizes.gap / 2, t.mm(0.9));
                cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, INK_FILL);
                cx.hint(fill, RefreshMode::Fast);
            }
            let ink = match (pressed, open) {
                (true, _) => PAPER,
                (_, true) => INK,
                _ => INK_SOFT,
            };
            let mut style = bold;
            if !open {
                style.style = style.style.weight(t.text.option.style.weight);
            } else {
                let inset = t.mm(2.03);
                let marker =
                    Rect::new(rect.x + inset, rect.y + line - t.mm(0.42), rect.w - 2 * inset, t.sizes.bar_line);
                cx.fill(marker, INK);
            }
            cx.label(&tab.name(cx.l10n), style, ink, rect, HAlign::Center);
        }
    }
}
