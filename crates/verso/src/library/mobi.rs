//! MOBI books (`.mobi`, `.prc`, `.azw3`): the older Mobipocket format, a Palm database
//! whose record 0 holds the headers, followed by records of compressed HTML
//! and one record per picture. Never invokes crengine.
//!
//! Metadata comes from the EXTH block in record 0 (title, authors, synopsis,
//! subjects, identifiers, language, cover), falling back to the MOBI header's
//! own title and locale. The length and the language sample decompress the
//! text (PalmDOC, or stored).
//!
//! [`Mobi::check`] runs before crengine opens a book. crengine trusts most of the
//! header, and shows a file it can't read as plain text: pages of garbage. So
//! the kinds it can't open get a message, and a file whose header doesn't add
//! up never reaches it:
//! - DRM: refused, like a protected EPUB. Nothing here reads its text.
//! - HUFF/CDIC compression in the older format, which crengine has no decoder for.
//!
//! [`open`] sorts out which way a book goes. KF8 (an AZW3, whatever its name)
//! is translated for crengine, like a KFX: see [`kf8`]. A file holding both
//! the old format and KF8 opens as the old one, which comes first, unless
//! that one is refused for its compression.
//!
//! A book that is only pictures (manga, comics) goes another way: [`album`]
//! lists its pages, and it opens like a CBZ, whichever of these kinds it is.
mod album;
mod huff;
mod index;
mod kf8;
mod place;

use super::package::Translated;
use super::{Creator, Metadata, PageProgression, epub, language, squash};
pub use album::{Album, album};
use anyhow::{Context, Result, bail, ensure};
use encoding_rs::Encoding;
#[cfg(test)]
pub use place::picture_places;
pub use place::{place, raw};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

// The reader shows these in a toast, which cuts off after about 50 characters.
pub const HUFF_MESSAGE: &str = "Can't open HUFF/CDIC MOBI. Convert it to EPUB.";
pub const KIND_MESSAGE: &str = "This file isn't a MOBI book that can be opened.";
pub const DAMAGED_MESSAGE: &str = "This MOBI book is damaged or incomplete.";
pub const LARGE_MESSAGE: &str = "This book has too much text to open.";

/// The Palm database type and creator of a MOBI book, and where they are.
pub const MAGIC: (usize, &[u8; 8]) = (60, b"BOOKMOBI");
/// The Palm database header, and each entry of the record table after it.
const PDB_HEADER: usize = 78;
const PDB_ENTRY: usize = 8;
/// The part of record 0 crengine always reads.
const HEADER_MIN: usize = 180;
/// The most read of record 0, and of one compressed text record (4 KB of
/// text and what trails it).
const HEAD_LIMIT: u64 = 1024 * 1024;
const TEXT_RECORD_LIMIT: u64 = 256 * 1024;
/// The most text one record may decompress to: PalmDOC gives at most 10
/// bytes for 2, and writers use 4 KB.
const UNPACKED_LIMIT: usize = 1024 * 1024;
/// Raw HTML read for a language sample, which needs far less text.
const SAMPLE_HTML: usize = 64 * 1024;
const CREATOR_LIMIT: usize = 100;

const STORED: u16 = 1;
const PALMDOC: u16 = 2;
const HUFF_CDIC: u16 = 17480;
const UTF8: u32 = 65001;
/// The file version of KF8, AZW3's format.
const KF8: u32 = 8;
const NO_RECORD: u32 = u32::MAX;

/// Record 0's EXTH types.
mod exth {
    pub const AUTHOR: u32 = 100;
    pub const DESCRIPTION: u32 = 103;
    pub const ISBN: u32 = 104;
    pub const SUBJECT: u32 = 105;
    pub const ASIN: u32 = 113;
    /// Pictures, counted from the first one.
    pub const COVER: u32 = 201;
    pub const THUMBNAIL: u32 = 202;
    /// The record where a file's KF8 part starts, after the older format's.
    pub const KF8_START: u32 = 121;
    pub const TITLE: u32 = 503;
    pub const LANGUAGE: u32 = 524;
    /// `horizontal-lr`, `horizontal-rl`, `vertical-rl`.
    pub const WRITING_MODE: u32 = 525;
    /// `ltr`, `rtl` or `default`.
    pub const DIRECTION: u32 = 527;
}

