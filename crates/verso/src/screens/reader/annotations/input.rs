//! Touches, keys and text input on the Notes page and its panels.

use super::super::marks::{Noted, remove_noted};
use super::*;

impl View {
    /// Text input for the import path or the note. Returns whether it was
    /// consumed and what the note's keys ask for.
    pub fn input(&mut self, input: &TextInput) -> (bool, Option<Event>) {
        match &mut self.mode {
            Mode::Import if self.field.focused => {
                match input {
                    TextInput::Dismiss | TextInput::Submit => {
                        self.field.focused = false;
                        self.keyboard.visible = false;
                    }
                    _ => {
                        self.field.edit(input);
                    }
                }
                (true, None)
            }
            Mode::Note(editor) => {
                let event = editor.input(input, self.l10n);
                (true, event.and_then(|event| self.note_event(event)))
            }
            _ => (false, None),
        }
    }
    fn note_event(&mut self, event: NoteEvent) -> Option<Event> {
        let Mode::Note(editor) = &self.mode else { return None };
        match (event, &editor.target) {
            (NoteEvent::Save, target) => Some(Event::SaveNote(target.clone(), editor.text().into())),
            (NoteEvent::Full, _) => Some(Event::NoteFull),
            (NoteEvent::Delete, NoteTarget::Existing(i)) => Some(Event::DeleteNote(*i)),
            (NoteEvent::Close, NoteTarget::Existing(_)) => {
                self.close_note();
                self.astray().then_some(Event::Close)
            }
            (NoteEvent::Close | NoteEvent::Delete, NoteTarget::New(_)) => Some(Event::Close),
        }
    }
    /// Leaves the note editor: back to where it was opened, or (for a new
    /// highlight) the caller closes the view.
    pub fn close_note(&mut self) {
        if matches!(&self.mode, Mode::Note(editor) if matches!(editor.target, NoteTarget::Existing(_))) {
            self.mode = Mode::List;
        }
    }
    /// Pages the list as a swipe would, with no panel over it.
    pub fn on_key(&mut self, key: crate::platform::KeyAction) -> bool {
        if !self.on_list() || self.open.is_some() || !self.shell.on_key(key) {
            return false;
        }
        self.stay();
        true
    }
    /// What shows pressed, picked or open: every control a touch can hold,
    /// the filter, the editor and the import's field and keyboard. The list's rows
    /// follow from the filter, so they aren't listed again.
    pub fn visual_state(&self) -> impl PartialEq + use<> {
        let (importing, editor) = match &self.mode {
            Mode::List => (false, None),
            Mode::Import => (true, None),
            Mode::Note(editor) => (false, Some(editor.visual_state())),
        };
        let open = self.open.as_ref().map(|open| (open.about, open.panel.as_ref().map(|panel| panel.visual_state())));
        (
            (self.shell.visual_state(), self.held.filter(|_| self.press.is_down()), self.show, self.chip),
            (open, self.confirm.as_ref().map(Question::pressed)),
            ([self.top.is_pressed(), self.retry.is_pressed(), self.primary.is_pressed()], self.field.focused),
            ((self.keyboard.rect(), self.keyboard.visual_state()), importing, editor),
        )
    }

    pub fn gesture(
        &mut self,
        g: &Gesture,
        state: &State,
        numbering: PageNumbering<'_>,
        t: &Theme,
        layout_busy: bool,
        now: Instant,
    ) -> Option<Event> {
        if let Mode::Note(editor) = &mut self.mode {
            let event = editor.gesture(g, t, self.l10n)?;
            return self.note_event(event);
        }
        if self.keyboard.visible {
            if let Some(i) = self.keyboard.on_gesture(g, t) {
                return self.input(&i).1;
            }
            return None;
        }
        if self.mode.is_list() {
            return self.touch_list(g, state, numbering, t, layout_busy, now);
        }
        if self.top.on_gesture(g) {
            self.mode = Mode::List;
            return Some(Event::CancelImport);
        }
        if self.field.on_gesture(g) {
            self.field.focused = true;
            self.keyboard.visible = true;
        }
        if !self.primary.on_gesture(g) {
            return None;
        }
        let path = PathBuf::from(self.field.value());
        if state.preview.is_some() && self.preview_path.as_ref() == Some(&path) {
            return Some(Event::Confirm);
        }
        self.preview_path = Some(path.clone());
        Some(Event::Preview(path))
    }

