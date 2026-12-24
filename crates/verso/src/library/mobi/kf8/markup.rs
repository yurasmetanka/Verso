//! KF8's HTML as crengine reads it. What differs from an EPUB's is in the
//! tags: links, pictures and styles are named by number (`kindle:…`), and most
//! elements carry marks for Amazon's tools. The text between them stays as it
//! is, byte for byte.
//!
//! A link names a place in the text. crengine wants an element's ID, so the
//! element at that place, or the last one to start before it, gets one.
use super::Text;
use std::collections::HashMap;
use std::io::Write as _;
use std::ops::Range;

/// The file of a picture or font, by its number in the book.
pub fn resource_file(number: u32) -> String {
    format!("p{number}")
}
/// The file of a part after the HTML: a style sheet or a drawing.
pub fn part_file(number: u32) -> String {
    format!("s{number}")
}
fn chapter_file(number: usize) -> String {
    format!("c{number}")
}

/// What a `kindle:` address names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Named {
    Resource(u32),
    Part(u32),
    Place { fragment: u32, offset: u32 },
}

const SCHEME: &[u8] = b"kindle:";
/// The longest ID of the book's own to link to.
const ID_LIMIT: usize = 256;

/// The longest address: `kindle:pos:fid:000A:off:000000001S`, or one with a
/// type after it. Text made of nothing else is searched from every `kindle:`.
const ADDRESS_LIMIT: usize = 128;

/// The address at the start of `text`, and its length: letters, digits and
/// `:?=/+.-`, so it ends at a quote or bracket.
pub fn address(text: &[u8]) -> (Option<Named>, usize) {
    let ends = |b: &u8| !(b.is_ascii_alphanumeric() || b":?=/+.-_%".contains(b));
    let text = &text[..text.len().min(ADDRESS_LIMIT)];
    let end = text.iter().position(ends).unwrap_or(text.len());
    let number = |digits: &[u8]| {
        let digits = digits.split(|b| *b == b'?').next()?;
        std::str::from_utf8(digits).ok().filter(|d| !d.starts_with('+')).and_then(|d| u32::from_str_radix(d, 32).ok())
    };
    let parts: Vec<_> = text[..end].split(|b| *b == b':').collect();
    let named = match parts[..] {
        [_, b"embed", digits, ..] => number(digits).map(Named::Resource),
        [_, b"flow", digits, ..] => number(digits).map(Named::Part),
        [_, b"pos", b"fid", fragment, b"off", offset, ..] => {
            number(fragment).zip(number(offset)).map(|(fragment, offset)| Named::Place { fragment, offset })
        }
        _ => None,
    };
    (named, end)
}

/// Copies `text`, with the addresses in it named by `name`.
fn rename(text: &[u8], out: &mut Vec<u8>, name: impl Fn(Option<Named>) -> String) {
    let mut rest = text;
    while let Some(at) = memchr::memmem::find(rest, SCHEME) {
        let (named, length) = address(&rest[at..]);
        out.extend_from_slice(&rest[..at]);
        out.extend_from_slice(name(named).as_bytes());
        rest = &rest[at + length..];
    }
    out.extend_from_slice(rest);
}
/// `#` for what the book doesn't have: a link that leads nowhere.
fn file_name(named: Option<Named>) -> String {
    match named {
        Some(Named::Resource(number)) => resource_file(number),
        Some(Named::Part(number)) => part_file(number),
        _ => "#".to_owned(),
    }
}
/// A style sheet or drawing with the files it names.
pub fn styles(part: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(part.len());
    rename(part, &mut out, file_name);
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Open,
    Close,
    /// A comment, a declaration.
    Other,
}
#[derive(Debug)]
struct Tag {
    kind: Kind,
    /// From its `<` to after its `>`.
    span: Range<usize>,
    /// Where its name ends.
    name: usize,
}
impl Tag {
    fn is(&self, html: &[u8], name: &[u8]) -> bool {
        let start = self.span.start + 1 + usize::from(self.kind == Kind::Close);
        html[start..self.name].eq_ignore_ascii_case(name)
    }
}

