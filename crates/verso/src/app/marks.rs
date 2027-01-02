//! What a finger is on shows it, until the result does.
//!
//! While a frame draws, its screen says what in it can be tapped
//! (`ui/press.rs`). A finger that comes down on one of those marks its pixels
//! on the canvas as it is, and the mark goes to the panel as a frame of its
//! own, before anything else (`mark_frame`). After a tap the mark stays until
//! the frame with the result, which replaces it. That frame waits until the
//! mark can be seen (`Marks::time`); the action itself never does. With no
//! result, or once the finger moves away, the pixels under the mark come back.
//!
//! A slow action (`Screen::tap_pending`) keeps its mark. For `BUSY_AFTER` the
//! picture stays as it was too, so nothing shows between the mark and the
//! result; then the screen may say that it is busy, and the mark is drawn
//! again on whatever still has the button. A touch on something else shows at
//! once all the same, and what comes of it doesn't wait for the slow one.

use std::time::{Duration, Instant};

use super::App;
use crate::geom::{Point, Rect};
use crate::gfx::Canvas;
use crate::platform::{RefreshMode, Update};
use crate::ui::gesture::Gesture;
use crate::ui::press::{Held, Target};

/// How long a mark stands before the result may replace it: about as long as
/// the panel takes to show it.
pub const MARK_TIME: Duration = Duration::from_millis(100);

/// How long a tap may take before the screen says that it is busy.
pub const BUSY_AFTER: Duration = Duration::from_secs(1);

/// How things were before a gesture.
pub(super) struct Before {
    pub redraw: bool,
    pub pending: bool,
    pub toast: bool,
}

#[derive(Default)]
pub(super) struct Marks {
    /// What can be tapped in the frame on the panel, the topmost last.
    pub targets: Vec<Target>,
    /// Under the finger.
    finger: Option<Mark>,
    /// Tapped, and the result isn't on the panel yet. Never one over another.
    tapped: Vec<Mark>,
    /// Answered, and the next frame draws over them.
    leaving: Vec<Mark>,
    /// Changes of marks, to go out before any other frame.
    queue: Vec<Update>,
    /// How long a mark stands at least. Zero until `App::set_mark_time`.
    pub time: Duration,
    /// The frame just made was only marks.
    pub alone: bool,
    /// The frame just made replaces a mark.
    answered: bool,
    /// This touch is a second tap on what still waits, or falls on a screen
    /// that isn't on the panel yet: nobody gets it, unless it is a swipe.
    pub swallowed: bool,
    /// The picture is of what was there before the screen on top.
    pub outdated: bool,
}

struct Mark {
    target: Target,
    area: Rect,
    /// The pixels of `area` without it.
    under: Vec<u8>,
    /// When it went to the panel.
    sent: Option<Instant>,
    /// When it was tapped, while its action is still to be done.
    pending: Option<Instant>,
    /// Something else was touched since: the picture no longer waits for it.
    passed: bool,
    /// Held long, which did nothing: the finger may move about on it.
    held_long: bool,
    /// A message was up before the tap, so it isn't the answer.
    said: bool,
}

impl Mark {
    /// Marks `target`, one of `targets`, but not what lies over it.
    fn new(target: Target, targets: &[Target], canvas: &mut Canvas) -> Option<Self> {
        let area = target.area(canvas.bounds());
        if area.is_empty() {
            return None;
        }
        let under = canvas.take_copy(area);
        let over = target.covers(targets).filter_map(|rect| rect.intersect(&area));
        let over: Vec<_> = over.map(|rect| (rect, canvas.take_copy(rect))).collect();
        target.mark(canvas);
        over.iter().for_each(|(rect, pixels)| canvas.put_back(*rect, pixels));
        Some(Self { target, area, under, sent: None, pending: None, passed: false, held_long: false, said: false })
    }
}

impl Marks {
    /// Forgets everything: another picture takes the whole screen.
    pub fn clear(&mut self) {
        *self = Self { time: self.time, swallowed: self.swallowed, ..Self::default() };
    }