/// An open MOBI file: its record table and record 0.
struct Mobi {
    file: File,
    /// Each record's offset, then the file's length.
    offsets: Vec<u64>,
    head: Vec<u8>,
    /// The record `head` is, from which it counts the others: 0, or where the
    /// KF8 part of a file holding both formats starts.
    base: usize,
    huff: Option<huff::Huff>,
}

fn be16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}
fn be32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

impl Mobi {
    fn open(path: &Path) -> Result<Self> {
        let mut file = File::open(path)?;
        let size = file.metadata()?.len();
        let mut header = [0; PDB_HEADER];
        file.read_exact(&mut header).context(DAMAGED_MESSAGE)?;
        ensure!(header[MAGIC.0..].starts_with(MAGIC.1), KIND_MESSAGE);
        let count = usize::from(u16::from_be_bytes([header[76], header[77]]));
        let mut table = vec![0; count * PDB_ENTRY];
        file.read_exact(&mut table).context(DAMAGED_MESSAGE)?;
        let mut offsets: Vec<_> =
            table.as_chunks::<PDB_ENTRY>().0.iter().filter_map(|e| be32(e, 0)).map(u64::from).collect();
        offsets.push(size);
        // The offset of a record past the end: a download cut short.
        ensure!(count >= 2 && offsets.is_sorted() && offsets[count - 1] < size, DAMAGED_MESSAGE);
        let mut mobi = Self { file, offsets, head: Vec::new(), base: 0, huff: None };
        mobi.head = mobi.record(0, HEAD_LIMIT)?;
        ensure!(is_head(&mobi.head), KIND_MESSAGE);
        Ok(mobi)
    }

    /// The number of records, from the head on.
    fn count(&self) -> usize {
        self.offsets.len() - 1 - self.base
    }
    fn record(&mut self, index: usize, limit: u64) -> Result<Vec<u8>> {
        self.stored(self.base.saturating_add(index), limit)
    }
    /// A record by its place in the file.
    fn stored(&mut self, index: usize, limit: u64) -> Result<Vec<u8>> {
        ensure!(index < self.offsets.len() - 1, DAMAGED_MESSAGE);
        let (start, end) = (self.offsets[index], self.offsets[index + 1]);
        ensure!(end - start <= limit, DAMAGED_MESSAGE);
        let mut out = vec![0; (end - start) as usize];
        self.file.seek(SeekFrom::Start(start))?;
        self.file.read_exact(&mut out)?;
        Ok(out)
    }

    fn u16(&self, at: usize) -> u16 {
        be16(&self.head, at).unwrap_or(0)
    }
    fn u32(&self, at: usize) -> u32 {
        be32(&self.head, at).unwrap_or(0)
    }
    fn compression(&self) -> u16 {
        self.u16(0)
    }
    /// The HTML's length once decompressed.
    fn text_length(&self) -> usize {
        self.u32(4) as usize
    }
    /// The text is in records 1 to this one.
    fn text_records(&self) -> usize {
        usize::from(self.u16(8))
    }
    fn encrypted(&self) -> bool {
        self.u16(12) != 0
    }
    fn version(&self) -> u32 {
        self.u32(36)
    }
    /// The MOBI header's length, from offset 16.
    fn header_length(&self) -> usize {
        self.u32(20) as usize
    }
    fn codepage(&self) -> u32 {
        self.u32(28)
    }
    /// The record a field of the header names, if the header has that field.
    fn named_record(&self, at: usize) -> Option<usize> {
        let record = self.u32(at);
        (at + 4 <= 16usize.saturating_add(self.header_length()) && record != 0 && record != NO_RECORD)
            .then_some(record as usize)
    }
    /// The first picture's record.
    fn first_image(&self) -> Option<usize> {
        self.named_record(108).filter(|&i| i < self.count())
    }

    /// The EXTH entries (type, data); an error when they run past record 0.
    fn exth(&self) -> Result<Vec<(u32, &[u8])>> {
        let start = 16usize.saturating_add(self.header_length());
        // crengine looks for the entries there, wherever in the file that is.
        ensure!(start <= self.head.len(), DAMAGED_MESSAGE);
        if self.u32(128) & 0x40 == 0 {
            return Ok(Vec::new());
        }
        if self.head.get(start..start + 4).context(DAMAGED_MESSAGE)? != b"EXTH" {
            return Ok(Vec::new());
        }
        let count = be32(&self.head, start + 8).context(DAMAGED_MESSAGE)?;
        let mut at = start + 12;
        let mut entries = Vec::new();
        for _ in 0..count {
            let (Some(kind), Some(length)) = (be32(&self.head, at), be32(&self.head, at + 4)) else {
                bail!(DAMAGED_MESSAGE)
            };
            // An entry's length counts its own 8 bytes.
            let end = at.saturating_add((length as usize).max(8));
            entries.push((kind, self.head.get(at + 8..end).context(DAMAGED_MESSAGE)?));
            at = end;
        }
        Ok(entries)
    }

