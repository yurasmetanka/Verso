//! KFX books (`.kfx`): the format of Amazon's current books, a container of
//! Ion data (Amazon's binary JSON) with text, styles, layout and pictures as
//! separate named pieces. Never invokes crengine.
//!
//! crengine can't read KFX, so a book is translated when it's opened: to
//! XHTML and CSS, in memory, packed as an EPUB crengine reads through
//! callbacks ([`super::package`]). Nothing is written beside the book. crengine
//! saves its layout under the KFX file's name and checksum, so opening the
//! book again needs no translation.
//!
//! - `container`: the files of a book, their index and their names.
//! - `translate`: the text, styles, links and contents.
//!
//! Protected books are refused, like protected EPUBs; nothing here reads
//! them. Fixed-layout books (comics, print replicas) are refused too: their
//! pages are pictures or placed text, which don't reflow.
mod container;
mod place;
mod translate;

use super::package::{Data, Identity, Package, Translated, Translation};
use super::{Creator, Metadata, PageProgression, epub, language, squash};
use anyhow::{Context, Result, ensure};
use boko::kfx::ion::{IonParser, IonValue};
use boko::kfx::symbols::KfxSymbol;
use container::Kfx;
pub use container::{MAGIC_LENGTH, is_kfx, is_part};
#[cfg(test)]
pub use place::raw_place;
pub use place::{is_known, place, raw};
use std::path::Path;
use translate::{field, list, string, text_of};

// The reader shows these in a toast, which cuts off after about 50 characters.
pub const KIND_MESSAGE: &str = "This file isn't a KFX book that can be opened.";
pub const DAMAGED_MESSAGE: &str = "This KFX book is damaged or incomplete.";
pub const INCOMPLETE_MESSAGE: &str = "Part of this KFX book's text is missing.";
pub const COMPRESSED_MESSAGE: &str = "Can't open this kind of compressed KFX book.";
pub const FIXED_MESSAGE: &str = "Can't open KFX books with a fixed page layout.";

/// Part of the saved layout's name. Raise it when the translation changes, so
/// books are translated again.
const TRANSLATION: &[u8] = b"verso-kfx-2";
const CREATOR_LIMIT: usize = 100;

fn sym(kind: KfxSymbol) -> u64 {
    kind as u64
}
fn ion(bytes: &[u8]) -> std::io::Result<IonValue> {
    IonParser::new(bytes).parse()
}
fn picture_file(number: usize) -> String {
    format!("p{number}")
}
fn font_file(number: usize) -> String {
    format!("f{number}")
}

/// What a book says about itself: the newer list of keys and values by
/// category, then the older plain fields.
struct Facts {
    listed: Vec<(String, String, IonValue)>,
    plain: Option<IonValue>,
}
impl Facts {
    fn read(book: &mut Kfx) -> Result<Self> {
        let mut listed = Vec::new();
        if let Some(data) = book.only(KfxSymbol::BookMetadata)? {
            for group in list(field(&data, KfxSymbol::CategorisedMetadata)) {
                let category = field(group, KfxSymbol::Category).map(string).unwrap_or_default();
                for item in list(field(group, KfxSymbol::Metadata)) {
                    let key = field(item, KfxSymbol::Key).map(string).unwrap_or_default();
                    if let Some(value) = field(item, KfxSymbol::Value) {
                        listed.push((category.to_owned(), key.to_owned(), value.clone()));
                    }
                }
            }
        }
        Ok(Self { listed, plain: book.only(KfxSymbol::Metadata)? })
    }
    fn all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a IonValue> {
        self.listed.iter().filter(move |(_, k, _)| k == key).map(|(_, _, value)| value)
    }
    /// Every value of `key`, or the older field's.
    fn texts(&self, book: &Kfx, key: &str, plain: KfxSymbol) -> Vec<String> {
        let found: Vec<_> = self.all(key).filter_map(|v| text_of(book, v)).filter(|s| !s.trim().is_empty()).collect();
        if !found.is_empty() {
            return found;
        }
        let old = self.plain.as_ref().and_then(|m| field(m, plain));
        old.and_then(|v| text_of(book, v)).filter(|s| !s.trim().is_empty()).into_iter().collect()
    }
    fn text(&self, book: &Kfx, key: &str, plain: KfxSymbol) -> String {
        self.texts(book, key, plain).into_iter().next().map(|s| squash(&s)).unwrap_or_default()
    }
    fn fixed_layout(&self) -> bool {
        ["yj_fixed_layout", "yj_textbook"]
            .iter()
            .any(|key| self.all(key).any(|v| !matches!(v, IonValue::Int(0) | IonValue::Bool(false) | IonValue::Null)))
    }
}

