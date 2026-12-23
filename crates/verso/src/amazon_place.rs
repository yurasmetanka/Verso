//! Where Amazon's own reader stopped in a book, read one way: Amazon →
//! Verso. It saves its place on sleep and on leaving a book, in the book's
//! `.sdr` folder: a `.yjf` file for KFX, `.mbs` for MOBI, `.azw3f` for KF8.
//! Verso reads those files and never writes there.
//!
//! The place is in Amazon's terms (an element's number, a byte of the
//! unpacked text), so it's looked up in the book: [`Place::Text`] is the text
//! that starts there, which crengine finds in its own document.
use crate::document::Position;
use crate::koreader::Seen;
use crate::library::{kfx, mobi};
use crate::store::BookState;
use anyhow::{Context, Result, bail, ensure};
use std::path::{Path, PathBuf};

/// How much text names a place: 40 characters were unique in 98.5% of places
/// tried, and the nearest match is taken.
const TEXT_LENGTH: usize = 40;
/// Real files are under 100 KB: the last places and reading times.
const FILE_LIMIT: u64 = 4 * 1024 * 1024;

/// A place in a book, in terms of what's in it.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// A page of a picture book, from 0.
    Page(usize),
    Text(TextPlace),
    /// Only the percentage is known.
    Unknown,
}
/// The text a place starts with, without spaces ([`visible`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextPlace {
    /// About how many visible characters come before.
    pub before: u64,
    pub text: String,
}

/// A place found in a book, and how far in it is (0–1).
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub place: Place,
    pub percent: f64,
}
/// What Amazon's reader saved, looked up in the book.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub found: Found,
    /// The place as Amazon wrote it, to know it again.
    pub raw: Position,
    /// The file's modified time, in seconds.
    pub modified: u64,
}
impl Saved {
    pub fn seen(&self) -> Seen {
        Seen { modified: self.modified, position: self.raw.clone() }
    }
}

/// Whether a character shows. Spaces, soft hyphens and joiners don't count:
/// each parser keeps them differently. `invisible` in `verso_cre.cpp` is the
/// same list.
pub fn visible(c: char) -> bool {
    !matches!(c, '\0'..=' ' | '\u{7F}'..='\u{A0}' | '\u{AD}' | '\u{1680}' | '\u{2000}'..='\u{200F}'
        | '\u{2028}'..='\u{202F}' | '\u{205F}'..='\u{206F}' | '\u{3000}' | '\u{FEFF}' | '\u{FFFC}')
}

/// Reads a book's text in order and keeps what starts at one place.
#[derive(Default)]
pub struct Reading {
    total: u64,
    place: Option<TextPlace>,
    kept: usize,
}
impl Reading {
    pub fn push(&mut self, c: char) {
        if !visible(c) {
            return;
        }
        self.total += 1;
        if let Some(place) = self.place.as_mut().filter(|_| self.kept < TEXT_LENGTH) {
            place.text.push(c);
            self.kept += 1;
        }
    }
    /// The place is here, before the next character.
    pub fn here(&mut self) {
        self.place = Some(TextPlace { before: self.total, text: String::new() });
        self.kept = 0;
    }
    pub fn found(self) -> Option<Found> {
        let place = self.place?;
        let percent = place.before as f64 / self.total.max(1) as f64;
        let place = if place.text.is_empty() { Place::Unknown } else { Place::Text(place) };
        Some(Found { place, percent })
    }
}

/// Amazon's files for a book Verso opens in the same format, by their ending.
fn endings(book: &Path) -> &'static [&'static str] {
    let is = |ext: &str| book.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext));
    if is("kfx") {
        &["yjf"]
    } else if is("mobi") || is("prc") || is("azw3") {
        &["mbs", "azw3f"]
    } else {
        &[]
    }
}
/// Whether Amazon's reader may keep a place for this kind of book.
pub fn applies(book: &Path) -> bool {
    !endings(book).is_empty()
}

