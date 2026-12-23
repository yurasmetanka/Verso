//! KFX text to XHTML. boko turns one storyline into HTML and CSS; the work
//! here is to give it whole storylines and to check that no text gets lost.
//!
//! boko reads a section's first page template only, and ignores stories nested
//! in stories, shared structures (`$608`), text written straight into an
//! element, and ruby. So each section is rewritten first as one plain
//! storyline. Text lives apart from the storylines, in numbered lists: every
//! string boko asks for is ticked off, a missing one makes the book damaged,
//! and any left over is added at the end of the book.
use super::container::Kfx;
use super::{DAMAGED_MESSAGE, INCOMPLETE_MESSAGE, sym};
use crate::library::squash;
use anyhow::{Context, Result, ensure};
use boko::export::{GlobalStylePool, escape_xml, generate_css, synthesize_xhtml_document_with_class_list};
use boko::kfx::ion::IonValue;
use boko::kfx::storyline::parse_storyline_to_ir;
use boko::kfx::symbols::KfxSymbol;
use boko::{Chapter, Node, Role};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

/// How deep elements and stories may nest. Real books stay under 30.
const DEPTH_LIMIT: usize = 120;
/// The most elements one section may grow to, so stories that repeat others
/// can't fill the memory.
const ELEMENT_LIMIT: usize = 2_000_000;
/// The name boko sees for text written straight into an element.
const INLINE: &str = "\u{1}inline";
/// What links to a place in the book hold until every section is read.
const LINK: &str = "href=\"kfx:";
const LEFT_OVER: &str = "Text without a place in the book";
const PICTURE: &str = "[Picture]";
const FORMULA: &str = "[Formula]";
const CENTER: &str = "\u{1}center";
const RIGHT: &str = "\u{1}right";
/// How boko writes the line height KFX gives text that has none.
const DEFAULT_LINE_HEIGHT: &str = "line-height: 1.2em; ";

type Fields = Vec<(u64, IonValue)>;

/// The book as the files of an EPUB.
#[derive(Default)]
pub struct Translation {
    /// Each has its styles in its head, which crengine saves with the text. A
    /// linked stylesheet is read again for every new layout, and a book opened
    /// from its saved layout has none to read.
    pub chapters: Vec<String>,
    pub toc: Vec<TocEntry>,
}
pub struct TocEntry {
    pub label: String,
    /// `c3#1234`, always a chapter there is.
    pub target: String,
    pub children: Vec<TocEntry>,
}

/// The book's text: numbered lists of strings by name.
#[derive(Default)]
struct Texts {
    lists: HashMap<String, Vec<(String, Use)>>,
    /// The lists in the file's order.
    order: Vec<String>,
    inline: Vec<String>,
    missing: usize,
}
#[derive(Clone, Copy, PartialEq)]
enum Use {
    Unused,
    /// A description or formula source, which isn't shown.
    Hidden,
    Placed,
}
impl Texts {
    fn load(book: &mut Kfx) -> Result<Self> {
        let mut texts = Self::default();
        for entity in book.of_kind(KfxSymbol::Content) {
            let value = book.value(&entity)?;
            let strings = match field(&value, KfxSymbol::ContentList) {
                Some(IonValue::List(items)) => items.iter().map(|s| (string(s).to_owned(), Use::Unused)).collect(),
                _ => Vec::new(),
            };
            let name = book.name(entity.name).to_owned();
            if !texts.lists.contains_key(&name) {
                texts.order.push(name.clone());
                texts.lists.insert(name, strings);
            }
        }
        Ok(texts)
    }
    fn get(&mut self, name: &str, index: usize) -> Option<String> {
        if name == INLINE {
            return self.inline.get(index).cloned();
        }
        match self.lists.get_mut(name).and_then(|list| list.get_mut(index)) {
            Some((text, used)) => {
                *used = Use::Placed;
                Some(text.clone())
            }
            None => {
                self.missing += 1;
                None
            }
        }
    }
    fn hide(&mut self, name: &str, index: usize) {
        if let Some((_, used @ Use::Unused)) = self.lists.get_mut(name).and_then(|list| list.get_mut(index)) {
            *used = Use::Hidden;
        }
    }
    /// The strings no section showed.
    fn left_over(&self) -> Vec<&str> {
        self.order
            .iter()
            .flat_map(|name| &self.lists[name])
            .filter(|(text, used)| *used == Use::Unused && !text.trim().is_empty())
            .map(|(text, _)| text.as_str())
            .collect()
    }
}

