//! A MOBI index table (`INDX`): a header record that says how entries are
//! packed, records of entries, and records of titles. The contents list is
//! one, and so are the lists of files and fragments KF8's text is cut into.
use super::{DAMAGED_MESSAGE, Mobi, be16, be32};
use anyhow::{Context, Result, ensure};

/// The most read of one record; real ones are under 64 KB.
const RECORD_LIMIT: u64 = 1024 * 1024;
/// The most read of a title: thousands of entries may name the same one.
pub const TITLE_LIMIT: usize = 512;
/// The most entries kept.
const ENTRY_LIMIT: usize = 20_000;

/// One entry: its label, and the numbers under each tag.
pub struct Entry {
    pub label: String,
    tags: Vec<(u8, Vec<u32>)>,
}
impl Entry {
    pub fn numbers(&self, tag: u8) -> &[u32] {
        self.tags.iter().find(|(t, _)| *t == tag).map_or(&[], |(_, numbers)| numbers)
    }
    pub fn number(&self, tag: u8) -> Option<u32> {
        self.numbers(tag).first().copied()
    }
}

pub struct Index {
    pub entries: Vec<Entry>,
    /// The title records, each addressed from 64 KB times its place.
    pub(super) titles: Vec<Vec<u8>>,
}
impl Index {
    pub fn read(mobi: &mut Mobi, record: usize) -> Result<Self> {
        let head = mobi.record(record, RECORD_LIMIT)?;
        ensure!(head.starts_with(b"INDX"), DAMAGED_MESSAGE);
        let word = |at| be32(&head, at).context(DAMAGED_MESSAGE);
        let (records, titles) = (word(24)? as usize, word(52)? as usize);
        let packing = Packing::read(head.get(word(4)? as usize..).context(DAMAGED_MESSAGE)?)?;
        ensure!(records.saturating_add(titles) < mobi.count(), DAMAGED_MESSAGE);
        let mut entries = Vec::new();
        for i in 1..=records {
            let data = mobi.record(record.saturating_add(i), RECORD_LIMIT)?;
            let (places, count) = (be32(&data, 20), be32(&data, 24));
            let (places, count) = (places.context(DAMAGED_MESSAGE)? as usize, count.context(DAMAGED_MESSAGE)? as usize);
            for n in 0..count {
                ensure!(entries.len() < ENTRY_LIMIT, DAMAGED_MESSAGE);
                // After `IDXT`, where each entry starts; one ends where the next does.
                let at = |n: usize| be16(data.get(places..)?, 4 + 2 * n).map(usize::from);
                let end = if n + 1 < count { at(n + 1) } else { Some(places) };
                let entry = at(n).zip(end).and_then(|(start, end)| data.get(start..end)).context(DAMAGED_MESSAGE)?;
                entries.push(packing.entry(entry).context(DAMAGED_MESSAGE)?);
            }
        }
        let first = record + records + 1;
        let titles = (first..first + titles).map(|i| mobi.record(i, RECORD_LIMIT)).collect::<Result<_>>()?;
        Ok(Self { entries, titles })
    }

    /// The title at `offset`, with its length before it; a very long one is cut.
    pub fn title(&self, offset: u32) -> Option<&[u8]> {
        let mut rest = self.titles.get(offset as usize >> 16)?.get(offset as usize & 0xFFFF..)?;
        let length = number(&mut rest)? as usize;
        rest.get(..length).map(|title| &title[..length.min(TITLE_LIMIT)])
    }
}

/// The most kinds of numbers in an index; real ones have under twenty.
const TAG_LIMIT: usize = 64;

/// How entries are packed (`TAGX`): control bytes whose bits say which tags
/// follow, and how many numbers each has.
struct Packing {
    control_bytes: usize,
    /// Tag, numbers per value, the bits of its control byte, and whether the
    /// next control byte starts here instead.
    tags: Vec<[u8; 4]>,
}
impl Packing {
    fn read(data: &[u8]) -> Result<Self> {
        ensure!(data.starts_with(b"TAGX"), DAMAGED_MESSAGE);
        let word = |at| be32(data, at).context(DAMAGED_MESSAGE);
        let tags = data.get(12..word(4)? as usize).context(DAMAGED_MESSAGE)?;
        ensure!(tags.len() <= 4 * TAG_LIMIT, DAMAGED_MESSAGE);
        Ok(Self { control_bytes: word(8)? as usize, tags: tags.as_chunks::<4>().0.to_vec() })
    }

    fn entry(&self, data: &[u8]) -> Option<Entry> {
        let (&length, rest) = data.split_first()?;
        let (label, rest) = rest.split_at_checked(length.into())?;
        let (mut control, mut rest) = rest.split_at_checked(self.control_bytes)?;
        // First how much there is of each tag, then the numbers.
        let mut sizes = Vec::new();
        for &[tag, per_value, mask, next] in &self.tags {
            if next == 1 {
                control = control.get(1..)?;
                continue;
            }
            let bits = control.first()? & mask;
            if bits == 0 {
                continue;
            }
            sizes.push(if bits == mask && mask.count_ones() > 1 {
                (tag, Size::Bytes(number(&mut rest)? as usize))
            } else {
                (tag, Size::Numbers(usize::from(bits >> mask.trailing_zeros()) * usize::from(per_value)))
            });
        }
        let mut tags = Vec::new();
        for (tag, size) in sizes {
            let mut numbers = Vec::new();
            match size {
                Size::Numbers(count) => {
                    for _ in 0..count {
                        numbers.push(number(&mut rest)?);
                    }
                }
                Size::Bytes(length) => {
                    let (mut own, after) = rest.split_at_checked(length)?;
                    while !own.is_empty() {
                        numbers.push(number(&mut own)?);
                    }
                    rest = after;
                }
            }
            tags.push((tag, numbers));
        }
        Some(Entry { label: String::from_utf8_lossy(label).into_owned(), tags })
    }
}
enum Size {
    Numbers(usize),
    Bytes(usize),
}

/// Takes a number off the front: 7 bits a byte, the last byte marked.
fn number(data: &mut &[u8]) -> Option<u32> {
    let mut value = 0u32;
    for i in 0..5 {
        let &b = data.get(i)?;
        value = value << 7 | u32::from(b & 0x7F);
        if b & 0x80 != 0 {
            *data = &data[i + 1..];
            return Some(value);
        }
    }
    None
}
