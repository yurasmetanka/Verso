//! What Verso tells by itself: one row on Home, in place of its last book.
//!
//! Several can wait at once. They come one at a time, in the order of `Kind`;
//! OK in its panel, or opening its page, ends one and brings the next. What is
//! remembered about each is kept where it always was (`end_news`), so `News`
//! is only read again with Home. While first-time setup is due, what's new and
//! the untested model are left out: setup counts the one as seen and says the
//! other itself.
use std::path::Path;

use verso_update::Version;
use verso_update::launcher::{Reason, Rollback};

use super::*;
use crate::platform::DeviceModel;
use crate::report::{self, CrashNotice};
use crate::screens::question::{Reply, Title, WIDTHS_MM};
use crate::screens::settings::{PageId, SettingsScreen};
use crate::screens::{format, setup, untested};
use crate::update::rollback_details;
use crate::update::whats_new::WhatsNew;

/// One piece of news, in the order they are told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Verso crashed the last time.
    Crash,
    /// The launcher went back to an older version, or undid a download.
    Back,
    /// The first start of a new version.
    WhatsNew,
    /// A model Verso hasn't been tested on.
    Untested,
    /// A version that can be installed.
    Update,
}

/// The news that waits.
#[derive(Clone, Debug, Default)]
pub(super) struct News {
    pub crash: Option<CrashNotice>,
    pub back: Option<Rollback>,
    pub whats_new: Option<WhatsNew>,
    pub untested: Option<Arc<DeviceModel>>,
    /// The version, and whether it comes from a file.
    pub update: Option<(Version, bool)>,
}

/// A row's texts: the first of `titles` that fits shows.
pub(super) struct NewsRow {
    pub icon: Icon,
    pub titles: Vec<String>,
    pub line: String,
}

impl News {
    /// Read with Home's first frame: a few small files.
    pub fn read(store: &Store, status: &crate::update::Status) -> Self {
        let (settings, updates) = (store.settings(), store.updates());
        let setup = setup::due(&settings);
        let untested = store.untested_model().filter(|model| !setup && untested::due(&settings, model));
        Self {
            crash: report::newest_unseen_crash(&store.root()),
            back: updates.rollback(),
            whats_new: if setup { None } else { updates.whats_new() },
            untested: untested.cloned(),
            update: Self::update_of(status),
        }
    }

    pub fn update_of(status: &crate::update::Status) -> Option<(Version, bool)> {
        status.notice_with_file().map(|(offer, file)| (offer.version.clone(), file.is_some()))
    }

    /// The one Home tells now.
    pub fn first(&self) -> Option<Kind> {
        let waits = [
            (Kind::Crash, self.crash.is_some()),
            (Kind::Back, self.back.is_some()),
            (Kind::WhatsNew, self.whats_new.is_some()),
            (Kind::Untested, self.untested.is_some()),
            (Kind::Update, self.update.is_some()),
        ];
        waits.into_iter().find_map(|(kind, waits)| waits.then_some(kind))
    }

    pub fn row(&self, l10n: L10n) -> Option<NewsRow> {
        let text = |key: &str| l10n.t(key).into_owned();
        let version = |key: &str, version: String| l10n.fmt(key, &[("version", version.into())]);
        let (icon, titles, line) = match self.first()? {
            Kind::Crash => (Icon::Report, vec![text("news-crash")], text("news-crash-line")),
            Kind::Back => {
                let back = self.back.as_ref()?;
                (Icon::ArrowLeft, vec![back_title(back, l10n)], back_line(back, l10n))
            }
            Kind::WhatsNew => {
                let this = self.whats_new.as_ref()?.version.to_string();
                let titles = vec![version("news-updated", this.clone()), format!("Verso {this}")];
                (Icon::Info, titles, text("news-updated-line"))
            }
            Kind::Untested => (Icon::Info, vec![untested::title(l10n)], text("news-untested-line")),
            Kind::Update => {
                let (this, from_file) = self.update.as_ref()?;
                let titles = vec![version("news-update", this.to_string()), format!("Verso {this}")];
                let line = if *from_file { "news-update-from-file" } else { "news-update-line" };
                (Icon::Sync, titles, text(line))
            }
        };
        Some(NewsRow { icon, titles, line })
    }

