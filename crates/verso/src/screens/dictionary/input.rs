//! Touches, keys and typing: `on_gesture` (through `typing_gesture`,
//! `gesture`, `foot_gesture` and `word_gesture`), `on_key`, `on_text_input`,
//! and their helpers `pulled`, `turn`, `start_editing` and `manage_event`.
use super::*;
use crate::ui::gesture::Direction;

/// How far the short line has to be dragged before that counts, not the tap.
const PULL_MM: f32 = 4.0;

fn tapped(event: Option<PressEvent>) -> bool {
    matches!(event, Some(PressEvent::Tap | PressEvent::LongPressEnd))
}

impl Lookup {
    pub fn on_text_input(&mut self, input: &TextInput, cx: &mut EventCx) -> bool {
        if !self.keyboard.visible {
            return false;
        }
        match input {
            // Nothing typed is nothing to look up.
            TextInput::Submit if self.typed.value().trim().is_empty() => {}
            TextInput::Submit => self.submit(false),
            TextInput::Dismiss => self.stop_typing(),
            _ => {
                self.typed.edit(input);
            }
        }
        self.place(cx.theme);
        cx.redraw();
        true
    }
    /// The block gives way to the keyboard, with what was looked up in a field
    /// over the keys.
    pub(super) fn start_editing(&mut self) {
        let icon = if self.on_wikipedia() { Icon::Globe } else { Icon::Dictionary };
        self.typed = SearchField::new("").with_icon(icon).with_limit(QUERY_LIMIT).closing();
        self.typed.set(&one_line(&self.query));
        self.keyboard.visible = true;
    }
    fn manage_event(&mut self) -> LookupEvent {
        self.choices = None;
        self.returning = true;
        if !self.complete {
            self.worker.cancel();
        }
        LookupEvent::Manage(self.set_known.then(|| self.active_set.clone()))
    }
    /// One page on or back, in the open list or in the text; not while typing.
    pub fn on_key(&mut self, key: crate::platform::KeyAction, t: &Theme) -> bool {
        if self.keyboard.visible {
            return false;
        }
        let moved = match &mut self.choices {
            Some((_, choices)) => choices.on_key(key),
            None => self.turn(key.step()),
        };
        self.place(t);
        moved
    }
    /// One page on or back. Past the last page comes the next dictionary that
    /// has the word, from its first page, and before the first the one before.
    fn turn(&mut self, way: isize) -> bool {
        if let Some(page) = self.pager.page.checked_add_signed(way).filter(|page| *page < self.pager.pages) {
            self.pager.set(page, self.pager.pages);
            if let Some(list) = &mut self.list {
                list.page = page;
            }
            return true;
        }
        // Another page may still come.
        if !self.has_neighbours() || way > 0 && self.pager.incomplete {
            return false;
        }
        let next = self.match_index().and_then(|i| i.checked_add_signed(way)).filter(|&i| i < self.matches.len());
        next.inspect(|&next| self.choose(next)).is_some()
    }
    /// All gestures are consumed by the reader while this overlay is open.
    pub fn on_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Option<LookupEvent> {
        self.place(cx.theme);
        let event = if self.keyboard.visible {
            self.typing_gesture(g, cx);
            None
        } else {
            self.gesture(g, cx.theme)
        };
        self.place(cx.theme);
        // A touch on the page changes nothing until it ends.
        if event.is_some() || g.ends_touch() || !self.outside {
            cx.redraw();
        }
        event
    }
    /// The keys and the field over them take their touches. The × empties the
    /// field, and closes it when it is empty; so does a tap on the page.
    fn typing_gesture(&mut self, g: &Gesture, cx: &mut EventCx) {
        let t = cx.theme;
        let clear = !self.keyboard.is_listing() && self.typed.on_gesture(g, t) == Some(SearchFieldEvent::Clear);
        let input = match self.keyboard.on_gesture_inside(g, t) {
            Some(Some(input)) => input,
            Some(None) if clear && self.typed.value().is_empty() => TextInput::Dismiss,
            Some(None) if clear => TextInput::Clear,
            None if matches!(g, Gesture::Tap(_)) => TextInput::Dismiss,
            _ => return,
        };
        self.on_text_input(&input, cx);
    }
    fn gesture(&mut self, g: &Gesture, t: &Theme) -> Option<LookupEvent> {
        // An open list, and the style picker, keep every touch until a choice
        // or one outside.
        if let Some((_, choices)) = &mut self.choices {
            let chosen = choices.on_gesture(g)?;
            let (choosing, _) = self.choices.take()?;
            return match chosen {
                Chosen::Close => None,
                Chosen::More => Some(self.manage_event()),
                Chosen::Row(row) => self.chosen(choosing, row),
            };
        }
        if let Some(picker) = &mut self.style_picker {
            let picked = picker.on_gesture(g)?;
            self.style_picker = None;
            return match picked {
                Picked::Mark(mark) => Some(LookupEvent::HighlightAs(mark)),
                Picked::Close => None,
            };
        }
        if let Gesture::Down(p) = *g {
            self.pull = self.pull_reach(t).is_some_and(|reach| reach.contains(p)).then_some(p);
            self.outside = self.pull.is_none() && !self.block.contains(p) && !self.bar.rect().contains(p);
        }
        if let Some(from) = self.pull {
            return self.pulled(g, from, t);
        }
        if self.outside {
            return matches!(g, Gesture::Tap(_)).then_some(LookupEvent::Close);
        }
        if let Some(button) = self.bar.on_gesture(g) {
            let Some(tab) = self.bar_tab(button) else { return Some(LookupEvent::Close) };
            self.show_tab(tab);
            return None;
        }
        if !self.on_wikipedia()
            && let Some(event) = self.tool_gesture(g)
        {
            return event;
        }
        if self.has_pencil() && tapped(self.heading_press.on_gesture(g, self.heading)) {
            self.start_editing();
            return None;
        }
        if let Some(event) = self.foot.on_gesture(g) {
            return self.foot_event(event);
        }
        if self.on_dictionary() {
            self.word_gesture(g, t);
        }
        if let Gesture::Swipe { dir, .. } = g {
            match dir {
                Direction::Left => self.turn(1),
                Direction::Right => self.turn(-1),
                _ => false,
            };
        }
        if let Some(list) = &mut self.list
            && let Some(ListEvent::Tapped(index)) = list.on_gesture(g)
        {
            if self.tabs.needs_target() {
                return self.chosen(Choosing::Target(translate::targets(self.tabs.languages())), index);
            }
            self.open_match(index);
        }
        None
    }
    /// The short line: a tap, or a drag up or down, gives the block its other
    /// height once the finger lifts.
    fn pulled(&mut self, g: &Gesture, from: Point, t: &Theme) -> Option<LookupEvent> {
        if !g.ends_touch() {
            return None;
        }
        self.pull = None;
        let (tall, down) = (self.is_tall(), g.pos().y - from.y);
        let wanted = match () {
            _ if matches!(g, Gesture::Tap(_)) || down.abs() < t.mm(PULL_MM) => !tall,
            _ => down < 0,
        };
        if wanted == tall {
            return None;
        }
        if self.on_wikipedia() {
            // Only for now: it doesn't have the dictionaries' height.
            self.wikipedia_tall = Some(wanted);
            return None;
        }
        self.tall = wanted;
        Some(LookupEvent::Resized(wanted))
    }
    /// What a tile asks for: `Some(None)` when it was done here.
    fn tool_gesture(&mut self, g: &Gesture) -> Option<Option<LookupEvent>> {
        let deeper = !self.history.is_empty();
        if deeper && tapped(self.back.on_gesture(g)) {
            self.go_back();
            return Some(None);
        }
        let [highlight, note, search, extend] = &mut self.tools;
        if tapped(search.on_gesture(g)) {
            return Some(Some(LookupEvent::Search(self.shown_query().to_owned())));
        }
        // The rest is about the book's own word.
        if deeper {
            return None;
        }
        match highlight.on_gesture(g) {
            Some(PressEvent::LongPress) => {
                highlight.keep_press(&Tile::icon(Icon::Highlighter));
                return Some(Some(LookupEvent::PickStyle));
            }
            Some(_) => return Some(Some(LookupEvent::Highlight)),
            None => {}
        }
        if tapped(note.on_gesture(g)) {
            return Some(Some(LookupEvent::Note));
        }
        tapped(extend.on_gesture(g)).then_some(Some(LookupEvent::Extend))
    }
    fn foot_event(&mut self, event: FootEvent) -> Option<LookupEvent> {
        let act = match event {
            FootEvent::Tapped(act) => act,
            FootEvent::Held => Act::Manage,
            FootEvent::Turn(way) => {
                self.turn(way);
                return None;
            }
        };
        match act {
            Act::Dictionary => self.choose_dictionary(),
            Act::GetDictionaries => {
                self.returning = true;
                return Some(LookupEvent::GetDictionaries);
            }
            Act::Forms => return self.forms_offer.clone().map(LookupEvent::Install),
            Act::Manage => return Some(self.manage_event()),
            Act::Edition => self.choose_edition(),
            Act::Matches => self.choose_match(),
            Act::Source => self.choose_source(),
            Act::Target | Act::Language => self.choose_target(),
            Act::Service => self.choose_provider(),
            Act::WifiOn => {
                self.tabs.turn_wifi_on();
                self.show_new_reply();
            }
            Act::Retry => {
                self.tabs.retry();
                self.show_new_reply();
            }
        }
        None
    }
    /// Touches on the definition: a tap, or a long press released in
    /// place, looks up the word under the finger, which shows inverted while
    /// it is down. Moving away or swiping (which turns pages) lets go.
    fn word_gesture(&mut self, g: &Gesture, t: &Theme) {
        match *g {
            Gesture::Down(p) => {
                let touchable = self.body.contains(p) && self.pages.is_some() && self.layout_error.is_none();
                self.word_press = touchable.then_some(WordPress { at: p, hit: None, long: false, released: false });
            }
            Gesture::LongPress(_) => {
                if let Some(press) = &mut self.word_press {
                    press.long = true;
                }
            }
            // Before a long press, Move means the finger left the tap slop.
            Gesture::Move(p) => {
                if self.word_press.as_ref().is_some_and(|w| !w.long || w.at.distance(p) > t.mm(3.0) as f32) {
                    self.word_press = None;
                }
            }
            Gesture::Tap(_) | Gesture::End(_) => {
                let Some(mut press) = self.word_press.take() else { return };
                if matches!(g, Gesture::End(_)) && !press.long {
                    return;
                }
                match press.hit {
                    Some(Some(hit)) => self.look_up_word(hit.query, hit.context),
                    Some(None) => {}
                    None => {
                        press.released = true;
                        self.word_press = Some(press);
                    }
                }
            }
            Gesture::Swipe { .. } | Gesture::Cancel(_) => self.word_press = None,
        }
    }
}
