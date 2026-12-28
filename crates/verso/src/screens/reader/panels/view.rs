//! The View panel of PDFs and comics, in the place of Text: which view, the
//! crop and the contrast; for a comic also Grid, Panels and its direction.
//! Saved per book.
//!
//! Panels is a flag of its own over the view it returns to, so it is chosen
//! here like a view but keeps the one below it.

use super::{CAPTION_MM, CHOICE_MM, Controls, PageTouch, PanelEvent};
use crate::document::pdf::{PdfView, View};
#[cfg(test)]
use crate::geom::Rect;
use crate::i18n::L10n;
use crate::library::PageProgression;
use crate::screens::format::signed;
use crate::screens::reader_menu::{BookBars, MenuBook};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::Tile;
use crate::ui::widgets::level_column::{LevelColumn, LevelEvent};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::stepper::Step;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens::reader) enum Control {
    RightToLeft,
    Crop,
    Show(View),
    Panels,
    Back,
}

pub(in crate::screens::reader) struct ViewPanel {
    pub bars: BookBars,
    panel: SidePanel,
    controls: Controls<Control>,
    contrast: LevelColumn,
    /// The comic itself reads right to left (ComicInfo); a choice made here
    /// comes before it.
    declared_rtl: bool,
    touch: PageTouch,
}

impl ViewPanel {
    pub fn new(
        t: &Theme,
        side: Side,
        bars: BookBars,
        view: &PdfView,
        comic: bool,
        declared_rtl: bool,
        l10n: L10n,
    ) -> Self {
        let (choice, caption, gap) = (t.mm(CHOICE_MM), t.mm(CAPTION_MM), t.sizes.gap);
        let shown = if comic { vec![choice; 3] } else { vec![choice; 2] };
        let settings = if comic { vec![choice; 3] } else { vec![choice; 2] };
        let split = settings.len();
        let heights = [settings, vec![caption], shown].concat();
        let w = SidePanel::width(2, t);
        let (panel, rows) = SidePanel::of_rows(side, From::Bottom, w, 0, &heights, split, bars.page(t), t);
        let mut rows = rows.into_iter();
        let mut row = || rows.next().unwrap_or_default();
        let tile = |control: Control, label: &str| (control, Tile::choice(l10n.t(label)));

        let mut controls = Controls::new();
        if comic {
            controls.row(row(), gap, [tile(Control::RightToLeft, "page-view-direction")]);
        }
        controls.row(row(), gap, [tile(Control::Crop, "page-view-crop")]);
        let steps = PdfView::CONTRAST;
        let mut contrast = LevelColumn::number(l10n.t("page-view-contrast"), steps.min, steps.max).lying();
        contrast.place(row());
        controls.caption(row(), l10n.t("page-view-show"), t);
        if comic {
            let more = [tile(Control::Show(View::Grid), "page-view-grid"), tile(Control::Panels, "page-view-panels")];
            controls.row(row(), gap, more);
        }
        let views = [
            tile(Control::Show(View::Columns), "page-view-columns"),
            tile(Control::Show(View::Width), "page-view-width"),
        ];
        controls.row(row(), gap, views);
        let page = [tile(Control::Show(View::Page), "page-view-page")];
        controls.row_with_back(row(), gap, side, 2, page, Control::Back);

        let mut panel = Self { bars, panel, controls, contrast, declared_rtl, touch: PageTouch::default() };
        panel.sync(view);
        panel
    }

    fn rtl(&self, view: &PdfView) -> bool {
        view.direction.map_or(self.declared_rtl, |direction| direction == PageProgression::Rtl)
    }

    pub fn sync(&mut self, view: &PdfView) {
        let (rtl, comic) = (self.rtl(view), self.controls.tiles.iter().any(|(c, _)| *c == Control::Panels));
        let panels = comic && view.panels;
        for (control, tile) in &mut self.controls.tiles {
            tile.on = match *control {
                Control::RightToLeft => rtl,
                Control::Crop => view.crop,
                Control::Show(shown) => !panels && shown == view.view,
                Control::Panels => panels,
                Control::Back => false,
            };
        }
        let contrast = PdfView::CONTRAST.clamp(view.contrast);
        self.contrast.set(contrast, signed(contrast));
    }

