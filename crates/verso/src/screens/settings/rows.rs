//! The rows of a Settings page in the redesign: a name, sometimes a line
//! under it, and on the right a switch, or a value with an arrow for what
//! opens something. The five pages, those behind their rows and the search
//! results are all this list. Between the rows a page can have a gray button,
//! a note, and a part it draws itself (`Form`).
//!
//! A tap anywhere on a row counts, except where the row's name and its switch
//! do different things (`Look::split`). Rows with three lines before their
//! name (`Look::grip`) can be put in another order: held, or by those lines,
//! a row is dragged to its new place, which a black line shows; the rows move
//! when the finger lifts. Rows that don't fit go on the next page
//! (the frame's page buttons), never a heading without a row under it. On a
//! wide screen a page has two columns, and what is under a heading stays in one
//! of them (`Columns`). A long value is cut short. A name isn't: it gets
//! smaller, then a second line. Only in two columns it is cut too, at its size.

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, TextRenderer, Weight, WrappedLine};
use crate::platform::RefreshMode;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{BAR, INK, INK_FILL, INK_OFF, INK_SOFT, LINE, LineStyle, PAPER, TRACK, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::search_field::quiet_words;
use crate::ui::widgets::tile::choice_lines;

use super::PageId;
use super::model::{End, Kind, Row, RowId, Section};

/// A heading's row, and how far down its words start.
const HEADING_MM: f32 = 7.1;
const HEADING_TOP_MM: f32 = 2.85;
/// What a heading at the top of a page has less above it.
const HEADING_FIRST_MM: f32 = 1.7;
/// The one column of a list on a wide screen.
const LONE_COLUMN_MM: f32 = 96.52;
/// A low row with a second line (`Look::low`).
const LOW_MM: f32 = 11.18;
/// Between a name, its value and its switch.
const GAP_MM: f32 = 2.7;
/// Between a value and its arrow.
const VALUE_GAP_MM: f32 = 1.2;
/// The most a value takes, and the least it keeps beside a long name.
const VALUE_MOST_MM: f32 = 44.0;
const VALUE_LEAST_MM: f32 = 15.0;
/// How far the arrow reaches into the margin, so its tip is on the edge.
const ARROW_OUT_MM: f32 = 0.7;
/// Around a pressed row's words.
const PRESS_PAD_MM: f32 = 1.2;
/// A name's second line of explanation, below the name.
const SUB_TOP_MM: f32 = 0.2;

/// The three lines before a row's name, and the space after them.
const GRIP_GAP_MM: f32 = 2.03;
/// The black line where a dragged row would go.
const DROP_MM: f32 = 0.5;
/// A gray button: its height, beside its words, and above it.
const BUTTON_MM: f32 = 8.97;
const BUTTON_PAD_MM: f32 = 3.7;
const BUTTON_TOP_MM: f32 = 2.7;
const BUTTON_FIRST_MM: f32 = 1.35;
/// Above a note, below a row or a button.
const NOTE_TOP_MM: f32 = 1.7;
const NOTE_BUTTON_MM: f32 = 2.2;
/// Below a button or a note, before the line of the next row or heading.
const BEFORE_ROW_MM: f32 = 3.4;
/// Between a button and the words beside it.
const BESIDE_MM: f32 = 3.05;
/// The gray button at the end of a row, and beside its word.
pub(super) const END_BUTTON_MM: f32 = 7.1;
pub(super) const END_BUTTON_PAD_MM: f32 = 3.05;
/// How far something is: the line, and the space between it and the number.
const PROGRESS_W_MM: f32 = 16.1;
const PROGRESS_H_MM: f32 = 0.68;
const PROGRESS_GAP_MM: f32 = 0.85;
/// A line that only says something, above the first after a heading, and
/// below the last before something else.
const FACT_MM: f32 = 5.59;
const FACT_TOP_MM: f32 = 0.68;
const FACT_BELOW_MM: f32 = 2.03;

const SWITCH_W_MM: f32 = 9.5;
const SWITCH_H_MM: f32 = 5.1;
const SWITCH_RADIUS_MM: f32 = 1.7;
const KNOB_W_MM: f32 = 4.25;
const KNOB_RADIUS_MM: f32 = 1.2;
const KNOB_INSET_MM: f32 = 0.6;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Item {
    Heading(String),
    Row(RowItem),
}

impl Item {
    /// The same heading, or a row for the same setting or page, whatever it
    /// says now.
    fn is_same(&self, other: &Item) -> bool {
        match (self, other) {
            (Item::Heading(a), Item::Heading(b)) => a == b,
            (Item::Row(a), Item::Row(b)) => (a.page, a.id, a.opens) == (b.page, b.id, b.opens),
            _ => false,
        }
    }
}

/// What a row looks like.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Form {
    #[default]
    Row,
    /// A gray button with its name.
    Button,
    /// Its name as gray text.
    Note,
    /// A low line: a name, and its value at the right (`Look::fact`).
    Fact,
    /// The page draws it (`Page::draw_custom`).
    Custom,
}

/// A row as it shows, and whose it is.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct RowItem {
    pub(super) page: PageId,
    /// None for what stands for a whole page, in the search results.
    pub(super) id: Option<RowId>,
    pub(super) form: Form,
    pub(super) name: String,
    pub(super) sub: Option<String>,
    pub(super) value: Option<String>,
    /// The switch; None for a row that opens something.
    pub(super) switch: Option<bool>,
    /// It takes touches.
    pub(super) enabled: bool,
    pub(super) gray: bool,
    pub(super) dot: bool,
    /// It can be dragged to another place among the rows like it.
    pub(super) grip: bool,
    /// Its name and its switch do different things.
    pub(super) split: bool,
    /// Its name starts where those of the rows with a grip do.
    pub(super) indent: bool,
    /// Lower than others with a second line.
    pub(super) low: bool,
    /// It has no line above it.
    pub(super) joined: bool,
    pub(super) end: End,
    /// The settings page it opens.
    pub(super) opens: Option<PageId>,
}

