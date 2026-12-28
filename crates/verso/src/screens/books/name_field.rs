//! Naming a folder: a field in the keyboard's block with what it is for at its
//! left, and the page above as it was. A tap on that page, or the device's own
//! back key, closes it without a change.
use super::*;
use crate::ui::widgets::{SearchField, SearchFieldEvent};

/// The error's distance from the field's ends: in line with its text.
const ERROR_SIDE_MM: f32 = 2.37;

#[derive(Clone)]
pub(super) enum NameOperation {
    /// Makes a folder in this one.
    Create(PathBuf),
    Rename(PathBuf),
}
pub(super) enum NameEvent {
    Submit,
    Close,
}
pub(super) struct NameField {
    pub(super) operation: NameOperation,
    pub(super) field: SearchField,
    pub(super) keyboard: Keyboard,
    /// Why the name wasn't taken, over the field until it is changed.
    pub(super) error: String,
    screen: Rect,
}
impl NameField {
    pub(super) fn new(t: &Theme, screen: Rect, operation: NameOperation, store: &Store, l10n: L10n) -> Self {
        let key = match &operation {
            NameOperation::Create(_) => "library-new-folder-title",
            NameOperation::Rename(_) => "library-rename",
        };
        let mut field = SearchField::named(l10n.t(key));
        if let NameOperation::Rename(path) = &operation {
            field.set(&folder_name(path, l10n));
        }
        let mut keyboard = Keyboard::new(store);
        keyboard.set_submit(l10n.t("action-save"));
        keyboard.visible = true;
        let mut this = Self { operation, field, keyboard, error: String::new(), screen };
        this.place(t);
        this
    }
    /// The keys and the field stay where they are when an error comes or goes:
    /// its line is above them.
    fn place(&mut self, t: &Theme) {
        let error = if self.error.is_empty() { 0 } else { t.text.detail.line + t.sizes.gap };
        self.keyboard.set_head(error + t.sizes.strip_h);
        self.keyboard.place(self.screen, t);
        self.field.place(self.keyboard.head(t).split_bottom(t.sizes.strip_h).0);
    }
    fn error_rect(&self, t: &Theme) -> Rect {
        Rect { h: t.text.detail.line, ..self.keyboard.head(t) }.inset_xy(t.mm(ERROR_SIDE_MM), 0)
    }
    pub(super) fn fail(&mut self, error: String, t: &Theme) {
        self.error = error;
        self.place(t);
    }
    pub(super) fn draw(&self, cx: &mut DrawCx) {
        self.keyboard.draw(cx);
        if !self.error.is_empty() {
            cx.label(&self.error, cx.theme.text.detail, INK, self.error_rect(cx.theme), HAlign::Left);
        }
        self.field.draw(cx, true, "");
    }
    pub(super) fn visual_state(&self) -> (KeyboardState, bool, String, String) {
        (self.keyboard.visual_state(), self.field.is_pressed(), self.field.value().to_owned(), self.error.clone())
    }
    pub(super) fn edit(&mut self, input: &TextInput, t: &Theme) -> Option<NameEvent> {
        match input {
            TextInput::Submit => return Some(NameEvent::Submit),
            TextInput::Dismiss => return Some(NameEvent::Close),
            _ if self.field.edit(input) && !self.error.is_empty() => self.fail(String::new(), t),
            _ => {}
        }
        None
    }
    pub(super) fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> Option<NameEvent> {
        let clear = !self.keyboard.is_listing() && self.field.on_gesture(g, t) == Some(SearchFieldEvent::Clear);
        match self.keyboard.on_gesture_inside(g, t) {
            Some(input) => self.edit(&input.or(clear.then_some(TextInput::Clear))?, t),
            None => matches!(g, Gesture::Tap(_)).then_some(NameEvent::Close),
        }
    }
}

/// The field with a long error, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    let store = Store::at(std::env::temp_dir().join("verso-no-store"));
    let operation = NameOperation::Rename("/books/A folder with a long name".into());
    let mut name = NameField::new(t, screen, operation, &store, l10n);
    name.fail("That name is already taken".into(), t);
    let (key, key_needed) = name.keyboard.submit_fit(text, l10n, t);
    let error = text.width(&name.error, t.text.detail.style).ceil() as i32;
    vec![
        Parts::new("NameField error", name.keyboard.rect(), []).title(name.error_rect(t), error),
        Parts::new("NameField keyboard submit key", name.keyboard.rect(), []).title(key, key_needed),
    ]
}