    fn step(&mut self, event: Option<LevelEvent>, view: &mut PdfView) -> bool {
        let Some(LevelEvent::Step(step)) = event else { return false };
        view.contrast = PdfView::CONTRAST.next(PdfView::CONTRAST.clamp(view.contrast), step == Step::More);
        true
    }

    pub fn deadline(&self) -> Instant {
        self.contrast.deadline().map_or(self.bars.deadline(), |at| at.min(self.bars.deadline()))
    }

    /// Whether the clock moved on, and whether a held button stepped.
    pub fn on_tick(&mut self, now: Instant, view: &mut PdfView) -> (bool, bool) {
        let clock = self.bars.on_tick(now);
        let event = self.contrast.on_tick(now);
        let stepped = self.step(event, view);
        if stepped {
            self.sync(view);
        }
        (clock, stepped)
    }

    /// What touches can change without an event.
    #[allow(clippy::type_complexity)]
    pub fn visual_state(&self) -> (Option<usize>, Option<LevelEvent>, ([bool; 2], (u32, bool))) {
        (self.controls.pressed(), self.contrast.pressed(), self.bars.bar.visual_state())
    }

    /// `pages_ready` is false while the book is laid out: the bar waits.
    pub fn on_gesture(&mut self, g: &Gesture, view: &mut PdfView, pages_ready: bool) -> Option<PanelEvent> {
        let (panel, bars) = (&self.panel, &self.bars);
        if let Some(event) = self.touch.take(g, |p| panel.contains(p) || bars.contains(p)) {
            return event;
        }
        if let Some(event) = self.bars.on_gesture(g, pages_ready) {
            return Some(PanelEvent::Bars(event));
        }
        let before = view.clone();
        let event = self.contrast.on_gesture(g);
        self.step(event, view);
        match self.controls.on_gesture(g) {
            Some(Control::RightToLeft) => {
                let rtl = !self.rtl(view);
                view.direction = Some(if rtl { PageProgression::Rtl } else { PageProgression::Ltr });
            }
            Some(Control::Crop) => view.crop = !view.crop,
            // On already, also when a hold zoomed into it.
            Some(Control::Show(shown)) if shown == view.view && !view.panels => {}
            Some(Control::Show(shown)) => (view.view, view.panels, view.zoomed_from) = (shown, false, None),
            Some(Control::Panels) => {
                // The way out leads to a whole page, not to its quarters.
                view.view = view.zoomed_from.take().unwrap_or(view.view);
                view.panels = true;
            }
            Some(Control::Back) => return Some(PanelEvent::Back),
            None => {}
        }
        if *view == before {
            return None;
        }
        self.sync(view);
        Some(PanelEvent::Changed)
    }

    pub fn draw(&mut self, cx: &mut DrawCx, book: &MenuBook) {
        self.bars.draw(cx, book);
        self.panel.draw(cx);
        self.controls.draw(cx);
        self.contrast.draw(cx);
    }

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.panel.rect()
    }
    #[cfg(test)]
    pub fn tile(&self, control: Control) -> Option<&Tile> {
        self.controls.tiles.iter().find(|(c, _)| *c == control).map(|(_, tile)| tile)
    }
    /// `+` and `−` of the contrast.
    #[cfg(test)]
    pub fn steps(&self) -> [Rect; 2] {
        self.contrast.steps()
    }
}

