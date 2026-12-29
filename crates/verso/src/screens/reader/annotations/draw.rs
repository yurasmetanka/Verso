//! Drawing the Notes page, its panels and the import.

use super::panel::{EntryText, Frame, place_and_date};
use super::view::{one_line, page_with_book};
use super::*;
use crate::ui::theme::{INK, INK_SOFT};

impl View {
    /// `way_back` is the number of the page being read.
    pub fn draw(
        &mut self,
        cx: &mut DrawCx,
        state: &State,
        numbering: PageNumbering<'_>,
        layout_busy: bool,
        way_back: Option<&str>,
    ) {
        if matches!(self.mode, Mode::Import) {
            return self.draw_import(cx, state);
        }
        if self.over_page.is_none() {
            self.shell.header.menu = state.load_error.is_none();
            self.lay_out(state, cx);
            self.shell.draw(cx, way_back);
            self.draw_list(cx, state);
        }
        if self.editing_note() {
            self.lift_to_note(cx);
            if let Mode::Note(editor) = &mut self.mode {
                editor.draw(cx);
            }
            return;
        }
        self.sync_panel(state, numbering, layout_busy, cx);
        if let Some(confirm) = &mut self.confirm {
            confirm.draw(cx);
        } else if let Some(panel) = self.open.as_mut().and_then(|open| open.panel.as_mut()).filter(|_| !cx.bare) {
            panel.draw(cx);
        }
    }

    /// Moves the list up for the entry whose note is written to stay above the
    /// editor, by whole entries of its column. One of the other column that is
    /// cut there or at the top isn't shown, nor is the page's bottom bar.
    fn lift_to_note(&self, cx: &mut DrawCx) {
        let Mode::Note(editor) = &self.mode else { return };
        let (NoteTarget::Existing(index), Some(top), None, false) =
            (&editor.target, editor.top(), &self.over_page, cx.bare)
        else {
            return;
        };
        let (Some(entry), Some(laid)) = (self.row_rect(*index), &self.laid) else { return };
        let places: Vec<(Rect, Rect)> = laid.places(self.shell.header.page).collect();
        let hidden = (entry.bottom() - top).max(0);
        let column = places.iter().filter(|(_, row)| row.x == entry.x);
        let starts = std::iter::once(0).chain(column.map(|(_, row)| row.y));
        let lift = starts.filter(|y| *y >= hidden).min().unwrap_or(entry.y).min(entry.y);
        let end = top + lift;
        let margin = cx.theme.sizes.margin_page;
        // Not the margins: the ring of the entry beside it reaches into them.
        let mut clear = |of: Rect, y: i32, to: i32| cx.fill(Rect { y, h: to - y, ..of }.inset_xy(margin, 0), PAPER);
        for &(head, row) in places.iter().filter(|(_, row)| *row != entry) {
            // A name doesn't stay without its row.
            if head.y < end && end < row.bottom() {
                clear(row, head.y, end);
            }
            for part in [head, row].into_iter().filter(|part| part.y < lift && lift < part.bottom()) {
                clear(part, lift, part.bottom());
            }
        }
        let foot = self.shell.list(cx.theme).bottom();
        if foot < end {
            cx.fill(Rect { y: foot, h: end - foot, ..self.screen }, PAPER);
        }
        cx.canvas.shift_up(lift, PAPER);
    }

    fn draw_import(&mut self, cx: &mut DrawCx, state: &State) {
        let t = cx.theme;
        cx.canvas.fill(PAPER);
        self.top.draw(cx);
        self.field.draw(cx);
        let stale = self.preview_path.as_ref().is_none_or(|p| p != std::path::Path::new(self.field.value()));
        let status = if state.importing {
            cx.l10n.t("notes-import-validating").into_owned()
        } else if let Some(e) = &state.import_error {
            cx.l10n.fmt("notes-import-error", &[("error", e.as_str().into())])
        } else if state.nothing_to_import && !stale {
            cx.l10n.t("notes-import-nothing").into_owned()
        } else if state.preview.is_some() && stale {
            cx.l10n.t("notes-import-path-changed").into_owned()
        } else if state.preview.is_some() {
            import_summary(&state.preview_counts(), cx.l10n)
        } else {
            cx.l10n.t("notes-import-choose-file").into_owned()
        };
        cx.paragraph(
            &status,
            t.body,
            Rect { y: self.body.y + t.target + t.mm(4.0), h: self.body.h - t.target - t.mm(4.0), ..self.body },
            HAlign::Left,
        );
        let ready_to_confirm = state.preview.is_some()
            && self.preview_path.as_ref().is_some_and(|p| p == std::path::Path::new(self.field.value()));
        self.primary.label =
            cx.l10n.t(if ready_to_confirm { "notes-import-confirm" } else { "notes-import-preview" }).into_owned();
        self.primary.enabled = !state.importing && !state.pending && !state.resolving;
        self.primary.draw(cx);
        if self.keyboard.visible {
            cx.take_touches();
        }
        self.keyboard.draw(cx);
    }

