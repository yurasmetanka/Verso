//! The Wi-Fi transfer page: opening Wi-Fi transfer, and whether it asks for a
//! code.
use crate::screens::transfer::TransferScreen;
use crate::screens::{Action, EventCx};

use super::model::{Page, Row, RowEvent, RowId, Section};
use super::{Env, PageId, save};

pub(super) struct TransferPage {
    env: Env,
}

impl TransferPage {
    pub(super) fn new(env: Env) -> Self {
        Self { env }
    }
}

impl Page for TransferPage {
    fn id(&self) -> PageId {
        PageId::Transfer
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let l10n = store.l10n();
        vec![Section::new(vec![
            Row::link("transfer", l10n.t("transfer-open")).keywords(l10n.keywords("wifi-kw-transfer")),
            Row::switch("transfer_code", l10n.t("wifi-transfer-code-label"), store.settings().transfer_code)
                .keywords(l10n.keywords("wifi-kw-code"))
                .note(l10n.t("wifi-transfer-code-note")),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.env.store;
        match (id, event) {
            ("transfer", RowEvent::Tap) => {
                let (store, waker) = (store.clone(), self.env.waker.clone());
                return Action::Push(Box::new(TransferScreen::new(cx.theme, cx.screen, store, waker)));
            }
            ("transfer_code", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-transfer-code", |s| s.transfer_code = on);
            }
            _ => {}
        }
        Action::None
    }
}
