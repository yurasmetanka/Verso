### Verso UI Localization (English)
### To add a new language, copy this file to `crates/verso/locales/<code>.ftl`,
### set `locale-name` to its autonym, and translate the messages.
### TRANSLATING.md at the top of the repository explains the details.

## Locale Metadata

locale-name = English
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = .

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Cancel
# On the keyboard: closes it.
action-done = Done
action-ok = OK
action-save = Save
common-cancel = Cancel
common-close = Close
# A button that shows more about it.
common-details = Details
common-ok = OK
common-try-again = Try again
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Off
# The same for one that is on.
switch-on = On

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = Jan
month-short-2 = Feb
month-short-3 = Mar
month-short-4 = Apr
month-short-5 = May
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Aug
month-short-9 = Sep
month-short-10 = Oct
month-short-11 = Nov
month-short-12 = Dec
# The name of a month alone or before the year: “January 2026”.
month-long-1 = January
month-long-2 = February
month-long-3 = March
month-long-4 = April
month-long-5 = May
month-long-6 = June
month-long-7 = July
month-long-8 = August
month-long-9 = September
month-long-10 = October
month-long-11 = November
month-long-12 = December
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = January
month-genitive-2 = February
month-genitive-3 = March
month-genitive-4 = April
month-genitive-5 = May
month-genitive-6 = June
month-genitive-7 = July
month-genitive-8 = August
month-genitive-9 = September
month-genitive-10 = October
month-genitive-11 = November
month-genitive-12 = December
date-release = { $day } { $month } { $year }
clock-date = { $day } { $month } { $year }
clock-date-short = { $day } { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } AM
clock-pm = { $time } PM
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = today at { $time }
clock-since-yesterday = yesterday at { $time }
clock-since-month-day = { $day } { $month }
clock-since-date = { $day } { $month } { $year }
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = today
clock-ago-yesterday = yesterday
clock-ago-days =
    { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }

## Shared Formatting: Durations, Sizes & Domain Labels

# Lengths of time, here and to duration-hours-min. Very little room: use the shortest usual form.
duration-under-min = < 1 min
duration-min = { $minutes } min
duration-hours = { $hours } h
duration-hours-min = { $hours } h { $minutes } min
# How two things of a list are joined: “time left, pages left”. $first can be several,
# joined already. For the last two parts of a sentence there is library-list-and.
list-comma = { $first }, { $next }
# A size: “1.2 GB”.
size-gb = { $value } GB
size-mb = { $value } MB
# A series and the book’s number in it.
book-series-number = { $series } · Book { $number }
# How the library is grouped: names of lists, here and to browse-status.
browse-folders = Folders
browse-all-books = All books
browse-authors = Authors
browse-series = Series
browse-genres = Genres
browse-status = Status
browse-count-folders =
    { $count ->
        [one] { $count } folder
       *[other] { $count } folders
    }
browse-count-books =
    { $count ->
        [one] { $count } book
       *[other] { $count } books
    }
browse-count-authors =
    { $count ->
        [one] { $count } author
       *[other] { $count } authors
    }
browse-count-series =
    { $count ->
        [one] { $count } series
       *[other] { $count } series
    }
browse-count-genres =
    { $count ->
        [one] { $count } genre
       *[other] { $count } genres
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Reading
status-not-started = Not started
status-finished = Finished
status-gave-up = Gave up
library-unknown-author = Unknown author
# A group of the books that have no series.
library-not-in-a-series = Not in a series
# In place of a book’s language.
library-language-unknown = Unknown
library-language-detected = { $language } (detected)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (detected; tagged: { $tagged })
language-name-af = Afrikaans
language-name-ak = Akan
language-name-sq = Albanian
language-name-am = Amharic
language-name-ar = Arabic
language-name-hy = Armenian
language-name-az = Azerbaijani
language-name-eu = Basque
language-name-be = Belarusian
language-name-bn = Bengali
language-name-bs = Bosnian
language-name-br = Breton
language-name-bg = Bulgarian
language-name-my = Burmese
language-name-ca = Catalan
language-name-zh = Chinese
language-name-hr = Croatian
language-name-cs = Czech
language-name-da = Danish
language-name-nl = Dutch
language-name-en = English
language-name-eo = Esperanto
language-name-et = Estonian
language-name-fo = Faroese
language-name-fi = Finnish
language-name-fr = French
language-name-fy = Frisian
language-name-gl = Galician
language-name-ka = Georgian
language-name-de = German
language-name-el = Greek
language-name-gu = Gujarati
language-name-he = Hebrew
language-name-hi = Hindi
language-name-hu = Hungarian
language-name-is = Icelandic
language-name-id = Indonesian
language-name-ga = Irish
language-name-it = Italian
language-name-ja = Japanese
language-name-jv = Javanese
language-name-kn = Kannada
language-name-kk = Kazakh
language-name-km = Khmer
language-name-ko = Korean
language-name-ky = Kyrgyz
language-name-lo = Lao
language-name-la = Latin
language-name-lv = Latvian
language-name-lt = Lithuanian
language-name-lb = Luxembourgish
language-name-mk = Macedonian
language-name-ms = Malay
language-name-ml = Malayalam
language-name-mt = Maltese
language-name-mr = Marathi
language-name-mn = Mongolian
language-name-ne = Nepali
language-name-no = Norwegian
language-name-nb = Norwegian Bokmål
language-name-nn = Norwegian Nynorsk
language-name-oc = Occitan
language-name-or = Odia
language-name-fa = Persian
language-name-pl = Polish
language-name-pt = Portuguese
language-name-pa = Punjabi
language-name-ro = Romanian
language-name-ru = Russian
language-name-gd = Scottish Gaelic
language-name-sr = Serbian
language-name-sn = Shona
language-name-si = Sinhala
language-name-sk = Slovak
language-name-sl = Slovenian
language-name-es = Spanish
language-name-sw = Swahili
language-name-sv = Swedish
language-name-tl = Tagalog
language-name-tg = Tajik
language-name-ta = Tamil
language-name-tt = Tatar
language-name-te = Telugu
language-name-th = Thai
language-name-tr = Turkish
language-name-tk = Turkmen
language-name-uk = Ukrainian
language-name-ur = Urdu
language-name-uz = Uzbek
language-name-vi = Vietnamese
language-name-cy = Welsh
language-name-yi = Yiddish
language-name-zu = Zulu
# What books are sorted by, here and to sort-recently-added.
sort-title = Title
sort-author = Author
sort-series = Series
sort-recently-read = Recently read
sort-recently-added = Recently added
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Author
bar-item-percent = Percent
bar-item-book-page = Book page
bar-item-battery = Battery
reader-bar-pages-left =
    { $count ->
        [one] { $count } page left
       *[other] { $count } pages left
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] { $count } page left
       *[other] { $count } pages left
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, panel { $number } of { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, part { $number } of { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = { $time } left in chapter
reader-bar-time-left-book = { $time } left in book
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Highlight
annotation-style-underline = Underline
annotation-style-strikethrough = Strikethrough
color-yellow = Yellow
color-orange = Orange
color-blue = Blue
color-pink = Pink
color-green = Green
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = Off
auto-rotate-portrait = Portrait
auto-rotate-landscape = Landscape
auto-rotate-all = All

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = Wi-Fi is off. Turn it on to check.
update-err-not-connected = Wi-Fi hasn’t connected to a network yet.
update-err-no-connection = Couldn’t connect to Wi-Fi. Check that a saved network is in range.
update-err-timeout = The update server took too long to answer.
update-err-unreachable = Couldn’t reach the update server. Is the network online?
update-err-tls = Couldn’t connect securely. Check the { $device }’s date and time.
update-err-not-found = No release was found on the update server.
update-err-http-status = The update server had a problem (error { $code }).
update-err-too-large = The update server sent an unexpectedly large file.
update-err-insecure = The update address isn’t secure (HTTPS).
update-err-fetch-other = Couldn’t download the release information.
update-err-no-keys = This build has no release keys, so it can’t check.
update-err-needs-newer = This release needs a newer version first. Install it by hand.
update-err-manifest = The release information is damaged.
update-err-unsigned = The release’s signature isn’t right, so it was ignored.
update-err-stale = The server offered an older release than before, so it was ignored.
update-err-unread = Couldn’t read the update records. Try again in a minute.
# What went wrong with the last check, a sentence.
update-err-unknown = The last check failed.
update-status-checking = Checking…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Last try: { $tried }. { $error }
update-status-error-checked = { $error } Last checked: { $checked }.
update-status-error-tried-checked = Last try: { $tried }. { $error } Last checked: { $checked }.
update-status-available = { -app-name } { $version } is available, a { $size } download.
update-status-available-checked = { -app-name } { $version } is available, a { $size } download. Last checked: { $checked }.
update-status-available-skipped = { -app-name } { $version } is available, a { $size } download. It was skipped.
update-status-available-skipped-checked = { -app-name } { $version } is available, a { $size } download. It was skipped. Last checked: { $checked }.
update-status-from-file = { -app-name } { $version } is ready to install from a file on your { $device }.
update-status-from-file-blocked = { -app-name } { $version } is on your { $device }, but needs more files before it can install.
update-status-up-to-date = Up to date. Last checked: { $checked }.
update-status-never-checked = Not checked yet.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = Wi-Fi is off
update-dl-title-not-connected = Wi-Fi isn’t connected
update-dl-title-no-connection = Couldn’t connect to Wi-Fi
update-dl-title-tls = Couldn’t connect securely
update-dl-title-server = Couldn’t reach the update server
update-dl-title-verification = The update failed verification
update-dl-title-refused = This update can’t be installed
update-dl-title-unread = Couldn’t read the update records
update-dl-title-low-battery = The battery is low
update-dl-title-no-space = Not enough space
update-dl-title-up-to-date = Already up to date
update-dl-title-newer = A newer version came out
update-dl-title-update-first = Update the app first
update-dl-title-already-installed = Already installed
update-dl-title-unavailable = Not available
update-dl-title-already-removed = Already removed
update-dl-title-stopped = The download stopped
update-dl-title-save = Couldn’t save the update
update-dl-title-cancelled = Update cancelled
update-dl-err-wifi-off-place = Turn on Wi-Fi in Settings → General → Wi-Fi, then try again.
update-dl-err-not-connected = Wi-Fi is on but hasn’t joined a network yet. Try again in a moment.
update-dl-err-manifest = The release information was damaged, so nothing was downloaded. Try again later.
update-dl-err-unsigned = The release’s signature isn’t right, so nothing was downloaded.
update-dl-err-low-battery = The battery is at { $percent }%. Charge it to { $min }% or plug in a charger to update.
update-dl-err-no-space = The update needs { $size } more space on the { $device }. Remove some books and try again.
update-dl-err-disk-full = The { $device }’s storage filled up during the download. Remove some books and try again.
update-dl-err-up-to-date = The newest version is already installed.
update-dl-err-release-changed = Version { $version } came out in the meantime. Update again to get it.
update-dl-err-module-update-first = This download needs the newest version of the app. Update it, then try again.
update-dl-err-module-installed = This download is already installed.
update-dl-err-module-unknown = This download isn’t offered any more.
update-dl-err-not-installed = This download isn’t installed.
update-dl-err-network = The download was interrupted. Try again to continue it.
update-dl-err-damaged = The downloaded update was damaged, so nothing was changed. Try again later.
update-dl-err-storage = Couldn’t save the update on the { $device }’s storage.
update-dl-err-cancelled = Update cancelled.
update-dl-title-part-damaged = A copied file is damaged
update-dl-title-files-changed = A file changed
update-dl-title-blocked = Files are missing
update-dl-err-part-damaged = { $file } is damaged, so nothing was changed. Copy it again.
update-dl-err-files-changed = The file changed or was removed. Copy it to your { $device } again.
# $files is a list of file names.
update-dl-err-blocked = Files are missing beside the update: { $files }. Copy them there first.
dict-dl-err-not-found = The dictionary list wasn’t found on the server.
dict-dl-err-http-status = The dictionary server had a problem (error { $code }).
dict-dl-err-unreachable = Couldn’t reach the dictionary server. Is the network online?
dict-dl-err-catalog-newer = The dictionary list needs a newer version of the app.
dict-dl-err-catalog-damaged = The dictionary list is damaged.
dict-dl-err-catalog-unsigned = The dictionary list’s signature isn’t right, so it was ignored.
dict-dl-err-stale = The server sent an older dictionary list, so it was ignored.
dict-dl-err-not-offered = This dictionary is no longer offered.
dict-dl-err-update-verso = This dictionary needs version { $version } of the app, or a newer one.
dict-dl-err-low-battery = The battery is at { $percent }%. Charge to { $min }% or connect a charger.
dict-dl-err-no-space = This needs { $needed } free, and { $free } is free. Remove some books or dictionaries first.
dict-dl-err-disk-full = The storage filled up. Free some space and try again.
dict-dl-err-download = The download stopped. Try again to continue where it left off.
dict-dl-err-damaged = The download was damaged, so nothing was installed. Try again.
dict-dl-err-storage = Couldn’t save the dictionary: { $error }
dict-dl-err-not-installed = This dictionary isn’t installed.
dict-dl-err-cancelled = Cancelled.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Wrong username or password
sync-err-forbidden = The server refused access
sync-err-too-many-requests = The server is busy
sync-err-status = The server answered { $code }
sync-err-network = Couldn’t reach the server: { $error }
sync-err-unreadable = The server’s answer couldn’t be read
sync-err-not-sync-server = The address answered, but not as a sync server: check the address
sync-err-conflict = Another device has a newer place
sync-err-not-kept = The server didn’t keep your place: check the address and username
sync-err-off = Progress sync is off
sync-err-no-login = Server login isn’t set
sync-err-storage = Couldn’t read the saved sync state
sync-addr-spaces = An address can’t contain spaces
sync-addr-scheme = Start the address with https:// or http://
translate-key-too-long = API key is too long.
translate-key-invalid = That doesn’t look like a DeepL API key.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = Couldn’t turn Wi-Fi off
net-err-wifi-on = Couldn’t turn Wi-Fi on
net-err-bluetooth-switch = Couldn’t switch Bluetooth
net-err-bluetooth-on = Couldn’t turn Bluetooth on
net-err-bluetooth-off = Couldn’t turn Bluetooth off
net-err-wifi-ssh = Couldn’t switch Wi-Fi or SSH
net-err-ssh-stop-wifi-on = Couldn’t stop SSH. Wi-Fi left on.
net-err-ssh-start = Couldn’t start SSH
net-err-ssh-stop = Couldn’t stop SSH
ssh-not-installed = Not installed ({ $path } is missing)
ssh-no-keys = No SSH keys: add one to { $path }

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = Exit { -app-name }?
# A button: closes the app.
exit-button = Exit
exit-home-opens = The { $device }’s own Home opens.
# A button: doesn’t exit.
exit-stay = Stay
exit-ssh-on-title = SSH is still on
exit-ssh-on-message = It keeps running after you exit, so other devices can still connect.
exit-ssh-turning-off = Turning SSH off…
exit-ssh-off-and-exit = Turn it off and exit
exit-ssh-leave-on = Exit, leave it on
exit-ssh-off-failed = Couldn’t turn SSH off. Try again, or exit and leave it on.
exit-dictionary-busy = Still saving dictionary settings. Try again in a moment.
usb-connected-title = Connected to a computer
usb-connected-message = To copy files, exit first. If the { $device } is only charging, read on.
# A button: closes the question.
usb-keep-reading = Keep reading
sleep-refused-downloading = Can’t sleep while an update downloads
sleep-refused-kept-awake = Can’t sleep while Keep awake is on
sleep-refused-failed = Couldn’t put the { $device } to sleep
# A short message; $name is the file’s.
report-saved = Report saved: { $name }
report-failed = Couldn’t create the report
report-saved-title = Report saved
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = To send it, scan this or open:
# $path is the report’s file.
report-send-attach = Attach { $path } there. Copy it with Wi-Fi transfer → Files → Reports, or over USB. Book names have been removed, but anyone can read what you post there.
screenshot-in =
    { $count ->
        [one] Screenshot in { $count } second
       *[other] Screenshot in { $count } seconds
    }
screenshot-still-saving = Still saving the last screenshot
screenshot-save-failed = Couldn’t save the screenshot
screenshot-saved = Screenshot saved: { $name }
screenshot-no-space = Not enough space for a screenshot
screenshot-frozen = Can’t save during a restart
toast-save-auto-rotate-failed = Couldn’t save auto-rotate
toast-save-auto-brightness-failed = Couldn’t save auto brightness
toast-auto-brightness-refused = The Kindle didn’t turn on auto brightness
toast-save-dark-mode-failed = Couldn’t save dark mode
toast-save-page-animation-failed = Couldn’t save page turn animation
toast-save-page-buttons-failed = Couldn’t save the page buttons
toast-save-page-taps-failed = Couldn’t save page taps
# Taps on the page of a book were turned off.
toast-only-swipes = Only swipes now. Swipe up for the menu.
toast-save-swipe-flashes-failed = Couldn’t save swiped full refreshes
toast-save-deep-blacks-failed = Couldn’t save deeper blacks
toast-save-orientation-failed = Couldn’t save orientation
toast-creating-report = Creating report…
toast-sync-setup-first = Set up progress sync in Settings first
toast-syncing = Syncing…
# A short message after sync.
toast-synced = Synced
untested-title = Not tested on this { $device } yet
untested-message-place = { $model } hasn’t been tested yet. If something looks wrong, Settings → General → Help → Report a problem.
# A page of Settings for developers.
developer-title = Developer
developer-keep-awake = Keep awake
developer-keep-awake-note = No idle sleep until the { $device } restarts. The power button and a sleep cover don’t work meanwhile.
developer-keep-awake-error = Couldn’t change Keep awake

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Refresh
tile-transfer = Wi-Fi transfer
# The same where the tile is narrow.
tile-transfer-short = Transfer
tile-calibre = Calibre
tile-settings = Settings
# Puts the device to sleep.
tile-sleep = Sleep
# Also a row of Settings, General: closes the app.
tile-exit = Exit
# Saves a problem report.
tile-report = Report
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Screenshot
# Opens the page about the device.
tile-about = About
drawer-checking = Checking…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Dark
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Rotate
# The page slides when it is turned.
drawer-tile-animation = Animation
# The two page buttons change places.
drawer-tile-swap-keys = Swap keys
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Page taps
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Slide flash
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Deep black
# A button: syncs the place with other devices now.
drawer-tile-sync = Sync
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Auto
# The title of the choice that Rotate opens.
drawer-rotation = Rotation
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Portrait
rotation-upside-down = Upside down
rotation-left-up = Left up
rotation-right-up = Right up
rotation-left-up-note = Left up: the left side of the { $device } goes to the top.
rotation-auto-rotate = Auto-rotate
# A key of the keyboard: starts the search. One word.
keyboard-search = Search
keyboard-languages-heading = Languages on the globe key
# The page of a list: “2 of 5”.
pager-counter = { $current } of { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = Couldn’t lay out this text: { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Back
# The title of a book’s table of contents.
contents-title = Contents
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Footnotes and endnotes
contents-notes-out = Leave out
# In place of the list.
contents-loading = Loading contents…
contents-empty = This book has no table of contents
contents-count-in = Count in progress
contents-leave-out = Leave out of progress
contents-entry-pages =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Go to it
footnote-empty = This note has no text.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Crop margins
page-view-contrast = Contrast
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Show
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Page
page-view-width = Width
page-view-columns = Columns
page-view-grid = Grid
page-view-panels = Panels
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = Right to left

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = { $device } storage
folder-add-action = Add this folder
folder-use-instead = Use this folder instead
folder-overridden = Library folders are set by VERSO_BOOKS.
folder-library-add-note = Books in this folder and its subfolders will appear in your library.
folder-library-narrow-note = Your library will show only this folder instead of { $outer }.
folder-library-already = This folder is already in your library.
# A short message; $name is a folder.
folder-added = Added { $name }
folder-library-uses = Library now uses { $name }
folder-save-library-error = Couldn’t save library folders
folder-open-error = Couldn’t open this folder.
# A button: goes to the folder this one is in.
folder-up-to = Up to { $folder }
# In place of the list.
folder-no-subfolders = No subfolders
folder-choice-no-books = No books on this { $device } yet. EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, comics and Markdown can be read, but not DRM books. Send some over Wi-Fi from a computer or phone.
folder-choice-loose-cap = 1,000+ books are loose at the top of the { $device }, outside any folder, so they don’t show. Move them into a folder over USB, or with Files in Wi-Fi transfer.
folder-choice-loose =
    { $count ->
        [one] { $count } book is loose at the top of the { $device }, outside any folder, so it doesn’t show. Move it into a folder over USB, or with Files in Wi-Fi transfer.
       *[other] { $count } books are loose at the top of the { $device }, outside any folder, so they don’t show. Move them into a folder over USB, or with Files in Wi-Fi transfer.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = No books
folder-choice-cap-books = 1,000+ books
folder-choice-books-count =
    { $count ->
        [one] { $count } book
       *[other] { $count } books
    }
folder-choice-looking = Looking for books on this { $device }…
folder-choice-inside-chosen = It’s inside { $folder }, which is chosen
folder-choice-keep-one = Keep at least one folder
dict-folder-verso-always = This is the app’s own dictionary folder, which is always included.
dict-folder-already = Already in your dictionary folders as “{ $name }”.
dict-folder-max =
    { $max ->
        [one] At most { $max } folder can be searched. Remove one first.
       *[other] At most { $max } folders can be searched. Remove one first.
    }
dict-folder-search-note = StarDict dictionaries in this folder and its subfolders will be found.
dict-folder-already-simple = Already in your dictionary folders.
dict-folder-save-error = Couldn’t save dictionary folders
# The title of a page: the folders with dictionaries.
dict-folders-title = Dictionary folders
dict-folders-add-koreader = Add KOReader folder
# A button: reads the folders once more.
dict-folders-look-again = Look again
dict-folders-add-search = Add a dictionary folder
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Downloads
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = No dictionaries
dict-folders-count =
    { $count ->
        [one] { $count } dictionary
       *[other] { $count } dictionaries
    }
dict-folders-not-installed = Not installed
dict-folders-not-found = Not found
dict-folders-unreadable = Couldn’t read everything · { $count }
dict-folders-limit = Too many files · { $count }
dict-folders-always-included = Always included · { $status }
dict-folders-limit-detail = The search stopped here, so some dictionaries may be missing.
dict-folders-verso-detail = This folder is always searched. Copy StarDict dictionaries here, in any subfolder.
dict-folders-config-error = Dictionary folder settings couldn’t be read, so only the app’s own folder is searched. Adding a folder replaces them. { $error }
dict-folders-note = These folders and their subfolders are searched. Removing a folder doesn’t delete anything. Tap a folder for details.
# A short message; $name is a folder.
dict-folder-removed = Removed { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = Couldn’t read KOReader data.
ko-import-failed = Couldn’t bring anything over from KOReader.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }. After that, saving failed: { $error }.

    Bring them over again to finish the rest.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = Nothing brought over from KOReader
ko-import-done-progress =
    { $count ->
        [one] Brought over KOReader progress for { $count } book
       *[other] Brought over KOReader progress for { $count } books
    }
ko-import-done-highlights =
    { $count ->
        [one] Brought over KOReader highlights for { $count } book
       *[other] Brought over KOReader highlights for { $count } books
    }
ko-import-done-both =
    Brought over from KOReader: { $progress ->
        [one] progress for { $progress } book
       *[other] progress for { $progress } books
    }, { $highlights ->
        [one] highlights for { $highlights } book
       *[other] highlights for { $highlights } books
    }
ko-import-partial-progress =
    { $total ->
        [one] Brought over { $done } of { $total } book’s progress
       *[other] Brought over { $done } of { $total } books’ progress
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] Brought over { $highlights-done } of { $highlights-total } book’s highlights
       *[other] Brought over { $highlights-done } of { $highlights-total } books’ highlights
    }
ko-import-partial-both =
    { $total ->
        [one] Brought over { $done } of { $total } book’s progress
       *[other] Brought over { $done } of { $total } books’ progress
    } and { $highlights-total ->
        [one] { $highlights-done } of { $highlights-total } book’s highlights
       *[other] { $highlights-done } of { $highlights-total } books’ highlights
    }
ko-import-empty = No KOReader progress or highlights found.
ko-import-empty-copy = KOReader keeps them beside each book. Copy its folders together with the books.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } highlight
       *[other] { $count } highlights
    }
ko-import-note-count =
    { $count ->
        [one] { $count } note
       *[other] { $count } notes
    }
ko-import-bm-count =
    { $count ->
        [one] { $count } bookmark
       *[other] { $count } bookmarks
    }
ko-import-unreadable =
    { $count ->
        [one] Couldn’t read { $count } book: { $names }
       *[other] Couldn’t read { $count } books: { $names }
    }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] Couldn’t read { $count } book. Among them: { $names }
       *[other] Couldn’t read { $count } books. Among them: { $names }
    }
ko-import-note-up-to-date = Nothing to bring over: all of it is already here.
am-import-read-failed = Couldn’t read Amazon’s reader data.
am-import-failed = Couldn’t bring anything over from Amazon’s reader.
am-import-done-none = Nothing brought over from Amazon’s reader
am-import-done-progress =
    { $count ->
        [one] Brought over Amazon’s reader progress for { $count } book
       *[other] Brought over Amazon’s reader progress for { $count } books
    }
am-import-empty = No Amazon’s reader progress found.
am-import-empty-note = Amazon’s reader keeps your place in each KFX, AZW3 and MOBI book you open there. Protected books show their progress anyway.
am-import-note = Only your place in each book. Highlights and notes stay in Amazon’s reader.

## Updates, Rollback & What’s New

update-blocked = Start the app normally to install updates.
# A button: installs the update.
update-action = Update
# A button: closes the question.
update-later = Later
# The question before an update, and the line under it for a download.
update-question-title = Update to { -app-name } { $version }?
update-question-size = It downloads { $size }.
update-no-notes = No notes for this release.
update-file-parts = Also installs: { $names }
# $files is a list of file names.
update-file-blocked = Files are missing beside the zip: { $files }. Copy them there first, or remove that download in Downloads.
# The title of a page: optional parts of the app.
downloads-title = Downloads
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = Installing { $name }
update-removing-module = Removing { $name }
update-refused-title = Couldn’t restart
update-refused-body = Couldn’t save your reading state, so there was no restart. The update is downloaded and installs when you try again.
update-preparing = Getting ready…
update-restarts-soon = It restarts in a moment.
# A title: the app is being updated.
update-to-version = Update to { $version }
update-note-unchanged = Nothing was changed: version { $version } is still installed.
go-back-title = Go back to { -app-name } { $version }?
# A button: goes back to the older version.
go-back-confirm = Go back
go-back-message = The app restarts with version { $previous } and won’t offer { $current } again. Your books, settings and places stay as they are.
go-back-going = Going back…
# A button: keeps the newer version.
go-back-stay = Stay on { $version }
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = It stopped with error { $code } while starting.
rollback-reason-abort = It stopped on an internal error while starting.
rollback-reason-signal = It crashed while starting (signal { $signal }).
rollback-reason-hang = It didn’t open within two minutes.
rollback-reason-interrupted = It was interrupted twice while starting, for example by a restart.
rollback-reason-install = Its files couldn’t be put in place.
rollback-reason-other = The launcher gave the reason “{ $reason }”.
rollback-download-undone = Download undone
rollback-module-asked = The change to the downloads was undone, as you asked.
rollback-module-undone = The app didn’t start after the downloads changed, so the change was undone.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = Version { $version } is still installed.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Back to the previous version
rollback-title-version = Back to { -app-name } { $version }
rollback-asked = The app is back at version { $version }, as you asked.
# The same where its number isn’t known.
rollback-asked-previous = The app is back at the previous version, as you asked.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = It won’t offer { $version } again.

## News on Home

# A report of the crash waits to be sent.
news-crash = The app closed by itself
news-crash-line = A report was saved
# $place is a folder on the device.
news-crash-text = A report is on the { $device }, in { $place }. To send it, copy it over Wi-Fi.
# Under “Back to version …” on Home: why.
news-back-asked = As you asked
news-back-download = The app didn’t start with the change
news-back-failed-version = Version { $version } didn’t start
# The same where its number isn’t known.
news-back-failed-new = The new version didn’t start
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = Version { $version } didn’t start.
# The same where its number isn’t known.
rollback-failed-new = The new version didn’t start.
news-back-not-again = It won’t be offered again.
news-updated = Updated to version { $version }
news-updated-line = See what’s new
news-untested-line = What to do if something looks wrong
news-update = Version { $version } is ready
news-update-line = What’s new, and the update
news-update-from-file = From a file

## Work That Takes a While

# A button: stops the work.
progress-stop = Stop
update-getting = Getting { -app-name } { $version }
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } of { $total }. Then it restarts.
update-waits-for-check = Waiting for the check…
update-checking = Checking the files…
import-looking = Looking…
import-looked =
    { $total ->
        [one] Looked at { $done } of { $total } book
       *[other] Looked at { $done } of { $total } books
    }
