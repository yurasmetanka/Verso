//! Settings → Reading → Text and Layout: the panels of an open book
//! (`screens/reader/panels`) over a real page (`preview.rs`), with the bar of
//! Settings under them. That bar has Back, so the panels leave theirs out.
//! Changes apply to all books and save on a tap, or on lift after a held
//! button. A tap beside the panel goes back; a hold there shows the page bare
//! until the finger lifts.

use std::time::Instant;

use crate::geom::Rect;
use crate::i18n::L10n;
use crate::page_layout::ProgressLine;
use crate::platform::KeyAction;
use crate::screens::downloads::DownloadsScreen;
use crate::screens::reader::bars;
use crate::screens::reader::panels::PanelEvent;
use crate::screens::reader::panels::layout::{LayoutPanel, Way};
use crate::screens::reader::panels::text::{Around, BookFonts, Part, TextPanel};
use crate::screens::text_choices::more_fonts;
use crate::screens::{Action, EventCx};
use crate::store::Settings;
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::side_panel::Side;

use super::model::{Fill, Next, Page, RowEvent, RowId, Section};
use super::preview::Preview;
use super::{Env, PageId, PendingSave};

/// Current font and size, for Reading's row and search.
pub(super) fn text_summary(s: &Settings, l10n: L10n) -> String {
    let font = crate::gfx::isolate_bidi(&s.typography.font);
    l10n.fmt("text-value", &[("font", font.into()), ("size", (s.typography.size_pt.round() as i32).into())])
}

/// The bars that are on.
pub(super) fn layout_summary(s: &Settings, l10n: L10n) -> String {
    let l = &s.page_layout;
    let key = match (l.top.on, l.bottom.on) {
        (true, true) => "page-layout-top-bottom",
        (true, false) => "page-layout-top",
        (false, true) => "page-layout-bottom",
        (false, false) if l.progress != ProgressLine::Off => "page-layout-progress-only",
        (false, false) => "page-layout-none",
    };
    l10n.t(key).into_owned()
}

enum Panel {
    Text(Box<TextPanel>),
    Layout(LayoutPanel),
}

impl Panel {
    fn deadline(&self) -> Option<Instant> {
        match self {
            Self::Text(panel) => panel.deadline(),
            Self::Layout(panel) => panel.deadline(),
        }
    }

    fn sync(&mut self, t: &Theme, settings: &Settings) {
        match self {
            Self::Text(panel) => panel.sync(&settings.typography),
            Self::Layout(panel) => panel.sync(t, &settings.page_layout),
        }
    }
}

/// What the frame gives the page: its panel and preview stand on it.
struct Placed {
    area: Rect,
    side: Side,
    panel: Panel,
    preview: Preview,
}

pub(super) struct PanelPage {
    env: Env,
    /// Text, or Layout.
    id: PageId,
    /// As changed here; saved a moment later while a button is held.
    settings: Settings,
    pending: PendingSave,
    placed: Option<Placed>,
    fonts_pending: bool,
    /// A finger held beside the panel: the page shows without it.
    peek: bool,
    leaving: bool,
}

impl PanelPage {
    pub(super) fn new(env: Env, id: PageId) -> Self {
        Self {
            id,
            settings: env.store.settings(),
            pending: PendingSave::new(&env.store),
            placed: None,
            fonts_pending: env.store.fonts_pending(),
            peek: false,
            leaving: false,
            env,
        }
    }

    fn is_text(&self) -> bool {
        self.id == PageId::Text
    }

    fn panel(&self, area: Rect, side: Side, language: String, t: &Theme) -> Panel {
        let store = &self.env.store;
        let l10n = store.l10n();
        if !self.is_text() {
            let layout = &self.settings.page_layout;
            return Panel::Layout(LayoutPanel::new(t, area, side, false, Way::Nowhere, layout, l10n));
        }
        let book = BookFonts {
            fonts: store.fonts(),
            // These settings are for books that have their own fonts, too.
            publisher: true,
            language,
            more: more_fonts(&store.updates().offers()),
        };
        let part = Part::at(store.text_part());
        let panel = TextPanel::new(t, side, Around::Frame(area), book, part, &self.settings.typography, l10n);
        Panel::Text(Box::new(panel))
    }

