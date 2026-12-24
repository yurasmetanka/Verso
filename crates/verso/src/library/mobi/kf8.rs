//! KF8, the format of AZW3 books: a book's XHTML and CSS, close to an EPUB's,
//! in a MOBI's records. crengine can't read it, so it's translated when it's
//! opened, like a KFX: to an EPUB in memory ([`crate::library::package`]).
//!
//! The text records unpack to one run of bytes, cut into parts (`FDST`). The
//! first part is all the HTML; the others are style sheets and SVG drawings.
//! In the HTML, each file is stored as its skeleton followed by the fragments
//! that go inside it. [`Text::read`] puts them back together.
//!
//! **Positions.** The book's own links and contents count bytes in the HTML
//! put together, all files in a row ([`Text::html`]). A file takes the same
//! bytes there as it does stored, so `Text::files` gives the chapter of a
//! position in either; only inside a file can the two differ, by the part of
//! the skeleton that follows the fragments (usually `</body></html>`).
//! Chapter `c{n}` is `files[n]`, crengine's `DocFragment[n + 1]`. [`markup`]
//! changes tags only, never text (a drawing put in a page adds blanks), so the
//! letters before a position in its file are the letters before it in the chapter.
//!
//! - `markup`: the links, pictures and tags of a file as crengine reads them.
mod markup;

use super::index::{Entry, Index};
use super::{DAMAGED_MESSAGE, KF8, KIND_MESSAGE, LARGE_MESSAGE, Mobi, be32, encoding, fill_title, is_picture, said};
use crate::library::Metadata;
use crate::library::package::{Data, Identity, Package, TocEntry, Translated, Translation};
use anyhow::{Context, Result, ensure};
use markup::Markup;
use std::io::Read;
use std::ops::Range;
use std::os::unix::fs::FileExt;
use std::path::Path;

/// Part of the saved layout's name. Raise it when the translation changes, so
/// books are translated again.
const TRANSLATION: &[u8] = b"verso-kf8-1";
/// The most text in one book. War and Peace has 4.5 MB.
const TEXT_LIMIT: usize = 32 * 1024 * 1024;
/// The most read of the list of parts.
const PARTS_LIMIT: u64 = 1024 * 1024;
/// The most one font, and all of a book's, may unpack to.
const FONT_LIMIT: u64 = 16 * 1024 * 1024;
const FONTS_LIMIT: u64 = 32 * 1024 * 1024;
/// Putting files together moves text aside; far more of that than there is
/// text means the places make no sense.
const MOVE_LIMIT: usize = 64;
/// How far back to look for a tag that a fragment's place is inside.
const TAG_LIMIT: usize = 4096;
/// How deep the contents list may nest.
const LEVELS: usize = 12;

/// What the numbers of an index entry are, by tag. A skeleton: how many
/// fragments it has, its place and length. A fragment: its place and length.
const FRAGMENTS: u8 = 1;
const SPAN: u8 = 6;
/// A contents entry: its place in bytes, its title's, its fragment with an
/// offset, and the entry it's under.
const PLACE: u8 = 1;
const TITLE: u8 = 3;
const FRAGMENT: u8 = 6;
const PARENT: u8 = 21;

/// The parts of a KF8's text (`FDST`), one after another: the first is the
/// HTML. Empty for the older format.
pub fn parts(mobi: &mut Mobi) -> Vec<Range<usize>> {
    let Some(record) = mobi.named_record(192).filter(|_| mobi.version() == KF8) else { return Vec::new() };
    let data = mobi.record(record, PARTS_LIMIT).unwrap_or_default();
    if !data.starts_with(b"FDST") {
        return Vec::new();
    }
    let pairs = data.get(12..).unwrap_or_default().as_chunks::<8>().0;
    let parts = pairs.iter().filter_map(|pair| Some(be32(pair, 0)? as usize..be32(pair, 4)? as usize));
    // Parts that overlap would copy the text once each.
    let mut free = 0;
    parts.take_while(|part| part.start >= std::mem::replace(&mut free, part.end) && part.end >= part.start).collect()
}

/// A book on its way to crengine.
pub struct Opened {
    mobi: Mobi,
    metadata: Metadata,
}