import-books-done =
    { $total ->
        [one] { $done } of { $total } book
       *[other] { $done } of { $total } books
    }
import-highlights-done =
    { $total ->
        [one] Highlights: { $done } of { $total } book
       *[other] Highlights: { $done } of { $total } books
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } book with a newer place
       *[other] { $count } books with a newer place
    }
import-finished =
    { $count ->
        [one] { $count } finished book
       *[other] { $count } finished books
    }
import-given-up =
    { $count ->
        [one] { $count } book given up
       *[other] { $count } books given up
    }
import-open-skipped =
    { $count ->
        [one] { $count } book is open and is left out
       *[other] { $count } books are open and are left out
    }
import-one-way = KOReader’s own files don’t change.
# A button: copies the places and highlights here.
import-bring-over = Bring over
# A button: closes the question.
import-not-now = Not now
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Moved { $done } of { $total }
stopped-deleted = Deleted { $done } of { $total }
stopped-marked-finished = Marked { $done } of { $total } as finished
stopped-marked-unfinished = Marked { $done } of { $total } as not finished
stopped-move-one = “{ $name }” couldn’t be moved. It is still where it was.
stopped-move-two = “{ $name }” couldn’t be moved, so moving stopped. It and “{ $other }” are still where they were.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] “{ $name }” couldn’t be moved, so moving stopped. It and { $count } more are still where they were.
       *[other] “{ $name }” couldn’t be moved, so moving stopped. It and { $count } more are still where they were.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = “{ $name }” is in “{ $folder }” now, but not all of its KOReader data could follow, so moving stopped.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] { $count } more is still where it was.
       *[other] { $count } more are still where they were.
    }
stopped-delete-one = “{ $name }” couldn’t be deleted. It is still there.
stopped-delete-two = “{ $name }” and “{ $other }” couldn’t be deleted. They are still there.
stopped-delete-more =
    { $count ->
        [one] “{ $name }” and { $count } more couldn’t be deleted. They are still there.
       *[other] “{ $name }” and { $count } more couldn’t be deleted. They are still there.
    }
stopped-mark-one = “{ $name }” couldn’t be marked. It stays as it was.
stopped-mark-two = “{ $name }” couldn’t be marked, so marking stopped. It and “{ $other }” stay as they were.
stopped-mark-more =
    { $count ->
        [one] “{ $name }” couldn’t be marked, so marking stopped. It and { $count } more stay as they were.
       *[other] “{ $name }” couldn’t be marked, so marking stopped. It and { $count } more stay as they were.
    }
stopped-skipped =
    { $count ->
        [one] { $count } was skipped.
       *[other] { $count } were skipped.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] { $count } book inside was deleted.
       *[other] { $count } books inside were deleted.
    }
