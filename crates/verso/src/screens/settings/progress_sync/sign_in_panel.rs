//! Signing in to Readest: a panel over the Server page at the side of the
//! hand, with the QR code of the link, the code to type instead, what is
//! waited for, and Cancel. On a low screen the words stand beside the QR code.
//! A sign-in that failed is a question instead: why, Try again and Cancel. A
//! tap outside cancels too. There is no countdown: it draws the step the page
//! last saw, and the page redraws it only when `SignInStep` changes.

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::screens::format;
use crate::screens::question::{Question, Reply, Title, page_area};
use crate::sync::service::SignInStep;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_SOFT, LineStyle, Theme};
use crate::ui::widget::DrawCx;

use super::super::qr_panel::QrPanel;

/// What a touch on the panel asks the page to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PanelEvent {
    Cancel,
    Retry,
}

/// Holds the place of the real link until it is here.
const USUAL_LINK: &str = "web.readest.com/link";

pub(super) struct SignInPanel {
    panel: QrPanel,
    /// Asked in its place once the sign-in has failed.
    failed: Option<Question<()>>,
}

/// The link as someone types it: no scheme, and the code is shown apart.
fn short_link(link: &str) -> &str {
    let link = link.strip_prefix("https://").unwrap_or(link);
    link.split_once('?').map_or(link, |(page, _)| page)
}

/// Where to type the code instead of scanning it.
fn open_text(step: &SignInStep, l10n: L10n) -> String {
    let link = if let SignInStep::Code { link, .. } = step { short_link(link) } else { USUAL_LINK };
    l10n.fmt("sync-readest-open", &[("link", link.into())])
}

fn code_style(t: &Theme) -> LineStyle {
    let title = t.text.page_title;
    LineStyle { style: title.style.tracking(0.125), ..title }
}

/// Why it failed, and what to do about it.
fn failed_question(why: String, l10n: L10n) -> Question<()> {
    let answers = [(Icon::Refresh, "common-try-again"), (Icon::Close, "action-cancel")];
    let answers = answers.map(|(icon, key)| (icon, l10n.t(key).into_owned()));
    Question::new((), Title::plain(l10n.t("sync-readest-sign-in")), why, answers.into())
}