struct Translator<'a> {
    book: &'a mut Kfx,
    texts: Texts,
    styles: HashMap<String, Fields>,
    /// Links by name: to the web, and to an element's number.
    web: HashMap<String, String>,
    places: HashMap<String, i64>,
    /// The chapter each element number is in.
    positions: HashMap<i64, usize>,
    /// Elements that flow with the text around them.
    inline: HashSet<i64>,
    /// Footnotes, by element number, and the links that lead to them.
    notes: HashMap<i64, &'static str>,
    note_links: HashSet<String>,
    /// The stories being read, to notice one that contains itself.
    stack: Vec<u64>,
    chapter: usize,
    elements: usize,
}

pub fn translate(book: &mut Kfx, title: &str) -> Result<Translation> {
    let texts = Texts::load(book)?;
    let mut t = Translator {
        styles: styles(book)?,
        texts,
        web: HashMap::new(),
        places: HashMap::new(),
        positions: HashMap::new(),
        inline: HashSet::new(),
        notes: HashMap::new(),
        note_links: HashSet::new(),
        stack: Vec::new(),
        chapter: 0,
        elements: 0,
        book,
    };
    t.anchors()?;
    let mut pool = GlobalStylePool::new();
    let mut used = Vec::new();
    let mut out = Translation::default();
    let mut ids = HashSet::new();
    for section in t.sections()? {
        t.chapter = out.chapters.len();
        t.elements = 0;
        let Some(storyline) = t.section(section)? else { continue };
        let Translator { book, texts, styles, web, .. } = &mut t;
        let mut chapter =
            parse_storyline_to_ir(&storyline, &book.symbols, Some(web), Some(styles), |name, i| texts.get(name, i));
        drop(storyline);
        ensure!(t.texts.missing == 0, INCOMPLETE_MESSAGE);
        t.texts.inline.clear();
        t.finish(&mut chapter, &mut ids)?;

        pool.merge(t.chapter, &chapter);
        let classes: Vec<Option<String>> = chapter
            .styles
            .iter()
            .map(|(id, _)| pool.remap(t.chapter, id))
            .map(|id| pool.pool().get(id).is_some_and(|s| !s.is_default()).then(|| format!("c{}", id.0)))
            .collect();
        let classes: Vec<Option<&str>> = classes.iter().map(Option::as_deref).collect();
        out.chapters.push(synthesize_xhtml_document_with_class_list(&chapter, &classes, title, None).body);
        used.push(chapter.styles.iter().map(|(id, _)| pool.remap(t.chapter, id)).collect::<Vec<_>>());
    }
    let mut fonts = String::new();
    t.fonts(&mut fonts)?;
    for (chapter, used) in out.chapters.iter_mut().zip(used) {
        // KFX states its default line height in every style, which would stop
        // the reader's own from applying.
        let css = generate_css(pool.pool(), &used).stylesheet.replace(DEFAULT_LINE_HEIGHT, "");
        add_styles(chapter, &fonts, &css);
    }
    t.add_left_over(&mut out);
    ensure!(!out.chapters.is_empty(), DAMAGED_MESSAGE);

    let positions = std::mem::take(&mut t.positions);
    let target = |eid: i64| {
        let chapter = *positions.get(&eid)?;
        Some(if ids.contains(&eid) { format!("c{chapter}#{eid}") } else { format!("c{chapter}") })
    };
    for chapter in &mut out.chapters {
        if chapter.contains(LINK) {
            *chapter = resolve_links(chapter, target);
        }
    }
    out.toc = t.contents(target)?;
    Ok(out)
}

/// Puts a chapter's rules in its head. Font names can hold what would end the
/// element there; both the font and its uses change alike.
fn add_styles(chapter: &mut String, fonts: &str, css: &str) {
    if let Some(at) = chapter.find("</head>") {
        let rules = format!("{fonts}{css}").replace(['<', '&'], "_");
        chapter.insert_str(at, &format!("  <style type=\"text/css\">\n{rules}</style>\n"));
    }
}

