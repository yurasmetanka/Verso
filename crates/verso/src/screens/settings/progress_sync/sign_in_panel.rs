//! Signing in to Readest: a panel over the Server page at the side of the
//! hand, with the QR code of the link, the code to type instead, what is
//! waited for, and Cancel. On a low screen the words stand beside the QR code.
//! A sign-in that failed is a question instead: why, Try again and Cancel. A
//! tap outside cancels too. There is no countdown: it draws the step the page
//! last saw, and the page redraws it only when `SignInStep` changes.

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextRenderer};
use crate::i18n::L10n;
use crate::screens::about_book::lines_h;
use crate::screens::format;
use crate::screens::question::{Question, Reply, Title, page_area};
use crate::sync::service::SignInStep;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::draw_qr;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;

/// What a touch on the panel asks the page to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PanelEvent {
    Cancel,
    Retry,
}

/// The panel's width, and that of the words beside the QR code.
const WIDTH_MM: f32 = 55.9;
const BESIDE_MM: f32 = 46.1;
/// The QR code, and the white around it, four of its modules.
const QR_MM: f32 = 35.56;
const QUIET_MM: f32 = 4.4;
/// At the sides of the words, as in a question, and under the title.
const TEXT_SIDE_MM: f32 = 0.68;
const TITLE_BELOW_MM: f32 = 0.68;
/// The most lines of a text here.
const MOST_LINES: i32 = 8;
/// Holds the place of the real link until it is here.
const USUAL_LINK: &str = "web.readest.com/link";

/// Where each part of the panel goes.
#[derive(Clone, Copy, Debug, Default)]
struct Places {
    title: Rect,
    /// White, under the QR code.
    plate: Rect,
    open: Rect,
    code: Rect,
    state: Rect,
}

pub(super) struct SignInPanel {
    /// None until the first draw.
    panel: Option<SidePanel>,
    places: Places,
    cancel: Tile,
    /// Asked in its place once the sign-in has failed.
    failed: Option<Question<()>>,
    /// The touch began outside the panel.
    outside: bool,
    /// The encoded link and its QR code, kept while the code stays the same.
    qr: Option<(String, qrcode::QrCode)>,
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

impl SignInPanel {
    pub(super) fn new(l10n: L10n) -> Self {
        Self {
            panel: None,
            places: Places::default(),
            cancel: Tile::wide(Icon::Close, l10n.t("action-cancel")),
            failed: None,
            outside: false,
            qr: None,
        }
    }

    /// Takes its place on `page`, the screen between its bars. It has the
    /// same one before the code is here.
    fn place(&mut self, text: &mut TextRenderer, page: Rect, side: Side, open: &str, t: &Theme, l10n: L10n) {
        let (s, title, detail) = (&t.sizes, t.text.row_title, t.text.detail);
        let inset = |row: Rect| row.inset_xy(t.mm(TEXT_SIDE_MM), 0);
        let words_h = |text: &mut TextRenderer, w: i32| {
            let w = w - 2 * t.mm(TEXT_SIDE_MM);
            let waiting = l10n.t("sync-readest-waiting");
            let [open_h, state_h] = [open, &waiting].map(|words| lines_h(text, words, detail, w, MOST_LINES));
            [open_h, t.text.page_title.line, state_h]
        };
        let title_h = title.line + t.mm(TITLE_BELOW_MM);
        let plate_h = t.mm(QR_MM + 2.0 * QUIET_MM);
        let w = t.mm(WIDTH_MM).min(page.w);
        let [open_h, code_h, state_h] = words_h(text, w - 2 * s.pad_panel);
        let heights = [title_h, plate_h, open_h, code_h, state_h, s.nav_h];
        let h = 2 * s.pad_panel + heights.iter().sum::<i32>() + (heights.len() as i32 - 1) * s.gap;
        let panel = |w: i32, h: i32| SidePanel::new(side, From::Bottom, w, h, page, t).with_pad_below(s.pad_panel);
        if h <= page.h {
            let panel = panel(w, h);
            let rows = panel.rows(&heights, t);
            self.places = Places {
                title: inset(rows[0]),
                plate: rows[1],
                open: inset(rows[2]),
                code: inset(rows[3]),
                state: inset(rows[4]),
            };
            self.cancel.place(rows[5]);
            self.panel = Some(panel);
            return;
        }
        // Too low for that: the words and Cancel beside the QR code, by the
        // hand.
        let words_w = t.mm(BESIDE_MM);
        let [open_h, code_h, state_h] = words_h(text, words_w);
        let side_h = plate_h.max(open_h + code_h + state_h + s.nav_h + 3 * s.gap);
        let w = 2 * s.pad_panel + side_h + s.gap + words_w;
        let panel = panel(w, 2 * s.pad_panel + title_h + s.gap + side_h);
        let rows = panel.rows(&[title_h, side_h], t);
        let (plate, words) = match side {
            Side::Right => {
                let (plate, rest) = rows[1].split_left(rows[1].w - words_w - s.gap);
                (plate, Rect { x: rest.x + s.gap, w: words_w, ..rest })
            }
            Side::Left => {
                let (words, rest) = rows[1].split_left(words_w);
                (Rect { x: rest.x + s.gap, w: rest.w - s.gap, ..rest }, words)
            }
        };
        let row = |y: i32, h: i32| inset(Rect { y, h, ..words });
        let open = row(words.y, open_h);
        let code = row(open.bottom() + s.gap, code_h);
        let state = row(code.bottom() + s.gap, state_h);
        self.places = Places { title: inset(rows[0]), plate, open, code, state };
        self.cancel.place(Rect { y: words.bottom() - s.nav_h, h: s.nav_h, ..words });
        self.panel = Some(panel);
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
        let open = open_text(step, l10n);
        let page = page_area(cx);
        self.place(cx.text, page, cx.hand, &open, t, l10n);
        if let Some(panel) = &self.panel {
            panel.draw(cx);
        }
        let Places { title, plate, open: open_rect, code: code_rect, state } = self.places;
        cx.lines(&l10n.t("sync-readest-sign-in"), t.text.row_title, INK, title);
        // A QR code is dark on light in dark mode too (`draw_qr`).
        let lit = cx.canvas.is_dark() && matches!(step, SignInStep::Code { .. });
        cx.canvas.fill_rounded_rect(plate, t.sizes.radius_tile as f32, if lit { INK } else { PAPER });
        if let SignInStep::Code { code, link, .. } = step {
            if self.qr.as_ref().is_none_or(|(encoded, _)| encoded != link) {
                self.qr = qrcode::QrCode::with_error_correction_level(link.as_bytes(), qrcode::EcLevel::M)
                    .ok()
                    .map(|qr| (link.to_owned(), qr));
            }
            if let Some((_, qr)) = &self.qr {
                // In dark mode it has the light around it in its own place.
                let qr_side = if lit { t.mm(QR_MM + 2.0 * QUIET_MM) } else { t.mm(QR_MM) };
                let center = plate.center();
                draw_qr(cx, Rect::new(center.x - qr_side / 2, center.y - qr_side / 2, qr_side, qr_side), qr);
            }
            cx.lines(&open, t.text.detail, INK, open_rect);
            cx.label(code, code_style(t), INK, code_rect, HAlign::Left);
            cx.lines(&l10n.t("sync-readest-waiting"), t.text.detail, INK_SOFT, state);
        } else {
            let line = Rect { y: plate.center().y - t.text.detail.line / 2, h: t.text.detail.line, ..plate };
            cx.label(&l10n.t("sync-readest-getting-code"), t.text.detail, INK_SOFT, line, HAlign::Center);
        }
        self.cancel.draw(cx);
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<PanelEvent> {
        if let Some(question) = &mut self.failed {
            return question.on_gesture(g).map(|reply| match reply {
                Reply::Answer(0) => PanelEvent::Retry,
                _ => PanelEvent::Cancel,
            });
        }
        let panel = self.panel.as_ref()?;
        if let Gesture::Down(p) = g {
            self.outside = !panel.contains(*p);
        }
        let cancels = if self.outside {
            matches!(g, Gesture::Tap(_))
        } else {
            matches!(self.cancel.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd))
        };
        cancels.then_some(PanelEvent::Cancel)
    }
}

#[cfg(test)]
impl SignInPanel {
    pub(super) fn cancel_rect(&self) -> Rect {
        self.failed.as_ref().map_or(self.cancel.rect(), |question| question.answers()[1].rect())
    }

