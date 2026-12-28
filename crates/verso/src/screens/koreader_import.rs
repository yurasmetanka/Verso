//! Settings → Sync → *From KOReader* (progress and highlights) and, on a
//! Kindle, *Import from Amazon's reader* (places): the
//! panel that reads that data for the whole library, shows what it found and
//! brings it over after the user confirms. The work runs on a [`Job`] thread;
//! nothing is written before *Bring over*, and once it writes it can't be
//! stopped. [`Flow`] is that work without the panel, which setup's From
//! KOReader and From Amazon's reader pages also show.
use std::borrow::Cow;

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::koreader::bulk::{Event, ImportPhase, Imported, Job, Origin, Preview, Scan, UNREADABLE_SHOWN};
use crate::platform::Waker;
use crate::screens::progress::ProgressPanel;
use crate::screens::question::{Question, Title, WIDTHS_MM};
use crate::store::Store;
use crate::sync::service::Job as SyncJob;
use crate::ui::gesture::Gesture;
use crate::ui::theme::INK2;
#[cfg(test)]
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;

/// More books than anyone has: the longest the panel's line gets.
const MANY: usize = 88_888;

enum FlowError {
    Read,
    Import,
    Save { imported: Imported, error: String },
}

enum Stage {
    /// Books read so far, of the books to read (0 of 0 until the list is in).
    Scanning(usize, usize),
    Preview(Box<Scan>),
    /// Writing books' states or highlights: phase, done so far, of the phase's total.
    Importing(ImportPhase, usize, usize),
    /// What was imported.
    Done(Imported),
    /// What went wrong.
    Failed(FlowError),
}

/// The scan, the preview and the import, without the panel: Settings'
/// panel and setup's From KOReader page each drive one.
pub(crate) struct Flow {
    origin: Origin,
    store: Store,
    waker: Waker,
    stage: Stage,
    job: Option<Job>,
}

impl Flow {
    /// Starts the scan. `open` is the book open in the reader: it's left out.
    pub(crate) fn scan(origin: Origin, store: Store, waker: Waker, open: Option<String>) -> Self {
        let job = Job::scan(origin, store.clone(), open, waker.clone());
        Self { origin, store, waker, stage: Stage::Scanning(0, 0), job: Some(job) }
    }

    /// A preview with something to import.
    pub(crate) fn importable(&self) -> bool {
        matches!(&self.stage, Stage::Preview(scan) if scan.preview.importable())
    }

    pub(crate) fn scanning(&self) -> bool {
        matches!(self.stage, Stage::Scanning(..))
    }

    pub(crate) fn importing(&self) -> bool {
        matches!(self.stage, Stage::Importing(..))
    }

    /// Imports what the preview shows.
    pub(crate) fn import(&mut self) {
        if !self.importable() {
            return;
        }
        let Stage::Preview(scan) = std::mem::replace(&mut self.stage, Stage::Importing(ImportPhase::Progress, 0, 0))
        else {
            return;
        };
        self.stage = if scan.preview.changes > 0 {
            Stage::Importing(ImportPhase::Progress, 0, scan.preview.changes)
        } else {
            Stage::Importing(ImportPhase::Highlights, 0, scan.preview.highlight_books + scan.preview.restyle_books)
        };
        self.job = Some(Job::import(self.store.clone(), *scan, self.waker.clone()));
    }

    /// Stops a scan; nothing was written.
    fn cancel(&mut self) {
        self.job = None;
    }

    /// Tells progress sync which books' highlights changed.
    fn mark_highlighted(&self, result: &Imported) {
        for book in &result.highlighted {
            self.store.sync().send(SyncJob::Annotated { book: book.clone() });
        }
    }

    fn apply(&mut self, event: Event, l10n: L10n) -> Option<String> {
        match event {
            Event::Scanning(done, total) => {
                self.stage = Stage::Scanning(done, total);
                None
            }
            Event::Scanned(scan) => {
                self.stage = Stage::Preview(scan);
                None
            }
            Event::Importing(phase, done, total) => {
                self.stage = Stage::Importing(phase, done, total);
                None
            }
            Event::Imported(result) => {
                self.mark_highlighted(&result);
                match result.error {
                    None => {
                        let text = imported_text(self.origin, &result, l10n);
                        self.stage = Stage::Done(result);
                        Some(text)
                    }
                    Some(ref e) => {
                        log::error!("bulk import: {e:#}");
                        let error = e.to_string();
                        let mut result = result;
                        result.error = None;
                        self.stage = Stage::Failed(FlowError::Save { imported: result, error });
                        None
                    }
                }
            }
        }
    }