    /// `clear`, and `canvas` is as if nothing had been marked.
    pub fn wipe(&mut self, canvas: &mut Canvas) {
        for mark in self.finger.iter().chain(&self.tapped).chain(&self.leaving) {
            canvas.put_back(mark.area, &mark.under);
        }
        self.clear();
    }

    /// Where marks are.
    pub fn areas(&self) -> impl Iterator<Item = Rect> {
        self.finger.iter().chain(&self.tapped).map(|m| m.area)
    }

    /// When the frame that waits for a mark to be seen may go out.
    pub fn holds_until(&self) -> Option<Instant> {
        let now = Instant::now();
        let until = self.tapped.iter().map(|m| m.sent.map_or(now, |sent| sent + self.time)).max()?;
        (!self.queue.is_empty() || now < until).then_some(until)
    }

    pub fn is_waiting(&self) -> bool {
        !self.tapped.is_empty() || !self.queue.is_empty()
    }

    /// The marks went to the panel.
    pub fn sent(&mut self, now: Instant) {
        for mark in self.finger.iter_mut().chain(&mut self.tapped) {
            mark.sent.get_or_insert(now);
        }
    }

    /// After drawing on a canvas that kept what was on it: what was answered
    /// goes, as nothing else draws there.
    pub fn uncover(&mut self, canvas: &mut Canvas) {
        for mark in self.leaving.drain(..) {
            canvas.put_back(mark.area, &mark.under);
        }
    }

    /// Marks again what a new frame drew unmarked. What the frame no longer
    /// has loses its mark, unless the frame `kept` the picture it is on.
    pub fn draw_again(&mut self, canvas: &mut Canvas, kept: bool) {
        self.leaving.clear();
        self.outdated = false;
        let targets = &self.targets;
        let mut again = |old: Mark| match targets.iter().rev().find(|t| t.hits == old.target.hits) {
            Some(target) => {
                let Mark { target, area, under, .. } = Mark::new(target.clone(), targets, canvas)?;
                Some(Mark { target, area, under, ..old })
            }
            None => kept.then_some(old),
        };
        self.tapped = std::mem::take(&mut self.tapped).into_iter().filter_map(&mut again).collect();
        self.finger = self.finger.take().and_then(again);
    }

    /// Something else is touched: the picture waits for no slow action now.
    fn pass(&mut self) {
        self.tapped.iter_mut().for_each(|m| m.passed = true);
    }
}

impl App {
    /// The next frame that isn't only a mark: a tap's result.
    #[cfg(test)]
    pub fn answer_frame(&mut self) -> Vec<Update> {
        loop {
            let updates = self.frame();
            if !self.only_marked() {
                return updates;
            }
        }
    }

    pub fn set_mark_time(&mut self, time: Duration) {
        self.marks.time = time;
    }

    /// True after a frame that only marked something, or took a mark away.
    pub fn only_marked(&self) -> bool {
        self.marks.alone
    }

    /// True once when the frame just made replaces a mark: it goes to the
    /// panel after the mark is on it.
    pub fn take_answered(&mut self) -> bool {
        std::mem::take(&mut self.marks.answered)
    }

    /// Where a finger that slides a little still taps what it is on
    /// (`GestureDetector::hold_on`).
    pub fn button_under_finger(&self) -> Vec<Rect> {
        self.marks
            .finger
            .as_ref()
            .filter(|m| !matches!(m.target.held, Held::Drags | Held::Follows))
            .map(|m| m.target.touch_areas())
            .unwrap_or_default()
    }

    /// Whether what is under the finger follows it at once
    /// (`GestureDetector::drag_soon`).
    pub fn follows_finger(&self) -> bool {
        self.marks.finger.as_ref().is_some_and(|m| m.target.held == Held::Follows)
    }