stopped-sidecars =
    { $count ->
        [one] KOReader’s data of { $count } deleted book stayed.
       *[other] KOReader’s data of { $count } deleted books stayed.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Search settings
# In place of the list, when a search in Settings finds nothing.
settings-no-match = No settings match
# A short message over any page of Settings.
settings-save-error = Couldn’t save this setting
settings-page-about = About this { $device }
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Reading
settings-page-library = Library
settings-page-help = Help
settings-page-gestures = Gestures
settings-page-advanced = Advanced
settings-page-dark-mode = Dark mode
settings-page-sleep-picture = Sleep picture
settings-page-language = Language
settings-page-library-folders = Folders
# What the page Home of the app shows.
settings-page-home = Home
# How the covers of books look.
settings-page-covers = Covers
settings-page-text = Text
settings-page-page-layout = Page layout
settings-page-text-files = Text files
settings-page-interface-font = Interface font
interface-font-note = For menus and buttons, not for books.
settings-page-sync-server = Server
settings-page-catalogs = Catalogs
# A row and a title; its value is the folder.
settings-page-catalog-folder = Save books to
settings-page-calibre = calibre
settings-page-calibre-folder = Send books to
settings-page-screen = Screen
settings-page-sync = Sync
settings-page-general = General
settings-page-highlights-marks = Highlights and marks
settings-page-tapping = Tapping the page
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Clear the page
# Which hand holds the device.
settings-page-hand = Your hand
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Keyboard languages
settings-page-prepare = Prepare books ahead
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Reading settings
settings-head-library = Library settings
settings-head-screen = Screen settings
settings-head-sync = Sync settings
settings-head-general = General settings
# Rows of Settings.
settings-row-calibre = calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Phone and other e-readers
settings-row-quick-settings = Quick settings
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = From a browser
settings-value-calibre = From calibre on a computer
settings-kw-rotation = orientation, rotate, turn, landscape, portrait, auto-rotate
settings-kw-hand = left-handed, right-handed, one hand, side, panel, tap zones
# A row and a title.
settings-short-updates = Updates
settings-kw-display = screen, display, orientation, interface
settings-kw-library = books, location, folders, library folders, add folder
settings-kw-lookup = lookup, definitions, dictionaries, translate, dictionaries & translation, manage dictionaries, stardict, words
settings-kw-wifi = wireless, network, transfer, Wi-Fi & transfer
settings-kw-updates = version, upgrade, updates, updates & downloads
settings-kw-downloads = downloads, fonts, word forms, install, remove
settings-kw-help = support, bug, report
settings-kw-gestures = touches, swipe, tap, hold, how to, menu
settings-kw-dark-mode = night, invert, dark, ghosting
settings-kw-sleep-picture = screensaver, wallpaper, picture, photo, image, selected, fixed, single
settings-kw-language = language, english, russian, interface
settings-kw-translate = deepl, google, translate, translation
settings-kw-top-drawer = tiles, quick settings, drawer, top drawer
settings-kw-home = recent, stats, reading stats, start reading
settings-kw-covers = thumbnails, badges, stretch, aspect ratio, margins, progress bars, folder previews, reading, percent, dots
settings-kw-keyboard-layouts = typing, language, keyboard, layout, keyboard layouts, layouts, english, german, spanish, danish, norwegian, swedish, russian, ukrainian, arabic, hebrew
settings-kw-text = font, typeface, size, weight, bold, line spacing, word spacing, contrast, alignment, justify, paragraphs, indent, hyphenation, book styles, css, typography, ignore the book’s, keep from the book
settings-kw-page-layout = margins, bars, top bar, bottom bar, header, footer, progress line, chapter marks, status bar, two pages, landscape, sideways, extend text, fit one more line
settings-kw-pages = page numbers, book page, publisher, real pages, numbering, footnotes, endnotes, notes, pages, characters, letters
settings-kw-tap-zones = touch, turn pages, left-handed, halves, bookmark, rtl, arabic, hebrew, right-to-left, tap zones, tap turns, side taps, by tap, turn pages by tap, page taps, swipe only, only swipes, by accident, tap areas
settings-kw-highlights = underline, strikethrough, highlights, colour, reading mark, bookmark
settings-kw-text-files = txt, plain text, readme, license, small
settings-kw-interface-font = typeface, ui, menus, inter, interface, appearance, language
settings-kw-server-settings = sync, server settings, bookorbit, koreader, crosspoint, server, kosync, position, progress sync, amazon, a server, phone, e-reader
settings-kw-sync-server = sync, bookorbit, koreader, crosspoint, kosync, address, login, password, details, title, metadata
settings-kw-refresh = ghosting, flash, refresh, e-ink, full refresh, full refresh of book pages, full refresh of menus and library
settings-kw-catalogs = opds, calibre, download books
settings-kw-catalog-folder = downloads, where books go
settings-kw-calibre = calibre, wireless device, send to device, computer
settings-kw-calibre-folder = calibre, where books go
settings-kw-about = device, system, model, memory, ram, storage, cpu, firmware, uptime, ip, address, network, monitor, version

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Model
about-firmware = Firmware
# How long the device has been on.
about-running-for = Running for
about-running-under-minute = Less than a minute
# Two of these stand together: “1 day 17 hours”.
about-running-minutes =
    { $count ->
        [one] { $count } minute
       *[other] { $count } minutes
    }
about-running-hours =
    { $count ->
        [one] { $count } hour
       *[other] { $count } hours
    }
about-running-days =
    { $count ->
        [one] { $count } day
       *[other] { $count } days
    }
about-ip-address = IP address
about-not-connected = Not connected
# A size: “256 MB”.
about-mib = { $value } MB
about-memory-and-storage = Memory and storage
about-free-memory = Free memory
about-used-by-verso = Used by this app
about-free-storage = Free storage
# Free memory or storage, of all there is.
about-free-mb = { $free } of { $total } MB
about-free-mb-est = { $free } of { $total } MB (est.)
about-free-gb = { $free } of { $total } GB
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Processor, everything
about-cpu-verso = Processor, this app
# A switch: the numbers follow while the page is open.
about-keep-measuring = Keep measuring
about-kw-interval = live, interval, tick

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Best
letters-normal = Normal
# A row and a title: how the letters are drawn.
advanced-letters = Letter drawing
advanced-note = Technical options. Everything works well without them.
letters-fast = Fast
letters-best-note = Letters like f and i join, as in print. Books open slowest.
letters-normal-note = Looks almost the same and opens faster. Keep this if unsure.
letters-fast-note = Opens fastest, but gaps between letters can be uneven.
shaping-next-book = From the next book you open.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Hanging punctuation
advanced-hanging-line = Commas and dots stick out a little, so the edge of the text looks straight.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Automatic
advanced-prelayout-charging = Charging only
# Books are never prepared ahead.
advanced-prelayout-off = Off
advanced-prepare-note = The next books open faster. Uses a little battery.
advanced-kw-prelayout = battery, charging, prepare books, cache, performance, background prelayout
general-ask-exit = Ask before exit
general-kw-exit = quit, close, leave
# The hand that holds the device, or the side its panels open on.
hand-left = Left
hand-right = Right
hand-note = Panels open on this side, and the tap areas follow.
hand-note-panels = Panels open on this side.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Stop the Kindle Store
advanced-kindle-store-line = Frees some memory. The Store works again after Exit.
# A heading over options for developers.
advanced-developer = Developer
advanced-kw-shaping = ligatures, scripts, fonts, freetype, harfbuzz, text shaping, letters, joined letters
advanced-kw-hanging = typography, margin
advanced-kw-confirm-exit = quit, close, ssh, confirm before exiting, exit
advanced-kw-kindle-store = memory, ram, amazon, stored, services
advanced-kw-developer = debug

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Balanced
dark-use = Use dark mode
# The value of the row Dark mode.
dark-mode-on = On
dark-mode-off = Off
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Clear the page after this many pages
# A tile under dark-clear-label.
dark-refresh-as-light = Same as light mode
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Never
dark-chapter-flash-search = Flash chapter starts in dark mode
dark-pictures = Pictures and covers
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = Fewer
dark-cleaner = Cleaner
dark-flashes = Flashes in dark mode
dark-flashes-note = Fewer leaves more shadows. Cleaner flashes more often.
dark-kw-flashes = preset, ghosting, fewer flashes, less ghosting, dark mode preset
dark-clear-search = Clear the page in dark mode
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Only the picture
dark-chapter-tile = Flash at the start of a chapter
dark-pictures-no-flash = No flash
dark-pictures-screen = Whole screen
dark-pictures-search = Pictures and covers in dark mode
dark-kw-use = night
dark-kw-refresh = ghosting, flash, full refresh, full refresh in dark mode
dark-kw-pictures = flash, images
# A label: how the page is turned.
display-orientation = Orientation
display-auto-rotate-note = Portrait and Landscape keep that shape and only turn upside down.
display-refresh-every-page = Every page
refresh-fast-turns = Fast page turns
refresh-clear-note = E-ink can keep faint shadows of earlier pages. A short flash removes them.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = In books, after this many pages
refresh-books-search = Clear the page in books
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = In lists and menus, after this many pages
refresh-lists-search = Clear the page in lists and menus
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Never
refresh-swipe-tile = Slide instead of flash (experiment)
refresh-swipe-search = Slide instead of flash
refresh-every-pages =
    { $count ->
        [one] Every page
       *[other] Every { $count } pages
    }
refresh-kw-swipe-flashes = swipe instead of flash, animation, flash, ghosting, full refresh, swipe full refreshes
refresh-kw-fast-turns = speed, quick, flip, slow, ghosting, flash
display-page-animation = Page turn animation
display-page-animation-note = The new page slides in.
advanced-sharper = Sharper letters
advanced-sharper-note = Makes some fonts crisper, and some worse.
display-kw-hinting = sharp, crisp, pixels, grid, glyphs, hinting, font’s own hinting
display-kw-orientation = rotate, landscape, portrait
display-kw-auto-rotate = sensor, orientation, portrait, landscape, lock
display-kw-flash = ghosting, flash, full refresh, book pages, menus
display-kw-animation = animation, swipe, page turn
interface-font-not-found = { $font } not found, using Inter
interface-deep-blacks = Deeper blacks in pictures
interface-deep-blacks-note = Covers and pictures look less grey.
interface-kw-deep-blacks = contrast, dark, gray, grey, washed out, covers, comics, manga, images
keyboard-kw-layout = keyboard, layout, language
keyboard-languages-note = Several can be on. The globe key switches between them.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } tile
       *[other] { $count } tiles
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Tap a tile to see what it does.
drawer-edit-drag = Drag it to move it.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = In quick settings, hold a tile to open its settings.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Put it in
drawer-edit-take-out = Take it out
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Always there
drawer-edit-full = 12 is the most. Take one out first.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Not in the panel
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Turns Wi-Fi on and off.
drawer-about-bluetooth = Turns it on and off. Pair devices in the { $device }’s settings.
drawer-about-dark = White text on black. Covers and pictures stay as they are.
drawer-about-rotate = Turns the screen sideways or upside down.
drawer-about-refresh = Flashes the screen once to remove shadows.
drawer-about-transfer = Send books from a phone or computer over Wi-Fi.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Off: only swipes work on the page.
drawer-about-exit = Goes back to the normal { $device } screens.
drawer-about-settings = Opens all settings.
drawer-about-sleep = Puts the { $device } to sleep, like the power button.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Sends the current page to other devices now.
drawer-about-calibre = Connects to calibre on a computer.
# When the page is turned.
drawer-about-animation = The new page slides in.
# When the screen is cleared.
drawer-about-slide-flash = Slides the page instead of flashing. An experiment.
drawer-about-deep-blacks = Makes covers and pictures less grey.
drawer-about-screenshot = Saves a picture of the screen after 5 seconds.
drawer-about-report = Saves a report of a problem on the { $device }. Sends nothing.
# The model of the device.
drawer-about-about = Shows the model, the memory and the free space.
drawer-about-ssh = For geeks: control the { $device } from a computer.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = The two page buttons change places.
help-report = Report a problem
help-report-sends = Saves a report and shows where to send it
help-creating-report = Creating report…
# Opens the user guide.
help-open-guide = User guide
help-guide-unread = The user guide can’t be read. Installing the app again brings it back.
help-kw-guide = manual, handbook, instructions
help-run-setup = Run setup again
help-setup-about = Your hand, turning pages and your books
help-gestures-line = What to do with a finger in a book
help-kw-setup = first-time, welcome
help-kw-report = create problem report, bug, log, feedback, support
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Stack
library-preview-icon = Icon
library-folders-about = Books in folders inside these are found too. Turning a folder off hides its books, and keeps your place in them.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books }, hidden
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, in { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = KOReader’s folder, { $books }
library-amazon-books = Amazon books
library-amazon-books-line = From the Kindle Store. They open in Amazon’s reader
library-amazon-opening = Opening in Amazon’s reader…
library-amazon-failed = Amazon’s reader didn’t open the book.
library-amazon-restart = Exit and start the app again to open Amazon books.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Store books
library-store-books-folder = Store books
library-store-books-note =
    { $count ->
        [one] { $count } DRM-protected book is hidden.
       *[other] { $count } DRM-protected books are hidden.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = series numbers
library-covers-formats = formats
# A row and a title.
library-koreader-import = KOReader import
library-amazon-import = Amazon’s reader import
library-kw-amazon-books = kindle store, purchased, kindle unlimited, borrowed, drm, protected
library-text-files-line = Shows .txt books. Tiny files and notes such as README stay hidden.
library-kw-store-books = kobo, kepub, drm, protected, hidden
library-kw-koreader = progress, positions, koreader, import, highlights, amazon
library-kw-amazon-import = progress, positions, kindle, amazon, import
library-reset-stats = Reset reading stats
library-reset-stats-title = Reset all reading stats?
library-reset-stats-message = The reading time, pages and sessions of every book will be deleted, with your streaks and calendar. Finished dates and your daily goal stay. This can’t be undone.
library-kw-reset-stats = statistics, reading time, streaks, clear, delete, start over, reset reading stats
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Add books
# The value of the row Catalogs: there are none.
catalog-none = None
catalog-count =
    { $count ->
        [one] { $count } catalog
       *[other] { $count } catalogs
    }
# A button and a title.
catalog-add = Add a catalog
catalog-none-note = A catalog is a library on the internet or at home. Add one to download its books.
# A row; its value is a folder.
catalog-save-to = Save books to
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Folder with the most books
# The same as a value, with less room.
catalog-folder-default-row = Folder with most books
# The value when no folder has books yet.
catalog-folder-auto = Built-in default
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Type
# A catalog of another kind.
catalog-preset-other = Other
catalog-name = Name
catalog-name-and-password = Name and password
# The value of Name and password: the catalog needs none.
catalog-login-none = None
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = No address yet
catalog-address = Address
catalog-username = Username
catalog-password = Password
# In the empty field, when a password is saved.
catalog-password-keep = Leave empty to keep the saved password
catalog-test-connection = Test the connection
# The value of "Test the connection".
catalog-test-checking = Checking…
# What the test found: the catalog answers.
catalog-test-works = Works
catalog-test-wifi-off = Wi-Fi is off. Turn it on and try again.
catalog-test-login = Wrong username or password
catalog-test-forbidden = The server refused this catalog
catalog-test-not-a-catalog = This address isn’t an OPDS catalog
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = The catalog didn’t answer
catalog-no-answer-home = { $host }. Check that the computer is on and on the same Wi-Fi.
catalog-no-answer-web = { $host }. This network may have no internet access.
catalog-check-login = { $host }. Check the login in Settings → Library → Catalogs.
catalog-test-unreachable = Couldn’t reach the server at this address.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Not set
# A button: takes the catalog off the list.
catalog-remove = Remove
catalog-remove-title = Remove this catalog?
catalog-remove-message = Remove “{ $name }”? Downloaded books stay in the library. This can’t be undone.
catalog-save-failed = Couldn’t save the catalog
catalog-not-encrypted = This catalog isn’t encrypted: others on the network can read your password.
catalog-kw-open = opds, calibre, books online, download books
catalog-kw-add = new catalogue, opds
catalog-kw-save-to = downloads folder, where books go
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, kind
catalog-kw-name = catalogue name
catalog-kw-address = opds url, server address
catalog-kw-login = username, password
catalog-kw-test = check connection
catalog-kw-remove = delete catalogue
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Add a catalog
# In place of the catalog’s list.
catalog-loading = Loading…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = Search { $name }
# The title of the page with what a search found.
catalog-search-for = “{ $words }”
catalog-truncated =
    { $limit ->
        [one] Showing the first { $limit } entry. This list continues on the server
       *[other] Showing the first { $limit } entries. This list continues on the server
    }
catalog-search-failed = Couldn’t fetch search for this catalog
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Download
catalog-sample = Sample
catalog-other-files = Other files
# Stops the download of a book.
catalog-book-stop = Stop
# What a catalog says about a book: each stands before its value.
catalog-about-series = Series
catalog-about-language = Language
catalog-about-subject = Subject
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Files
# Under a file’s format, before its size.
catalog-file-best = Best for reading
# Little room: not longer than the English.
catalog-file-amazon = For Amazon’s reader too
catalog-file-sample = The first chapters
catalog-file-sample-line = A sample, { $format }
catalog-not-available = Can’t be read here
catalog-book-gone = This book is no longer in the library
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = In Library
catalog-row-downloading = Downloading, { $percent }%
# The download failed.
catalog-row-failed = Failed
# The download hasn’t started.
catalog-state-waiting = Waiting
catalog-state-finishing = Finishing…
catalog-sheet-error = { $error }
catalog-err-login = Wrong username or password
catalog-err-wifi-off = Turn Wi-Fi on to download this book
catalog-err-not-connected = Connecting to Wi-Fi…
catalog-err-no-connection = Couldn’t connect to Wi-Fi
catalog-err-unreachable = Couldn’t reach the catalog
catalog-err-timeout = The catalog took too long to answer
catalog-err-busy = The catalog is busy. Try again later
catalog-err-status = The server answered { $code }
catalog-err-forbidden = The server refused this download
catalog-err-not-found = This book is no longer at the catalog
catalog-err-too-large = This book is too large to download
catalog-err-space = Not enough space on the { $device }
catalog-err-live-edited = Live data changed. Try downloading again
catalog-err-unsupported = This format can’t be read
catalog-err-unknown-catalog = This catalog is no longer saved
catalog-err-disk = Couldn’t save the book
catalog-web-invalid = Check the name, address and login, then try again.
catalog-web-not-found = This catalog is no longer saved
catalog-web-save-failed = Couldn’t save the catalog.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = recent books
# The value when Home shows only the open book.
home-current-only = Current book only
home-recent-books = Recent books
home-kw-recent = start reading, shelf, covers
home-kw-stats = statistics, time, streak, card, reading stats
home-kw-goal = goal, target, minutes, pages, days in a row, daily goal
home-value-stats = stats
# A heading and a switch: how long was read today.
home-today = Today’s reading
home-today-search = Today’s reading on Home
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Daily goal: { $goal }
# A button: deletes the statistics.
home-reset-stats = Reset stats
home-reset-stats-note = Deletes all reading time and streaks. Asks first.
covers-folder-previews = Folder previews
covers-stretch = Stretch covers to fill
covers-series-badges = Series numbers on covers
covers-kw-previews = thumbnails
covers-kw-stretch = aspect ratio, margins, borders, fit
covers-kw-series = badges
covers-format-tags = Formats on books
covers-kw-formats = pdf, epub, cbz, fb2, file type, extension, badges
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Stacks
covers-value-latest = Last read
covers-value-icons = Icons
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Folders look like
# Its cover stands for the folder.
covers-last-read = The book read last
# A heading over what is shown on a cover.
covers-on = On covers
# A switch: each book of a series shows its number on the cover.
covers-series = Series
# A switch: the kind of file, such as PDF.
covers-format = Format
covers-format-note = A small label such as PDF or FB2 on the cover.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Stretch to fill
# A heading: how far a book is read, under its cover.
covers-progress = Progress
# A solid line, or dots.
covers-bar-line = Line
covers-bar-dots = Dots
# A switch: the line is longer for longer books.
covers-bar-longer = Longer for longer books
progress-style-search = Progress bar style
progress-length = Bar length follows book length
progress-kw-style = reading, percent, dots, style
progress-kw-length = size, pages, by length
# A button and a title.
folders-add = Add a folder
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Get dictionaries

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Top & bottom bars
page-layout-top = Top bar
page-layout-bottom = Bottom bar
page-layout-progress-only = Progress line only
page-layout-none = No bars
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Tap for the previous page
zones-side = Narrow strip
zones-half = Half of the page
zones-swipes-note = Swipes always work.
# Under the choice Off of Tapping the page.
zones-off-note = Only swipes work. Sideways turns the page, up opens the menu, down opens quick settings. Links still open with a tap.
zones-kw-label = touch, turn pages, left-handed
zones-kw-corner = remove bookmark, bookmark, tap the top-right corner
zones-kw-word-mark = reading mark, double-tap, where I stopped, double-tap a word, mark your place, double-tap a word to mark your place
zones-kw-rtl = rtl, arabic, hebrew, right-to-left, direction, flip, rtl page turns, flip page turns for RTL books
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Back
tap-zone-menu = Menu
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Screen pages
pages-book = Book pages
pages-numbers = Page numbers
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = For Contents, Notes and Search. The number at the bottom of the page is set in Layout.
pages-notes-out-search = Don’t count notes in progress
pages-notes-skip-search = Jump over notes when turning pages
# How many letters make one page.
pages-letters = Letters on one page
pages-letters-label = If a book has no page numbers
pages-notes-label = Notes at the end of a book
pages-notes-out = Don’t count them in progress
pages-notes-skip = Jump over them when turning
pages-kw-chars = generated, characters, book page, stable pages, characters per page
pages-kw-hide-notes = footnotes, endnotes, hidden, non-linear, percentage
pages-kw-skip-hidden = footnotes, endnotes, notes, non-linear, page turns
reading-swap-buttons = Swap page buttons
reading-swap-buttons-note = Each button turns the other way.
reading-double-tap = Double-tap to turn pages
reading-double-tap-note = Double-tap the back or the side of the Kindle to go to the next page.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Turning pages
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = On
# They do nothing.
tap-turns-off = Off
reading-fast-turns-line = Pages are rough while flipping fast, then turn sharp.
reading-rtl-turns = Right-to-left books turn the other way
reading-koreader = Check KOReader progress
reading-kw-swap = reverse, keys
reading-kw-double-tap = tap, back, frame, gesture, next page
reading-kw-koreader = sync, position, koreader, progress sync, check
highlights-kw-style = underline, strikethrough
highlights-kw-colour = color
# A heading over the style and the colour of new highlights.
highlights-new = New highlights
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Mark
highlights-style-search = Style of new highlights
highlights-colour-search = Colour of new highlights
# A heading over the marks a tap makes.
highlights-marks = Marks
highlights-reading-mark = Double tap a word to mark the place
highlights-corner = Tap the top corner to bookmark
text-value = { $font }, { $size } pt
text-sample-1 = The sea lay flat and pale under the early light, a single line of gulls turning slowly above the harbour wall.
text-sample-2 = She folded the letter twice, tucked it between the pages, and set out along the cliff path before the mist lifted.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Book cover
sleep-show-pictures = Pictures
# Pictures come one after another, by their names.
sleep-order-in-order = In order
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = Fill
# The same for a picture.
sleep-picture-fill = Fill
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = White
sleep-bg-black = Black
sleep-subfolders-note = Pictures in subfolders of verso/sleep aren’t used.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Show
sleep-show-search = Sleep screen shows
# A heading in Settings, Screen.
sleep-heading = When it sleeps
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Cover
sleep-cover-search = Sleep cover
sleep-pictures-search = Sleep pictures
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Cover in a book, else pictures
# A tile and a value: all of the cover shows.
sleep-size-whole = Whole
# The same for a picture.
sleep-picture-whole = Whole
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Black sides
sleep-sides-white = White sides
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Whole, black sides
sleep-cover-value-white = Whole, white sides
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Show them
# In random order.
sleep-order-shuffled = Shuffled
# A tile that opens the choice of one picture.
sleep-always-one = Always the same one
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Size
sleep-behind-label = Behind the picture
# Behind a picture stays the page that showed before.
sleep-bg-page = Page
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Put pictures in verso/sleep by USB or Wi-Fi transfer.
sleep-pictures-count =
    { $ready ->
        [0] No pictures yet, so the book cover shows. Put PNG or JPEG files in verso/sleep by USB or Wi-Fi transfer.
        [one] { $ready } picture. Put more in verso/sleep by USB or Wi-Fi transfer.
       *[other] { $ready } pictures. Put more in verso/sleep by USB or Wi-Fi transfer.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] No pictures yet, so the book cover shows. Skipped: { $skipped }. Put PNG or JPEG files in verso/sleep by USB or Wi-Fi transfer.
        [one] { $ready } picture. Skipped: { $skipped }. Put more in verso/sleep by USB or Wi-Fi transfer.
       *[other] { $ready } pictures. Skipped: { $skipped }. Put more in verso/sleep by USB or Wi-Fi transfer.
    }
sleep-kw-cover = sleep screen, screensaver, wallpaper, cover, fill, crop, bars, white, black
sleep-kw-pictures = sleep screen, screensaver, wallpaper, photo, image, shuffle, random, order, selected, fixed, single, fit, background, transparent
sleep-cover-fill-search = Sleep cover fills the screen
sleep-cover-background-search = Sleep cover background
sleep-order-search = Sleep picture order
# A row: the one picture that shows.
sleep-picture = Picture
sleep-fit-search = Sleep picture fit
sleep-background-search = Sleep picture background
sleep-kw-show = sleep screen, screensaver, wallpaper, cover, pictures
sleep-kw-cover-fill = screensaver, crop, zoom, scale, bars, fit
sleep-kw-cover-background = screensaver, white, black, bars
sleep-kw-order = screensaver, shuffle, random, single, fixed, one
sleep-kw-fit = screensaver, crop, scale
sleep-kw-background = screensaver, transparent, overlay, white, black

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = { $time } left in this chapter
sleep-line-book-time = { $time } left in the book
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Last page of this chapter
        [one] { $number } page left in this chapter
       *[other] { $number } pages left in this chapter
    }
