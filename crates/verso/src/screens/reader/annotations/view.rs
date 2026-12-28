//! The Notes page: building it, its rows, and moving between the list, the
//! import and the note editor.

use super::*;

/// A bookmark's opening words for its row and details, or what stands in
/// for them on a page without text.
pub(super) fn bookmark_label(opening: &str, l10n: L10n) -> String {
    let words = one_line(opening);
    if words.is_empty() {
        l10n.t("notes-blank-page").into_owned()
    } else {
        format!("{}…", crate::gfx::before_ellipsis(&words))
    }
}
pub(super) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// An entry's page number with the publisher's beside it, where screen pages
/// show: "5 (book iv)". Empty when it has none.
pub(super) fn page_with_book(
    screen_page: usize,
    offset: Option<u64>,
    numbering: PageNumbering<'_>,
    l10n: L10n,
) -> String {
    let label = numbering.point_label(screen_page, offset);
    match (label, numbering.mode, numbering.map.format_page(screen_page)) {
        (Some(label), PageNumbers::Screen, Some(book)) => {
            l10n.fmt("notes-page-and-book", &[("screen", label.into()), ("book", book.into())])
        }
        (label, ..) => label.unwrap_or_default(),
    }
}

impl View {
    pub fn new(t: &Theme, setup: Setup, open: ViewSetup<'_>, state: &State, numbering: PageNumbering<'_>) -> Self {
        let l10n = state.l10n;
        let screen = open.screen;
        let mut shell = Shell::new(t, screen, l10n.t("notes-title"), Place::Notes, setup, l10n);
        shell.header.menu = true;
        let mut top = TopBar::new(l10n.t("notes-title"), true);
        top.place(screen, t);
        // The import and the editor have no bottom bar: their buttons stand
        // above the foot of the screen, as they always did.
        let gap = t.mm(3.0);
        let width = (screen.w - 2 * t.margin - gap) / 2;
        let y = screen.bottom() - t.mm(11.0) - t.target - gap;
        let left = Rect::new(t.margin, y, width, t.target);
        let mut primary = Button::new(l10n.t("notes-import-preview"), ButtonKind::Primary);
        primary.place(left, t);
        let mut save_note = Button::new(l10n.t("action-save"), ButtonKind::Primary);
        let cancel_note = Button::new(l10n.t("action-cancel"), ButtonKind::Secondary);
        let delete_note = Button::new(l10n.t("notes-delete-note"), ButtonKind::Secondary);
        save_note.place(left, t);
        let body_y = t.top_bar + t.mm(2.0) + t.target + gap;
        let body = Rect::new(t.margin, body_y, screen.w - 2 * t.margin, y - body_y - t.mm(2.0));
        let mut field = TextField::new(l10n.t("notes-koreader-path-placeholder"));
        field.place(Rect::new(t.margin, body.y, body.w, t.target));
        if let Some(w) = &state.service {
            field.edit(&TextInput::Insert(
                w.book.path.with_extension("sdr").join("metadata.epub.lua").display().to_string(),
            ));
        }
        let mut keyboard = Keyboard::new(open.store);
        keyboard.place(screen, t);
        let mut v = Self {
            l10n,
            shell,
            rows: Vec::new(),
            laid: None,
            lines: LineCache::default(),
            anchor: Anchor::Here,
            here: open.here,
            show: Show::All,
            chip: None,
            color: open.color,
            rtl: open.rtl,
            subset: open.ids,
            over_page: None,
            message: Message::default(),
            press: Press::default(),
            held: None,
            open: None,
            confirm: None,
            mode: Mode::List,
            top,
            retry: Tile::choice(l10n.t("notes-retry-saving")).switched(true),
            primary,
            save_note,
            cancel_note,
            delete_note,
            can_delete: false,
            field,
            note: TextArea::new(l10n.t("notes-write-placeholder"), NOTE_LIMIT),
            keyboard,
            screen,
            body,
            preview_path: None,
        };
        if let Some(kept) = open.kept {
            (v.show, v.chip, v.anchor, v.lines) = (kept.show, kept.chip, kept.anchor, kept.lines);
        }
        v.refresh(state, numbering);
        v
    }
    /// A panel about highlight `index` beside its `rects` on the page being
    /// read, which stays in view.
    pub fn over_page(mut self, index: usize, rects: Vec<Rect>) -> Self {
        self.over_page = Some(rects);
        self.shell.hide_bars();
        self.open = Some(panel::Open::new(About::Entry(index)));
        self
    }
    /// The book was laid out again and is read at page `here`: a highlight
    /// isn't where it was.
    pub fn page_changed(&mut self, here: usize) {
        self.here = Some(here);
        if let Some(rects) = &mut self.over_page {
            rects.clear();
        }
    }
    /// A panel over the page that has to go: its highlight was removed, or
    /// moved with the text (`page_changed`).
    pub fn astray(&self) -> bool {
        self.shows_page() && (self.open.is_none() || self.over_page.as_ref().is_some_and(Vec::is_empty))
    }
    /// The buttons of the bar, when the book turns out to have others.
    pub fn set_places(&mut self, places: Vec<Place>, t: &Theme) {
        self.shell.set_places(places, t);
    }
    /// See `Shell::follow_hand`.
    pub fn follow_hand(&mut self, hand: crate::ui::widgets::side_panel::Side, places: Vec<Place>, t: &Theme) -> bool {
        self.shell.follow_hand(hand, places, t)
    }
    /// What to come back to from Contents. None for a tapped subset.
    pub fn kept(self) -> Option<Kept> {
        let full = self.subset.is_none() && self.over_page.is_none();
        full.then_some(Kept { show: self.show, chip: self.chip, anchor: self.anchor, lines: self.lines })
    }
    /// The page with its list, or a panel on it: the status bar shows and the
    /// Top Drawer opens.
    pub fn on_list(&self) -> bool {
        self.mode.is_list() && self.over_page.is_none() && self.confirm.is_none()
    }
    /// Only the highlights under a tap, not every entry.
    pub fn is_subset(&self) -> bool {
        self.subset.is_some()
    }
    /// The page being read shows under it.
    pub fn shows_page(&self) -> bool {
        self.over_page.is_some() && self.mode.is_list()
    }
    pub fn close_panel(&mut self) {
        if self.over_page.is_none() {
            self.open = None;
        }
    }
    /// The side panels were last on.
    pub fn side(&self) -> crate::ui::widgets::side_panel::Side {
        self.shell.side()
    }
    pub fn deadline(&self) -> Option<Instant> {
        self.on_list().then(|| self.shell.deadline())
    }
    pub fn on_tick(&mut self, now: Instant) -> bool {
        self.on_list() && self.shell.on_tick(now)
    }

