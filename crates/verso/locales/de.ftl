### Verso UI Localization (German)

## Locale Metadata

locale-name = Deutsch
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Abbrechen
# On the keyboard: closes it.
action-done = Fertig
action-ok = OK
action-save = Speichern
common-cancel = Abbrechen
common-close = Schließen
# A button that shows more about it.
common-details = Details
common-ok = OK
common-try-again = Wiederholen
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Aus
# The same for one that is on.
switch-on = Ein

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = Jan
month-short-2 = Feb
month-short-3 = Mär
month-short-4 = Apr
month-short-5 = Mai
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Aug
month-short-9 = Sep
month-short-10 = Okt
month-short-11 = Nov
month-short-12 = Dez
# The name of a month alone or before the year: “January 2026”.
month-long-1 = Januar
month-long-2 = Februar
month-long-3 = März
month-long-4 = April
month-long-5 = Mai
month-long-6 = Juni
month-long-7 = Juli
month-long-8 = August
month-long-9 = September
month-long-10 = Oktober
month-long-11 = November
month-long-12 = Dezember
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = Januar
month-genitive-2 = Februar
month-genitive-3 = März
month-genitive-4 = April
month-genitive-5 = Mai
month-genitive-6 = Juni
month-genitive-7 = Juli
month-genitive-8 = August
month-genitive-9 = September
month-genitive-10 = Oktober
month-genitive-11 = November
month-genitive-12 = Dezember
date-release = { $day }. { $month } { $year }
clock-date = { $day }. { $month } { $year }
clock-date-short = { $day }. { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } AM
clock-pm = { $time } PM
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = heute um { $time }
clock-since-yesterday = gestern um { $time }
clock-since-month-day = { $day }. { $month }
clock-since-date = { $day }. { $month } { $year }
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = heute
clock-ago-yesterday = gestern
clock-ago-days =
    { $count ->
        [one] vor { $count } Tag
       *[other] vor { $count } Tagen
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
book-series-number = { $series } · Band { $number }
# How the library is grouped: names of lists, here and to browse-status.
browse-folders = Ordner
browse-all-books = Alle Bücher
browse-authors = Autoren
browse-series = Reihen
browse-genres = Genres
browse-status = Status
browse-count-folders =
    { $count ->
        [one] { $count } Ordner
       *[other] { $count } Ordner
    }
browse-count-books =
    { $count ->
        [one] { $count } Buch
       *[other] { $count } Bücher
    }
browse-count-authors =
    { $count ->
        [one] { $count } Autor
       *[other] { $count } Autoren
    }
browse-count-series =
    { $count ->
        [one] { $count } Reihe
       *[other] { $count } Reihen
    }
browse-count-genres =
    { $count ->
        [one] { $count } Genre
       *[other] { $count } Genres
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Begonnen
status-not-started = Nicht begonnen
status-finished = Gelesen
status-gave-up = Abgebrochen
library-unknown-author = Unbekannter Autor
# A group of the books that have no series.
library-not-in-a-series = Ohne Reihe
# In place of a book’s language.
library-language-unknown = Unbekannt
library-language-detected = { $language } (erkannt)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (erkannt; angegeben: { $tagged })
language-name-af = Afrikaans
language-name-ak = Akan
language-name-sq = Albanisch
language-name-am = Amharisch
language-name-ar = Arabisch
language-name-hy = Armenisch
language-name-az = Aserbaidschanisch
language-name-eu = Baskisch
language-name-be = Belarussisch
language-name-bn = Bengalisch
language-name-bs = Bosnisch
language-name-br = Bretonisch
language-name-bg = Bulgarisch
language-name-my = Birmanisch
language-name-ca = Katalanisch
language-name-zh = Chinesisch
language-name-hr = Kroatisch
language-name-cs = Tschechisch
language-name-da = Dänisch
language-name-nl = Niederländisch
language-name-en = Englisch
language-name-eo = Esperanto
language-name-et = Estnisch
language-name-fo = Färöisch
language-name-fi = Finnisch
language-name-fr = Französisch
language-name-fy = Friesisch
language-name-gl = Galicisch
language-name-ka = Georgisch
language-name-de = Deutsch
language-name-el = Griechisch
language-name-gu = Gujarati
language-name-he = Hebräisch
language-name-hi = Hindi
language-name-hu = Ungarisch
language-name-is = Isländisch
language-name-id = Indonesisch
language-name-ga = Irisch
language-name-it = Italienisch
language-name-ja = Japanisch
language-name-jv = Javanisch
language-name-kn = Kannada
language-name-kk = Kasachisch
language-name-km = Khmer
language-name-ko = Koreanisch
language-name-ky = Kirgisisch
language-name-lo = Laotisch
language-name-la = Latein
language-name-lv = Lettisch
language-name-lt = Litauisch
language-name-lb = Luxemburgisch
language-name-mk = Mazedonisch
language-name-ms = Malaiisch
language-name-ml = Malayalam
language-name-mt = Maltesisch
language-name-mr = Marathi
language-name-mn = Mongolisch
language-name-ne = Nepalesisch
language-name-no = Norwegisch
language-name-nb = Norwegisch (Bokmål)
language-name-nn = Norwegisch (Nynorsk)
language-name-oc = Okzitanisch
language-name-or = Odia
language-name-fa = Persisch
language-name-pl = Polnisch
language-name-pt = Portugiesisch
language-name-pa = Punjabi
language-name-ro = Rumänisch
language-name-ru = Russisch
language-name-gd = Schottisch-Gälisch
language-name-sr = Serbisch
language-name-sn = Shona
language-name-si = Singhalesisch
language-name-sk = Slowakisch
language-name-sl = Slowenisch
language-name-es = Spanisch
language-name-sw = Suaheli
language-name-sv = Schwedisch
language-name-tl = Tagalog
language-name-tg = Tadschikisch
language-name-ta = Tamil
language-name-tt = Tatarisch
language-name-te = Telugu
language-name-th = Thai
language-name-tr = Türkisch
language-name-tk = Turkmenisch
language-name-uk = Ukrainisch
language-name-ur = Urdu
language-name-uz = Usbekisch
language-name-vi = Vietnamesisch
language-name-cy = Walisisch
language-name-yi = Jiddisch
language-name-zu = Zulu
# What books are sorted by, here and to sort-recently-added.
sort-title = Titel
sort-author = Autor
sort-series = Reihe
sort-recently-read = Zuletzt gelesen
sort-recently-added = Zuletzt hinzugefügt
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Autor
bar-item-percent = Prozent
bar-item-book-page = Buchseite
bar-item-battery = Akku
reader-bar-pages-left =
    { $count ->
        [one] noch { $count } Seite
       *[other] noch { $count } Seiten
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] noch { $count } Seite
       *[other] noch { $count } Seiten
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, Panel { $number } von { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, Teil { $number } von { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = Noch { $time } im Kapitel
reader-bar-time-left-book = Noch { $time } im Buch
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Markiert
annotation-style-underline = Unterstrichen
annotation-style-strikethrough = Durchgestrichen
color-yellow = Gelb
color-orange = Orange
color-blue = Blau
color-pink = Rosa
color-green = Grün
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = Aus
auto-rotate-portrait = Hochformat
auto-rotate-landscape = Querformat
auto-rotate-all = Alle

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = WLAN ist aus. Zum Suchen einschalten.
update-err-not-connected = WLAN ist noch mit keinem Netzwerk verbunden.
update-err-no-connection = Keine WLAN-Verbindung. Ist ein gespeichertes Netzwerk in Reichweite?
update-err-timeout = Der Update-Server hat zu lange nicht geantwortet.
update-err-unreachable = Update-Server nicht erreichbar. Ist das Netzwerk online?
update-err-tls = Keine sichere Verbindung möglich. Datum und Uhrzeit des { $device } prüfen.
update-err-not-found = Auf dem Update-Server wurde keine Version gefunden.
update-err-http-status = Problem beim Update-Server (Fehler { $code }).
update-err-too-large = Der Update-Server hat eine unerwartet große Datei gesendet.
update-err-insecure = Die Update-Adresse ist nicht sicher (HTTPS).
update-err-fetch-other = Die Versionsinfos konnten nicht geladen werden.
update-err-no-keys = Ohne Release-Schlüssel kann dieser Build nicht nach Updates suchen.
update-err-needs-newer = Diese Version braucht zuerst eine neuere. Von Hand installieren.
update-err-manifest = Die Versionsinfos sind beschädigt.
update-err-unsigned = Die Signatur der Version stimmt nicht, sie wurde ignoriert.
update-err-stale = Der Server hat eine ältere Version als zuvor angeboten, sie wurde ignoriert.
update-err-unread = Die Update-Daten waren nicht lesbar. In einer Minute erneut versuchen.
# What went wrong with the last check, a sentence.
update-err-unknown = Letzte Suche fehlgeschlagen.
update-status-checking = Suche läuft…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Letzter Versuch: { $tried }. { $error }
update-status-error-checked = { $error } Letzte Suche: { $checked }.
update-status-error-tried-checked = Letzter Versuch: { $tried }. { $error } Letzte Suche: { $checked }.
update-status-available = { -app-name } { $version } ist verfügbar, Download: { $size }.
update-status-available-checked = { -app-name } { $version } ist verfügbar, Download: { $size }. Letzte Suche: { $checked }.
update-status-available-skipped = { -app-name } { $version } ist verfügbar, Download: { $size }. Die Version wurde übersprungen.
update-status-available-skipped-checked = { -app-name } { $version } ist verfügbar, Download: { $size }. Die Version wurde übersprungen. Letzte Suche: { $checked }.
update-status-from-file = { -app-name } { $version } kann aus einer Datei auf dem { $device } installiert werden.
update-status-from-file-blocked = { -app-name } { $version } ist auf dem { $device }, aber zum Installieren fehlen noch Dateien.
update-status-up-to-date = Aktuell. Letzte Suche: { $checked }.
update-status-never-checked = Noch nicht gesucht.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = WLAN ist aus
update-dl-title-not-connected = WLAN nicht verbunden
update-dl-title-no-connection = Keine WLAN-Verbindung
update-dl-title-tls = Keine sichere Verbindung
update-dl-title-server = Update-Server nicht erreichbar
update-dl-title-verification = Update hat Prüfung nicht bestanden
update-dl-title-refused = Update nicht installierbar
update-dl-title-unread = Update-Daten nicht lesbar
update-dl-title-low-battery = Akku schwach
update-dl-title-no-space = Zu wenig Platz
update-dl-title-up-to-date = Bereits aktuell
update-dl-title-newer = Neuere Version erschienen
update-dl-title-update-first = Zuerst die App aktualisieren
update-dl-title-already-installed = Bereits installiert
update-dl-title-unavailable = Nicht verfügbar
update-dl-title-already-removed = Bereits entfernt
update-dl-title-stopped = Download unterbrochen
update-dl-title-save = Update nicht gespeichert
update-dl-title-cancelled = Update abgebrochen
update-dl-err-wifi-off-place = WLAN unter Einstellungen → Allgemein → WLAN einschalten und erneut versuchen.
update-dl-err-not-connected = WLAN ist eingeschaltet, aber noch mit keinem Netzwerk verbunden. Gleich noch einmal versuchen.
update-dl-err-manifest = Die Versionsinfos waren beschädigt, es wurde nichts geladen. Später erneut versuchen.
update-dl-err-unsigned = Die Signatur der Version stimmt nicht, es wurde nichts geladen.
update-dl-err-low-battery = Der Akku ist bei { $percent } %. Für das Update auf { $min } % laden oder ein Ladegerät anschließen.
update-dl-err-no-space = Das Update braucht { $size } mehr Platz auf dem { $device }. Einige Bücher entfernen und erneut versuchen.
update-dl-err-disk-full = Der Speicher des { $device } war beim Download voll. Einige Bücher entfernen und erneut versuchen.
update-dl-err-up-to-date = Die neueste Version ist bereits installiert.
update-dl-err-release-changed = Inzwischen ist Version { $version } erschienen. Update erneut starten, um sie zu laden.
update-dl-err-module-update-first = Dieser Download braucht die neueste Version der App. Die App aktualisieren und erneut versuchen.
update-dl-err-module-installed = Dieser Download ist bereits installiert.
update-dl-err-module-unknown = Dieser Download wird nicht mehr angeboten.
update-dl-err-not-installed = Dieser Download ist nicht installiert.
update-dl-err-network = Der Download wurde unterbrochen. Zum Fortsetzen erneut versuchen.
update-dl-err-damaged = Das geladene Update war beschädigt, es wurde nichts geändert. Später erneut versuchen.
update-dl-err-storage = Das Update konnte nicht auf dem { $device } gespeichert werden.
update-dl-err-cancelled = Update abgebrochen.
update-dl-title-part-damaged = Kopierte Datei beschädigt
update-dl-title-files-changed = Datei geändert
update-dl-title-blocked = Dateien fehlen
update-dl-err-part-damaged = { $file } ist beschädigt, es wurde nichts geändert. Die Datei erneut kopieren.
update-dl-err-files-changed = Die Datei wurde geändert oder entfernt. Erneut auf den { $device } kopieren.
# $files is a list of file names.
update-dl-err-blocked = Neben dem Update fehlen Dateien: { $files }. Zuerst dorthin kopieren.
dict-dl-err-not-found = Die Wörterbuchliste wurde auf dem Server nicht gefunden.
dict-dl-err-http-status = Problem beim Wörterbuch-Server (Fehler { $code }).
dict-dl-err-unreachable = Wörterbuch-Server nicht erreichbar. Ist das Netzwerk online?
dict-dl-err-catalog-newer = Die Wörterbuchliste braucht eine neuere Version der App.
dict-dl-err-catalog-damaged = Die Wörterbuchliste ist beschädigt.
dict-dl-err-catalog-unsigned = Die Signatur der Wörterbuchliste stimmt nicht, sie wurde ignoriert.
dict-dl-err-stale = Der Server hat eine ältere Wörterbuchliste gesendet, sie wurde ignoriert.
dict-dl-err-not-offered = Dieses Wörterbuch wird nicht mehr angeboten.
dict-dl-err-update-verso = Dieses Wörterbuch braucht Version { $version } der App oder eine neuere.
dict-dl-err-low-battery = Der Akku ist bei { $percent } %. Auf { $min } % laden oder ein Ladegerät anschließen.
dict-dl-err-no-space = Benötigt: { $needed }, frei: { $free }. Zuerst Bücher oder Wörterbücher entfernen.
dict-dl-err-disk-full = Der Speicher ist voll. Platz schaffen und erneut versuchen.
dict-dl-err-download = Der Download wurde unterbrochen. Zum Fortsetzen erneut versuchen.
dict-dl-err-damaged = Der Download war beschädigt, es wurde nichts installiert. Erneut versuchen.
dict-dl-err-storage = Wörterbuch nicht gespeichert: { $error }
dict-dl-err-not-installed = Dieses Wörterbuch ist nicht installiert.
dict-dl-err-cancelled = Abgebrochen.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Benutzername oder Passwort falsch
sync-err-forbidden = Der Server verweigert den Zugriff
sync-err-too-many-requests = Server überlastet
sync-err-status = Antwort des Servers: { $code }
sync-err-network = Server nicht erreichbar: { $error }
sync-err-unreadable = Die Antwort des Servers ist nicht lesbar
sync-err-not-sync-server = Unter der Adresse antwortet kein Sync-Server: Adresse prüfen
sync-err-conflict = Ein anderes Gerät hat eine neuere Position
sync-err-not-kept = Der Server hat die Position nicht behalten: Adresse und Benutzername prüfen
sync-err-off = Fortschritts-Sync ist aus
sync-err-no-login = Server-Anmeldung fehlt
sync-err-storage = Der gespeicherte Sync-Stand ist nicht lesbar
sync-addr-spaces = Keine Leerzeichen in der Adresse erlaubt
sync-addr-scheme = Die Adresse muss mit https:// oder http:// beginnen
translate-key-too-long = API-Schlüssel zu lang.
translate-key-invalid = Das sieht nicht wie ein DeepL-API-Schlüssel aus.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = WLAN ließ sich nicht ausschalten
net-err-wifi-on = WLAN ließ sich nicht einschalten
net-err-bluetooth-switch = Bluetooth ließ sich nicht umschalten
net-err-bluetooth-on = Bluetooth ließ sich nicht einschalten
net-err-bluetooth-off = Bluetooth ließ sich nicht ausschalten
net-err-wifi-ssh = WLAN/SSH ließ sich nicht umschalten
net-err-ssh-stop-wifi-on = SSH nicht beendet. WLAN bleibt ein.
net-err-ssh-start = SSH ließ sich nicht starten
net-err-ssh-stop = SSH ließ sich nicht beenden
ssh-not-installed = Nicht installiert ({ $path } fehlt)
ssh-no-keys = Keine SSH-Schlüssel: einen in { $path } ablegen

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = { -app-name } beenden?
# A button: closes the app.
exit-button = Beenden
exit-home-opens = Die { $device }-Startseite öffnet sich.
# A button: doesn’t exit.
exit-stay = Bleiben
exit-ssh-on-title = SSH ist noch eingeschaltet
exit-ssh-on-message = Es läuft nach dem Beenden weiter, andere Geräte können sich also noch verbinden.
exit-ssh-turning-off = SSH wird ausgeschaltet…
exit-ssh-off-and-exit = Ausschalten und beenden
exit-ssh-leave-on = Beenden, SSH anlassen
exit-ssh-off-failed = SSH ließ sich nicht ausschalten. Wiederholen oder beenden und SSH anlassen.
exit-dictionary-busy = Wörterbuch-Einstellungen werden noch gespeichert. Gleich erneut versuchen.
usb-connected-title = Mit Computer verbunden
usb-connected-message = Zum Kopieren von Dateien zuerst die App beenden. Lädt der { $device } nur, einfach weiterlesen.
# A button: closes the question.
usb-keep-reading = Weiterlesen
sleep-refused-downloading = Kein Standby, solange ein Update geladen wird
sleep-refused-kept-awake = Kein Standby: „Wach halten“ ist eingeschaltet
sleep-refused-failed = Standby des { $device } fehlgeschlagen
# A short message; $name is the file’s.
report-saved = Bericht gespeichert: { $name }
report-failed = Bericht nicht erstellt
report-saved-title = Bericht gespeichert
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = Zum Senden scannen oder öffnen:
# $path is the report’s file.
report-send-attach = Dort { $path } anhängen. Kopieren per WLAN-Transfer → Dateien → Berichte oder über USB. Buchnamen wurden entfernt, aber alles dort Veröffentlichte ist für jeden lesbar.
screenshot-in =
    { $count ->
        [one] Screenshot in { $count } Sekunde
       *[other] Screenshot in { $count } Sekunden
    }
screenshot-still-saving = Der letzte Screenshot wird noch gespeichert
screenshot-save-failed = Screenshot nicht gespeichert
screenshot-saved = Screenshot gespeichert: { $name }
screenshot-no-space = Zu wenig Platz für einen Screenshot
screenshot-frozen = Beim Neustart kein Speichern möglich
toast-save-auto-rotate-failed = Auto-Drehung nicht gespeichert
toast-save-auto-brightness-failed = Auto-Helligkeit nicht gespeichert
toast-auto-brightness-refused = Der Kindle hat die Auto-Helligkeit nicht eingeschaltet
toast-save-dark-mode-failed = Dunkelmodus nicht gespeichert
toast-save-page-animation-failed = Blätter-Animation nicht gespeichert
toast-save-page-buttons-failed = Blättertasten nicht gespeichert
toast-save-page-taps-failed = Tippzonen nicht gespeichert
# Taps on the page of a book were turned off.
toast-only-swipes = Nur noch Wischen. Menü: nach oben wischen.
toast-save-swipe-flashes-failed = „Schieben statt Blitzen“ nicht gespeichert
toast-save-deep-blacks-failed = Tieferes Schwarz nicht gespeichert
toast-save-orientation-failed = Ausrichtung nicht gespeichert
toast-creating-report = Bericht wird erstellt…
toast-sync-setup-first = Zuerst Fortschritts-Sync in Einstellungen einrichten
toast-syncing = Sync läuft…
# A short message after sync.
toast-synced = Sync fertig
untested-title = Auf diesem { $device } noch nicht getestet
untested-message-place = { $model } wurde noch nicht getestet. Wenn etwas falsch aussieht: Einstellungen → Allgemein → Hilfe → Problem melden.
# A page of Settings for developers.
developer-title = Entwickler
developer-keep-awake = Wach halten
developer-keep-awake-note = Kein automatischer Standby bis zum Neustart des { $device }. Ein/Aus-Taste und Schutzhülle wirken so lange nicht.
developer-keep-awake-error = „Wach halten“ nicht geändert

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Auffrischen
tile-transfer = WLAN-Transfer
# The same where the tile is narrow.
tile-transfer-short = Transfer
tile-calibre = Calibre
tile-settings = Einstellungen
# Puts the device to sleep.
tile-sleep = Standby
# Also a row of Settings, General: closes the app.
tile-exit = Beenden
# Saves a problem report.
tile-report = Bericht
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Screenshot
# Opens the page about the device.
tile-about = Info
drawer-checking = Prüfung…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Dunkel
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Drehen
# The page slides when it is turned.
drawer-tile-animation = Animation
# The two page buttons change places.
drawer-tile-swap-keys = Tasten tauschen
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Tippzonen
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Ohne Blitz
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Tiefschwarz
# A button: syncs the place with other devices now.
drawer-tile-sync = Sync
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Auto
# The title of the choice that Rotate opens.
drawer-rotation = Drehung
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Hochformat
rotation-upside-down = Kopfüber
rotation-left-up = Links hoch
rotation-right-up = Rechts hoch
rotation-left-up-note = Links hoch: Die linke Seite des { $device } kommt nach oben.
rotation-auto-rotate = Auto-Drehung
# A key of the keyboard: starts the search. One word.
keyboard-search = Suchen
keyboard-languages-heading = Sprachen der Globus-Taste
# The page of a list: “2 of 5”.
pager-counter = { $current } von { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = Dieser Text lässt sich nicht darstellen: { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Zurück
# The title of a book’s table of contents.
contents-title = Inhalt
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Fuß- und Endnoten
contents-notes-out = Nicht mitzählen
# In place of the list.
contents-loading = Inhalt wird geladen…
contents-empty = Dieses Buch hat kein Inhaltsverzeichnis
contents-count-in = Im Fortschritt mitzählen
contents-leave-out = Nicht im Fortschritt mitzählen
contents-entry-pages =
    { $count ->
        [one] { $count } Seite
       *[other] { $count } Seiten
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Dorthin
footnote-empty = Diese Fußnote hat keinen Text.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Ränder entfernen
page-view-contrast = Kontrast
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Anzeigen
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Seite
page-view-width = Breite
page-view-columns = Spalten
page-view-grid = Raster
page-view-panels = Panels
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = Rechts nach links

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = { $device }-Speicher
folder-add-action = Ordner hinzufügen
folder-use-instead = Nur diesen Ordner nutzen
folder-overridden = Bibliotheksordner sind durch VERSO_BOOKS festgelegt.
folder-library-add-note = Bücher in diesem Ordner und seinen Unterordnern erscheinen in der Bibliothek.
folder-library-narrow-note = Die Bibliothek zeigt dann nur diesen Ordner statt { $outer }.
folder-library-already = Dieser Ordner ist bereits in der Bibliothek.
# A short message; $name is a folder.
folder-added = Hinzugefügt: { $name }
folder-library-uses = Bibliothek nutzt jetzt: { $name }
folder-save-library-error = Bibliotheksordner nicht gespeichert
folder-open-error = Ordner lässt sich nicht öffnen.
# A button: goes to the folder this one is in.
folder-up-to = Hoch zu { $folder }
# In place of the list.
folder-no-subfolders = Keine Unterordner
folder-choice-no-books = Noch keine Bücher auf diesem { $device }. Lesbar sind EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, Comics und Markdown, aber keine DRM-Bücher. Bücher lassen sich per WLAN vom Computer oder Handy senden.
folder-choice-loose-cap = Über 1.000 Bücher liegen lose auf oberster Ebene des { $device }, in keinem Ordner, und werden daher nicht angezeigt. Per USB oder im WLAN-Transfer unter „Dateien“ in einen Ordner verschieben.
folder-choice-loose =
    { $count ->
        [one] { $count } Buch liegt lose auf oberster Ebene des { $device }, in keinem Ordner, und wird daher nicht angezeigt. Per USB oder im WLAN-Transfer unter „Dateien“ in einen Ordner verschieben.
       *[other] { $count } Bücher liegen lose auf oberster Ebene des { $device }, in keinem Ordner, und werden daher nicht angezeigt. Per USB oder im WLAN-Transfer unter „Dateien“ in einen Ordner verschieben.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = Keine Bücher
folder-choice-cap-books = Über 1.000 Bücher
folder-choice-books-count =
    { $count ->
        [one] { $count } Buch
       *[other] { $count } Bücher
    }
folder-choice-looking = Bücher auf diesem { $device } werden gesucht…
folder-choice-inside-chosen = Liegt im gewählten Ordner { $folder }
folder-choice-keep-one = Mindestens ein Ordner muss bleiben
dict-folder-verso-always = Das ist der eigene Wörterbuchordner der App. Er ist immer dabei.
dict-folder-already = Bereits in den Wörterbuchordnern als „{ $name }“.
dict-folder-max =
    { $max ->
        [one] Höchstens { $max } Ordner kann durchsucht werden. Zuerst einen entfernen.
       *[other] Höchstens { $max } Ordner können durchsucht werden. Zuerst einen entfernen.
    }
dict-folder-search-note = StarDict-Wörterbücher in diesem Ordner und seinen Unterordnern werden gefunden.
dict-folder-already-simple = Bereits in den Wörterbuchordnern.
dict-folder-save-error = Wörterbuchordner nicht gespeichert
# The title of a page: the folders with dictionaries.
dict-folders-title = Wörterbuchordner
dict-folders-add-koreader = KOReader-Ordner hinzufügen
# A button: reads the folders once more.
dict-folders-look-again = Erneut suchen
dict-folders-add-search = Wörterbuchordner hinzufügen
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Downloads
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = Keine Wörterbücher
dict-folders-count =
    { $count ->
        [one] { $count } Wörterbuch
       *[other] { $count } Wörterbücher
    }
dict-folders-not-installed = Nicht installiert
dict-folders-not-found = Nicht gefunden
dict-folders-unreadable = Nicht alles lesbar · { $count }
dict-folders-limit = Zu viele Dateien · { $count }
dict-folders-always-included = Immer dabei · { $status }
dict-folders-limit-detail = Die Suche endete hier, einige Wörterbücher können fehlen.
dict-folders-verso-detail = Dieser Ordner wird immer durchsucht. StarDict-Wörterbücher hierher kopieren, in einen beliebigen Unterordner.
dict-folders-config-error = Die Einstellungen der Wörterbuchordner sind nicht lesbar, daher wird nur der eigene Ordner der App durchsucht. Das Hinzufügen eines Ordners ersetzt sie. { $error }
dict-folders-note = Diese Ordner und ihre Unterordner werden durchsucht. Das Entfernen eines Ordners löscht nichts. Für Details auf einen Ordner tippen.
# A short message; $name is a folder.
dict-folder-removed = Entfernt: { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = KOReader-Daten nicht lesbar.
ko-import-failed = Aus KOReader konnte nichts übernommen werden.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }. Danach schlug das Speichern fehl: { $error }.

    Für den Rest die Übernahme erneut starten.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = Nichts aus KOReader übernommen
ko-import-done-progress =
    { $count ->
        [one] KOReader-Fortschritt für { $count } Buch übernommen
       *[other] KOReader-Fortschritt für { $count } Bücher übernommen
    }
ko-import-done-highlights =
    { $count ->
        [one] KOReader-Markierungen für { $count } Buch übernommen
       *[other] KOReader-Markierungen für { $count } Bücher übernommen
    }
ko-import-done-both =
    Aus KOReader übernommen: { $progress ->
        [one] Fortschritt für { $progress } Buch
       *[other] Fortschritt für { $progress } Bücher
    }, { $highlights ->
        [one] Markierungen für { $highlights } Buch
       *[other] Markierungen für { $highlights } Bücher
    }
ko-import-partial-progress =
    { $total ->
        [one] Fortschritt für { $done } von { $total } Buch übernommen
       *[other] Fortschritt für { $done } von { $total } Büchern übernommen
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] Markierungen für { $highlights-done } von { $highlights-total } Buch übernommen
       *[other] Markierungen für { $highlights-done } von { $highlights-total } Büchern übernommen
    }
ko-import-partial-both =
    Übernommen: { $total ->
        [one] Fortschritt für { $done } von { $total } Buch
       *[other] Fortschritt für { $done } von { $total } Büchern
    } und { $highlights-total ->
        [one] Markierungen für { $highlights-done } von { $highlights-total } Buch
       *[other] Markierungen für { $highlights-done } von { $highlights-total } Büchern
    }
ko-import-empty = Kein Fortschritt und keine Markierungen in KOReader gefunden.
ko-import-empty-copy = KOReader legt sie neben jedem Buch ab. Die Ordner zusammen mit den Büchern kopieren.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } Markierung
       *[other] { $count } Markierungen
    }
ko-import-note-count =
    { $count ->
        [one] { $count } Notiz
       *[other] { $count } Notizen
    }
ko-import-bm-count =
    { $count ->
        [one] { $count } Lesezeichen
       *[other] { $count } Lesezeichen
    }
ko-import-unreadable =
    { $count ->
        [one] { $count } Buch nicht lesbar: { $names }
       *[other] { $count } Bücher nicht lesbar: { $names }
    }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] { $count } Buch nicht lesbar. Darunter: { $names }
       *[other] { $count } Bücher nicht lesbar. Darunter: { $names }
    }
ko-import-note-up-to-date = Nichts zu übernehmen: Alles ist bereits da.
am-import-read-failed = Daten des Amazon-Readers nicht lesbar.
am-import-failed = Aus dem Amazon-Reader konnte nichts übernommen werden.
am-import-done-none = Nichts aus dem Amazon-Reader übernommen
am-import-done-progress =
    { $count ->
        [one] Fortschritt aus dem Amazon-Reader für { $count } Buch übernommen
       *[other] Fortschritt aus dem Amazon-Reader für { $count } Bücher übernommen
    }
am-import-empty = Kein Fortschritt aus dem Amazon-Reader gefunden.
am-import-empty-note = Der Amazon-Reader merkt sich die Position in jedem dort geöffneten KFX-, AZW3- und MOBI-Buch. Geschützte Bücher zeigen ihren Fortschritt ohnehin.
am-import-note = Nur die Position in jedem Buch. Markierungen und Notizen bleiben im Amazon-Reader.

## Updates, Rollback & What’s New

update-blocked = Zum Installieren von Updates die App normal starten.
# A button: installs the update.
update-action = Aktualisieren
# A button: closes the question.
update-later = Später
# The question before an update, and the line under it for a download.
update-question-title = Auf { -app-name } { $version } aktualisieren?
update-question-size = Downloadgröße: { $size }.
update-no-notes = Keine Hinweise zu dieser Version.
update-file-parts = Installiert auch: { $names }
# $files is a list of file names.
update-file-blocked = Neben der Zip-Datei fehlen Dateien: { $files }. Zuerst dorthin kopieren oder den jeweiligen Download unter „Downloads“ entfernen.
# The title of a page: optional parts of the app.
downloads-title = Downloads
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = Wird installiert: { $name }
update-removing-module = Wird entfernt: { $name }
update-refused-title = Neustart nicht möglich
update-refused-body = Der Lesestand ließ sich nicht speichern, daher kein Neustart. Das Update ist geladen und wird beim nächsten Versuch installiert.
update-preparing = Vorbereitung…
update-restarts-soon = Gleich folgt ein Neustart.
# A title: the app is being updated.
update-to-version = Update auf { $version }
update-note-unchanged = Nichts wurde geändert: Version { $version } ist weiter installiert.
go-back-title = Zurück zu { -app-name } { $version }?
# A button: goes back to the older version.
go-back-confirm = Zurückgehen
go-back-message = Die App startet neu mit Version { $previous } und bietet { $current } nicht mehr an. Bücher, Einstellungen und Positionen bleiben, wie sie sind.
go-back-going = Version wird gewechselt…
# A button: keeps the newer version.
go-back-stay = Bei { $version } bleiben
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = Sie brach beim Start mit Fehler { $code } ab.
rollback-reason-abort = Sie brach beim Start durch einen internen Fehler ab.
rollback-reason-signal = Sie stürzte beim Start ab (Signal { $signal }).
rollback-reason-hang = Sie war nach zwei Minuten noch nicht offen.
rollback-reason-interrupted = Sie wurde beim Start zweimal unterbrochen, zum Beispiel durch einen Neustart.
rollback-reason-install = Die neuen Dateien ließen sich nicht installieren.
rollback-reason-other = Der Launcher nannte den Grund „{ $reason }“.
rollback-download-undone = Download zurückgenommen
rollback-module-asked = Die Änderung an den Downloads wurde wie gewünscht rückgängig gemacht.
rollback-module-undone = Die Änderung an den Downloads wurde rückgängig gemacht, denn danach startete die App nicht.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = Version { $version } ist weiter installiert.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Zurück zur vorigen Version
rollback-title-version = Zurück zu { -app-name } { $version }
rollback-asked = Die App ist wie gewünscht wieder auf Version { $version }.
# The same where its number isn’t known.
rollback-asked-previous = Die App ist wie gewünscht wieder auf der vorigen Version.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = Sie bietet { $version } nicht mehr an.

## News on Home

# A report of the crash waits to be sent.
news-crash = Die App hat sich selbst beendet
news-crash-line = Bericht gespeichert
# $place is a folder on the device.
news-crash-text = Ein Bericht liegt auf dem { $device }, in { $place }. Zum Senden per WLAN kopieren.
# Under “Back to version …” on Home: why.
news-back-asked = Wie gewünscht
news-back-download = Die App startete mit der Änderung nicht
news-back-failed-version = Version { $version } startete nicht
# The same where its number isn’t known.
news-back-failed-new = Die neue Version startete nicht
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = Version { $version } startete nicht.
# The same where its number isn’t known.
rollback-failed-new = Die neue Version startete nicht.
news-back-not-again = Diese Version wird nicht mehr angeboten.
news-updated = Auf Version { $version } aktualisiert
news-updated-line = Neuerungen ansehen
news-untested-line = Was tun, wenn etwas falsch aussieht
news-update = Version { $version } ist bereit
news-update-line = Neuerungen und Update
news-update-from-file = Aus einer Datei

## Work That Takes a While

# A button: stops the work.
progress-stop = Stoppen
update-getting = { -app-name } { $version } wird geladen
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } von { $total }. Danach Neustart.
update-waits-for-check = Wartet auf die Prüfung…
update-checking = Dateien werden geprüft…
import-looking = Suche läuft…
import-looked =
    { $total ->
        [one] { $done } von { $total } Buch durchgesehen
       *[other] { $done } von { $total } Büchern durchgesehen
    }
import-books-done =
    { $total ->
        [one] { $done } von { $total } Buch
       *[other] { $done } von { $total } Büchern
    }
import-highlights-done =
    { $total ->
        [one] Markierungen: { $done } von { $total } Buch
       *[other] Markierungen: { $done } von { $total } Büchern
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } Buch mit neuerer Position
       *[other] { $count } Bücher mit neuerer Position
    }
import-finished =
    { $count ->
        [one] { $count } gelesenes Buch
       *[other] { $count } gelesene Bücher
    }
import-given-up =
    { $count ->
        [one] { $count } abgebrochenes Buch
       *[other] { $count } abgebrochene Bücher
    }
import-open-skipped =
    { $count ->
        [one] { $count } Buch ist geöffnet und wird ausgelassen
       *[other] { $count } Bücher sind geöffnet und werden ausgelassen
    }
import-one-way = Die Dateien von KOReader bleiben unverändert.
# A button: copies the places and highlights here.
import-bring-over = Übernehmen
# A button: closes the question.
import-not-now = Nicht jetzt
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = { $done } von { $total } verschoben
stopped-deleted = { $done } von { $total } gelöscht
stopped-marked-finished = { $done } von { $total } als gelesen markiert
stopped-marked-unfinished = { $done } von { $total } als nicht fertig gelesen markiert
stopped-move-one = „{ $name }“ konnte nicht verschoben werden und ist noch am alten Ort.
stopped-move-two = „{ $name }“ konnte nicht verschoben werden, daher wurde abgebrochen. Dieses Element und „{ $other }“ sind noch am alten Ort.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] „{ $name }“ konnte nicht verschoben werden, daher wurde abgebrochen. Dieses und { $count } weiteres Element sind noch am alten Ort.
       *[other] „{ $name }“ konnte nicht verschoben werden, daher wurde abgebrochen. Dieses und { $count } weitere Elemente sind noch am alten Ort.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = „{ $name }“ ist jetzt in „{ $folder }“, aber nicht alle KOReader-Daten konnten folgen, daher wurde abgebrochen.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] { $count } weiteres Element ist noch am alten Ort.
       *[other] { $count } weitere Elemente sind noch am alten Ort.
    }