    /// What a tap on the row opens over Home; None for the news that has a
    /// page. OK is always the last answer.
    pub fn panel(&self, l10n: L10n) -> Option<Question<Kind>> {
        let kind = self.first()?;
        let ok = (Icon::Check, l10n.t("common-ok").into_owned());
        let (title, text, first) = match kind {
            Kind::Crash => {
                let place = report::shown_path(&self.crash.as_ref()?.filename);
                let place = Path::new(&place).parent().unwrap_or(Path::new("")).display().to_string();
                // Kept on one line.
                let place = place.replace('/', "/\u{2060}");
                let args = [("device", crate::platform::device_name().into()), ("place", place.into())];
                let send = (Icon::Wifi, l10n.t("tile-transfer").into_owned());
                (l10n.t("news-crash").into_owned(), l10n.fmt("news-crash-text", &args), Some(send))
            }
            Kind::Back => {
                let back = self.back.as_ref()?;
                let details = (Icon::Info, l10n.t("common-details").into_owned());
                (back_title(back, l10n), back_text(back, l10n), has_log(back).then_some(details))
            }
            Kind::Untested => (untested::title(l10n), untested::message(self.untested.as_ref()?, l10n), None),
            Kind::WhatsNew | Kind::Update => return None,
        };
        let answers = first.into_iter().chain([ok]).collect();
        Some(Question::new(kind, Title::plain(title), text, answers).sized(&WIDTHS_MM[1..], 0.0))
    }
}

/// Its log has lines worth a page: nothing went wrong where it was asked for.
fn has_log(back: &Rollback) -> bool {
    back.reason != Reason::Requested && !rollback_details(&back.log, usize::MAX).is_empty()
}

fn back_title(back: &Rollback, l10n: L10n) -> String {
    if back.module_change() {
        return l10n.t("rollback-download-undone").into_owned();
    }
    match &back.to {
        Some(to) => l10n.fmt("rollback-title-version", &[("version", to.to_string().into())]),
        None => l10n.t("rollback-title-previous").into_owned(),
    }
}

/// The version the launcher went back from, to open a sentence.
fn back_from(back: &Rollback, l10n: L10n) -> String {
    back.from.as_ref().map_or_else(|| l10n.t("news-back-new-version").into_owned(), |v| format!("Verso {v}"))
}

fn back_line(back: &Rollback, l10n: L10n) -> String {
    match (&back.reason, back.module_change()) {
        (Reason::Requested, _) => l10n.t("news-back-asked").into_owned(),
        (_, true) => l10n.t("news-back-download").into_owned(),
        (_, false) => l10n.fmt("news-back-failed", &[("from", back_from(back, l10n).into())]),
    }
}

