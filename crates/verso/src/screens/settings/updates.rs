//! General → Updates. On top, the update that is ready: its version, size and
//! date, what is new in it, and its buttons; without one, the version that runs
//! and whether it is up to date, or what went wrong. Then the automatic check,
//! *Check now*, going back to the previous version, and Downloads. The version
//! tapped five times turns developer mode on or off.
//!
//! Home tells of an update until it is answered here: *Update* and *Skip this
//! one* do, and leaving the page without them means Later.
use std::cell::Cell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::clock::LocalDateTime;
use crate::geom::Rect;
use crate::gfx::{TextRenderer, Weight, WrappedLine};
use crate::i18n::L10n;
use crate::platform::awake;
use crate::screens::format;
use crate::screens::update::{GoBackSheet, OfferQuestion, UpdateScreen, release_date};
use crate::screens::{Action, EventCx, release_notes};
use crate::store::Store;
use crate::ui::gesture::Gesture;
use crate::ui::press::Look;
use crate::ui::theme::{INK, INK_SOFT, LineStyle, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::update::{self, OfferSource, Updates, whats_new};
use verso_update::Version;
use verso_update::files::Reason;

use super::model::{End, Next, Page, Row, RowEvent, RowId, Section};
use super::notes::{NotesPage, Subject};
use super::rows::draw_gray_button;
use super::{Env, PageId, ago, relabel_due, save};

/// Refused files told about: more would fill the page.
const MAX_REFUSED: usize = 3;
/// Lines of what is new; *All changes* has the rest.
const MAX_NEWS: usize = 6;

/// Above and below the head, above the line under its title, and around the
/// news.
const HEAD_TOP_MM: f32 = 1.0;
const HEAD_BELOW_MM: f32 = 3.7;
const LINE_TOP_MM: f32 = 0.5;
const NEWS_TOP_MM: f32 = 2.0;
const NEWS_BELOW_MM: f32 = 2.7;
const NEWS_LINE_MM: f32 = 4.23;
/// A gray button of the head: its height, the space beside its words and
/// between two of them, and the least width of the first.
const BUTTON_MM: f32 = 8.97;
const BUTTON_PAD_MM: f32 = 3.7;
const BUTTON_GAP_MM: f32 = 1.7;
const UPDATE_LEAST_MM: f32 = 27.9;

/// The row's value: "0.6.9 is ready", or the version that runs.
pub(super) fn summary(store: &Store) -> String {
    let status = store.updates().status();
    match status.update() {
        Some((offer, _)) => store.l10n().fmt("updates-value-ready", &[("version", offer.version.to_string().into())]),
        None => status.current.to_string(),
    }
}

pub(super) struct UpdatesPage {
    env: Env,
    updates: Arc<Updates>,
    status: update::Status,
    /// The installed version and the previous one, while "Go back" can
    /// restore it.
    go_back: Option<(Version, Version)>,
    /// This build has this version's notes.
    has_notes: bool,
    /// "Check now" was tapped here.
    asked: bool,
    /// The head's buttons, in the order of `HeadButton::ALL`.
    buttons: [Press; 3],
    /// Where the head's buttons, and how tall its version, were drawn last.
    placed: Vec<(HeadButton, Rect)>,
    version_h: i32,
    /// Taps on the version: five in a row turn developer mode on or
    /// off (more access in Wi-Fi transfer's Files).
    version_press: Press,
    version_taps: (u8, Instant),
    offer: Option<OfferQuestion>,
    go_back_sheet: Option<GoBackSheet>,
    /// The page of what's new, asked for.
    next: Option<NotesPage>,
    /// The version Home tells of, once the head showed it here and while
    /// nothing was chosen about it. Search has this page without showing it.
    unanswered: Option<Version>,
    /// *Update* was chosen, which leaves the news to Home if it didn't finish.
    updating: bool,
    /// When "Checked …" next changes. Stored, not worked out from now in
    /// `deadline`: a deadline recomputed on every call never comes due.
    relabel_at: Cell<Option<Instant>>,
}

impl UpdatesPage {
    pub(super) fn new(env: Env) -> Self {
        let updates = env.store.updates();
        Self {
            status: updates.status(),
            go_back: updates.previous(),
            updates,
            env,
            has_notes: whats_new::notes_for(&update::app_version()).is_some(),
            asked: false,
            buttons: Default::default(),
            placed: Vec::new(),
            version_h: 0,
            version_press: Press::default(),
            version_taps: (0, Instant::now()),
            offer: None,
            go_back_sheet: None,
            next: None,
            unanswered: None,
            updating: false,
            relabel_at: Cell::new(None),
        }
    }

    /// The page was opened (not just searched): look for update files.
    pub(super) fn opened(self) -> Self {
        self.updates.scan_files(&self.env.waker);
        self
    }

    /// "Checked 2 hours ago" moves on with the clock.
    fn schedule_relabel(&self) {
        let state = &self.status.state;
        let last = state.checked.or(state.attempted);
        self.relabel_at.set(last.map(|at| relabel_due(at, update::unix_now())));
    }

    fn refresh(&mut self) {
        self.status = self.updates.status();
    }

    /// The last check's trouble, in words; None when it went well.
    fn trouble(&self, l10n: L10n) -> Option<String> {
        let failed = self.status.problem.is_some() || self.status.state.error.is_some();
        if self.status.checking || !failed {
            return None;
        }
        // An update found before says so itself: only the trouble is wanted.
        let mut status = self.status.clone();
        (status.file, status.state.available) = (None, None);
        let now = LocalDateTime::at(update::unix_now());
        let when = |at| format::since_unix(at, now, l10n).unwrap_or_default();
        Some(format::update_status_note(&status, when, l10n))
    }

    /// The line under the head's title.
    fn line(&self, l10n: L10n) -> String {
        let Some((offer, source)) = self.status.update() else {
            return match self.trouble(l10n) {
                Some(trouble) => trouble,
                None if self.status.state.checked.is_some() => l10n.t("updates-up-to-date").into_owned(),
                None if self.status.checking => l10n.t("update-status-checking").into_owned(),
                None => l10n.t("update-status-never-checked").into_owned(),
            };
        };
        let first = if source == OfferSource::File {
            let blocked = self.status.file.as_deref().is_some_and(|f| f.blocked());
            let id = if blocked { "updates-file-waiting" } else { "updates-file-ready" };
            l10n.fmt(id, &[("device", crate::platform::device_name().into())])
        } else {
            let date = release_day(&offer.released, l10n);
            let size = format::file_size(offer.download, l10n);
            l10n.fmt("updates-size-and-date", &[("size", size.into()), ("date", date.into())])
        };
        let skipped = self.status.state.is_skipped(&offer.version).then(|| l10n.t("updates-you-skipped").into_owned());
        let have = if self.status.dev_build { "updates-you-have-dev" } else { "updates-you-have" };
        let have = l10n.fmt(have, &[("version", self.status.current.to_string().into())]);
        [Some(first), skipped, Some(have)].into_iter().flatten().collect::<Vec<_>>().join(" ")
    }

    /// What the top of the page shows, `w` wide, from its top left.
    fn head(&self, w: i32, text: &mut TextRenderer, t: &Theme) -> Head {
        let l10n = self.env.store.l10n();
        let offer = self.status.update().map(|(offer, _)| offer);
        let title = match offer {
            Some(offer) => l10n.fmt("updates-ready", &[("version", offer.version.to_string().into())]),
            // The installed release, which a data-only release moves past the
            // app's own version.
            None => format!("Verso {}", self.status.current),
        };
        let mut lines = Vec::new();
        let mut y = t.mm(HEAD_TOP_MM);
        let mut add = |words: Vec<WrappedLine>, style: LineStyle, gray: u8, x: i32, y: &mut i32| {
            for line in words {
                lines.push(HeadLine { rect: Rect::new(x, *y, w - x, style.line), line, style, gray });
                *y += style.line;
            }
        };
        add(text.wrap(&title, t.text.bar_title.style, w, 2).lines, t.text.bar_title, INK, 0, &mut y);
        y += t.mm(LINE_TOP_MM);
        let author = t.text.author;
        add(text.wrap(&self.line(l10n), author.style, w, usize::MAX).lines, author, INK_SOFT, 0, &mut y);
        let version_h = y;
        let news = offer.map(|offer| release_notes::points(&offer.notes)).unwrap_or_default();
        if !news.is_empty() {
            y += t.mm(NEWS_TOP_MM);
            let style = LineStyle { style: t.text.bar_title.style.weight(Weight::Regular), line: t.mm(NEWS_LINE_MM) };
            let indent = text.width(BULLET, style.style).ceil() as i32;
            let mut left = MAX_NEWS;
            for point in &news {
                let words = text.wrap(point, style.style, w - indent, left).lines;
                if left == 0 || words.is_empty() {
                    break;
                }
                left -= words.len();
                let mut bullet_y = y;
                let rtl = words[0].rtl;
                add(vec![WrappedLine { text: BULLET.into(), rtl }], style, INK, 0, &mut bullet_y);
                add(words, style, INK, if rtl { 0 } else { indent }, &mut y);
            }
        }
        let mut buttons = Vec::new();
        if offer.is_some() {
            y += t.mm(if news.is_empty() { NEWS_TOP_MM } else { NEWS_BELOW_MM });
            let (mut x, h, gap) = (0, t.mm(BUTTON_MM), t.mm(BUTTON_GAP_MM));
            for button in HeadButton::ALL {
                let label = l10n.t(button.label()).into_owned();
                let words = text.width(&label, t.text.tile_wide.style).ceil() as i32 + 2 * t.mm(BUTTON_PAD_MM);
                let least = if button == HeadButton::Update { t.mm(UPDATE_LEAST_MM) } else { 0 };
                let button_w = words.max(least).min(w);
                if x > 0 && x + button_w > w {
                    (x, y) = (0, y + h + gap);
                }
                buttons.push((label, Rect::new(x, y, button_w, h)));
                x += button_w + gap;
            }
            y += h;
        }
        Head { lines, buttons, version_h, h: y + t.mm(HEAD_BELOW_MM) }
    }

    /// It can't be skipped twice.
    fn takes(&self, button: HeadButton) -> bool {
        let skipped = self.status.update().is_some_and(|(offer, _)| self.status.state.is_skipped(&offer.version));
        button != HeadButton::Skip || !skipped
    }

    fn on_button(&mut self, button: HeadButton, cx: &mut EventCx) {
        let Some(offer) = self.status.update().map(|(offer, _)| offer.clone()) else { return };
        match button {
            HeadButton::Update => self.ask_update(cx.l10n),
            HeadButton::Changes => self.next = Some(NotesPage::new(Subject::AllChanges, &self.env, cx.theme)),
            HeadButton::Skip => {
                self.updates.skip(&offer.version);
                self.refresh();
            }
        }
    }

    /// Five taps on the version, each within 1.5 s of the last. Leaving
    /// developer mode turns off what its screen turned on: no switch is
    /// left for it.
    fn tap_version(&mut self, cx: &mut EventCx) {
        let (count, last) = self.version_taps;
        let count = if cx.now.duration_since(last) < Duration::from_millis(1500) { count + 1 } else { 1 };
        self.version_taps = (count, cx.now);
        if count < 5 {
            return;
        }
        self.version_taps.0 = 0;
        let store = &self.env.store;
        let developer = !store.settings().developer;
        if !save(store, cx, "settings-what-settings", |s| s.developer = developer) {
            return;
        }
        let text = cx.l10n.t(if developer { "updates-dev-on" } else { "updates-dev-off" });
        if !developer
            && awake::kept_awake().unwrap_or(false)
            && let Err(e) = awake::keep_awake(false)
        {
            log::error!("turning off keep-awake: {e:#}");
            let msg = cx.l10n.fmt("updates-dev-off-restart", &[("device", crate::platform::device_name().into())]);
            cx.toast_error(msg);
            return;
        }
        cx.toast(text, None);
    }

    fn ask_update(&mut self, l10n: L10n) {
        if let Some((offer, source)) = self.status.update() {
            let file = self.status.file.clone().filter(|_| source == OfferSource::File);
            self.offer = Some(OfferQuestion::new(offer.clone(), file, l10n));
        }
    }

    #[cfg(test)]
    pub(super) fn set_status(&mut self, status: update::Status, go_back: Option<(Version, Version)>) {
        (self.status, self.go_back) = (status, go_back);
    }
}

const BULLET: &str = "•  ";

/// `2026-12-20` → `20 December`, with the year when it isn't this one;
/// anything else as it is.
fn release_day(date: &str, l10n: L10n) -> String {
    let parts: Vec<Option<i32>> = date.splitn(3, '-').map(|p| p.parse().ok()).collect();
    let this_year = LocalDateTime::at(update::unix_now()).map(|now| now.year);
    match parts[..] {
        [Some(year), Some(month @ 1..=12), Some(day @ 1..=31)] if Some(year) == this_year => {
            let month = format::date_month(month as u8, l10n);
            l10n.fmt("clock-date-short", &[("day", day.into()), ("month", (&*month).into())])
        }
        _ => release_date(date, l10n),
    }
}

/// The gray buttons under what is new.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeadButton {
    Update,
    Changes,
    Skip,
}

