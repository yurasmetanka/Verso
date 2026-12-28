//! Search: its field above the keyboard, or in the bottom bar while that is
//! away, the books found as Library's list rows, and what was searched before
//! while the field is empty.
//!
//! It is a state on top of Library or Home (`Books::search`). The results are
//! `Books::books` in `Books::grid`, as in Library, so opening a book and coming
//! back keeps them; every other way out drops the session (`leave_search`).
//! While the keyboard is open the bottom bar isn't there, the page above works
//! as usual, and a tap on nothing in it puts the keyboard away.
use super::home::{draw_divider, draw_lines};
use super::panels::{HeldText, Section};
use super::*;
use crate::ui::theme::{INK_FILL, INK_SOFT, PAPER};
use crate::ui::widgets::search_field::quiet_words;
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::tile::Tile;
use crate::ui::widgets::{KeyboardState, SearchField, SearchFieldEvent};

/// An earlier search's row.
const BEFORE_ROW_MM: f32 = 9.5;
/// Above the heading of the earlier searches, and above their rows.
const BEFORE_TOP_MM: f32 = 0.5;
const BEFORE_GAP_MM: f32 = 1.0;
/// Above "Nothing found".
const NOTHING_TOP_MM: f32 = 2.7;
/// Around a pressed row's words.
const PRESS_PAD_MM: f32 = 1.2;

pub(super) struct SearchSession {
    pub field: SearchField,
    /// What the books shown were matched with. Empty shows the earlier searches.
    pub folded: String,
    pub debounce_at: Option<std::time::Instant>,
    pub scope: Scope,
    /// The folder or group Search was opened in, where it starts; `None` on
    /// Home and at a view's top.
    pub here: Option<Scope>,
    pub page: usize,
    pub cache: SearchCache,
    pub keyboard: Keyboard,
    /// The earlier searches, newest first, and their rows while they show.
    before: Vec<String>,
    rows: Grid,
}

impl SearchSession {
    /// Whether the keyboard is open.
    pub fn typing(&self) -> bool {
        self.keyboard.visible
    }
    /// What a touch can change, for `NormalVisual`.
    pub fn visual_state(&self) -> (KeyboardState, bool, Option<usize>) {
        (self.keyboard.visual_state(), self.field.is_pressed(), self.rows.pressed())
    }
    #[cfg(test)]
    pub fn rows(&self) -> &Grid {
        &self.rows
    }
    /// Nothing is asked for: the page is for the earlier searches.
    fn asks_nothing(&self) -> bool {
        self.folded.is_empty()
    }
}

impl Books {
    pub(super) fn typing(&self) -> bool {
        self.search.as_ref().is_some_and(SearchSession::typing)
    }
    /// Opens Search, empty, with the keyboard. In a folder or a group it
    /// starts with what is in there.
    pub(super) fn open_search(&mut self, cx: &mut EventCx) {
        self.open_search_in(None, cx);
    }
    /// The same, starting in `place`: the folder or group shown where that
    /// is None.
    pub(super) fn open_search_in(&mut self, place: Option<Scope>, cx: &mut EventCx) {
        self.end_selection(cx);
        self.leave_search();
        self.save_navigation();
        self.prepare_browsing();
        let mut cache = std::mem::take(&mut self.search_cache);
        let started = std::time::Instant::now();
        cache.sync(&self.index);
        log::info!("search cache: {} books in {:?}", self.index.books.len(), started.elapsed());
        // At the top of a view, "here" is the whole library.
        let here = if place.is_some() {
            place
        } else if self.home_active || self.is_top_level() {
            None
        } else if self.in_groups() {
            self.group_scope()
        } else {
            self.navigation.folder.clone().map(|folder| self.collection_scope(folder))
        };
        self.search = Some(SearchSession {
            field: SearchField::new(cx.l10n.t("library-search-placeholder")),
            folded: String::new(),
            debounce_at: None,
            scope: here.clone().unwrap_or(Scope::All),
            here,
            page: 0,
            cache,
            keyboard: self.search_keyboard(),
            before: Vec::new(),
            rows: Grid::new(0, 1, 1),
        });
        self.pager.page = 0;
        self.refresh(cx.theme);
        cx.redraw();
    }
    /// Drops the search, if there is one: Library or Home is on again, at the
    /// page it was. The caller lays it out.
    pub(super) fn leave_search(&mut self) {
        if let Some(search) = self.search.take() {
            self.search_cache = search.cache;
            self.pager.page = self.navigation.page();
        }
    }
    /// A keyboard in the languages that are on now, with room for the field.
    fn search_keyboard(&self) -> Keyboard {
        let mut keyboard = Keyboard::new(&self.store);
        keyboard.visible = true;
        keyboard
    }

