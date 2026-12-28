//! The image viewer: a book picture full screen, opened by holding it on a
//! page. A bar along the bottom makes it smaller, fits it again, makes it
//! bigger, turns it a quarter, trims or restores its blank margins (only when
//! it has some) and closes. A tap elsewhere hides or shows the bar. A drag pans
//! a zoomed picture once the finger lifts, so the panel redraws it once, in
//! grays, rather than in black and white under the finger.
//!
//! Close is at the edge where the hand is. The small map of a zoomed picture is
//! only read, so it stands on the bar across from the hand.
//!
//! Refreshes: a new view (open, zoom, turn, trim) and closing are `Clean`,
//! as pictures on pages are; a pan and the bar are `Ui`.
mod picture;

use crate::document::ViewerImage;
use crate::geom::{Point, Rect};
use crate::gfx::{Corner, Icon};
use crate::i18n::L10n;
use crate::platform::RefreshMode;
use crate::screens::EventCx;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{BAR, INK, PAPER, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::{BottomBar, NavButton};
use picture::{Picture, ZOOMS};

/// White around a picture that shows whole: 24 px at 300 dpi.
const FIT_MARGIN_MM: f32 = 2.05;
/// The most the map is wide and high: 144 × 173 px.
const MAP_W_MM: f32 = 12.2;
const MAP_H_MM: f32 = 14.65;
/// The least a side of the map, or of the frame in it, is.
const MAP_LEAST_MM: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Smaller,
    Fit,
    Bigger,
    Turn,
    Trim,
    Close,
}

impl Control {
    /// From the left for the right hand, but for `Close`.
    const ALL: [Self; 5] = [Self::Smaller, Self::Fit, Self::Bigger, Self::Turn, Self::Trim];

    fn button(self, l10n: L10n) -> NavButton {
        let (icon, id) = match self {
            Self::Smaller => (Icon::ZoomOut, "image-smaller"),
            Self::Fit => (Icon::Expand, "image-fit"),
            Self::Bigger => (Icon::ZoomIn, "image-bigger"),
            Self::Turn => (Icon::Rotate, "image-turn"),
            Self::Trim => (Icon::Crop, "image-trim"),
            Self::Close => (Icon::Close, "common-close"),
        };
        NavButton::new(icon, vec![l10n.t(id).into_owned()])
    }
}

pub(super) struct ImageViewer {
    picture: Picture,
    screen: Rect,
    /// The bar (and the map when zoomed) are shown.
    chrome: bool,
    bar: BottomBar,
    /// What the bar's buttons do.
    controls: Vec<Control>,
    /// The hand the bar is laid out for.
    hand: Side,
    l10n: L10n,
    /// Where the touch on the picture started, for a tap or a pan.
    drag: Option<Point>,
}

impl ImageViewer {
    /// `image` on `screen`, trimmed when that helps, with the
    /// bar shown.
    pub fn new(image: ViewerImage, screen: Rect, hand: Side, t: &Theme, l10n: L10n) -> Self {
        // Above the bar even while it's hidden, so hiding it never moves
        // the picture and showing it never covers any.
        let area = Rect { h: screen.h - t.sizes.nav_bar_h, ..screen };
        let picture = Picture::new(image, area, t.mm(FIT_MARGIN_MM));
        let (bar, controls) = (BottomBar::new([], None), Vec::new());
        let mut viewer = Self { picture, screen, chrome: true, bar, controls, hand, l10n, drag: None };
        viewer.lay_out(t);
        viewer
    }

    /// The bar for the hand: Close at its edge, the others in their order.
    fn lay_out(&mut self, t: &Theme) {
        let trims = self.picture.can_trim();
        self.controls = Control::ALL.into_iter().filter(|c| *c != Control::Trim || trims).collect();
        let at = if self.hand == Side::Left { 0 } else { self.controls.len() };
        self.controls.insert(at, Control::Close);
        let buttons: Vec<_> = self.controls.iter().map(|c| c.button(self.l10n)).collect();
        self.bar = BottomBar::new(buttons, None);
        self.bar.place(self.screen, false, t);
        self.show_state();
    }

