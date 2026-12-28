//! A book's footnote in a block at the foot of the page its number is on
//! (`page_block`), as low as its text needs: the number, the text, and by the
//! hand Go to it and Close. The reading position stays put; Go to it jumps to
//! the note in the book, and the reader's way back returns from there.
use super::{
    dictionary::{Foot, FootEvent, PageLines, Turns, styled_blocks},
    page_block::{FIELD_BOTTOM_MM, FIELD_TOP_MM, PageBlock},
    paged_text::PagedText,
};
use crate::{
    document::{FontFace, Note, Position},
    geom::{Point, Rect},
    gfx::{Family, HAlign, Icon, StyledBlock, StyledParagraph, TextStyle, Weight, starts_rtl},
    i18n::L10n,
    platform::KeyAction,
    ui::{
        gesture::Gesture,
        theme::{BAR, Theme},
        widget::{DrawCx, PressEvent},
        widgets::{Tile, side_panel::Side},
    },
};
use std::rc::Rc;

/// The number's column at least, and from it to the text.
const NUMBER_W_MM: f32 = 3.4;
const NUMBER_GAP_MM: f32 = 1.7;
/// A longer label is the linked words, which aren't repeated.
const LONGEST_NUMBER: usize = 6;
/// Around the number on the page, in its gray.
const MARKER_PAD_MM: f32 = 0.3;

pub enum FootnoteEvent {
    Close,
    GoTo(Position),
}

/// Where a footnote shows: the screen, and what is on the page behind it.
pub struct Place {
    pub screen: Rect,
    pub hand: Side,
    /// The tapped number.
    pub marker: Rect,
    pub lines: Rc<PageLines>,
}

pub struct Footnote {
    place: Place,
    target: Position,
    /// The book's font, for the note's text.
    font: Option<FontFace>,
    /// "12" or "*". Empty when the note was opened from words.
    number: String,
    number_style: TextStyle,
    number_rect: Rect,
    text: PagedText,
    /// The number stands at the right of the text.
    rtl: bool,
    /// The arrows, under a long text.
    foot: Foot,
    go: Tile,
    close: Tile,
    block: Rect,
    field: Rect,
    l10n: L10n,
    /// The touch started beside the block.
    outside: bool,
}

/// Takes the note's own number off its text, where a book prints it there
/// without a link back: "12. Text", "[12] Text" or "* Text". Only what can't
/// be the text itself goes: not "12 of them", "1.5 million" or "c. 1900".
fn cut_number(p: &mut StyledParagraph, number: &str) {
    let start = p.text.trim_start();
    let inner = start.trim_start_matches(['[', '(']);
    let Some(rest) = inner.strip_prefix(number) else { return };
    let after = rest.trim_start_matches(['.', ')', ']', ':']);
    let text = after.trim_start();
    let ended = after.len() < rest.len() && text.len() < after.len();
    let closed = inner.len() < start.len() && rest.starts_with([')', ']']);
    let sign = !number.is_empty() && !number.contains(char::is_alphanumeric);
    let digits = !number.is_empty() && number.chars().all(char::is_numeric);
    if text.is_empty() || !(sign || digits && ended || closed) {
        return;
    }
    let cut = p.text.len() - text.len();
    p.text = text.to_owned();
    p.spans.retain_mut(|span| {
        span.bytes = span.bytes.start.saturating_sub(cut)..span.bytes.end.saturating_sub(cut);
        !span.bytes.is_empty()
    });
}

/// `html` as styled text in `family`, or `empty` in the dictionary's font when
/// there is nothing in it.
fn styled_text(html: &str, empty: &str, family: Family, t: &Theme, l10n: L10n) -> Vec<StyledBlock> {
    let mut blocks: Vec<_> = styled_blocks(&crate::dictionary::html_blocks(html), t, l10n).collect();
    for block in &mut blocks {
        if let StyledBlock::Paragraph(p) = block {
            p.base.family = family;
        }
    }
    if blocks.iter().all(|b| !matches!(b, StyledBlock::Paragraph(p) if !p.text.trim().is_empty())) {
        blocks = styled_blocks(&[crate::dictionary::Block::plain(empty)], t, l10n).collect();
    }
    blocks
}