    /// Opens the keyboard or puts it away. The first book on the page stays on
    /// it, though the page holds more or fewer now.
    pub(super) fn show_keyboard(&mut self, on: bool, t: &Theme) {
        let keyboard = self.search_keyboard();
        let Some(search) = self.search.as_mut().filter(|search| search.keyboard.visible != on) else { return };
        if on {
            search.keyboard = keyboard;
        } else {
            search.keyboard.visible = false;
        }
        let first = self.grid.page * self.grid.paging().per_page;
        self.place_search(t);
        self.pager.set(first / self.grid.paging().per_page.max(1), self.pager.pages);
        self.grid.page = self.pager.page;
        self.sync_pages();
        self.load_page_states();
        self.save_navigation();
        self.prioritize();
    }
    /// Lays out the page for the books found, `self.books`.
    pub(super) fn place_search(&mut self, t: &Theme) {
        self.status.place(self.screen, t);
        self.frame.head.place(self.screen, t);
        (self.frame.book, self.frame.back) = (None, None);
        self.place_nav(crate::screens::nav::Place::Search, true, t);
        self.frame.strip = self.nav.strip().unwrap_or_default();
        let mut area = library_area(self.screen, t);
        let searches = self.store.typed().searches();
        let Some(search) = &mut self.search else { return };
        search.keyboard.set_head(t.sizes.strip_h);
        search.keyboard.place(self.screen, t);
        if search.typing() {
            search.field.place(search.keyboard.head(t));
            area.h = search.keyboard.rect().y - area.y;
        } else {
            search.field.place(self.frame.strip);
        }
        search.before = if search.asks_nothing() { searches } else { Vec::new() };
        let heading = t.mm(BEFORE_TOP_MM) + t.text.detail.line + t.mm(BEFORE_GAP_MM);
        let rows_area = Rect { y: area.y + heading, h: area.h - heading, ..area };
        search.rows = rows::list_grid(self.screen, rows_area, search.before.len(), t.mm(BEFORE_ROW_MM), t);
        self.grid = rows::list_grid(self.screen, area, self.books.len(), t.sizes.list_row_h, t);
        self.pager.set(self.pager.page, self.grid.paging().pages());
        self.grid.page = self.pager.page;
        self.home_view.ways.clear();
        self.place_search_controls(t);
    }
    /// What changes when a selection starts or ends.
    pub(super) fn place_search_controls(&mut self, t: &Theme) {
        let Some(search) = &self.search else { return };
        // From a folder where nothing is found, All books is in the panel.
        let offers = !self.books.is_empty() || search.here.is_some();
        self.frame.head.menu = offers && self.selection.is_none();
        self.sync_pages();
        self.place_selection(t);
    }

    pub(super) fn apply_search(&mut self, cx: &mut EventCx) {
        let Some(search) = &mut self.search else { return };
        search.debounce_at = None;
        let folded = search::fold(search.field.value().trim());
        if folded == search.folded {
            return;
        }
        self.selection = None;
        let started = std::time::Instant::now();
        search.folded = folded;
        self.pager.page = 0;
        self.refresh(cx.theme);
        cx.redraw();
        log::debug!("search query: {} matches prepared in {:?}", self.books.len(), started.elapsed());
    }