impl Translated for Opened {
    fn new(path: &Path) -> Result<Self> {
        let mut mobi = Mobi::open(path)?;
        let mut metadata = said(&mut mobi)?;
        fill_title(&mut metadata, path);
        mobi.check()?;
        ensure!(mobi.version() == KF8, KIND_MESSAGE);
        Ok(Self { mobi, metadata })
    }

    /// Everything but the pictures counts: reading those on every open would
    /// be slow, and their places are in the file's table.
    fn identity(&self) -> Result<Identity> {
        let Mobi { file, offsets, .. } = &self.mobi;
        let mut crc = flate2::Crc::new();
        crc.update(TRANSLATION);
        let mut buffer = vec![0; 256 * 1024];
        let mut add = |range: Range<u64>| -> Result<()> {
            for at in range.clone().step_by(buffer.len()) {
                let piece = &mut buffer[..(256 * 1024).min(range.end - at) as usize];
                file.read_exact_at(piece, at)?;
                crc.update(piece);
            }
            Ok(())
        };
        // What isn't a picture is read in runs of records.
        let mut start = 0;
        for record in resources(&self.mobi)?.into_iter().flatten() {
            if magic(&self.mobi, record).is_some_and(|magic| is_picture(&magic)) {
                add(start..offsets[record])?;
                start = offsets[record + 1];
            }
        }
        let size = offsets[offsets.len() - 1];
        add(start..size)?;
        Ok(Identity { size, crc: crc.sum() })
    }

    fn saved(mut self) -> Result<Package> {
        let parts = parts(&mut self.mobi);
        let from = parts.first().map_or(0, |html| html.end);
        let (start, text) = unpack(&mut self.mobi, from)?;
        let others = parts.iter().skip(1).map(|part| cut(&text, start, part)).collect();
        self.package(None, others)
    }

    fn translate(mut self) -> Result<Package> {
        let (translation, others) = translate(&mut self.mobi)?;
        self.package(Some(translation), others)
    }
}

impl Opened {
    /// The EPUB. Its style sheets are files of their own, which crengine reads
    /// again for every new layout, so a saved book has them too.
    fn package(self, translation: Option<Translation>, others: Vec<Vec<u8>>) -> Result<Package> {
        let Self { mut mobi, metadata } = self;
        let mut files: Vec<_> = others
            .iter()
            .zip(1..)
            .map(|(part, number)| (markup::part_file(number), Data::Memory(markup::styles(part))))
            .collect();
        let (mut fonts, mut starts) = (0, Vec::new());
        for (record, number) in resources(&mobi)?.into_iter().flatten().zip(1..) {
            let (start, end) = (mobi.offsets[record], mobi.offsets[record + 1]);
            let Some(magic) = magic(&mobi, record) else { continue };
            let data = if is_picture(&magic) {
                starts.push(start);
                Data::Stored(starts.len() - 1, end - start)
            } else if &magic == b"FONT" && fonts < FONTS_LIMIT {
                let Some(font) = font(&mut mobi, record) else {
                    log::info!("a font in the book doesn't unpack");
                    continue;
                };
                fonts += font.len() as u64;
                Data::Memory(font)
            } else {
                continue;
            };
            files.push((markup::resource_file(number), data));
        }
        let source = move |number: usize, at: u64, out: &mut [u8]| mobi.file.read_exact_at(out, starts[number] + at);
        Package::new(&metadata, translation, files, Box::new(source)).context(DAMAGED_MESSAGE)
    }
}

/// The records of pictures, fonts and what lies between them, which the book
/// numbers from 1. In a file holding both formats the older part's come first,
/// up to the record before the KF8's head.
fn resources(mobi: &Mobi) -> Result<Vec<Range<usize>>> {
    let count = mobi.offsets.len() - 1;
    let mut out = Vec::new();
    if mobi.base > 0 {
        let mut first = [0; 4];
        mobi.file.read_exact_at(&mut first, mobi.offsets[0] + 108)?;
        let (first, end) = (u32::from_be_bytes(first) as usize, mobi.base - 1);
        if (1..end).contains(&first) {
            out.push(first..end);
        }
    }
    out.extend(mobi.first_image().map(|first| mobi.base + first..count));
    Ok(out)
}