stopped-delete-one = „{ $name }“ konnte nicht gelöscht werden und ist noch da.
stopped-delete-two = „{ $name }“ und „{ $other }“ konnten nicht gelöscht werden und sind noch da.
stopped-delete-more =
    { $count ->
        [one] „{ $name }“ und { $count } weiteres Element konnten nicht gelöscht werden und sind noch da.
       *[other] „{ $name }“ und { $count } weitere Elemente konnten nicht gelöscht werden und sind noch da.
    }
stopped-mark-one = „{ $name }“ konnte nicht markiert werden und bleibt, wie es war.
stopped-mark-two = „{ $name }“ konnte nicht markiert werden, daher wurde abgebrochen. Dieses Element und „{ $other }“ bleiben, wie sie waren.
stopped-mark-more =
    { $count ->
        [one] „{ $name }“ konnte nicht markiert werden, daher wurde abgebrochen. Dieses und { $count } weiteres Element bleiben, wie sie waren.
       *[other] „{ $name }“ konnte nicht markiert werden, daher wurde abgebrochen. Dieses und { $count } weitere Elemente bleiben, wie sie waren.
    }
stopped-skipped =
    { $count ->
        [one] { $count } wurde übersprungen.
       *[other] { $count } wurden übersprungen.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] { $count } Buch darin wurde gelöscht.
       *[other] { $count } Bücher darin wurden gelöscht.
    }
