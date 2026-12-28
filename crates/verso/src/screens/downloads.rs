//! The sheet that asks before an optional part of a release (fonts, word forms)
//! is installed or removed: Settings → Updates → Downloads (`settings::downloads`)
//! and the hints where a part would help open it.
use std::borrow::Cow;
use std::sync::Arc;

use verso_update::check::Module;

use crate::geom::Rect;
use crate::gfx::HAlign;
use crate::i18n::L10n;
use crate::screens::format::file_size;
use crate::screens::update::sheet;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK2, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{Button, ButtonKind, Sheet};
use crate::update::{self, Job, ModuleFile};

/// A module's short name, else its description, else its id.
pub(super) fn module_name(module: &Module) -> &str {
    [&module.name, &module.description].into_iter().find(|s| !s.is_empty()).unwrap_or(&module.id)
}

/// Install or Remove, confirmed: the module, its sizes, what happens next
/// and, for fonts, that books lay out again.
pub struct ModuleSheet {
    sheet: Sheet,
    module: Module,
    remove: bool,
    /// Install from this part file, not a download.
    file: Option<Arc<ModuleFile>>,
    message: String,
    text: Rect,
    /// Why the button is off: Verso wasn't started by a launcher that installs.
    blocked: Option<Cow<'static, str>>,
    blocked_rect: Rect,
    cancel: Button,
    confirm: Button,
}

impl ModuleSheet {
    pub fn new(
        t: &Theme,
        screen: Rect,
        module: Module,
        remove: bool,
        file: Option<Arc<ModuleFile>>,
        l10n: L10n,
    ) -> Self {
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
        let blocked = (!update::can_install())
            .then(|| l10n.t(if remove { "module-blocked-remove" } else { "module-blocked-install" }));
        let sheet = sheet(title, t.mm(62.0), screen, t);
        let c = sheet.content(t);
        let buttons_y = c.bottom() - t.margin - t.button_h;
        let w = (c.w - t.mm(3.0)) / 2;
        let mut cancel = Button::new(l10n.t("common-cancel"), ButtonKind::Secondary);
        cancel.place(Rect::new(c.x, buttons_y, w, t.button_h), t);
        let mut confirm =
            Button::new(l10n.t(if remove { "downloads-remove" } else { "downloads-install" }), ButtonKind::Primary);
        confirm.place(Rect::new(c.right() - w, buttons_y, w, t.button_h), t);
        confirm.enabled = blocked.is_none();
        let blocked_rect = Rect::new(c.x, buttons_y - t.mm(9.0), c.w, t.mm(7.0));
        let bottom = if blocked.is_some() { blocked_rect.y } else { buttons_y } - t.mm(3.0);
        let text = Rect { h: bottom - c.y, ..c };
        Self { sheet, module, remove, file, message, text, blocked, blocked_rect, cancel, confirm }
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.sheet.draw(cx);
        let h = cx.text.measure(&self.message, t.body, Some(self.text.w as f32)).1.ceil() as i32;
        cx.paragraph(&self.message, t.body, Rect { h: h.min(self.text.h), ..self.text }, HAlign::Left);
        if let Some(why) = &self.blocked {
            cx.paragraph(why, t.small.gray(INK2), self.blocked_rect, HAlign::Left);
        }
        self.cancel.draw(cx);
        self.confirm.draw(cx);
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

    /// What shows pressed: the close, Cancel and confirm buttons.
    pub fn visual_state(&self) -> [bool; 3] {
        [self.sheet.is_pressed(), self.cancel.is_pressed(), self.confirm.is_pressed()]
    }

    /// Some(true) to go ahead, Some(false) to close.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<bool> {
        if self.sheet.on_gesture(g) || self.cancel.on_gesture(g) {
            return Some(false);
        }
        self.confirm.on_gesture(g).then_some(true)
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
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::{Parts, text_h};
    let (module, file) = sample_module_file();
    [
        ("ModuleSheet install", false, None),
        ("ModuleSheet install from a file", false, Some(file)),
        ("ModuleSheet remove", true, None),
    ]
    .into_iter()
    .map(|(name, remove, file)| {
        let s = ModuleSheet::new(t, screen, module.clone(), remove, file.clone(), l10n);
        let title = s.sheet.title_rect(t).unwrap_or_default();
        let mut parts = Parts::new(name, s.sheet.rect(), [s.cancel.rect(), s.confirm.rect()])
            .title(title, text.width(&s.sheet.title, t.heading).ceil() as i32)
            .body(s.text, text_h(text, &s.message, t.body, s.text.w));
        if let Some(why) = &s.blocked {
            parts = parts.body(s.blocked_rect, text_h(text, why, t.small, s.blocked_rect.w));
        }
        parts
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_starts_the_file_job_for_a_row_with_a_file_and_the_online_one_otherwise() {
        let (t, rect, l10n) = (Theme::for_dpi(300), Rect::new(0, 0, 1072, 1448), L10n::default());
        let (module, file) = sample_module_file();
        let sheet = |file| ModuleSheet::new(&t, rect, module.clone(), false, file, l10n).job();
        assert!(matches!(sheet(Some(file.clone())), Job::InstallModuleFromFile(f) if Arc::ptr_eq(&f, &file)));
        assert_eq!(sheet(None), Job::InstallModule("fonts-serif".into()));
        assert_eq!(
            ModuleSheet::new(&t, rect, module.clone(), true, Some(file), l10n).job(),
            Job::RemoveModule("fonts-serif".into())
        );
    }
}
