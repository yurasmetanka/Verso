//! The user guide (`docs/user-guide.md`), which Help opens: its chapters, their
//! parts, and the text of one of them at a time (`screens/settings/guide.rs`
//! shows them). The whole file is only searched for headings, line by line;
//! Markdown is read for the part that is opened.
//!
//! GitHub shows the same file, so what isn't for every device is marked in it
//! with comments, which GitHub doesn't show: `<!-- only:kobo -->` … `<!-- end -->`
//! around lines, or inside one. [`Device::has`] knows the names. `web` is for
//! GitHub alone. A mark in the middle of a paragraph must not start its line:
//! GitHub would end the paragraph there.
//!
//! What the file keeps to, so that this is enough to read it (the tests check):
//! `##` is a chapter and `###` a part of it, with no smaller headings; a chapter
//! has either parts or a text of its own, and no two headings have the same name.
use std::ops::Range;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use pulldown_cmark::{Event, Tag, TagEnd};

use crate::gfx::{ColorMode, SpanStyle, StyledSpan};
use crate::screens::release_notes::Kind;
use crate::store::Store;

/// The id under which earlier versions kept the reading state of the guide,
/// which they opened as a book.
const BOOK: &str = "user-guide";

/// Where the installed guide is: in the `app` component under the install
/// root, or the repository's own in the simulator and tests.
fn path() -> PathBuf {
    match &crate::platform::storage::paths().install_root {
        Some(root) => root.join("verso/guide/user-guide.md"),
        None => PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/user-guide.md")),
    }
}

/// Removes what earlier versions left of the guide as a book: where it was
/// read, and its layouts in `cache`. For the start, before the book engine
/// lists its cache. The state goes last, as it says that there is something to
/// remove. Notes made in the guide stay in `annotations/`: they are the
/// reader's own.
pub fn forget_book(store: &Store, cache: Option<&Path>) {
    if !store.has_book(BOOK) {
        return;
    }
    for entry in cache.and_then(|dir| std::fs::read_dir(dir).ok()).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let layout = name.to_str().is_some_and(|n| n.starts_with("user-guide.md.") && n.ends_with(".cr3"));
        if layout && let Err(e) = std::fs::remove_file(entry.path()) {
            log::warn!("removing a layout of the user guide: {e}");
        }
    }
    if let Err(e) = store.remove_book(BOOK) {
        log::warn!("removing where the user guide was read: {e:#}");
    }
}

/// What the guide's marks ask about.
#[derive(Clone, Copy, Debug, Default)]
pub struct Device {
    /// Or a Tolino, which is one inside.
    pub kobo: bool,
    pub page_buttons: bool,
    pub auto_rotate: bool,
    pub color: bool,
    /// Taps on the frame are felt.
    pub frame_tap: bool,
}

impl Device {
    /// The one Verso runs on, as Settings knows it when it leaves out a row.
    pub fn of(store: &Store) -> Self {
        Self {
            kobo: crate::platform::device_name() != "Kindle",
            page_buttons: store.has_page_buttons(),
            auto_rotate: store.has_accelerometer(),
            color: store.color_mode() == ColorMode::Color32,
            frame_tap: store.has_frame_tap(),
        }
    }

    /// Whether what is marked `only:<name>` is for it; None for no such name.
    fn has(self, name: &str) -> Option<bool> {
        Some(match name {
            "web" => false,
            "kobo" => self.kobo,
            "page-buttons" => self.page_buttons,
            "auto-rotate" => self.auto_rotate,
            "color" => self.color,
            "frame-tap" => self.frame_tap,
            _ => return None,
        })
    }
}

/// `text` without the marks, and without what they keep from this device.
fn for_device(text: &str, device: Device) -> String {
    let mut out = String::with_capacity(text.len());
    // Whether what is inside each open mark shows.
    let mut open: Vec<bool> = Vec::new();
    for line in text.split_inclusive('\n') {
        let (start, mut rest, mut marked) = (out.len(), line, false);
        while let Some((before, mark, after)) = next_mark(rest) {
            if open.iter().all(|&shows| shows) {
                out.push_str(before);
            }
            match mark {
                Some(name) => open.push(device.has(name).unwrap_or(true)),
                None => drop(open.pop()),
            }
            (rest, marked) = (after, true);
        }
        if open.iter().all(|&shows| shows) {
            out.push_str(rest);
        }
        // A line of marks alone isn't an empty line, which would end a list. The
        // end of a line that began before a mark stays.
        let whole = start == 0 || out[..start].ends_with('\n');
        if marked && whole && out[start..].trim().is_empty() {
            out.truncate(start);
        }
    }
    out
}