impl RowItem {
    pub(super) fn new(page: PageId, row: &Row) -> Self {
        let (switch, value) = match &row.kind {
            Kind::Switch { on } => (Some(*on), None),
            Kind::Link { value, .. } => (None, value.clone()),
            _ => (None, None),
        };
        let form = match row.kind {
            Kind::Button => Form::Button,
            Kind::Note => Form::Note,
            Kind::Custom => Form::Custom,
            _ if row.look.fact => Form::Fact,
            _ => Form::Row,
        };
        let words = matches!(form, Form::Row | Form::Button);
        let still = row.look.still || matches!(form, Form::Note | Form::Custom);
        let name = if form == Form::Note { row.note.clone().unwrap_or_default() } else { row.label.clone() };
        Self {
            page,
            id: Some(row.id),
            form,
            name,
            sub: row.line().filter(|line| words && !line.is_empty()).map(str::to_owned),
            value,
            switch,
            enabled: row.enabled && !row.look.waiting && !still,
            gray: !row.enabled || row.look.waiting || row.look.dim,
            dot: row.look.dot,
            grip: row.look.grip,
            split: row.look.split,
            indent: row.look.indent,
            low: row.look.low,
            joined: row.look.joined,
            end: row.look.end,
            opens: row.opens,
        }
    }
}

/// `sections` of `page` as a list.
pub(super) fn items(page: PageId, sections: &[Section]) -> Vec<Item> {
    let rows = |s: &Section| s.rows.iter().map(|row| Item::Row(RowItem::new(page, row))).collect::<Vec<_>>();
    let heading = |s: &Section| s.label.as_ref().map(|label| Item::Heading(label.clone().into_owned()));
    sections.iter().flat_map(|s| heading(s).into_iter().chain(rows(s))).collect()
}

/// A row, by what doesn't change when the list is laid out again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopRow {
    page: PageId,
    id: Option<RowId>,
    opens: Option<PageId>,
}

impl TopRow {
    fn of(item: &Item) -> Option<Self> {
        let Item::Row(row) = item else { return None };
        Some(Self { page: row.page, id: row.id, opens: row.opens })
    }

    pub(super) fn is(&self, row: &RowItem) -> bool {
        (self.page, self.id, self.opens) == (row.page, row.id, row.opens)
    }
}

/// What a touch on the list comes to.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum ListEvent {
    /// The row was tapped, or its name where it is split from its switch.
    Tap(RowItem),
    /// Its switch was.
    Switch(RowItem),
    /// It was dragged to be the row of this index among the rows with a grip.
    Move(RowItem, usize),
}

/// A row on its way to another place.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    item: usize,
    /// The place among the rows with a grip before which it goes; None where
    /// it stays.
    to: Option<usize>,
}

/// The columns a list may have.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Columns {
    #[default]
    One,
    /// Two for rows under several headings, or for more than one column holds.
    /// A short list in one piece, or one to put in order, is one column in the
    /// middle.
    AsNeeded,
    /// Always two: for a list that changes with every letter typed.
    Two,
}

/// What a page says about the parts it draws itself.
pub(super) type CustomHeight<'a> = &'a dyn Fn(RowId, i32, &mut TextRenderer) -> i32;

/// Where one item is on its page.
#[derive(Clone, Copy, Debug)]
struct Placed {
    item: usize,
    page: usize,
    rect: Rect,
    /// Where it takes touches: all of it, or only a gray button.
    touch: Rect,
    /// A line above it.
    line: bool,
}

#[derive(Default)]
pub(super) struct RowList {
    items: Vec<Item>,
    area: Rect,
    may_have: Columns,
    /// The columns it has, all as wide.
    columns: Vec<Rect>,
    placed: Vec<Placed>,
    pub(super) page: usize,
    pages: usize,
    press: Press,
    held: Option<usize>,
    /// The touch is on the switch of a split row.
    on_switch: bool,
    drag: Option<Drag>,
    /// The items or their place changed since they were laid out.
    stale: bool,
}

impl RowList {
    /// Shows `items`. Whether they differ from what showed.
    pub(super) fn set(&mut self, items: Vec<Item>) -> bool {
        if self.items == items {
            return false;
        }
        // Until the next layout a touch must not reach another row than the
        // one it is on.
        let same = self.items.len() == items.len() && self.items.iter().zip(&items).all(|(a, b)| a.is_same(b));
        if !same {
            (self.press, self.held, self.drag) = Default::default();
            self.placed.clear();
        }
        self.items = items;
        self.stale = true;
        true
    }

    pub(super) fn place(&mut self, area: Rect, may_have: Columns) {
        if (self.area, self.may_have) != (area, may_have) {
            (self.area, self.may_have) = (area, may_have);
            self.stale = true;
        }
    }

    pub(super) fn pages(&self) -> usize {
        self.pages.max(1)
    }

    /// The item held down.
    fn down(&self) -> Option<usize> {
        self.held.filter(|_| self.press.is_down())
    }

    /// What shows of the touch under way.
    pub(super) fn pressed(&self) -> impl PartialEq + use<> {
        (self.down(), self.on_switch, self.drag)
    }

    pub(super) fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Forgets the touch under way, which sleep has cut off.
    pub(super) fn let_go(&mut self) {
        (self.press, self.held, self.drag) = Default::default();
    }

    /// Goes to the page with the row that opens `opened`, or is `row`.
    pub(super) fn reveal(&mut self, found: impl Fn(&RowItem) -> bool) -> bool {
        let at = self.placed.iter().find(|p| matches!(&self.items[p.item], Item::Row(row) if found(row)));
        if let Some(at) = at {
            self.page = at.page;
        }
        at.is_some()
    }

    /// The row on top of the page that shows, to find it again in another
    /// layout. None where there is no telling it from the others.
    pub(super) fn top_row(&self) -> Option<TopRow> {
        let rows = || self.items.iter().filter_map(TopRow::of);
        let shown = self.shown().filter_map(|at| TopRow::of(&self.items[at.item]));
        shown.into_iter().find(|top| rows().filter(|row| row == top).count() == 1)
    }

