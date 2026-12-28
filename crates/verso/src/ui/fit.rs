//! The shared check behind `screens/fit_tests.rs`: every sheet fits every
//! screen. Each screen module builds its sheets in their fullest state in a
//! `#[cfg(test)] fn fit_samples` and describes each one as `Parts`; the sweep
//! runs `check` on every sample at every size in `SCREENS`. `crowded` checks
//! that buttons keep apart (`Fills`), in a sweep of its own beside it.

use crate::geom::Rect;
use crate::gfx::{Canvas, IconRenderer, TextRenderer, TextStyle};
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;

/// Both orientations of the Paperwhite (300 dpi) and of a 6" 167 dpi Kindle,
/// as (width, height, dpi).
pub const SCREENS: [(i32, i32, u32); 4] = [(1272, 1696, 300), (1696, 1272, 300), (600, 800, 167), (800, 600, 167)];

/// One sheet as `check` sees it.
pub struct Parts {
    pub name: &'static str,
    pub panel: Rect,
    /// Touch targets: buttons, rows, sliders.
    pub buttons: Vec<Rect>,
    /// Text areas, each with the height its text needs.
    pub bodies: Vec<(Rect, i32)>,
    pub keyboard: Option<Rect>,
    /// The title's one-line area and the width its text needs.
    pub title: Option<(Rect, i32)>,
}

impl Parts {
    pub fn new(name: &'static str, panel: Rect, buttons: impl IntoIterator<Item = Rect>) -> Self {
        Self { name, panel, buttons: buttons.into_iter().collect(), bodies: Vec::new(), keyboard: None, title: None }
    }

    pub fn body(mut self, rect: Rect, needed: i32) -> Self {
        self.bodies.push((rect, needed));
        self
    }

    pub fn title(mut self, rect: Rect, needed: i32) -> Self {
        self.title = Some((rect, needed));
        self
    }

    pub fn keyboard(mut self, rect: Rect) -> Self {
        self.keyboard = Some(rect);
        self
    }
}

/// The height `text` needs in `style`, wrapped at `width`.
pub fn text_h(text: &mut TextRenderer, s: &str, style: TextStyle, width: i32) -> i32 {
    text.measure(s, style, Some(width as f32)).1.ceil() as i32
}

/// What doesn't fit, one line per broken rule; empty when everything does.
pub fn check(t: &Theme, screen: Rect, p: &Parts) -> Vec<String> {
    let mut errors = Vec::new();
    let mut fail = |what: String| errors.push(format!("{} at {}x{}: {what}", p.name, screen.w, screen.h));
    if !screen.contains_rect(&p.panel) {
        fail(format!("panel {:?} leaves the screen", p.panel));
    }
    let margins = Rect { x: screen.x + t.margin, w: screen.w - 2 * t.margin, ..screen };
    let keyboard_y = p.keyboard.map_or(i32::MAX, |k| k.y);
    for (i, b) in p.buttons.iter().enumerate() {
        if !p.panel.contains_rect(b) || !margins.contains_rect(b) {
            fail(format!("button {b:?} leaves the panel {:?} or the margins", p.panel));
        }
        if b.h < t.target {
            fail(format!("button {b:?} is lower than a touch target ({})", t.target));
        }
        if b.bottom() > keyboard_y {
            fail(format!("button {b:?} runs under the keyboard at {keyboard_y}"));
        }
        if let Some(other) = p.buttons[i + 1..].iter().find(|o| o.intersect(b).is_some()) {
            fail(format!("buttons {b:?} and {other:?} overlap"));
        }
    }
    if let Some((rect, needed)) = p.title
        && needed > rect.w
    {
        fail(format!("title needs {needed} px, its line {rect:?} has {}", rect.w));
    }
    for &(body, needed) in &p.bodies {
        let text = Rect { h: needed, ..body };
        if needed > body.h {
            fail(format!("text needs {needed} px, its area {body:?} has {}", body.h));
        }
        if !p.panel.contains_rect(&text) || text.bottom() > keyboard_y {
            fail(format!("text {text:?} leaves the panel {:?} or runs under the keyboard", p.panel));
        }
        if let Some(b) = p.buttons.iter().find(|b| b.intersect(&text).is_some()) {
            fail(format!("text {text:?} runs under button {b:?}"));
        }
    }
    errors
}

/// All that takes a tap on one screen, as it is drawn, and the text beside it.
pub struct Fills {
    pub name: String,
    pub buttons: Vec<Rect>,
    pub texts: Vec<Rect>,
}

/// What takes a tap on a page as `draw` draws it: the fills with a button's
/// corners, without what a panel covers and what is drawn on a button.
pub fn drawn(name: &str, t: &Theme, screen: Rect, draw: impl FnOnce(&mut DrawCx)) -> Fills {
    let mut canvas = Canvas::new(screen.w as u32, screen.h as u32);
    let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), Vec::new());
    draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, t, &mut hints));
    let mut buttons: Vec<Rect> = Vec::new();
    for (rect, radius) in canvas.rounded {
        if radius == t.sizes.radius_tile as f32 && !buttons.iter().any(|button| button.contains_rect(&rect)) {
            buttons.push(rect);
        }
    }
    Fills { name: name.into(), buttons, texts: Vec::new() }
}

/// The buttons that touch or nearly do, one line for each pair: between two
/// of them, and between one and the text next to it, is `sizes.gap`, across
/// or down.
pub fn crowded(t: &Theme, screen: Rect, fills: &Fills) -> Vec<String> {
    let mut errors = Vec::new();
    let mut fail = |what: String| errors.push(format!("{} at {}x{}: {what}", fills.name, screen.w, screen.h));
    // Clear of it on one of the four sides.
    let apart = |a: &Rect, b: &Rect| (b.x - a.right()).max(a.x - b.right()).max(b.y - a.bottom()).max(a.y - b.bottom());
    for (i, a) in fills.buttons.iter().enumerate() {
        if a.is_empty() || !screen.contains_rect(a) {
            fail(format!("button {a:?} isn't on the screen"));
        }
        for b in fills.buttons[i + 1..].iter().chain(&fills.texts) {
            if apart(a, b) < t.sizes.gap {
                fail(format!("{a:?} and {b:?} are {} apart, not {}", apart(a, b), t.sizes.gap));
            }
        }
    }
    errors
}