    /// The fonts installed now, which Downloads can change.
    fn read_fonts(&mut self, t: &Theme) {
        self.fonts_pending = self.env.store.fonts_pending();
        if let Some(Placed { panel: Panel::Text(panel), .. }) = &mut self.placed {
            panel.set_fonts(self.env.store.fonts(), t, &self.settings.typography);
        }
    }

    fn change(id: PageId, from: &Settings, to: &mut Settings) {
        if id == PageId::Text {
            to.typography.clone_from(&from.typography);
        } else {
            to.page_layout.clone_from(&from.page_layout);
        }
    }

    fn what(&self) -> &'static str {
        if self.is_text() { "settings-what-text" } else { "settings-what-page-layout" }
    }

    /// Settings saved elsewhere, or a save that failed: as stored now.
    fn read_settings(&mut self, now: Instant, t: &Theme) {
        self.settings = self.env.store.settings();
        if let Some(placed) = &mut self.placed {
            placed.panel.sync(t, &self.settings);
            placed.preview.show(&self.settings, now, t);
        }
    }

    /// The panel changed the settings: the page follows, and they are saved
    /// unless a button is still held.
    fn changed(&mut self, cx: &mut EventCx) {
        cx.redraw();
        let Some(placed) = &mut self.placed else { return };
        placed.preview.show(&self.settings, cx.now, cx.theme);
        self.pending.mark(());
        if placed.panel.deadline().is_none() {
            self.save(cx);
        }
    }

    fn save(&mut self, cx: &mut EventCx) {
        let (id, settings, what) = (self.id, &self.settings, self.what());
        if !self.pending.flush(&self.env.store, cx, what, |(), saved| Self::change(id, settings, saved)) {
            self.read_settings(cx.now, cx.theme);
        }
    }
}

impl Page for PanelPage {
    fn id(&self) -> PageId {
        self.id
    }

    fn sections(&self) -> Vec<Section> {
        Vec::new()
    }

    fn on_row(&mut self, _id: RowId, _event: RowEvent, _cx: &mut EventCx) -> Action {
        Action::None
    }

    fn fill(&self) -> Option<Fill> {
        Some(Fill::All)
    }

    fn next(&mut self) -> Option<Next> {
        std::mem::take(&mut self.leaving).then_some(Next::Back)
    }

    fn place_fill(&mut self, screen: Rect, area: Rect, t: &Theme) {
        let side = Side::of_hand(self.settings.hand());
        if self.placed.as_ref().is_some_and(|placed| (placed.area, placed.side) == (area, side)) {
            return;
        }
        let whole = !self.is_text();
        let kept = self.placed.take().map(|placed| placed.preview);
        let mut preview = kept.unwrap_or_else(|| Preview::new(&self.env, screen, whole));
        preview.place(area);
        preview.show(&self.settings, Instant::now(), t);
        let panel = self.panel(area, side, preview.language(), t);
        self.placed = Some(Placed { area, side, panel, preview });
    }

    fn draw_fill(&mut self, cx: &mut DrawCx) {
        let Some(Placed { panel, preview, .. }) = &mut self.placed else { return };
        preview.draw(cx, &self.settings);
        let layout = &self.settings.page_layout;
        let (geometry, rtl) = (preview.geometry(layout, cx.theme), preview.rtl());
        let data = preview.bar_data(&self.settings, cx);
        match panel {
            Panel::Layout(panel) if !self.peek => {
                bars::draw(cx, layout, &LayoutPanel::takes(layout, geometry), &data, rtl);
                panel.draw(cx, layout, &geometry, &data, rtl);
            }
            Panel::Text(panel) if !self.peek => {
                bars::draw(cx, layout, &geometry, &data, rtl);
                panel.draw(cx, None);
            }
            _ => bars::draw(cx, layout, &geometry, &data, rtl),
        }
    }

