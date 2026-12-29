//! A panel with a QR code over a Settings page, at the side of the hand: a
//! title, the code on white, a few texts and one answer. On a low screen the
//! texts and the answer stand beside the QR code. Signing in to Readest and a
//! saved problem report use it.

use crate::geom::Rect;
use crate::gfx::{Icon, TextRenderer};
use crate::screens::about_book::lines_h;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::draw_qr;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;

/// The panel's width, and that of the words beside the QR code.
const WIDTHS_MM: [f32; 2] = [55.9, 46.1];
/// The QR code, and the white around it, four of its modules.
const QR_MM: f32 = 35.56;
const QUIET_MM: f32 = 4.4;
/// At the sides of the words, as in a question, and under the title.
const TEXT_SIDE_MM: f32 = 0.68;
const TITLE_BELOW_MM: f32 = 0.68;
/// The most lines of a text here.
const MOST_LINES: i32 = 8;

pub(super) struct QrPanel {
    /// None until it is placed.
    panel: Option<SidePanel>,
    /// As `WIDTHS_MM`.
    widths_mm: [f32; 2],
    pub(super) title: Rect,
    /// White, under the QR code.
    pub(super) plate: Rect,
    /// Where each text goes.
    pub(super) words: Vec<Rect>,
    answer: Tile,
    /// The touch began outside the panel.
    outside: bool,
    /// The encoded link and its QR code, kept while the link stays the same.
    qr: Option<(String, qrcode::QrCode)>,
}

impl QrPanel {
    pub(super) fn new(icon: Icon, answer: impl Into<String>) -> Self {
        Self {
            panel: None,
            widths_mm: WIDTHS_MM,
            title: Rect::default(),
            plate: Rect::default(),
            words: Vec::new(),
            answer: Tile::wide(icon, answer),
            outside: false,
            qr: None,
        }
    }

    /// Other widths than `WIDTHS_MM`, for longer words.
    pub(super) fn sized(self, widths_mm: [f32; 2]) -> Self {
        Self { widths_mm, ..self }
    }

    /// Takes its place on `page`, the screen between its bars, with room for
    /// `words`.
    pub(super) fn place(
        &mut self,
        text: &mut TextRenderer,
        page: Rect,
        side: Side,
        words: &[(&str, LineStyle)],
        t: &Theme,
    ) {
        let s = &t.sizes;
        let inset = |row: Rect| row.inset_xy(t.mm(TEXT_SIDE_MM), 0);
        let words_h = |text: &mut TextRenderer, w: i32| -> Vec<i32> {
            let w = w - 2 * t.mm(TEXT_SIDE_MM);
            words.iter().map(|(words, style)| lines_h(text, words, *style, w, MOST_LINES)).collect()
        };
        let title_h = t.text.row_title.line + t.mm(TITLE_BELOW_MM);
        let plate_h = t.mm(QR_MM + 2.0 * QUIET_MM);
        let w = t.mm(self.widths_mm[0]).min(page.w);
        let heights = [vec![title_h, plate_h], words_h(text, w - 2 * s.pad_panel), vec![s.nav_h]].concat();
        let h = 2 * s.pad_panel + heights.iter().sum::<i32>() + (heights.len() as i32 - 1) * s.gap;
        let panel = |w: i32, h: i32| SidePanel::new(side, From::Bottom, w, h, page, t).with_pad_below(s.pad_panel);
        if h <= page.h {
            let panel = panel(w, h);
            let rows = panel.rows(&heights, t);
            self.title = inset(rows[0]);
            self.plate = rows[1];
            self.words = rows[2..rows.len() - 1].iter().map(|row| inset(*row)).collect();
            self.answer.place(rows[rows.len() - 1]);
            self.panel = Some(panel);
            return;
        }
        // Too low for that: the words and the answer beside the QR code, by
        // the hand.
        let words_w = t.mm(self.widths_mm[1]);
        let heights = words_h(text, words_w);
        let side_h = plate_h.max(heights.iter().map(|h| h + s.gap).sum::<i32>() + s.nav_h);
        let w = 2 * s.pad_panel + side_h + s.gap + words_w;
        let panel = panel(w, 2 * s.pad_panel + title_h + s.gap + side_h);
        let rows = panel.rows(&[title_h, side_h], t);
        let (plate, column) = match side {
            Side::Right => {
                let (plate, rest) = rows[1].split_left(rows[1].w - words_w - s.gap);
                (plate, Rect { x: rest.x + s.gap, w: words_w, ..rest })
            }
            Side::Left => {
                let (words, rest) = rows[1].split_left(words_w);
                (Rect { x: rest.x + s.gap, w: rest.w - s.gap, ..rest }, words)
            }
        };
        self.title = inset(rows[0]);
        self.plate = plate;
        let mut y = column.y;
        self.words = heights
            .into_iter()
            .map(|h| {
                let row = inset(Rect { y, h, ..column });
                y += h + s.gap;
                row
            })
            .collect();
        self.answer.place(Rect { y: column.bottom() - s.nav_h, h: s.nav_h, ..column });
        self.panel = Some(panel);
    }

