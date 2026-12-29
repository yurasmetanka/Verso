//! Settings pages as data. A page is sections of rows, built from the stored
//! settings and the page's own state after every save and every call into
//! the page, so a change made elsewhere (the Top Drawer, a failed save)
//! shows without syncing code.
//! The same rows are drawn in two ways: as the rows of a page (`rows.rs`) and
//! as the tiles of a panel (`panel.rs`). Each keeps its widgets by `RowId` and
//! hands touches back as row events.
use std::any::Any;
use std::borrow::Cow;
use std::path::PathBuf;
use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::{Icon, TextRenderer, Tint};
use crate::i18n::L10n;
use crate::screens::{Action, EventCx};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::Step;

use super::finder::Finder;
use super::overlay::{Answer, Overlay};
use super::typing::Typing;
use super::{PageId, SettingsScreen};

/// A row's stable name on its page: its widget is kept by it, and its
/// touches come back with it.
pub(super) type RowId = &'static str;

/// The id of a row for one thing of a list (a dictionary, a folder): `kind`
/// and the thing's own key. Kept for as long as the app runs, once for each
/// thing.
pub(super) fn row_for(kind: &str, key: &str) -> RowId {
    thread_local!(static IDS: std::cell::RefCell<std::collections::HashSet<&'static str>> = Default::default());
    let id = format!("{kind}:{key}");
    IDS.with_borrow_mut(|ids| match ids.get(id.as_str()) {
        Some(id) => id,
        None => {
            let id: &'static str = Box::leak(id.into_boxed_str());
            ids.insert(id);
            id
        }
    })
}

/// The key of a `row_for` id of that `kind`.
pub(super) fn row_key(id: RowId, kind: &str) -> Option<&'static str> {
    id.strip_prefix(kind)?.strip_prefix(':')
}

/// Rows that stay together: on a wide screen those under a heading are in one
/// column, if it has room for them (`rows::Columns`).
pub(super) struct Section {
    /// A section label above the rows.
    pub(super) label: Option<Cow<'static, str>>,
    pub(super) rows: Vec<Row>,
}

impl Section {
    pub(super) fn new(rows: Vec<Row>) -> Self {
        Self { label: None, rows }
    }

    pub(super) fn labelled(label: impl Into<Cow<'static, str>>, rows: Vec<Row>) -> Self {
        Self { label: Some(label.into()), rows }
    }
}

pub(super) struct Row {
    pub(super) id: RowId,
    pub(super) label: String,
    pub(super) kind: Kind,
    /// A gray note below the row.
    pub(super) note: Option<String>,
    /// The note's other texts (for a choice, the notes of its other options):
    /// the note keeps room for the tallest, so changing the row doesn't move
    /// the rows below it.
    pub(super) variants: Vec<String>,
    /// In a panel, gray lines close under the note: what matters less.
    pub(super) small_print: Option<String>,
    pub(super) enabled: bool,
    /// Its name in search results where the label alone says too little
    /// ("Sleep screen shows" for Show).
    pub(super) search: Option<Cow<'static, str>>,
    /// Words search finds the row by that its name doesn't use.
    pub(super) keywords: Vec<String>,
    /// The settings page a link opens: search lists that page in its place
    /// and indexes its rows too.
    pub(super) opens: Option<PageId>,
    /// A switch that only does something while its page shows: search opens the
    /// page.
    pub(super) here: bool,
    /// How a panel or one of the five pages shows it.
    pub(super) look: Look,
}

/// What the row's kind doesn't say about its looks in a panel, or on one of
/// the five pages.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Look {
    /// A choice's tiles beside each other, before the next line of them; 0
    /// for all of them in one line.
    pub(super) columns: usize,
    /// A choice's last tile, alone in its line, fills it.
    pub(super) fills: bool,
    /// The width of a choice's first tile; 0 for the same as the others.
    pub(super) first_mm: f32,
    /// A switch in half a line, beside the next one like it.
    pub(super) half: bool,
    /// Its picture, beside its name.
    pub(super) icon: Option<Icon>,
    /// Something waits behind it.
    pub(super) dot: bool,
    /// Switching: its tile takes no touches.
    pub(super) waiting: bool,
    /// On a page, it can be dragged to another place among the rows like it
    /// (`RowEvent::Move`).
    pub(super) grip: bool,
    /// On a page, a tap on a switch's name is `RowEvent::Tap`, and only one
    /// on the switch itself switches it.
    pub(super) split: bool,
    /// On a page, its name starts where those of the rows with a grip do.
    pub(super) indent: bool,
    /// What a page shows after a link's value.
    pub(super) end: End,
    /// On a page it is gray, though it opens: what it sets isn't used now.
    pub(super) dim: bool,
    /// On a page it takes no touches, and isn't gray for that.
    pub(super) still: bool,
    /// On a page it has no line above it: it goes on from what is there.
    pub(super) joined: bool,
    /// On a page, one of the low lines that only say something: a name and
    /// its value, close under each other.
    pub(super) fact: bool,
    /// On a page, a row with a second line is lower than others: one of a
    /// long list of like things.
    pub(super) low: bool,
    /// In a panel, a little more room under the text before what follows.
    pub(super) airy: bool,
    /// A link's tile in a panel is black: what it opens is in use.
    pub(super) on: bool,
    /// How high a panel makes a custom row; 0 leaves it out. The page draws it
    /// (`Page::draw_custom`), and it takes no touches.
    pub(super) high_mm: f32,
}