/// Refuses the kinds of book that can't be translated.
fn check_kind(book: &mut Kfx, facts: &Facts) -> Result<()> {
    ensure!(!facts.fixed_layout(), FIXED_MESSAGE);
    for entity in book.of_kind(KfxSymbol::ExternalResource) {
        // A print replica: the pages of a PDF.
        let format = book.value(&entity)?;
        let pdf = field(&format, KfxSymbol::Format).and_then(IonValue::as_symbol) == Some(sym(KfxSymbol::Pdf));
        ensure!(!pdf, FIXED_MESSAGE);
    }
    Ok(())
}

/// The raw piece a picture resource or font names, by its place among those.
fn stored(book: &Kfx, kind: KfxSymbol, name: u64) -> Option<usize> {
    let find = |name| book.of_kind(kind).iter().position(|e| e.name == name);
    // Some tools name the piece `resource/x` in one place and `x` in the other.
    find(name).or_else(|| {
        let text = book.name(name);
        let other = text.strip_prefix("resource/").map_or_else(|| format!("resource/{text}"), str::to_owned);
        book.id(&other).and_then(find)
    })
}
fn font(book: &Kfx, name: u64) -> Option<usize> {
    stored(book, KfxSymbol::Bcrawfont, name)
}

/// The number of the picture for resource `name`: the resource's own, else
/// another version of it when crengine can't show that (JPEG XR).
fn picture(book: &mut Kfx, name: u64) -> Result<Option<usize>> {
    let mut names = vec![name];
    let mut at = 0;
    while let Some(&name) = names.get(at) {
        at += 1;
        let resource = book.load(KfxSymbol::ExternalResource, name)?;
        let location = resource.as_ref().and_then(|r| field(r, KfxSymbol::Location)).and_then(|v| text_of(book, v));
        let location = location.and_then(|text| book.id(&text)).unwrap_or(name);
        if let Some(number) = stored(book, KfxSymbol::Bcrawmedia, location)
            && is_picture(book, number)?
        {
            return Ok(Some(number));
        }
        // Only the resource itself lists others, so this ends.
        if at == 1 {
            let variants = resource.iter().flat_map(|r| list(field(r, KfxSymbol::YjVariants)));
            names.extend(variants.filter_map(IonValue::as_symbol));
        }
    }
    Ok(None)
}
fn is_picture(book: &Kfx, number: usize) -> Result<bool> {
    let entities = book.of_kind(KfxSymbol::Bcrawmedia);
    let Some(entity) = entities.get(number) else { return Ok(false) };
    let payload = book.payload(entity)?;
    let mut start = [0; 4];
    if payload.length < 4 {
        return Ok(false);
    }
    book.read(&payload, 0, &mut start)?;
    Ok([&b"\xFF\xD8\xFF"[..], b"\x89PNG", b"GIF8"].iter().any(|magic| start.starts_with(magic)))
}

/// Every string of the book's text, in the file's order.
fn for_each_text(book: &mut Kfx, mut visit: impl FnMut(&str) -> bool) -> Result<()> {
    for entity in book.of_kind(KfxSymbol::Content) {
        let value = book.value(&entity)?;
        for text in list(field(&value, KfxSymbol::ContentList)) {
            if !visit(string(text)) {
                return Ok(());
            }
        }
    }
    Ok(())
}

fn metadata(book: &mut Kfx, facts: &Facts) -> Result<Metadata> {
    let mut m = Metadata {
        version: Metadata::VERSION,
        title: facts.text(book, "title", KfxSymbol::Title),
        language: facts.text(book, "language", KfxSymbol::Language),
        ..Metadata::default()
    };
    m.creators = facts
        .texts(book, "author", KfxSymbol::Author)
        .iter()
        .map(|name| Creator { name: squash(name), sort: String::new() })
        .take(CREATOR_LIMIT)
        .collect();
    m.authors = m.creators.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");
    m.identifier = facts.text(book, "ASIN", KfxSymbol::Asin);
    m.synopsis = Some(facts.texts(book, "description", KfxSymbol::Description).iter().any(|s| epub::has_text(s)));
    let document = book.only(KfxSymbol::DocumentData)?;
    let says =
        |kind, value| document.as_ref().and_then(|d| field(d, kind)).and_then(IonValue::as_symbol) == Some(sym(value));
    if says(KfxSymbol::Direction, KfxSymbol::Rtl) || says(KfxSymbol::WritingMode, KfxSymbol::VerticalRl) {
        m.page_progression = Some(PageProgression::Rtl);
    }
    Ok(m)
}