/// The first mark in `line` (Some with its name, None for an end), with what is
/// before and after it.
fn next_mark(line: &str) -> Option<(&str, Option<&str>, &str)> {
    let mut from = 0;
    loop {
        let at = from + line[from..].find("<!--")?;
        let end = at + line[at..].find("-->")?;
        let (inside, after) = (line[at + 4..end].trim(), &line[end + 3..]);
        match inside.strip_prefix("only:") {
            Some(name) => return Some((&line[..at], Some(name), after)),
            None if inside == "end" => return Some((&line[..at], None, after)),
            None => from = end + 3,
        }
    }
}

/// A chapter, or a part of one.
#[derive(Debug, Default)]
pub struct Section {
    pub title: String,
    /// What a link to it says, as on GitHub.
    pub slug: String,
    /// Its text below the heading, as Markdown.
    text: String,
    /// In a chapter that is divided.
    pub parts: Vec<Section>,
}

impl Section {
    fn new(title: &str) -> Self {
        let title = title.trim().to_owned();
        Self { slug: crate::markdown::heading_slug(&title), title, ..Self::default() }
    }

    fn is_empty(&self) -> bool {
        self.parts.is_empty() && self.text.trim().is_empty()
    }

    /// Its text, piece by piece. A link that `leads` nowhere here is only its
    /// words.
    pub fn items(&self, leads: &dyn Fn(&str) -> bool) -> Vec<Item> {
        items(&self.text, leads)
    }
}

/// The guide as one device shows it.
pub struct Guide {
    pub chapters: Vec<Section>,
}

impl Guide {
    pub fn read(device: Device) -> Result<Self> {
        let started = std::time::Instant::now();
        let path = path();
        let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let guide = Self::of(&text, device);
        log::debug!("user guide read in {:?}: {} chapters", started.elapsed(), guide.chapters.len());
        Ok(guide)
    }

    fn of(text: &str, device: Device) -> Self {
        let mut chapters: Vec<Section> = Vec::new();
        let mut code = false;
        for line in for_device(text, device).split_inclusive('\n') {
            code ^= line.trim_start().starts_with("```");
            if !code && let Some(title) = line.strip_prefix("## ") {
                chapters.push(Section::new(title));
                continue;
            }
            // What is before the first chapter says what the guide is.
            let Some(chapter) = chapters.last_mut() else { continue };
            if !code && let Some(title) = line.strip_prefix("### ") {
                chapter.parts.push(Section::new(title));
                continue;
            }
            let section = match chapter.parts.last_mut() {
                Some(part) => part,
                None => chapter,
            };
            section.text.push_str(line);
        }
        for chapter in &mut chapters {
            chapter.parts.retain(|part| !part.is_empty());
        }
        chapters.retain(|chapter| !chapter.is_empty());
        Self { chapters }
    }

    /// What a link to `slug` opens: a chapter, or a part with its chapter.
    pub fn find(&self, slug: &str) -> Option<(&Section, Option<&Section>)> {
        self.chapters.iter().find_map(|chapter| {
            if chapter.slug == slug {
                return Some((chapter, None));
            }
            chapter.parts.iter().find(|part| part.slug == slug).map(|part| (part, Some(chapter)))
        })
    }
}

/// A paragraph or a list item.
#[derive(Debug)]
pub struct Item {
    pub kind: Kind,
    /// How many lists it is in.
    pub depth: usize,
    pub text: String,
    pub spans: Vec<StyledSpan>,
    /// The parts of the text that lead elsewhere in the guide, and where.
    pub links: Vec<(Range<usize>, String)>,
}

/// Reads `text`. What has no place in a column of words is said in other ways:
/// a table is a list, each row an item that starts with its first cell in bold,
/// and a picture is its description. Links out of the guide are only their
/// words, as there is no browser to open them.
fn items(text: &str, leads: &dyn Fn(&str) -> bool) -> Vec<Item> {
    let mut out = Items::default();
    for event in crate::markdown::events(text) {
        out.take(event, leads);
    }
    out.done
}

#[derive(Default)]
struct Items {
    done: Vec<Item>,
    open: Option<Item>,
    /// The lists it is in, each with its next number if it counts.
    lists: Vec<Option<u64>>,
    /// The first words of a list item start it.
    starts: bool,
    bold: usize,
    italic: usize,
    /// The link being read: where its words start, and where it leads.
    link: Option<(usize, String)>,
    /// The cell of a table's row; None in its head, which isn't shown.
    cell: Option<usize>,
    in_head: bool,
}