    /// Opens the note editor with the keyboard up.
    pub fn edit_note(&mut self, target: NoteTarget, state: &State, t: &Theme) {
        let current = match &target {
            NoteTarget::New(a) => a.note.clone(),
            NoteTarget::Existing(i) => state.collection.records.get(*i).and_then(|a| a.note.clone()),
        };
        // Delete note shares the row only when there is one.
        let (row, gap) = (Rect { w: self.body.w, ..self.save_note.rect() }, t.mm(3.0));
        let count = if current.is_some() { 3 } else { 2 };
        let columns = row.columns(count, gap);
        let buttons = [&mut self.save_note, &mut self.cancel_note, &mut self.delete_note];
        for (button, rect) in buttons.into_iter().zip(columns) {
            button.place(rect, t);
        }
        self.can_delete = current.is_some();
        self.note.set_value(current.as_deref().unwrap_or(""));
        self.mode = Mode::Note(target);
        self.field.focused = false;
        self.focus_note(true, t);
    }
    pub(super) fn focus_note(&mut self, focused: bool, t: &Theme) {
        self.note.focused = focused;
        self.keyboard.set_submit(if focused { self.l10n.t("action-save") } else { Cow::Borrowed("") });
        self.keyboard.catch_up(t);
        self.keyboard.visible = focused;
    }
    /// The note editor is open; it survives sleep so typed text isn't lost.
    pub fn editing_note(&self) -> bool {
        matches!(self.mode, Mode::Note(_))
    }
    /// Follows entries that are gone (numbered before that): later indices
    /// shift down, so an open entry, its note editor and a tapped subset keep
    /// their records. An open entry that is gone itself closes.
    pub fn records_removed(&mut self, removed: &[usize], t: &Theme) {
        if removed.is_empty() {
            return;
        }
        let shift = |i: usize| (!removed.contains(&i)).then(|| i - removed.iter().filter(|&&r| r < i).count());
        if let Some(ids) = &mut self.subset {
            *ids = ids.iter().filter_map(|&i| shift(i)).collect();
        }
        if let Anchor::Entry(i, _) = &mut self.anchor {
            *i = i.and_then(shift);
        }
        if let Some(open) = &mut self.open
            && let About::Entry(i) = &mut open.about
        {
            match shift(*i) {
                Some(moved) => *i = moved,
                None => self.open = None,
            }
        }
        if let Some(confirm) = &mut self.confirm {
            match shift(confirm.request) {
                Some(moved) => confirm.request = moved,
                None => self.confirm = None,
            }
        }
        if let Mode::Note(NoteTarget::Existing(i)) = &mut self.mode {
            match shift(*i) {
                Some(moved) => *i = moved,
                None => {
                    self.focus_note(false, t);
                    self.mode = Mode::List;
                }
            }
        }
    }
    /// After `index` was removed: the rest of the list, all of it when it was
    /// a tapped subset.
    pub fn after_remove(&mut self, index: usize, state: &State, numbering: PageNumbering<'_>, t: &Theme) {
        self.records_removed(&[index], t);
        self.subset = None;
        self.refresh(state, numbering);
    }
    /// Works the rows out from the entries, for a reply of the service or the
    /// book thread, other page numbers or another filter.
    pub fn refresh(&mut self, state: &State, numbering: PageNumbering<'_>) {
        let records = &state.collection.records;
        let located = state.located();
        let shown = |&i: &usize| match (&self.subset, records.get(i)) {
            (_, None) => false,
            (Some(ids), _) => ids.contains(&i),
            (None, Some(a)) => {
                let kind = match self.show {
                    Show::All => true,
                    Show::Highlights => a.kind == Kind::Highlight,
                    Show::Bookmarks => a.kind == Kind::Bookmark,
                };
                kind && self.chip.is_none_or(|c| a.kind == Kind::Highlight && a.color == c)
            }
        };
        let rows: Vec<Row> = state
            .ordered()
            .into_iter()
            .filter(shown)
            .map(|index| {
                let (a, place) = (&records[index], &located[index]);
                Row {
                    index,
                    kind: a.kind,
                    style: a.style,
                    color: a.color,
                    chapter: one_line(&a.chapter),
                    quote: match a.kind {
                        Kind::Highlight => one_line(&a.quotation),
                        Kind::Bookmark => bookmark_label(&a.quotation, self.l10n),
                    },
                    note: a.note.as_deref().map(one_line),
                    page: place.page,
                    label: place.page.and_then(|page| numbering.point_label(page, place.offset)),
                    known: place.known,
                }
            })
            .collect();
        if rows.iter().map(|r| r.index).ne(self.rows.iter().map(|r| r.index)) {
            // A held tap would open whichever entry moved under it.
            (self.press, self.held) = Default::default();
        }
        self.rows = rows;
        self.laid = None;
    }
    /// The entry nearest the page the list was opened from: the last one
    /// starting on or before it, or else the first after it.
    fn nearest(&self) -> Option<usize> {
        let here = self.here?;
        let located = || self.rows.iter().enumerate().filter_map(|(k, row)| row.page.map(|page| (k, page)));
        located().rfind(|&(_, page)| page <= here).or_else(|| located().next()).map(|(k, _)| k)
    }
    /// Lays the rows out over the pages, and turns to the one that holds what
    /// the reader was looking at.
    pub(super) fn lay_out(&mut self, state: &State, cx: &mut DrawCx) {
        let t = cx.theme;
        let message = self.message_for(state);
        if self.laid.is_some() && message == self.message.what {
            return;
        }
        let area = self.shell.list(t);
        self.message = Message::new(message, area, &mut self.retry, cx);
        let list = Rect { h: self.message.rect.y - area.y, ..area };
        let laid = Layout::new(&self.rows, list, self.rtl, &mut self.lines, cx.text, t);
        let pages = laid.pages();
        let page = match self.anchor {
            Anchor::Here => laid.page_of(self.nearest().unwrap_or(0)),
            Anchor::Entry(index, page) => {
                let row = index.and_then(|i| self.rows.iter().position(|r| r.index == i));
                row.map_or(page.min(pages - 1), |row| laid.page_of(row))
            }
        };
        (self.shell.header.pages, self.shell.header.page) = (pages, page);
        self.laid = Some(laid);
        if !matches!(self.anchor, Anchor::Here) {
            self.stay();
        }
    }
    /// From now on the list keeps to the page it is on.
    pub(super) fn stay(&mut self) {
        let page = self.shell.header.page;
        let row = self.laid.as_ref().and_then(|laid| laid.first(page));
        self.anchor = Anchor::Entry(row.and_then(|row| Some(self.rows.get(row)?.index)), page);
    }
    /// What the line above the bar says.
    fn message_for(&self, state: &State) -> What {
        let l10n = self.l10n;
        let text = |key: &str| What::Text(l10n.t(key).into_owned());
        let unresolved = self.rows.iter().filter(|r| r.known && r.page.is_none()).count();
        match (&state.save_error, &state.export_result) {
            (Some(e), _) if state.ready => What::Retry(l10n.fmt("notes-save-error", &[("error", e.as_str().into())])),
            _ if state.exporting => text("notes-exporting"),
            _ if self.rows.iter().any(|r| !r.known) => text("notes-locating"),
            (_, Some(Ok(path))) => {
                What::Text(l10n.fmt("notes-exported-to", &[("path", path.display().to_string().into())]))
            }
            (_, Some(Err(e))) => What::Text(l10n.fmt("notes-export-error", &[("error", e.as_str().into())])),
            _ if unresolved > 0 => What::Text(l10n.count("notes-unresolved-count", unresolved)),
            _ => What::Nothing,
        }
    }
    /// The editor's quotation line, note box and (with the keyboard hidden)
    /// its row of buttons. A short screen with the keyboard up drops the
    /// quotation to keep room for typing; the keyboard's Save key saves.
    pub(super) fn note_layout(&self, t: &Theme) -> (Option<Rect>, Rect) {
        let top = self.top.rect().bottom() + t.mm(3.0);
        let bottom = if self.keyboard.visible { self.keyboard.rect().y } else { self.save_note.rect().y } - t.mm(3.0);
        let excerpt_h = 2 * t.small.line_height() as i32;
        let w = self.screen.w - 2 * t.margin;
        if !self.keyboard.visible || bottom - top >= excerpt_h + t.mm(28.0) {
            let area_y = top + excerpt_h + t.mm(3.0);
            (Some(Rect::new(t.margin, top, w, excerpt_h)), Rect::new(t.margin, area_y, w, bottom - area_y))
        } else {
            (None, Rect::new(t.margin, top, w, bottom - top))
        }
    }
}

