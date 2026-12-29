//! The light's two columns in the Top Drawer, brightness and warmth beside each
//! other.
//!
//! The app holds the levels. They come in with every drawing
//! (`DrawCx::light`), and `+`, `−` and the word Auto go out as a
//! [`LightEvent`]. A device without a light has no columns, one without
//! warmth only the first, and one without a light sensor no word.

use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::screens::LightStep;
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::{DrawCx, LightState};
use crate::ui::widgets::level_column::{LevelColumn, LevelEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightEvent {
    Step(LightStep),
    /// The word Auto: switch auto brightness.
    Auto(bool),
}

pub struct LightColumns {
    l10n: L10n,
    light: Option<LevelColumn>,
    warmth: Option<LevelColumn>,
}

impl LightColumns {
    /// None until `set` says there's a light.
    pub fn new(l10n: L10n) -> Self {
        Self { l10n, light: None, warmth: None }
    }

    pub fn is_shown(&self) -> bool {
        self.light.is_some()
    }

    /// Takes in the light as the app has it now. True when a column came or
    /// went, so the panel needs placing again.
    pub fn set(&mut self, state: Option<LightState>) -> bool {
        let before = (self.light.is_some(), self.warmth.is_some());
        let sync = |column: &mut Option<LevelColumn>, icon, level: Option<u8>, max: u8| match level {
            None => *column = None,
            Some(level) => {
                let column = column.get_or_insert_with(|| LevelColumn::new(icon, 0, 1));
                (column.value, column.max) = (level.into(), i32::from(max).max(1));
            }
        };
        let range = state.map(|s| s.range).unwrap_or_default();
        sync(&mut self.light, Icon::Sun, state.map(|s| s.light.brightness), range.brightness);
        sync(&mut self.warmth, Icon::Flame, state.and_then(|s| s.light.warmth), range.warmth);
        if let Some(light) = &mut self.light {
            light.auto = state.and_then(|s| s.auto);
            if light.auto.is_some() && light.auto_label.is_empty() {
                light.auto_label = self.l10n.t("drawer-auto-brightness").into_owned();
            }
            if let Some(warmth) = &mut self.warmth {
                warmth.raised = light.auto.is_some();
            }
        }
        (self.light.is_some(), self.warmth.is_some()) != before
    }

    /// Beside each other in `row`; without warmth, brightness takes all of it.
    pub fn place(&mut self, row: Rect, t: &Theme) {
        let Some(light) = &mut self.light else { return };
        match &mut self.warmth {
            Some(warmth) => {
                let columns = row.columns(2, t.sizes.gap);
                light.place(columns[0]);
                warmth.place(columns[1]);
            }
            None => light.place(row),
        }
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<LightEvent> {
        if let Some(event) = self.light.as_mut().and_then(|c| c.on_gesture(g)) {
            return self.light_event(event);
        }
        self.warmth.as_mut().and_then(|c| c.on_gesture(g)).and_then(warmth_event)
    }

    /// The next step of a held `+` or `−`.
    pub fn deadline(&self) -> Option<Instant> {
        [&self.light, &self.warmth].into_iter().flatten().filter_map(LevelColumn::deadline).min()
    }

    pub fn on_tick(&mut self, now: Instant) -> Option<LightEvent> {
        let light = self.light.as_mut().and_then(|c| c.on_tick(now)).and_then(|e| self.light_event(e));
        light.or_else(|| self.warmth.as_mut().and_then(|c| c.on_tick(now)).and_then(warmth_event))
    }

    fn light_event(&self, event: LevelEvent) -> Option<LightEvent> {
        match event {
            LevelEvent::Step(step) => Some(LightEvent::Step(LightStep::Brightness(step))),
            LevelEvent::Auto => Some(LightEvent::Auto(!self.light.as_ref()?.auto?)),
        }
    }

    /// What is held down in each column.
    pub fn pressed(&self) -> [Option<LevelEvent>; 2] {
        [&self.light, &self.warmth].map(|column| column.as_ref().and_then(LevelColumn::pressed))
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        [&self.light, &self.warmth].into_iter().flatten().for_each(|column| column.draw(cx));
    }

    /// Brightness, then warmth.
    #[cfg(test)]
    pub fn columns(&self) -> [Option<&LevelColumn>; 2] {
        [self.light.as_ref(), self.warmth.as_ref()]
    }
}

fn warmth_event(event: LevelEvent) -> Option<LightEvent> {
    match event {
        LevelEvent::Step(step) => Some(LightEvent::Step(LightStep::Warmth(step))),
        LevelEvent::Auto => None,
    }
}