    /// The EXTH block's title, or the header's own.
    fn title(&self) -> Result<String> {
        let titles = self.exth()?.into_iter().filter(|(kind, _)| *kind == exth::TITLE);
        if let Some(title) = titles.map(|(_, data)| self.field(data)).find(|t| !t.is_empty()) {
            return Ok(title);
        }
        let (at, length) = (self.u32(84) as usize, self.u32(88) as usize);
        Ok(self.head.get(at..at.saturating_add(length)).map(|b| self.field(b)).unwrap_or_default())
    }

    /// Goes on with the KF8 part of a file holding both formats, if it has one.
    fn enter_kf8(&mut self) -> Result<bool> {
        let Some(start) = self.own_direction()?.1.map(|start| start as usize) else { return Ok(false) };
        // Some old files have a number there that means nothing.
        if start < 2 || start >= self.count() || !self.record(start - 1, HEAD_LIMIT)?.starts_with(b"BOUNDARY") {
            return Ok(false);
        }
        let head = self.record(start, HEAD_LIMIT)?;
        if !is_head(&head) || be32(&head, 36) != Some(KF8) {
            return Ok(false);
        }
        (self.head, self.base, self.huff) = (head, start, None);
        Ok(true)
    }

    /// Why this book can't be opened, if it can't. From here on it is the
    /// format it opens as: a file holding both may become the KF8.
    fn check(&mut self) -> Result<()> {
        ensure!(!self.encrypted(), epub::DRM_MESSAGE);
        if self.version() != KF8 && self.compression() == HUFF_CDIC {
            ensure!(self.enter_kf8()?, HUFF_MESSAGE);
            ensure!(!self.encrypted(), epub::DRM_MESSAGE);
        }
        // Books, news and plain documents, as crengine takes them.
        ensure!(matches!(self.u32(24), 2 | 3 | 257..=259 | 517 | 518), KIND_MESSAGE);
        ensure!(matches!(self.compression(), STORED | PALMDOC | HUFF_CDIC), DAMAGED_MESSAGE);
        ensure!((1..self.count()).contains(&self.text_records()), DAMAGED_MESSAGE);
        // crengine allocates what these say and walks the entries.
        ensure!(self.u32(88) as usize <= self.head.len(), DAMAGED_MESSAGE);
        self.exth()?;
        let first = self.text_record(1)?;
        ensure!(self.text_length() > 0 && looks_like_text(&first), DAMAGED_MESSAGE);
        Ok(())
    }

    /// The decompressed text of record `index`, with the codepage's bytes.
    fn text_record(&mut self, index: usize) -> Result<Vec<u8>> {
        let mut raw = self.record(index, TEXT_RECORD_LIMIT)?;
        // Which kinds of extra bytes trail each record.
        let flags = if self.header_length() >= 0xE4 { self.u16(242) } else { 0 };
        raw.truncate(text_end(&raw, flags));
        match self.compression() {
            PALMDOC => Ok(unpack(&raw)),
            HUFF_CDIC => {
                if self.huff.is_none() {
                    self.huff = Some(huff::Huff::read(self)?);
                }
                self.huff.as_mut().context(DAMAGED_MESSAGE)?.unpack(&raw, UNPACKED_LIMIT)
            }
            _ => Ok(raw),
        }
    }

    /// Passes each text record from `first` on to `visit`, as UTF-8 (one
    /// character may be split between two), until it returns false or the HTML
    /// ends: KF8 has styles after it.
    fn text(&mut self, first: usize, mut visit: impl FnMut(&[u8]) -> bool) -> Result<()> {
        let encoding = encoding(self.codepage());
        let end = kf8::parts(self).first().map_or(usize::MAX, |part| part.end);
        // Every record but the last unpacks to as much.
        let mut at = (first - 1) * usize::from(self.u16(10));
        for index in first..=self.text_records() {
            if at >= end {
                break;
            }
            let mut bytes = self.text_record(index)?;
            bytes.truncate(end.saturating_sub(at));
            at += bytes.len();
            if bytes.is_empty() {
                continue;
            }
            let more = match encoding {
                None => visit(&bytes),
                Some(encoding) => visit(encoding.decode_without_bom_handling(&bytes).0.as_bytes()),
            };
            if !more {
                break;
            }
        }
        Ok(())
    }

