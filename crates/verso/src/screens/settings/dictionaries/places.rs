//! Where the dictionaries of a pack from Get more are in Dictionaries, for the
//! pack's panel.
use crate::dictionary::sets::DEFAULT;
use crate::screens::EventCx;
use crate::screens::settings::Env;
use crate::screens::settings::model::RowId;

use super::row_of;
use super::shelf::{Item, Shared, Shelf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens::settings) enum Place {
    /// The list isn't read yet.
    Unknown,
    Missing,
    Off(RowId),
    /// The `at`th of the `count` that are on, from 0.
    On {
        row: RowId,
        at: usize,
        count: usize,
    },
}

impl Place {
    /// Its row in Dictionaries.
    pub(in crate::screens::settings) fn row(self) -> Option<RowId> {
        match self {
            Place::Off(row) | Place::On { row, .. } => Some(row),
            Place::Unknown | Place::Missing => None,
        }
    }
}

pub(in crate::screens::settings) struct Places(Shared);

impl Places {
    pub(in crate::screens::settings) fn new(env: Env) -> Self {
        Self(Shelf::new(env, DEFAULT, true))
    }

    pub(in crate::screens::settings) fn of(&self, pack: &str) -> Place {
        let shelf = self.0.borrow();
        if !shelf.loaded {
            return Place::Unknown;
        }
        let from_pack = |item: &&Item| matches!(item, Item::Found(d) if shelf.pack(d).is_some_and(|p| p.id == pack));
        let Some(item) = shelf.items.iter().find(from_pack) else {
            // Just installed: the answer is on its way.
            return if shelf.is_pending() { Place::Unknown } else { Place::Missing };
        };
        let row = row_of(item.id());
        match shelf.rank(item.id()) {
            Some((at, count)) => Place::On { row, at, count },
            None => Place::Off(row),
        }
    }

    pub(in crate::screens::settings) fn is_pending(&self) -> bool {
        self.0.borrow().is_pending()
    }

    /// Asks again if something changed since.
    pub(in crate::screens::settings) fn refresh(&self) {
        self.0.borrow_mut().refresh();
    }

    /// Takes the worker's answer. Whether one was awaited.
    pub(in crate::screens::settings) fn receive(&self, cx: &mut EventCx) -> bool {
        let mut shelf = self.0.borrow_mut();
        let pending = shelf.is_pending();
        shelf.on_background(cx);
        pending && !shelf.is_pending()
    }
}
