//! A result's lines: "…before MATCH after…", with the match in the first or
//! second line, and words of either direction in the order they are read.
//! `snippet_lines` knows no font: it asks for the widths of words.

use crate::document::SearchHit;
use crate::gfx::{before_ellipsis, is_rtl_char};
use std::collections::VecDeque;
use unicode_linebreak::linebreaks;
use unicode_segmentation::UnicodeSegmentation;

/// Must match `SNIPPET_BEFORE` and `SNIPPET_AFTER` in the crengine shim:
/// context this long was cut.
const SNIPPET_BEFORE: usize = 80;
const SNIPPET_AFTER: usize = 160;

/// The room for a result, in pixels.
#[derive(Clone, Copy, Debug)]
pub(super) struct Room {
    pub width: i32,
    pub lines: usize,
    pub space: i32,
    /// Beside the match, inside its black fill.
    pub pad: i32,
    /// The book is right-to-left.
    pub rtl: bool,
}

/// A word, or as much of it as fits a line.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Piece {
    pub text: String,
    pub matched: bool,
    pub x: i32,
    pub w: i32,
}

#[derive(Clone, Debug)]
struct Token {
    text: String,
    matched: bool,
    /// A space goes before it.
    spaced: bool,
    w: i32,
}

impl Token {
    fn dots(w: i32) -> Self {
        Self { text: "…".into(), matched: false, spaced: false, w }
    }
}

/// The widths of the words of a text, which has one space between words, in
/// the match's weight or the rest's.
pub(super) type Measure<'a> = &'a mut dyn FnMut(&str, bool) -> Vec<i32>;

fn width(text: &str, matched: bool, measure: Measure) -> i32 {
    measure(text, matched).iter().sum()
}

fn tokens(text: &str, matched: bool, first_spaced: bool, measure: Measure) -> VecDeque<Token> {
    let text = text.replace('\u{ad}', "").split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return VecDeque::new();
    }
    let widths = measure(&text, matched);
    let words = text.split(' ').zip(widths).enumerate();
    words.map(|(i, (word, w))| Token { text: word.into(), matched, spaced: i > 0 || first_spaced, w }).collect()
}

/// The most of `text`, from its start or its end, that is at most `room` wide:
/// where to cut it. Whole graphemes, so no mark loses its letter.
fn cut_at(text: &str, matched: bool, room: i32, from_end: bool, measure: Measure) -> usize {
    let cuts: Vec<usize> = text.grapheme_indices(true).map(|(at, _)| at).chain([text.len()]).collect();
    let mut fits = |&at: &usize| width(if from_end { &text[at..] } else { &text[..at] }, matched, measure) <= room;
    if from_end {
        cuts[cuts.partition_point(|at| !fits(at)).min(cuts.len() - 1)]
    } else {
        cuts[cuts.partition_point(fits).max(1) - 1]
    }
}

/// The last place within the first `most` bytes of `text` where a line may
/// end.
fn last_break(text: &str, most: usize) -> Option<usize> {
    linebreaks(text).map(|(at, _)| at).take_while(|&at| at <= most).last()
}

/// The start of `text` that no line may end in.
fn head(text: &str) -> &str {
    &text[..linebreaks(text).next().map_or(text.len(), |(at, _)| at)]
}

/// Whether no line may end between `token` and `next`: a comma stays with the
/// word before it, and the parts of a word with each other.
fn joined(token: &Token, next: &Token) -> bool {
    !next.spaced && last_break(&format!("{}{}", token.text, next.text), token.text.len()) != Some(token.text.len())
}

/// Where the end of `line` begins that has to go on to the next line with
/// `next`, which begins that one. None when nothing has to, or when it
/// wouldn't fit there or is all there is.
fn taken_along(line: &[Token], next: &Token, room: &Room, dots: i32, measure: Measure) -> Option<usize> {
    let mut from = line.len();
    while from > 0 && joined(&line[from - 1], line.get(from).unwrap_or(next)) {
        from -= 1;
    }
    if from == 0 || from == line.len() {
        return None;
    }
    let words = line[from..].iter().map(|t| t.w).sum::<i32>() + width(head(&next.text), next.matched, measure);
    (words + 2 * room.pad + dots <= room.width).then_some(from)
}