sleep-line-book-pages =
    { $count ->
        [0] Last page of the book
        [one] { $number } page left in the book
       *[other] { $number } pages left in the book
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Last page
        [one] { $number } page left
       *[other] { $number } pages left
    }
# A row and a title: a line of text about the book.
sleep-line = Line under the cover
sleep-line-show = Show it
sleep-line-show-search = Show the line under the cover
# The value of the row Line under the cover: there is no line.
sleep-line-off = Off
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = In this chapter
sleep-line-book = In the book
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Progress line
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Time left
sleep-line-pages-left = Pages left
sleep-line-title = Title
sleep-line-percent = Percent
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = None
sleep-line-progress-chapter = Chapter
sleep-line-progress-book = Book
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = time left
sleep-line-summary-pages = pages left
sleep-line-summary-title = title
sleep-line-summary-percent = percent
sleep-line-summary-progress = progress
# The line under the cover of a finished book.
sleep-line-finished = Finished
sleep-kw-line = sleep, sleep screen, screensaver, progress, bar, time left, minutes, percent, pages, chapter, title

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = Google Translate is active. Your saved DeepL { $tier } key is kept if you switch back.
translate-note-deepl-with-key = Using your saved DeepL { $tier } API key. Languages DeepL doesn’t support fall back to Google Translate.
# A row and a title; its value is Google or DeepL.
translate-title-with = Translate with
translate-note-key = Google works at once. DeepL needs a free key from its website.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Type the key
translate-change-the-key = Change the key
translate-remove-the-key = Remove the key
translate-send-key = Send it over Wi-Fi
translate-send-key-search = Send the DeepL key over Wi-Fi
translate-deepl-key = DeepL API key
translate-key-saved = DeepL API key saved
translate-enter-api-key = Enter an API key
# A heading over Google and DeepL.
translate-provider = Provider
translate-provider-search = Translation provider
translate-remove-key-search = Remove DeepL key
translate-key-removed = DeepL API key removed
translate-kw-provider = deepl, google
translate-kw-key = token
translate-kw-transfer = paste, key
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } is ready
# A button: opens the question about the update.
updates-button = Update
# The top of Updates: the version that is ready, and the line under it.
updates-ready = { -app-name } { $version } is ready
updates-size-and-date = { $size }, from { $date }.
updates-file-ready = Ready to install from a file on your { $device }.
updates-file-waiting = On your { $device }, waiting for more files.
updates-you-skipped = You skipped it.
updates-you-have = You have { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = You have a development build of { $version }.
# In place of a version that is ready.
updates-up-to-date = Up to date
# A row: what changed in every version.
updates-all-changes = All changes
# A button: this version isn’t offered again.
updates-skip = Skip this one
updates-refused-older = { $name } is for an older version.
updates-refused-not-release = { $name } isn’t a release zip from 0.6.0 or later.
updates-refused-needs-newer = { $name } needs a newer version first.
updates-refused-not-ours = { $name } isn’t one of this app’s own releases, so it was ignored.
updates-refused-damaged = { $name } is damaged.
updates-dev-on = Developer mode on
updates-dev-off = Developer mode off
updates-dev-off-restart = Developer mode off. Restart the { $device } to let it sleep.
updates-install-search = Install update
# A row; its value is the version’s number.
updates-version = Version
# A row and a heading.
updates-check = Check for updates
# A button.
updates-check-now = Check now
updates-checked = Checked: { $when }
# A row and a title.
updates-whats-new = What’s new
updates-auto-off = Off. Only Check now looks for updates.
updates-auto-dev = Off for development installs.
# Under updates-auto-check.
updates-auto-when = When the app starts or wakes with Wi-Fi on
updates-auto-check = Check automatically
updates-auto-check-search = Check for updates automatically
updates-go-back = Go back to { $version }
updates-kw-version = about, build
updates-kw-check = upgrade, new version
updates-kw-whats-new = release notes, changes
updates-kw-go-back = downgrade, rollback, previous version
# Under Wi-Fi, while it changes.
wifi-note-turning-on = Turning on…
wifi-note-turning-off = Turning off…
wifi-note-checking = Checking Wi-Fi…
wifi-note-on-ssh = On. Turning Wi-Fi off also stops SSH.
wifi-note-unknown = Couldn’t read Wi-Fi state. Reopen Settings to retry.
wifi-auto-label = Automatic Wi-Fi
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = On
# A tile, and the value of the row Wi-Fi.
wifi-off = Off
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Automatic
wifi-off-about = Stays off until you turn it on.
wifi-on-about = Stays on.
wifi-automatic-about = Turns on only when something needs it. Saves battery.
wifi-note-until-sleep = On until the { $device } sleeps, then Automatic.
wifi-transfer = Wi-Fi transfer
transfer-ask-code = Ask for a code
transfer-ask-code-note = Off: anyone on this Wi-Fi can send books and see yours
wifi-kw-wifi = wireless, network, internet
wifi-kw-auto = wireless, network, automatic wi-fi, wifi
wifi-kw-transfer = upload, send, computer, browser, require code
wifi-kw-code = require code, code, pin, password, pairing, sign-in
wifi-kw-ssh = terminal, remote, developers, ssh server
# Under SSH, while it changes.
ssh-note-starting = Starting…
ssh-note-stopping = Stopping…
ssh-note-off = For geeks: control the { $device } from a computer.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    or root@{ $ip }. Keeps running after Exit. Turn it off to save battery.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    Keeps running after Exit. Turn it off to save battery.
ssh-note-waiting-wifi = On. Waiting for Wi-Fi to connect…
ssh-note-no-wifi-connection = On, but Wi-Fi hasn’t connected. Check the network in { $device } settings.
ssh-note-no-network = On, but there’s no network. Turn on Wi-Fi to connect.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Automatic
sync-dir-manual = Manual
# A choice: another server than the ones named.
sync-preset-another = Another
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Off
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = just now
sync-ago-minutes =
    { $count ->
        [one] { $count } minute ago
       *[other] { $count } minutes ago
    }
sync-ago-hours =
    { $count ->
        [one] { $count } hour ago
       *[other] { $count } hours ago
    }
sync-ago-earlier = earlier
sync-note-wrong-login = Wrong username or password. Automatic sync waits until you change the login.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Synced: { $when }
sync-note-unreachable = Couldn’t reach the server. Last try: { $when }.
sync-note-error = { $error }. Last try: { $when }.
sync-note-idle = Sends places not sent yet and checks the open book.
# A button.
sync-now = Sync now
sync-server-label = Server sync
sync-off-note = Pick up where you left off on a phone, a web reader or another e-reader, through a BookOrbit or KOReader sync server.
sync-amazon = Sync with Amazon’s reader
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Keep your place the same
sync-amazon-row = Amazon’s reader
sync-amazon-line = Keeps the same page in both.
sync-koreader-line = If the book was last read there, asks to go to that page.
sync-devices-line = Go on from the same page there. Needs an account.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Syncing
sync-when = When
sync-when-search = When to sync
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = opening
sync-when-waking = waking
sync-when-closing = closing
sync-kw-when = sync, sync options, automatic, manual, open, wake, interval, wi-fi, battery
# The tiles of the panel When.
sync-get-label = Get the newer place
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = Opening a book
sync-get-wake = Waking up
# A heading: when the place is sent to the server.
sync-send-label = Send my place
sync-send-closing = When I close a book or it sleeps
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = While reading too
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Off
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [one] Every minute
       *[other] Every { $count } minutes
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Lowest battery for turning Wi-Fi on to sync
sync-what-to-send = What to send
sync-what-to-send-search = What to send to the server
sync-kw-what = sync, highlights, notes, title, author, details, metadata
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Place
sync-send-value-highlights = highlights
sync-send-value-details = title
sync-send-highlights-tile = Highlights and notes
sync-send-details-tile = Title and author
sync-send-only-place = This server takes only your place.
sync-send-with-place = They go with your place.
sync-send-not-encrypted = This server isn’t encrypted: others on the network can read it.
sync-same-book = How to recognise the same book
sync-kw-match = sync, match, file name, contents, document, binary, calibre, find books by
# How the same book is recognised on two devices.
sync-match-contents = By what is in the file
sync-match-filename = By the file name
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Bring over once
sync-from-koreader = From KOReader
sync-from-koreader-line = Copies the last page of every book, and highlights
sync-from-amazon = From Amazon’s reader
sync-from-amazon-line = Copies the last page of every book
sync-kw-amazon = sync, position, progress, kindle, amazon, progress sync
sync-kw-sync = sync, position, bookorbit, koreader, crosspoint, readest, server, progress sync
sync-kw-send = sync, position, automatic, manual, push
sync-kw-actions = check, send
sync-koreader-note = KOReader’s public server. Create the account in KOReader first.
sync-bookorbit-note = Use the login from Settings, KOReader in BookOrbit.
sync-crosspoint-library-note = Create an account in the CrossPoint Sync app or on its website first. The app hides books without a title or file name by default.
# Rows and fields for the login to the server.
sync-username = Username
sync-password = Password
sync-test-the-connection = Test the connection
# The value of Test the connection.
sync-test-running = Testing…
sync-test-works = Works
sync-enter-password = Enter a password
sync-server-search = Sync server
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Sync server
# In place of an address or a login that isn’t typed yet.
sync-not-set = Not set
sync-address = Address
sync-address-search = Sync server address
sync-login = Username and password
sync-name-and-password = Name and password
sync-password-missing = The password is missing
sync-test-unreachable = Couldn’t reach the server.
sync-test-error = { $error }.
sync-test-bookorbit-login = Wrong username or password. Use the login from Settings → KOReader in BookOrbit, not your BookOrbit sign-in.
sync-server-kw-preset = bookorbit, koreader, crosspoint, readest, kosync
sync-server-kw-address = server, url
sync-server-kw-login = login, account, user name, sign in, sign out
sync-server-kw-test = check, login
sync-readest-note = Your place in EPUB books only. Readest applies it when a book next opens.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Sign in with Readest
sync-readest-sign-in-again = Sign in again
sync-readest-account = Signed in as { $username }
sync-readest-getting-code = Getting a code…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Scan the QR code, or open { $link } and enter this code:
sync-readest-waiting = Waiting for approval…
sync-readest-sign-out = Sign out
sync-readest-signing-out = Signing out…
sync-readest-sign-out-anyway = Sign out anyway
sync-readest-signed-out = Readest signed this { $device } out
sync-readest-note-signed-out = Readest signed this { $device } out. Automatic sync waits until you sign in again.
sync-readest-err-expired = The sign-in code expired
sync-readest-err-refused = Readest refused the sign-in
sync-readest-err-network = Couldn’t reach Readest: { $error }
sync-readest-err-status = Readest answered { $code }
sync-readest-err-unreadable = Readest’s answer couldn’t be read
sync-readest-err-storage = Couldn’t save the Readest login
sync-readest-err-key-id = The saved Readest key id isn’t valid
sync-send-details = Send book details
sync-server-kw-details = sync, metadata, title, author, file name
sync-send-highlights = Send highlights
sync-send-highlights-readest-note = Notes, colours and edits don’t carry over.
sync-send-highlights-unsupported = The server doesn’t take highlights.
sync-server-kw-highlights = sync, highlights, notes, clippings
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Never
sync-opt-always = Always
sync-opt-check-open = Check when a book opens
sync-opt-check-wake = Check when the { $device } wakes
sync-opt-send-reading = Send while reading
sync-opt-turn-wifi = Turn Wi-Fi on to sync
sync-opt-wifi-manual-note-place = Only used with Automatic Wi-Fi (Settings → General → Wi-Fi).
sync-opt-kw-check-open = sync, check, open, book
sync-opt-kw-check-wake = sync, check, wake, sleep
sync-opt-kw-send-every = sync, send, interval, reading, minutes
sync-opt-kw-wifi = sync, wireless, battery
sync-opt-match-note = Choose the same on every device.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Dictionary folder settings couldn’t be read, so only the app’s own folder is searched. { $error }
dicts-warn-folder-absent = { $folder } is not available.
dicts-warn-folder-limit = { $folder } has too many files; some dictionaries may be missing.
dicts-warn-sets-not-added = New dictionaries couldn’t be added to sets. { $error }
dicts-warn-prefs-unreadable = Dictionary preferences couldn’t be read, so every dictionary is on, in the order found. Changing a dictionary replaces the saved preferences. { $error }
dicts-err-forget-found = Only a missing dictionary can be forgotten. Tap Look again in Folders first.
dicts-err-delete-failed = Couldn’t delete the dictionary. { $error }
dicts-err-delete-missing = This dictionary is no longer installed.
dicts-err-delete-not-native = Only a dictionary in the app’s own folder can be deleted here.
dicts-err-delete-read-detail = The installed dictionaries couldn’t be read.
dicts-err-delete-stopped = The dictionary service stopped. Try again.
dicts-err-prefs-reread = Dictionary preferences could be read again, so nothing was changed. Make the change again.
dicts-err-prefs-too-big = Dictionary preferences exceed the 1 MiB limit. Remove unused sets or forget missing dictionaries first.
dicts-assigned-to = Assigned to { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Built-in
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = On
dicts-dictionary-off = Off
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Text size
# A button.
dicts-delete = Delete
dicts-delete-dictionary-message = Delete “{ $name }”? Its files are removed from the app’s dictionaries folder, and it is forgotten in every set. This can’t be undone.
dicts-delete-dictionary-title = Delete dictionary
dicts-delete-set-message = Delete “{ $name }”? Its dictionary order, on/off choices and languages are removed. Books that used it switch to the set for their language, or Default.
dicts-delete-set-title = Delete set
dicts-deleting = Deleting…
dicts-details = Details
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Where it is
dicts-details-file-in-folder = The file { $file }, in the folder { $folder }.
# A label; the reason is under it.
dicts-details-not-read = Couldn’t be read
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = Words in this language get no base forms until it can be read. Look again, in Folders, tries again.
dicts-details-from-get-more = From Get more
# The page of a language’s word forms.
dicts-details-forms-from = Where they are from
dicts-details-hunspell = The Hunspell dictionary { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Files in the hunspell folder
# A label over files that aren’t used.
dicts-details-unused = Not used
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. This language has its own word forms.
dicts-details-unused-first = { $files }. Only the first one by name is used.
dicts-edit-language-codes = Edit language codes
dicts-editor-languages-placeholder = Language codes
dicts-enter-set-name = Enter a set name
# A row and a title.
dicts-folders = Folders
dicts-hint-new = New sets start with every dictionary off. Turn them on in the order you want them tried.
dicts-invalid-language-tag = Invalid language tag
# A label; the languages are beside it.
dicts-languages = Languages
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Needs preparation
dicts-not-read = Read error
# A dictionary whose files aren’t there any more.
dicts-missing = Missing
dicts-missing-details = This dictionary is no longer on disk. Its order and on/off choices are kept in every set until you forget it.
# A button: a new set of dictionaries.
dicts-new-set = New set
dicts-not-installed = Not installed
dicts-note-checking = Checking dictionaries…
dicts-note-empty-set = No dictionaries found. Add a folder or copy StarDict files into the app’s dictionaries folder.
dicts-wordforms-note = Hold “went”, and the dictionary finds “go”.
dicts-problems-title = Dictionary problems
dicts-retry-reading = Retry reading
dicts-save-prefs-error = Couldn’t save dictionary preferences: { $error }
# The name of the set for every language without its own.
dicts-set-default = Default
dicts-set-no-languages = No languages assigned
dicts-title = Dictionaries
# A row and a title: dictionaries to download.
dicts-title-get-more = Get more
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Sets for languages
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Tap to see what couldn’t be read
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Looking up
# A field: what the set is called.
dicts-set-name = Name
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } word.
       *[other] { $shown } words.
    }
dicts-from-get-more = From Get more.
dicts-in-folder = In { $folder }.
dicts-delete-pack-message = Delete “{ $name }”? You can download it again from Get more.
dicts-missing-note = Missing. Its files aren’t there any more.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Move up
dicts-move-down = Move down
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Forget
dicts-cannot-move = Couldn’t move this dictionary. Tap Look again in Folders and try again.
# The size of the text in a lookup.
dicts-lookup-same-size = Same as the book
dicts-lookup-same-search = Lookup text as in the book
dicts-lookup-size-search = Lookup text size
dicts-sets-default-sub = For every other language
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } on
       *[other] { $count } on
    }
