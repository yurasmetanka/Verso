//! Updates: the sheet that offers one, the panel that gets it and restarts
//! Verso to install it, and the question before going back to the previous
//! version. What an update or a rollback leaves to tell is Home's
//! (`books/news.rs`).
use std::sync::Arc;

use verso_update::Version;
use verso_update::check::{Module, ModuleState, Offer};
use verso_update::launcher::{EXIT_GO_BACK, EXIT_INSTALL};

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::platform::Waker;
use crate::screens::paged_text::PagedText;
use crate::screens::progress::ProgressPanel;
use crate::screens::question::{Question, Reply, Stage, Title, WIDTHS_MM};
use crate::screens::{Action, EventCx, Screen, release_notes};
use crate::screens::{downloads, format};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK2, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{Button, ButtonKind, Sheet};
use crate::update::download::{DownloadError, Step};
use crate::update::{self, DownloadState, FileOffer, Job, Status, Updates};

/// A sheet at the bottom in portrait, or at the right in landscape, where a
/// bottom sheet tall enough for its text would cover nearly everything.
pub(crate) fn sheet(title: impl Into<String>, height: i32, screen: Rect, t: &Theme) -> Sheet {
    if screen.w > screen.h {
        Sheet::side(title, screen.w * 11 / 20, true, screen, t)
    } else {
        Sheet::open(title, height.min(screen.h - t.top_bar), screen, t)
    }
}

/// `2026-12-01` → `1 December 2026`; anything else as it is.
pub fn release_date(date: &str, l10n: L10n) -> String {
    let mut parts = date.splitn(3, '-').map(|p| p.parse::<i32>().ok());
    match (parts.next().flatten(), parts.next().flatten(), parts.next().flatten()) {
        (Some(year), Some(month @ 1..=12), Some(day @ 1..=31)) => {
            let m = format::date_month(month as u8, l10n);
            l10n.fmt("date-release", &[("day", day.into()), ("month", (&*m).into()), ("year", year.into())])
        }
        _ => date.to_owned(),
    }
}

/// What the person chose on the offer sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OfferEvent {
    Close,
    Update,
    Later,
    Skip,
}

/// "Verso 0.3.0": the download size and date, what's new, and Update /
/// Later / Skip this version. The notes (`release_notes`) fill the room
/// between the date and the buttons; longer ones turn in pages with a pager
/// above the buttons, or by swiping. Portrait gets a bottom sheet of a fixed
/// height, or the tallest one for notes that need pages; landscape a side
/// sheet.
pub struct OfferSheet {
    sheet: Sheet,
    screen: Rect,
    pub offer: Offer,
    meta: Rect,
    notes: PagedText,
    /// The file offer the update is from, if it is not a download: what
    /// Update installs, whatever a rescan finds meanwhile.
    pub(crate) file: Option<Arc<FileOffer>>,
    /// Under the notes, a line each: the parts a file also installs, and why
    /// Update is off (a part file to copy, or no launcher that installs).
    foot: String,
    /// The height `foot` needs at the sheet's width, once measured.
    foot_h: i32,
    update: Button,
    later: Button,
    skip: Button,
}

impl OfferSheet {
    /// `file`: the file offer this update comes from, if it does.
    pub fn new(t: &Theme, screen: Rect, offer: Offer, file: Option<Arc<FileOffer>>, l10n: L10n) -> Self {
        let (mut foot, mut can_update) = (Vec::new(), true);
        if let Some(found) = file.as_ref().map(|f| &f.found) {
            let names: Vec<&str> = found
                .parts
                .iter()
                .map(|p| {
                    let c = found.update.iter().flat_map(|u| &u.manifest.components).find(|c| c.id == p.id);
                    c.map(|c| c.name.as_str()).filter(|n| !n.is_empty()).unwrap_or(&p.id)
                })
                .collect();
            if !names.is_empty() {
                foot.push(l10n.fmt("update-file-parts", &[("names", names.join(", ").into())]));
            }
            if !found.missing.is_empty() {
                let files: Vec<&str> = found.missing.iter().map(|m| m.name.as_str()).collect();
                foot.push(l10n.fmt("update-file-blocked", &[("files", files.join(", ").into())]));
                can_update = false;
            }
        }
        if !update::can_install() {
            foot.push(l10n.t("update-blocked").into_owned());
            can_update = false;
        }
        let mut update = Button::new(l10n.t("update-action"), ButtonKind::Primary);
        update.enabled = can_update;
        let mut this = Self {
            sheet: sheet(format!("Verso {}", offer.version), t.mm(100.0), screen, t),
            screen,
            notes: release_notes::paged(&offer.notes, Rect::default(), t, l10n),
            offer,
            meta: Rect::default(),
            file,
            foot: foot.join("\n"),
            foot_h: t.mm(7.0),
            update,
            later: Button::new(l10n.t("update-later"), ButtonKind::Secondary),
            skip: Button::new(l10n.t("update-skip"), ButtonKind::Secondary),
        };
        this.place(t);
        this
    }

