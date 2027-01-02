//! The English wording of each formatter, byte for byte, and Ukrainian where
//! its grammar differs: plurals, dates and the decimal comma.

use super::*;
use crate::clock::LocalTime;
use crate::i18n::locale;
use crate::library::language::DETECTOR_VERSION;

fn en() -> L10n {
    L10n::english()
}

fn uk() -> L10n {
    locale("uk")
}

fn at(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> LocalDateTime {
    LocalDateTime { year, month, day, time: LocalTime { hour, minute }, second: 0 }
}

#[test]
fn says_when_relative_to_now() {
    let now = at(2026, 3, 1, 10, 0);
    let new_year = at(2026, 1, 1, 0, 1);
    for (l10n, dt, now, since_text, ago_text) in [
        (en(), at(2026, 3, 1, 9, 5), now, "today at 09:05", "today"),
        (en(), at(2026, 2, 28, 23, 59), now, "yesterday at 23:59", "yesterday"),
        (en(), at(2026, 2, 27, 8, 0), now, "27 Feb", "2 days ago"),
        (en(), at(2026, 2, 26, 8, 0), now, "26 Feb", "3 days ago"),
        (en(), at(2025, 12, 31, 8, 0), new_year, "yesterday at 08:00", "yesterday"),
        (en(), at(2026, 2, 22, 8, 0), now, "22 Feb", "7 days ago"),
        (en(), at(2026, 2, 21, 8, 0), now, "21 Feb", "21 Feb"),
        (en(), at(2025, 11, 3, 8, 0), now, "3 Nov 2025", "3 Nov 2025"),
        // A time ahead of the clock (it was set back) shows its date.
        (en(), at(2026, 3, 4, 8, 0), now, "4 Mar", "4 Mar"),
        (uk(), at(2026, 3, 1, 9, 5), now, "сьогодні о 09:05", "сьогодні"),
        (uk(), at(2026, 2, 26, 8, 0), now, "26 лют", "3 дні тому"),
        (uk(), at(2025, 11, 3, 8, 0), now, "3 лис 2025", "3 лис 2025"),
    ] {
        assert_eq!(since(dt, now, l10n), since_text, "{l10n:?} {dt:?}");
        assert_eq!(ago(dt, now, l10n), ago_text, "{l10n:?} {dt:?}");
    }
    assert_eq!(date(at(2026, 11, 23, 8, 0), en()), "23 Nov 2026");
    assert_eq!(date(at(2026, 5, 1, 8, 0), uk()), "1 тра 2026");
}

#[test]
fn counts_take_each_plural_form() {
    let authors = |n| browse_counted(Browse::Authors, n, uk());
    let days = |n| uk().count("clock-ago-days", n);
    let pages = |n| uk().count("reader-bar-pages-left", n);
    for (n, author, day, page) in [
        (1, "1 автор", "1 день тому", "1 сторінка до кінця"),
        (2, "2 автори", "2 дні тому", "2 сторінки до кінця"),
        (5, "5 авторів", "5 днів тому", "5 сторінок до кінця"),
        (11, "11 авторів", "11 днів тому", "11 сторінок до кінця"),
        (21, "21 автор", "21 день тому", "21 сторінка до кінця"),
    ] {
        assert_eq!((authors(n), days(n), pages(n)), (author.to_owned(), day.to_owned(), page.to_owned()), "{n}");
    }
    assert_eq!(browse_counted(Browse::Authors, 3, en()), "3 authors");
    assert_eq!(browse_counted(Browse::Series, 1, en()), "1 series");
}

#[test]
fn decimals_use_the_languages_separator() {
    for (bytes, english, ukrainian) in
        [(6_095_497, "6.1 MB", "6,1 МБ"), (94, "0.1 MB", "0,1 МБ"), (2_400_000_000, "2.4 GB", "2,4 ГБ")]
    {
        assert_eq!((file_size(bytes, en()), file_size(bytes, uk())), (english.to_owned(), ukrainian.to_owned()));
    }
    assert_eq!(decimal(12.345, 2, uk()), "12,35");
    let rough = [7_860_000, 9_960_000, 14_400_000, 2_400_000_000].map(|bytes| rough_size(bytes, uk()));
    assert_eq!(rough, ["7,9 МБ", "10 МБ", "14 МБ", "2,4 ГБ"]);
}

#[test]
fn durations_read_naturally() {
    for (seconds, english) in [
        (0.0, "< 1 min"),
        (29.0, "< 1 min"),
        (31.0, "1 min"),
        (12.0 * 60.0, "12 min"),
        (59.0 * 60.0 + 40.0, "1 h"),
        (65.0 * 60.0, "1 h 5 min"),
        (320.0 * 60.0, "5 h 20 min"),
    ] {
        assert_eq!(duration(seconds, en()), english, "{seconds}");
    }
    assert_eq!(duration(65.0 * 60.0, uk()), "1 год 5 хв");
}

#[test]
fn an_update_from_a_file_says_so_instead_of_its_size() {
    let dir = tempfile::tempdir().unwrap();
    let mut status = crate::store::Store::at(dir.path().join("data")).updates().status();
    status.file = Some(crate::screens::update::sample_file(&[], &[], &[]));
    let device = crate::platform::device_name();
    assert_eq!(
        update_status_note(&status, |_| String::new(), en()),
        format!("Verso 10.12.3 is ready to install from a file on your {device}.")
    );
    status.file = Some(crate::screens::update::sample_file(&[], &[("fonts", "fonts.tar.gz")], &[]));
    assert_eq!(
        update_status_note(&status, |_| String::new(), en()),
        format!("Verso 10.12.3 is on your {device}, but needs more files before it can install.")
    );
}

#[test]
fn update_failures_have_a_heading_and_plain_words() {
    use FetchError as F;
    use verso_update::check::Refusal;
    let v = |s: &str| s.parse::<verso_update::Version>().unwrap();
    let stale = Refusal::Stale { offered: v("0.1.0"), seen: v("0.2.0") };
    for (error, title, plain) in [
        (
            DownloadError::Check(CheckError::WifiOff),
            "Wi-Fi is off",
            "Turn on Wi-Fi in Settings → General → Wi-Fi, then try again.",
        ),
        (
            DownloadError::Check(CheckError::NotConnected),
            "Wi-Fi isn’t connected",
            "Wi-Fi is on but hasn’t joined a network yet. Try again in a moment.",
        ),
        (
            DownloadError::Check(CheckError::NoConnection),
            "Couldn’t connect to Wi-Fi",
            "Couldn’t connect to Wi-Fi. Check that a saved network is in range.",
        ),
        (
            DownloadError::Check(CheckError::Fetch(F::Tls("expired".into()))),
            "Couldn’t connect securely",
            "Couldn’t connect securely. Check the Kindle’s date and time.",
        ),
        (
            DownloadError::Check(CheckError::Fetch(F::Timeout)),
            "Couldn’t reach the update server",
            "The update server took too long to answer.",
        ),
        (
            DownloadError::Check(CheckError::Release(ReleaseError::Manifest("bad".into()))),
            "The update failed verification",
            "The release information was damaged, so nothing was downloaded. Try again later.",
        ),
        (
            DownloadError::Check(CheckError::Release(ReleaseError::BadSignature)),
            "The update failed verification",
            "The release’s signature isn’t right, so nothing was downloaded.",
        ),
        (
            DownloadError::Check(CheckError::Refused(stale)),
            "This update can’t be installed",
            "The server offered an older release than before, so it was ignored.",
        ),
        (
            DownloadError::Check(CheckError::Unread),
            "Couldn’t read the update records",
            "Couldn’t read the update records. Try again in a minute.",
        ),
        (
            DownloadError::LowBattery(12),
            "The battery is low",
            "The battery is at 12%. Charge it to 20% or plug in a charger to update.",
        ),
        (
            DownloadError::NotEnoughSpace { needed: 2_000_000, free: 1_999_999 },
            "Not enough space",
            "The update needs 0.1 MB more space on the Kindle. Remove some books and try again.",
        ),
        (
            DownloadError::DiskFull,
            "Not enough space",
            "The Kindle’s storage filled up during the download. Remove some books and try again.",
        ),
        (DownloadError::UpToDate, "Already up to date", "The newest version is already installed."),
        (
            DownloadError::ReleaseChanged(v("0.5.0")),
            "A newer version came out",
            "Version 0.5.0 came out in the meantime. Update again to get it.",
        ),
        (
            DownloadError::Module(ModuleRefusal::UpdateFirst),
            "Update the app first",
            "This download needs the newest version of the app. Update it, then try again.",
        ),
        (DownloadError::Module(ModuleRefusal::Installed), "Already installed", "This download is already installed."),
        (DownloadError::Module(ModuleRefusal::Unknown), "Not available", "This download isn’t offered any more."),
        (DownloadError::NotInstalled, "Already removed", "This download isn’t installed."),
        (
            DownloadError::Network(F::Timeout),
            "The download stopped",
            "The download was interrupted. Try again to continue it.",
        ),
        (
            DownloadError::Damaged("hash".into()),
            "The update failed verification",
            "The downloaded update was damaged, so nothing was changed. Try again later.",
        ),
        (
            DownloadError::Storage("io".into()),
            "Couldn’t save the update",
            "Couldn’t save the update on the Kindle’s storage.",
        ),
        (DownloadError::Cancelled, "Update cancelled", "Update cancelled."),
    ] {
        assert_eq!(
            (download_error_title(&error, en()), download_error_plain(&error, en())),
            (title.into(), plain.into())
        );
    }
    // What a check saved, under Updates.
    for (failure, plain) in [
        (CheckFailure::WifiOff, "Wi-Fi is off. Turn it on to check."),
        (CheckFailure::NotConnected, "Wi-Fi hasn’t connected to a network yet."),
        (CheckFailure::NoConnection, "Couldn’t connect to Wi-Fi. Check that a saved network is in range."),
        (CheckFailure::Timeout, "The update server took too long to answer."),
        (CheckFailure::Unreachable, "Couldn’t reach the update server. Is the network online?"),
        (CheckFailure::Tls, "Couldn’t connect securely. Check the Kindle’s date and time."),
        (CheckFailure::NotFound, "No release was found on the update server."),
        (CheckFailure::Status(503), "The update server had a problem (error 503)."),
        (CheckFailure::TooLarge, "The update server sent an unexpectedly large file."),
        (CheckFailure::Insecure, "The update address isn’t secure (HTTPS)."),
        (CheckFailure::Download, "Couldn’t download the release information."),
        (CheckFailure::NoKeys, "This build has no release keys, so it can’t check."),
        (CheckFailure::NeedsNewer, "This release needs a newer version first. Install it by hand."),
        (CheckFailure::Manifest, "The release information is damaged."),
        (CheckFailure::Unsigned, "The release’s signature isn’t right, so it was ignored."),
        (CheckFailure::Stale, "The server offered an older release than before, so it was ignored."),
        (CheckFailure::Unread, "Couldn’t read the update records. Try again in a minute."),
        (CheckFailure::Unknown, "The last check failed."),
    ] {
        assert_eq!(check_failure(failure, en()), plain, "{failure:?}");
    }
    for (reason, text) in [
        (Reason::Requested, None),
        (Reason::Exit(3), Some("It stopped with error 3 while starting.")),
        (Reason::Signal(6), Some("It stopped on an internal error while starting.")),
        (Reason::Signal(11), Some("It crashed while starting (signal 11).")),
        (Reason::Hang, Some("It didn’t open within two minutes.")),
        (Reason::Interrupted, Some("It was interrupted twice while starting, for example by a restart.")),
        (Reason::Install, Some("Its files couldn’t be put in place.")),
        (Reason::Other("odd".into()), Some("The launcher gave the reason “odd”.")),
    ] {
        assert_eq!(rollback_reason(&reason, en()).as_deref(), text);
    }
}

#[test]
fn online_errors_name_the_service() {
    use FetchError as F;
    for (error, title, plain) in [
        (OnlineError::WifiOff, "Wi-Fi is off", "Turn it on in quick settings or in Kindle settings, then retry."),
        (OnlineError::Connecting, "Wi-Fi is still connecting", "Try again in a moment."),
        (OnlineError::NoConnection, "Couldn’t connect to Wi-Fi", "Check that a saved network is in range, then retry."),
        (
            OnlineError::Fetch(F::Tls("expired".into())),
            "Couldn’t make a secure connection",
            "Check that the Kindle’s date and time are right, then retry.",
        ),
        (OnlineError::Fetch(F::Timeout), "Wikipedia took too long to answer", "The connection may be slow."),
        (
            OnlineError::Fetch(F::Unreachable("dns".into())),
            "Couldn’t reach Wikipedia",
            "This network may have no internet access.",
        ),
        (
            OnlineError::Fetch(F::Status(429)),
            "Wikipedia is busy",
            "Too many requests from this network. Wait a minute, then retry.",
        ),
        (OnlineError::Fetch(F::Status(503)), "Wikipedia had a problem", "It answered with error 503. Try again later."),
        (OnlineError::Fetch(F::TooLarge(1)), "Wikipedia had a problem", "The answer is too large to show."),
        (OnlineError::Refused("bad".into()), "Wikipedia had a problem", "It answered “bad”. Try again later."),
        (OnlineError::Unreadable, "Wikipedia had a problem", "The answer couldn’t be read."),
        (
            OnlineError::Unauthorized,
            "Wikipedia rejected the API key",
            "Check your DeepL API key in Settings → Reading → Dictionaries → Translate with, or paste it in Wi-Fi transfer.",
        ),
        (
            OnlineError::QuotaExceeded,
            "Wikipedia quota exceeded",
            "You’ve reached your monthly character limit. Switch to Google in Settings, or try again later.",
        ),
        (OnlineError::NoArticle, "No article found", "It may have been moved or deleted."),
        (OnlineError::QueryTooLong, "Too long to look up", "Look up a few words at a time."),
        (OnlineError::TextTooLong, "Too long to translate", "Select up to 4,000 characters at a time."),
        (OnlineError::SameLanguage, "Both languages are the same", "Choose another language."),
    ] {
        assert_eq!(online_error_title(&error, "Wikipedia", en()), title, "{error:?}");
        assert_eq!(online_error_plain(&error, en()), plain, "{error:?}");
    }
}

#[test]
fn book_details_show_the_detected_and_tagged_language() {
    let german = DetectedLanguage { code: "de".into(), reliable: true, version: DETECTOR_VERSION };
    let unsure = DetectedLanguage { reliable: false, ..german.clone() };
    for (tag, detected, expected) in [
        ("en", Some(&german), "German (detected; tagged: English)"),
        ("", Some(&german), "German (detected)"),
        ("de-DE", Some(&german), "German"),
        ("en", Some(&unsure), "English"),
        ("x-klingon", Some(&german), "German (detected; tagged: x-klingon)"),
        ("x-klingon", None, "x-klingon"),
        ("", None, "Unknown"),
    ] {
        assert_eq!(language_describe(tag, detected, en()), expected, "{tag} {detected:?}");
    }
    assert_eq!(language_describe("en", Some(&german), uk()), "німецька (визначено; у файлі: англійська)");
}

#[test]
fn language_names_read_inside_a_sentence_and_labels_start_with_a_capital() {
    // en.ftl names every language as the table does, so English is unchanged.
    for (code, name) in crate::dictionary::languages::all_languages() {
        assert_eq!(language_name(code, en()), name, "{code}");
    }
    assert_eq!((language_name("de", uk()), language_label("de", uk())), ("німецька".into(), "Німецька".into()));
    assert_eq!(language_label("x-klingon", uk()), "x-klingon", "an unknown code stays itself");
}

#[test]
fn series_label_isolates_rtl_series() {
    let m = |series: &str, index: &str| Metadata {
        series: series.into(),
        series_index: index.into(),
        ..Default::default()
    };
    for (meta, expected) in [
        (m("Mistborn", "3"), Some("Mistborn · Book 3")),
        (m("الثلاثية", ""), Some("الثلاثية")),
        (m("الثلاثية", "1"), Some("\u{2068}الثلاثية\u{2069} · Book 1")),
        (m("", "1"), None),
    ] {
        assert_eq!(series_label(&meta, en()).as_deref(), expected);
    }
}

#[test]
fn every_sort_has_its_own_name() {
    for (sort, label) in [
        (Sort::Title, "Title"),
        (Sort::Author, "Author"),
        (Sort::Series, "Series"),
        (Sort::RecentlyRead, "Recently read"),
        (Sort::RecentlyAdded, "Recently added"),
    ] {
        assert_eq!(sort_label(sort, en()), label);
    }
}

#[test]
fn a_failed_switch_names_the_switch() {
    for (error, text) in [
        (NetError::WifiOff, "Couldn’t turn Wi-Fi off"),
        (NetError::WifiOn, "Couldn’t turn Wi-Fi on"),
        (NetError::BluetoothSwitch, "Couldn’t switch Bluetooth"),
        (NetError::BluetoothOn, "Couldn’t turn Bluetooth on"),
        (NetError::BluetoothOff, "Couldn’t turn Bluetooth off"),
        (NetError::WifiOrSsh, "Couldn’t switch Wi-Fi or SSH"),
        (NetError::SshStopWifiLeftOn, "Couldn’t stop SSH. Wi-Fi left on."),
        (NetError::SshStart, "Couldn’t start SSH"),
        (NetError::SshStop, "Couldn’t stop SSH"),
    ] {
        assert_eq!(net_error(error, en()), text);
    }
}