    /// Works out the columns for these items, and the items' heights there.
    fn columns(&mut self, text: &mut TextRenderer, t: &Theme, custom: CustomHeight) -> Vec<i32> {
        let two = || self.area.columns(2, t.sizes.margin_page);
        let lone = || {
            let w = self.area.w.min(t.mm(LONE_COLUMN_MM));
            vec![Rect { x: self.area.x + (self.area.w - w) / 2, w, ..self.area }]
        };
        let apart = self.items.iter().skip(1).any(|item| matches!(item, Item::Heading(_)));
        let ordered = self.items.iter().any(|item| matches!(item, Item::Row(row) if row.grip));
        self.columns = match self.may_have {
            Columns::One => vec![self.area],
            Columns::AsNeeded if ordered || !apart => lone(),
            Columns::AsNeeded | Columns::Two => two(),
        };
        let heights = self.heights(text, t, custom);
        if self.may_have != Columns::AsNeeded || ordered || heights.iter().sum::<i32>() <= self.area.h {
            return heights;
        }
        self.columns = self.area.columns(2, t.sizes.margin_page);
        self.heights(text, t, custom)
    }

    fn heights(&self, text: &mut TextRenderer, t: &Theme, custom: CustomHeight) -> Vec<i32> {
        (0..self.items.len()).map(|i| self.height(i, text, t, custom)).collect()
    }

    fn two_columns(&self) -> bool {
        self.columns.len() > 1
    }

    /// The heading that starts the second column when all fits on one page:
    /// the one that leaves the columns nearest to each other. `heights` are the
    /// items', `first` what a heading at the top has less.
    fn second_column(&self, heights: &[i32], first: i32) -> Option<usize> {
        let less = |i: usize| if matches!(self.items[i], Item::Heading(_)) { first } else { 0 };
        let height = |from: usize, to: usize| heights[from..to].iter().sum::<i32>() - less(from);
        let headings = (1..self.items.len()).filter(|&i| matches!(self.items[i], Item::Heading(_)));
        let taller = |i: &usize| height(0, *i).max(height(*i, heights.len()));
        headings.min_by_key(taller).filter(|i| taller(i) <= self.area.h)
    }

    /// Places the items from the top of the columns, over as many pages as they
    /// take.
    pub(super) fn lay_out(&mut self, text: &mut TextRenderer, t: &Theme, custom: CustomHeight) {
        if self.items.iter().any(|item| matches!(item, Item::Row(row) if row.form == Form::Custom)) {
            self.stale = true;
        }
        if !std::mem::take(&mut self.stale) {
            return;
        }
        self.placed.clear();
        let heights = self.columns(text, t, custom);
        let (two, less) = (self.two_columns(), t.mm(HEADING_FIRST_MM));
        let second = two.then(|| self.second_column(&heights, less)).flatten();
        let (mut page, mut column, mut y) = (0, 0, self.area.y);
        for i in 0..self.items.len() {
            let heading = matches!(self.items[i], Item::Heading(_));
            let at_top = |y: i32| if heading && y == self.area.y { heights[i] - less } else { heights[i] };
            let h = at_top(y);
            // A heading needs room for the row under it too, and between two
            // columns for all of them where a column has it.
            let under = heights[i + 1..].iter().zip(&self.items[i + 1..]);
            let group: i32 = under.take_while(|(_, item)| matches!(item, Item::Row(_))).map(|(h, _)| h).sum();
            let needs = match heading {
                true if two && at_top(self.area.y) + group <= self.area.h => h + group,
                true => h + heights.get(i + 1).unwrap_or(&0),
                false => h,
            };
            let next = second.map_or(y + needs > self.area.bottom(), |second| second == i);
            if next && y > self.area.y {
                (column, y) = (column + 1, self.area.y);
                if column == self.columns.len() {
                    (page, column) = (page + 1, 0);
                }
            }
            // Upright, a heading that starts a later page keeps its space.
            let h = if two { at_top(y) } else { h };
            let before = i.checked_sub(1).map(|before| self.form(Some(before)));
            // As the page asks, under a heading, between two buttons, and under
            // what a button is for.
            let joined = matches!(&self.items[i], Item::Row(row) if row.joined)
                || before == Some(None)
                || self.is_button(i) && matches!(before, Some(Some(Form::Button | Form::Custom | Form::Note)));
            let lined =
                !matches!(&self.items[i], Item::Row(row) if matches!(row.form, Form::Note | Form::Custom | Form::Fact));
            let rect = Rect { y, h, ..self.columns[column] };
            let touch = match &self.items[i] {
                Item::Row(row) if row.form == Form::Button => {
                    let above = self.around(i, t).0;
                    Rect { y: rect.y + above, w: button_w(row, rect.w, text, t), h: t.mm(BUTTON_MM), ..rect }
                }
                _ => rect,
            };
            self.placed.push(Placed { item: i, page, rect, touch, line: lined && y > self.area.y && !joined });
            y += h;
        }
        self.pages = page + 1;
        self.page = self.page.min(page);
    }

    fn form(&self, i: Option<usize>) -> Option<Form> {
        match self.items.get(i?)? {
            Item::Row(row) => Some(row.form),
            Item::Heading(_) => None,
        }
    }

    fn is_button(&self, i: usize) -> bool {
        self.form(Some(i)) == Some(Form::Button)
    }

    /// The space above and below a button or a note, by what is around it.
    fn around(&self, i: usize, t: &Theme) -> (i32, i32) {
        let above = match (self.form(Some(i)), i.checked_sub(1).map(|before| self.form(Some(before)))) {
            (Some(Form::Button), None | Some(Some(Form::Button))) => BUTTON_FIRST_MM,
            (Some(Form::Button), _) => BUTTON_TOP_MM,
            (_, Some(Some(Form::Button))) => NOTE_BUTTON_MM,
            _ => NOTE_TOP_MM,
        };
        let line_after = match self.items.get(i + 1) {
            Some(Item::Heading(_)) => true,
            Some(Item::Row(row)) => row.form == Form::Row,
            None => false,
        };
        (t.mm(above), if line_after { t.mm(BEFORE_ROW_MM) } else { 0 })
    }