/// The value of `kind` in a struct, annotated or not.
pub fn field(value: &IonValue, kind: KfxSymbol) -> Option<&IonValue> {
    value.unwrap_annotated().get(sym(kind))
}
pub fn string(value: &IonValue) -> &str {
    value.unwrap_annotated().as_string().unwrap_or_default()
}
pub fn list(value: Option<&IonValue>) -> &[IonValue] {
    value.and_then(|v| v.unwrap_annotated().as_list()).unwrap_or_default()
}
fn take(fields: &mut Fields, kind: KfxSymbol) -> Option<IonValue> {
    let at = fields.iter().position(|(key, _)| *key == sym(kind))?;
    Some(fields.remove(at).1)
}
fn is(value: Option<&IonValue>, kind: KfxSymbol) -> bool {
    value.and_then(IonValue::as_symbol) == Some(sym(kind))
}
/// A symbol's or string's text.
pub fn text_of(book: &Kfx, value: &IonValue) -> Option<String> {
    match value.unwrap_annotated() {
        IonValue::Symbol(id) => Some(book.name(*id).to_owned()),
        IonValue::String(s) => Some(s.clone()),
        _ => None,
    }
}
/// A reference to a string: a list's name and the number in it.
fn text_ref(book: &Kfx, value: &IonValue) -> Option<(String, usize)> {
    let name = text_of(book, field(value, KfxSymbol::Name)?)?;
    Some((name, usize::try_from(field(value, KfxSymbol::Index)?.as_int()?).ok()?))
}
fn position(value: Option<&IonValue>) -> Option<i64> {
    field(value?, KfxSymbol::Id)?.as_int()
}

fn styles(book: &mut Kfx) -> Result<HashMap<String, Fields>> {
    let aligned = |to| vec![(sym(KfxSymbol::TextAlignment), IonValue::Symbol(sym(to)))];
    let mut styles =
        HashMap::from([(CENTER.to_owned(), aligned(KfxSymbol::Center)), (RIGHT.to_owned(), aligned(KfxSymbol::Right))]);
    for entity in book.of_kind(KfxSymbol::Style) {
        if let IonValue::Struct(fields) = book.value(&entity)? {
            styles.insert(book.name(entity.name).to_owned(), fields);
        }
    }
    Ok(styles)
}

/// The sections of the reading order: the default one, then any it leaves out.
pub fn reading_order(book: &mut Kfx) -> Result<Vec<u64>> {
    let mut sections = Vec::new();
    for kind in [KfxSymbol::DocumentData, KfxSymbol::Metadata] {
        let Some(data) = book.only(kind)? else { continue };
        let mut orders: Vec<_> = list(field(&data, KfxSymbol::ReadingOrders)).iter().collect();
        let name = |order| field(order, KfxSymbol::ReadingOrderName).and_then(|v| text_of(book, v));
        orders.sort_by_key(|order| name(order).as_deref() != Some("default"));
        let mut seen = HashSet::new();
        for section in orders.iter().flat_map(|order| list(field(order, KfxSymbol::Sections))) {
            if let Some(id) = section.as_symbol()
                && seen.insert(id)
            {
                sections.push(id);
            }
        }
        if !sections.is_empty() {
            break;
        }
    }
    Ok(sections)
}