impl HeadButton {
    const ALL: [Self; 3] = [Self::Update, Self::Changes, Self::Skip];

    fn label(self) -> &'static str {
        match self {
            Self::Update => "updates-button",
            Self::Changes => "updates-all-changes",
            Self::Skip => "updates-skip",
        }
    }
}

struct HeadLine {
    line: WrappedLine,
    style: LineStyle,
    gray: u8,
    rect: Rect,
}

struct Head {
    lines: Vec<HeadLine>,
    /// Those of `HeadButton::ALL`, while there is an update.
    buttons: Vec<(String, Rect)>,
    /// The title and the line under it: they take the taps on the version.
    version_h: i32,
    h: i32,
}

impl Page for UpdatesPage {
    fn id(&self) -> PageId {
        PageId::Updates
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take().map(|page| Next::Page(Box::new(page)))
    }

    /// Nothing chosen counts as Later. After a screen turn on a page opened from
    /// here, leaving that page doesn't: this one isn't made again under it, and
    /// Home goes on telling.
    fn on_leave(&mut self) {
        if let Some(version) = self.unanswered.take()
            && self.updates.status().notice().is_some_and(|(offer, _)| offer.version == version)
        {
            self.updates.postpone(&version);
        }
    }

    fn sections(&self) -> Vec<Section> {
        self.schedule_relabel();
        let l10n = self.env.store.l10n();
        let available = self.status.update().is_some();
        let head = Row::custom("head", l10n.t("updates-version")).keywords(l10n.keywords("updates-kw-version"));
        let head = if available { head.search(l10n.t("updates-install-search")) } else { head };
        let mut sections = vec![Section::new(vec![head])];
        // One line for each update file that can't be used, and why.
        let refused: Vec<String> = self
            .status
            .file
            .iter()
            .flat_map(|f| &f.found.refused)
            .take(MAX_REFUSED)
            .map(|r| {
                let name = r.file.path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                let key = match r.reason {
                    Reason::OlderVersion => "updates-refused-older",
                    Reason::NotReleaseZip => "updates-refused-not-release",
                    Reason::NeedsNewer => "updates-refused-needs-newer",
                    Reason::NotSigned => "updates-refused-not-ours",
                    Reason::Damaged => "updates-refused-damaged",
                };
                l10n.fmt(key, &[("name", name.into())])
            })
            .collect();
        if !refused.is_empty() {
            sections.push(Section::new(vec![Row::text("refused_files", refused.join("\n"))]));
        }
        let on = self.env.store.settings().check_updates;
        let auto = match (on, self.status.dev) {
            (false, _) => "updates-auto-off",
            (true, true) => "updates-auto-dev",
            (true, false) => "updates-auto-when",
        };
        let mut check = Row::link("check", l10n.t("updates-check-now"))
            .search(l10n.t("updates-check"))
            .keywords(l10n.keywords("updates-kw-check"))
            .end(End::Nothing)
            .enabled(!self.status.checking);
        if self.status.checking {
            check = check.value(l10n.t("update-status-checking"));
        } else if let Some(at) = self.status.state.checked {
            check = check.value(l10n.fmt("updates-checked", &[("when", ago(at, update::unix_now(), l10n).into())]));
        }
        // The head says it where there is no update.
        if let Some(trouble) = self.trouble(l10n).filter(|_| available) {
            check = check.note(trouble);
        }
        let news = (!available && self.has_notes).then(|| {
            Row::link("whats_new", l10n.t("updates-whats-new")).keywords(l10n.keywords("updates-kw-whats-new"))
        });
        let auto = Row::switch("auto_check", l10n.t("updates-auto-check"), on)
            .search(l10n.t("updates-auto-check-search"))
            .note(l10n.t(auto));
        sections.push(Section::new(news.into_iter().chain([auto, check]).collect()));
        let mut links = Vec::new();
        if let Some((_, previous)) = &self.go_back {
            let lbl = l10n.fmt("updates-go-back", &[("version", previous.to_string().into())]);
            links.push(Row::link("go_back", lbl).keywords(l10n.keywords("updates-kw-go-back")));
        }
        links.push(PageId::Downloads.link("downloads", &self.env.store));
        sections.push(Section::new(links));
        sections
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("check", RowEvent::Tap) => {
                self.asked = true;
                self.updates.check_now(&self.env.waker);
                self.refresh();
            }
            ("whats_new", RowEvent::Tap) => {
                let this = Subject::WhatsNew(vec![update::app_version()]);
                self.next = Some(NotesPage::new(this, &self.env, cx.theme));
            }
            ("auto_check", RowEvent::Switch(on)) => {
                save(&self.env.store, cx, "settings-what-update-checks", |s| s.check_updates = on);
            }
            ("go_back", RowEvent::Tap) => {
                if let Some((current, previous)) = &self.go_back {
                    self.go_back_sheet = Some(GoBackSheet::new(current, previous, cx.l10n));
                }
            }
            _ => {}
        }
        Action::None
    }

    fn custom_height(&self, _id: RowId, w: i32, t: &Theme, text: &mut TextRenderer) -> i32 {
        self.head(w, text, t).h
    }

    fn draw_custom(&mut self, _id: RowId, rect: Rect, cx: &mut DrawCx) {
        let head = self.head(rect.w, cx.text, cx.theme);
        for HeadLine { line, style, gray, rect: at } in &head.lines {
            cx.label(&line.text, *style, *gray, at.moved(rect.x, rect.y), line.align());
        }
        self.version_h = head.version_h;
        self.unanswered = self.status.notice().filter(|_| !self.updating).map(|(offer, _)| offer.version.clone());
        self.placed.clear();
        let (version, radius) = (Rect { h: head.version_h, ..rect }, cx.theme.sizes.radius_tile);
        cx.tap(version, Look::Inverted, version.inset_xy(-cx.theme.mm(1.2), 0), radius);
        for ((label, at), button) in head.buttons.iter().zip(&HeadButton::ALL) {
            let at = at.moved(rect.x, rect.y);
            draw_gray_button(cx, label, at, self.takes(*button));
            if self.takes(*button) {
                cx.tap(at, Look::Inverted, at, radius);
            }
            self.placed.push((*button, at));
        }
    }

    fn custom_pressed(&self) -> u32 {
        self.buttons.iter().enumerate().map(|(i, press)| u32::from(press.is_down()) << i).sum()
    }

    fn custom_gesture(&mut self, _id: RowId, rect: Rect, g: &Gesture, cx: &mut EventCx) -> Action {
        let version = Rect { h: self.version_h, ..rect };
        if self.version_press.on_gesture(g, version) == Some(PressEvent::Tap) {
            self.tap_version(cx);
        }
        let mut tapped = None;
        for (i, &(button, at)) in self.placed.iter().enumerate() {
            let hit = self.buttons[i].on_gesture(g, at);
            if matches!(hit, Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                tapped = Some(button);
            }
        }
        if let Some(button) = tapped.filter(|&button| self.takes(button)) {
            self.on_button(button, cx);
            cx.redraw();
        }
        Action::None
    }

    fn has_overlay(&self) -> bool {
        self.offer.is_some() || self.go_back_sheet.is_some()
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        if let Some(offer) = &mut self.offer {
            offer.draw(cx);
        }
        if let Some(sheet) = &mut self.go_back_sheet {
            sheet.draw(cx);
        }
    }

    fn overlay_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        if let Some(sheet) = &mut self.go_back_sheet {
            if sheet.on_gesture(g, cx.l10n) == Some(false) {
                self.go_back_sheet = None;
            }
            return Action::None;
        }
        if let Some(offer) = &mut self.offer
            && let Some(update) = offer.on_gesture(g)
        {
            let offer = self.offer.take().expect("open");
            if !update {
                self.updates.postpone(offer.version());
                self.refresh();
                return Action::None;
            }
            self.updating = true;
            self.unanswered = None;
            let (updates, waker) = (self.updates.clone(), self.env.waker.clone());
            return Action::Push(Box::new(UpdateScreen::new(updates, waker, offer.job(), cx)));
        }
        Action::None
    }

    /// The update check finished.
    fn on_background(&mut self, cx: &mut EventCx) {
        if self.updates.revision() != self.status.revision {
            self.refresh();
            cx.redraw();
        }
    }

    /// Back from updating or Downloads.
    fn on_return(&mut self, _cx: &mut EventCx) {
        self.refresh();
    }

    fn deadline(&self) -> Option<Instant> {
        self.relabel_at.get()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        self.schedule_relabel();
        cx.redraw();
        Action::None
    }

    fn has_pending_work(&self) -> bool {
        self.go_back_sheet.as_ref().is_some_and(|s| s.exit().is_some())
    }

    /// "Going back…" is on screen: the launcher does the rest.
    fn run_pending_work(&mut self, _cx: &mut EventCx) -> Action {
        self.go_back_sheet.as_ref().and_then(GoBackSheet::exit).unwrap_or(Action::None)
    }

    fn exit_refused(&mut self) {
        self.go_back_sheet = None;
    }

    /// Scripted screenshots wait for a running check.
    fn tap_pending(&self) -> bool {
        self.asked && self.status.checking
    }

    fn busy(&self) -> bool {
        self.status.checking
    }
}