    /// Whether a mark waits to go to the panel, so nothing else should be
    /// handled first.
    pub fn has_new_mark(&self) -> bool {
        !self.marks.queue.is_empty()
    }

    /// A gesture's part before its screen gets it: true when nobody does.
    pub(super) fn mark_before(&mut self, g: &Gesture) -> bool {
        if self.marks.swallowed && !matches!(g, Gesture::Down(_)) {
            self.marks.swallowed = !g.ends_touch();
            // One over a row that waits still turns the page.
            if !matches!(g, Gesture::Swipe { .. }) {
                return true;
            }
        }
        match *g {
            Gesture::Down(p) => {
                self.marks.swallowed = false;
                self.press(p)
            }
            Gesture::Move(_) | Gesture::Swipe { .. } | Gesture::Cancel(_) => {
                self.marks.pass();
                // What follows the finger keeps it until it is drawn dragged.
                let stays = |m: &Mark| match *g {
                    Gesture::Move(p) => m.target.held == Held::Follows || m.held_long && m.target.is_hit(p),
                    _ => false,
                };
                if let Some(mark) = self.marks.finger.take_if(|m| !stays(m)) {
                    self.lift(mark);
                }
                false
            }
            Gesture::Tap(_) | Gesture::LongPress(_) | Gesture::End(_) => false,
        }
    }

    /// And its part after.
    pub(super) fn mark_after(&mut self, g: &Gesture, before: &Before) {
        // Tapped while something else was on its way, it isn't waited for.
        let pending = (!before.pending && self.tap_pending()).then(Instant::now);
        // While something is, the touch may show what came of it.
        let quiet = !before.redraw && !before.pending;
        let Some(mark) = &mut self.marks.finger else { return };
        let held = mark.target.held;
        match g {
            // The mark is all that a touch changes: no need to draw the rest.
            Gesture::Down(_) if quiet && held == Held::Once && self.forced.is_empty() => self.needs_redraw = false,
            // A hold that did something ends like a tap, before the finger lifts.
            Gesture::LongPress(_) if held == Held::Repeats || !self.needs_redraw => {
                mark.held_long = !matches!(held, Held::Drags | Held::Follows);
            }
            Gesture::Move(_) if held == Held::Follows && !self.needs_redraw => {
                if let Some(mark) = self.marks.finger.take() {
                    self.lift(mark);
                }
            }
            Gesture::Move(_) if held != Held::Follows => {}
            Gesture::Tap(_) | Gesture::End(_) | Gesture::LongPress(_) | Gesture::Move(_) => {
                self.marks.pass();
                let mark = self.marks.finger.take();
                let tapped =
                    mark.map(|m| Mark { pending: m.pending.or(pending), passed: false, said: before.toast, ..m });
                self.marks.tapped.extend(tapped);
            }
            _ => {}
        }
    }

    /// A finger came down at `p`: true if nobody is to get this touch.
    fn press(&mut self, p: Point) -> bool {
        if let Some(mark) = self.marks.finger.take() {
            self.lift(mark);
        }
        if self.marks.outdated && !self.marks.tapped.is_empty() && self.dark_pending.is_none() && !self.keeps_picture()
        {
            // It would do something on a screen that nobody has seen yet.
            self.marks.pass();
            self.marks.swallowed = true;
            return true;
        }
        if let Some(i) = self.marks.tapped.iter().position(|m| m.target.is_at(&self.marks.targets, p)) {
            let mark = &self.marks.tapped[i];
            let counts = mark.target.held == Held::Repeats && self.is_answered(mark)
                || self.stack.last().is_some_and(|s| s.awaits_second_tap());
            if counts {
                self.marks.finger = Some(self.marks.tapped.remove(i));
            }
            self.marks.swallowed = !counts;
            return !counts;
        }
        // The screen on top isn't the one in the picture.
        if self.keeps_picture() {
            return false;
        }
        let Some(target) = Target::at(&self.marks.targets, p).cloned() else {
            // It can be a slider, which moves at once.
            self.marks.pass();
            return false;
        };
        let area = target.area(self.canvas.bounds());
        for under in self.marks.tapped.extract_if(.., |m| m.area.intersect(&area).is_some()).collect::<Vec<_>>() {
            self.lift(under);
        }
        if let Some(mark) = Mark::new(target, &self.marks.targets, &mut self.canvas) {
            self.diff.commit_area(&self.canvas, mark.area);
            let changes = mark.target.changes(self.canvas.bounds());
            self.marks.queue.extend(changes.into_iter().map(|rect| Update { rect, mode: RefreshMode::Fast }));
            self.marks.finger = Some(mark);
        }
        false
    }

