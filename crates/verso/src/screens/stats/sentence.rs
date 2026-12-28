//! The sentence that opens a week: how long was read, mostly when, and with
//! which book. Each form is a whole message, so a language can order it its
//! own way; the time and the book are in SemiBold.
//!
//! It has two lines, or more beside the chart. A longer one first shortens the book's title, then
//! leaves out the part of the day, and last the book. The time always stays.

use super::words::duration;
use crate::geom::Rect;
use crate::gfx::{SpanStyle, StyledParagraph, StyledSpan, TextRenderer, isolate_bidi};
use crate::i18n::L10n;
use crate::stats::aggregate::DayPart;
use crate::ui::theme::{INK, Theme};
use crate::ui::widget::DrawCx;

pub const LINES: usize = 2;
/// Its lines where the chart is beside it.
pub const LINES_BESIDE: usize = 5;
/// Characters of a title worth showing before its "…".
const MIN_TITLE: usize = 12;
/// Around what is in SemiBold, from the message's arguments to its spans.
const OPEN: char = '\u{e000}';
const CLOSE: char = '\u{e001}';

/// What a week was, for its sentence.
#[derive(Clone, Copy, Debug)]
pub struct Week<'a> {
    pub current: bool,
    pub secs: u64,
    pub part: Option<DayPart>,
    pub book: Option<&'a str>,
}

fn message(week: Week, l10n: L10n) -> String {
    let strong = |text: &str| format!("{OPEN}{text}{CLOSE}");
    // The time never breaks across the lines.
    let time = strong(&duration(week.secs, l10n).replace(' ', "\u{a0}"));
    let mut args = vec![("time", time.into())];
    if let Some(part) = week.part {
        let part = match part {
            DayPart::Morning => "morning",
            DayPart::Afternoon => "afternoon",
            DayPart::Evening => "evening",
            DayPart::Night => "night",
        };
        args.push(("part", part.into()));
    }
    if let Some(book) = week.book {
        args.push(("book", strong(&isolate_bidi(book)).into()));
    }
    let key = match (week.current, week.part.is_some(), week.book.is_some()) {
        (true, false, false) => "stats-week-now",
        (true, true, false) => "stats-week-now-part",
        (true, false, true) => "stats-week-now-book",
        (true, true, true) => "stats-week-now-part-book",
        (false, false, false) => "stats-week-past",
        (false, true, false) => "stats-week-past-part",
        (false, false, true) => "stats-week-past-book",
        (false, true, true) => "stats-week-past-part-book",
    };
    // A shortened title that ends the sentence ends it with its own dots.
    l10n.fmt(key, &args).replace(&format!("…{CLOSE}."), &format!("…{CLOSE}"))
}

/// The message with its marks turned into SemiBold.
fn styled(message: &str, t: &Theme) -> StyledParagraph {
    let (mut text, mut spans) = (String::with_capacity(message.len()), Vec::new());
    let mut start = 0;
    for c in message.chars() {
        match c {
            OPEN => start = text.len(),
            CLOSE if start < text.len() => {
                spans.push(StyledSpan { bytes: start..text.len(), style: SpanStyle::BOLD });
            }
            CLOSE => {}
            c => text.push(c),
        }
    }
    StyledParagraph {
        text,
        spans,
        base: t.text.sentence.style.gray(INK),
        muted: INK,
        indent: 0.0,
        inert: true,
        keep: false,
        bullet: false,
        line: None,
    }
}

fn fits(text: &mut TextRenderer, p: &StyledParagraph, (width, lines): (i32, usize)) -> bool {
    text.layout_styled_paragraph(p, width as f32).is_ok_and(|l| l.lines.len() <= lines)
}

/// How many of its lines the sentence takes at `width`.
pub fn lines(text: &mut TextRenderer, sentence: &StyledParagraph, width: i32) -> usize {
    text.layout_styled_paragraph(sentence, width as f32).map_or(LINES, |l| l.lines.len().max(1))
}

/// `title` cut to `chars` characters.
fn cut(title: &str, chars: usize) -> String {
    let kept: String = title.chars().take(chars).collect();
    format!("{}…", kept.trim_end_matches(|c: char| c.is_whitespace() || ",.;:-–—".contains(c)))
}