    fn draw_list(&mut self, cx: &mut DrawCx, state: &State) {
        let t = cx.theme;
        if self.rows.is_empty() {
            self.draw_empty(cx, state);
        }
        let picked = match &self.open {
            Some(open) => match open.about {
                About::Entry(index) => self.rows.iter().position(|row| row.index == index),
                About::List => None,
            },
            None => None,
        };
        if let Some(laid) = &self.laid {
            laid.draw(cx, &self.rows, self.shell.header.page, picked);
        }
        let message = &self.message;
        let mut line = Rect { h: t.text.detail.line, ..message.text };
        for text in &message.lines {
            cx.label(text, t.text.detail, INK_SOFT, line, HAlign::Left);
            line.y += line.h;
        }
        if matches!(message.what, What::Retry(_)) {
            self.retry.dimmed = state.pending;
            self.retry.draw(cx);
        }
    }

    /// The corner tap was switched while the page is open (quick settings).
    pub fn set_corner(&mut self, on: bool) {
        self.corner = on;
    }

    /// How to make the first entry.
    pub(super) fn empty_hint(&self) -> Cow<'static, str> {
        self.l10n.t(match (self.fixed, self.corner) {
            (false, true) => "notes-empty-hint",
            (false, false) => "notes-empty-hint-menu",
            (true, true) => "notes-empty-bookmark-hint",
            (true, false) => "notes-empty-bookmark-hint-menu",
        })
    }

    /// What stands in the first row's place when there is none.
    fn draw_empty(&self, cx: &mut DrawCx, state: &State) {
        let t = cx.theme;
        let l10n = cx.l10n;
        let area = self.shell.list(t).inset_xy(t.sizes.margin_page, 0);
        let title = Rect { y: area.y + t.mm(2.7), h: t.text.row_title.line, ..area };
        let detail = Rect { y: title.bottom() + t.mm(0.7), w: area.w.min(t.mm(91.4)), h: area.h / 2, ..area };
        let (text, hint) = if let Some(error) = &state.load_error {
            let error = l10n.fmt("notes-load-error", &[("error", error.as_str().into())]);
            cx.paragraph(&error, t.body, Rect { y: title.y, h: area.h / 2, ..area }, HAlign::Left);
            return;
        } else if !state.ready {
            (l10n.t("notes-loading"), None)
        } else if let Some(color) = self.chip {
            let color = color_name(color, l10n).to_lowercase();
            (Cow::Owned(l10n.fmt("notes-no-color-highlights", &[("color", color.into())])), None)
        } else {
            match self.show {
                Show::Highlights => (l10n.t("notes-empty-highlights"), None),
                Show::Bookmarks => (l10n.t("notes-empty-bookmarks"), None),
                Show::All => (l10n.t("notes-empty-title"), Some(self.empty_hint())),
            }
        };
        cx.label(&text, t.text.row_title, INK, title, HAlign::Left);
        let Some(hint) = hint else { return };
        let style = t.text.detail;
        let mut line = Rect { h: style.line, ..detail };
        for wrapped in cx.text.wrap(&hint, style.style, line.w, 4).lines {
            cx.label(&wrapped.text, style, INK_SOFT, line, wrapped.align());
            line.y += line.h;
        }
    }

    /// Builds the open panel, or sets its tiles as the entries are now.
    fn sync_panel(&mut self, state: &State, numbering: PageNumbering<'_>, layout_busy: bool, cx: &mut DrawCx) {
        let (Some(about), t) = (self.open.as_ref().map(|open| open.about), cx.theme) else { return };
        let entry = match about {
            About::Entry(index) => match self.entry_text(index, state, numbering) {
                Some(text) => Some((index, text)),
                None => {
                    self.open = None;
                    return;
                }
            },
            About::List => None,
        };
        let page = if self.over_page.is_some() { self.screen } else { self.shell.page() };
        let frame = Frame {
            side: self.shell.side(),
            page,
            beside: self.over_page.as_deref(),
            color: self.color,
            l10n: self.l10n,
        };
        let Some(open) = &mut self.open else { return };
        let Some((index, text)) = entry else {
            open.sync_list(self.subset.is_some(), &frame, t);
            for show in [Show::All, Show::Highlights, Show::Bookmarks] {
                open.mark(Tap::Show(show), show == self.show, false);
            }
            for color in Color::ALL {
                open.mark(Tap::Color(color), self.chip == Some(color), false);
            }
            open.mark(Tap::Export, false, !state.can_export());
            open.mark(Tap::Import, false, !state.can_import());
            open.says_why(Tap::Import, true);
            return;
        };
        open.sync_entry(text, &frame, t);
        let a = &state.collection.records[index];
        for style in Style::ALL {
            open.mark(Tap::Style(style), a.style == style, false);
        }
        for color in Color::ALL {
            open.mark(Tap::Color(color), a.color == color, false);
        }
        // Gray only for an entry without a page to go to; while saving or
        // checking, a tap says that it isn't ready.
        let lost = !state.checking() && state.pages_of(index).is_none();
        open.mark(Tap::Adjust, false, lost || layout_busy);
        open.mark(Tap::Open, false, lost);
        open.says_why(Tap::Adjust, !lost);
    }

    /// What the panel about entry `index` says. None once it is gone.
    fn entry_text(&self, index: usize, state: &State, numbering: PageNumbering<'_>) -> Option<EntryText> {
        let l10n = self.l10n;
        let a = state.collection.records.get(index)?;
        let noted = a.note.is_some();
        let full = |book: bool, text: &str| (book, text.trim().to_owned());
        if self.over_page.is_some() {
            let note = a.note.iter().map(|note| full(false, note)).collect();
            return Some(EntryText { kind: a.kind, noted, heading: None, full: note, open: Vec::new() });
        }
        let row = self.rows.iter().position(|row| row.index == index);
        let cut = row.and_then(|row| self.laid.as_ref().map(|laid| laid.lines(row)));
        let mut long = Vec::new();
        if cut.is_some_and(|lines| lines.quote.cut) {
            let text = if a.kind == Kind::Bookmark { bookmark_label(&a.quotation, l10n) } else { a.quotation.clone() };
            long.push(full(true, &text));
        }
        if let Some(note) = a.note.as_deref().filter(|_| cut.and_then(|l| l.note.as_ref()).is_some_and(|n| n.cut)) {
            long.push(full(false, note));
        }
        let place = state.located().get(index).copied()?;
        let number = place.page.map(|page| page_with_book(page, place.offset, numbering, l10n));
        let named = |number: &str| l10n.fmt("reading-bar-page", &[("page", number.into())]);
        let where_ = match &number {
            Some(number) if !number.is_empty() => named(number),
            Some(_) => String::new(),
            None => l10n.t(if place.known { "notes-unresolved" } else { "notes-locating" }).into_owned(),
        };
        let mut title = one_line(&a.chapter);
        if title.is_empty() {
            let bookmark = a.kind == Kind::Bookmark;
            title = l10n.t(if bookmark { "notes-bookmark-label" } else { "annotation-style-highlight" }).into_owned();
        }
        let label = row.and_then(|row| self.rows[row].label.as_deref());
        let short = l10n.t("library-action-open").into_owned();
        let open = label.map(|page| l10n.fmt("notes-open-page", &[("page", page.into())]));
        Some(EntryText {
            kind: a.kind,
            noted,
            heading: Some((title, place_and_date(&where_, &a.created, l10n))),
            full: long,
            open: open.into_iter().chain([short]).collect(),
        })
    }
}
