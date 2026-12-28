//! Text cut into the lines a page shows, for pages that draw each line
//! themselves: a highlight's fill follows each line's own width, and a
//! right-to-left line starts at the right.

use super::{HAlign, TextRenderer, TextStyle, is_rtl_char, starts_rtl};

/// The most text shaped at once. A line cut at the end of a piece is shaped
/// again with the next one.
const PIECE: usize = 4096;
/// Bytes to shape for each line wanted, before shaping more.
const LINE_BYTES: usize = 120;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrappedLine {
    pub text: String,
    /// Its paragraph is right-to-left.
    pub rtl: bool,
}

impl WrappedLine {
    pub fn align(&self) -> HAlign {
        if self.rtl { HAlign::Right } else { HAlign::Left }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wrapped {
    pub lines: Vec<WrappedLine>,
    /// There was more text: the last line ends in "…".
    pub cut: bool,
}

impl TextRenderer {
    /// `text` in lines no wider than `width`, at most `max`. Each keeps the
    /// direction of its paragraph when drawn alone. Empty lines at the end are
    /// left out.
    pub fn wrap(&mut self, text: &str, style: TextStyle, width: i32, max: usize) -> Wrapped {
        let mut out = Wrapped::default();
        let piece = PIECE.min(max.saturating_add(1).saturating_mul(LINE_BYTES));
        for paragraph in text.trim_end().split('\n') {
            let mut rest = paragraph.trim();
            let rtl = starts_rtl(rest);
            if rest.is_empty() {
                if out.lines.len() == max {
                    return self.end_with_ellipsis(out, style, width);
                }
                out.lines.push(WrappedLine { text: String::new(), rtl });
            }
            while !rest.is_empty() {
                let chunk = &rest[..piece_end(rest, piece)];
                let mut starts = self.line_starts(chunk, style, width);
                // A piece's last line may go on in the next.
                let end = if chunk.len() < rest.len() && starts.len() > 1 { starts.pop() } else { None };
                let end = end.unwrap_or(chunk.len());
                for (i, &start) in starts.iter().enumerate() {
                    let line = chunk[start..starts.get(i + 1).copied().unwrap_or(end)].trim();
                    if line.is_empty() {
                        continue;
                    }
                    if out.lines.len() == max {
                        return self.end_with_ellipsis(out, style, width);
                    }
                    out.lines.push(WrappedLine { text: directed(line, rtl), rtl });
                }
                rest = rest[end..].trim_start();
            }
        }
        out
    }

    fn end_with_ellipsis(&mut self, mut out: Wrapped, style: TextStyle, width: i32) -> Wrapped {
        out.cut = true;
        if let Some(last) = out.lines.last_mut() {
            last.text = self.ellipsize(&last.text, style, width);
        }
        out
    }

    /// `line` with "…" after as many of its words as fit `width` with it.
    fn ellipsize(&mut self, line: &str, style: TextStyle, width: i32) -> String {
        let mut kept = before_ellipsis(line);
        loop {
            let shown = format!("{kept}…");
            if kept.is_empty() || self.width(&shown, style) <= width as f32 {
                return shown;
            }
            // Whole words, and characters in a script without spaces.
            let word = kept.rfind(char::is_whitespace).filter(|&at| at > kept.len() / 2);
            let end = word.unwrap_or_else(|| kept.char_indices().next_back().map_or(0, |(at, _)| at));
            kept = before_ellipsis(&kept[..end]);
        }
    }
}

/// `text` without the marks that don't go before "…": "chart…", not "chart.…".
pub fn before_ellipsis(text: &str) -> &str {
    text.trim_end_matches(|c: char| c.is_whitespace() || ".,;:…".contains(c))
}

/// Where to end a piece of `text` of about `piece` bytes: after a space if one
/// is near.
fn piece_end(text: &str, piece: usize) -> usize {
    if text.len() <= piece {
        return text.len();
    }
    let end = text.floor_char_boundary(piece);
    let space = text[..end].rfind(char::is_whitespace).filter(|&at| at > end / 2);
    space.unwrap_or(end).max(text.chars().next().map_or(0, char::len_utf8))
}

/// `line` marked with its paragraph's direction where its own first letter
/// could give it another.
fn directed(line: &str, rtl: bool) -> String {
    if rtl {
        format!("\u{200F}{line}")
    } else if line.chars().any(is_rtl_char) {
        format!("\u{200E}{line}")
    } else {
        line.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::Theme;

    #[test]
    fn long_text_is_cut_to_whole_words_and_nothing_is_lost_without_a_limit() {
        let mut text = TextRenderer::new();
        let style = Theme::for_dpi(300).text.author.style;
        // Longer than a piece, so lines cross from one to the next.
        let words: Vec<String> = (0..1500).map(|i| format!("word{i}")).collect();
        let source = words.join(" ");
        let all = text.wrap(&source, style, 500, usize::MAX);
        assert!(!all.cut);
        assert!(all.lines.iter().all(|l| text.width(&l.text, style) <= 500.0));
        let joined: Vec<&str> = all.lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(joined.join(" "), source);
        // Every full line has as many words as fit: no short line at a piece's end.
        let short = all.lines.iter().rev().skip(1).filter(|l| text.width(&l.text, style) < 300.0).count();
        assert_eq!(short, 0);

        let cut = text.wrap(&source, style, 500, 3);
        assert!(cut.cut && cut.lines.len() == 3);
        assert_eq!(cut.lines[..2], all.lines[..2]);
        let last = &cut.lines[2].text;
        assert!(last.ends_with('…') && text.width(last, style) <= 500.0, "{last}");
        assert!(all.lines[2].text.starts_with(last.trim_end_matches('…')));
    }

    #[test]
    fn empty_lines_at_the_end_are_no_text_cut_off() {
        let mut text = TextRenderer::new();
        let style = Theme::for_dpi(300).text.author.style;
        for source in ["one\ntwo", "one\ntwo\n", "one\ntwo\n \n\n"] {
            let wrapped = text.wrap(source, style, 500, 2);
            assert_eq!((wrapped.lines[1].text.as_str(), wrapped.cut), ("two", false), "{source:?}");
        }
        let wrapped = text.wrap("one\ntwo\n\nthree", style, 500, 2);
        assert_eq!((wrapped.lines[1].text.as_str(), wrapped.cut), ("two…", true));
    }

    #[test]
    fn a_line_keeps_its_paragraphs_direction() {
        let mut text = TextRenderer::new();
        let style = Theme::for_dpi(300).text.author.style;
        let lines = text.wrap("שלום abc\n\nabc שלום", style, 900, 9).lines;
        assert_eq!(lines.iter().map(|l| l.rtl).collect::<Vec<_>>(), [true, false, false]);
        assert!(lines[0].text.starts_with('\u{200F}') && lines[2].text.starts_with('\u{200E}'));
    }
}