stopped-sidecars =
    { $count ->
        [one] Die KOReader-Daten von { $count } gelöschten Buch sind noch da.
       *[other] Die KOReader-Daten von { $count } gelöschten Büchern sind noch da.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Einstellungen suchen
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Keine passende Einstellung
# A short message over any page of Settings.
settings-save-error = Einstellung nicht gespeichert
settings-page-about = Über diesen { $device }
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Lesen
settings-page-library = Bibliothek
settings-page-help = Hilfe
settings-page-gestures = Gesten
settings-page-advanced = Erweitert
settings-page-dark-mode = Dunkelmodus
settings-page-sleep-picture = Standby-Bild
settings-page-language = Sprache
settings-page-library-folders = Ordner
# What the page Home of the app shows.
settings-page-home = Startseite
# How the covers of books look.
settings-page-covers = Cover
settings-page-text = Text
settings-page-page-layout = Seitenlayout
settings-page-text-files = Textdateien
settings-page-interface-font = Menüschrift
interface-font-note = Für Menüs und Schaltflächen, nicht für Bücher.
settings-page-sync-server = Server
settings-page-catalogs = Kataloge
# A row and a title; its value is the folder.
settings-page-catalog-folder = Bücher speichern in
settings-page-calibre = calibre
settings-page-calibre-folder = Bücher senden an
settings-page-screen = Anzeige
settings-page-sync = Sync
settings-page-general = Allgemein
settings-page-highlights-marks = Markieren und merken
settings-page-tapping = Tippzonen
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Seite auffrischen
# Which hand holds the device.
settings-page-hand = Lesehand
settings-page-wi-fi = WLAN
settings-page-keyboard-languages = Tastatursprachen
settings-page-prepare = Bücher vorbereiten
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Leseoptionen
settings-head-library = Bibliotheksoptionen
settings-head-screen = Anzeigeoptionen
settings-head-sync = Sync-Optionen
settings-head-general = Allgemeines
# Rows of Settings.
settings-row-calibre = calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Handy und andere E-Reader
settings-row-quick-settings = Schnellzugriff
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = Aus einem Browser
settings-value-calibre = Aus calibre am Computer
settings-kw-rotation = ausrichtung, drehen, drehung, rotation, hochformat, querformat, auto-drehung, bildschirm drehen
settings-kw-hand = linkshänder, rechtshänder, eine hand, einhändig, lesehand, links, rechts, menüs, tippzonen
# A row and a title.
settings-short-updates = Updates
settings-kw-display = bildschirm, anzeige, display, ausrichtung, oberfläche
settings-kw-library = bücher, speicherort, ordner, bibliotheksordner, ordner hinzufügen
settings-kw-lookup = nachschlagen, definitionen, wörterbuch, wörterbücher, lexikon, übersetzen, übersetzung, wörterbücher verwalten, stardict, wörter
settings-kw-wifi = wlan, wifi, wi-fi, drahtlos, netzwerk, internet, transfer, übertragen
settings-kw-updates = version, aktualisierung, aktualisieren, upgrade, updates, downloads
settings-kw-downloads = downloads, schriften, wortformen, installieren, entfernen
settings-kw-help = support, hilfe, fehler, bug, bericht, problem
settings-kw-gestures = berührung, wischen, tippen, halten, bedienung, anleitung, menü
settings-kw-dark-mode = nacht, nachtmodus, invertieren, dunkel, dark mode, geisterbilder
settings-kw-sleep-picture = bildschirmschoner, sperrbildschirm, hintergrundbild, bild, foto, ruhezustand, standby, ausgewählt, einzeln
settings-kw-language = sprache, englisch, deutsch, russisch, oberfläche, language
settings-kw-translate = deepl, google, übersetzen, übersetzung, übersetzer
settings-kw-top-drawer = kacheln, schnellzugriff, schnelleinstellungen, leiste, quick settings
settings-kw-home = zuletzt gelesen, statistik, lesestatistik, weiterlesen, home, startseite
settings-kw-covers = vorschaubilder, buchumschlag, titelbild, strecken, seitenverhältnis, ränder, fortschrittsbalken, ordnervorschau, prozent, punkte, abzeichen
settings-kw-keyboard-layouts = tippen, sprache, tastatur, tastaturlayout, layout, qwertz, englisch, deutsch, spanisch, dänisch, norwegisch, schwedisch, russisch, ukrainisch, arabisch, hebräisch
settings-kw-text = schrift, schriftart, schriftgröße, größe, fett, zeilenabstand, wortabstand, kontrast, ausrichtung, blocksatz, absätze, einzug, silbentrennung, buchformat, css, typografie, font
settings-kw-page-layout = ränder, seitenränder, leiste, kopfzeile, fußzeile, obere leiste, untere leiste, fortschrittslinie, kapitelmarken, statusleiste, zwei seiten, querformat, eine zeile mehr
settings-kw-pages = seitenzahlen, seitennummern, buchseite, verlag, echte seiten, fußnoten, endnoten, anmerkungen, seiten, zeichen, buchstaben
settings-kw-tap-zones = berührung, touch, blättern, umblättern, linkshänder, hälfte, lesezeichen, rtl, arabisch, hebräisch, rechts nach links, tippzonen, antippen, nur wischen, versehentlich
settings-kw-highlights = unterstreichen, durchstreichen, markierungen, markieren, farbe, lesemarke, lesezeichen, highlights
settings-kw-text-files = txt, klartext, readme, lizenz, klein
settings-kw-interface-font = schrift, schriftart, oberfläche, menüs, inter, aussehen, font, ui
settings-kw-server-settings = sync, synchronisieren, abgleich, server, bookorbit, koreader, crosspoint, kosync, position, lesefortschritt, amazon, handy, smartphone, e-reader
settings-kw-sync-server = sync, bookorbit, koreader, crosspoint, kosync, adresse, anmeldung, login, passwort, details, titel, metadaten
settings-kw-refresh = geisterbilder, ghosting, blitzen, flackern, auffrischen, aktualisieren, refresh, e-ink, schatten, vollbild-aktualisierung
settings-kw-catalogs = opds, calibre, bücher herunterladen, katalog
settings-kw-catalog-folder = downloads, speicherort, wohin mit büchern, ordner
settings-kw-calibre = calibre, drahtlos, wireless device, an gerät senden, computer
settings-kw-calibre-folder = calibre, speicherort, ordner, wohin mit büchern
settings-kw-about = gerät, system, modell, arbeitsspeicher, ram, speicher, cpu, prozessor, firmware, laufzeit, ip, adresse, netzwerk, version, info

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Modell
about-firmware = Firmware
# How long the device has been on.
about-running-for = Betriebszeit
about-running-under-minute = Unter einer Minute
# Two of these stand together: “1 day 17 hours”.
about-running-minutes =
    { $count ->
        [one] { $count } Minute
       *[other] { $count } Minuten
    }
about-running-hours =
    { $count ->
        [one] { $count } Stunde
       *[other] { $count } Stunden
    }
about-running-days =
    { $count ->
        [one] { $count } Tag
       *[other] { $count } Tage
    }
about-ip-address = IP-Adresse
about-not-connected = Nicht verbunden
# A size: “256 MB”.
about-mib = { $value } MB
about-memory-and-storage = RAM und Speicher
about-free-memory = Freier RAM
about-used-by-verso = Von der App belegt
about-free-storage = Freier Speicher
# Free memory or storage, of all there is.
about-free-mb = { $free } von { $total } MB
about-free-mb-est = ca. { $free } von { $total } MB
about-free-gb = { $free } von { $total } GB
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Prozessor, gesamt
about-cpu-verso = Prozessor, diese App
# A switch: the numbers follow while the page is open.
about-keep-measuring = Laufend messen
about-kw-interval = live, intervall, laufend, aktualisieren

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Optimal
letters-normal = Normal
# A row and a title: how the letters are drawn.
advanced-letters = Schriftbild
advanced-note = Technische Optionen. Auch ohne sie läuft alles gut.
letters-fast = Schnell
letters-best-note = Buchstaben wie f und i sind verbunden, wie im Druck. Öffnet Bücher am langsamsten.
letters-normal-note = Sieht fast gleich aus und öffnet Bücher schneller. Im Zweifel so lassen.
letters-fast-note = Öffnet Bücher am schnellsten, aber Buchstabenabstände können ungleich sein.
shaping-next-book = Ab dem nächsten geöffneten Buch.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Optischer Randausgleich
advanced-hanging-line = Kommas und Punkte ragen etwas hinaus, damit der Textrand gerade wirkt.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Automatisch
advanced-prelayout-charging = Nur beim Laden
# Books are never prepared ahead.
advanced-prelayout-off = Aus
advanced-prepare-note = Die nächsten Bücher öffnen sich schneller. Braucht etwas Akku.
advanced-kw-prelayout = akku, laden, bücher vorbereiten, cache, leistung, geschwindigkeit, hintergrund
general-ask-exit = Vor dem Beenden fragen
general-kw-exit = beenden, schließen, verlassen, exit
# The hand that holds the device, or the side its panels open on.
hand-left = Links
hand-right = Rechts
hand-note = Menüs öffnen sich auf dieser Seite, die Tippzonen folgen.
hand-note-panels = Menüs öffnen sich auf dieser Seite.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Kindle-Shop anhalten
advanced-kindle-store-line = Macht etwas RAM frei. Der Shop läuft nach dem Beenden wieder.
# A heading over options for developers.
advanced-developer = Entwickler
advanced-kw-shaping = ligaturen, schriften, freetype, harfbuzz, buchstaben, schriftbild, verbundene buchstaben, text shaping
advanced-kw-hanging = typografie, rand, satzzeichen, hängende interpunktion
advanced-kw-confirm-exit = beenden, schließen, ssh, bestätigen, nachfragen, exit
advanced-kw-kindle-store = ram, arbeitsspeicher, amazon, kindle store, dienste
advanced-kw-developer = debug, entwicklung

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Mittel
dark-use = Dunkelmodus nutzen
# The value of the row Dark mode.
dark-mode-on = Ein
dark-mode-off = Aus
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Auffrischen nach so vielen Seiten
# A tile under dark-clear-label.
dark-refresh-as-light = Wie im Hellmodus
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Nie
dark-chapter-flash-search = Am Kapitelanfang im Dunkelmodus blitzen
dark-pictures = Bilder und Cover
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = Weniger
dark-cleaner = Sauberer
dark-flashes = Blitzen im Dunkelmodus
dark-flashes-note = „Weniger“ lässt mehr Schatten stehen. „Sauberer“ blitzt öfter.
dark-kw-flashes = voreinstellung, geisterbilder, ghosting, weniger blitzen, flackern, schatten
dark-clear-search = Seite im Dunkelmodus auffrischen
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Nur das Bild
dark-chapter-tile = Am Kapitelanfang blitzen
dark-pictures-no-flash = Kein Blitzen
dark-pictures-screen = Vollbild
dark-pictures-search = Bilder und Cover im Dunkelmodus
dark-kw-use = nacht, nachtmodus, dark mode
dark-kw-refresh = geisterbilder, ghosting, blitzen, flackern, auffrischen, vollbild-aktualisierung
dark-kw-pictures = blitzen, bilder, fotos
# A label: how the page is turned.
display-orientation = Ausrichtung
display-auto-rotate-note = Hoch- und Querformat bleiben erhalten, gedreht wird nur kopfüber.
display-refresh-every-page = Jede Seite
refresh-fast-turns = Schnelles Blättern
refresh-clear-note = Auf E-Ink können schwache Schatten früherer Seiten bleiben. Ein kurzes Blitzen entfernt sie.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = In Büchern, nach so vielen Seiten
refresh-books-search = Seite in Büchern auffrischen
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = In Listen und Menüs, nach so vielen Seiten
refresh-lists-search = Seite in Listen und Menüs auffrischen
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Nie
refresh-swipe-tile = Schieben statt Blitzen (Experiment)
refresh-swipe-search = Schieben statt Blitzen
refresh-every-pages =
    { $count ->
        [one] Jede Seite
       *[other] Alle { $count } Seiten
    }
refresh-kw-swipe-flashes = wischen statt blitzen, animation, blitzen, flackern, geisterbilder, ohne blitz, auffrischen
refresh-kw-fast-turns = geschwindigkeit, schnell, umblättern, langsam, geisterbilder, blitzen
display-page-animation = Animation beim Blättern
display-page-animation-note = Die neue Seite gleitet herein.
advanced-sharper = Schärfere Buchstaben
advanced-sharper-note = Macht manche Schriften schärfer und manche schlechter.
display-kw-hinting = scharf, schärfe, pixel, raster, glyphen, hinting, schrift
display-kw-orientation = drehen, querformat, hochformat, rotation
display-kw-auto-rotate = sensor, ausrichtung, hochformat, querformat, sperren, automatisch drehen
display-kw-flash = geisterbilder, ghosting, blitzen, flackern, auffrischen, buchseiten, menüs
display-kw-animation = animation, wischen, blättern, umblättern
interface-font-not-found = { $font } nicht gefunden, stattdessen Inter
interface-deep-blacks = Tieferes Schwarz in Bildern
interface-deep-blacks-note = Cover und Bilder wirken weniger grau.
interface-kw-deep-blacks = kontrast, dunkel, grau, blass, cover, comics, manga, bilder, tiefschwarz
keyboard-kw-layout = tastatur, layout, sprache
keyboard-languages-note = Mehrere können eingeschaltet sein. Die Globus-Taste wechselt zwischen ihnen.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } Kachel
       *[other] { $count } Kacheln
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Eine Kachel antippen, um zu sehen, was sie tut.
drawer-edit-drag = Zum Verschieben ziehen.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = Wer im Schnellzugriff eine Kachel hält, öffnet ihre Einstellungen.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Aufnehmen
drawer-edit-take-out = Entfernen
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Immer dabei
drawer-edit-full = Höchstens 12. Zuerst eine entfernen.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Nicht im Schnellzugriff
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Schaltet WLAN ein und aus.
drawer-about-bluetooth = Schaltet es ein und aus. Geräte in den { $device }-Einstellungen koppeln.
drawer-about-dark = Weißer Text auf Schwarz. Cover und Bilder bleiben unverändert.
drawer-about-rotate = Dreht den Bildschirm quer oder kopfüber.
drawer-about-refresh = Blitzt einmal, um Schatten zu entfernen.
drawer-about-transfer = Bücher per WLAN vom Handy oder Computer senden.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Aus: Auf der Seite wirkt nur Wischen.
drawer-about-exit = Zurück zur normalen { $device }-Oberfläche.
drawer-about-settings = Öffnet alle Einstellungen.
drawer-about-sleep = Schaltet den { $device } in den Standby, wie die Ein/Aus-Taste.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Sendet die aktuelle Seite jetzt an andere Geräte.
drawer-about-calibre = Verbindet mit calibre am Computer.
# When the page is turned.
drawer-about-animation = Die neue Seite gleitet herein.
# When the screen is cleared.
drawer-about-slide-flash = Schiebt die Seite, statt zu blitzen. Ein Experiment.
drawer-about-deep-blacks = Macht Cover und Bilder weniger grau.
drawer-about-screenshot = Speichert nach 5 Sekunden ein Bild des Bildschirms.
drawer-about-report = Speichert einen Problembericht auf dem { $device }. Sendet nichts.
# The model of the device.
drawer-about-about = Zeigt Modell, RAM und freien Speicher.
drawer-about-ssh = Für Technikfans: den { $device } vom Computer aus steuern.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = Die beiden Blättertasten tauschen ihre Funktion.
help-report = Problem melden
help-report-sends = Speichert einen Bericht und zeigt, wohin damit
help-creating-report = Bericht wird erstellt…
# Opens the user guide.
help-open-guide = Handbuch
help-guide-unread = Das Handbuch ist nicht lesbar. Eine Neuinstallation der App bringt es zurück.
help-kw-guide = anleitung, handbuch, benutzerhandbuch, hilfe, bedienung
help-run-setup = Einrichtung wiederholen
help-setup-about = Lesehand, Blättern und Bücher
help-gestures-line = Tippen, Wischen und Halten im Buch
help-kw-setup = erste einrichtung, willkommen, setup
help-kw-report = problembericht, fehler, bug, log, feedback, rückmeldung, support
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Stapel
library-preview-icon = Symbol
library-folders-about = Bücher in Unterordnern werden auch gefunden. Ist ein Ordner ausgeschaltet, sind seine Bücher verborgen, die Positionen darin bleiben erhalten.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books }, verborgen
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, in { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = Ordner von KOReader, { $books }
library-amazon-books = Amazon-Bücher
library-amazon-books-line = Aus dem Kindle-Shop. Sie öffnen sich im Amazon-Reader
library-amazon-opening = Öffnet sich im Amazon-Reader…
library-amazon-failed = Der Amazon-Reader hat das Buch nicht geöffnet.
library-amazon-restart = Für Amazon-Bücher die App beenden und neu starten.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Shop-Bücher
library-store-books-folder = Shop-Bücher
library-store-books-note =
    { $count ->
        [one] { $count } Buch mit DRM-Schutz ist verborgen.
       *[other] { $count } Bücher mit DRM-Schutz sind verborgen.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = Bandnummern
library-covers-formats = Formate
# A row and a title.
library-koreader-import = Import aus KOReader
library-amazon-import = Import aus Amazon-Reader
library-kw-amazon-books = kindle-shop, kindle store, gekauft, kindle unlimited, ausgeliehen, drm, geschützt
library-text-files-line = Zeigt .txt-Bücher. Winzige Dateien und Notizen wie README bleiben verborgen.
library-kw-store-books = kobo, kepub, drm, geschützt, verborgen, shop
library-kw-koreader = fortschritt, positionen, koreader, import, übernehmen, markierungen, amazon
library-kw-amazon-import = fortschritt, positionen, kindle, amazon, import, übernehmen
library-reset-stats = Lesestatistik löschen
library-reset-stats-title = Gesamte Lesestatistik löschen?
library-reset-stats-message = Lesezeit, Seiten und Sitzungen aller Bücher werden gelöscht, ebenso Tage in Folge und Kalender. Das Datum bei „Gelesen“ und das Tagesziel bleiben. Das lässt sich nicht rückgängig machen.
library-kw-reset-stats = statistik, lesezeit, serien, löschen, zurücksetzen, neu anfangen, lesestatistik
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Bücher hinzufügen
# The value of the row Catalogs: there are none.
catalog-none = Keine
catalog-count =
    { $count ->
        [one] { $count } Katalog
       *[other] { $count } Kataloge
    }
# A button and a title.
catalog-add = Katalog hinzufügen
catalog-none-note = Ein Katalog ist eine Bibliothek im Internet oder zu Hause. Nach dem Hinzufügen lassen sich seine Bücher laden.
# A row; its value is a folder.
catalog-save-to = Bücher speichern in
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Ordner mit den meisten Büchern
# The same as a value, with less room.
catalog-folder-default-row = Ordner mit meisten Büchern
# The value when no folder has books yet.
catalog-folder-auto = Standardordner
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Typ
# A catalog of another kind.
catalog-preset-other = Anderer
catalog-name = Name
catalog-name-and-password = Name und Passwort
# The value of Name and password: the catalog needs none.
catalog-login-none = Keine
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Noch keine Adresse
catalog-address = Adresse
catalog-username = Benutzername
catalog-password = Passwort
# In the empty field, when a password is saved.
catalog-password-keep = Leer lassen, um das gespeicherte zu behalten
catalog-test-connection = Verbindung testen
# The value of "Test the connection".
catalog-test-checking = Wird geprüft…
# What the test found: the catalog answers.
catalog-test-works = In Ordnung
catalog-test-wifi-off = WLAN ist aus. Einschalten und erneut versuchen.
catalog-test-login = Benutzername oder Passwort falsch
catalog-test-forbidden = Der Server hat diesen Katalog verweigert
catalog-test-not-a-catalog = Diese Adresse ist kein OPDS-Katalog
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = Der Katalog antwortet nicht
catalog-no-answer-home = { $host }. Prüfen, ob der Computer an und im selben WLAN ist.
catalog-no-answer-web = { $host }. Dieses Netzwerk hat vielleicht kein Internet.
catalog-check-login = { $host }. Die Anmeldung unter Einstellungen → Bibliothek → Kataloge prüfen.
catalog-test-unreachable = Unter dieser Adresse ist kein Server erreichbar.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Fehlt
# A button: takes the catalog off the list.
catalog-remove = Entfernen
catalog-remove-title = Diesen Katalog entfernen?
catalog-remove-message = „{ $name }“ entfernen? Geladene Bücher bleiben in der Bibliothek. Das lässt sich nicht rückgängig machen.
catalog-save-failed = Katalog nicht gespeichert
catalog-not-encrypted = Dieser Katalog ist nicht verschlüsselt: Andere im Netzwerk können das Passwort mitlesen.
catalog-kw-open = opds, calibre, bücher online, bücher herunterladen
catalog-kw-add = neuer katalog, opds
catalog-kw-save-to = download-ordner, speicherort, wohin mit büchern
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, typ, art
catalog-kw-name = name des katalogs, katalogname
catalog-kw-address = opds-url, serveradresse, url
catalog-kw-login = benutzername, passwort, anmeldung, login
catalog-kw-test = verbindung prüfen, testen
catalog-kw-remove = katalog löschen
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Katalog hinzufügen
# In place of the catalog’s list.
catalog-loading = Wird geladen…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = { $name } durchsuchen
# The title of the page with what a search found.
catalog-search-for = „{ $words }“
catalog-truncated =
    { $limit ->
        [one] Nur der erste { $limit } Eintrag. Die Liste geht auf dem Server weiter
       *[other] Nur die ersten { $limit } Einträge. Die Liste geht auf dem Server weiter
    }
catalog-search-failed = Suche für diesen Katalog nicht abrufbar
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Laden
catalog-sample = Leseprobe
catalog-other-files = Andere Dateien
# Stops the download of a book.
catalog-book-stop = Stoppen
# What a catalog says about a book: each stands before its value.
catalog-about-series = Reihe
catalog-about-language = Sprache
catalog-about-subject = Thema
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Dateien
# Under a file’s format, before its size.
catalog-file-best = Ideal zum Lesen
# Little room: not longer than the English.
catalog-file-amazon = Auch für Amazon-Reader
catalog-file-sample = Die ersten Kapitel
catalog-file-sample-line = Leseprobe, { $format }
catalog-not-available = Hier nicht lesbar
catalog-book-gone = Dieses Buch ist nicht mehr in der Bibliothek
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = In Bibliothek
catalog-row-downloading = Lädt, { $percent } %
# The download failed.
catalog-row-failed = Fehler
# The download hasn’t started.
catalog-state-waiting = Wartet
catalog-state-finishing = Gleich fertig…
catalog-sheet-error = { $error }
catalog-err-login = Benutzername oder Passwort falsch
catalog-err-wifi-off = Zum Laden des Buchs WLAN einschalten
catalog-err-not-connected = WLAN wird verbunden…
catalog-err-no-connection = Keine WLAN-Verbindung
catalog-err-unreachable = Katalog nicht erreichbar
catalog-err-timeout = Der Katalog hat zu lange nicht geantwortet
catalog-err-busy = Katalog überlastet. Später erneut versuchen
catalog-err-status = Antwort des Servers: { $code }
catalog-err-forbidden = Der Server hat den Download verweigert
catalog-err-not-found = Dieses Buch ist nicht mehr im Katalog
catalog-err-too-large = Dieses Buch ist zu groß zum Laden
catalog-err-space = Zu wenig Platz auf dem { $device }
catalog-err-live-edited = App-Daten wurden geändert. Erneut laden
catalog-err-unsupported = Dieses Format ist nicht lesbar
catalog-err-unknown-catalog = Dieser Katalog ist nicht mehr gespeichert
catalog-err-disk = Buch nicht gespeichert
catalog-web-invalid = Name, Adresse und Anmeldung prüfen und erneut versuchen.
catalog-web-not-found = Dieser Katalog ist nicht mehr gespeichert
catalog-web-save-failed = Der Katalog konnte nicht gespeichert werden.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = zuletzt gelesen
# The value when Home shows only the open book.
home-current-only = Nur aktuelles Buch
home-recent-books = Zuletzt gelesen
home-kw-recent = weiterlesen, letzte bücher, regal, cover
home-kw-stats = statistik, zeit, serie, karte, lesestatistik
home-kw-goal = ziel, leseziel, minuten, seiten, tage in folge, tagesziel
home-value-stats = Statistik
# A heading and a switch: how long was read today.
home-today = Heute gelesen
home-today-search = „Heute gelesen“ auf der Startseite
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Tagesziel: { $goal }
# A button: deletes the statistics.
home-reset-stats = Statistik löschen
home-reset-stats-note = Löscht alle Lesezeiten und Tage in Folge. Fragt vorher nach.
covers-folder-previews = Ordnervorschau
covers-stretch = Cover füllend strecken
covers-series-badges = Bandnummern auf Covern
covers-kw-previews = vorschaubilder, miniaturen
covers-kw-stretch = seitenverhältnis, ränder, rahmen, anpassen, strecken
covers-kw-series = reihe, serie, band, nummer, abzeichen
covers-format-tags = Formate auf Büchern
covers-kw-formats = pdf, epub, cbz, fb2, dateityp, dateiendung, abzeichen
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Stapel
covers-value-latest = Letztes Buch
covers-value-icons = Symbole
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Ordner zeigen als
# Its cover stands for the folder.
covers-last-read = Letztes Buch
# A heading over what is shown on a cover.
covers-on = Auf Covern
# A switch: each book of a series shows its number on the cover.
covers-series = Reihe
# A switch: the kind of file, such as PDF.
covers-format = Format
covers-format-note = Ein kleines Etikett wie PDF oder FB2 auf dem Cover.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Füllend strecken
# A heading: how far a book is read, under its cover.
covers-progress = Fortschritt
# A solid line, or dots.
covers-bar-line = Linie
covers-bar-dots = Punkte
# A switch: the line is longer for longer books.
covers-bar-longer = Länger bei langen Büchern
progress-style-search = Stil der Fortschrittsanzeige
progress-length = Linienlänge nach Buchlänge
progress-kw-style = lesefortschritt, prozent, punkte, stil, balken
progress-kw-length = größe, seiten, nach länge, balken
# A button and a title.
folders-add = Ordner hinzufügen
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Wörterbücher laden

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Leisten oben & unten
page-layout-top = Leiste oben
page-layout-bottom = Leiste unten
page-layout-progress-only = Nur Fortschrittslinie
page-layout-none = Keine Leisten
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Tippen für die vorige Seite
zones-side = Schmaler Rand
zones-half = Halbe Seite
zones-swipes-note = Wischen geht immer.
# Under the choice Off of Tapping the page.
zones-off-note = Nur Wischen wirkt. Seitwärts blättert um, nach oben öffnet das Menü, nach unten den Schnellzugriff. Links öffnen sich weiter durch Tippen.
zones-kw-label = berührung, blättern, umblättern, linkshänder
zones-kw-corner = lesezeichen entfernen, lesezeichen, auf obere rechte ecke tippen
zones-kw-word-mark = lesemarke, doppeltippen, wo aufgehört, auf wort doppeltippen, stelle merken
zones-kw-rtl = rtl, arabisch, hebräisch, rechts nach links, richtung, blättern umkehren
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Zurück
tap-zone-menu = Menü
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Bildschirmseiten
pages-book = Buchseiten
pages-numbers = Seitenzahlen
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = Für Inhalt, Notizen und Suche. Die Zahl unten auf der Seite wird unter „Layout“ eingestellt.
pages-notes-out-search = Anmerkungen nicht mitzählen
pages-notes-skip-search = Anmerkungen beim Blättern überspringen
# How many letters make one page.
pages-letters = Zeichen pro Seite
pages-letters-label = Wenn ein Buch keine Seitenzahlen hat
pages-notes-label = Anmerkungen am Buchende
pages-notes-out = Nicht im Fortschritt mitzählen
pages-notes-skip = Beim Blättern überspringen
pages-kw-chars = berechnet, zeichen, buchseite, feste seiten, zeichen pro seite, buchstaben
pages-kw-hide-notes = fußnoten, endnoten, anmerkungen, verborgen, prozent
pages-kw-skip-hidden = fußnoten, endnoten, anmerkungen, blättern, umblättern
reading-swap-buttons = Blättertasten tauschen
reading-swap-buttons-note = Jede Taste blättert in die andere Richtung.
reading-double-tap = Blättern durch Doppeltippen
reading-double-tap-note = Doppeltippen auf die Rückseite oder den Rand des Kindle blättert zur nächsten Seite.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Blättern
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Ein
# They do nothing.
tap-turns-off = Aus
reading-fast-turns-line = Beim schnellen Blättern sind Seiten grob, danach werden sie scharf.
reading-rtl-turns = Rechts-nach-links-Bücher andersherum blättern
reading-koreader = KOReader-Fortschritt prüfen
reading-kw-swap = umkehren, tasten, knöpfe
reading-kw-double-tap = tippen, rückseite, rahmen, geste, nächste seite
reading-kw-koreader = sync, position, koreader, fortschritt, prüfen, abgleich
highlights-kw-style = unterstreichen, durchstreichen, markieren
highlights-kw-colour = farbe, farben
# A heading over the style and the colour of new highlights.
highlights-new = Neue Markierungen
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Markiert
highlights-style-search = Stil neuer Markierungen
highlights-colour-search = Farbe neuer Markierungen
# A heading over the marks a tap makes.
highlights-marks = Stellen merken
highlights-reading-mark = Doppeltippen auf ein Wort merkt die Stelle
highlights-corner = Tippen auf obere Ecke setzt Lesezeichen
text-value = { $font }, { $size } pt
text-sample-1 = Die See lag glatt und blass im frühen Licht, und über der Hafenmauer zog eine Reihe Möwen langsam ihre Kreise.
text-sample-2 = Sie faltete den Brief zweimal, schob ihn zwischen die Seiten und ging den Klippenweg entlang, bevor der Nebel sich hob.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Buchcover
sleep-show-pictures = Bilder
# Pictures come one after another, by their names.
sleep-order-in-order = Der Reihe nach
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = Füllend
# The same for a picture.
sleep-picture-fill = Füllend
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = Weiß
sleep-bg-black = Schwarz
sleep-subfolders-note = Bilder in Unterordnern von verso/sleep werden nicht verwendet.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Anzeigen
sleep-show-search = Im Standby anzeigen
# A heading in Settings, Screen.
sleep-heading = Im Standby
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Cover
sleep-cover-search = Standby-Cover
sleep-pictures-search = Standby-Bilder
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Im Buch das Cover, sonst Bilder
# A tile and a value: all of the cover shows.
sleep-size-whole = Ganz
# The same for a picture.
sleep-picture-whole = Ganz
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Rand schwarz
sleep-sides-white = Rand weiß
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Ganz, Rand schwarz
sleep-cover-value-white = Ganz, Rand weiß
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Reihenfolge
# In random order.
sleep-order-shuffled = Zufällig
# A tile that opens the choice of one picture.
sleep-always-one = Immer dasselbe
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Größe
sleep-behind-label = Hinter dem Bild
# Behind a picture stays the page that showed before.
sleep-bg-page = Seite
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Bilder per USB oder WLAN-Transfer in verso/sleep ablegen.
sleep-pictures-count =
    { $ready ->
        [0] Noch keine Bilder, daher erscheint das Buchcover. PNG- oder JPEG-Dateien per USB oder WLAN-Transfer in verso/sleep ablegen.
        [one] { $ready } Bild. Weitere per USB oder WLAN-Transfer in verso/sleep ablegen.
       *[other] { $ready } Bilder. Weitere per USB oder WLAN-Transfer in verso/sleep ablegen.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Noch keine Bilder, daher erscheint das Buchcover. Übersprungen: { $skipped }. PNG- oder JPEG-Dateien per USB oder WLAN-Transfer in verso/sleep ablegen.
        [one] { $ready } Bild. Übersprungen: { $skipped }. Weitere per USB oder WLAN-Transfer in verso/sleep ablegen.
       *[other] { $ready } Bilder. Übersprungen: { $skipped }. Weitere per USB oder WLAN-Transfer in verso/sleep ablegen.
    }
sleep-kw-cover = ruhezustand, standby, bildschirmschoner, hintergrundbild, cover, füllen, zuschneiden, balken, rand, weiß, schwarz
sleep-kw-pictures = ruhezustand, standby, bildschirmschoner, hintergrundbild, foto, bild, zufällig, mischen, reihenfolge, ausgewählt, einzeln, anpassen, transparent
sleep-cover-fill-search = Standby-Cover füllt den Bildschirm
sleep-cover-background-search = Hintergrund des Standby-Covers
sleep-order-search = Reihenfolge der Standby-Bilder
# A row: the one picture that shows.
sleep-picture = Bild
sleep-fit-search = Größe des Standby-Bilds
sleep-background-search = Hintergrund des Standby-Bilds
sleep-kw-show = ruhezustand, standby, bildschirmschoner, sperrbildschirm, hintergrundbild, cover, bilder
sleep-kw-cover-fill = bildschirmschoner, zuschneiden, zoom, skalieren, balken, anpassen
sleep-kw-cover-background = bildschirmschoner, weiß, schwarz, balken, rand
sleep-kw-order = bildschirmschoner, zufällig, mischen, einzeln, fest, eins
sleep-kw-fit = bildschirmschoner, zuschneiden, skalieren, anpassen
sleep-kw-background = bildschirmschoner, transparent, überlagern, weiß, schwarz

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = Noch { $time } in diesem Kapitel
sleep-line-book-time = Noch { $time } im Buch
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Letzte Seite dieses Kapitels
        [one] Noch { $number } Seite in diesem Kapitel
       *[other] Noch { $number } Seiten in diesem Kapitel
    }
sleep-line-book-pages =
    { $count ->
        [0] Letzte Seite des Buchs
        [one] Noch { $number } Seite im Buch
       *[other] Noch { $number } Seiten im Buch
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Letzte Seite
        [one] Noch { $number } Seite
       *[other] Noch { $number } Seiten
    }
# A row and a title: a line of text about the book.
sleep-line = Zeile unter dem Cover
sleep-line-show = Anzeigen
sleep-line-show-search = Zeile unter dem Cover anzeigen
# The value of the row Line under the cover: there is no line.
sleep-line-off = Aus
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = In diesem Kapitel
sleep-line-book = Im Buch
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Fortschrittslinie
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Restzeit
sleep-line-pages-left = Restseiten
sleep-line-title = Titel
sleep-line-percent = Prozent
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Keine
sleep-line-progress-chapter = Kapitel
sleep-line-progress-book = Buch
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = Restzeit
sleep-line-summary-pages = Restseiten
sleep-line-summary-title = Titel
sleep-line-summary-percent = Prozent
sleep-line-summary-progress = Fortschritt
# The line under the cover of a finished book.
sleep-line-finished = Gelesen
sleep-kw-line = ruhezustand, standby, bildschirmschoner, fortschritt, balken, restzeit, minuten, prozent, seiten, kapitel, titel

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = Google Translate ist aktiv. Der gespeicherte DeepL-{ $tier }-Schlüssel bleibt für einen späteren Wechsel erhalten.
translate-note-deepl-with-key = Der gespeicherte DeepL-{ $tier }-API-Schlüssel wird genutzt. Sprachen, die DeepL nicht kann, übernimmt Google Translate.
# A row and a title; its value is Google or DeepL.
translate-title-with = Übersetzen mit
translate-note-key = Google geht sofort. DeepL braucht einen kostenlosen Schlüssel von seiner Website.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Schlüssel eingeben
translate-change-the-key = Schlüssel ändern
translate-remove-the-key = Schlüssel entfernen
translate-send-key = Per WLAN senden
translate-send-key-search = DeepL-Schlüssel per WLAN senden
translate-deepl-key = DeepL-API-Schlüssel
translate-key-saved = DeepL-API-Schlüssel gespeichert
translate-enter-api-key = API-Schlüssel eingeben
# A heading over Google and DeepL.
translate-provider = Anbieter
translate-provider-search = Übersetzungsdienst
translate-remove-key-search = DeepL-Schlüssel entfernen
translate-key-removed = DeepL-API-Schlüssel entfernt
translate-kw-provider = deepl, google, übersetzer, anbieter
translate-kw-key = token, api-key, schlüssel
translate-kw-transfer = einfügen, schlüssel, key
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } ist bereit
# A button: opens the question about the update.
updates-button = Aktualisieren
# The top of Updates: the version that is ready, and the line under it.
updates-ready = { -app-name } { $version } ist bereit
updates-size-and-date = { $size }, vom { $date }.
updates-file-ready = Bereit zur Installation aus einer Datei auf dem { $device }.
updates-file-waiting = Auf dem { $device }, wartet auf weitere Dateien.
updates-you-skipped = Übersprungen.
updates-you-have = Installiert ist { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Installiert ist ein Entwicklungs-Build von { $version }.
# In place of a version that is ready.
updates-up-to-date = Aktuell
# A row: what changed in every version.
updates-all-changes = Alle Änderungen
# A button: this version isn’t offered again.
updates-skip = Überspringen
updates-refused-older = { $name } ist für eine ältere Version.
updates-refused-not-release = { $name } ist keine Release-Zip-Datei ab 0.6.0.
updates-refused-needs-newer = { $name } braucht zuerst eine neuere Version.
updates-refused-not-ours = { $name } ist keine eigene Version dieser App und wurde ignoriert.
updates-refused-damaged = { $name } ist beschädigt.
updates-dev-on = Entwicklermodus ein
updates-dev-off = Entwicklermodus aus
updates-dev-off-restart = Entwicklermodus aus. Den { $device } neu starten, damit Standby wieder geht.
updates-install-search = Update installieren
# A row; its value is the version’s number.
updates-version = Version
# A row and a heading.
updates-check = Nach Updates suchen
# A button.
updates-check-now = Jetzt suchen
updates-checked = Letzte Suche: { $when }
# A row and a title.
updates-whats-new = Neuerungen
updates-auto-off = Aus. Nur „Jetzt suchen“ sucht nach Updates.
updates-auto-dev = Bei Entwicklungs-Builds aus.
# Under updates-auto-check.
updates-auto-when = Beim Start und Aufwachen mit eingeschaltetem WLAN
updates-auto-check = Automatisch suchen
updates-auto-check-search = Automatisch nach Updates suchen
updates-go-back = Zurück zu { $version }
updates-kw-version = info, build, über
updates-kw-check = upgrade, aktualisieren, neue version
updates-kw-whats-new = versionshinweise, änderungen, neu, release notes
updates-kw-go-back = downgrade, rollback, vorige version, zurücksetzen
# Under Wi-Fi, while it changes.
wifi-note-turning-on = Wird eingeschaltet…
wifi-note-turning-off = Wird ausgeschaltet…
wifi-note-checking = WLAN wird geprüft…
wifi-note-on-ssh = Ein. Mit dem WLAN wird auch SSH ausgeschaltet.
wifi-note-unknown = WLAN-Status nicht lesbar. Zum Wiederholen die Einstellungen neu öffnen.
wifi-auto-label = Automatisches WLAN
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Ein
# A tile, and the value of the row Wi-Fi.
wifi-off = Aus
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Automatisch
wifi-off-about = Bleibt aus, bis es eingeschaltet wird.
wifi-on-about = Bleibt eingeschaltet.
wifi-automatic-about = Wird nur bei Bedarf eingeschaltet. Spart Akku.
wifi-note-until-sleep = Ein bis zum Standby des { $device }, dann automatisch.
wifi-transfer = WLAN-Transfer
transfer-ask-code = Code verlangen
transfer-ask-code-note = Aus: Jeder in diesem WLAN kann Bücher senden und die vorhandenen sehen
wifi-kw-wifi = wifi, wi-fi, wlan, drahtlos, netzwerk, internet
wifi-kw-auto = wifi, wlan, drahtlos, netzwerk, automatisches wlan
wifi-kw-transfer = hochladen, upload, senden, computer, browser, übertragen, code verlangen
wifi-kw-code = code, pin, passwort, koppeln, anmeldung
wifi-kw-ssh = terminal, fernzugriff, remote, entwickler, ssh-server
# Under SSH, while it changes.
ssh-note-starting = Startet…
ssh-note-stopping = Wird beendet…
ssh-note-off = Für Technikfans: den { $device } vom Computer aus steuern.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    oder root@{ $ip }. Läuft nach dem Beenden weiter. Ausschalten spart Akku.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    Läuft nach dem Beenden weiter. Ausschalten spart Akku.
ssh-note-waiting-wifi = Ein. Wartet auf die WLAN-Verbindung…
ssh-note-no-wifi-connection = Ein, aber WLAN ist nicht verbunden. Das Netzwerk in den { $device }-Einstellungen prüfen.
ssh-note-no-network = Ein, aber ohne Netzwerk. Zum Verbinden WLAN einschalten.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Automatisch
sync-dir-manual = Manuell
# A choice: another server than the ones named.
sync-preset-another = Anderer
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Aus
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = gerade eben
sync-ago-minutes =
    { $count ->
        [one] vor { $count } Minute
       *[other] vor { $count } Minuten
    }
sync-ago-hours =
    { $count ->
        [one] vor { $count } Stunde
       *[other] vor { $count } Stunden
    }
sync-ago-earlier = früher
sync-note-wrong-login = Benutzername oder Passwort falsch. Der automatische Sync pausiert, bis die Anmeldung geändert ist.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Letzter Sync: { $when }
sync-note-unreachable = Server nicht erreichbar. Letzter Versuch: { $when }.
sync-note-error = { $error }. Letzter Versuch: { $when }.
sync-note-idle = Sendet noch nicht gesendete Positionen und prüft das offene Buch.
# A button.
sync-now = Sync starten
sync-server-label = Server-Sync
sync-off-note = Auf dem Handy, im Web-Reader oder auf einem anderen E-Reader an derselben Stelle weiterlesen, über einen Sync-Server von BookOrbit oder KOReader.
sync-amazon = Sync mit dem Amazon-Reader
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Überall dieselbe Position
sync-amazon-row = Amazon-Reader
sync-amazon-line = Hält beide auf derselben Seite.
sync-koreader-line = Wurde das Buch zuletzt dort gelesen, bietet die App die dortige Seite an.
sync-devices-line = Dort auf derselben Seite weiterlesen. Braucht ein Konto.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Synchronisieren
sync-when = Wann
sync-when-search = Wann synchronisiert wird
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = Öffnen
sync-when-waking = Aufwachen
sync-when-closing = Schließen
sync-kw-when = sync, synchronisieren, automatisch, manuell, öffnen, aufwachen, intervall, wlan, akku
# The tiles of the panel When.
sync-get-label = Neuere Position holen
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = Beim Öffnen
sync-get-wake = Beim Aufwachen
# A heading: when the place is sent to the server.
sync-send-label = Position senden
sync-send-closing = Beim Schließen eines Buchs und im Standby
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = Auch beim Lesen
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Aus
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [one] Jede Minute
       *[other] Alle { $count } Minuten
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Mindestladung, um WLAN für den Sync einzuschalten
sync-what-to-send = Was gesendet wird
sync-what-to-send-search = Was an den Server gesendet wird
sync-kw-what = sync, markierungen, notizen, titel, autor, details, metadaten
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Position
sync-send-value-highlights = Markierungen
sync-send-value-details = Titel
sync-send-highlights-tile = Markierungen und Notizen
sync-send-details-tile = Titel und Autor
sync-send-only-place = Dieser Server nimmt nur die Position an.
sync-send-with-place = Werden mit der Position gesendet.
sync-send-not-encrypted = Dieser Server ist nicht verschlüsselt: Andere im Netzwerk können mitlesen.
sync-same-book = Gleiches Buch erkennen
sync-kw-match = sync, zuordnen, erkennen, dateiname, inhalt, dokument, binär, calibre, buch finden
# How the same book is recognised on two devices.
sync-match-contents = Am Inhalt der Datei
sync-match-filename = Am Dateinamen
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Einmal übernehmen
sync-from-koreader = Aus KOReader
sync-from-koreader-line = Kopiert die letzte Seite jedes Buchs und Markierungen
sync-from-amazon = Aus dem Amazon-Reader
sync-from-amazon-line = Kopiert die letzte Seite jedes Buchs
sync-kw-amazon = sync, position, fortschritt, kindle, amazon, abgleich
sync-kw-sync = sync, synchronisieren, position, bookorbit, koreader, crosspoint, readest, server, fortschritt
sync-kw-send = sync, position, automatisch, manuell, senden
sync-kw-actions = prüfen, senden
sync-koreader-note = Der öffentliche KOReader-Server. Das Konto zuerst in KOReader anlegen.
sync-bookorbit-note = Die Anmeldedaten aus Settings, KOReader in BookOrbit verwenden.
sync-crosspoint-library-note = Zuerst in der App CrossPoint Sync oder auf ihrer Website ein Konto anlegen. Bücher ohne Titel oder Dateinamen verbirgt die App standardmäßig.
# Rows and fields for the login to the server.
sync-username = Benutzername
sync-password = Passwort
sync-test-the-connection = Verbindung testen
# The value of Test the connection.
sync-test-running = Test läuft…
sync-test-works = In Ordnung
sync-enter-password = Passwort eingeben
sync-server-search = Sync-Server
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Sync-Server
# In place of an address or a login that isn’t typed yet.
sync-not-set = Fehlt
sync-address = Adresse
sync-address-search = Adresse des Sync-Servers
sync-login = Benutzername und Passwort
sync-name-and-password = Name und Passwort
sync-password-missing = Das Passwort fehlt
sync-test-unreachable = Server nicht erreichbar.
sync-test-error = { $error }.
sync-test-bookorbit-login = Benutzername oder Passwort falsch. Die Anmeldedaten aus Settings → KOReader in BookOrbit verwenden, nicht die für BookOrbit selbst.
sync-server-kw-preset = bookorbit, koreader, crosspoint, readest, kosync
sync-server-kw-address = server, url, adresse
sync-server-kw-login = anmeldung, login, konto, benutzername, anmelden, abmelden
sync-server-kw-test = prüfen, testen, anmeldung, login
sync-readest-note = Nur die Position in EPUB-Büchern. Readest übernimmt sie beim nächsten Öffnen eines Buchs.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Bei Readest anmelden
sync-readest-sign-in-again = Neu anmelden
sync-readest-account = Angemeldet als { $username }
sync-readest-getting-code = Code wird geholt…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Den QR-Code scannen oder { $link } öffnen und diesen Code eingeben:
sync-readest-waiting = Wartet auf Freigabe…
sync-readest-sign-out = Abmelden
sync-readest-signing-out = Wird abgemeldet…
sync-readest-sign-out-anyway = Trotzdem abmelden
sync-readest-signed-out = Readest hat diesen { $device } abgemeldet
sync-readest-note-signed-out = Readest hat diesen { $device } abgemeldet. Der automatische Sync pausiert bis zur neuen Anmeldung.
sync-readest-err-expired = Der Anmeldecode ist abgelaufen
sync-readest-err-refused = Readest hat die Anmeldung verweigert
sync-readest-err-network = Readest nicht erreichbar: { $error }
sync-readest-err-status = Antwort von Readest: { $code }
sync-readest-err-unreadable = Die Antwort von Readest ist nicht lesbar
sync-readest-err-storage = Readest-Anmeldung nicht gespeichert
sync-readest-err-key-id = Gespeicherte Readest-Schlüssel-ID ungültig
sync-send-details = Buchdetails senden
sync-server-kw-details = sync, metadaten, titel, autor, dateiname
sync-send-highlights = Markierungen senden
sync-send-highlights-readest-note = Notizen, Farben und Änderungen werden nicht übertragen.
sync-send-highlights-unsupported = Der Server nimmt keine Markierungen an.
sync-server-kw-highlights = sync, markierungen, notizen, clippings, highlights
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Nie
sync-opt-always = Immer
sync-opt-check-open = Beim Öffnen eines Buchs prüfen
sync-opt-check-wake = Beim Aufwachen des { $device } prüfen
sync-opt-send-reading = Beim Lesen senden
sync-opt-turn-wifi = WLAN für den Sync einschalten
sync-opt-wifi-manual-note-place = Gilt nur bei automatischem WLAN (Einstellungen → Allgemein → WLAN).
sync-opt-kw-check-open = sync, prüfen, öffnen, buch
sync-opt-kw-check-wake = sync, prüfen, aufwachen, standby, ruhezustand
sync-opt-kw-send-every = sync, senden, intervall, lesen, minuten
sync-opt-kw-wifi = sync, wlan, wifi, akku
sync-opt-match-note = Auf allen Geräten dasselbe wählen.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Die Einstellungen der Wörterbuchordner sind nicht lesbar, daher wird nur der eigene Ordner der App durchsucht. { $error }
dicts-warn-folder-absent = { $folder } ist nicht verfügbar.
dicts-warn-folder-limit = { $folder } enthält zu viele Dateien; einige Wörterbücher können fehlen.
dicts-warn-sets-not-added = Neue Wörterbücher ließen sich nicht in Sets aufnehmen. { $error }
dicts-warn-prefs-unreadable = Die Wörterbuch-Einstellungen sind nicht lesbar, daher sind alle Wörterbücher eingeschaltet, in der Reihenfolge, in der sie gefunden wurden. Das Ändern eines Wörterbuchs ersetzt die gespeicherten Einstellungen. { $error }
dicts-err-forget-found = Vergessen geht nur bei fehlenden Wörterbüchern. Zuerst unter „Ordner“ auf „Erneut suchen“ tippen.
dicts-err-delete-failed = Wörterbuch nicht gelöscht. { $error }
dicts-err-delete-missing = Dieses Wörterbuch ist nicht mehr installiert.
dicts-err-delete-not-native = Hier lassen sich nur Wörterbücher im eigenen Ordner der App löschen.
dicts-err-delete-read-detail = Die installierten Wörterbücher sind nicht lesbar.
dicts-err-delete-stopped = Der Wörterbuchdienst wurde beendet. Erneut versuchen.
dicts-err-prefs-reread = Die Wörterbuch-Einstellungen sind wieder lesbar, daher wurde nichts geändert. Die Änderung wiederholen.
dicts-err-prefs-too-big = Die Wörterbuch-Einstellungen überschreiten das Limit von 1 MiB. Zuerst ungenutzte Sets entfernen oder fehlende Wörterbücher vergessen.
dicts-assigned-to = Zugewiesen an: { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Integriert
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Ein
dicts-dictionary-off = Aus
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Textgröße
# A button.
dicts-delete = Löschen
dicts-delete-dictionary-message = „{ $name }“ löschen? Die Dateien werden aus dem Wörterbuchordner der App entfernt, und es verschwindet aus allen Sets. Das lässt sich nicht rückgängig machen.
dicts-delete-dictionary-title = Wörterbuch löschen
dicts-delete-set-message = „{ $name }“ löschen? Reihenfolge, Ein/Aus-Auswahl und Sprachen des Sets werden entfernt. Bücher, die es nutzten, wechseln zum Set ihrer Sprache oder zu „Standard“.
dicts-delete-set-title = Set löschen
dicts-deleting = Wird gelöscht…
dicts-details = Details
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Speicherort
dicts-details-file-in-folder = Die Datei { $file } im Ordner { $folder }.
# A label; the reason is under it.
dicts-details-not-read = Nicht lesbar
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = Wörter dieser Sprache erhalten keine Grundformen, bis die Datei lesbar ist. „Erneut suchen“ unter „Ordner“ versucht es noch einmal.
dicts-details-from-get-more = Aus „Weitere laden“
# The page of a language’s word forms.
dicts-details-forms-from = Herkunft
dicts-details-hunspell = Das Hunspell-Wörterbuch { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Dateien im Ordner hunspell
# A label over files that aren’t used.
dicts-details-unused = Nicht verwendet
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Diese Sprache hat eigene Wortformen.
dicts-details-unused-first = { $files }. Nur die alphabetisch erste wird verwendet.
dicts-edit-language-codes = Sprachcodes bearbeiten
dicts-editor-languages-placeholder = Sprachcodes
dicts-enter-set-name = Set-Namen eingeben
# A row and a title.
dicts-folders = Ordner
dicts-hint-new = In neuen Sets sind alle Wörterbücher aus. In der gewünschten Suchreihenfolge einschalten.
dicts-invalid-language-tag = Ungültiger Sprachcode
# A label; the languages are beside it.
dicts-languages = Sprachen
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Nicht vorbereitet
dicts-not-read = Lesefehler
# A dictionary whose files aren’t there any more.
dicts-missing = Fehlt
dicts-missing-details = Dieses Wörterbuch ist nicht mehr gespeichert. Reihenfolge und Ein/Aus-Auswahl bleiben in allen Sets, bis es vergessen wird.
# A button: a new set of dictionaries.
dicts-new-set = Neues Set
dicts-not-installed = Nicht installiert
dicts-note-checking = Wörterbücher werden geprüft…
dicts-note-empty-set = Keine Wörterbücher gefunden. Einen Ordner hinzufügen oder StarDict-Dateien in den Wörterbuchordner der App kopieren.
dicts-wordforms-note = „ging“ gedrückt halten, und das Wörterbuch findet „gehen“.
dicts-problems-title = Wörterbuch-Probleme
dicts-retry-reading = Erneut lesen
dicts-save-prefs-error = Wörterbuch-Einstellungen nicht gespeichert: { $error }
# The name of the set for every language without its own.
dicts-set-default = Standard
dicts-set-no-languages = Keine Sprachen zugewiesen
dicts-title = Wörterbücher
# A row and a title: dictionaries to download.
dicts-title-get-more = Weitere laden
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Sets für Sprachen
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Tippen zeigt, was nicht lesbar war
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Nachschlagen
# A field: what the set is called.
dicts-set-name = Name
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } Wort.
       *[other] { $shown } Wörter.
    }
dicts-from-get-more = Aus „Weitere laden“.
dicts-in-folder = In { $folder }.
dicts-delete-pack-message = „{ $name }“ löschen? Unter „Weitere laden“ lässt es sich erneut laden.
dicts-missing-note = Fehlt. Die Dateien sind nicht mehr da.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Nach oben
dicts-move-down = Nach unten
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Vergessen
dicts-cannot-move = Verschieben fehlgeschlagen. Unter „Ordner“ auf „Erneut suchen“ tippen und wiederholen.
# The size of the text in a lookup.
dicts-lookup-same-size = Wie im Buch
dicts-lookup-same-search = Text beim Nachschlagen wie im Buch
dicts-lookup-size-search = Textgröße beim Nachschlagen
dicts-sets-default-sub = Für alle anderen Sprachen
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } aktiv
       *[other] { $count } aktiv
    }