/// The line above the bottom bar. Its room is always kept, so a short message
/// that comes or goes moves no row; a long one, or one with a button, takes
/// more of the list's.
#[derive(Default)]
pub(super) struct Message {
    pub what: What,
    pub lines: Vec<String>,
    /// The bottom of the list's area.
    pub rect: Rect,
    /// The lines' own.
    pub text: Rect,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum What {
    #[default]
    Nothing,
    Text(String),
    /// A failed save, with Retry saving.
    Retry(String),
}

impl Message {
    fn new(what: What, area: Rect, retry: &mut Tile, cx: &mut DrawCx) -> Self {
        let t = cx.theme;
        let style = t.text.detail;
        let row = area.inset_xy(t.sizes.margin_page, 0);
        let retry_w =
            if matches!(what, What::Retry(_)) { retry.choice_width(cx.text, t).min(row.w * 2 / 3) } else { 0 };
        let w = row.w - retry_w - if retry_w > 0 { t.mm(2.7) } else { 0 };
        let lines = match &what {
            What::Nothing => Vec::new(),
            What::Text(text) | What::Retry(text) => cx.text.wrap(text, style.style, w, 3).lines,
        };
        let lines: Vec<String> = lines.into_iter().map(|line| line.text).collect();
        let text_h = lines.len().max(1) as i32 * style.line;
        let inner = if retry_w > 0 { text_h.max(t.target) } else { text_h };
        let below = if retry_w > 0 { t.sizes.gap } else { t.mm(0.5) };
        let h = inner + below + t.mm(0.5);
        let rect = Rect { y: area.bottom() - h, h, ..row };
        let text = Rect { y: rect.bottom() - below - (inner + text_h) / 2, w, h: text_h, ..rect };
        retry.place(Rect::new(rect.right() - retry_w, rect.bottom() - below - inner, retry_w, inner.min(t.target)));
        Self { what, lines, rect, text }
    }
}

#[cfg(test)]
impl View {
    /// The saved indices listed, in order.
    pub fn entries(&self) -> Vec<usize> {
        self.rows.iter().map(|row| row.index).collect()
    }
    /// The buttons of its bar.
    pub fn places(&self) -> &[Place] {
        self.shell.places()
    }
    /// The page numbers beside the entries.
    pub fn page_labels(&self) -> Vec<Option<&str>> {
        self.rows.iter().map(|row| row.label.as_deref()).collect()
    }
    pub fn panel(&self) -> Option<&crate::ui::widgets::ActionPanel<Tap>> {
        self.open.as_ref()?.panel.as_ref()
    }
    pub fn shell(&self) -> &Shell {
        &self.shell
    }
    /// The row of entry `index`, when it is on the page that shows.
    pub fn row_rect(&self, index: usize) -> Option<Rect> {
        let row = self.rows.iter().position(|row| row.index == index)?;
        self.laid.as_ref()?.row_rect(self.shell.header.page, row)
    }
}
