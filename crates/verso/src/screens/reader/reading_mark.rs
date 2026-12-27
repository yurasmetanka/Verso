//! The reading mark: the word where the reader stopped, drawn white on black.
//! A double tap on a word marks it, moves the mark there or, on the marked
//! word, removes it; a page turn clears it.
//!
//! - **Taps wait for it.** A tap that might be the first of two (`wait_for_second_tap`)
//!   asks the book thread for the word under it and waits up to `DOUBLE_TAP`.
//!   It acts at once when there is no word, and never waits with the mark
//!   off, in a comic, on a link, in the page's margins or while a page is on
//!   its way. `second_touch` sees every touch first while a tap waits.
//! - **Where it is.** The mark is a place in the text (`WordPlace`), so it
//!   stays on its word in any layout. The book thread knows it
//!   (`Worker::set_mark`) and each page drawn comes with its rectangles
//!   (`Page::mark`). The page it was made on was drawn before it: `placed`
//!   has them there.
//! - **Drawing** inverts the page's own pixels, over highlights and without
//!   changing them.
use super::*;
use crate::document::thread::WordRequest;
use crate::document::{FoundWord, WordPlace};
use crate::geom::Point;
use crate::ui::theme::INK_FILL;

/// How long a tap on a word waits for a second one.
const DOUBLE_TAP: Duration = Duration::from_millis(300);
/// How far from the first tap the second may land.
const DOUBLE_TAP_MM: f32 = 8.0;
/// With the finger down again, the tap waits for that touch to end or turn
/// into something else: longer than a long-press takes.
const SECOND_TOUCH: Duration = Duration::from_millis(700);
/// Black on each side of the word, and the corners' radius. Less black, half
/// the gap, where the next letter or punctuation mark is close.
const PAD_MM: f32 = 0.85;
/// White left at the top and bottom of the line.
const LINE_GAP_MM: f32 = 0.17;
const RADIUS_MM: f32 = 0.7;

/// What came after a waiting tap, close to it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Second {
    Nothing,
    /// The finger is down again, here.
    Down(Point),
    /// It tapped before the book thread said what is under the first tap.
    Tapped(Point),
}

/// A tap that acts unless a second one makes it a double tap.
#[derive(Debug)]
struct WaitingTap {
    request: WordRequest,
    /// The word under it, once the book thread found it.
    word: Option<FoundWord>,
    until: Instant,
    second: Second,
}

#[derive(Default)]
pub(super) struct ReadingMarkState {
    pub mark: Option<WordPlace>,
    /// The mark's rectangles on the page it was made on.
    placed: Option<(WordRequest, Vec<Rect>)>,
    waiting: Option<WaitingTap>,
    /// The tap that waited is acting now, and doesn't wait again.
    acting: bool,
    next_id: u64,
}

impl ReadingMarkState {
    pub fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    /// When the waiting tap acts. After a second tap it is the book thread's
    /// answer that decides.
    pub fn deadline(&self) -> Option<Instant> {
        self.waiting.as_ref().filter(|w| !matches!(w.second, Second::Tapped(_))).map(|w| w.until)
    }

    /// Forgets a waiting tap: sleep, close, a new layout.
    pub fn drop_waiting(&mut self) {
        self.waiting = None;
    }
}

impl Reader {
    /// Restores the book's saved reading mark on open, before the book thread
    /// is asked for its first page.
    pub fn reading_mark(&mut self, mark: Option<WordPlace>) {
        self.worker.set_mark(mark.clone());
        self.reading_mark.mark = mark;
    }

    pub(super) fn clear_reading_mark(&mut self) {
        self.reading_mark.placed = None;
        if self.reading_mark.mark.take().is_some() {
            self.worker.set_mark(None);
            self.persistence.save_reading_mark(None);
        }
    }