    /// The job Update runs: the sheet's own file offer, or the download of its version.
    pub fn job(&self) -> Job {
        match &self.file {
            Some(file) => Job::UpdateFromFiles(file.clone()),
            None => Job::Update(self.offer.version.clone()),
        }
    }

    /// Lays the sheet out at its size: the buttons along its bottom, the
    /// notes above them.
    fn place(&mut self, t: &Theme) {
        let c = self.sheet.content(t);
        let bottom = c.bottom() - t.margin - t.button_h;
        let w = (c.w - t.mm(3.0)) / 2;
        self.later.place(Rect::new(c.x, bottom, w, t.button_h), t);
        self.skip.place(Rect::new(c.right() - w, bottom, w, t.button_h), t);
        self.update.place(Rect::new(c.x, bottom - t.mm(3.0) - t.button_h, c.w, t.button_h), t);
        // Room for two lines: the meta line splits on 800x600.
        self.meta = Rect { h: t.mm(7.0), ..c };
        let notes_top = c.y + t.mm(6.0) + t.mm(12.0);
        let notes_bottom =
            if self.foot.is_empty() { self.update.rect().y - t.mm(4.0) } else { self.foot_rect(t).y - t.mm(3.0) };
        self.notes.place(Rect::new(c.x, notes_top, c.w, (notes_bottom - notes_top).max(1)), t);
    }

    /// Lays the notes out. Notes that need pages get the tallest bottom
    /// sheet, for fewer of them; one page, a sheet just tall enough.
    fn lay_out(&mut self, text: &mut crate::gfx::TextRenderer, t: &Theme) {
        if self.notes.laid_out() {
            return;
        }
        let foot_h = text.measure(&self.foot, t.small, Some(self.meta.w as f32)).1.ceil() as i32;
        if !self.foot.is_empty() && foot_h.max(t.mm(7.0)) != self.foot_h {
            self.foot_h = foot_h.max(t.mm(7.0));
            self.place(t);
        }
        self.notes.lay_out(text);
        if let Some(height) = fitted_height(&self.sheet, &self.notes, self.screen) {
            self.sheet = sheet(self.sheet.title.clone(), height, self.screen, t);
            self.place(t);
            self.notes.lay_out(text);
        }
    }

    /// One line, or two split at the dot where one doesn't fit (800x600).
    fn meta_line(&self, text: &mut crate::gfx::TextRenderer, t: &Theme, l10n: L10n) -> String {
        let date = release_date(&self.offer.released, l10n);
        let (one, two, first) = if self.file.is_some() {
            ("update-meta-file-line", "update-meta-file-two-lines", ("device", crate::platform::device_name().into()))
        } else {
            let size = format::file_size(self.offer.download, l10n);
            ("update-meta-line", "update-meta-two-lines", ("size", size.into()))
        };
        let args = [first, ("date", date.into())];
        let line = l10n.fmt(one, &args);
        if text.width(&line, t.small) <= self.meta.w as f32 { line } else { l10n.fmt(two, &args) }
    }

    /// The lines under the notes: the parts a file installs, and where Update is off, why.
    fn foot_rect(&self, t: &Theme) -> Rect {
        let m = self.meta;
        Rect::new(m.x, self.update.rect().y - self.foot_h - t.mm(2.0), m.w, self.foot_h)
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.lay_out(cx.text, t);
        self.sheet.draw(cx);
        let meta = self.meta_line(cx.text, t, cx.l10n);
        cx.paragraph(&meta, t.small.gray(INK2), self.meta, HAlign::Left);
        let notes = self.notes.body();
        cx.section_label(&cx.l10n.t("update-whats-new"), Rect::new(notes.x, notes.y - t.mm(8.0), notes.w, t.mm(8.0)));
        self.notes.draw(cx);
        if !self.foot.is_empty() {
            cx.paragraph(&self.foot, t.small.gray(INK2), self.foot_rect(t), HAlign::Left);
        }
        self.update.draw(cx);
        self.later.draw(cx);
        self.skip.draw(cx);
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<OfferEvent> {
        if self.sheet.on_gesture(g) {
            Some(OfferEvent::Close)
        } else if self.update.on_gesture(g) {
            Some(OfferEvent::Update)
        } else if self.later.on_gesture(g) {
            Some(OfferEvent::Later)
        } else if self.skip.on_gesture(g) {
            Some(OfferEvent::Skip)
        } else {
            self.notes.on_gesture(g);
            None
        }
    }

    pub fn on_key(&mut self, key: crate::platform::KeyAction) -> bool {
        self.notes.on_key(key)
    }

    /// Carries out Later or Skip.
    pub fn apply(&self, event: &OfferEvent, updates: &Updates) {
        match event {
            OfferEvent::Later => updates.postpone(&self.offer.version),
            OfferEvent::Skip => updates.skip(&self.offer.version),
            OfferEvent::Close | OfferEvent::Update => {}
        }
    }
}

/// The bottom sheet's height once its notes are laid out, when it should
/// change: the whole screen for notes in pages, or less for one page so the
/// refreshed area stays tight. None in landscape (a full-height side sheet)
/// or when the height is already right.
fn fitted_height(sheet: &Sheet, notes: &PagedText, screen: Rect) -> Option<i32> {
    if screen.w > screen.h {
        return None;
    }
    let height = match notes.one_page_height() {
        Some(needed) => sheet.rect().h - (notes.body().h - needed).max(0),
        None if notes.pager.pages > 1 => screen.h,
        None => return None,
    };
    (height != sheet.rect().h).then_some(height)
}

/// Downloads the update (or stages a module install or removal), says that
/// Verso restarts, and exits for the launcher to install it: a panel over the
/// page it was started on. Stop ends the download; what went wrong says why,
/// and offers to try again where that helps.
pub struct UpdateScreen {
    updates: Arc<Updates>,
    waker: Waker,
    job: Job,
    status: Status,
    l10n: L10n,
    /// The download was started (it waits while a check runs).
    started: bool,
    battery: Option<crate::platform::Battery>,
    panel: ProgressPanel,
    /// In its place: why it stopped.
    trouble: Option<Question<()>>,
    /// Exit for the launcher, or close, once this frame is on screen.
    finish: Option<Action>,
    /// The install exit was refused (a save failed): Try again asks once more.
    refused: bool,
}

impl UpdateScreen {
    pub fn new(updates: Arc<Updates>, waker: Waker, job: Job, cx: &EventCx) -> Self {
        let status = updates.status();
        let panel = progress_panel(&job, &updates, cx.l10n);
        let mut this = Self {
            updates,
            waker,
            job,
            status,
            l10n: cx.l10n,
            started: false,
            battery: cx.battery,
            panel,
            trouble: None,
            finish: None,
            refused: false,
        };
        this.start();
        this.show();
        this
    }