    /// Puts on the buttons what the picture shows: Smaller and Bigger stop at
    /// the ends of the zoom steps, and Fit says how close it is.
    fn show_state(&mut self) {
        let zoom = self.picture.zoom();
        for (control, button) in self.controls.iter().zip(&mut self.bar.buttons) {
            match control {
                Control::Smaller => button.off = zoom == 0,
                Control::Bigger => button.off = zoom + 1 == ZOOMS.len(),
                Control::Fit => {
                    button.on = zoom == 0;
                    button.value = (zoom > 0).then(|| format!("{}×", ZOOMS[zoom]));
                    let label = if zoom > 0 { "image-fit-again" } else { "image-fit" };
                    button.labels = vec![self.l10n.t(label).into_owned()];
                }
                Control::Trim => button.on = self.picture.trimmed(),
                Control::Turn | Control::Close => {}
            }
        }
    }

    /// Does what `control` says to the picture; false when nothing changed.
    fn act(&mut self, control: Control) -> bool {
        match control {
            Control::Smaller | Control::Bigger => return self.picture.step_zoom(control == Control::Bigger),
            Control::Fit => return self.picture.fit(),
            Control::Turn => self.picture.rotate(),
            Control::Trim => self.picture.toggle_trim(),
            Control::Close => return false,
        }
        true
    }