/// The tags of one file, in order.
struct Tags<'a> {
    html: &'a [u8],
    at: usize,
    end: usize,
    /// In an element whose text has no tags: what ends it.
    raw: Option<&'static [u8]>,
}
impl<'a> Tags<'a> {
    fn new(html: &'a [u8], file: &Range<usize>) -> Self {
        Self { html, at: file.start, end: file.end, raw: None }
    }
    fn after(&self, from: usize, what: &[u8]) -> usize {
        memchr::memmem::find(&self.html[from..self.end], what).map_or(self.end, |at| from + at + what.len())
    }
}
impl Iterator for Tags<'_> {
    type Item = Tag;
    fn next(&mut self) -> Option<Tag> {
        loop {
            let start = self.at + memchr::memchr(b'<', &self.html[self.at..self.end])?;
            self.at = start + 1;
            let rest = &self.html[start..self.end];
            let (kind, from) = match rest.get(1)? {
                b'/' => (Kind::Close, 2),
                b'!' | b'?' => (Kind::Other, 1),
                b if b.is_ascii_alphabetic() => (Kind::Open, 1),
                _ => continue,
            };
            if let Some(name) = self.raw {
                if kind != Kind::Close || !rest[2..].get(..name.len())?.eq_ignore_ascii_case(name) {
                    continue;
                }
                self.raw = None;
            }
            let ends = |b: &u8| b.is_ascii_whitespace() || matches!(b, b'>' | b'/');
            let name = start + from + rest[from..].iter().position(ends)?;
            let end = if rest.starts_with(b"<!--") {
                self.after(start, b"-->")
            } else if rest.starts_with(b"<![CDATA[") {
                self.after(start, b"]]>")
            } else {
                // A `>` in a quoted value doesn't end the tag.
                let mut quote = None;
                let end = rest.iter().position(|&b| {
                    match quote {
                        Some(q) if q == b => quote = None,
                        None if b == b'>' => return true,
                        None if matches!(b, b'"' | b'\'') => quote = Some(b),
                        _ => {}
                    }
                    false
                });
                start + end? + 1
            };
            self.at = end;
            let tag = Tag { kind, span: start..end, name: name.min(end) };
            if kind == Kind::Open && self.html[end - 2] != b'/' {
                self.raw = [&b"style"[..], b"script"].into_iter().find(|name| tag.is(self.html, name));
            }
            return Some(tag);
        }
    }
}

/// An attribute: from the space before it to its end, its name and its value.
struct Attribute {
    span: Range<usize>,
    name: Range<usize>,
    value: Range<usize>,
}
/// The attributes of a tag, by their places in `html`.
fn attributes(html: &[u8], tag: &Tag) -> Vec<Attribute> {
    let end = tag.span.end - 1;
    let skip = |mut at: usize, what: &dyn Fn(u8) -> bool| {
        while at < end && what(html[at]) {
            at += 1;
        }
        at
    };
    let space = |b: u8| b.is_ascii_whitespace() || b == b'/';
    let (mut out, mut at) = (Vec::new(), tag.name);
    loop {
        let start = at;
        let name = skip(at, &space);
        if name >= end {
            return out;
        }
        // At least one byte, also of a stray `=`.
        let name = name..skip(name + 1, &|b| !space(b) && b != b'=');
        at = name.end;
        let mut value = at..at;
        if html.get(at) == Some(&b'=') && at < end {
            at += 1;
            if at < end && matches!(html[at], b'"' | b'\'') {
                let quote = html[at];
                value = at + 1..skip(at + 1, &|b| b != quote);
                at = (value.end + 1).min(end);
            } else {
                value = at..skip(at, &|b| !b.is_ascii_whitespace());
                at = value.end;
            }
        }
        out.push(Attribute { span: start..at, name, value });
    }
}

fn own_id<'a>(html: &'a [u8], attributes: &[Attribute]) -> Option<&'a [u8]> {
    let id = attributes.iter().find(|a| html[a.name.clone()].eq_ignore_ascii_case(b"id"))?;
    Some(&html[id.value.clone()])
}

