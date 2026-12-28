//! The Sync tab: what keeps a book's place the same (on a Kindle, Amazon's own
//! reader; KOReader; a server, with a page of its own), and what is brought over
//! once for the whole library, from KOReader and Amazon's reader. An import
//! opens its sheet (`koreader_import`) over the page.
use crate::i18n::L10n;
use crate::koreader::bulk::Origin;
use crate::screens::koreader_import::{ImportSheet, Outcome};
use crate::screens::{Action, EventCx};
use crate::store::Settings;
use crate::ui::gesture::Gesture;
use crate::ui::widget::DrawCx;

use super::model::{Page, Row, RowEvent, RowId, Section};
use super::progress_sync::server_name;
use super::{Env, PageId, save};

/// The server's name, or Off.
pub(super) fn server_value(s: &Settings, l10n: L10n) -> String {
    let sync = &s.progress_sync;
    if sync.on { server_name(sync, l10n).into_owned() } else { l10n.t("switch-off").into_owned() }
}

pub(super) struct SyncPage {
    env: Env,
    import: Option<ImportSheet>,
}

impl SyncPage {
    pub(super) fn new(env: Env) -> Self {
        Self { env, import: None }
    }

    fn open_import(&mut self, origin: Origin, cx: &mut EventCx) {
        let (store, waker, open) = (self.env.store.clone(), self.env.waker.clone(), self.env.open_book.clone());
        self.import = Some(ImportSheet::open(origin, cx.theme, cx.screen, store, waker, open, cx.l10n));
    }

    fn import_closed(&mut self, outcome: Outcome, cx: &mut EventCx) {
        self.import = None;
        if let Outcome::Imported(message) = outcome {
            cx.toast(message, None);
        }
        cx.redraw();
    }
}

impl Page for SyncPage {
    fn id(&self) -> PageId {
        PageId::Sync
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let s = store.settings();
        let l10n = store.l10n();
        let amazon = crate::library::amazon::is_store();
        let keep_amazon = amazon.then(|| {
            Row::switch("amazon", l10n.t("sync-amazon-row"), s.amazon_progress)
                .note(l10n.fmt("sync-amazon-line", &[("device", crate::platform::device_name().into())]))
                .search(l10n.t("sync-amazon"))
                .keywords(l10n.keywords("sync-kw-amazon"))
        });
        let keep = [
            Row::switch("koreader", "KOReader", s.koreader_progress)
                .note(l10n.t("sync-koreader-line"))
                .search(l10n.t("reading-koreader"))
                .keywords(l10n.keywords("reading-kw-koreader")),
            PageId::ServerSettings.link("server_settings", store).sub(l10n.t("sync-server-line")),
        ];
        let bring_koreader = Row::link("import_koreader", l10n.t("sync-from-koreader"))
            .sub(l10n.t("sync-from-koreader-line"))
            .search(l10n.t("library-koreader-import"))
            .keywords(l10n.keywords("library-kw-koreader"));
        let bring_amazon = amazon.then(|| {
            Row::link("import_amazon", l10n.t("sync-from-amazon"))
                .sub(l10n.t("sync-from-amazon-line"))
                .search(l10n.t("library-amazon-import"))
                .keywords(l10n.keywords("library-kw-amazon-import"))
        });
        vec![
            Section::labelled(l10n.t("sync-keep-heading"), keep_amazon.into_iter().chain(keep).collect()),
            Section::labelled(
                l10n.t("sync-bring-heading"),
                std::iter::once(bring_koreader).chain(bring_amazon).collect(),
            ),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.env.store;
        match (id, event) {
            ("amazon", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-amazon", |s| s.amazon_progress = on);
            }
            ("koreader", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-koreader", |s| s.koreader_progress = on);
            }
            ("import_koreader", RowEvent::Tap) => self.open_import(Origin::Koreader, cx),
            ("import_amazon", RowEvent::Tap) => self.open_import(Origin::Amazon, cx),
            _ => {}
        }
        Action::None
    }

    fn has_overlay(&self) -> bool {
        self.import.is_some()
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        if let Some(sheet) = &self.import {
            sheet.draw(cx);
        }
    }

    fn overlay_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        if let Some(sheet) = &mut self.import
            && let Some(outcome) = sheet.on_gesture(g, cx.theme)
        {
            self.import_closed(outcome, cx);
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let Some(sheet) = &mut self.import else { return };
        let mut changed = false;
        if let Some(outcome) = sheet.on_background(cx.theme, &mut changed) {
            self.import_closed(outcome, cx);
        } else if changed {
            cx.redraw();
        }
    }

    fn busy(&self) -> bool {
        self.import.as_ref().is_some_and(ImportSheet::busy)
    }
}

#[cfg(test)]
mod tests {
    use super::super::screen::SettingsPage;
    use super::super::screen::tests::{draw, env, settle, tap};
    use super::*;
    use crate::geom::Rect;
    use crate::screens::Screen;
    use crate::store::Store;
    use crate::ui::theme::Theme;

