//! The bottom bar's four places, on Home, Library and Stats, Back over them, and
//! the Stats button's label: today's reading against the daily goal.
//!
//! The label is read from `stats/summary.json` alone, never from the year
//! files. Pages read it again when they come back (from a book, another
//! screen or sleep): the summary changes only while a book is open, and it
//! stops counting at midnight.

use std::path::Path;

use crate::geom::Rect;
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::page_layout::{BarItem, PageLayout};
use crate::screens::stats::{grouped, short_mins};
use crate::stats::aggregate::{Goal, Measure};
use crate::stats::store::StatsSummary;
use crate::stats::{Day, Totals};
use crate::store::{Settings, Store};
use crate::ui::theme::Theme;
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::{BottomBar, NavButton, Tile};

/// Back's width beside others.
const BACK_W_MM: f32 = 16.6;

/// A button of the bottom bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Home,
    Library,
    Search,
    Stats,
}

impl Place {
    pub const ALL: [Place; 4] = [Place::Home, Place::Library, Place::Search, Place::Stats];

    pub fn index(self) -> usize {
        self as usize
    }
}

/// The bar with `open` white and today's reading on the Stats button.
pub fn bar(open: Place, store: &Store) -> BottomBar {
    let l10n = store.l10n();
    let button = |icon, key: &str| NavButton::new(icon, vec![l10n.t(key).into_owned()]);
    let mut stats = button(Icon::BarChart, "home-card-stats-short");
    stats.labels = stats_labels(store);
    let places = [
        button(Icon::Home, "home-title"),
        button(Icon::Library, "home-card-library"),
        button(Icon::Search, "library-search-title"),
        stats,
    ];
    BottomBar::new(places, Some(open.index()))
}

/// Reads today's reading again for the Stats button. Whether it changed.
pub fn reload_stats(bar: &mut BottomBar, store: &Store) -> bool {
    let labels = stats_labels(store);
    let shown = &mut bar.buttons[Place::Stats.index()].labels;
    let changed = *shown != labels;
    *shown = labels;
    changed
}

/// Back in the bottom bar's upper row: on the hand's side of what shares the
/// row with it, or as wide as the row.
pub struct BackButton {
    pub tile: Tile,
    wide: bool,
}

impl BackButton {
    pub fn new(l10n: L10n) -> Self {
        Self { tile: Self::tile(false, l10n), wide: false }
    }

    fn tile(wide: bool, l10n: L10n) -> Tile {
        let tile = if wide { Tile::wide } else { Tile::new };
        tile(Icon::ArrowLeft, l10n.t("library-back"))
    }

    /// Places it in `row`, which others share when `beside`. Where they go.
    pub fn place(&mut self, row: Rect, beside: bool, hand: Side, t: &Theme, l10n: L10n) -> Rect {
        if self.wide == beside {
            self.wide = !beside;
            self.tile = Self::tile(self.wide, l10n);
        }
        if !beside {
            self.tile.place(row);
            return Rect::default();
        }
        let (w, gap) = (t.mm(BACK_W_MM), t.sizes.gap);
        let (back, rest) = match hand {
            Side::Right => {
                let (back, rest) = row.split_right(w);
                (back, Rect { w: (rest.w - gap).max(0), ..rest })
            }
            Side::Left => {
                let (back, rest) = row.split_left(w);
                (back, Rect { x: rest.x + gap, w: (rest.w - gap).max(0), ..rest })
            }
        };
        self.tile.place(back);
        rest
    }
}

/// Whether the status bar's time is in 12 hours: for a reader whose bars in a
/// book show it so, else it is in 24, as in the Top Drawer.
pub fn twelve_hours(layout: &PageLayout) -> bool {
    layout.shows(BarItem::Clock12) && !layout.shows(BarItem::Clock24)
}

/// `twelve_hours` by the store's settings.
pub fn twelve_hour_clock(store: &Store) -> bool {
    twelve_hours(&store.settings().page_layout)
}

