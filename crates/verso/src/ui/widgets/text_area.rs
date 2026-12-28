//! The field a note is written in: a white tile over the keys (`Keyboard::head`)
//! with the text in wrapped lines, and an × that empties it. Editing shares the
//! single-line field's grapheme-safe logic, and the text scrolls by lines to
//! keep the caret in view. There is no newline key; line breaks already in a
//! value (an imported note) are kept.

use unicode_segmentation::UnicodeSegmentation;

use super::text_field;
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextStyle, Weight};
use crate::platform::{RefreshMode, TextInput};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_FILL, INK_SOFT, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};

/// The height that shows `LINES` lines: 206 px at 300 dpi.
pub const TEXT_AREA_H_MM: f32 = 17.44;
const LINES: usize = 4;
/// From one line to the next, and the caret's height.
const LINE_MM: f32 = 3.9;
/// Left of the text.
const PAD_MM: f32 = 2.37;
/// The × has a square at the top of the right side; the text stays left of it.
const CLEAR_MM: f32 = 7.62;
const CARET_W_MM: f32 = 0.34;

#[derive(Default)]
pub struct TextArea {
    value: String,
    cursor: usize,
    rect: Rect,
    clear: Press,
    /// The first wrapped line shown.
    scroll: usize,
    /// In gray while it is empty.
    placeholder: String,
    /// The most characters the text may hold; longer inserts are cut short.
    limit: usize,
}

