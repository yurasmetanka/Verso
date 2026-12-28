//! What Verso says once on a Kindle model it hasn't been tested on yet: news
//! on Home (`books/news.rs`), or a line of first-time setup. It is remembered
//! per model.

use anyhow::Result;

use crate::i18n::L10n;
use crate::platform::DeviceModel;
use crate::store::{Settings, Store};

/// True when `model` is untested and its notice hasn't been dismissed.
pub fn due(settings: &Settings, model: &DeviceModel) -> bool {
    model.untested && !settings.untested_seen.contains(&model.key)
}

/// Remembers that the notice for `key` was seen.
pub fn mark_seen(store: &Store, key: &str) -> Result<()> {
    if !store.settings().untested_seen.iter().any(|k| k == key) {
        store.update_settings(|s| {
            if !s.untested_seen.iter().any(|k| k == key) {
                s.untested_seen.push(key.to_owned());
            }
        })?;
    }
    Ok(())
}

pub fn title(l10n: L10n) -> String {
    l10n.fmt("untested-title", &[("device", crate::platform::device_name().into())])
}

pub fn message(model: &DeviceModel, l10n: L10n) -> String {
    l10n.fmt("untested-message-place", &[("model", model.name.as_str().into())])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(untested: bool) -> DeviceModel {
        DeviceModel {
            name: "Kindle Basic 4 (2022)".into(),
            untested,
            key: "Kindle Basic 4 (2022)".into(),
            ..Default::default()
        }
    }

    #[test]
    fn shows_once_per_untested_model() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let store = Store::at(dir.path().to_path_buf());
        assert!(!due(&store.settings(), &model(false)), "tested models get no notice");
        assert!(due(&store.settings(), &model(true)));
        mark_seen(&store, "Kindle Basic 4 (2022)")?;
        mark_seen(&store, "Kindle Basic 4 (2022)")?;
        let settings = store.settings();
        assert_eq!(settings.untested_seen, ["Kindle Basic 4 (2022)"]);
        assert!(!due(&settings, &model(true)), "dismissed: not again");
        let other = DeviceModel { key: "id 0x1234".into(), ..model(true) };
        assert!(due(&settings, &other), "another model still gets it");
        Ok(())
    }

    #[test]
    fn message_names_the_model_and_the_report() {
        assert_eq!(
            message(&model(true), L10n::default()),
            "Verso hasn’t been tested on Kindle Basic 4 (2022) yet. If something looks wrong, Settings → General → Help → Create problem report."
        );
    }
}