impl Footnote {
    /// The note's text is in `font`, or Literata for `None`, at `size_pt`
    /// points (`Typography::companion_pt`).
    pub fn new(
        note: &Note,
        target: Position,
        font: Option<FontFace>,
        size_pt: i32,
        t: &Theme,
        place: Place,
        l10n: L10n,
    ) -> Self {
        // Differs only in the text's styles.
        let sized = t.with_dictionary_size(size_pt);
        let label = note.label.trim();
        let short = label.chars().count() <= LONGEST_NUMBER;
        let mut blocks = styled_text(&note.html, &l10n.t("footnote-empty"), Family::Note, &sized, l10n);
        if short && let Some(StyledBlock::Paragraph(p)) = blocks.first_mut() {
            cut_number(p, label);
        }
        let first = blocks.iter().find_map(|block| if let StyledBlock::Paragraph(p) = block { Some(p) } else { None });
        let base = first.map_or(sized.dictionary_body, |p| p.base);
        let mut footnote = Self {
            place,
            target,
            font,
            number: if short { label.to_owned() } else { String::new() },
            number_style: TextStyle { weight: Weight::SemiBold, ..base }.family(Family::Note),
            number_rect: Rect::default(),
            rtl: first.is_some_and(|p| starts_rtl(&p.text)),
            text: PagedText::new(blocks, "note").without_pager(),
            foot: Foot::default(),
            go: Tile::new(Icon::ChevronRight, l10n.t("footnote-go-to-it")),
            close: Tile::new(Icon::Close, l10n.t("common-close")),
            block: Rect::default(),
            field: Rect::default(),
            l10n,
            outside: false,
        };
        footnote.place(None, t);
        footnote
    }

    #[cfg(test)]
    pub fn font(&self) -> Option<&str> {
        self.font.as_ref().map(|f| f.name.as_str())
    }

    #[cfg(test)]
    pub fn go_rect(&self) -> Rect {
        self.go.rect()
    }