/// A book on its way to crengine. Making one refuses, with a message for the
/// reader, the kinds that can't be translated.
pub struct Opened {
    book: Kfx,
    metadata: Metadata,
}
impl Translated for Opened {
    fn new(path: &Path) -> Result<Self> {
        let mut book = Kfx::open(path)?;
        let facts = Facts::read(&mut book)?;
        check_kind(&mut book, &facts)?;
        let mut metadata = metadata(&mut book, &facts)?;
        fill_title(&mut metadata, path);
        Ok(Self { book, metadata })
    }
    fn identity(&self) -> Result<Identity> {
        let (size, crc) = self.book.fingerprint(TRANSLATION)?;
        Ok(Identity { size, crc })
    }
    fn saved(self) -> Result<Package> {
        self.package(None)
    }
    /// Each chapter has its styles in its head, which crengine saves with the
    /// text. A linked stylesheet is read again for every new layout, and a
    /// book opened from its saved layout has none to read.
    fn translate(mut self) -> Result<Package> {
        let translation = translate::translate(&mut self.book, &self.metadata.title)?;
        self.package(Some(translation))
    }
}
impl Opened {
    fn package(self, translation: Option<Translation>) -> Result<Package> {
        let Self { book, metadata } = self;
        let (mut files, mut payloads) = (Vec::new(), Vec::new());
        for (kind, name) in
            [(KfxSymbol::Bcrawmedia, picture_file as fn(usize) -> String), (KfxSymbol::Bcrawfont, font_file)]
        {
            for (i, entity) in book.of_kind(kind).iter().enumerate() {
                let payload = book.payload(entity)?;
                files.push((name(i), Data::Stored(payloads.len(), payload.length)));
                payloads.push(payload);
            }
        }
        let source = move |number: usize, at: u64, out: &mut [u8]| book.read(&payloads[number], at, out);
        Package::new(&metadata, translation, files, Box::new(source)).context(DAMAGED_MESSAGE)
    }
}

fn fill_title(metadata: &mut Metadata, path: &Path) {
    if metadata.title.is_empty() {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        metadata.title = super::format::split_name(&name).0.to_owned();
    }
}

/// Reads the book's metadata without filling an empty title from the file
/// name (an upload's `.part` file has the wrong one). Fixed-layout books still
/// list with what they say about themselves, and so does a protected one, which
/// says nothing readable; a damaged file fails.
pub fn read_metadata(path: &Path) -> Result<Metadata> {
    let mut book = match Kfx::open(path) {
        Err(e) if e.to_string() == epub::DRM_MESSAGE => {
            return Ok(Metadata { version: Metadata::VERSION, drm_protected: true, ..Metadata::default() });
        }
        book => book?,
    };
    let facts = Facts::read(&mut book)?;
    let mut m = metadata(&mut book, &facts)?;
    ensure!(!translate::reading_order(&mut book)?.is_empty(), DAMAGED_MESSAGE);
    let cover = facts.texts(&book, "cover_image", KfxSymbol::CoverImage).into_iter().next();
    let cover = cover.and_then(|name| book.id(&name));
    m.cover = cover.map(|name| picture(&mut book, name)).transpose()?.flatten().map(|number| number.to_string());
    let (mut counter, mut read) = (epub::TextCounter::default(), 0);
    for_each_text(&mut book, |text| {
        // The counter reads HTML, and this is text.
        text.bytes().chain(*b"\n").for_each(|b| counter.feed(if matches!(b, b'<' | b'&') { b'.' } else { b }));
        read += text.len() as u64;
        read < epub::LENGTH_LIMIT
    })?;
    m.length = counter.finish().min(u32::MAX.into()) as u32;
    Ok(m)
}

/// [`read_metadata`] with an empty title filled from the file name.
pub fn read(path: &Path) -> Result<Metadata> {
    let mut metadata = read_metadata(path)?;
    fill_title(&mut metadata, path);
    Ok(metadata)
}

/// The description as written, usually HTML; `None` when it has no text.
pub fn synopsis(path: &Path) -> Result<Option<String>> {
    let mut book = Kfx::open(path)?;
    let facts = Facts::read(&mut book)?;
    let texts = facts.texts(&book, "description", KfxSymbol::Description);
    Ok(texts.into_iter().find(|s| epub::has_text(s)).map(|s| s.trim().to_owned()))
}

/// Text from the middle of the book (all of a short one), for language
/// detection.
pub fn sample(path: &Path) -> Result<String> {
    let mut book = Kfx::open(path)?;
    let mut total = 0;
    for_each_text(&mut book, |text| {
        total += text.len();
        true
    })?;
    let from = if total > 2 * language::SAMPLE_LIMIT { total / 2 } else { 0 };
    let (mut at, mut sample) = (0, String::new());
    for_each_text(&mut book, |text| {
        if at >= from {
            sample += text;
            sample.push('\n');
        }
        at += text.len();
        sample.len() < language::SAMPLE_LIMIT
    })?;
    sample.truncate(sample.floor_char_boundary(language::SAMPLE_LIMIT));
    Ok(sample)
}

/// Picture number `name` (`Metadata::cover`), refusing one over `limit` bytes.
pub fn cover(path: &Path, name: &str, limit: u64) -> Result<Vec<u8>> {
    let number: usize = name.parse().context("cover number")?;
    let book = Kfx::open(path)?;
    ensure!(is_picture(&book, number)?, "cover image not found");
    let payload = book.payload(&book.of_kind(KfxSymbol::Bcrawmedia)[number])?;
    ensure!(payload.length <= limit, "cover image too large");
    book.bytes(&payload)
}

#[cfg(test)]
mod tests;