fn stats_labels(store: &Store) -> Vec<String> {
    let root = store.root();
    labels_at(&root, &store.settings(), Day::today(), store.l10n())
}

fn labels_at(root: &Path, settings: &Settings, today: Option<Day>, l10n: L10n) -> Vec<String> {
    let goal = Goal::from_settings(settings);
    let forms = if settings.home_reading_stats && goal.target > 0 {
        read_today(crate::stats::store::read_summary(root).as_ref(), goal, today).map(|done| forms(done, goal, l10n))
    } else {
        None
    };
    forms.unwrap_or_else(|| vec![l10n.t("home-card-stats-short").into_owned()])
}

/// What was read `today` in the goal's measure. A summary of an earlier day
/// counts for nothing. None when it isn't known: a summary from before pages
/// were kept, for a goal in pages.
fn read_today(summary: Option<&StatsSummary>, goal: Goal, today: Option<Day>) -> Option<u64> {
    let Some(summary) = summary.filter(|s| today.is_some() && Day::parse(&s.date) == today) else {
        return Some(0);
    };
    if goal.measure == Measure::Pages && summary.today_pages.is_none() && summary.today_secs > 0 {
        return None;
    }
    let totals = Totals { secs: summary.today_secs, pages: summary.today_pages.unwrap_or(0), ..Default::default() };
    Some(goal.measure.amount(&totals))
}

