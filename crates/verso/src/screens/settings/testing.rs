//! What the tests of the settings pages share: drawing a screen, touching it,
//! and a page in the frame with the page itself at hand (`Held`).
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::TextRenderer;
use crate::platform::TextInput;
use crate::screens::{Action, EventCx, Screen};
use crate::store::Store;
use crate::ui::gesture::Gesture;
use crate::ui::press::Target;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;

use super::frame::SettingsFrame;
use super::model::Page;

/// The frame showing a page that a test made, and that page.
pub(super) struct Held<P> {
    frame: SettingsFrame,
    page: PhantomData<P>,
}

impl<P: Page> Held<P> {
    pub(super) fn new(t: &Theme, screen: Rect, env: super::Env, page: P) -> Self {
        Self { frame: SettingsFrame::showing(t, screen, env, Box::new(page)), page: PhantomData }
    }

    pub(super) fn page(&self) -> &P {
        self.frame.page().expect("the page it was made with")
    }

    /// Its rows are read again.
    pub(super) fn page_mut(&mut self) -> &mut P {
        self.frame.page_mut().expect("the page it was made with")
    }
}

impl<P> Deref for Held<P> {
    type Target = SettingsFrame;

    fn deref(&self) -> &SettingsFrame {
        &self.frame
    }
}

impl<P> DerefMut for Held<P> {
    fn deref_mut(&mut self) -> &mut SettingsFrame {
        &mut self.frame
    }
}

pub(super) fn draw(s: &mut dyn Screen, t: &Theme, screen: Rect) -> crate::gfx::Canvas {
    use crate::gfx::{Canvas, IconRenderer};
    let (mut canvas, mut text, mut icons) =
        (Canvas::new(screen.w as u32, screen.h as u32), TextRenderer::new(), IconRenderer::default());
    s.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, t, &mut vec![]));
    canvas
}

/// What can be tapped on `s` as it is drawn.
pub(super) fn targets(s: &mut dyn Screen, t: &Theme, screen: Rect) -> Vec<Target> {
    use crate::gfx::{Canvas, IconRenderer};
    let (mut canvas, mut text, mut icons) =
        (Canvas::new(screen.w as u32, screen.h as u32), TextRenderer::new(), IconRenderer::default());
    let mut hints = vec![];
    let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, t, &mut hints);
    s.draw(&mut cx);
    cx.targets
}

/// Runs `f` with an event context; the toast it left.
pub(super) fn with_cx(
    t: &Theme,
    screen: Rect,
    needs_redraw: &mut bool,
    f: impl FnOnce(&mut EventCx),
) -> Option<String> {
    let mut toast = None;
    let mut cx = EventCx {
        theme: t,
        screen,
        l10n: crate::i18n::L10n::default(),
        now: Instant::now(),
        toast: &mut toast,
        forced: &mut vec![],
        needs_redraw,
        swipe: &mut None,
        battery: None,
        dark: false,
    };
    f(&mut cx);
    toast.map(|t| t.text)
}

/// Typed text: whether it was taken, and its toast.
pub(super) fn type_text(s: &mut dyn Screen, t: &Theme, screen: Rect, input: TextInput) -> (bool, Option<String>) {
    let mut taken = false;
    let toast = with_cx(t, screen, &mut false, |cx| taken = s.on_text_input(&input, cx));
    (taken, toast)
}

/// The top bar's back arrow.
pub(super) fn back(t: &Theme) -> Rect {
    Rect::new(t.margin + t.target / 2 - t.mm(2.0), t.top_bar / 2, 1, 1)
}

pub(super) fn env(store: &Store) -> super::Env {
    let waker = crate::platform::Waker::new(|| {});
    let net = std::sync::Arc::new(crate::screens::top_drawer::DrawerWorker::new(
        std::sync::Arc::new(crate::screens::top_drawer::DeviceNet),
        store.wifi(),
        waker.clone(),
    ));
    super::Env { store: store.clone(), waker, net, open_book: None, library: None, book: None }
}

/// Hands `s` the workers' news until it's no longer busy, as the main
/// loop would; the last toast.
pub(super) fn settle(s: &mut dyn Screen, t: &Theme, screen: Rect) -> Option<String> {
    let mut toast = None;
    for _ in 0..1000 {
        let mut cx = EventCx {
            theme: t,
            screen,
            l10n: crate::i18n::L10n::default(),
            now: Instant::now(),
            toast: &mut toast,
            forced: &mut vec![],
            needs_redraw: &mut false,
            swipe: &mut None,
            battery: None,
            dark: false,
        };
        s.on_background(&mut cx);
        if s.has_pending_work() {
            s.run_pending_work(&mut cx);
        }
        if !s.busy() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    toast.map(|t| t.text)
}

/// A tap in the middle of `rect`: what it did, and its toast.
pub(super) fn tap(s: &mut dyn Screen, t: &Theme, screen: Rect, rect: Rect) -> (Action, Option<String>) {
    let mut toast = None;
    let mut cx = EventCx {
        theme: t,
        screen,
        l10n: crate::i18n::L10n::default(),
        now: Instant::now(),
        toast: &mut toast,
        forced: &mut vec![],
        needs_redraw: &mut false,
        swipe: &mut None,
        battery: None,
        dark: false,
    };
    s.on_gesture(Gesture::Down(rect.center()), &mut cx);
    let action = s.on_gesture(Gesture::Tap(rect.center()), &mut cx);
    (action, toast.map(|t| t.text))
}
