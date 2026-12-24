//! Where Amazon's own reader stopped in a book, both ways. It saves its place
//! on sleep and on leaving a book, in the book's `.sdr` folder: a `.yjf` file
//! for KFX, `.mbs` for MOBI, `.azw3f` for KF8. Verso reads it when the book
//! opens ([`check`]), and writes its own there when it closes ([`Leaving`]).
//!
//! The place is in Amazon's terms (an element's number, a byte of the
//! unpacked text), so it's looked up in the book: [`Place::Text`] is the text
//! that starts there, which crengine finds in its own document. The other way,
//! [`Finder`] finds the page's first words in the book's file.
//!
//! Tried on a Kindle with firmware 5.19.2: Amazon's reader opens a KFX or KF8
//! book at a changed place. It ignores one in an `.mbs`, whose place comes
//! with data of its own, so those are only read.
mod finder;
mod import;

use crate::document::Position;
use crate::koreader::Seen;
use crate::library::{kfx, mobi};
use crate::store::{BookState, Store};
use anyhow::{Context, Result, bail, ensure};
pub use finder::Finder;
#[cfg(test)]
pub use import::opening;
pub use import::{Import, decide, find, has_place, text_of};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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
/// Where Verso is in a book.
#[derive(Clone, Debug, PartialEq)]
pub enum Here {
    /// A page of a picture book, from 0.
    Page(usize),
    /// The page's first words, and how far in they are (0–1).
    Text { text: String, percent: f64 },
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

/// Whether a file saved at `modified` is newer than Verso's last save for the
/// book and than the place last dealt with. A place found and not yet dealt
/// with stays new however often the book is opened ([`waiting`]).
fn is_new(modified: u64, last_opened: u64, seen: Option<&Seen>) -> bool {
    match seen {
        Some(seen) if modified <= seen.modified => false,
        Some(seen) if seen.position.0.is_empty() => true,
        _ => modified > last_opened,
    }
}
/// What the book's record holds while a place saved at `modified` waits for an
/// answer: no place, from just before it.
fn waiting(modified: u64) -> Seen {
    Seen { modified: modified.saturating_sub(1), position: Position::default() }
}

/// The check on open, on the reader's I/O thread: the folder's list, and the
/// rest only when Amazon's file is new. `wait` records that its place waits
/// for an answer: the page may be turned, or the book closed, before it can
/// be offered.
pub fn check(
    book: &Path,
    state: &BookState,
    wait: &dyn Fn(Seen) -> Result<()>,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<Saved>> {
    let Some((path, modified)) = newest(book)? else { return Ok(None) };
    let seen = state.amazon_seen.as_ref();
    if !is_new(modified, state.last_opened, seen) {
        return Ok(None);
    }
    let Some(raw) = read_place(&path)? else { return Ok(None) };
    // Opened and closed there on the same page.
    if seen.is_some_and(|s| s.position.0 == raw) {
        return Ok(None);
    }
    if seen != Some(&waiting(modified)) {
        wait(waiting(modified))?;
    }
    look_up(book, &path, raw, modified, cancelled)
}
/// The last place in one of Amazon's files.
fn read_place(path: &Path) -> Result<Option<String>> {
    let size = std::fs::metadata(path)?.len();
    ensure!(size <= FILE_LIMIT, "a {size}-byte file");
    last_place(&std::fs::read(path)?)
}
/// Finds in the book the place `raw` from Amazon's file at `path`.
fn look_up(
    book: &Path,
    path: &Path,
    raw: String,
    modified: u64,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<Saved>> {
    let kf8 = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("azw3f"));
    let found = match crate::library::format::BookFormat::from_path(book) {
        Some(crate::library::format::BookFormat::Kfx) => kfx::place(book, &raw, cancelled)?,
        _ => mobi::place(book, &raw, kf8, cancelled)?,
    };
    Ok(found.map(|found| Saved { found, raw: Position(raw), modified }))
}

/// How long finding the place to write may take.
const TELL_LIMIT: Duration = Duration::from_secs(10);

/// A book being closed, for telling Amazon's reader where Verso is.
#[derive(Clone)]
pub struct Leaving {
    pub book: PathBuf,
    pub id: String,
    pub store: Store,
    /// When Verso had last saved the book before it opened it this time.
    pub last_opened: u64,
    /// The page shown: its place, and its number from 0.
    pub position: Position,
    pub page: usize,
}
/// What [`Leaving::tell`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Written,
    /// Never opened there: there is no file to change.
    NoFile,
    /// The place there is of the older MOBI kind, or in a form not known.
    OtherKind,
    /// It has a newer place that Verso hasn't offered yet.
    Unanswered,
    /// The page's words aren't in the file, or it has no number for them.
    NotFound,
    /// It's there already.
    Same,
}
impl Leaving {
    /// Puts the place `here` in Amazon's file for the book. Only its last
    /// place and the time of it change, and only in a file read whole; it's
    /// replaced in one step. Not while Amazon's reader has the book open: it
    /// would write over it. Verso is in front whenever one of its books is.
    pub fn tell(&self, here: &Here) -> Result<Told> {
        let Some((path, modified)) = newest(&self.book)? else { return Ok(Told::NoFile) };
        let is_kfx = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("yjf"));
        let is_kf8 = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("azw3f"));
        if !is_kfx && !is_kf8 {
            return Ok(Told::OtherKind);
        }
        let size = std::fs::metadata(&path)?.len();
        ensure!(size <= FILE_LIMIT, "a {size}-byte file");
        let old = std::fs::read(&path)?;
        let Some(place) = last_place(&old)? else { return Ok(Told::OtherKind) };
        if !(if is_kfx { kfx::is_known(&place) } else { place.parse::<u32>().is_ok() }) {
            return Ok(Told::OtherKind);
        }
        let seen = self.store.book(&self.id).amazon_seen;
        if is_new(modified, self.last_opened, seen.as_ref()) && !seen.is_some_and(|s| s.position.0 == place) {
            return Ok(Told::Unanswered);
        }
        // Leaving Verso waits for this.
        let started = Instant::now();
        let late = || started.elapsed() > TELL_LIMIT;
        let raw = match here {
            Here::Text { text, percent } if is_kfx => kfx::raw(&self.book, text, *percent, &late)?,
            Here::Page(_) if is_kfx => None,
            here => mobi::raw(&self.book, here, &late)?,
        };
        let Some(raw) = raw else { return Ok(Told::NotFound) };
        if raw == place {
            return Ok(Told::Same);
        }
        let now = crate::update::unix_now();
        let new = with_place(&old, &raw, now)?;
        ensure!(std::fs::read(&path)? == old, "the file changed meanwhile");
        // Before the file, so the next open never offers Verso its own place.
        let seen = Seen { modified: now, position: Position(raw) };
        self.store.save_amazon_seen(&self.id, seen.clone())?;
        ensure!(self.store.book(&self.id).amazon_seen == Some(seen), "the book's record can't be changed");
        crate::store::atomic_bytes(&path, &new)?;
        if std::fs::read(&path)? != new {
            crate::store::atomic_bytes(&path, &old)?;
            bail!("the file didn't read back as written");
        }
        Ok(Told::Written)
    }
}