#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::screens::reader_menu::BarSetup;
    use crate::ui::fit::Parts;
    let bars = BookBars::new(t, screen, side, BarSetup::sample(), l10n, Instant::now());
    let panel = ViewPanel::new(t, side, bars, &PdfView::default(), true, true, l10n);
    let mut samples = super::fit_parts("View panel", panel.rect(), &panel.controls, t, text);
    let (needed, room) = panel.contrast.name_fit(t, text);
    samples.push(Parts::new("View panel", panel.rect(), []).title(Rect { w: room, ..panel.contrast.rect() }, needed));
    samples
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;
    use crate::screens::reader_menu::BarSetup;

    fn panel(view: &PdfView, comic: bool, declared_rtl: bool) -> ViewPanel {
        panel_on(Side::Right, view, comic, declared_rtl)
    }
    fn panel_on(side: Side, view: &PdfView, comic: bool, declared_rtl: bool) -> ViewPanel {
        let (t, l10n) = (Theme::for_dpi(300), L10n::default());
        let screen = Rect::new(0, 0, 1236, 1648);
        let bars = BookBars::new(&t, screen, side, BarSetup::sample(), l10n, Instant::now());
        ViewPanel::new(&t, side, bars, view, comic, declared_rtl, l10n)
    }
    fn tap(p: &mut ViewPanel, view: &mut PdfView, at: Point) -> bool {
        p.on_gesture(&Gesture::Down(at), view, true);
        matches!(p.on_gesture(&Gesture::Tap(at), view, true), Some(PanelEvent::Changed))
    }
    fn choose(p: &mut ViewPanel, view: &mut PdfView, control: Control) {
        let at = p.tile(control).expect("offered").rect().center();
        assert!(tap(p, view, at), "{control:?}");
    }
    fn on(p: &ViewPanel) -> Vec<Control> {
        p.controls.tiles.iter().filter(|(_, tile)| tile.on).map(|(c, _)| *c).collect()
    }

    #[test]
    fn a_pdf_changes_its_view_crop_and_contrast_within_its_steps() {
        let mut view = PdfView { contrast: PdfView::CONTRAST.max - 1, ..PdfView::default() };
        let mut p = panel(&view, false, false);
        for comics_only in [Control::RightToLeft, Control::Panels, Control::Show(View::Grid)] {
            assert!(p.tile(comics_only).is_none(), "{comics_only:?}");
        }
        assert_eq!(on(&p), [Control::Crop, Control::Show(View::Page)]);
        // Back is at the edge of the screen on either side.
        let lowest = |p: &ViewPanel| [Control::Show(View::Page), Control::Back].map(|c| p.tile(c).unwrap().rect());
        assert_eq!(lowest(&p), [Rect::new(886, 1244, 156, 106), Rect::new(1054, 1244, 156, 106)]);
        let left = panel_on(Side::Left, &view, false, false);
        assert_eq!(lowest(&left), [Rect::new(194, 1244, 156, 106), Rect::new(26, 1244, 156, 106)]);
        choose(&mut p, &mut view, Control::Show(View::Columns));
        choose(&mut p, &mut view, Control::Crop);
        assert_eq!((view.view, view.crop), (View::Columns, false));
        assert_eq!(on(&p), [Control::Show(View::Columns)]);
        let [more, _] = p.steps();
        assert!(tap(&mut p, &mut view, more.center()));
        assert_eq!(view.contrast, PdfView::CONTRAST.max);
        assert!(!tap(&mut p, &mut view, more.center()), "no step past the darkest");
    }

    /// Exactly one of the five is black, and Panels keeps the view below it.
    #[test]
    fn panels_is_chosen_like_a_view_over_the_one_it_returns_to() {
        let mut view = PdfView { view: View::Width, crop: false, ..PdfView::default() };
        let mut p = panel(&view, true, false);
        assert_eq!(p.rect(), Rect::new(860, 582, 376, 790), "as in the design");
        assert_eq!(on(&p), [Control::Show(View::Width)]);
        choose(&mut p, &mut view, Control::Panels);
        assert_eq!((view.panels, view.view), (true, View::Width));
        assert_eq!(on(&p), [Control::Panels]);
        assert_eq!(on(&panel(&view, true, false)), [Control::Panels], "and so it opens again");
        choose(&mut p, &mut view, Control::Show(View::Grid));
        assert_eq!((view.panels, view.view), (false, View::Grid));
        assert_eq!(on(&p), [Control::Show(View::Grid)]);
    }

    #[test]
    fn right_to_left_starts_from_the_comic_and_a_tap_overrides_it() {
        let (saved_rtl, none) = (Some(PageProgression::Rtl), None);
        for (declared, saved, shown) in [(true, none, true), (false, saved_rtl, true), (false, none, false)] {
            let mut view = PdfView { direction: saved, ..PdfView::default() };
            let mut p = panel(&view, true, declared);
            assert_eq!(p.tile(Control::RightToLeft).unwrap().on, shown, "{declared} {saved:?}");
            choose(&mut p, &mut view, Control::RightToLeft);
            let other = if shown { PageProgression::Ltr } else { PageProgression::Rtl };
            assert_eq!(view.direction, Some(other), "{declared} {saved:?}");
        }
    }
}