    fn stand(&self) -> PageBlock<'_> {
        let Place { screen, hand, marker, lines } = &self.place;
        let word = if marker.is_empty() { &[] } else { std::slice::from_ref(marker) };
        PageBlock { screen: *screen, foot: screen.bottom(), hand: *hand, word, lines }
    }

    /// Lays the block out for a text `needed` high, or as high as it gets
    /// while that isn't known and for a text in pages.
    fn place(&mut self, needed: Option<i32>, t: &Theme) {
        let (stand, pad, gap, tile_h) = (self.stand(), t.sizes.pad_panel, t.sizes.gap, t.sizes.tile_h_quick);
        let (top, bottom) = (t.mm(FIELD_TOP_MM), t.mm(FIELD_BOTTOM_MM));
        let most = self.place.screen.h * 3 / 5;
        let height = needed.map_or(most, |h| (h + top + bottom).max(2 * tile_h + gap) + 2 * pad);
        let block = stand.at_least(height, most, t);
        let (column, field) = stand.split(block.inset(pad), t);
        let inner = field.inset_xy(stand.field_side(t), 0);
        let inner = Rect { y: field.y + top, h: field.h - top - bottom, ..inner };
        (self.block, self.field) = (block, field);
        let tile = Rect { y: column.bottom() - tile_h, h: tile_h, ..column };
        self.close.place(tile);
        self.go.place(tile.moved(0, -(tile_h + gap)));
        let number_w = self.number_rect.w;
        let beside = if number_w > 0 { number_w + t.mm(NUMBER_GAP_MM) } else { 0 };
        let (number, text) = if self.rtl { inner.split_right(beside) } else { inner.split_left(beside) };
        let x = if self.rtl { number.right() - number_w } else { number.x };
        self.number_rect = Rect::new(x, inner.y, number_w, self.number_style.line_height().ceil() as i32);
        self.text.place(text, t);
    }

    /// Lays the text out, before anything about the page is drawn: the block
    /// is as low as it needs.
    pub fn prepare(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        cx.text.set_note_font(self.font.as_ref().and_then(|f| Some((f.name.as_str(), f.file.as_deref()?))));
        if !self.text.laid_out() {
            if !self.number.is_empty() {
                let w = cx.text.width(&self.number, self.number_style).ceil() as i32 + 1;
                self.number_rect.w = w.max(t.mm(NUMBER_W_MM));
            }
            self.place(None, t);
            self.text.lay_out(cx.text);
            if let Some(needed) = self.text.one_page_height() {
                self.place(Some(needed), t);
                // Again where the page's lines left it a little less.
                self.text.lay_out(cx.text);
            }
        }
        let (page, pages) = (self.text.pager.page, self.text.pager.pages);
        let count = [("current", (page + 1).to_string().into()), ("total", pages.to_string().into())];
        let turns = Turns { back: page > 0, on: page + 1 < pages, count: self.l10n.fmt("pager-counter", &count) };
        self.foot.set_turns((pages > 1).then_some(turns));
        let area = self.field.inset_xy(self.stand().field_side(t), 0);
        self.foot.lay_out(Rect { h: area.h - t.mm(FIELD_BOTTOM_MM), ..area }, true, cx.text, t);
    }

    /// The book was laid out again: the number isn't where it was.
    pub fn page_changed(&mut self) {
        self.place.marker = Rect::default();
        self.place.lines = Rc::default();
    }

    /// Marks the number on the page, and leaves out the lines there that only
    /// a part of would show of, with the page's own `bars`.
    pub fn mark_page(&self, bars: &[Rect], cx: &mut DrawCx) {
        let marker = self.place.marker;
        if !marker.is_empty() {
            cx.canvas.shade_rect(marker.inset(-cx.theme.mm(MARKER_PAD_MM)), BAR);
        }
        self.stand().clear_cut_lines(self.block, bars, cx);
    }

    /// Over the page, after `prepare`.
    pub fn draw(&mut self, cx: &mut DrawCx) {
        self.stand().draw(self.block, self.field, cx);
        cx.line(&self.number, self.number_style, self.number_rect, HAlign::Left);
        self.text.draw(cx);
        self.foot.draw(cx, true);
        self.go.draw(cx);
        self.close.draw(cx);
    }

    pub fn visual_state(&self) -> impl PartialEq + use<> {
        (self.text.pager.page, self.foot.turning(), self.go.is_pressed(), self.close.is_pressed())
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<FootnoteEvent> {
        let tapped = |tile: &mut Tile| matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd));
        if tapped(&mut self.close) {
            return Some(FootnoteEvent::Close);
        }
        if tapped(&mut self.go) {
            return Some(FootnoteEvent::GoTo(self.target.clone()));
        }
        if let Some(FootEvent::Turn(way)) = self.foot.on_gesture(g) {
            self.on_key(if way < 0 { KeyAction::PagePrev } else { KeyAction::PageNext });
        }
        let beside = |p: &Point| !self.block.contains(*p);
        match g {
            Gesture::Down(p) => self.outside = beside(p),
            Gesture::Tap(p) if self.outside && beside(p) => return Some(FootnoteEvent::Close),
            Gesture::Swipe { dir, .. } => {
                self.text.pager.on_swipe(*dir);
            }
            _ => {}
        }
        None
    }

    pub fn on_key(&mut self, key: KeyAction) -> bool {
        self.text.on_key(key)
    }

    /// Its buttons and its text, for the test of the room between them.
    #[cfg(test)]
    pub fn fills(&self, t: &Theme) -> crate::ui::fit::Fills {
        let mut buttons = self.foot.buttons(t);
        buttons.extend([self.go.rect(), self.close.rect()]);
        let texts = [self.text.body(), self.number_rect].into_iter().chain(self.foot.texts());
        crate::ui::fit::Fills { name: "Footnote".into(), buttons, texts: texts.filter(|r| !r.is_empty()).collect() }
    }
}

