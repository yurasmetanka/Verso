//! The reader's highlights, notes and bookmarks. `State` holds the book's
//! annotation collection, its saves, imports and page resolutions; `View` is
//! the Notes page (`list`, with its panels in `panel`), the import, and what
//! stands over the page being read: the panel of a highlight tapped there and
//! the note editor (`note_editor`), which opens over the list too;
//! `ExtendBar` is the bar while a selection is extended across pages.

mod bookmarks;
mod draw;
mod edits;
mod extend_bar;
mod import_export;
mod input;
mod list;
mod note_editor;
mod panel;
mod replies;
mod state;
mod view;

pub(super) use extend_bar::Extend;
use import_export::import_summary;
use list::{Layout, LineCache, Row};
use note_editor::{NoteEditor, NoteEvent};
use panel::{About, Show, Tap};
use view::{Message, What, bookmark_label};

use crate::{
    annotations::{Annotation, Collection, Color, Kind, NOTE_LIMIT, Style, export::Export, import::Preview, worker},
    document::{
        Opening, PageMap, PageNumbering,
        thread::{Command, OpeningRequest, Reply, Resolved, Worker},
    },
    geom::Rect,
    gfx::{HAlign, Icon},
    i18n::L10n,
    page_layout::PageNumbers,
    platform::TextInput,
    screens::{
        EventCx,
        book_page::{PanelTouch, Place, Setup, Shell, ShellEvent},
        dictionary::style_icon,
        format::color_name,
        question::Question,
    },
    store::Store,
    ui::{
        gesture::Gesture,
        theme::{PAPER, Theme},
        widget::{DrawCx, Press, PressEvent},
        widgets::{BottomBar, Button, ButtonKind, Keyboard, TextArea, TextField, Tile, Toast, TopBar},
    },
};
use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::time::Instant;
#[derive(Default)]
pub(super) struct State {
    pub l10n: L10n,
    pub service: Option<worker::Worker>,
    pub collection: Collection,
    pub revision: u64,
    /// The `Page::annotation_revision` of pages painted with the current
    /// records, from the last resolution (`Reply::Resolved::painted`).
    pub painted: u64,
    /// Highlight id currently hidden from painted pages (while adjusting).
    pub hidden: Option<String>,
    pub resolved: Vec<Resolved>,
    /// The layout `resolved` is of, or will be.
    placed_in: u64,
    /// The last resolution, while the next one runs, and its layout.
    before: Vec<Resolved>,
    before_in: u64,
    /// Text offsets of saved annotations' starts, by start position, from
    /// the text map's batch: the fallback for entries whose resolution ran
    /// before the offsets were collected. Kept across relayouts.
    pub offsets: HashMap<String, u64>,
    /// Indices the last applied resolution removed (lost bulk-imported
    /// bookmarks), numbered before the removal; the reader takes them to
    /// remap the open Notes view (`View::records_removed`).
    pub removed: Vec<usize>,
    pub ready: bool,
    pub resolving: bool,
    pub paint_pending: bool,
    pub pending: bool,
    /// Loading the committed collection failed; nothing can be saved.
    pub load_error: Option<String>,
    /// The latest save failed and its snapshot is waiting for a retry.
    pub save_error: Option<String>,
    /// The saves whose reply wasn't read yet, in order, each with the message
    /// that says it is done (`State::save_saying`).
    pub unread_saves: VecDeque<Option<&'static str>>,
    /// An edit sync wasn't told about, its reply unread or its save failed:
    /// close, sleep and quit tell it once their flush has saved it.
    pub changed: bool,
    /// A save's success was read: the reader tells sync (`Job::Annotated`).
    pub saved: bool,
    /// Reading, parsing or validating the chosen KOReader file failed, or its
    /// preview became stale. Shown only in Import, separate from save retries.
    pub import_error: Option<String>,
    /// KOReader has nothing for this book where Import looked.
    pub nothing_to_import: bool,
    pub preview: Option<Preview>,
    pub preview_resolved: Vec<Resolved>,
    pub import_id: u64,
    pub importing: bool,
    pub exporting: bool,
    /// The latest export's destination, or why it failed. Separate from the
    /// other errors: exporting never changes annotations or their saving.
    pub export_result: Option<Result<PathBuf, String>>,
    /// A page bookmark waiting for its page's opening words, with the
    /// resolution revision it was asked under.
    pub bookmark_request: Option<(OpeningRequest, u64)>,
    /// The last opening-words request ID; IDs are never reused.
    bookmark_id: u64,
    /// The KOReader check's reply, for the reader to take
    /// (`Reader::koreader_checked`).
    pub koreader: Option<Result<Option<(crate::koreader::OnOpen, crate::koreader::Progress)>, String>>,
    /// The same for Amazon's reader (`Reader::amazon_checked`).
    pub amazon: Option<Result<Option<crate::amazon_place::Saved>, String>>,
}
impl State {
    pub fn new(l10n: L10n) -> Self {
        Self { l10n, ..Default::default() }
    }
}
/// Where a saved entry is (`State::located`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Located {
    /// Its page in the current layout.
    pub page: Option<usize>,
    /// Its start's text offset, for generated page numbers.
    pub offset: Option<u64>,
    /// It was looked for in this layout: without a page it is unresolved.
    pub known: bool,
}
/// What a KOReader import preview found (`State::preview_counts`).
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct ImportCounts {
    /// New highlights, including unresolved ones (imported all the same).
    pub highlights: usize,
    pub unresolved_highlights: usize,
    /// New page bookmarks that resolved; only these are imported.
    pub bookmarks: usize,
    pub unresolved_bookmarks: usize,
    pub duplicates: usize,
    pub unsupported: usize,
}
/// What toggling the bookmark on a page did or needs.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Toggle {
    /// Every bookmark on the page was removed, or the one asked for isn't
    /// wanted any more.
    Removed,
    /// A bookmark on the page has a note: ask before removing it.
    Confirm,
    /// The page's opening words were asked for; the bookmark is added when
    /// they arrive (`State::receive_opening`).
    Requested,
}
/// Why a highlight or note can't be saved right now.
pub(super) fn not_ready(l10n: L10n) -> Cow<'static, str> {
    l10n.t("notes-not-ready")
}
pub(super) enum Event {
    /// Back to the page being read.
    Close,
    /// A button of the bottom bar.
    Go(Place),
    QuickSettings,
    /// Say that this can't be done just now.
    NotReady,
    Jump(usize),
    Remove(usize),
    Preview(PathBuf),
    Confirm,
    CancelImport,
    Retry,
    /// Save the editor's note (raw text; blank means no note).
    SaveNote(NoteTarget, String),
    DeleteNote(usize),
    /// Say that the note is as long as it can be.
    NoteFull,
    /// Restyle highlight `.0`: what the panel now shows picked.
    Style(usize, Style, Color),
    /// Adjust highlight `.0`'s range in the reader.
    Adjust(usize),
    Export,
}
/// What the note editor writes to.
#[derive(Clone)]
pub(super) enum NoteTarget {
    /// A selection that isn't saved yet; saving the note saves it too.
    New(Box<Annotation>),
    /// A saved entry, by index.
    Existing(usize),
}
enum Mode {
    /// The list with its panels, or a panel over the page being read.
    List,
    Import,
    /// Over either of them.
    Note(Box<NoteEditor>),
}
impl Mode {
    fn is_list(&self) -> bool {
        matches!(self, Mode::List)
    }
}
/// Which page of the list shows once its rows are laid out.
#[derive(Clone, Copy)]
enum Anchor {
    /// The one with the entry nearest the page being read.
    Here,
    /// The one with this entry, else this page: the reader turned here.
    Entry(Option<usize>, usize),
}
/// What `View::new` needs besides the entries.
pub(super) struct ViewSetup<'a> {
    pub screen: Rect,
    /// Just the highlights under a tap, by index.
    pub ids: Option<Vec<usize>>,
    /// The page being read: the list opens near it.
    pub here: Option<usize>,
    /// The list as the reader left it for Contents.
    pub kept: Option<Kept>,
    pub store: &'a Store,
    /// A colour screen also picks and filters by colour.
    pub color: bool,
    /// The book reads right to left, and its rows with it.
    pub rtl: bool,
    /// A PDF or a comic, which has bookmarks but no highlights.
    pub fixed: bool,
    /// A tap in the page's corner bookmarks it.
    pub corner: bool,
}
/// The state that lasts while the reader looks at Contents and comes back.
pub(super) struct Kept {
    show: Show,
    chip: Option<Color>,
    anchor: Anchor,
    lines: LineCache,
}
pub(super) struct View {
    l10n: L10n,
    shell: Shell,
    /// The entries listed.
    rows: Vec<Row>,
    /// Where they are; None until a draw works it out again.
    laid: Option<Layout>,
    lines: LineCache,
    anchor: Anchor,
    here: Option<usize>,
    show: Show,
    /// Only highlights of this colour are listed.
    chip: Option<Color>,
    color: bool,
    rtl: bool,
    fixed: bool,
    corner: bool,
    /// The entries of a tapped overlap, by index, rather than the full list.
    subset: Option<Vec<usize>>,
    /// The passage's place on the page being read, when the view is only its
    /// panel or its note over that page.
    over_page: Option<Vec<Rect>>,
    message: Message,
    press: Press,
    /// The row touched.
    held: Option<usize>,
    open: Option<panel::Open>,
    /// "Remove the highlight?", for the entry with a note, in the place of its panel.
    confirm: Option<Question<usize>>,
    mode: Mode,
    /// The import's title bar, with its way back.
    top: TopBar,
    retry: Tile,
    primary: Button,
    field: TextField,
    /// The import's; the note editor has its own.
    keyboard: Keyboard,
    store: Store,
    screen: Rect,
    /// The import's text.
    body: Rect,
    preview_path: Option<PathBuf>,
}
pub(super) struct ExtendBar {
    bar: BottomBar,
    /// What each button does; Done is by the hand.
    order: [Extend; 4],
    hint: Toast,
    /// Where it was drawn.
    hint_at: Rect,
    /// The current touch started on the bar or the hint (and not on a selection handle).
    owns: bool,
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(super) use tests::notes_page::wide_fills;

/// The panels of the Notes page, and the note editor's question and tile.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let mut samples = panel::fit_samples(t, screen, side, text, l10n);
    samples.extend(note_editor::fit_samples(t, screen, side, text, l10n));
    samples
}
#[cfg(test)]
pub(super) use note_editor::fills as note_fills;