    fn decode(&self, bytes: &[u8]) -> String {
        let text = match encoding(self.codepage()) {
            Some(encoding) if std::str::from_utf8(bytes).is_err() => encoding.decode_without_bom_handling(bytes).0,
            _ => String::from_utf8_lossy(bytes),
        };
        text.replace('\0', "")
    }
    /// A one-line field; some writers escape it as HTML.
    fn field(&self, bytes: &[u8]) -> String {
        let text = self.decode(bytes);
        squash(&quick_xml::escape::unescape(&text).unwrap_or((&text).into()))
    }

    /// Which way the pages turn, if the book says: its page direction, else
    /// its writing mode. Either half of a file holding both formats may.
    fn direction(&mut self) -> Result<Option<PageProgression>> {
        let (direction, kf8) = self.own_direction()?;
        let Some(start) = kf8.filter(|_| direction.is_none()) else { return Ok(direction) };
        // A head that isn't one says nothing.
        let Ok(head) = self.record(start as usize, HEAD_LIMIT) else { return Ok(None) };
        if !is_head(&head) {
            return Ok(None);
        }
        let own = std::mem::replace(&mut self.head, head);
        let found = self.own_direction();
        self.head = own;
        Ok(found.map_or(None, |(direction, _)| direction))
    }
    /// This head's direction, and where it says the KF8 part starts.
    fn own_direction(&self) -> Result<(Option<PageProgression>, Option<u32>)> {
        let entries = self.exth()?;
        let text = |kind| {
            let data = entries.iter().find(|(k, _)| *k == kind).map_or(&[][..], |(_, data)| data);
            self.field(data).to_ascii_lowercase()
        };
        let direction = match text(exth::DIRECTION).as_str() {
            "rtl" => Some(PageProgression::Rtl),
            "ltr" => Some(PageProgression::Ltr),
            // Converters write `horizontal-lr` whether anyone chose it or not.
            _ => text(exth::WRITING_MODE).ends_with("-rl").then_some(PageProgression::Rtl),
        };
        let kf8 = entries.iter().find(|(k, _)| *k == exth::KF8_START).and_then(|(_, data)| be32(data, 0));
        Ok((direction, kf8.filter(|&start| start != NO_RECORD)))
    }

    /// The cover's record: the picture EXTH names, else its thumbnail.
    fn cover_record(&mut self, entries: &[(u32, Vec<u8>)]) -> Option<usize> {
        let first = self.first_image()?;
        [exth::COVER, exth::THUMBNAIL].into_iter().find_map(|kind| {
            let offset = entries.iter().find(|(k, _)| *k == kind).and_then(|(_, data)| be32(data, 0))?;
            let index = first.checked_add(offset as usize).filter(|&i| i < self.count())?;
            self.holds_picture(index).then_some(index)
        })
    }
    fn holds_picture(&mut self, index: usize) -> bool {
        let mut magic = [0; 4];
        index < self.count()
            && self.file.seek(SeekFrom::Start(self.offsets[index])).is_ok()
            && self.file.read_exact(&mut magic).is_ok()
            && is_picture(&magic)
    }
}

fn is_head(record: &[u8]) -> bool {
    record.len() >= HEADER_MIN && record[16..].starts_with(b"MOBI")
}

fn is_picture(bytes: &[u8]) -> bool {
    [&b"\xFF\xD8\xFF"[..], b"\x89PNG", b"GIF8"].iter().any(|magic| bytes.starts_with(magic))
}

/// The single-byte encoding of a Windows codepage; `None` for UTF-8.
/// Mobipocket's default is windows-1252.
fn encoding(codepage: u32) -> Option<&'static Encoding> {
    if codepage == UTF8 {
        return None;
    }
    Some(Encoding::for_label(format!("windows-{codepage}").as_bytes()).unwrap_or(encoding_rs::WINDOWS_1252))
}