    pub(super) fn edit_search(&mut self, input: &TextInput, cx: &mut EventCx) {
        let Some(search) = &mut self.search else { return };
        if matches!(input, TextInput::Submit | TextInput::Dismiss) {
            if matches!(input, TextInput::Submit) {
                self.keep_search();
            }
            self.apply_search(cx);
            self.show_keyboard(false, cx.theme);
            return;
        }
        if !search.field.edit(input) {
            return;
        }
        let had_selection = self.selection.take().is_some();
        if matches!(input, TextInput::Clear) {
            self.apply_search(cx);
        } else if search::fold(search.field.value().trim()) == search.folded {
            search.debounce_at = None;
        } else {
            // Coalesce rapid keystrokes so sorting and grid redraws wait for a brief pause.
            search.debounce_at = Some(cx.now + SEARCH_DEBOUNCE);
        }
        if had_selection {
            self.place_controls(cx.theme);
        }
    }
    /// Keeps the words for the next time: the Search key was pressed, or a
    /// book they found was opened.
    pub(super) fn keep_search(&self) {
        if let Some(search) = &self.search {
            self.store.typed().add_search(search.field.value());
        }
    }
    /// An earlier search was tapped: its books, and no keyboard over them.
    fn search_again(&mut self, words: &str, cx: &mut EventCx) {
        let Some(search) = &mut self.search else { return };
        search.field.set(words);
        self.edit_search(&TextInput::Submit, cx);
        cx.redraw();
    }