/// Where to type the code, the code and what is waited for. They have the same
/// room before the code is here.
fn words<'a>(open: &'a str, code: &'a str, waiting: &'a str, t: &Theme) -> [(&'a str, LineStyle); 3] {
    [(open, t.text.detail), (code, code_style(t)), (waiting, t.text.detail)]
}

impl SignInPanel {
    pub(super) fn new(l10n: L10n) -> Self {
        Self { panel: QrPanel::new(Icon::Close, l10n.t("action-cancel")), failed: None }
    }

    pub(super) fn draw(&mut self, cx: &mut DrawCx, step: &SignInStep) {
        if cx.bare {
            // A question over everything has its place.
            return;
        }
        let (t, l10n) = (cx.theme, cx.l10n);
        if let SignInStep::Failed(error) = step {
            let why = format::sign_in_error(error, l10n);
            // The same one keeps the touch on it.
            let asked = self.failed.take().filter(|question| question.head.text == why);
            self.failed.insert(asked.unwrap_or_else(|| failed_question(why, l10n))).draw(cx);
            return;
        }
        self.failed = None;
        let (open, waiting) = (open_text(step, l10n), l10n.t("sync-readest-waiting"));
        let (code, link) = match step {
            SignInStep::Code { code, link, .. } => (code.as_str(), Some(link.as_str())),
            _ => ("", None),
        };
        let page = page_area(cx);
        self.panel.place(cx.text, page, cx.hand, &words(&open, code, &waiting, t), t);
        self.panel.draw(cx, &l10n.t("sync-readest-sign-in"), link);
        if link.is_some() {
            cx.lines(&open, t.text.detail, INK, self.panel.words[0]);
            cx.label(code, code_style(t), INK, self.panel.words[1], HAlign::Left);
            cx.lines(&waiting, t.text.detail, INK_SOFT, self.panel.words[2]);
        } else {
            let (plate, h) = (self.panel.plate, t.text.detail.line);
            let line = Rect { y: plate.center().y - h / 2, h, ..plate };
            cx.label(&l10n.t("sync-readest-getting-code"), t.text.detail, INK_SOFT, line, HAlign::Center);
        }
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<PanelEvent> {
        if let Some(question) = &mut self.failed {
            return question.on_gesture(g).map(|reply| match reply {
                Reply::Answer(0) => PanelEvent::Retry,
                _ => PanelEvent::Cancel,
            });
        }
        self.panel.on_gesture(g).then_some(PanelEvent::Cancel)
    }
}

#[cfg(test)]
impl SignInPanel {
    pub(super) fn cancel_rect(&self) -> Rect {
        self.failed.as_ref().map_or_else(|| self.panel.answer_rect(), |question| question.answers()[1].rect())
    }

    pub(super) fn retry_rect(&self) -> Option<Rect> {
        self.failed.as_ref().map(|question| question.answers()[0].rect())
    }

    /// Its parts for `screens/fit_tests.rs`.
    pub(super) fn fit_parts(
        screen: Rect,
        side: crate::ui::widgets::side_panel::Side,
        step: &SignInStep,
        text: &mut crate::gfx::TextRenderer,
        t: &Theme,
        l10n: L10n,
        name: &'static str,
    ) -> Vec<crate::ui::fit::Parts> {
        if let SignInStep::Failed(error) = step {
            return failed_question(format::sign_in_error(error, l10n), l10n)
                .fit_parts(name, t, screen, side, text, l10n);
        }
        let mut this = Self::new(l10n);
        let s = &t.sizes;
        let page = Rect { y: screen.y + s.status_h, h: screen.h - s.status_h - s.reading_bar_h, ..screen };
        let (open, waiting) = (open_text(step, l10n), l10n.t("sync-readest-waiting"));
        let words = words(&open, "WWWW-WWWW", &waiting, t);
        this.panel.place(text, page, side, &words, t);
        let mut parts = this.panel.fit_parts(name, &l10n.t("sync-readest-sign-in"), &words, text, t);
        // The code stays on one line.
        let code_w = text.width(words[1].0, words[1].1.style).ceil() as i32;
        parts.push(crate::ui::fit::Parts::new(name, this.panel.rect(), []).title(this.panel.words[1], code_w));
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    use crate::sync::service::SignInError;
    use crate::ui::widgets::side_panel::Side;

    #[test]
    fn the_panel_keeps_its_place_and_stands_at_the_hand() {
        let l10n = L10n::default();
        let link = "https://web.readest.com/link?code=ABCD-EFGH";
        let code = SignInStep::Code { code: "ABCD-EFGH".into(), link: link.into(), expires: std::time::Instant::now() };
        assert!(open_text(&code, l10n).contains(" web.readest.com/link "), "{}", open_text(&code, l10n));
        for (w, h, dpi) in [(1236, 1648, 300), (1648, 1236, 300), (600, 800, 167), (800, 600, 167)] {
            let t = Theme::for_dpi(dpi);
            for side in [Side::Right, Side::Left] {
                let mut panel = SignInPanel::new(l10n);
                let mut canvas = Canvas::new(w as u32, h as u32);
                let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), Vec::new());
                let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints);
                cx.hand = side;
                panel.draw(&mut cx, &SignInStep::Waiting);
                let places = |panel: &SignInPanel| (panel.panel.rect(), panel.panel.plate, panel.panel.words.clone());
                let before = places(&panel);
                let rect = before.0;
                panel.draw(&mut cx, &code);
                assert_eq!(places(&panel), before, "nothing moves when the code comes");
                assert_eq!(if side == Side::Right { rect.right() } else { w - rect.x }, w, "at the hand");
                // Cancel is by the hand too, clear of the white plate.
                let (cancel, plate) = (panel.cancel_rect(), panel.panel.plate);
                let apart = (cancel.y - plate.bottom()).max(cancel.x - plate.right()).max(plate.x - cancel.right());
                assert!(apart >= t.sizes.gap && plate.w >= plate.h, "{cancel:?} {plate:?}");
                assert!(panel.retry_rect().is_none() && rect.contains_rect(&cancel));
                // It gives way to why it failed.
                panel.draw(&mut cx, &SignInStep::Failed(SignInError::Expired));
                assert_eq!(panel.failed.as_ref().unwrap().text(), "The sign-in code expired");
                assert!(panel.retry_rect().is_some_and(|retry| retry.bottom() <= panel.cancel_rect().y));
            }
        }
    }

    #[test]
    fn a_tap_outside_cancels() {
        let mut panel = SignInPanel::new(L10n::default());
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
        panel.panel.place(&mut TextRenderer::new(), screen, Side::Right, &[], &t);
        let inside = panel.panel.plate.center();
        let tap = |panel: &mut SignInPanel, p| {
            [Gesture::Down(p), Gesture::Tap(p)].iter().filter_map(|g| panel.on_gesture(g)).next()
        };
        assert_eq!(tap(&mut panel, inside), None);
        assert_eq!(tap(&mut panel, crate::geom::Point::new(1, 1)), Some(PanelEvent::Cancel));
    }
}