    /// Takes the job's events: whether the stage or the progress changed,
    /// and what was imported once the import finished.
    pub(crate) fn on_background(&mut self, l10n: L10n) -> (bool, Option<String>) {
        let Some(job) = self.job.as_ref() else { return (false, None) };
        let finished = job.finished();
        let events = job.events();
        let (mut changed, mut imported) = (false, None);
        for event in events {
            changed = true;
            if let Some(text) = self.apply(event, l10n) {
                imported = Some(text);
            }
        }
        if finished {
            self.job = None;
            // The thread ended without its result: it couldn't start.
            match self.stage {
                Stage::Scanning(..) => self.stage = Stage::Failed(FlowError::Read),
                Stage::Importing(..) => self.stage = Stage::Failed(FlowError::Import),
                _ => {}
            }
            changed = true;
        }
        (changed, imported)
    }

    /// The main text and the note under it.
    pub(crate) fn text(&self, l10n: L10n) -> (String, Cow<'static, str>) {
        let amazon = self.origin == Origin::Amazon;
        match &self.stage {
            Stage::Scanning(_, 0) if amazon => (l10n.t("am-import-scanning").into_owned(), "".into()),
            Stage::Scanning(done, total) if amazon => (
                l10n.fmt("am-import-scanning-progress", &[("done", (*done).into()), ("total", (*total).into())]),
                "".into(),
            ),
            Stage::Failed(FlowError::Read) if amazon => (l10n.t("am-import-read-failed").into_owned(), "".into()),
            Stage::Failed(FlowError::Import) if amazon => (l10n.t("am-import-failed").into_owned(), "".into()),
            Stage::Scanning(_, 0) => (l10n.t("ko-import-scanning").into_owned(), "".into()),
            Stage::Scanning(done, total) => (
                l10n.fmt("ko-import-scanning-progress", &[("done", (*done).into()), ("total", (*total).into())]),
                "".into(),
            ),
            Stage::Preview(scan) => preview_text(self.origin, &scan.preview, l10n),
            Stage::Importing(phase, done, total) => {
                let id = match phase {
                    ImportPhase::Progress => "ko-import-importing-progress",
                    ImportPhase::Highlights => "ko-import-importing-highlights",
                };
                (l10n.fmt(id, &[("done", (*done).into()), ("total", (*total).into())]), "".into())
            }
            Stage::Done(imported) => (format!("{}.", imported_text(self.origin, imported, l10n)), "".into()),
            Stage::Failed(FlowError::Read) => (l10n.t("ko-import-read-failed").into_owned(), "".into()),
            Stage::Failed(FlowError::Import) => (l10n.t("ko-import-failed").into_owned(), "".into()),
            Stage::Failed(FlowError::Save { imported, error }) => (
                l10n.fmt(
                    "ko-import-save-failed",
                    &[("imported", failed_text(self.origin, imported, l10n).into()), ("error", error.as_str().into())],
                ),
                "".into(),
            ),
        }
    }

    /// The scan or the import is running.
    pub(crate) fn busy(&self) -> bool {
        self.job.is_some()
    }

    #[cfg(test)]
    pub(crate) fn preview(&self) -> Option<&Preview> {
        match &self.stage {
            Stage::Preview(scan) => Some(&scan.preview),
            _ => None,
        }
    }
}

/// Quitting can drop the screen while the import writes. It finishes first,
/// and the result no one read still tells sync which highlights changed.
impl Drop for Flow {
    fn drop(&mut self) {
        if !self.importing() {
            return;
        }
        for event in self.job.take().map(|mut job| job.finish()).unwrap_or_default() {
            if let Event::Imported(result) = event {
                self.mark_highlighted(&result);
            }
        }
    }
}

/// What Settings does after a touch or a job event.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Close the panel.
    Close,
    /// Close it and say how many books were imported.
    Imported(String),
}

