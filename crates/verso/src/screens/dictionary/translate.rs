//! The Translate tab for one word or passage: its translation, and what keeps
//! it from being asked for.
use super::{
    choices::Choice,
    content::{plain, say, spaced},
    tabs::{Languages, Slot, error_message, message},
};
use crate::{
    gfx::StyledBlock,
    i18n::L10n,
    online::{
        Answer, Error, Reply, Request, Worker,
        translate::{
            Fallback, Provider, Translation, check, deepl_fallback, deepl_tier, effective_provider, languages,
            same_language,
        },
    },
    ui::theme::{INK2, Theme},
};

#[derive(Default)]
pub struct Translate(Slot<Translation>);

impl Translate {
    pub fn is_unasked(&self) -> bool {
        matches!(self.0, Slot::Unasked)
    }

    pub fn waiting(&self) -> bool {
        self.0.waiting()
    }

    /// Asks unless it already did or no language to translate into is chosen.
    /// What can't be translated is refused here, before a thread starts.
    pub fn ask(&mut self, worker: &Worker, languages: &Languages, text: &str) {
        let Some(target) = languages.target.filter(|_| self.is_unasked()) else { return };
        self.0 = match check(text, languages.source, target) {
            Ok(()) => {
                let source = languages.source.map(Into::into);
                Slot::Waiting(worker.request(Request::Translate {
                    text: text.into(),
                    source,
                    target: target.into(),
                    provider: languages.provider,
                    api_key: languages.deepl_api_key.clone(),
                }))
            }
            Err(e) => Slot::Done(Err(e)),
        };
    }

    /// Takes in a reply; false when it isn't waited for.
    pub fn receive(&mut self, reply: Reply) -> bool {
        if !self.0.waits_for(reply.id) {
            return false;
        }
        self.0 = Slot::Done(match reply.result {
            Ok(Answer::Translation(translation)) => Ok(translation),
            Ok(_) => Err(Error::Unreadable),
            Err(e) => Err(e),
        });
        true
    }

    pub fn error(&self) -> Option<&Error> {
        self.0.error()
    }

    pub fn finished(self) -> Self {
        Self(self.0.finished())
    }

    /// The language the service found the text to be in.
    pub fn detected(&self) -> Option<&str> {
        if let Slot::Done(Ok(translation)) = &self.0 { translation.detected.as_deref() } else { None }
    }

    /// The text is already in the language to translate into, so another one
    /// is needed.
    pub fn needs_another_language(&self, languages: &Languages) -> bool {
        self.already_in(languages).is_some() || self.error() == Some(&Error::SameLanguage)
    }

    fn already_in(&self, languages: &Languages) -> Option<&str> {
        let target = languages.target.filter(|_| languages.source.is_none())?;
        self.detected().filter(|detected| same_language(detected, target))
    }

    /// The source button's label.
    pub fn source_label(&self, languages: &Languages, l10n: L10n) -> String {
        match (languages.source, self.detected()) {
            (Some(source), _) => crate::screens::format::language_label(source, l10n).into_owned(),
            (None, Some(detected)) => l10n.fmt(
                "lookup-translate-auto-detected",
                &[("language", crate::screens::format::language_name(detected, l10n).into_owned().into())],
            ),
            (None, None) => l10n.t("lookup-translate-auto").into_owned(),
        }
    }

    /// What shows once a language is chosen.
    pub fn content(&self, languages: &Languages, t: &Theme, l10n: L10n) -> Vec<StyledBlock> {
        let line = |s: &str| vec![say(s.into(), false, t)];
        if let Some(language) = self.already_in(languages) {
            let title = l10n.fmt(
                "lookup-translate-already-in",
                &[("language", crate::screens::format::language_name(language, l10n).into_owned().into())],
            );
            return message(&title, &l10n.t("lookup-translate-already-in-body"), t);
        }
        match &self.0 {
            Slot::Unasked | Slot::Waiting(_) => line(&l10n.t("lookup-translate-waiting")),
            Slot::Done(Ok(translation)) => {
                let mut blocks = Vec::new();
                for text in translation.text.lines().map(str::trim).filter(|l| !l.is_empty()) {
                    blocks.push(spaced(plain(text.into(), t.dictionary_body, true)));
                    blocks.push(StyledBlock::Gap(t.dictionary_body.line_height() / 2.0));
                }
                blocks.extend(instead(translation, languages, l10n).map(|why| plain(why, t.small.gray(INK2), true)));
                blocks
            }
            Slot::Done(Err(e)) => {
                let provider = languages.target.map_or(Provider::Google, |target| {
                    effective_provider(languages.provider, languages.deepl_api_key.as_deref(), languages.source, target)
                });
                let service = crate::screens::format::translate_service(provider, l10n);
                error_message(e, &service, t, l10n)
            }
        }
    }
}

