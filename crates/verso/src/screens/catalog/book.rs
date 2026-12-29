//! One book of a catalog: its cover, what the catalog says about it, how far
//! its download is, and the buttons for that above the bottom bar.
//!
//! The page follows the download service's status and asks for downloads by
//! event; the cover comes later into the frame drawn for it.

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::library::covers::CoverImage;
use crate::net::FetchError;
use crate::opds::downloads::{DownloadError, Key, Status, Step};
use crate::opds::feed::Entry;
use crate::platform::KeyAction;
use crate::screens::about_book::{Fact, Layout, ROW_GAP_MM, draw_cover, lines_h, prose};
use crate::screens::format::language_label;
use crate::screens::paged_text::PagedText;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_SOFT, TRACK, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::Tile;
use crate::ui::widgets::page_header::{HeaderEvent, PageHeader};
use crate::ui::widgets::side_panel::Side;

use super::files::{File, FilesEvent, FilesPanel, files, format_list};
use super::frame::{Frame, tapped};

const BAR_H_MM: f32 = 1.02;
/// Download is this much wider than Other files, in tenths.
const DOWNLOAD_SHARE: i32 = 17;
/// The most lines why a download failed takes.
const REASON_LINES: i32 = 3;

/// How far a book is. A job under way or a failure counts before a record: a
/// book that is gone from the library and is downloaded again must say how
/// that goes. `Gone` is what the library says, never the status.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum BookState {
    Available,
    InLibrary,
    Gone,
    Waiting,
    Working(Step),
    Failed(DownloadError),
}

impl BookState {
    pub(super) fn of(status: &Status, catalog: &str, entry: &str) -> Self {
        let key = Key { catalog: catalog.to_owned(), entry: entry.to_owned() };
        if let Some((_, step)) = status.working.as_ref().filter(|(working, _)| *working == key) {
            return Self::Working(step.clone());
        }
        if status.queued.contains(&key) {
            return Self::Waiting;
        }
        match status.failed.iter().find(|(failed, _)| *failed == key) {
            // Stopped by the reader, who doesn't need to be told.
            Some((_, DownloadError::Cancelled)) | None => {}
            Some((_, error)) => return Self::Failed(error.clone()),
        }
        if status.book(catalog, entry).is_some() { Self::InLibrary } else { Self::Available }
    }

    /// At the end of its row, and over the line on its page.
    pub(super) fn label(&self, l10n: L10n) -> String {
        let key = match self {
            Self::Available | Self::Gone => return String::new(),
            Self::InLibrary => "catalog-row-in-library",
            Self::Waiting | Self::Working(Step::Preparing) => "catalog-state-waiting",
            Self::Working(Step::Downloading { .. }) => {
                return l10n.fmt("catalog-row-downloading", &[("percent", self.percent().into())]);
            }
            Self::Working(Step::Finishing) => "catalog-state-finishing",
            Self::Failed(_) => "catalog-row-failed",
        };
        l10n.t(key).into_owned()
    }

    fn percent(&self) -> u64 {
        match self {
            Self::Working(Step::Downloading { done, total }) => (done * 100 / (*total).max(1)).min(100),
            Self::Working(Step::Finishing) => 100,
            _ => 0,
        }
    }

    fn is_busy(&self) -> bool {
        matches!(self, Self::Waiting | Self::Working(_))
    }
}

/// What the wide button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    /// Download this acquisition.
    Download(usize),
    Stop,
    Open,
}

pub(super) struct BookPage {
    pub(super) entry: Entry,
    pub(super) state: BookState,
    files: Vec<File>,
    /// The file asked for last, which Try again gets again.
    chosen: Option<usize>,
    pub(super) cover: Option<CoverImage>,
    layout: Layout,
    /// "Language", "English".
    about: Vec<Fact>,
    text: PagedText,
    /// The page buttons under a long text.
    turns: PageHeader,
    act: Option<(Act, Tile)>,
    others: Option<Tile>,
    panel: Option<FilesPanel>,
    screen: Rect,
}

impl BookPage {
    pub(super) fn new(entry: &Entry, state: BookState, chosen: Option<usize>, t: &Theme, l10n: L10n) -> Self {
        Self {
            files: files(entry, l10n),
            about: about(entry, l10n),
            entry: entry.clone(),
            state,
            chosen,
            cover: None,
            layout: Layout::default(),
            text: PagedText::new(prose(entry.summary.as_deref().unwrap_or_default(), t, l10n), "about a book"),
            turns: PageHeader::new("").without_jump(),
            act: None,
            others: None,
            panel: None,
            screen: Rect::default(),
        }
    }