    /// Starts (or restarts) the download; waits if a check is running.
    fn start(&mut self) {
        self.started = self.updates.start(self.job.clone(), self.battery, &self.waker);
        self.status = self.updates.status();
    }

    fn failure(&self) -> Option<&DownloadError> {
        match &self.status.download {
            // Stopped by the person: there is nothing to say.
            Some(DownloadState::Failed(e)) if self.started && *e != DownloadError::Cancelled => Some(e),
            _ => None,
        }
    }

    fn working(&self) -> bool {
        !self.started || matches!(self.status.download, Some(DownloadState::Working(_)))
    }

    /// The line on how far it is, and how much is done of a thousand.
    fn progress(&self) -> (String, Option<u16>) {
        let text = |key: &str| self.l10n.t(key).into_owned();
        if !self.started {
            return (text("update-waits-for-check"), None);
        }
        match &self.status.download {
            Some(DownloadState::Working(Step::Preparing) | DownloadState::Failed(_)) | None => {
                (text("update-preparing"), None)
            }
            Some(DownloadState::Working(Step::Downloading { done, total })) => {
                let permille = done.saturating_mul(1000) / (*total).max(1);
                (downloading(*done, *total, self.l10n), Some(permille.min(1000) as u16))
            }
            Some(DownloadState::Working(Step::Unpacking { .. } | Step::Finishing)) => {
                (text("update-checking"), Some(1000))
            }
            Some(DownloadState::Ready(_)) => (text("update-restarts-soon"), Some(1000)),
        }
    }

    /// Brings the panel up to the status: whether that shows.
    fn show(&mut self) -> bool {
        let had_trouble = self.trouble.is_some();
        self.trouble = self.trouble_panel();
        if self.trouble.is_some() {
            return true;
        }
        if self.started && matches!(self.status.download, Some(DownloadState::Failed(_))) {
            // It stopped, as asked: the panel goes.
            return had_trouble;
        }
        if self.status.cancelling {
            let stopping = self.l10n.t("transfer-stopping");
            self.panel.stopping(stopping);
            return true;
        }
        // The files are here: nothing is left to stop.
        let download = &self.status.download;
        if self.started
            && matches!(
                download,
                Some(DownloadState::Ready(_) | DownloadState::Working(Step::Unpacking { .. } | Step::Finishing))
            )
        {
            self.panel.past_stop();
        }
        let (line, done) = self.progress();
        self.panel.set(line, done) || had_trouble
    }

    /// Why it stopped, and that nothing was changed; None while it goes well.
    fn trouble_panel(&self) -> Option<Question<()>> {
        let l10n = self.l10n;
        let mut again = Some(l10n.t("common-try-again").into_owned());
        let (title, why) = if self.refused {
            (l10n.t("update-refused-title"), l10n.t("update-refused-body").into_owned())
        } else {
            let error = self.failure()?;
            if let DownloadError::ReleaseChanged(newer) = error {
                // A newer release came out: Try again gets that one.
                again = Some(l10n.fmt("update-to-version", &[("version", newer.to_string().into())]));
            } else if !error.retry_helps() {
                again = None;
            }
            (format::download_error_title(error, l10n), format::download_error_plain(error, l10n))
        };
        let version = self.status.current.to_string();
        let unchanged = l10n.fmt("update-note-unchanged", &[("version", version.into())]);
        let answers = again
            .map(|again| (Icon::Sync, again))
            .into_iter()
            .chain([(Icon::Close, l10n.t("common-close").into_owned())])
            .collect();
        let text = format!("{why} {unchanged}");
        Some(Question::new((), Title::plain(title), text, answers).sized(&WIDTHS_MM[1..], 0.0))
    }