#[cfg(test)]
mod tests {
    use super::super::advanced::AdvancedPage;
    use super::super::testing::Held;
    use super::super::testing::{draw, env, tap};
    use super::super::tests::offer;
    use super::*;
    use crate::screens::Screen;
    use verso_update::check::Offer;

    fn head_text(page: &UpdatesPage, t: &Theme) -> Vec<String> {
        let head = page.head(t.mm(96.5), &mut TextRenderer::new(), t);
        head.lines.iter().map(|line| line.line.text.clone()).collect()
    }

    /// An update heads the page: what is new, *Update* asks, *All changes* has
    /// all of it, and *Skip this one* only once. Without one the page says it
    /// is up to date, and What's new opens its page and Go back asks, which holds
    /// a turn of the screen.
    #[test]
    fn the_head_offers_the_update() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
        let mut page = Held::new(&t, screen, env(&store), UpdatesPage::new(env(&store)));
        let mut status = store.updates().status();
        let year = LocalDateTime::at(update::unix_now()).unwrap().year;
        let ready = Offer {
            released: format!("{year}-12-20"),
            notes: format!("## New\n- One\n- Two\n- {}\n- Last", "long ".repeat(200)),
            ..offer()
        };
        (status.state.available, status.state.checked) = (Some(ready.clone()), Some(update::unix_now()));
        let go_back = Some(("0.2.0".parse().unwrap(), "0.1.0".parse().unwrap()));
        page.page_mut().set_status(status.clone(), go_back.clone());
        draw(&mut *page, &t, screen);
        // The page reads the store's status again, which isn't this one.
        let go_back_to_it = |page: &mut Held<UpdatesPage>, status: &update::Status| {
            let back = page.nav_button(PageId::TABS.len());
            tap(&mut **page, &t, screen, back);
            page.page_mut().set_status(status.clone(), go_back.clone());
            draw(&mut **page, &t, screen);
        };
        let head = head_text(page.page(), &t);
        assert_eq!(head[0], format!("Verso {} is ready", ready.version));
        let size = format::file_size(ready.download, L10n::english());
        assert_eq!(head[1], format!("{size}, from 20 December. You have {}.", status.current));
        assert_eq!(head[2..6], [BULLET.trim(), "One", BULLET.trim(), "Two"].map(|s| if s == "•" { BULLET } else { s }));
        assert_eq!(head.len() - 2 - 3, MAX_NEWS, "six lines and their bullets");
        assert!(head.last().unwrap().ends_with('…'));
        assert!(!page.row_ids().contains(&"whats_new"));