/// `done` of `goal`, longest form first, for `first_fitting`: "24 of 30 min",
/// "24m/30m", "80%". Every goal the app allows fits the button in one of
/// them (see the test).
fn forms(done: u64, goal: Goal, l10n: L10n) -> Vec<String> {
    if done >= goal.target {
        return vec![l10n.t("stats-goal-met").into_owned(), "100%".into()];
    }
    let of =
        |done: &str, target: &str| l10n.fmt("pager-counter", &[("current", done.into()), ("total", target.into())]);
    let slash = |done: &str, target: &str| {
        l10n.fmt("home-stats-goal-min-short", &[("done", done.into()), ("goal", target.into())])
    };
    let mut forms = match goal.measure {
        Measure::Time => {
            let (short_done, short_goal) = (short_mins(done, l10n), short_mins(goal.target, l10n));
            let full = if goal.target < 60 {
                l10n.fmt("nav-goal-min", &[("done", done.into()), ("goal", goal.target.into())])
            } else {
                of(&short_done, &short_goal)
            };
            vec![full, slash(&short_done, &short_goal)]
        }
        Measure::Pages => {
            let (done, target) = (grouped(done, l10n), grouped(goal.target, l10n));
            // The noun follows the goal: "1 of 50 pages".
            let full = l10n.fmt(
                "nav-goal-pages",
                &[("count", goal.target.into()), ("done", done.as_str().into()), ("goal", target.as_str().into())],
            );
            vec![full, of(&done, &target), slash(&done, &target)]
        }
    };
    // Never 100% before the goal is met.
    forms.push(format!("{}%", done * 100 / goal.target));
    forms
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::TextRenderer;
    use crate::store::{GoalKind, MAX_DAILY_GOAL_MINS, MAX_DAILY_GOAL_PAGES};
    use crate::ui::widgets::first_fitting;

    fn goal(measure: Measure, target: u64) -> Goal {
        Goal { measure, target }
    }

    #[test]
    fn labels_say_todays_reading() {
        let l10n = L10n::default();
        let time = |done, target| forms(done, goal(Measure::Time, target), l10n);
        let pages = |done, target| forms(done, goal(Measure::Pages, target), l10n);
        assert_eq!(time(24, 30), ["24 of 30 min", "24m/30m", "80%"]);
        assert_eq!(time(0, 30)[0], "0 of 30 min");
        assert_eq!(time(280, 285), ["4h 40m of 4h 45m", "4h 40m/4h 45m", "98%"]);
        assert_eq!(pages(444, 1000), ["444 of 1,000 pages", "444 of 1,000", "444/1,000", "44%"]);
        assert_eq!(pages(999, 1000).last().unwrap(), "99%");
        assert_eq!(time(30, 30)[0], "Goal met");
        assert_eq!(pages(1200, 1000)[0], "Goal met");
    }

    #[test]
    fn the_label_needs_a_goal_the_setting_and_today() {
        let dir = tempfile::tempdir().unwrap();
        let folder = crate::stats::store::dir(dir.path());
        std::fs::create_dir_all(&folder).unwrap();
        let l10n = L10n::default();
        let today = Day::parse("2026-07-29");
        let mut settings = Settings { daily_reading_goal_mins: 30, ..Settings::default() };
        let label = |s: &Settings| labels_at(dir.path(), s, today, l10n).swap_remove(0);
        assert_eq!(label(&settings), "0 of 30 min", "nothing read yet");
        let mut summary =
            StatsSummary { version: 1, date: "2026-07-29".into(), today_secs: 24 * 60, ..StatsSummary::default() };
        let write = |s: &StatsSummary| {
            std::fs::write(folder.join("summary.json"), serde_json::to_vec(s).unwrap()).unwrap();
        };
        write(&summary);
        assert_eq!(label(&settings), "24 of 30 min");
        settings.daily_goal_kind = GoalKind::Pages;
        assert_eq!(label(&settings), "Stats", "no goal in pages");
        settings.daily_reading_goal_pages = 50;
        assert_eq!(label(&settings), "Stats", "a summary from before pages were kept");
        summary.today_pages = Some(12);
        write(&summary);
        assert_eq!(label(&settings), "12 of 50 pages");
        settings.home_reading_stats = false;
        assert_eq!(label(&settings), "Stats");
        settings.home_reading_stats = true;
        summary.date = "2026-07-28".into();
        write(&summary);
        assert_eq!(label(&settings), "0 of 50 pages", "yesterday's reading");
    }

    /// Every goal the app allows, with every amount that is as wide as any,
    /// in every language: one of the forms fits, and the first that does is
    /// the one shown.
    #[test]
    fn every_goal_fits_the_button_in_every_language() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().to_owned());
        let t = Theme::for_dpi(300);
        let mut bar = bar(Place::Home, &store);
        bar.place(Rect::new(0, 0, 1236, 1648), false, &t);
        let room = bar.label_width(&t);
        assert_eq!(room, 263);
        let style = t.text.nav_label.style;
        let mut text = TextRenderer::new();
        // The picker's steps and its ends; amounts that show every number of
        // digits, and the last ones before the goal.
        let mins = (15..=u64::from(MAX_DAILY_GOAL_MINS)).step_by(15).map(|g| goal(Measure::Time, g));
        let pages = (1..=u64::from(MAX_DAILY_GOAL_PAGES)).filter(|g| *g < 10 || g % 10 == 0);
        let goals: Vec<Goal> = mins.chain(pages.map(|g| goal(Measure::Pages, g))).collect();
        for &l10n in crate::i18n::locales() {
            for &goal in &goals {
                let amounts = [0, 1, 8, 44, 88, 284, 440, 444, 888, goal.target / 2, goal.target - 1, goal.target];
                for done in amounts.into_iter().filter(|d| *d <= goal.target) {
                    let forms = forms(done, goal, l10n);
                    let first = forms.iter().find(|f| text.width(f, style) <= room as f32);
                    let first = first.unwrap_or_else(|| panic!("{}: none of {forms:?} fits", l10n.code()));
                    assert_eq!(first_fitting(&mut text, &forms, style, room), first);
                    if l10n.code() == "en" {
                        assert_eq!(first, &forms[0], "English has room for the full form");
                    }
                }
            }
            for key in ["home-title", "home-card-library", "library-search-title", "home-card-stats-short"] {
                let label = l10n.t(key);
                assert!(text.width(&label, style) <= room as f32, "{}: {label}", l10n.code());
            }
        }
    }
}
