//! A translated book (KFX, KF8) as crengine sees it: an EPUB that exists only
//! in memory. The translated text is kept here, while pictures are read from
//! the book's own file when crengine asks for them. Nothing is compressed, so
//! every entry is a plain range of bytes.
use super::{Metadata, PageProgression};
use anyhow::Result;
use boko::export::escape_xml;
use std::fmt::Write as _;
use std::io;
use std::path::Path;

const LOCAL_HEADER: u32 = 0x0403_4B50;
const CENTRAL_HEADER: u32 = 0x0201_4B50;
const CENTRAL_END: u32 = 0x0605_4B50;

/// A format crengine can't read, opened to be translated for it.
pub trait Translated: Sized {
    fn new(path: &Path) -> Result<Self>;
    fn identity(&self) -> Result<Identity>;
    /// The book for a saved layout: no text, which the layout has.
    fn saved(self) -> Result<Package>;
    fn translate(self) -> Result<Package>;
}
/// How crengine names the saved layout: the size and checksum of the book's
/// files, whichever [`Package`] it's given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub size: u64,
    pub crc: u32,
}

/// A book's text as the files of an EPUB.
#[derive(Default)]
pub struct Translation {
    /// XHTML, in reading order: `c0`, `c1` and so on.
    pub chapters: Vec<String>,
    pub toc: Vec<TocEntry>,
}
pub struct TocEntry {
    pub label: String,
    /// `c3#1234`, always a chapter there is.
    pub target: String,
    pub children: Vec<TocEntry>,
}

pub enum Data {
    Memory(Vec<u8>),
    /// Bytes the package's [`Source`] reads: their number there, and length.
    Stored(usize, u64),
}
impl Data {
    fn length(&self) -> u64 {
        match self {
            Self::Memory(bytes) => bytes.len() as u64,
            Self::Stored(_, length) => *length,
        }
    }
}
/// Fills a buffer from inside stored piece `n`, from an offset on.
pub type Source = Box<dyn Fn(usize, u64, &mut [u8]) -> io::Result<()>>;

pub struct Package {
    source: Source,
    /// The file's pieces with where each starts, in order.
    pieces: Vec<(u64, Data)>,
    size: u64,
}

impl Package {
    /// The whole book, or with no `translation` only what crengine reads of a
    /// book whose layout it saved: `others`, the pictures, fonts and styles.
    /// `None` when it doesn't fit in a ZIP.
    pub fn new(
        metadata: &Metadata,
        translation: Option<Translation>,
        others: Vec<(String, Data)>,
        source: Source,
    ) -> Option<Self> {
        let mut files: Vec<(String, Data)> = Vec::new();
        let mut add = |name: &str, text: String| files.push((name.to_owned(), Data::Memory(text.into_bytes())));
        add("mimetype", "application/epub+zip".to_owned());
        add(
            "META-INF/container.xml",
            "<?xml version=\"1.0\"?><container version=\"1.0\" \
             xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"book.opf\" \
             media-type=\"application/oebps-package+xml\"/></rootfiles></container>"
                .to_owned(),
        );
        let translation = translation.unwrap_or_default();
        add("book.opf", opf(metadata, translation.chapters.len()));
        add("toc.ncx", ncx(&translation.toc));
        for (i, chapter) in translation.chapters.into_iter().enumerate() {
            add(&format!("c{i}"), chapter);
        }
        files.extend(others);
        let mut package = Self { source, pieces: Vec::new(), size: 0 };
        package.write(files)?;
        Some(package)
    }

