//! What is said when moving, deleting or marking several books and folders
//! stopped before all of it was done: how many were, which weren't, and why.
use super::*;
use crate::screens::question::{Title, WIDTHS_MM};

/// What was being done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Work {
    /// Ends at the first that can't be.
    Move,
    /// Tries them all.
    Delete,
    /// Marks finished, or not: ends at the first that can't be.
    Mark { finished: bool },
}

/// How far it came.
pub(super) struct Stopped {
    pub work: Work,
    pub done: usize,
    pub total: usize,
    /// What wasn't done, by its title, the one that failed first.
    pub left: Vec<String>,
    /// The folder the first of them went to all the same, without its data.
    pub went: Option<String>,
    /// More about what was done.
    pub also: Vec<String>,
    pub why: String,
}

/// The longest a title is in the text: the words around it matter more.
const TITLE_CHARS: usize = 48;

fn short(title: &str) -> String {
    let mut cut: String = title.chars().take(TITLE_CHARS).collect();
    if cut.len() < title.len() {
        cut.truncate(cut.trim_end().len());
        cut.push('…');
    }
    crate::gfx::isolate_bidi(&cut).into_owned()
}

/// The system's own reason alone, without its number and what the panel says
/// already: "Permission denied".
fn plain_reason(why: &str) -> &str {
    let Some((said, _)) = why.rsplit_once(" (os error ") else { return why };
    said.rsplit_once(": ").map_or(said, |(_, reason)| reason)
}

impl Stopped {
    /// "Moved 1 of 3".
    pub fn title(&self, l10n: L10n) -> String {
        let key = match self.work {
            Work::Move => "stopped-moved",
            Work::Delete => "stopped-deleted",
            Work::Mark { finished: true } => "stopped-marked-finished",
            Work::Mark { finished: false } => "stopped-marked-unfinished",
        };
        l10n.fmt(key, &[("done", self.done.into()), ("total", self.total.into())])
    }

    /// What wasn't done: the one that failed, and the other one by its title
    /// too, or how many more there are.
    fn text(&self, l10n: L10n) -> String {
        let Some((first, rest)) = self.left.split_first() else { return String::new() };
        let [one, two, more] = match self.work {
            Work::Move => ["stopped-move-one", "stopped-move-two", "stopped-move-more"],
            Work::Delete => ["stopped-delete-one", "stopped-delete-two", "stopped-delete-more"],
            Work::Mark { .. } => ["stopped-mark-one", "stopped-mark-two", "stopped-mark-more"],
        };
        let name = ("name", short(first).into());
        if let Some(folder) = &self.went {
            let went = l10n.fmt("stopped-move-without-data", &[name, ("folder", short(folder).into())]);
            let rest = (!rest.is_empty()).then(|| l10n.count("stopped-move-rest", rest.len()));
            return [Some(went), rest].into_iter().flatten().collect::<Vec<_>>().join(" ");
        }
        match rest {
            [] => l10n.fmt(one, &[name]),
            [other] => l10n.fmt(two, &[name, ("other", short(other).into())]),
            _ => l10n.fmt(more, &[name, ("count", rest.len().into())]),
        }
    }

    pub fn panel(&self, l10n: L10n) -> Question<()> {
        let ok = vec![(Icon::Check, l10n.t("common-ok").into_owned())];
        let soft: Vec<&str> = self.also.iter().map(String::as_str).chain([plain_reason(&self.why)]).collect();
        Question::new((), Title::plain(self.title(l10n)), self.text(l10n), ok)
            .sized(&WIDTHS_MM[1..], 0.0)
            .with_soft(soft.join("\n"))
    }
}

impl Books {
    /// What a book or folder at `path` is called.
    pub(super) fn title_at(&self, path: &std::path::Path) -> String {
        let book = self.index.books.iter().find(|book| book.path == path);
        book.map_or_else(|| collections::name(path), |book| book.metadata.title.clone())
    }
}

/// For `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let works = [Work::Move, Work::Delete, Work::Mark { finished: true }, Work::Mark { finished: false }];
    let titles = ["The Strange Case of Dr Jekyll and Mr Hyde", "Treasure Island", "Moby Dick"];
    let astray = Stopped {
        work: Work::Move,
        done: 188,
        total: 288,
        left: titles.map(str::to_owned).to_vec(),
        went: Some("Victorian classics".into()),
        also: Vec::new(),
        why: "No space left on device (os error 28)".into(),
    };
    let mut parts = astray.panel(l10n).fit_parts("Stopped", t, screen, side, text, l10n);
    for (work, count) in works.into_iter().flat_map(|work| [1, 2, 3].map(|count| (work, count))) {
        let stopped = Stopped {
            work,
            done: 188,
            total: 288,
            left: titles[..count].iter().map(|&title| title.to_owned()).collect(),
            went: None,
            also: vec![l10n.count("stopped-skipped", 12)],
            why: "No space left on device (os error 28)".into(),
        };
        parts.extend(stopped.panel(l10n).fit_parts("Stopped", t, screen, side, text, l10n));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reason_is_the_systems_own_words() {
        for (why, said) in [
            ("Couldn't move book: Permission denied (os error 13)", "Permission denied"),
            ("No space left on device (os error 28)", "No space left on device"),
            ("Store books are read-only", "Store books are read-only"),
        ] {
            assert_eq!(plain_reason(why), said);
        }
    }

    /// One is named, two are, and of more the first with how many there are.
    #[test]
    fn names_the_first_and_says_how_many_more() {
        let l10n = L10n::english();
        let said = |work, left: &[&str]| {
            let left = left.iter().map(|&title| title.to_owned()).collect();
            let stopped =
                Stopped { work, done: 1, total: 6, left, went: None, also: Vec::new(), why: "disk full".into() };
            let panel = stopped.panel(l10n);
            assert_eq!(panel.count(), 1);
            (panel.title(l10n), panel.text().to_owned())
        };
        for (work, left, title, text) in [
            (
                Work::Move,
                &["Moby Dick", "Treasure Island"][..],
                "Moved 1 of 6",
                "“Moby Dick” couldn’t be moved, so Verso stopped. It and “Treasure Island” are still where they were.",
            ),
            (
                Work::Move,
                &["Moby Dick"],
                "Moved 1 of 6",
                "“Moby Dick” couldn’t be moved, so Verso stopped. It is still where it was.",
            ),
            (
                Work::Move,
                &["Moby Dick", "a", "b", "c", "d"],
                "Moved 1 of 6",
                "“Moby Dick” couldn’t be moved, so Verso stopped. It and 4 more are still where they were.",
            ),
            (
                Work::Delete,
                &["Moby Dick", "a", "b"],
                "Deleted 1 of 6",
                "“Moby Dick” and 2 more couldn’t be deleted. They are still there.",
            ),
            (
                Work::Mark { finished: true },
                &["Moby Dick"],
                "Marked 1 of 6 as finished",
                "“Moby Dick” couldn’t be marked, so Verso stopped. It stays as it was.",
            ),
        ] {
            assert_eq!(said(work, left), (title.to_owned(), text.to_owned()));
        }
        // A book that did move isn't said to be where it was.
        let went = Stopped {
            work: Work::Move,
            done: 1,
            total: 3,
            left: vec!["Moby Dick".into(), "Treasure Island".into()],
            went: Some("Sea".into()),
            also: Vec::new(),
            why: String::new(),
        };
        assert_eq!(
            went.text(l10n),
            "“Moby Dick” is in “Sea” now, but not all of its KOReader data could follow, so Verso stopped. \
             1 more is still where it was."
        );
    }
}
