//! The foot of the lookup's field, and of a footnote's: gray buttons for what is shown and where
//! it is from, and the arrows that turn its pages, with the page between
//! them. What doesn't fit beside the rest gets a row of its own: the buttons
//! never come closer than the theme's gap.
use crate::{
    geom::Rect,
    gfx::{HAlign, Icon, TextRenderer},
    platform::RefreshMode,
    ui::{
        gesture::Gesture,
        theme::{BAR, INK, INK_FILL, INK_OFF, INK_SOFT, PAPER, Theme},
        widget::{DrawCx, Press, PressEvent},
    },
};

/// Beside a button's label, between it and its chevron, and between buttons.
const PAD_MM: f32 = 2.37;
const CHEVRON_GAP_MM: f32 = 1.2;
const GAP_MM: f32 = 1.2;
/// A button is lower than what a finger can hit by this at both ends.
const FILL_MM: f32 = 1.0;
/// Between the languages Translate goes from and into, with the arrow in it.
const INTO_MM: f32 = 6.1;
/// The room for "1 of 4", and between the arrows without it.
const COUNT_MM: f32 = 9.3;
const NO_COUNT_MM: f32 = 1.35;
/// A name is cut down to this before the arrows go to another row.
const LEAST_NAME_MM: f32 = 20.0;

/// What a button at the foot is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// The dictionary shown: opens the list of them.
    Dictionary,
    GetDictionaries,
    /// Downloads the word forms.
    Forms,
    /// Opens Dictionaries in Settings.
    Manage,
    Edition,
    Matches,
    WifiOn,
    Retry,
    /// Translates into another language, as `Target` does.
    Language,
    Source,
    Target,
    Service,
}

pub enum FootEvent {
    Tapped(Act),
    /// A long press on the dictionary's name.
    Held,
    /// An arrow: -1 or 1.
    Turn(isize),
}

pub struct Chip {
    pub act: Act,
    /// The label, longest form first.
    labels: Vec<String>,
    /// It opens a list.
    chevron: bool,
    /// The label shown, and where.
    form: usize,
    rect: Rect,
    press: Press,
}

impl Chip {
    /// A button that does something.
    pub fn new(act: Act, label: impl Into<String>) -> Self {
        let (rect, press) = (Rect::default(), Press::default());
        Self { act, labels: vec![label.into()], chevron: false, form: 0, rect, press }
    }

    /// A button that opens a list.
    pub fn list(act: Act, label: impl Into<String>) -> Self {
        Self { chevron: true, ..Self::new(act, label) }
    }

    pub fn or_short(mut self, label: impl Into<String>) -> Self {
        self.labels.push(label.into());
        self
    }

    fn width(&self, form: usize, text: &mut TextRenderer, t: &Theme) -> i32 {
        let label = &self.labels[form.min(self.labels.len() - 1)];
        let chevron = if self.chevron { t.mm(CHEVRON_GAP_MM) + t.sizes.icon_small } else { 0 };
        text.width(label, t.text.option.style).ceil() as i32 + 2 * t.mm(PAD_MM) + chevron
    }

    /// Stands at the right end, before the arrows.
    fn at_end(&self) -> bool {
        self.act == Act::Service
    }

    fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let fill = fill(self.rect, t);
        let ink = if self.press.is_down() {
            cx.hint(fill, RefreshMode::Fast);
            PAPER
        } else {
            INK
        };
        let ground = if self.press.is_down() { INK_FILL } else { BAR };
        cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, ground);
        let mut room = fill.inset_xy(t.mm(PAD_MM), 0);
        if self.chevron {
            let icon = t.sizes.icon_small;
            let (chevron, rest) = room.split_right(icon);
            cx.icon(Icon::ChevronDown, chevron, icon, ink);
            room = Rect { w: rest.w - t.mm(CHEVRON_GAP_MM), ..rest };
        }
        // Rounded up, so a label with just enough room isn't cut.
        let room = Rect { w: room.w + 1, ..room };
        cx.label(&self.labels[self.form.min(self.labels.len() - 1)], t.text.option, ink, room, HAlign::Left);
    }
}

/// What is drawn of a button that takes touches in `area`.
fn fill(area: Rect, t: &Theme) -> Rect {
    area.inset_xy(0, t.mm(FILL_MM))
}

/// The arrows: whether each has somewhere to go, and the page shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turns {
    pub back: bool,
    pub on: bool,
    pub count: String,
}