impl TextArea {
    pub fn new(placeholder: impl Into<String>, limit: usize) -> Self {
        Self { placeholder: placeholder.into(), limit, ..Self::default() }
    }
    pub fn value(&self) -> &str {
        &self.value
    }
    /// Replaces the text (cut to the limit) and puts the cursor at its end.
    pub fn set_value(&mut self, text: &str) {
        self.value.clear();
        self.cursor = 0;
        self.scroll = 0;
        let mut count = 0;
        for g in text.graphemes(true) {
            count += g.chars().count();
            if count > self.limit {
                break;
            }
            self.value.push_str(g);
        }
        self.cursor = self.value.len();
    }
    /// True when no more characters fit.
    pub fn full(&self) -> bool {
        self.value.chars().count() >= self.limit
    }
    pub fn place(&mut self, rect: Rect) {
        self.rect = rect;
    }
    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.rect
    }
    /// The ×, which there is only with something to empty.
    pub fn clear_rect(&self, t: &Theme) -> Option<Rect> {
        let side = t.mm(CLEAR_MM);
        (!self.value.is_empty()).then(|| Rect::new(self.rect.right() - side, self.rect.y, side, side))
    }
    /// Whether the × is held down: all of it that shows a press.
    pub fn is_pressed(&self) -> bool {
        self.clear.is_down()
    }
    /// Whether the × was tapped.
    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> bool {
        let clear = self.clear_rect(t).unwrap_or_default();
        matches!(self.clear.on_gesture(g, clear), Some(PressEvent::Tap | PressEvent::LongPressEnd))
    }
    /// Returns true only when the text changed.
    pub fn edit(&mut self, input: &TextInput) -> bool {
        if let TextInput::Insert(text) = input {
            let room = self.limit.saturating_sub(self.value.chars().count());
            let mut taken = String::new();
            let mut count = 0;
            for g in text.graphemes(true) {
                count += g.chars().filter(|c| !c.is_control()).count();
                if count > room {
                    break;
                }
                taken.push_str(g);
            }
            return text_field::edit(&mut self.value, &mut self.cursor, &TextInput::Insert(taken));
        }
        text_field::edit(&mut self.value, &mut self.cursor, input)
    }
    fn style(t: &Theme) -> TextStyle {
        TextStyle { weight: Weight::Regular, ..t.text.bar_title.style }
    }
    /// The lines' area.
    fn text_rect(&self, t: &Theme) -> Rect {
        let h = LINES as i32 * t.mm(LINE_MM);
        let w = self.rect.w - t.mm(PAD_MM) - t.mm(CLEAR_MM);
        Rect::new(self.rect.x + t.mm(PAD_MM), self.rect.y + (self.rect.h - h) / 2, w, h)
    }
    pub fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        cx.canvas.fill_rounded_rect(self.rect, t.sizes.radius_tile as f32, PAPER);
        if let Some(clear) = self.clear_rect(t) {
            let ink = if self.clear.is_down() {
                cx.canvas.fill_rounded_rect(clear, t.sizes.radius_tile as f32, INK_FILL);
                cx.hint(clear, RefreshMode::Fast);
                PAPER
            } else {
                INK
            };
            cx.icon(Icon::Close, clear, t.sizes.icon_small, ink);
        }
        self.draw_words(cx, true);
    }
    fn draw_words(&mut self, cx: &mut DrawCx, with_caret: bool) {
        let t = cx.theme;
        let (inner, style, line_h) = (self.text_rect(t), Self::style(t), t.mm(LINE_MM));
        let caret = Rect::new(inner.x, inner.y, t.mm(CARET_W_MM), line_h);
        // Leave room at the right edge for the caret.
        let width = inner.w - 2 * caret.w;
        let starts = cx.text.line_starts(&self.value, style, width);
        let line = starts.partition_point(|&s| s <= self.cursor).saturating_sub(1);
        if line < self.scroll {
            self.scroll = line;
        } else if line >= self.scroll + LINES {
            self.scroll = line + 1 - LINES;
        }
        self.scroll = self.scroll.min(starts.len().saturating_sub(LINES));
        // The text's own lines are lower than the field's.
        let row_h = style.line_height() as i32;
        let rows = (self.scroll..starts.len().min(self.scroll + LINES)).zip(0..);
        for (row, i) in rows {
            let rect = Rect::new(inner.x, inner.y + i * line_h + (line_h - row_h) / 2, inner.w, row_h);
            cx.text.draw_wrapped(cx.canvas, &self.value, style, width, row..row + 1, rect);
        }
        let mut x = inner.x;
        if self.value.is_empty() {
            let words = Rect::new(inner.x + 3 * caret.w, inner.y + (line_h - row_h) / 2, width - 2 * caret.w, row_h);
            cx.line(&self.placeholder, style.gray(INK_SOFT), words, HAlign::Left);
        } else {
            x += cx.text.wrapped_caret_x(&self.value, style, width, line, self.cursor).ceil() as i32;
        }
        if with_caret {
            let y = inner.y + (line - self.scroll) as i32 * line_h;
            cx.fill(Rect { x: x.min(inner.right() - caret.w), y, ..caret }, INK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Canvas, IconRenderer, TextRenderer, shown_start};
    use crate::ui::theme::Theme;
    #[test]
    fn edits_graphemes_respects_the_limit_and_wraps_long_text() {
        let mut a = TextArea::new("Note", 10);
        a.edit(&TextInput::Insert("Яe\u{301}Z".into()));
        a.edit(&TextInput::Left);
        a.edit(&TextInput::Backspace);
        assert_eq!(a.value(), "ЯZ");
        a.edit(&TextInput::Insert("0123456789abc".into()));
        assert_eq!(a.value().chars().count(), 10, "inserts are cut at the limit");
        assert!(a.full());
        assert!(!a.edit(&TextInput::Insert("x".into())));
        a.set_value("line one\nline two");
        assert_eq!(a.value(), "line one\nl", "set_value keeps breaks and cuts at the limit");

        let t = Theme::for_dpi(300);
        let mut text = TextRenderer::new();
        let style = TextArea::style(&t);
        let long = "Calm reading notes wrap across several lines. ".repeat(40);
        let starts = text.line_starts(&long, style, 600);
        assert!(starts.len() > 10);
        assert!(starts.windows(2).all(|w| w[0] < w[1]) && starts.iter().all(|&s| long.is_char_boundary(s)));
        assert_eq!(text.line_starts("", style, 600), vec![0]);
        assert_eq!(text.line_starts("a\n\nb", style, 600).len(), 3);

        let mut a = TextArea::new("Note", 4000);
        a.edit(&TextInput::Insert(long.clone()));
        a.place(Rect::new(0, 0, 700, 206));
        let mut canvas = Canvas::new(700, 400);
        let mut icons = IconRenderer::default();
        a.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
        assert!(a.scroll > 0, "the cursor at the end scrolls the box");
        a.edit(&TextInput::Home);
        a.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
        assert_eq!(a.scroll, 0);
    }

    /// The words drawn with each row shaped on its own.
    fn draw_rows_alone(a: &TextArea, cx: &mut DrawCx) {
        let t = cx.theme;
        let (inner, style, line_h) = (a.text_rect(t), TextArea::style(t), t.mm(LINE_MM));
        let (row_h, caret_w) = (style.line_height() as i32, t.mm(CARET_W_MM));
        let starts = cx.text.line_starts(&a.value, style, inner.w - 2 * caret_w);
        let line = starts.partition_point(|&s| s <= a.cursor).saturating_sub(1);
        for k in a.scroll..starts.len().min(a.scroll + LINES) {
            let end = starts.get(k + 1).copied().unwrap_or(a.value.len());
            let start = shown_start(&a.value, &starts, k).min(end);
            let y = inner.y + (k - a.scroll) as i32 * line_h + (line_h - row_h) / 2;
            cx.line(a.value[start..end].trim_end(), style, Rect::new(inner.x, y, inner.w, row_h), HAlign::Left);
        }
        let start = shown_start(&a.value, &starts, line).min(a.cursor);
        let x = inner.x + cx.text.width(&a.value[start..a.cursor], style).ceil() as i32;
        let y = inner.y + (line - a.scroll) as i32 * line_h;
        cx.fill(Rect::new(x.min(inner.right() - caret_w), y, caret_w, line_h), INK);
    }

    #[test]
    fn rows_from_one_layout_and_the_cursor_x_are_unchanged() {
        let t = Theme::for_dpi(300);
        let mut text = TextRenderer::new();
        let mut icons = IconRenderer::default();
        let note = "To Tomorrow AV office, \"Lyrics\" — Ёлка gjpqy ÅÉ fi.\nA hard break,\n\nthen   spaces   wrapped. "
            .repeat(6);
        let mut a = TextArea::new("Note", 4000);
        a.set_value(&note);
        a.place(Rect::new(10, 20, 700, 206));
        let mut checked = 0;
        loop {
            let mut drawn = Canvas::new(720, 460);
            a.draw_words(&mut DrawCx::english(&mut drawn, &mut text, &mut icons, &t, &mut Vec::new()), true);
            let mut alone = Canvas::new(720, 460);
            draw_rows_alone(&a, &mut DrawCx::english(&mut alone, &mut text, &mut icons, &t, &mut Vec::new()));
            assert!(drawn.raw() == alone.raw(), "cursor at {} (scroll {})", a.cursor, a.scroll);
            checked += 1;
            if a.cursor == 0 {
                break;
            }
            for _ in 0..7 {
                a.edit(&TextInput::Left);
            }
        }
        assert!(checked > 50 && a.scroll == 0, "the cursor walked back to the top");
    }

    fn drawn_caret_pos(a: &mut TextArea, text: &mut TextRenderer, t: &Theme) -> (i32, i32) {
        let w = (a.rect.right() + 20) as u32;
        let h = (a.rect.bottom() + 20) as u32;
        let mut icons = IconRenderer::default();
        let mut unfocused = Canvas::new(w, h);
        a.draw_words(&mut DrawCx::english(&mut unfocused, text, &mut icons, t, &mut Vec::new()), false);
        let mut focused = Canvas::new(w, h);
        a.draw_words(&mut DrawCx::english(&mut focused, text, &mut icons, t, &mut Vec::new()), true);

        let mut u_gray = vec![0u8; (w * h) as usize];
        let mut f_gray = vec![0u8; (w * h) as usize];
        unfocused.copy_gray(unfocused.bounds(), &mut u_gray, w as usize, false);
        focused.copy_gray(focused.bounds(), &mut f_gray, w as usize, false);
        for y in 0..h as usize {
            for x in 0..w as usize {
                if u_gray[y * w as usize + x] != f_gray[y * w as usize + x] {
                    return (x as i32, y as i32);
                }
            }
        }
        panic!("no caret drawn");
    }

    #[test]
    fn wrapped_rtl_caret_placement() {
        let t = Theme::for_dpi(300);
        let mut text = TextRenderer::new();
        let line_h = t.mm(LINE_MM);

        let mut a = TextArea::new("Note", 500);
        a.place(Rect::new(10, 10, 300, 206));
        let inner = a.text_rect(&t);
        let width = inner.w - 2 * t.mm(CARET_W_MM);
        let value = "ألف باء تاء ثاء جيم حاء خاء دال ذال راء زاي سين شين صاد ضاد طاء ظاء عين غين فاء";
        a.set_value(value);
        let starts = text.line_starts(value, TextArea::style(&t), width);
        assert!(starts.len() > LINES, "more RTL rows than show: {starts:?}");

        // End of wrapped RTL text: scrolled to bottom, caret at left edge.
        let (x_end, y_end) = drawn_caret_pos(&mut a, &mut text, &t);
        assert!(a.scroll > 0, "cursor at end should scroll wrapped RTL TextArea");
        assert!(x_end >= inner.x && x_end <= inner.x + 1, "RTL end caret {x_end} vs {}", inner.x);
        assert!(y_end >= inner.y + line_h, "caret should sit below the first row: {y_end}");

        // Home: row 0, caret at right edge of row 0.
        a.edit(&TextInput::Home);
        let (x_home, y_home) = drawn_caret_pos(&mut a, &mut text, &t);
        assert_eq!(a.scroll, 0);
        assert!(x_home > inner.x + 20, "row 0 start should be on right: {x_home}");
        assert!(y_home < inner.y + line_h, "row 0 caret y: {y_home}");

        // Advancing within row 0 moves caret left on row 0.
        a.edit(&TextInput::Right);
        let (x_r1, y_r1) = drawn_caret_pos(&mut a, &mut text, &t);
        assert!(x_r1 < x_home, "advancing in row 0 should move caret left: {x_home} -> {x_r1}");
        assert_eq!(y_r1, y_home);

        // Moving to the start of row 1 jumps down one line and back to the right edge.
        a.cursor = starts[1];
        let (x_row1, y_row1) = drawn_caret_pos(&mut a, &mut text, &t);
        assert_eq!(y_row1, y_home + line_h);
        assert!(x_row1 > inner.x + 20, "row 1 start should sit on right edge: {x_row1}");

        // Mixed RTL/LTR wrapped row: embedded LTR moves caret right.
        let mut mixed = TextArea::new("Note", 500);
        mixed.place(Rect::new(10, 10, 380, 206));
        let m_inner = mixed.text_rect(&t);
        let m_val = "كتاب عنوانه: Hello world! نهاية";
        mixed.set_value(m_val);
        let (mx_end, _) = drawn_caret_pos(&mut mixed, &mut text, &t);
        assert!(mx_end >= m_inner.x && mx_end <= m_inner.x + 1, "mixed end caret {mx_end} vs {}", m_inner.x);
        mixed.cursor = m_val.find("Hello").unwrap();
        let (mx_h, my_h) = drawn_caret_pos(&mut mixed, &mut text, &t);
        mixed.cursor += 4; // after "Hell"
        let (mx_o, my_o) = drawn_caret_pos(&mut mixed, &mut text, &t);
        assert_eq!(my_h, my_o);
        assert!(mx_o > mx_h, "advancing in wrapped embedded LTR should move caret right: {mx_h} -> {mx_o}");
    }
}