dicts-sets-note = A set has its own dictionaries and their order.
dicts-new-set-search = New set of dictionaries
dicts-languages-note = Books in these languages use this set. A language has one set: switching it on here takes it from the other.
dicts-kw-get-more = get dictionaries, download, install, wiktionary, thesaurus
dicts-kw-lookup-size = lookup card, small card, font size, automatic, pop-up
dicts-kw-sets = dictionary sets, languages, order, assign
dicts-kw-wordforms = hunspell, base forms, stems, inflection, russian
dicts-kw-folders = stardict, rescan, scan, koreader, files
dicts-title-new-set = New set
dicts-title-set = Dictionary set
dicts-title-set-languages = Set languages
dicts-unavailable = That dictionary is no longer available
dicts-unreadable-tap = Couldn’t be read · Tap for details
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Word forms
dicts-wordforms-builtin-detail = Built into the app.
dicts-wordforms-details-title = Word forms: { $language }
dicts-wordforms-unsupported-note = The Hunspell dictionary { $dictionary } uses the { $encoding } encoding, which the app can’t read, so words in this language get no base forms. Install a UTF-8 copy of it, then tap Look again in Folders.
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } needs attention
       *[other] { $count } need attention
    }
# The value of the row Word forms.
dicts-wordforms-none = None installed
dicts-wordforms-not-installed-note = Not installed. When a release offers the word forms of this language, they are in Settings → General → Updates → Downloads.
dicts-wordforms-offer-sub = Not installed · A { $size } download
dicts-wordforms-russian-available = Russian available
dicts-wordforms-unsupported-sub = Unsupported encoding { $encoding } · use a UTF-8 copy
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Highlight
lookup-action-note = Note
lookup-action-search = Search
lookup-action-select-more = Select more
# A button on the bar over a book: opens the search.
lookup-bar-search = Search
lookup-base-forms-of =
    { $count ->
        [one] Base form of “{ $query }”
       *[other] Base forms of “{ $query }”
    }
lookup-char-count =
    { $count ->
        [one] { $count } character
       *[other] { $count } characters
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Chosen
lookup-choice-this-book = This book
lookup-choose-language = Choose language
# While an online lookup waits.
lookup-connecting-wifi = Connecting to Wi-Fi…
# A button: gets a dictionary.
lookup-download = Download
lookup-download-size = Download ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } entry
       *[other] { $count } entries
    }
lookup-forms-hint = Russian word forms find base forms like читать for читала.
lookup-incomplete = Search incomplete: some dictionaries couldn’t be read. Open Dictionaries for details.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count =
    { $count ->
        [one] { $count } found
       *[other] { $count } found
    }
lookup-layout-error = Couldn’t lay out this text: { $error }
lookup-looking-up = Looking up…
lookup-entry-no-text = This entry has no supported text definition.
lookup-entries-omitted = [Further entries omitted]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (base form)
lookup-match-parts = { $headwords } (parts)
lookup-miss =
    { $count ->
        [one] Not in your dictionary.
       *[other] Not in your { $count } dictionaries.
    }
lookup-miss-hint = Tap the pencil to fix the word, or look on Wikipedia.
lookup-miss-long-hint = Try another dictionary set.
lookup-msg-disabled = All dictionaries are disabled. Open Dictionaries to enable one.
lookup-msg-none-found = No dictionaries found. Get one in Settings → Reading → Dictionaries → Get more. Or copy a StarDict dictionary to the app’s dictionaries folder, then tap Look again in Folders there.
lookup-nothing-here = Nothing here
lookup-parts-of = Parts of “{ $query }”
lookup-picker-choose-set = Choose a set for this book
lookup-picker-no-languages = No assigned languages
lookup-provider-deepl-api-key = With your API key
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = Google answers. DeepL doesn’t translate from: { $language }
lookup-provider-deepl-no-into = Google answers. DeepL doesn’t translate into: { $language }
lookup-provider-google = Google Translate
lookup-provider-google-sub = No setup needed
lookup-read-error = Couldn’t read this entry. Open Dictionaries for details, or choose another result.
lookup-save-prefs-error = Couldn’t save dictionary preferences
# A button and a key: looks up the word typed.
lookup-submit = Look up
# Tabs of a lookup: one word.
lookup-tab-dictionary = Dictionary
lookup-tab-translate = Translate
lookup-tab-wikipedia = Wikipedia
lookup-translate-already-in = Already in this language: { $language }
lookup-translate-already-in-body = It’s in the language you translate into. Choose another one for it.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Auto
lookup-translate-auto-detected = Auto ({ $language })
lookup-translate-detect-auto = Detect automatically
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · DeepL doesn’t translate from: { $language }
lookup-translate-fallback-into = { $service } · DeepL doesn’t translate into: { $language }
lookup-translate-fallback-no-key = { $service } · No DeepL key saved
lookup-translate-into-which = Translate into which language?
# In place of the translation.
lookup-translate-waiting = Translating…
lookup-wifi-off = Wi-Fi is off.
lookup-wifi-off-hint = Wikipedia and Translate need it. Dictionaries work without it.
lookup-wifi-on = Turn on Wi-Fi
lookup-wiki-empty-article = This article has no text to show.
lookup-wiki-nothing-hint = Tap the pencil to change the words, or choose another language.
lookup-wiki-opening = Opening “{ $title }”…
# A heading over more articles.
lookup-wiki-other-matches = Other matches
lookup-wiki-redirected = Redirected from “{ $from }”
lookup-wiki-result-count =
    { $count ->
        [one] { $count } result
       *[other] { $count } results
    }
lookup-wiki-searching = Searching Wikipedia ({ $language })…
online-err-busy = Too many requests from this network. Wait a minute, then retry.
online-err-choose-another-language = Choose another language.
online-err-connecting = Try again in a moment.
online-err-no-article = It may have been moved or deleted.
online-err-no-connection = Check that a saved network is in range, then retry.
online-err-query-too-long = Look up a few words at a time.
online-err-quota = You’ve reached your monthly character limit. Switch to Google in Settings, or try again later.
online-err-refused = It answered “{ $code }”. Try again later.
online-err-status = It answered with error { $code }. Try again later.
online-err-text-too-long = Select up to 4,000 characters at a time.
online-err-timeout = The connection may be slow.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = { $service } is busy
online-err-title-connecting = Wi-Fi is still connecting
online-err-title-language = { $service } doesn’t have this language
online-err-title-no-article = No article found
online-err-title-no-connection = Couldn’t connect to Wi-Fi
online-err-title-problem = { $service } had a problem
online-err-title-query-too-long = Too long to look up
online-err-title-quota = { $service } quota exceeded
online-err-title-same-language = Both languages are the same
online-err-title-text-too-long = Too long to translate
online-err-title-timeout = { $service } took too long to answer
online-err-title-tls = Couldn’t make a secure connection
online-err-title-unauthorized = { $service } rejected the API key
online-err-title-unreachable = Couldn’t reach { $service }
online-err-title-wifi-off = Wi-Fi is off
online-err-tls = Check that the { $device }’s date and time are right, then retry.
online-err-too-large = The answer is too large to show.
online-err-unauthorized-place = Check your DeepL API key in Settings → Reading → Dictionaries → Translate with, or paste it in Wi-Fi transfer.
online-err-unreachable = This network may have no internet access.
online-err-unreadable = The answer couldn’t be read.
online-err-wifi-off-turn-on = Turn it on in quick settings or in { $device } settings, then retry.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Turning pages
setup-page-books = Your books
setup-page-readers = From your other readers
setup-page-ready = Ready
setup-page-count = { $current } of { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Back
setup-next = Next
setup-skip-setup = Skip setup
# Where "Skip setup" doesn’t fit.
setup-skip = Skip
setup-start = Start
setup-welcome-title = Welcome to { -app-name }
setup-welcome-subtitle = A few choices before you start. All of them can be changed later in Settings.
setup-hand-question = Which hand holds the { $device }?
setup-hand-note = Menus and buttons open on that side, under your thumb.
# The answers to the question which hand holds the device.
setup-hand-left = Left hand
setup-hand-right = Right hand
setup-turning-intro = A sideways swipe always turns the page. Taps can too:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Tap a side
setup-tap-half = Tap a half
setup-only-swipes = Only swipes
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Try it
setup-try-next = Next page
setup-try-here = You tapped here
setup-try-off = A tap does nothing
setup-corner = Bookmark by a tap on the top corner
setup-books-intro = Books show from these folders and from the folders inside them.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = No books on the { $device } yet?
# The same place when there are some.
setup-more-books = More books
setup-transfer-line = From a phone or a computer
setup-catalogs-line = Free books, and your own server
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Places in { $count } book
       *[other] Places in { $count } books
    }
# $found is that list.
setup-koreader-found = { $found }. KOReader’s own files don’t change.
# A heading.
setup-amazon = Amazon’s reader
setup-same-place = Keep the same place in both
setup-same-place-line = For books that both can open
setup-store-books = Show books from the Kindle Store
setup-store-books-line = They open in Amazon’s reader
setup-amazon-bring = Bring over places
setup-amazon-places =
    { $count ->
        [one] { $count } book you read there
       *[other] { $count } books you read there
    }
