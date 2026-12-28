//! The table of contents, a full page of the open book (`book_page`): one row
//! per entry, in pages, in the columns of a list (`list_columns`), one after the
//! other. An arrow in front of an entry with entries under it
//! opens or closes that part, and the title goes there. A table longer than
//! two pages starts closed to its top level, except along the path to the
//! current entry (and through a lone root that wraps the whole book); a
//! shorter one starts open. Which parts are open isn't saved.
//!
//! The current entry, or the closed part that hides it, has a mark at the edge
//! of the screen, or before its column, and the pages left in it. A hold on an entry opens a panel
//! about it, where a book of text can leave it out of progress; left-out
//! entries are gray. Books that mark their notes have another panel, for
//! leaving those out.
//!
//! What a row says of pages comes from `BarData` at each draw, as on the bars.

use crate::document::{PageNumbering, Position, TocEntry};
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, Weight, starts_rtl};
use crate::i18n::L10n;
use crate::platform::RefreshMode;
use crate::reader::TextMap;
use crate::reader::bars::BarData;
use crate::screens::book_page::{PanelTouch, Place, Setup, Shell, ShellEvent, draw_ring, mirrored};
use crate::store::HiddenSection;
use crate::ui::gesture::Gesture;
use crate::ui::layout::column_at;
use crate::ui::theme::{INK, INK_FILL, INK_SOFT, INK2, INK3, LINE, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::{ActionPanel, PanelRow, Tile};
use std::sync::Arc;
use std::time::Instant;

/// Nesting deeper than this draws at this depth: deep tables would push
/// titles off the screen.
const MAX_INDENT_DEPTH: usize = 3;

pub enum ContentsEvent {
    Go(Place),
    QuickSettings,
    Position(Position),
    HideNotes(bool),
    /// Leave this entry out of progress (true) or count it in again (false).
    LeaveOut(HiddenSection, bool),
}

/// The open book, for `Contents::new`.
pub struct Book<'a> {
    pub toc: Arc<[TocEntry]>,
    pub numbering: PageNumbering<'a>,
    pub text: Option<&'a TextMap>,
    /// The page being read.
    pub current: usize,
    /// 0 while the book is still opening.
    pub pages: usize,
    /// The contents' pages are still being worked out (a huge book, just
    /// opened or laid out again).
    pub pending: bool,
    /// Whether marked notes are left out of progress; None in a book that
    /// doesn't mark them.
    pub hide_notes: Option<bool>,
    /// Per entry: left out of progress. None where entries can't be (PDF).
    pub left_out: Option<Vec<bool>>,
    /// The book reads right to left, and its rows with it.
    pub rtl: bool,
}