    /// Handles a touch; true when the viewer closes.
    pub fn on_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
        if let Gesture::Down(p) = *g {
            self.drag = (!self.chrome || !self.bar.rect().contains(p)).then_some(p);
        }
        if self.chrome {
            let before = self.bar.pressed();
            let tapped = self.bar.on_gesture(g).map(|i| self.controls[i]);
            if tapped == Some(Control::Close) {
                cx.refresh(self.screen, RefreshMode::Clean);
                return true;
            }
            if tapped.is_some_and(|control| self.act(control)) {
                self.show_state();
                cx.refresh(self.screen, RefreshMode::Clean);
            } else if self.bar.pressed() != before {
                cx.redraw(); // pressed feedback
            }
        }
        let Some(start) = self.drag else { return false };
        match *g {
            Gesture::Tap(_) => {
                self.drag = None;
                self.chrome = !self.chrome;
                cx.redraw();
            }
            Gesture::Swipe { to: p, .. } | Gesture::Cancel(p) | Gesture::End(p) => {
                self.drag = None;
                let before = self.picture.view();
                self.picture.pan(p.x - start.x, p.y - start.y);
                if self.picture.view() != before {
                    cx.refresh(self.picture.view().dest, RefreshMode::Ui);
                }
            }
            _ => {}
        }
        false
    }

    #[cfg(test)]
    pub fn close_rect(&self) -> Rect {
        self.rect_of(Control::Close).expect("always there")
    }

    #[cfg(test)]
    fn rect_of(&self, control: Control) -> Option<Rect> {
        self.controls.iter().position(|&c| c == control).map(|i| self.bar.button_rect(i))
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        if cx.hand != self.hand {
            self.hand = cx.hand;
            self.lay_out(cx.theme);
        }
        self.picture.draw(cx.canvas);
        if !self.chrome {
            cx.fill(self.bar.rect(), PAPER);
            return;
        }
        self.bar.draw(cx);
        if let Some(visible) = self.picture.visible() {
            self.draw_map(cx, visible);
        }
    }

    /// Where the map is, and the tab around it that stands on the bar.
    fn map_rects(&self, t: &Theme) -> (Rect, Rect) {
        let (sw, sh) = self.picture.shown_size();
        let (most_w, most_h) = (t.mm(MAP_W_MM), t.mm(MAP_H_MM));
        let scale = (most_w as f32 / sw.max(1) as f32).min(most_h as f32 / sh.max(1) as f32);
        let side = |v: i32, most: i32| ((v as f32 * scale).round() as i32).clamp(t.mm(MAP_LEAST_MM), most);
        let (w, h, pad) = (side(sw, most_w), side(sh, most_h), t.sizes.pad_panel);
        let (tab_w, tab_h) = (w + 2 * pad, h + 2 * pad);
        let x = match self.hand.across() {
            Side::Left => self.screen.x,
            Side::Right => self.screen.right() - tab_w,
        };
        let tab = Rect::new(x, self.bar.rect().y - tab_h, tab_w, tab_h);
        (tab.inset(pad), tab)
    }

    /// The whole picture, small, with a frame around the part on screen.
    fn draw_map(&mut self, cx: &mut DrawCx, [x, y, w, h]: [f32; 4]) {
        let t = cx.theme;
        let (map, tab) = self.map_rects(t);
        let side = self.hand.across();
        let corner = if side == Side::Left { Corner::TopRight } else { Corner::TopLeft };
        cx.canvas.fill_rect_round_corner(tab, corner, t.sizes.radius_panel, BAR);
        // A message goes beside it, as beside a panel.
        cx.ground.panel = Some((side, tab));
        self.picture.draw_map(cx.canvas, map);
        // From `from`, as shares of the map's side of `len` pixels.
        let span = |from: f32, share: f32, len: i32| {
            let size = ((share * len as f32).round() as i32).max(t.mm(MAP_LEAST_MM)).min(len);
            (((from * len as f32).round() as i32).min(len - size), size)
        };
        let ((fx, fw), (fy, fh)) = (span(x, w, map.w), span(y, h, map.h));
        let frame = Rect::new(map.x + fx, map.y + fy, fw, fh);
        // Pictures keep their own colours in dark mode, so the frame does too:
        // black, with a white line inside for dark pictures.
        let (black, white) = if cx.canvas.is_dark() { (PAPER, INK) } else { (INK, PAPER) };
        cx.canvas.stroke_rounded_rect(frame, 0.0, t.sizes.ring as f32, black);
        cx.canvas.stroke_rounded_rect(frame.inset(t.sizes.ring), 0.0, t.sizes.divider as f32, white);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::ViewerPixels;
    use crate::platform::Update;

    const SCREEN: Rect = Rect::new(0, 0, 600, 800);

    /// A gray picture with wide blank margins around a black square.
    fn viewer(t: &Theme) -> ImageViewer {
        let mut p = vec![255u8; 400 * 300];
        for y in 100..200 {
            p[y * 400 + 100..y * 400 + 300].fill(0);
        }
        open(p, 400, 300, SCREEN, Side::Right, t)
    }

    fn open(p: Vec<u8>, width: u32, height: u32, screen: Rect, hand: Side, t: &Theme) -> ImageViewer {
        let image = ViewerImage { width, height, pixels: ViewerPixels::Gray8(p) };
        ImageViewer::new(image, screen, hand, t, L10n::english())
    }

    /// Taps `control` and returns whether it closed the viewer.
    fn press(v: &mut ImageViewer, t: &Theme, control: Control) -> bool {
        let at = v.rect_of(control).unwrap_or_else(|| panic!("no {control:?}")).center();
        play(v, t, &tap(at)).0
    }

    fn button(v: &ImageViewer, control: Control) -> &NavButton {
        &v.bar.buttons[v.controls.iter().position(|&c| c == control).unwrap()]
    }

    /// Plays `gestures` and returns whether one closed the viewer, the
    /// forced refreshes and whether a redraw was asked for.
    fn play(v: &mut ImageViewer, t: &Theme, gestures: &[Gesture]) -> (bool, Vec<Update>, bool) {
        let (mut forced, mut redraw, mut closed) = (vec![], false, false);
        let mut cx = EventCx {
            theme: t,
            screen: SCREEN,
            now: std::time::Instant::now(),
            battery: None,
            dark: false,
            toast: &mut None,
            forced: &mut forced,
            needs_redraw: &mut redraw,
            swipe: &mut None,
            l10n: L10n::default(),
        };
        for g in gestures {
            closed |= v.on_gesture(g, &mut cx);
        }
        (closed, forced, redraw)
    }

    fn tap(p: Point) -> [Gesture; 2] {
        [Gesture::Down(p), Gesture::Tap(p)]
    }

    #[test]
    fn a_tap_on_the_picture_toggles_the_bar_and_buttons_act() {
        let t = Theme::for_dpi(167);
        let mut v = viewer(&t);
        assert!(v.chrome && v.picture.trimmed());
        // Off the bar: the bar goes, with no forced refresh, and comes back.
        assert_eq!(play(&mut v, &t, &tap(Point::new(300, 300))), (false, vec![], true));
        assert!(!v.chrome);
        // Where the bar was, a hidden bar's buttons don't act.
        let bigger = v.rect_of(Control::Bigger).unwrap().center();
        play(&mut v, &t, &tap(bigger));
        assert!(v.chrome);
        assert_eq!(v.picture.zoom(), 0);
        // Its buttons change the view with a clean refresh; the bar stays.
        let clean = vec![Update { rect: SCREEN, mode: RefreshMode::Clean }];
        assert_eq!(play(&mut v, &t, &tap(bigger)), (false, clean.clone(), true));
        assert_eq!((v.picture.zoom(), v.chrome), (1, true));
        let close = v.close_rect().center();
        assert_eq!(play(&mut v, &t, &tap(close)), (true, clean, true));
    }

    #[test]
    fn each_zoom_step_shows_on_fit_and_fit_goes_back_from_any() {
        let t = Theme::for_dpi(167);
        let mut v = viewer(&t);
        // What Fit shows, whether it is white, and which ends are reached.
        let state = |v: &ImageViewer| {
            let fit = button(v, Control::Fit);
            let ends = [Control::Smaller, Control::Bigger].map(|c| button(v, c).off);
            (fit.value.clone().unwrap_or_default(), fit.labels[0].clone(), fit.on, ends)
        };
        let closer = |zoom: &str, last| (zoom.to_owned(), "Fit again".to_owned(), false, [false, last]);
        let fits = (String::new(), "Fit".to_owned(), true, [true, false]);
        assert_eq!(state(&v), fits);
        // At the ends, and Fit while it fits, a tap does nothing.
        for control in [Control::Smaller, Control::Fit] {
            let at = v.rect_of(control).unwrap().center();
            assert!(play(&mut v, &t, &tap(at)).1.is_empty(), "{control:?}");
        }
        let steps = [("1.5×", false), ("2×", false), ("3×", false), ("4×", true)];
        for (zoom, last) in steps {
            press(&mut v, &t, Control::Bigger);
            assert_eq!(state(&v), closer(zoom, last));
        }
        press(&mut v, &t, Control::Bigger);
        assert_eq!(state(&v), closer("4×", true));
        for (zoom, _) in steps.into_iter().rev().skip(1) {
            press(&mut v, &t, Control::Smaller);
            assert_eq!(state(&v), closer(zoom, false));
        }
        press(&mut v, &t, Control::Smaller);
        assert_eq!(state(&v), fits);
        for taps in 1..=4 {
            (0..taps).for_each(|_| assert!(!press(&mut v, &t, Control::Bigger)));
            press(&mut v, &t, Control::Fit);
            assert_eq!((state(&v), v.picture.visible()), (fits.clone(), None));
        }
    }

    #[test]
    fn trim_is_there_only_with_edges_to_cut_and_starts_on() {
        let t = Theme::for_dpi(167);
        let mut v = viewer(&t);
        assert!(button(&v, Control::Trim).on);
        let cut = v.picture.bounds();
        press(&mut v, &t, Control::Trim);
        assert!(!button(&v, Control::Trim).on && v.picture.bounds().w > cut.w);
        press(&mut v, &t, Control::Trim);
        assert!(button(&v, Control::Trim).on);
        assert_eq!(v.picture.bounds(), cut);
        let full = open(vec![0; 400 * 300], 400, 300, SCREEN, Side::Right, &t);
        assert_eq!(full.controls, [Control::Smaller, Control::Fit, Control::Bigger, Control::Turn, Control::Close]);
    }

    #[test]
    fn turning_while_closer_keeps_the_zoom_and_the_place() {
        let t = Theme::for_dpi(167);
        let mut v = viewer(&t);
        press(&mut v, &t, Control::Bigger);
        press(&mut v, &t, Control::Bigger);
        let centre = |v: &ImageViewer| v.picture.view().crop.center();
        let (before, wide) = (centre(&v), v.map_rects(&t).0);
        press(&mut v, &t, Control::Turn);
        let (after, tall) = (centre(&v), v.map_rects(&t).0);
        assert!(v.picture.rotated() && v.picture.zoom() == 2 && v.picture.visible().is_some());
        assert!((after.x - before.x).abs() <= 1 && (after.y - before.y).abs() <= 1, "{before:?} → {after:?}");
        assert!(wide.w > wide.h && tall.h > tall.w, "the map turns too: {wide:?}, {tall:?}");
        press(&mut v, &t, Control::Turn);
        assert!(!v.picture.rotated() && v.picture.zoom() == 2);
    }

    /// Draws `v` for `hand`.
    fn draw(v: &mut ImageViewer, t: &Theme, screen: Rect, hand: Side, dark: bool) -> crate::gfx::Canvas {
        use crate::gfx::{Canvas, IconRenderer, TextRenderer};
        let mut canvas = Canvas::new(screen.w as u32, screen.h as u32);
        canvas.set_dark(dark);
        let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), vec![]);
        let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, t, &mut hints);
        cx.hand = hand;
        v.draw(&mut cx);
        canvas
    }

    /// On every screen, both ways round: no two buttons touch, Close is under
    /// the thumb, and the map is across from it, on the bar.
    #[test]
    fn buttons_never_touch_and_follow_the_hand() {
        for (w, h, dpi) in crate::ui::fit::SCREENS {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            // A square, a wide map, a tall one and a small drawing.
            for (pw, ph) in [(300u32, 300u32), (706, 914), (900, 60), (60, 900), (40, 30)] {
                // Edges to cut on one side make six buttons, the most there are.
                let ink = |i: u32| if i % pw < pw * 3 / 4 { 0 } else { 255 };
                let pixels: Vec<u8> = (0..pw * ph).map(ink).collect();
                let mut v = open(pixels, pw, ph, screen, Side::Right, &t);
                assert_eq!(v.picture.visible(), None, "no map at Fit: {w}x{h} {pw}x{ph}");
                press_at(&mut v, &t, Control::Bigger);
                for hand in [Side::Right, Side::Left] {
                    draw(&mut v, &t, screen, hand, false);
                    let name = format!("{w}x{h} {pw}x{ph} {hand:?}");
                    let rects: Vec<Rect> = (0..v.controls.len()).map(|i| v.bar.button_rect(i)).collect();
                    assert_eq!(rects.len(), 6, "{name}");
                    for pair in rects.windows(2) {
                        assert!(pair[1].x - pair[0].right() >= t.sizes.gap, "{name}: {pair:?}");
                    }
                    assert!(rects.iter().all(|r| r.w >= t.target && r.h >= t.target), "{name}: {rects:?}");
                    let (close, last) = (v.close_rect(), rects[5]);
                    assert_eq!(close, if hand == Side::Right { last } else { rects[0] }, "{name}");
                    let (map, tab) = v.map_rects(&t);
                    assert_eq!(tab.bottom(), v.bar.rect().y, "{name}");
                    assert_eq!(if hand == Side::Right { tab.x } else { screen.right() - tab.right() }, 0, "{name}");
                    assert!(tab.w < w / 3 && tab.contains_rect(&map), "{name}: {map:?} in {tab:?}");
                    assert!(rects[0].y - map.bottom() >= t.sizes.gap, "{name}");
                }
            }
        }
    }

    /// `press` on any screen.
    fn press_at(v: &mut ImageViewer, t: &Theme, control: Control) {
        press(v, t, control);
        assert!(v.picture.zoom() > 0);
    }

    #[test]
    fn labels_fit_their_buttons_in_every_language() {
        let (mut text, mut wrong) = (crate::gfx::TextRenderer::new(), Vec::new());
        for &l10n in crate::i18n::locales() {
            for (w, h, dpi) in crate::ui::fit::SCREENS {
                let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
                let mut p = vec![255; 40 * 30];
                p[15 * 40 + 20] = 0;
                let image = ViewerImage { width: 40, height: 30, pixels: ViewerPixels::Gray8(p) };
                let mut v = ImageViewer::new(image, screen, Side::Right, &t, l10n);
                for zoomed in [false, true] {
                    if zoomed {
                        press_at(&mut v, &t, Control::Bigger);
                    }
                    for b in &v.bar.buttons {
                        let (label, room) = (&b.labels[0], b.label_width(&t));
                        let style = crate::ui::widgets::tile::stacked_style(
                            &mut text,
                            label,
                            t.text.nav_label.style,
                            room,
                            t.mm(0.7),
                        );
                        if text.width(label, style).ceil() as i32 > room {
                            wrong.push(format!("{} {w}x{h}: {label}", l10n.code()));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The frame on the map shows on light and dark pictures, also in dark
    /// mode, where a picture keeps its colours and ink is white.
    #[test]
    fn the_frame_on_the_map_shows_in_dark_mode_and_on_dark_pictures() {
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
        for dark in [false, true] {
            for paper in [255u8, 0] {
                let mut v = open(vec![paper; 1000 * 1200], 1000, 1200, screen, Side::Right, &t);
                press_at(&mut v, &t, Control::Bigger);
                let canvas = draw(&mut v, &t, screen, Side::Right, dark);
                let (map, _) = v.map_rects(&t);
                assert_eq!((map.w, map.h), (144, 173));
                // As the screen shows it.
                let seen = |x: i32| canvas.raw()[(map.center().y * 1236 + x) as usize] ^ if dark { 0xff } else { 0 };
                let row: Vec<u8> = (map.x..map.right()).map(seen).collect();
                let other = row.iter().filter(|&&g| g != paper).count();
                let least = if paper == 255 { 2 * t.sizes.ring } else { 2 * t.sizes.divider };
                assert!(other >= least as usize && other < row.len() / 4, "dark {dark} on {paper}: {other} px");
            }
        }
    }

    #[test]
    fn a_drag_pans_a_zoomed_picture_once_on_lift() {
        let t = Theme::for_dpi(167);
        let mut v = viewer(&t);
        let (from, to) = (Point::new(300, 300), Point::new(400, 300));
        let drag = [
            Gesture::Down(from),
            Gesture::Move(Point::new(350, 300)),
            Gesture::Swipe { dir: crate::ui::gesture::Direction::Right, from, to },
        ];
        // At Fit there is nothing to pan.
        assert_eq!(play(&mut v, &t, &drag), (false, vec![], false));
        v.picture.step_zoom(true);
        v.picture.step_zoom(true);
        let before = v.picture.view();
        // Moving alone changes nothing; the lift pans with a Ui refresh.
        play(&mut v, &t, &drag[..2]);
        assert_eq!(v.picture.view(), before);
        let (closed, forced, _) = play(&mut v, &t, &drag[2..]);
        let after = v.picture.view();
        assert!(!closed && after.crop.x < before.crop.x, "{before:?} → {after:?}");
        assert_eq!(forced, vec![Update { rect: after.dest, mode: RefreshMode::Ui }]);
        // A held drag pans when it lifts too.
        play(&mut v, &t, &[Gesture::Down(to), Gesture::LongPress(to), Gesture::Move(from), Gesture::End(from)]);
        assert_eq!(v.picture.view(), before);
        assert!(v.chrome, "a drag isn't a tap");
    }
}
