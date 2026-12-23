//! The place Amazon's reader saved in a MOBI: a byte of the unpacked text.
//! A file with both formats has two texts, and Amazon's reader shows the KF8
//! one, so the byte may be of the half Verso doesn't open.
use super::{KF8, Mobi, album, encoding, kf8};
use crate::amazon_place::{Finder, Found, Here, Place, Reading};
use crate::dictionary::text::entities;
use anyhow::{Result, ensure};
use encoding_rs::Encoding;
use std::path::Path;

/// The longest character reference (`&CounterClockwiseContourIntegral;`).
const REFERENCE_LIMIT: usize = 40;
/// A UTF-8 character's bytes; damaged text may run on without a first one.
const CHARACTER_LIMIT: usize = 4;
const TAG_NAME_LIMIT: usize = 12;
/// How much is read between looks at whether to stop.
const PIECE: usize = 64 * 1024;

/// Looks up `raw`, a plain number or one followed by `:` and more. `is_kf8`: it's
/// of the KF8 text. `None` for a form Verso doesn't know.
pub fn place(path: &Path, raw: &str, is_kf8: bool, cancelled: &dyn Fn() -> bool) -> Result<Option<Found>> {
    let Ok(at) = raw.split(':').next().unwrap_or_default().parse::<usize>() else { return Ok(None) };
    let mut mobi = Mobi::open(path)?;
    ensure!(!mobi.encrypted(), super::epub::DRM_MESSAGE);
    let pages = album::album(path)?.map(|album| album.pages.len());
    if is_kf8 && mobi.version() != KF8 {
        // A place in KF8 text for a file without any isn't this file's.
        ensure!(mobi.enter_kf8()?, "no KF8 text");
    }
    // KF8's first part is the text; styles and drawings come after it.
    let length = kf8::parts(&mut mobi).first().map_or(mobi.text_length(), |part| part.end);
    let percent = (at as f64 / length.max(1) as f64).min(1.0);
    if let Some(pages) = pages {
        // Amazon's place is the page's start, before its picture.
        let marks = album::places(&mut mobi)?;
        let page = if marks.len() == pages {
            marks.partition_point(|&mark| mark < at)
        } else {
            (percent * pages as f64) as usize
        };
        return Ok(Some(Found { place: Place::Page(page.min(pages.saturating_sub(1))), percent }));
    }
    let (mut reading, mut reached) = (Reading::default(), false);
    let whole = characters(&mut mobi, cancelled, |byte, c| {
        if !reached && byte >= at {
            reached = true;
            reading.here();
        }
        reading.push(c);
    })?;
    if !whole {
        return Ok(None);
    }
    // Past the last character: the end.
    Ok(Some(reading.found().unwrap_or(Found { place: Place::Unknown, percent })))
}

/// The number Amazon's reader has for a place in the KF8 text. `None` when
/// the text isn't there.
pub fn raw(path: &Path, here: &Here, cancelled: &dyn Fn() -> bool) -> Result<Option<String>> {
    let mut mobi = Mobi::open(path)?;
    ensure!(!mobi.encrypted(), super::epub::DRM_MESSAGE);
    let byte = match here {
        Here::Page(page) => {
            let pages = album::album(path)?.map_or(0, |album| album.pages.len());
            ensure!(mobi.version() == KF8 || mobi.enter_kf8()?, "no KF8 text");
            let places = album::places(&mut mobi)?;
            ensure!(places.len() == pages, "{} pages, but {pages} in Verso", places.len());
            places.get(*page).copied()
        }
        Here::Text { text, percent } => {
            ensure!(mobi.version() == KF8 || mobi.enter_kf8()?, "no KF8 text");
            let mut finder = Finder::new(text);
            let whole = characters(&mut mobi, cancelled, |byte, c| finder.push(c, byte))?;
            finder.best(*percent).filter(|_| whole)
        }
    };
    Ok(byte.map(|byte| byte.to_string()))
}

/// Passes each shown character of the book's text on, with the byte it starts
/// at for Amazon's reader. False when it was stopped.
fn characters(mobi: &mut Mobi, cancelled: &dyn Fn() -> bool, visit: impl FnMut(usize, char)) -> Result<bool> {
    let mut text = Text::new(encoding(mobi.codepage()), visit);
    if mobi.version() == KF8 {
        for piece in kf8::html(mobi)?.chunks(PIECE) {
            if cancelled() {
                return Ok(false);
            }
            piece.iter().for_each(|&b| text.feed(b));
        }
    } else {
        let mut left = mobi.text_length();
        for index in 1..=mobi.text_records() {
            if cancelled() {
                return Ok(false);
            }
            let bytes = mobi.text_record(index)?;
            let end = bytes.len().min(left);
            bytes[..end].iter().for_each(|&b| text.feed(b));
            left -= end;
        }
    }
    text.end();
    Ok(true)
}

