//! What a settings page shows over itself: a text to read, a question before
//! something is deleted, or a field above the keyboard. The page opens one,
//! hands it its overlay calls, and gets the answer. The field isn't drawn or
//! touched here: the frame does that (`Page::typing`).

#[cfg(test)]
use crate::geom::Rect;
use crate::platform::KeyAction;
use crate::screens::EventCx;
use crate::screens::books::Details;
use crate::screens::question::{Question, Reply, Title};
use crate::ui::gesture::Gesture;
use crate::ui::widget::DrawCx;

use super::typing::Typing;

enum Over {
    Text(Box<Details>),
    Question(Box<Question<()>>),
    Field(Box<Typing>),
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
    /// A text or a question is over the page. A field isn't: the page's rows
    /// stay in sight above it.
    pub(super) fn is_open(&self) -> bool {
        matches!(self.0, Some(Over::Text(_) | Over::Question(_)))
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

    pub(super) fn type_in(&mut self, field: Typing) {
        self.0 = Some(Over::Field(Box::new(field)));
    }

    pub(super) fn typing(&self) -> Option<&Typing> {
        match &self.0 {
            Some(Over::Field(field)) => Some(field),
            _ => None,
        }
    }

    pub(super) fn typing_mut(&mut self) -> Option<&mut Typing> {
        match &mut self.0 {
            Some(Over::Field(field)) => Some(field),
            _ => None,
        }
    }

    pub(super) fn draw(&mut self, cx: &mut DrawCx) {
        match &mut self.0 {
            Some(Over::Text(details)) => details.draw(cx),
            Some(Over::Question(question)) => question.draw(cx),
            Some(Over::Field(_)) | None => {}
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
            Over::Field(_) => None,
        }
    }

    pub(super) fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) {
        if let Some(Over::Text(details)) = &mut self.0 {
            details.on_key(key, cx);
        }
    }

    /// Puts the question where a draw would.
    #[cfg(test)]
    pub(super) fn stand(&mut self, screen: Rect, t: &crate::ui::theme::Theme) {
        if let Some(Over::Question(question)) = &mut self.0 {
            question.stand(screen, t);
        }
    }

    /// The button that says yes.
    #[cfg(test)]
    pub(super) fn yes(&self) -> Rect {
        match &self.0 {
            Some(Over::Question(question)) => question.answers()[0].rect(),
            _ => panic!("nothing asks"),
        }
    }

    #[cfg(test)]
    pub(super) fn cancel(&self) -> Rect {
        match &self.0 {
            Some(Over::Question(question)) => question.answers()[1].rect(),
            _ => panic!("nothing asks"),
        }
    }
}