/// How the files of a book link to each other.
pub struct Markup<'a> {
    text: &'a Text,
    /// The `<svg>` element of each part after the HTML that is a drawing.
    drawings: Vec<Option<&'a [u8]>>,
    /// The address of each place a link or the contents list names.
    targets: HashMap<usize, String>,
    /// The IDs to add, by where their tag starts.
    ids: HashMap<usize, String>,
    /// The tag of the last place and its address: many places may share one.
    last: Option<(usize, String)>,
}

impl<'a> Markup<'a> {
    /// Finds the element for every place linked to: those in the text, and
    /// `others`.
    pub fn new(text: &'a Text, others: impl Iterator<Item = usize>) -> Self {
        let linked = memchr::memmem::find_iter(&text.html, SCHEME).filter_map(|at| match address(&text.html[at..]).0 {
            Some(Named::Place { fragment, offset }) => text.place(fragment, offset),
            _ => None,
        });
        let mut places: Vec<_> = linked.chain(others).collect();
        places.sort_unstable();
        places.dedup();
        let drawings = text.others.iter().map(|part| drawing(part)).collect();
        let mut markup = Self { text, drawings, targets: HashMap::new(), ids: HashMap::new(), last: None };
        let mut places = places.into_iter().peekable();
        for (chapter, file) in text.files.iter().enumerate() {
            let own = std::iter::from_fn(|| places.next_if(|place| *place < file.end));
            markup.find(chapter, file, own.collect());
        }
        markup
    }

    /// The elements for `places`, which are in order and in this file.
    fn find(&mut self, chapter: usize, file: &Range<usize>, places: Vec<usize>) {
        let html = &self.text.html;
        let mut places = places.into_iter().peekable();
        // The last element to start, once inside the body.
        let (mut inside, mut last): (bool, Option<Tag>) = (false, None);
        let mut text_start = file.start;
        for tag in Tags::new(html, file) {
            if places.peek().is_none() {
                return;
            }
            // Only spaces before a tag: the place is the tag's.
            let blank = html[text_start..tag.span.start].iter().rev().take_while(|b| b.is_ascii_whitespace()).count();
            text_start = tag.span.end;
            let own = tag.kind == Kind::Open && inside;
            inside |= tag.is(html, b"body");
            let before = if own { tag.span.start - blank } else { tag.span.end };
            while let Some(place) = places.next_if(|place| *place < before) {
                self.set(chapter, place, last.as_ref());
            }
            if own {
                while let Some(place) = places.next_if(|place| *place < tag.span.end) {
                    self.set(chapter, place, Some(&tag));
                }
                last = Some(tag);
            }
        }
        for place in places {
            self.set(chapter, place, last.as_ref());
        }
    }
    fn set(&mut self, chapter: usize, place: usize, tag: Option<&Tag>) {
        let file = chapter_file(chapter);
        let target = match (tag, &self.last) {
            (None, _) => file,
            (Some(tag), Some((start, target))) if *start == tag.span.start => target.clone(),
            (Some(tag), _) => {
                let html = &self.text.html;
                let id = match own_id(html, &attributes(html, tag)) {
                    Some(id) => String::from_utf8_lossy(id).into_owned(),
                    None => self.ids.entry(tag.span.start).or_insert(format!("verso-{}", tag.span.start)).clone(),
                };
                let odd = |c: char| c.is_whitespace() || "\"'<>&#%\u{FFFD}".contains(c);
                // An ID that can't go in an address: the chapter will do.
                let usable = (1..=ID_LIMIT).contains(&id.len()) && !id.contains(odd);
                let target = if usable { format!("{file}#{id}") } else { file };
                self.last = Some((tag.span.start, target.clone()));
                target
            }
        };
        self.targets.insert(place, target);
    }

    /// The address of a place given to [`Self::new`]; the book's start for one
    /// that isn't in any file.
    pub fn target(&self, place: usize) -> &str {
        self.targets.get(&place).map_or("c0", String::as_str)
    }
    fn name(&self, named: Option<Named>) -> String {
        match named {
            Some(Named::Place { fragment, offset }) => {
                let place = self.text.place(fragment, offset);
                place.and_then(|place| self.targets.get(&place)).cloned().unwrap_or_else(|| "#".to_owned())
            }
            named => file_name(named),
        }
    }

