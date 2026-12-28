//! Search in a book: its field above the keyboard, or in the book's bottom bar
//! while that is away; the earlier searches in this book while the field is
//! empty, and the results (`results`) or what became of the search.
//!
//! Nothing is searched while typing: the Search key asks, or an earlier search
//! does. As in the library, a tap on nothing puts the keyboard away.

use super::Session;
use crate::document::{PageNumbering, SearchStatus, TocEntry};
use crate::geom::Rect;
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::platform::{KeyAction, TextInput};
use crate::screens::book_page::{PanelTouch, Place, Setup, Shell, ShellEvent};
use crate::screens::searched::{SearchedBefore, draw_nothing};
use crate::store::{SearchedIn, Store};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::side_panel::{Side, SidePanel};
use crate::ui::widgets::{ActionPanel, Keyboard, KeyboardState, PanelRow, SearchField, SearchFieldEvent, Tile};
use std::sync::Arc;
use std::time::Instant;

pub(in crate::screens::reader) enum SearchEvent {
    Go(Place),
    QuickSettings,
    Submit(String),
    /// The × emptied the field: there is nothing searched for any more.
    Cleared,
    Open(usize),
}

/// A tile of a held earlier search's panel.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Forget {
    This,
    All,
}

/// What the page needs besides the search.
pub(in crate::screens::reader) struct Open<'a> {
    pub screen: Rect,
    pub setup: Setup,
    pub store: &'a Store,
    /// The book's id: its searches are kept under it.
    pub book: &'a str,
    pub rtl: bool,
    pub l10n: L10n,
}

pub(in crate::screens::reader) struct SearchView {
    screen: Rect,
    shell: Shell,
    field: SearchField,
    keyboard: Keyboard,
    before: SearchedBefore,
    /// The earlier search held, and its panel.
    held: Option<(String, ActionPanel<Forget>)>,
    press: Press,
    pressed: Option<usize>,
    store: Store,
    book: String,
    l10n: L10n,
}

impl SearchView {
    /// `typing`: with the keyboard open.
    pub fn new(t: &Theme, open: Open<'_>, session: &mut Session, typing: bool) -> Self {
        let l10n = open.l10n;
        session.results.set_rtl(open.rtl);
        let shell =
            Shell::new(t, open.screen, l10n.t("search-page-title"), Place::Search, open.setup, l10n).with_strip(t);
        let mut field = SearchField::new(l10n.t("search-placeholder"));
        field.set(&session.query);
        let mut view = Self {
            screen: open.screen,
            shell,
            field,
            keyboard: Keyboard::new(open.store),
            before: SearchedBefore::default(),
            held: None,
            press: Press::default(),
            pressed: None,
            store: open.store.clone(),
            book: open.book.to_owned(),
            l10n,
        };
        view.keyboard.visible = typing;
        view.place(t);
        // The page with the result opened last.
        if let Some(current) = session.current {
            session.list_top = current;
        }
        view
    }

    pub fn typing(&self) -> bool {
        self.keyboard.visible
    }
    /// Other buttons in the bar.
    pub fn set_places(&mut self, places: Vec<Place>, t: &Theme) {
        self.shell.set_places(places, t);
        self.place(t);
    }
    /// See `Shell::follow_hand`.
    pub fn follow_hand(&mut self, hand: Side, places: Vec<Place>, t: &Theme) -> bool {
        self.shell.follow_hand(hand, places, t)
    }
    pub fn close_panel(&mut self) {
        self.held = None;
    }
    /// See `PageHeader::take_turned`.
    pub fn take_turned(&mut self) -> bool {
        self.shell.header.take_turned()
    }
    pub fn deadline(&self) -> Instant {
        self.shell.deadline()
    }
    pub fn on_tick(&mut self, now: Instant) -> bool {
        self.shell.on_tick(now)
    }

    fn type_here(&mut self, on: bool, t: &Theme) {
        if on {
            // In the languages that are on now.
            self.keyboard = Keyboard::new(&self.store);
        }
        self.keyboard.visible = on;
        self.place(t);
    }