/// The right end of a row that opens something.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum End {
    /// An arrow: another page or a panel opens.
    #[default]
    Arrow,
    Nothing,
    Icon(Icon),
    /// The value is a gray button with that word.
    Button,
    /// The value over a line that is black as far as this many percent.
    Progress(u8),
}

/// One of a choice's options: its name, which search results show, and
/// what its segment shows.
pub(super) struct Opt {
    pub(super) name: Cow<'static, str>,
    pub(super) face: Face,
    /// A panel's line under it.
    pub(super) note: Option<Cow<'static, str>>,
    /// Chosen, in a choice of more than one at a time.
    pub(super) on: bool,
}

/// What a choice's segment or tile shows.
#[derive(Clone, PartialEq)]
pub(super) enum Face {
    /// The option's name.
    Text,
    /// A highlight colour's sample, for options a colour says best.
    Swatch(Tint),
    /// Its name under a picture.
    Icon(Icon),
    /// Its name under a small page with the areas that turn it: back in half
    /// of it, or at its side; `right` is the hand.
    Taps { half: bool, right: bool },
    /// Its name in the font of that name.
    Font(Option<PathBuf>),
    /// Its name over what it says now, or alone while that isn't known.
    Value(Option<String>),
}

pub(super) enum Kind {
    /// One of `options` in a row of segments, below its label. None is
    /// selected when the settings match none (a custom mix).
    Choice { options: Vec<Opt>, selected: Option<usize> },
    /// A label beside an on/off switch.
    Switch { on: bool },
    /// A value between − and +, which repeat while held. A tap on a value
    /// that `types` asks for another in words.
    Stepper { value: String, less: bool, more: bool, types: bool },
    /// A button of a panel (`Row::button`).
    Button,
    /// A row that opens something (a page, a screen, a dialog): the label,
    /// a gray value on the right, an optional second line, and a chevron.
    Link { value: Option<String>, sub: Option<String> },
    /// Only a gray note (`Row::note`), close under the row above it.
    Note,
    /// Measured, drawn and touched by the page (`Page::custom_height` …).
    Custom,
}

impl Row {
    fn new(id: RowId, label: impl Into<String>, kind: Kind) -> Self {
        Self {
            id,
            label: label.into(),
            kind,
            note: None,
            variants: Vec::new(),
            small_print: None,
            enabled: true,
            search: None,
            keywords: Vec::new(),
            opens: None,
            here: false,
            look: Look::default(),
        }
    }

    pub(super) fn choice(
        id: RowId,
        label: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<Cow<'static, str>>>,
        selected: Option<usize>,
    ) -> Self {
        let options = options.into_iter();
        let options = options.map(|name| Opt { name: name.into(), face: Face::Text, note: None, on: false }).collect();
        Self::new(id, label, Kind::Choice { options, selected })
    }

    pub(super) fn switch(id: RowId, label: impl Into<String>, on: bool) -> Self {
        Self::new(id, label, Kind::Switch { on })
    }

    pub(super) fn stepper(id: RowId, label: impl Into<String>, value: impl Into<String>, ends: (bool, bool)) -> Self {
        let (less, more) = ends;
        Self::new(id, label, Kind::Stepper { value: value.into(), less, more, types: false })
    }

    /// A button of a panel. On a page everything is a row (`add`, `action`).
    pub(super) fn button(id: RowId, label: impl Into<String>) -> Self {
        Self::new(id, label, Kind::Button)
    }