    /// The space above and below a fact, by what is around it.
    fn around_fact(&self, i: usize, t: &Theme) -> (i32, i32) {
        let first = i > 0 && matches!(self.items[i - 1], Item::Heading(_));
        let last = i + 1 < self.items.len() && self.form(Some(i + 1)) != Some(Form::Fact);
        (if first { t.mm(FACT_TOP_MM) } else { 0 }, if last { t.mm(FACT_BELOW_MM) } else { 0 })
    }

    fn height(&self, i: usize, text: &mut TextRenderer, t: &Theme, custom: CustomHeight) -> i32 {
        let w = self.columns[0].w;
        let (above, below) = self.around(i, t);
        match &self.items[i] {
            Item::Heading(_) => t.mm(HEADING_MM),
            Item::Row(RowItem { form: Form::Custom, id, .. }) => id.map_or(0, |id| custom(id, w, text)),
            Item::Row(row @ RowItem { form: Form::Button, .. }) => {
                let (lines, _) = beside(row, w, text, t);
                above + t.mm(BUTTON_MM).max(lines.len() as i32 * t.text.author.line) + below
            }
            Item::Row(RowItem { form: Form::Fact, .. }) => {
                let (top, bottom) = self.around_fact(i, t);
                top + t.mm(FACT_MM) + bottom
            }
            Item::Row(RowItem { form: Form::Note, name, .. }) => {
                let lines = text.wrap(name, t.text.detail.style, w, usize::MAX).lines.len() as i32;
                above + lines * t.text.detail.line + below
            }
            Item::Row(row) => {
                let parts = parts(row, w, self.two_columns(), text, t);
                let names = (parts.name.len() as i32 - 1).max(0) * parts.name_line;
                let base = match (parts.sub.is_empty(), row.low) {
                    (true, _) => t.sizes.strip_h,
                    (_, true) => t.mm(LOW_MM),
                    _ => t.sizes.list_row_h,
                };
                base + names + (parts.sub.len() as i32 - 1).max(0) * t.text.detail.line
            }
        }
    }

    fn shown(&self) -> impl Iterator<Item = &Placed> {
        self.placed.iter().filter(|p| p.page == self.page)
    }

    /// The rows with a grip on this page, with their place among all of them.
    fn grips(&self) -> Vec<(usize, Placed)> {
        let grip = |i: usize| matches!(&self.items[i], Item::Row(row) if row.grip);
        let place = |item: usize| (0..item).filter(|&i| grip(i)).count();
        self.shown().filter(|at| grip(at.item)).map(|at| (place(at.item), *at)).collect()
    }

    /// Where the row dragged to `y` goes: before the row of this place.
    fn drop_at(&self, item: usize, y: i32) -> Option<usize> {
        let grips = self.grips();
        let from = grips.iter().find(|(_, at)| at.item == item)?.0;
        let (last, _) = grips.last()?;
        let before = grips.iter().find(|(_, at)| y < at.rect.y + at.rect.h / 2).map_or(last + 1, |(i, _)| *i);
        // On either side of itself it stays where it is.
        (before != from && before != from + 1).then_some(before)
    }

    /// The row dragged, and what comes of it when the finger lifts.
    fn dragged(&mut self, g: &Gesture) -> Option<ListEvent> {
        let Drag { item, to } = self.drag?;
        if !g.ends_touch() {
            self.drag = Some(Drag { item, to: self.drop_at(item, g.pos().y) });
            return None;
        }
        (self.press, self.held, self.drag) = Default::default();
        let Item::Row(row) = &self.items[item] else { return None };
        // The three lines only tapped: as its name.
        if let Gesture::Tap(_) = g {
            return Some(ListEvent::Tap(row.clone()));
        }
        let from = self.grips().into_iter().find(|(_, at)| at.item == item)?.0;
        // The app ends the touch at no place of its own (sleep, USB, a turn):
        // the finger never let go of the row.
        if *g == Gesture::Cancel(Point::default()) {
            return None;
        }
        let to = to?;
        Some(ListEvent::Move(row.clone(), if to > from { to - 1 } else { to }))
    }

    /// What a touch does to the row under it.
    pub(super) fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> Option<ListEvent> {
        if let Gesture::Down(p) = g {
            self.drag = None;
            let live = |at: &&Placed| matches!(&self.items[at.item], Item::Row(row) if row.enabled);
            let held = self.shown().filter(live).find(|at| at.touch.contains(*p)).copied();
            self.held = held.map(|at| at.item);
            let row = held.and_then(|at| match &self.items[at.item] {
                Item::Row(row) => Some((at, row)),
                Item::Heading(_) => None,
            });
            self.on_switch = row.is_some_and(|(at, row)| {
                row.split && row.switch.is_some() && p.x >= at.rect.right() - t.mm(SWITCH_W_MM) - t.mm(GAP_MM)
            });
            if let Some((at, row)) = row
                && row.grip
                && p.x < at.rect.x + grip_w(t)
            {
                self.drag = Some(Drag { item: at.item, to: None });
            }
        }
        if self.drag.is_some() {
            return self.dragged(g);
        }
        let i = self.held?;
        let at = *self.shown().find(|at| at.item == i)?;
        let Item::Row(row) = &self.items[i] else { return None };
        if matches!(g, Gesture::LongPress(_)) && row.grip && self.press.is_down() {
            self.press = Press::default();
            self.on_switch = false;
            self.drag = Some(Drag { item: i, to: None });
            return None;
        }
        let row = row.clone();
        let tapped = self.press.on_gesture(g, at.touch);
        if !matches!(tapped, Some(PressEvent::Tap | PressEvent::LongPressEnd)) || !row.enabled {
            return None;
        }
        let switched = row.switch.is_some() && (!row.split || self.on_switch);
        Some(if switched { ListEvent::Switch(row) } else { ListEvent::Tap(row) })
    }

