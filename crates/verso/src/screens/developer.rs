//! Settings → General → Advanced → Developer, in developer mode: keeping the device
//! awake.
//!
//! "Keep awake" shows the device's own setting (`platform::awake`, which
//! `scripts/kindle-awake.sh` sets too), so nothing is saved: it outlives
//! Verso and ends with a restart, or when developer mode goes off.
use crate::geom::Rect;
use crate::gfx::HAlign;
use crate::i18n::L10n;
use crate::platform::awake;
use crate::screens::{Action, EventCx, Screen};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK2, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{Toggle, TopBar};

pub struct DeveloperScreen {
    top: TopBar,
    content: Rect,
    keep_awake: Toggle,
}

impl DeveloperScreen {
    pub fn new(t: &Theme, screen: Rect, l10n: L10n) -> Self {
        let mut top = TopBar::new(l10n.t("developer-title"));
        top.place(screen, t);
        let content = screen.split_top(t.top_bar).1.inset(t.margin);
        let mut this = Self { top, content, keep_awake: Toggle::new(false) };
        this.read_keep_awake();
        this
    }

    fn read_keep_awake(&mut self) {
        let on = awake::kept_awake().inspect_err(|e| log::warn!("reading keep-awake: {e:#}"));
        self.keep_awake.enabled = on.is_ok();
        self.keep_awake.on = on.unwrap_or(false);
    }
}

impl Screen for DeveloperScreen {
    fn draw(&mut self, cx: &mut DrawCx) {
        self.top.draw(cx);
        let c = self.content;
        let dev = crate::platform::device_name();
        let note = cx.l10n.fmt("developer-keep-awake-note", &[("device", dev.into())]);
        switch_row(cx, &mut self.keep_awake, (&cx.l10n.t("developer-keep-awake"), &note), c.x, c.y, c.w);
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let before = self.visual_state();
        let action = self.gesture(g, cx);
        if !matches!(g, Gesture::Move(_)) || !matches!(action, Action::None) || self.visual_state() != before {
            cx.redraw();
        }
        action
    }
}

impl DeveloperScreen {
    /// What shows pressed or on: the back arrow and the switch. The
    /// switch's own press draws nothing, so holding it isn't visual.
    fn visual_state(&self) -> (bool, bool) {
        (self.top.is_pressed(), self.keep_awake.on)
    }

    fn gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        if self.top.on_gesture(&g) {
            return Action::Pop;
        }
        if let Some(on) = self.keep_awake.on_gesture(&g)
            && let Err(e) = awake::keep_awake(on)
        {
            log::error!("setting keep-awake: {e:#}");
            cx.toast_error(cx.l10n.t("developer-keep-awake-error"));
            self.read_keep_awake();
        }
        Action::None
    }
}

/// A switch row in a column `w` wide from `x`: its label beside the toggle
/// (on two lines when it needs them) and a note below. Places the toggle.
fn switch_row(cx: &mut DrawCx, toggle: &mut Toggle, (label, note): (&str, &str), x: i32, y: i32, w: i32) {
    let t = cx.theme;
    let label_w = w - Toggle::size(t).0 - t.mm(3.0);
    // The note starts just below the label, as under a one-line label.
    let top = if cx.text.width(label, t.body) <= label_w as f32 {
        cx.line(label, t.body, Rect::new(x, y, label_w, t.mm(6.0)), HAlign::Left);
        y + t.mm(6.0)
    } else {
        let h = cx.text.measure(label, t.body, Some(label_w as f32)).1.ceil() as i32;
        cx.paragraph(label, t.body, Rect::new(x, y + t.mm(1.0), label_w, h), HAlign::Left);
        y + t.mm(1.5) + h
    };
    toggle.place(x + w, y + t.mm(3.0), t);
    toggle.draw(cx);
    let style = t.small.gray(INK2);
    let note_h = cx.text.measure(note, style, Some(w as f32)).1.ceil() as i32;
    cx.paragraph(note, style, Rect::new(x, top, w, note_h), HAlign::Left);
}