dicts-sets-note = Ein Set hat eigene Wörterbücher in eigener Reihenfolge.
dicts-new-set-search = Neues Wörterbuch-Set
dicts-languages-note = Bücher in diesen Sprachen nutzen dieses Set. Jede Sprache hat ein Set: Wird sie hier eingeschaltet, gehört sie nicht mehr zum anderen.
dicts-kw-get-more = wörterbücher laden, herunterladen, download, installieren, wiktionary, thesaurus, synonyme
dicts-kw-lookup-size = nachschlagen, karte, schriftgröße, textgröße, automatisch, pop-up
dicts-kw-sets = wörterbuch-sets, sprachen, reihenfolge, zuweisen
dicts-kw-wordforms = hunspell, grundformen, wortstamm, beugung, flexion, russisch
dicts-kw-folders = stardict, neu suchen, scannen, koreader, dateien, ordner
dicts-title-new-set = Neues Set
dicts-title-set = Wörterbuch-Set
dicts-title-set-languages = Sprachen des Sets
dicts-unavailable = Dieses Wörterbuch ist nicht mehr verfügbar
dicts-unreadable-tap = Nicht lesbar · Tippen für Details
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Wortformen
dicts-wordforms-builtin-detail = In die App integriert.
dicts-wordforms-details-title = Wortformen: { $language }
dicts-wordforms-unsupported-note = Das Hunspell-Wörterbuch { $dictionary } nutzt die Kodierung { $encoding }, die die App nicht lesen kann. Wörter dieser Sprache erhalten daher keine Grundformen. Eine UTF-8-Kopie installieren und dann unter „Ordner“ auf „Erneut suchen“ tippen.
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } mit Problem
       *[other] { $count } mit Problemen
    }