/// Why Google answered when DeepL is chosen: otherwise the switch goes
/// unnoticed.
fn instead(translation: &Translation, l: &Languages, l10n: L10n) -> Option<String> {
    let service = crate::screens::format::translate_service(translation.provider, l10n);
    let why = match (l.provider, translation.provider, l.target) {
        (Provider::DeepL, Provider::Google, Some(target)) => {
            deepl_fallback(l.deepl_api_key.as_deref(), l.source, target)?
        }
        _ => return None,
    };
    let (key, language) = match why {
        Fallback::NoKey => {
            return Some(l10n.fmt("lookup-translate-fallback-no-key", &[("service", service.as_ref().into())]));
        }
        Fallback::Into(language) => ("lookup-translate-fallback-into", language),
        Fallback::From(language) => ("lookup-translate-fallback-from", language),
    };
    let language = crate::screens::format::language_name(language, l10n).into_owned();
    Some(l10n.fmt(key, &[("service", service.as_ref().into()), ("language", language.into())]))
}

/// The services to translate with, in `Provider::ALL`'s order. Only shown
/// with a DeepL key: DeepL's row says beforehand when Google answers instead.
pub fn providers(l: &Languages, l10n: L10n) -> Vec<Choice> {
    let row = |provider: Provider| match provider {
        Provider::Google => {
            (l10n.t("lookup-provider-google").into_owned(), l10n.t("lookup-provider-google-sub").into())
        }
        Provider::DeepL => {
            let key = l.deepl_api_key.as_deref();
            let name = format!("DeepL {}", key.map_or("", |k| deepl_tier(k).label()));
            let (id, language) = match l.target.and_then(|target| deepl_fallback(key, l.source, target)) {
                Some(Fallback::Into(language)) => ("lookup-provider-deepl-no-into", language),
                Some(Fallback::From(language)) => ("lookup-provider-deepl-no-from", language),
                Some(Fallback::NoKey) | None => {
                    return (name.trim_end().to_owned(), l10n.t("lookup-provider-deepl-api-key").into_owned());
                }
            };
            let language = crate::screens::format::language_name(language, l10n).into_owned();
            (name.trim_end().to_owned(), l10n.fmt(id, &[("language", language.into())]))
        }
    };
    let choice = |&provider: &Provider| {
        let (name, sub) = row(provider);
        Choice::new(name, sub, l.provider == provider)
    };
    Provider::ALL.iter().map(choice).collect()
}

/// The languages to translate into, the likely ones first: the one in use, the
/// reader's own, English and the book's.
pub fn targets(l: &Languages) -> Vec<&'static str> {
    likely_first(l.target.into_iter().chain(l.own.iter().copied()).chain(["en"]).chain(l.written))
}

/// The languages to translate from, the likely ones first. None detects it.
pub fn sources(l: &Languages, detected: Option<&str>) -> Vec<Option<&'static str>> {
    let detected = detected.and_then(crate::online::translate::language);
    std::iter::once(None)
        .chain(likely_first([l.source, detected, l.written].into_iter().flatten()).into_iter().map(Some))
        .collect()
}

fn likely_first(likely: impl Iterator<Item = &'static str>) -> Vec<&'static str> {
    let mut all = Vec::new();
    for language in likely.chain(languages()) {
        if !all.contains(&language) {
            all.push(language);
        }
    }
    all
}

#[cfg(test)]
impl Translate {
    pub fn answer(&mut self, reply: Reply) {
        self.0 = Slot::Waiting(reply.id);
        self.receive(reply);
    }
}