/// The state that lasts while the reader looks at Notes and comes back.
pub struct Kept {
    open: Vec<bool>,
    page: usize,
    touched: bool,
}
impl Kept {
    /// The reader turned the list or opened a part: a table that changes
    /// under them stays there, not at the current chapter.
    pub fn touched(&self) -> bool {
        self.touched
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    LeaveOut,
    Open,
    LeaveNotesOut(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum About {
    Entry(usize),
    Notes,
}

pub struct Contents {
    l10n: L10n,
    shell: Shell,
    /// The rows' area, the columns in it (`row_columns`), and a row's height.
    list: Rect,
    columns: Vec<Rect>,
    row_h: i32,
    entries: Arc<[TocEntry]>,
    /// Per entry: formatted page label (`None` before the first book-page marker).
    labels: Vec<Option<String>>,
    /// Per entry: its parent entry, and whether entries sit under it.
    parent: Vec<Option<usize>>,
    has_children: Vec<bool>,
    /// Per entry: how many parents it has (0 at the top level).
    depths: Vec<usize>,
    /// Some entry has others under it.
    nested: bool,
    /// Per entry with children: shown open.
    open: Vec<bool>,
    /// The entries shown, in order: one per row.
    shown: Vec<usize>,
    /// The entry holding the current page.
    current: Option<usize>,
    loading: bool,
    /// Bumped by each opened or closed part, so the reader sees a visual change.
    folds: usize,
    /// See `Kept::touched`.
    touched: bool,
    hide_notes: Option<bool>,
    left_out: Option<Vec<bool>>,
    rtl: bool,
    press: Press,
    /// The entry touched, and whether on its arrow.
    held: Option<(usize, bool)>,
    panel: Option<(About, ActionPanel<Action>)>,
}

/// Where the parts of a row are.
struct RowParts {
    row: Rect,
    /// The arrow's touch area, for an entry with others under it.
    arrow: Option<Rect>,
    title: Rect,
    number: Rect,
    /// The mark of the current entry.
    mark: Rect,
    rtl: bool,
}

impl Contents {
    pub fn new(t: &Theme, screen: Rect, setup: Setup, book: Book, l10n: L10n) -> Self {
        let mut shell = Shell::new(t, screen, l10n.t("contents-title"), Place::Contents, setup, l10n);
        shell.header.menu = book.hide_notes.is_some();
        let (list, row_h) = (shell.list(t), t.mm(10.15));
        let columns = shell.columns(book.rtl, t);
        let per = (list.h / row_h).max(1) as usize * columns.len();

        let toc = book.toc;
        let (parent, has_children, depths) = tree(&toc);
        let mut open = vec![toc.len() <= 2 * per; toc.len()];
        let current = crate::reader::chapter(&toc, book.current);
        let mut ancestor = current.and_then(|i| parent[i]);
        while let Some(a) = ancestor {
            open[a] = true;
            ancestor = parent[a];
        }
        // A lone root (the book's own title, say) would hide everything.
        let mut level: Vec<usize> = (0..toc.len()).filter(|&i| parent[i].is_none()).collect();
        while let [only] = level[..]
            && has_children[only]
        {
            open[only] = true;
            level = (only + 1..toc.len()).filter(|&i| parent[i] == Some(only)).collect();
        }

        let mut contents = Self {
            l10n,
            shell,
            list,
            columns,
            row_h,
            labels: entry_labels(book.numbering, &toc, book.text),
            entries: toc,
            parent,
            nested: has_children.iter().any(|&c| c),
            has_children,
            depths,
            open,
            shown: Vec::new(),
            current,
            loading: book.pages == 0 || book.pending,
            folds: 0,
            touched: false,
            hide_notes: book.hide_notes,
            left_out: book.left_out,
            rtl: book.rtl,
            press: Press::default(),
            held: None,
            panel: None,
        };
        contents.rebuild();
        let marked = contents.marked().and_then(|m| contents.shown.iter().position(|&i| i == m));
        contents.shell.header.page = marked.unwrap_or(0) / per;
        contents
    }

    /// What to come back to (`restore`).
    pub fn kept(&self) -> Kept {
        Kept { open: self.open.clone(), page: self.shell.header.page, touched: self.touched }
    }
    /// Shows the parts and the page `kept` had, if this is the same table.
    pub fn restore(&mut self, kept: &Kept) {
        if kept.open.len() == self.open.len() && !kept.open.is_empty() {
            self.open.clone_from(&kept.open);
            self.shell.header.page = kept.page;
            self.touched = kept.touched;
            self.rebuild();
        }
    }

    /// Works the entries' page numbers out again, for other settings or a new
    /// layout.
    pub fn refresh_labels(&mut self, numbering: PageNumbering<'_>, text: Option<&TextMap>) {
        self.labels = entry_labels(numbering, &self.entries, text);
    }

    pub fn set_hide_notes(&mut self, on: bool) {
        if self.hide_notes.is_some() {
            self.hide_notes = Some(on);
        }
        if let Some((About::Notes, panel)) = &mut self.panel {
            for out in [false, true] {
                if let Some(tile) = panel.tile_mut(Action::LeaveNotesOut(out)) {
                    tile.on = out == on;
                }
            }
        }
    }

    /// Marks the entries `section` names as left out of progress or not.
    pub fn set_left_out(&mut self, section: &HiddenSection, on: bool) {
        let Some(left_out) = &mut self.left_out else { return };
        for (flag, e) in left_out.iter_mut().zip(self.entries.iter()) {
            if e.position.0 == section.position && e.level == section.level {
                *flag = on;
            }
        }
    }

    /// The side panels were last on.
    pub fn side(&self) -> crate::ui::widgets::side_panel::Side {
        self.shell.side()
    }
    /// See `Shell::follow_hand`.
    pub fn follow_hand(&mut self, hand: crate::ui::widgets::side_panel::Side, places: Vec<Place>, t: &Theme) -> bool {
        self.shell.follow_hand(hand, places, t)
    }
    pub fn close_panel(&mut self) {
        self.panel = None;
    }
    /// See `PageHeader::take_turned`.
    pub fn take_turned(&mut self) -> bool {
        self.shell.header.take_turned()
    }
    /// When the clock in the status bar changes.
    pub fn deadline(&self) -> Instant {
        self.shell.deadline()
    }
    pub fn on_tick(&mut self, now: Instant) -> bool {
        self.shell.on_tick(now)
    }

    /// The entry the mark goes on: the current one, or the closed part that
    /// hides it.
    fn marked(&self) -> Option<usize> {
        let mut m = self.current?;
        while !self.is_shown(m) {
            m = self.parent[m]?;
        }
        Some(m)
    }

    fn is_shown(&self, i: usize) -> bool {
        let mut p = self.parent[i];
        while let Some(a) = p {
            if !self.open[a] {
                return false;
            }
            p = self.parent[a];
        }
        true
    }

    /// The first entry after `i` that isn't under it.
    fn after(&self, i: usize) -> Option<usize> {
        (i + 1..self.entries.len()).find(|&n| self.entries[n].level <= self.entries[i].level)
    }

    fn is_left_out(&self, i: usize) -> bool {
        self.left_out.as_ref().is_some_and(|l| l[i])
    }

    /// Works out the entries shown, keeping the page.
    fn rebuild(&mut self) {
        self.shown = (0..self.entries.len()).filter(|&i| self.is_shown(i)).collect();
        let per_page = self.column_rows() * self.columns.len();
        let header = &mut self.shell.header;
        header.pages = self.shown.len().div_ceil(per_page).max(1);
        header.page = header.page.min(header.pages - 1);
    }

    /// How many rows fit a column.
    fn column_rows(&self) -> usize {
        (self.list.h / self.row_h).max(1) as usize
    }

    /// The entries on this page of the list.
    fn on_page(&self) -> std::ops::Range<usize> {
        let per = self.column_rows() * self.columns.len();
        let from = (self.shell.header.page * per).min(self.shown.len());
        from..(from + per).min(self.shown.len())
    }

    /// The `row`th row on the page.
    fn row(&self, row: usize) -> Rect {
        let (column, row) = (self.columns[row / self.column_rows()], row % self.column_rows());
        Rect { y: column.y + row as i32 * self.row_h, h: self.row_h, ..column }
    }

    /// Where the parts of the `row`th row on the page are, showing entry `i`.
    fn parts(&self, row: usize, i: usize, t: &Theme) -> RowParts {
        let (margin, step) = (t.sizes.margin_page, t.mm(5.1));
        let indent = self.depths[i].min(MAX_INDENT_DEPTH) as i32 * step;
        let line = self.row(row);
        // Leaves line up with their siblings' titles, past the arrows.
        let x = line.x + margin + indent + if self.nested { step } else { 0 };
        let number_w = t.mm(9.3);
        let number = Rect::new(line.right() - margin - number_w, line.y, number_w, line.h);
        let title = Rect::new(x, line.y, number.x - t.mm(1.7) - x, line.h);
        let rtl = self.rtl || starts_rtl(&self.entries[i].title);
        // At the edge of the screen, or in the middle of the room between two
        // columns.
        let bar = t.sizes.bar_line;
        let edge = if rtl { line.right() == self.list.right() } else { line.x == self.list.x };
        let mark = Rect::new(line.x + if edge { 0 } else { (margin - bar) / 2 }, line.y, bar, line.h);
        let place = |r: Rect| mirrored(r, line, rtl);
        RowParts {
            row: line,
            arrow: self.has_children[i].then(|| place(Rect::new(line.x, line.y, x - line.x, line.h))),
            title: place(title),
            number: place(number),
            mark: place(mark.inset_xy(0, t.mm(1.85))),
            rtl,
        }
    }

    /// `book` says how many pages are left and how long entries are;
    /// `page_label` is the page to go back to.
    pub fn draw(&mut self, cx: &mut DrawCx, book: &BarData, page_label: Option<&str>) {
        self.shell.draw(cx, page_label);
        let t = cx.theme;
        if self.entries.is_empty() {
            let text = cx.l10n.t(if self.loading { "contents-loading" } else { "contents-empty" });
            let line = Rect { h: self.row_h, ..self.list.inset_xy(t.sizes.margin_page, 0) };
            cx.label(&text, title_style(t, false), INK, line, HAlign::Left);
        }
        let marked = self.marked();
        for (row, k) in self.on_page().enumerate() {
            let i = self.shown[k];
            self.draw_row(cx, &self.parts(row, i, t), i, (Some(i) == marked).then_some(book));
        }
        // Out of `self` while its numbers are worked out.
        if let Some((about, mut panel)) = self.panel.take() {
            if let About::Entry(i) = about {
                panel.set_detail(entry_detail(book, i, self.after(i), self.is_left_out(i), cx.l10n));
            }
            if !cx.bare {
                panel.draw(cx);
            }
            self.panel = Some((about, panel));
        }
    }

    /// `current` is the book's numbers, for the row with the mark.
    fn draw_row(&self, cx: &mut DrawCx, parts: &RowParts, i: usize, current: Option<&BarData>) {
        let t = cx.theme;
        let held = self.held.filter(|&(h, _)| h == i && self.press.is_down()).map(|(_, arrow)| arrow);
        let radius = t.sizes.radius_tile as f32;
        let line = parts.row.inset_xy(t.sizes.margin_page, 0);
        cx.fill(Rect { y: line.bottom() - t.sizes.divider, h: t.sizes.divider, ..line }, LINE);
        if held == Some(false) {
            let fill = parts.row.inset_xy(t.mm(1.2), t.mm(0.4));
            cx.canvas.fill_rounded_rect(fill, radius, INK_FILL);
            cx.hint(fill, RefreshMode::Fast);
        }
        if let Some(arrow) = parts.arrow {
            let (icon, ink) = match (self.open[i], parts.rtl) {
                (true, _) => (Icon::ChevronDown, INK),
                (false, false) => (Icon::ChevronRight, INK),
                (false, true) => (Icon::ChevronLeft, INK),
            };
            // At the title's side of its area.
            let size = t.sizes.icon_small;
            let place = Rect::new(arrow.right() - t.mm(5.1), arrow.y, size, arrow.h);
            let place = if parts.rtl { Rect { x: arrow.x + t.mm(5.1) - size, ..place } } else { place };
            if held == Some(true) {
                let fill = place.inset_xy(-t.mm(0.7), t.mm(1.2));
                cx.canvas.fill_rounded_rect(fill, radius, INK_FILL);
                cx.hint(fill, RefreshMode::Fast);
            }
            cx.icon(icon, place, size, if held.is_some() { PAPER } else { ink });
        }
        let dim = self.is_left_out(i);
        let inks = match (held, dim) {
            (Some(false), _) => (PAPER, PAPER, PAPER),
            (_, true) => (INK2, INK2, INK3),
            (_, false) => (INK, INK_SOFT, INK_SOFT),
        };
        let align = if parts.rtl { (HAlign::Right, HAlign::Left) } else { (HAlign::Left, HAlign::Right) };
        let style = title_style(t, current.is_some());
        let left = current.and_then(|book| {
            let pages = book.entry_left(if self.current == Some(i) {
                None
            } else {
                Some(self.after(i).map_or(book.pages, |n| self.entries[n].page))
            })?;
            Some(match pages {
                0 => cx.l10n.t("reading-bar-chapter-last-page").into_owned(),
                n => cx.l10n.count("reader-bar-pages-left", n),
            })
        });
        let title = &self.entries[i].title;
        if let Some(left) = left {
            let detail = t.text.detail;
            let first = Rect {
                y: parts.title.y + (parts.title.h - style.line - detail.line) / 2,
                h: style.line,
                ..parts.title
            };
            cx.label(title, style, inks.0, first, align.0);
            cx.label(&left, detail, inks.1, Rect { y: first.bottom(), h: detail.line, ..first }, align.0);
        } else {
            cx.label(title, style, inks.0, parts.title, align.0);
        }
        if let Some(label) = &self.labels[i] {
            let (style, ink) = if current.is_some() && !dim { (style, inks.0) } else { (t.text.author, inks.2) };
            cx.label(label, style, ink, parts.number, align.1);
        }
        if current.is_some() {
            cx.fill(parts.mark, INK);
        }
        if self.panel.as_ref().is_some_and(|(about, _)| *about == About::Entry(i)) {
            draw_ring(cx, parts.row.inset_xy(t.mm(1.2), t.mm(0.4)));
        }
    }

    #[allow(clippy::type_complexity)]
    pub fn visual_state(
        &self,
    ) -> (
        (usize, usize, [bool; 4], Option<usize>),
        (bool, Option<(usize, bool)>, usize),
        Option<(usize, (Option<usize>, usize))>,
    ) {
        let panel = self.panel.as_ref().map(|(about, panel)| {
            let about = if let About::Entry(i) = about { i + 1 } else { 0 };
            (about, panel.visual_state())
        });
        (self.shell.visual_state(), (self.press.is_down(), self.held, self.folds), panel)
    }

    pub fn on_key(&mut self, key: crate::platform::KeyAction) -> bool {
        let turned = self.panel.is_none() && self.shell.on_key(key);
        self.touched |= turned;
        turned
    }

    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme, now: Instant) -> Option<ContentsEvent> {
        if let Some((about, panel)) = &mut self.panel {
            let about = *about;
            return match self.shell.touch_panel(panel, g, now) {
                PanelTouch::Tapped(action) => self.act(action, about),
                PanelTouch::Shell(event) => self.shell_event(event, t),
                PanelTouch::Close => {
                    self.panel = None;
                    None
                }
                PanelTouch::None => None,
            };
        }
        if let Some(event) = self.shell.on_gesture(g, t, now) {
            self.press = Press::default();
            return self.shell_event(event, t);
        }
        self.touch_rows(g, t)
    }

    fn shell_event(&mut self, event: ShellEvent, t: &Theme) -> Option<ContentsEvent> {
        match event {
            ShellEvent::Go(place) => return Some(ContentsEvent::Go(place)),
            ShellEvent::QuickSettings => return Some(ContentsEvent::QuickSettings),
            ShellEvent::Panel => self.open_notes_panel(t),
            ShellEvent::Turned => self.touched = true,
        }
        None
    }

    fn touch_rows(&mut self, g: &Gesture, t: &Theme) -> Option<ContentsEvent> {
        if let Gesture::Down(p) = g {
            let range = self.on_page();
            let entry = column_at(&self.columns, *p).and_then(|column| {
                let row = (p.y - self.list.y) as usize / self.row_h as usize;
                let row = (row < self.column_rows()).then_some(column * self.column_rows() + row)?;
                Some((row, *self.shown[range].get(row)?))
            });
            self.held = entry.map(|(row, i)| (i, self.parts(row, i, t).arrow.is_some_and(|a| a.contains(*p))));
        }
        let (i, arrow) = self.held?;
        match self.press.on_gesture(g, self.list)? {
            PressEvent::Tap if arrow => {
                // Only rows after this one move, so it stays on this page.
                self.open[i] = !self.open[i];
                self.folds += 1;
                self.touched = true;
                self.rebuild();
            }
            PressEvent::Tap => return Some(ContentsEvent::Position(self.entries[i].position.clone())),
            PressEvent::LongPress => {
                self.press = Press::default();
                self.open_entry_panel(i, t);
            }
            PressEvent::LongPressEnd => {}
        }
        None
    }

    fn act(&mut self, action: Action, about: About) -> Option<ContentsEvent> {
        match (action, about) {
            (Action::LeaveNotesOut(on), _) => Some(ContentsEvent::HideNotes(on)),
            (Action::Open, About::Entry(i)) => Some(ContentsEvent::Position(self.entries[i].position.clone())),
            (Action::LeaveOut, About::Entry(i)) => {
                self.panel = None;
                let e = &self.entries[i];
                let section = HiddenSection { position: e.position.0.clone(), level: e.level };
                Some(ContentsEvent::LeaveOut(section, !self.is_left_out(i)))
            }
            (_, About::Notes) => None,
        }
    }

    fn open_entry_panel(&mut self, i: usize, t: &Theme) {
        let l10n = self.l10n;
        let mut rows = vec![PanelRow::Heading { title: self.entries[i].title.clone(), detail: Vec::new() }];
        if self.left_out.is_some() {
            let (icon, key) = if self.is_left_out(i) {
                (Icon::ZoomIn, "contents-count-in")
            } else {
                (Icon::ZoomOut, "contents-leave-out")
            };
            rows.push(PanelRow::wide(Action::LeaveOut, Tile::wide(icon, l10n.t(key)), t));
        }
        let open = Tile::wide(Icon::BookOpenLarge, l10n.t("library-action-open"));
        rows.push(PanelRow::wide(Action::Open, open, t));
        self.show_panel(About::Entry(i), t.mm(49.1), rows);
    }

    fn open_notes_panel(&mut self, t: &Theme) {
        let Some(on) = self.hide_notes else { return };
        let choice = |out: bool, key: &str| {
            let tile = Tile::choice(self.l10n.t(key)).switched(on == out);
            PanelRow::choices(vec![(Action::LeaveNotesOut(out), tile)], t)
        };
        let label = PanelRow::Label(self.l10n.t("contents-notes-label").into_owned());
        let rows = vec![label, choice(false, "contents-count-in"), choice(true, "contents-notes-out")];
        self.show_panel(About::Notes, t.mm(42.3), rows);
    }

    fn show_panel(&mut self, about: About, width: i32, rows: Vec<PanelRow<Action>>) {
        self.shell.panel_opened();
        self.panel = Some((about, ActionPanel::new(self.shell.side(), width, self.shell.page(), rows)));
    }
}

/// A title is Regular, and SemiBold only in the current row.
fn title_style(t: &Theme, current: bool) -> LineStyle {
    let style = t.text.row_title;
    if current { style } else { LineStyle { style: style.style.weight(Weight::Regular), ..style } }
}

/// "49 pages, 1 h 5 min": how long entry `i` is, up to entry `next`.
fn entry_detail(book: &BarData, i: usize, next: Option<usize>, left_out: bool, l10n: L10n) -> Vec<String> {
    let (pages, time) = book.entry_size(i, next, left_out);
    let pages = pages.map(|n| l10n.count("contents-entry-pages", n));
    match (pages, time) {
        (Some(pages), Some(time)) => {
            let both = l10n.fmt("contents-entry-size", &[("pages", pages.clone().into()), ("time", time.into())]);
            vec![both, pages]
        }
        (pages, time) => pages.or(time).into_iter().collect(),
    }
}

/// An entry's label: its screen page, or its generated page from its text
/// start (`TextMap::starts` by position) where generated pages apply.
fn entry_labels(numbering: PageNumbering<'_>, toc: &[TocEntry], text: Option<&TextMap>) -> Vec<Option<String>> {
    toc.iter().map(|e| numbering.point_label(e.page, text.and_then(|t| t.starts.get(&e.position.0).copied()))).collect()
}

/// Each entry's parent (the nearest earlier entry with a lower level),
/// whether any entry has it as parent, and its depth (how many parents it
/// has). Levels may skip (1 → 3).
fn tree(toc: &[TocEntry]) -> (Vec<Option<usize>>, Vec<bool>, Vec<usize>) {
    let mut parent = vec![None; toc.len()];
    let mut has_children = vec![false; toc.len()];
    let mut depths = vec![0; toc.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (i, e) in toc.iter().enumerate() {
        while stack.last().is_some_and(|&s| toc[s].level >= e.level) {
            stack.pop();
        }
        if let Some(&p) = stack.last() {
            parent[i] = Some(p);
            has_children[p] = true;
            depths[i] = depths[p] + 1;
        }
        stack.push(i);
    }
    (parent, has_children, depths)
}

#[cfg(test)]
impl Contents {
    /// The page numbers beside every entry.
    pub fn labels(&self) -> Vec<Option<&str>> {
        self.labels.iter().map(Option::as_deref).collect()
    }
    pub fn shell(&self) -> &Shell {
        &self.shell
    }
    /// The open panel's tiles, once drawn.
    pub fn panel_tiles(&self) -> Option<Vec<(&str, Rect)>> {
        self.panel.as_ref().map(|(_, panel)| panel.labels())
    }
    /// The row of the entry titled `title`, if it is on this page.
    pub fn entry_rect(&self, title: &str) -> Option<Rect> {
        let row = self.on_page().position(|k| self.entries[self.shown[k]].title == title)?;
        Some(self.row(row))
    }
    /// The entry titled `title` shows as left out.
    pub fn dimmed(&self, title: &str) -> bool {
        self.entries.iter().position(|e| e.title == title).is_some_and(|i| self.is_left_out(i))
    }
    pub fn shows_loading(&self) -> bool {
        self.entries.is_empty() && self.loading
    }
}

/// The book's bar and both panels in this language, for
/// `screens/fit_tests.rs`.
#[cfg(test)]
pub fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::screens::{book_page::places, reader_menu::BookKind};
    use crate::ui::widgets::side_panel::Side;
    let (now, map) = (Instant::now(), crate::document::PageMap::default());
    let toc = [TocEntry { title: "One".into(), level: 1, page: 0, position: Position::default(), y: None }];
    let numbering = PageNumbering {
        stable: crate::document::GeneratedPages::Screen,
        map: &map,
        mode: crate::page_layout::PageNumbers::Screen,
        hidden: crate::reader::hidden::Hidden::none(),
    };
    let places = places(BookKind::Text, true, Side::Right);
    let setup = Setup { places, twelve_hours: false, hand: Side::Right, side: Side::Right, now };
    let book = Book {
        toc: toc.into(),
        numbering,
        text: None,
        current: 0,
        pages: 1,
        pending: false,
        hide_notes: Some(false),
        left_out: Some(vec![false]),
        rtl: false,
    };
    let mut contents = Contents::new(t, screen, setup, book, l10n);
    let mut samples = contents.shell.fit_samples(t, text);
    // Nothing is looked at: only the labels' widths count.
    let (mut canvas, mut icons) = (crate::gfx::Canvas::new(1, 1), crate::gfx::IconRenderer::default());
    let mut hints = Vec::new();
    let mut cx = DrawCx::new(&mut canvas, text, &mut icons, t, l10n, &mut hints);
    for left_out in [false, true] {
        contents.left_out = Some(vec![left_out]);
        contents.open_entry_panel(0, t);
        samples.extend(contents.panel.iter_mut().flat_map(|(_, panel)| panel.fit_samples("Contents entry", &mut cx)));
    }
    contents.open_notes_panel(t);
    samples.extend(contents.panel.iter_mut().flat_map(|(_, panel)| panel.fit_samples("Contents notes", &mut cx)));
    samples
}

#[cfg(test)]
pub(super) use tests::wide_fills;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{GeneratedPages, PageMap, PageMapEntry};
    use crate::geom::Point;
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    use crate::page_layout::PageNumbers;
    use crate::screens::book_page::places;
    use crate::screens::reader_menu::BookKind;
    use crate::ui::gesture::Direction;
    use crate::ui::widgets::side_panel::Side;

    fn entry(title: &str, level: usize, page: usize) -> TocEntry {
        TocEntry { title: title.into(), level, page, position: Position(title.into()), y: None }
    }

    fn numbering(map: &PageMap, mode: PageNumbers) -> PageNumbering<'_> {
        PageNumbering { stable: GeneratedPages::Screen, map, mode, hidden: crate::reader::hidden::Hidden::none() }
    }