/// What shows for the flow's stage: how far it is, or what it found or what
/// went wrong, with its answers.
enum Panel {
    Works(ProgressPanel),
    Says(Question<()>),
}

pub(crate) struct ImportPanel {
    flow: Flow,
    panel: Panel,
    l10n: L10n,
}

impl ImportPanel {
    /// Opens the panel and starts looking. `open` is the book open in the
    /// reader under Settings: it's left out.
    pub fn open(origin: Origin, store: Store, waker: Waker, open: Option<String>, l10n: L10n) -> Self {
        Self::of(Flow::scan(origin, store, waker, open), l10n)
    }

    fn of(flow: Flow, l10n: L10n) -> Self {
        let panel = panel_for(&flow, l10n);
        Self { flow, panel, l10n }
    }

    /// The flow moved: the same panel says how much further it is, or the
    /// next one comes. Whether that shows.
    fn follow(&mut self) -> bool {
        let far = how_far(&self.flow.stage, self.l10n);
        if let (Panel::Works(panel), Some((line, done))) = (&mut self.panel, far)
            && panel.stops() == self.flow.scanning()
        {
            return panel.set(line, done);
        }
        self.panel = panel_for(&self.flow, self.l10n);
        true
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        match &mut self.panel {
            Panel::Works(panel) => panel.draw(cx),
            Panel::Says(question) => question.draw(cx),
        }
    }

    fn pressed(&self) -> Option<usize> {
        match &self.panel {
            Panel::Works(panel) => panel.is_pressed().then_some(0),
            Panel::Says(question) => question.pressed(),
        }
    }

    /// Touches go here first while the panel is open: whether it changed, and
    /// what follows. Nothing closes it while the import writes.
    pub fn on_gesture(&mut self, g: &Gesture) -> (bool, Option<Outcome>) {
        let was = self.pressed();
        let closes = match &mut self.panel {
            Panel::Works(panel) => panel.on_gesture(g),
            Panel::Says(question) => match question.on_gesture(g) {
                Some(reply) if reply.accepts() && self.flow.importable() => {
                    self.flow.import();
                    return (self.follow(), None);
                }
                reply => reply.is_some(),
            },
        };
        if closes {
            self.flow.cancel();
        }
        (self.pressed() != was, closes.then_some(Outcome::Close))
    }

    /// Takes the job's events: whether the panel changed, and what follows.
    pub fn on_background(&mut self) -> (bool, Option<Outcome>) {
        let (moved, imported) = self.flow.on_background(self.l10n);
        (moved && self.follow(), imported.map(Outcome::Imported))
    }

    /// Where the answer or the Stop with this label is.
    #[cfg(test)]
    pub fn button(&self, label: &str) -> Option<Rect> {
        match &self.panel {
            Panel::Works(panel) => panel.stop_rect().filter(|_| label == "Stop"),
            Panel::Says(question) => {
                question.answers().iter().find(|tile| tile.label() == label).map(|tile| tile.rect())
            }
        }
    }

    /// The scan or the import is running (scripted screenshots wait).
    pub fn busy(&self) -> bool {
        self.flow.busy()
    }
}

/// How far a stage that takes a while is: the line, and how much is done, of
/// a thousand, once the total is known.
fn how_far(stage: &Stage, l10n: L10n) -> Option<(String, Option<u16>)> {
    let (key, done, total) = match *stage {
        Stage::Scanning(_, 0) => return Some((l10n.t("import-looking").into_owned(), None)),
        Stage::Scanning(done, total) => ("import-looked", done, total),
        Stage::Importing(ImportPhase::Progress, done, total) => ("import-books-done", done, total),
        Stage::Importing(ImportPhase::Highlights, done, total) => ("import-highlights-done", done, total),
        Stage::Preview(_) | Stage::Done(_) | Stage::Failed(_) => return None,
    };
    let part = (total > 0).then(|| (done.min(total) * 1000 / total) as u16);
    Some((l10n.fmt(key, &[("done", done.into()), ("total", total.into())]), part))
}