impl Translator<'_> {
    fn sections(&mut self) -> Result<Vec<u64>> {
        let sections = reading_order(self.book)?;
        ensure!(!sections.is_empty(), DAMAGED_MESSAGE);
        Ok(sections)
    }

    fn anchors(&mut self) -> Result<()> {
        for entity in self.book.of_kind(KfxSymbol::Anchor) {
            let value = self.book.value(&entity)?;
            let name = self.book.name(entity.name).to_owned();
            if let Some(uri) = field(&value, KfxSymbol::Uri) {
                self.web.insert(name, string(uri).to_owned());
            } else if let Some(eid) = position(field(&value, KfxSymbol::Position)) {
                self.places.insert(name, eid);
            }
        }
        Ok(())
    }

    /// One section as a storyline: the last page template, which is the one
    /// without conditions, then any others.
    fn section(&mut self, name: u64) -> Result<Option<IonValue>> {
        let section = self.book.load(KfxSymbol::Section, name)?.context(INCOMPLETE_MESSAGE)?;
        let mut templates = list(field(&section, KfxSymbol::PageTemplates)).to_vec();
        if templates.is_empty() {
            return Ok(None);
        }
        templates.rotate_right(1);
        let mut items = Vec::new();
        for template in templates {
            let Some(IonValue::Struct(fields)) = self.element(template, 0)? else { continue };
            if fields.iter().any(|(key, value)| *key == sym(KfxSymbol::Type) && is(Some(value), KfxSymbol::Image)) {
                items.push(IonValue::Struct(fields));
                continue;
            }
            // A template's size and layout are the page's, not the text's. One
            // that fits its content to the page holds a cover.
            let fits = fields.iter().any(|(k, v)| *k == sym(KfxSymbol::Layout) && is(Some(v), KfxSymbol::ScaleFit));
            let kept = [KfxSymbol::Id, KfxSymbol::Content, KfxSymbol::ContentList, KfxSymbol::StyleEvents];
            let mut item: Fields =
                fields.into_iter().filter(|(key, _)| kept.iter().any(|&kind| sym(kind) == *key)).collect();
            item.push((sym(KfxSymbol::Type), IonValue::Symbol(sym(KfxSymbol::Container))));
            if fits {
                item.push((sym(KfxSymbol::Style), IonValue::String(CENTER.to_owned())));
            }
            items.push(IonValue::Struct(item));
        }
        Ok(Some(IonValue::Struct(vec![(sym(KfxSymbol::ContentList), IonValue::List(items))])))
    }

    /// One item of a content list with everything it refers to in place.
    fn element(&mut self, value: IonValue, depth: usize) -> Result<Option<IonValue>> {
        self.elements += 1;
        ensure!(depth <= DEPTH_LIMIT && self.elements <= ELEMENT_LIMIT, DAMAGED_MESSAGE);
        let mut fields = match value {
            IonValue::Annotated(_, inner) => return self.element(*inner, depth + 1),
            IonValue::Symbol(name) => {
                let shared = self.book.load(KfxSymbol::Structure, name)?.context(INCOMPLETE_MESSAGE)?;
                return self.element(shared, depth + 1);
            }
            IonValue::String(_) => return Ok(Some(value)),
            IonValue::Struct(fields) => fields,
            _ => return Ok(None),
        };
        let get = |fields: &Fields, kind| fields.iter().find(|(key, _)| *key == sym(kind)).map(|(_, v)| v.clone());
        if let Some(eid) = get(&fields, KfxSymbol::Id).and_then(|v| v.as_int()) {
            self.positions.entry(eid).or_insert(self.chapter);
            if is(get(&fields, KfxSymbol::Render).as_ref(), KfxSymbol::Inline) {
                self.inline.insert(eid);
            }
            let class = get(&fields, KfxSymbol::YjClassification).and_then(|v| v.as_symbol());
            let note = [
                (KfxSymbol::Footnote, "footnote"),
                (KfxSymbol::YjChapternote, "endnote"),
                (KfxSymbol::YjEndnote, "endnote"),
            ];
            if let Some((_, note)) = note.iter().find(|(kind, _)| class == Some(sym(*kind))) {
                self.notes.insert(eid, note);
            }
        }
        for event in list(get(&fields, KfxSymbol::StyleEvents).as_ref()) {
            if is(field(event, KfxSymbol::YjDisplay), KfxSymbol::YjNote) {
                self.note_links.extend(field(event, KfxSymbol::LinkTo).and_then(|link| text_of(self.book, link)));
            }
        }
        // How many columns and rows a cell takes, which boko reads only from
        // the cell itself.
        let style = get(&fields, KfxSymbol::Style).and_then(|name| text_of(self.book, &name));
        for (key, value) in style.and_then(|name| self.styles.get(&name)).into_iter().flatten() {
            let span = [KfxSymbol::TableColumnSpan, KfxSymbol::TableRowSpan].iter().any(|&kind| sym(kind) == *key);
            if span && fields.iter().all(|(known, _)| known != key) {
                fields.push((*key, value.clone()));
            }
        }
        if let Some(notes) = get(&fields, KfxSymbol::Annotations) {
            self.hide_references(&notes, depth)?;
        }
        // boko leaves out a formula with neither MathML it can read nor a
        // description.
        if is(get(&fields, KfxSymbol::YjClassification).as_ref(), KfxSymbol::Math) && !self.readable_formula(&fields) {
            let text = self.plain(&IonValue::Struct(fields.clone()), depth)?;
            let text = if text.trim().is_empty() { FORMULA.to_owned() } else { text };
            let kept = [KfxSymbol::Id, KfxSymbol::Style, KfxSymbol::Render];
            fields.retain(|(key, _)| kept.iter().any(|&kind| sym(kind) == *key));
            fields.push((sym(KfxSymbol::Type), IonValue::Symbol(sym(KfxSymbol::Text))));
            fields.push((sym(KfxSymbol::Content), IonValue::String(text)));
        }
        if let Some(content) = take(&mut fields, KfxSymbol::Content) {
            let content = self.content(content, &mut fields)?;
            fields.push((sym(KfxSymbol::Content), content));
        }

        let mut children = Vec::new();
        if let Some(IonValue::List(items)) = take(&mut fields, KfxSymbol::ContentList) {
            for item in items {
                children.extend(self.element(item, depth + 1)?);
            }
        }
        if let Some(story) = take(&mut fields, KfxSymbol::StoryName).and_then(|name| name.as_symbol()) {
            ensure!(!self.stack.contains(&story), DAMAGED_MESSAGE);
            let storyline = self.book.load(KfxSymbol::Storyline, story)?.context(INCOMPLETE_MESSAGE)?;
            self.stack.push(story);
            for item in list(field(&storyline, KfxSymbol::ContentList)) {
                children.extend(self.element(item.clone(), depth + 1)?);
            }
            self.stack.pop();
        }
        if !children.is_empty() {
            let mixed = children.iter().any(|c| matches!(c, IonValue::String(_)));
            if !mixed {
                children = children.into_iter().map(|child| self.block_picture(child)).collect();
            }
            fields.push((sym(KfxSymbol::ContentList), IonValue::List(children)));
        }
        Ok(Some(IonValue::Struct(fields)))
    }

    /// An element's text as the reference boko reads, with ruby written after
    /// its word: `漢字(かんじ)`.
    fn content(&mut self, content: IonValue, fields: &mut Fields) -> Result<IonValue> {
        let events = fields.iter().position(|(key, _)| *key == sym(KfxSymbol::StyleEvents));
        let has_ruby =
            events.is_some_and(|at| list(Some(&fields[at].1)).iter().any(|e| field(e, KfxSymbol::RubyName).is_some()));
        let is_text = matches!(content, IonValue::String(_));
        if !is_text && !has_ruby {
            return Ok(content);
        }
        let mut text = self.plain(&content, 0)?;
        if has_ruby && let Some(at) = events {
            let (with_ruby, moved) = self.ruby(&text, list(Some(&fields[at].1)))?;
            text = with_ruby;
            fields[at].1 = IonValue::List(moved);
        }
        self.texts.inline.push(text);
        Ok(IonValue::Struct(vec![
            (sym(KfxSymbol::Name), IonValue::String(INLINE.to_owned())),
            (sym(KfxSymbol::Index), IonValue::Int(self.texts.inline.len() as i64 - 1)),
        ]))
    }

    /// The text of an element and those in it, without styles.
    fn plain(&mut self, value: &IonValue, depth: usize) -> Result<String> {
        ensure!(depth <= DEPTH_LIMIT, DAMAGED_MESSAGE);
        let value = value.unwrap_annotated();
        if let Some(text) = value.as_string() {
            return Ok(text.to_owned());
        }
        if let Some((name, index)) = text_ref(self.book, value) {
            return self.texts.get(&name, index).context(INCOMPLETE_MESSAGE);
        }
        let mut text = String::new();
        if let Some(content) = field(value, KfxSymbol::Content) {
            text += &self.plain(content, depth + 1)?;
        }
        for item in list(field(value, KfxSymbol::ContentList)) {
            text += &self.plain(item, depth + 1)?;
        }
        Ok(text)
    }

    fn ruby(&mut self, text: &str, events: &[IonValue]) -> Result<(String, Vec<IonValue>)> {
        let number = |v: &IonValue, kind| field(v, kind).and_then(IonValue::as_int).unwrap_or(0).max(0) as usize;
        // Where each reading goes, in characters of `text`.
        let mut readings: Vec<(usize, String)> = Vec::new();
        for event in events {
            let Some(name) = field(event, KfxSymbol::RubyName).and_then(IonValue::as_symbol) else { continue };
            let content = self.book.load(KfxSymbol::RubyContent, name)?.context(INCOMPLETE_MESSAGE)?;
            let start = number(event, KfxSymbol::Offset);
            let whole = [event.clone()];
            let parts = match field(event, KfxSymbol::RubyIdList) {
                Some(IonValue::List(parts)) => parts.as_slice(),
                _ => &whole,
            };
            for part in parts {
                let id = field(part, KfxSymbol::RubyId).and_then(IonValue::as_int);
                let offset = if std::ptr::eq(parts, whole.as_slice()) { 0 } else { number(part, KfxSymbol::Offset) };
                for item in list(field(&content, KfxSymbol::ContentList)) {
                    let item = match item.as_symbol() {
                        Some(name) => self.book.load(KfxSymbol::Structure, name)?.context(INCOMPLETE_MESSAGE)?,
                        None => item.clone(),
                    };
                    if field(&item, KfxSymbol::RubyId).and_then(IonValue::as_int) == id {
                        let end = start.saturating_add(offset).saturating_add(number(part, KfxSymbol::Length));
                        readings.push((end, format!("({})", self.plain(&item, 0)?)));
                        break;
                    }
                }
            }
        }
        readings.sort_by_key(|(at, _)| *at);
        let length = text.chars().count();
        let added = |before: &dyn Fn(usize) -> bool| -> usize {
            readings.iter().filter(|(at, _)| before((*at).min(length))).map(|(_, r)| r.chars().count()).sum()
        };
        let moved = events
            .iter()
            .map(|event| {
                let (start, count) = (number(event, KfxSymbol::Offset), number(event, KfxSymbol::Length));
                let end = start.saturating_add(count);
                let new_start = start + added(&|at| at <= start);
                let new_end = end.saturating_add(added(&|at| at < end));
                let mut fields = event.unwrap_annotated().as_struct().unwrap_or_default().to_vec();
                fields.retain(|(key, _)| *key != sym(KfxSymbol::Offset) && *key != sym(KfxSymbol::Length));
                fields.push((sym(KfxSymbol::Offset), IonValue::Int(new_start as i64)));
                fields.push((sym(KfxSymbol::Length), IonValue::Int(new_end.saturating_sub(new_start) as i64)));
                IonValue::Struct(fields)
            })
            .collect();
        let mut out = String::with_capacity(text.len() * 2);
        let mut readings = readings.iter().peekable();
        for (i, c) in text.chars().map(Some).chain([None]).enumerate() {
            while let Some((_, reading)) = readings.next_if(|(at, _)| *at <= i || c.is_none()) {
                out += reading;
            }
            out.extend(c);
        }
        Ok((out, moved))
    }

    /// Marks the text a picture's or formula's notes refer to, which isn't
    /// shown, so it isn't taken for lost.
    fn hide_references(&mut self, value: &IonValue, depth: usize) -> Result<()> {
        ensure!(depth <= DEPTH_LIMIT, DAMAGED_MESSAGE);
        if let Some((name, index)) = text_ref(self.book, value) {
            self.texts.hide(&name, index);
            return Ok(());
        }
        match value {
            IonValue::Annotated(_, inner) => self.hide_references(inner, depth + 1),
            IonValue::List(items) => items.iter().try_for_each(|v| self.hide_references(v, depth + 1)),
            IonValue::Struct(fields) => fields.iter().try_for_each(|(_, v)| self.hide_references(v, depth + 1)),
            _ => Ok(()),
        }
    }

    /// Whether boko shows this formula, as boko decides it.
    fn readable_formula(&self, fields: &[(u64, IonValue)]) -> bool {
        let notes = fields.iter().find(|(key, _)| *key == sym(KfxSymbol::Annotations)).map(|(_, notes)| notes);
        list(notes).iter().any(|note| {
            let Some((name, index)) = field(note, KfxSymbol::Content).and_then(|v| text_ref(self.book, v)) else {
                return false;
            };
            let text = self.texts.lists.get(&name).and_then(|list| list.get(index)).map_or("", |(text, _)| text);
            let kind = field(note, KfxSymbol::AnnotationType);
            (is(kind, KfxSymbol::Mathml) && boko::math::mathml::parse_math_str(text).is_some())
                || (is(kind, KfxSymbol::AltText) && !text.trim().is_empty() && text != "no accessible name found.")
        })
    }

    /// A picture between paragraphs is a block in KFX and part of the line in
    /// HTML, so it gets a block of its own, aligned like it.
    fn block_picture(&self, item: IonValue) -> IonValue {
        if !is(field(&item, KfxSymbol::Type), KfxSymbol::Image)
            || is(field(&item, KfxSymbol::Render), KfxSymbol::Inline)
        {
            return item;
        }
        let style = field(&item, KfxSymbol::Style)
            .and_then(|name| text_of(self.book, name))
            .and_then(|name| self.styles.get(&name));
        let aligned = |to| {
            style.is_some_and(|fields| {
                [KfxSymbol::BoxAlign, KfxSymbol::TextAlignment]
                    .iter()
                    .any(|&by| fields.iter().any(|(key, value)| *key == sym(by) && value.as_symbol() == Some(sym(to))))
            })
        };
        let mut block = vec![(sym(KfxSymbol::Type), IonValue::Symbol(sym(KfxSymbol::Container)))];
        for (to, name) in [(KfxSymbol::Center, CENTER), (KfxSymbol::Right, RIGHT)] {
            if aligned(to) {
                block.push((sym(KfxSymbol::Style), IonValue::String(name.to_owned())));
                break;
            }
        }
        block.push((sym(KfxSymbol::ContentList), IonValue::List(vec![item])));
        IonValue::Struct(block)
    }

    /// Points links and pictures at the EPUB's files, and notes the element
    /// numbers a link can go to.
    fn finish(&mut self, chapter: &mut Chapter, ids: &mut HashSet<i64>) -> Result<()> {
        for id in chapter.iter_dfs().collect::<Vec<_>>() {
            let eid = chapter.semantics.id(id).and_then(|s| s.parse().ok());
            ids.extend(eid);
            let role = chapter.node(id).map(|node| node.role);
            let has_children = chapter.children(id).next().is_some();
            let role = match role {
                Some(Role::Paragraph | Role::Container) if eid.is_some_and(|eid| self.inline.contains(&eid)) => {
                    Some(Role::Inline)
                }
                // Written as empty tags, which would lose what's in them.
                Some(Role::Image | Role::Break | Role::Rule) if has_children => Some(Role::Container),
                role => role,
            };
            // boko makes cells of a row's containers but not of its text.
            if role == Some(Role::TableRow) {
                for cell in chapter.children(id).collect::<Vec<_>>() {
                    if let Some(node) = chapter.node_mut(cell)
                        && matches!(node.role, Role::Paragraph | Role::Container | Role::Heading(_))
                    {
                        node.role = Role::TableCell;
                    }
                }
            }
            let note = eid.and_then(|eid| self.notes.get(&eid));
            if let Some(note) = note {
                chapter.semantics.set_epub_type(id, note);
            }
            let role = if note.is_some() && role != Some(Role::TableCell) { Some(Role::Footnote) } else { role };
            if let Some(place) = chapter.semantics.href(id).and_then(|href| href.strip_prefix('#')) {
                let eid = self.places.get(place).copied().or_else(|| place.parse().ok());
                if self.note_links.contains(place) {
                    chapter.semantics.set_epub_type(id, "noteref");
                }
                let href = eid.map_or(String::new(), |eid| format!("kfx:{eid}"));
                chapter.semantics.set_href(id, &href);
            }
            let role = if role == Some(Role::Image) {
                let picture = chapter.semantics.src(id).map(str::to_owned).and_then(|name| self.book.id(&name));
                match picture.map(|name| super::picture(self.book, name)).transpose()?.flatten() {
                    Some(number) => {
                        chapter.semantics.set_src(id, &super::picture_file(number));
                        role
                    }
                    None => {
                        let alt = chapter.semantics.alt(id).map(squash).filter(|alt| !alt.is_empty());
                        let text = alt.map_or(PICTURE.to_owned(), |alt| format!("[{alt}]"));
                        let range = chapter.append_text(&text);
                        let text = chapter.alloc_node(Node::text(range));
                        chapter.append_child(id, text);
                        Some(Role::Inline)
                    }
                }
            } else {
                role
            };
            if let (Some(node), Some(role)) = (chapter.node_mut(id), role) {
                node.role = role;
            }
        }
        Ok(())
    }

    /// Text no section showed goes at the end rather than nowhere.
    fn add_left_over(&self, out: &mut Translation) {
        let texts = self.texts.left_over();
        if texts.is_empty() {
            return;
        }
        log::warn!("{} pieces of text have no place in the book; added at its end", texts.len());
        let mut page = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>\
             {LEFT_OVER}</title></head><body><h2>{LEFT_OVER}</h2>\n"
        );
        for text in texts {
            let _ = writeln!(page, "<p>{}</p>", escape_xml(text).replace('\n', "<br/>"));
        }
        page += "</body></html>\n";
        out.chapters.push(page);
    }

    /// `@font-face` rules for the fonts in the book.
    fn fonts(&mut self, css: &mut String) -> Result<()> {
        for entity in self.book.of_kind(KfxSymbol::Font) {
            let font = self.book.value(&entity)?;
            let family = field(&font, KfxSymbol::FontFamily).map(string).unwrap_or_default();
            let file = field(&font, KfxSymbol::Location).map(string).unwrap_or_default();
            let number = self.book.id(file).and_then(|name| super::font(self.book, name));
            // The name goes into a stylesheet: only what a name needs.
            let (false, Some(number)) = (family.is_empty() || family.contains(['"', '\\', '\n']), number) else {
                continue;
            };
            let _ = write!(css, "@font-face {{ font-family: \"{family}\"; src: url({})", super::font_file(number));
            if is(field(&font, KfxSymbol::FontStyle), KfxSymbol::Italic) {
                css.push_str("; font-style: italic");
            }
            if is(field(&font, KfxSymbol::FontWeight), KfxSymbol::Bold) {
                css.push_str("; font-weight: bold");
            }
            css.push_str(" }\n");
        }
        Ok(())
    }

    /// The table of contents.
    fn contents(&mut self, target: impl Fn(i64) -> Option<String>) -> Result<Vec<TocEntry>> {
        let Some(navigation) = self.book.only(KfxSymbol::BookNavigation)? else { return Ok(Vec::new()) };
        let orders = match navigation.unwrap_annotated() {
            IonValue::List(orders) => orders.clone(),
            other => vec![other.clone()],
        };
        for container in orders.iter().flat_map(|order| list(field(order, KfxSymbol::NavContainers))) {
            let container = resolve(self.book, KfxSymbol::NavContainer, container)?;
            if is(field(&container, KfxSymbol::NavType), KfxSymbol::Toc) {
                let toc = toc_entries(self.book, &container, &target, 0)?;
                if !toc.is_empty() {
                    return Ok(toc);
                }
            }
        }
        Ok(Vec::new())
    }
}