    fn touch_list(
        &mut self,
        g: &Gesture,
        state: &State,
        numbering: PageNumbering<'_>,
        t: &Theme,
        layout_busy: bool,
        now: Instant,
    ) -> Option<Event> {
        if let Some(confirm) = &mut self.confirm {
            let index = confirm.request;
            let remove = confirm.on_gesture(g)?.accepts();
            self.confirm = None;
            return remove.then_some(Event::Remove(index));
        }
        if let Some(open) = &mut self.open {
            // Until its first draw it is nowhere to touch.
            let about = open.about;
            let panel = open.panel.as_mut()?;
            return match self.shell.touch_panel(panel, g, now) {
                PanelTouch::Tapped(tap) => self.act(tap, about, state, numbering, t, layout_busy),
                PanelTouch::Shell(event) => self.shell_event(event),
                PanelTouch::Close if self.over_page.is_some() => Some(Event::Close),
                PanelTouch::Close => {
                    self.open = None;
                    None
                }
                PanelTouch::None => None,
            };
        }
        if let Some(event) = self.shell.on_gesture(g, t, now) {
            (self.press, self.held) = Default::default();
            return self.shell_event(event);
        }
        if matches!(self.message.what, What::Retry(_))
            && self.retry.on_gesture(g) == Some(PressEvent::Tap)
            && !state.pending
        {
            return Some(Event::Retry);
        }
        self.touch_rows(g);
        None
    }

    fn shell_event(&mut self, event: ShellEvent) -> Option<Event> {
        match event {
            ShellEvent::Go(place) => return Some(Event::Go(place)),
            ShellEvent::QuickSettings => return Some(Event::QuickSettings),
            ShellEvent::Panel => self.open_panel(About::List),
            ShellEvent::Turned => self.stay(),
        }
        None
    }

    /// A tap or a hold on an entry opens its panel.
    fn touch_rows(&mut self, g: &Gesture) {
        let page = self.shell.header.page;
        let Some(laid) = &self.laid else { return };
        if let Gesture::Down(p) = g {
            self.held = laid.row_at(page, *p);
        }
        let Some(row) = self.held else { return };
        let Some(area) = laid.row_rect(page, row) else { return };
        if let Some(PressEvent::Tap | PressEvent::LongPress) = self.press.on_gesture(g, area)
            && let Some(row) = self.rows.get(row)
        {
            self.open_panel(About::Entry(row.index));
        }
    }

    fn open_panel(&mut self, about: About) {
        (self.press, self.held) = Default::default();
        self.stay();
        self.shell.panel_opened();
        self.open = Some(panel::Open::new(about));
    }

    /// A tap on tile `tap` of the open panel.
    fn act(
        &mut self,
        tap: Tap,
        about: About,
        state: &State,
        numbering: PageNumbering<'_>,
        t: &Theme,
        layout_busy: bool,
    ) -> Option<Event> {
        let index = match about {
            About::Entry(index) => index,
            About::List => {
                match tap {
                    Tap::Show(show) => {
                        self.show = show;
                        // A colour lists highlights: any other kind clears it.
                        self.chip = self.chip.filter(|_| show == Show::Highlights);
                    }
                    Tap::Color(color) => {
                        self.chip = (self.chip != Some(color)).then_some(color);
                        if self.chip.is_some() {
                            self.show = Show::Highlights;
                        }
                    }
                    Tap::Export => {
                        if !state.can_export() {
                            return None;
                        }
                        self.open = None;
                        return Some(Event::Export);
                    }
                    Tap::Import => {
                        if !state.can_import() {
                            return Some(Event::NotReady);
                        }
                        self.open = None;
                        self.mode = Mode::Import;
                        self.preview_path = Some(self.field.value().into());
                        return Some(Event::Preview(self.field.value().into()));
                    }
                    _ => return None,
                }
                self.anchor = Anchor::Here;
                self.refresh(state, numbering);
                return None;
            }
        };
        let a = state.collection.records.get(index)?;
        let lost = !state.checking() && state.pages_of(index).is_none();
        match tap {
            Tap::Remove if !state.can_save() => Some(Event::NotReady),
            Tap::Remove if a.note.is_some() => {
                let note = a.note.as_deref().unwrap_or_default();
                let what = if a.kind == Kind::Bookmark { Noted::Bookmark } else { Noted::Highlight };
                let question = remove_noted(index, what, note, self.l10n);
                self.confirm = Some(question.on_side(self.shell.side()));
                None
            }
            Tap::Remove => Some(Event::Remove(index)),
            Tap::Adjust if state.can_adjust(index, layout_busy) => Some(Event::Adjust(index)),
            Tap::Open if state.pages_of(index).is_some() => Some(Event::Jump(index)),
            Tap::Adjust | Tap::Open if lost => None,
            Tap::Adjust | Tap::Open => Some(Event::NotReady),
            Tap::EditNote if !state.ready => Some(Event::NotReady),
            Tap::EditNote => {
                self.edit_note(NoteTarget::Existing(index), state, t);
                None
            }
            Tap::Style(style) if style == a.style => None,
            Tap::Color(color) if color == a.color => None,
            Tap::Style(_) | Tap::Color(_) if !state.can_save() => Some(Event::NotReady),
            Tap::Style(style) => Some(Event::Style(index, style, a.color)),
            Tap::Color(color) => Some(Event::Style(index, a.style, color)),
            Tap::Show(_) | Tap::Export | Tap::Import => None,
        }
    }
}
