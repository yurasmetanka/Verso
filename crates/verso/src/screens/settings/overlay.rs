//! What a settings page shows over itself: a text to read, a question before
//! something is deleted, or a field above the keyboard. The page opens one,
//! hands it its overlay calls, and gets the answer.

use crate::geom::Rect;
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::platform::{KeyAction, TextInput};
use crate::screens::EventCx;
use crate::screens::books::{Choice, ConfirmDelete, Details};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;

use super::input_panel::{InputPanel, PanelEvent};

enum Over {
    Text(Box<Details>),
    /// `true`: the page hears a no, too.
    Question(Box<ConfirmDelete<()>>, bool),
    Field(Box<InputPanel>),
}

/// What the reader answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Answer {
    Yes,
    /// No, where the question named it (`Overlay::ask`); closing the question
    /// is no answer.
    No,
    /// The field's value, to be saved. The field stays open until the page
    /// closes it: a value that can't be saved is typed on.
    Typed(String),
}

/// The sheet of a question with buttons of its own.
#[allow(clippy::too_many_arguments)]
pub(super) fn question(
    t: &Theme,
    screen: Rect,
    title: impl Into<String>,
    message: String,
    no: String,
    (yes, icon): (String, Icon),
    l10n: L10n,
) -> ConfirmDelete<()> {
    let mut sheet = ConfirmDelete::with_action(t, screen, (), title, message, yes, icon, l10n);
    sheet.cancel.label = no;
    sheet
}

#[derive(Default)]
pub(super) struct Overlay(Option<Over>);

impl Overlay {
    pub(super) fn is_open(&self) -> bool {
        self.0.is_some()
    }

    pub(super) fn close(&mut self) {
        self.0 = None;
    }

    pub(super) fn read(&mut self, title: &str, text: String, cx: &EventCx) {
        self.0 = Some(Over::Text(Box::new(Details::from_text(cx.theme, cx.screen, title, text))));
    }

    /// Asks before deleting.
    pub(super) fn ask_delete(&mut self, title: impl Into<String>, message: String, cx: &EventCx) {
        let sheet = ConfirmDelete::new(cx.theme, cx.screen, (), title, message, cx.l10n);
        self.0 = Some(Over::Question(Box::new(sheet), false));
    }

    /// Asks before something else: `no` and `yes` are its buttons.
    pub(super) fn ask(
        &mut self,
        title: impl Into<String>,
        message: String,
        no: String,
        yes: (String, Icon),
        cx: &EventCx,
    ) {
        let sheet = question(cx.theme, cx.screen, title, message, no, yes, cx.l10n);
        self.0 = Some(Over::Question(Box::new(sheet), true));
    }

    /// Opens `field` with `value` in it.
    pub(super) fn type_in(&mut self, mut field: InputPanel, value: &str, limit: usize, cx: &EventCx) {
        field.open(cx.theme, value, limit);
        self.0 = Some(Over::Field(Box::new(field)));
    }

    pub(super) fn draw(&mut self, cx: &mut DrawCx) {
        match &mut self.0 {
            Some(Over::Text(details)) => details.draw(cx),
            Some(Over::Question(sheet, _)) => sheet.draw(cx),
            Some(Over::Field(field)) => field.draw(cx),
            None => {}
        }
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Option<Answer> {
        match self.0.as_mut()? {
            Over::Text(details) => {
                if details.on_gesture(g, cx) {
                    self.close();
                }
                None
            }
            Over::Question(sheet, hears_no) => {
                let answer = match sheet.choose(g)? {
                    Choice::Yes => Some(Answer::Yes),
                    Choice::No => hears_no.then_some(Answer::No),
                    Choice::Closed => None,
                };
                self.close();
                answer
            }
            Over::Field(field) => match field.on_gesture(g, cx.theme)? {
                PanelEvent::Input(input) => self.on_text_input(&input).flatten(),
                PanelEvent::Save => Some(Answer::Typed(field.field.value().to_owned())),
                PanelEvent::Cancel => {
                    self.close();
                    None
                }
            },
        }
    }

    pub(super) fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) {
        if let Some(Over::Text(details)) = &mut self.0 {
            details.on_key(key, cx);
        }
    }

    /// Typed text; None when no field is open.
    pub(super) fn on_text_input(&mut self, input: &TextInput) -> Option<Option<Answer>> {
        let Some(Over::Field(field)) = &mut self.0 else { return None };
        if matches!(input, TextInput::Submit) {
            return Some(Some(Answer::Typed(field.field.value().to_owned())));
        }
        field.field.edit(input);
        Some(None)
    }

    /// The button that says yes, or saves.
    #[cfg(test)]
    pub(super) fn yes(&self) -> Rect {
        match &self.0 {
            Some(Over::Question(sheet, _)) => sheet.delete.rect(),
            Some(Over::Field(field)) => field.save.rect(),
            _ => panic!("nothing asks"),
        }
    }

    #[cfg(test)]
    pub(super) fn cancel(&self) -> Rect {
        match &self.0 {
            Some(Over::Question(sheet, _)) => sheet.cancel.rect(),
            Some(Over::Field(field)) => field.cancel.rect(),
            _ => panic!("nothing asks"),
        }
    }
}
