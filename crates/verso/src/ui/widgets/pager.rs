//! Which page of some content shows, of how many. Swipes and page-turn buttons
//! go through it and stop at the first and the last page. Screens draw their own
//! arrows and count, most of them in the page's title (`page_header`).

use crate::platform::KeyAction;
use crate::ui::gesture::Direction;

pub struct Pager {
    pub page: usize,
    pub pages: usize,
    /// More pages are being laid out; the available pages remain navigable.
    pub incomplete: bool,
}

impl Pager {
    pub fn new(pages: usize) -> Self {
        Self { page: 0, pages: pages.max(1), incomplete: false }
    }

    pub fn set(&mut self, page: usize, pages: usize) {
        self.pages = pages.max(1);
        self.page = page.min(self.pages - 1);
    }

    /// Swipe left for the next page, right for the previous one.
    pub fn on_swipe(&mut self, dir: Direction) -> Option<usize> {
        match dir {
            Direction::Left => self.go(1),
            Direction::Right => self.go(-1),
            _ => None,
        }
    }

    /// A page-turn button: like a swipe.
    pub fn on_key(&mut self, key: KeyAction) -> Option<usize> {
        self.go(key.step())
    }

    fn go(&mut self, delta: isize) -> Option<usize> {
        self.page = self.page.checked_add_signed(delta).filter(|&p| p < self.pages)?;
        Some(self.page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swipes_stop_at_the_ends() {
        let mut p = Pager::new(3);
        assert_eq!(p.on_swipe(Direction::Right), None, "on the first page");
        assert_eq!((p.on_swipe(Direction::Left), p.on_swipe(Direction::Left)), (Some(1), Some(2)));
        assert_eq!(p.on_swipe(Direction::Left), None, "on the last page");
        assert_eq!(p.on_swipe(Direction::Up), None);
        assert_eq!(p.on_swipe(Direction::Right), Some(1));
    }
}