    /// Whether the tap at `p` waits to see if it is the first of two, asking
    /// the book thread for the word under it. The caller has ruled out links.
    pub(super) fn wait_for_second_tap(&mut self, p: Point, cx: &EventCx) -> bool {
        if self.reading_mark.acting
            || !self.settings.reading_mark
            || self.kind() == BookKind::Comic
            || !matches!(self.overlay, Overlay::None)
            || self.selection.active()
            || self.selection.owns_touch()
            || self.layout.busy()
            || self.pending_turn
            || self.jump != 0
        {
            return false;
        }
        let Some(page) = self
            .shown
            .as_ref()
            .filter(|page| page.generation == self.cache.generation && page.dark == self.dark && self.is_target(page))
        else {
            return false;
        };
        let text = match page.part_at {
            Some((at, src, _)) => Rect::new(at.x, at.y, src.w, src.h),
            None => {
                let side = self.page_geometry(cx.theme.dpi).side;
                Rect::new(side, 0, self.screen.w - 2 * side, self.screen.h)
            }
        };
        if !text.contains(p) {
            return false;
        }
        self.reading_mark.next_id += 1;
        let request = WordRequest {
            generation: page.generation,
            page: page.number,
            part: page.part,
            at: p,
            id: self.reading_mark.next_id,
        };
        self.reading_mark.waiting =
            Some(WaitingTap { request, word: None, until: cx.now + DOUBLE_TAP, second: Second::Nothing });
        self.worker.send(Command::Word(request));
        true
    }

    /// Sees every touch before the page does. True when it was the second tap
    /// of two, or may still become it. Otherwise the waiting tap has acted
    /// first and the touch goes on as usual.
    pub(super) fn second_touch(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
        let Some(waiting) = &mut self.reading_mark.waiting else { return false };
        match (waiting.second, *g) {
            (Second::Nothing, Gesture::Down(p))
                if waiting.request.at.distance(p) <= cx.theme.mm(DOUBLE_TAP_MM) as f32 =>
            {
                waiting.second = Second::Down(p);
                waiting.until = cx.now + SECOND_TOUCH;
                true
            }
            (Second::Down(p), Gesture::Tap(_)) => {
                match waiting.word.take() {
                    Some(word) => self.mark_word(word, cx),
                    None => waiting.second = Second::Tapped(p),
                }
                true
            }
            // A swipe, a hold or a tap somewhere else.
            (Second::Nothing, Gesture::Down(_)) | (Second::Down(_), _) => {
                self.waiting_tap_acts(cx);
                false
            }
            (Second::Tapped(_), Gesture::Down(_)) => {
                self.waiting_tap_acts(cx);
                self.second_touch(g, cx)
            }
            _ => false,
        }
    }

    /// The waiting tap was a single one: it does what a tap does, and then
    /// what followed it so far happens to what it left on screen.
    pub(super) fn waiting_tap_acts(&mut self, cx: &mut EventCx) {
        let Some(WaitingTap { request, second, .. }) = self.reading_mark.waiting.take() else { return };
        if self.on_marked_page(&request) && matches!(self.overlay, Overlay::None) && !self.selection.active() {
            self.reading_mark.acting = true;
            // Turning the page or opening an overlay over it is no `Action`.
            let _ = self.on_gesture(Gesture::Tap(request.at), cx);
            self.reading_mark.acting = false;
        }
        // A tap that is over already doesn't fall on what the first one opened:
        // that could be a button that leaves the book, and nobody aimed at it.
        if let Second::Down(p) | Second::Tapped(p) = second
            && (second == Second::Down(p) || matches!(self.overlay, Overlay::None))
        {
            let _ = self.on_gesture(Gesture::Down(p), cx);
            if second == Second::Tapped(p) {
                let _ = self.on_gesture(Gesture::Tap(p), cx);
            }
        }
    }

    /// The book thread's answer for a tap: a word lets it wait, or is marked
    /// when the second tap came already.
    pub(super) fn word_arrived(
        &mut self,
        request: WordRequest,
        result: Result<Option<FoundWord>, String>,
        cx: &mut EventCx,
    ) {
        let Some(waiting) = self.reading_mark.waiting.as_mut().filter(|w| w.request == request) else { return };
        let word = result.unwrap_or_else(|message| {
            log::warn!("reading mark: {message}");
            None
        });
        match (word, waiting.second) {
            (Some(word), Second::Tapped(_)) => self.mark_word(word, cx),
            (Some(word), _) => waiting.word = Some(word),
            (None, _) => self.waiting_tap_acts(cx),
        }
    }