/// The newest of Amazon's files for the book, with its time in seconds.
fn newest(book: &Path) -> Result<Option<(PathBuf, u64)>> {
    let entries = match std::fs::read_dir(crate::library::files::sidecar(book)) {
        Ok(entries) => entries,
        // No folder, or a plain file where it would be.
        Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => {
            return Ok(None);
        }
        Err(e) => return Err(e.into()),
    };
    let mut newest: Option<(PathBuf, u64)> = None;
    for entry in entries {
        let path = entry?.path();
        if !path.extension().is_some_and(|e| endings(book).iter().any(|end| e.eq_ignore_ascii_case(end))) {
            continue;
        }
        let Some(modified) = crate::koreader::modified(&path)? else { continue };
        if newest.as_ref().is_none_or(|(_, at)| modified > *at) {
            newest = Some((path, modified));
        }
    }
    Ok(newest)
}

/// The check on open, on the reader's I/O thread: the folder's list, and the
/// rest only when Amazon's file is newer than Verso's last save for the book
/// and than the place last dealt with.
pub fn check(book: &Path, state: &BookState, cancelled: &dyn Fn() -> bool) -> Result<Option<Saved>> {
    let Some((path, modified)) = newest(book)? else { return Ok(None) };
    let seen = state.amazon_seen.as_ref();
    if modified <= state.last_opened || seen.is_some_and(|s| modified <= s.modified) {
        return Ok(None);
    }
    let size = std::fs::metadata(&path)?.len();
    ensure!(size <= FILE_LIMIT, "a {size}-byte file");
    let Some(raw) = last_place(&std::fs::read(&path)?)? else { return Ok(None) };
    // Opened and closed there on the same page.
    if seen.is_some_and(|s| s.position.0 == raw) {
        return Ok(None);
    }
    let kf8 = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("azw3f"));
    let found = match crate::library::format::BookFormat::from_path(book) {
        Some(crate::library::format::BookFormat::Kfx) => kfx::place(book, &raw, cancelled)?,
        _ => mobi::place(book, &raw, kf8, cancelled)?,
    };
    Ok(found.map(|found| Saved { found, raw: Position(raw), modified }))
}

/// The first eight bytes of Amazon's file, then a 64-bit 1.
const SIGNATURE: &[u8] = b"\0\0\0\0\0\x1A\xB1\x26";
const DEPTH_LIMIT: usize = 32;

/// The `lpr` (last page read) of one of Amazon's files: a list of named
/// objects of tagged values, big-endian.
fn last_place(bytes: &[u8]) -> Result<Option<String>> {
    let rest = bytes.strip_prefix(SIGNATURE).context("not a file of reading places")?;
    let mut file = Values { rest };
    ensure!(matches!(file.value(0)?, Value::Other), "no version");
    ensure!(matches!(file.value(0)?, Value::Other), "no count");
    while !file.rest.is_empty() {
        let Value::Object { name, text } = file.value(0)? else { bail!("a value outside an object") };
        if name == "lpr" {
            return Ok(text.filter(|text| !text.is_empty()));
        }
    }
    Ok(None)
}
struct Values<'a> {
    rest: &'a [u8],
}
enum Value {
    Other,
    Text(String),
    /// With the first text in it.
    Object {
        name: String,
        text: Option<String>,
    },
    End,
}
impl<'a> Values<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        let (taken, rest) = self.rest.split_at_checked(count).context("cut short")?;
        self.rest = rest;
        Ok(taken)
    }
    /// A text: whether it's null, its length, its bytes.
    fn text(&mut self) -> Result<String> {
        if self.take(1)? != [0] {
            return Ok(String::new());
        }
        let length = self.take(2)?;
        let length = u16::from_be_bytes([length[0], length[1]]);
        Ok(std::str::from_utf8(self.take(length.into())?)?.to_owned())
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        ensure!(depth <= DEPTH_LIMIT, "too deep");
        let size = match self.take(1)?[0] {
            0 | 7 => 1,
            5 | 9 => 2,
            1 | 6 => 4,
            2 | 4 => 8,
            3 => return Ok(Value::Text(self.text()?)),
            0xFE => {
                let (name, mut first) = (self.text()?, None);
                loop {
                    match self.value(depth + 1)? {
                        Value::End => return Ok(Value::Object { name, text: first }),
                        Value::Text(text) => first = first.or(Some(text)),
                        Value::Other | Value::Object { .. } => {}
                    }
                }
            }
            0xFF => return Ok(Value::End),
            other => bail!("unknown kind of value {other}"),
        };
        self.take(size)?;
        Ok(Value::Other)
    }
}

#[cfg(test)]
pub mod tests;