fn panel_for(flow: &Flow, l10n: L10n) -> Panel {
    let amazon = flow.origin == Origin::Amazon;
    let title = Title::plain(l10n.t(if amazon { "sync-from-amazon" } else { "sync-from-koreader" }));
    if let Some((line, done)) = how_far(&flow.stage, l10n) {
        let longest = |stage| how_far(&stage, l10n).map(|(line, _)| line);
        let mut panel = if flow.scanning() {
            let lines = [Stage::Scanning(0, 0), Stage::Scanning(MANY, MANY)];
            ProgressPanel::new(title, "", lines.into_iter().filter_map(longest).collect()).stoppable(l10n)
        } else {
            let phases = [ImportPhase::Progress, ImportPhase::Highlights];
            let lines = phases.map(|phase| Stage::Importing(phase, MANY, MANY));
            ProgressPanel::new(title, "", lines.into_iter().filter_map(longest).collect())
        };
        panel.set(line, done);
        return Panel::Works(panel.sized(&WIDTHS_MM[2..]));
    }
    let (text, note) = match &flow.stage {
        Stage::Preview(scan) => found_text(flow.origin, &scan.preview, l10n),
        _ => flow.text(l10n),
    };
    let answers: &[(Icon, &str)] = if flow.importable() {
        &[(Icon::Check, "import-bring-over"), (Icon::Close, "import-not-now")]
    } else {
        &[(Icon::Check, "common-ok")]
    };
    let answers = answers.iter().map(|&(icon, key)| (icon, l10n.t(key).into_owned())).collect();
    Panel::Says(Question::new((), title, text, answers).sized(&WIDTHS_MM[2..], 0.0).with_soft(note))
}

/// What was found, for the panel: what would come over, line by line, and the
/// note under it. Books Verso is further in stay as they are, and aren't named.
fn found_text(origin: Origin, p: &Preview, l10n: L10n) -> (String, Cow<'static, str>) {
    if !p.importable() && p.found() + p.open_skipped + p.unreadable == 0 {
        return preview_text(origin, p, l10n);
    }
    let mut lines: Vec<String> = [
        (p.not_started + p.newer_in_koreader, "import-newer-places"),
        (p.finished, "import-finished"),
        (p.did_not_finish, "import-given-up"),
    ]
    .into_iter()
    .filter(|&(count, _)| count > 0)
    .map(|(count, key)| l10n.count(key, count))
    .collect();
    if p.highlight_books > 0 {
        lines.push(highlight_kinds(p, l10n));
    }
    if !p.importable() && p.found() > 0 {
        lines = vec![l10n.t("ko-import-note-up-to-date").into_owned()];
    }
    if p.open_skipped > 0 {
        lines.push(l10n.count("import-open-skipped", p.open_skipped));
    }
    if p.unreadable > 0 {
        lines.push(unreadable_line(p, l10n));
    }
    let note = match (p.importable(), origin) {
        (false, _) => "".into(),
        (true, Origin::Amazon) => l10n.t("am-import-note"),
        (true, Origin::Koreader) => l10n.t("import-one-way"),
    };
    if lines.is_empty() {
        // Only entries of an earlier import get their style.
        return (note.into_owned(), "".into());
    }
    (lines.join("\n"), note)
}

/// "2 highlights, 3 notes and 1 bookmark".
fn highlight_kinds(p: &Preview, l10n: L10n) -> String {
    let kinds =
        [(p.highlights, "ko-import-hl-count"), (p.notes, "ko-import-note-count"), (p.bookmarks, "ko-import-bm-count")];
    let kinds = kinds.into_iter().filter(|&(n, _)| n > 0).map(|(n, key)| l10n.count(key, n)).collect();
    super::books::listed(kinds, l10n)
}

/// A flow's text in `body`, with its note under it in small gray.
pub(crate) fn draw_text(cx: &mut DrawCx, text: &str, note: &str, b: Rect) {
    let t = cx.theme;
    // Paragraphs are centred in their rect: give each its own height.
    let (_, h) = cx.text.measure(text, t.body, Some(b.w as f32));
    let h = (h.ceil() as i32).min(b.h);
    cx.paragraph(text, t.body, Rect { h, ..b }, HAlign::Left);
    if !note.is_empty() {
        let y = b.y + h + t.mm(3.0);
        let (_, note_h) = cx.text.measure(note, t.small, Some(b.w as f32));
        let note_h = (note_h.ceil() as i32).min(b.bottom() - y).max(0);
        cx.paragraph(note, t.small.gray(INK2), Rect { y, h: note_h, ..b }, HAlign::Left);
    }
}