/// The first eight bytes of Amazon's file, then a 64-bit 1.
const SIGNATURE: &[u8] = b"\0\0\0\0\0\x1A\xB1\x26";
const DEPTH_LIMIT: usize = 32;

/// The `lpr` (last page read) of one of Amazon's files: a list of named
/// objects of tagged values, big-endian.
fn last_place(bytes: &[u8]) -> Result<Option<String>> {
    Ok(last_entry(bytes)?.map(|entry| entry.place))
}
/// The last place, and where the file has it and its time, tags included.
#[derive(Debug, PartialEq)]
struct Entry {
    place: String,
    place_at: Range<usize>,
    time_at: Option<Range<usize>>,
}
fn last_entry(bytes: &[u8]) -> Result<Option<Entry>> {
    let rest = bytes.strip_prefix(SIGNATURE).context("not a file of reading places")?;
    let mut file = Values { rest };
    ensure!(matches!(file.value(0)?, Value::Long), "no version");
    ensure!(matches!(file.value(0)?, Value::Other), "no count");
    let from_start = |at: Range<usize>| bytes.len() - at.start..bytes.len() - at.end;
    while !file.rest.is_empty() {
        let Value::Object { name, text, time } = file.value(0)? else { bail!("a value outside an object") };
        if name == "lpr" {
            return Ok(text.filter(|(text, _)| !text.is_empty()).map(|(place, at)| Entry {
                place,
                place_at: from_start(at),
                time_at: time.map(from_start),
            }));
        }
    }
    Ok(None)
}
/// The file with another last place, saved at `now` (seconds). Everything else
/// stays, byte for byte: the furthest place, reading times.
fn with_place(bytes: &[u8], raw: &str, now: u64) -> Result<Vec<u8>> {
    let entry = last_entry(bytes)?.context("no last place")?;
    let time_at = entry.time_at.context("no time of the last place")?;
    let length = u16::try_from(raw.len())?.to_be_bytes();
    let time = i64::try_from(now.saturating_mul(1000))?.to_be_bytes();
    let out = [
        &bytes[..entry.place_at.start],
        &[3, 0],
        &length,
        raw.as_bytes(),
        &bytes[entry.place_at.end..time_at.start],
        &[2],
        &time,
        &bytes[time_at.end..],
    ]
    .concat();
    ensure!(last_place(&out)?.as_deref() == Some(raw), "the changed file doesn't read");
    Ok(out)
}
struct Values<'a> {
    rest: &'a [u8],
}
enum Value {
    Other,
    Long,
    Text(String),
    /// With the first text in it and the first long number after that. Their
    /// ranges count back from the file's end.
    Object {
        name: String,
        text: Option<(String, Range<usize>)>,
        time: Option<Range<usize>>,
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
        let tag = self.take(1)?[0];
        let size = match tag {
            0 | 7 => 1,
            5 | 9 => 2,
            1 | 6 => 4,
            2 | 4 => 8,
            3 => return Ok(Value::Text(self.text()?)),
            0xFE => {
                let (name, mut first, mut time) = (self.text()?, None, None);
                loop {
                    let start = self.rest.len();
                    match self.value(depth + 1)? {
                        Value::End => return Ok(Value::Object { name, text: first, time }),
                        Value::Text(text) if first.is_none() => first = Some((text, start..self.rest.len())),
                        Value::Long if first.is_some() && time.is_none() => time = Some(start..self.rest.len()),
                        Value::Text(_) | Value::Long | Value::Other | Value::Object { .. } => {}
                    }
                }
            }
            0xFF => return Ok(Value::End),
            other => bail!("unknown kind of value {other}"),
        };
        self.take(size)?;
        Ok(if tag == 2 { Value::Long } else { Value::Other })
    }
}

#[cfg(test)]
pub mod tests;