/// Where a text record's own bytes end. Each flag above bit 0 is an entry at
/// the end whose size (its own bytes included) is written backwards, 7 bits a
/// byte; bit 0 is the rest of a character cut by the record's end, its length
/// in the last byte.
fn text_end(record: &[u8], flags: u16) -> usize {
    let mut end = record.len();
    for _ in 0..(flags >> 1).count_ones() {
        let mut size = 0usize;
        for (i, &b) in record[..end].iter().rev().take(4).enumerate() {
            size |= usize::from(b & 0x7F) << (7 * i);
            if b & 0x80 != 0 {
                break;
            }
        }
        end = end.saturating_sub(size);
    }
    if flags & 1 != 0
        && let Some(&last) = record[..end].last()
    {
        end = end.saturating_sub(usize::from(last & 3) + 1);
    }
    end
}

/// PalmDOC's LZ77: literals, runs of 1 to 8 raw bytes, a space with a letter,
/// and copies of 3 to 10 bytes from up to 2047 back. A copy from before the
/// start becomes `?`, as in crengine.
fn unpack(packed: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(packed.len() * 2);
    let mut bytes = packed.iter().copied();
    while let Some(b) = bytes.next() {
        match b {
            1..=8 => out.extend(bytes.by_ref().take(b.into())),
            0 | 9..=0x7F => out.push(b),
            0xC0.. => out.extend([b' ', b & 0x7F]),
            0x80..=0xBF => {
                let Some(low) = bytes.next() else { break };
                let pair = u16::from_be_bytes([b & 0x3F, low]);
                let distance = usize::from(pair >> 3);
                for _ in 0..(pair & 7) + 3 {
                    let copied = out.len().checked_sub(distance).and_then(|at| out.get(at)).copied();
                    out.push(copied.unwrap_or(b'?'));
                }
            }
        }
        if out.len() > UNPACKED_LIMIT {
            break;
        }
    }
    out
}

/// Whether decompressed bytes are plausibly HTML or text: not empty and with
/// next to no control characters, which scrambled bytes are full of.
fn looks_like_text(bytes: &[u8]) -> bool {
    let control = bytes.iter().filter(|b| b.is_ascii_control() && !matches!(b, b'\t' | b'\n' | b'\r' | 0x0C)).count();
    !bytes.is_empty() && control * 50 <= bytes.len()
}

/// The language of a Windows locale (its low 10 bits), for books without an
/// EXTH language.
fn locale_language(locale: u32) -> &'static str {
    const LANGUAGES: [(u32, &str); 40] = [
        (1, "ar"),
        (2, "bg"),
        (3, "ca"),
        (4, "zh"),
        (5, "cs"),
        (6, "da"),
        (7, "de"),
        (8, "el"),
        (9, "en"),
        (10, "es"),
        (11, "fi"),
        (12, "fr"),
        (13, "he"),
        (14, "hu"),
        (15, "is"),
        (16, "it"),
        (17, "ja"),
        (18, "ko"),
        (19, "nl"),
        (20, "no"),
        (21, "pl"),
        (22, "pt"),
        (24, "ro"),
        (25, "ru"),
        (27, "sk"),
        (28, "sq"),
        (29, "sv"),
        (30, "th"),
        (31, "tr"),
        (33, "id"),
        (34, "uk"),
        (35, "be"),
        (36, "sl"),
        (37, "et"),
        (38, "lv"),
        (39, "lt"),
        (41, "fa"),
        (42, "vi"),
        (45, "eu"),
        (57, "hi"),
    ];
    LANGUAGES.iter().find(|(id, _)| *id == locale & 0x3FF).map_or("", |(_, code)| code)
}

/// A book on its way to crengine.
pub enum Opened {
    /// crengine reads the file itself. The title is for show: crengine reads
    /// it as UTF-8, with entities left in.
    Old {
        title: String,
    },
    Kf8(Box<kf8::Opened>),
}

/// Refuses, with a message for the reader, a book that can't be opened.
pub fn open(path: &Path) -> Result<Opened> {
    let mut mobi = Mobi::open(path)?;
    mobi.check()?;
    if mobi.version() == KF8 {
        return Ok(Opened::Kf8(Box::new(kf8::Opened::new(path)?)));
    }
    Ok(Opened::Old { title: mobi.title()? })
}

