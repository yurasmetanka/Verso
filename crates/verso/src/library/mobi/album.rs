//! Picture books: a MOBI whose pages are pictures and nothing else, as manga
//! and comics are. crengine would lay out a document of hundreds of large
//! pictures, reading each one, every time the book opens. The comic reader
//! needs only where each page is in the file.
//!
//! Both formats qualify. The older one names a picture by its number
//! (`recindex`), KF8 by a base-32 one (`kindle:embed`), sometimes from an SVG
//! kept in a part of its own (`kindle:flow`). KF8 repeats a page's picture
//! for its panel zoom, so only a picture's first mention is a page.
use super::index::{Entry, Index};
use super::{HUFF_CDIC, KF8, Mobi, NO_RECORD, be32};
use crate::library::PageProgression;
use anyhow::Result;
use std::collections::HashSet;
use std::path::Path;

/// Fewer pictures than this, and it's a leaflet with illustrations.
const MIN_PAGES: usize = 5;
/// The letters that may stand before the first and after the last picture: a
/// contents page, credits. They aren't shown.
const MAX_AROUND: usize = 3000;
/// The letters between pictures, per picture: page numbers, a chapter's name.
/// More is a book to read, with pictures in it.
const MAX_BETWEEN: usize = 8;
/// The most of a tag kept.
const TAG_LIMIT: usize = 4096;
/// The most read of KF8's list of parts.
const PARTS_LIMIT: u64 = 1024 * 1024;
/// The most text in one book.
const TEXT_LIMIT: usize = 16 * 1024 * 1024;

/// A picture book's pages.
#[derive(Debug, PartialEq)]
pub struct Album {
    /// Where each page's picture is in the file, and its length.
    pub pages: Vec<(u64, u32)>,
    /// The contents: titles, their level from 1, and the page's index.
    pub contents: Vec<(String, usize, usize)>,
    pub direction: Option<PageProgression>,
}

/// The pages of the picture book at `path`; `None` for a book with text, and
/// for one that's protected or too damaged to tell (`check` says why).
pub fn album(path: &Path) -> Result<Option<Album>> {
    let mut mobi = Mobi::open(path)?;
    let text_records = mobi.text_records();
    if mobi.encrypted() || mobi.compression() == HUFF_CDIC || !(1..mobi.count()).contains(&text_records) {
        return Ok(None);
    }
    let Some(first) = mobi.first_image() else { return Ok(None) };
    let Some(marks) = read_marks(&mut mobi)? else { return Ok(None) };
    let (mut seen, mut pages, mut places) = (HashSet::new(), Vec::new(), Vec::new());
    for (at, number) in marks {
        let index = first.saturating_add(number as usize).saturating_sub(1);
        if number > 0 && seen.insert(index) && mobi.holds_picture(index) {
            let (start, end) = (mobi.offsets[index], mobi.offsets[index + 1]);
            pages.push((start, u32::try_from(end - start)?));
            places.push(at);
        }
    }
    if pages.len() < MIN_PAGES {
        return Ok(None);
    }
    let contents = contents(&mut mobi, &places).unwrap_or_else(|e| {
        log::info!("a picture book's contents don't read: {e}");
        Vec::new()
    });
    Ok(Some(Album { pages, contents, direction: mobi.direction()? }))
}

/// Where the text mentions each picture, and its number; `None` when there is
/// too much to read. A novel is given up on within a few records.
fn read_marks(mobi: &mut Mobi) -> Result<Option<Vec<(usize, u32)>>> {
    let parts = parts(mobi);
    let mut scan = Scan::default();
    // The parts after the first: styles, and pictures wrapped in SVG.
    let mut rest = Vec::new();
    let mut at = 0;
    for index in 1..=mobi.text_records() {
        let text = mobi.text_record(index)?;
        let split = parts.first().map_or(text.len(), |&(_, end)| end.saturating_sub(at).min(text.len()));
        text[..split].iter().for_each(|&b| scan.feed(b));
        rest.extend_from_slice(&text[split..]);
        at += text.len();
        if scan.too_much_text() || at > TEXT_LIMIT {
            return Ok(None);
        }
    }
    if scan.a_book_to_read() {
        return Ok(None);
    }
    let base = parts.first().map_or(0, |&(_, end)| end);
    let mut marks = Vec::new();
    for (at, mention) in scan.marks {
        match mention {
            Mention::Picture(number) => marks.push((at, number)),
            Mention::Part(part) => {
                let range =
                    parts.get(part as usize).map(|&(start, end)| (start.max(base) - base, end.max(base) - base));
                let Some(svg) = range.and_then(|(start, end)| rest.get(start..end)) else { continue };
                let mut inner = Scan::default();
                svg.iter().for_each(|&b| inner.feed(b));
                marks.extend(inner.marks.into_iter().filter_map(|(_, mention)| match mention {
                    Mention::Picture(number) => Some((at, number)),
                    Mention::Part(_) => None,
                }));
            }
        }
    }
    Ok(Some(marks))
}

