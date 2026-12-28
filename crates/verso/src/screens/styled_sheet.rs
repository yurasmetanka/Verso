//! A sheet of styled text (bold, italic, paragraphs) with pages, laid out
//! with the dictionary's renderer: a book's synopsis. A text that
//! fits on one page gets a bottom sheet just its height.
use crate::i18n::L10n;
use crate::{
    geom::Rect,
    gfx::{Family, StyledBlock, TextRenderer},
    screens::{dictionary::styled_blocks, paged_text::PagedText},
    ui::{gesture::Gesture, theme::Theme, widget::DrawCx, widgets::Sheet},
};

pub struct StyledSheet {
    pub(crate) sheet: Sheet,
    screen: Rect,
    pub(crate) text: PagedText,
}

/// `html` as styled text in `family`, or `empty` in the dictionary's font when
/// there is nothing in it.
pub fn styled_text(html: &str, empty: &str, family: Family, t: &Theme, l10n: L10n) -> Vec<StyledBlock> {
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

impl StyledSheet {
    /// `sheet` is the largest the sheet may be. An empty text shows `empty`
    /// instead; `what` names the text in a layout error, e.g. "note". The
    /// text is drawn in `family`, `empty` in the dictionary's font.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sheet: Sheet,
        screen: Rect,
        html: &str,
        empty: &str,
        what: &'static str,
        family: Family,
        t: &Theme,
        l10n: L10n,
    ) -> Self {
        let blocks = styled_text(html, empty, family, t, l10n);
        let mut result = Self { sheet, screen, text: PagedText::new(blocks, what) };
        result.place(t, None);
        result
    }

    /// Places the text on the sheet; `fit` is the body height a one-page text
    /// needs, for a shorter bottom sheet.
    fn place(&mut self, t: &Theme, fit: Option<i32>) {
        let bottom = t.mm(3.0);
        if let Some(body) = fit {
            let title = self.sheet.title.clone();
            let height = t.mm(13.0) + body + bottom;
            self.sheet = Sheet::open(title, height.min(self.sheet.rect().h), self.screen, t);
        }
        let content = self.sheet.content(t);
        let floor = self.sheet.rect().bottom() - bottom;
        self.text.place(Rect::new(content.x, content.y, content.w, (floor - content.y).max(1)), t);
    }

    /// A bottom sheet shrinks to a text that fits one page.
    fn lay_out(&mut self, text: &mut TextRenderer, t: &Theme) {
        if self.text.laid_out() {
            return;
        }
        self.text.lay_out(text);
        if let Some(needed) = self.text.one_page_height()
            && needed < self.text.body().h
        {
            self.place(t, Some(needed));
            self.text.lay_out(text);
        }
    }

    pub fn visual_state(&self) -> (bool, (usize, usize, bool, bool)) {
        (self.sheet.is_pressed(), self.text.visual_state())
    }

    /// Whether the touch closed it.
    pub fn on_gesture(&mut self, g: &Gesture) -> bool {
        if self.sheet.on_gesture(g) {
            return true;
        }
        self.text.on_gesture(g);
        false
    }

    /// A page button turns a page as a swipe would; true when it did.
    pub fn on_key(&mut self, key: crate::platform::KeyAction) -> bool {
        self.text.on_key(key)
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        self.lay_out(cx.text, cx.theme);
        self.sheet.draw(cx);
        self.text.draw(cx);
    }
}
