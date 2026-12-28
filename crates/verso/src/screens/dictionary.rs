//! Looking up a word: an overlay over the unchanged cached book page. A gray
//! block stands on a bottom bar of its own (Dictionary, Wikipedia, Translate,
//! Close), with a white field to read in and, on the side of the hand, tiles
//! for the selection. Where it would hide the word, the page is drawn higher.
//!
//! This file holds the state (`Lookup`, `new`, the `with_*` builders and
//! accessors); `content.rs` what the Dictionary tab shows and the state's
//! types, `placing.rs` the layout, `lines.rs` the lines of the page it keeps
//! to, `foot.rs` the buttons and arrows under the text, `choices.rs` the list
//! they open, `lookups.rs` asking, the chain of words and choosing, `input.rs`
//! touches and keys, and `draw.rs` drawing. `tabs.rs` holds the online tabs
//! (`wikipedia.rs` and `translate.rs`), `size_row.rs` the text size for
//! Settings, `passage_bar.rs` the bar beside a passage and `style_picker.rs`
//! the highlight style picker that holding Highlight opens.
mod choices;
mod content;
mod draw;
mod foot;
mod input;
mod lines;
mod lookups;
mod passage_bar;
mod placing;
mod size_row;
mod style_picker;
mod tabs;
mod translate;
mod wikipedia;

pub use content::LookupEvent;
pub(crate) use content::styled_blocks;
pub use lines::PageLines;
pub use passage_bar::{SelectionAction, SelectionActions};
pub use size_row::{SizeRow, TextSize};
pub use style_picker::style_icon;
pub use tabs::{Languages, Tab, Tabs};

use crate::{
    dictionary::{
        Block, BlockKind, ContextWindow, Dictionary, Notice, Source, Style,
        languages::{Script, word_script},
        sets::Set,
        worker::{Match, State, Worker},
    },
    geom::{Point, Rect},
    gfx::{
        HAlign, Icon, SpanStyle, StyledBlock, StyledPagination, StyledParagraph, StyledSpan, StyledWordHit,
        TextRenderer, TextStyle, Weight,
    },
    i18n::L10n,
    online::{Error, QUERY_LIMIT, translate::Provider, wikipedia::Edition},
    platform::{RefreshMode, TextInput},
    screens::{EventCx, dictionaries::set_display_name, format},
    store::Store,
    ui::{
        gesture::Gesture,
        theme::{INK, INK_FILL, INK_OFF, INK_SOFT, INK2, LINE, PAPER, Theme},
        widget::{DrawCx, Press, PressEvent},
        widgets::{
            BottomBar, Keyboard, List, ListEvent, NavButton, Pager, Row, SearchField, SearchFieldEvent, Tile,
            side_panel::{From, Side, SidePanel},
        },
    },
};
use choices::{Choice, Choices, Chosen};
use content::{Choosing, Snapshot, Visit, WordPress, one_line};
use foot::{Act, Chip, Foot, FootEvent, Turns};
use std::rc::Rc;
use style_picker::{Picked, StylePicker};
use tabs::{Replies, too_long};
use verso_update::check::Module;
use wikipedia::Wikipedia;

/// Places of the tiles beside the field, from the top; Search is between Note
/// and Select more. Deeper in a chain the first goes back one word.
const HIGHLIGHT: usize = 0;
const NOTE: usize = 1;
const EXTEND: usize = 3;