    /// The book is this far now. The panel of other files goes with the
    /// button that opened it.
    pub(super) fn set_state(&mut self, state: BookState) {
        self.state = state;
    }

    pub(super) fn chose(&mut self, acquisition: usize) {
        self.chosen = Some(acquisition);
    }

    /// The wide button for the state: what it does, its picture and its name.
    fn offer(&self) -> Option<(Act, Icon, &'static str)> {
        Some(match self.state {
            BookState::InLibrary => (Act::Open, Icon::BookOpen, "library-action-open"),
            _ if self.state.is_busy() => (Act::Stop, Icon::Close, "catalog-book-stop"),
            BookState::Failed(_) => {
                let again = self.chosen.filter(|&i| self.files.iter().any(|file| file.acquisition == i));
                (Act::Download(again.or(self.best())?), Icon::Refresh, "common-try-again")
            }
            _ => {
                let sample = self.files.first()?.sample;
                let label = if sample { "catalog-sample" } else { "catalog-download" };
                (Act::Download(self.best()?), Icon::Download, label)
            }
        })
    }

    fn best(&self) -> Option<usize> {
        self.files.first().map(|file| file.acquisition)
    }

    fn offers_others(&self) -> bool {
        self.files.len() > 1 && !self.state.is_busy() && self.state != BookState::InLibrary
    }

    pub(super) fn place(&mut self, frame: &mut Frame, screen: Rect, t: &Theme, l10n: L10n) {
        self.screen = screen;
        let offer = self.offer();
        let row = frame.place(screen, offer.is_some(), t);
        // A button that stays keeps the touch on it.
        self.act = offer.map(|(act, icon, label)| {
            let mut tile = Tile::wide(icon, l10n.t(label));
            if let Some((was, old)) = &self.act
                && *was == act
            {
                tile.keep_press(old);
            }
            (act, tile)
        });
        self.others = match self.others.take() {
            _ if !self.offers_others() => None,
            Some(tile) => Some(tile),
            None => Some(Tile::wide(Icon::ChevronUp, l10n.t("catalog-other-files"))),
        };
        if self.others.is_none() {
            self.panel = None;
        }
        let mut wide = row;
        if let Some(others) = &mut self.others {
            let room = row.w - t.sizes.gap;
            let w = room - room * DOWNLOAD_SHARE / (DOWNLOAD_SHARE + 10);
            // Beside Back, where its panel opens.
            let at = if frame.side == Side::Right { row.right() - w } else { row.x };
            others.place(Rect { x: at, w, ..row });
            wide.w = room - w;
            wide.x = if frame.side == Side::Right { row.x } else { at + w + t.sizes.gap };
        }
        if let Some((_, tile)) = &mut self.act {
            tile.place(wide);
        }
        if let Some(panel) = &mut self.panel {
            panel.place(frame.page(screen), t);
        }
        self.layout = Layout::new(screen, !self.text.is_empty(), t);
    }

    /// Opens or closes the panel of files.
    fn toggle_panel(&mut self, frame: &Frame, t: &Theme, l10n: L10n) {
        self.panel = match self.panel.take() {
            Some(_) => None,
            None => {
                let mut panel = FilesPanel::new(self.files.clone(), frame.side);
                panel.place(frame.page(self.screen), t);
                Some(panel)
            }
        };
        self.mark_others(l10n);
    }

    /// The arrow on Other files points to where the panel goes.
    fn mark_others(&mut self, l10n: L10n) {
        let icon = if self.panel.is_some() { Icon::ChevronDown } else { Icon::ChevronUp };
        if let Some(others) = &mut self.others {
            let mut tile = Tile::wide(icon, l10n.t("catalog-other-files"));
            tile.place(others.rect());
            *others = tile;
        }
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture, frame: &Frame, t: &Theme, l10n: L10n) -> Option<Act> {
        if let Some((act, tile)) = &mut self.act
            && tapped(tile.on_gesture(g))
        {
            let act = *act;
            self.close_panel(l10n);
            return Some(act);
        }
        if self.others.as_mut().is_some_and(|tile| tapped(tile.on_gesture(g))) {
            self.toggle_panel(frame, t, l10n);
            return None;
        }
        if let Some(panel) = &mut self.panel {
            let event = panel.on_gesture(g, frame.page(self.screen), t)?;
            self.close_panel(l10n);
            return match event {
                FilesEvent::Chosen(acquisition) => Some(Act::Download(acquisition)),
                FilesEvent::Close => None,
            };
        }
        if let Some(HeaderEvent::Changed(page)) = self.turns.on_gesture(g, t) {
            self.text.pager.set(page, self.turns.pages);
        }
        if let Gesture::Swipe { dir, .. } = g {
            self.text.pager.on_swipe(*dir);
        }
        None
    }