impl Items {
    fn take(&mut self, event: Event, leads: &dyn Fn(&str) -> bool) {
        match event {
            Event::Start(Tag::Paragraph | Tag::CodeBlock(_)) => self.start_text(),
            Event::Start(Tag::List(first)) => {
                self.finish();
                self.lists.push(first);
            }
            Event::End(TagEnd::List(_)) => {
                self.finish();
                self.lists.pop();
            }
            Event::Start(Tag::Item) => self.starts = true,
            Event::End(TagEnd::Paragraph | TagEnd::CodeBlock | TagEnd::Item) => self.finish(),
            Event::Start(Tag::Strong) => self.bold += 1,
            Event::End(TagEnd::Strong) => self.bold -= 1,
            Event::Start(Tag::Emphasis) => self.italic += 1,
            Event::End(TagEnd::Emphasis) => self.italic -= 1,
            Event::Start(Tag::Link { dest_url, .. }) => {
                if let Some(slug) = dest_url.strip_prefix('#').filter(|slug| leads(slug)) {
                    self.start_text();
                    self.link = self.open.as_ref().map(|item| (item.text.len(), slug.to_owned()));
                }
            }
            Event::End(TagEnd::Link) => {
                if let (Some((from, slug)), Some(item)) = (self.link.take(), &mut self.open)
                    && from < item.text.len()
                {
                    item.links.push((from..item.text.len(), slug));
                }
            }
            Event::Start(Tag::TableHead) => self.in_head = true,
            Event::End(TagEnd::TableHead) => self.in_head = false,
            Event::Start(Tag::TableRow) => {
                self.start(Kind::Bullet);
                self.cell = Some(0);
            }
            Event::End(TagEnd::TableRow) => {
                self.finish();
                self.cell = None;
            }
            Event::Start(Tag::TableCell) if !self.in_head => match self.cell {
                Some(0) => self.bold += 1,
                Some(cell) => self.write(if cell == 1 { ": " } else { "; " }),
                None => {}
            },
            Event::End(TagEnd::TableCell) if !self.in_head => {
                if self.cell == Some(0) {
                    self.bold -= 1;
                }
                self.cell = self.cell.map(|cell| cell + 1);
            }
            Event::Text(words) | Event::Code(words) => self.write(&words),
            Event::SoftBreak => self.write(" "),
            Event::HardBreak => self.write("\n"),
            _ => {}
        }
    }

    fn start(&mut self, kind: Kind) {
        self.finish();
        let depth = self.lists.len() + usize::from(kind == Kind::Bullet && self.lists.is_empty());
        self.open = Some(Item { kind, depth, text: String::new(), spans: Vec::new(), links: Vec::new() });
    }

    /// A paragraph, or the first of a list item, unless one is open.
    fn start_text(&mut self) {
        if self.open.is_some() {
            return;
        }
        if !std::mem::take(&mut self.starts) {
            return self.start(Kind::Paragraph);
        }
        match self.lists.last_mut() {
            Some(Some(number)) => {
                let text = format!("{number}. ");
                *number += 1;
                self.start(Kind::Step);
                self.write(&text);
            }
            _ => self.start(Kind::Bullet),
        }
    }

    fn write(&mut self, words: &str) {
        if self.in_head {
            return;
        }
        self.start_text();
        let Some(item) = &mut self.open else { return };
        let from = item.text.len();
        item.text.push_str(words);
        let styles = [
            (self.bold > 0, SpanStyle::BOLD),
            (self.italic > 0, SpanStyle::ITALIC),
            (self.link.is_some(), SpanStyle::UNDERLINE),
        ];
        let style = styles.into_iter().filter(|(on, _)| *on).fold(SpanStyle::default(), |all, (_, one)| all.union(one));
        if style == SpanStyle::default() || words.is_empty() {
            return;
        }
        match item.spans.last_mut() {
            Some(last) if last.bytes.end == from && last.style == style => last.bytes.end = item.text.len(),
            _ => item.spans.push(StyledSpan { bytes: from..item.text.len(), style }),
        }
    }

    fn finish(&mut self) {
        if let Some(mut item) = self.open.take() {
            // A code block ends with an empty line.
            item.text.truncate(item.text.trim_end().len());
            if !item.text.is_empty() {
                self.done.push(item);
            }
        }
    }
}

#[cfg(test)]
mod tests;