    pub(super) fn retry_rect(&self) -> Option<Rect> {
        self.failed.as_ref().map(|question| question.answers()[0].rect())
    }

    /// Its parts for `screens/fit_tests.rs`.
    pub(super) fn fit_parts(
        screen: Rect,
        side: Side,
        step: &SignInStep,
        text: &mut TextRenderer,
        t: &Theme,
        l10n: L10n,
        name: &'static str,
    ) -> Vec<crate::ui::fit::Parts> {
        use crate::ui::fit::Parts;
        if let SignInStep::Failed(error) = step {
            return failed_question(format::sign_in_error(error, l10n), l10n)
                .fit_parts(name, t, screen, side, text, l10n);
        }
        let mut this = Self::new(l10n);
        let s = &t.sizes;
        let page = Rect { y: screen.y + s.status_h, h: screen.h - s.status_h - s.reading_bar_h, ..screen };
        let open = open_text(step, l10n);
        this.place(text, page, side, &open, t, l10n);
        let (places, panel) = (this.places, this.panel.as_ref().expect("placed").rect());
        let mut parts = Vec::new();
        let words = [
            (l10n.t("sync-readest-sign-in").into_owned(), t.text.row_title, places.title),
            (open, t.text.detail, places.open),
            (l10n.t("sync-readest-waiting").into_owned(), t.text.detail, places.state),
        ];
        for (words, style, rect) in words {
            let needed = lines_h(text, &words, style, rect.w, i32::MAX);
            parts.push(Parts::new(name, panel, []).body(rect, needed));
        }
        let code_w = text.width("WWWW-WWWW", code_style(t).style).ceil() as i32;
        let (label, room) = this.cancel.label_fit(t, text);
        parts.push(Parts::new(name, panel, []).title(places.code, code_w));
        parts.push(Parts::new(name, panel, []).title(Rect { w: room, ..this.cancel.rect() }, label));
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Canvas, IconRenderer};
    use crate::sync::service::SignInError;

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
                let (rect, before) = (panel.panel.as_ref().unwrap().rect(), format!("{:?}", panel.places));
                panel.draw(&mut cx, &code);
                assert_eq!(format!("{:?}", panel.places), before, "nothing moves when the code comes");
                assert_eq!(if side == Side::Right { rect.right() } else { w - rect.x }, w, "at the hand");
                // Cancel is by the hand too, clear of the white plate.
                let (cancel, plate) = (panel.cancel_rect(), panel.places.plate);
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
        panel.place(&mut TextRenderer::new(), screen, Side::Right, "", &t, L10n::default());
        let inside = panel.places.plate.center();
        let tap = |panel: &mut SignInPanel, p| {
            [Gesture::Down(p), Gesture::Tap(p)].iter().filter_map(|g| panel.on_gesture(g)).next()
        };
        assert_eq!(tap(&mut panel, inside), None);
        assert_eq!(tap(&mut panel, crate::geom::Point::new(1, 1)), Some(PanelEvent::Cancel));
    }
}
