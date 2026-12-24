//! HUFF/CDIC, the compression of many of Amazon's own MOBI and KF8 books: a
//! dictionary of phrases for the whole book, and a code of up to 32 bits for
//! each. A phrase may itself be made of codes.
use super::{DAMAGED_MESSAGE, Mobi, be16, be32};
use anyhow::{Context, Result, ensure};

/// The most read of one table, which are under 64 KB, and of all.
const TABLE_LIMIT: u64 = 1024 * 1024;
const TABLES_LIMIT: usize = 32 * 1024 * 1024;
const PHRASE_LIMIT: usize = 1 << 18;
/// How deep phrases may hold others, and the most those may unpack to.
const DEPTH_LIMIT: usize = 32;
const NESTED_LIMIT: usize = 32 * 1024 * 1024;

pub struct Huff {
    /// By a code's first byte: its length, whether that's sure or only the
    /// least it can be, and the base its phrase counts back from.
    first: Vec<(u32, bool, u32)>,
    /// By length, from 1: the lowest code, and the base.
    lengths: Vec<(u32, u32)>,
    tables: Vec<Vec<u8>>,
    phrases: Vec<Phrase>,
    /// The bytes of all [`Phrase::Unpacked`].
    nested: usize,
}

#[derive(Clone)]
enum Phrase {
    /// Bytes of a table, as they are or as codes.
    Stored {
        table: usize,
        start: usize,
        length: usize,
        plain: bool,
    },
    Unpacked(Vec<u8>),
}

/// A code's bits moved to the top of the word, those below it set.
fn raised(code: u32, length: u32) -> u32 {
    (code.wrapping_add(1) << (32 - length)).wrapping_sub(1)
}

impl Huff {
    pub fn read(mobi: &mut Mobi) -> Result<Self> {
        let (start, count) = (mobi.u32(112) as usize, mobi.u32(116) as usize);
        ensure!(start > 0 && count >= 2 && count < mobi.count(), DAMAGED_MESSAGE);
        let codes = mobi.record(start, TABLE_LIMIT)?;
        let (mut tables, mut size) = (Vec::new(), 0);
        for i in 1..count {
            let table = mobi.record(start.saturating_add(i), TABLE_LIMIT)?;
            size += table.len();
            ensure!(size <= TABLES_LIMIT, DAMAGED_MESSAGE);
            tables.push(table);
        }
        Self::new(&codes, tables).context(DAMAGED_MESSAGE)
    }

    fn new(codes: &[u8], tables: Vec<Vec<u8>>) -> Option<Self> {
        if !codes.starts_with(b"HUFF") {
            return None;
        }
        let (first, lengths) = (be32(codes, 8)? as usize, be32(codes, 12)? as usize);
        let words = |at: usize, count: usize| -> Option<Vec<u32>> {
            Some(
                codes
                    .get(at..at.checked_add(4 * count)?)?
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|w| u32::from_be_bytes(*w))
                    .collect(),
            )
        };
        let first = words(first, 256)?.into_iter().map(|word| {
            let length = word & 0x1F;
            // A code of no bits would never end.
            (length > 0).then(|| (length, word & 0x80 != 0, raised(word >> 8, length)))
        });
        let lengths = words(lengths, 64)?;
        let lengths = lengths.as_chunks::<2>().0.iter().zip(1..);
        let mut huff = Self {
            first: first.collect::<Option<_>>()?,
            lengths: lengths.map(|(&[low, base], length)| (low << (32 - length), raised(base, length))).collect(),
            tables,
            phrases: Vec::new(),
            nested: 0,
        };
        for table in 0..huff.tables.len() {
            huff.add(table)?;
        }
        Some(huff)
    }

    /// Lists the phrases of a table: the places of up to 2^bits of them, then
    /// each with its length before it.
    fn add(&mut self, table: usize) -> Option<()> {
        const HEAD: usize = 16;
        let data = &self.tables[table];
        if !data.starts_with(b"CDIC") {
            return None;
        }
        let (all, bits) = (be32(data, 8)? as usize, be32(data, 12)?);
        let here = all.checked_sub(self.phrases.len())?.min(1usize.checked_shl(bits)?);
        if self.phrases.len() + here > PHRASE_LIMIT {
            return None;
        }
        for i in 0..here {
            let at = HEAD + usize::from(be16(data, HEAD + 2 * i)?);
            let (length, start) = (be16(data, at)?, at + 2);
            let (length, plain) = (usize::from(length & 0x7FFF), length & 0x8000 != 0);
            data.get(start..start + length)?;
            self.phrases.push(Phrase::Stored { table, start, length, plain });
        }
        Some(())
    }

    /// The text of one record, refused when longer than `limit`.
    pub fn unpack(&mut self, data: &[u8], limit: usize) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        self.codes(data, limit, 0, &mut out).context(DAMAGED_MESSAGE)?;
        Ok(out)
    }

    fn codes(&mut self, data: &[u8], limit: usize, depth: usize, out: &mut Vec<u8>) -> Option<()> {
        let mut at = 0;
        loop {
            // The next 32 bits; past the end they are zeros.
            let bytes = std::array::from_fn(|i| data.get(at / 8 + i).copied().unwrap_or(0));
            let code = (u64::from_be_bytes(bytes) >> (32 - at % 8)) as u32;
            let (mut length, sure, mut base) = self.first[(code >> 24) as usize];
            if !sure {
                while code < self.lengths.get(length as usize - 1)?.0 {
                    length += 1;
                }
                base = self.lengths[length as usize - 1].1;
            }
            at += length as usize;
            if at > 8 * data.len() {
                return Some(());
            }
            self.phrase((base.wrapping_sub(code) >> (32 - length)) as usize, limit, depth, out)?;
            if out.len() > limit {
                return None;
            }
        }
    }

    fn phrase(&mut self, number: usize, limit: usize, depth: usize, out: &mut Vec<u8>) -> Option<()> {
        match self.phrases.get(number)? {
            Phrase::Unpacked(bytes) => out.extend_from_slice(bytes),
            &Phrase::Stored { table, start, length, plain } => {
                let bytes = &self.tables[table][start..start + length];
                if plain {
                    out.extend_from_slice(bytes);
                    return Some(());
                }
                if depth >= DEPTH_LIMIT {
                    return None;
                }
                let (bytes, mut unpacked) = (bytes.to_vec(), Vec::new());
                self.codes(&bytes, limit, depth + 1, &mut unpacked)?;
                out.extend_from_slice(&unpacked);
                // Kept: unpacked anew each time, phrases in phrases in
                // phrases could take forever.
                self.nested += unpacked.len();
                if self.nested > NESTED_LIMIT {
                    return None;
                }
                self.phrases[number] = Phrase::Unpacked(unpacked);
            }
        }
        Some(())
    }
}
