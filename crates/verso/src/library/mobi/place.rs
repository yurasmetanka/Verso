//! The place Amazon's reader saved in a MOBI: a byte of the unpacked text.
//! A file with both formats has two texts, and Amazon's reader shows the KF8
//! one, so the byte may be of the half Verso doesn't open.
use super::{HUFF_CDIC, KF8, Mobi, NO_RECORD, album, encoding, exth};
use crate::amazon_place::{Found, Place, Reading};
use crate::dictionary::text::entities;
use anyhow::{Result, ensure};
use encoding_rs::Encoding;
use std::path::Path;

/// The longest character reference (`&CounterClockwiseContourIntegral;`).
const REFERENCE_LIMIT: usize = 40;
/// A UTF-8 character's bytes; damaged text may run on without a first one.
const CHARACTER_LIMIT: usize = 4;
const TAG_NAME_LIMIT: usize = 12;

/// Looks up `raw`, a plain number or one followed by `:` and more. `kf8`: it's
/// of the KF8 text. `None` for a form Verso doesn't know.
pub fn place(path: &Path, raw: &str, kf8: bool, cancelled: &dyn Fn() -> bool) -> Result<Option<Found>> {
    let Ok(at) = raw.split(':').next().unwrap_or_default().parse::<usize>() else { return Ok(None) };
    let mut mobi = Mobi::open(path)?;
    ensure!(!mobi.encrypted(), super::epub::DRM_MESSAGE);
    let pages = album::album(path)?.map(|album| album.pages.len());
    if kf8 && mobi.version() != KF8 {
        mobi = mobi.kf8_half()?;
    }
    // KF8's first part is the text; styles and drawings come after it.
    let length = album::parts(&mut mobi).first().map_or(mobi.text_length(), |&(_, end)| end);
    let percent = (at as f64 / length.max(1) as f64).min(1.0);
    if mobi.compression() == HUFF_CDIC {
        return Ok(Some(Found { place: Place::Unknown, percent }));
    }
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
    let mut text = Text::new(encoding(mobi.codepage()), at);
    let mut read = 0;
    for index in 1..=mobi.text_records() {
        if cancelled() {
            return Ok(None);
        }
        let bytes = mobi.text_record(index)?;
        let end = bytes.len().min(length.saturating_sub(read));
        bytes[..end].iter().for_each(|&b| text.feed(b));
        read += bytes.len();
    }
    text.end();
    // Past the last character: the end.
    Ok(Some(text.reading.found().unwrap_or(Found { place: Place::Unknown, percent })))
}

/// Where each page's picture is in the text of a picture book.
#[cfg(test)]
pub fn picture_places(path: &Path) -> Result<Vec<usize>> {
    album::places(&mut Mobi::open(path)?)
}

impl Mobi {
    /// The KF8 book after the older one in the same file, its records counted
    /// from its own first.
    fn kf8_half(mut self) -> Result<Self> {
        let start = self.own_direction()?.1.filter(|&start| start != NO_RECORD);
        // A place in KF8 text for a file without any isn't this file's.
        let Some(start) = start else { anyhow::bail!("no KF8 text ({} entry)", exth::KF8_START) };
        self.head = self.record(start as usize, super::HEAD_LIMIT)?;
        self.base = start as usize;
        ensure!(self.head.len() >= super::HEADER_MIN && self.head[16..].starts_with(b"MOBI"), super::DAMAGED_MESSAGE);
        Ok(self)
    }
}

/// Reads the characters of unpacked HTML with the byte each starts at.
struct Text {
    reading: Reading,
    encoding: Option<&'static Encoding>,
    /// The byte the place is at, and the one being read.
    target: usize,
    at: usize,
    state: State,
    /// The character or reference being read, and where it starts.
    pending: Vec<u8>,
    start: usize,
    /// Inside an element whose text isn't shown: what ends it.
    hidden: Option<&'static [u8]>,
    reached: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum State {
    Text,
    Tag,
    Reference,
}
impl Text {
    fn new(encoding: Option<&'static Encoding>, target: usize) -> Self {
        Self {
            reading: Reading::default(),
            encoding,
            target,
            at: 0,
            state: State::Text,
            pending: Vec::new(),
            start: 0,
            hidden: None,
            reached: false,
        }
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
        if !self.reached && self.start >= self.target {
            self.reached = true;
            self.reading.here();
        }
        text.chars().for_each(|c| self.reading.push(c));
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
        let mut text = Text::new(None, target);
        html.bytes().for_each(|b| text.feed(b));
        text.end();
        match text.reading.found()?.place {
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
