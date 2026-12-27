//! Touches, keys and text input on the Notes page and its panels.

use super::*;

impl View {
    /// Text input for the import path or the note. Returns whether it was
    /// consumed and, for the note's Save key, the save request.
    pub fn input(&mut self, input: &TextInput) -> (bool, Option<Event>) {
        match &self.mode {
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
            Mode::Note(target) if self.note.focused => {
                match input {
                    TextInput::Submit => {
                        return (true, Some(Event::SaveNote(target.clone(), self.note.value().into())));
                    }
                    TextInput::Dismiss => {
                        self.note.focused = false;
                        self.keyboard.visible = false;
                    }
                    _ => {
                        self.note.edit(input);
                    }
                }
                (true, None)
            }
            _ => (false, None),
        }
    }
    /// Leaves the note editor: back to where it was opened, or (for a new
    /// highlight) the caller closes the view.
    pub fn close_note(&mut self, t: &Theme) {
        if let Mode::Note(NoteTarget::Existing(_)) = self.mode {
            self.focus_note(false, t);
            self.mode = Mode::List;
        }
    }
    /// Leaves it without saving.
    fn leave_note(&mut self, t: &Theme) -> Option<Event> {
        self.close_note(t);
        self.astray().then_some(Event::Close)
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
    /// the filter, and the editor's field and keyboard. The list's rows
    /// follow from the filter, so they aren't listed again.
    pub fn visual_state(&self) -> impl PartialEq + use<> {
        let mode = match self.mode {
            Mode::List => 0,
            Mode::Import => 1,
            Mode::Note(_) => 2,
        };
        let open = self.open.as_ref().map(|open| (open.about, open.panel.as_ref().map(|panel| panel.visual_state())));
        (
            (self.shell.visual_state(), self.held.filter(|_| self.press.is_down()), self.show, self.chip),
            (open, self.confirm.as_ref().map(ConfirmDelete::visual_state)),
            (
                [
                    self.top.is_pressed(),
                    self.retry.is_pressed(),
                    self.primary.is_pressed(),
                    self.delete_note.is_pressed(),
                    self.save_note.is_pressed(),
                    self.cancel_note.is_pressed(),
                ],
                self.field.focused,
                self.note.focused,
            ),
            ((self.keyboard.rect(), self.keyboard.visual_state()), mode),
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
            return match &self.mode {
                Mode::List => None,
                Mode::Import => {
                    self.mode = Mode::List;
                    Some(Event::CancelImport)
                }
                Mode::Note(NoteTarget::New(_)) => Some(Event::Close),
                Mode::Note(NoteTarget::Existing(_)) => self.leave_note(t),
            };
        }
        match &self.mode {
            Mode::List => {}
            Mode::Import => {
                if self.field.on_gesture(g) {
                    self.field.focused = true;
                    self.keyboard.visible = true;
                }
                if self.primary.on_gesture(g) {
                    return Some(
                        if state.preview.is_some()
                            && self.preview_path.as_ref().is_some_and(|p| p == std::path::Path::new(self.field.value()))
                        {
                            Event::Confirm
                        } else {
                            self.preview_path = Some(self.field.value().into());
                            Event::Preview(self.field.value().into())
                        },
                    );
                }
            }
            Mode::Note(target) => {
                let target = target.clone();
                if self.note.on_gesture(g) {
                    self.focus_note(true, t);
                }
                if self.save_note.on_gesture(g) {
                    return Some(Event::SaveNote(target, self.note.value().into()));
                }
                if self.can_delete
                    && self.delete_note.on_gesture(g)
                    && let NoteTarget::Existing(i) = target
                {
                    return Some(Event::DeleteNote(i));
                }
                if self.cancel_note.on_gesture(g) {
                    return match target {
                        NoteTarget::New(_) => Some(Event::Close),
                        NoteTarget::Existing(_) => self.leave_note(t),
                    };
                }
            }
        }
        None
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
            let index = confirm.target;
            let remove = confirm.on_gesture(g)?;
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
            Tap::Remove if a.kind == Kind::Bookmark && a.note.is_some() => {
                self.confirm = Some(ConfirmDelete::with_action(
                    t,
                    self.screen,
                    index,
                    self.l10n.t("bookmark-remove-title"),
                    self.l10n.t("bookmark-remove-one-message").into_owned(),
                    self.l10n.t("bookmark-remove-action"),
                    Icon::Trash,
                    self.l10n,
                ));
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
