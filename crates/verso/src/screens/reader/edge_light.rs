//! Changing the light while reading: hold a finger on the page's left or right
//! edge, and slide it up or down.
//!
//! - **The hold** is shorter than a long-press, so it has a timer of its own
//!   (`light_tick`), started by `arm_light` on a touch that nothing on the page
//!   has claimed. A finger that moves or lifts before it is an ordinary touch.
//!   When it fires, the page sees its touch cancelled and the rest is the
//!   slide's.
//! - **The slide** sends the app levels up or down (`Action::SlideLight`) as
//!   far as the finger moved since the last one; the app has the levels, and
//!   the next draw shows them. It saves them when the finger lifts.
//! - **The pop-up** (`LightPopup`) stays for `LINGER` after a touch on the edge
//!   or on it. Any other touch does what it always does, and the pop-up goes
//!   as that touch ends. However it goes, the page under it is refreshed as a
//!   turn would, which takes the traces of its gray and black with it.
use super::*;
use crate::geom::Point;
use crate::ui::widget::LightState;
use crate::ui::widgets::LightPopup;

/// How much of the page at each side is the edge.
const EDGE_MM: f32 = 8.0;
const HOLD: Duration = Duration::from_millis(300);
/// How long the pop-up stays once the finger lifts.
const LINGER: Duration = Duration::from_millis(2500);
/// How far past a level, in levels, the finger moves on before the light
/// follows. More than a half, so one resting between two doesn't flicker.
const NEXT_LEVEL: f32 = 0.75;

#[derive(Clone, Copy, Debug)]
enum Touch {
    /// On the edge, from `at`: a slide if it is still there when `due`.
    Edge { at: Point, due: Instant },
    /// Sliding since the hold at `from` (y), `moved` levels up so far.
    Slide { from: i32, moved: i32 },
    /// On the pop-up.
    Popup,
}

#[derive(Default)]
pub(super) struct EdgeLight {
    /// The light as last drawn; None without one, and then the edge does
    /// nothing of its own.
    pub light: Option<LightState>,
    touch: Option<Touch>,
    popup: Option<LightPopup>,
    /// When the pop-up goes; None while a finger is on it or on the edge.
    until: Option<Instant>,
}

impl EdgeLight {
    pub fn shown(&self) -> bool {
        self.popup.is_some()
    }

    pub fn sliding(&self) -> bool {
        matches!(self.touch, Some(Touch::Slide { .. }))
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        if let Some(popup) = &self.popup {
            popup.draw(cx);
            cx.cover_touches(popup.bounds());
        }
    }

    pub fn deadline(&self) -> Option<Instant> {
        match self.touch {
            Some(Touch::Edge { due, .. }) => Some(due),
            _ => self.until,
        }
    }

    /// Ends a hold or slide and forgets the pop-up. Where it was, for a page
    /// that stays on screen to be cleaned there (`Reader::close_light`).
    pub fn close(&mut self) -> Option<Rect> {
        (self.touch, self.until) = (None, None);
        self.popup.take().map(|popup| popup.bounds())
    }
}

impl Reader {
    pub(super) fn page_edge(&self, p: Point, t: &Theme) -> Option<Side> {
        let edge = t.mm(EDGE_MM);
        let side = match p.x {
            x if x < self.screen.x + edge => Side::Left,
            x if x >= self.screen.right() - edge => Side::Right,
            _ => return None,
        };
        (!self.on_footer(p, t) && !self.on_bookmark_corner(p, t)).then_some(side)
    }

    /// A finger came down at `p`, on nothing over the page.
    pub(super) fn arm_light(&mut self, p: Point, cx: &EventCx) {
        let free = self.shown.is_some()
            && self.plain_reading()
            && !self.card_visible()
            && !self.selection.active()
            && !self.selection.owns_touch();
        if free && self.edge_light.light.is_some() && self.page_edge(p, cx.theme).is_some() {
            self.edge_light.touch = Some(Touch::Edge { at: p, due: cx.now + HOLD });
            self.edge_light.until = None;
        }
    }

