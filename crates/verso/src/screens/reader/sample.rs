//! A book that isn't there: the values the page bars show under Settings → Text
//! and Layout while no book is open.
use std::sync::OnceLock;

use crate::clock::LocalTime;
use crate::document::{PageMap, PageMapEntry, Position, TocEntry};
use crate::i18n::L10n;
use crate::platform::Battery;
use crate::reader::bars::BarData;

pub(crate) fn sample_toc() -> Vec<TocEntry> {
    [
        ("The Lighthouse Keeper", 4),
        ("Low Tide", 58),
        ("The Letters", 121),
        ("Storm Season", 196),
        ("The Long Way Home", 268),
    ]
    .into_iter()
    .map(|(title, page)| TocEntry { title: title.into(), level: 1, page, position: Position::default(), y: None })
    .collect()
}

fn sample_page_map() -> &'static PageMap {
    static MAP: OnceLock<PageMap> = OnceLock::new();
    MAP.get_or_init(|| PageMap {
        entries: vec![
            PageMapEntry { label: "1".into(), page: 0 },
            PageMapEntry { label: "10".into(), page: 11 },
            PageMapEntry { label: "310".into(), page: 339 },
        ],
    })
}

pub(crate) fn sample_data(toc: &[TocEntry], l10n: L10n) -> BarData<'_> {
    BarData {
        toc,
        title: "A Summer by the Sea",
        author: "Ada Lovelace",
        page: 11,
        pages: 340,
        progress: 400,
        page_map: Some(sample_page_map()),
        clock: Some(LocalTime { hour: 9, minute: 41 }),
        battery: Some(Battery { percent: 80, charging: false }),
        l10n,
        ..BarData::default()
    }
}