    /// The row that adds something to the list it is in. A list is in this
    /// order: what adds to it, what is in it, what deletes.
    pub(super) fn add(id: RowId, label: impl Into<String>) -> Self {
        Self::link(id, label).end(End::Icon(Icon::ZoomIn))
    }

    /// A row that does something at once and opens nothing.
    pub(super) fn action(id: RowId, label: impl Into<String>) -> Self {
        Self::link(id, label).end(End::Nothing)
    }

    pub(super) fn link(id: RowId, label: impl Into<String>) -> Self {
        Self::new(id, label, Kind::Link { value: None, sub: None })
    }

    /// A gray note on its own, for what a section says as a whole.
    pub(super) fn text(id: RowId, note: impl Into<String>) -> Self {
        Self::new(id, "", Kind::Note).note(note)
    }

    pub(super) fn custom(id: RowId, label: impl Into<String>) -> Self {
        Self::new(id, label, Kind::Custom)
    }

    pub(super) fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub(super) fn variants(mut self, notes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.variants = notes.into_iter().map(Into::into).collect();
        self
    }

    pub(super) fn small_print(mut self, text: impl Into<String>) -> Self {
        self.small_print = Some(text.into());
        self
    }

    pub(super) fn here(mut self) -> Self {
        self.here = true;
        self
    }

    pub(super) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Its name in search results, for a label that says too little alone;
    /// "" when its panel's name already finds it.
    pub(super) fn search(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.search = Some(name.into());
        self
    }

    pub(super) fn keywords(mut self, words: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = words.into_iter().map(Into::into).collect();
        self
    }

    /// A link to settings page `id`.
    pub(super) fn opens(mut self, id: PageId) -> Self {
        self.opens = Some(id);
        self
    }

    /// The name search finds it by; None for a row without one (a note, a
    /// picture, a fact).
    pub(super) fn search_name(&self) -> Option<&str> {
        match (&self.search, &self.kind) {
            (_, Kind::Note) => None,
            _ if self.look.fact => None,
            (Some(name), _) => Some(name.as_ref()).filter(|n| !n.is_empty()),
            (None, _) => Some(self.label.as_str()).filter(|l| !l.is_empty()),
        }
    }

    /// Its value as search results show it: the chosen option, On or Off,
    /// or a link's value. None while disabled, when it isn't known yet
    /// (Wi-Fi); a choice still says what it is set to.
    pub(super) fn current(&self, l10n: L10n) -> Option<String> {
        if !self.enabled && !matches!(self.kind, Kind::Choice { .. }) {
            return None;
        }
        match &self.kind {
            Kind::Choice { options, selected, .. } => selected.map(|i| options[i].name.clone().into_owned()),
            Kind::Switch { on } => Some(l10n.t(if *on { "switch-on" } else { "switch-off" }).into_owned()),
            // What its button does, not what it is set to.
            Kind::Link { .. } if self.look.end == End::Button => None,
            Kind::Link { value, .. } => value.clone(),
            Kind::Stepper { value, .. } => Some(value.clone()),
            _ => None,
        }
    }

    /// A link's value on the right.
    pub(super) fn value(mut self, text: impl Into<String>) -> Self {
        if let Kind::Link { value, .. } = &mut self.kind {
            *value = Some(text.into());
        }
        self
    }

    /// A choice's options shown as colour samples, in order; search still
    /// knows them by name.
    pub(super) fn swatches(self, tints: impl IntoIterator<Item = Tint>) -> Self {
        self.faces(tints.into_iter().map(Face::Swatch))
    }

    /// What a choice's options show, in order.
    pub(super) fn faces(mut self, faces: impl IntoIterator<Item = Face>) -> Self {
        if let Kind::Choice { options, .. } = &mut self.kind {
            for (option, face) in options.iter_mut().zip(faces) {
                option.face = face;
            }
        }
        self
    }

    /// Which of a choice's options are chosen, in order, where that can be more
    /// than one.
    pub(super) fn chosen_options(mut self, on: impl IntoIterator<Item = bool>) -> Self {
        if let Kind::Choice { options, .. } = &mut self.kind {
            for (option, on) in options.iter_mut().zip(on) {
                option.on = on;
            }
        }
        self
    }

    /// The lines under a choice's options in a panel, in order.
    pub(super) fn option_notes(mut self, notes: impl IntoIterator<Item = Cow<'static, str>>) -> Self {
        if let Kind::Choice { options, .. } = &mut self.kind {
            for (option, note) in options.iter_mut().zip(notes) {
                option.note = Some(note);
            }
        }
        self
    }

