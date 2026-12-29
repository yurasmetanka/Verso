//! The question before an optional part of a release (fonts, word forms) is
//! installed or removed: Settings → General → Updates → Downloads
//! (`settings::downloads`) and the hints where a part would help open it.
use std::sync::Arc;

use verso_update::check::Module;

#[cfg(test)]
use crate::geom::Rect;
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::screens::format::file_size;
use crate::screens::question::{Question, Reply, Title};
use crate::ui::gesture::Gesture;
#[cfg(test)]
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::update::{self, Job, ModuleFile};

/// A module's short name, else its description, else its id.
pub(super) fn module_name(module: &Module) -> &str {
    [&module.name, &module.description].into_iter().find(|s| !s.is_empty()).unwrap_or(&module.id)
}

/// Install or Remove, confirmed: the module, its sizes, what happens next
/// and, for fonts, that books lay out again.
pub(crate) struct ModuleSheet {
    module: Module,
    remove: bool,
    /// Install from this part file, not a download.
    file: Option<Arc<ModuleFile>>,
    question: Question<()>,
}

impl ModuleSheet {
    #[cfg(test)]
    pub fn stand(&mut self, screen: Rect, t: &Theme) -> Vec<crate::geom::Point> {
        self.question.stand(screen, t)
    }

    pub fn new(module: Module, remove: bool, file: Option<Arc<ModuleFile>>, l10n: L10n) -> Self {
        let name = module_name(&module).to_owned();
        // The description, unless it is the title already.
        let about = if module.name.is_empty() || module.description.is_empty() {
            String::new()
        } else {
            format!("{}. ", module.description.trim_end_matches('.'))
        };
        let (title, mut message) = if remove {
            (
                l10n.fmt("module-remove-title", &[("name", name.into())]),
                l10n.fmt("module-remove-message", &[("size", file_size(module.unpacked, l10n).into())]),
            )
        } else if let Some(file) = &file {
            (
                name,
                l10n.fmt(
                    "module-install-from-file-message",
                    &[
                        ("about", about.into()),
                        ("size", file_size(file.part.file.size, l10n).into()),
                        ("unpacked", file_size(module.unpacked, l10n).into()),
                        ("device", crate::platform::device_name().into()),
                    ],
                ),
            )
        } else {
            (
                name,
                l10n.fmt(
                    "module-install-message",
                    &[
                        ("about", about.into()),
                        ("download", file_size(module.download, l10n).into()),
                        ("unpacked", file_size(module.unpacked, l10n).into()),
                    ],
                ),
            )
        };
        if module.has_fonts() {
            message.push(' ');
            message.push_str(&l10n.t("module-fonts-reopen-note"));
        }
        let mut question = if remove {
            Question::removing((), Title::plain(title), message, "downloads-remove", l10n)
        } else {
            let answers = [(Icon::Check, "downloads-install"), (Icon::ArrowLeft, "module-not-now")];
            let answers = answers.map(|(icon, key)| (icon, l10n.t(key).into_owned()));
            Question::new((), Title::plain(title), message, answers.into())
        };
        // Verso wasn't started by a launcher that installs.
        if !update::can_install() {
            let why = l10n.t(if remove { "module-blocked-remove" } else { "module-blocked-install" });
            question = question.with_soft(why).refused();
        }
        Self { module, remove, file, question }
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        self.question.draw(cx);
    }

    /// What confirming starts.
    pub fn job(&self) -> Job {
        let id = self.module.id.clone();
        match (&self.file, self.remove) {
            (_, true) => Job::RemoveModule(id),
            (Some(file), false) => Job::InstallModuleFromFile(file.clone()),
            (None, false) => Job::InstallModule(id),
        }
    }

    /// The answer that shows pressed.
    pub fn pressed(&self) -> Option<usize> {
        self.question.pressed()
    }

    /// Some(true) to go ahead, Some(false) to close.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<bool> {
        self.question.on_gesture(g).map(Reply::accepts)
    }
}

/// A font pack and the part file that would install it, for the sheets' tests.
#[cfg(test)]
pub(super) fn sample_module_file() -> (Module, Arc<ModuleFile>) {
    let module = Module {
        id: "fonts-serif".into(),
        name: "Serif fonts".into(),
        description: "Charis, Source Serif 4 and EB Garamond".into(),
        download: 4_200_000,
        unpacked: 9_800_000,
        min_app: None,
        hash: String::new(),
        install: "verso/fonts/serif".into(),
    };
    let file = Arc::new(ModuleFile {
        manifest: Arc::new(
            verso_update::Manifest::parse(include_bytes!("../../../verso-update/testdata/latest.json")).unwrap(),
        ),
        part: verso_update::files::Part {
            id: module.id.clone(),
            file: verso_update::files::FileInfo {
                folder: "top".into(),
                path: "fonts-serif-0.6.1.tar.gz".into(),
                size: 4_200_000,
                mtime: 0,
            },
        },
    });
    (module, file)
}

/// The install sheet for a font pack and the remove sheet, for
/// `screens/fit_tests.rs`. Outside the launcher (as in tests) both carry
/// the line saying why the button is off, their tallest form.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let (module, file) = sample_module_file();
    [
        ("ModuleSheet install", false, None),
        ("ModuleSheet install from a file", false, Some(file)),
        ("ModuleSheet remove", true, None),
    ]
    .into_iter()
    .flat_map(|(name, remove, file)| {
        ModuleSheet::new(module.clone(), remove, file, l10n).question.fit_parts(name, t, screen, side, text, l10n)
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_starts_the_file_job_for_a_row_with_a_file_and_the_online_one_otherwise() {
        let l10n = L10n::default();
        let (module, file) = sample_module_file();
        let sheet = |file| ModuleSheet::new(module.clone(), false, file, l10n).job();
        assert!(matches!(sheet(Some(file.clone())), Job::InstallModuleFromFile(f) if Arc::ptr_eq(&f, &file)));
        assert_eq!(sheet(None), Job::InstallModule("fonts-serif".into()));
        assert_eq!(
            ModuleSheet::new(module.clone(), true, Some(file), l10n).job(),
            Job::RemoveModule("fonts-serif".into())
        );
    }
}