/// The fullest form of the sentence that fits `room`: a width, and how many
/// lines of it.
pub fn compose(text: &mut TextRenderer, week: Week, room: (i32, usize), t: &Theme, l10n: L10n) -> StyledParagraph {
    for part in [week.part, None] {
        let week = Week { part, ..week };
        let full = styled(&message(week, l10n), t);
        if fits(text, &full, room) {
            return full;
        }
        let Some(title) = week.book else { continue };
        let mut shortened = |chars| {
            let p = styled(&message(Week { book: Some(&cut(title, chars)), ..week }, l10n), t);
            fits(text, &p, room).then_some(p)
        };
        // The most characters that fit, by halving: the shortest is known to.
        let (mut low, mut high) = (MIN_TITLE, title.chars().count());
        let Some(mut best) = shortened(low) else { continue };
        while low + 1 < high {
            let middle = usize::midpoint(low, high);
            match shortened(middle) {
                Some(p) => (best, low) = (p, middle),
                None => high = middle,
            }
        }
        return best;
    }
    styled(&message(Week { part: None, book: None, ..week }, l10n), t)
}

/// Draws the sentence from the top of `rect`.
pub fn draw(cx: &mut DrawCx, sentence: &StyledParagraph, rect: Rect) {
    let style = cx.theme.text.sentence;
    match cx.text.layout_styled_paragraph(sentence, rect.w as f32) {
        Ok(layout) => cx.text.draw_styled_lines(cx.canvas, &layout, sentence.base, rect, style.line, style.drop()),
        Err(e) => log::error!("reading stats sentence: {e:#}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::fit::SCREENS;

    fn week(book: Option<&str>) -> Week<'_> {
        Week { current: true, secs: (2 * 60 + 54) * 60, part: Some(DayPart::Evening), book }
    }

    #[test]
    fn a_long_title_is_shortened_before_anything_is_left_out() {
        let (t, mut text) = (Theme::for_dpi(300), TextRenderer::new());
        let mut of = |week, width| {
            let p = compose(&mut text, week, (width, LINES), &t, L10n::default());
            let bold = p.spans.iter().map(|s| p.text[s.bytes.clone()].to_owned()).collect::<Vec<_>>();
            (p.text.replace('\u{a0}', " "), bold)
        };
        let (sentence, bold) = of(week(Some("The Adventures of Sherlock Holmes")), 1140);
        assert_eq!(sentence, "2 h 54 min this week, mostly in the evening with The Adventures of Sherlock Holmes.");
        assert_eq!(bold, ["2\u{a0}h\u{a0}54\u{a0}min", "The Adventures of Sherlock Holmes"]);
        let long = "The Strange and Surprising Adventures of Robinson Crusoe, of York, Mariner: Who Lived";
        let (sentence, _) = of(week(Some(long)), 1140);
        assert!(sentence.starts_with("2 h 54 min this week, mostly in the evening with The Strange"), "{sentence}");
        assert!(sentence.ends_with('…'), "{sentence}");
        let (sentence, _) = of(week(Some(long)), 700);
        assert!(sentence.starts_with("2 h 54 min this week, mostly with The Strange"), "{sentence}");
        let (sentence, _) = of(week(Some(long)), 330);
        assert_eq!(sentence, "2 h 54 min this week.");
        let past = Week { current: false, part: None, book: None, secs: 60 };
        assert_eq!(of(past, 1140).0, "1 min.");
    }

    #[test]
    fn every_language_fits_its_lines_on_every_screen() {
        let mut text = TextRenderer::new();
        let long = "The Strange and Surprising Adventures of Robinson Crusoe, of York, Mariner: Who Lived";
        for &l10n in crate::i18n::locales() {
            for (w, h, dpi) in SCREENS {
                let t = Theme::for_dpi(dpi);
                let body = Rect::new(0, 0, w - 2 * t.sizes.margin_page, h);
                let room = match w > h {
                    true => (crate::screens::stats::page::beside_chart(&t, body).1.w, LINES_BESIDE),
                    false => (body.w, LINES),
                };
                for (part, current) in DayPart::ALL.into_iter().flat_map(|p| [(p, true), (p, false)]) {
                    let week = Week { current, secs: 99 * 3600 + 59 * 60, part: Some(part), book: Some(long) };
                    let p = compose(&mut text, week, room, &t, l10n);
                    let what = format!("{} at {w}: {}", l10n.code(), p.text);
                    assert!(fits(&mut text, &p, room), "{what}");
                    assert_eq!(p.spans.len(), 2, "the time and the book: {what}");
                }
            }
        }
    }
}