/// The first bytes of a record, which say what it is.
fn magic(mobi: &Mobi, record: usize) -> Option<[u8; 4]> {
    let mut magic = [0; 4];
    let start = mobi.offsets[record];
    (mobi.offsets[record + 1] - start >= 4 && mobi.file.read_exact_at(&mut magic, start).is_ok()).then_some(magic)
}

/// The font in a `FONT` record: compressed, its start mixed with a key that
/// is kept beside it. `None` for a damaged or oversized one.
fn font(mobi: &mut Mobi, record: usize) -> Option<Vec<u8>> {
    const COMPRESSED: u32 = 1;
    const MIXED: u32 = 2;
    const MIXED_LENGTH: usize = 1040;
    let data = mobi.stored(record, FONT_LIMIT).ok()?;
    let word = |at| be32(&data, at);
    let (flags, start) = (word(8)?, word(12)? as usize);
    let mut font = data.get(start..)?.to_vec();
    if flags & MIXED != 0 {
        let (length, at) = (word(16)? as usize, word(20)? as usize);
        let key = data.get(at..at.checked_add(length)?)?;
        font.iter_mut().take(MIXED_LENGTH).zip(key.iter().cycle()).for_each(|(b, k)| *b ^= k);
    }
    if flags & COMPRESSED == 0 {
        return Some(font);
    }
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(&font[..]).take(FONT_LIMIT + 1).read_to_end(&mut out).ok()?;
    (out.len() as u64 <= FONT_LIMIT).then_some(out)
}

/// The text from byte `from` on, or from a little before it: the byte it
/// starts at, and the rest of the text.
fn unpack(mobi: &mut Mobi, from: usize) -> Result<(usize, Vec<u8>)> {
    let size = usize::from(mobi.u16(10));
    let skipped = from.checked_div(size).unwrap_or(0).min(mobi.text_records());
    let mut text = Vec::new();
    for index in skipped + 1..=mobi.text_records() {
        text.extend_from_slice(&mobi.text_record(index)?);
        ensure!(text.len() <= TEXT_LIMIT, LARGE_MESSAGE);
    }
    // Records unpack to the same size each, as a rule.
    if skipped > 0 && skipped * size + text.len() != mobi.text_length() {
        return unpack(mobi, 0);
    }
    Ok((skipped * size, text))
}
/// A part of `text`, which starts at byte `start`; what's missing is left out.
fn cut(text: &[u8], start: usize, part: &Range<usize>) -> Vec<u8> {
    let at = |place: usize| place.saturating_sub(start).min(text.len());
    text[at(part.start)..at(part.end).max(at(part.start))].to_vec()
}

/// The book's HTML put together.
struct Text {
    html: Vec<u8>,
    /// Where each file is in `html`, in reading order.
    files: Vec<Range<usize>>,
    /// Where each fragment is in `html`.
    fragments: Vec<usize>,
    /// The parts after the first.
    others: Vec<Vec<u8>>,
    placed: Vec<Placed>,
}
/// A fragment's first byte as stored, where it is in the finished text, and
/// its length.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placed {
    stored: usize,
    place: usize,
    length: usize,
}

/// The HTML put together, which Amazon's reader counts its places in.
pub fn html(mobi: &mut Mobi) -> Result<Vec<u8>> {
    Ok(Text::read(mobi)?.html)
}
/// Where Amazon's reader says the pages of a picture book start, for the
/// stored places of their pictures: at the first byte of the fragment.
pub fn page_places(mobi: &mut Mobi, pictures: &[usize]) -> Result<Vec<usize>> {
    let placed = Text::read(mobi)?.placed;
    let mut last = None;
    Ok(pictures
        .iter()
        .map(|&picture| {
            let index = placed.partition_point(|fragment| fragment.stored <= picture).checked_sub(1);
            let Some(fragment) = index.map(|index| placed[index]).filter(|f| picture - f.stored < f.length) else {
                return picture;
            };
            // A second picture in it is a page further on.
            let again = std::mem::replace(&mut last, index) == index;
            if again { fragment.place + (picture - fragment.stored) } else { fragment.place }
        })
        .collect())
}