#[derive(Default)]
pub struct Foot {
    chips: Vec<Chip>,
    /// The service that translates, where it can't be changed.
    note: String,
    note_rect: Rect,
    /// Where the arrow between two languages goes.
    into: Rect,
    turns: Option<Turns>,
    arrows: [Rect; 2],
    count: Rect,
    presses: [Press; 2],
}

impl Foot {
    /// Shows these from now on; `lay_out` gives them their places. A press
    /// under way stays on what is still there.
    pub fn set(&mut self, chips: Vec<Chip>, note: String) {
        let before = std::mem::replace(&mut self.chips, chips);
        for chip in &mut self.chips {
            if let Some(old) = before.iter().find(|old| old.act == chip.act) {
                (chip.press, chip.rect) = (old.press, old.rect);
            }
        }
        self.note = note;
    }

    /// Nothing but the arrows, if these.
    pub fn is_empty(&self) -> bool {
        self.chips.is_empty() && self.note.is_empty()
    }

    pub fn set_turns(&mut self, turns: Option<Turns>) {
        if turns.is_none() {
            self.presses = Default::default();
        }
        self.turns = turns;
    }

    /// Places everything in rows at the bottom of `area`, and says where they
    /// start. `counted`: there is room for the page between the arrows.
    pub fn lay_out(&mut self, area: Rect, counted: bool, text: &mut TextRenderer, t: &Theme) -> i32 {
        let gap = t.mm(GAP_MM).max(t.sizes.gap);
        let counting = self.turns.as_ref().filter(|_| counted);
        let count_w = counting.map_or(0, |turns| text.width(&turns.count, t.text.detail.style).ceil() as i32 + 1);
        let count = match counting {
            Some(_) => (count_w + 2 * t.sizes.gap).max(t.mm(COUNT_MM)),
            None => t.mm(NO_COUNT_MM).max(t.sizes.gap),
        };
        let turns = self.turns.as_ref().map_or(0, |_| 2 * t.target + count);
        let note = if self.note.is_empty() {
            0
        } else {
            (text.width(&self.note, t.text.detail.style).ceil() as i32 + 1).min(area.w)
        };
        let service = self.chips.iter().find(|c| c.at_end()).map_or(note, |c| c.width(0, text, t).min(area.w));
        let end = service + turns + if service > 0 && turns > 0 { gap } else { 0 };
        // The shorter labels only where they save a row.
        let mut rows = self.rows(0, area.w, end, gap, text, t);
        let short = self.rows(1, area.w, end, gap, text, t);
        let form = usize::from(short.len() < rows.len());
        if form == 1 {
            rows = short;
        }
        let top = area.bottom() - rows.len() as i32 * t.target;
        self.into = Rect::default();
        for (i, row) in rows.iter().enumerate() {
            let line = Rect::new(area.x, top + i as i32 * t.target, area.w, t.target);
            for &(chip, x, w) in row {
                let place = Rect::new(line.x + x, line.y, w, line.h);
                if self.chips[chip].act == Act::Target && x > 0 {
                    let into = t.mm(INTO_MM);
                    self.into = Rect::new(place.x - into, line.y, into, line.h);
                }
                (self.chips[chip].form, self.chips[chip].rect) = (form, place);
            }
        }
        let last = Rect::new(area.x, area.bottom() - t.target, area.w, t.target);
        let (arrows, rest) = last.split_right(turns);
        let (back, middle) = arrows.split_left(t.target);
        self.arrows = [back, middle.split_right(t.target).0];
        self.count = Rect { x: middle.x + (count - count_w) / 2, w: count_w, ..middle };
        let rest = if turns > 0 { Rect { w: rest.w - gap, ..rest } } else { rest };
        // Alone with the arrows, the service keeps to the start of the row.
        let alone = rows.last().is_none_or(Vec::is_empty) && turns > 0;
        let service = if alone { rest.split_left(service).0 } else { rest.split_right(service).0 };
        self.note_rect = if self.note.is_empty() { Rect::default() } else { service };
        if let Some(chip) = self.chips.iter_mut().find(|c| c.at_end()) {
            chip.rect = service;
        }
        top
    }