# The value of the row Word forms.
dicts-wordforms-none = Keine installiert
dicts-wordforms-not-installed-note = Nicht installiert. Sobald eine Version die Wortformen dieser Sprache anbietet, stehen sie unter Einstellungen → Allgemein → Updates → Downloads.
dicts-wordforms-offer-sub = Nicht installiert · Download: { $size }
dicts-wordforms-russian-available = Russisch verfügbar
dicts-wordforms-unsupported-sub = Kodierung { $encoding } nicht unterstützt · UTF-8-Kopie verwenden
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Markieren
lookup-action-note = Notiz
lookup-action-search = Suchen
lookup-action-select-more = Mehr auswählen
# A button on the bar over a book: opens the search.
lookup-bar-search = Suche
lookup-base-forms-of =
    { $count ->
        [one] Grundform von „{ $query }“
       *[other] Grundformen von „{ $query }“
    }
lookup-char-count =
    { $count ->
        [one] { $count } Zeichen
       *[other] { $count } Zeichen
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Gewählt
lookup-choice-this-book = Dieses Buch
lookup-choose-language = Sprache wählen
# While an online lookup waits.
lookup-connecting-wifi = WLAN wird verbunden…
# A button: gets a dictionary.
lookup-download = Laden
lookup-download-size = Laden ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } Eintrag
       *[other] { $count } Einträge
    }
lookup-forms-hint = Russische Wortformen finden Grundformen wie читать für читала.
lookup-incomplete = Suche unvollständig: Einige Wörterbücher waren nicht lesbar. Details unter „Wörterbücher“.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count =
    { $count ->
        [one] { $count } Treffer
       *[other] { $count } Treffer
    }
lookup-layout-error = Dieser Text lässt sich nicht darstellen: { $error }
lookup-looking-up = Suche läuft…
lookup-entry-no-text = Dieser Eintrag enthält keinen darstellbaren Text.
lookup-entries-omitted = [Weitere Einträge ausgelassen]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (Grundform)
lookup-match-parts = { $headwords } (Teile)
lookup-miss =
    { $count ->
        [one] Nicht im Wörterbuch.
       *[other] In keinem der { $count } Wörterbücher.
    }
lookup-miss-hint = Auf den Stift tippen, um das Wort zu ändern, oder in Wikipedia suchen.
lookup-miss-long-hint = Ein anderes Wörterbuch-Set versuchen.
lookup-msg-disabled = Alle Wörterbücher sind aus. Unter „Wörterbücher“ eines einschalten.
lookup-msg-none-found = Keine Wörterbücher gefunden. Eines laden unter Einstellungen → Lesen → Wörterbücher → Weitere laden. Oder ein StarDict-Wörterbuch in den Wörterbuchordner der App kopieren und dort unter „Ordner“ auf „Erneut suchen“ tippen.
lookup-nothing-here = Nichts vorhanden
lookup-parts-of = Teile von „{ $query }“
lookup-picker-choose-set = Set für dieses Buch wählen
lookup-picker-no-languages = Keine Sprachen zugewiesen
lookup-provider-deepl-api-key = Mit API-Schlüssel
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = Google antwortet. DeepL übersetzt nicht aus: { $language }
lookup-provider-deepl-no-into = Google antwortet. DeepL übersetzt nicht in: { $language }
lookup-provider-google = Google Translate
lookup-provider-google-sub = Ohne Einrichtung
lookup-read-error = Dieser Eintrag ist nicht lesbar. Details unter „Wörterbücher“, oder ein anderes Ergebnis wählen.
lookup-save-prefs-error = Wörterbuch-Einstellungen nicht gespeichert
# A button and a key: looks up the word typed.
lookup-submit = Suchen
# Tabs of a lookup: one word.
lookup-tab-dictionary = Wörterbuch
lookup-tab-translate = Übersetzen
lookup-tab-wikipedia = Wikipedia
lookup-translate-already-in = Bereits in dieser Sprache: { $language }
lookup-translate-already-in-body = Der Text ist schon in der Zielsprache. Eine andere Zielsprache wählen.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Auto
lookup-translate-auto-detected = Auto ({ $language })
lookup-translate-detect-auto = Automatisch erkennen
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · DeepL übersetzt nicht aus: { $language }
lookup-translate-fallback-into = { $service } · DeepL übersetzt nicht in: { $language }
lookup-translate-fallback-no-key = { $service } · Kein DeepL-Schlüssel
lookup-translate-into-which = In welche Sprache übersetzen?
# In place of the translation.
lookup-translate-waiting = Wird übersetzt…
lookup-wifi-off = WLAN ist aus.
lookup-wifi-off-hint = Wikipedia und Übersetzen brauchen es. Wörterbücher gehen auch ohne.
lookup-wifi-on = WLAN einschalten
lookup-wiki-empty-article = Dieser Artikel hat keinen anzeigbaren Text.
lookup-wiki-nothing-hint = Auf den Stift tippen, um die Wörter zu ändern, oder eine andere Sprache wählen.
lookup-wiki-opening = „{ $title }“ wird geöffnet…
# A heading over more articles.
lookup-wiki-other-matches = Weitere Treffer
lookup-wiki-redirected = Weitergeleitet von „{ $from }“
lookup-wiki-result-count =
    { $count ->
        [one] { $count } Ergebnis
       *[other] { $count } Ergebnisse
    }
lookup-wiki-searching = Wikipedia wird durchsucht ({ $language })…
online-err-busy = Zu viele Anfragen aus diesem Netzwerk. Eine Minute warten und erneut versuchen.
online-err-choose-another-language = Eine andere Sprache wählen.
online-err-connecting = Gleich noch einmal versuchen.
online-err-no-article = Er wurde vielleicht verschoben oder gelöscht.
online-err-no-connection = Ist ein gespeichertes Netzwerk in Reichweite? Dann erneut versuchen.
online-err-query-too-long = Nur wenige Wörter auf einmal suchen.
online-err-quota = Das monatliche Zeichenlimit ist erreicht. In den Einstellungen zu Google wechseln oder später erneut versuchen.
online-err-refused = Die Antwort war „{ $code }“. Später erneut versuchen.
online-err-status = Die Antwort war Fehler { $code }. Später erneut versuchen.
online-err-text-too-long = Höchstens 4.000 Zeichen auf einmal auswählen.
online-err-timeout = Vielleicht ist die Verbindung langsam.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = { $service } ist überlastet
online-err-title-connecting = WLAN wird noch verbunden
online-err-title-language = { $service } kennt diese Sprache nicht
online-err-title-no-article = Kein Artikel gefunden
online-err-title-no-connection = Keine WLAN-Verbindung
online-err-title-problem = Problem bei { $service }
online-err-title-query-too-long = Zu lang zum Nachschlagen
online-err-title-quota = Limit bei { $service } erreicht
online-err-title-same-language = Beide Sprachen sind gleich
online-err-title-text-too-long = Zu lang zum Übersetzen
online-err-title-timeout = { $service } antwortet nicht rechtzeitig
online-err-title-tls = Keine sichere Verbindung möglich
online-err-title-unauthorized = { $service } lehnt den API-Schlüssel ab
online-err-title-unreachable = { $service } nicht erreichbar
online-err-title-wifi-off = WLAN ist aus
online-err-tls = Prüfen, ob Datum und Uhrzeit des { $device } stimmen, und erneut versuchen.
online-err-too-large = Die Antwort ist zu groß zum Anzeigen.
online-err-unauthorized-place = Den DeepL-API-Schlüssel prüfen (Einstellungen → Lesen → Wörterbücher → Übersetzen mit) oder im WLAN-Transfer einfügen.
online-err-unreachable = Dieses Netzwerk hat vielleicht kein Internet.
online-err-unreadable = Die Antwort ist nicht lesbar.
online-err-wifi-off-turn-on = Im Schnellzugriff oder in den { $device }-Einstellungen einschalten und erneut versuchen.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Blättern
setup-page-books = Bücher
setup-page-readers = Aus anderen Readern
setup-page-ready = Bereit
setup-page-count = { $current } von { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Zurück
setup-next = Weiter
setup-skip-setup = Einrichtung überspringen
# Where "Skip setup" doesn’t fit.
setup-skip = Überspringen
setup-start = Starten
setup-welcome-title = Willkommen bei { -app-name }
setup-welcome-subtitle = Ein paar Fragen vor dem Start. Alles lässt sich später in den Einstellungen ändern.
setup-hand-question = Welche Hand hält den { $device }?
setup-hand-note = Menüs und Schaltflächen öffnen sich dort, unter dem Daumen.
# The answers to the question which hand holds the device.
setup-hand-left = Linke Hand
setup-hand-right = Rechte Hand
setup-turning-intro = Seitwärts wischen blättert immer um. Tippen geht auch:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Rand antippen
setup-tap-half = Hälfte antippen
setup-only-swipes = Nur Wischen
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Ausprobieren
setup-try-next = Nächste Seite
setup-try-here = Hier wurde getippt
setup-try-off = Tippen bewirkt nichts
setup-corner = Lesezeichen durch Tippen auf obere Ecke
setup-books-intro = Angezeigt werden Bücher aus diesen Ordnern und ihren Unterordnern.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = Noch keine Bücher auf dem { $device }?
# The same place when there are some.
setup-more-books = Mehr Bücher
setup-transfer-line = Vom Handy oder Computer
setup-catalogs-line = Kostenlose Bücher und der eigene Server
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Positionen in { $count } Buch
       *[other] Positionen in { $count } Büchern
    }
# $found is that list.
setup-koreader-found = { $found }. Die Dateien von KOReader bleiben unverändert.
# A heading.
setup-amazon = Amazon-Reader
setup-same-place = In beiden dieselbe Position
setup-same-place-line = Für Bücher, die beide öffnen können
setup-store-books = Bücher aus dem Kindle-Shop zeigen
setup-store-books-line = Sie öffnen sich im Amazon-Reader
setup-amazon-bring = Positionen übernehmen
setup-amazon-places =
    { $count ->
        [one] { $count } dort gelesenes Buch
       *[other] { $count } dort gelesene Bücher
    }