impl Text {
    fn read(mobi: &mut Mobi) -> Result<Self> {
        let parts = parts(mobi);
        let mut html = unpack(mobi, 0)?.1;
        let others = parts.iter().skip(1).map(|part| cut(&html, 0, part)).collect();
        if let Some(part) = parts.first() {
            ensure!(part.start == 0 && part.end <= html.len(), DAMAGED_MESSAGE);
            html.truncate(part.end);
        }
        let mut table = |at: usize| match mobi.named_record(at) {
            Some(record) => Index::read(mobi, record).map(|index| index.entries),
            None => Ok(Vec::new()),
        };
        let (fragments, skeletons) = (table(248)?, table(252)?);
        let span = |entry: &Entry| match entry.numbers(SPAN) {
            [start, length, ..] => Some((*start as usize, *length as usize)),
            _ => None,
        };
        let fragments: Vec<_> = fragments
            .iter()
            .map(|entry| Some((entry.label.parse::<u32>().ok()? as usize, span(entry)?.1)))
            .collect::<Option<_>>()
            .context(DAMAGED_MESSAGE)?;
        let skeletons: Vec<_> = skeletons
            .iter()
            .map(|entry| Some((entry.number(FRAGMENTS)? as usize, span(entry)?)))
            .collect::<Option<_>>()
            .context(DAMAGED_MESSAGE)?;
        let (files, placed) = assemble(&mut html, &skeletons, &fragments).context(DAMAGED_MESSAGE)?;
        Ok(Self { html, files, fragments: fragments.into_iter().map(|(place, _)| place).collect(), others, placed })
    }

    /// The place `offset` bytes into a fragment.
    fn place(&self, fragment: u32, offset: u32) -> Option<usize> {
        self.fragments.get(fragment as usize)?.checked_add(offset as usize)
    }
}

/// Puts each file's fragments inside its skeleton, in place: a file is as long
/// before as after. A skeleton is its number of fragments, start and length; a
/// fragment is its place in the finished text and its length. Without
/// skeletons the text is one file.
fn assemble(
    html: &mut [u8],
    skeletons: &[(usize, (usize, usize))],
    fragments: &[(usize, usize)],
) -> Option<(Vec<Range<usize>>, Vec<Placed>)> {
    if skeletons.is_empty() {
        return Some((std::iter::once(0..html.len()).collect(), Vec::new()));
    }
    let mut placed: Vec<Placed> = Vec::with_capacity(fragments.len());
    let mut effort = html.len().saturating_mul(MOVE_LIMIT);
    let (mut files, mut next, mut free) = (Vec::with_capacity(skeletons.len()), 0usize, 0);
    for &(count, (start, length)) in skeletons {
        let own = fragments.get(next..next.checked_add(count)?)?;
        next += count;
        let end = own.iter().try_fold(start.checked_add(length)?, |end, (_, length)| end.checked_add(*length))?;
        if start < free || end > html.len() {
            return None;
        }
        free = end;
        files.push(start..end);
        let file = &mut html[start..end];
        let stored = file.to_vec();
        let (skeleton, mut rest) = stored.split_at(length);
        // The file grows around a gap: what's before the next fragment is at
        // the start, what's after it at the end.
        let (mut before, mut after) = (0, file.len() - length);
        file[after..].copy_from_slice(skeleton);
        let first = placed.len();
        for &(place, length) in own {
            let mut place = place.checked_sub(start)?;
            if place > before + (file.len() - after) {
                return None;
            }
            effort = effort.checked_sub(place.abs_diff(before))?;
            move_gap(file, &mut before, &mut after, place);
            // Some tools count a little wrong, into a tag: it goes after it.
            let behind = &file[before.saturating_sub(TAG_LIMIT)..before];
            if behind.iter().rfind(|b| matches!(b, b'<' | b'>')) == Some(&b'<')
                && let Some(more) = file[after..].iter().take(TAG_LIMIT).position(|b| *b == b'>')
            {
                place += more + 1;
                move_gap(file, &mut before, &mut after, place);
            }
            let (fragment, later) = rest.split_at(length);
            file[before..before + length].copy_from_slice(fragment);
            // Those it goes before move on.
            for other in placed[first..].iter_mut().rev().take_while(|other| other.place >= start + place) {
                effort = effort.checked_sub(1)?;
                other.place += length;
            }
            placed.push(Placed { stored: end - rest.len(), place: start + place, length });
            (before, rest) = (before + length, later);
        }
    }
    Some((files, placed))
}
/// Moves the text around the gap so that `place` bytes are before it.
fn move_gap(file: &mut [u8], before: &mut usize, after: &mut usize, place: usize) {
    if place > *before {
        let count = place - *before;
        file.copy_within(*after..*after + count, *before);
        *after += count;
    } else {
        let count = *before - place;
        file.copy_within(place..*before, *after - count);
        *after -= count;
    }
    *before = place;
}