    /// One file for crengine, without its XML declaration. Adds the length of
    /// the drawings put in it to `drawn`.
    pub fn file(&self, file: Range<usize>, drawn: &mut usize) -> Vec<u8> {
        let html = &self.text.html;
        let mut out = Vec::with_capacity(file.len());
        let mut at = file.start;
        let mut style = false;
        for tag in Tags::new(html, &file) {
            let text = &html[at..tag.span.start];
            if std::mem::take(&mut style) {
                rename(text, &mut out, file_name);
            } else {
                out.extend_from_slice(text);
            }
            at = tag.span.end;
            match tag.kind {
                Kind::Open => {
                    style = tag.is(html, b"style");
                    self.tag(&tag, &mut out, drawn);
                }
                Kind::Other if html[tag.span.clone()].starts_with(b"<?xml") => {}
                _ => out.extend_from_slice(&html[tag.span]),
            }
        }
        out.extend_from_slice(&html[at..file.end]);
        out
    }

    fn tag(&self, tag: &Tag, out: &mut Vec<u8>, drawn: &mut usize) {
        let html = &self.text.html;
        let attributes = attributes(html, tag);
        let named = |a: &Attribute, name: &[u8]| html[a.name.clone()].eq_ignore_ascii_case(name);
        let added = self.ids.get(&tag.span.start);
        if tag.is(html, b"img")
            && let Some(source) = attributes.iter().find(|a| named(a, b"src"))
            && let (Some(Named::Part(number)), _) = address(&html[source.value.clone()])
            && let Some(&Some(drawing)) = (number as usize).checked_sub(1).and_then(|part| self.drawings.get(part))
        {
            // The picture's ID stays, for what links to it.
            if let Some(id) = added.map(|id| id.as_bytes()).or_else(|| own_id(html, &attributes)) {
                out.extend_from_slice(&[b"<span id=\"", id, b"\"></span>"].concat());
            }
            *drawn += drawing.len();
            // The caller refuses a book that repeats them without end.
            if *drawn <= super::TEXT_LIMIT {
                rename(drawing, out, file_name);
            }
            return;
        }
        out.extend_from_slice(&html[tag.span.start..tag.name]);
        if let Some(id) = added {
            let _ = write!(out, " id=\"{id}\"");
        }
        // Amazon's tools move a page break out of the style, where their
        // reader looks for it.
        let page_break = attributes.iter().find(|a| named(a, b"data-AmznPageBreak")).map(|a| &html[a.value.clone()]);
        let mut page_break = page_break.filter(|value| value.iter().all(|b| b.is_ascii_alphabetic() || *b == b'-'));
        if !attributes.iter().any(|a| named(a, b"style"))
            && let Some(value) = page_break.take()
        {
            out.extend_from_slice(b" style=\"page-break-after:");
            out.extend_from_slice(value);
            out.push(b'"');
        }
        let mut at = tag.name;
        for attribute in &attributes {
            at = attribute.span.end;
            let name = &html[attribute.name.clone()];
            if named(attribute, b"aid") || name.get(..9).is_some_and(|n| n.eq_ignore_ascii_case(b"data-Amzn")) {
                continue;
            }
            out.extend_from_slice(&html[attribute.span.start..attribute.value.start]);
            if named(attribute, b"style")
                && let Some(value) = page_break.take()
            {
                out.extend_from_slice(b"page-break-after:");
                out.extend_from_slice(value);
                out.push(b';');
            }
            rename(&html[attribute.value.clone()], out, |named| self.name(named));
            out.extend_from_slice(&html[attribute.value.end..attribute.span.end]);
        }
        out.extend_from_slice(&html[at..tag.span.end]);
    }
}

fn drawing(part: &[u8]) -> Option<&[u8]> {
    let start = memchr::memmem::find(part, b"<svg")?;
    let end = memchr::memmem::rfind(part, b"</svg>")? + b"</svg>".len();
    part.get(start..end)
}
