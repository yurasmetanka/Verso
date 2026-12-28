//! What a settings page shows over itself: a text to read, a question before
//! something is deleted, or a field above the keyboard. The page opens one,
//! hands it its overlay calls, and gets the answer.

#[cfg(test)]
use crate::geom::Rect;
use crate::platform::{KeyAction, TextInput};
use crate::screens::EventCx;
use crate::screens::books::Details;
use crate::screens::question::{Question, Reply, Title};
use crate::ui::gesture::Gesture;
use crate::ui::widget::DrawCx;

use super::input_panel::{InputPanel, PanelEvent};

enum Over {
    Text(Box<Details>),
    Question(Box<Question<()>>),
    Field(Box<InputPanel>),
}

/// What the reader answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Answer {
    Yes,
    /// The answer that leaves things as they are. A tap outside is none.
    No,
    /// The field's value, to be saved. The field stays open until the page
    /// closes it: a value that can't be saved is typed on.
    Typed(String),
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

    /// Asks before something is removed: `yes` names the answer that does it.
    pub(super) fn ask_removal(&mut self, title: impl Into<String>, message: String, yes: &str, cx: &EventCx) {
        self.ask(Question::removing((), Title::plain(title), message, yes, cx.l10n));
    }

    pub(super) fn ask(&mut self, question: Question<()>) {
        self.0 = Some(Over::Question(Box::new(question)));
    }

    /// A question is open: it takes the place of the panel it was asked from.
    pub(super) fn asks(&self) -> bool {
        matches!(self.0, Some(Over::Question(_)))
    }

    /// Opens `field` with `value` in it.
    pub(super) fn type_in(&mut self, mut field: InputPanel, value: &str, limit: usize, cx: &EventCx) {
        field.open(cx.theme, value, limit);
        self.0 = Some(Over::Field(Box::new(field)));
    }

    pub(super) fn draw(&mut self, cx: &mut DrawCx) {
        match &mut self.0 {
            Some(Over::Text(details)) => details.draw(cx),
            Some(Over::Question(question)) => question.draw(cx),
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
            Over::Question(question) => {
                let answer = match question.on_gesture(g)? {
                    Reply::Answer(0) => Some(Answer::Yes),
                    Reply::Answer(_) => Some(Answer::No),
                    Reply::Outside => None,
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

    /// Puts the question where a draw would.
    #[cfg(test)]
    pub(super) fn stand(&mut self, screen: Rect, t: &crate::ui::theme::Theme) {
        if let Some(Over::Question(question)) = &mut self.0 {
            question.stand(screen, t);
        }
    }

    /// The button that says yes, or saves.
    #[cfg(test)]
    pub(super) fn yes(&self) -> Rect {
        match &self.0 {
            Some(Over::Question(question)) => question.answers()[0].rect(),
            Some(Over::Field(field)) => field.save.rect(),
            _ => panic!("nothing asks"),
        }
    }

    #[cfg(test)]
    pub(super) fn cancel(&self) -> Rect {
        match &self.0 {
            Some(Over::Question(question)) => question.answers()[1].rect(),
            Some(Over::Field(field)) => field.cancel.rect(),
            _ => panic!("nothing asks"),
        }
    }
}