/// An entry of the contents list: its title, its place, and the entry it's under.
type Heading = (String, usize, Option<usize>);

fn headings(mobi: &mut Mobi, text: &Text) -> Result<Vec<Heading>> {
    let Some(record) = mobi.named_record(244) else { return Ok(Vec::new()) };
    let index = Index::read(mobi, record)?;
    // Kept even when they lead nowhere: others count on their number.
    let heading = |entry: &Entry| {
        let place = match entry.numbers(FRAGMENT) {
            [fragment, offset, ..] => text.place(*fragment, *offset),
            _ => entry.number(PLACE).map(|place| place as usize),
        };
        let title = entry.number(TITLE).and_then(|at| index.title(at)).map(|title| mobi.field(title));
        (title.unwrap_or_default(), place.unwrap_or(0), entry.number(PARENT).map(|parent| parent as usize))
    };
    Ok(index.entries.iter().map(heading).collect())
}

/// The contents list as a tree. An entry comes after the one it's under.
fn tree(headings: Vec<Heading>, target: impl Fn(usize) -> String) -> Vec<TocEntry> {
    // Whom each entry goes under, and its level.
    let mut under: Vec<(Option<usize>, usize)> = Vec::with_capacity(headings.len());
    for (i, (.., parent)) in headings.iter().enumerate() {
        let parent = parent.filter(|parent| *parent < i);
        let parent = parent.and_then(|p| if under[p].1 + 1 < LEVELS { Some(p) } else { under[p].0 });
        under.push((parent, parent.map_or(0, |p| under[p].1 + 1)));
    }
    let entry = |(label, place, _)| TocEntry { label, target: target(place), children: Vec::new() };
    let mut entries: Vec<TocEntry> = headings.into_iter().map(entry).collect();
    // From the last back, so each has its own entries when it's moved.
    let mut roots = Vec::new();
    while let (Some(mut entry), Some((parent, _))) = (entries.pop(), under.pop()) {
        entry.children.reverse();
        match parent {
            Some(parent) => entries[parent].children.push(entry),
            None => roots.push(entry),
        }
    }
    roots.reverse();
    roots
}

/// The book's text for crengine, and its parts after the HTML.
fn translate(mobi: &mut Mobi) -> Result<(Translation, Vec<Vec<u8>>)> {
    let text = Text::read(mobi)?;
    let headings = headings(mobi, &text).unwrap_or_else(|e| {
        log::info!("the book's contents list doesn't read: {e}");
        Vec::new()
    });
    let markup = Markup::new(&text, headings.iter().map(|(_, place, _)| *place));
    let encoding = encoding(mobi.codepage());
    let mut chapters = Vec::with_capacity(text.files.len());
    let mut drawn = 0;
    for file in &text.files {
        let page = markup.file(file.clone(), &mut drawn);
        ensure!(drawn <= TEXT_LIMIT, LARGE_MESSAGE);
        let page = match encoding {
            Some(encoding) => encoding.decode_without_bom_handling(&page).0.into_owned(),
            None => String::from_utf8(page).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
        };
        chapters.push(format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>{page}"));
    }
    let toc = tree(headings, |place| markup.target(place).to_owned());
    drop(markup);
    Ok((Translation { chapters, toc }, text.others))
}

#[cfg(test)]
mod tests;