    /// Sees a touch before the page does; None when it is the page's.
    pub(super) fn light_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Option<Action> {
        // A late lift can be reported as the long-press alone: the touch before
        // this one is over all the same.
        if matches!(g, Gesture::Down(_)) && self.edge_light.touch.take().is_some() && self.edge_light.shown() {
            self.edge_light.until = Some(cx.now + LINGER);
        }
        match self.edge_light.touch {
            Some(Touch::Slide { from, moved }) => return Some(self.slide_light(g, from, moved, cx)),
            // It comes up where a thumb turns pages, so a turn that starts on
            // it is still one.
            Some(Touch::Popup) if matches!(g, Gesture::Swipe { dir: Direction::Left | Direction::Right, .. }) => {
                self.close_light(cx);
                return None;
            }
            Some(Touch::Popup) => {
                self.touch_popup(g, cx);
                return Some(Action::None);
            }
            // The timer was late.
            Some(Touch::Edge { at, .. }) if matches!(g, Gesture::LongPress(_)) => {
                self.edge_light.touch = None;
                if self.open_light(at, cx) {
                    return Some(Action::None);
                }
            }
            Some(Touch::Edge { .. }) => self.edge_light.touch = None,
            None => {}
        }
        let popup = self.edge_light.popup.as_ref()?;
        if matches!(g, Gesture::Down(p) if popup.contains(*p)) {
            self.touch_popup(g, cx);
            return Some(Action::None);
        }
        if g.ends_touch() || matches!(g, Gesture::LongPress(_)) {
            self.close_light(cx);
        }
        None
    }

    /// The hold: the pop-up comes up beside the finger at `at`, or stays where
    /// it is on that side. False when the page isn't free for it any more.
    fn open_light(&mut self, at: Point, cx: &mut EventCx) -> bool {
        let (Some(side), Some(light)) = (self.page_edge(at, cx.theme), self.edge_light.light) else { return false };
        if !self.plain_reading() {
            return false;
        }
        if self.pending_turn {
            self.commit_turn(cx);
        }
        // Out of the way first: the end of a touch would close it.
        let mut popup = self.edge_light.popup.take();
        if let Some(other) = popup.take_if(|popup| popup.side() != side) {
            cx.refresh(other.bounds(), RefreshMode::Page);
        }
        let _ = self.gesture(Gesture::Cancel(at), cx);
        self.edge_light.popup = Some(
            popup.unwrap_or_else(|| LightPopup::new(cx.theme, self.screen, side, at.y, light.light.warmth.is_some())),
        );
        self.edge_light.touch = Some(Touch::Slide { from: at.y, moved: 0 });
        self.edge_light.until = None;
        cx.redraw();
        true
    }

    fn slide_light(&mut self, g: &Gesture, from: i32, moved: i32, cx: &mut EventCx) -> Action {
        let state = &mut self.edge_light;
        let (Some(popup), Some(light)) = (&mut state.popup, state.light) else {
            state.touch = None;
            return Action::None;
        };
        let up = match g {
            // The app cancels a touch at no real place, as the cover closes.
            Gesture::LongPress(_) | Gesture::Cancel(_) => moved,
            _ => levels_up((from - g.pos().y) as f32 / popup.level_height(light.range), moved),
        };
        let (by, lifted) = (up - moved, g.ends_touch());
        popup.sliding = !lifted && (popup.sliding || by != 0);
        if lifted {
            (state.touch, state.until) = (None, Some(cx.now + LINGER));
            cx.redraw();
        } else {
            state.touch = Some(Touch::Slide { from, moved: up });
        }
        if by == 0 && !lifted {
            return Action::None;
        }
        Action::SlideLight { part: popup.part(), by, lifted }
    }

    fn touch_popup(&mut self, g: &Gesture, cx: &mut EventCx) {
        let state = &mut self.edge_light;
        let lifted = g.ends_touch();
        state.touch = (!lifted).then_some(Touch::Popup);
        state.until = lifted.then(|| cx.now + LINGER);
        if state.popup.as_mut().is_some_and(|popup| popup.on_gesture(g)) {
            cx.redraw();
        }
    }

    pub(super) fn light_tick(&mut self, cx: &mut EventCx) {
        if let Some(Touch::Edge { at, due }) = self.edge_light.touch {
            if cx.now >= due {
                self.edge_light.touch = None;
                if !self.open_light(at, cx) {
                    self.close_light(cx);
                }
            }
        } else if self.edge_light.until.is_some_and(|t| cx.now >= t) {
            self.close_light(cx);
        }
    }

    pub(super) fn close_light(&mut self, cx: &mut EventCx) {
        if let Some(area) = self.edge_light.close() {
            cx.refresh(area, RefreshMode::Page);
        }
    }
}

/// The levels up from the hold for a finger `travel` levels above it, when
/// the light is `moved` up already.
fn levels_up(travel: f32, moved: i32) -> i32 {
    if (travel - moved as f32).abs() < NEXT_LEVEL { moved } else { travel.round() as i32 }
}