/// Short and long notes, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn samples(
    t: &Theme,
    screen: Rect,
    hand: Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<Footnote> {
    use crate::gfx::{Canvas, IconRenderer};
    let (mut canvas, mut icons, mut hints) = (Canvas::new(1, 1), IconRenderer::default(), Vec::new());
    let mut cx = DrawCx::new(&mut canvas, text, &mut icons, t, l10n, &mut hints);
    let samples = [(1, 0.1), (80, 0.1), (80, 0.9)].map(|(sentences, marker)| {
        let note = Note { label: "12".into(), html: "<p>A note that runs on. </p>".repeat(sentences) };
        let marker = Rect::new((screen.w as f32 * marker) as i32, screen.h / 3, t.mm(3.0), t.mm(4.0));
        let place = Place { screen, hand, marker, lines: Rc::default() };
        let mut footnote = Footnote::new(&note, Position::default(), None, 14, t, place, l10n);
        footnote.prepare(&mut cx);
        footnote
    });
    samples.into()
}

#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    let line = t.body.line_height().ceil() as i32;
    let mut parts = Vec::new();
    for note in samples(t, screen, Side::Right, text, l10n) {
        parts.push(Parts::new("Footnote", note.block, []).body(note.text.body(), line));
        for tile in [&note.go, &note.close] {
            let (needed, room) = tile.label_fit(t, text);
            parts.push(Parts::new("Footnote", note.block, []).title(Rect { w: room, ..tile.rect() }, needed));
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    use crate::ui::gesture::Direction;

    const PW5: Rect = Rect::new(0, 0, 1236, 1648);

    fn note(label: &str, html: impl Into<String>, place: Place, t: &Theme) -> Footnote {
        let note = Note { label: label.into(), html: html.into() };
        let mut footnote = Footnote::new(&note, Position("p".into()), None, 12, t, place, L10n::default());
        draw(&mut footnote, t);
        footnote
    }
    fn draw(footnote: &mut Footnote, t: &Theme) {
        let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), Vec::new());
        let screen = footnote.place.screen;
        let mut canvas = Canvas::new(screen.w as u32, screen.h as u32);
        let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, t, &mut hints);
        footnote.prepare(&mut cx);
        footnote.mark_page(&[], &mut cx);
        footnote.draw(&mut cx);
    }
    fn place(screen: Rect, hand: Side, marker: Rect) -> Place {
        Place { screen, hand, marker, lines: Rc::default() }
    }
    fn tap(footnote: &mut Footnote, p: Point) -> Option<FootnoteEvent> {
        footnote.on_gesture(&Gesture::Down(p));
        footnote.on_gesture(&Gesture::Tap(p))
    }

    #[test]
    fn notes_keep_their_text_and_styles_after_their_number() {
        let t = Theme::for_dpi(300);
        let at = || place(PW5, Side::Right, Rect::new(100, 100, 20, 20));
        let html = "<div><div><b></b></div><div> Second note, with <i>italic</i> words.</div><div></div></div>";
        let f = note("2", html, at(), &t);
        let [StyledBlock::Paragraph(p)] = f.text.blocks() else { panic!("one paragraph") };
        assert_eq!(p.text, "Second note, with italic words.");
        let italic = |s: &crate::gfx::StyledSpan| {
            &p.text[s.bytes.clone()] == "italic" && s.style.contains(crate::gfx::SpanStyle::ITALIC)
        };
        assert!(p.spans.iter().any(italic));
        assert_eq!(p.base.size, t.pt(12.0), "at the size asked for");
        // A sign counts as a number; linked words don't, and there is no
        // column for them.
        for (label, number) in [("12", "12"), ("iv", "iv"), ("*", "*"), ("Gilfanon a · Davrobel", ""), ("", "")] {
            let f = note(label, html, at(), &t);
            assert_eq!(f.number, number);
            assert_eq!(f.text.body().x > f.field.x + f.stand().field_side(&t), !number.is_empty());
        }
        let f = note("1", "<div>הערה קצרה.</div>", at(), &t);
        assert!(f.number_rect.x > f.text.body().right(), "before a text that starts at the right");
        // A number the text repeats is left out of it, but not one it goes on from.
        for (label, html, text) in [
            ("12", "<p><b>12.</b> See <i>there</i>.</p>", "See there."),
            ("1", "<p>[1] See.</p>", "See."),
            ("*", "<p>* See.</p>", "See."),
            ("12", "<p>12 of them.</p>", "12 of them."),
            ("1", "<p>1.5 million.</p>", "1.5 million."),
            ("c", "<p>c. 1900</p>", "c. 1900"),
            ("1", "<p>1</p>", "1"),
        ] {
            let f = note(label, html, at(), &t);
            let StyledBlock::Paragraph(p) = &f.text.blocks()[0] else { panic!("no text") };
            assert_eq!(p.text, text);
            let mut slanted = p.spans.iter().filter(|span| span.style.contains(crate::gfx::SpanStyle::ITALIC));
            assert!(slanted.all(|span| &p.text[span.bytes.clone()] == "there"), "{:?}", p.spans);
        }
        let f = note("*", "<div></div>", at(), &t);
        assert!(matches!(&f.text.blocks()[0], StyledBlock::Paragraph(p) if p.text == "This note has no text."));
    }

    #[test]
    fn the_block_is_as_low_as_its_text_and_a_long_one_has_pages() {
        let t = Theme::for_dpi(300);
        for screen in [PW5, Rect::new(0, 0, 1648, 1236)] {
            for hand in [Side::Right, Side::Left] {
                let at = || place(screen, hand, Rect::new(600, 200, 20, 20));
                let mut word = note("1", "<div>Ibid.</div>", at(), &t);
                let tiles = 2 * t.sizes.tile_h_quick + t.sizes.gap + 2 * t.sizes.pad_panel;
                assert_eq!((word.block.h, word.block.bottom()), (tiles, screen.bottom()));
                assert_eq!(word.go.rect().x < word.field.x, hand == Side::Left);
                assert!(word.foot.arrows().is_none());
                assert!(matches!(tap(&mut word, Point::new(600, 20)), Some(FootnoteEvent::Close)));
                let (go, close, text) = (word.go.rect(), word.close.rect(), word.text.body());
                assert!(matches!(tap(&mut word, go.center()), Some(FootnoteEvent::GoTo(p)) if p.0 == "p"));
                assert!(matches!(tap(&mut word, close.center()), Some(FootnoteEvent::Close)));
                assert!(tap(&mut word, text.center()).is_none());

                let html = "<p>A long note sentence goes on.</p>";
                let mut long = note("1", html, at(), &t);
                for sentences in 2.. {
                    long = note("1", html.repeat(sentences * sentences), at(), &t);
                    if long.text.pager.pages == 3 {
                        break;
                    }
                }
                assert!((long.block.h - screen.h * 3 / 5).abs() <= 1, "{:?}", long.block);
                let [back, on] = long.foot.arrows().expect("arrows");
                assert!(long.text.body().bottom() < on.y && long.field.contains_rect(&on));
                assert!(tap(&mut long, on.center()).is_none());
                let (from, to) = (long.text.body().center(), long.text.body().center());
                assert!(long.on_gesture(&Gesture::Swipe { dir: Direction::Left, from, to }).is_none());
                draw(&mut long, &t);
                assert_eq!(long.text.pager.page, 2);
                assert_eq!(long.foot.turns().map(|turns| (turns.on, turns.count.as_str())), Some((false, "3 of 3")));
                tap(&mut long, back.center());
                assert_eq!(long.text.pager.page, 1);
            }
        }
    }

    #[test]
    fn the_number_stays_in_view() {
        let t = Theme::for_dpi(300);
        // The page moves up by as much as the block hides of its line and the
        // one under it.
        for (y, moves) in [(300, false), (1590, true)] {
            let f = note("1", "<div>Ibid.</div>", place(PW5, Side::Right, Rect::new(600, y, 20, 40)), &t);
            let lift = f.stand().lift(f.block, &t);
            assert_eq!(lift > 0, moves);
            assert!(y + 40 - lift <= f.block.y);
            let mut f = f;
            f.page_changed();
            assert_eq!(f.stand().lift(f.block, &t), 0, "the number is elsewhere");
        }
        // In landscape the block goes to the other side.
        let wide = Rect::new(0, 0, 1648, 1236);
        for (x, y, right) in [(300, 1100, true), (1400, 1100, false), (1400, 100, true)] {
            let f = note("1", "<div>Ibid.</div>", place(wide, Side::Right, Rect::new(x, y, 20, 40)), &t);
            assert_eq!(f.block.x > 0, right, "a number at {x}, {y}");
            assert!(f.block.w < wide.w / 2 + t.mm(1.0) && f.stand().lift(f.block, &t) == 0);
        }
    }
}