        let button = |page: &Held<UpdatesPage>, i: usize| page.page().placed[i].1;
        let update = button(&page, 0);
        tap(&mut *page, &t, screen, update);
        assert!(page.page().offer.is_some() && !page.can_auto_turn());
        draw(&mut *page, &t, screen);
        tap(&mut *page, &t, screen, Rect::new(0, 0, 20, 20));
        assert!(page.page().offer.is_none() && !page.page().updating);
        page.page_mut().set_status(status.clone(), go_back.clone());
        draw(&mut *page, &t, screen);
        let changes = button(&page, 1);
        tap(&mut *page, &t, screen, changes);
        assert_eq!(page.name(), "All changes");
        go_back_to_it(&mut page, &status);
        let skip = button(&page, 2);
        tap(&mut *page, &t, screen, skip);
        assert!(store.updates().status().state.is_skipped(&ready.version));
        status.state.skip(&ready.version);
        page.page_mut().set_status(status.clone(), go_back.clone());
        assert!(head_text(page.page(), &t)[1].contains("You skipped it."));
        assert!(!page.page().takes(HeadButton::Skip) && page.page().takes(HeadButton::Update));

        status.state.available = None;
        page.page_mut().status = status.clone();
        draw(&mut *page, &t, screen);
        assert_eq!(head_text(page.page(), &t)[1..], ["Up to date"]);
        assert!(page.page().placed.is_empty());
        let whats_new = page.control("whats_new");
        tap(&mut *page, &t, screen, whats_new);
        assert_eq!(page.name(), "What's new");
        go_back_to_it(&mut page, &status);
        let back = page.control("go_back");
        tap(&mut *page, &t, screen, back);
        assert!(page.page().go_back_sheet.is_some());
        page.exit_refused();
        assert!(page.page().go_back_sheet.is_none() && page.can_auto_turn());
    }

    /// Leaving the page with nothing chosen means Later, whichever way, and
    /// quitting there doesn't.
    #[test]
    fn leaving_without_a_choice_means_later() {
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
        type Way = fn(&mut Held<UpdatesPage>, &Theme, Rect);
        fn touch(page: &mut Held<UpdatesPage>, t: &Theme, screen: Rect, at: Rect) {
            tap(&mut **page, t, screen, at);
            draw(&mut **page, t, screen);
        }
        let ways: [(&str, bool, Way); 7] = [
            ("back", true, |page, t, screen| touch(page, t, screen, page.nav_button(PageId::TABS.len()))),
            ("another tab", true, |page, t, screen| touch(page, t, screen, page.nav_button(0))),
            ("a tab, from a page opened here", true, |page, t, screen| {
                touch(page, t, screen, page.page().placed[1].1);
                assert_eq!(page.name(), "All changes");
                touch(page, t, screen, page.nav_button(0));
            }),
            ("beside the question", true, |page, t, screen| {
                touch(page, t, screen, page.page().placed[0].1);
                assert!(page.page().offer.is_some());
                touch(page, t, screen, Rect::new(0, 0, 20, 20));
                assert!(page.page().offer.is_none());
            }),
            ("closed by the app", true, |page, _, _| page.on_leave()),
            ("quit", false, |page, _, _| page.on_quit().unwrap()),
            ("turned", false, |_, _, _| {}),
        ];
        for (name, later, way) in ways {
            let dir = tempfile::tempdir().unwrap();
            let store = Store::at(dir.path().join("data"));
            let state = verso_update::check::State {
                releases_of: Some(update::RELEASES_OF.into()),
                available: Some(offer()),
                ..Default::default()
            };
            let path = dir.path().join("data/device").join(verso_update::check::STATE_PATH);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, serde_json::to_string(&state).unwrap()).unwrap();
            let mut page = Held::new(&t, screen, env(&store), UpdatesPage::new(env(&store)));
            draw(&mut *page, &t, screen);
            assert!(store.updates().status().notice().is_some(), "{name}");
            way(&mut page, &t, screen);
            drop(page);
            assert_eq!(store.updates().status().notice().is_none(), later, "{name}");
        }
    }

    /// What went wrong takes the line of an up to date Verso, or stands under
    /// *Check now* when an update is ready all the same.
    #[test]
    fn a_failed_check_says_why() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let t = Theme::for_dpi(300);
        let mut page = UpdatesPage::new(env(&store));
        let mut status = store.updates().status();
        assert_eq!(head_text(&page, &t)[1], "Not checked yet.");
        let why = "Wi-Fi is off. Turn it on to check.";
        status.problem = Some(update::CheckError::WifiOff);
        page.set_status(status.clone(), None);
        assert_eq!(head_text(&page, &t)[1], why);
        let under = |page: &UpdatesPage| {
            let sections = page.sections();
            sections.iter().flat_map(|s| &s.rows).find(|r| r.id == "check").unwrap().note.clone()
        };
        assert_eq!(under(&page), None);
        status.state.available = Some(offer());
        // `scripts/deploy.sh` put this one on: it may have the release's number.
        (status.dev_build, status.current) = (true, offer().version);
        let have = format!("You have a development build of {}.", status.current);
        page.set_status(status, None);
        assert_eq!(under(&page).as_deref(), Some(why));
        assert!(head_text(&page, &t)[1].ends_with(&have));
    }

    /// An update from a file says so, and each refused file gets one line
    /// naming it and why (at most `MAX_REFUSED`). *Update* carries the file
    /// that showed, whatever a later scan finds.
    #[test]
    fn files_show_on_top_and_refused_ones_in_lines() {
        use crate::screens::update::sample_file;
        use verso_update::files::Reason::*;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
        let mut page = UpdatesPage::new(env(&store));
        let mut status = store.updates().status();
        let refused = [("a.zip", OlderVersion), ("b.zip", NotReleaseZip), ("c.zip", NeedsNewer), ("d.zip", NotSigned)];
        status.file = Some(sample_file(&[], &[], &refused));
        page.set_status(status.clone(), None);
        let device = crate::platform::device_name();
        assert!(
            head_text(&page, &t)[1].starts_with(&format!("Ready to install from a file on your {device}. You have"))
        );
        let notes = |page: &UpdatesPage| {
            let sections = page.sections();
            sections.iter().flat_map(|s| &s.rows).find(|r| r.id == "refused_files").unwrap().note.clone().unwrap()
        };
        assert_eq!(
            notes(&page),
            "a.zip is for an older Verso.\nb.zip isn’t a Verso release zip from 0.6.0 or later.\nc.zip needs a newer Verso."
        );
        let more = [("d.zip", NotSigned), ("e.zip", Damaged)];
        page.status.file = Some(sample_file(&[], &[], &more));
        assert_eq!(notes(&page), "d.zip isn’t one of this Verso’s own releases, so it was ignored.\ne.zip is damaged.");
        // A part file still to copy: the update isn't ready.
        status.file = Some(sample_file(&[], &[("fonts", "fonts.tar.gz")], &[]));
        page.set_status(status.clone(), None);
        assert!(head_text(&page, &t)[1].starts_with(&format!("On your {device}, waiting for more files.")));

        let mut page = Held::new(&t, screen, env(&store), page);
        let shown = sample_file(&[], &[], &[]);
        status.file = Some(shown.clone());
        page.page_mut().set_status(status.clone(), None);
        draw(&mut *page, &t, screen);
        let update = page.page().placed[0].1;
        tap(&mut *page, &t, screen, update);
        status.file = None;
        page.page_mut().set_status(status, None);
        let job = page.page().offer.as_ref().map(|o| o.job());
        assert!(matches!(job, Some(update::Job::UpdateFromFiles(a)) if Arc::ptr_eq(&a, &shown)));
    }

    /// The head's words and buttons fit on every screen in every language.
    #[test]
    fn the_head_fits() {
        let dir = tempfile::tempdir().unwrap();
        let mut text = TextRenderer::new();
        for (w, h, dpi) in crate::ui::fit::SCREENS {
            let t = Theme::for_dpi(dpi);
            for &l10n in crate::i18n::locales() {
                let store = Store::at(dir.path().join("data")).with_l10n(l10n);
                let mut page = UpdatesPage::new(env(&store));
                let mut status = store.updates().status();
                status.state.available = Some(offer());
                page.set_status(status, None);
                let width = w.min(h) - 2 * t.sizes.margin_page;
                let head = page.head(width, &mut text, &t);
                for (label, rect) in &head.buttons {
                    let needs = text.width(label, t.text.tile_wide.style).ceil() as i32;
                    assert!(
                        needs + t.mm(2.0) <= rect.w && rect.right() <= width,
                        "[{}] {label} at {w}x{h}",
                        l10n.code()
                    );
                }
                assert!(head.lines.iter().all(|line| !line.line.text.ends_with('…')), "[{}] {w}x{h}", l10n.code());
            }
        }
    }

    /// Five taps on the version turn developer mode off, and the Developer
    /// screen's keep-awake with it; Advanced links to that screen only in
    /// developer mode.
    #[test]
    fn five_taps_on_the_version_switch_developer_mode() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        store.update_settings(|s| s.developer = true).unwrap();
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1264, 1680));
        let mut advanced = Held::new(&t, screen, env(&store), AdvancedPage::new(env(&store), false));
        draw(&mut *advanced, &t, screen);
        let link = advanced.control("developer");
        let (Action::Push(mut developer), _) = tap(&mut *advanced, &t, screen, link) else { panic!("no Developer") };
        // Its switch, below the top bar: keep awake.
        draw(developer.as_mut(), &t, screen);
        let x = screen.w - t.margin - t.mm(5.0);
        let y = t.top_bar + t.margin + t.mm(6.0);
        assert!(matches!(tap(developer.as_mut(), &t, screen, Rect::new(x, y, 1, 1)).0, Action::None));
        assert!(awake::kept_awake().unwrap());
        let mut updates = Held::new(&t, screen, env(&store), UpdatesPage::new(env(&store)));
        draw(&mut *updates, &t, screen);
        let version = Rect { h: t.mm(4.0), ..updates.control("head") };
        for _ in 0..5 {
            tap(&mut *updates, &t, screen, version);
        }
        assert!(!store.settings().developer && !awake::kept_awake().unwrap());
        assert!(!advanced.row_ids().contains(&"developer"));
    }
}