    fn refresh(&mut self) -> bool {
        self.status = self.updates.status();
        if !self.started && !self.updates.checking() {
            self.start();
        }
        self.arm_finish();
        self.show()
    }

    /// Queues the exit (or close) the download's end calls for.
    fn arm_finish(&mut self) {
        match &self.status.download {
            Some(DownloadState::Ready(_)) if self.started && !self.refused => {
                self.finish = Some(Action::ExitWith(EXIT_INSTALL))
            }
            Some(DownloadState::Failed(DownloadError::Cancelled)) if self.started => self.finish = Some(Action::Pop),
            _ => {}
        }
    }

    /// Try again, or the newer version that came out meanwhile.
    fn try_again(&mut self, cx: &EventCx) {
        if self.refused {
            self.refused = false;
            self.finish = Some(Action::ExitWith(EXIT_INSTALL));
        } else {
            if let Some(DownloadError::ReleaseChanged(newer)) = self.failure() {
                self.job = Job::Update(newer.clone());
            }
            self.battery = cx.battery;
            self.start();
        }
        self.panel = progress_panel(&self.job, &self.updates, self.l10n);
        self.show();
    }
}

/// The panel of `job`, with room for all it says.
fn progress_panel(job: &Job, updates: &Updates, l10n: L10n) -> ProgressPanel {
    // The name isn't cut: the panel is wider for it, or has two lines.
    let modules = updates.modules();
    let named = |key, id: &str| Title::plain(l10n.fmt(key, &[("name", module_name(&modules, id).into())]));
    let title = match job {
        Job::Update(_) | Job::UpdateFromFiles(_) => {
            let version = job.update_version().map(ToString::to_string).unwrap_or_default();
            Title::plain(l10n.fmt("update-getting", &[("version", version.into())]))
        }
        Job::InstallModule(id) => named("update-installing-module", id),
        Job::InstallModuleFromFile(file) => named("update-installing-module", &file.part.id),
        Job::RemoveModule(id) => named("update-removing-module", id),
    };
    let keys =
        ["update-waits-for-check", "update-preparing", "update-checking", "update-restarts-soon", "transfer-stopping"];
    // As many digits as it will take, where the size is known.
    let status = updates.status();
    let size = match job {
        Job::Update(_) => status.update().map(|(offer, _)| offer.download),
        _ => None,
    };
    let most = if size.is_some_and(|size| size < 9_950_000) { 8_800_000 } else { 88_800_000 };
    let lines = keys.map(|key| l10n.t(key).into_owned()).into_iter().chain([downloading(most, most, l10n)]);
    ProgressPanel::new(title, "", lines.collect()).stoppable(l10n)
}

/// Module `id`'s name as its row in Downloads has it, else its id.
fn module_name<'a>(modules: &'a [(Module, ModuleState)], id: &'a str) -> &'a str {
    modules.iter().find(|(m, _)| m.id == id).map_or(id, |(m, _)| downloads::module_name(m))
}

/// "5 of 8.4 MB. Then it restarts."
fn downloading(done: u64, total: u64, l10n: L10n) -> String {
    let megabytes = done as f64 / 1e6;
    let decimals = if (megabytes * 10.0).round() % 10.0 == 0.0 { 0 } else { 1 };
    let args =
        [("done", format::decimal(megabytes, decimals, l10n).into()), ("total", format::file_size(total, l10n).into())];
    l10n.fmt("update-downloading", &args)
}

impl Screen for UpdateScreen {
    fn over(&self) -> bool {
        true
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        match &mut self.trouble {
            Some(trouble) => trouble.draw(cx),
            None => self.panel.draw(cx),
        }
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let pressed = |this: &Self| (this.panel.is_pressed(), this.trouble.as_ref().and_then(Question::pressed));
        let before = pressed(self);
        let action = self.gesture(g, cx);
        if pressed(self) != before {
            cx.redraw();
        }
        action
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        if (self.updates.revision() != self.status.revision || !self.started) && self.refresh() {
            cx.redraw();
        }
    }

    /// Scripted screenshots wait for the download to end.
    fn busy(&self) -> bool {
        self.working()
    }

    fn exit_refused(&mut self) {
        self.finish = None;
        self.refused = true;
        self.show();
    }

    fn has_pending_work(&self) -> bool {
        self.finish.is_some()
    }

    fn run_pending_work(&mut self, _cx: &mut EventCx) -> Action {
        self.finish.take().unwrap_or(Action::None)
    }
}

impl UpdateScreen {
    fn gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        if let Some(trouble) = &mut self.trouble {
            let last = trouble.count() - 1;
            match trouble.on_gesture(&g) {
                None => {}
                // Close is last; beside the panel means it too.
                Some(Reply::Answer(i)) if i < last => {
                    self.try_again(cx);
                    cx.redraw();
                }
                Some(_) => return Action::Pop,
            }
            return Action::None;
        }
        if self.panel.on_gesture(&g) {
            if !self.started {
                return Action::Pop;
            }
            self.updates.cancel_download();
            self.refresh();
            cx.redraw();
        }
        Action::None
    }
}