    /// Closes the panel of files. Whether it was open.
    pub(super) fn close_panel(&mut self, l10n: L10n) -> bool {
        let open = self.panel.take().is_some();
        if open {
            self.mark_others(l10n);
        }
        open
    }

    /// The page of the text.
    pub(super) fn page(&self) -> usize {
        self.text.pager.page
    }

    /// See `FilesPanel::take_turned`.
    pub(super) fn take_panel_turned(&mut self) -> bool {
        self.panel.as_mut().is_some_and(FilesPanel::take_turned)
    }

    pub(super) fn has_panel(&self) -> bool {
        self.panel.is_some()
    }

    /// The page keys turn the text.
    pub(super) fn on_key(&mut self, key: KeyAction) {
        if self.panel.is_none() {
            self.text.on_key(key);
        }
    }

    pub(super) fn pressed(&self) -> impl PartialEq + use<> {
        (
            self.act.as_ref().is_some_and(|(_, tile)| tile.is_pressed()),
            self.others.as_ref().is_some_and(Tile::is_pressed),
            self.panel.as_ref().map(FilesPanel::pressed),
            self.turns.pressed(),
            self.text.pager.page,
        )
    }

    pub(super) fn draw(&mut self, cx: &mut DrawCx, frame: &mut Frame) {
        frame.draw_top(cx);
        let (title, authors) = (&self.entry.title, self.entry.authors.join(", "));
        draw_cover(cx, self.cover.as_ref(), title, &authors, self.layout.cover);
        let y = self.layout.draw_names(cx, title, &authors);
        let y = self.layout.draw_about(cx, &self.about, y, 1);
        // The room of the line is kept, so nothing moves when it comes.
        let t = cx.theme;
        let least = y + t.text.row_title.line + t.mm(ROW_GAP_MM) + t.mm(BAR_H_MM);
        let end = self.draw_state(cx, Rect { y, ..self.layout.column }).max(least);
        self.draw_text(cx, end, frame.area(self.screen, cx.theme).bottom());
        // A question over everything takes the panel's place.
        if let Some(panel) = self.panel.as_ref().filter(|_| !cx.bare) {
            // A tap beside it closes it.
            cx.cover_touches(frame.page(self.screen));
            panel.draw(cx);
        }
        frame.draw_bar(cx);
        for tile in self.act.iter().map(|(_, tile)| tile).chain(&self.others) {
            tile.draw(cx);
        }
    }

    /// How far the book is, from the top of `column`. Where that ends.
    fn draw_state(&self, cx: &mut DrawCx, column: Rect) -> i32 {
        let t = cx.theme;
        let (head, detail) = (t.text.row_title, t.text.detail);
        let says = match &self.state {
            BookState::Available if self.files.is_empty() => cx.l10n.t("catalog-not-available").into_owned(),
            BookState::Gone => cx.l10n.t("catalog-book-gone").into_owned(),
            state => state.label(cx.l10n),
        };
        if says.is_empty() {
            return column.y;
        }
        let quiet = matches!(self.state, BookState::Available | BookState::Gone);
        if quiet {
            let rect = Rect { h: lines_h(cx.text, &says, detail, column.w, 2), ..column };
            cx.lines(&says, detail, INK_SOFT, rect);
            return rect.bottom();
        }
        let first = Rect { h: head.line, ..column };
        cx.label(&says, head, INK, first, HAlign::Left);
        let below = Rect { y: first.bottom() + t.mm(ROW_GAP_MM), h: t.mm(BAR_H_MM), ..column };
        match &self.state {
            BookState::Failed(error) => {
                let why = reason(error, cx.l10n);
                let y = first.bottom();
                let rect = Rect { y, h: lines_h(cx.text, &why, detail, column.w, REASON_LINES), ..column };
                cx.lines(&why, detail, INK_SOFT, rect);
                rect.bottom()
            }
            BookState::Working(_) | BookState::Waiting => {
                cx.fill(below, TRACK);
                let done = (i64::from(below.w) * self.state.percent() as i64 / 100) as i32;
                cx.fill(Rect { w: done, ..below }, INK);
                below.bottom()
            }
            _ => first.bottom(),
        }
    }

