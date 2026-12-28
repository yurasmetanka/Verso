//! The Interface font panel: Inter, then the fonts books can use, a few at a
//! time, each name in its own font. A tap saves the font's name and file (Inter
//! saves `None`) and returns `Action::UiFont`; the app then rebuilds every
//! screen in the new font and lands back here. After the last fonts come the
//! packs there are to download.
use crate::document::FontFace;
use crate::gfx::Icon;
use crate::screens::downloads::DownloadsScreen;
use crate::screens::text_sheet::{FirstFont, INTER, MoreFonts, listed_fonts};
use crate::screens::{Action, EventCx};
use crate::store::{Settings, UiFont};
use crate::ui::widgets::ButtonKind;

use super::model::{Face, Page, Row, RowEvent, RowId, Section};
use super::{Env, PageId, save};

/// The fonts a panel shows before More fonts.
const SHOWN: usize = 5;

/// The interface font's name.
pub(super) fn summary(s: &Settings) -> String {
    s.ui_font.as_ref().map_or(INTER, |f| f.name.as_str()).to_owned()
}

pub(super) struct InterfaceFontPage {
    env: Env,
    fonts: Vec<FontFace>,
    /// `verso-book` is still registering fonts.
    pending: bool,
    /// Which fives of the fonts show.
    page: usize,
}

impl InterfaceFontPage {
    pub(super) fn new(env: Env) -> Self {
        let mut this = Self { env, fonts: Vec::new(), pending: false, page: 0 };
        this.reload();
        this
    }

    /// The fonts as the store has them now, from where the one in use is.
    fn reload(&mut self) {
        let store = &self.env.store;
        let current = summary(&store.settings());
        self.pending = store.fonts_pending();
        self.fonts = listed_fonts(&store.fonts(), FirstFont::Inter, "", &current);
        self.page = self.fonts.iter().position(|font| font.name == current).unwrap_or(0) / SHOWN;
    }

    fn last_page(&self) -> usize {
        self.fonts.len().saturating_sub(1) / SHOWN
    }

    fn shown(&self) -> &[FontFace] {
        self.fonts.chunks(SHOWN).nth(self.page).unwrap_or_default()
    }

    /// Saves `font` (Inter: `None`) and asks the app to apply it; nothing when
    /// it is the font already saved.
    fn choose(&mut self, font: &FontFace, cx: &mut EventCx) -> Action {
        let chosen = match &font.file {
            _ if font.name == INTER => None,
            Some(file) => Some(UiFont { name: font.name.clone(), file: file.clone() }),
            None => {
                log::warn!("interface font {}: no file to load it from", font.name);
                return Action::None;
            }
        };
        let store = &self.env.store;
        if store.settings().ui_font == chosen {
            return Action::None;
        }
        let saved = chosen.clone();
        if save(store, cx, "settings-what-interface-font", |s| s.ui_font = saved) {
            Action::UiFont(chosen)
        } else {
            Action::None
        }
    }
}

impl Page for InterfaceFontPage {
    fn id(&self) -> PageId {
        PageId::InterfaceFont
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let l10n = store.l10n();
        let current = summary(&store.settings());
        let fonts = self.shown();
        let mut rows = vec![
            Row::choice(
                "fonts",
                "",
                fonts.iter().map(|font| font.name.clone()),
                fonts.iter().position(|font| font.name == current),
            )
            .faces(fonts.iter().map(|font| Face::Font(font.file.clone())))
            .columns(1),
        ];
        if self.last_page() > 0 {
            rows.push(Row::button("more", l10n.t("font-more-shown"), ButtonKind::Secondary).icon(Icon::ChevronDown));
        }
        let packs = self.page == self.last_page() && MoreFonts::new(&store.updates().offers(), l10n).is_some();
        if packs {
            rows.push(Row::button("download", l10n.t("font-get-more"), ButtonKind::Secondary));
        }
        if self.pending {
            rows.push(Row::text("loading", l10n.t("font-loading")));
        }
        vec![Section::new(rows)]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("fonts", RowEvent::Choose(i)) => {
                let Some(font) = self.shown().get(i).cloned() else { return Action::None };
                self.choose(&font, cx)
            }
            // After the last come the first again.
            ("more", RowEvent::Tap) => {
                self.page = if self.page >= self.last_page() { 0 } else { self.page + 1 };
                Action::None
            }
            ("download", RowEvent::Tap) => Action::Push(Box::new(DownloadsScreen::new(
                cx.theme,
                cx.screen,
                self.env.store.clone(),
                self.env.waker.clone(),
            ))),
            _ => Action::None,
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        if self.pending && !self.env.store.fonts_pending() {
            self.reload();
            cx.redraw();
        }
    }

    /// Back from Downloads, maybe with a font pack installed.
    fn on_return(&mut self, _cx: &mut EventCx) {
        self.reload();
    }

    fn busy(&self) -> bool {
        self.pending
    }
}
