//! The place Amazon's reader saved in a KFX: an element's number and a
//! character in it.
use super::container::Kfx;
use super::translate::{field, list, reading_order, string, text_of};
use super::{DAMAGED_MESSAGE, sym};
use crate::amazon_place::{Finder, Found, Place, Reading};
use anyhow::{Result, ensure};
use base64::Engine;
use boko::kfx::ion::IonValue;
use boko::kfx::symbols::KfxSymbol;
use std::collections::HashMap;
use std::path::Path;

const DEPTH_LIMIT: usize = 120;
/// The most elements read, so stories that repeat others end.
const ELEMENT_LIMIT: usize = 4_000_000;

/// Looks up `raw`: base64 of a 1, the element's number and the character's,
/// then `:` and the count of characters before it in the book. `None` for a
/// form Verso doesn't know.
pub fn place(path: &Path, raw: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<Found>> {
    let Some((element, offset, running)) = parse(raw) else { return Ok(None) };
    let mut book = Kfx::open(path)?;
    let mut walk = Walk::new(&mut book, cancelled, |_, _| {})?;
    (walk.element, walk.left) = (Some(element), offset);
    walk.book()?;
    let percent = (running as f64 / walk.characters.max(1) as f64).min(1.0);
    Ok(Some(walk.reading.found().unwrap_or(Found { place: Place::Unknown, percent })))
}

/// The place Amazon's reader has for a text of the book. `None` when the text
/// isn't there, or the book's table of positions doesn't have its element.
pub fn raw(path: &Path, text: &str, percent: f64, cancelled: &dyn Fn() -> bool) -> Result<Option<String>> {
    let mut book = Kfx::open(path)?;
    let mut finder = Finder::new(text);
    Walk::new(&mut book, cancelled, |spot, c| finder.push(c, spot))?.book()?;
    let Some((element, offset)) = finder.best(percent) else { return Ok(None) };
    Ok(running(&mut book, element, offset)?.and_then(|running| write(element, offset, running)))
}
/// Whether a place is in the form [`raw`] writes.
pub fn is_known(raw: &str) -> bool {
    parse(raw).is_some()
}

/// Amazon's count of characters before a place, from the book's table: where
/// each element (or a part of it, from a character on) starts.
fn running(book: &mut Kfx, element: i64, offset: u32) -> Result<Option<u64>> {
    let Some(table) = book.only(KfxSymbol::PositionIdMap)? else { return Ok(None) };
    let (mut found, mut previous) = (None, 0);
    for entry in list(Some(&table)) {
        let int = |value: Option<&IonValue>| value.and_then(IonValue::as_int);
        let (start, id, from) = match entry.unwrap_annotated() {
            IonValue::List(items) => (int(items.first()), int(items.get(1)), int(items.get(2))),
            // A start alone: the element after the last one.
            IonValue::Int(start) => (Some(*start), Some(previous + 1), None),
            value => {
                let number = |name| int(field(value, name));
                (number(KfxSymbol::Pid), number(KfxSymbol::Eid), number(KfxSymbol::Offset))
            }
        };
        let (Some(start), Some(id)) = (start, id) else { return Ok(None) };
        previous = id;
        let from = from.unwrap_or(0);
        if id == element && from <= i64::from(offset) {
            found = u64::try_from(start + (i64::from(offset) - from)).ok();
        }
    }
    Ok(found)
}

fn parse(raw: &str) -> Option<(i64, usize, u64)> {
    let (place, running) = raw.split_once(':')?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(place).ok()?;
    let [1, a, b, c, d, e, f, g, h] = bytes[..] else { return None };
    let (element, offset) = (u32::from_le_bytes([a, b, c, d]), u32::from_le_bytes([e, f, g, h]));
    Some((element.into(), offset as usize, running.parse().ok()?))
}

/// Writes a place; `None` for an element past what the form holds.
fn write(element: i64, offset: u32, running: u64) -> Option<String> {
    let bytes = [&[1][..], &u32::try_from(element).ok()?.to_le_bytes(), &offset.to_le_bytes()].concat();
    Some(format!("{}:{running}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// An element, and a character in it.
type Spot = (i64, u32);
struct Walk<'a, F> {
    book: &'a mut Kfx,
    lists: HashMap<String, Vec<String>>,
    /// Gets every character, with where it is.
    visit: F,
    spot: Spot,
    reading: Reading,
    /// The element looked for, if one is.
    element: Option<i64>,
    /// The characters still to pass in the element.
    left: usize,
    found: bool,
    characters: u64,
    elements: usize,
    stories: Vec<u64>,
    cancelled: &'a dyn Fn() -> bool,
}
impl<'a, F: FnMut(Spot, char)> Walk<'a, F> {
    fn new(book: &'a mut Kfx, cancelled: &'a dyn Fn() -> bool, visit: F) -> Result<Self> {
        let mut lists = HashMap::new();
        for entity in book.of_kind(KfxSymbol::Content) {
            let value = book.value(&entity)?;
            let texts: Vec<_> =
                list(field(&value, KfxSymbol::ContentList)).iter().map(|text| string(text).to_owned()).collect();
            lists.entry(book.name(entity.name).to_owned()).or_insert(texts);
        }
        Ok(Self {
            book,
            lists,
            visit,
            spot: (0, 0),
            reading: Reading::default(),
            element: None,
            left: 0,
            found: false,
            characters: 0,
            elements: 0,
            stories: Vec::new(),
            cancelled,
        })
    }
    /// Reads the whole book in order.
    fn book(&mut self) -> Result<()> {
        for section in reading_order(self.book)? {
            let Some(section) = self.book.load(KfxSymbol::Section, section)? else { continue };
            let mut templates = list(field(&section, KfxSymbol::PageTemplates)).to_vec();
            // As the translation shows them.
            if !templates.is_empty() {
                templates.rotate_right(1);
            }
            for template in &templates {
                self.value(template, false, 0)?;
            }
        }
        Ok(())
    }
    /// `inside`: the text belongs to the element looked for.
    fn value(&mut self, value: &IonValue, inside: bool, depth: usize) -> Result<()> {
        self.elements += 1;
        ensure!(depth <= DEPTH_LIMIT && self.elements <= ELEMENT_LIMIT, DAMAGED_MESSAGE);
        // The book was closed: nobody waits for the answer.
        ensure!(!(self.cancelled)(), "stopped");
        match value {
            IonValue::Annotated(_, value) => return self.value(value, inside, depth + 1),
            IonValue::Symbol(name) => {
                if let Some(shared) = self.book.load(KfxSymbol::Structure, *name)? {
                    self.value(&shared, inside, depth + 1)?;
                }
                return Ok(());
            }
            IonValue::String(text) => {
                self.text(text, inside);
                return Ok(());
            }
            IonValue::Struct(_) => {}
            _ => return Ok(()),
        }
        let id = field(value, KfxSymbol::Id).and_then(IonValue::as_int);
        // The element around it goes on after it.
        let around = id.map(|id| std::mem::replace(&mut self.spot, (id, 0)));
        let inside = match id {
            Some(id) if Some(id) == self.element && !self.found => {
                self.found = true;
                self.reading.here();
                true
            }
            Some(_) => false,
            None => inside,
        };
        if field(value, KfxSymbol::Type).and_then(IonValue::as_symbol) == Some(sym(KfxSymbol::Image)) {
            self.characters += 1;
        }
        if let Some(content) = field(value, KfxSymbol::Content) {
            match self.shared_text(content) {
                Some(text) => self.text(&text, inside),
                None => self.value(content, inside, depth + 1)?,
            }
        }
        for item in list(field(value, KfxSymbol::ContentList)) {
            self.value(item, inside, depth + 1)?;
        }
        if let Some(story) = field(value, KfxSymbol::StoryName).and_then(IonValue::as_symbol)
            && !self.stories.contains(&story)
            && let Some(storyline) = self.book.load(KfxSymbol::Storyline, story)?
        {
            self.stories.push(story);
            for item in list(field(&storyline, KfxSymbol::ContentList)) {
                self.value(item, inside, depth + 1)?;
            }
            self.stories.pop();
        }
        if let Some(around) = around {
            self.spot = around;
        }
        Ok(())
    }
    /// The string a reference names, by its list and the number in it.
    fn shared_text(&self, value: &IonValue) -> Option<String> {
        let name = text_of(self.book, field(value, KfxSymbol::Name)?)?;
        let index = usize::try_from(field(value, KfxSymbol::Index)?.as_int()?).ok()?;
        self.lists.get(&name)?.get(index).cloned()
    }
    fn text(&mut self, text: &str, inside: bool) {
        for c in text.chars() {
            self.characters += 1;
            (self.visit)(self.spot, c);
            self.spot.1 = self.spot.1.saturating_add(1);
            self.reading.push(c);
            if inside && self.left > 0 {
                self.left -= 1;
                self.reading.here();
            }
        }
    }
}

#[cfg(test)]
pub fn raw_place(element: u32, offset: u32, running: u64) -> String {
    write(element.into(), offset, running).unwrap()
}
