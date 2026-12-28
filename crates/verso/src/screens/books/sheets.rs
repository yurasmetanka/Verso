//! The Books sheets: `Details` (a book's details, paged by `detail_pages`,
//! synopsis from `synopsis_html`, with a Reset for a book's reading stats) and
//! `ConfirmDelete`, which other screens use too, plus `refresh_sheet_page`.
use std::borrow::Cow;

use super::text::reading_stats;
use super::*;
use crate::i18n::L10n;
use crate::screens::format;

/// A synopsis as HTML for the styled text reader. Plain text (no tags) keeps
/// its paragraphs, which HTML would run together: blank lines part
/// paragraphs, single newlines break lines.
pub(crate) fn synopsis_html(text: &str) -> String {
    let markup = text
        .match_indices('<')
        .any(|(i, _)| text[i + 1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!'));
    if markup {
        return text.to_owned();
    }
    let escaped = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace("\r\n", "\n");
    let mut html = String::with_capacity(escaped.len() + 64);
    let mut paragraph = Vec::new();
    for line in escaped.lines().map(str::trim).chain([""]) {
        if line.is_empty() {
            if !paragraph.is_empty() {
                html.push_str(&format!("<p>{}</p>", paragraph.join("<br>")));
                paragraph.clear();
            }
        } else {
            paragraph.push(line);
        }
    }
    html
}

/// A sheet of paged plain text, e.g. book details or a full folder path.
pub(crate) struct Details {
    pub(super) sheet: Sheet,
    pub(super) pager: Pager,
    pub(super) pages: Vec<String>,
    pub(super) content: String,
    pub(super) text: Rect,
    /// A book's Reset (its reading stats) beside the pager, with its id;
    /// only for a book with time recorded.
    pub(super) reset: Option<(String, Button)>,
}
impl Details {
    pub(super) fn new(t: &Theme, screen: Rect, book: &Book, state: &BookState, l10n: L10n) -> Self {
        let author = if book.metadata.authors.is_empty() {
            l10n.t("book-author-unknown")
        } else {
            Cow::Borrowed(book.metadata.authors.as_str())
        };
        let series = format::series_label(&book.metadata, l10n)
            .map(|s| format!("\n\n{}", l10n.fmt("book-details-series", &[("series", s.into())])))
            .unwrap_or_default();
        let status_key = if state.hidden_from_continue {
            "book-details-status-removed"
        } else if state.pinned() {
            "book-details-status-pinned"
        } else {
            "book-details-status"
        };
        let err = book
            .error
            .as_ref()
            .map(|e| format!("\n\n{}", l10n.fmt("book-details-metadata-error", &[("error", e.as_str().into())])))
            .unwrap_or_default();
        let lang = format::language_describe(&book.metadata.language, state.language.as_ref(), l10n);
        let mut parts = vec![
            book.metadata.title.clone(),
            format!("{}{series}", l10n.fmt("book-details-author", &[("author", (&*author).into())])),
            l10n.fmt("book-details-language", &[("language", lang.into())]),
            l10n.fmt(status_key, &[("status", status(state, l10n).into())]),
        ];
        if let Some(name) = crate::library::format::BookFormat::label(&book.path) {
            parts.push(l10n.fmt("book-details-format", &[("format", name.into())]));
        }
        // The store folder's real path (.kobo/kepub) stays hidden; the file
        // name identifies the book.
        let file = if crate::library::format::is_store_book(&book.path) {
            book.path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
        } else {
            book.path.display().to_string()
        };
        if book.metadata.amazon.is_some() {
            parts.push(l10n.t("book-details-amazon").into_owned());
        } else {
            parts.push(format!("{}{err}", l10n.fmt("book-details-file", &[("path", file.into())])));
        }
        if let Some(stats) = reading_stats(state, l10n) {
            parts.push(stats);
        }
        let mut details = Self::from_text(t, screen, &l10n.t("book-details-title"), parts.join("\n\n"));
        if state.stats.as_ref().is_some_and(|s| s.read_secs > 0) {
            let row = details.pager.rect();
            let (w, h) = (t.mm(22.0).min(row.w / 3), t.mm(9.0).min(row.h));
            let mut button = Button::new(l10n.t("stats-reset-book"), ButtonKind::Secondary);
            button.place(Rect::new(row.right() - w, row.y + (row.h - h) / 2, w, h), t);
            details.pager.place(Rect { w: row.w - w - t.mm(2.0), ..row }, t);
            details.reset = Some((book.id.clone(), button));
        }
        details
    }
    pub(crate) fn from_text(t: &Theme, screen: Rect, title: &str, content: String) -> Self {
        let sheet = Sheet::open(title, screen.h * 3 / 4, screen, t);
        let area = sheet.content(t);
        let mut pager = Pager::new(1);
        pager.place(Rect::new(area.x, area.bottom() - t.mm(11.0), area.w, t.mm(11.0)), t);
        let text = Rect { h: area.h - t.mm(13.0), ..area };
        Self { sheet, pager, pages: Vec::new(), content, text, reset: None }
    }
    pub(crate) fn draw(&mut self, cx: &mut DrawCx) {
        if self.pages.is_empty() {
            self.pages = detail_pages(cx.text, &self.content, cx.theme.body, self.text);
            self.pager.set(0, self.pages.len());
        }
        self.sheet.draw(cx);
        if let Some(page) = self.pages.get(self.pager.page) {
            let height = cx.text.measure(page, cx.theme.body, Some(self.text.w as f32)).1.ceil() as i32;
            cx.paragraph(page, cx.theme.body, Rect { h: height.min(self.text.h), ..self.text }, HAlign::Left);
        }
        self.pager.draw(cx);
        if let Some((_, reset)) = &self.reset {
            reset.draw(cx);
        }
    }
    /// The book whose Reset was tapped, if it was. Before `on_gesture`.
    pub(super) fn reset_tapped(&mut self, g: &Gesture) -> Option<String> {
        let (id, button) = self.reset.as_mut()?;
        button.on_gesture(g).then(|| id.clone())
    }
    /// True when the sheet should close.
    pub(crate) fn on_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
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
    pub(crate) fn on_key(&mut self, key: crate::platform::KeyAction, cx: &mut EventCx) {
        if self.pager.on_key(key).is_some() {
            refresh_sheet_page(self.sheet.rect(), cx);
        }
    }
}

/// Cleans a text sheet after a page change with `Ui`, never a flash, like
/// the reader's footnote sheets.
pub(super) fn refresh_sheet_page(rect: Rect, cx: &mut EventCx) {
    cx.refresh(rect, RefreshMode::Ui);
}

/// "Delete dictionary?" with Cancel and Delete. Nothing is removed until
/// Delete. The library's own questions are panels (`question`).
pub(crate) struct ConfirmDelete<T> {
    pub(crate) target: T,
    pub(super) sheet: Sheet,
    pub(super) message: String,
    pub(super) text: Rect,
    pub(crate) cancel: Button,
    pub(crate) delete: Button,
}
impl<T> ConfirmDelete<T> {
    pub(crate) fn new(
        t: &Theme,
        screen: Rect,
        target: T,
        title: impl Into<String>,
        message: String,
        l10n: L10n,
    ) -> Self {
        Self::with_action(t, screen, target, title, message, l10n.t("common-delete"), Icon::Trash, l10n)
    }
    /// Like `new`, with another name and icon on the accepting button.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn with_action(
        t: &Theme,
        screen: Rect,
        target: T,
        title: impl Into<String>,
        message: String,
        action: impl Into<String>,
        icon: Icon,
        l10n: L10n,
    ) -> Self {
        let sheet = Sheet::open(title, t.mm(62.0).min(screen.h - t.top_bar), screen, t);
        let c = sheet.content(t);
        let buttons_y = c.bottom() - t.margin - t.button_h;
        let text = Rect { h: buttons_y - c.y - t.mm(3.0), ..c };
        let w = (c.w - t.mm(3.0)) / 2;
        let mut cancel = Button::new(l10n.t("common-cancel"), ButtonKind::Secondary);
        cancel.place(Rect::new(c.x, buttons_y, w, t.button_h), t);
        let mut delete = Button::new(action, ButtonKind::Primary).with_icon(icon);
        delete.place(Rect::new(c.right() - w, buttons_y, w, t.button_h), t);
        Self { target, sheet, message, text, cancel, delete }
    }
    pub(crate) fn draw(&self, cx: &mut DrawCx) {
        self.sheet.draw(cx);
        let height = cx.text.measure(&self.message, cx.theme.body, Some(self.text.w as f32)).1.ceil() as i32;
        cx.paragraph(&self.message, cx.theme.body, Rect { h: height.min(self.text.h), ..self.text }, HAlign::Left);
        self.cancel.draw(cx);
        self.delete.draw(cx);
    }
    /// What shows pressed: the close, Cancel and Delete buttons.
    pub(crate) fn visual_state(&self) -> [bool; 3] {
        [self.sheet.is_pressed(), self.cancel.is_pressed(), self.delete.is_pressed()]
    }

    /// Some(true) to delete, Some(false) to close without deleting.
    pub(crate) fn on_gesture(&mut self, g: &Gesture) -> Option<bool> {
        self.choose(g).map(|choice| choice == Choice::Yes)
    }

    /// The same, where Cancel means something else than closing it.
    pub(crate) fn choose(&mut self, g: &Gesture) -> Option<Choice> {
        if self.sheet.on_gesture(g) {
            return Some(Choice::Closed);
        }
        if self.cancel.on_gesture(g) {
            return Some(Choice::No);
        }
        self.delete.on_gesture(g).then_some(Choice::Yes)
    }

    #[cfg(test)]
    pub(crate) fn fit_parts(&self, t: &Theme, text: &mut crate::gfx::TextRenderer) -> crate::ui::fit::Parts {
        let needed = crate::ui::fit::text_h(text, &self.message, t.body, self.text.w);
        crate::ui::fit::Parts::new("ConfirmDelete", self.sheet.rect(), [self.cancel.rect(), self.delete.rect()])
            .body(self.text, needed)
    }
}

/// What was tapped on a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Yes,
    No,
    Closed,
}
pub(super) fn detail_pages(
    renderer: &mut crate::gfx::TextRenderer,
    content: &str,
    style: crate::gfx::TextStyle,
    area: Rect,
) -> Vec<String> {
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

/// The Books sheets in their fullest state, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(in crate::screens) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::{Parts, text_h};
    let line = |style: crate::gfx::TextStyle| style.line_height().ceil() as i32;
    let crash =
        CrashSheet::new(t, screen, crate::report::CrashNotice { filename: "crash-20261122-123000.txt".into() }, l10n);
    let details = Details::from_text(t, screen, &l10n.t("book-details-title"), "A long line of details. ".repeat(200));
    let read = BookState {
        stats: Some(crate::stats::BookStats { read_secs: 600, ..Default::default() }),
        ..Default::default()
    };
    let book_details = Details::new(t, screen, &crate::library::selection_tests::book(1), &read, l10n);
    let reset = book_details.reset.as_ref().unwrap().1.rect();
    let message = l10n.fmt("stats-reset-book-message", &[("title", "A book with quite a long title".into())]);
    let title = l10n.t("stats-reset-book-title");
    let confirm = ConfirmDelete::with_action(t, screen, (), title, message, l10n.t("stats-reset"), Icon::Trash, l10n);
    let mut samples = vec![
        Parts::new("CrashSheet", crash.sheet.rect(), [crash.ok.rect()])
            .body(crash.body, text_h(text, &crash.message(), t.small, crash.body.w)),
        Parts::new("Details", details.sheet.rect(), [details.pager.rect()]).body(details.text, line(t.body)),
        Parts::new("Book Details", book_details.sheet.rect(), [book_details.pager.rect(), reset])
            .body(book_details.text, line(t.body)),
        confirm.fit_parts(t, text),
    ];
    samples.extend(name_field::fit_samples(t, screen, text, l10n));
    samples.extend(selection::fit_samples(t, screen, text, l10n));
    samples.extend(move_page::fit_samples(t, screen, text, l10n));
    samples.extend(same_name::fit_samples(t, screen, text, l10n));
    samples.extend(panels::fit_samples(t, screen, text, l10n));
    samples.extend(question::fit_samples(t, screen, text, l10n));
    samples
}
