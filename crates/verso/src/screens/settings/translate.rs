//! Translate with, behind Dictionaries: the translation provider and the DeepL
//! API key, typed on the device (in a field above the keyboard), sent over
//! Wi-Fi transfer, or removed.
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::online::translate::{deepl_tier, parse_deepl_key};
use crate::screens::{Action, EventCx};
use crate::store::{Settings, TranslateProvider};
use crate::ui::widgets::ButtonKind;

use super::input_panel::InputPanel;
use super::model::{Next, Page, Row, RowEvent, RowId, Section};
use super::overlay::{Answer, Overlay};
use super::transfer::TransferPage;
use super::{Env, PageId};

/// The longest key the field takes.
const KEY_LIMIT: usize = 256;

fn name(provider: TranslateProvider) -> &'static str {
    match provider {
        TranslateProvider::Google => "Google",
        TranslateProvider::DeepL => "DeepL",
    }
}

/// The value of its row: the provider.
pub(super) fn translate_summary(settings: &Settings) -> String {
    name(settings.translate_provider).into()
}

/// What the choice needs, or how a saved key is used.
fn note(settings: &Settings, l10n: L10n) -> String {
    let Some(tier) = settings.deepl_api_key.as_deref().map(deepl_tier) else {
        return l10n.t("translate-note-key").into_owned();
    };
    let text = match settings.translate_provider {
        TranslateProvider::Google => "translate-note-google-with-key",
        TranslateProvider::DeepL => "translate-note-deepl-with-key",
    };
    l10n.fmt(text, &[("tier", tier.label().into())])
}

pub(super) struct TranslatePage {
    env: Env,
    over: Overlay,
    next: Option<Next>,
}

impl TranslatePage {
    pub(super) fn new(env: Env) -> Self {
        Self { env, over: Overlay::default(), next: None }
    }

    /// Saves a typed key and switches to DeepL; a key that isn't one stays
    /// in the field with a toast saying why.
    fn save_key(&mut self, typed: &str, cx: &mut EventCx) {
        match parse_deepl_key(typed) {
            Ok(Some(key)) => {
                if super::save(&self.env.store, cx, "settings-what-deepl-key", |s| {
                    s.deepl_api_key = Some(key);
                    s.translate_provider = TranslateProvider::DeepL;
                }) {
                    cx.toast(cx.l10n.t("translate-key-saved"), None);
                    self.over.close();
                }
            }
            Ok(None) => cx.toast(cx.l10n.t("translate-enter-api-key"), None),
            Err(why) => cx.toast_error(crate::screens::format::deepl_key_error(why, cx.l10n)),
        }
    }
}

impl Page for TranslatePage {
    fn id(&self) -> PageId {
        PageId::Translate
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.env.store.settings();
        let l10n = self.env.store.l10n();
        let has_key = s.deepl_api_key.is_some();
        let selected = TranslateProvider::ALL.iter().position(|&p| p == s.translate_provider);
        let button = |id, label: &str, icon| Row::button(id, l10n.t(label), ButtonKind::Secondary).icon(icon);
        let mut rows = vec![
            Row::choice("provider", l10n.t("translate-provider"), TranslateProvider::ALL.map(name), selected)
                .search(l10n.t("translate-provider-search"))
                .keywords(l10n.keywords("translate-kw-provider")),
        ];
        if s.translate_provider == TranslateProvider::DeepL {
            let label = if has_key { "translate-change-the-key" } else { "translate-type-the-key" };
            rows.push(
                button("type_key", label, Icon::Pencil)
                    .search(l10n.t("translate-deepl-key"))
                    .keywords(l10n.keywords("translate-kw-key")),
            );
            rows.push(
                button("send_key", "translate-send-key", Icon::Transfer)
                    .search(l10n.t("translate-send-key-search"))
                    .keywords(l10n.keywords("translate-kw-transfer")),
            );
        }
        if has_key {
            rows.push(
                button("remove_key", "translate-remove-the-key", Icon::Trash)
                    .search(l10n.t("translate-remove-key-search")),
            );
        }
        rows.push(Row::text("note", note(&s, l10n)));
        vec![Section::new(rows)]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.env.store;
        match (id, event) {
            ("provider", RowEvent::Choose(i)) => {
                super::save(store, cx, "settings-what-provider", |s| {
                    s.translate_provider = TranslateProvider::ALL[i];
                });
            }
            ("type_key", _) => {
                let (heading, placeholder) = (cx.l10n.t("translate-enter-key"), cx.l10n.t("translate-deepl-key"));
                let field = InputPanel::new(cx.theme, cx.screen, store, heading, placeholder, cx.l10n);
                self.over.type_in(field, "", KEY_LIMIT, cx);
            }
            ("remove_key", _) => {
                if super::save(store, cx, "settings-what-deepl-key", |s| s.deepl_api_key = None) {
                    cx.toast(cx.l10n.t("translate-key-removed"), None);
                }
            }
            ("send_key", _) => {
                self.next = Some(Next::Page(Box::new(TransferPage::new(self.env.clone(), true))));
            }
            _ => {}
        }
        Action::None
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn over(&self) -> Option<&Overlay> {
        Some(&self.over)
    }

    fn over_mut(&mut self) -> Option<&mut Overlay> {
        Some(&mut self.over)
    }

    fn answer(&mut self, answer: Answer, cx: &mut EventCx) {
        if let Answer::Typed(key) = answer {
            self.save_key(&key, cx);
        }
    }
}

/// The field for a key, above the keyboard, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &crate::ui::theme::Theme,
    screen: crate::geom::Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let dir = tempfile::tempdir().unwrap();
    let store = crate::store::Store::at(dir.path().join("data"));
    let field = InputPanel::new(t, screen, &store, l10n.t("translate-enter-key"), l10n.t("translate-deepl-key"), l10n);
    field.fit_parts("Translate key panel", text, t, l10n)
}