/// A piece of navigation written in place, or by the name of a shared one.
fn resolve(book: &mut Kfx, kind: KfxSymbol, value: &IonValue) -> Result<IonValue> {
    match value.unwrap_annotated() {
        IonValue::Symbol(name) => Ok(book.load(kind, *name)?.unwrap_or(IonValue::Null)),
        other => Ok(other.clone()),
    }
}

/// The entries under `parent`. One without a name (a heading Amazon's tools
/// number) or without a place gives its children to the level above.
fn toc_entries(
    book: &mut Kfx,
    parent: &IonValue,
    target: &impl Fn(i64) -> Option<String>,
    depth: usize,
) -> Result<Vec<TocEntry>> {
    ensure!(depth <= DEPTH_LIMIT, DAMAGED_MESSAGE);
    let mut entries = Vec::new();
    for unit in list(field(parent, KfxSymbol::Entries)) {
        let unit = resolve(book, KfxSymbol::NavUnit, unit)?;
        let label = field(&unit, KfxSymbol::Representation).and_then(|r| field(r, KfxSymbol::Label));
        let label = squash(label.or_else(|| field(&unit, KfxSymbol::Label)).map(string).unwrap_or_default());
        let children = toc_entries(book, &unit, target, depth + 1)?;
        let place = position(field(&unit, KfxSymbol::TargetPosition)).and_then(target);
        match place {
            Some(target) if !label.is_empty() && label != "heading-nav-unit" => {
                entries.push(TocEntry { label, target, children });
            }
            _ => entries.extend(children),
        }
    }
    Ok(entries)
}

/// Fills in the links [`Translator::finish`] left as element numbers. One to
/// a place the book doesn't have goes nowhere.
fn resolve_links(page: &str, target: impl Fn(i64) -> Option<String>) -> String {
    let mut out = String::with_capacity(page.len());
    let mut rest = page;
    while let Some(at) = rest.find(LINK) {
        out += &rest[..at];
        rest = &rest[at + LINK.len()..];
        let end = rest.find('"').unwrap_or(rest.len());
        if let Some(target) = rest[..end].parse().ok().and_then(&target) {
            let _ = write!(out, "href=\"{target}\"");
        }
        rest = rest.get(end + 1..).unwrap_or_default();
    }
    out + rest
}