/// The words before the match, cut from the front: at most a line of them, or
/// a line and a half when that is all there is of the paragraph.
fn before_match(hit: &SearchHit, room: &Room, dots: i32, measure: Measure) -> VecDeque<Token> {
    let mut words = tokens(&hit.before, false, false, measure);
    let mut cut = hit.before.chars().count() >= SNIPPET_BEFORE && !words.is_empty();
    // A partial first word is dropped, but only when there are other words to keep: text
    // without spaces (Chinese, Japanese, Thai) is one token, and dropping it would lose it all.
    if cut && words.len() > 1 && !hit.before.starts_with(char::is_whitespace) {
        words.pop_front();
    }
    let total = |words: &VecDeque<Token>| words.iter().map(|t| t.w).sum::<i32>() + room.space * words.len() as i32;
    if cut || total(&words) > room.width * 3 / 2 {
        while total(&words) + dots > room.width {
            cut = true;
            if words.len() > 1 {
                words.pop_front();
                continue;
            }
            let Some(word) = words.front_mut() else { break };
            let at = cut_at(&word.text, false, room.width - dots - room.space, true, measure);
            word.text.drain(..at);
            word.w = width(&word.text, false, measure);
            if word.text.is_empty() {
                words.clear();
            }
            break;
        }
    }
    if let Some(first) = words.front_mut() {
        first.spaced = false;
    }
    if cut {
        words.push_front(Token::dots(dots));
    }
    words
}

/// Everything the result says, in reading order.
fn all_tokens(hit: &SearchHit, room: &Room, dots: i32, measure: Measure) -> VecDeque<Token> {
    let mut all = before_match(hit, room, dots, measure);
    let spaced = hit.before.ends_with(char::is_whitespace) && !all.is_empty();
    all.extend(tokens(&hit.matched, true, spaced, measure));
    let mut after = tokens(&hit.after, false, hit.after.starts_with(char::is_whitespace), measure);
    if hit.after.chars().count() >= SNIPPET_AFTER {
        if after.len() > 1 && !hit.after.ends_with(char::is_whitespace) {
            after.pop_back(); // a partial word
        }
        end_with_dots(&mut after, dots, measure);
    }
    all.extend(after);
    all
}

/// Puts "…" after the last word, without the marks that don't go before it.
fn end_with_dots(line: &mut (impl Extend<Token> + LastToken), dots: i32, measure: Measure) {
    if let Some(last) = line.last_token().filter(|last| !last.matched) {
        let kept = before_ellipsis(&last.text);
        if !kept.is_empty() && kept.len() < last.text.len() {
            last.text.truncate(kept.len());
            last.w = width(&last.text, false, measure);
        }
    }
    line.extend([Token::dots(dots)]);
}

trait LastToken {
    fn last_token(&mut self) -> Option<&mut Token>;
}
impl LastToken for Vec<Token> {
    fn last_token(&mut self) -> Option<&mut Token> {
        self.last_mut()
    }
}
impl LastToken for VecDeque<Token> {
    fn last_token(&mut self) -> Option<&mut Token> {
        self.back_mut()
    }
}

/// Lays a result out in at most `room.lines` lines. Each line's pieces are in
/// the order they stand in, from the left.
pub(super) fn snippet_lines(hit: &SearchHit, room: &Room, measure: Measure) -> Vec<Vec<Piece>> {
    let dots = width("…", false, measure);
    let tokens = all_tokens(hit, room, dots, measure);
    let mut dirs = tokens.iter().map(|t| token_dir(&t.text)).filter(|d| *d != Dir::Neutral);
    let rtl = if room.rtl { dirs.any(|d| d == Dir::Rtl) } else { dirs.next() == Some(Dir::Rtl) };
    let lines = wrap(tokens, room, dots, measure);
    lines.into_iter().map(|line| stand(line, room, rtl)).collect()
}