    /// Everything but the words. The plate is empty until there is a `link`.
    pub(super) fn draw(&mut self, cx: &mut DrawCx, title: &str, link: Option<&str>) {
        let t = cx.theme;
        if let Some(panel) = &self.panel {
            panel.draw(cx);
        }
        cx.lines(title, t.text.row_title, INK, self.title);
        // A QR code is dark on light in dark mode too (`draw_qr`).
        let lit = cx.canvas.is_dark() && link.is_some();
        cx.canvas.fill_rounded_rect(self.plate, t.sizes.radius_tile as f32, if lit { INK } else { PAPER });
        if let Some(link) = link {
            if self.qr.as_ref().is_none_or(|(encoded, _)| encoded != link) {
                self.qr = qrcode::QrCode::with_error_correction_level(link.as_bytes(), qrcode::EcLevel::M)
                    .ok()
                    .map(|qr| (link.to_owned(), qr));
            }
            if let Some((_, qr)) = &self.qr {
                // In dark mode it has the light around it in its own place.
                let side = if lit { t.mm(QR_MM + 2.0 * QUIET_MM) } else { t.mm(QR_MM) };
                let center = self.plate.center();
                draw_qr(cx, Rect::new(center.x - side / 2, center.y - side / 2, side, side), qr);
            }
        }
        self.answer.draw(cx);
    }

    /// Whether the touch gave the answer, or was a tap outside, which means
    /// the same.
    pub(super) fn on_gesture(&mut self, g: &Gesture) -> bool {
        let Some(panel) = &self.panel else { return false };
        if let Gesture::Down(p) = g {
            self.outside = !panel.contains(*p);
        }
        if self.outside {
            matches!(g, Gesture::Tap(_))
        } else {
            matches!(self.answer.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd))
        }
    }
}

#[cfg(test)]
impl QrPanel {
    pub(super) fn rect(&self) -> Rect {
        self.panel.as_ref().expect("placed").rect()
    }

    pub(super) fn answer_rect(&self) -> Rect {
        self.answer.rect()
    }

    /// Its parts once placed, for `screens/fit_tests.rs`.
    pub(super) fn fit_parts(
        &self,
        name: &'static str,
        title: &str,
        words: &[(&str, LineStyle)],
        text: &mut TextRenderer,
        t: &Theme,
    ) -> Vec<crate::ui::fit::Parts> {
        use crate::ui::fit::Parts;
        let panel = self.rect();
        let titled = [(title, t.text.row_title, self.title)];
        let words = words.iter().zip(&self.words).map(|(&(words, style), rect)| (words, style, *rect));
        let mut parts: Vec<_> = titled
            .into_iter()
            .chain(words)
            .map(|(words, style, rect)| {
                Parts::new(name, panel, []).body(rect, lines_h(text, words, style, rect.w, i32::MAX))
            })
            .collect();
        let (label, room) = self.answer.label_fit(t, text);
        parts.push(Parts::new(name, panel, []).title(Rect { w: room, ..self.answer.rect() }, label));
        parts
    }
}
