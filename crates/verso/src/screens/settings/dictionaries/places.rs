//! Where the dictionaries of a pack from Get more are in Dictionaries, for the
//! pack's panel: in the list of the set for the pack's language if it is on
//! there, else in the Default one if it is on in that.
use crate::dictionary::languages::normalize_language;
use crate::dictionary::sets::{DEFAULT, Set};
use crate::screens::EventCx;
use crate::screens::settings::model::RowId;
use crate::screens::settings::{Env, SettingsScreen, dictionaries_of};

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

    /// Where the dictionary of `pack`, with words in `language`, is, and in
    /// which list.
    pub(in crate::screens::settings) fn of(&self, pack: &str, language: &str) -> (Place, SettingsScreen) {
        let shelf = self.0.borrow();
        let default = || dictionaries_of(None);
        if !shelf.loaded {
            return (Place::Unknown, default());
        }
        let from_pack = |item: &&Item| matches!(item, Item::Found(d) if shelf.pack(d).is_some_and(|p| p.id == pack));
        let Some(item) = shelf.items.iter().find(from_pack) else {
            // Just installed: the answer is on its way.
            return (if shelf.is_pending() { Place::Unknown } else { Place::Missing }, default());
        };
        let row = row_of(item.id());
        let on = |rank: Option<(usize, usize)>| rank.map(|(at, count)| Place::On { row, at, count });
        let own = set_for(&shelf.sets, language);
        let of_own = || own.map(|set| dictionaries_of(Some(&set.id))).unwrap_or_else(default);
        if let Some(place) = on(own.and_then(|set| rank_in(set, item.id()))) {
            return (place, of_own());
        }
        match on(shelf.rank(item.id())) {
            Some(place) => (place, default()),
            None => (Place::Off(row), of_own()),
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

/// The set for the books in `language`, as `Preferences::assign` takes it;
/// None is the Default one.
fn set_for<'a>(sets: &'a [Set], language: &str) -> Option<&'a Set> {
    let language = normalize_language(language);
    sets.iter().find(|set| set.languages.contains(&language))
}

/// The place of a dictionary among those that are on in `set`, and their
/// number.
fn rank_in(set: &Set, id: &str) -> Option<(usize, usize)> {
    let mut on = set.dictionaries.iter().filter(|d| !d.disabled);
    let count = on.clone().count();
    on.position(|d| d.id == id).map(|at| (at, count))
}