pub struct Lookup {
    screen: Rect,
    l10n: L10n,
    /// The hand's side: the tiles are there, and Close.
    hand: Side,
    /// The selection's lines on the book page, which the block keeps clear.
    word: Vec<Rect>,
    lines: PageLines,
    /// Pulled up to its full height, as the last lookup was left.
    tall: bool,
    /// The same for Wikipedia, which opens tall by itself: only while the
    /// lookup is open.
    wikipedia_tall: Option<bool>,
    /// A message too long for the low block got the usual one.
    grew: bool,
    /// The gray block down to the bar, and the white field in it.
    block: Rect,
    field_rect: Rect,
    bar: BottomBar,
    /// A touch on the short line at the top: where it began.
    pull: Option<Point>,
    /// The touch started outside the block and its bar.
    outside: bool,
    worker: Rc<Worker>,
    request: u64,
    selection: crate::dictionary::sets::Selection,
    active_set: String,
    /// Whether `active_set` came from a worker reply rather than the placeholder.
    set_known: bool,
    /// The last submitted query. The field may have been edited since.
    query: String,
    /// The units around `query` when it is a long-pressed word, or one tapped
    /// in a definition, for a longer dictionary match (`shown_query`).
    context: Option<ContextWindow>,
    pending: bool,
    complete: bool,
    /// The dictionaries were asked for `query`: only once their tab shows.
    asked: bool,
    preparing: Option<String>,
    matches: Vec<Match>,
    sets: Vec<Set>,
    revision: u64,
    tabs: Tabs,
    /// The page each tab showed when it was last left.
    tab_pages: [usize; 3],
    /// The list a button at the foot opened.
    choices: Option<(Choosing, Choices)>,
    /// What the body lists instead of text, paged by `pager`: Wikipedia's
    /// matches, or the languages to translate into while none is chosen.
    list: Option<List>,
    /// Earlier lookups of a chain, newest last. Depth 0 (empty) is the
    /// word from the book.
    history: Vec<Visit>,
    /// The page to show once the content is laid out, after Back or another
    /// tab.
    restore_page: Option<usize>,
    /// Text to show instead (a `StyledPagination::page_start`), when the same
    /// content is laid out at another size.
    restore_at: Option<(usize, usize)>,
    /// The worker's session (which `open` reads) is this lookup's query.
    /// Not after Back restored a cached reply: switching dictionaries then
    /// asks again.
    session_live: bool,
    word_press: Option<WordPress>,
    /// The words looked up and the pencil, which open the keyboard.
    heading: Rect,
    heading_press: Press,
    /// How the word is said, at the right of the heading while there is room.
    said: Option<String>,
    foot: Foot,
    /// How high the foot is without the arrows, and with them, once laid out.
    foot_heights: [Option<i32>; 2],
    /// The Russian word-forms pack, when a hint may offer it.
    forms_offer: Option<Module>,
    /// A dictionary for the book's language is installed, as far as known.
    has_language: bool,
    typed: SearchField,
    keyboard: Keyboard,
    /// Highlight, Note, Search, Select more, and the way back in the first
    /// one's place.
    tools: [Tile; 4],
    back: Tile,
    /// Over the foot after a long-press on Highlight.
    style_picker: Option<StylePicker>,
    /// The size of definitions, articles and translations.
    text_size: TextSize,
    returning: bool,
    catalog: Vec<Dictionary>,
    sources: Vec<Source>,
    /// Search diagnostics, shown as an incomplete notice only on a miss.
    warnings: Vec<crate::dictionary::worker::Warning>,
    selected: Option<String>,
    state: State,
    /// A reply consumed during drawing still needs its save failure shown by
    /// the next event pass, which can create an app toast.
    pending_save_error: Option<crate::dictionary::worker::PrefsError>,
    /// No frame has been drawn for the current request yet; only that draw
    /// waits briefly for its reply.
    first_frame: bool,
    pages: Option<StyledPagination>,
    /// When the current pagination started and the layout time spent on it,
    /// for the completion debug log.
    layout_timing: (std::time::Instant, std::time::Duration),
    layout_error: Option<String>,
    pager: Pager,
    /// The content needs more than one page.
    paged: bool,
    /// The text's area while one page is enough, and beside the arrows.
    body_full: Rect,
    body_paged: Rect,
    body: Rect,
}

/// Where a lookup shows: the screen, and what is on the page behind it.
pub struct Place {
    pub screen: Rect,
    pub hand: Side,
    /// The selection's lines on the page. Empty when they aren't known.
    pub word: Vec<Rect>,
    pub lines: PageLines,
}