/// "Go back to Verso 0.2.1?" in Settings → General → Updates.
/// Working ("Going back…") once chosen, then Verso exits.
pub(crate) struct GoBackSheet(Question<()>);

impl GoBackSheet {
    pub fn new(current: &Version, previous: &Version, l10n: L10n) -> Self {
        let title = l10n.fmt("go-back-title", &[("version", previous.to_string().into())]);
        let message = l10n.fmt(
            "go-back-message",
            &[("previous", previous.to_string().into()), ("current", current.to_string().into())],
        );
        let answers = vec![
            (Icon::Refresh, l10n.t("go-back-confirm").into_owned()),
            (Icon::ArrowLeft, l10n.fmt("go-back-stay", &[("version", current.to_string().into())])),
        ];
        Self(Question::new((), Title::plain(title), message, answers))
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        self.0.draw(cx);
    }

    /// Some(true) to go back (shows "Going back…"), Some(false) to close.
    pub fn on_gesture(&mut self, g: &Gesture, l10n: L10n) -> Option<bool> {
        let going = self.0.on_gesture(g)?.accepts();
        if going {
            self.0.start_working(l10n.t("go-back-going"));
        }
        Some(going)
    }

    /// Once "Going back…" is on screen: the exit that asks the launcher.
    pub fn exit(&self) -> Option<Action> {
        (self.0.stage == Stage::Working).then_some(Action::ExitWith(EXIT_GO_BACK))
    }
}

#[cfg(test)]
fn sample_offer(notes: &str) -> Offer {
    Offer {
        version: "10.12.3".parse().unwrap(),
        released: "2026-12-01".into(),
        notes: notes.into(),
        components: vec!["app".into()],
        download: 12_300_000,
        unpacked: 15_000_000,
    }
}

/// A file offer of `sample_offer`'s release, for tests: parts as (id, module
/// name), the part files still to copy as (id, file name), and refused files
/// by name.
#[cfg(test)]
pub(crate) fn sample_file(
    parts: &[(&str, &str)],
    missing: &[(&str, &str)],
    refused: &[(&str, verso_update::files::Reason)],
) -> Arc<FileOffer> {
    use verso_update::files::{Candidate, FileInfo, Found, MissingPart, Part, Refused};
    use verso_update::{Archive, Component, FORMAT, Manifest};
    let info =
        |name: &str| FileInfo { folder: "top".into(), path: format!("/mnt/us/{name}").into(), size: 1, mtime: 1 };
    let offer = sample_offer("Faster page turns.");
    let component = |id: &str, name: &str, required| Component {
        id: id.into(),
        hash: String::new(),
        required,
        min_app: None,
        install: String::new(),
        name: name.into(),
        description: String::new(),
        archive: Archive { url: String::new(), size: 1, sha256: String::new() },
        files: Vec::new(),
    };
    let components = std::iter::once(component("app", "", true))
        .chain(parts.iter().map(|(id, name)| component(id, name, false)))
        .collect();
    let manifest = Manifest {
        format: FORMAT,
        version: offer.version.clone(),
        released: offer.released.clone(),
        notes: offer.notes.clone(),
        details: String::new(),
        components,
    };
    Arc::new(FileOffer {
        found: Found {
            update: Some(Candidate {
                file: info("verso-10.12.3.zip"),
                manifest,
                manifest_bytes: Vec::new(),
                signature: String::new(),
                offer,
            }),
            parts: parts.iter().map(|(id, _)| Part { id: (*id).into(), file: info(&format!("{id}.tar.gz")) }).collect(),
            module_parts: Vec::new(),
            missing: missing.iter().map(|(id, name)| MissingPart { id: (*id).into(), name: (*name).into() }).collect(),
            quiet: Vec::new(),
            refused: refused.iter().map(|(name, reason)| Refused { file: info(name), reason: *reason }).collect(),
        },
    })
}

/// Release notes too long for one page of the offer sheet on any screen.
/// A keeper with Automatic mode off, for an `Updates` in tests.
#[cfg(test)]
pub(crate) fn test_keeper() -> Arc<crate::platform::wifi::Keeper> {
    Arc::new(crate::platform::wifi::Keeper::new(Arc::new(crate::platform::wifi::DeviceRadio), false))
}

#[cfg(test)]
fn long_notes() -> String {
    let item = "- A change that takes a line or two to describe on a small screen.\n";
    format!("The tenth beta.\n\n## Reading\n{}\n## Library\n{}", item.repeat(12), item.repeat(12))
}