setup-updates-line = Nur bei eingeschaltetem WLAN
setup-ready-again = Diese Seite steht auch unter Einstellungen, Allgemein, Hilfe.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Nach oben wischen
gesture-menu-line = Buchmenü: Text, Inhalt, Notizen, Suche, Bibliothek
gesture-drawer = Von oben nach unten wischen
gesture-drawer-line = Licht, WLAN, Dunkelmodus, Einstellungen
# The same on a device without a light.
gesture-drawer-no-light = WLAN, Dunkelmodus, Einstellungen
gesture-word = Wort gedrückt halten
gesture-word-line = Zeigt die Bedeutung. Weiterziehen wählt Text zum Markieren
gesture-mark = Wort doppelt antippen
gesture-mark-line = Eine Lesemarke, um die Zeile wiederzufinden
gesture-light = Am Rand halten und schieben
gesture-light-line = Mehr oder weniger Licht
transfer-stop-title = WLAN-Transfer beenden?
transfer-stop-message = Eine Datei wird noch empfangen. Beenden bricht den Empfang ab.
transfer-keep-waiting = Weiter warten
# A button.
transfer-stop-button = Beenden
transfer-again-title = WLAN-Transfer neu starten?
transfer-again-message = Eine Datei wird noch empfangen. Ein Neustart bricht den Empfang ab.
transfer-starting-again = Startet neu…
transfer-restart-question = App neu starten?
transfer-restart-button = Neustart
transfer-exit-button = Beenden
transfer-restart-own-files = Eigene Dateien der App wurden geändert. Die App liest sie beim Start und kann die Änderungen bis dahin überschreiben.
transfer-exit-message = Daten der App wurden über WLAN geändert. Zum Anwenden die App beenden und neu öffnen; bis dahin kann sie die Änderungen überschreiben. Beim Beenden wird nichts gespeichert.
# A short message.
transfer-later-toast = Änderungen können bis zum Neustart der App verloren gehen.
transfer-restarting = Neustart…
# While it works.
transfer-stopping = Wird beendet…
transfer-start-again = Neu starten
transfer-saved-networks = Genutzt werden die in den { $device }-Einstellungen gespeicherten Netzwerke.
transfer-starting-title = WLAN wird eingeschaltet…
transfer-waiting-title = Wartet auf WLAN-Verbindung…
transfer-no-network-title = WLAN ist nicht verbunden
transfer-no-network-note = Das Netzwerk in den { $device }-Einstellungen prüfen und erneut versuchen.
transfer-stopped-title = WLAN-Transfer beendet
transfer-stopped-idle-note = Er endet nach 10 Minuten ohne Aktivität, um Akku zu sparen.
transfer-stopped-slept-note = Er endet, wenn der { $device } in den Standby geht.
transfer-failed-wifi-title = WLAN ließ sich nicht einschalten
transfer-failed-wifi-note = Erneut versuchen oder WLAN in den { $device }-Einstellungen einschalten.
transfer-failed-port-title = Port 80 ist belegt
transfer-failed-port-note = Ein anderes Programm auf dem { $device } nutzt ihn.
transfer-failed-server-title = WLAN-Transfer startet nicht
transfer-failed-server-note = Erneut versuchen. Details stehen in verso.log.
transfer-open-prompt = Am Handy oder Computer öffnen
# Under the address: another one that also works.
transfer-or-ip = oder { $ip }
# Over the number to type in the browser.
transfer-code-label = Code
transfer-picture-note = Das Bild enthält den Code. Beide Geräte müssen im selben WLAN sein.
transfer-locked-back = Zu viele falsche Codes. Auf „Zurück“ tippen und den WLAN-Transfer für einen neuen Code erneut öffnen.
transfer-no-code-open = Jeder in diesem WLAN kann ihn öffnen.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = Empfang, { $percent } %
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = In { $folder }
# In place of the code.
transfer-locked-label = Anmeldung gesperrt
transfer-no-code-label = Kein Code nötig
# A heading over the books and files that came.
transfer-received-label = Empfangen
transfer-received-empty = Gesendete Bücher und Wörterbücher erscheinen hier.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = Gelöscht: { $name }
transfer-activity-dictionary = Wörterbuch: { $name }
transfer-setting-catalogs-saved = Kataloge von der Webseite gespeichert
transfer-setting-sync-saved = Sync-Anmeldung gespeichert
transfer-setting-translate = Übersetzen: { $provider }
# A button.
calibre-disconnect = Trennen
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Getrennt
calibre-slept-note = Die Verbindung endet, wenn der { $device } in den Standby geht.
calibre-searching-title = Calibre wird gesucht…
calibre-start-note = In calibre auf „Verbinden/Teilen“ klicken, dann auf „Drahtlose Verbindung starten“.
calibre-connecting-title = Verbindet sich mit { $host }…
calibre-connected-title = Verbunden mit „{ $library }“
calibre-connected-note = Auf { $host }. Aus calibre gesendete Bücher erscheinen in der Bibliothek.
calibre-not-found-title = Calibre nicht gefunden
calibre-not-found-here = In calibre auf „Verbinden/Teilen“ klicken, dann auf „Drahtlose Verbindung starten“. Der Computer muss im selben WLAN sein. Wird es weiter nicht gefunden, unten bei „Adresse“ die von calibre angezeigte Adresse eingeben.
calibre-failed-address-here = Unten „Adresse“ prüfen. Beispiel: 192.168.1.20:9090.
calibre-failed-connect-typed-here = Unten „Adresse“ prüfen und ob die drahtlose Verbindung in calibre gestartet ist.
calibre-wrong-password-here = Calibre verlangt ein Passwort. Unten „Passwort“ prüfen.
calibre-failed-address-title = Ungültige Calibre-Adresse
calibre-failed-connect-title = Keine Verbindung zu { $host }
calibre-failed-connect-note = Prüfen, ob die drahtlose Verbindung in calibre noch läuft, und erneut versuchen.
calibre-failed-library-title = Kein Empfang möglich
calibre-failed-lost-title = Verbindung verloren
calibre-failed-lost-note = Calibre oder das WLAN antwortet nicht mehr.
calibre-ended-title = Verbindung beendet
calibre-ended-note = Calibre hat die Verbindung beendet.
calibre-wrong-password-title = Falsches Passwort
calibre-busy-title = Calibre ist belegt
calibre-busy-note = Calibre ist mit { $device } verbunden. Dort trennen und erneut versuchen.
# The same where the device’s name isn’t known.
calibre-busy-note-other = Calibre ist mit einem anderen Gerät verbunden. Dort trennen und erneut versuchen.
# A heading over the books that came.
calibre-received-label = Empfangen
calibre-received-empty = Aus calibre gesendete Bücher erscheinen hier.
calibre-receiving = Empfang: „{ $title }“
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } von { $total }
calibre-received =
    { $count ->
        [one] { $count } Buch empfangen
       *[other] { $count } Bücher empfangen
    }
calibre-deleted =
    { $count ->
        [one] { $count } Buch gelöscht
       *[other] { $count } Bücher gelöscht
    }
# After a book’s name.
calibre-not-received = nicht empfangen
# A button.
calibre-connect = Mit calibre verbinden
calibre-connect-first = Zuerst in calibre: „Verbinden/Teilen“, dann „Drahtlose Verbindung starten“.
calibre-kw-connect = calibre, drahtlos, wireless, an gerät senden, verbinden
calibre-address = Calibre-Adresse
# calibre’s address, on calibre’s own page.
calibre-row-address = Adresse
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Automatisch
calibre-kw-address = ip, host, port, server, adresse
calibre-address-invalid = Eine Adresse wie 192.168.1.20:9090 eingeben.
calibre-address-is-catalog = Katalogadressen gehören unter Bibliothek → Kataloge.
calibre-password = Passwort
# The value of the row Password: calibre asks for none.
calibre-password-none = Keins
calibre-kw-password = passwort, kennwort
calibre-folder-default = Im ersten Bibliotheksordner
calibre-folder-default-sub = In { $folder }
calibre-err-no-library-folder = Zuerst einen Bibliotheksordner hinzufügen.
calibre-err-records-read = Liste der von calibre gesendeten Bücher nicht lesbar.
calibre-err-records-save = Liste der von calibre gesendeten Bücher nicht gespeichert: { $error }
calibre-err-file-name = Kein Dateiname möglich: { $error }
calibre-err-make-folder = Der Ordner { $folder } ließ sich nicht erstellen.
calibre-err-folder = Senden nach { $folder } nicht möglich: { $error }.
calibre-err-restart-first = Zuerst die App auf dem { $device } neu starten.
calibre-err-name-taken = Ein anderes Buch aus calibre ist unter diesem Namen schon auf dem { $device }.
calibre-err-format = Diese Art Buch ist nicht lesbar.
calibre-err-write = Buch nicht geschrieben: { $error }
calibre-err-save-book = Buch nicht gespeichert: { $error }
calibre-err-delete = { $name } nicht gelöscht: { $error }
# Buttons, here and in downloads-remove.
downloads-install = Installieren
downloads-remove = Entfernen
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } installiert
       *[other] { $count } installiert
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Installiert, { $size }
downloads-line-from-file = Aus einer Datei auf dem { $device }, { $size }
downloads-line-update-first = { $size }, zuerst die App aktualisieren
downloads-restarts-note = Installieren und Entfernen startet die App neu. Bücher und Positionen bleiben, wie sie sind.
downloads-checking = Downloads werden gesucht…
downloads-empty-title = Noch keine Downloads
downloads-empty-note = Optionale Schriften und Wortformen erscheinen hier, sobald eine Version sie anbietet.
downloads-update-first = Zuerst die App aktualisieren
downloads-update-first-note-place = Downloads gehören zur neuesten Version, { $version }. Aktualisieren unter Einstellungen → Allgemein → Updates.
module-remove-title = { $name } entfernen?
module-remove-message = Zum Entfernen startet die App neu und öffnet die Startseite. Die Dateien ({ $size }) werden beim nächsten Update oder Download gelöscht.
# A button: closes the question.
module-not-now = Nicht jetzt
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }Download: { $download }, installiert: { $unpacked }. Zum Installieren startet die App neu und öffnet die Startseite.
module-install-from-file-message = { $about }Installiert aus der Datei ({ $size }) auf dem { $device }, ohne Download. Installiert: { $unpacked }. Zum Installieren startet die App neu und öffnet die Startseite.
module-fonts-reopen-note = Bücher werden neu umbrochen. Das erste Öffnen kann länger dauern.
module-blocked-remove = Zum Entfernen von Downloads die App normal starten.
module-blocked-install = Zum Installieren von Downloads die App normal starten.
# Headings over dictionaries to download.
get-dicts-heading-books = In den Sprachen der Bücher
get-dicts-heading-others = Andere Sprachen
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Installiert
get-dicts-state-update = Update
get-dicts-state-waiting = Wartet
get-dicts-state-preparing = Vorbereitung
get-dicts-state-unpacking = Entpacken
get-dicts-state-installing = Installation
get-dicts-state-removing = Entfernen
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Thesaurus: { $language }
get-dicts-licence = Lizenz: { $licence }.
get-dicts-source = Quelle: { $url }
get-dicts-search-placeholder = Sprache oder Wörterbuch
get-dicts-row-percent = { $percent } %
get-dicts-row-needs-newer = Braucht eine neuere Version der App
# The download failed.
get-dicts-failed = Fehler
get-dicts-note-fetching = Wörterbuchliste wird geholt…
get-dicts-note-stale = Liste vom { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = Entfernt: { $name }
get-dicts-toast-ready = { $name } ist bereit
get-dicts-empty-search = Kein passendes Wörterbuch
get-dicts-empty = Keine Wörterbücher vorhanden
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, { $unpacked } auf dem { $device }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = { $unpacked } auf dem { $device }.
pack-panel-first = Es steht in der Wörterbuchliste an erster Stelle.
pack-panel-last = Es steht in der Wörterbuchliste an letzter Stelle.
pack-panel-place = Es steht in der Wörterbuchliste an Stelle { $place } von { $count }.
pack-panel-off = Es ist in der Wörterbuchliste ausgeschaltet.
pack-panel-charge = Der Download ist groß. Zuerst das Ladegerät anschließen.
# A button: downloads the dictionary. One short word.
pack-panel-get = Laden
pack-sheet-needs-newer-verso = Es braucht eine neuere Version der App.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Aktualisieren
get-dicts-action-stop = Stoppen

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = Mo
weekday-short-2 = Di
weekday-short-3 = Mi
weekday-short-4 = Do
weekday-short-5 = Fr
weekday-short-6 = Sa
weekday-short-7 = So
weekday-long-1 = Montag
weekday-long-2 = Dienstag
weekday-long-3 = Mittwoch
weekday-long-4 = Donnerstag
weekday-long-5 = Freitag
weekday-long-6 = Samstag
weekday-long-7 = Sonntag
stats-books-count =
    { $count ->
        [one] { $count } Buch
       *[other] { $count } Bücher
    }
stats-books-empty-finished = Noch keine Bücher gelesen.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes }m
stats-compact-pages = { $pages }S
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Tagesziel
stats-days =
    { $count ->
        [one] { $count } Tag
       *[other] { $count } Tage
    }
stats-empty-note = Ein Buch öffnen und ein paar Seiten lesen. Lesezeit, Tage in Folge und Verlauf erscheinen dann hier.
stats-empty-title = Noch keine Lesestatistik
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = Alle
# A choice: only finished books are listed.
stats-filter-finished = Gelesen
# The title of the page that lists only finished books.
stats-books-finished-title = Gelesen
stats-finished-on = Gelesen: { $date }
# What the goal counts: pages, or time.
stats-goal-kind-pages = Seiten
stats-goal-kind-time = Zeit
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Ziel erreicht
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } Seite
       *[other] { $formatted } Seiten
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = Weniger
stats-legend-more = Mehr
stats-no-time-logged = Keine Zeit erfasst
stats-pages =
    { $count ->
        [one] { $formatted } Seite
       *[other] { $formatted } Seiten
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Entfernt
# A button: deletes the statistics.
stats-reset = Löschen
stats-reset-book-title = Lesestatistik löschen?
stats-reset-book-message = Lesezeit, Seiten und Sitzungen von { $title } werden gelöscht. Das Datum bei „Gelesen“ bleibt. Das lässt sich nicht rückgängig machen.
stats-reset-done = Lesestatistik gelöscht
stats-reset-error = Lesestatistik nicht gelöscht
stats-save-goal-error = Ziel nicht gespeichert
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours }h
stats-short-hours-min = { $hours }h { $minutes }m
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = Gesamt
stats-span-month = Monat
stats-span-week = Woche
stats-span-year = Jahr
stats-status-finished = Gelesen
# A tab: the list of books.
stats-tab-books = Bücher
# Between the thousands of a large number: 1,204.
stats-thousands-sep = .
stats-title = Lesestatistik
# Less than a minute, in the shortest form.
stats-under-min-short = <1m
# In place of a book’s title.
stats-untitled = Ohne Titel
# Nothing was read.
stats-zero-mins = 0 min
# The titles of a week and a year; a month’s is its name.
stats-week-this = Diese Woche
stats-week-last = Letzte Woche
stats-weeks-ago =
    { $count ->
        [one] Vor { $count } Woche
       *[other] Vor { $count } Wochen
    }
stats-year-this = Dieses Jahr
stats-year-last = Letztes Jahr
stats-years-ago =
    { $count ->
        [one] Vor { $count } Jahr
       *[other] Vor { $count } Jahren
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 }. – { $d2 }. { $month }
stats-week-dates-months = { $d1 }. { $m1 } – { $d2 }. { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = { $time } diese Woche.
stats-week-now-part =
    { $time } diese Woche, meist { $part ->
        [morning] morgens
        [afternoon] nachmittags
        [evening] abends
       *[night] nachts
    }.
stats-week-now-book = { $time } diese Woche, meist mit { $book }.
stats-week-now-part-book =
    { $time } diese Woche, meist { $part ->
        [morning] morgens
        [afternoon] nachmittags
        [evening] abends
       *[night] nachts
    } mit { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, meist { $part ->
        [morning] morgens
        [afternoon] nachmittags
        [evening] abends
       *[night] nachts
    }.
stats-week-past-book = { $time }, meist mit { $book }.
stats-week-past-part-book =
    { $time }, meist { $part ->
        [morning] morgens
        [afternoon] nachmittags
        [evening] abends
       *[night] nachts
    } mit { $book }.
stats-week-nothing = Diese Woche nichts gelesen.
stats-week-nothing-past = In dieser Woche nichts gelesen.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } Tag in Folge
       *[other] { $count } Tage in Folge
    }
# Under a day’s bar.
stats-today = Heute
# Over a month: "22 days, 8 in a row". $days is stats-days.
stats-month-line =
    { $days }, { $streak ->
        [one] { $streak } in Folge
       *[other] { $streak } in Folge
    }
# After a large number.
stats-total-hours =
    { $count ->
        [one] Stunde
       *[other] Stunden
    }
stats-total-minutes =
    { $count ->
        [one] Minute
       *[other] Minuten
    }
stats-year-finished =
    { $count ->
        [one] { $count } Buch gelesen
       *[other] { $count } Bücher gelesen
    }
# When the statistics begin. $month is "March 2025".
stats-since = Seit: { $month }
# The years before the ones listed.
stats-before-year = Vor { $year }
# Read while the clock was ahead, in more than one later year.
stats-after-year = Nach { $year }
stats-when-title = Lesezeiten
# Parts of the day, under a chart.
stats-part-morning = Morgen
stats-part-afternoon = Mittag
stats-part-evening = Abend
stats-part-night = Nacht
# $weekday is the full name of a day of the week.
stats-habit-morning = Meist: { $weekday }, morgens
stats-habit-afternoon = Meist: { $weekday }, nachmittags
stats-habit-evening = Meist: { $weekday }, abends
stats-habit-night = Meist: { $weekday }, nachts
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = pro Tag
stats-longest-day = längster Tag
stats-most-in-a-row =
    { $count ->
        [one] Tag in Folge
       *[other] Tage in Folge
    }
stats-books-finished =
    { $count ->
        [one] gelesen
       *[other] gelesen
    }
# "3 h 12", among large numbers. $minutes has two digits.
stats-hours-and = { $hours } h { $minutes }
# A day’s panel: "Wednesday 23", "1 h 10 min, 45 pages", and for each book
# "52 min, 21:18 – 22:10".
stats-day-heading = { $weekday }, { $day }.
stats-time-pages = { $time }, { $pages }
stats-time-range = { $time }, { $from } – { $to }
# A book’s panel: "Arthur Conan Doyle, 64%", what its numbers are, and when a
# session started: "23 Dec, 12:36".
stats-author-status = { $author }, { $status }
# Under a length of time in large letters: “3 h 12” read.
stats-book-read = gelesen
stats-book-days =
    { $count ->
        [one] Tag
       *[other] Tage
    }
stats-book-pages =
    { $count ->
        [one] Seite
       *[other] Seiten
    }