    /// The parts the page draws itself, that show now.
    pub(super) fn customs(&self) -> Vec<(RowId, Rect)> {
        let custom = |at: &Placed| match &self.items[at.item] {
            Item::Row(RowItem { form: Form::Custom, id: Some(id), .. }) => Some((*id, at.rect)),
            _ => None,
        };
        self.shown().filter_map(custom).collect()
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        for at in self.shown() {
            if at.line {
                cx.fill(Rect { h: t.sizes.divider, ..at.rect }, LINE);
            }
            match &self.items[at.item] {
                Item::Heading(label) => {
                    let style = t.text.bar_title;
                    let first = at.rect.y == self.area.y;
                    let y = at.rect.y + t.mm(HEADING_TOP_MM) - if first { t.mm(HEADING_FIRST_MM) } else { 0 };
                    cx.label(label, style, INK, Rect { y, h: style.line, ..at.rect }, HAlign::Left);
                }
                Item::Row(row) => match row.form {
                    Form::Row => {
                        let held = self.down() == Some(at.item) && !self.on_switch;
                        let dragged = self.drag.is_some_and(|drag| drag.item == at.item);
                        draw_row(cx, row, at.rect, self.two_columns(), held || dragged);
                    }
                    Form::Button => {
                        draw_button(cx, row, at.touch, at.rect.w, self.down() == Some(at.item));
                    }
                    Form::Note => {
                        let rect = Rect { y: at.rect.y + self.around(at.item, t).0, ..at.rect };
                        let detail = t.text.detail;
                        let lines = cx.text.wrap(&row.name, detail.style, rect.w, usize::MAX).lines;
                        for (line, y) in lines.iter().zip((rect.y..).step_by(detail.line.max(1) as usize)) {
                            cx.label(&line.text, detail, INK_SOFT, Rect { y, h: detail.line, ..rect }, line.align());
                        }
                    }
                    Form::Fact => {
                        let rect = Rect { y: at.rect.y + self.around_fact(at.item, t).0, h: t.mm(FACT_MM), ..at.rect };
                        draw_fact(cx, row, rect);
                    }
                    Form::Custom => {}
                },
            }
        }
        self.draw_drop(cx);
    }

    /// The black line where the dragged row would go.
    fn draw_drop(&self, cx: &mut DrawCx) {
        let Some(Drag { to: Some(to), .. }) = self.drag else { return };
        let grips = self.grips();
        let before = grips.iter().find(|(i, _)| *i == to).map(|(_, at)| Rect { h: 0, ..at.rect });
        let after = || grips.last().map(|(_, at)| Rect { y: at.rect.bottom(), h: 0, ..at.rect });
        let Some(at) = before.or_else(after) else { return };
        let h = cx.theme.mm(DROP_MM);
        let line = Rect { y: at.y - h / 2, h, ..at };
        cx.fill(line, INK_FILL);
        cx.hint(line, RefreshMode::Fast);
    }

    /// Where the row takes touches, for tests.
    #[cfg(test)]
    pub(super) fn rect_of(&self, found: impl Fn(&RowItem) -> bool) -> Option<Rect> {
        self.shown().find(|at| matches!(&self.items[at.item], Item::Row(row) if found(row))).map(|at| at.touch)
    }

    /// Where the rows on this page are.
    #[cfg(test)]
    pub(super) fn rows_shown(&self) -> impl Iterator<Item = Rect> {
        self.shown().map(|at| at.rect)
    }

    /// The switches and the buttons at the end of the rows shown, and the words
    /// beside them, for the room between buttons.
    #[cfg(test)]
    pub(super) fn fills(&self, text: &mut TextRenderer, t: &Theme) -> (Vec<Rect>, Vec<Rect>) {
        let (mut buttons, mut texts) = (Vec::new(), Vec::new());
        for at in self.shown() {
            let Item::Row(row) = &self.items[at.item] else {
                texts.push(at.rect);
                continue;
            };
            if row.form != Form::Row {
                continue;
            }
            let end = match (row.switch, row.end) {
                (Some(_), _) => Some((t.mm(SWITCH_W_MM), t.mm(SWITCH_H_MM))),
                (None, End::Button) => Some((end_button_w(row, at.rect.w, text, t), t.mm(END_BUTTON_MM))),
                _ => None,
            };
            let middle = |w, h, x| Rect::new(x, at.rect.y + (at.rect.h - h) / 2, w, h);
            buttons.extend(end.map(|(w, h)| middle(w, h, at.rect.right() - w)));
            texts.push(Rect { w: parts(row, at.rect.w, self.two_columns(), text, t).words, ..at.rect });
        }
        (buttons, texts)
    }

    #[cfg(test)]
    pub(super) fn rows(&self) -> impl Iterator<Item = &RowItem> {
        self.items.iter().filter_map(|item| match item {
            Item::Row(row) => Some(row),
            Item::Heading(_) => None,
        })
    }

    /// Every row with what its texts need and the room they have, for the
    /// sweeps.
    #[cfg(test)]
    pub(super) fn fit_errors(&self, text: &mut TextRenderer, t: &Theme) -> Vec<String> {
        let mut errors = Vec::new();
        for at in &self.placed {
            if at.rect.bottom() > self.area.bottom() {
                errors.push(format!("{:?} ends below the page", self.items[at.item]));
            }
            match &self.items[at.item] {
                Item::Heading(label) => {
                    if text.width(label, t.text.bar_title.style) > at.rect.w as f32 {
                        errors.push(format!("the heading {label:?} is cut"));
                    }
                }
                Item::Row(row) if row.form == Form::Button => {
                    let room = at.rect.w - 2 * t.mm(BUTTON_PAD_MM);
                    if text.width(&row.name, t.text.tile_wide.style) > room as f32 {
                        errors.push(format!("the button {:?} is cut", row.name));
                    }
                }
                Item::Row(row) if row.form == Form::Fact => {
                    let (name, value) = fact_widths(row, at.rect.w, text, t);
                    if text.width(&row.name, fact_style(t).style) > name as f32 {
                        errors.push(format!("{:?} is cut", row.name));
                    }
                    if text.width(row.value.as_deref().unwrap_or(""), t.text.author.style) > value as f32 {
                        errors.push(format!("{:?} of {:?} is cut", row.value, row.name));
                    }
                }
                Item::Row(row) if row.form != Form::Row || self.two_columns() => {}
                Item::Row(row) => {
                    let parts = parts(row, at.rect.w, false, text, t);
                    if parts.name.iter().any(|line| text.width(line, parts.name_style.style) > parts.words as f32) {
                        errors.push(format!("the name {:?} is cut", row.name));
                    }
                }
            }
        }
        errors
    }
}