    /// A stepper's value can be typed.
    pub(super) fn typed(mut self) -> Self {
        if let Kind::Stepper { types, .. } = &mut self.kind {
            *types = true;
        }
        self
    }

    pub(super) fn columns(mut self, columns: usize) -> Self {
        self.look.columns = columns;
        self
    }

    pub(super) fn last_fills(mut self) -> Self {
        self.look.fills = true;
        self
    }

    pub(super) fn first_wide(mut self, mm: f32) -> Self {
        self.look.first_mm = mm;
        self
    }

    pub(super) fn half(mut self) -> Self {
        self.look.half = true;
        self
    }

    pub(super) fn high(mut self, mm: f32) -> Self {
        self.look.high_mm = mm;
        self
    }

    pub(super) fn icon(mut self, icon: Icon) -> Self {
        self.look.icon = Some(icon);
        self
    }

    pub(super) fn dot(mut self, on: bool) -> Self {
        self.look.dot = on;
        self
    }

    pub(super) fn waiting(mut self, on: bool) -> Self {
        self.look.waiting = on;
        self
    }

    /// A switch whose name opens something, and which can be dragged to
    /// another place.
    pub(super) fn in_order(mut self) -> Self {
        (self.look.grip, self.look.split) = (true, true);
        self
    }

    pub(super) fn split(mut self) -> Self {
        self.look.split = true;
        self
    }

    /// In line with the rows that have a grip, without one.
    pub(super) fn indented(mut self) -> Self {
        self.look.indent = true;
        self
    }

    pub(super) fn end(mut self, end: End) -> Self {
        self.look.end = end;
        self
    }

    pub(super) fn dim(mut self, on: bool) -> Self {
        self.look.dim = on;
        self
    }

    pub(super) fn still(mut self) -> Self {
        self.look.still = true;
        self
    }

    pub(super) fn airy(mut self) -> Self {
        self.look.airy = true;
        self
    }

    pub(super) fn low(mut self) -> Self {
        self.look.low = true;
        self
    }

    /// Without a line above it.
    pub(super) fn joined(mut self) -> Self {
        self.look.joined = true;
        self
    }

    /// A low line that only says what something is.
    pub(super) fn fact(id: RowId, label: impl Into<String>, value: impl Into<String>) -> Self {
        let mut row = Self::link(id, label).value(value).still().end(End::Nothing);
        row.look.fact = true;
        row
    }

    /// A link whose tile in a panel is black while `on`.
    pub(super) fn chosen(mut self, on: bool) -> Self {
        self.look.on = on;
        self
    }

    /// The line under its name on one of the five pages.
    pub(super) fn line(&self) -> Option<&str> {
        match &self.kind {
            Kind::Link { sub: Some(sub), .. } => Some(sub),
            _ => self.note.as_deref(),
        }
    }

    /// A link's second line.
    pub(super) fn sub(mut self, text: impl Into<String>) -> Self {
        if let Kind::Link { sub, .. } = &mut self.kind {
            *sub = Some(text.into());
        }
        self
    }
}

/// What a touch did to a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowEvent {
    /// A choice's option.
    Choose(usize),
    /// A switch's new value.
    Switch(bool),
    /// A button or a link, or a stepper's value.
    Tap,
    /// A stepper's − or +, again while it is held.
    Step(Step),
    /// The finger left the stepper: save what it was stepped to.
    Release,
    /// The row was dragged to this place among the rows with a grip.
    Move(usize),
}

/// What a page asks of the frame it is in, after a call into it.
pub(super) enum Next {
    /// Another page, one step deeper: Back returns to this one.
    Page(Box<dyn Page>),
    /// A panel over the page.
    Panel(Box<dyn Page>),
    /// This page, on the part with this row: back to it where it is the
    /// one before, else one step deeper.
    To(SettingsScreen, Option<RowId>),
    /// The part of the list with this row, which a panel moved.
    Show(RowId),
    /// The page, or the panel, is done.
    Back,
    /// It has finished what it was left for (`Page::holds`).
    Leave,
}

/// How a page that shows no rows fills the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fill {
    /// Below the title.
    BelowTitle,
    /// Everything between the bars.
    All,
}

/// A settings page: what it shows and what its rows do. A page owns its
/// state and builds its rows without side effects, from the `Store` and
/// that state only. Rows are built again after a settings save or a call
/// into the page, so state that changes another way (a worker's) must
/// reach the page through `on_background`. The hooks with defaults are for
/// the few pages that need them.
pub(super) trait Page: Any {
    fn id(&self) -> PageId;