    /// Contents of `toc` on a PW5, opened from page `current` of 200.
    fn open(toc: &[TocEntry], current: usize, hide_notes: Option<bool>) -> Contents {
        open_on(Rect::new(0, 0, 1236, 1648), toc, current, hide_notes, false)
    }

    fn open_on(screen: Rect, toc: &[TocEntry], current: usize, hide_notes: Option<bool>, rtl: bool) -> Contents {
        let now = Instant::now();
        let setup = Setup {
            places: places(BookKind::Text, true, Side::Right),
            twelve_hours: false,
            hand: Side::Right,
            side: Side::Right,
            now,
        };
        let map = PageMap::default();
        let book = Book {
            toc: toc.into(),
            numbering: numbering(&map, PageNumbers::Screen),
            text: None,
            current,
            pages: 200,
            pending: false,
            hide_notes,
            left_out: Some(vec![false; toc.len()]),
            rtl,
        };
        Contents::new(&Theme::for_dpi(300), screen, setup, book, L10n::default())
    }

    fn draw(c: &mut Contents) {
        let (mut canvas, mut text) = (Canvas::new(1236, 1648), TextRenderer::new());
        let (t, mut icons, mut hints) = (Theme::for_dpi(300), IconRenderer::default(), Vec::new());
        let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints);
        c.draw(&mut cx, &BarData::default(), Some("55"));
    }

    fn tap(c: &mut Contents, p: Point) -> Option<ContentsEvent> {
        c.on_gesture(&Gesture::Down(p), &Theme::for_dpi(300), Instant::now());
        c.on_gesture(&Gesture::Tap(p), &Theme::for_dpi(300), Instant::now())
    }

    fn titles(c: &Contents) -> Vec<&str> {
        c.shown.iter().map(|&i| c.entries[i].title.as_str()).collect()
    }

    /// A lone root wrapping 20 parts of 3 chapters each; levels skip 2 → 4.
    fn long_table() -> Vec<TocEntry> {
        let mut toc = vec![entry("Book", 1, 0)];
        for p in 0..20 {
            toc.push(entry(&format!("Part {p}"), 2, p * 10));
            toc.extend((0..3).map(|c| entry(&format!("Part {p} ch {c}"), 4, p * 10 + c * 3 + 1)));
        }
        toc
    }

    #[test]
    fn long_tables_fold_to_the_current_entry_and_parts_toggle_in_place() {
        let toc = long_table();
        let mut c = open(&toc, 54, None);
        // The root opens by itself, and only the current part shows its chapters.
        let mut expected = vec!["Book".to_string()];
        for p in 0..20 {
            expected.push(format!("Part {p}"));
            if p == 5 {
                expected.extend((0..3).map(|ch| format!("Part 5 ch {ch}")));
            }
        }
        assert_eq!(titles(&c), expected);
        let marked = |c: &Contents| c.marked().map(|i| c.entries[i].title.clone());
        assert_eq!(marked(&c).as_deref(), Some("Part 5 ch 1"));
        assert!(c.entry_rect("Part 5 ch 1").is_some(), "opens on the current entry's page");
        // Titles move in by one step a level, past the arrows.
        let t = Theme::for_dpi(300);
        let x = |title: &str| c.parts(0, c.entries.iter().position(|e| e.title == title).unwrap(), &t).title.x;
        assert_eq!([x("Book"), x("Part 5"), x("Part 5 ch 1")], [108, 168, 228]);
        assert_eq!(open(&[entry("One", 1, 0), entry("Two", 1, 5)], 0, None).parts(0, 0, &t).title.x, 48, "no arrows");

        // Closing Part 5 keeps it where it is and moves the mark onto it. Its
        // arrow takes everything left of the title.
        let row = c.entry_rect("Part 5").unwrap();
        assert!(tap(&mut c, Point::new(160, row.center().y)).is_none());
        assert_eq!((c.shown.len(), c.entry_rect("Part 5")), (21, Some(row)));
        assert_eq!(marked(&c).as_deref(), Some("Part 5"));
        // Opening another part; its title still goes there.
        let y = c.entry_rect("Part 6").unwrap().center().y;
        tap(&mut c, Point::new(5, y));
        assert!(titles(&c).contains(&"Part 6 ch 0"));
        let jump = tap(&mut c, Point::new(200, y));
        assert!(matches!(jump, Some(ContentsEvent::Position(Position(p))) if p == "Part 6"));

        // Coming back from Notes it is as it was left.
        let kept = c.kept();
        let mut back = open(&toc, 54, None);
        back.restore(&kept);
        assert_eq!((titles(&back), back.shell.header.page), (titles(&c), c.shell.header.page));

        // A table that fits on two pages opens in full.
        assert_eq!(open(&toc[..5], 0, None).shown.len(), 5);
    }

    /// On its side the page has two columns, and the first fills first: the
    /// left one, or the right one for a book read from right to left.
    #[test]
    fn a_wide_page_has_two_columns_one_filled_after_the_other() {
        let toc: Vec<_> = (0..40).map(|i| entry(&format!("Chapter {i}"), 1, i * 5)).collect();
        let (screen, t) = (Rect::new(0, 0, 1648, 1236), Theme::for_dpi(300));
        for rtl in [false, true] {
            let mut c = open_on(screen, &toc, 0, None, rtl);
            let rows = c.column_rows();
            assert_eq!(c.shell.header.pages, 40usize.div_ceil(2 * rows));
            let at = |c: &Contents, i: usize| c.entry_rect(&format!("Chapter {i}")).unwrap();
            let (first, next) = (at(&c, 0), at(&c, rows));
            assert_eq!((first.y, first.w), (next.y, next.w));
            assert_eq!(first.x < next.x, !rtl);
            assert_eq!(at(&c, 1), Rect { y: first.bottom(), ..first });
            // Each has its own touches, to the middle of the room between them.
            for (x, i) in [(820, if rtl { rows } else { 0 }), (828, if rtl { 0 } else { rows })] {
                let hit = tap(&mut c, Point::new(x, first.center().y));
                assert!(matches!(hit, Some(ContentsEvent::Position(Position(p))) if p == format!("Chapter {i}")));
            }
            // In the second, the mark of the current entry is between the two.
            let mark = c.parts(rows, rows, &t).mark;
            assert!(mark.x > 800 && mark.right() < 848, "{mark:?}");
        }
    }

    #[test]
    fn a_hold_opens_the_entrys_panel_and_swiping_up_the_choice_about_notes() {
        let toc = [entry("One", 1, 0), entry("Two", 1, 5)];
        let mut c = open(&toc, 0, Some(false));
        let p = c.entry_rect("Two").unwrap().center();
        for g in [Gesture::Down(p), Gesture::LongPress(p), Gesture::End(p)] {
            assert!(c.on_gesture(&g, &Theme::for_dpi(300), Instant::now()).is_none());
        }
        draw(&mut c);
        let tile = |c: &Contents, k: usize| c.panel_tiles().unwrap()[k].1.center();
        let open_tile = tile(&c, 1);
        assert!(matches!(tap(&mut c, open_tile), Some(ContentsEvent::Position(Position(p))) if p == "Two"));
        let leave_out = tile(&c, 0);
        assert!(matches!(tap(&mut c, leave_out), Some(ContentsEvent::LeaveOut(_, true))));
        assert!(c.panel.is_none());

        let up = Gesture::Swipe { dir: Direction::Up, from: Point::new(200, 1200), to: Point::new(200, 700) };
        assert!(c.on_gesture(&up, &Theme::for_dpi(300), Instant::now()).is_none());
        assert_eq!(c.side(), Side::Left, "from the far third of the screen");
        draw(&mut c);
        let labels: Vec<_> = c.panel_tiles().unwrap().into_iter().map(|(label, _)| label).collect();
        assert_eq!(labels, ["Count in progress", "Leave out"]);
        // A book that doesn't mark its notes has nothing there.
        let mut plain = open(&toc, 0, None);
        plain.on_gesture(&up, &Theme::for_dpi(300), Instant::now());
        assert!(plain.panel.is_none());
    }

    #[test]
    fn entries_show_the_pages_the_reader_chose() {
        let label = |page, label: &str| PageMapEntry { page, label: label.into() };
        let map = PageMap { entries: vec![label(2, "iv"), label(7, "12"), label(7, "13"), label(20, "340")] };
        let toc = [entry("Cover", 1, 0), entry("Preface", 1, 2), entry("Chapter 1", 1, 7)];
        let mut c = open(&toc, 7, None);
        assert_eq!(c.labels(), [Some("1"), Some("3"), Some("8")]);
        // The first label on the entry's page; none before the first marker.
        c.refresh_labels(numbering(&map, PageNumbers::Book), None);
        assert_eq!(c.labels(), [None, Some("iv"), Some("12")]);
    }

    /// The page with a table of many entries, and an entry's panel.
    pub(in crate::screens) fn wide_fills(
        t: &Theme,
        screen: Rect,
        hand: crate::store::Hand,
    ) -> Vec<crate::ui::fit::Fills> {
        let side = Side::of_hand(hand);
        let places = places(BookKind::Text, true, side);
        let setup = Setup { places, twelve_hours: false, hand: side, side, now: Instant::now() };
        let (toc, map) = (long_table(), PageMap::default());
        let book = Book {
            toc: toc.clone().into(),
            numbering: numbering(&map, PageNumbers::Screen),
            text: None,
            current: 70,
            pages: 200,
            pending: false,
            hide_notes: Some(true),
            left_out: Some(vec![false; toc.len()]),
            rtl: false,
        };
        let mut contents = Contents::new(t, screen, setup, book, L10n::default());
        let shown = |c: &mut Contents| {
            crate::ui::fit::drawn("Contents", t, screen, |cx| c.draw(cx, &BarData::default(), Some("55")))
        };
        let page = shown(&mut contents);
        contents.open_entry_panel(3, t);
        assert!(contents.panel.is_some());
        vec![page, shown(&mut contents)]
    }
}