    /// The part of a touch that is the open keyboard's or its field's. False
    /// leaves the touch to the page.
    pub(super) fn typing_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
        let Some(search) = self.search.as_mut().filter(|search| search.typing()) else { return false };
        let t = cx.theme;
        let clear = !search.keyboard.is_listing() && search.field.on_gesture(g, t) == Some(SearchFieldEvent::Clear);
        let before = search.keyboard.rect();
        let Some(input) = search.keyboard.on_gesture_inside(g, t) else { return false };
        if search.keyboard.rect() != before {
            self.place_search(t);
        }
        if let Some(input) = input.or(clear.then_some(TextInput::Clear)) {
            self.edit_search(&input, cx);
            cx.redraw();
        }
        true
    }
    /// Search's own controls while the page takes touches: the field in the
    /// bottom bar, and the earlier searches.
    pub(super) fn search_controls(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
        let choosing = self.selection.is_some();
        let Some(search) = &mut self.search else { return false };
        if !search.typing() && !choosing {
            match search.field.on_gesture(g, cx.theme) {
                Some(SearchFieldEvent::Clear) => {
                    self.edit_search(&TextInput::Clear, cx);
                    return true;
                }
                Some(SearchFieldEvent::Type) => {
                    self.show_keyboard(true, cx.theme);
                    cx.redraw();
                    return true;
                }
                None => {}
            }
        }
        let (i, held) = match search.rows.on_gesture(g) {
            Some(GridEvent::Tapped(i)) => (i, false),
            Some(GridEvent::LongPressed(i)) => (i, true),
            // The earlier searches have no parts.
            Some(GridEvent::HeadingHeld(_)) | None => return false,
        };
        let Some(words) = search.before.get(i).cloned() else { return false };
        if held {
            let tile = |key: &str| super::actions::held(Icon::Trash, &self.l10n.t(key));
            let tiles = vec![tile("library-search-remove"), tile("library-search-remove-all")];
            // The panel gets the rest of the touch, so the row would stay
            // pressed under it.
            search.rows.on_gesture(&Gesture::Cancel(g.pos()));
            self.open_held(MenuTarget::Search(words.clone()), HeldText::Title(words), tiles, g.pos(), cx.theme);
        } else {
            self.search_again(&words, cx);
        }
        true
    }
    /// A tile of a held earlier search's panel.
    pub(super) fn held_search_chosen(&mut self, words: &str, tile: usize, t: &Theme) {
        let typed = self.store.typed();
        if tile == 0 {
            typed.remove_search(words)
        } else {
            typed.clear_searches()
        }
        self.place_search(t);
    }

    /// The order of the books, and where to search when Search was opened in
    /// a folder or group. The keyboard is away: the panel stands on the bar.
    pub(super) fn open_search_panel(&mut self, side: Side, t: &Theme) {
        self.show_keyboard(false, t);
        let l10n = self.l10n;
        let Some(search) = &self.search else { return };
        let choice = |choice, label: String, on| (choice, Tile::choice(label).switched(on));
        let sorts = Sort::ALL.map(|s| {
            choice(BrowseChoice::Sort(s), crate::screens::format::sort_label(s, l10n).into_owned(), s == self.sort)
        });
        let mut sections = vec![Section { heading: l10n.t("library-browse-sort").into_owned(), tiles: sorts.into() }];
        if let Some(name) = search.here.as_ref().and_then(|here| scope_name(here, l10n)) {
            let all = search.scope == Scope::All;
            let tiles = vec![
                choice(BrowseChoice::Here, name, !all),
                choice(BrowseChoice::AllBooks, l10n.t("browse-all-books").into_owned(), all),
            ];
            sections.push(Section { heading: l10n.t("library-search-in").into_owned(), tiles });
        }
        self.overlay = Some(Overlay::Browse(BrowsePanel::column(side, self.page_area(), sections, t)));
        self.grid.on_gesture(&Gesture::Cancel(Point::default()));
    }
    /// Searches in the folder or group Search was opened in, or everywhere.
    pub(super) fn set_scope(&mut self, all: bool, cx: &mut EventCx) {
        let Some(search) = &mut self.search else { return };
        let scope = if all { Scope::All } else { search.here.clone().unwrap_or(Scope::All) };
        if scope == search.scope {
            return;
        }
        search.scope = scope;
        search.debounce_at = None;
        search.folded = search::fold(search.field.value().trim());
        self.pager.page = 0;
        let previous = self.grid.rect();
        self.refresh(cx.theme);
        self.refresh_grid(cx, previous);
    }

    /// The status bar, the title row, and what is on the page when that isn't
    /// books.
    pub(super) fn draw_search_page(&mut self, cx: &mut DrawCx) {
        self.draw_status_bar(cx);
        self.frame.head.title = cx.l10n.t("library-search-title").into_owned();
        self.frame.head.note = String::new();
        self.frame.head.draw(cx);
        let Some(search) = &self.search else { return };
        let t = cx.theme;
        let page = library_area(self.screen, t);
        if !search.asks_nothing() {
            if self.books.is_empty() {
                let title = Rect { y: page.y + t.mm(NOTHING_TOP_MM), h: t.text.row_title.line, ..page };
                cx.label(&cx.l10n.t("library-search-nothing"), t.text.row_title, INK, title, HAlign::Left);
                let rest = Rect { y: title.bottom() + t.mm(0.35), h: 3 * t.text.detail.line, ..page };
                draw_lines(cx, &cx.l10n.t("library-search-nothing-line"), t.text.detail, INK_SOFT, rest);
            }
            return;
        }
        if search.before.is_empty() {
            return;
        }
        let heading = Rect { y: page.y + t.mm(BEFORE_TOP_MM), h: t.text.detail.line, ..page };
        cx.label(&cx.l10n.t("library-search-before"), t.text.detail, INK_SOFT, heading, HAlign::Left);
        let words = quiet_words(t);
        let top = search.rows.rect().y;
        search.rows.draw(cx, |cx, i, row, pressed| {
            if row.y > top {
                draw_divider(cx, row);
            }
            let ink = if pressed {
                let fill = row.inset(-t.mm(PRESS_PAD_MM)).inset_xy(0, 2 * t.mm(PRESS_PAD_MM));
                cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, INK_FILL);
                cx.hint(fill, RefreshMode::Fast);
                PAPER
            } else {
                INK
            };
            cx.label(&search.before[i], words, ink, row, HAlign::Left);
        });
    }
    /// The field and what it stands in, over the page.
    pub(super) fn draw_search_field(&mut self, cx: &mut DrawCx) {
        let Some(search) = &self.search else { return };
        let count =
            if search.asks_nothing() { String::new() } else { counted(self.books.len(), CountNoun::Book, cx.l10n) };
        if !search.typing() {
            self.nav.draw(cx);
            if self.selection.is_some() {
                super::panels::draw_strip_tile(cx, self.frame.strip);
            } else {
                search.field.draw(cx, false, &count);
            }
            return;
        }
        search.keyboard.draw(cx);
        search.field.draw(cx, true, &count);
    }
}

/// What the panel calls the place Search was opened in.
fn scope_name(scope: &Scope, l10n: L10n) -> Option<String> {
    match scope {
        Scope::All => None,
        Scope::Collection { folder, .. } => Some(folder_name(folder, l10n)),
        Scope::Group(name, _) => Some(name.clone()),
    }
}
