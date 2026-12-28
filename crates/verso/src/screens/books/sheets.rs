//! The Books sheets: `NameSheet` (naming a folder), `Details` (a book's
//! details, paged by `detail_pages`, synopsis from `synopsis_html`,
//! with a Reset for a book's reading stats),
//! and `ConfirmDelete`, plus `refresh_sheet_page`.
use std::borrow::Cow;

use super::text::reading_stats;
use super::*;
use crate::i18n::L10n;
use crate::screens::format;

#[derive(Clone)]
pub(super) enum NameOperation {
    Create(PathBuf),
    Rename(PathBuf),
}
pub(super) enum NameEvent {
    Submit,
    Cancel,
}
pub(super) struct NameSheet {
    pub(super) sheet: Sheet,
    pub(super) operation: NameOperation,
    pub(super) field: TextField,
    pub(super) keyboard: Keyboard,
    pub(super) submit: Button,
    pub(super) cancel: Button,
    pub(super) error: String,
    pub(super) error_rect: Rect,
}
impl NameSheet {
    pub(super) fn new(t: &Theme, screen: Rect, operation: NameOperation, store: &Store, l10n: L10n) -> Self {
        let (title, label, value) = match &operation {
            NameOperation::Create(_) => {
                (l10n.t("library-new-folder-title"), l10n.t("library-create-button"), String::new())
            }
            NameOperation::Rename(path) => {
                (l10n.t("library-rename-folder-title"), l10n.t("library-rename-button"), folder_name(path, l10n))
            }
        };
        let mut keyboard = Keyboard::new(store);
        keyboard.set_submit(label.clone());
        keyboard.visible = true;
        keyboard.place(screen, t);
        // Reserve the tallest language keyboard, keeping the editor stationary
        // while languages change and on the smaller simulator panels.
        let height = (screen.bottom() - keyboard.rect().y + t.target + t.mm(50.0)).min(screen.h - t.top_bar);
        let sheet = Sheet::open(title, height, screen, t);
        let area = sheet.content(t);
        let mut field = TextField::new(l10n.t("library-folder-name-placeholder"));
        field.edit(&TextInput::Insert(value));
        field.focused = true;
        let landscape = screen.w > screen.h;
        let field_w = if landscape { area.w * 3 / 5 - t.mm(3.0) } else { area.w };
        field.place(Rect::new(area.x, area.y, field_w, t.target));
        let error_rect =
            Rect::new(area.x, area.y + t.target + t.mm(1.0), area.w, t.mm(if landscape { 6.0 } else { 7.0 }));
        let y = error_rect.bottom() + t.mm(1.0);
        let width = (area.w - t.mm(3.0)) / 2;
        let mut submit = Button::new(label, ButtonKind::Primary);
        submit.place(Rect::new(area.right() - width, y, width, t.button_h), t);
        let mut cancel = Button::new(l10n.t("common-cancel"), ButtonKind::Secondary);
        cancel.place(Rect::new(area.x, y, width, t.button_h), t);
        if landscape {
            let width = (area.w - field_w - 2 * t.mm(3.0)) / 2;
            cancel.place(Rect::new(area.x + field_w + t.mm(3.0), area.y, width, t.target), t);
            submit.place(Rect::new(area.right() - width, area.y, width, t.target), t);
        }
        Self { sheet, operation, field, keyboard, submit, cancel, error: String::new(), error_rect }
    }
    pub(super) fn draw(&mut self, cx: &mut DrawCx) {
        self.sheet.draw(cx);
        self.field.draw(cx);
        cx.paragraph(&self.error, cx.theme.caption, self.error_rect, HAlign::Left);
        self.submit.draw(cx);
        self.cancel.draw(cx);
        self.keyboard.draw(cx);
    }
    pub(super) fn edit(&mut self, input: &TextInput) -> Option<NameEvent> {
        match input {
            TextInput::Submit => return Some(NameEvent::Submit),
            TextInput::Dismiss => {
                self.keyboard.visible = false;
                self.field.focused = false;
            }
            _ if self.field.focused && self.field.edit(input) => self.error.clear(),
            _ => {}
        }
        None
    }
    pub(super) fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> Option<NameEvent> {
        if self.keyboard.visible
            && let Some(input) = self.keyboard.on_gesture_inside(g, t)
        {
            return input.and_then(|i| self.edit(&i));
        }
        if self.sheet.on_gesture(g) || self.cancel.on_gesture(g) {
            return Some(NameEvent::Cancel);
        }
        if self.submit.on_gesture(g) {
            return Some(NameEvent::Submit);
        }
        if self.field.on_gesture(g) {
            self.field.focused = true;
            self.keyboard.visible = true;
        }
        None
    }
}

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
    /// What shows pressed: the close button, the pager and Reset.
    pub(crate) fn visual_state(&self) -> (bool, (usize, usize, bool, bool), bool) {
        (self.sheet.is_pressed(), self.pager.visual_state(), self.reset.as_ref().is_some_and(|(_, b)| b.is_pressed()))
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

/// What a library confirmation sheet acts on once accepted.
#[derive(Clone)]
pub(super) enum ConfirmRequest {
    /// Waiting for the worker's count before this becomes `Item`.
    CountItem(Target),
    /// Waiting for the worker's count before this becomes `Selection`.
    CountSelection(Vec<Target>),
    Item(Target),
    Selection(Vec<Target>),
    /// Mark the books (ids) of a folder or group (its name) finished or not.
    Mark(String, Vec<String>, bool),
    /// Reset the reading statistics of a book (its id).
    ResetStats(String),
}

/// "Delete book?" with Cancel and Delete. Nothing is removed until Delete.
/// Also asks before deleting a dictionary set.
pub(crate) struct ConfirmDelete<T> {
    pub(crate) target: T,
    pub(super) sheet: Sheet,
    pub(super) message: String,
    pub(super) text: Rect,
    pub(crate) cancel: Button,
    pub(crate) delete: Button,
    l10n: L10n,
    /// A count or confirmed operation is running; the sheet ignores touches.
    pub(super) working: bool,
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
        Self { target, sheet, message, text, cancel, delete, l10n, working: false }
    }
    pub(crate) fn draw(&self, cx: &mut DrawCx) {
        self.sheet.draw(cx);
        let height = cx.text.measure(&self.message, cx.theme.body, Some(self.text.w as f32)).1.ceil() as i32;
        cx.paragraph(&self.message, cx.theme.body, Rect { h: height.min(self.text.h), ..self.text }, HAlign::Left);
        self.cancel.draw(cx);
        self.delete.draw(cx);
    }
    /// What shows pressed: the close, Cancel and Delete buttons, and
    /// whether the sheet is counting or working (untouchable).
    pub(crate) fn visual_state(&self) -> ([bool; 3], bool) {
        ([self.sheet.is_pressed(), self.cancel.is_pressed(), self.delete.is_pressed()], self.working)
    }

    /// Some(true) to delete, Some(false) to close without deleting.
    pub(crate) fn on_gesture(&mut self, g: &Gesture) -> Option<bool> {
        if self.working {
            return None;
        }
        if self.sheet.on_gesture(g) || self.cancel.on_gesture(g) {
            return Some(false);
        }
        self.delete.on_gesture(g).then_some(true)
    }
}
impl ConfirmDelete<ConfirmRequest> {
    pub(super) fn start_counting(&mut self) {
        self.message = match &self.target {
            ConfirmRequest::CountItem(_) => self.l10n.t("library-counting-folder").into_owned(),
            ConfirmRequest::CountSelection(_) => self.l10n.t("library-counting-selection").into_owned(),
            _ => unreachable!("only a new folder or selection delete counts first"),
        };
        self.cancel.enabled = false;
        self.delete.enabled = false;
        self.working = true;
    }
    pub(super) fn finish_counting(&mut self, target: ConfirmRequest, message: String) {
        self.target = target;
        self.message = message;
        self.cancel.enabled = true;
        self.delete.enabled = true;
        self.working = false;
    }
    pub(super) fn start_working(&mut self) {
        self.message = match &self.target {
            ConfirmRequest::Selection(targets) => {
                let items = counted(targets.len(), CountNoun::Item, self.l10n);
                self.l10n.fmt("library-deleting-items", &[("items", items.into())])
            }
            ConfirmRequest::Item(_) => self.l10n.t("library-deleting").into_owned(),
            ConfirmRequest::CountItem(_) | ConfirmRequest::CountSelection(_) => {
                unreachable!("a counting sheet has no enabled accept button")
            }
            ConfirmRequest::ResetStats(_) => unreachable!("a reset starts its thread at once"),
            ConfirmRequest::Mark(..) => unreachable!("asked in a `Question`"),
        };
        self.cancel.enabled = false;
        self.delete.enabled = false;
        self.working = true;
    }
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
    let store = Store::at(std::env::temp_dir().join("verso-no-store"));
    let name =
        NameSheet::new(t, screen, NameOperation::Rename("/books/A folder with a long name".into()), &store, l10n);
    let error = text_h(text, "A folder with this name already exists.", t.caption, name.error_rect.w);
    let crash =
        CrashSheet::new(t, screen, crate::report::CrashNotice { filename: "crash-20261122-123000.txt".into() }, l10n);
    let details = Details::from_text(t, screen, &l10n.t("book-details-title"), "A long line of details. ".repeat(200));
    let read = BookState {
        stats: Some(crate::stats::BookStats { read_secs: 600, ..Default::default() }),
        ..Default::default()
    };
    let book_details = Details::new(t, screen, &crate::library::selection_tests::book(1), &read, l10n);
    let reset = book_details.reset.as_ref().unwrap().1.rect();
    let message =
        selection::selection_delete_message(&files::Contents { books: 12, folders: 2, other_files: 3 }, true, l10n);
    let confirm = ConfirmDelete::new(t, screen, (), l10n.t("library-delete-selection-title"), message, l10n);
    let (key, key_needed) = name.keyboard.submit_fit(text, l10n, t);
    let mut samples = vec![
        Parts::new("NameSheet", name.sheet.rect(), [name.cancel.rect(), name.submit.rect()])
            .body(name.error_rect, error)
            .keyboard(name.keyboard.rect()),
        Parts::new("NameSheet keyboard submit key", name.sheet.rect(), []).title(key, key_needed),
        Parts::new("CrashSheet", crash.sheet.rect(), [crash.ok.rect()])
            .body(crash.body, text_h(text, &crash.message(), t.small, crash.body.w)),
        Parts::new("Details", details.sheet.rect(), [details.pager.rect()]).body(details.text, line(t.body)),
        Parts::new("Book Details", book_details.sheet.rect(), [book_details.pager.rect(), reset])
            .body(book_details.text, line(t.body)),
        Parts::new("ConfirmDelete", confirm.sheet.rect(), [confirm.cancel.rect(), confirm.delete.rect()])
            .body(confirm.text, text_h(text, &confirm.message, t.body, confirm.text.w)),
    ];
    samples.extend(moving::fit_samples(t, screen, text, l10n));
    samples.extend(panels::fit_samples(t, screen, text, l10n));
    samples.extend(question::fit_samples(t, screen, text, l10n));
    samples
}
