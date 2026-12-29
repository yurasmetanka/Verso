//! The note editor, the one for a passage, a word, a highlight and a bookmark:
//! a field over the keys, with Delete note beside it by the hand when there is
//! a note. It opens over the page being read or over the Notes list, wherever
//! the note was asked for. Its Save is on the last key; a tap on what shows
//! above it closes it, and asks first when something was changed.
use super::*;
use crate::{
    annotations::clean_note,
    screens::question::{Reply as Answer, Title},
    ui::widgets::{side_panel::Side, text_area::TEXT_AREA_H_MM},
};

/// Delete note, 196 px at 300 dpi.
const DELETE_W_MM: f32 = 16.6;

pub enum NoteEvent {
    Save,
    Delete,
    Close,
    /// No more characters fit.
    Full,
}

pub(in crate::screens::reader) struct NoteEditor {
    pub target: NoteTarget,
    note: TextArea,
    keyboard: Keyboard,
    delete: Option<Tile>,
    side: Side,
    /// The note as it was opened.
    before: String,
    /// "Keep what you wrote?", in the place of the keys.
    asking: Option<Question<()>>,
}

impl NoteEditor {
    pub fn new(
        target: NoteTarget,
        note: Option<&str>,
        (screen, side): (Rect, Side),
        store: &Store,
        t: &Theme,
        l10n: L10n,
    ) -> Self {
        let mut area = TextArea::new(l10n.t("notes-write-placeholder"), NOTE_LIMIT);
        area.set_value(note.unwrap_or_default());
        let mut keyboard = Keyboard::new(store);
        keyboard.set_head(t.mm(TEXT_AREA_H_MM));
        keyboard.set_submit(l10n.t("action-save"));
        keyboard.visible = true;
        keyboard.place(screen, t);
        let mut editor = Self {
            target,
            before: area.value().to_owned(),
            note: area,
            keyboard,
            delete: note.map(|_| Tile::new(Icon::Trash, l10n.t("notes-delete-note")).or_short(l10n.t("common-delete"))),
            side,
            asking: None,
        };
        editor.place(t);
        editor
    }

    fn place(&mut self, t: &Theme) {
        let head = self.keyboard.head(t);
        let Some(delete) = &mut self.delete else { return self.note.place(head) };
        let w = t.mm(DELETE_W_MM);
        let (tile, rest) = if self.side == Side::Left { head.split_left(w) } else { head.split_right(w) };
        delete.place(tile);
        let rest =
            if self.side == Side::Left { rest.split_left(t.sizes.gap).1 } else { rest.split_right(t.sizes.gap).1 };
        self.note.place(rest);
    }

    pub fn text(&self) -> &str {
        self.note.value()
    }

    /// Where what is under it ends. None while the question is asked, which
    /// leaves that whole.
    pub fn top(&self) -> Option<i32> {
        self.asking.is_none().then(|| self.keyboard.rect().y)
    }

    fn close(&mut self, l10n: L10n) -> Option<NoteEvent> {
        // Spaces around it aren't saved, so they are nothing to lose.
        if clean_note(self.text()) == clean_note(&self.before) {
            return Some(NoteEvent::Close);
        }
        self.asking = Some(keep_question(l10n));
        None
    }

    pub fn input(&mut self, input: &TextInput, l10n: L10n) -> Option<NoteEvent> {
        if self.asking.is_some() {
            return None;
        }
        match input {
            TextInput::Submit => Some(NoteEvent::Save),
            TextInput::Dismiss => self.close(l10n),
            TextInput::Insert(_) if self.note.full() => Some(NoteEvent::Full),
            _ => {
                self.note.edit(input);
                None
            }
        }
    }

    pub fn gesture(&mut self, g: &Gesture, t: &Theme, l10n: L10n) -> Option<NoteEvent> {
        if let Some(question) = &mut self.asking {
            let answer = question.on_gesture(g)?;
            self.asking = None;
            return match answer {
                Answer::Answer(0) => Some(NoteEvent::Save),
                Answer::Answer(_) => Some(NoteEvent::Close),
                // Back to the keys: neither was meant.
                Answer::Outside => None,
            };
        }
        if !self.keyboard.is_listing() {
            if self.note.on_gesture(g, t) {
                self.note.edit(&TextInput::Clear);
            }
            if self.delete.as_mut().and_then(|tile| tile.on_gesture(g)) == Some(PressEvent::Tap) {
                return Some(NoteEvent::Delete);
            }
        }
        let before = self.keyboard.rect();
        let input = self.keyboard.on_gesture_inside(g, t);
        if self.keyboard.rect() != before {
            self.place(t);
        }
        match input {
            Some(input) => self.input(&input?, l10n),
            None if matches!(g, Gesture::Tap(_)) => self.close(l10n),
            None => None,
        }
    }

    /// What a touch changes of how it looks.
    pub fn visual_state(&self) -> impl PartialEq + use<> {
        (
            (self.keyboard.rect(), self.keyboard.visual_state()),
            self.note.value().len(),
            (self.note.is_pressed(), self.delete.as_ref().is_some_and(Tile::is_pressed)),
            self.asking.as_ref().map(Question::pressed),
        )
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        if let Some(question) = &mut self.asking {
            return question.draw(cx);
        }
        if cx.bare {
            return;
        }
        // A tap above it closes it.
        cx.take_touches();
        self.keyboard.draw(cx);
        self.note.draw(cx);
        if let Some(delete) = &self.delete {
            delete.draw(cx);
        }
    }

    #[cfg(test)]
    pub fn delete_tile(&self) -> Option<&Tile> {
        self.delete.as_ref()
    }
    #[cfg(test)]
    pub fn asks(&self) -> Option<&Question<()>> {
        self.asking.as_ref()
    }
    #[cfg(test)]
    pub fn clear_rect(&self, t: &Theme) -> Option<Rect> {
        self.note.clear_rect(t)
    }
}

fn keep_question(l10n: L10n) -> Question<()> {
    let answers = [(Icon::Check, "action-save"), (Icon::Close, "notes-leave-it")];
    let answers = answers.map(|(icon, key)| (icon, l10n.t(key).into_owned())).into();
    Question::new((), Title::plain(l10n.t("notes-keep-written")), "", answers)
}

#[cfg(test)]
fn samples(t: &Theme, screen: Rect, hand: Side, l10n: L10n) -> [NoteEditor; 2] {
    let store = Store::at(std::env::temp_dir().join("verso-no-store"));
    [None, Some("A note")].map(|note| NoteEditor::new(NoteTarget::Existing(0), note, (screen, hand), &store, t, l10n))
}

/// The field and the tile beside it.
#[cfg(test)]
pub(in crate::screens::reader) fn fills(
    t: &Theme,
    screen: Rect,
    hand: Side,
    l10n: L10n,
) -> impl Iterator<Item = Vec<Rect>> {
    let editors = samples(t, screen, hand, l10n).into_iter();
    editors.map(|editor| editor.delete.iter().map(Tile::rect).chain([editor.note.rect()]).collect())
}

#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let mut parts = keep_question(l10n).fit_parts("Keep the note", t, screen, side, text, l10n);
    for editor in samples(t, screen, side, l10n) {
        let block = editor.keyboard.rect();
        if let Some(tile) = &editor.delete {
            let (needed, room) = tile.label_fit(t, text);
            parts.push(crate::ui::fit::Parts::new("Note", block, []).title(Rect { w: room, ..tile.rect() }, needed));
        }
        let (rect, needed) = editor.keyboard.submit_fit(text, l10n, t);
        parts.push(crate::ui::fit::Parts::new("Note", block, []).title(rect, needed));
    }
    parts
}
