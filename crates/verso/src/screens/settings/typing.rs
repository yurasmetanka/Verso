//! A field to type one value of a settings page in. It stands right above the
//! keys, in the keyboard's own block, with its name at the left and an × that
//! empties it; the page's rows stay over it, and the keyboard is where the
//! bottom bar was. The key says Save. A tap beside it puts it away with
//! nothing saved. The page owns it (`Page::typing`) and checks and saves what
//! was typed (`Page::on_typed`); the frame places it and hands it its touches.
use crate::geom::Rect;
use crate::platform::TextInput;
use crate::store::Store;
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{Keyboard, SearchField, SearchFieldEvent};

/// What a touch on the screen comes to while something is typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TypingEvent {
    None,
    /// Something shows differently.
    Changed,
    /// Another language brought another row of keys.
    Moved,
    Save,
    /// A tap beside it.
    Away,
}

pub(super) struct Typing {
    field: SearchField,
    keyboard: Keyboard,
}

impl Typing {
    /// `field` with `value` in it, and the keyboard open.
    pub(super) fn new(store: &Store, mut field: SearchField, value: &str) -> Self {
        field.set(value);
        let mut keyboard = Keyboard::new(store);
        keyboard.set_submit(store.l10n().t("action-save"));
        keyboard.visible = true;
        Self { field, keyboard }
    }

    pub(super) fn value(&self) -> &str {
        self.field.value()
    }

    /// Everything it covers.
    pub(super) fn rect(&self) -> Rect {
        self.keyboard.rect()
    }

    pub(super) fn place(&mut self, screen: Rect, t: &Theme) {
        self.keyboard.catch_up(t);
        self.keyboard.set_head(t.sizes.strip_h);
        self.keyboard.place(screen, t);
        self.field.place(self.keyboard.head(t));
    }

    pub(super) fn visual_state(&self) -> impl PartialEq + use<> {
        (self.keyboard.visual_state(), self.keyboard.rect(), self.field.is_pressed())
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> TypingEvent {
        let clear = !self.keyboard.is_listing() && self.field.on_gesture(g, t) == Some(SearchFieldEvent::Clear);
        let before = self.rect();
        let Some(input) = self.keyboard.on_gesture_inside(g, t) else {
            return if matches!(g, Gesture::Tap(_)) { TypingEvent::Away } else { TypingEvent::None };
        };
        if self.rect() != before {
            return TypingEvent::Moved;
        }
        match input.or(clear.then_some(TextInput::Clear)) {
            Some(input) => self.on_text_input(&input),
            None => TypingEvent::None,
        }
    }

    pub(super) fn on_text_input(&mut self, input: &TextInput) -> TypingEvent {
        match input {
            TextInput::Submit => TypingEvent::Save,
            TextInput::Dismiss => TypingEvent::Away,
            _ => {
                self.field.edit(input);
                TypingEvent::Changed
            }
        }
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        self.keyboard.draw(cx);
        self.field.draw(cx, true, "");
    }
}