# Under a number: words read in a minute.
stats-book-pace = Wörter/min
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Tagesziel
# Little room: not longer than the English.
stats-goal-note = Was zählt und wie viel
# In place of the daily goal: there is none.
stats-goal-off = Aus

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = „{ $title }“ hinzugefügt.
web-book-added-as = „{ $title }“ hinzugefügt (gespeichert als { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = gelesen
web-book-done-rereading = gelesen · erneut bei { $percent } %
web-book-download-title = { $name } herunterladen
web-book-finished-title = Gelesen: { $date }
web-book-gave-up = abgebrochen
web-book-gave-up-progress = abgebrochen · { $percent } %
web-book-invalid-header = { $name }: Diese Datei hat kein gültiges { $format }-Format. Für andere Dateien gibt es den Tab „Dateien“.
web-book-new = nicht begonnen
web-book-not-supported = { $name }: Hier lassen sich nur Bücher in den Formaten EPUB, PDF, FB2, MOBI, KFX, Comic (CBZ, CBT), Markdown und Text (TXT) hinzufügen. Für andere Dateien gibt es den Tab „Dateien“.
# In place of a file’s name in web-book-download-title.
web-book-word = Buch
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Bücher hierher ziehen oder
web-books-empty = Noch keine Bücher in der Bibliothek.
web-books-formats = Möglich sind .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown und .txt.
# A heading over books that aren’t in any folder.
web-books-group-loose = Lose Bücher
web-books-group-root-loose = { $root } (lose)
web-books-group-store-books = Shop-Bücher
web-books-readonly-back = Bücher sind bis zum Neustart der App schreibgeschützt, weil ihre Daten unter „Dateien“ geändert wurden. Auf dem { $device } auf „Zurück“, dann auf „Neustart“ tippen.
web-books-search-empty = Keine Bücher passen zu „{ $query }“.
web-cancel = Abbrechen
web-catalog-add = Katalog hinzufügen
web-catalog-address = Adresse
web-catalog-confirm-delete = Der Katalog wird entfernt. Geladene Bücher bleiben in der Bibliothek.
web-catalog-delete-failed = Der Katalog konnte nicht entfernt werden.
web-catalog-edit = { $name } bearbeiten
web-catalog-empty = Noch keine Kataloge. Nach dem Hinzufügen lassen sich auf diesem { $device } per WLAN Bücher daraus laden.
web-catalog-http-hint = Dieser Katalog ist nicht verschlüsselt: Die Anmeldedaten sind im Netzwerk lesbar.
web-catalog-name = Name
web-catalog-password = Passwort
web-catalog-password-hint = Das Passwort wird nie wieder angezeigt: Leer lassen, um das gespeicherte zu behalten. Diese Seite ist nicht verschlüsselt, andere im Netzwerk könnten die Anmeldedaten lesen: nur in einem vertrauenswürdigen Netzwerk eingeben.
web-catalog-password-placeholder = Gespeichert (leer lassen, um es zu behalten)
# A field: what kind of catalog it is.
web-catalog-preset = Vorlage
web-catalog-readonly-back = Kataloge sind bis zum Neustart der App schreibgeschützt, weil ihre Daten unter „Dateien“ geändert wurden. Auf dem { $device } auf „Zurück“, dann auf „Neustart“ tippen.
web-catalog-remove = Entfernen
web-catalog-save = Katalog hinzufügen
web-catalog-save-edited = Katalog gespeichert.
web-catalog-save-failed = Der Katalog konnte nicht gespeichert werden.
web-catalog-saved = „{ $name }“ hinzugefügt.
web-catalog-username = Benutzername
web-choose-dest-first = Zuerst einen Zielordner wählen.
web-choose-files = Dateien wählen
web-close = Schließen
web-confirm-delete-all-title = „{ $name }“ vollständig löschen?
web-confirm-delete-book = Die Buchdatei und der Lesefortschritt werden vom { $device } entfernt.
web-confirm-delete-dict = Das Wörterbuch und sein Index-Cache werden vom { $device } entfernt.
web-confirm-delete-file = Die Datei wird vom { $device } entfernt.
web-confirm-delete-folder-fallback = Der Ordner und sein gesamter Inhalt werden entfernt.
web-confirm-delete-koreader = KOReader wird mit allen Einstellungen, Lesefortschritten und Markierungen gelöscht. Das lässt sich nicht rückgängig machen.
web-confirm-delete-library = Das ist ein Bibliotheksordner oder enthält einen: Alle Bücher darin werden samt Lesefortschritt gelöscht. Das lässt sich nicht rückgängig machen.
web-confirm-delete-link = Die Verknüpfung wird vom { $device } entfernt (das Ziel wird nicht gelöscht).
web-confirm-delete-shot = Der Screenshot wird vom { $device } entfernt.
web-confirm-delete-title = „{ $name }“ löschen?
web-create = Erstellen
web-deepl-key-hint = Free-Schlüssel (bis 500.000 Zeichen/Monat auf deepl.com) enden mit :fx; Pro-Schlüssel werden automatisch erkannt. Sprachen, die DeepL nicht kann, übernimmt Google Translate. Der Schlüssel wird nur auf diesem { $device } gespeichert und aus Problemberichten weggelassen. Diese Seite ist nicht verschlüsselt, andere im Netzwerk könnten den Schlüssel lesen: nur in einem vertrauenswürdigen Netzwerk einfügen.
web-deepl-key-label = DeepL-API-Schlüssel
web-deepl-key-placeholder = DeepL-API-Schlüssel einfügen (Free-Schlüssel enden mit :fx)
web-deepl-key-removed = DeepL-API-Schlüssel entfernt.
web-deepl-key-saved = DeepL-API-Schlüssel gespeichert und zu DeepL gewechselt.
web-deepl-paste-first = Zuerst einen DeepL-API-Schlüssel einfügen.
web-deepl-remove = Schlüssel entfernen
web-deepl-save = Schlüssel speichern
web-deepl-saved-badge = ✓ Gespeichert
web-delete = Löschen
web-delete-book-failed = Das Buch konnte nicht gelöscht werden.
web-delete-dict-failed = Das Wörterbuch konnte nicht gelöscht werden.
web-delete-everything = Alles löschen
web-delete-failed = Löschen fehlgeschlagen.
web-delete-label = { $name } löschen
web-delete-shot-failed = Der Screenshot konnte nicht gelöscht werden.
web-deleted-item = „{ $name }“ gelöscht.
web-dict-fallback-name = Wörterbuch
web-dict-incomplete = Die Wörterbuchdateien sind unvollständig.
web-dict-installed = { $name } installiert.
web-dict-start-failed = Das Hochladen des Wörterbuchs konnte nicht starten.
web-dict-unpacking = wird entpackt…
web-dict-unsupported-archive = { $name }: Archivformat nicht unterstützt. Zuerst entpacken oder neu packen als .zip, .tar.gz oder .tar.bz2.
web-dict-unsupported-file = { $name }: Möglich sind Archive (.zip, .tar.gz oder .tar.bz2) und lose StarDict-Dateien. Für andere Dateien gibt es den Tab „Dateien“.
web-dict-upload-cancelled = Hochladen des Wörterbuchs abgebrochen.
web-dict-upload-incomplete = Das Wörterbuch wurde nicht vollständig hochgeladen. Erneut versuchen.
web-dict-words =
    { $count ->
        [one] { $formatted } Wort
       *[other] { $formatted } Wörter
    }
# Before the button web-choose-files.
web-dicts-drop = StarDict-Archiv oder lose Dateien hierher ziehen oder
web-dicts-empty = Noch keine Wörterbücher installiert.
web-dicts-formats = Möglich sind .zip, .tar.gz, .tar.bz2 oder lose Dateien (.ifo/.idx/.dict/.syn).
web-dicts-installed =
    { $count ->
        [one] { $count } Wörterbuch installiert
       *[other] { $count } Wörterbücher installiert
    }
web-dismiss = Schließen
web-download = Herunterladen
web-download-all-zip = Alle herunterladen (.zip)
web-download-label = { $name } herunterladen
web-enter-name = Einen Namen eingeben.
# Before the button web-choose-files.
web-files-drop = Dateien hierher ziehen oder
web-files-files-count =
    { $count ->
        [one] { $count } Datei
       *[other] { $count } Dateien
    }
web-files-folders-count =
    { $count ->
        [one] { $count } Ordner
       *[other] { $count } Ordner
    }
web-files-locked-place = Schreibgeschützt: Die App oder der Jailbreak braucht das unverändert. Zum Ändern den Entwicklermodus einschalten: auf dem { $device } unter Einstellungen → Allgemein → Updates fünfmal auf die Zeile „Version“ tippen.
web-files-locked-system = Schreibgeschützt, auch im Entwicklermodus: Das System des { $device } braucht das unverändert.
web-files-live-note-back = Änderungen hier gelten nach einem Neustart der App: auf dem { $device } auf „Zurück“, dann auf „Neustart“ tippen. Bis dahin ist der Tab „Bücher“ schreibgeschützt.
web-restart-first-back = Zuerst die App neu starten, um Änderungen anzuwenden: auf dem { $device } auf „Zurück“ tippen.
web-files-protected = Dieser Ordner lässt sich öffnen und mit Dateien füllen, aber nicht umbenennen, verschieben oder löschen: Die App oder der { $device } braucht ihn an diesem Ort.
web-files-show-hidden = Verborgene Dateien zeigen
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Bücher
web-files-shortcut-fonts = Schriften
web-files-shortcut-dictionaries = Wörterbücher
web-files-shortcut-exports = Exporte
web-files-shortcut-screenshots = Screenshots
web-files-shortcut-sleep = Standby-Bilder
web-files-shortcut-reports = Berichte
web-files-shortcut-everything = Alles
web-folder-create-failed = Der Ordner konnte nicht erstellt werden.
web-folder-created = Ordner „{ $name }“ erstellt.
web-folder-empty = Dieser Ordner ist leer.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Der gesamte Inhalt dieses Ordners wird gelöscht: { $files }, { $folders } ({ $size }).
web-folder-holds-more = Der gesamte Inhalt dieses Ordners wird gelöscht. Er enthält mehr, als gezählt werden konnte: { $files }, { $folders } ({ $size }).
web-folder-name-placeholder = Ordnername
web-folder-open-failed = Dieser Ordner konnte nicht geöffnet werden.
web-folder-readonly = Dieser Ordner ist schreibgeschützt.
web-footer-fork = Ein Fork von { -original-name }
web-footer-source = Quellcode (AGPLv3)
web-gone-body = Den WLAN-Transfer auf dem { $device } erneut öffnen, dann diese Seite neu laden.
web-gone-title = Der WLAN-Transfer wurde beendet
web-hl-all = Alle Markierungen
web-hl-all-error = Markierungen konnten nicht geladen werden.
web-hl-all-filter-empty = Keine Markierungen passen zu diesen Filtern.
web-hl-all-results =
    { $count ->
        [one] { $count } Ergebnis
       *[other] { $count } Ergebnisse
    }
web-hl-all-search-label = Alle Markierungen durchsuchen
web-hl-all-search-placeholder = Alle Markierungen durchsuchen…
web-hl-books-count =
    { $count ->
        [one] { $count } Buch mit Markierungen
       *[other] { $count } Bücher mit Markierungen
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } Lesezeichen
       *[other] { $count } Lesezeichen
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = Nach Buch
# Filters over the list: only these show.
web-hl-chip-bookmarks = Lesezeichen
web-hl-chip-notes = Notizen
web-hl-color-blue = Blau
web-hl-color-green = Grün
web-hl-color-orange = Orange
web-hl-color-pink = Rosa
web-hl-color-yellow = Gelb
web-hl-count =
    { $count ->
        [one] { $count } Markierung
       *[other] { $count } Markierungen
    }
# A button: copies the text.
web-hl-copy = Kopieren
# On the same button, for a moment.
web-hl-copied = Kopiert
web-hl-download-label = Markierungen von { $name } herunterladen
web-hl-download-title = Markierungen als Markdown herunterladen
web-hl-empty = Noch keine Markierungen.
web-hl-filter-label = Markierungen filtern
web-hl-notes-count =
    { $count ->
        [one] { $count } Notiz
       *[other] { $count } Notizen
    }
web-hl-preview-bookmark = Lesezeichen
web-hl-preview-error = Die Markierungen dieses Buchs konnten nicht geladen werden.
web-hl-preview-label = Vorschau der Markierungen von { $name }
web-hl-preview-loading = Markierungen werden geladen…
web-hl-preview-note = Notiz
web-hl-preview-search-empty = Keine Markierungen passen zu „{ $query }“.
web-hl-preview-search-label = Markierungen dieses Buchs durchsuchen
web-hl-preview-search-placeholder = Markierungen durchsuchen…
web-hl-preview-title = Vorschau der Markierungen
web-hl-preview-untitled = Ohne Titel
web-hl-preview-untitled-chapter = Kapitel ohne Titel
web-hl-search-empty = Keine Bücher mit Markierungen passen zu „{ $query }“.
web-hl-show-more =
    { $count ->
        [one] Mehr zeigen (noch { $count })
       *[other] Mehr zeigen (noch { $count })
    }
web-hl-style-highlight = Markiert
web-hl-style-strikethrough = Durchgestrichen
web-hl-style-underline = Unterstrichen
web-hl-view-label = Ansicht der Markierungen
web-kept-existing = Vorhandene Datei behalten: { $name }.
web-loading = Wird geladen…
web-login-busy = Einen Moment warten und erneut versuchen.
web-login-locked-back = Zu viele falsche Codes. Die Anmeldung ist gesperrt: auf dem { $device } auf „Zurück“ tippen und den WLAN-Transfer für einen neuen Code erneut öffnen.
web-login-new-code = Zu viele Versuche. Der { $device } zeigt jetzt einen neuen Code.
web-login-wrong = Dieser Code stimmt nicht. Den Code auf dem { $device } prüfen.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
        [one] { $count } weitere wartet
       *[other] { $count } weitere warten
    }
web-move = Verschieben
web-move-confirm-title = „{ $name }“ verschieben?
web-move-dialog-title = „{ $name }“ verschieben
web-move-failed = Verschieben fehlgeschlagen.
web-move-here = Hierher verschieben
web-move-label = { $name } verschieben
web-needs-documents-move = Der { $device } hat seine Bücher in „documents“: Nach dem Verschieben findet seine Startseite sie nicht mehr.
web-needs-documents-rename = Der { $device } hat seine Bücher in „documents“: Nach dem Umbenennen findet seine Startseite sie nicht mehr.
web-needs-koreader-move = KOReader braucht diesen Ordner: Nach dem Verschieben startet KOReader nicht mehr.
web-needs-koreader-rename = KOReader braucht diesen Ordner: Nach dem Umbenennen startet KOReader nicht mehr.
web-needs-library-move-place = Das ist ein Bibliotheksordner oder enthält einen: Nach dem Verschieben fehlen seine Bücher, bis der neue Ort unter Einstellungen → Bibliothek → Ordner hinzugefügt ist.
web-needs-library-rename-place = Das ist ein Bibliotheksordner oder enthält einen: Nach dem Umbenennen fehlen seine Bücher, bis der neue Ort unter Einstellungen → Bibliothek → Ordner hinzugefügt ist.
# A button.
web-new-folder-btn = + Neuer Ordner
web-new-folder-label = Name des neuen Ordners
web-new-name-label = Neuer Name
web-no-folders-here = Keine Ordner vorhanden.
web-ok = OK
web-provider-google = Google Translate
web-rename = Umbenennen
web-rename-confirm-title = „{ $name }“ umbenennen?
web-rename-dialog-title = „{ $name }“ umbenennen
web-rename-failed = Umbenennen fehlgeschlagen.
web-rename-label = { $name } umbenennen
web-replace = Ersetzen
web-replace-body = In diesem Ordner gibt es schon eine Datei mit diesem Namen.
web-replace-title = „{ $name }“ ersetzen?
web-save = Speichern
# Before the choice of a folder.
web-save-to = Speichern in:
web-search-books-label = Bücher suchen
web-search-books-placeholder = Bücher suchen…
web-search-highlighted-label = Bücher mit Markierungen suchen
web-settings-catalogs = Kataloge
web-settings-sync = Sync
web-settings-translation = Übersetzung
web-shot-close = Vorschau schließen
web-shot-next = Nächster Screenshot
web-shot-prev = Voriger Screenshot
web-shot-view = { $name } ansehen
web-shot-viewer-label = Screenshot-Vorschau – mit Pfeil links und rechts blättern, mit Escape schließen
web-shots-count =
    { $count ->
        [one] { $count } Screenshot
       *[other] { $count } Screenshots
    }
web-shots-none = Noch keine Screenshots. Auf dem { $device } im Schnellzugriff auf die Kachel „Screenshot“ tippen. Das Bild wird 5 Sekunden später aufgenommen.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Neueste
web-shots-oldest = Älteste
web-shots-sort-label = Screenshots sortieren
# A field for the number the device shows.
web-signin-code-label = Code
web-signin-connect = Verbinden
web-signin-prompt = Den auf dem { $device } angezeigten Code eingeben.
web-signin-warning = Diese Seite ist nicht verschlüsselt: den WLAN-Transfer nur in einem vertrauenswürdigen Netzwerk nutzen.
web-size-b = { $value } B
web-size-gb = { $value } GB
web-size-kb = { $value } KB
web-size-mb = { $value } MB
web-status-battery = Akku: { $percent } %
web-status-battery-charging = Akku: { $percent } %, lädt
# At the top of the page: how much storage is free.
web-status-free = { $size } frei
web-sync-address = Serveradresse
web-sync-address-needs-password = Für den neuen Server das Passwort erneut eingeben.
web-sync-enter-password = Zuerst das Passwort eingeben.
web-sync-http-hint = Dieser Server ist nicht verschlüsselt: Anmeldedaten und Positionen sind im Netzwerk lesbar.
web-sync-koreader-hint = Auf dem { $device } ist der öffentliche KOReader-Server gewählt, die Adresse wird daher nicht verwendet.
web-sync-crosspoint-hint = Auf dem { $device } ist der gehostete Server von CrossPoint Sync gewählt, die Adresse wird daher nicht verwendet.
web-sync-readest-hint-place = Die Anmeldung bei Readest erfolgt auf dem { $device }: Einstellungen → Sync → Handy und andere E-Reader.
web-sync-readest-signed-in-hint-place = Bei Readest angemeldet. Die Anmeldung bei Readest erfolgt auf dem { $device }: Einstellungen → Sync → Handy und andere E-Reader; dort auch abmelden.
web-sync-login = Anmeldung für den Fortschritts-Sync
web-sync-mode-off-place = Der Fortschritts-Sync ist aus. Auf dem { $device } einschalten und den Server wählen: Einstellungen → Sync → Handy und andere E-Reader.
web-sync-mode-on-place = Den Sync auf dem { $device } ein- oder ausschalten und den Server wählen: Einstellungen → Sync → Handy und andere E-Reader.
web-sync-password = Passwort
web-sync-password-hint = Auf diesem { $device } wird nur ein Hash des Passworts gespeichert und nie wieder angezeigt: Das Passwort leer lassen, um das gespeicherte zu behalten. Diese Seite ist nicht verschlüsselt, andere im Netzwerk könnten die Anmeldedaten lesen: nur in einem vertrauenswürdigen Netzwerk eingeben.
web-sync-password-placeholder = Gespeichert (leer lassen, um es zu behalten)
web-sync-readonly-back = Die Sync-Einstellungen sind bis zum Neustart der App schreibgeschützt, weil ihre Daten unter „Dateien“ geändert wurden. Auf dem { $device } auf „Zurück“, dann auf „Neustart“ tippen.
web-sync-save-failed = Die Sync-Einstellungen konnten nicht gespeichert werden.
sync-web-address-too-long = Die Adresse ist zu lang.
sync-web-address-spaces = Eine Adresse darf keine Leerzeichen enthalten.
sync-web-address-scheme = Die Adresse muss mit https:// oder http:// beginnen.
sync-web-address-needs-password = Für den neuen Server das Passwort erneut eingeben.
sync-web-invalid-username = Ungültiger Benutzername.
sync-web-password-empty = Ein Passwort eingeben.
sync-web-password-too-long = Das Passwort ist zu lang.
web-sync-saved = Sync-Anmeldung gespeichert. Zum Prüfen auf dem { $device } auf „Verbindung testen“ tippen.
web-sync-username = Benutzername
# Tabs of the page.
web-tab-books = Bücher
web-tab-dictionaries = Wörterbücher
web-tab-files = Dateien
web-tab-highlights = Markierungen
web-tab-screenshots = Screenshots
web-tab-settings = Einstellungen
web-translate-hint-deepl = DeepL ({ $tier }) ist für unterstützte Sprachen aktiv; andere Sprachen übernimmt Google Translate.
web-translate-hint-deepl-no-key = DeepL ist gewählt, aber noch kein API-Schlüssel gespeichert – bis unten einer eingefügt wird, übersetzt Google Translate.
web-translate-hint-google = Google Translate ist aktiv. Funktioniert sofort, ohne API-Schlüssel.
web-translate-readonly-back = Die Übersetzungseinstellungen sind bis zum Neustart der App schreibgeschützt, weil ihre Daten unter „Dateien“ geändert wurden. Auf dem { $device } auf „Zurück“, dann auf „Neustart“ tippen.
web-translate-save-failed = Die Übersetzungseinstellungen konnten nicht gespeichert werden.
web-translate-switched-deepl = Zu DeepL gewechselt.
web-translate-switched-google = Zu Google Translate gewechselt.
web-translation-provider = Übersetzungsdienst
web-upload-cancelled = { $name } abgebrochen.
web-upload-failed-status = Hochladen fehlgeschlagen ({ $status }).
web-upload-incomplete = { $name }: nicht vollständig hochgeladen. Erneut versuchen.
web-uploaded-file = { $name } hochgeladen.
# The name of the file follows it.
web-uploading = Wird hochgeladen:

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Text
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Schrift
text-sheet-word-spacing = Wortabstand
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Buch
text-sheet-align-left = Links
text-sheet-align-justify = Blocksatz
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Buch
text-sheet-para-indent = Einzug
text-sheet-para-spaced = Abstand
text-sheet-para-both = Beides
# A size of letters, in points.
text-sheet-pt = { $value } pt
# The font that is in the book.
font-publisher = Verlagsschrift
# In place of the list of fonts.
font-loading = Schriften werden geladen…
font-more = Mehr Schriften…
# Shows the next fonts in the same panel.
font-more-shown = Mehr Schriften
font-get-more = Mehr Schriften laden
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] Noch { $count } Seite im Kapitel
       *[other] Noch { $count } Seiten im Kapitel
    }
reading-bar-chapter-last-page = Letzte Seite des Kapitels
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } von { $total }, { $left }
reading-bar-chapter-count = { $number } von { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Seite { $page }
reading-bar-of-pages = von { $total }
# The time left in the book.
reading-bar-time-left = Noch { $time }
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Inhalt
reader-menu-notes = Notizen
reader-menu-view = Ansicht
reader-menu-layout = Layout
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Stärke
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Größe
# Line spacing.
text-panel-line-spacing = Abstand
text-panel-paragraphs = Absätze
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Dazwischen
text-panel-lines = Zeilen
text-panel-hyphens = Trennung
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Vom Buch übernehmen
text-panel-keep-margins = Ränder
# Line spacing.
text-panel-keep-spacing = Abstand
text-panel-keep-styles = Stile
layout-panel-one-more-line = Eine Zeile mehr
layout-panel-progress-line = Fortschrittslinie
layout-panel-margins = Ränder, mm
layout-panel-reset-margins = Ränder zurücksetzen
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Kapitel
layout-part-book = Buch
layout-part-kindle = Kindle
layout-part-title = Titel
layout-part-title-pages-left = Titel, Restseiten
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] noch { $count }
       *[other] noch { $count }
    }