fn wrap(mut tokens: VecDeque<Token>, room: &Room, dots: i32, measure: Measure) -> Vec<Vec<Token>> {
    let mut lines: Vec<Vec<Token>> = vec![Vec::new()];
    let mut x = 0;
    while let Some(token) = tokens.pop_front() {
        let last_line = lines.len() >= room.lines;
        let line = lines.last_mut().expect("one line");
        let starts_match = token.matched && line.last().is_none_or(|before| !before.matched);
        let pads = if starts_match { 2 * room.pad } else { 0 };
        let gap = if token.spaced && !line.is_empty() { room.space } else { 0 };
        // The last line keeps room for its "…".
        let limit = if last_line && !tokens.is_empty() { room.width - dots } else { room.width };
        if x + gap + pads + token.w <= limit {
            x += gap + pads + token.w;
            line.push(token);
            continue;
        }
        let mut cut = false;
        let too_wide = line.is_empty() || token.w + 2 * room.pad > room.width;
        // Text right after the match may be cut too, where a line may end.
        if too_wide || !token.spaced {
            // Wider than a line: it goes on in the next one.
            let limit = if last_line { room.width - dots } else { room.width };
            let fits = cut_at(&token.text, token.matched, limit - x - gap - pads, false, measure);
            // A word is cut between its letters only when it has to be.
            let whole = head(&token.text);
            let splits = line.is_empty() || width(whole, token.matched, measure) + 2 * room.pad > room.width;
            let mut at = last_break(&token.text, fits).unwrap_or(if splits { fits } else { 0 });
            if at == 0 && line.is_empty() {
                at = token.text.graphemes(true).next().map_or(0, str::len);
            }
            cut = at > 0;
            if at < token.text.len() {
                let rest = Token { text: token.text[at..].into(), spaced: token.spaced && !cut, ..token };
                let rest = Token { w: width(&rest.text, rest.matched, measure), ..rest };
                tokens.push_front(rest);
            }
            if cut {
                let w = width(&token.text[..at], token.matched, measure);
                line.push(Token { text: token.text[..at].into(), w, ..token });
            }
        } else {
            tokens.push_front(token);
        }
        if tokens.is_empty() {
            break;
        }
        if last_line {
            end_with_dots(line, dots, measure);
            break;
        }
        debug_assert!(cut || !line.is_empty());
        if !cut && let Some(from) = tokens.front().and_then(|next| taken_along(line, next, room, dots, measure)) {
            for token in line.drain(from..).rev() {
                tokens.push_front(token);
            }
        }
        lines.push(Vec::new());
        x = 0;
    }
    lines
}

/// Where each word of a line stands: from the left, or from the right in a
/// right-to-left paragraph, with runs of the other direction turned round.
fn stand(mut line: Vec<Token>, room: &Room, rtl: bool) -> Vec<Piece> {
    turn_runs(&mut line, if rtl { Dir::Ltr } else { Dir::Rtl });
    let mut x = 0;
    let mut before = false;
    let mut pieces = Vec::with_capacity(line.len());
    for (i, token) in line.iter().enumerate() {
        if before && !token.matched {
            x += room.pad;
        }
        if token.spaced && i > 0 {
            x += room.space;
        }
        if token.matched && !before {
            x += room.pad;
        }
        before = token.matched;
        let left = if rtl { room.width - x - token.w } else { x };
        pieces.push(Piece { text: token.text.clone(), matched: token.matched, x: left, w: token.w });
        x += token.w;
    }
    if rtl {
        pieces.reverse();
    }
    pieces
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Ltr,
    Rtl,
    Neutral,
}

fn token_dir(text: &str) -> Dir {
    for c in text.chars() {
        if is_rtl_char(c) {
            return Dir::Rtl;
        }
        if c.is_alphabetic() {
            return Dir::Ltr;
        }
    }
    Dir::Neutral
}

