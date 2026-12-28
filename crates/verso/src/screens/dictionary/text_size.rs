//! The lookup's text size, as Settings, Dictionaries, Text size sets it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextSize {
    /// The size chosen by hand, in points; None is the book's.
    pub fixed: Option<i32>,
    /// What the book's gives (`Typography::companion_pt`).
    pub automatic: i32,
}
impl TextSize {
    pub fn pt(self) -> i32 {
        self.fixed.unwrap_or(self.automatic)
    }
}