setup-updates-line = Only while Wi-Fi is on
setup-ready-again = This page is also in Settings, General, Help.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Swipe up
gesture-menu-line = The book’s menu: text, contents, notes, search, Library
gesture-drawer = Swipe down from the top
gesture-drawer-line = Light, Wi-Fi, dark mode, Settings
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, dark mode, Settings
gesture-word = Hold a word
gesture-word-line = Its meaning. Drag on to select text and mark it
gesture-mark = Double tap a word
gesture-mark-line = A reading mark, to find your line again
gesture-light = Hold the edge and slide
gesture-light-line = More light or less
transfer-stop-title = Stop Wi-Fi transfer?
transfer-stop-message = A file is still being received. Stopping now will cancel it.
transfer-keep-waiting = Keep waiting
# A button.
transfer-stop-button = Stop
transfer-again-title = Start Wi-Fi transfer again?
transfer-again-message = A file is still being received. Starting again will cancel it.
transfer-starting-again = Starting again…
transfer-restart-question = Restart the app?
transfer-restart-button = Restart
transfer-exit-button = Exit
transfer-restart-own-files = You changed the app’s own files. It reads them when it starts, and until then it may write over your changes.
transfer-exit-message = You changed the app’s data over Wi-Fi. Exit and open it again to apply your changes; until then it may save over them. Exit doesn’t save.
# A short message.
transfer-later-toast = Your changes may be lost until the app starts again.
transfer-restarting = Restarting…
# While it works.
transfer-stopping = Stopping…
transfer-start-again = Start again
transfer-saved-networks = The networks saved in { $device } settings are used.
transfer-starting-title = Turning on Wi-Fi…
transfer-waiting-title = Waiting for Wi-Fi to connect…
transfer-no-network-title = Wi-Fi hasn’t connected
transfer-no-network-note = Check the network in { $device } settings, then try again.
transfer-stopped-title = Wi-Fi transfer stopped
transfer-stopped-idle-note = It stops after 10 minutes without activity, to save battery.
transfer-stopped-slept-note = It stops while the { $device } sleeps.
transfer-failed-wifi-title = Couldn’t turn on Wi-Fi
transfer-failed-wifi-note = Try again, or turn Wi-Fi on in { $device } settings.
transfer-failed-port-title = Port 80 is in use
transfer-failed-port-note = Another program on the { $device } is using it.
transfer-failed-server-title = Couldn’t start Wi-Fi transfer
transfer-failed-server-note = Try again. verso.log has the details.
transfer-open-prompt = On your phone or computer, open
# Under the address: another one that also works.
transfer-or-ip = or { $ip }
# Over the number to type in the browser.
transfer-code-label = Code
transfer-picture-note = The picture has the code in it. Both must be on the same Wi-Fi.
transfer-locked-back = Too many wrong codes. Tap Back, then open Wi-Fi transfer again for a new code.
transfer-no-code-open = Anyone on this Wi-Fi can open it.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = Receiving, { $percent }%
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = In { $folder }
# In place of the code.
transfer-locked-label = Sign-in locked
transfer-no-code-label = No code needed
# A heading over the books and files that came.
transfer-received-label = Received
transfer-received-empty = Books and dictionaries you send show up here.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = Deleted: { $name }
transfer-activity-dictionary = Dictionary: { $name }
transfer-setting-catalogs-saved = Catalogs saved from the web page
transfer-setting-sync-saved = Sync login saved
transfer-setting-translate = Translate: { $provider }
# A button.
calibre-disconnect = Disconnect
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Disconnected
calibre-slept-note = The connection stops while the { $device } sleeps.
calibre-searching-title = Looking for calibre…
calibre-start-note = In calibre, click Connect/share, then Start wireless device connection.
calibre-connecting-title = Connecting to { $host }…
calibre-connected-title = Connected to “{ $library }”
calibre-connected-note = On { $host }. Send books from calibre, and they appear in your library.
calibre-not-found-title = Calibre not found
calibre-not-found-here = In calibre, click Connect/share, then Start wireless device connection. Your computer must be on the same Wi-Fi network. If it still isn’t found, type the address calibre shows in Address below.
calibre-failed-address-here = Check Address below. It looks like 192.168.1.20:9090.
calibre-failed-connect-typed-here = Check Address below, and that calibre’s wireless device connection is on.
calibre-wrong-password-here = Calibre asks for a password. Check Password below.
calibre-failed-address-title = Calibre’s address isn’t valid
calibre-failed-connect-title = Couldn’t connect to { $host }
calibre-failed-connect-note = Check that calibre’s wireless device connection is still on, then try again.
calibre-failed-library-title = Can’t receive books
calibre-failed-lost-title = Connection lost
calibre-failed-lost-note = Calibre or the Wi-Fi network stopped answering.
calibre-ended-title = Calibre disconnected
calibre-ended-note = Calibre ended the connection.
calibre-wrong-password-title = Wrong password
calibre-busy-title = Calibre is busy
calibre-busy-note = Calibre is connected to { $device }. Disconnect it there, then try again.
# The same where the device’s name isn’t known.
calibre-busy-note-other = Calibre is connected to another device. Disconnect it there, then try again.
# A heading over the books that came.
calibre-received-label = Received
calibre-received-empty = Books you send from calibre show up here.
calibre-receiving = Receiving “{ $title }”
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } of { $total }
calibre-received =
    { $count ->
        [one] { $count } book received
       *[other] { $count } books received
    }
calibre-deleted =
    { $count ->
        [one] { $count } book deleted
       *[other] { $count } books deleted
    }
# After a book’s name.
calibre-not-received = not received
# A button.
calibre-connect = Connect to calibre
calibre-connect-first = First, in calibre: Connect/share, then Start wireless device connection.
calibre-kw-connect = calibre, wireless, send to device
calibre-address = Calibre address
# calibre’s address, on calibre’s own page.
calibre-row-address = Address
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Automatic
calibre-kw-address = ip, host, port, server
calibre-address-invalid = Type an address like 192.168.1.20:9090.
calibre-address-is-catalog = Catalog addresses go in Library → Catalogs.
calibre-password = Password
# The value of the row Password: calibre asks for none.
calibre-password-none = None
calibre-kw-password = password
calibre-folder-default = In the first library folder
calibre-folder-default-sub = In { $folder }
calibre-err-no-library-folder = Add a library folder first.
calibre-err-records-read = Couldn’t read the list of books calibre sent.
calibre-err-records-save = Couldn’t save the list of books calibre sent: { $error }
calibre-err-file-name = Couldn’t pick a file name: { $error }
calibre-err-make-folder = Couldn’t make the folder { $folder }.
calibre-err-folder = Can’t send books to { $folder }: { $error }.
calibre-err-restart-first = Restart the app on the { $device } first.
calibre-err-name-taken = Another book from calibre is already on the { $device } under this name.
calibre-err-format = This kind of book can’t be read.
calibre-err-write = Couldn’t write the book: { $error }
calibre-err-save-book = Couldn’t save the book: { $error }
calibre-err-delete = Couldn’t delete { $name }: { $error }
# Buttons, here and in downloads-remove.
downloads-install = Install
downloads-remove = Remove
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } installed
       *[other] { $count } installed
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Installed, { $size }
downloads-line-from-file = From a file on your { $device }, { $size }
downloads-line-update-first = { $size }, update the app first
downloads-restarts-note = Installing and removing restarts the app. Your books and places stay as they are.
downloads-checking = Checking for downloads…
downloads-empty-title = No downloads yet
downloads-empty-note = Optional fonts and word forms show up here when a release offers them.
downloads-update-first = Update the app first
downloads-update-first-note-place = Downloads come from the newest release, { $version }. Update in Settings → General → Updates.
module-remove-title = Remove { $name }?
module-remove-message = The app restarts to Home to remove it. Its { $size } of files are deleted with the next update or download.
# A button: closes the question.
module-not-now = Not now
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }{ $download } download, { $unpacked } once installed. The app restarts to Home to install it.
module-install-from-file-message = { $about }Installs from the { $size } file on your { $device }, with no download. { $unpacked } once installed. The app restarts to Home to install it.
module-fonts-reopen-note = Books are laid out again. They may take longer to open the first time.
module-blocked-remove = Start the app normally to remove downloads.
module-blocked-install = Start the app normally to install downloads.
# Headings over dictionaries to download.
get-dicts-heading-books = In your books’ languages
get-dicts-heading-others = Other languages
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Installed
get-dicts-state-update = Update
get-dicts-state-waiting = Waiting
get-dicts-state-preparing = Preparing
get-dicts-state-unpacking = Unpacking
get-dicts-state-installing = Installing
get-dicts-state-removing = Removing
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Thesaurus: { $language }
get-dicts-licence = Licence: { $licence }.
get-dicts-source = Source: { $url }
get-dicts-search-placeholder = Language or dictionary
get-dicts-row-percent = { $percent }%
get-dicts-row-needs-newer = Needs a newer version of the app
# The download failed.
get-dicts-failed = Failed
get-dicts-note-fetching = Getting the list of dictionaries…
get-dicts-note-stale = Showing the list from { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = Removed { $name }
get-dicts-toast-ready = { $name } is ready
get-dicts-empty-search = No dictionaries match
get-dicts-empty = No dictionaries to show
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, { $unpacked } on the { $device }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = { $unpacked } on the { $device }.
pack-panel-first = It’s first in your list of dictionaries.
pack-panel-last = It’s last in your list of dictionaries.
pack-panel-place = It’s number { $place } of { $count } in your list of dictionaries.
pack-panel-off = It’s turned off in your list of dictionaries.
pack-panel-charge = It’s a large download. Connect the charger first.
# A button: downloads the dictionary. One short word.
pack-panel-get = Get
pack-sheet-needs-newer-verso = It needs a newer version of the app.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Update
get-dicts-action-stop = Stop

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = Mon
weekday-short-2 = Tue
weekday-short-3 = Wed
weekday-short-4 = Thu
weekday-short-5 = Fri
weekday-short-6 = Sat
weekday-short-7 = Sun
weekday-long-1 = Monday
weekday-long-2 = Tuesday
weekday-long-3 = Wednesday
weekday-long-4 = Thursday
weekday-long-5 = Friday
weekday-long-6 = Saturday
weekday-long-7 = Sunday
stats-books-count =
    { $count ->
        [one] { $count } book
       *[other] { $count } books
    }
stats-books-empty-finished = No books finished yet.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes }m
stats-compact-pages = { $pages }p
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Daily goal
stats-days =
    { $count ->
        [one] { $count } day
       *[other] { $count } days
    }
stats-empty-note = Open a book and read a few pages. Your reading time, streaks and history will appear here.
stats-empty-title = No reading stats yet
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = All
# A choice: only finished books are listed.
stats-filter-finished = Finished
# The title of the page that lists only finished books.
stats-books-finished-title = Finished
stats-finished-on = Finished: { $date }
# What the goal counts: pages, or time.
stats-goal-kind-pages = Pages
stats-goal-kind-time = Time
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Goal met
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } page
       *[other] { $formatted } pages
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = Less
stats-legend-more = More
stats-no-time-logged = No time logged
stats-pages =
    { $count ->
        [one] { $formatted } page
       *[other] { $formatted } pages
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Removed
# A button: deletes the statistics.
stats-reset = Reset
stats-reset-book-title = Reset reading stats?
stats-reset-book-message = The reading time, pages and sessions of { $title } will be deleted. Its finished dates stay. This can’t be undone.
stats-reset-done = Reading stats reset
stats-reset-error = Couldn’t reset the reading stats
stats-save-goal-error = Couldn’t save the goal
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours }h
stats-short-hours-min = { $hours }h { $minutes }m
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = All time
stats-span-month = Month
stats-span-week = Week
stats-span-year = Year
stats-status-finished = Finished
# A tab: the list of books.
stats-tab-books = Books
# Between the thousands of a large number: 1,204.
stats-thousands-sep = ,
stats-title = Reading stats
# Less than a minute, in the shortest form.
stats-under-min-short = <1m
# In place of a book’s title.
stats-untitled = Untitled
# Nothing was read.
stats-zero-mins = 0 min
# The titles of a week and a year; a month’s is its name.
stats-week-this = This week
stats-week-last = Last week
stats-weeks-ago =
    { $count ->
        [one] { $count } week ago
       *[other] { $count } weeks ago
    }
stats-year-this = This year
stats-year-last = Last year
stats-years-ago =
    { $count ->
        [one] { $count } year ago
       *[other] { $count } years ago
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 } – { $d2 } { $month }
stats-week-dates-months = { $d1 } { $m1 } – { $d2 } { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = { $time } this week.
stats-week-now-part =
    { $time } this week, mostly { $part ->
        [morning] in the morning
        [afternoon] in the afternoon
        [evening] in the evening
       *[night] at night
    }.
stats-week-now-book = { $time } this week, mostly with { $book }.
stats-week-now-part-book =
    { $time } this week, mostly { $part ->
        [morning] in the morning
        [afternoon] in the afternoon
        [evening] in the evening
       *[night] at night
    } with { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, mostly { $part ->
        [morning] in the morning
        [afternoon] in the afternoon
        [evening] in the evening
       *[night] at night
    }.
stats-week-past-book = { $time }, mostly with { $book }.
stats-week-past-part-book =
    { $time }, mostly { $part ->
        [morning] in the morning
        [afternoon] in the afternoon
        [evening] in the evening
       *[night] at night
    } with { $book }.
stats-week-nothing = Nothing read this week.
stats-week-nothing-past = Nothing read that week.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } day in a row
       *[other] { $count } days in a row
    }
# Under a day’s bar.
stats-today = Today
# Over a month: "22 days, 8 in a row". $days is stats-days.
stats-month-line =
    { $days }, { $streak ->
        [one] { $streak } in a row
       *[other] { $streak } in a row
    }
# After a large number.
stats-total-hours =
    { $count ->
        [one] hour
       *[other] hours
    }
stats-total-minutes =
    { $count ->
        [one] minute
       *[other] minutes
    }
stats-year-finished =
    { $count ->
        [one] { $count } book finished
       *[other] { $count } books finished
    }
# When the statistics begin. $month is "March 2025".
stats-since = Since: { $month }
# The years before the ones listed.
stats-before-year = Before { $year }
# Read while the clock was ahead, in more than one later year.
stats-after-year = After { $year }
stats-when-title = When you read
# Parts of the day, under a chart.
stats-part-morning = Morning
stats-part-afternoon = Afternoon
stats-part-evening = Evening
stats-part-night = Night
# $weekday is the full name of a day of the week.
stats-habit-morning = Mostly: { $weekday }, in the morning
stats-habit-afternoon = Mostly: { $weekday }, in the afternoon
stats-habit-evening = Mostly: { $weekday }, in the evening
stats-habit-night = Mostly: { $weekday }, at night
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = a day
stats-longest-day = longest day
stats-most-in-a-row =
    { $count ->
        [one] day in a row
       *[other] days in a row
    }
stats-books-finished =
    { $count ->
       *[other] finished
    }
# "3 h 12", among large numbers. $minutes has two digits.
stats-hours-and = { $hours } h { $minutes }
# A day’s panel: "Wednesday 23", "1 h 10 min, 45 pages", and for each book
# "52 min, 21:18 – 22:10".
stats-day-heading = { $weekday } { $day }
stats-time-pages = { $time }, { $pages }
stats-time-range = { $time }, { $from } – { $to }
# A book’s panel: "Arthur Conan Doyle, 64%", what its numbers are, and when a
# session started: "23 Dec, 12:36".
stats-author-status = { $author }, { $status }
# Under a length of time in large letters: “3 h 12” read.
stats-book-read = read
stats-book-days =
    { $count ->
        [one] day
       *[other] days
    }
stats-book-pages =
    { $count ->
        [one] page
       *[other] pages
    }