    /// What the catalog says about the book, below the rest, which ends at
    /// `end`, or beside it on a low screen.
    fn draw_text(&mut self, cx: &mut DrawCx, end: i32, bottom: i32) {
        if self.text.is_empty() {
            (self.turns.page, self.turns.pages) = (0, 1);
            return;
        }
        let area = self.layout.text(cx, end, bottom);
        self.text.place(area, cx.theme);
        self.text.draw(cx);
        self.turns.place_row(self.text.pager.rect());
        (self.turns.page, self.turns.pages) = (self.text.pager.page, self.text.pager.pages);
        self.turns.draw(cx);
    }
}

/// Series, language, subject and files, as far as the catalog gives them.
fn about(entry: &Entry, l10n: L10n) -> Vec<Fact> {
    let said =
        |text: &Option<String>| text.as_deref().map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned);
    let language = said(&entry.language).map(|code| language_label(&code, l10n).into_owned());
    let rows = [
        ("catalog-about-series", said(&entry.series)),
        ("catalog-about-language", language),
        ("catalog-about-subject", Some(entry.subjects.join(", "))),
        ("catalog-about-files", Some(format_list(entry.acquisitions()))),
    ];
    let named = |(key, value): (&str, Option<String>)| {
        value.filter(|value| !value.is_empty()).map(|value| (l10n.t(key).into_owned(), value))
    };
    rows.into_iter().filter_map(named).collect()
}

/// Why a download failed. `Invalid` and `HiddenText` say it in their own
/// words, which name no address.
fn reason(error: &DownloadError, l10n: L10n) -> String {
    use crate::update::CheckError;
    let status = |code: u16| l10n.fmt("catalog-err-status", &[("code", code.into())]);
    let key = match error {
        DownloadError::Invalid(msg) | DownloadError::HiddenText(msg) => {
            return l10n.fmt("catalog-sheet-error", &[("error", msg.as_str().into())]);
        }
        DownloadError::SpaceFull => {
            return l10n.fmt("catalog-err-space", &[("device", crate::platform::device_name().into())]);
        }
        DownloadError::Status(code) => return status(*code),
        DownloadError::Fetch(FetchError::Status(429)) => "catalog-err-busy",
        DownloadError::Fetch(FetchError::Status(code)) => return status(*code),
        DownloadError::Fetch(FetchError::Timeout) => "catalog-err-timeout",
        DownloadError::Fetch(FetchError::TooLarge(_)) | DownloadError::TooLarge => "catalog-err-too-large",
        DownloadError::Fetch(_) => "catalog-err-unreachable",
        DownloadError::Network(CheckError::WifiOff) => "catalog-err-wifi-off",
        DownloadError::Network(CheckError::NotConnected) => "catalog-err-not-connected",
        DownloadError::Network(_) => "catalog-err-no-connection",
        DownloadError::Login => "catalog-err-login",
        DownloadError::Forbidden => "catalog-err-forbidden",
        DownloadError::NotFound => "catalog-err-not-found",
        DownloadError::Io(_) => "catalog-err-disk",
        DownloadError::LiveDataEdited => "catalog-err-live-edited",
        DownloadError::UnsupportedFormat => "catalog-err-unsupported",
        DownloadError::UnknownCatalog => "catalog-err-unknown-catalog",
        DownloadError::Cancelled => return String::new(),
    };
    l10n.t(key).into_owned()
}

#[cfg(test)]
impl BookPage {
    pub(super) fn act(&self) -> Option<(Act, Rect)> {
        self.act.as_ref().map(|(act, tile)| (*act, tile.rect()))
    }

    /// Where a page of the text is.
    pub(super) fn text_rect(&self) -> Rect {
        self.text.body()
    }

    pub(super) fn others_rect(&self) -> Option<Rect> {
        self.others.as_ref().map(Tile::rect)
    }

    pub(super) fn panel(&self) -> Option<&FilesPanel> {
        self.panel.as_ref()
    }

    pub(super) fn text(&self) -> &PagedText {
        &self.text
    }

    /// The buttons above the bottom bar, but Back.
    pub(super) fn tiles(&self) -> Vec<&Tile> {
        self.act.iter().map(|(_, tile)| tile).chain(&self.others).collect()
    }

    /// ‹ and › under a long text.
    pub(super) fn turn_rects(&self, t: &Theme) -> Vec<Rect> {
        self.turns.arrow_rects(t)
    }
}