    fn fill_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        if self.peek {
            if g.ends_touch() {
                self.peek = false;
                cx.redraw();
            }
            return Action::None;
        }
        let Some(placed) = &mut self.placed else { return Action::None };
        let (event, pressed) = match &mut placed.panel {
            Panel::Text(panel) => {
                let before = panel.visual_state();
                let event = panel.on_gesture(g, cx.theme, &mut self.settings.typography);
                self.env.store.set_text_part(panel.part().index());
                (event, panel.visual_state() != before)
            }
            Panel::Layout(panel) => {
                let before = panel.visual_state();
                let event = panel.on_gesture(g, cx.theme, &mut self.settings.page_layout);
                (event, panel.visual_state() != before)
            }
        };
        if event.is_some() || pressed {
            cx.redraw();
        }
        match event {
            Some(PanelEvent::Changed) => self.changed(cx),
            Some(PanelEvent::Peek) => self.peek = true,
            Some(PanelEvent::Close | PanelEvent::Back) => self.leaving = true,
            Some(PanelEvent::MoreFonts) => {
                self.save(cx);
                let (store, waker) = (self.env.store.clone(), self.env.waker.clone());
                return Action::Push(Box::new(DownloadsScreen::new(cx.theme, cx.screen, store, waker)));
            }
            // The bars are those of Settings.
            Some(PanelEvent::Bars(_)) => {}
            None if self.deadline_of_panel().is_none() => self.save(cx),
            None => {}
        }
        Action::None
    }

    fn fill_key(&mut self, key: KeyAction, cx: &mut EventCx) {
        if let Some(Placed { panel: Panel::Text(panel), .. }) = &mut self.placed
            && !self.peek
            && panel.on_key(key, cx.theme, &self.settings.typography)
        {
            cx.redraw();
        }
    }

    fn deadline(&self) -> Option<Instant> {
        let preview = self.placed.as_ref().and_then(|placed| placed.preview.deadline());
        self.deadline_of_panel().into_iter().chain(preview).min()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        let Some(placed) = &mut self.placed else { return Action::None };
        let stepped = match &mut placed.panel {
            Panel::Text(panel) => panel.on_tick(cx.now, &mut self.settings.typography).1,
            Panel::Layout(panel) => panel.on_tick(cx.now, cx.theme, &mut self.settings.page_layout),
        };
        placed.preview.on_tick(&self.settings, cx.now);
        if stepped {
            self.changed(cx);
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        if self.fonts_pending && !self.env.store.fonts_pending() {
            self.read_fonts(cx.theme);
            cx.redraw();
        }
        if self.pending.changed_elsewhere(&self.env.store) {
            self.read_settings(cx.now, cx.theme);
            cx.redraw();
        }
        if self.placed.as_mut().is_some_and(|placed| placed.preview.receive()) {
            cx.redraw();
        }
    }

    fn on_return(&mut self, cx: &mut EventCx) {
        self.read_fonts(cx.theme);
        self.on_background(cx);
        if let Some(placed) = &mut self.placed {
            placed.preview.on_return(&self.settings, cx.now, cx.theme);
        }
    }

    fn on_sleep(&mut self) {
        self.peek = false;
        let (id, settings) = (self.id, &self.settings);
        self.pending.flush_on_sleep(&self.env.store, "the page's look", |(), saved| Self::change(id, settings, saved));
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        if let Some(cx) = cx {
            self.save(cx);
            return Ok(());
        }
        let (id, settings) = (self.id, &self.settings);
        self.pending.flush_on_quit(&self.env.store, |(), saved| Self::change(id, settings, saved))
    }

    fn busy(&self) -> bool {
        self.is_text() && self.fonts_pending || self.placed.as_ref().is_some_and(|placed| placed.preview.busy())
    }

    /// Not from under a held button or the list of a bar's part.
    fn can_auto_turn(&self) -> bool {
        let listing =
            matches!(&self.placed, Some(Placed { panel: Panel::Layout(p), .. }) if p.visual_state().0.is_some());
        !self.pending.is_pending() && !self.peek && !listing
    }
}

impl PanelPage {
    /// A button of the panel is held, and steps on then.
    fn deadline_of_panel(&self) -> Option<Instant> {
        self.placed.as_ref()?.panel.deadline()
    }
}

#[cfg(test)]
mod tests;