layout-part-pages-left = Restseiten
layout-part-page = Seite
layout-part-time-left = Restzeit
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 h
layout-part-12-hours = 12 h
# The value under "Nothing".
layout-part-empty = leer
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Leiste oben
layout-bar-bottom = Leiste unten
# The free space beside, over and under the text. One word.
layout-margin-side = Seitlich
layout-margin-top = Oben
layout-margin-bottom = Unten
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = Aus
layout-progress-top = Oben
layout-progress-bottom = Unten
# A tile: this part of the bar stays empty.
layout-picker-nothing = Nichts
# A switch: small marks on the progress line.
layout-chapter-marks = Kapitelmarken
layout-chapter-marks-note = Wo Kapitel beginnen.
layout-two-pages = Zwei Seiten im Querformat
# While it works, here and in reader-laying-out.
reader-opening-book = Buch wird geöffnet
reader-laying-out = Umbruch läuft…
# In place of the title of a book that has none.
reader-book-fallback = Buch
reader-save-place-error = Position nicht gespeichert
reader-save-text-error = Texteinstellungen nicht gespeichert
reader-open-picture-error = Bild lässt sich nicht öffnen
reader-no-panels-found = Keine Panels auf dieser Seite
reader-select-text-error = Textauswahl fehlgeschlagen
reader-highlight-style-error = Markierungsstil nicht gespeichert
reader-save-dict-set-error = Wörterbuch-Set für dieses Buch nicht gespeichert
reader-save-wiki-lang-error = Wikipedia-Sprache für dieses Buch nicht gespeichert
reader-save-translate-lang-error = Übersetzungssprache nicht gespeichert
reader-save-translate-service-error = Übersetzungsdienst nicht gespeichert
reader-save-card-size-error = Kartengröße nicht gespeichert
# A tile that goes back to the place left before.
reader-way-back = Zurück
# On a tile that goes back there, beside an arrow.
reader-way-page = Seite { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Ganze Seite
# A place another device sent. $device is its name.
reader-way-device = { $device }: Seite { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $time }, an { $days } { $days ->
        [one] Tag
       *[other] Tagen
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Startseite
end-next-in-folder = Nächstes im Ordner
end-finished = Gelesen
offer-lost = Die Position aus KOReader wurde nicht gefunden. Am Anfang geöffnet.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Anderes Gerät
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } ist weiter
offer-is-behind = { $device } liegt zurück
offer-amazon-ahead = Der Amazon-Reader ist weiter
offer-amazon-behind = Der Amazon-Reader liegt zurück
# A device whose name isn’t known, here and below.
offer-other-ahead = Ein anderes Gerät ist weiter
offer-other-behind = Ein anderes Gerät liegt zurück
# The place on the other device.
offer-page = Seite { $page }, { $percent } %
# The two answers: open that page, or not.
offer-go-there = Dorthin
offer-stay-here = Hierbleiben
# The buttons under a picture shown full screen.
image-smaller = Kleiner
# The whole picture shows. The button is white then.
image-fit = Ganz
# Under "2×": back to the whole picture.
image-fit-again = Wieder ganz
image-bigger = Größer
# A quarter turn.
image-turn = Drehen
# Cuts the empty edges off.
image-trim = Zuschneiden
bookmark-remove-question = Lesezeichen entfernen?
# $note is the first words of it.
bookmark-remove-note = Die Notiz wird mit entfernt: „{ $note }“
bookmark-remove-several = Lesezeichen dieser Seite entfernen?
bookmark-remove-several-note = Die Notizen werden mit entfernt: „{ $note }“
bookmark-remove-action = Entfernen
highlight-remove-question = Markierung entfernen?
# $note is the first words of it.
highlight-remove-note = Die Notiz wird mit entfernt: „{ $note }“
# The title of the page that searches in a book.
search-page-title = Suche
search-placeholder = Wort oder Ausdruck
# A button: back to the list of what was found.
search-results = Ergebnisse
# A button on the bar over the page: end the search and keep reading here.
search-stay = Hierbleiben
search-counter = { $current } von { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = Suche in diesem Buch fehlgeschlagen
search-nothing-line = Anderes Wort oder weniger Buchstaben versuchen.
search-searching = Suche läuft… { $percent } %
search-found-so-far =
    { $count ->
        [one] { $count } Treffer, { $percent } %
       *[other] { $count } Treffer, { $percent } %
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] { $count } Treffer
       *[other] { $count } Treffer
    }
search-first-matches =
    { $count ->
        [one] Erster { $count } Treffer
       *[other] Erste { $count } Treffer
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Notizen
# The title of the page to write a note on.
notes-note-title = Notiz
notes-bookmark-label = Lesezeichen
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Markierung
bookmark-not-ready = Lesezeichen sind noch nicht bereit. Gleich noch einmal versuchen.
notes-not-ready = Markierungen lassen sich noch nicht speichern. Gleich noch einmal versuchen.
notes-highlight-missing = Diese Markierung gibt es nicht mehr.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Alle
notes-filter-highlights = Markierungen
notes-filter-bookmarks = Lesezeichen
# Buttons, here and in notes-export.
notes-import = Import
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Anzeigen
notes-export = Export
notes-exporting = Export läuft…
notes-exported-to = Exportiert nach { $path }
notes-export-error = Export fehlgeschlagen: { $error }
notes-open-page = Seite { $page } öffnen
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Entfernen
notes-add-note = Neue Notiz
notes-edit-note = Notiz ändern
notes-delete-note = Notiz löschen
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Geschriebenes behalten?
notes-leave-it = Verwerfen
# A button: changes where the highlight starts and ends.
notes-adjust = Anpassen
notes-retry-saving = Erneut speichern
notes-koreader-path-placeholder = Pfad der KOReader-Metadaten
notes-write-placeholder = Notiz schreiben
# In place of a page’s number, while it is looked for.
notes-locating = Wird gesucht…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Nicht gefunden
notes-unresolved-count =
    { $count ->
        [one] { $count } Notiz nicht im Buch gefunden
       *[other] { $count } Notizen nicht im Buch gefunden
    }
notes-blank-page = Eine Seite ohne Text
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (Buch { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Gestrichen
notes-no-highlights-in-color = Keine Markierungen in dieser Farbe
notes-empty-highlights = Noch keine Markierungen
notes-empty-bookmarks = Noch keine Lesezeichen
notes-empty-title = Noch keine Notizen
notes-empty-hint = Zum Markieren ein Wort gedrückt halten und ziehen. Tippen auf die obere rechte Ecke einer Seite setzt ein Lesezeichen.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Zum Markieren ein Wort gedrückt halten und ziehen. „Lesezeichen“ im Menü setzt ein Lesezeichen auf die Seite.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Tippen auf die obere rechte Ecke einer Seite setzt ein Lesezeichen.
notes-empty-bookmark-hint-menu = „Lesezeichen“ im Menü setzt ein Lesezeichen auf die Seite.
notes-loading = Notizen werden geladen…
notes-load-error = Markierungen nicht geladen: { $error }
# Short messages, here and in notes-removed.
notes-saved = Gespeichert
notes-removed = Entfernt
notes-saved-after-retry = Jetzt doch gespeichert
notes-save-error = Markierungen und Notizen nicht gespeichert: { $error }
notes-bookmark-error = Lesezeichen nicht gesetzt: { $error }
notes-limit-note =
    { $limit ->
        [one] Eine Notiz kann höchstens { $limit } Zeichen lang sein.
       *[other] Eine Notiz kann höchstens { $limit } Zeichen lang sein.
    }
notes-import-validating = Wird gelesen und geprüft…
notes-import-error =
    Keine Vorschau dieses Imports möglich: { $error }

    Zum Fortfahren die Vorschau erneut öffnen.
notes-import-nothing = Keine KOReader-Notizen für dieses Buch gefunden.
notes-import-path-changed = Der Pfad wurde geändert. Die Vorschau zeigt, was die neue Datei enthält.
notes-import-choose-file = Eine Datei metadata.epub.lua wählen und die Vorschau des Imports öffnen.
notes-import-confirm = Import bestätigen
notes-import-preview = Import-Vorschau
notes-import-text-changed = Der Textumbruch hat sich geändert. Die Vorschau erneut öffnen.
notes-import-highlights-changed = Markierungen haben sich geändert. Die Vorschau erneut öffnen.
notes-import-summary =
    Neu: { $highlights ->
        [one] { $highlights } Markierung
       *[other] { $highlights } Markierungen
    }, { $bookmarks ->
        [one] { $bookmarks } Lesezeichen
       *[other] { $bookmarks } Lesezeichen
    } · Bereits importiert: { $duplicates } · Nicht gefunden: { $unresolved } · Nicht unterstützt: { $unsupported }
notes-import-unresolved-highlights = Nicht gefundene Markierungen werden ohne Seite importiert.
notes-import-unresolved-bookmarks = Nicht gefundene Lesezeichen werden ausgelassen.
notes-import-one-way = Import nur in eine Richtung. KOReader-Dateien bleiben unverändert.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Seite zurück
extend-page-on = Seite vor
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Ein Ende ziehen oder umblättern
# Buttons that end the selection, here and to extend-cancel.
extend-done = Fertig
extend-save = Speichern
extend-cancel = Abbrechen

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Löschen
# In place of an author’s name.
book-author-unknown = Unbekannter Autor
book-details-amazon = Öffnet sich im Amazon-Reader.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Autor
book-fact-days-read = Lesetage
book-fact-file = Datei
book-fact-first-read = Zuerst gelesen
book-fact-format = Format
book-fact-language = Sprache
book-fact-metadata-error = Metadatenfehler
# How fast the book is read.
book-fact-pace = Lesetempo
book-fact-pace-value = { $pace } Wörter/min
book-fact-pages-read = Gelesene Seiten
book-fact-series = Reihe
# Reading, finished and so on.
book-fact-status = Status
book-fact-status-pinned = { $status } (angeheftet)
book-fact-status-removed = { $status } (auf Startseite ausgeblendet)
book-fact-time-read = Lesezeit
book-fact-title = Titel
book-stats-heading = Lesestatistik
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Gelesen
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = erneut bei { $percent } %
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Hinzugefügt: { $when }
# A button at the bottom of Home.
home-card-library = Bibliothek
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Statistik
home-catalogs-line = Bücher aus Katalogen laden
home-choose-folders = Ordner wählen
home-choose-folders-line = Wenn Bücher schon auf diesem { $device } sind
home-empty-formats = Lesbar sind EPUB, PDF, FB2, MOBI, AZW3, KFX, Comics, Markdown und Textdateien.
home-empty-line = Hier erscheinen die Bücher
home-empty-title = Noch keine Bücher
home-folder-missing = Der Bibliotheksordner wurde nicht gefunden. Er wurde vielleicht umbenannt, verschoben oder gelöscht.
home-looking-line = Sie erscheinen hier
home-looking-note = Bei vielen Büchern kann das einige Minuten dauern.
home-looking-title = Bücher werden gesucht
home-open-library-prompt = Zum Lesen ein Buch aus der Bibliothek öffnen
home-page-of = Seite { $page } von { $pages }
home-send-books = Bücher per WLAN senden
home-send-books-line = Vom Handy oder Computer
# Beside the cover of a book that isn’t started.
home-start-reading = Jetzt lesen
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = Noch { $time }
# The name of the page Home, on the bar at the bottom.
home-title = Startseite
# A book of a series, on Home.
home-volume = Band { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Gelesen
nav-goal-min = { $done } von { $goal } min
nav-goal-pages =
    { $count ->
        [one] { $done } von { $goal } Seite
       *[other] { $done } von { $goal } Seiten
    }
# A button while selecting books and folders: selects all of them.
library-action-all = Alle
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Löschen
library-action-details = Details
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Gelesen
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Abgebrochen
library-action-move = Verschieben
library-action-open = Öffnen
library-action-select = Auswählen
library-action-synopsis = Klappentext
# A button: to the page before.
library-back = Zurück
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Gruppieren nach
library-browse-files = Ordner und Dateien
library-browse-show = Anzeigen
library-browse-sort = Sortieren
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Beide behalten
library-count-finished =
    { $count ->
        [one] { $count } gelesen
       *[other] { $count } gelesen
    }
library-count-items =
    { $count ->
        [one] 1 Element
       *[other] { $count } Elemente
    }
library-count-other-files =
    { $count ->
        [one] 1 andere Datei
       *[other] { $count } andere Dateien
    }
# While the contents of a folder are counted.
library-counting = Wird gezählt…
library-delete-book-error = Buch nicht gelöscht: { $error }
library-delete-book-text = Das Buch wird samt Leseposition von diesem { $device } gelöscht.
library-delete-folder-books =
    { $count ->
        [one] Der Ordner und das Buch darin werden samt Leseposition von diesem { $device } gelöscht.
       *[other] Der Ordner und die { $count } Bücher darin werden samt Lesepositionen von diesem { $device } gelöscht.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = Der Ordner und sein gesamter Inhalt werden von diesem { $device } gelöscht: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] Der Ordner ist leer. Er wird von diesem { $device } gelöscht.
        [1] Der Ordner und der leere Ordner darin werden von diesem { $device } gelöscht.
       *[other] Der Ordner und die { $count } leeren Ordner darin werden von diesem { $device } gelöscht.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Vor dem Abbruch gelöscht: { $books }
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = Ebenfalls darin: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] Wird von diesem { $device } gelöscht: { $items }.
        [1] Wird samt Leseposition von diesem { $device } gelöscht: { $items }.
       *[other] Wird samt Lesepositionen von diesem { $device } gelöscht: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] { $count } Element löschen?
       *[other] { $count } Elemente löschen?
    }
library-delete-title = „{ $name }“ löschen?
library-deleted-book-keep-sidecar = „{ $name }“ gelöscht, aber die KOReader-Daten sind noch da
# $items is library-count-items: “3 items”.
library-deleted-items = Gelöscht: { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = Gelöscht: { $items } · KOReader-Daten noch da: { $books }
library-deleted-name = „{ $name }“ gelöscht
# While it works, here and in the other short texts with “…”.
library-deleting = Wird gelöscht…
library-empty-folder = Dieser Ordner ist leer
library-empty-folder-line = Zum Verschieben hierher ein Buch in der Bibliothek gedrückt halten und „Verschieben“ wählen.
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = Keine Genres. Sie stammen aus den Tags der Bücher: EPUB-Themen, calibre-Tags, Markdown-Tags.
library-empty-group = Diese Gruppe ist leer
library-empty-series = Keine Reihen. Sie stammen aus den Metadaten von EPUB, FB2 und calibre.
library-finding-books = Bücher werden gesucht
library-finish-body =
    { $count ->
        [one] Das noch nicht fertig gelesene Buch wird als gelesen markiert. Die Position darin bleibt.
       *[other] Die { $count } noch nicht fertig gelesenen Bücher werden als gelesen markiert. Die Positionen darin bleiben.
    }
library-finish-body-uncounted = Die noch nicht fertig gelesenen Bücher werden als gelesen markiert. Die Positionen darin bleiben.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] { $count } Element als gelesen markieren?
       *[other] { $count } Elemente als gelesen markieren?
    }
library-finish-title = „{ $name }“ als gelesen markieren?
# The answer that does it, under library-finish-title.
library-finish-answer = Gelesen
library-finished-of = Gelesen: { $finished } von { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = Ordner erstellt
library-folder-renamed = Ordner umbenannt
# What became of a book: stopped reading without finishing it.
library-gave-up = Abgebrochen
library-go-to-a-letter = Zu einem Buchstaben
library-go-to-a-page = Zu einer Seite
# Under the name of a held book: where it is.
library-held-in = In { $place }
# Under Delete: changes nothing.
library-keep = Behalten
library-leave-as-is = So lassen
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } und { $last }
library-loading-states = Lesestände werden geladen…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Als abgebrochen markiert
library-marked-finished = Als gelesen markiert
library-marked-books-finished =
    { $count ->
        [one] { $count } Buch als gelesen markiert
       *[other] { $count } Bücher als gelesen markiert
    }
library-marked-books-unfinished =
    { $count ->
        [one] { $count } Buch als nicht fertig gelesen markiert
       *[other] { $count } Bücher als nicht fertig gelesen markiert
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] { $count } Buch in „{ $name }“ als gelesen markiert
       *[other] { $count } Bücher in „{ $name }“ als gelesen markiert
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] { $count } Buch in „{ $name }“ als nicht fertig gelesen markiert
       *[other] { $count } Bücher in „{ $name }“ als nicht fertig gelesen markiert
    }
library-marked-unfinished = Als nicht fertig gelesen markiert
library-marking-progress = „{ $name }“ wird markiert…
library-marking-several = Wird markiert…
library-missing-folders-hint =
    { $count ->
        [1] Die Ordner neu wählen oder erneut suchen, wenn er wieder da ist.
       *[other] Die Ordner neu wählen oder erneut suchen, wenn sie wieder da sind.
    }
library-missing-folders-line1 =
    { $count ->
        [1] Der Bibliotheksordner { $paths } wurde nicht gefunden. Er wurde vielleicht umbenannt, verschoben oder gelöscht.
       *[other] Die Bibliotheksordner { $paths } wurden nicht gefunden. Sie wurden vielleicht umbenannt, verschoben oder gelöscht.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = Wird verschoben
library-move-cancelled =
    { $skipped ->
        [0] Verschoben: { $moved } von { $total } · Der Rest blieb am alten Ort
       *[other] Verschoben: { $moved } von { $total } · Übersprungen: { $skipped } · Der Rest blieb am alten Ort
    }
# What is asked, on the bar at the bottom.
library-move-choose = Ordner wählen
# A button.
library-move-here = Hierher verschieben
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = Ist bereits hier
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = Neuer Ordner in { $folder }
library-move-one = { $name } verschieben
library-move-one-to = { $name } nach { $folder } verschieben
library-move-several-to =
    { $count ->
        [one] { $count } Element nach { $folder } verschieben
       *[other] { $count } Elemente nach { $folder } verschieben
    }
library-move-they-are-here = Sind bereits hier
# The page to choose a folder on.
library-move-to = Verschieben nach
library-moved-items =
    { $skipped ->
        [0] Verschoben: { $items }
       *[other] Verschoben: { $items } · Übersprungen: { $skipped }
    }
# A button and a title.
library-new-folder-title = Neuer Ordner
# In place of a number of books.
library-no-books-short = Keine Bücher
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = Nicht fertig
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Ausblenden
# A short message: the open book’s file is gone.
library-open-book-removed = Buch wurde entfernt
library-open-state-unreadable = Gespeicherte Position dieses Buchs nicht lesbar. Gleich erneut versuchen.
# Why is on the line under it.
library-cannot-open = „{ $name }“ lässt sich nicht öffnen
library-looking = Bücher werden gesucht…
# A group of the books that fit in no other.
library-other-books = Andere Bücher
# A button on a held book: keep it on Home.
library-pin = Anheften
library-pin-limit =
    { $max ->
        [one] Höchstens { $max } Buch lässt sich anheften. Zuerst eines lösen.
       *[other] Höchstens { $max } Bücher lassen sich anheften. Zuerst eines lösen.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Angeheftet
library-removed-from-home = Auf Startseite ausgeblendet
# A button on a held folder: one short word.
library-rename = Umbenennen
# A button: looks for books once more.
library-rescan = Erneut suchen
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Nur die KOReader-Daten
library-same-name-file = Eine Datei mit diesem Namen
library-same-name-folder = Ein Ordner mit diesem Namen
# A switch: the next answer counts for the rest too.
library-same-name-others = Auch für die anderen
library-same-name-progress = { $moved } von { $total } verschoben
library-same-name-skip = Überspringen
library-same-name-stop = Hier stoppen
library-same-name-title = { $name } ist bereits dort
library-save-choices-error = Sortierung und Ansicht nicht gespeichert: { $error }
library-save-nav-error = Ort in der Bibliothek nicht gespeichert: { $error }
library-save-status-error = Buchstatus nicht gespeichert: { $error }
# A heading over earlier searches.
library-search-before = Frühere Suchen
# A heading over the parts of the library to search.
library-search-in = Suchen in
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Neu hinzugefügt
library-search-nothing = Nichts gefunden
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = Nichts gefunden in { $place }
# A button under library-search-nothing-in.
library-search-everywhere = Alle Bücher durchsuchen
library-search-nothing-line = Weniger Buchstaben, anderen Titel oder Autor versuchen.
library-search-placeholder = Titel, Autor, Reihe oder Genre
# A button: takes an earlier search off the list.
library-search-remove = Entfernen
library-search-remove-all = Alle entfernen
# A title and a button.
library-search-title = Suche
library-selection-changed = Die Auswahl hat sich geändert; neu wählen
library-selection-count =
    { $count ->
        [one] 1 ausgewählt
       *[other] { $count } ausgewählt
    }
library-selection-hint = Tippen fügt Bücher oder Ordner hinzu
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Gelesen
library-synopsis-empty = Dieses Buch hat keinen Klappentext
library-synopsis-empty-sheet = Dieses Buch hat keinen Klappentext.
library-synopsis-error = Klappentext nicht lesbar: { $error }
# The name of the page Library.
library-title = Bibliothek
library-unfinish-body =
    { $count ->
        [one] Das Buch wird als nicht fertig gelesen markiert. Es öffnet sich an der letzten Position.
       *[other] Die { $count } Bücher werden als nicht fertig gelesen markiert. Sie öffnen sich an der letzten Position.
    }
library-unfinish-body-uncounted = Die Bücher werden als nicht fertig gelesen markiert. Sie öffnen sich an der letzten Position.
library-unfinish-title = Doch nicht fertig gelesen?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Nicht fertig
library-unpinned = Nicht mehr angeheftet
# A short message after Rescan.
library-updated = Bibliothek aktualisiert
# How the library looks: as covers, or as a list.
library-view-covers = Cover
library-view-list = Liste
