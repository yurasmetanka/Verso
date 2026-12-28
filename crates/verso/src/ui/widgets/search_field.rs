//! The field of a search page: a white tile with a magnifier, the words, how
//! much was found, and an × that empties it. It stands in the keyboard's block
//! (`Keyboard::head`), or in the bottom bar while the keyboard is away; its
//! owner places it, and holds the keyboard that types in it. A field for
//! something else (a folder's name) says what it is for in the magnifier's
//! place (`SearchField::named`), or shows another icon there (`with_icon`).

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextStyle, Weight};
use crate::platform::{RefreshMode, TextInput};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_FILL, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::TextField;

/// Left of the magnifier.
const PAD_MM: f32 = 2.37;
/// Between the magnifier, the words, the count and the ×.
const GAP_MM: f32 = 1.86;
/// The room the × takes touches in.
const CLEAR_W_MM: f32 = 7.62;
const CARET_W_MM: f32 = 0.34;
const CARET_H_MM: f32 = 3.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchFieldEvent {
    /// The × was tapped.
    Clear,
    /// The rest of it was tapped: type here.
    Type,
}

/// `row_title`'s size in the regular weight: words that aren't typed yet.
pub fn quiet_words(t: &Theme) -> LineStyle {
    let words = t.text.row_title;
    LineStyle { style: TextStyle { weight: Weight::Regular, ..words.style }, ..words }
}

pub struct SearchField {
    text: TextField,
    /// Stands at the left in place of the magnifier. Empty in a search.
    name: String,
    icon: Icon,
    /// The × is there with nothing typed too: it then closes what the field
    /// is for.
    closes: bool,
    placeholder: String,
    rect: Rect,
    press: Press,
    clear: Press,
}