/// What a finished import says: "Imported KOReader progress for 3 books
/// and highlights for 2".
fn imported_text(origin: Origin, i: &Imported, l10n: L10n) -> String {
    if origin == Origin::Amazon {
        return match i.written {
            0 => l10n.t("am-import-done-none").into_owned(),
            n => l10n.count("am-import-done-progress", n),
        };
    }
    match (i.written, i.highlights_written) {
        (0, 0) => l10n.t("ko-import-done-none").into_owned(),
        (p, 0) => l10n.count("ko-import-done-progress", p),
        (0, h) => l10n.count("ko-import-done-highlights", h),
        (p, h) => l10n.fmt("ko-import-done-both", &[("progress", p.into()), ("highlights", h.into())]),
    }
}

/// What a stopped import got through: "Imported 3 of 5 books' progress".
fn failed_text(origin: Origin, i: &Imported, l10n: L10n) -> String {
    let key = match (i.total > 0, i.highlights_total > 0) {
        (false, false) => return imported_text(origin, i, l10n),
        (true, false) => "ko-import-partial-progress",
        (false, true) => "ko-import-partial-highlights",
        (true, true) => "ko-import-partial-both",
    };
    l10n.fmt(
        key,
        &[
            ("done", i.written.into()),
            ("total", i.total.into()),
            ("highlights-done", i.highlights_written.into()),
            ("highlights-total", i.highlights_total.into()),
        ],
    )
}

/// The preview: what the import will do, and the note under it.
fn preview_text(origin: Origin, p: &Preview, l10n: L10n) -> (String, Cow<'static, str>) {
    let amazon = origin == Origin::Amazon;
    let mut lines = Vec::new();
    if p.found() == 0 && p.open_skipped == 0 {
        // Restyles of earlier imports get no line of their own, but they
        // aren't "nothing found" either: the import is offered.
        if p.unreadable == 0 && p.highlight_books == 0 && p.restyle_books == 0 {
            if amazon {
                return (l10n.t("am-import-empty").into_owned(), l10n.t("am-import-empty-note"));
            }
            return (l10n.t("ko-import-empty").into_owned(), l10n.t("ko-import-empty-note"));
        }
    } else {
        let found = p.found() + p.open_skipped;
        lines.push(if amazon {
            l10n.count("am-import-found-progress", found)
        } else {
            l10n.count("ko-import-found-progress", found)
        });
    }
    for (count, key) in [
        (p.not_started, "ko-import-not-started"),
        (p.newer_in_koreader, if amazon { "am-import-newer" } else { "ko-import-newer-ko" }),
        (p.newer_in_verso, "ko-import-newer-verso"),
        (p.up_to_date, "ko-import-up-to-date"),
        (p.open_skipped, "ko-import-open-skipped"),
    ] {
        if count > 0 {
            lines.push(l10n.count(key, count));
        }
    }
    match (p.finished, p.did_not_finish) {
        (0, 0) => {}
        (f, 0) => lines.push(l10n.count("ko-import-finished-only", f)),
        (0, d) => lines.push(l10n.count("ko-import-gave-up-only", d)),
        (f, d) => lines.push(l10n.fmt("ko-import-finished-and-gave-up", &[("finished", f.into()), ("dnf", d.into())])),
    }
    if p.highlight_books > 0 {
        let kinds: Vec<_> = [
            (p.highlights, "ko-import-hl-count"),
            (p.notes, "ko-import-note-count"),
            (p.bookmarks, "ko-import-bm-count"),
        ]
        .into_iter()
        .filter(|&(n, _)| n > 0)
        .map(|(n, key)| l10n.count(key, n))
        .collect();
        lines.push(l10n.fmt(
            "ko-import-with-highlights",
            &[("books", p.highlight_books.into()), ("kinds", kinds.join(", ").into())],
        ));
    }
    if p.unreadable > 0 {
        lines.push(unreadable_line(p, l10n));
    }
    let note = if !p.importable() {
        l10n.t("ko-import-note-up-to-date")
    } else if amazon {
        l10n.t("am-import-note")
    } else {
        l10n.t("ko-import-note-one-way")
    };
    (lines.join("\n"), note)
}

