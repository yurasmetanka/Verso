//! What says where a problem report made from Settings was saved, and where to
//! send it: the address of a new issue, also as a QR code for a phone. Verso
//! never sends the report itself.
use crate::gfx::Icon;
#[cfg(test)]
use crate::gfx::TextRenderer;
use crate::i18n::L10n;
use crate::links;
use crate::screens::question::page_area;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, LineStyle, Theme};
use crate::ui::widget::DrawCx;

use super::qr_panel::QrPanel;

/// The panel's widths (`QrPanel::sized`): the address stays on one line.
const WIDTHS_MM: [f32; 2] = [62.0, 57.0];

pub(super) struct SavedReport {
    panel: QrPanel,
    title: String,
    /// To scan the code or open the address, the address, and what to attach.
    words: [String; 3],
}

impl SavedReport {
    pub(super) fn new(filename: &str, l10n: L10n) -> Self {
        let path = crate::report::shown_path(filename);
        Self {
            panel: QrPanel::new(Icon::Check, l10n.t("action-ok")).sized(WIDTHS_MM),
            title: l10n.t("report-saved-title").into_owned(),
            words: [
                l10n.t("report-send-open").into_owned(),
                links::shown(links::NEW_ISSUE).to_owned(),
                l10n.fmt("report-send-attach", &[("path", path.into())]),
            ],
        }
    }

    fn styled<'a>(words: &'a [String; 3], t: &Theme) -> [(&'a str, LineStyle); 3] {
        words.each_ref().map(|words| (words.as_str(), t.text.detail))
    }

    pub(super) fn draw(&mut self, cx: &mut DrawCx) {
        if cx.bare {
            // A question over everything has its place.
            return;
        }
        let page = page_area(cx);
        let words = Self::styled(&self.words, cx.theme);
        self.panel.place(cx.text, page, cx.hand, &words, cx.theme);
        self.panel.draw(cx, &self.title, Some(links::NEW_ISSUE));
        for ((words, style), rect) in words.into_iter().zip(&self.panel.words) {
            cx.lines(words, style, INK, *rect);
        }
    }

    /// Whether the touch closes it.
    pub(super) fn on_gesture(&mut self, g: &Gesture) -> bool {
        self.panel.on_gesture(g)
    }
}

#[cfg(test)]
impl SavedReport {
    pub(super) fn words(&self) -> &[String; 3] {
        &self.words
    }

    pub(super) fn ok(&self) -> crate::geom::Rect {
        self.panel.answer_rect()
    }
}

/// The panel, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: crate::geom::Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::geom::Rect;
    let mut this = SavedReport::new("report-20261122-123000.txt", l10n);
    let s = &t.sizes;
    let page = Rect { y: screen.y + s.status_h, h: screen.h - s.status_h - s.reading_bar_h, ..screen };
    let words = SavedReport::styled(&this.words, t);
    this.panel.place(text, page, side, &words, t);
    let mut parts = this.panel.fit_parts("Report saved", &this.title, &words, text, t);
    // The address is typed from here: it stays on one line.
    let address = text.width(words[1].0, words[1].1.style).ceil() as i32;
    parts.push(crate::ui::fit::Parts::new("Report address", this.panel.rect(), []).title(this.panel.words[1], address));
    parts
}