    /// The screen's log name; defaults to `self.id().log_name()`.
    fn screen_name(&self) -> &'static str {
        self.id().log_name()
    }

    /// The settings screen remembered across a screen turn; defaults to
    /// `SettingsScreen::Page(self.id())`.
    fn relayout_screen(&self) -> SettingsScreen {
        SettingsScreen::Page(self.id())
    }

    /// The page Back goes to where it was opened by itself; None on a tab.
    fn up(&self) -> Option<SettingsScreen> {
        self.id().parent().map(SettingsScreen::Page)
    }

    /// The title of its page in the frame.
    fn heading(&self, l10n: L10n) -> Cow<'static, str> {
        self.id().heading(l10n)
    }

    /// Its title where the screen is too narrow for `heading` beside the
    /// buttons.
    fn short_heading(&self, _l10n: L10n) -> Option<Cow<'static, str>> {
        None
    }

    fn sections(&self) -> Vec<Section>;

    /// The panel `at` over this page, which can share what the page knows.
    fn panel_at(&mut self, _at: &SettingsScreen) -> Option<Box<dyn Page>> {
        None
    }

    /// What it asks for since the last call: another page, or to be left.
    fn next(&mut self) -> Option<Next> {
        None
    }

    /// The reader leaves the page (Back, a tab). True holds it: the page asks
    /// something first or has work to end, and goes with `Next::Leave`.
    fn holds(&mut self, _cx: &mut EventCx) -> bool {
        false
    }

    /// It fills the frame itself, with the hooks below in place of rows.
    fn fill(&self) -> Option<Fill> {
        None
    }

    /// The button at the end of its title, in place of 🔍 on the five pages.
    fn page_button(&self) -> Option<Icon> {
        None
    }

    fn on_page_button(&mut self, _cx: &mut EventCx) {}

    /// The field being typed in above the keyboard, with the page's rows
    /// still over it. A panel makes room for it, and is back after it.
    fn typing(&self) -> Option<&Typing> {
        self.over().and_then(Overlay::typing)
    }

    fn typing_mut(&mut self) -> Option<&mut Typing> {
        self.over_mut().and_then(Overlay::typing_mut)
    }

    /// What was typed is to be saved. The field stays until the page puts it
    /// away: a value that can't be saved is typed on.
    fn on_typed(&mut self, cx: &mut EventCx) {
        if let Some(typed) = self.typing().map(|typing| typing.value().to_owned()) {
            self.answer(Answer::Typed(typed), cx);
        }
    }

    /// The reader tapped beside the field: it goes, and nothing is saved.
    fn stop_typing(&mut self) {
        if let Some(over) = self.over_mut() {
            over.close();
        }
    }

    /// The field that finds something among its rows, while it is open: the
    /// frame shows it, and types in it.
    fn finder(&self) -> Option<&Finder> {
        None
    }

    fn finder_mut(&mut self) -> Option<&mut Finder> {
        None
    }

    /// Its finder has something new to find.
    fn on_find(&mut self) {}

    /// The finder closes: all rows are there again.
    fn stop_finding(&mut self) {}

    /// How much the finder found, for its field; and what stands in place of
    /// the rows when that is nothing.
    fn found(&self, _l10n: L10n) -> (String, Option<Cow<'static, str>>) {
        (String::new(), None)
    }

    /// Which part of what fills the frame shows, and of how many: the title's
    /// page buttons turn them.
    fn parts(&self) -> (usize, usize) {
        (0, 1)
    }

    fn show_part(&mut self, _part: usize, _cx: &mut EventCx) {}

    /// `area` is what it fills; `screen` for what covers the bar too.
    fn place_fill(&mut self, _screen: Rect, _area: Rect, _t: &Theme) {}

    /// Before its parts are counted and it is drawn.
    fn lay_out_fill(&mut self, _text: &mut TextRenderer) {}

    fn draw_fill(&mut self, _cx: &mut DrawCx) {}

    /// Something of it (a keyboard) is over the bottom bar.
    fn covers_bar(&self) -> bool {
        false
    }

    fn fill_gesture(&mut self, _g: &Gesture, _cx: &mut EventCx) -> Action {
        Action::None
    }

    fn fill_key(&mut self, _key: crate::platform::KeyAction, _cx: &mut EventCx) {}

    /// What doesn't fit, one line per broken rule.
    #[cfg(test)]
    fn fill_fit_errors(&self, _text: &mut TextRenderer, _t: &Theme) -> Vec<String> {
        Vec::new()
    }

    /// The name on top of its panel; None where the tiles say enough.
    fn panel_title(&self, l10n: L10n) -> Option<Cow<'static, str>> {
        Some(self.id().title(l10n))
    }

    /// How wide its panel is, one of the widths in `panel`.
    fn panel_mm(&self) -> f32 {
        super::panel::NARROW_MM
    }

    /// A row was changed or tapped. Save through `settings::save`; the next
    /// draw shows what was stored.
    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action;

    /// A custom row's height at width `w`.
    fn custom_height(&self, _id: RowId, _w: i32, _t: &Theme, _text: &mut TextRenderer) -> i32 {
        0
    }

    fn draw_custom(&mut self, _id: RowId, _rect: Rect, _cx: &mut DrawCx) {}

    /// A touch on the page goes to each custom row where it was last drawn.
    fn custom_gesture(&mut self, _id: RowId, _rect: Rect, _g: &Gesture, _cx: &mut EventCx) -> Action {
        Action::None
    }

    /// What the custom rows draw pressed, as any value that changes with
    /// it: a touch that changes nothing on the page doesn't redraw it.
    fn custom_pressed(&self) -> u32 {
        0
    }

    /// What it asks or has something typed with. A page with
    /// a dialog of another kind has its own hooks below.
    fn over(&self) -> Option<&Overlay> {
        None
    }

    fn over_mut(&mut self) -> Option<&mut Overlay> {
        None
    }

    /// The overlay is a question, which takes the place of the panel it was
    /// asked from.
    fn asks(&self) -> bool {
        self.over().is_some_and(Overlay::asks)
    }

    /// The reader answered `over`.
    fn answer(&mut self, _answer: Answer, _cx: &mut EventCx) {}

    /// A dialog over the page, drawn last and touched first, while open.
    fn has_overlay(&self) -> bool {
        self.over().is_some_and(Overlay::asks)
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        if let Some(over) = self.over_mut() {
            over.draw(cx);
        }
    }

    fn overlay_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        if let Some(answer) = self.over_mut().and_then(|over| over.on_gesture(g)) {
            self.answer(answer, cx);
        }
        Action::None
    }

    /// A worker has news for the page.
    fn on_background(&mut self, _cx: &mut EventCx) {}

    /// The screen pushed over the page closed.
    fn on_return(&mut self, _cx: &mut EventCx) {}

    /// The page is being popped or dropped without a rebuild: leaving it.
    fn on_leave(&mut self) {}

    /// When `on_tick` wants to be called.
    fn deadline(&self) -> Option<Instant> {
        None
    }

    fn on_tick(&mut self, _cx: &mut EventCx) -> Action {
        Action::None
    }

    /// The device is going to sleep.
    fn on_sleep(&mut self) {}
    /// Flush any deferred save before leaving the page: `Some(cx)` on pop
    /// (toast on failure), `None` on quit (return the error).
    fn flush(&mut self, _cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        Ok(())
    }
    /// Called after this page's pixels reach the screen. A page that times
    /// something starts its window here, so its own draw and diff fall
    /// outside the measurement.
    fn after_present(&mut self) {}
    /// The device woke up.
    fn on_wake(&mut self, _now: Instant) {}
    /// An overlay (the Top Drawer, a prompt, a notice) is over this page,
    /// so it is no longer what the reader sees.
    fn set_covered(&mut self, _covered: bool) {}

    /// Slow work to do once the frame saying so is on screen.
    fn has_pending_work(&self) -> bool {
        false
    }

    fn run_pending_work(&mut self, _cx: &mut EventCx) -> Action {
        Action::None
    }

    /// Work in the background that scripted screenshots wait for.
    fn busy(&self) -> bool {
        false
    }

    /// As `Screen::tap_pending`.
    fn tap_pending(&self) -> bool {
        false
    }

    /// Whether turning the screen may rebuild the page now, besides an
    /// open overlay or pending work (which always hold it): something
    /// running that a rebuilt page would lose.
    fn can_auto_turn(&self) -> bool {
        true
    }

    /// Whether the Top Drawer may open over it: something running would go on
    /// under what the drawer opens, or be ended by a second page of its kind.
    fn allows_drawer(&self) -> bool {
        true
    }

    /// The app refused to exit: drop any exit the page asked for.
    fn exit_refused(&mut self) {}
}