/// KF8's parts (`FDST`): the first is the HTML. Empty for the older format.
fn parts(mobi: &mut Mobi) -> Vec<(usize, usize)> {
    let record = mobi.u32(192);
    if mobi.version() != KF8 || record == NO_RECORD {
        return Vec::new();
    }
    let data = mobi.record(record as usize, PARTS_LIMIT).unwrap_or_default();
    if !data.starts_with(b"FDST") {
        return Vec::new();
    }
    let pairs = data.get(12..).unwrap_or_default().as_chunks::<8>().0;
    pairs.iter().filter_map(|pair| Some((be32(pair, 0)? as usize, be32(pair, 4)? as usize))).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mention {
    Picture(u32),
    Part(u32),
}

/// Finds the pictures in HTML and counts the letters around them.
#[derive(Default)]
struct Scan {
    at: usize,
    /// The tag being read, from its `<`.
    tag: Option<(usize, Vec<u8>)>,
    /// Inside an element whose text isn't shown: what ends it.
    hidden: Option<&'static [u8]>,
    marks: Vec<(usize, Mention)>,
    letters: usize,
    /// `letters` at the first and the last picture.
    first: usize,
    last: usize,
}
impl Scan {
    fn feed(&mut self, b: u8) {
        match (&mut self.tag, b) {
            (Some(_), b'>') => {
                let (at, tag) = self.tag.take().unwrap_or_default();
                self.end_tag(at, &tag);
            }
            (Some((_, tag)), _) => {
                if tag.len() < TAG_LIMIT {
                    tag.push(b);
                }
            }
            (None, b'<') => self.tag = Some((self.at, Vec::new())),
            // One count per character, whichever bytes it takes.
            (None, _) if self.hidden.is_none() => {
                self.letters += usize::from(b.is_ascii_alphanumeric() || b >= 0xC0);
            }
            _ => {}
        }
        self.at += 1;
    }
    fn end_tag(&mut self, at: usize, tag: &[u8]) {
        let tag = tag.to_ascii_lowercase();
        let end = tag.iter().position(|b| b.is_ascii_whitespace()).unwrap_or(tag.len());
        let name = &tag[..end];
        if let Some(closing) = self.hidden {
            if name == closing {
                self.hidden = None;
            }
            return;
        }
        if tag.ends_with(b"/") && !matches!(name, b"img" | b"image") {
            return;
        }
        self.hidden = match name {
            b"title" => Some(b"/title"),
            b"style" => Some(b"/style"),
            b"script" => Some(b"/script"),
            _ => None,
        };
        if matches!(name, b"img" | b"image" | b"svg:image")
            && let Some(mention) = mention(&tag)
        {
            if self.marks.is_empty() {
                self.first = self.letters;
            }
            self.last = self.letters;
            self.marks.push((at, mention));
        }
    }
    fn too_much_text(&self) -> bool {
        self.letters > MAX_AROUND + MAX_BETWEEN * self.marks.len().max(MIN_PAGES)
    }
    fn a_book_to_read(&self) -> bool {
        self.too_much_text() || self.last - self.first > MAX_BETWEEN * self.marks.len()
    }
}

/// The picture an image tag (in lower case) shows, or the part that does.
fn mention(tag: &[u8]) -> Option<Mention> {
    let after = |what: &[u8]| tag.windows(what.len()).position(|w| w == what).map(|at| &tag[at + what.len()..]);
    let number = |digits: &[u8], base: u32| {
        let end = digits.iter().position(|b| !(*b as char).is_digit(base)).unwrap_or(digits.len());
        std::str::from_utf8(&digits[..end]).ok().and_then(|digits| u32::from_str_radix(digits, base).ok())
    };
    // The full-size picture over the one for old Kindles.
    [&b"hirecindex="[..], b"recindex="]
        .into_iter()
        .find_map(|name| number(after(name)?.trim_ascii_start().trim_start_matches_quote(), 10))
        .or_else(|| number(after(b"kindle:embed:")?, 32))
        .map(Mention::Picture)
        .or_else(|| number(after(b"kindle:flow:")?, 32).map(Mention::Part))
}

trait Unquote {
    fn trim_start_matches_quote(&self) -> &[u8];
}
impl Unquote for [u8] {
    fn trim_start_matches_quote(&self) -> &[u8] {
        match self {
            [b'"' | b'\'', rest @ ..] => rest,
            _ => self,
        }
    }
}

/// The contents list, each entry at the first page from its place on.
fn contents(mobi: &mut Mobi, places: &[usize]) -> Result<Vec<(String, usize, usize)>> {
    let record = mobi.u32(244);
    if mobi.header_length() < 0xE8 || record == NO_RECORD || record == 0 {
        return Ok(Vec::new());
    }
    let index = Index::read(mobi, record as usize)?;
    // KF8 points at a place in a fragment. A file's text is its skeleton, then
    // its fragments, so the start of the file is near enough: it's a page.
    let (mut files, mut fragments) = (Vec::new(), Vec::new());
    if mobi.version() == KF8 {
        let (fragment, skeleton) = (mobi.u32(248) as usize, mobi.u32(252) as usize);
        files = Index::read(mobi, skeleton)?.entries.iter().filter_map(|e| e.number(FILE)).collect();
        let place = |e: &Entry| e.label.parse::<u32>().unwrap_or(0);
        fragments = Index::read(mobi, fragment)?.entries.iter().map(place).collect();
    }
    let mut out = Vec::new();
    for entry in &index.entries {
        let place = match entry.number(FRAGMENT) {
            Some(fragment) if mobi.version() == KF8 => fragments
                .get(fragment as usize)
                .map(|place| files.iter().rev().find(|start| *start <= place).copied().unwrap_or(0)),
            _ => entry.number(PLACE),
        };
        let title = entry.number(TITLE).and_then(|at| index.title(at)).map(|title| mobi.field(title));
        let (Some(place), Some(title)) = (place, title) else { continue };
        // An entry past the last picture (the credits) has no page.
        let page = places.partition_point(|&at| at < place as usize);
        if page < places.len() && !title.is_empty() {
            out.push((title, entry.number(LEVEL).unwrap_or(0).min(8) as usize + 1, page));
        }
    }
    Ok(out)
}
/// What the numbers of a contents entry are, by tag: its place in the older
/// format's text, its title's, its level, and the KF8 fragment it's in.
const PLACE: u8 = 1;
const TITLE: u8 = 3;
const LEVEL: u8 = 4;
const FRAGMENT: u8 = 6;
/// A KF8 file's start and length.
const FILE: u8 = 6;

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(html: &str) -> Scan {
        let mut scan = Scan::default();
        html.bytes().for_each(|b| scan.feed(b));
        scan
    }

    #[test]
    fn image_tags_name_their_picture() {
        let cases = [
            (r#"<img recindex="00012"/>"#, Some(Mention::Picture(12))),
            (r#"<IMG height="5" recindex='00012' hirecindex="00013">"#, Some(Mention::Picture(13))),
            (r#"<img src="kindle:embed:0010?mime=image/jpg"/>"#, Some(Mention::Picture(32))),
            (r#"<image xlink:href="kindle:embed:001V?mime=image/jpg"/>"#, Some(Mention::Picture(63))),
            (r#"<img src="kindle:flow:0002?mime=image/svg+xml"/>"#, Some(Mention::Part(2))),
            (r#"<img src="x.jpg"/>"#, None),
            (r#"<div style="kindle:embed:0001">"#, None),
        ];
        for (html, expected) in cases {
            assert_eq!(scan(html).marks.first().map(|&(_, m)| m), expected, "{html}");
        }
    }

    #[test]
    fn a_book_with_words_between_its_pictures_is_read_as_text() {
        let picture = r#"<p><img recindex="00001"/></p>"#;
        let pages = |between: &str| format!("{picture}{between}").repeat(20);
        let head = "<head><title>A long title that nobody sees</title><style>.a { margin: 0 }</style></head>";
        assert!(!scan(&format!("{head}{}", pages("<p>12</p>"))).a_book_to_read(), "page numbers");
        assert!(!scan(&format!("<p>{}</p>{}", "credits ".repeat(100), pages(""))).a_book_to_read(), "credits before");
        assert!(scan(&pages("<p>The boat sailed at dawn.</p>")).a_book_to_read(), "a picture book for children");
        assert!(scan(&format!("<p>{}</p>{}", "novel ".repeat(1000), pages(""))).a_book_to_read(), "a novel");
        assert_eq!(scan(&format!("{head}x")).letters, 1);
    }
}