/// A row's texts as they fit it.
struct Parts<'a> {
    name: Vec<&'a str>,
    name_style: LineStyle,
    name_line: i32,
    /// The width of the name and the line under it.
    words: i32,
    /// The lines of explanation.
    sub: Vec<WrappedLine>,
    value: i32,
}

/// `cut`: a long name is, and never smaller.
fn parts<'a>(row: &'a RowItem, w: i32, cut: bool, text: &mut TextRenderer, t: &Theme) -> Parts<'a> {
    let style = quiet_words(t);
    let gap = t.mm(GAP_MM);
    let dot = if row.dot { dot_w(t) } else { 0 };
    let name_w = text.width(&row.name, style.style).ceil() as i32 + dot;
    let w = w - if row.grip || row.indent { grip_w(t) } else { 0 };
    let room = match (row.switch, row.end) {
        (Some(_), _) => w - t.mm(SWITCH_W_MM) - gap,
        (None, End::Arrow) => w - t.sizes.icon_small + t.mm(ARROW_OUT_MM),
        (None, End::Icon(_)) => w - end_icon(row, t) - gap,
        (None, End::Nothing) => w + t.mm(VALUE_GAP_MM),
        (None, End::Button) => w - end_button_w(row, w, text, t) - gap,
        (None, End::Progress(_)) => w - t.mm(PROGRESS_W_MM) - gap,
    };
    let value = row
        .value
        .as_deref()
        .filter(|v| !v.is_empty() && !matches!(row.end, End::Button | End::Progress(_)))
        .map_or(0, |value| {
            let wants = (text.width(value, t.text.author.style).ceil() as i32 + 1).min(t.mm(VALUE_MOST_MM));
            let left = room - name_w - gap - t.mm(VALUE_GAP_MM);
            wants.min(left.max(t.mm(VALUE_LEAST_MM)))
        });
    let words = if value > 0 { room - value - gap - t.mm(VALUE_GAP_MM) } else { room.min(w) };
    let (fitted, name) = match cut {
        true => (style.style, vec![row.name.as_str()]),
        false => choice_lines(text, &row.name, style.style, words - dot, t),
    };
    let name_line = if name.len() > 1 { style.line * 9 / 10 } else { style.line };
    let sub = match row.sub.as_deref() {
        Some(sub) if !sub.is_empty() => text.wrap(sub, t.text.detail.style, words, usize::MAX).lines,
        _ => Vec::new(),
    };
    Parts { name, name_style: LineStyle { style: fitted, line: name_line }, name_line, words, sub, value }
}

/// The three lines before a name, with the space after them.
fn grip_w(t: &Theme) -> i32 {
    t.sizes.icon_small + t.mm(GRIP_GAP_MM)
}

/// How large the icon at a row's end is.
fn end_icon(row: &RowItem, t: &Theme) -> i32 {
    if row.low { t.sizes.icon_small } else { t.sizes.icon }
}

/// The dot after a name, with the space before it.
fn dot_w(t: &Theme) -> i32 {
    t.mm(1.35) + t.mm(1.5)
}

fn draw_row(cx: &mut DrawCx, row: &RowItem, rect: Rect, cut: bool, pressed: bool) {
    let t = cx.theme;
    let parts = parts(row, rect.w, cut, cx.text, t);
    // A switch answers by switching; what opens something shows the press.
    let inverted = pressed && (row.switch.is_none() || row.split) && row.end != End::Button;
    if inverted {
        let pad = t.mm(PRESS_PAD_MM);
        let w = if row.switch.is_some() { rect.w - t.mm(SWITCH_W_MM) - t.mm(GAP_MM) } else { rect.w + pad };
        let fill = Rect::new(rect.x - pad, rect.y + t.sizes.divider, w + pad, rect.h - t.sizes.divider);
        cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, INK_FILL);
        cx.hint(fill, RefreshMode::Fast);
    }
    let (ink, soft) = match (inverted, !row.gray) {
        (true, _) => (PAPER, PAPER),
        (_, true) => (INK, INK_SOFT),
        _ => (INK_OFF, INK_OFF),
    };
    if row.grip {
        let icon = t.sizes.icon_small;
        let y = rect.y + t.sizes.divider;
        cx.icon(crate::gfx::Icon::Menu, Rect::new(rect.x, y, icon, rect.h - t.sizes.divider), icon, soft);
    }
    let left = rect.x + if row.grip || row.indent { grip_w(t) } else { 0 };
    let detail = t.text.detail;
    let sub_h = if parts.sub.is_empty() { 0 } else { t.mm(SUB_TOP_MM) + parts.sub.len() as i32 * detail.line };
    let names_h = parts.name.len() as i32 * parts.name_line;
    let mut y = rect.y + (rect.h + t.sizes.divider - names_h - sub_h) / 2;
    let name_room = parts.words - if row.dot { dot_w(t) } else { 0 };
    for name in &parts.name {
        let line = Rect::new(left, y, name_room, parts.name_line);
        cx.label(name, parts.name_style, ink, line, HAlign::Left);
        y += parts.name_line;
    }
    if row.dot
        && let Some(last) = parts.name.last()
    {
        let r = t.mm(1.5) as f32 / 2.0;
        let name_w = cx.text.width(last, parts.name_style.style).min(name_room as f32);
        let x = left as f32 + name_w + t.mm(1.35) as f32 + r;
        cx.canvas.fill_circle(x, (y - parts.name_line / 2) as f32, r, ink);
    }
    y += t.mm(SUB_TOP_MM);
    for line in &parts.sub {
        cx.label(&line.text, detail, soft, Rect::new(left, y, parts.words, detail.line), line.align());
        y += detail.line;
    }
    let middle = Rect { y: rect.y + t.sizes.divider, h: rect.h - t.sizes.divider, ..rect };
    let Some(on) = row.switch else {
        let right = match row.end {
            End::Arrow => {
                let icon = t.sizes.icon_small;
                let arrow = Rect::new(rect.right() - icon + t.mm(ARROW_OUT_MM), middle.y, icon, middle.h);
                cx.icon(crate::gfx::Icon::ChevronRight, arrow, icon, ink);
                arrow.x
            }
            End::Icon(end) => {
                let icon = end_icon(row, t);
                let at = Rect::new(rect.right() - icon, middle.y, icon, middle.h);
                cx.icon(end, at, icon, ink);
                at.x
            }
            End::Nothing => rect.right() + t.mm(VALUE_GAP_MM),
            End::Button => {
                let (w, h) = (end_button_w(row, rect.w, cx.text, t), t.mm(END_BUTTON_MM));
                let button = Rect::new(rect.right() - w, middle.y + (middle.h - h) / 2, w, h);
                draw_gray_button(cx, row.value.as_deref().unwrap_or(""), button, pressed, !row.gray);
                return;
            }
            End::Progress(percent) => {
                let area = Rect { x: rect.right() - t.mm(PROGRESS_W_MM), w: t.mm(PROGRESS_W_MM), ..middle };
                return draw_progress(cx, row.value.as_deref().unwrap_or(""), percent, area, inverted);
            }
        };
        if let Some(value) = row.value.as_deref().filter(|_| parts.value > 0) {
            let at = Rect::new(right - t.mm(VALUE_GAP_MM) - parts.value, middle.y, parts.value, middle.h);
            cx.label(value, t.text.author, soft, at, HAlign::Right);
        }
        return;
    };
    draw_switch(cx, on, !row.gray, middle);
}

