//! A field to find something among the rows of the frame, with its keyboard.
//! While it is typed in, the field stands right above the keys; with the
//! keyboard away it is in the bottom bar, over the tabs. What is found follows
//! `SEARCH_DEBOUNCE` after the last key, so a key redraws only the field.
//!
//! Settings' own search has one (`search`), and so can a page
//! (`Page::finder`). The frame places it and hands it its touches; whose it is
//! finds the rows again when `apply` or `edit` says the words are new.
use std::time::Instant;

use crate::geom::Rect;
use crate::platform::TextInput;
use crate::screens::SEARCH_DEBOUNCE;
use crate::store::Store;
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{Keyboard, SearchField, SearchFieldEvent};

/// What a touch comes to.
pub(super) enum FinderEvent {
    /// The field was tapped with the keyboard away.
    Type,
    /// It was the keyboard's or the field's, and typed this. Another language
    /// can add a row of keys: then `moved`.
    Taken { input: Option<TextInput>, moved: bool },
    /// The × at the field's end.
    Cross,
}

pub(super) struct Finder {
    field: SearchField,
    keyboard: Keyboard,
    /// What was typed when the rows were found.
    query: String,
    /// When the rows follow what's typed.
    debounce_at: Option<Instant>,
}

impl Finder {
    /// Finds `query`; with none, the keyboard is up to type one.
    pub(super) fn new(store: &Store, mut field: SearchField, query: &str) -> Self {
        field.set(query);
        let mut keyboard = Keyboard::new(store);
        keyboard.visible = query.is_empty();
        Self { field, keyboard, query: query.to_owned(), debounce_at: None }
    }

    pub(super) fn is_typing(&self) -> bool {
        self.keyboard.visible
    }

    /// What was typed when the rows were found.
    pub(super) fn query(&self) -> &str {
        &self.query
    }

    pub(super) fn has_query(&self) -> bool {
        !self.query.trim().is_empty()
    }

    /// What is typed now.
    pub(super) fn value(&self) -> &str {
        self.field.value()
    }

    /// When the rows follow what's typed; None while they do.
    pub(super) fn deadline(&self) -> Option<Instant> {
        self.debounce_at
    }

    /// The keyboard's languages may have changed.
    pub(super) fn catch_up(&mut self, t: &Theme) {
        self.keyboard.catch_up(t);
    }

    /// Places it above the keys, or in the bar's `strip`. The top of the
    /// keyboard while it is up.
    pub(super) fn place(&mut self, screen: Rect, strip: Rect, t: &Theme) -> Option<i32> {
        self.keyboard.set_head(t.sizes.strip_h);
        self.keyboard.place(screen, t);
        let typing = self.is_typing();
        self.field.place(if typing { self.keyboard.head(t) } else { strip });
        typing.then(|| self.keyboard.rect().y)
    }

    /// Takes what is typed now. Whether that is something new.
    pub(super) fn apply(&mut self) -> bool {
        self.debounce_at = None;
        if self.field.value() == self.query {
            return false;
        }
        self.query = self.field.value().to_owned();
        true
    }

    /// Types `input`. Whether there is something new to find.
    pub(super) fn edit(&mut self, input: &TextInput, now: Instant) -> bool {
        match input {
            TextInput::Submit | TextInput::Dismiss => self.put_away(),
            TextInput::Clear if self.field.edit(input) => self.apply(),
            _ => {
                if self.field.edit(input) {
                    self.debounce_at = Some(now + SEARCH_DEBOUNCE);
                }
                false
            }
        }
    }

    /// Puts the keyboard away. Whether there is something new to find.
    pub(super) fn put_away(&mut self) -> bool {
        self.keyboard.visible = false;
        self.apply()
    }

    pub(super) fn type_on(&mut self) {
        self.keyboard.visible = true;
    }

    /// The part of a touch that is the keyboard's or the field's; None leaves
    /// it to the rows.
    pub(super) fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> Option<FinderEvent> {
        if !self.is_typing() {
            return Some(match self.field.on_gesture(g, t)? {
                SearchFieldEvent::Clear => FinderEvent::Cross,
                SearchFieldEvent::Type => FinderEvent::Type,
            });
        }
        let clear = !self.keyboard.is_listing() && self.field.on_gesture(g, t) == Some(SearchFieldEvent::Clear);
        let before = self.keyboard.rect();
        let input = self.keyboard.on_gesture_inside(g, t)?;
        if clear && input.is_none() {
            return Some(FinderEvent::Cross);
        }
        Some(FinderEvent::Taken { input, moved: self.keyboard.rect() != before })
    }

    /// What a touch can change of it.
    pub(super) fn visual_state(&self) -> impl PartialEq + use<> {
        (self.keyboard.visual_state(), self.keyboard.rect(), self.field.is_pressed())
    }

    /// `count` says how much was found.
    pub(super) fn draw(&self, cx: &mut DrawCx, count: &str) {
        if self.is_typing() {
            self.keyboard.draw(cx);
        }
        self.field.draw(cx, self.is_typing(), count);
    }

    #[cfg(test)]
    pub(super) fn clear_rect(&self, t: &Theme) -> Option<Rect> {
        self.field.clear_rect(t)
    }

    /// Everything it covers: the field with the keys, or alone.
    #[cfg(test)]
    pub(super) fn rect(&self) -> Rect {
        if self.is_typing() { self.keyboard.rect() } else { self.field.rect() }
    }
}