    /// Lays the files out as a ZIP; `None` when they don't fit in one.
    fn write(&mut self, files: Vec<(String, Data)>) -> Option<()> {
        let count = u16::try_from(files.len()).ok()?;
        let mut central = Vec::new();
        for (name, data) in files {
            let length = u32::try_from(data.length()).ok()?;
            let at = u32::try_from(self.size).ok()?;
            // Version, flags, method, time, date and CRC: stored, the rest
            // unused by crengine. Then both sizes and the name's length.
            let mut fields = [0; 26];
            fields[0] = 20;
            fields[14..18].copy_from_slice(&length.to_le_bytes());
            fields[18..22].copy_from_slice(&length.to_le_bytes());
            fields[22..24].copy_from_slice(&u16::try_from(name.len()).ok()?.to_le_bytes());
            let local = [&LOCAL_HEADER.to_le_bytes(), &fields[..], name.as_bytes()].concat();
            central.extend_from_slice(&CENTRAL_HEADER.to_le_bytes());
            central.extend_from_slice(&[20, 0]);
            central.extend_from_slice(&fields);
            central.extend_from_slice(&[0; 10]);
            central.extend_from_slice(&at.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
            self.push(Data::Memory(local));
            self.push(data);
        }
        let (at, length) = (u32::try_from(self.size).ok()?, u32::try_from(central.len()).ok()?);
        central.extend_from_slice(&CENTRAL_END.to_le_bytes());
        central.extend_from_slice(&[0; 4]);
        central.extend_from_slice(&count.to_le_bytes());
        central.extend_from_slice(&count.to_le_bytes());
        central.extend_from_slice(&length.to_le_bytes());
        central.extend_from_slice(&at.to_le_bytes());
        central.extend_from_slice(&[0; 2]);
        self.push(Data::Memory(central));
        Some(())
    }
    fn push(&mut self, data: Data) {
        let length = data.length();
        if length > 0 {
            self.pieces.push((self.size, data));
            self.size += length;
        }
    }

    pub fn size(&self) -> u64 {
        self.size
    }
    /// Fills `out` with the bytes from `at` on; returns how many there were.
    pub fn read(&self, at: u64, out: &mut [u8]) -> io::Result<usize> {
        let mut done = 0;
        let mut index = self.pieces.partition_point(|(start, _)| *start <= at).saturating_sub(1);
        while done < out.len()
            && let Some((start, data)) = self.pieces.get(index)
        {
            let inside = at + done as u64 - start;
            let left = data.length().saturating_sub(inside);
            if left == 0 {
                break;
            }
            let n = (out.len() - done).min(usize::try_from(left).unwrap_or(usize::MAX));
            let target = &mut out[done..done + n];
            match data {
                Data::Memory(bytes) => target.copy_from_slice(&bytes[inside as usize..inside as usize + n]),
                Data::Stored(number, _) => (self.source)(*number, inside, target)?,
            }
            done += n;
            index += 1;
        }
        Ok(done)
    }
}

fn opf(metadata: &Metadata, chapters: usize) -> String {
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"2.0\">\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title>",
        escape_xml(&metadata.title)
    );
    for creator in &metadata.creators {
        let _ = write!(out, "<dc:creator>{}</dc:creator>", escape_xml(&creator.name));
    }
    if !metadata.language.is_empty() {
        let _ = write!(out, "<dc:language>{}</dc:language>", escape_xml(&metadata.language));
    }
    out += "</metadata><manifest><item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>";
    for i in 0..chapters {
        let _ = write!(out, "<item id=\"c{i}\" href=\"c{i}\" media-type=\"application/xhtml+xml\"/>");
    }
    out += "</manifest><spine toc=\"ncx\"";
    if metadata.page_progression == Some(PageProgression::Rtl) {
        out += " page-progression-direction=\"rtl\"";
    }
    out.push('>');
    for i in 0..chapters {
        let _ = write!(out, "<itemref idref=\"c{i}\"/>");
    }
    out + "</spine></package>"
}

fn ncx(toc: &[TocEntry]) -> String {
    fn points(entries: &[TocEntry], out: &mut String) {
        for entry in entries {
            let (label, target) = (escape_xml(&entry.label), escape_xml(&entry.target));
            let _ = write!(out, "<navPoint><navLabel><text>{label}</text></navLabel><content src=\"{target}\"/>");
            points(&entry.children, out);
            *out += "</navPoint>";
        }
    }
    let mut out = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><ncx \
                   xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\"><navMap>"
        .to_owned();
    points(toc, &mut out);
    out + "</navMap></ncx>"
}