#[cfg(test)]
mod tests {
    use super::super::frame::SettingsFrame;
    use super::super::screen::tests::{draw, env, tap, type_text};
    use super::*;
    use crate::geom::Rect;
    use crate::platform::TextInput;
    use crate::screens::Screen;
    use crate::store::Store;
    use crate::ui::theme::Theme;

    #[test]
    fn the_panel_switches_the_provider_and_keeps_a_deepl_key() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
        let mut settings = SettingsFrame::at(&t, screen, env(&store), PageId::Lookup);
        draw(&mut settings, &t, screen);
        let row = settings.control("translate");
        tap(&mut settings, &t, screen, row);
        assert_eq!((settings.name(), PageId::Translate.summary(&store).as_str()), ("Translate with", "Google"));

        draw(&mut settings, &t, screen);
        let has = |settings: &SettingsFrame, id: &str| settings.panel().unwrap().tile_named(id).is_some();
        assert!(!has(&settings, "type_key") && !has(&settings, "remove_key"));
        let deepl = settings.panel().unwrap().tile("provider", 1).unwrap().rect();
        tap(&mut settings, &t, screen, deepl);
        assert_eq!(PageId::Translate.summary(&store), "DeepL");

        // The field is above the keyboard; Cancel closes it.
        draw(&mut settings, &t, screen);
        let type_key = settings.control("type_key");
        tap(&mut settings, &t, screen, type_key);
        assert!(!settings.can_auto_turn(), "typed text would be lost");
        assert!(type_text(&mut settings, &t, screen, TextInput::Insert("not a key".into())).0);
        let (_, toast) = type_text(&mut settings, &t, screen, TextInput::Submit);
        assert_eq!((toast.is_some(), store.settings().deepl_api_key), (true, None), "it stays in the field");
        type_text(&mut settings, &t, screen, TextInput::Clear);
        type_text(&mut settings, &t, screen, TextInput::Insert("abc-123:fx".into()));
        let (_, toast) = type_text(&mut settings, &t, screen, TextInput::Submit);
        assert_eq!(toast.as_deref(), Some("DeepL API key saved"));
        assert_eq!(store.settings().deepl_api_key.as_deref(), Some("abc-123:fx"));

        // Google keeps the key, and it can still be removed.
        draw(&mut settings, &t, screen);
        assert!(has(&settings, "type_key") && has(&settings, "send_key"));
        let google = settings.panel().unwrap().tile("provider", 0).unwrap().rect();
        tap(&mut settings, &t, screen, google);
        draw(&mut settings, &t, screen);
        let remove = settings.control("remove_key");
        tap(&mut settings, &t, screen, remove);
        assert_eq!(store.settings().deepl_api_key, None);
        draw(&mut settings, &t, screen);
        assert!(!has(&settings, "remove_key"));
    }
}
