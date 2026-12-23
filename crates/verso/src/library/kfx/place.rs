//! The place Amazon's reader saved in a KFX: an element's number and a
//! character in it.
use super::container::Kfx;
use super::translate::{field, list, reading_order, string, text_of};
use super::{DAMAGED_MESSAGE, sym};
use crate::amazon_place::{Found, Place, Reading};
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
    let mut lists = HashMap::new();
    for entity in book.of_kind(KfxSymbol::Content) {
        let value = book.value(&entity)?;
        let texts: Vec<_> =
            list(field(&value, KfxSymbol::ContentList)).iter().map(|text| string(text).to_owned()).collect();
        lists.entry(book.name(entity.name).to_owned()).or_insert(texts);
    }
    let sections = reading_order(&mut book)?;
    let mut walk = Walk {
        book: &mut book,
        lists,
        reading: Reading::default(),
        element,
        left: offset,
        found: false,
        characters: 0,
        elements: 0,
        stories: Vec::new(),
        cancelled,
    };
    for section in sections {
        let Some(section) = walk.book.load(KfxSymbol::Section, section)? else { continue };
        let mut templates = list(field(&section, KfxSymbol::PageTemplates)).to_vec();
        // As the translation shows them.
        if !templates.is_empty() {
            templates.rotate_right(1);
        }
        for template in &templates {
            walk.value(template, false, 0)?;
        }
    }
    let percent = (running as f64 / walk.characters.max(1) as f64).min(1.0);
    Ok(Some(walk.reading.found().unwrap_or(Found { place: Place::Unknown, percent })))
}

fn parse(raw: &str) -> Option<(i64, usize, u64)> {
    let (place, running) = raw.split_once(':')?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(place).ok()?;
    let [1, a, b, c, d, e, f, g, h] = bytes[..] else { return None };
    let (element, offset) = (u32::from_le_bytes([a, b, c, d]), u32::from_le_bytes([e, f, g, h]));
    Some((element.into(), offset as usize, running.parse().ok()?))
}

struct Walk<'a> {
    book: &'a mut Kfx,
    lists: HashMap<String, Vec<String>>,
    reading: Reading,
    element: i64,
    /// The characters still to pass in the element.
    left: usize,
    found: bool,
    characters: u64,
    elements: usize,
    stories: Vec<u64>,
    cancelled: &'a dyn Fn() -> bool,
}
impl Walk<'_> {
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
        let inside = match field(value, KfxSymbol::Id).and_then(IonValue::as_int) {
            Some(id) if id == self.element && !self.found => {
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
            self.reading.push(c);
            if inside && self.left > 0 {
                self.left -= 1;
                self.reading.here();
            }
        }
    }
}

#[cfg(test)]
pub fn raw(element: u32, offset: u32, running: u64) -> String {
    let bytes = [&[1][..], &element.to_le_bytes(), &offset.to_le_bytes()].concat();
    format!("{}:{running}", base64::engine::general_purpose::STANDARD.encode(bytes))
}