    /// Places what depends on the keyboard and on the field being empty.
    fn place(&mut self, t: &Theme) {
        self.keyboard.set_head(t.sizes.strip_h);
        self.keyboard.place(self.screen, t);
        let typing = self.typing();
        self.shell.set_keyboard(typing.then(|| self.keyboard.rect()));
        self.field.place(if typing { self.keyboard.head(t) } else { self.shell.strip() });
        let words = if self.asks_nothing() { self.store.typed().searches(self.searched_in()) } else { Vec::new() };
        let area = self.shell.list(t).inset_xy(t.sizes.margin_page, 0);
        self.before.place(words, self.screen, area, t);
    }
    fn searched_in(&self) -> SearchedIn<'_> {
        SearchedIn::Book(&self.book)
    }
    /// The page is for the earlier searches.
    fn asks_nothing(&self) -> bool {
        self.field.value().is_empty()
    }
    /// The field has the words of `session`, not others being typed.
    fn shows(&self, session: &Session) -> bool {
        self.field.value().split_whitespace().eq(session.query.split_whitespace())
    }

    #[allow(clippy::type_complexity)]
    pub fn visual_state(
        &self,
    ) -> (KeyboardState, bool, String, (usize, usize, [bool; 4], Option<usize>), [Option<usize>; 3], bool) {
        let tile = self.held.as_ref().and_then(|(_, panel)| panel.visual_state().0);
        let row = self.pressed.filter(|_| self.press.is_down());
        (
            self.keyboard.visual_state(),
            self.field.is_pressed(),
            self.field.value().to_owned(),
            self.shell.visual_state(),
            [row, self.before.pressed(), tile],
            self.held.is_some(),
        )
    }

    pub fn on_text_input(&mut self, input: &TextInput, t: &Theme) -> (bool, Option<SearchEvent>) {
        if !self.typing() {
            return (false, None);
        }
        (true, self.edit(input, t))
    }

    fn edit(&mut self, input: &TextInput, t: &Theme) -> Option<SearchEvent> {
        match input {
            TextInput::Submit => return self.submit(t),
            TextInput::Dismiss => self.type_here(false, t),
            _ => {
                if self.field.edit(input) {
                    self.place(t);
                }
            }
        }
        None
    }

    /// The Search key: keeps the words for the next time and asks for them.
    fn submit(&mut self, t: &Theme) -> Option<SearchEvent> {
        let words = self.field.value().split_whitespace().collect::<Vec<_>>().join(" ");
        self.type_here(false, t);
        if words.is_empty() {
            return None;
        }
        self.store.typed().add_search(self.searched_in(), &words);
        Some(SearchEvent::Submit(words))
    }

    fn clear(&mut self, t: &Theme) -> Option<SearchEvent> {
        self.field.edit(&TextInput::Clear);
        self.place(t);
        Some(SearchEvent::Cleared)
    }

    /// Turns the list's pages as a swipe would; not while typing.
    pub fn on_key(&mut self, key: KeyAction, session: &mut Session) -> bool {
        let turned = !self.typing() && self.held.is_none() && self.shell.on_key(key);
        if turned {
            self.turned(session);
        }
        turned
    }
    /// From now on the list keeps to the page it is on.
    fn turned(&self, session: &mut Session) {
        if let Some(first) = session.results.first(self.shell.header.page) {
            session.list_top = first;
        }
    }

    pub fn on_gesture(&mut self, g: &Gesture, session: &mut Session, t: &Theme, now: Instant) -> Option<SearchEvent> {
        if self.held.is_some() {
            return self.touch_panel(g, t, now);
        }
        if self.typing() {
            let clear = !self.keyboard.is_listing() && self.field.on_gesture(g, t) == Some(SearchFieldEvent::Clear);
            let before = self.keyboard.rect();
            if let Some(input) = self.keyboard.on_gesture_inside(g, t) {
                if self.keyboard.rect() != before {
                    self.place(t);
                }
                return if clear { self.clear(t) } else { input.and_then(|input| self.edit(&input, t)) };
            }
        } else {
            match self.field.on_gesture(g, t) {
                Some(SearchFieldEvent::Clear) => return self.clear(t),
                Some(SearchFieldEvent::Type) => {
                    self.type_here(true, t);
                    return None;
                }
                None => {}
            }
        }
        match self.shell.on_gesture(g, t, now) {
            Some(ShellEvent::Go(place)) => return Some(SearchEvent::Go(place)),
            Some(ShellEvent::QuickSettings) => return (!self.typing()).then_some(SearchEvent::QuickSettings),
            Some(ShellEvent::Turned) => {
                self.turned(session);
                return None;
            }
            Some(ShellEvent::Panel) | None => {}
        }
        if let Some((words, held)) = self.before.on_gesture(g) {
            if held {
                self.hold(words, t);
                return None;
            }
            self.field.set(&words);
            return self.submit(t);
        }
        if let Some(index) = self.touch_results(g, session) {
            return Some(SearchEvent::Open(index));
        }
        if self.typing() && matches!(g, Gesture::Tap(_)) {
            // Nothing is there to tap: the keyboard goes.
            self.type_here(false, t);
        }
        None
    }

    fn touch_results(&mut self, g: &Gesture, session: &Session) -> Option<usize> {
        let page = self.shell.header.page;
        if let Gesture::Down(p) = *g {
            let hidden = self.asks_nothing() || session.catching_up();
            self.pressed = if hidden { None } else { session.results.at(page, p) };
        }
        let index = self.pressed?;
        let event = self.press.on_gesture(g, session.results.rect(page, index).unwrap_or_default());
        if !self.press.is_down() {
            self.pressed = None;
        }
        (event == Some(PressEvent::Tap)).then_some(index)
    }

    /// The panel of a held earlier search, up from the bar.
    fn hold(&mut self, words: String, t: &Theme) {
        self.type_here(false, t);
        let tile = |forget, key: &str| PanelRow::wide(forget, Tile::wide(Icon::Trash, self.l10n.t(key)), t);
        let rows = vec![
            PanelRow::Heading { title: words.clone(), detail: vec![self.l10n.t("library-search-before").into_owned()] },
            tile(Forget::This, "library-search-remove"),
            tile(Forget::All, "library-search-remove-all"),
        ];
        let panel = ActionPanel::new(self.shell.side(), SidePanel::width(2, t), self.shell.page(), rows);
        self.held = Some((words, panel));
        self.shell.panel_opened();
    }

    fn touch_panel(&mut self, g: &Gesture, t: &Theme, now: Instant) -> Option<SearchEvent> {
        let (words, panel) = self.held.as_mut()?;
        let tapped = match self.shell.touch_panel(panel, g, now) {
            PanelTouch::None => return None,
            PanelTouch::Tapped(forget) => Some((forget, words.clone())),
            PanelTouch::Close => None,
            PanelTouch::Shell(event) => {
                self.held = None;
                return match event {
                    ShellEvent::Go(place) => Some(SearchEvent::Go(place)),
                    ShellEvent::QuickSettings => Some(SearchEvent::QuickSettings),
                    ShellEvent::Panel | ShellEvent::Turned => None,
                };
            }
        };
        self.held = None;
        let typed = self.store.typed();
        match tapped {
            Some((Forget::This, words)) => typed.remove_search(self.searched_in(), &words),
            Some((Forget::All, _)) => typed.clear_searches(self.searched_in()),
            None => return None,
        }
        self.place(t);
        None
    }

    /// `way_back` names the page the way back goes to; `numbers` is None while
    /// the book's pages are about to change.
    pub fn draw(
        &mut self,
        cx: &mut DrawCx,
        session: &mut Session,
        toc: &Arc<[TocEntry]>,
        way_back: Option<&str>,
        numbers: Option<PageNumbering<'_>>,
    ) {
        let t = cx.theme;
        let asks_nothing = self.asks_nothing();
        let mut results = std::mem::take(&mut session.results);
        results.sync(session, toc, self.shell.columns(results.rtl(), t), cx.text, t);
        let header = &mut self.shell.header;
        (header.pages, header.page) = match asks_nothing || session.catching_up() {
            true => (1, 0),
            false => (results.pages(), results.page_of(session.list_top)),
        };
        let page = header.page;
        self.shell.draw(cx, way_back);
        let shown = self.shows(session);
        let area = self.shell.list(t).inset_xy(t.sizes.margin_page, 0);
        if asks_nothing {
            self.before.draw(cx);
        } else if session.catching_up() {
            // Only the field says how far it is.
        } else if !results.is_empty() {
            let pressed = self.pressed.filter(|_| self.press.is_down());
            results.draw(cx, session, page, pressed, numbers);
        } else if shown && let Some(error) = &session.error {
            draw_nothing(cx, area, &cx.l10n.t("search-failed"), error);
        } else if shown && session.status == Some(SearchStatus::Finished) {
            let (title, line) = (cx.l10n.t("library-search-nothing"), cx.l10n.t("search-nothing-line"));
            draw_nothing(cx, area, &title, &line);
        }
        session.results = results;
        let typing = self.typing();
        if typing {
            self.keyboard.draw(cx);
        }
        let count = if shown && !asks_nothing { session.found(cx.l10n) } else { String::new() };
        self.field.draw(cx, typing, &count);
        if let Some((_, panel)) = self.held.as_mut().filter(|_| !cx.bare) {
            panel.draw(cx);
        }
    }

    #[cfg(test)]
    pub fn shell(&self) -> &Shell {
        &self.shell
    }
    #[cfg(test)]
    pub fn before(&self) -> &SearchedBefore {
        &self.before
    }
    /// Where a result is, when it is on the page.
    #[cfg(test)]
    pub fn result(&self, session: &Session, index: usize) -> Option<Rect> {
        (!session.catching_up()).then(|| session.results.rect(self.shell.header.page, index))?
    }
    /// Where the panel of a held search has its Remove and Remove all.
    #[cfg(test)]
    pub fn forget_tiles(&self) -> Option<[Rect; 2]> {
        let (_, panel) = self.held.as_ref()?;
        Some([Forget::This, Forget::All].map(|forget| panel.tile(forget).expect("a tile").rect()))
    }
}