    /// A double tap on `word`: marks it, or removes the mark on it.
    fn mark_word(&mut self, word: FoundWord, cx: &mut EventCx) {
        let Some(WaitingTap { request, .. }) = self.reading_mark.waiting.take() else { return };
        if !self.on_marked_page(&request) || !matches!(self.overlay, Overlay::None) {
            return;
        }
        // The engine may write the same place another way after a new layout.
        let marked = self.reading_mark.mark.as_ref() == Some(&word.place)
            || self.reading_mark_rects().iter().any(|r| r.contains(request.at));
        if marked {
            self.clear_reading_mark();
        } else {
            self.worker.set_mark(Some(word.place.clone()));
            self.persistence.save_reading_mark(Some(word.place.clone()));
            self.reading_mark.mark = Some(word.place);
            self.reading_mark.placed = Some((request, word.rects));
        }
        cx.redraw();
    }

    /// Whether the page `request` was about is still the one on screen.
    fn on_marked_page(&self, request: &WordRequest) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|p| (p.generation, p.number, p.part) == (request.generation, request.page, request.part))
    }

    /// The marked word's rectangles on the page shown; none when it isn't there.
    fn reading_mark_rects(&self) -> &[Rect] {
        let (Some(mark), Some(page)) = (&self.reading_mark.mark, &self.shown) else { return &[] };
        if let Some(found) = page.mark.as_ref().filter(|found| found.place == *mark) {
            return &found.rects;
        }
        match &self.reading_mark.placed {
            Some((request, rects)) if self.on_marked_page(request) => rects,
            _ => &[],
        }
    }

    /// Draws the mark over the page's text and highlights.
    pub(super) fn draw_reading_mark(&self, cx: &mut DrawCx) {
        let Some(page) = self.shown.as_ref().filter(|_| self.settings.reading_mark) else { return };
        let (pad, radius, gap) = (cx.theme.mm(PAD_MM), cx.theme.mm(RADIUS_MM), cx.theme.mm(LINE_GAP_MM));
        for r in self.reading_mark_rects() {
            let inked = |x: i32| column_inked(page, self.screen.w, x, *r);
            let left = black_beside((1..).map(|d| inked(r.x - d)), pad);
            let right = black_beside((0..).map(|d| inked(r.right() + d)), pad);
            let r = Rect { x: r.x - left, y: r.y + gap, w: r.w + left + right, h: r.h - 2 * gap };
            cx.canvas.reverse_rounded_rect(r, radius as f32, INK_FILL, &page.pixels);
        }
    }
}

/// How far the black goes beside a word: over what sticks out of its last
/// letter, then up to `pad` or half the way to the next ink. `inked` says for
/// each column from the word outwards whether there is ink in it.
fn black_beside(mut inked: impl Iterator<Item = bool>, pad: i32) -> i32 {
    let own = inked.by_ref().take(pad as usize).take_while(|&ink| ink).count() as i32;
    // Plus the blank column that ended `own`.
    let blank = inked.take(2 * pad as usize).take_while(|&ink| !ink).count() as i32 + 1;
    own + pad.min(blank / 2)
}

/// Whether column `x` of the page, `width` pixels wide, has ink beside `word`.
/// The top and bottom of its line are left out: letters of the lines above and
/// below reach in there.
fn column_inked(page: &Page, width: i32, x: i32, word: Rect) -> bool {
    let bytes = if page.color == crate::gfx::ColorMode::Color32 { 4 } else { 1 };
    let rows = word.y + word.h / 8..word.bottom() - word.h / 8;
    (0..width).contains(&x)
        && rows.into_iter().any(|y| {
            let at = (y.max(0) as usize * width as usize + x as usize) * bytes;
            page.pixels.get(at).is_some_and(|&v| v < 128)
        })
}
