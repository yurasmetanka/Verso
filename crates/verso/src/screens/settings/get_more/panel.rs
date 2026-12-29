//! A pack's panel: what is in it, its size here and to download, where it is
//! from and its licence, what went wrong the last time, and what can be done
//! with it now. A tap on that closes the panel: its row shows how it goes. An
//! installed pack leads to the list of dictionaries, or is removed.
use std::borrow::Cow;
use std::sync::Arc;

use verso_update::Pack;

use crate::dictionary::downloads::{Downloads, Status, Step};
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::platform::device_name;
use crate::screens::format::{install_error_plain, rough_size};
use crate::screens::settings::dictionaries::{Place, Places};
use crate::screens::settings::model::{Next, Page, Row, RowEvent, RowId, Section};
use crate::screens::settings::panel::PACK_MM;
use crate::screens::settings::{Env, PageId, SettingsScreen};
use crate::screens::{Action, EventCx};

use super::{RowState, Standing, is_large, packs, step_word};

pub(in crate::screens::settings) struct PackPanel {
    env: Env,
    id: String,
    downloads: Arc<Downloads>,
    status: Status,
    /// Where dictionaries are in the list; asked for once the pack is
    /// installed.
    places: Option<Places>,
    /// Dictionaries was tapped before the list was read.
    leads: bool,
    next: Option<Next>,
}

impl PackPanel {
    pub(in crate::screens::settings) fn new(env: Env, id: &str, opened: bool) -> Self {
        let downloads = env.store.dictionary_downloads();
        let status = downloads.status();
        let mut this = Self { env, id: id.to_owned(), downloads, status, places: None, leads: false, next: None };
        if opened {
            this.find_place();
        }
        this
    }

    fn pack(&self) -> Option<Pack> {
        packs(&self.status).into_iter().find(|pack| pack.id == self.id)
    }

    fn find_place(&mut self) {
        let installed = self.status.installed.pack(&self.id).is_some();
        match &self.places {
            Some(places) => places.refresh(),
            None if installed => self.places = Some(Places::new(self.env.clone())),
            None => {}
        }
    }

    /// Goes to its place in the list, once that is known.
    fn lead(&mut self) {
        let language = self.pack().map(|pack| pack.languages.from).unwrap_or_default();
        let (place, list) = match &self.places {
            Some(places) => places.of(&self.id, &language),
            None => (Place::Missing, PageId::Lookup.into()),
        };
        self.leads = place == Place::Unknown;
        if !self.leads {
            self.next = Some(Next::To(list, place.row()));
        }
    }

    /// "39 MB on the Kindle. It’s last in your list of dictionaries." The other
    /// is what it can still become, while the list isn't known.
    fn installed(&self, pack: &Pack, l10n: L10n) -> (String, Option<String>) {
        let unpacked = rough_size(pack.unpacked, l10n);
        let size = l10n.fmt("pack-panel-installed", &[("unpacked", unpacked.into()), ("device", device_name().into())]);
        let with = |place: String| format!("{size} {place}");
        let last = || l10n.t("pack-panel-last").into_owned();
        let place = match self.places.as_ref().map(|places| places.of(&self.id, &pack.languages.from).0) {
            None => return (size, None),
            Some(Place::Unknown) => {
                let longest = with(last());
                return (size, Some(longest));
            }
            Some(Place::Missing) => return (size, None),
            Some(Place::Off(_)) => l10n.t("pack-panel-off").into_owned(),
            Some(Place::On { at: 0, .. }) => l10n.t("pack-panel-first").into_owned(),
            Some(Place::On { at, count, .. }) if at + 1 == count => last(),
            Some(Place::On { at, count, .. }) => {
                l10n.fmt("pack-panel-place", &[("place", (at + 1).into()), ("count", count.into())])
            }
        };
        (with(place), None)
    }