    /// On a Kindle, sync with Amazon's reader and the import from it are there
    /// too; each switch saves on its own, and the import opens.
    #[test]
    fn amazons_reader_shows_on_a_kindle() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
        let page = SettingsPage::new(&t, screen, store.clone(), SyncPage::new(env(&store)));
        assert_eq!(page.row_ids(), ["koreader", "server_settings", "import_koreader"]);
        let _kindle = crate::platform::storage::override_store_books(crate::library::amazon::FOLDER);
        let mut page = SettingsPage::new(&t, screen, store.clone(), SyncPage::new(env(&store)));
        draw(&mut page, &t, screen);
        assert_eq!(page.row_ids(), ["amazon", "koreader", "server_settings", "import_koreader", "import_amazon"]);
        let amazon = page.control("amazon");
        tap(&mut page, &t, screen, amazon);
        assert!(!store.settings().amazon_progress && store.settings().koreader_progress);
        let koreader = page.control("koreader");
        tap(&mut page, &t, screen, koreader);
        assert!(!store.settings().koreader_progress);
        let row = page.control("import_amazon");
        tap(&mut page, &t, screen, row);
        assert!(page.page.import.is_some());
    }

    /// The import from KOReader: Cancel writes nothing, Import leaves out
    /// the book open under Settings.
    #[test]
    fn koreader_import_leaves_out_the_open_book() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let store = Store::at(dir.path().join("data"));
        let lib = dir.path().join("lib");
        let books: Vec<_> = (0..2)
            .map(|i| crate::library::Book {
                path: lib.join(format!("{i}.epub")),
                ..crate::library::selection_tests::book(i)
            })
            .collect();
        for book in &books {
            let path = crate::koreader::metadata_path(&book.path).unwrap();
            std::fs::create_dir_all(path.parent().unwrap())?;
            std::fs::write(&path, "return { last_xpointer = '/k', percent_finished = 0.25 }")?;
        }
        store.save_library(&crate::library::LibraryIndex { books, ..Default::default() })?;
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
        let env = Env { open_book: Some("1".into()), ..env(&store) };
        let mut page = SettingsPage::new(&t, screen, store.clone(), SyncPage::new(env));
        draw(&mut page, &t, screen);
        let row = page.control("import_koreader");
        // Cancel: nothing written.
        tap(&mut page, &t, screen, row);
        assert!(page.page.import.is_some() && !page.can_auto_turn());
        settle(&mut page, &t, screen);
        draw(&mut page, &t, screen);
        let cancel = page.page.import.as_ref().unwrap().button("Cancel").unwrap();
        tap(&mut page, &t, screen, cancel);
        assert!(page.page.import.is_none());
        assert!(store.book("0").position.0.is_empty());
        // Import: the open book is left out.
        tap(&mut page, &t, screen, row);
        settle(&mut page, &t, screen);
        let import = page.page.import.as_ref().unwrap().button("Import").unwrap();
        assert_eq!(tap(&mut page, &t, screen, import).1, None);
        let toast = settle(&mut page, &t, screen);
        assert_eq!(toast.as_deref(), Some("Imported KOReader progress for 1 book"));
        assert!(page.page.import.is_none());
        assert_eq!((store.book("0").position.0.as_str(), store.book("1").position.0.as_str()), ("/k", ""));
        Ok(())
    }
}