    /// Takes `mark` away without a new frame.
    fn lift(&mut self, mark: Mark) {
        let area = mark.area;
        self.canvas.put_back(area, &mark.under);
        self.diff.commit_area(&self.canvas, area);
        let within = |rect: &Rect| rect.intersect(&area) == Some(*rect);
        self.marks.queue.retain(|u| !within(&u.rect));
        if mark.sent.is_some() {
            self.fast_debt.retain(|d| !within(d));
            let changes = mark.target.changes(self.canvas.bounds());
            self.marks.queue.extend(changes.into_iter().map(|rect| Update { rect, mode: RefreshMode::Tidy }));
        }
    }

    /// The canvas shows the screen before the one on top, and nothing over it.
    fn keeps_picture(&self) -> bool {
        let page = self.page_index();
        self.stack.get(page).is_some_and(|s| s.keeps_canvas()) && !self.has_overlays(page)
    }

    /// Whether something tapped is being worked on.
    pub(super) fn tap_pending(&self) -> bool {
        self.dark_pending.is_some()
            || self.stack.last().is_some_and(|s| s.keeps_canvas() || s.turning() || s.tap_pending())
    }

    /// Whether the next frame shows what came of the tap on `mark`: the
    /// result, a message about it, or something else over the screen.
    fn is_answered(&self, mark: &Mark) -> bool {
        let covered = self.drawer.is_some() || self.exit_prompt.is_some() || self.usb_prompt.is_some();
        let told = self.toast.is_some() && !mark.said;
        self.dark_pending.is_none() && (mark.pending.is_none() || told || covered || !self.tap_pending())
    }

    /// Until when no frame goes out, as the result is still on its way.
    pub(super) fn holds_frame(&self) -> Option<Instant> {
        let waits = |m: &Mark| m.pending.filter(|_| !m.passed && !self.is_answered(m));
        // One that is answered doesn't wait for the others.
        let until = self.marks.tapped.iter().map(waits).min()?? + BUSY_AFTER;
        (self.needs_redraw && Instant::now() < until).then_some(until)
    }

    /// The marks' own frame if there is one: `None` when the app draws its
    /// next one as usual. An empty one holds that frame back until the mark
    /// can be seen.
    pub(super) fn mark_frame(&mut self) -> Option<Vec<Update>> {
        self.marks.alone = false;
        self.marks.answered = false;
        if self.marks.queue.is_empty() {
            if self.marks.holds_until().is_some() {
                return Some(Vec::new());
            }
            let tapped = std::mem::take(&mut self.marks.tapped);
            let (answered, waiting): (Vec<_>, Vec<_>) = tapped.into_iter().partition(|m| self.is_answered(m));
            self.marks.tapped = waiting;
            if answered.is_empty() {
                return None;
            }
            self.marks.answered = true;
            if self.needs_redraw && !self.keeps_picture() {
                self.marks.leaving = answered;
                return None;
            }
            // Nothing came of them.
            answered.into_iter().for_each(|mark| self.lift(mark));
        }
        let updates = std::mem::take(&mut self.marks.queue);
        self.remember_fast_debt(&updates);
        self.marks.sent(Instant::now());
        self.marks.alone = true;
        Some(updates)
    }
}

#[cfg(test)]
mod tests;
