//! What pages started on a thread and didn't see the end of: they closed, or
//! were built again, before it was done. The app says how it ended in their
//! place, over whatever shows then. Only the UI thread has pages, so the list
//! is that thread's own.
use std::cell::RefCell;

use crate::report::Building;
use crate::screens::EventCx;
use crate::screens::stats::Running;

#[derive(Default)]
struct Unheard {
    reports: Vec<Building>,
    resets: Running,
}

thread_local! {
    static UNHEARD: RefCell<Unheard> = RefCell::default();
}

/// A page that closes leaves its report here. (`try_with`: when the thread
/// itself ends there is nobody left to tell.)
pub(crate) fn leave_report(report: Building) {
    let _ = UNHEARD.try_with(|unheard| unheard.borrow_mut().reports.push(report));
}

/// The same for resets of the reading statistics.
pub(crate) fn leave_resets(resets: Running) {
    let _ = UNHEARD.try_with(|unheard| unheard.borrow_mut().resets.add(resets));
}

/// Whether something is still running.
pub(crate) fn any() -> bool {
    UNHEARD.with_borrow(|unheard| !unheard.reports.is_empty() || unheard.resets.any())
}

/// Says how those that ended did. Whether a reset did: what shows may have to be
/// read again (`Screen::stats_were_reset`).
pub(crate) fn tell(cx: &mut EventCx) -> bool {
    UNHEARD.with_borrow_mut(|unheard| {
        unheard.reports.retain(|report| {
            let ended = report.finished();
            let running = ended.is_none();
            if let Some(result) = ended {
                tell_report(result, cx);
            }
            running
        });
        unheard.resets.ended(cx)
    })
}

/// A toast with the name of the report, or that there is none.
pub(crate) fn tell_report(result: anyhow::Result<String>, cx: &mut EventCx) {
    match result {
        Ok(name) => cx.toast(cx.l10n.fmt("report-saved", &[("name", name.into())]), None),
        Err(e) => {
            log::error!("creating problem report: {e:#}");
            cx.toast_error(cx.l10n.t("report-failed"));
        }
    }
}
