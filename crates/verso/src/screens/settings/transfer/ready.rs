//! The top of the Wi-Fi transfer page: the QR code with the address and the
//! code beside it, or what the server is doing instead. Both take the same
//! room, so the rows below stay where they are when the address appears.

use crate::geom::Rect;
use crate::gfx::{TextRenderer, WrappedLine};
use crate::i18n::L10n;
use crate::ui::theme::{INK, INK_SOFT, LineStyle, Theme};
use crate::ui::widget::DrawCx;

use super::Live;

/// The whole block, and the QR code in it (464 and 420 on a Paperwhite 5).
const BLOCK_MM: f32 = 39.3;
const QR_MM: f32 = 35.56;
/// Between the QR code and the words.
const GAP_MM: f32 = 4.75;
const TOP_MM: f32 = 1.0;
/// The room of the button under a message: it and what is around it.
const BUTTON_MM: f32 = 15.1;

/// One of the texts, below the one before it.
pub(super) struct Words {
    pub(super) text: String,
    pub(super) style: LineStyle,
    gray: u8,
    above_mm: f32,
}

impl Words {
    fn new(text: impl Into<String>, style: LineStyle, gray: u8, above_mm: f32) -> Self {
        Self { text: text.into(), style, gray, above_mm }
    }
}

/// Without `http://`, which browsers add.
fn shown(url: String) -> String {
    url.strip_prefix("http://").map(str::to_owned).unwrap_or(url)
}

/// What stands beside the QR code.
fn address(live: &Live, t: &Theme, l10n: L10n) -> Vec<Words> {
    let snapshot = &live.snapshot;
    let (title, soft, detail) = (t.text.page_title, t.text.author, t.text.detail);
    let mut words = vec![Words::new(l10n.t("transfer-open-prompt"), soft, INK_SOFT, 0.0)];
    match (snapshot.name_url().map(shown), snapshot.ip_url().map(shown)) {
        (Some(name), ip) => {
            words.push(Words::new(name, title, INK, 0.85));
            words.extend(
                ip.map(|ip| Words::new(l10n.fmt("transfer-or-ip", &[("ip", ip.into())]), soft, INK_SOFT, 0.35)),
            );
        }
        (None, Some(ip)) => words.push(Words::new(ip, title, INK, 0.85)),
        (None, None) => return Vec::new(),
    }
    let (label, code, note) = match &snapshot.code {
        // Too many wrong codes: the code no longer signs in, so it isn't shown.
        Some(_) if snapshot.locked => ("transfer-locked-label", None, "transfer-locked-back"),
        Some(code) => ("transfer-code-label", Some(code), "transfer-picture-note"),
        None => ("transfer-no-code-label", None, "transfer-no-code-open"),
    };
    words.push(Words::new(l10n.t(label), soft, INK_SOFT, 3.4));
    if let Some(code) = code {
        let spaced = LineStyle { style: title.style.tracking(0.125), ..title };
        words.push(Words::new(code.as_str(), spaced, INK, 0.5));
    }
    words.push(Words::new(l10n.t(note), detail, INK_SOFT, if code.is_some() { 2.4 } else { 0.7 }));
    words
}

/// The QR code's side in a block `w` wide.
fn side(w: i32, t: &Theme) -> i32 {
    t.mm(QR_MM).min(w * 2 / 5)
}

/// A line with its look, and how far down it is.
type Placed = (WrappedLine, (LineStyle, u8), i32);

/// The words with their places below the top of a column `w` wide, and the
/// height of it all.
fn place(words: Vec<Words>, w: i32, text: &mut TextRenderer, t: &Theme) -> (Vec<Placed>, i32) {
    let mut placed = Vec::new();
    let mut y = 0;
    for part in words {
        y += t.mm(part.above_mm);
        for line in text.wrap(&part.text, part.style.style, w, usize::MAX).lines {
            placed.push((line, (part.style, part.gray), y));
            y += part.style.line;
        }
    }
    (placed, y)
}

/// What shows, and the width of its column.
pub(super) fn content(live: &Live, w: i32, t: &Theme, l10n: L10n) -> (Vec<Words>, i32) {
    match live.message(l10n) {
        None => (address(live, t, l10n), w - side(w, t) - t.mm(GAP_MM)),
        Some((heading, note)) => {
            let mut words = vec![Words::new(heading, t.text.bar_title, INK, 0.0)];
            if !note.is_empty() {
                words.push(Words::new(note, t.text.author, INK_SOFT, 0.85));
            }
            (words, w)
        }
    }
}

pub(super) fn height(live: &Live, w: i32, text: &mut TextRenderer, t: &Theme, l10n: L10n) -> i32 {
    let (words, column) = content(live, w, t, l10n);
    let needs = place(words, column, text, t).1 + 2 * t.mm(TOP_MM);
    let block = t.mm(BLOCK_MM) - if live.has_again() { t.mm(BUTTON_MM) } else { 0 };
    block.max(needs)
}

pub(super) fn draw(live: &Live, rect: Rect, cx: &mut DrawCx) {
    let t = cx.theme;
    let (words, column) = content(live, rect.w, t, cx.l10n);
    if live.message(cx.l10n).is_none()
        && let Some((_, qr)) = &live.qr
    {
        let side = side(rect.w, t);
        crate::ui::widgets::draw_qr(cx, Rect::new(rect.x, rect.y + t.mm(TOP_MM), side, side), qr);
    }
    let column = Rect { x: rect.right() - column, y: rect.y + t.mm(TOP_MM), w: column, ..rect };
    for (line, (style, gray), y) in place(words, column.w, cx.text, t).0 {
        let at = Rect { y: column.y + y, h: style.line, ..column };
        cx.label(&line.text, style, gray, at, line.align());
    }
}
