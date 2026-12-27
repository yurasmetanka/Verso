//! The daily goal as its two places set it: Reading Stats' panel and
//! Settings. Each kind (time or pages) keeps its own value. A tap saves at
//! once; a held button repeats on screen and saves when it lifts.

use std::time::Instant;

use super::words::{duration, grouped};
use crate::geom::Rect;
use crate::gfx::{Family, TextStyle, Weight};
use crate::i18n::L10n;
use crate::stats::aggregate::{Goal, Measure};
use crate::store::{GoalKind, MAX_DAILY_GOAL_MINS, MAX_DAILY_GOAL_PAGES, Settings, Store};
use crate::ui::gesture::Gesture;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{SideLabel, Step, Stepper};

/// Minutes between the time goals − and + pick.
const GOAL_STEP: u32 = 15;
/// Where the page goal's steps grow: 5 up to 50, 10 up to 200, then 50.
const PAGE_GOAL_GRID: [u32; 3] = [50, 200, MAX_DAILY_GOAL_PAGES];

/// What a touch chose, to save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalPick {
    Kind(GoalKind),
    Value,
}

pub struct GoalControl {
    pub kind: GoalKind,
    mins: u32,
    pages: u32,
    pub steps: Stepper,
    /// Steps of a held button that aren't saved yet.
    unsaved: bool,
}

impl GoalControl {
    pub const KINDS: [GoalKind; 2] = [GoalKind::Time, GoalKind::Pages];

    pub fn new(settings: &Settings) -> Self {
        // `draw` gives the signs their size; a screen may draw its own.
        let sign =
            |text: &str| SideLabel { text: text.into(), style: TextStyle::new(14.0, Weight::SemiBold, Family::Sans) };
        let mut s = Self {
            kind: settings.daily_goal_kind,
            mins: settings.daily_reading_goal_mins,
            pages: settings.daily_reading_goal_pages,
            steps: Stepper::new(sign("−"), sign("+"), ""),
            unsaved: false,
        };
        s.sync();
        s
    }

    /// Takes in what is saved, unless a held button is still changing it.
    pub fn reload(&mut self, settings: &Settings) {
        if !self.unsaved {
            self.kind = settings.daily_goal_kind;
            (self.mins, self.pages) = (settings.daily_reading_goal_mins, settings.daily_reading_goal_pages);
            self.sync();
        }
    }

    /// The value of the kind that counts; 0 is off.
    pub fn value(&self) -> u32 {
        match self.kind {
            GoalKind::Time => self.mins,
            GoalKind::Pages => self.pages,
        }
    }

    pub fn goal(&self) -> Goal {
        Goal::from_kind(Measure::from(self.kind), u64::from(self.value()))
    }

    pub fn label(&self, l10n: L10n) -> String {
        goal_label(self.kind, self.value(), l10n)
    }

    pub fn is_unsaved(&self) -> bool {
        self.unsaved
    }

    /// Counts `kind` from now on; the other kind keeps its value.
    pub fn choose(&mut self, kind: GoalKind) -> Option<GoalPick> {
        if self.kind == kind {
            return None;
        }
        self.kind = kind;
        self.sync();
        Some(GoalPick::Kind(kind))
    }

