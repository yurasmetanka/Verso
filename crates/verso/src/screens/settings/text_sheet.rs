//! A sheet of plain text in pages, over a settings page: a folder's full path,
//! what is wrong with a dictionary.

use crate::geom::Rect;
use crate::gfx::{HAlign, TextRenderer, TextStyle};
use crate::platform::{KeyAction, RefreshMode};
use crate::screens::EventCx;
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{Pager, Sheet};

pub(super) struct TextSheet {
    sheet: Sheet,
    pager: Pager,
    pages: Vec<String>,
    content: String,
    text: Rect,
}

impl TextSheet {
    pub(super) fn new(t: &Theme, screen: Rect, title: &str, content: String) -> Self {
        let sheet = Sheet::open(title, screen.h * 3 / 4, screen, t);
        let area = sheet.content(t);
        let mut pager = Pager::new(1);
        pager.place(Rect::new(area.x, area.bottom() - t.mm(11.0), area.w, t.mm(11.0)), t);
        let text = Rect { h: area.h - t.mm(13.0), ..area };
        Self { sheet, pager, pages: Vec::new(), content, text }
    }

    pub(super) fn draw(&mut self, cx: &mut DrawCx) {
        if self.pages.is_empty() {
            self.pages = text_pages(cx.text, &self.content, cx.theme.body, self.text);
            self.pager.set(0, self.pages.len());
        }
        self.sheet.draw(cx);
        if let Some(page) = self.pages.get(self.pager.page) {
            let height = cx.text.measure(page, cx.theme.body, Some(self.text.w as f32)).1.ceil() as i32;
            cx.paragraph(page, cx.theme.body, Rect { h: height.min(self.text.h), ..self.text }, HAlign::Left);
        }
        self.pager.draw(cx);
    }

    /// True when the sheet should close.
    pub(super) fn on_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
        if self.sheet.on_gesture(g) {
            return true;
        }
        let page = self.pager.page;
        self.pager.on_gesture(g);
        if let Gesture::Swipe { dir, .. } = g {
            self.pager.on_swipe(*dir);
        }
        if page != self.pager.page {
            refresh_sheet_page(self.sheet.rect(), cx);
        }
        false
    }

    pub(super) fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) {
        if self.pager.on_key(key).is_some() {
            refresh_sheet_page(self.sheet.rect(), cx);
        }
    }
}

/// Cleans a text sheet after a page change with `Ui`, never a flash, like
/// a page of a book's text.
fn refresh_sheet_page(rect: Rect, cx: &mut EventCx) {
    cx.refresh(rect, RefreshMode::Ui);
}

fn text_pages(renderer: &mut TextRenderer, content: &str, style: TextStyle, area: Rect) -> Vec<String> {
    let mut pages = Vec::new();
    let mut rest = content;
    while !rest.is_empty() {
        let boundaries: Vec<_> =
            rest.char_indices().map(|(i, _)| i).take(4096).chain(std::iter::once(rest.len())).collect();
        let mut low = 1;
        let mut high = boundaries.len() - 1;
        while low < high {
            let mid = (low + high).div_ceil(2);
            if renderer.measure(&rest[..boundaries[mid]], style, Some(area.w as f32)).1 <= area.h as f32 {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        let end = boundaries[low];
        pages.push(rest[..end].to_owned());
        rest = &rest[end..];
    }
    pages
}

#[cfg(test)]
pub(super) fn fit_samples(t: &Theme, screen: Rect) -> Vec<crate::ui::fit::Parts> {
    let sheet = TextSheet::new(t, screen, "Details", "A long line of details. ".repeat(200));
    let line = t.body.line_height().ceil() as i32;
    vec![crate::ui::fit::Parts::new("Text", sheet.sheet.rect(), [sheet.pager.rect()]).body(sheet.text, line)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;

    #[test]
    fn long_unicode_paths_take_pages_which_turn_without_a_flash() {
        let theme = Theme::for_dpi(167);
        let mut text = TextRenderer::new();
        let content = format!("Title\n\nAuthor\n\nFile: {}", "Папка 世界 / ".repeat(300));
        let area = Rect::new(0, 0, 400, 500);
        let pages = text_pages(&mut text, &content, theme.body, area);
        assert!(pages.len() > 1);
        assert_eq!(pages.concat(), content);
        for page in &pages {
            assert!(text.measure(page, theme.body, Some(area.w as f32)).1 <= area.h as f32);
        }
        // Paging the sheet cleans it with `Ui` in both modes, never a flash.
        let screen = Rect::new(0, 0, 600, 800);
        for dark in [false, true] {
            let mut details = TextSheet::new(&theme, screen, "Details", content.clone());
            details.pager.set(0, pages.len());
            let mut forced = Vec::new();
            let swipe = Gesture::Swipe {
                dir: crate::ui::gesture::Direction::Left,
                from: Point::new(500, 600),
                to: Point::new(100, 600),
            };
            let closed = details.on_gesture(
                &swipe,
                &mut EventCx {
                    theme: &theme,
                    screen,
                    l10n: crate::i18n::L10n::default(),
                    now: std::time::Instant::now(),
                    battery: None,
                    dark,
                    toast: &mut None,
                    forced: &mut forced,
                    needs_redraw: &mut false,
                    swipe: &mut None,
                },
            );
            assert!(!closed);
            assert_eq!(details.pager.page, 1);
            assert_eq!(
                forced,
                [crate::platform::Update { rect: details.sheet.rect(), mode: RefreshMode::Ui }],
                "dark: {dark}"
            );
        }
    }
}