/// How far something is: `value` over a line across `area`.
fn draw_progress(cx: &mut DrawCx, value: &str, percent: u8, area: Rect, inverted: bool) {
    let t = cx.theme;
    let (detail, gap, h) = (t.text.detail, t.mm(PROGRESS_GAP_MM), t.mm(PROGRESS_H_MM));
    let y = area.y + (area.h - detail.line - gap - h) / 2;
    let (ink, track) = if inverted { (PAPER, INK_SOFT) } else { (INK, TRACK) };
    cx.label(value, detail, ink, Rect { y, h: detail.line, ..area }, HAlign::Right);
    let line = Rect { y: y + detail.line + gap, h, ..area };
    cx.fill(line, track);
    cx.fill(Rect { w: line.w * i32::from(percent.min(100)) / 100, ..line }, if inverted { PAPER } else { INK_FILL });
}

/// How wide a gray button is in a row of width `w`: as its words need.
fn button_w(row: &RowItem, w: i32, text: &mut TextRenderer, t: &Theme) -> i32 {
    (text.width(&row.name, t.text.tile_wide.style).ceil() as i32 + 2 * t.mm(BUTTON_PAD_MM)).min(w)
}

/// A gray button at the left of a row of width `w`, and what it has beside it.
fn draw_button(cx: &mut DrawCx, row: &RowItem, rect: Rect, w: i32, pressed: bool) {
    let t = cx.theme;
    draw_gray_button(cx, &row.name, rect, pressed, !row.gray);
    let (lines, x) = beside(row, w, cx.text, t);
    let style = t.text.author;
    let mut y = rect.y + ((rect.h - lines.len() as i32 * style.line) / 2).max(0);
    for line in &lines {
        cx.label(&line.text, style, INK_SOFT, Rect::new(rect.x + x, y, w - x, style.line), line.align());
        y += style.line;
    }
}

/// What a gray button has beside it, and how far from its left that starts.
fn beside(row: &RowItem, w: i32, text: &mut TextRenderer, t: &Theme) -> (Vec<WrappedLine>, i32) {
    let x = button_w(row, w, text, t) + t.mm(BESIDE_MM);
    let lines = match row.sub.as_deref() {
        Some(sub) => text.wrap(sub, t.text.author.style, (w - x).max(1), usize::MAX).lines,
        None => Vec::new(),
    };
    (lines, x)
}

/// A gray button that fills `rect`.
pub(super) fn draw_gray_button(cx: &mut DrawCx, label: &str, rect: Rect, pressed: bool, on: bool) {
    let t = cx.theme;
    let (fill, ink) = match (pressed, on) {
        (true, _) => (INK_FILL, PAPER),
        (_, true) => (BAR, INK),
        _ => (BAR, INK_OFF),
    };
    cx.canvas.fill_rounded_rect(rect, t.sizes.radius_tile as f32, fill);
    if pressed {
        cx.hint(rect, RefreshMode::Fast);
    }
    cx.label(label, t.text.tile_wide, ink, rect, HAlign::Center);
}

/// The button at the end of a row, at most half of it.
fn end_button_w(row: &RowItem, w: i32, text: &mut TextRenderer, t: &Theme) -> i32 {
    let word = text.width(row.value.as_deref().unwrap_or(""), t.text.tile_wide.style).ceil() as i32;
    (word + 2 * t.mm(END_BUTTON_PAD_MM)).min(w / 2)
}

/// A fact's name: `bar_title`'s size, not bold.
fn fact_style(t: &Theme) -> LineStyle {
    let style = t.text.bar_title;
    LineStyle { style: style.style.weight(Weight::Regular), ..style }
}

/// The room for a fact's name and for its value: the name comes first.
fn fact_widths(row: &RowItem, w: i32, text: &mut TextRenderer, t: &Theme) -> (i32, i32) {
    let name = (text.width(&row.name, fact_style(t).style).ceil() as i32 + 1).min(w * 2 / 3);
    (name, (w - name - t.mm(GAP_MM)).max(0))
}