# Under a number: words read in a minute.
stats-book-pace = words a min
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Goal for a day
# Little room: not longer than the English.
stats-goal-note = What counts, and how much
# In place of the daily goal: there is none.
stats-goal-off = Off

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = Added “{ $title }”.
web-book-added-as = Added “{ $title }” (saved as { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = done
web-book-done-rereading = done · re-reading { $percent }%
web-book-download-title = Download { $name }
web-book-finished-title = Finished: { $date }
web-book-gave-up = gave up
web-book-gave-up-progress = gave up · { $percent }%
web-book-invalid-header = { $name }: This file isn’t a valid { $format }. Use the Files tab for other files.
web-book-new = not started
web-book-not-supported = { $name }: only EPUB, PDF, FB2, MOBI, KFX, comic (CBZ, CBT), Markdown and text (TXT) books can be added here. Use the Files tab for other files.
# In place of a file’s name in web-book-download-title.
web-book-word = book
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Drop books here, or
web-books-empty = No books in the library yet.
web-books-formats = Accepts .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown, and .txt files.
# A heading over books that aren’t in any folder.
web-books-group-loose = Loose books
web-books-group-root-loose = { $root } (loose)
web-books-group-store-books = Store books
web-books-readonly-back = Books are read-only until the app restarts, because you changed its data in Files. Tap Back on the { $device }, then Restart.
web-books-search-empty = No books match “{ $query }”.
web-cancel = Cancel
web-catalog-add = Add catalog
web-catalog-address = Address
web-catalog-confirm-delete = This removes the catalog. Downloaded books stay in the library.
web-catalog-delete-failed = Couldn’t remove the catalog.
web-catalog-edit = Edit { $name }
web-catalog-empty = No catalogs yet. Add one to download books from it on this { $device }, over Wi-Fi.
web-catalog-http-hint = This catalog isn’t encrypted: your login can be read on the network.
web-catalog-name = Name
web-catalog-password = Password
web-catalog-password-hint = The password is never shown again: leave it empty to keep the saved one. This page isn’t encrypted, so others on the network could read the login: enter it only on a network you trust.
web-catalog-password-placeholder = Saved (leave empty to keep it)
# A field: what kind of catalog it is.
web-catalog-preset = Preset
web-catalog-readonly-back = Catalogs are read-only until the app restarts, because you changed its data in Files. Tap Back on the { $device }, then Restart.
web-catalog-remove = Remove
web-catalog-save = Add catalog
web-catalog-save-edited = Saved the catalog.
web-catalog-save-failed = Couldn’t save the catalog.
web-catalog-saved = Added “{ $name }”.
web-catalog-username = Username
web-choose-dest-first = Choose a destination folder first.
web-choose-files = Choose files
web-close = Close
web-confirm-delete-all-title = Delete all of “{ $name }”?
web-confirm-delete-book = This removes the book file and your reading progress from the { $device }.
web-confirm-delete-dict = This removes the dictionary and its index cache from the { $device }.
web-confirm-delete-file = This removes the file from the { $device }.
web-confirm-delete-folder-fallback = This removes the folder and everything in it.
web-confirm-delete-koreader = KOReader and all its settings, reading progress and highlights will be gone. This can’t be undone.
web-confirm-delete-library = This is, or holds, a library folder: every book in it is deleted, with its reading progress. This can’t be undone.
web-confirm-delete-link = This removes the link from the { $device } (the target isn’t deleted).
web-confirm-delete-shot = This removes the screenshot from the { $device }.
web-confirm-delete-title = Delete “{ $name }”?
web-create = Create
web-deepl-key-hint = Free keys (up to 500,000 characters/month at deepl.com) end with :fx; Pro keys are detected automatically. Languages DeepL doesn’t support fall back to Google Translate. Your key is stored only on this { $device } and omitted from problem reports. This page isn’t encrypted, so others on the network could read the key: paste it only on a network you trust.
web-deepl-key-label = DeepL API key
web-deepl-key-placeholder = Paste DeepL API key (Free keys end with :fx)
web-deepl-key-removed = Removed DeepL API key.
web-deepl-key-saved = Saved DeepL API key and switched to DeepL.
web-deepl-paste-first = Paste a DeepL API key first.
web-deepl-remove = Remove key
web-deepl-save = Save key
web-deepl-saved-badge = ✓ Saved
web-delete = Delete
web-delete-book-failed = Couldn’t delete the book.
web-delete-dict-failed = Couldn’t delete the dictionary.
web-delete-everything = Delete everything
web-delete-failed = Couldn’t delete it.
web-delete-label = Delete { $name }
web-delete-shot-failed = Couldn’t delete the screenshot.
web-deleted-item = Deleted “{ $name }”.
web-dict-fallback-name = dictionary
web-dict-incomplete = Dictionary files are incomplete.
web-dict-installed = Installed { $name }.
web-dict-start-failed = Couldn’t start dictionary upload.
web-dict-unpacking = unpacking…
web-dict-unsupported-archive = { $name }: unsupported archive format. Unpack it first, or re-pack it as .zip, .tar.gz or .tar.bz2.
web-dict-unsupported-file = { $name }: send a .zip, .tar.gz or .tar.bz2 archive, or loose StarDict files. Use the Files tab for other files.
web-dict-upload-cancelled = Cancelled dictionary upload.
web-dict-upload-incomplete = The dictionary upload didn’t finish. Try it again.
web-dict-words =
    { $count ->
        [one] { $formatted } word
       *[other] { $formatted } words
    }
# Before the button web-choose-files.
web-dicts-drop = Drop a StarDict archive or loose files here, or
web-dicts-empty = No dictionaries installed yet.
web-dicts-formats = Accepts .zip, .tar.gz, .tar.bz2, or loose .ifo/.idx/.dict/.syn files.
web-dicts-installed =
    { $count ->
        [one] { $count } dictionary installed
       *[other] { $count } dictionaries installed
    }
web-dismiss = Dismiss
web-download = Download
web-download-all-zip = Download all (.zip)
web-download-label = Download { $name }
web-enter-name = Enter a name.
# Before the button web-choose-files.
web-files-drop = Drop files here, or
web-files-files-count =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
web-files-folders-count =
    { $count ->
        [one] { $count } folder
       *[other] { $count } folders
    }
web-files-locked-place = Read-only: the app or the jailbreak needs this as it is. To change it, turn on developer mode: on the { $device }, tap the version line in Settings → General → Updates five times.
web-files-locked-system = Read-only, even in developer mode: the { $device }’s system needs this as it is.
web-files-live-note-back = Changes here count after the app restarts: tap Back on the { $device }, then Restart. Until then the Books tab is read-only.
web-restart-first-back = Restart the app to apply your edits first: tap Back on the { $device }.
web-files-protected = You can open this folder and add files to it, but not rename, move or delete it: the app or the { $device } needs it where it is.
web-files-show-hidden = Show hidden files
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Books
web-files-shortcut-fonts = Fonts
web-files-shortcut-dictionaries = Dictionaries
web-files-shortcut-exports = Exports
web-files-shortcut-screenshots = Screenshots
web-files-shortcut-sleep = Sleep pictures
web-files-shortcut-reports = Reports
web-files-shortcut-everything = Everything
web-folder-create-failed = Couldn’t create folder.
web-folder-created = Created folder “{ $name }”.
web-folder-empty = This folder is empty.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Everything in this folder is deleted: { $files }, { $folders } ({ $size }).
web-folder-holds-more = Everything in this folder is deleted. It holds more than could be counted: { $files }, { $folders } ({ $size }).
web-folder-name-placeholder = Folder name
web-folder-open-failed = Couldn’t open that folder.
web-folder-readonly = This folder is read-only.
web-footer-fork = A fork of { -original-name }
web-footer-source = Source code (AGPLv3)
web-gone-body = Open Wi-Fi transfer on the { $device } again, then reload this page.
web-gone-title = Wi-Fi transfer has stopped
web-hl-all = All highlights
web-hl-all-error = Couldn’t load highlights.
web-hl-all-filter-empty = No highlights match these filters.
web-hl-all-results =
    { $count ->
        [one] { $count } result
       *[other] { $count } results
    }
web-hl-all-search-label = Search all highlights
web-hl-all-search-placeholder = Search all highlights…
web-hl-books-count =
    { $count ->
        [one] { $count } book with highlights
       *[other] { $count } books with highlights
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } bookmark
       *[other] { $count } bookmarks
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = By book
# Filters over the list: only these show.
web-hl-chip-bookmarks = Bookmarks
web-hl-chip-notes = Notes
web-hl-color-blue = Blue
web-hl-color-green = Green
web-hl-color-orange = Orange
web-hl-color-pink = Pink
web-hl-color-yellow = Yellow
web-hl-count =
    { $count ->
        [one] { $count } highlight
       *[other] { $count } highlights
    }
# A button: copies the text.
web-hl-copy = Copy
# On the same button, for a moment.
web-hl-copied = Copied
web-hl-download-label = Download highlights for { $name }
web-hl-download-title = Download Markdown highlights
web-hl-empty = No highlights yet.
web-hl-filter-label = Filter highlights
web-hl-notes-count =
    { $count ->
        [one] { $count } note
       *[other] { $count } notes
    }
web-hl-preview-bookmark = Bookmark
web-hl-preview-error = Couldn’t load this book’s highlights.
web-hl-preview-label = Preview highlights for { $name }
web-hl-preview-loading = Loading highlights…
web-hl-preview-note = Note
web-hl-preview-search-empty = No highlights match “{ $query }”.
web-hl-preview-search-label = Search this book’s highlights
web-hl-preview-search-placeholder = Search highlights…
web-hl-preview-title = Preview highlights
web-hl-preview-untitled = Untitled
web-hl-preview-untitled-chapter = Untitled chapter
web-hl-search-empty = No highlighted books match “{ $query }”.
web-hl-show-more =
    { $count ->
        [one] Show more ({ $count } left)
       *[other] Show more ({ $count } left)
    }
web-hl-style-highlight = Highlight
web-hl-style-strikethrough = Strikethrough
web-hl-style-underline = Underline
web-hl-view-label = Highlights view
web-kept-existing = Kept the file already there: { $name }.
web-loading = Loading…
web-login-busy = Wait a moment, then try again.
web-login-locked-back = Too many wrong codes. Sign-in is locked: on the { $device }, tap Back, then open Wi-Fi transfer again for a new code.
web-login-new-code = Too many tries. The { $device } now shows a new code.
web-login-wrong = That code didn’t work. Check the code on the { $device }.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
       *[other] { $count } more queued
    }
web-move = Move
web-move-confirm-title = Move “{ $name }”?
web-move-dialog-title = Move “{ $name }”
web-move-failed = Couldn’t move it.
web-move-here = Move here
web-move-label = Move { $name }
web-needs-documents-move = The { $device } keeps its books in “documents”: once it’s moved, the { $device }’s Home won’t find them.
web-needs-documents-rename = The { $device } keeps its books in “documents”: once it’s renamed, the { $device }’s Home won’t find them.
web-needs-koreader-move = KOReader needs this folder: once it’s moved, KOReader won’t start.
web-needs-koreader-rename = KOReader needs this folder: once it’s renamed, KOReader won’t start.
web-needs-library-move-place = This is, or holds, a library folder: once it’s moved, its books won’t show until you add the new place in Settings → Library → Folders.
web-needs-library-rename-place = This is, or holds, a library folder: once it’s renamed, its books won’t show until you add the new place in Settings → Library → Folders.
# A button.
web-new-folder-btn = + New folder
web-new-folder-label = New folder name
web-new-name-label = New name
web-no-folders-here = No folders here.
web-ok = OK
web-provider-google = Google Translate
web-rename = Rename
web-rename-confirm-title = Rename “{ $name }”?
web-rename-dialog-title = Rename “{ $name }”
web-rename-failed = Couldn’t rename it.
web-rename-label = Rename { $name }
web-replace = Replace
web-replace-body = A file with this name is already in this folder.
web-replace-title = Replace “{ $name }”?
web-save = Save
# Before the choice of a folder.
web-save-to = Save to:
web-search-books-label = Search books
web-search-books-placeholder = Search books…
web-search-highlighted-label = Search highlighted books
web-settings-catalogs = Catalogs
web-settings-sync = Sync
web-settings-translation = Translation
web-shot-close = Close preview
web-shot-next = Next screenshot
web-shot-prev = Previous screenshot
web-shot-view = View { $name }
web-shot-viewer-label = Screenshot preview — use left and right arrows to browse, Escape to close
web-shots-count =
    { $count ->
        [one] { $count } screenshot
       *[other] { $count } screenshots
    }
web-shots-none = No screenshots yet. On the { $device }, tap the Screenshot tile in quick settings. The picture is taken 5 seconds later.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Newest
web-shots-oldest = Oldest
web-shots-sort-label = Sort screenshots
# A field for the number the device shows.
web-signin-code-label = Code
web-signin-connect = Connect
web-signin-prompt = Enter the code shown on your { $device }.
web-signin-warning = This page isn’t encrypted: use Wi-Fi transfer only on a network you trust.
web-size-b = { $value } B
web-size-gb = { $value } GB
web-size-kb = { $value } KB
web-size-mb = { $value } MB
web-status-battery = { $percent }% battery
web-status-battery-charging = { $percent }% battery, charging
# At the top of the page: how much storage is free.
web-status-free = { $size } free
web-sync-address = Server address
web-sync-address-needs-password = Enter the password again for the new server.
web-sync-enter-password = Enter the password first.
web-sync-http-hint = This server isn’t encrypted: your login and places can be read on the network.
web-sync-koreader-hint = KOReader’s public server is chosen on the { $device }, so the address isn’t used.
web-sync-crosspoint-hint = CrossPoint Sync’s hosted server is chosen on the { $device }, so the address isn’t used.
web-sync-readest-hint-place = Readest signs in on the { $device }: Settings → Sync → Phone and other e-readers.
web-sync-readest-signed-in-hint-place = Signed in to Readest. Readest signs in on the { $device }: Settings → Sync → Phone and other e-readers; sign out there too.
web-sync-login = Progress sync login
web-sync-mode-off-place = Progress sync is off. Turn it on and choose the server on the { $device }: Settings → Sync → Phone and other e-readers.
web-sync-mode-on-place = Turn sync on or off and choose the server on the { $device }: Settings → Sync → Phone and other e-readers.
web-sync-password = Password
web-sync-password-hint = Only a hash of the password is kept on this { $device }, and it is never shown again: leave the password empty to keep the saved one. This page isn’t encrypted, so others on the network could read the login: enter it only on a network you trust.
web-sync-password-placeholder = Saved (leave empty to keep it)
web-sync-readonly-back = Sync settings are read-only until the app restarts, because you changed its data in Files. Tap Back on the { $device }, then Restart.
web-sync-save-failed = Couldn’t save the sync settings.
sync-web-address-too-long = The address is too long.
sync-web-address-spaces = An address can’t contain spaces.
sync-web-address-scheme = Start the address with https:// or http://.
sync-web-address-needs-password = Enter the password again for the new server.
sync-web-invalid-username = Invalid username.
sync-web-password-empty = Enter a password.
sync-web-password-too-long = The password is too long.
web-sync-saved = Saved the sync login. Tap Test connection on the { $device } to check it.
web-sync-username = Username
# Tabs of the page.
web-tab-books = Books
web-tab-dictionaries = Dictionaries
web-tab-files = Files
web-tab-highlights = Highlights
web-tab-screenshots = Screenshots
web-tab-settings = Settings
web-translate-hint-deepl = DeepL ({ $tier }) is active for supported languages; other languages fall back to Google Translate.
web-translate-hint-deepl-no-key = DeepL is selected, but no API key is saved yet — using Google Translate until you paste one below.
web-translate-hint-google = Google Translate is active. Works out of the box with no API key.
web-translate-readonly-back = Translation settings are read-only until the app restarts, because you changed its data in Files. Tap Back on the { $device }, then Restart.
web-translate-save-failed = Couldn’t save translation settings.
web-translate-switched-deepl = Switched to DeepL.
web-translate-switched-google = Switched to Google Translate.
web-translation-provider = Translation provider
web-upload-cancelled = Cancelled { $name }.
web-upload-failed-status = Upload failed ({ $status }).
web-upload-incomplete = { $name }: the upload didn’t finish. Try it again.
web-uploaded-file = Uploaded { $name }.
# The name of the file follows it.
web-uploading = Uploading

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Text
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Font
text-sheet-word-spacing = Word spacing
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Book
text-sheet-align-left = Left
text-sheet-align-justify = Justify
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Book
text-sheet-para-indent = Indent
text-sheet-para-spaced = Spaced
text-sheet-para-both = Both
# A size of letters, in points.
text-sheet-pt = { $value } pt
# The font that is in the book.
font-publisher = Publisher font
# In place of the list of fonts.
font-loading = Loading fonts…
font-more = More fonts…
# Shows the next fonts in the same panel.
font-more-shown = More fonts
font-get-more = Get more fonts
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] { $count } page left in chapter
       *[other] { $count } pages left in chapter
    }
reading-bar-chapter-last-page = Last page of the chapter
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } of { $total }, { $left }
reading-bar-chapter-count = { $number } of { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Page { $page }
reading-bar-of-pages = of { $total }
# The time left in the book.
reading-bar-time-left = { $time } left
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Contents
reader-menu-notes = Notes
reader-menu-view = View
reader-menu-layout = Layout
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Weight
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Size
# Line spacing.
text-panel-line-spacing = Spacing
text-panel-paragraphs = Paragraphs
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Gap between
text-panel-lines = Lines
text-panel-hyphens = Hyphens
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Keep from the book
text-panel-keep-margins = Margins
# Line spacing.
text-panel-keep-spacing = Spacing
text-panel-keep-styles = Styles
layout-panel-one-more-line = Fit one more line
layout-panel-progress-line = Progress line
layout-panel-margins = Margins, mm
layout-panel-reset-margins = Reset margins
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Chapter
layout-part-book = Book
layout-part-kindle = Kindle
layout-part-title = Title
layout-part-title-pages-left = Title, pages left
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] { $count } left
       *[other] { $count } left
    }