/// "Couldn't read 5 books: a.epub, b.epub and 3 more".
fn unreadable_line(p: &Preview, l10n: L10n) -> String {
    let names: Vec<_> =
        p.unreadable_books.iter().map(|b| b.file_name().unwrap_or_default().to_string_lossy()).collect();
    let more = p.unreadable - names.len().min(UNREADABLE_SHOWN);
    let names_joined = names.join(", ");
    if more > 0 {
        l10n.fmt(
            "ko-import-unreadable-more",
            &[("count", p.unreadable.into()), ("names", names_joined.into()), ("more", more.into())],
        )
    } else {
        l10n.fmt("ko-import-unreadable", &[("count", p.unreadable.into()), ("names", names_joined.into())])
    }
}

#[cfg(test)]
fn fullest_preview() -> Preview {
    Preview {
        not_started: 118,
        newer_in_koreader: 15,
        newer_in_verso: 8,
        up_to_date: 3,
        finished: 23,
        complete_only: 2,
        did_not_finish: 4,
        abandoned_only: 1,
        open_skipped: 1,
        unreadable: 5,
        unreadable_books: (0..3).map(|i| format!("/mnt/us/documents/A long book title {i}.epub").into()).collect(),
        changes: 133,
        highlight_books: 37,
        highlights: 412,
        notes: 58,
        bookmarks: 20,
        restyle_books: 0,
    }
}

/// The fullest preview's text and note (setup's page checks it fits).
#[cfg(test)]
pub(crate) fn fullest_text(l10n: L10n) -> (String, Cow<'static, str>) {
    preview_text(Origin::Koreader, &fullest_preview(), l10n)
}