/// The offer (with one page of notes, and with several) and go-back
/// sheets, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::{Parts, text_h};
    let mut samples = Vec::new();
    // From a file, with a part to install and two part files to copy.
    let file = sample_file(
        &[("fonts-serif", "Serif fonts")],
        &[("fonts-sans", "fonts-sans-10.12.3.tar.gz"), ("ru-forms", "ru-forms-10.12.3.tar.gz")],
        &[],
    );
    for (name, notes, file) in [
        ("OfferSheet", "Faster page turns.\n\n- Dictionary fixes.".into(), None),
        ("OfferSheet pages", long_notes(), None),
        ("OfferSheet from file", "Faster page turns.\n\n- Dictionary fixes.".into(), Some(file)),
    ] {
        let mut o = OfferSheet::new(t, screen, sample_offer(&notes), file, l10n);
        o.lay_out(text, t);
        let mut buttons = vec![o.update.rect(), o.later.rect(), o.skip.rect()];
        if o.notes.pager.visible() {
            buttons.push(o.notes.pager.rect());
        }
        let needed = o.notes.one_page_height().unwrap_or(t.body.line_height().ceil() as i32);
        let mut sheet = Parts::new(name, o.sheet.rect(), buttons).body(o.notes.body(), needed);
        let meta = o.meta_line(text, t, l10n);
        sheet = sheet.body(o.meta, text_h(text, &meta, t.small, o.meta.w));
        if !o.foot.is_empty() {
            let r = o.foot_rect(t);
            sheet = sheet.body(r, text_h(text, &o.foot, t.small, r.w));
        }
        samples.push(sheet);
    }
    let back = GoBackSheet::new(&"10.12.3".parse().unwrap(), &"10.11.0".parse().unwrap(), l10n);
    samples.extend(back.0.fit_parts("GoBackSheet", t, screen, text, l10n));
    let root = "/nonexistent".into();
    let updates = Arc::new(Updates::new(
        update::Paths::at(root, verso_update::Platform::Kindle),
        update::Source::configured(),
        test_keeper(),
    ));
    let version: Version = "10.12.3".parse().unwrap();
    // As long as the names of the parts get.
    let part = || "Russian word forms".to_owned();
    for job in [Job::Update(version.clone()), Job::InstallModule(part()), Job::RemoveModule(part())] {
        let panel = progress_panel(&job, &updates, l10n);
        samples.extend(panel.fit_parts("UpdateScreen", t, screen, text, l10n));
    }
    let mut screen_of = UpdateScreen {
        status: updates.status(),
        panel: progress_panel(&Job::Update(version.clone()), &updates, l10n),
        job: Job::Update(version.clone()),
        updates,
        waker: Waker::new(|| {}),
        l10n,
        started: true,
        battery: None,
        trouble: None,
        finish: None,
        refused: true,
    };
    samples.extend(screen_of.trouble_panel().unwrap().fit_parts("UpdateScreen refused", t, screen, text, l10n));
    screen_of.refused = false;
    let part = || "ru-forms-10.12.3.tar.gz".to_owned();
    for error in [
        DownloadError::Check(update::CheckError::WifiOff),
        DownloadError::Module(verso_update::check::ModuleRefusal::UpdateFirst),
        DownloadError::LowBattery(19),
        DownloadError::NotEnoughSpace { needed: 999_900_000, free: 0 },
        DownloadError::DiskFull,
        DownloadError::ReleaseChanged(version),
        DownloadError::Damaged(String::new()),
        DownloadError::PartDamaged(part()),
        DownloadError::FilesChanged,
        DownloadError::Blocked(vec![part(), part()]),
    ] {
        screen_of.status.download = Some(DownloadState::Failed(error));
        samples.extend(screen_of.trouble_panel().unwrap().fit_parts("UpdateScreen trouble", t, screen, text, l10n));
    }
    samples
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The name its row has, not the description.
    #[test]
    fn a_part_is_called_what_its_row_is() {
        let modules = [(downloads::sample_module_file().0, ModuleState::Available)];
        assert_eq!(module_name(&modules, "fonts-serif"), "Serif fonts");
        assert_eq!(module_name(&modules, "gone"), "gone");
    }

    #[test]
    fn release_dates_read_as_words() {
        let l10n = L10n::default();
        assert_eq!(release_date("2026-12-01", l10n), "1 December 2026");
        assert_eq!(release_date("2027-01-31", l10n), "31 January 2027");
        assert_eq!(release_date("2026-05-05", crate::i18n::locale("ru")), "5 мая 2026");
        assert_eq!(release_date("soon", l10n), "soon");
        assert_eq!(release_date("2026-13-01", l10n), "2026-13-01");
    }

    /// A file offer says it is from a file (no download size), lists the
    /// parts it also installs, and while a part file is missing says which
    /// to copy and turns Update off; an online one has none of that.
    #[test]
    fn a_file_offer_lists_its_parts_and_waits_for_the_missing_ones() {
        let (l10n, t) = (L10n::default(), Theme::for_dpi(300));
        let screen = Rect::new(0, 0, 1272, 1696);
        let mut text = crate::gfx::TextRenderer::new();
        let device = crate::platform::device_name();
        let sheet = |file| OfferSheet::new(&t, screen, sample_offer("Notes."), file, l10n);

        // Without a launcher that installs (as in tests), "Start Verso normally…" is the last line.
        let first = |s: &OfferSheet| s.foot.lines().next().unwrap_or_default().to_owned();
        let online = sheet(None);
        assert_eq!(online.foot.lines().count(), usize::from(!update::can_install()));
        assert!(online.meta_line(&mut text, &t, l10n).contains("12.3 MB download"));

        let ready = sheet(Some(sample_file(&[("fonts-serif", "Serif fonts")], &[], &[])));
        assert_eq!(first(&ready), "Also installs: Serif fonts");
        let meta = ready.meta_line(&mut text, &t, l10n);
        assert_eq!(meta, format!("From a file on your {device} · released 1 December 2026"));

        let blocked = sheet(Some(sample_file(&[], &[("fonts-sans", "fonts-sans-10.12.3.tar.gz")], &[])));
        assert_eq!(
            first(&blocked),
            "Copy fonts-sans-10.12.3.tar.gz beside the zip first, or remove that download in Downloads."
        );
    }

    /// The sheet starts the job for the offer it showed, with no lookup on tap.
    #[test]
    fn the_sheet_starts_the_job_for_its_own_offer() {
        let (l10n, t) = (L10n::default(), Theme::for_dpi(300));
        let screen = Rect::new(0, 0, 1272, 1696);
        let file = sample_file(&[], &[], &[]);
        let sheet = OfferSheet::new(&t, screen, sample_offer("Notes."), Some(file.clone()), l10n);
        assert!(matches!(sheet.job(), Job::UpdateFromFiles(a) if Arc::ptr_eq(&a, &file)));
        let online = OfferSheet::new(&t, screen, sample_offer("Notes."), None, l10n);
        assert!(matches!(online.job(), Job::Update(v) if v == "10.12.3".parse().unwrap()));
    }

    #[test]
    fn long_notes_turn_in_pages_and_short_ones_fit() {
        use crate::gfx::{Canvas, IconRenderer, TextRenderer};
        use crate::ui::gesture::Direction;
        let l10n = L10n::default();
        let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
        for (w, h, dpi) in [(1272, 1696, 300), (800, 600, 167)] {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            let mut canvas = Canvas::new(w as u32, h as u32);
            let mut draw =
                |o: &mut OfferSheet| o.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut vec![]));
            let mut short = OfferSheet::new(&t, screen, sample_offer("Faster page turns."), None, l10n);
            let (before, sheet_h) = (short.notes.body(), short.sheet.rect().h);
            draw(&mut short);
            assert!(!short.notes.pager.visible(), "{w}x{h}");
            if w > h {
                assert!(short.notes.body().h > before.h, "{w}x{h}: one page takes the pager's room too");
            } else {
                assert!(short.sheet.rect().h < sheet_h, "{w}x{h}: the bottom sheet shrinks to its notes");
                assert!(short.notes.one_page_height().is_some_and(|n| n <= short.notes.body().h), "{w}x{h}");
            }
            let mut long = OfferSheet::new(&t, screen, sample_offer(&long_notes()), None, l10n);
            draw(&mut long);
            assert!(long.notes.pager.visible() && long.notes.pager.pages > 1, "{w}x{h}");
            let (body, pager) = (long.notes.body(), long.notes.pager.rect());
            assert!(body.bottom() < pager.y && pager.bottom() < long.update.rect().y, "{w}x{h}: pager between");
            let at = body.center();
            assert_eq!(long.on_gesture(&Gesture::Swipe { dir: Direction::Left, from: at, to: at }), None);
            assert_eq!(long.notes.pager.page, 1, "{w}x{h}: a swipe turns the page");
            draw(&mut long);
        }
    }

    fn with_panel(test: impl FnOnce(&mut UpdateScreen, &mut EventCx)) {
        let root = tempfile::tempdir().unwrap();
        let updates = Arc::new(Updates::new(
            update::Paths::at(root.path().to_owned(), verso_update::Platform::Kindle),
            crate::update::Source::configured(),
            test_keeper(),
        ));
        let t = Theme::for_dpi(300);
        let mut cx = EventCx {
            theme: &t,
            screen: Rect::new(0, 0, 1236, 1648),
            now: std::time::Instant::now(),
            toast: &mut None,
            forced: &mut vec![],
            needs_redraw: &mut false,
            swipe: &mut None,
            battery: None,
            dark: false,
            l10n: L10n::english(),
        };
        let job = Job::Update("0.7.0".parse().unwrap());
        let mut panel = UpdateScreen::new(updates, Waker::new(|| {}), job, &cx);
        panel.started = true;
        test(&mut panel, &mut cx);
    }

    /// Draws it, and gives where its answers are, or its Stop.
    fn drawn(s: &mut UpdateScreen) -> Vec<crate::geom::Point> {
        use crate::gfx::{Canvas, IconRenderer, TextRenderer};
        let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
        let (t, mut canvas) = (Theme::for_dpi(300), Canvas::new(1236, 1648));
        s.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut vec![]));
        match &s.trouble {
            Some(trouble) => trouble.answers().iter().map(|tile| tile.rect().center()).collect(),
            None => s.panel.stop_rect().into_iter().map(|stop| stop.center()).collect(),
        }
    }

    fn tap(s: &mut UpdateScreen, p: crate::geom::Point, cx: &mut EventCx) -> Action {
        s.on_gesture(Gesture::Down(p), cx);
        s.on_gesture(Gesture::Tap(p), cx)
    }

    /// Each step of a download has its line, in a panel that stands still; it
    /// can be stopped until the files are here, and only a line that changed
    /// is drawn. A tap beside it does nothing.
    #[test]
    fn a_download_says_how_far_it_is_in_one_place() {
        with_panel(|s, cx| {
            let mut at = None;
            s.show();
            assert_eq!((s.panel.line(), s.panel.done()), ("Getting ready…", None));
            for (step, line, done, stops) in [
                (Step::Downloading { done: 0, total: 8_400_000 }, "0 of 8.4 MB. Then it restarts.", Some(0), true),
                (
                    Step::Downloading { done: 5_000_000, total: 8_400_000 },
                    "5 of 8.4 MB. Then it restarts.",
                    Some(595),
                    true,
                ),
                (Step::Finishing, "Checking the files…", Some(1000), false),
            ] {
                s.status.download = Some(DownloadState::Working(step));
                assert!(s.show() && !s.show(), "{line}");
                assert_eq!((s.panel.line(), s.panel.done()), (line, done));
                assert_eq!(drawn(s).len(), usize::from(stops), "{line}");
                assert_eq!(*at.get_or_insert(s.panel.rect()), s.panel.rect(), "{line}");
                assert!(matches!(tap(s, crate::geom::Point::new(300, 300), cx), Action::None));
            }
            s.status.download = Some(DownloadState::Ready("0.7.0".parse().unwrap()));
            assert!(s.show() && drawn(s).is_empty());
            assert_eq!(s.panel.line(), "Verso restarts in a moment.");
        });
    }

    /// Why it stopped, that nothing changed, and Try again only where that
    /// helps; stopped by the person, the panel just goes.
    #[test]
    fn a_stopped_download_says_why() {
        with_panel(|s, cx| {
            let current = s.status.current.to_string();
            let changed = DownloadError::ReleaseChanged("0.7.1".parse().unwrap());
            for (error, title, why, answers) in [
                (
                    DownloadError::Network(crate::net::FetchError::Timeout),
                    "The download stopped",
                    "The download was interrupted. Try again to continue it.",
                    &["Try again", "Close"][..],
                ),
                (
                    DownloadError::Check(update::CheckError::WifiOff),
                    "Wi-Fi is off",
                    "Turn on Wi-Fi in Settings → General → Wi-Fi, then try again.",
                    &["Try again", "Close"],
                ),
                (DownloadError::UpToDate, "Already up to date", "Verso is already up to date.", &["Close"]),
                (
                    changed,
                    "A newer version came out",
                    "Verso 0.7.1 came out in the meantime. Update again to get it.",
                    &["Update to 0.7.1", "Close"],
                ),
            ] {
                s.status.download = Some(DownloadState::Failed(error));
                assert!(s.show());
                let trouble = s.trouble.as_ref().unwrap();
                assert_eq!(trouble.title(cx.l10n), title);
                assert_eq!(trouble.text(), format!("{why} Nothing was changed: Verso {current} is still installed."));
                assert_eq!(trouble.answers().iter().map(|tile| tile.label()).collect::<Vec<_>>(), answers);
                let close = *drawn(s).last().unwrap();
                assert!(matches!(tap(s, close, cx), Action::Pop), "{title}");
            }
            s.status.download = Some(DownloadState::Failed(DownloadError::Cancelled));
            s.show();
            s.arm_finish();
            assert!(s.trouble.is_none() && matches!(s.run_pending_work(cx), Action::Pop));
        });
    }

    #[test]
    fn a_refused_install_exit_offers_try_again_and_close() {
        with_panel(|s, cx| {
            // The download finished: it asks to exit, once.
            s.status.download = Some(DownloadState::Ready("0.7.0".parse().unwrap()));
            s.arm_finish();
            assert!(matches!(s.run_pending_work(cx), Action::ExitWith(EXIT_INSTALL)));
            assert!(!s.has_pending_work());

            // The exit is refused: nothing re-asks, and the way out is on screen.
            s.exit_refused();
            s.arm_finish();
            assert!(!s.has_pending_work());
            assert_eq!(s.trouble.as_ref().unwrap().title(cx.l10n), "Couldn’t restart");

            // Try again asks for the exit once more.
            let retry = drawn(s)[0];
            tap(s, retry, cx);
            assert!(s.trouble.is_none() && s.panel.line().contains("restarts"));
            assert!(matches!(s.run_pending_work(cx), Action::ExitWith(EXIT_INSTALL)));

            // Refused again: Close leaves the panel.
            s.exit_refused();
            let close = drawn(s)[1];
            assert!(matches!(tap(s, close, cx), Action::Pop));
        });
    }
}