impl Lookup {
    /// Opens on, and asks for, the tab `tabs` names and no other. A word is
    /// looked up in `context`, the units around it, so each dictionary can
    /// match a longer span. A context whose selected unit isn't the query (a
    /// selection already fitted to a match, looked up again) is dropped, as
    /// the dictionaries would.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        query: &str,
        context: Option<ContextWindow>,
        worker: Rc<Worker>,
        t: &Theme,
        place: Place,
        selection: crate::dictionary::sets::Selection,
        tabs: Tabs,
        l10n: L10n,
    ) -> Self {
        let context = context.filter(|c| c.selected() == Some(query));
        let asked = tabs.current() == Tab::Dictionary;
        let request =
            if asked { worker.lookup_context(query.into(), false, selection.clone(), context.clone()) } else { 0 };
        let revision = worker.revision();
        let tile = |icon, key| Tile::new(icon, l10n.t(key));
        let Place { screen, hand, word, lines } = place;
        let mut lookup = Self {
            screen,
            l10n,
            hand,
            word,
            lines,
            tall: false,
            wikipedia_tall: None,
            grew: false,
            block: Rect::default(),
            field_rect: Rect::default(),
            bar: BottomBar::new(Vec::new(), None),
            pull: None,
            outside: false,
            worker,
            request,
            selection,
            active_set: crate::dictionary::sets::DEFAULT.into(),
            set_known: false,
            query: query.into(),
            context,
            pending: true,
            complete: false,
            asked,
            preparing: None,
            matches: vec![],
            sets: vec![],
            revision,
            tabs,
            tab_pages: [0; 3],
            choices: None,
            list: None,
            history: Vec::new(),
            restore_page: None,
            restore_at: None,
            session_live: true,
            word_press: None,
            heading: Rect::default(),
            heading_press: Press::default(),
            said: None,
            foot: Foot::default(),
            foot_heights: [None; 2],
            forms_offer: None,
            has_language: false,
            typed: SearchField::new("").with_limit(QUERY_LIMIT).closing(),
            keyboard: Keyboard::default(),
            tools: [
                tile(Icon::Highlighter, "lookup-action-highlight"),
                tile(Icon::Note, "lookup-action-note"),
                tile(Icon::Search, "lookup-action-search"),
                tile(Icon::Extend, "lookup-action-select-more"),
            ],
            back: Tile::new(Icon::ArrowLeft, ""),
            style_picker: None,
            text_size: TextSize { fixed: None, automatic: 9 },
            returning: false,
            catalog: Vec::new(),
            sources: Vec::new(),
            warnings: Vec::new(),
            selected: None,
            state: State::NoResult,
            pending_save_error: None,
            first_frame: true,
            pages: None,
            layout_timing: (std::time::Instant::now(), std::time::Duration::ZERO),
            layout_error: None,
            pager: Pager::new(1),
            paged: false,
            body_full: Rect::default(),
            body_paged: Rect::default(),
            body: Rect::default(),
        };
        lookup.keyboard.set_submit(l10n.t("lookup-submit"));
        lookup.bar = BottomBar::new(lookup.bar_buttons(), None);
        lookup.tabs.ask(&lookup.query);
        lookup.place(t);
        lookup
    }
    /// The match the Dictionary tab shows.
    fn shown_match(&self) -> Option<&Match> {
        self.matches.iter().find(|m| Some(&m.dictionary) == self.selected.as_ref())
    }
    /// What the lookup is about, asked of the online tabs, Search and
    /// Highlight: the query, or the longer or shorter span of its context the
    /// shown dictionary matched.
    pub(crate) fn shown_query(&self) -> &str {
        self.shown_match().map_or(&self.query, |m| &m.query)
    }
    /// The context units the book's selection should cover for the shown
    /// match: `None` when it should stay as it is (no context, deeper in a
    /// chain, or no match known yet). Without a match it is the word alone.
    pub fn book_units(&self) -> Option<std::ops::Range<usize>> {
        let context = self.context.as_ref().filter(|_| self.history.is_empty())?;
        if !self.complete && self.shown_match().is_none() {
            return None;
        }
        Some(self.shown_match().and_then(|m| m.units.clone()).unwrap_or(context.anchor..context.anchor + 1))
    }
    /// Opens at its full height, as the last one was left.
    pub fn pulled_up(mut self, tall: bool, t: &Theme) -> Self {
        self.tall = tall;
        self.place(t);
        self
    }
    /// Opens with its text at `size`.
    pub fn with_text_size(mut self, size: TextSize) -> Self {
        self.text_size = size;
        self
    }
    /// Types in the languages that are on, not English alone.
    pub fn with_keyboard(mut self, store: &Store, t: &Theme) -> Self {
        let visible = self.keyboard.visible;
        self.keyboard = Keyboard::new(store);
        self.keyboard.set_submit(self.l10n.t("lookup-submit"));
        self.keyboard.visible = visible;
        self.place(t);
        self
    }
    /// Offers `module`, the Russian word-forms pack, under Russian misses.
    pub fn with_forms_offer(mut self, module: Option<Module>) -> Self {
        self.forms_offer = module;
        self
    }
    /// Whether a dictionary for the book's language is there. Get
    /// dictionaries is offered under a miss when it isn't.
    pub fn with_language(mut self, installed: bool) -> Self {
        self.set_language(installed);
        self
    }
    pub fn set_language(&mut self, installed: bool) {
        self.has_language = installed;
    }
    /// The other hand holds the device now; true when that changed.
    pub fn follow_hand(&mut self, hand: Side, t: &Theme) -> bool {
        if self.hand == hand {
            return false;
        }
        self.hand = hand;
        self.bar = BottomBar::new(self.bar_buttons(), None);
        self.place(t);
        true
    }
    /// The selection is where `word` is now: a match took in more or less.
    pub fn set_word(&mut self, word: Vec<Rect>) {
        self.word = word;
    }
    /// Whether the book selection's handles can be dragged beside the block:
    /// only for the book's own word, not while choosing or typing.
    pub fn allows_handles(&self) -> bool {
        self.choices.is_none() && !self.keyboard.visible && self.history.is_empty()
    }
    /// Shows the style picker over the foot, `mark` selected; `color`
    /// screens also pick a colour.
    pub fn pick_style(&mut self, t: &Theme, mark: crate::annotations::Mark, color: bool) {
        self.style_picker = Some(StylePicker::new(mark, color));
        self.place(t);
    }
    fn landscape(&self) -> bool {
        self.screen.w > self.screen.h
    }
    fn on_dictionary(&self) -> bool {
        self.tabs.current() == Tab::Dictionary
    }
    fn on_wikipedia(&self) -> bool {
        self.tabs.current() == Tab::Wikipedia
    }
}

#[cfg(test)]
mod test_support;
#[cfg(test)]
pub(super) use test_support::{fills, fit_samples, forms_pack};

#[cfg(test)]
mod tests;