/// Each thing the panel shows, at its longest, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let store = Store::at(std::env::temp_dir().join("verso-import-fit"));
    let imported = || Imported {
        written: 12,
        total: 133,
        highlights_written: 0,
        highlights_total: 37,
        highlighted: Vec::new(),
        error: None,
    };
    let scan = |preview| {
        let mut scan = Scan::default();
        scan.preview = preview;
        Stage::Preview(Box::new(scan))
    };
    let mut parts = Vec::new();
    for origin in [Origin::Koreader, Origin::Amazon] {
        for stage in [
            Stage::Scanning(0, 0),
            Stage::Importing(ImportPhase::Highlights, 0, 1),
            scan(fullest_preview()),
            scan(Preview::default()),
            scan(Preview { up_to_date: 3, ..Default::default() }),
            Stage::Failed(FlowError::Read),
            Stage::Failed(FlowError::Import),
            Stage::Failed(FlowError::Save { imported: imported(), error: "No space left on device".into() }),
        ] {
            let flow = Flow { origin, store: store.clone(), waker: Waker::new(|| {}), stage, job: None };
            parts.extend(match panel_for(&flow, l10n) {
                Panel::Works(panel) => panel.fit_parts("ImportPanel", t, screen, text, l10n),
                Panel::Says(question) => question.fit_parts("ImportPanel", t, screen, text, l10n),
            });
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_text_names_counts_and_unreadable_books() {
        let l10n = L10n::default();
        let mut full = fullest_preview();
        let (text, note) = preview_text(Origin::Koreader, &full, l10n);
        assert!(text.starts_with("KOReader progress found for 148 books:\n    118 not started in Verso\n"), "{text}");
        assert!(text.contains("    23 marked finished, 4 given up\n"), "{text}");
        assert!(text.contains("A long book title 2.epub and 2 more"), "{text}");
        assert!(text.contains("37 books with new highlights: 412 highlights, 58 notes, 20 bookmarks"), "{text}");
        assert!(note.contains("one way"));
        full.changes = 0;
        assert!(preview_text(Origin::Koreader, &full, l10n).1.contains("one way"), "highlights alone import");
        full.highlight_books = 0;
        assert!(preview_text(Origin::Koreader, &full, l10n).1.starts_with("Nothing to import"));
        assert_eq!(
            preview_text(Origin::Koreader, &Preview::default(), l10n).0,
            "No KOReader progress or highlights found."
        );
        let restyles = Preview { restyle_books: 1, ..Default::default() };
        assert_eq!(
            preview_text(Origin::Koreader, &restyles, l10n),
            (String::new(), "Imported one way; KOReader's files aren't changed.".into())
        );
        let only = Preview { highlight_books: 1, notes: 1, ..Default::default() };
        assert_eq!(preview_text(Origin::Koreader, &only, l10n).0, "1 book with new highlights: 1 note");
    }

    #[test]
    fn amazon_s_import_names_its_own_reader() {
        let l10n = L10n::default();
        let preview = |p: &Preview| preview_text(Origin::Amazon, p, l10n);
        assert_eq!(preview(&Preview::default()).0, "No Amazon’s reader progress found.");
        let found = Preview { not_started: 2, newer_in_koreader: 1, changes: 3, ..Default::default() };
        let (text, note) = preview(&found);
        assert_eq!(
            text,
            "Amazon’s reader progress found for 3 books:\n    2 not started in Verso\n    1 newer in Amazon’s reader"
        );
        assert!(note.starts_with("Only your place"), "{note}");
        let imported = Imported {
            written: 1,
            total: 1,
            highlights_written: 0,
            highlights_total: 0,
            highlighted: Vec::new(),
            error: None,
        };
        assert_eq!(imported_text(Origin::Amazon, &imported, l10n), "Imported Amazon’s reader progress for 1 book");
    }

    #[test]
    fn importing_progress_uses_phase_specific_wording_and_preview_denominators() {
        let l10n = L10n::default();
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().to_path_buf());
        let mut scan = Scan::default();
        scan.preview = Preview { changes: 26, highlight_books: 22, ..Default::default() };
        let mut flow = Flow {
            origin: Origin::Koreader,
            store: store.clone(),
            waker: Waker::new(|| {}),
            stage: Stage::Preview(Box::new(scan)),
            job: None,
        };

        // Starting import from progress + highlights begins in the progress phase with the preview's changes count.
        flow.import();
        assert!(flow.importing());
        assert_eq!(flow.text(l10n), ("Importing progress… 0 of 26".into(), "".into()));
        flow.job = None;

        // Progress updates reflect each phase and its own denominator.
        assert_eq!(flow.apply(Event::Importing(ImportPhase::Progress, 12, 26), l10n), None);
        assert_eq!(flow.text(l10n), ("Importing progress… 12 of 26".into(), "".into()));
        assert_eq!(flow.apply(Event::Importing(ImportPhase::Highlights, 0, 22), l10n), None);
        assert_eq!(flow.text(l10n), ("Importing highlights… 0 of 22".into(), "".into()));
        assert_eq!(flow.apply(Event::Importing(ImportPhase::Highlights, 22, 22), l10n), None);
        assert_eq!(flow.text(l10n), ("Importing highlights… 22 of 22".into(), "".into()));

        let done = flow.apply(
            Event::Imported(Imported {
                written: 26,
                total: 26,
                highlights_written: 22,
                highlights_total: 22,
                highlighted: Vec::new(),
                error: None,
            }),
            l10n,
        );
        assert!(!flow.importing());
        assert_eq!(done.as_deref(), Some("Imported KOReader progress for 26 books and highlights for 22"));

        // Highlights-only preview starts directly in the highlights phase.
        let mut hl_scan = Scan::default();
        hl_scan.preview = Preview { highlight_books: 4, highlights: 9, ..Default::default() };
        let mut hl_flow = Flow {
            origin: Origin::Koreader,
            store,
            waker: Waker::new(|| {}),
            stage: Stage::Preview(Box::new(hl_scan)),
            job: None,
        };
        hl_flow.import();
        assert_eq!(hl_flow.text(l10n), ("Importing highlights… 0 of 4".into(), "".into()));
        hl_flow.job = None;
    }

    /// Each state of the panel and each error: what it says, whether it can be
    /// stopped or answered, and that nothing closes it while it writes.
    #[test]
    fn the_panel_follows_the_work_and_closes_only_when_nothing_is_written() {
        use crate::geom::Point;
        use crate::gfx::{Canvas, IconRenderer, TextRenderer};
        let (dir, l10n, t) = (tempfile::tempdir().unwrap(), L10n::english(), Theme::for_dpi(300));
        let store = Store::at(dir.path().to_path_buf());
        let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
        let found = |preview| {
            let mut scan = Scan::default();
            scan.preview = preview;
            Stage::Preview(Box::new(scan))
        };
        let some = Preview {
            newer_in_koreader: 4,
            changes: 5,
            finished: 1,
            highlight_books: 1,
            highlights: 2,
            notes: 2,
            ..Default::default()
        };
        let imported = |written, total| Imported {
            written,
            total,
            highlights_written: 0,
            highlights_total: 0,
            highlighted: Vec::new(),
            error: None,
        };
        let save = FlowError::Save { imported: imported(2, 5), error: "No space left".into() };
        for (stage, says, answers) in [
            (Stage::Scanning(0, 0), "Looking…", &["Stop"][..]),
            (Stage::Scanning(3, 40), "Looked at 3 of 40 books", &["Stop"]),
            (
                found(some),
                "4 books with a newer place\n1 finished book\n2 highlights and 2 notes",
                &["Bring over", "Not now"],
            ),
            (found(Preview::default()), "No KOReader progress or highlights found.", &["OK"]),
            (Stage::Importing(ImportPhase::Progress, 2, 5), "2 of 5 books", &[]),
            (Stage::Importing(ImportPhase::Highlights, 0, 1), "Highlights: 0 of 1 books", &[]),
            (Stage::Failed(FlowError::Read), "Couldn't read KOReader data.", &["OK"]),
            (Stage::Failed(FlowError::Import), "Couldn't import from KOReader.", &["OK"]),
            (Stage::Failed(save), "No space left", &["OK"]),
        ] {
            let writes = matches!(stage, Stage::Importing(..));
            let flow =
                Flow { origin: Origin::Koreader, store: store.clone(), waker: Waker::new(|| {}), stage, job: None };
            let mut panel = ImportPanel::of(flow, l10n);
            let mut canvas = Canvas::new(1236, 1648);
            panel.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut vec![]));
            match &panel.panel {
                Panel::Works(p) => assert_eq!(p.line(), says),
                Panel::Says(q) => assert!(q.text().contains(says), "{says}: {}", q.text()),
            }
            let all = ["Stop", "Bring over", "Not now", "OK"];
            let shown: Vec<_> = all.into_iter().filter(|label| panel.button(label).is_some()).collect();
            assert_eq!(shown, answers, "{says}");
            let mut tap = |p: Point| {
                panel.on_gesture(&Gesture::Down(p));
                panel.on_gesture(&Gesture::Tap(p)).1
            };
            // A tap beside it leaves the work alone, and answers a question.
            let beside = tap(Point::new(40, 300));
            assert_eq!(beside.is_some(), !writes && answers != ["Stop"], "{says}");
            if let Some(way_out) = answers.last() {
                let at = panel.button(way_out).unwrap().center();
                panel.on_gesture(&Gesture::Down(at));
                assert_eq!(panel.on_gesture(&Gesture::Tap(at)).1, Some(Outcome::Close), "{says}");
            }
            // Nothing is left for `Drop` to wait for.
            panel.flow.stage = Stage::Done(imported(0, 0));
        }
    }

    /// The books a bulk import highlighted are marked for sync, with sync
    /// Off too, also when the screen goes (Verso quits) before reading the
    /// result.
    #[test]
    fn a_bulk_import_marks_the_books_whose_highlights_changed() {
        use crate::sync::clippings::ClippingsState;
        use crate::sync::service::tests::setup_with;
        let t = setup_with(None, Box::new(|_, _, _| Ok(None)));
        let store = Store::at(t.data.clone()).with_sync(t.service.clone());
        let imported = |book: &str| {
            Event::Imported(Imported {
                written: 0,
                total: 0,
                highlights_written: 1,
                highlights_total: 1,
                highlighted: vec![book.into()],
                error: None,
            })
        };
        let flow = |job| Flow {
            origin: Origin::Koreader,
            store: store.clone(),
            waker: Waker::new(|| {}),
            stage: Stage::Importing(ImportPhase::Highlights, 0, 1),
            job,
        };
        let due = || {
            t.service.wait_idle();
            let state = ClippingsState::load(&ClippingsState::path(&t.data)).unwrap();
            state.due.into_iter().collect::<Vec<_>>()
        };
        flow(None).apply(imported("a"), L10n::default());
        assert_eq!(due(), ["a"]);
        drop(flow(Some(Job::ended_with(imported("b")))));
        assert_eq!(due(), ["a", "b"]);
    }
}