/// Where Amazon's reader has each page of a picture book.
#[cfg(test)]
pub fn picture_places(path: &Path) -> Result<Vec<usize>> {
    album::places(&mut Mobi::open(path)?)
}

/// Reads the characters of unpacked HTML with the byte each starts at.
struct Text<F> {
    visit: F,
    encoding: Option<&'static Encoding>,
    /// The byte being read.
    at: usize,
    state: State,
    /// The character or reference being read, and where it starts.
    pending: Vec<u8>,
    start: usize,
    /// Inside an element whose text isn't shown: what ends it.
    hidden: Option<&'static [u8]>,
}
#[derive(Clone, Copy, PartialEq)]
enum State {
    Text,
    Tag,
    Reference,
}
impl<F: FnMut(usize, char)> Text<F> {
    fn new(encoding: Option<&'static Encoding>, visit: F) -> Self {
        Self { visit, encoding, at: 0, state: State::Text, pending: Vec::new(), start: 0, hidden: None }
    }
    fn feed(&mut self, b: u8) {
        match self.state {
            State::Tag if b == b'>' => self.end_tag(),
            State::Tag => {
                if self.pending.len() < TAG_NAME_LIMIT {
                    self.pending.push(b);
                }
            }
            State::Reference if b == b';' => {
                self.pending.push(b);
                self.end_reference();
            }
            State::Reference if b == b'<' || b == b'&' || b <= b' ' || self.pending.len() > REFERENCE_LIMIT => {
                self.end_reference();
                self.text(b);
            }
            State::Reference => self.pending.push(b),
            State::Text => self.text(b),
        }
        self.at += 1;
    }
    fn text(&mut self, b: u8) {
        // Inside a UTF-8 character.
        let inside = self.encoding.is_none() && b & 0xC0 == 0x80 && self.pending.len() < CHARACTER_LIMIT;
        if !inside {
            self.end_character();
            self.start = self.at;
        }
        match b {
            b'<' => self.state = State::Tag,
            b'&' => {
                self.state = State::Reference;
                self.pending.push(b);
            }
            _ => self.pending.push(b),
        }
    }
    fn end_character(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let bytes = std::mem::take(&mut self.pending);
        match self.encoding {
            Some(encoding) => self.push(&encoding.decode_without_bom_handling(&bytes).0),
            None => self.push(&String::from_utf8_lossy(&bytes)),
        }
    }
    fn end_reference(&mut self) {
        self.state = State::Text;
        let bytes = std::mem::take(&mut self.pending);
        let source = String::from_utf8_lossy(&bytes).into_owned();
        self.push(&entities(&source));
    }
    fn end_tag(&mut self) {
        self.state = State::Text;
        let tag = std::mem::take(&mut self.pending).to_ascii_lowercase();
        let name = tag.split(|b| b.is_ascii_whitespace()).next().unwrap_or_default();
        self.hidden = match (self.hidden, name) {
            (Some(closing), name) if name != closing => Some(closing),
            (None, b"title") => Some(b"/title"),
            (None, b"style") => Some(b"/style"),
            (None, b"script") => Some(b"/script"),
            _ => None,
        };
    }
    fn push(&mut self, text: &str) {
        if self.hidden.is_some() {
            return;
        }
        text.chars().for_each(|c| (self.visit)(self.start, c));
    }
    fn end(&mut self) {
        match self.state {
            State::Text => self.end_character(),
            State::Reference => self.end_reference(),
            State::Tag => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(html: &str, target: usize) -> Option<(u64, String)> {
        let (mut reading, mut reached) = (Reading::default(), false);
        let mut text = Text::new(None, |byte, c| {
            if !reached && byte >= target {
                reached = true;
                reading.here();
            }
            reading.push(c);
        });
        html.bytes().for_each(|b| text.feed(b));
        text.end();
        match reading.found()?.place {
            Place::Text(place) => Some((place.before, place.text)),
            _ => None,
        }
    }

    #[test]
    fn a_byte_is_the_character_that_starts_there_or_next() {
        let html = "<html><head><title>No</title></head><body><p>Één &eacute;&amp;&#x416; <b>灯</b>台</p>AT&T</body>";
        for (from, before, text) in [
            ("<html>", 0, "Ééné&Ж灯台AT&T"),
            ("<title>", 0, "Ééné&Ж灯台AT&T"),
            ("én", 1, "éné&Ж灯台AT&T"),
            ("&eacute;", 3, "é&Ж灯台AT&T"),
            ("cute;", 4, "&Ж灯台AT&T"),
            ("&#x416;", 5, "Ж灯台AT&T"),
            ("<b>", 6, "灯台AT&T"),
            ("台", 7, "台AT&T"),
            ("&T", 10, "&T"),
        ] {
            assert_eq!(at(html, html.find(from).unwrap()), Some((before, text.to_owned())), "{from}");
        }
        assert_eq!(at(html, html.len()), None, "the end");
    }
}