    /// The buttons in rows from the start of each, as (button, x, width): the
    /// last row leaves `end` free at its end.
    fn rows(
        &self,
        form: usize,
        w: i32,
        end: i32,
        gap: i32,
        text: &mut TextRenderer,
        t: &Theme,
    ) -> Vec<Vec<(usize, i32, i32)>> {
        let beside = if end > 0 { w - end - gap } else { w };
        let mut rows = vec![Vec::new()];
        let mut x = 0;
        for (i, chip) in self.chips.iter().enumerate().filter(|(_, c)| !c.at_end()) {
            let mut need = chip.width(form, text, t).min(w);
            // A long name is cut to leave the arrows in its row.
            if chip.act == Act::Dictionary && need > beside && beside >= t.mm(LEAST_NAME_MM) {
                need = beside;
            }
            let into = chip.act == Act::Target && x > 0;
            let before = if x == 0 { 0 } else { if into { t.mm(INTO_MM) } else { gap } };
            if x + before + need > w {
                rows.push(vec![(i, 0, need)]);
                x = need;
            } else {
                rows.last_mut().expect("a row").push((i, x + before, need));
                x += before + need;
            }
        }
        if end > 0 && x > beside {
            rows.push(Vec::new());
        }
        rows
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<FootEvent> {
        let mut event = None;
        for chip in &mut self.chips {
            match chip.press.on_gesture(g, chip.rect) {
                Some(PressEvent::LongPress) if chip.act == Act::Dictionary => {
                    chip.press = Press::default();
                    event = Some(FootEvent::Held);
                }
                Some(PressEvent::Tap | PressEvent::LongPressEnd) => event = Some(FootEvent::Tapped(chip.act)),
                _ => {}
            }
        }
        if let Some(turns) = &self.turns {
            let ways = [(turns.back, -1), (turns.on, 1)];
            for ((press, area), (open, way)) in self.presses.iter_mut().zip(self.arrows).zip(ways) {
                let area = if open { area } else { Rect::default() };
                if matches!(press.on_gesture(g, area), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                    event = Some(FootEvent::Turn(way));
                }
            }
        }
        event
    }

    /// Which arrow is held down.
    pub fn turning(&self) -> [bool; 2] {
        [self.presses[0].is_down(), self.presses[1].is_down()]
    }

    pub fn draw(&self, cx: &mut DrawCx, counted: bool) {
        let t = cx.theme;
        self.chips.iter().for_each(|chip| chip.draw(cx));
        if !self.into.is_empty() {
            cx.icon(Icon::ArrowRight, self.into, t.sizes.icon_small, INK);
        }
        if !self.note.is_empty() {
            cx.label(&self.note, t.text.detail, INK_SOFT, self.note_rect, HAlign::Left);
        }
        let Some(turns) = &self.turns else { return };
        let arrows = [(Icon::ChevronLeft, turns.back), (Icon::ChevronRight, turns.on)];
        for (((icon, open), area), press) in arrows.into_iter().zip(self.arrows).zip(&self.presses) {
            let (fill, down) = (fill(area, t), press.is_down());
            cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, if down { INK_FILL } else { BAR });
            if down {
                cx.hint(fill, RefreshMode::Fast);
            }
            let ink = if down { PAPER } else { [INK_OFF, INK][usize::from(open)] };
            cx.icon(icon, fill, t.sizes.icon_small, ink);
        }
        if counted {
            cx.label(&turns.count, t.text.detail, INK, self.count, HAlign::Center);
        }
    }
}

#[cfg(test)]
impl Foot {
    /// Everything drawn that takes a tap.
    pub fn buttons(&self, t: &Theme) -> Vec<Rect> {
        let mut all: Vec<Rect> = self.chips.iter().map(|c| fill(c.rect, t)).collect();
        if self.turns.is_some() {
            all.extend(self.arrows.map(|a| fill(a, t)));
        }
        all
    }
    /// The text beside them.
    pub fn texts(&self) -> Vec<Rect> {
        [self.count, self.note_rect].into_iter().filter(|r| !r.is_empty()).collect()
    }
    pub fn acts(&self) -> Vec<Act> {
        self.chips.iter().map(|c| c.act).collect()
    }
    /// Where a button is, when it's there.
    pub fn rect(&self, act: Act) -> Option<Rect> {
        self.chips.iter().find(|c| c.act == act).map(|c| c.rect)
    }
    pub fn label(&self, act: Act) -> Option<&str> {
        let chip = self.chips.iter().find(|c| c.act == act)?;
        Some(&chip.labels[chip.form.min(chip.labels.len() - 1)])
    }
    /// The arrows back and on, when they show.
    pub fn arrows(&self) -> Option<[Rect; 2]> {
        self.turns.is_some().then_some(self.arrows)
    }
    pub fn turns(&self) -> Option<&Turns> {
        self.turns.as_ref()
    }
    pub fn note(&self) -> &str {
        &self.note
    }
}