fn draw_fact(cx: &mut DrawCx, row: &RowItem, rect: Rect) {
    let t = cx.theme;
    let (name, value) = fact_widths(row, rect.w, cx.text, t);
    cx.label(&row.name, fact_style(t), INK, Rect { w: name, ..rect }, HAlign::Left);
    let at = Rect { x: rect.right() - value, w: value, ..rect };
    cx.label(row.value.as_deref().unwrap_or(""), t.text.author, INK_SOFT, at, HAlign::Right);
}

/// A switch at the right of `area`.
fn draw_switch(cx: &mut DrawCx, on: bool, enabled: bool, area: Rect) {
    let t = cx.theme;
    let (w, h) = (t.mm(SWITCH_W_MM), t.mm(SWITCH_H_MM));
    let track = Rect::new(area.right() - w, area.y + (area.h - h) / 2, w, h);
    let fill = match (on, enabled) {
        (true, true) => INK_FILL,
        (true, false) => INK_OFF,
        _ => BAR,
    };
    cx.canvas.fill_rounded_rect(track, t.mm(SWITCH_RADIUS_MM) as f32, fill);
    let (knob_w, inset) = (t.mm(KNOB_W_MM), t.mm(KNOB_INSET_MM));
    let x = if on { track.right() - inset - knob_w } else { track.x + inset };
    let knob = Rect::new(x, track.y + inset, knob_w, h - 2 * inset);
    cx.canvas.fill_rounded_rect(knob, t.mm(KNOB_RADIUS_MM) as f32, PAPER);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The columns' places and the first name in each on every page, for
    /// groups of that many rows on a Paperwhite on its side.
    fn columns(groups: &[usize], grip: bool, may_have: Columns) -> Vec<(usize, i32, i32, String)> {
        let mut items = Vec::new();
        for (g, &rows) in groups.iter().enumerate() {
            if g > 0 {
                items.push(Item::Heading(format!("group {g}")));
            }
            for r in 0..rows {
                let row = RowItem::new(PageId::Reading, &Row::link("id", format!("{g}.{r}")));
                items.push(Item::Row(RowItem { grip, ..row }));
            }
        }
        let mut list = RowList::default();
        list.set(items);
        list.place(Rect::new(48, 164, 1552, 900), may_have);
        list.lay_out(&mut TextRenderer::new(), &Theme::for_dpi(300), &|_, _, _| 0);
        let mut tops: Vec<(usize, i32, i32, String)> = Vec::new();
        for at in &list.placed {
            if tops.last().is_none_or(|&(page, x, ..)| (page, x) != (at.page, at.rect.x)) {
                let name = match &list.items[at.item] {
                    Item::Heading(name) => name.clone(),
                    Item::Row(row) => row.name.clone(),
                };
                tops.push((at.page, at.rect.x, at.rect.w, name));
            }
        }
        tops
    }

    /// What is above a line keeps clear of it: a note's last line too, before a
    /// row as before a heading.
    #[test]
    fn a_note_or_a_button_keeps_its_distance_from_the_line_below() {
        let (mut text, t) = (TextRenderer::new(), Theme::for_dpi(300));
        let item = |row: Row| Item::Row(RowItem::new(PageId::Reading, &row));
        let long = "New sets start with every dictionary off. Turn them on in the order you want them tried.";
        for row in [Row::text("id", "Short."), Row::text("id", long), Row::button("id", "Connect")].map(item) {
            for below in [Item::Heading("Dictionary set".into()), item(Row::link("next", "Name"))] {
                let mut list = RowList::default();
                list.set(vec![item(Row::link("first", "Wiktionary")), row.clone(), below]);
                list.place(Rect::new(48, 164, 1140, 1200), Columns::One);
                list.lay_out(&mut text, &t, &|_, _, _| 0);
                assert!(list.placed[2].line);
                let (above, clear) = list.around(1, &t);
                assert_eq!(clear, t.mm(BEFORE_ROW_MM), "{:?} over {:?}", list.items[1], list.items[2]);
                let Item::Row(shown) = &list.items[1] else { unreachable!() };
                let h = match shown.form {
                    Form::Button => t.mm(BUTTON_MM),
                    _ => {
                        text.wrap(&shown.name, t.text.detail.style, 1140, usize::MAX).lines.len() as i32
                            * t.text.detail.line
                    }
                };
                assert_eq!(list.placed[2].rect.y - (list.placed[1].rect.y + above + h), clear);
            }
        }
    }

    #[test]
    fn a_wide_page_puts_whole_groups_in_two_columns_and_a_list_alone_in_one() {
        let of = columns;
        let at = |page, x, w, name: &str| (page, x, w, name.to_owned());
        use Columns::{AsNeeded, One, Two};
        // The heading that leaves them nearest starts the second column.
        assert_eq!(of(&[2, 2, 3], false, AsNeeded), [at(0, 48, 752, "0.0"), at(0, 848, 752, "group 2")]);
        // More than a page: a group that a column can hold isn't divided.
        let long = of(&[5, 6, 6, 2], false, AsNeeded);
        assert_eq!(long[..2], [at(0, 48, 752, "0.0"), at(0, 848, 752, "group 1")]);
        assert_eq!(long[2], at(1, 48, 752, "group 2"));
        // One list: in the middle, or two columns when it is long.
        assert_eq!(of(&[4], false, AsNeeded), [at(0, 254, 1140, "0.0")]);
        assert_eq!(of(&[14], false, AsNeeded)[1].1, 848);
        // One to put in order never has a second column.
        assert!(of(&[14], true, AsNeeded).iter().all(|&(_, x, w, _)| (x, w) == (254, 1140)));
        assert_eq!(of(&[4], false, Two), [at(0, 48, 752, "0.0")]);
        assert_eq!(of(&[2, 2], false, One), [at(0, 48, 1552, "0.0")]);
    }
}