fn back_text(back: &Rollback, l10n: L10n) -> String {
    let requested = back.reason == Reason::Requested;
    if back.module_change() {
        // Installing or removing a download kept the version: only that was undone.
        let key = if requested { "rollback-module-requested" } else { "rollback-module-failed" };
        let name = |v: &Version| format!("Verso {v}");
        let version = back.from.as_ref().map_or_else(|| l10n.t("rollback-new-version").into_owned(), name);
        let undone = l10n.fmt(key, &[("version", version.into())]);
        return [Some(undone), format::rollback_reason(&back.reason, l10n)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
    }
    if requested {
        let to = back.to.as_ref().map_or_else(|| l10n.t("rollback-previous-version").into_owned(), ToString::to_string);
        let went = l10n.fmt("rollback-summary-requested", &[("version", to.into())]);
        let skipped = |v: &Version| l10n.fmt("rollback-wont-offer-again", &[("version", v.to_string().into())]);
        return [Some(went), back.from.as_ref().map(skipped)].into_iter().flatten().collect::<Vec<_>>().join(" ");
    }
    let why = format::rollback_why(&back.reason, &back_from(back, l10n), l10n);
    // Only a version it knows is skipped.
    let skipped = back.from.as_ref().map(|_| l10n.t("news-back-not-again").into_owned());
    [Some(why), skipped].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

impl Books {
    /// The row was tapped: its page opens, which ends it for what's new and
    /// is where an update is answered; else its panel.
    pub(super) fn open_news(&mut self, cx: &mut EventCx) -> Action {
        match self.news.first() {
            Some(Kind::WhatsNew) => {
                let versions = self.news.whats_new.iter().flat_map(|n| &n.notes).map(|(v, _)| v.clone()).collect();
                self.end_news(Kind::WhatsNew, cx);
                self.flush_navigation();
                Action::OpenSettings(Some(SettingsScreen::WhatsNew(versions)))
            }
            Some(Kind::Update) => {
                self.flush_navigation();
                Action::OpenSettings(Some(PageId::Updates.into()))
            }
            Some(Kind::Crash | Kind::Back | Kind::Untested) | None => {
                self.overlay = self.news.panel(cx.l10n).map(Overlay::News);
                Action::None
            }
        }
    }

    /// An answer in the panel of `kind`, which has `answers` of them. The
    /// first of two opens more about it, with the panel left under that.
    pub(super) fn answer_news(&mut self, kind: Kind, reply: Reply, answers: usize, cx: &mut EventCx) -> Action {
        match reply {
            // The row stays.
            Reply::Outside => self.overlay = None,
            Reply::Answer(i) if i + 1 == answers => {
                self.overlay = None;
                self.end_news(kind, cx);
            }
            Reply::Answer(_) if kind == Kind::Crash => return self.open_transfer(),
            Reply::Answer(_) => return Action::OpenSettings(Some(SettingsScreen::RollbackLog)),
        }
        Action::None
    }

    /// It isn't told again, and the next one takes its place.
    fn end_news(&mut self, kind: Kind, cx: &mut EventCx) {
        match kind {
            Kind::Crash => {
                if let Some(crash) = self.news.crash.take()
                    && let Err(e) = report::dismiss_crash(&self.store.root(), &crash.filename)
                {
                    log::warn!("dismissing the crash notice: {e:#}");
                }
            }
            Kind::Back => {
                self.news.back = None;
                self.updates.dismiss_rollback();
            }
            Kind::WhatsNew => {
                self.news.whats_new = None;
                self.updates.saw_whats_new();
            }
            Kind::Untested => {
                if let Some(model) = self.news.untested.take()
                    && let Err(e) = untested::mark_seen(&self.store, &model.key)
                {
                    log::warn!("couldn't remember the untested-model notice: {e:#}");
                }
            }
            // The Updates page answers it (`apply_update_status`).
            Kind::Update => {}
        }
        if self.is_home() {
            self.refresh(cx.theme);
        }
        cx.redraw();
    }
}

/// One of each, and every reason to go back.
#[cfg(test)]
pub(super) fn samples() -> Vec<News> {
    let back = |from: Option<&str>, to, reason| Rollback {
        from: from.map(|v| v.parse().unwrap()),
        to: Some(to),
        reason,
        time: None,
        log: vec!["panicked at reader.rs:42".into()],
    };
    let (new, old): (Version, Version) = ("10.12.3".parse().unwrap(), "10.12.2".parse().unwrap());
    let reasons = [
        Reason::Exit(127),
        Reason::Exit(134),
        Reason::Signal(11),
        Reason::Hang,
        Reason::Interrupted,
        Reason::Install,
        Reason::Requested,
        Reason::Other("something new".into()),
    ];
    let mut news = vec![
        News { crash: Some(CrashNotice { filename: "crash-20261122-123000.txt".into() }), ..Default::default() },
        News {
            untested: Some(Arc::new(DeviceModel { name: "Kindle Basic 4 (2022)".into(), ..Default::default() })),
            ..Default::default()
        },
        News { whats_new: Some(WhatsNew { version: new.clone(), notes: Vec::new() }), ..Default::default() },
        News { update: Some((new.clone(), false)), ..Default::default() },
        News { update: Some((new.clone(), true)), ..Default::default() },
    ];
    for reason in reasons {
        for back in [
            back(Some("10.12.3"), old.clone(), reason.clone()),
            back(None, old.clone(), reason.clone()),
            back(Some("10.12.3"), new.clone(), reason.clone()),
        ] {
            news.push(News { back: Some(back), ..Default::default() });
        }
    }
    news
}

/// The panels, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let news = samples();
    let panels = news.iter().filter_map(|news| news.panel(l10n));
    panels.flat_map(|panel| panel.fit_parts("News", t, screen, side, text, l10n)).collect()
}