    /// What − and + did: a value to save once the finger is up.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<GoalPick> {
        if let Some(step) = self.steps.on_gesture(g) {
            self.step(step);
        }
        self.lifted()
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.steps.deadline()
    }

    /// Repeats a held button. Whether the value changed.
    pub fn on_tick(&mut self, now: Instant) -> bool {
        let step = self.steps.on_tick(now);
        if let Some(step) = step {
            self.step(step);
        }
        step.is_some()
    }

    fn lifted(&self) -> Option<GoalPick> {
        (self.unsaved && self.steps.deadline().is_none()).then_some(GoalPick::Value)
    }

    fn step(&mut self, step: Step) {
        let stepped = stepped_goal(self.kind, self.value(), step);
        self.unsaved |= stepped != self.value();
        match self.kind {
            GoalKind::Time => self.mins = stepped,
            GoalKind::Pages => self.pages = stepped,
        }
        self.sync();
    }

    fn sync(&mut self) {
        let value = self.value();
        (self.steps.can_less, self.steps.can_more) = (value > 0, value < max_goal(self.kind));
    }

    /// Saves what `pick` changed: each kind only its own field.
    pub fn save(&mut self, pick: GoalPick, store: &Store) -> anyhow::Result<()> {
        let (kind, value) = (self.kind, self.value());
        let saved = store.update_settings(|s| match (pick, kind) {
            (GoalPick::Kind(kind), _) => s.daily_goal_kind = kind,
            (GoalPick::Value, GoalKind::Time) => s.daily_reading_goal_mins = value,
            (GoalPick::Value, GoalKind::Pages) => s.daily_reading_goal_pages = value,
        });
        if pick == GoalPick::Value {
            self.unsaved = false;
        }
        saved.map(|_| ())
    }

    /// Saves the steps of a button still held: the page is going away.
    pub fn save_held(&mut self, store: &Store) -> anyhow::Result<()> {
        if self.unsaved { self.save(GoalPick::Value, store) } else { Ok(()) }
    }

    /// The control as Settings shows it: a stepper in `rect`.
    pub fn draw(&mut self, cx: &mut DrawCx, rect: Rect) {
        let t = cx.theme;
        self.steps.less.style = t.heading;
        self.steps.more.style = t.heading;
        self.steps.value = self.label(cx.l10n);
        self.steps.place(rect, t.mm(16.0));
        self.steps.draw(cx);
    }
}

/// The longest goal of a kind.
fn max_goal(kind: GoalKind) -> u32 {
    match kind {
        GoalKind::Time => MAX_DAILY_GOAL_MINS,
        GoalKind::Pages => MAX_DAILY_GOAL_PAGES,
    }
}

/// `Off`, `45 min`, `1 h`, `1 h 15 min`, or `50 pages`, `1,000 pages`.
pub(super) fn goal_label(kind: GoalKind, goal: u32, l10n: L10n) -> String {
    if goal == 0 {
        return l10n.t("switch-off").into_owned();
    }
    match kind {
        GoalKind::Time => duration(u64::from(goal) * 60, l10n),
        GoalKind::Pages => l10n.fmt(
            "stats-goal-pages-label",
            &[("count", goal.into()), ("formatted", grouped(u64::from(goal), l10n).into())],
        ),
    }
}

/// The goal a step leads to, in the kind it shows: the grid's next value that
/// way, from Off to the most. The page grid is 5 up to 50, 10 up to 200, then
/// 50.
pub(super) fn stepped_goal(kind: GoalKind, goal: u32, step: Step) -> u32 {
    let goal = goal.min(max_goal(kind));
    match (kind, step) {
        (GoalKind::Time, Step::Less) => goal.saturating_sub(1) / GOAL_STEP * GOAL_STEP,
        (GoalKind::Time, Step::More) => (goal / GOAL_STEP * GOAL_STEP + GOAL_STEP).min(MAX_DAILY_GOAL_MINS),
        (GoalKind::Pages, Step::Less) => {
            let step_at = |at: u32| match at {
                0..=50 => 5,
                51..=200 => 10,
                _ => 50,
            };
            let below = goal.saturating_sub(1);
            below / step_at(below) * step_at(below)
        }
        (GoalKind::Pages, Step::More) => {
            let steps = [5, 10, 50];
            let from = PAGE_GOAL_GRID.iter().position(|&top| goal < top).unwrap_or(PAGE_GOAL_GRID.len() - 1);
            let step = steps[from.min(steps.len() - 1)];
            (goal / step * step + step).min(MAX_DAILY_GOAL_PAGES)
        }
    }
}