    /// What it says above its tiles.
    fn about(&self, pack: &Pack, standing: &Standing, l10n: L10n) -> Row {
        if matches!(standing.state, RowState::Installed | RowState::Working(Step::Removing)) {
            let (text, longest) = self.installed(pack, l10n);
            return Row::text("about", text).variants(longest);
        }
        let sizes = [
            ("download", rough_size(pack.download, l10n).into()),
            ("unpacked", rough_size(pack.unpacked, l10n).into()),
            ("device", device_name().into()),
        ];
        let from = [
            ("attribution", pack.attribution.trim().trim_end_matches('.').into()),
            ("licence", pack.licence.trim_end_matches('.').into()),
        ];
        let small = format!("{} {}", l10n.fmt("pack-panel-sizes", &sizes), l10n.fmt("pack-panel-from", &from));
        Row::text("about", pack.description.trim()).small_print(small)
    }
}

impl Page for PackPanel {
    fn id(&self) -> PageId {
        PageId::GetMore
    }

    fn screen_name(&self) -> &'static str {
        "Dictionary to download"
    }

    fn relayout_screen(&self) -> SettingsScreen {
        SettingsScreen::DictionaryPack(self.id.clone())
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(PageId::GetMore.into())
    }

    fn panel_title(&self, _l10n: L10n) -> Option<Cow<'static, str>> {
        Some(self.pack().map(|pack| pack.name).unwrap_or_default().into())
    }

    fn panel_mm(&self) -> f32 {
        PACK_MM
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let Some(pack) = self.pack() else { return Vec::new() };
        let standing = Standing::of(&pack, &self.status);
        let mut rows = vec![self.about(&pack, &standing, l10n)];
        let gets = matches!(standing.state, RowState::Available | RowState::Update) && !standing.too_new;
        if standing.too_new {
            let (version, based) = (pack.min_app.to_string(), crate::update::upstream_version().to_string());
            let text =
                l10n.fmt("pack-sheet-needs-newer-original", &[("version", version.into()), ("based", based.into())]);
            rows.push(Row::text("needs_newer", text));
        }
        if gets && is_large(&pack) {
            rows.push(Row::text("charge", l10n.t("pack-panel-charge")));
        }
        if let Some(error) = standing.failure {
            rows.push(Row::text("error", install_error_plain(error, l10n)));
        }
        if let Some(last) = rows.pop() {
            rows.push(last.airy());
        }
        let tile = |id: RowId, name: &str, icon| Row::button(id, l10n.t(name)).icon(icon);
        match &standing.state {
            RowState::Available | RowState::Update if gets && standing.failure.is_some() => {
                rows.push(tile("again", "common-try-again", Icon::Refresh));
            }
            RowState::Available if gets => rows.push(tile("get", "pack-panel-get", Icon::Download)),
            RowState::Update if gets => rows.push(tile("update", "get-dicts-action-update", Icon::Download)),
            RowState::Available => {}
            RowState::Installed | RowState::Update => {
                rows.push(tile("dictionaries", "dicts-title", Icon::Settings));
                rows.push(tile("remove", "downloads-remove", Icon::Trash));
            }
            // Nothing can stop these.
            RowState::Working(step @ (Step::Installing | Step::Removing)) => {
                rows.push(Row::text("step", step_word(step, l10n)));
            }
            RowState::Waiting | RowState::Working(_) => {
                rows.push(tile("stop", "get-dicts-action-stop", Icon::Close));
            }
        }
        vec![Section::new(rows)]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, cx: &mut EventCx) -> Action {
        match id {
            "get" | "update" | "again" => self.downloads.install(&self.id, cx.battery, &self.env.waker),
            "stop" => self.downloads.cancel(&self.id),
            // Refused only for a job since the last news, which the row shows.
            "remove" => _ = self.downloads.remove(&self.id, &self.env.waker),
            "dictionaries" => {
                self.lead();
                return Action::None;
            }
            _ => return Action::None,
        }
        self.next = Some(Next::Back);
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        if let Some(places) = &self.places
            && places.receive(cx)
        {
            cx.redraw();
            if std::mem::take(&mut self.leads) {
                self.lead();
            }
        }
        if self.downloads.revision() == self.status.revision {
            return;
        }
        self.status = self.downloads.status();
        self.find_place();
        // Removed, and the catalog has it no more.
        if self.pack().is_none() {
            self.next = Some(Next::Back);
        }
        cx.redraw();
    }

    fn busy(&self) -> bool {
        self.places.as_ref().is_some_and(Places::is_pending)
    }
}