/// Turns round each run of words that read in direction `run`, with neutral
/// words between them, keeping the spaces where they are between the words.
fn turn_runs(line: &mut [Token], run: Dir) {
    let dirs: Vec<Dir> = line.iter().map(|t| token_dir(&t.text)).collect();
    let mut i = 0;
    while i < dirs.len() {
        if dirs[i] != run {
            i += 1;
            continue;
        }
        let rest = &dirs[i..];
        let stop = rest.iter().position(|&d| d != run && d != Dir::Neutral).unwrap_or(rest.len());
        let end = i + rest[..stop].iter().rposition(|&d| d == run).unwrap_or(0);
        if end > i {
            let first = line[i].spaced;
            let inside: Vec<bool> = line[i + 1..=end].iter().map(|t| t.spaced).rev().collect();
            line[i..=end].reverse();
            line[i].spaced = first;
            for (token, spaced) in line[i + 1..=end].iter_mut().zip(inside) {
                token.spaced = spaced;
            }
        }
        i = end + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::hit;
    use super::*;

    const ROOM: Room = Room { width: 40, lines: 3, space: 1, pad: 1, rtl: false };

    /// One pixel per character. In `text`, brackets stand in the pads.
    fn mono(s: &str, _matched: bool) -> Vec<i32> {
        s.split(' ').map(|word| word.chars().count() as i32).collect()
    }
    fn text(lines: &[Vec<Piece>]) -> Vec<String> {
        let line = |line: &Vec<Piece>| {
            let mut s: Vec<char> = Vec::new();
            for (i, p) in line.iter().enumerate() {
                let start = p.matched && !(i > 0 && line[i - 1].matched);
                let end = p.matched && !line.get(i + 1).is_some_and(|next| next.matched);
                while s.len() < (p.x - start as i32) as usize {
                    s.push(' ');
                }
                s.extend(start.then_some('['));
                s.extend(p.text.chars());
                s.extend(end.then_some(']'));
            }
            s.into_iter().collect()
        };
        lines.iter().map(line).collect()
    }
    fn laid(room: Room, before: &str, matched: &str, after: &str) -> Vec<String> {
        let lines = snippet_lines(&hit(before, matched, after), &room, &mut mono);
        assert!(lines.len() <= room.lines);
        for p in lines.iter().flatten() {
            assert!(p.x >= 0 && p.x + p.w <= room.width, "{p:?} in {room:?}");
        }
        text(&lines)
    }

    #[test]
    fn the_match_is_in_the_first_two_lines() {
        let lines = laid(ROOM, "“Paragraph 12. ", "Ada", ", watched the tide while ships came");
        assert_eq!(lines, ["“Paragraph 12. [Ada], watched the tide", "while ships came"]);
        // A paragraph's beginning is kept whole, up to a line and a half.
        let opening = "“Well, father was going off to France again in a week, and ";
        let lines = laid(ROOM, opening, "Hosmer", " wrote and said that it would be better, and safer not to");
        assert_eq!(
            lines,
            [
                "“Well, father was going off to France",
                "again in a week, and [Hosmer] wrote and",
                "said that it would be better, and safer…"
            ]
        );
        // From the middle of one, a line of it: without the partial word.
        let long =
            format!("{}tail and I would give it all to know what has become of Mr. ", "x".repeat(SNIPPET_BEFORE));
        let lines = laid(ROOM, &long, "New York", " Angel.”");
        assert_eq!(lines, ["…it all to know what has become of Mr.", "[New York] Angel.”"]);
        // Matches inside a word keep their neighbours; soft hyphens go.
        assert_eq!(laid(ROOM, "Love", "lace", "\u{ad}ly"), ["Love[lace]ly"]);
        // Text the engine cut says so, though all it gave fits. Its soft hyphens
        // count, though they don't show.
        let wide = Room { width: 400, ..ROOM };
        let soft = format!("{} so much before ", "ma\u{ad}ny".repeat(14));
        assert_eq!(laid(wide, &soft, "b", ""), ["…so much before [b]"]);
        let after = format!(" {}, partia", "word ".repeat(32).trim_end());
        assert!(laid(wide, "a ", "b", &after)[0].ends_with("word word…"));
    }

    #[test]
    fn a_word_wider_than_a_line_goes_on_in_the_next() {
        let narrow = Room { width: 10, ..ROOM };
        assert_eq!(laid(narrow, "a ", "abcdefghijklmnop", " z"), ["a [abcdef]", "[ghijklmn]", "[op] z"]);
        assert_eq!(laid(narrow, "", "x", &"y".repeat(60)).len(), 3);
        let lines = laid(ROOM, &"字".repeat(SNIPPET_BEFORE), "匹配", &"后".repeat(SNIPPET_AFTER));
        assert!(lines[0].starts_with("…字") && lines[0].ends_with('字'), "{lines:?}");
        assert!(lines[1].starts_with("[匹配]后") && lines[2].ends_with("后…"), "{lines:?}");
        // Whole graphemes: no mark starts a line without its letter.
        let marked = "о\u{0301}бвгде\u{0301}жзиклмнопрст".repeat(3);
        for width in 8..20 {
            for line in laid(Room { width, ..ROOM }, &marked, "м", &marked) {
                assert!(!line.starts_with('\u{0301}') && !line.starts_with("…\u{0301}"), "{line}");
            }
        }
    }

    #[test]
    fn a_mark_stays_with_the_word_it_belongs_to() {
        // The match ends the line, but its comma doesn't fit there.
        let narrow = Room { width: 20, ..ROOM };
        assert_eq!(laid(narrow, "the mothers of ", "Ada", ", who left"), ["the mothers of", "[Ada], who left"]);
        assert_eq!(laid(narrow, "a mother of ", "Ada", ", who left"), ["a mother of [Ada],", "who left"]);
        // Only its last word goes along, and what it begins with too.
        assert_eq!(laid(narrow, "I met ", "Mr. Lovelace", "! Then"), ["I met [Mr.]", "[Lovelace]! Then"]);
        assert_eq!(laid(narrow, "she was called “", "Ada", "”."), ["she was called", "“[Ada]”."]);
        assert_eq!(laid(narrow, "the famous Love", "lace", "s left"), ["the famous", "Love[lace]s left"]);
        // Chinese has no spaces: a line may end after any sign but before a mark.
        let narrow = Room { width: 10, ..ROOM };
        assert_eq!(laid(narrow, "字字字字字字", "匹配", "。后后后"), ["字字字字字字", "[匹配]。后后后"]);
        assert_eq!(laid(narrow, "字字字字字", "匹配", "。后后后"), ["字字字字字[匹配]。", "后后后"]);
        // A word that has to be cut anyway keeps no mark.
        assert_eq!(laid(narrow, "", "abcdefgh", ", z"), ["[abcdefgh]", ", z"]);
        // In the last line there is nowhere to go.
        assert_eq!(laid(Room { lines: 1, ..narrow }, "see ", "Ada", ", who"), ["see [Ada]…"]);
    }

    #[test]
    fn right_to_left_words_stand_in_their_order() {
        let shown = |before: &str, matched: &str, after: &str, rtl: bool| {
            laid(Room { width: 60, rtl, ..ROOM }, before, matched, after).remove(0).trim_start().to_owned()
        };
        assert_eq!(shown("", "שלום עליכם", "", false), "[עליכם שלום]");
        // In a left-to-right paragraph only the run is turned round.
        assert_eq!(shown("He said ", "שלום עליכם", " today", false), "He said [עליכם שלום] today");
        // In a right-to-left one everything is but a left-to-right run.
        assert_eq!(shown("אמר ", "שלום", " Ada Lovelace היום", false), "היום Ada Lovelace [שלום] אמר");
        // A snippet that starts with a foreign word is still the book's.
        assert_eq!(shown("Ada ", "שלום", " היום", true), "היום [שלום] Ada");
        assert_eq!(shown("ב", "שלום", "ו", false), "ו[שלום]ב");
        // It stands at the right edge.
        let line = &snippet_lines(&hit("", "שלום", ""), &Room { rtl: true, ..ROOM }, &mut mono)[0];
        assert_eq!(line[0].x + line[0].w, ROOM.width - ROOM.pad);
    }
}