layout-part-pages-left = Pages left
layout-part-page = Page
layout-part-time-left = Time left
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 h
layout-part-12-hours = 12 h
# The value under "Nothing".
layout-part-empty = empty
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Top bar
layout-bar-bottom = Bottom bar
# The free space beside, over and under the text. One word.
layout-margin-side = Side
layout-margin-top = Top
layout-margin-bottom = Bottom
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = Off
layout-progress-top = Top
layout-progress-bottom = Bottom
# A tile: this part of the bar stays empty.
layout-picker-nothing = Nothing
# A switch: small marks on the progress line.
layout-chapter-marks = Chapter marks
layout-chapter-marks-note = Where chapters start.
layout-two-pages = Two pages in landscape
# While it works, here and in reader-laying-out.
reader-opening-book = Opening book
reader-laying-out = Laying out…
# In place of the title of a book that has none.
reader-book-fallback = Book
reader-save-place-error = Couldn’t save your place
reader-save-text-error = Couldn’t save text settings
reader-open-picture-error = Couldn’t open this picture
reader-no-panels-found = No panels found on this page
reader-select-text-error = Couldn’t select text
reader-highlight-style-error = Couldn’t remember the highlight style
reader-save-dict-set-error = Couldn’t save the dictionary set for this book
reader-save-wiki-lang-error = Couldn’t save the Wikipedia language for this book
reader-save-translate-lang-error = Couldn’t save the translation language
reader-save-translate-service-error = Couldn’t save the translation service
reader-save-card-size-error = Couldn’t save the card size
# A tile that goes back to the place left before.
reader-way-back = Back
# On a tile that goes back there, beside an arrow.
reader-way-page = Page { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Whole page
# A place another device sent. $device is its name.
reader-way-device = { $device }: page { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $time }, over { $days } { $days ->
        [one] day
       *[other] days
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Home
end-next-in-folder = Next in this folder
end-finished = Finished
offer-lost = Couldn’t find your place from KOReader. Opened at the start.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Another device
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } is ahead
offer-is-behind = { $device } is behind
offer-amazon-ahead = Amazon’s reader is ahead
offer-amazon-behind = Amazon’s reader is behind
# A device whose name isn’t known, here and below.
offer-other-ahead = Another device is ahead
offer-other-behind = Another device is behind
# The place on the other device.
offer-page = Page { $page }, { $percent }%
# The two answers: open that page, or not.
offer-go-there = Go there
offer-stay-here = Stay here
# The buttons under a picture shown full screen.
image-smaller = Smaller
# The whole picture shows. The button is white then.
image-fit = Fit
# Under "2×": back to the whole picture.
image-fit-again = Fit again
image-bigger = Bigger
# A quarter turn.
image-turn = Turn
# Cuts the empty edges off.
image-trim = Trim
bookmark-remove-question = Remove the bookmark?
# $note is the first words of it.
bookmark-remove-note = Its note goes too: “{ $note }”
bookmark-remove-several = Remove this page’s bookmarks?
bookmark-remove-several-note = What you noted goes too: “{ $note }”
bookmark-remove-action = Remove
highlight-remove-question = Remove the highlight?
# $note is the first words of it.
highlight-remove-note = Its note goes too: “{ $note }”
# The title of the page that searches in a book.
search-page-title = Search
search-placeholder = Word or phrase
# A button: back to the list of what was found.
search-results = Results
# A button on the bar over the page: end the search and keep reading here.
search-stay = Stay here
search-counter = { $current } of { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = Couldn’t search this book
search-nothing-line = Try another word or fewer letters.
search-searching = Searching… { $percent }%
search-found-so-far =
    { $count ->
        [one] { $count } found, { $percent }%
       *[other] { $count } found, { $percent }%
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] { $count } found
       *[other] { $count } found
    }
search-first-matches =
    { $count ->
        [one] First { $count } match
       *[other] First { $count } matches
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Notes
# The title of the page to write a note on.
notes-note-title = Note
notes-bookmark-label = Bookmark
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Highlight
bookmark-not-ready = Bookmarks aren’t ready yet. Try again in a moment.
notes-not-ready = Highlights aren’t ready to save yet. Try again in a moment.
notes-highlight-missing = This highlight is no longer here.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = All
notes-filter-highlights = Highlights
notes-filter-bookmarks = Bookmarks
# Buttons, here and in notes-export.
notes-import = Import
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Show
notes-export = Export
notes-exporting = Exporting…
notes-exported-to = Exported to { $path }
notes-export-error = Couldn’t export: { $error }
notes-open-page = Open page { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Remove
notes-add-note = Add note
notes-edit-note = Edit note
notes-delete-note = Delete note
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Keep what you wrote?
notes-leave-it = Leave it
# A button: changes where the highlight starts and ends.
notes-adjust = Adjust
notes-retry-saving = Retry saving
notes-koreader-path-placeholder = KOReader metadata path
notes-write-placeholder = Write a note
# In place of a page’s number, while it is looked for.
notes-locating = Locating…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Unresolved
notes-unresolved-count =
    { $count ->
        [one] { $count } note isn’t found in the book
       *[other] { $count } notes aren’t found in the book
    }
notes-blank-page = A page without text
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (book { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Strike
notes-no-highlights-in-color = No highlights in this colour
notes-empty-highlights = No highlights yet
notes-empty-bookmarks = No bookmarks yet
notes-empty-title = No notes yet
notes-empty-hint = Hold a word and drag to highlight. Tap the top right corner of a page to bookmark it.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Hold a word and drag to highlight. Choose Bookmark in the menu to bookmark a page.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Tap the top right corner of a page to bookmark it.
notes-empty-bookmark-hint-menu = Choose Bookmark in the menu to bookmark a page.
notes-loading = Loading notes…
notes-load-error = Couldn’t load highlights: { $error }
# Short messages, here and in notes-removed.
notes-saved = Saved
notes-removed = Removed
notes-saved-after-retry = Saved after retry
notes-save-error = Couldn’t save highlights and notes: { $error }
notes-bookmark-error = Couldn’t bookmark the page: { $error }
notes-limit-note =
    { $limit ->
        [one] A note can hold up to { $limit } character.
       *[other] A note can hold up to { $limit } characters.
    }
notes-import-validating = Reading and validating…
notes-import-error =
    Couldn’t preview this import: { $error }

    Preview again to continue.
notes-import-nothing = No KOReader notes found for this book.
notes-import-path-changed = The path changed. Preview the new file to see what it contains.
notes-import-choose-file = Choose a metadata.epub.lua file and preview the import.
notes-import-confirm = Confirm import
notes-import-preview = Preview import
notes-import-text-changed = Text layout changed. Preview the import again.
notes-import-highlights-changed = Highlights changed. Preview the import again.
notes-import-summary =
    New: { $highlights ->
        [one] { $highlights } highlight
       *[other] { $highlights } highlights
    }, { $bookmarks ->
        [one] { $bookmarks } bookmark
       *[other] { $bookmarks } bookmarks
    } · Already imported: { $duplicates } · Unresolved: { $unresolved } · Unsupported: { $unsupported }
notes-import-unresolved-highlights = Unresolved highlights are imported without a page.
notes-import-unresolved-bookmarks = Unresolved bookmarks are left out.
notes-import-one-way = One-way import. KOReader files stay untouched.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Page back
extend-page-on = Page on
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Drag an end, or turn the page
# Buttons that end the selection, here and to extend-cancel.
extend-done = Done
extend-save = Save
extend-cancel = Cancel

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Delete
# In place of an author’s name.
book-author-unknown = Unknown author
book-details-amazon = Opens in Amazon’s reader.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Author
book-fact-days-read = Days read
book-fact-file = File
book-fact-first-read = First read
book-fact-format = Format
book-fact-language = Language
book-fact-metadata-error = Metadata error
# How fast the book is read.
book-fact-pace = Reading pace
book-fact-pace-value = { $pace } words/min
book-fact-pages-read = Pages read
book-fact-series = Series
# Reading, finished and so on.
book-fact-status = Status
book-fact-status-pinned = { $status } (pinned to Home)
book-fact-status-removed = { $status } (removed from Home)
book-fact-time-read = Time read
book-fact-title = Title
book-stats-heading = Reading stats
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Finished
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = re-reading { $percent }%
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Added: { $when }
# A button at the bottom of Home.
home-card-library = Library
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Stats
home-catalogs-line = Download books from your catalogs
home-choose-folders = Choose folders
home-choose-folders-line = If your books are already on this { $device }
home-empty-formats = EPUB, PDF, FB2, MOBI, AZW3, KFX, comics, Markdown and text files can be read.
home-empty-line = Your books will be here
home-empty-title = No books yet
home-folder-missing = Couldn’t find your library folder. It may have been renamed, moved or deleted.
home-looking-line = They will show up here
home-looking-note = With many books this can take a few minutes.
home-looking-title = Looking for books
home-open-library-prompt = Open a book from Library to start reading
home-page-of = Page { $page } of { $pages }
home-send-books = Send books over Wi-Fi
home-send-books-line = From a phone or a computer
# Beside the cover of a book that isn’t started.
home-start-reading = Start reading
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = { $time } left
# The name of the page Home, on the bar at the bottom.
home-title = Home
# A book of a series, on Home.
home-volume = Volume { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Finished
nav-goal-min = { $done } of { $goal } min
nav-goal-pages =
    { $count ->
        [one] { $done } of { $goal } page
       *[other] { $done } of { $goal } pages
    }
# A button while selecting books and folders: selects all of them.
library-action-all = All
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Delete
library-action-details = Details
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Finished
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Gave up
library-action-move = Move
library-action-open = Open
library-action-select = Select
library-action-synopsis = Synopsis
# A button: to the page before.
library-back = Back
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Browse by
library-browse-files = Folders and files
library-browse-show = Show
library-browse-sort = Sort
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Keep both
library-count-finished =
    { $count ->
        [one] { $count } finished
       *[other] { $count } finished
    }
library-count-items =
    { $count ->
        [one] 1 item
       *[other] { $count } items
    }
library-count-other-files =
    { $count ->
        [one] 1 other file
       *[other] { $count } other files
    }
# While the contents of a folder are counted.
library-counting = Counting…
library-delete-book-error = Couldn’t delete the book: { $error }
library-delete-book-text = The book goes from this { $device }, with your place in it.
library-delete-folder-books =
    { $count ->
        [one] The folder and the book in it go from this { $device }, with your place in it.
       *[other] The folder and the { $count } books in it go from this { $device }, with your place in each.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = The folder and everything in it go from this { $device }: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] The folder is empty. It goes from this { $device }.
        [1] The folder and the empty folder in it go from this { $device }.
       *[other] The folder and the { $count } empty folders in it go from this { $device }.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Deleted before it stopped: { $books }
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = Also in it: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] These go from this { $device }: { $items }.
        [1] These go from this { $device }, with your place in the book: { $items }.
       *[other] These go from this { $device }, with your place in each book: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] Delete { $count } item?
       *[other] Delete { $count } items?
    }
library-delete-title = Delete “{ $name }”?
library-deleted-book-keep-sidecar = Deleted “{ $name }”, but couldn’t remove its KOReader data
# $items is library-count-items: “3 items”.
library-deleted-items = Deleted: { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = Deleted: { $items } · KOReader data kept: { $books }
library-deleted-name = Deleted “{ $name }”
# While it works, here and in the other short texts with “…”.
library-deleting = Deleting…
library-empty-folder = This folder is empty
library-empty-folder-line = To move a book here, hold it in the library and choose Move.
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = No genres. They come from the books’ own tags: EPUB subjects, calibre tags, Markdown tags.
library-empty-group = This group is empty
library-empty-series = No series. They come from EPUB, FB2 and calibre metadata.
library-finding-books = Finding books
library-finish-body =
    { $count ->
        [one] The book not finished yet will be marked as finished. Your place in it stays.
       *[other] The { $count } books not finished yet will be marked as finished. Your place in each stays.
    }
library-finish-body-uncounted = The books not finished yet will be marked as finished. Your place in each stays.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] Finish { $count } item?
       *[other] Finish { $count } items?
    }
library-finish-title = Finish “{ $name }”?
# The answer that does it, under library-finish-title.
library-finish-answer = Finished
library-finished-of = Finished: { $finished } of { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = Folder created
library-folder-renamed = Folder renamed
# What became of a book: stopped reading without finishing it.
library-gave-up = Gave up
library-go-to-a-letter = Go to a letter
library-go-to-a-page = Go to a page
# Under the name of a held book: where it is.
library-held-in = In { $place }
# Under Delete: changes nothing.
library-keep = Keep
library-leave-as-is = Leave as is
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } and { $last }
library-loading-states = Loading reading states…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Marked as given up
library-marked-finished = Marked as finished
library-marked-books-finished =
    { $count ->
        [one] Marked { $count } book as finished
       *[other] Marked { $count } books as finished
    }
library-marked-books-unfinished =
    { $count ->
        [one] Marked { $count } book as not finished
       *[other] Marked { $count } books as not finished
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] Marked { $count } book in “{ $name }” as finished
       *[other] Marked { $count } books in “{ $name }” as finished
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] Marked { $count } book in “{ $name }” as not finished
       *[other] Marked { $count } books in “{ $name }” as not finished
    }
library-marked-unfinished = Marked as not finished
library-marking-progress = Marking “{ $name }”…
library-marking-several = Marking…
library-missing-folders-hint =
    { $count ->
        [1] Choose your folders again, or rescan if it’s back.
       *[other] Choose your folders again, or rescan if they’re back.
    }
library-missing-folders-line1 =
    { $count ->
        [1] Couldn’t find the library folder { $paths }. It may have been renamed, moved or deleted.
       *[other] Couldn’t find the library folders { $paths }. They may have been renamed, moved or deleted.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = Being moved
library-move-cancelled =
    { $skipped ->
        [0] Moved: { $moved } of { $total } · The rest stayed in place
       *[other] Moved: { $moved } of { $total } · Skipped: { $skipped } · The rest stayed in place
    }
# What is asked, on the bar at the bottom.
library-move-choose = Choose a folder
# A button.
library-move-here = Move here
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = It is here
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = New folder in { $folder }
library-move-one = Move { $name }
library-move-one-to = Move { $name } to { $folder }
library-move-several-to =
    { $count ->
        [one] Move { $count } item to { $folder }
       *[other] Move { $count } items to { $folder }
    }
library-move-they-are-here = They are here
# The page to choose a folder on.
library-move-to = Move to
library-moved-items =
    { $skipped ->
        [0] Moved: { $items }
       *[other] Moved: { $items } · Skipped: { $skipped }
    }
# A button and a title.
library-new-folder-title = New folder
# In place of a number of books.
library-no-books-short = No books
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = Not finished
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Off Home
# A short message: the open book’s file is gone.
library-open-book-removed = Book was removed
library-open-state-unreadable = Couldn’t read this book’s saved place. Try again in a moment.
# Why is on the line under it.
library-cannot-open = Can’t open “{ $name }”
library-looking = Looking for books…
# A group of the books that fit in no other.
library-other-books = Other books
# A button on a held book: keep it on Home.
library-pin = Pin
library-pin-limit =
    { $max ->
        [one] Up to { $max } book can be pinned. Unpin one first.
       *[other] Up to { $max } books can be pinned. Unpin one first.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Pinned to Home
library-removed-from-home = Removed from Home
# A button on a held folder: one short word.
library-rename = Rename
# A button: looks for books once more.
library-rescan = Rescan
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Only its KOReader data
library-same-name-file = A file with that name
library-same-name-folder = A folder with that name
# A switch: the next answer counts for the rest too.
library-same-name-others = The same for the others
library-same-name-progress = { $moved } of { $total } moved
library-same-name-skip = Skip it
library-same-name-stop = Stop here
library-same-name-title = { $name } is already there
library-save-choices-error = Couldn’t save the sort and view: { $error }
library-save-nav-error = Couldn’t save library navigation: { $error }
library-save-status-error = Couldn’t save book status: { $error }
# A heading over earlier searches.
library-search-before = Searched before
# A heading over the parts of the library to search.
library-search-in = Search in
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Added lately
library-search-nothing = Nothing found
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = Nothing found in { $place }
# A button under library-search-nothing-in.
library-search-everywhere = Search all books
library-search-nothing-line = Try fewer letters, or another title or author.
library-search-placeholder = Title, author, series or genre
# A button: takes an earlier search off the list.
library-search-remove = Remove
library-search-remove-all = Remove all
# A title and a button.
library-search-title = Search
library-selection-changed = The selection changed; choose again
library-selection-count =
    { $count ->
        [one] 1 selected
       *[other] { $count } selected
    }
library-selection-hint = Tap a book or a folder to add it
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Finished
library-synopsis-empty = This book has no synopsis
library-synopsis-empty-sheet = This book has no synopsis.
library-synopsis-error = Couldn’t read the synopsis: { $error }
# The name of the page Library.
library-title = Library
library-unfinish-body =
    { $count ->
        [one] The book will be marked as not finished. It opens where you stopped reading.
       *[other] The { $count } books will be marked as not finished. Each opens where you stopped reading.
    }
library-unfinish-body-uncounted = The books will be marked as not finished. Each opens where you stopped reading.
library-unfinish-title = Not finished any more?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Not finished
library-unpinned = Unpinned from Home
# A short message after Rescan.
library-updated = Library updated
# How the library looks: as covers, or as a list.
library-view-covers = Covers
library-view-list = List