impl SearchField {
    /// A field to type `name` in: "New folder".
    pub fn named(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::new("") }
    }

    /// What is typed shows as dots.
    pub fn masked(mut self) -> Self {
        self.text.masked = true;
        self
    }

    /// It takes at most `limit` characters.
    pub fn limited(mut self, limit: usize) -> Self {
        self.text.limit = Some(limit);
        self
    }

    /// In gray while it is empty.
    pub fn hint(mut self, words: impl Into<String>) -> Self {
        self.placeholder = words.into();
        self
    }

    pub fn new(placeholder: impl Into<String>) -> Self {
        Self {
            text: TextField::default(),
            name: String::new(),
            icon: Icon::Search,
            closes: false,
            placeholder: placeholder.into(),
            rect: Rect::default(),
            press: Press::default(),
            clear: Press::default(),
        }
    }

    /// Shows `icon` in the magnifier's place.
    pub fn with_icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    /// Takes at most `limit` characters.
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.text.limit = Some(limit);
        self
    }

    /// Keeps its × when it is empty, to close it with.
    pub fn closing(mut self) -> Self {
        self.closes = true;
        self
    }

    pub fn value(&self) -> &str {
        self.text.value()
    }

    /// Returns true only when the text changed.
    pub fn edit(&mut self, input: &TextInput) -> bool {
        self.text.edit(input)
    }

    /// Puts `words` in place of what is there, with the caret after them.
    pub fn set(&mut self, words: &str) {
        self.text.edit(&TextInput::Clear);
        self.text.edit(&TextInput::Insert(words.into()));
    }

    pub fn place(&mut self, rect: Rect) {
        self.rect = rect;
    }

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// Whether the × is held down: all of it that shows a press.
    pub fn is_pressed(&self) -> bool {
        self.clear.is_down()
    }

    /// The ×, which there is only with something to empty or to close.
    pub fn clear_rect(&self, t: &Theme) -> Option<Rect> {
        (self.closes || !self.value().is_empty()).then(|| self.rect.split_right(t.mm(CLEAR_W_MM)).0)
    }

    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> Option<SearchFieldEvent> {
        let tapped = |press: &mut Press, area: Rect| {
            matches!(press.on_gesture(g, area), Some(PressEvent::Tap | PressEvent::LongPressEnd))
        };
        let clear = self.clear_rect(t).unwrap_or_default();
        if tapped(&mut self.clear, clear) {
            return Some(SearchFieldEvent::Clear);
        }
        let words = Rect { w: self.rect.w - clear.w, ..self.rect };
        tapped(&mut self.press, words).then_some(SearchFieldEvent::Type)
    }

    /// `typing`: the keyboard is open, and the caret shows. `count` is how much
    /// was found, or empty.
    pub fn draw(&self, cx: &mut DrawCx, typing: bool, count: &str) {
        let t = cx.theme;
        let (r, gap, icon) = (self.rect, t.mm(GAP_MM), t.sizes.icon_small);
        cx.canvas.fill_rounded_rect(r, t.sizes.radius_tile as f32, PAPER);
        let start = Rect::new(r.x + t.mm(PAD_MM), r.y, icon, r.h);
        let x = if self.name.is_empty() {
            cx.icon(self.icon, start, icon, INK);
            start.right() + gap
        } else {
            let style = t.text.detail;
            let w = (cx.text.width(&self.name, style.style).ceil() as i32 + 1).min(r.w / 2);
            cx.label(&self.name, style, INK_SOFT, Rect { w, ..start }, HAlign::Left);
            start.x + w + gap
        };
        let mut right = r.right() - gap;
        if let Some(clear) = self.clear_rect(t) {
            let ink = if self.clear.is_down() {
                cx.canvas.fill_rounded_rect(clear, t.sizes.radius_tile as f32, INK_FILL);
                cx.hint(clear, RefreshMode::Fast);
                PAPER
            } else {
                INK
            };
            cx.icon(Icon::Close, clear, icon, ink);
            right = clear.x - gap;
            if !count.is_empty() {
                let style = t.text.detail;
                let w = cx.text.width(count, style.style).ceil() as i32 + 1;
                cx.label(count, style, INK_SOFT, Rect::new(right - w, r.y, w, r.h), HAlign::Right);
                right -= w + gap;
            }
        }
        let room = Rect::new(x, r.y, (right - x).max(0), r.h);
        self.draw_words(cx, typing, room);
    }

    fn draw_words(&self, cx: &mut DrawCx, typing: bool, room: Rect) {
        let t = cx.theme;
        let caret = Rect::new(room.x, room.y, t.mm(CARET_W_MM), room.h).center_box(t.mm(CARET_W_MM), t.mm(CARET_H_MM));
        if self.value().is_empty() {
            let indent = if typing { 3 * caret.w } else { 0 };
            let (_, words) = room.split_left(indent);
            cx.label(&self.placeholder, quiet_words(t), INK_SOFT, words, HAlign::Left);
            if typing {
                cx.fill(caret, INK);
            }
            return;
        }
        let style = t.text.row_title;
        let budget = (room.w - 2 * caret.w).max(1) as f32;
        let (_, shown, at) = self.text.shown_at(cx.text, style.style, budget);
        cx.label(&shown, style, INK, room, HAlign::Left);
        if typing {
            let after = cx.text.line_caret_x(&shown, at, style.style, room.w as f32).ceil() as i32;
            let x = (room.x + after + caret.w / 2).min(room.right() - caret.w);
            cx.fill(Rect { x, ..caret }, INK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;

    #[test]
    fn the_cross_shows_with_words_and_the_rest_asks_to_type() {
        let t = Theme::for_dpi(300);
        let mut field = SearchField::new("Title or author");
        field.place(Rect::new(26, 1040, 1184, 112));
        let tap = |field: &mut SearchField, x: i32| {
            let p = Point::new(x, 1096);
            field.on_gesture(&Gesture::Down(p), &t);
            field.on_gesture(&Gesture::Tap(p), &t)
        };
        assert_eq!(tap(&mut field, 1165), Some(SearchFieldEvent::Type), "nothing to empty");
        field.set("holmes");
        assert_eq!(field.clear_rect(&t).unwrap().center(), Point::new(1165, 1096));
        assert_eq!(tap(&mut field, 1165), Some(SearchFieldEvent::Clear));
        assert_eq!(tap(&mut field, 600), Some(SearchFieldEvent::Type));
        field.set("sea");
        assert_eq!(field.value(), "sea");
    }
}