/// Reads the book's metadata without filling an empty title from the file
/// name (an upload's `.part` file has the wrong one). Kinds [`open`] refuses
/// still list with what their header says; a damaged file fails.
pub fn read_metadata(path: &Path) -> Result<Metadata> {
    let mut mobi = Mobi::open(path)?;
    let mut m = said(&mut mobi)?;
    match mobi.check() {
        Ok(()) => {
            let (mut counter, mut read) = (epub::TextCounter::default(), 0);
            mobi.text(1, |html| {
                html.iter().for_each(|&b| counter.feed(b));
                read += html.len() as u64;
                read < epub::LENGTH_LIMIT
            })?;
            m.length = counter.finish().min(u32::MAX.into()) as u32;
        }
        Err(e) if e.to_string() == DAMAGED_MESSAGE => return Err(e),
        // Listed, with the reason shown when it's opened.
        Err(_) => {}
    }
    Ok(m)
}

/// What the header says about the book.
fn said(mobi: &mut Mobi) -> Result<Metadata> {
    let entries: Vec<(u32, Vec<u8>)> = mobi.exth()?.into_iter().map(|(k, data)| (k, data.to_vec())).collect();
    let fields = |kind| entries.iter().filter(move |(k, _)| *k == kind).map(|(_, data)| data.as_slice());
    let first = |kind| fields(kind).map(|data| mobi.field(data)).find(|s| !s.is_empty()).unwrap_or_default();

    let mut m = Metadata { version: Metadata::VERSION, title: mobi.title()?, ..Metadata::default() };
    m.creators = fields(exth::AUTHOR)
        .map(|data| Creator { name: mobi.field(data), sort: String::new() })
        .filter(|c| !c.name.is_empty())
        .take(CREATOR_LIMIT)
        .collect();
    m.authors = m.creators.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");
    m.language = first(exth::LANGUAGE);
    if m.language.is_empty() {
        m.language = locale_language(mobi.u32(92)).to_owned();
    }
    m.identifier = [exth::ISBN, exth::ASIN].into_iter().map(first).find(|s| !s.is_empty()).unwrap_or_default();
    for subject in fields(exth::SUBJECT) {
        super::push_subject(&mut m.subjects, &mobi.field(subject));
    }
    m.synopsis = Some(fields(exth::DESCRIPTION).any(|data| epub::has_text(&mobi.decode(data))));
    m.drm_protected = mobi.encrypted();
    m.cover = mobi.cover_record(&entries).map(|index| index.to_string());
    m.page_progression = mobi.direction()?;
    Ok(m)
}

/// [`read_metadata`] with an empty title filled from the file name.
pub fn read(path: &Path) -> Result<Metadata> {
    let mut metadata = read_metadata(path)?;
    fill_title(&mut metadata, path);
    Ok(metadata)
}
fn fill_title(metadata: &mut Metadata, path: &Path) {
    if metadata.title.is_empty() {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        metadata.title = super::format::split_name(&name).0.to_owned();
    }
}

/// The description as written, usually HTML; `None` when it has no text.
pub fn synopsis(path: &Path) -> Result<Option<String>> {
    let mobi = Mobi::open(path)?;
    let texts = mobi.exth()?.into_iter().filter(|(kind, _)| *kind == exth::DESCRIPTION);
    Ok(texts.map(|(_, data)| mobi.decode(data)).find(|s| epub::has_text(s)).map(|s| s.trim().to_owned()))
}

/// Text from the middle of the book (all of a short one), for language
/// detection.
pub fn sample(path: &Path) -> Result<String> {
    let mut mobi = Mobi::open(path)?;
    mobi.check()?;
    let middle = mobi.text_records() / 2 + 1;
    let mut text = String::new();
    for first in [middle, 1] {
        let mut html = Vec::new();
        mobi.text(first, |bytes| {
            html.extend_from_slice(bytes);
            html.len() < SAMPLE_HTML
        })?;
        // A record starts anywhere, also inside a tag.
        let start = if first == 1 { 0 } else { html.iter().position(|&b| b == b'<').unwrap_or(0) };
        text = language::html_sample(&html[start..]);
        if text.len() >= language::SAMPLE_LIMIT || first == 1 {
            break;
        }
    }
    Ok(text)
}

/// The picture in record `name` (`Metadata::cover`), refusing one over
/// `limit` bytes.
pub fn cover(path: &Path, name: &str, limit: u64) -> Result<Vec<u8>> {
    let index = name.parse().context("cover record")?;
    let mut mobi = Mobi::open(path)?;
    let data = mobi.record(index, limit)?;
    ensure!(is_picture(&data), "cover image not found");
    Ok(data)
}

#[cfg(test)]
mod tests;
