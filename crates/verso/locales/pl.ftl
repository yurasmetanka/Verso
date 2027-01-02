### Verso UI Localization (Polish)

## Locale Metadata

locale-name = Polski
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Anuluj
# On the keyboard: closes it.
action-done = Gotowe
action-ok = OK
action-save = Zapisz
common-cancel = Anuluj
common-close = Zamknij
# A button that shows more about it.
common-details = Szczegóły
common-ok = OK
common-try-again = Ponów
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Wył.
# The same for one that is on.
switch-on = Wł.

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = sty
month-short-2 = lut
month-short-3 = mar
month-short-4 = kwi
month-short-5 = maj
month-short-6 = cze
month-short-7 = lip
month-short-8 = sie
month-short-9 = wrz
month-short-10 = paź
month-short-11 = lis
month-short-12 = gru
# The name of a month alone or before the year: “January 2026”.
month-long-1 = styczeń
month-long-2 = luty
month-long-3 = marzec
month-long-4 = kwiecień
month-long-5 = maj
month-long-6 = czerwiec
month-long-7 = lipiec
month-long-8 = sierpień
month-long-9 = wrzesień
month-long-10 = październik
month-long-11 = listopad
month-long-12 = grudzień
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = stycznia
month-genitive-2 = lutego
month-genitive-3 = marca
month-genitive-4 = kwietnia
month-genitive-5 = maja
month-genitive-6 = czerwca
month-genitive-7 = lipca
month-genitive-8 = sierpnia
month-genitive-9 = września
month-genitive-10 = października
month-genitive-11 = listopada
month-genitive-12 = grudnia
date-release = { $day } { $month } { $year }
clock-date = { $day } { $month } { $year }
clock-date-short = { $day } { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } AM
clock-pm = { $time } PM
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = dzisiaj o { $time }
clock-since-yesterday = wczoraj o { $time }
clock-since-month-day = { $day } { $month }
clock-since-date = { $day } { $month } { $year }
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = dzisiaj
clock-ago-yesterday = wczoraj
clock-ago-days =
    { $count ->
        [one] { $count } dzień temu
        [few] { $count } dni temu
       *[many] { $count } dni temu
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
book-series-number = { $series } · Tom { $number }
# How the library is grouped: names of lists, here and to browse-status.
browse-folders = Foldery
browse-all-books = Wszystkie książki
browse-authors = Autorzy
browse-series = Serie
browse-genres = Gatunki
browse-status = Status
browse-count-folders =
    { $count ->
        [one] { $count } folder
        [few] { $count } foldery
       *[many] { $count } folderów
    }
browse-count-books =
    { $count ->
        [one] { $count } książka
        [few] { $count } książki
       *[many] { $count } książek
    }
browse-count-authors =
    { $count ->
        [one] { $count } autor
        [few] { $count } autorzy
       *[many] { $count } autorów
    }
browse-count-series =
    { $count ->
        [one] { $count } seria
        [few] { $count } serie
       *[many] { $count } serii
    }
browse-count-genres =
    { $count ->
        [one] { $count } gatunek
        [few] { $count } gatunki
       *[many] { $count } gatunków
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Czytane
status-not-started = Nierozpoczęte
status-finished = Ukończone
status-gave-up = Porzucone
library-unknown-author = Nieznany autor
# A group of the books that have no series.
library-not-in-a-series = Bez serii
# In place of a book’s language.
library-language-unknown = Nieznany
library-language-detected = { $language } (wykryty)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (wykryty; w pliku: { $tagged })
language-name-af = afrikaans
language-name-ak = akan
language-name-sq = albański
language-name-am = amharski
language-name-ar = arabski
language-name-hy = ormiański
language-name-az = azerski
language-name-eu = baskijski
language-name-be = białoruski
language-name-bn = bengalski
language-name-bs = bośniacki
language-name-br = bretoński
language-name-bg = bułgarski
language-name-my = birmański
language-name-ca = kataloński
language-name-zh = chiński
language-name-hr = chorwacki
language-name-cs = czeski
language-name-da = duński
language-name-nl = niderlandzki
language-name-en = angielski
language-name-eo = esperanto
language-name-et = estoński
language-name-fo = farerski
language-name-fi = fiński
language-name-fr = francuski
language-name-fy = fryzyjski
language-name-gl = galicyjski
language-name-ka = gruziński
language-name-de = niemiecki
language-name-el = grecki
language-name-gu = gudżarati
language-name-he = hebrajski
language-name-hi = hindi
language-name-hu = węgierski
language-name-is = islandzki
language-name-id = indonezyjski
language-name-ga = irlandzki
language-name-it = włoski
language-name-ja = japoński
language-name-jv = jawajski
language-name-kn = kannada
language-name-kk = kazachski
language-name-km = khmerski
language-name-ko = koreański
language-name-ky = kirgiski
language-name-lo = laotański
language-name-la = łaciński
language-name-lv = łotewski
language-name-lt = litewski
language-name-lb = luksemburski
language-name-mk = macedoński
language-name-ms = malajski
language-name-ml = malajalam
language-name-mt = maltański
language-name-mr = marathi
language-name-mn = mongolski
language-name-ne = nepalski
language-name-no = norweski
language-name-nb = norweski (bokmål)
language-name-nn = norweski (nynorsk)
language-name-oc = oksytański
language-name-or = orija
language-name-fa = perski
language-name-pl = polski
language-name-pt = portugalski
language-name-pa = pendżabski
language-name-ro = rumuński
language-name-ru = rosyjski
language-name-gd = szkocki gaelicki
language-name-sr = serbski
language-name-sn = shona
language-name-si = syngaleski
language-name-sk = słowacki
language-name-sl = słoweński
language-name-es = hiszpański
language-name-sw = suahili
language-name-sv = szwedzki
language-name-tl = tagalski
language-name-tg = tadżycki
language-name-ta = tamilski
language-name-tt = tatarski
language-name-te = telugu
language-name-th = tajski
language-name-tr = turecki
language-name-tk = turkmeński
language-name-uk = ukraiński
language-name-ur = urdu
language-name-uz = uzbecki
language-name-vi = wietnamski
language-name-cy = walijski
language-name-yi = jidysz
language-name-zu = zulu
# What books are sorted by, here and to sort-recently-added.
sort-title = Tytuł
sort-author = Autor
sort-series = Seria
sort-recently-read = Ostatnio czytane
sort-recently-added = Ostatnio dodane
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Autor
bar-item-percent = Procent
bar-item-book-page = Strona książki
bar-item-battery = Bateria
reader-bar-pages-left =
    { $count ->
        [one] { $count } strona do końca
        [few] { $count } strony do końca
       *[many] { $count } stron do końca
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] jeszcze { $count } str.
        [few] jeszcze { $count } str.
       *[many] jeszcze { $count } str.
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, kadr { $number } z { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, część { $number } z { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = { $time } do końca rozdziału
reader-bar-time-left-book = { $time } do końca książki
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Wyróżnienie
annotation-style-underline = Podkreślenie
annotation-style-strikethrough = Przekreślenie
color-yellow = Żółty
color-orange = Pomarańczowy
color-blue = Niebieski
color-pink = Różowy
color-green = Zielony
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = Wył.
auto-rotate-portrait = Pionowo
auto-rotate-landscape = Poziomo
auto-rotate-all = Wszystkie

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = Wi-Fi jest wyłączone. Włącz je, aby sprawdzić.
update-err-not-connected = Wi-Fi nie połączyło się jeszcze z siecią.
update-err-no-connection = Nie udało się połączyć z Wi-Fi. Sprawdź, czy zapisana sieć jest w zasięgu.
update-err-timeout = Serwer aktualizacji zbyt długo nie odpowiadał.
update-err-unreachable = Nie udało się połączyć z serwerem aktualizacji. Czy jest internet?
update-err-tls = Nie udało się bezpiecznie połączyć. Sprawdź datę i godzinę na urządzeniu { $device }.
update-err-not-found = Na serwerze aktualizacji nie ma żadnego wydania.
update-err-http-status = Serwer aktualizacji zgłosił problem (błąd { $code }).
update-err-too-large = Serwer aktualizacji przysłał niespodziewanie duży plik.
update-err-insecure = Adres aktualizacji nie jest bezpieczny (HTTPS).
update-err-fetch-other = Nie udało się pobrać informacji o wydaniu.
update-err-no-keys = Ta wersja nie ma kluczy wydań, więc nie może sprawdzać.
update-err-needs-newer = To wydanie wymaga najpierw nowszej wersji. Zainstaluj ją ręcznie.
update-err-manifest = Informacje o wydaniu są uszkodzone.
update-err-unsigned = Podpis wydania jest nieprawidłowy, więc je pominięto.
update-err-stale = Serwer zaproponował starsze wydanie niż poprzednio, więc je pominięto.
update-err-unread = Nie udało się odczytać danych aktualizacji. Spróbuj ponownie za minutę.
# What went wrong with the last check, a sentence.
update-err-unknown = Ostatnie sprawdzanie się nie powiodło.
update-status-checking = Sprawdzanie…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Ostatnia próba: { $tried }. { $error }
update-status-error-checked = { $error } Ostatnio sprawdzono: { $checked }.
update-status-error-tried-checked = Ostatnia próba: { $tried }. { $error } Ostatnio sprawdzono: { $checked }.
update-status-available = Dostępna jest wersja { -app-name } { $version }, do pobrania: { $size }.
update-status-available-checked = Dostępna jest wersja { -app-name } { $version }, do pobrania: { $size }. Ostatnio sprawdzono: { $checked }.
update-status-available-skipped = Dostępna jest wersja { -app-name } { $version }, do pobrania: { $size }. Została pominięta.
update-status-available-skipped-checked = Dostępna jest wersja { -app-name } { $version }, do pobrania: { $size }. Została pominięta. Ostatnio sprawdzono: { $checked }.
update-status-from-file = Wersję { -app-name } { $version } można zainstalować z pliku na urządzeniu { $device }.
update-status-from-file-blocked = Wersja { -app-name } { $version } jest na urządzeniu { $device }, ale do instalacji brakuje jeszcze plików.
update-status-up-to-date = Najnowsza wersja. Ostatnio sprawdzono: { $checked }.
update-status-never-checked = Jeszcze nie sprawdzano.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = Wi-Fi jest wyłączone
update-dl-title-not-connected = Brak połączenia z Wi-Fi
update-dl-title-no-connection = Nie można połączyć się z Wi-Fi
update-dl-title-tls = Brak bezpiecznego połączenia
update-dl-title-server = Serwer aktualizacji nie odpowiada
update-dl-title-verification = Aktualizacja nie przeszła kontroli
update-dl-title-refused = Nie można zainstalować aktualizacji
update-dl-title-unread = Nie można odczytać danych aktualizacji
update-dl-title-low-battery = Niski poziom baterii
update-dl-title-no-space = Za mało miejsca
update-dl-title-up-to-date = Wersja jest już aktualna
update-dl-title-newer = Pojawiła się nowsza wersja
update-dl-title-update-first = Najpierw zaktualizuj aplikację
update-dl-title-already-installed = Już zainstalowano
update-dl-title-unavailable = Niedostępne
update-dl-title-already-removed = Już usunięto
update-dl-title-stopped = Pobieranie przerwane
update-dl-title-save = Nie można zapisać aktualizacji
update-dl-title-cancelled = Aktualizacja anulowana
update-dl-err-wifi-off-place = Włącz Wi-Fi w menu Ustawienia → Ogólne → Wi-Fi i spróbuj ponownie.
update-dl-err-not-connected = Wi-Fi jest włączone, ale nie połączyło się jeszcze z siecią. Spróbuj ponownie za chwilę.
update-dl-err-manifest = Informacje o wydaniu były uszkodzone, więc niczego nie pobrano. Spróbuj ponownie później.
update-dl-err-unsigned = Podpis wydania jest nieprawidłowy, więc niczego nie pobrano.
update-dl-err-low-battery = Poziom baterii: { $percent }%. Aby zaktualizować, naładuj ją do { $min }% albo podłącz ładowarkę.
update-dl-err-no-space = Na urządzeniu { $device } brakuje miejsca na aktualizację: { $size }. Usuń kilka książek i spróbuj ponownie.
update-dl-err-disk-full = Podczas pobierania na urządzeniu { $device } skończyło się miejsce. Usuń kilka książek i spróbuj ponownie.
update-dl-err-up-to-date = Najnowsza wersja jest już zainstalowana.
update-dl-err-release-changed = W międzyczasie wyszła wersja { $version }. Zaktualizuj ponownie, aby ją pobrać.
update-dl-err-module-update-first = Ten dodatek wymaga najnowszej wersji aplikacji. Zaktualizuj ją i spróbuj ponownie.
update-dl-err-module-installed = Ten dodatek jest już zainstalowany.
update-dl-err-module-unknown = Ten dodatek nie jest już oferowany.
update-dl-err-not-installed = Ten dodatek nie jest zainstalowany.
update-dl-err-network = Pobieranie zostało przerwane. Spróbuj ponownie, aby je dokończyć.
update-dl-err-damaged = Pobrana aktualizacja była uszkodzona, więc niczego nie zmieniono. Spróbuj ponownie później.
update-dl-err-storage = Nie udało się zapisać aktualizacji w pamięci urządzenia { $device }.
update-dl-err-cancelled = Aktualizacja anulowana.
update-dl-title-part-damaged = Skopiowany plik jest uszkodzony
update-dl-title-files-changed = Plik się zmienił
update-dl-title-blocked = Brakuje plików
update-dl-err-part-damaged = Plik { $file } jest uszkodzony, więc niczego nie zmieniono. Skopiuj go ponownie.
update-dl-err-files-changed = Plik został zmieniony lub usunięty. Skopiuj go ponownie na urządzenie { $device }.
# $files is a list of file names.
update-dl-err-blocked = Obok aktualizacji brakuje plików: { $files }. Najpierw je tam skopiuj.
dict-dl-err-not-found = Na serwerze nie znaleziono listy słowników.
dict-dl-err-http-status = Serwer słowników zgłosił problem (błąd { $code }).
dict-dl-err-unreachable = Nie udało się połączyć z serwerem słowników. Czy jest internet?
dict-dl-err-catalog-newer = Lista słowników wymaga nowszej wersji aplikacji.
dict-dl-err-catalog-damaged = Lista słowników jest uszkodzona.
dict-dl-err-catalog-unsigned = Podpis listy słowników jest nieprawidłowy, więc ją pominięto.
dict-dl-err-stale = Serwer przysłał starszą listę słowników, więc ją pominięto.
dict-dl-err-not-offered = Ten słownik nie jest już oferowany.
dict-dl-err-update-verso = Ten słownik wymaga aplikacji w wersji { $version } lub nowszej.
dict-dl-err-low-battery = Poziom baterii: { $percent }%. Naładuj ją do { $min }% albo podłącz ładowarkę.
dict-dl-err-no-space = Potrzebne miejsce: { $needed }, wolne: { $free }. Najpierw usuń kilka książek lub słowników.
dict-dl-err-disk-full = Skończyło się miejsce. Zwolnij go trochę i spróbuj ponownie.
dict-dl-err-download = Pobieranie zostało przerwane. Spróbuj ponownie, aby je dokończyć.
dict-dl-err-damaged = Pobrany plik był uszkodzony, więc niczego nie zainstalowano. Spróbuj ponownie.
dict-dl-err-storage = Nie udało się zapisać słownika: { $error }
dict-dl-err-not-installed = Ten słownik nie jest zainstalowany.
dict-dl-err-cancelled = Anulowano.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Błędny login lub hasło
sync-err-forbidden = Serwer odmówił dostępu
sync-err-too-many-requests = Serwer jest zajęty
sync-err-status = Odpowiedź serwera: { $code }
sync-err-network = Nie udało się połączyć z serwerem: { $error }
sync-err-unreadable = Nie udało się odczytać odpowiedzi serwera
sync-err-not-sync-server = Pod tym adresem nie ma serwera synchronizacji: sprawdź adres
sync-err-conflict = Inne urządzenie ma nowsze miejsce
sync-err-not-kept = Serwer nie zapisał miejsca: sprawdź adres i login
sync-err-off = Synchronizacja jest wyłączona
sync-err-no-login = Nie podano loginu do serwera
sync-err-storage = Nie udało się odczytać stanu synchronizacji
sync-addr-spaces = Adres nie może zawierać spacji
sync-addr-scheme = Zacznij adres od https:// lub http://
translate-key-too-long = Klucz API jest za długi.
translate-key-invalid = To nie wygląda na klucz API DeepL.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = Nie udało się wyłączyć Wi-Fi
net-err-wifi-on = Nie udało się włączyć Wi-Fi
net-err-bluetooth-switch = Nie udało się przełączyć Bluetooth
net-err-bluetooth-on = Nie udało się włączyć Bluetooth
net-err-bluetooth-off = Nie udało się wyłączyć Bluetooth
net-err-wifi-ssh = Nie udało się przełączyć Wi-Fi lub SSH
net-err-ssh-stop-wifi-on = Nie udało się zatrzymać SSH. Wi-Fi nadal działa.
net-err-ssh-start = Nie udało się uruchomić SSH
net-err-ssh-stop = Nie udało się zatrzymać SSH
ssh-not-installed = Nie zainstalowano (brak { $path })
ssh-no-keys = Brak kluczy SSH: dodaj klucz do pliku { $path }

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = Wyjść z { -app-name }?
# A button: closes the app.
exit-button = Wyjdź
exit-home-opens = Otworzy się ekran główny urządzenia { $device }.
# A button: doesn’t exit.
exit-stay = Zostań
exit-ssh-on-title = SSH jest nadal włączone
exit-ssh-on-message = Działa dalej po wyjściu, więc inne urządzenia mogą się nadal łączyć.
exit-ssh-turning-off = Wyłączanie SSH…
exit-ssh-off-and-exit = Wyłącz i wyjdź
exit-ssh-leave-on = Wyjdź, nie wyłączaj
exit-ssh-off-failed = Nie udało się wyłączyć SSH. Spróbuj ponownie albo wyjdź i zostaw je włączone.
exit-dictionary-busy = Ustawienia słowników są jeszcze zapisywane. Spróbuj ponownie za chwilę.
usb-connected-title = Połączono z komputerem
usb-connected-message = Aby kopiować pliki, najpierw wyjdź z aplikacji. Jeśli { $device } tylko się ładuje, czytaj dalej.
# A button: closes the question.
usb-keep-reading = Czytaj dalej
sleep-refused-downloading = Nie można uśpić podczas pobierania aktualizacji
sleep-refused-kept-awake = Nie można uśpić: włączone jest „Nie usypiaj”
sleep-refused-failed = Nie udało się uśpić urządzenia { $device }
# A short message; $name is the file’s.
report-saved = Zapisano raport: { $name }
report-failed = Nie udało się utworzyć raportu
report-saved-title = Raport zapisany
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = Aby go wysłać, zeskanuj kod lub otwórz:
# $path is the report’s file.
report-send-attach = Dołącz tam { $path }. Skopiuj go przez Transfer Wi-Fi → Pliki → Raporty albo przez USB. Tytuły książek zostały usunięte, ale to, co się tam opublikuje, może przeczytać każdy.
screenshot-in =
    { $count ->
        [one] Zrzut ekranu za { $count } sekundę
        [few] Zrzut ekranu za { $count } sekundy
       *[many] Zrzut ekranu za { $count } sekund
    }
screenshot-still-saving = Poprzedni zrzut jest jeszcze zapisywany
screenshot-save-failed = Nie udało się zapisać zrzutu ekranu
screenshot-saved = Zapisano zrzut ekranu: { $name }
screenshot-no-space = Za mało miejsca na zrzut ekranu
screenshot-frozen = Nie można zapisać podczas restartu
toast-save-auto-rotate-failed = Nie udało się zapisać autoobracania
toast-save-auto-brightness-failed = Nie udało się zapisać automatycznej jasności
toast-auto-brightness-refused = Kindle nie włączył automatycznej jasności
toast-save-dark-mode-failed = Nie udało się zapisać trybu ciemnego
toast-save-page-animation-failed = Nie udało się zapisać animacji stron
toast-save-page-buttons-failed = Nie udało się zapisać przycisków stron
toast-save-page-taps-failed = Nie udało się zapisać stukania w stronę
# Taps on the page of a book were turned off.
toast-only-swipes = Teraz tylko przesuwanie. Menu: przesuń w górę.
toast-save-swipe-flashes-failed = Nie udało się zapisać odświeżania bez błysku
toast-save-deep-blacks-failed = Nie udało się zapisać głębszej czerni
toast-save-orientation-failed = Nie udało się zapisać orientacji
toast-creating-report = Tworzenie raportu…
toast-sync-setup-first = Najpierw skonfiguruj synchronizację w Ustawieniach
toast-syncing = Synchronizacja…
# A short message after sync.
toast-synced = Zsynchronizowano
untested-title = Ten { $device } nie był jeszcze testowany
untested-message-place = Model { $model } nie był jeszcze testowany. Jeśli coś wygląda źle: Ustawienia → Ogólne → Pomoc → Zgłoś problem.
# A page of Settings for developers.
developer-title = Dla programistów
developer-keep-awake = Nie usypiaj
developer-keep-awake-note = { $device } nie uśpi się sam aż do restartu. Przycisk zasilania i okładka usypiająca w tym czasie nie działają.
developer-keep-awake-error = Nie udało się zmienić „Nie usypiaj”

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Odśwież
tile-transfer = Transfer Wi-Fi
# The same where the tile is narrow.
tile-transfer-short = Transfer
tile-calibre = Calibre
tile-settings = Ustawienia
# Puts the device to sleep.
tile-sleep = Uśpij
# Also a row of Settings, General: closes the app.
tile-exit = Wyjdź
# Saves a problem report.
tile-report = Raport
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Zrzut ekranu
# Opens the page about the device.
tile-about = Informacje
drawer-checking = Sprawdzanie…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Ciemny
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Obróć
# The page slides when it is turned.
drawer-tile-animation = Animacja
# The two page buttons change places.
drawer-tile-swap-keys = Zamiana przycisków
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Stukanie
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Bez błysku
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Głęboka czerń
# A button: syncs the place with other devices now.
drawer-tile-sync = Synchronizuj
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Auto
# The title of the choice that Rotate opens.
drawer-rotation = Obrót
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Pionowo
rotation-upside-down = Do góry nogami
rotation-left-up = Lewa u góry
rotation-right-up = Prawa u góry
rotation-left-up-note = Lewa u góry: lewa strona urządzenia { $device } jest na górze.
rotation-auto-rotate = Autoobracanie
# A key of the keyboard: starts the search. One word.
keyboard-search = Szukaj
keyboard-languages-heading = Języki klawisza z globusem
# The page of a list: “2 of 5”.
pager-counter = { $current } z { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = Nie udało się wyświetlić tego tekstu: { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Wstecz
# The title of a book’s table of contents.
contents-title = Spis treści
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Przypisy dolne i końcowe
contents-notes-out = Nie wliczaj
# In place of the list.
contents-loading = Wczytywanie spisu treści…
contents-empty = Ta książka nie ma spisu treści
contents-count-in = Wliczaj do postępu
contents-leave-out = Nie wliczaj do postępu
contents-entry-pages =
    { $count ->
        [one] { $count } strona
        [few] { $count } strony
       *[many] { $count } stron
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Przejdź tam
footnote-empty = Ten przypis nie ma tekstu.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Przytnij marginesy
page-view-contrast = Kontrast
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Pokaż
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Strona
page-view-width = Szerokość
page-view-columns = Kolumny
page-view-grid = Ćwiartki
page-view-panels = Kadry
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = Od prawej do lewej

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = Pamięć { $device }
folder-add-action = Dodaj ten folder
folder-use-instead = Zamień na ten folder
folder-overridden = Foldery biblioteki określa VERSO_BOOKS.
folder-library-add-note = Książki z tego folderu i jego podfolderów pojawią się w bibliotece.
folder-library-narrow-note = Biblioteka pokaże tylko ten folder zamiast { $outer }.
folder-library-already = Ten folder jest już w bibliotece.
# A short message; $name is a folder.
folder-added = Dodano { $name }
folder-library-uses = Biblioteka używa teraz: { $name }
folder-save-library-error = Nie udało się zapisać folderów biblioteki
folder-open-error = Nie udało się otworzyć tego folderu.
# A button: goes to the folder this one is in.
folder-up-to = W górę: { $folder }
# In place of the list.
folder-no-subfolders = Brak podfolderów
folder-choice-no-books = Na urządzeniu { $device } nie ma jeszcze książek. Obsługiwane są EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, komiksy i Markdown, ale nie książki z DRM. Prześlij kilka przez Wi-Fi z komputera lub telefonu.
folder-choice-loose-cap = Ponad 1000 książek leży bezpośrednio w pamięci urządzenia { $device }, poza folderami, więc ich nie widać. Przenieś je do folderu przez USB lub przez Pliki w Transferze Wi-Fi.
folder-choice-loose =
    { $count ->
        [one] { $count } książka leży bezpośrednio w pamięci urządzenia { $device }, poza folderami, więc jej nie widać. Przenieś ją do folderu przez USB lub przez Pliki w Transferze Wi-Fi.
        [few] { $count } książki leżą bezpośrednio w pamięci urządzenia { $device }, poza folderami, więc ich nie widać. Przenieś je do folderu przez USB lub przez Pliki w Transferze Wi-Fi.
       *[many] { $count } książek leży bezpośrednio w pamięci urządzenia { $device }, poza folderami, więc ich nie widać. Przenieś je do folderu przez USB lub przez Pliki w Transferze Wi-Fi.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = Brak książek
folder-choice-cap-books = Ponad 1000 książek
folder-choice-books-count =
    { $count ->
        [one] { $count } książka
        [few] { $count } książki
       *[many] { $count } książek
    }
folder-choice-looking = Szukanie książek na urządzeniu { $device }…
folder-choice-inside-chosen = Jest w wybranym folderze { $folder }
folder-choice-keep-one = Zostaw co najmniej jeden folder
dict-folder-verso-always = To folder słowników aplikacji, który jest zawsze uwzględniany.
dict-folder-already = Jest już w folderach słowników jako „{ $name }”.
dict-folder-max =
    { $max ->
        [one] Można przeszukiwać najwyżej { $max } folder. Najpierw usuń jeden.
        [few] Można przeszukiwać najwyżej { $max } foldery. Najpierw usuń jeden.
       *[many] Można przeszukiwać najwyżej { $max } folderów. Najpierw usuń jeden.
    }
dict-folder-search-note = Zostaną znalezione słowniki StarDict z tego folderu i jego podfolderów.
dict-folder-already-simple = Jest już w folderach słowników.
dict-folder-save-error = Nie udało się zapisać folderów słowników
# The title of a page: the folders with dictionaries.
dict-folders-title = Foldery słowników
dict-folders-add-koreader = Dodaj folder KOReadera
# A button: reads the folders once more.
dict-folders-look-again = Szukaj ponownie
dict-folders-add-search = Dodaj folder słowników
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Pobrane
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = Brak słowników
dict-folders-count =
    { $count ->
        [one] { $count } słownik
        [few] { $count } słowniki
       *[many] { $count } słowników
    }
dict-folders-not-installed = Nie zainstalowano
dict-folders-not-found = Nie znaleziono
dict-folders-unreadable = Nie wszystko odczytano · { $count }
dict-folders-limit = Za dużo plików · { $count }
dict-folders-always-included = Zawsze uwzględniany · { $status }
dict-folders-limit-detail = Przeszukiwanie zatrzymało się tutaj, więc może brakować niektórych słowników.
dict-folders-verso-detail = Ten folder jest zawsze przeszukiwany. Skopiuj tu słowniki StarDict, do dowolnego podfolderu.
dict-folders-config-error = Nie udało się odczytać ustawień folderów słowników, więc przeszukiwany jest tylko folder aplikacji. Dodanie folderu je zastąpi. { $error }
dict-folders-note = Przeszukiwane są te foldery i ich podfoldery. Usunięcie folderu z listy niczego nie kasuje. Stuknij folder, aby zobaczyć szczegóły.
# A short message; $name is a folder.
dict-folder-removed = Usunięto { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = Nie udało się odczytać danych KOReadera.
ko-import-failed = Nie udało się niczego skopiować z KOReadera.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }. Potem zapis się nie powiódł: { $error }.

    Skopiuj ponownie, aby przenieść resztę.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = Niczego nie skopiowano z KOReadera
ko-import-done-progress =
    { $count ->
        [one] Skopiowano postęp z KOReadera dla { $count } książki
        [few] Skopiowano postęp z KOReadera dla { $count } książek
       *[many] Skopiowano postęp z KOReadera dla { $count } książek
    }
ko-import-done-highlights =
    { $count ->
        [one] Skopiowano wyróżnienia z KOReadera dla { $count } książki
        [few] Skopiowano wyróżnienia z KOReadera dla { $count } książek
       *[many] Skopiowano wyróżnienia z KOReadera dla { $count } książek
    }
ko-import-done-both =
    Skopiowano z KOReadera: { $progress ->
        [one] postęp dla { $progress } książki
        [few] postęp dla { $progress } książek
       *[many] postęp dla { $progress } książek
    }, { $highlights ->
        [one] wyróżnienia dla { $highlights } książki
        [few] wyróżnienia dla { $highlights } książek
       *[many] wyróżnienia dla { $highlights } książek
    }
ko-import-partial-progress =
    { $total ->
        [one] Skopiowano postęp dla { $done } z { $total } książki
        [few] Skopiowano postęp dla { $done } z { $total } książek
       *[many] Skopiowano postęp dla { $done } z { $total } książek
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] Skopiowano wyróżnienia dla { $highlights-done } z { $highlights-total } książki
        [few] Skopiowano wyróżnienia dla { $highlights-done } z { $highlights-total } książek
       *[many] Skopiowano wyróżnienia dla { $highlights-done } z { $highlights-total } książek
    }
ko-import-partial-both =
    Skopiowano { $total ->
        [one] postęp dla { $done } z { $total } książki
        [few] postęp dla { $done } z { $total } książek
       *[many] postęp dla { $done } z { $total } książek
    } i { $highlights-total ->
        [one] wyróżnienia dla { $highlights-done } z { $highlights-total } książki
        [few] wyróżnienia dla { $highlights-done } z { $highlights-total } książek
       *[many] wyróżnienia dla { $highlights-done } z { $highlights-total } książek
    }
ko-import-empty = Nie znaleziono postępu ani wyróżnień z KOReadera.
ko-import-empty-copy = KOReader trzyma je obok każdej książki. Skopiuj jego foldery razem z książkami.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } wyróżnienie
        [few] { $count } wyróżnienia
       *[many] { $count } wyróżnień
    }
ko-import-note-count =
    { $count ->
        [one] { $count } notatka
        [few] { $count } notatki
       *[many] { $count } notatek
    }
ko-import-bm-count =
    { $count ->
        [one] { $count } zakładka
        [few] { $count } zakładki
       *[many] { $count } zakładek
    }
ko-import-unreadable =
    { $count ->
        [one] Nie udało się odczytać { $count } książki: { $names }
        [few] Nie udało się odczytać { $count } książek: { $names }
       *[many] Nie udało się odczytać { $count } książek: { $names }
    }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] Nie udało się odczytać { $count } książki. Między innymi: { $names }
        [few] Nie udało się odczytać { $count } książek. Między innymi: { $names }
       *[many] Nie udało się odczytać { $count } książek. Między innymi: { $names }
    }
ko-import-note-up-to-date = Nie ma czego kopiować: wszystko już tu jest.
am-import-read-failed = Nie udało się odczytać danych czytnika Amazona.
am-import-failed = Nie udało się niczego skopiować z czytnika Amazona.
am-import-done-none = Niczego nie skopiowano z czytnika Amazona
am-import-done-progress =
    { $count ->
        [one] Skopiowano postęp z czytnika Amazona dla { $count } książki
        [few] Skopiowano postęp z czytnika Amazona dla { $count } książek
       *[many] Skopiowano postęp z czytnika Amazona dla { $count } książek
    }
am-import-empty = Nie znaleziono postępu z czytnika Amazona.
am-import-empty-note = Czytnik Amazona pamięta miejsce w każdej otwartej w nim książce KFX, AZW3 i MOBI. Książki chronione i tak pokazują postęp.
am-import-note = Tylko miejsce w każdej książce. Wyróżnienia i notatki zostają w czytniku Amazona.

## Updates, Rollback & What’s New

update-blocked = Uruchom aplikację normalnie, aby instalować aktualizacje.
# A button: installs the update.
update-action = Aktualizuj
# A button: closes the question.
update-later = Później
# The question before an update, and the line under it for a download.
update-question-title = Zaktualizować { -app-name } do { $version }?
update-question-size = Do pobrania: { $size }.
update-no-notes = Brak opisu tego wydania.
update-file-parts = Zainstaluje też: { $names }
# $files is a list of file names.
update-file-blocked = Obok pliku zip brakuje plików: { $files }. Najpierw je tam skopiuj albo usuń ten dodatek w Dodatkach.
# The title of a page: optional parts of the app.
downloads-title = Dodatki
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = Instalowanie: { $name }
update-removing-module = Usuwanie: { $name }
update-refused-title = Nie udało się zrestartować
update-refused-body = Nie udało się zapisać stanu czytania, więc nie było restartu. Aktualizacja jest pobrana i zainstaluje się przy następnej próbie.
update-preparing = Przygotowywanie…
update-restarts-soon = Za chwilę nastąpi restart.
# A title: the app is being updated.
update-to-version = Aktualizacja do { $version }
update-note-unchanged = Niczego nie zmieniono: nadal zainstalowana jest wersja { $version }.
go-back-title = Wrócić do { -app-name } { $version }?
# A button: goes back to the older version.
go-back-confirm = Wróć
go-back-message = Aplikacja uruchomi się ponownie w wersji { $previous } i nie zaproponuje już { $current }. Książki, ustawienia i miejsca zostaną bez zmian.
go-back-going = Powrót…
# A button: keeps the newer version.
go-back-stay = Zostań przy { $version }
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = Zatrzymała się z błędem { $code } podczas uruchamiania.
rollback-reason-abort = Zatrzymał ją błąd wewnętrzny podczas uruchamiania.
rollback-reason-signal = Uległa awarii podczas uruchamiania (sygnał { $signal }).
rollback-reason-hang = Nie otworzyła się w ciągu dwóch minut.
rollback-reason-interrupted = Uruchamianie zostało dwa razy przerwane, na przykład restartem.
rollback-reason-install = Nie udało się umieścić jej plików na miejscu.
rollback-reason-other = Program uruchamiający podał powód: „{ $reason }”.
rollback-download-undone = Dodatek wycofany
rollback-module-asked = Zmiana w dodatkach została cofnięta zgodnie z życzeniem.
rollback-module-undone = Po zmianie dodatków aplikacja się nie uruchomiła, więc zmianę cofnięto.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = Nadal zainstalowana jest wersja { $version }.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Powrót do poprzedniej wersji
rollback-title-version = Powrót do { -app-name } { $version }
rollback-asked = Aplikacja wróciła do wersji { $version } zgodnie z życzeniem.
# The same where its number isn’t known.
rollback-asked-previous = Aplikacja wróciła do poprzedniej wersji zgodnie z życzeniem.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = Nie zaproponuje już wersji { $version }.

## News on Home

# A report of the crash waits to be sent.
news-crash = Aplikacja sama się zamknęła
news-crash-line = Zapisano raport
# $place is a folder on the device.
news-crash-text = Raport jest na urządzeniu { $device }, w folderze { $place }. Aby go wysłać, skopiuj go przez Wi-Fi.
# Under “Back to version …” on Home: why.
news-back-asked = Zgodnie z życzeniem
news-back-download = Aplikacja nie uruchomiła się po zmianie
news-back-failed-version = Wersja { $version } się nie uruchomiła
# The same where its number isn’t known.
news-back-failed-new = Nowa wersja się nie uruchomiła
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = Wersja { $version } się nie uruchomiła.
# The same where its number isn’t known.
rollback-failed-new = Nowa wersja się nie uruchomiła.
news-back-not-again = Nie będzie już proponowana.
news-updated = Zaktualizowano do wersji { $version }
news-updated-line = Zobacz, co nowego
news-untested-line = Co zrobić, gdy coś wygląda źle
news-update = Wersja { $version } jest gotowa
news-update-line = Co nowego i aktualizacja
news-update-from-file = Z pliku

## Work That Takes a While

# A button: stops the work.
progress-stop = Zatrzymaj
update-getting = Pobieranie { -app-name } { $version }
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } z { $total }. Potem nastąpi restart.
update-waits-for-check = Czekanie na sprawdzenie…
update-checking = Sprawdzanie plików…
import-looking = Szukanie…
import-looked =
    { $total ->
        [one] Sprawdzono { $done } z { $total } książki
        [few] Sprawdzono { $done } z { $total } książek
       *[many] Sprawdzono { $done } z { $total } książek
    }
import-books-done =
    { $total ->
        [one] { $done } z { $total } książki
        [few] { $done } z { $total } książek
       *[many] { $done } z { $total } książek
    }
import-highlights-done =
    { $total ->
        [one] Wyróżnienia: { $done } z { $total } książki
        [few] Wyróżnienia: { $done } z { $total } książek
       *[many] Wyróżnienia: { $done } z { $total } książek
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } książka z nowszym miejscem
        [few] { $count } książki z nowszym miejscem
       *[many] { $count } książek z nowszym miejscem
    }
import-finished =
    { $count ->
        [one] { $count } ukończona książka
        [few] { $count } ukończone książki
       *[many] { $count } ukończonych książek
    }
import-given-up =
    { $count ->
        [one] { $count } porzucona książka
        [few] { $count } porzucone książki
       *[many] { $count } porzuconych książek
    }
import-open-skipped =
    { $count ->
        [one] { $count } książka jest otwarta i zostanie pominięta
        [few] { $count } książki są otwarte i zostaną pominięte
       *[many] { $count } książek jest otwartych i zostanie pominiętych
    }
import-one-way = Pliki KOReadera się nie zmienią.
# A button: copies the places and highlights here.
import-bring-over = Skopiuj
# A button: closes the question.
import-not-now = Nie teraz
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Przeniesiono { $done } z { $total }
stopped-deleted = Usunięto { $done } z { $total }
stopped-marked-finished = Oznaczono jako ukończone: { $done } z { $total }
stopped-marked-unfinished = Oznaczono jako nieukończone: { $done } z { $total }
stopped-move-one = Nie udało się przenieść „{ $name }”. Nadal jest tam, gdzie poprzednio.
stopped-move-two = Nie udało się przenieść „{ $name }”, więc przenoszenie przerwano. „{ $name }” i „{ $other }” są nadal tam, gdzie poprzednio.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] Nie udało się przenieść „{ $name }”, więc przenoszenie przerwano. Ten element i jeszcze { $count } są nadal tam, gdzie poprzednio.
        [few] Nie udało się przenieść „{ $name }”, więc przenoszenie przerwano. Ten element i jeszcze { $count } są nadal tam, gdzie poprzednio.
       *[many] Nie udało się przenieść „{ $name }”, więc przenoszenie przerwano. Ten element i jeszcze { $count } są nadal tam, gdzie poprzednio.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = „{ $name }” jest teraz w folderze „{ $folder }”, ale nie udało się przenieść wszystkich danych KOReadera, więc przenoszenie przerwano.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] Jeszcze { $count } element jest tam, gdzie poprzednio.
        [few] Jeszcze { $count } elementy są tam, gdzie poprzednio.
       *[many] Jeszcze { $count } elementów jest tam, gdzie poprzednio.
    }
stopped-delete-one = Nie udało się usunąć „{ $name }”. Nadal tam jest.
stopped-delete-two = Nie udało się usunąć „{ $name }” i „{ $other }”. Nadal tam są.
stopped-delete-more =
    { $count ->
        [one] Nie udało się usunąć „{ $name }” i jeszcze { $count } elementu. Nadal tam są.
        [few] Nie udało się usunąć „{ $name }” i jeszcze { $count } elementów. Nadal tam są.
       *[many] Nie udało się usunąć „{ $name }” i jeszcze { $count } elementów. Nadal tam są.
    }
stopped-mark-one = Nie udało się oznaczyć „{ $name }”. Status pozostaje bez zmian.
stopped-mark-two = Nie udało się oznaczyć „{ $name }”, więc oznaczanie przerwano. Status „{ $name }” i „{ $other }” pozostaje bez zmian.
stopped-mark-more =
    { $count ->
        [one] Nie udało się oznaczyć „{ $name }”, więc oznaczanie przerwano. Status tej książki i jeszcze { $count } pozostaje bez zmian.
        [few] Nie udało się oznaczyć „{ $name }”, więc oznaczanie przerwano. Status tej książki i jeszcze { $count } pozostaje bez zmian.
       *[many] Nie udało się oznaczyć „{ $name }”, więc oznaczanie przerwano. Status tej książki i jeszcze { $count } pozostaje bez zmian.
    }
stopped-skipped =
    { $count ->
        [one] Pominięto { $count }.
        [few] Pominięto { $count }.
       *[many] Pominięto { $count }.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] Usunięto { $count } książkę ze środka.
        [few] Usunięto { $count } książki ze środka.
       *[many] Usunięto { $count } książek ze środka.
    }
stopped-sidecars =
    { $count ->
        [one] Zostały dane KOReadera { $count } usuniętej książki.
        [few] Zostały dane KOReadera { $count } usuniętych książek.
       *[many] Zostały dane KOReadera { $count } usuniętych książek.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Szukaj w ustawieniach
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Brak pasujących ustawień
# A short message over any page of Settings.
settings-save-error = Nie udało się zapisać ustawienia
settings-page-about = O urządzeniu { $device }
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Czytanie
settings-page-library = Biblioteka
settings-page-help = Pomoc
settings-page-gestures = Gesty
settings-page-advanced = Zaawansowane
settings-page-dark-mode = Tryb ciemny
settings-page-sleep-picture = Obraz uśpienia
settings-page-language = Język
settings-page-library-folders = Foldery
# What the page Home of the app shows.
settings-page-home = Główna
# How the covers of books look.
settings-page-covers = Okładki
settings-page-text = Tekst
settings-page-page-layout = Układ strony
settings-page-text-files = Pliki tekstowe
settings-page-interface-font = Czcionka interfejsu
interface-font-note = Dla menu i przycisków, nie dla książek.
settings-page-sync-server = Serwer
settings-page-catalogs = Katalogi
# A row and a title; its value is the folder.
settings-page-catalog-folder = Folder zapisu książek
settings-page-calibre = calibre
settings-page-calibre-folder = Folder zapisu książek
settings-page-screen = Ekran
settings-page-sync = Synchro
settings-page-general = Ogólne
settings-page-highlights-marks = Wyróżnienia i znaczniki
settings-page-tapping = Stukanie w stronę
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Odświeżanie strony
# Which hand holds the device.
settings-page-hand = Ręka
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Języki klawiatury
settings-page-prepare = Przygotowanie książek
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Opcje czytania
settings-head-library = Opcje biblioteki
settings-head-screen = Opcje ekranu
settings-head-sync = Opcje synchronizacji
settings-head-general = Opcje ogólne
# Rows of Settings.
settings-row-calibre = calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Telefon i inne czytniki
settings-row-quick-settings = Szybkie ustawienia
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = Z przeglądarki
settings-value-calibre = Z calibre na komputerze
settings-kw-rotation = orientacja, obrót, obracanie, poziomo, pionowo, autoobracanie, rotacja
settings-kw-hand = leworęczny, praworęczny, jedna ręka, jedną ręką, strona, panel, strefy stuknięć
# A row and a title.
settings-short-updates = Aktualizacje
settings-kw-display = ekran, wyświetlacz, wyświetlanie, orientacja, interfejs
settings-kw-library = książki, lokalizacja, foldery, foldery biblioteki, dodaj folder
settings-kw-lookup = sprawdzanie słów, definicje, słowniki, tłumaczenie, tłumacz, zarządzanie słownikami, stardict, słowa
settings-kw-wifi = wifi, bezprzewodowa, sieć, internet, transfer, przesyłanie
settings-kw-updates = wersja, aktualizacja, update, uaktualnienie, pobieranie
settings-kw-downloads = pobieranie, do pobrania, czcionki, formy słów, instalacja, usuwanie
settings-kw-help = wsparcie, pomoc techniczna, błąd, raport
settings-kw-gestures = dotyk, przesuwanie, stuknięcie, przytrzymanie, jak, menu, obsługa
settings-kw-dark-mode = noc, nocny, odwrócone kolory, inwersja, ciemny, dark mode, ghosting, powidoki
settings-kw-sleep-picture = wygaszacz, tapeta, obraz, zdjęcie, wybrany, stały, jeden
settings-kw-language = język, language, angielski, polski, interfejs
settings-kw-translate = deepl, google, tłumacz, tłumaczenie
settings-kw-top-drawer = kafelki, szybkie ustawienia, panel, górny panel, skróty
settings-kw-home = ekran główny, ostatnie, statystyki, statystyki czytania, czytaj
settings-kw-covers = miniatury, etykiety, rozciąganie, proporcje, marginesy, paski postępu, podgląd folderów, czytane, procent, kropki
settings-kw-keyboard-layouts = pisanie, język, klawiatura, układ klawiatury, układy, angielski, niemiecki, hiszpański, duński, norweski, szwedzki, rosyjski, ukraiński, arabski, hebrajski
settings-kw-text = czcionka, font, krój pisma, rozmiar, grubość, pogrubienie, interlinia, odstęp między wierszami, odstęp między słowami, kontrast, wyrównanie, justowanie, akapity, wcięcie, dzielenie wyrazów, style książki, css, typografia, zachowaj z książki
settings-kw-page-layout = marginesy, paski, górny pasek, dolny pasek, nagłówek, stopka, linia postępu, znaczniki rozdziałów, pasek stanu, dwie strony, poziomo, jeszcze jeden wiersz
settings-kw-pages = numery stron, strona książki, wydawca, prawdziwe strony, numeracja, przypisy, strony, znaki, litery
settings-kw-tap-zones = dotyk, przewracanie stron, leworęczny, połowy, zakładka, rtl, arabski, hebrajski, od prawej do lewej, strefy stuknięć, stukanie, tylko przesuwanie, przypadkiem, niechcący
settings-kw-highlights = podkreślenie, przekreślenie, wyróżnienia, zaznaczenia, kolor, znacznik czytania, zakładka
settings-kw-text-files = txt, zwykły tekst, readme, licencja, małe
settings-kw-interface-font = krój pisma, font, interfejs, menu, inter, wygląd, język
settings-kw-server-settings = synchronizacja, sync, synchro, ustawienia serwera, bookorbit, koreader, crosspoint, serwer, kosync, pozycja, synchronizacja postępu, amazon, telefon, czytnik
settings-kw-sync-server = synchronizacja, sync, bookorbit, koreader, crosspoint, kosync, adres, login, hasło, szczegóły, tytuł, metadane
settings-kw-refresh = ghosting, powidoki, cienie, błysk, mignięcie, odświeżanie, e-ink, pełne odświeżanie, odświeżanie stron książek, odświeżanie menu i biblioteki
settings-kw-catalogs = opds, calibre, pobieranie książek
settings-kw-catalog-folder = pobrane, folder pobierania, gdzie trafiają książki
settings-kw-calibre = calibre, urządzenie bezprzewodowe, wyślij na urządzenie, komputer
settings-kw-calibre-folder = calibre, gdzie trafiają książki
settings-kw-about = urządzenie, system, model, pamięć, ram, miejsce, procesor, cpu, firmware, czas działania, ip, adres, sieć, monitor, wersja

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Model
about-firmware = Firmware
# How long the device has been on.
about-running-for = Czas działania
about-running-under-minute = Mniej niż minuta
# Two of these stand together: “1 day 17 hours”.
about-running-minutes =
    { $count ->
        [one] { $count } minuta
        [few] { $count } minuty
       *[many] { $count } minut
    }
about-running-hours =
    { $count ->
        [one] { $count } godzina
        [few] { $count } godziny
       *[many] { $count } godzin
    }
about-running-days =
    { $count ->
        [one] { $count } dzień
        [few] { $count } dni
       *[many] { $count } dni
    }
about-ip-address = Adres IP
about-not-connected = Brak połączenia
# A size: “256 MB”.
about-mib = { $value } MB
about-memory-and-storage = Pamięć i miejsce
about-free-memory = Wolna pamięć
about-used-by-verso = Zajęte przez aplikację
about-free-storage = Wolne miejsce
# Free memory or storage, of all there is.
about-free-mb = { $free } z { $total } MB
about-free-mb-est = { $free } z { $total } MB (szac.)
about-free-gb = { $free } z { $total } GB
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Procesor, łącznie
about-cpu-verso = Procesor, aplikacja
# A switch: the numbers follow while the page is open.
about-keep-measuring = Mierz na bieżąco
about-kw-interval = na żywo, interwał, pomiar, odświeżanie

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Najlepsze
letters-normal = Normalne
# A row and a title: how the letters are drawn.
advanced-letters = Rysowanie liter
advanced-note = Opcje techniczne. Bez nich też wszystko działa dobrze.
letters-fast = Szybkie
letters-best-note = Litery takie jak f oraz i łączą się, jak w druku. Najwolniejsze otwieranie.
letters-normal-note = Prawie ten sam wygląd, szybsze otwieranie. Dobry wybór w razie wątpliwości.
letters-fast-note = Najszybsze otwieranie, ale odstępy między literami bywają nierówne.
shaping-next-book = Od następnej otwartej książki.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Wisząca interpunkcja
advanced-hanging-line = Przecinki i kropki lekko wystają, więc brzeg tekstu wygląda równo.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Automatycznie
advanced-prelayout-charging = Tylko przy ładowaniu
# Books are never prepared ahead.
advanced-prelayout-off = Wył.
advanced-prepare-note = Następne książki otwierają się szybciej. Zużywa trochę baterii.
advanced-kw-prelayout = bateria, ładowanie, przygotowanie książek, pamięć podręczna, cache, wydajność, w tle
general-ask-exit = Pytaj przed wyjściem
general-kw-exit = zakończ, zamknij, wyjście, wyjdź
# The hand that holds the device, or the side its panels open on.
hand-left = Lewa
hand-right = Prawa
hand-note = Po tej stronie otwierają się panele, a strefy stuknięć się dopasują.
hand-note-panels = Panele otwierają się po tej stronie.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Zatrzymaj Sklep Kindle
advanced-kindle-store-line = Zwalnia trochę pamięci. Po wyjściu Sklep znów działa.
# A heading over options for developers.
advanced-developer = Dla programistów
advanced-kw-shaping = ligatury, pismo, czcionki, freetype, harfbuzz, kształtowanie tekstu, litery, łączone litery
advanced-kw-hanging = typografia, margines, wisząca interpunkcja
advanced-kw-confirm-exit = zakończ, zamknij, ssh, potwierdzenie wyjścia, wyjście
advanced-kw-kindle-store = pamięć, ram, amazon, sklep, usługi
advanced-kw-developer = debug, debugowanie, deweloper, programista

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Średnio
dark-use = Włącz tryb ciemny
# The value of the row Dark mode.
dark-mode-on = Wł.
dark-mode-off = Wył.
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Co ile stron odświeżać
# A tile under dark-clear-label.
dark-refresh-as-light = Jak w jasnym
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Nigdy
dark-chapter-flash-search = Błysk na początku rozdziału w trybie ciemnym
dark-pictures = Obrazy i okładki
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = Mniej
dark-cleaner = Czyściej
dark-flashes = Błyski w trybie ciemnym
dark-flashes-note = „Mniej” zostawia więcej cieni. „Czyściej” błyska częściej.
dark-kw-flashes = ghosting, powidoki, cienie, mniej błysków, błysk, mignięcie
dark-clear-search = Odświeżanie strony w trybie ciemnym
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Tylko obraz
dark-chapter-tile = Błysk na początku rozdziału
dark-pictures-no-flash = Bez błysku
dark-pictures-screen = Cały ekran
dark-pictures-search = Obrazy i okładki w trybie ciemnym
dark-kw-use = noc, nocny, dark mode
dark-kw-refresh = ghosting, powidoki, błysk, pełne odświeżanie, pełne odświeżanie w trybie ciemnym
dark-kw-pictures = błysk, mignięcie, obrazy, zdjęcia
# A label: how the page is turned.
display-orientation = Orientacja
display-auto-rotate-note = „Pionowo” i „Poziomo” zachowują ten układ i tylko odwracają go do góry nogami.
display-refresh-every-page = Co stronę
refresh-fast-turns = Szybkie przewracanie
refresh-clear-note = Na e-papierze mogą zostawać lekkie cienie poprzednich stron. Usuwa je krótki błysk.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = W książkach: co ile stron
refresh-books-search = Odświeżanie strony w książkach
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = Na listach i w menu: co ile stron
refresh-lists-search = Odświeżanie strony na listach i w menu
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Nigdy
refresh-swipe-tile = Przesuwanie zamiast błysku (eksperyment)
refresh-swipe-search = Przesuwanie zamiast błysku
refresh-every-pages =
    { $count ->
        [one] Co stronę
        [few] Co { $count } strony
       *[many] Co { $count } stron
    }
refresh-kw-swipe-flashes = przesuwanie, animacja, błysk, mignięcie, ghosting, powidoki, pełne odświeżanie, bez błysku
refresh-kw-fast-turns = szybkość, prędkość, szybko, kartkowanie, wolno, ghosting, błysk
display-page-animation = Animacja przewracania
display-page-animation-note = Nowa strona się wsuwa.
advanced-sharper = Ostrzejsze litery
advanced-sharper-note = Niektóre czcionki są wyraźniejsze, a inne gorsze.
display-kw-hinting = ostre, ostrość, wyraźne, piksele, siatka, glify, hinting
display-kw-orientation = obrót, obróć, poziomo, pionowo
display-kw-auto-rotate = czujnik, orientacja, pionowo, poziomo, blokada, obracanie
display-kw-flash = ghosting, powidoki, błysk, pełne odświeżanie, strony książek, menu
display-kw-animation = animacja, przesuwanie, przewracanie stron
interface-font-not-found = Nie znaleziono { $font }, użyto Inter
interface-deep-blacks = Głębsza czerń na obrazach
interface-deep-blacks-note = Okładki i obrazy są mniej szare.
interface-kw-deep-blacks = kontrast, ciemne, szare, wyblakłe, okładki, komiksy, manga, obrazy
keyboard-kw-layout = klawiatura, układ, język
keyboard-languages-note = Można włączyć kilka. Przełącza je klawisz z globusem.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } kafelek
        [few] { $count } kafelki
       *[many] { $count } kafelków
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Stuknij kafelek, aby zobaczyć, co robi.
drawer-edit-drag = Przeciągnij, aby przenieść.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = W samym panelu przytrzymaj kafelek, aby otworzyć jego ustawienia.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Dodaj
drawer-edit-take-out = Wyjmij
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Zawsze w panelu
drawer-edit-full = Najwyżej 12. Najpierw wyjmij jeden.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Poza panelem
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Włącza i wyłącza Wi-Fi.
drawer-about-bluetooth = Włącza i wyłącza. Parowanie jest w ustawieniach urządzenia { $device }.
drawer-about-dark = Biały tekst na czarnym tle. Okładki i obrazy bez zmian.
drawer-about-rotate = Obraca ekran na bok lub do góry nogami.
drawer-about-refresh = Jeden błysk ekranu usuwa cienie.
drawer-about-transfer = Przesyłanie książek z telefonu lub komputera przez Wi-Fi.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Wył.: na stronie działa tylko przesuwanie.
drawer-about-exit = Wraca do zwykłych ekranów urządzenia { $device }.
drawer-about-settings = Otwiera pełne ustawienia.
drawer-about-sleep = Usypia { $device }, jak przycisk zasilania.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Wysyła teraz bieżącą stronę na inne urządzenia.
drawer-about-calibre = Łączy z calibre na komputerze.
# When the page is turned.
drawer-about-animation = Nowa strona się wsuwa.
# When the screen is cleared.
drawer-about-slide-flash = Przesuwa stronę zamiast błysku. Eksperyment.
drawer-about-deep-blacks = Okładki i obrazy są mniej szare.
drawer-about-screenshot = Po 5 sekundach zapisuje obraz ekranu.
drawer-about-report = Zapisuje na urządzeniu { $device } raport o problemie. Niczego nie wysyła.
# The model of the device.
drawer-about-about = Pokazuje model, pamięć i wolne miejsce.
drawer-about-ssh = Dla zaawansowanych: sterowanie urządzeniem { $device } z komputera.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = Dwa przyciski stron zamieniają się miejscami.
help-report = Zgłoś problem
help-report-sends = Zapisuje raport i pokazuje, gdzie go wysłać
help-creating-report = Tworzenie raportu…
# Opens the user guide.
help-open-guide = Instrukcja
help-guide-unread = Nie udało się odczytać instrukcji. Ponowna instalacja aplikacji ją przywróci.
help-kw-guide = podręcznik, poradnik, instrukcja, manual
help-run-setup = Powtórz konfigurację
help-setup-about = Ręka, przewracanie stron i książki
help-gestures-line = Co można zrobić palcem w książce
help-kw-setup = pierwsze uruchomienie, powitanie, kreator
help-kw-report = zgłoszenie, raport, błąd, log, opinia, pomoc, wsparcie
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Stos
library-preview-icon = Ikona
library-folders-about = Książki z podfolderów też się pojawią. Wyłączenie folderu ukrywa jego książki, ale zachowuje w nich miejsce.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books }, ukryte
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, w { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = Folder KOReadera, { $books }
library-amazon-books = Książki z Amazona
library-amazon-books-line = Ze Sklepu Kindle. Otwierają się w czytniku Amazona
library-amazon-opening = Otwieranie w czytniku Amazona…
library-amazon-failed = Czytnik Amazona nie otworzył książki.
library-amazon-restart = Aby otwierać książki z Amazona, wyjdź i uruchom aplikację ponownie.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Książki ze sklepu
library-store-books-folder = Książki ze sklepu
library-store-books-note =
    { $count ->
        [one] Ukryto { $count } książkę chronioną przez DRM.
        [few] Ukryto { $count } książki chronione przez DRM.
       *[many] Ukryto { $count } książek chronionych przez DRM.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = numery w serii
library-covers-formats = formaty
# A row and a title.
library-koreader-import = Import z KOReadera
library-amazon-import = Import z czytnika Amazona
library-kw-amazon-books = sklep kindle, kupione, kindle unlimited, wypożyczone, drm, chronione
library-text-files-line = Pokazuje książki .txt. Małe pliki i notatki, takie jak README, pozostają ukryte.
library-kw-store-books = kobo, kepub, drm, chronione, ukryte
library-kw-koreader = postęp, pozycje, koreader, import, wyróżnienia, amazon
library-kw-amazon-import = postęp, pozycje, kindle, amazon, import
library-reset-stats = Wyzeruj statystyki
library-reset-stats-title = Wyzerować wszystkie statystyki?
library-reset-stats-message = Czas czytania, strony i sesje wszystkich książek zostaną usunięte razem z passami i kalendarzem. Daty ukończenia i cel dzienny pozostaną. Tego nie można cofnąć.
library-kw-reset-stats = statystyki, czas czytania, passa, wyczyść, usuń, od nowa, zerowanie statystyk, reset
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Dodaj książki
# The value of the row Catalogs: there are none.
catalog-none = Brak
catalog-count =
    { $count ->
        [one] { $count } katalog
        [few] { $count } katalogi
       *[many] { $count } katalogów
    }
# A button and a title.
catalog-add = Dodaj katalog
catalog-none-note = Katalog to biblioteka w internecie lub w domu. Dodaj go, aby pobierać z niego książki.
# A row; its value is a folder.
catalog-save-to = Folder zapisu książek
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Folder z największą liczbą książek
# The same as a value, with less room.
catalog-folder-default-row = Najwięcej książek
# The value when no folder has books yet.
catalog-folder-auto = Domyślny
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Typ
# A catalog of another kind.
catalog-preset-other = Inny
catalog-name = Nazwa
catalog-name-and-password = Login i hasło
# The value of Name and password: the catalog needs none.
catalog-login-none = Brak
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Brak adresu
catalog-address = Adres
catalog-username = Login
catalog-password = Hasło
# In the empty field, when a password is saved.
catalog-password-keep = Puste pole zachowa zapisane hasło
catalog-test-connection = Sprawdź połączenie
# The value of "Test the connection".
catalog-test-checking = Sprawdzanie…
# What the test found: the catalog answers.
catalog-test-works = Działa
catalog-test-wifi-off = Wi-Fi jest wyłączone. Włącz je i spróbuj ponownie.
catalog-test-login = Błędny login lub hasło
catalog-test-forbidden = Serwer odmówił dostępu do katalogu
catalog-test-not-a-catalog = Pod tym adresem nie ma katalogu OPDS
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = Katalog nie odpowiedział
catalog-no-answer-home = { $host }. Sprawdź, czy komputer jest włączony i w tej samej sieci Wi-Fi.
catalog-no-answer-web = { $host }. Ta sieć może nie mieć dostępu do internetu.
catalog-check-login = { $host }. Sprawdź login i hasło: Ustawienia → Biblioteka → Katalogi.
catalog-test-unreachable = Nie udało się połączyć z serwerem pod tym adresem.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Nie podano
# A button: takes the catalog off the list.
catalog-remove = Usuń
catalog-remove-title = Usunąć ten katalog?
catalog-remove-message = Usunąć „{ $name }”? Pobrane książki zostaną w bibliotece. Tego nie można cofnąć.
catalog-save-failed = Nie udało się zapisać katalogu
catalog-not-encrypted = Ten katalog nie jest szyfrowany: inni w sieci mogą odczytać hasło.
catalog-kw-open = opds, calibre, książki online, pobieranie książek
catalog-kw-add = nowy katalog, opds
catalog-kw-save-to = folder pobierania, pobrane, gdzie trafiają książki
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, rodzaj
catalog-kw-name = nazwa katalogu
catalog-kw-address = adres opds, adres serwera, url
catalog-kw-login = login, nazwa użytkownika, hasło
catalog-kw-test = test połączenia
catalog-kw-remove = usuwanie katalogu
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Dodaj katalog
# In place of the catalog’s list.
catalog-loading = Wczytywanie…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = Szukaj: { $name }
# The title of the page with what a search found.
catalog-search-for = „{ $words }”
catalog-truncated =
    { $limit ->
        [one] Pokazano { $limit } pierwszą pozycję. Dalszy ciąg listy jest na serwerze
        [few] Pokazano { $limit } pierwsze pozycje. Dalszy ciąg listy jest na serwerze
       *[many] Pokazano { $limit } pierwszych pozycji. Dalszy ciąg listy jest na serwerze
    }
catalog-search-failed = Nie udało się uruchomić wyszukiwania w tym katalogu
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Pobierz
catalog-sample = Fragment
catalog-other-files = Inne pliki
# Stops the download of a book.
catalog-book-stop = Stop
# What a catalog says about a book: each stands before its value.
catalog-about-series = Seria
catalog-about-language = Język
catalog-about-subject = Temat
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Pliki
# Under a file’s format, before its size.
catalog-file-best = Najlepszy do czytania
# Little room: not longer than the English.
catalog-file-amazon = Też dla czytnika Amazona
catalog-file-sample = Pierwsze rozdziały
catalog-file-sample-line = Fragment, { $format }
catalog-not-available = Tej książki nie można tu czytać
catalog-book-gone = Tej książki nie ma już w bibliotece
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = W bibliotece
catalog-row-downloading = Pobieranie, { $percent }%
# The download failed.
catalog-row-failed = Nieudane
# The download hasn’t started.
catalog-state-waiting = W kolejce
catalog-state-finishing = Kończenie…
catalog-sheet-error = { $error }
catalog-err-login = Błędny login lub hasło
catalog-err-wifi-off = Włącz Wi-Fi, aby pobrać tę książkę
catalog-err-not-connected = Łączenie z Wi-Fi…
catalog-err-no-connection = Nie udało się połączyć z Wi-Fi
catalog-err-unreachable = Nie udało się połączyć z katalogiem
catalog-err-timeout = Katalog zbyt długo nie odpowiadał
catalog-err-busy = Katalog jest zajęty. Spróbuj ponownie później
catalog-err-status = Odpowiedź serwera: { $code }
catalog-err-forbidden = Serwer odmówił pobrania
catalog-err-not-found = Tej książki nie ma już w katalogu
catalog-err-too-large = Ta książka jest za duża, aby ją pobrać
catalog-err-space = Za mało miejsca na urządzeniu { $device }
catalog-err-live-edited = Dane aplikacji się zmieniły. Pobierz ponownie
catalog-err-unsupported = Nie można odczytać tego formatu
catalog-err-unknown-catalog = Ten katalog nie jest już zapisany
catalog-err-disk = Nie udało się zapisać książki
catalog-web-invalid = Sprawdź nazwę, adres, login i hasło, a potem spróbuj ponownie.
catalog-web-not-found = Ten katalog nie jest już zapisany
catalog-web-save-failed = Nie udało się zapisać katalogu.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = ostatnie książki
# The value when Home shows only the open book.
home-current-only = Tylko bieżąca książka
home-recent-books = Ostatnie książki
home-kw-recent = zacznij czytać, półka, okładki
home-kw-stats = statystyki, czas, passa, karta, statystyki czytania
home-kw-goal = cel, minuty, strony, dni z rzędu, cel dzienny
home-value-stats = statystyki
# A heading and a switch: how long was read today.
home-today = Dzisiejsze czytanie
home-today-search = Dzisiejsze czytanie na Głównej
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Cel dzienny: { $goal }
# A button: deletes the statistics.
home-reset-stats = Wyzeruj statystyki
home-reset-stats-note = Usuwa cały czas czytania i passy. Najpierw pyta.
covers-folder-previews = Podgląd folderów
covers-stretch = Rozciąganie okładek
covers-series-badges = Numery serii na okładkach
covers-kw-previews = miniatury
covers-kw-stretch = proporcje, marginesy, ramki, dopasowanie, rozciągnij
covers-kw-series = etykiety, numer tomu
covers-format-tags = Formaty na książkach
covers-kw-formats = pdf, epub, cbz, fb2, typ pliku, rozszerzenie, etykiety
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Stosy
covers-value-latest = Ostatnio czytana
covers-value-icons = Ikony
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Wygląd folderów
# Its cover stands for the folder.
covers-last-read = Ostatnio czytana
# A heading over what is shown on a cover.
covers-on = Na okładkach
# A switch: each book of a series shows its number on the cover.
covers-series = Seria
# A switch: the kind of file, such as PDF.
covers-format = Format
covers-format-note = Mała etykieta na okładce, na przykład PDF lub FB2.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Rozciągnij
# A heading: how far a book is read, under its cover.
covers-progress = Postęp
# A solid line, or dots.
covers-bar-line = Linia
covers-bar-dots = Kropki
# A switch: the line is longer for longer books.
covers-bar-longer = Dłuższa dla dłuższych książek
progress-style-search = Styl paska postępu
progress-length = Pasek według długości książki
progress-kw-style = czytane, procent, kropki, styl
progress-kw-length = rozmiar, strony, według długości
# A button and a title.
folders-add = Dodaj folder
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Pobierz słowniki

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Górny i dolny pasek
page-layout-top = Górny pasek
page-layout-bottom = Dolny pasek
page-layout-progress-only = Tylko linia postępu
page-layout-none = Bez pasków
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Gdzie stuknąć, aby się cofnąć
zones-side = Wąski pasek
zones-half = Połowa strony
zones-swipes-note = Przesuwanie działa zawsze.
# Under the choice Off of Tapping the page.
zones-off-note = Działa tylko przesuwanie. Na bok przewraca stronę, w górę otwiera menu, w dół szybkie ustawienia. Linki nadal otwiera stuknięcie.
zones-kw-label = dotyk, przewracanie stron, leworęczny
zones-kw-corner = usuń zakładkę, zakładka, prawy górny róg, róg
zones-kw-word-mark = znacznik czytania, dwukrotne stuknięcie, podwójne stuknięcie, miejsce przerwania, zaznacz miejsce
zones-kw-rtl = rtl, arabski, hebrajski, od prawej do lewej, kierunek, odwróć
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Wstecz
tap-zone-menu = Menu
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Strony ekranu
pages-book = Strony książki
pages-numbers = Numery stron
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = Dla spisu treści, notatek i wyszukiwania. Numer na dole strony ustawia się na stronie „Układ”.
pages-notes-out-search = Nie wliczaj przypisów do postępu
pages-notes-skip-search = Pomijaj przypisy przy przewracaniu
# How many letters make one page.
pages-letters = Liter na stronę
pages-letters-label = Gdy książka nie ma numerów stron
pages-notes-label = Przypisy na końcu książki
pages-notes-out = Nie wliczaj ich do postępu
pages-notes-skip = Pomijaj je przy przewracaniu
pages-kw-chars = generowane, znaki, strona książki, stałe strony, znaków na stronę
pages-kw-hide-notes = przypisy, przypisy końcowe, ukryte, procent
pages-kw-skip-hidden = przypisy, przypisy końcowe, pomijanie, przewracanie stron
reading-swap-buttons = Zamień przyciski stron
reading-swap-buttons-note = Każdy przycisk przewraca w drugą stronę.
reading-double-tap = Dwa stuknięcia w obudowę
reading-double-tap-note = Stuknij dwa razy w tył lub bok Kindle’a, aby przejść do następnej strony.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Przewracanie stron
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Wł.
# They do nothing.
tap-turns-off = Wył.
reading-fast-turns-line = Przy szybkim kartkowaniu strony są mniej wyraźne, a potem się wyostrzają.
reading-rtl-turns = Książki od prawej do lewej przewracaj odwrotnie
reading-koreader = Sprawdzaj postęp w KOReaderze
reading-kw-swap = odwróć, klawisze, zamiana
reading-kw-double-tap = stuknięcie, tył, ramka, gest, następna strona
reading-kw-koreader = synchronizacja, pozycja, koreader, synchronizacja postępu, sprawdzanie
highlights-kw-style = podkreślenie, przekreślenie, marker
highlights-kw-colour = barwa, kolory
# A heading over the style and the colour of new highlights.
highlights-new = Nowe wyróżnienia
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Marker
highlights-style-search = Styl nowych wyróżnień
highlights-colour-search = Kolor nowych wyróżnień
# A heading over the marks a tap makes.
highlights-marks = Znaczniki
highlights-reading-mark = Dwa stuknięcia w słowo zaznaczają miejsce
highlights-corner = Zakładka po stuknięciu górnego rogu
text-value = { $font }, { $size } pt
text-sample-1 = Morze leżało gładkie i blade w świetle poranka, a nad murem portu powoli krążył samotny sznur mew.
text-sample-2 = Złożyła list na pół, wsunęła go między kartki książki i ruszyła ścieżką wzdłuż klifu, zanim podniosła się mgła.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Okładka książki
sleep-show-pictures = Obrazy
# Pictures come one after another, by their names.
sleep-order-in-order = Po kolei
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = Wypełnij
# The same for a picture.
sleep-picture-fill = Wypełnij
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = Białe
sleep-bg-black = Czarne
sleep-subfolders-note = Obrazy z podfolderów verso/sleep nie są używane.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Pokaż
sleep-show-search = Zawartość ekranu uśpienia
# A heading in Settings, Screen.
sleep-heading = W uśpieniu
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Okładka
sleep-cover-search = Okładka w uśpieniu
sleep-pictures-search = Obrazy w uśpieniu
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Okładka w książce, poza nią obrazy
# A tile and a value: all of the cover shows.
sleep-size-whole = Cała
# The same for a picture.
sleep-picture-whole = Cały
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Czarne boki
sleep-sides-white = Białe boki
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Cała, czarne boki
sleep-cover-value-white = Cała, białe boki
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Kolejność
# In random order.
sleep-order-shuffled = Losowo
# A tile that opens the choice of one picture.
sleep-always-one = Zawsze ten sam
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Rozmiar
sleep-behind-label = Tło obrazu
# Behind a picture stays the page that showed before.
sleep-bg-page = Strona
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Umieść obrazy w verso/sleep przez USB lub Transfer Wi-Fi.
sleep-pictures-count =
    { $ready ->
        [0] Nie ma jeszcze obrazów, więc widać okładkę książki. Umieść pliki PNG lub JPEG w verso/sleep przez USB lub Transfer Wi-Fi.
        [one] { $ready } obraz. Więcej można dodać do verso/sleep przez USB lub Transfer Wi-Fi.
        [few] { $ready } obrazy. Więcej można dodać do verso/sleep przez USB lub Transfer Wi-Fi.
       *[many] { $ready } obrazów. Więcej można dodać do verso/sleep przez USB lub Transfer Wi-Fi.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Nie ma jeszcze obrazów, więc widać okładkę książki. Pominięto: { $skipped }. Umieść pliki PNG lub JPEG w verso/sleep przez USB lub Transfer Wi-Fi.
        [one] { $ready } obraz. Pominięto: { $skipped }. Więcej można dodać do verso/sleep przez USB lub Transfer Wi-Fi.
        [few] { $ready } obrazy. Pominięto: { $skipped }. Więcej można dodać do verso/sleep przez USB lub Transfer Wi-Fi.
       *[many] { $ready } obrazów. Pominięto: { $skipped }. Więcej można dodać do verso/sleep przez USB lub Transfer Wi-Fi.
    }
sleep-kw-cover = ekran uśpienia, wygaszacz, tapeta, okładka, wypełnienie, przycięcie, pasy, białe, czarne
sleep-kw-pictures = ekran uśpienia, wygaszacz, tapeta, zdjęcie, obraz, losowo, kolejność, wybrany, stały, jeden, dopasowanie, tło, przezroczyste
sleep-cover-fill-search = Okładka w uśpieniu wypełnia ekran
sleep-cover-background-search = Tło okładki w uśpieniu
sleep-order-search = Kolejność obrazów w uśpieniu
# A row: the one picture that shows.
sleep-picture = Obraz
sleep-fit-search = Dopasowanie obrazu w uśpieniu
sleep-background-search = Tło obrazu w uśpieniu
sleep-kw-show = ekran uśpienia, wygaszacz, tapeta, okładka, obrazy, uśpienie
sleep-kw-cover-fill = wygaszacz, przycięcie, powiększenie, skala, pasy, dopasowanie
sleep-kw-cover-background = wygaszacz, białe, czarne, pasy
sleep-kw-order = wygaszacz, losowo, przypadkowo, jeden, stały
sleep-kw-fit = wygaszacz, przycięcie, skala
sleep-kw-background = wygaszacz, przezroczyste, nakładka, białe, czarne

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = { $time } do końca rozdziału
sleep-line-book-time = { $time } do końca książki
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Ostatnia strona rozdziału
        [one] { $number } strona do końca rozdziału
        [few] { $number } strony do końca rozdziału
       *[many] { $number } stron do końca rozdziału
    }
sleep-line-book-pages =
    { $count ->
        [0] Ostatnia strona książki
        [one] { $number } strona do końca książki
        [few] { $number } strony do końca książki
       *[many] { $number } stron do końca książki
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Ostatnia strona
        [one] { $number } strona do końca
        [few] { $number } strony do końca
       *[many] { $number } stron do końca
    }
# A row and a title: a line of text about the book.
sleep-line = Wiersz pod okładką
sleep-line-show = Pokazuj wiersz
sleep-line-show-search = Pokazuj wiersz pod okładką
# The value of the row Line under the cover: there is no line.
sleep-line-off = Wył.
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = W tym rozdziale
sleep-line-book = W książce
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Linia postępu
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Czas do końca
sleep-line-pages-left = Strony do końca
sleep-line-title = Tytuł
sleep-line-percent = Procent
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Brak
sleep-line-progress-chapter = Rozdział
sleep-line-progress-book = Książka
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = czas do końca
sleep-line-summary-pages = strony do końca
sleep-line-summary-title = tytuł
sleep-line-summary-percent = procent
sleep-line-summary-progress = postęp
# The line under the cover of a finished book.
sleep-line-finished = Ukończona
sleep-kw-line = uśpienie, ekran uśpienia, wygaszacz, postęp, pasek, pozostały czas, minuty, procent, strony, rozdział, tytuł

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = Działa Tłumacz Google. Zapisany klucz DeepL { $tier } zostanie zachowany na wypadek powrotu.
translate-note-deepl-with-key = Używany jest zapisany klucz API DeepL { $tier }. Języki, których DeepL nie obsługuje, tłumaczy Tłumacz Google.
# A row and a title; its value is Google or DeepL.
translate-title-with = Usługa tłumaczenia
translate-note-key = Google działa od razu. DeepL wymaga darmowego klucza ze swojej strony.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Wpisz klucz
translate-change-the-key = Zmień klucz
translate-remove-the-key = Usuń klucz
translate-send-key = Wyślij przez Wi-Fi
translate-send-key-search = Wyślij klucz DeepL przez Wi-Fi
translate-deepl-key = Klucz API DeepL
translate-key-saved = Zapisano klucz API DeepL
translate-enter-api-key = Wpisz klucz API
# A heading over Google and DeepL.
translate-provider = Usługa
translate-provider-search = Usługa tłumaczenia
translate-remove-key-search = Usuń klucz DeepL
translate-key-removed = Usunięto klucz API DeepL
translate-kw-provider = deepl, google, tłumacz
translate-kw-key = token, klucz
translate-kw-transfer = wklej, klucz
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } do instalacji
# A button: opens the question about the update.
updates-button = Aktualizuj
# The top of Updates: the version that is ready, and the line under it.
updates-ready = Wersja { -app-name } { $version } jest gotowa
updates-size-and-date = { $size }, z dnia { $date }.
updates-file-ready = Gotowa do instalacji z pliku na urządzeniu { $device }.
updates-file-waiting = Na urządzeniu { $device }, czeka na więcej plików.
updates-you-skipped = Została pominięta.
updates-you-have = Obecna wersja: { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Obecnie: wersja rozwojowa { $version }.
# In place of a version that is ready.
updates-up-to-date = Najnowsza wersja
# A row: what changed in every version.
updates-all-changes = Wszystkie zmiany
# A button: this version isn’t offered again.
updates-skip = Pomiń tę wersję
updates-refused-older = Plik { $name } jest dla starszej wersji.
updates-refused-not-release = { $name } to nie jest plik zip wydania 0.6.0 lub nowszego.
updates-refused-needs-newer = Plik { $name } wymaga najpierw nowszej wersji.
updates-refused-not-ours = { $name } nie jest wydaniem tej aplikacji, więc plik pominięto.
updates-refused-damaged = Plik { $name } jest uszkodzony.
updates-dev-on = Tryb programisty włączony
updates-dev-off = Tryb programisty wyłączony
updates-dev-off-restart = Tryb programisty wyłączony. Uruchom { $device } ponownie, aby mógł się usypiać.
updates-install-search = Zainstaluj aktualizację
# A row; its value is the version’s number.
updates-version = Wersja
# A row and a heading.
updates-check = Sprawdzanie aktualizacji
# A button.
updates-check-now = Sprawdź teraz
updates-checked = Sprawdzono: { $when }
# A row and a title.
updates-whats-new = Co nowego
updates-auto-off = Wył. Aktualizacji szuka tylko „Sprawdź teraz”.
updates-auto-dev = Wyłączone w wersjach rozwojowych.
# Under updates-auto-check.
updates-auto-when = Po uruchomieniu lub wybudzeniu z włączonym Wi-Fi
updates-auto-check = Sprawdzaj automatycznie
updates-auto-check-search = Automatyczne sprawdzanie aktualizacji
updates-go-back = Wróć do { $version }
updates-kw-version = informacje, kompilacja, build
updates-kw-check = uaktualnienie, update, nowa wersja
updates-kw-whats-new = opis wydania, zmiany, lista zmian
updates-kw-go-back = starsza wersja, cofnij, poprzednia wersja, downgrade
# Under Wi-Fi, while it changes.
wifi-note-turning-on = Włączanie…
wifi-note-turning-off = Wyłączanie…
wifi-note-checking = Sprawdzanie Wi-Fi…
wifi-note-on-ssh = Wł. Wyłączenie Wi-Fi zatrzymuje też SSH.
wifi-note-unknown = Nie udało się odczytać stanu Wi-Fi. Otwórz Ustawienia jeszcze raz.
wifi-auto-label = Automatyczne Wi-Fi
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Wł.
# A tile, and the value of the row Wi-Fi.
wifi-off = Wył.
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Automatyczne
wifi-off-about = Wyłączone aż do ręcznego włączenia.
wifi-on-about = Zawsze włączone.
wifi-automatic-about = Włącza się tylko wtedy, gdy jest potrzebne. Oszczędza baterię.
wifi-note-until-sleep = Włączone, dopóki { $device } się nie uśpi, potem automatyczne.
wifi-transfer = Transfer Wi-Fi
transfer-ask-code = Pytaj o kod
transfer-ask-code-note = Wył.: każdy w tej sieci Wi-Fi może wysyłać i przeglądać książki
wifi-kw-wifi = wifi, bezprzewodowa, sieć, internet
wifi-kw-auto = wifi, bezprzewodowa, sieć, automatyczne wi-fi
wifi-kw-transfer = wysyłanie, przesyłanie, wgraj, upload, komputer, przeglądarka, kod
wifi-kw-code = wymagaj kodu, kod, pin, hasło, parowanie, logowanie
wifi-kw-ssh = terminal, zdalnie, programiści, serwer ssh
# Under SSH, while it changes.
ssh-note-starting = Uruchamianie…
ssh-note-stopping = Zatrzymywanie…
ssh-note-off = Dla zaawansowanych: sterowanie urządzeniem { $device } z komputera.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    lub root@{ $ip }. Działa też po wyjściu. Wyłącz, aby oszczędzać baterię.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    Działa też po wyjściu. Wyłącz, aby oszczędzać baterię.
ssh-note-waiting-wifi = Wł. Czekanie na połączenie z Wi-Fi…
ssh-note-no-wifi-connection = Wł., ale Wi-Fi się nie połączyło. Sprawdź sieć w ustawieniach urządzenia { $device }.
ssh-note-no-network = Wł., ale nie ma sieci. Włącz Wi-Fi, aby się połączyć.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Automatycznie
sync-dir-manual = Ręcznie
# A choice: another server than the ones named.
sync-preset-another = Inny
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Wył.
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = przed chwilą
sync-ago-minutes =
    { $count ->
        [one] { $count } minutę temu
        [few] { $count } minuty temu
       *[many] { $count } minut temu
    }
sync-ago-hours =
    { $count ->
        [one] { $count } godzinę temu
        [few] { $count } godziny temu
       *[many] { $count } godzin temu
    }
sync-ago-earlier = wcześniej
sync-note-wrong-login = Błędny login lub hasło. Automatyczna synchronizacja czeka na ich zmianę.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Zsynchronizowano: { $when }
sync-note-unreachable = Nie udało się połączyć z serwerem. Ostatnia próba: { $when }.
sync-note-error = { $error }. Ostatnia próba: { $when }.
sync-note-idle = Wysyła niewysłane jeszcze miejsca i sprawdza otwartą książkę.
# A button.
sync-now = Synchronizuj teraz
sync-server-label = Synchronizacja z serwerem
sync-off-note = Czytaj dalej w tym samym miejscu na telefonie, w przeglądarce lub na innym czytniku dzięki serwerowi synchronizacji BookOrbit lub KOReader.
sync-amazon = Synchronizacja z czytnikiem Amazona
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = To samo miejsce wszędzie
sync-amazon-row = Czytnik Amazona
sync-amazon-line = W obu ta sama strona.
sync-koreader-line = Jeśli książka była ostatnio czytana tam, pyta o przejście do tej strony.
sync-devices-line = Czytaj tam dalej od tej samej strony. Wymaga konta.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Synchronizacja
sync-when = Kiedy
sync-when-search = Kiedy synchronizować
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = otwarcie
sync-when-waking = wybudzenie
sync-when-closing = zamknięcie
sync-kw-when = synchronizacja, sync, synchro, opcje synchronizacji, automatycznie, ręcznie, otwieranie, wybudzanie, odstęp, wi-fi, bateria
# The tiles of the panel When.
sync-get-label = Pobieranie nowszego miejsca
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = Otwarcie książki
sync-get-wake = Wybudzenie
# A heading: when the place is sent to the server.
sync-send-label = Wysyłanie miejsca
sync-send-closing = Po zamknięciu książki lub uśpieniu
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = Także podczas czytania
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Wył.
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [one] Co minutę
        [few] Co { $count } minuty
       *[many] Co { $count } minut
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Synchronizacja włącza Wi-Fi od tego poziomu baterii
sync-what-to-send = Co wysyłać
sync-what-to-send-search = Co wysyłać na serwer
sync-kw-what = synchronizacja, sync, wyróżnienia, notatki, tytuł, autor, szczegóły, metadane
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Miejsce
sync-send-value-highlights = wyróżnienia
sync-send-value-details = tytuł
sync-send-highlights-tile = Wyróżnienia i notatki
sync-send-details-tile = Tytuł i autor
sync-send-only-place = Ten serwer przyjmuje tylko miejsce.
sync-send-with-place = Są wysyłane razem z miejscem.
sync-send-not-encrypted = Ten serwer nie jest szyfrowany: inni w sieci mogą to odczytać.
sync-same-book = Jak rozpoznawać tę samą książkę
sync-kw-match = synchronizacja, dopasowanie, nazwa pliku, zawartość, dokument, binarnie, calibre, rozpoznawanie książek
# How the same book is recognised on two devices.
sync-match-contents = Po zawartości pliku
sync-match-filename = Po nazwie pliku
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Jednorazowe kopiowanie
sync-from-koreader = Z KOReadera
sync-from-koreader-line = Kopiuje ostatnią stronę każdej książki i wyróżnienia
sync-from-amazon = Z czytnika Amazona
sync-from-amazon-line = Kopiuje ostatnią stronę każdej książki
sync-kw-amazon = synchronizacja, pozycja, postęp, kindle, amazon, synchronizacja postępu, whispersync
sync-kw-sync = synchronizacja, sync, synchro, pozycja, bookorbit, koreader, crosspoint, readest, serwer, synchronizacja postępu
sync-kw-send = synchronizacja, pozycja, automatycznie, ręcznie, wyślij
sync-kw-actions = sprawdź, wyślij
sync-koreader-note = Publiczny serwer KOReadera. Najpierw utwórz konto w KOReaderze.
sync-bookorbit-note = Użyj danych logowania z BookOrbit: Settings, KOReader.
sync-crosspoint-library-note = Najpierw utwórz konto w aplikacji CrossPoint Sync lub na jej stronie. Aplikacja domyślnie ukrywa książki bez tytułu lub nazwy pliku.
# Rows and fields for the login to the server.
sync-username = Login
sync-password = Hasło
sync-test-the-connection = Sprawdź połączenie
# The value of Test the connection.
sync-test-running = Sprawdzanie…
sync-test-works = Działa
sync-enter-password = Wpisz hasło
sync-server-search = Serwer synchronizacji
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Serwer
# In place of an address or a login that isn’t typed yet.
sync-not-set = Nie podano
sync-address = Adres
sync-address-search = Adres serwera synchronizacji
sync-login = Login i hasło
sync-name-and-password = Login i hasło
sync-password-missing = Brakuje hasła
sync-test-unreachable = Nie udało się połączyć z serwerem.
sync-test-error = { $error }.
sync-test-bookorbit-login = Błędny login lub hasło. Użyj danych logowania z BookOrbit: Settings → KOReader, a nie danych do konta BookOrbit.
sync-server-kw-preset = bookorbit, koreader, crosspoint, readest, kosync
sync-server-kw-address = serwer, url, adres
sync-server-kw-login = login, konto, nazwa użytkownika, zaloguj, wyloguj
sync-server-kw-test = sprawdź, test, logowanie
sync-readest-note = Tylko miejsce w książkach EPUB. Readest stosuje je przy następnym otwarciu książki.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Zaloguj się do Readest
sync-readest-sign-in-again = Zaloguj się ponownie
sync-readest-account = Konto: { $username }
sync-readest-getting-code = Pobieranie kodu…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Zeskanuj kod QR albo otwórz { $link } i wpisz ten kod:
sync-readest-waiting = Czekanie na zatwierdzenie…
sync-readest-sign-out = Wyloguj się
sync-readest-signing-out = Wylogowywanie…
sync-readest-sign-out-anyway = Wyloguj się mimo to
sync-readest-signed-out = Readest wylogował ten { $device }
sync-readest-note-signed-out = Readest wylogował ten { $device }. Automatyczna synchronizacja czeka na ponowne zalogowanie.
sync-readest-err-expired = Kod logowania wygasł
sync-readest-err-refused = Readest odrzucił logowanie
sync-readest-err-network = Nie udało się połączyć z Readest: { $error }
sync-readest-err-status = Odpowiedź Readest: { $code }
sync-readest-err-unreadable = Nie udało się odczytać odpowiedzi Readest
sync-readest-err-storage = Nie udało się zapisać danych logowania do Readest
sync-readest-err-key-id = Zapisany klucz Readest jest nieprawidłowy
sync-send-details = Wysyłaj dane książki
sync-server-kw-details = synchronizacja, metadane, tytuł, autor, nazwa pliku
sync-send-highlights = Wysyłaj wyróżnienia
sync-send-highlights-readest-note = Notatki, kolory i zmiany nie są przenoszone.
sync-send-highlights-unsupported = Serwer nie przyjmuje wyróżnień.
sync-server-kw-highlights = synchronizacja, wyróżnienia, zaznaczenia, notatki, wycinki
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Nigdy
sync-opt-always = Zawsze
sync-opt-check-open = Sprawdzaj przy otwarciu książki
sync-opt-check-wake = Sprawdzaj po wybudzeniu urządzenia { $device }
sync-opt-send-reading = Wysyłaj podczas czytania
sync-opt-turn-wifi = Włączaj Wi-Fi do synchronizacji
sync-opt-wifi-manual-note-place = Działa tylko z automatycznym Wi-Fi (Ustawienia → Ogólne → Wi-Fi).
sync-opt-kw-check-open = synchronizacja, sprawdzanie, otwieranie, książka
sync-opt-kw-check-wake = synchronizacja, sprawdzanie, wybudzanie, uśpienie
sync-opt-kw-send-every = synchronizacja, wysyłanie, odstęp, czytanie, minuty
sync-opt-kw-wifi = synchronizacja, wifi, bezprzewodowa, bateria
sync-opt-match-note = Wybierz to samo na każdym urządzeniu.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Nie udało się odczytać ustawień folderów słowników, więc przeszukiwany jest tylko folder aplikacji. { $error }
dicts-warn-folder-absent = Folder { $folder } jest niedostępny.
dicts-warn-folder-limit = W folderze { $folder } jest za dużo plików; może brakować niektórych słowników.
dicts-warn-sets-not-added = Nie udało się dodać nowych słowników do zestawów. { $error }
dicts-warn-prefs-unreadable = Nie udało się odczytać ustawień słowników, więc wszystkie są włączone, w kolejności znalezienia. Zmiana słownika zastąpi zapisane ustawienia. { $error }
dicts-err-forget-found = Zapomnieć można tylko brakujący słownik. Najpierw stuknij „Szukaj ponownie” w Folderach.
dicts-err-delete-failed = Nie udało się usunąć słownika. { $error }
dicts-err-delete-missing = Ten słownik nie jest już zainstalowany.
dicts-err-delete-not-native = Usunąć tu można tylko słownik z folderu aplikacji.
dicts-err-delete-read-detail = Nie udało się odczytać zainstalowanych słowników.
dicts-err-delete-stopped = Usługa słowników się zatrzymała. Spróbuj ponownie.
dicts-err-prefs-reread = Ustawienia słowników znów dało się odczytać, więc niczego nie zmieniono. Wprowadź zmianę ponownie.
dicts-err-prefs-too-big = Ustawienia słowników przekraczają limit 1 MiB. Najpierw usuń nieużywane zestawy lub zapomnij brakujące słowniki.
dicts-assigned-to = Przypisano do: { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Wbudowany
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Wł.
dicts-dictionary-off = Wył.
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Rozmiar tekstu
# A button.
dicts-delete = Usuń
dicts-delete-dictionary-message = Usunąć „{ $name }”? Jego pliki znikną z folderu słowników aplikacji, a wszystkie zestawy go zapomną. Tego nie można cofnąć.
dicts-delete-dictionary-title = Usuń słownik
dicts-delete-set-message = Usunąć „{ $name }”? Zniknie kolejność słowników, ich wybór i języki. Książki z tym zestawem przejdą na zestaw swojego języka albo Domyślny.
dicts-delete-set-title = Usuń zestaw
dicts-deleting = Usuwanie…
dicts-details = Szczegóły
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Gdzie jest
dicts-details-file-in-folder = Plik { $file } w folderze { $folder }.
# A label; the reason is under it.
dicts-details-not-read = Nie udało się odczytać
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = Dopóki pliku nie da się odczytać, słowa w tym języku nie mają form podstawowych. „Szukaj ponownie” w Folderach ponawia próbę.
dicts-details-from-get-more = Z „Pobierz więcej”
# The page of a language’s word forms.
dicts-details-forms-from = Skąd pochodzą
dicts-details-hunspell = Słownik Hunspell { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Pliki w folderze hunspell
# A label over files that aren’t used.
dicts-details-unused = Nieużywane
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Ten język ma własne formy słów.
dicts-details-unused-first = { $files }. Używany jest tylko pierwszy według nazwy.
dicts-edit-language-codes = Edytuj kody języków
dicts-editor-languages-placeholder = Kody języków
dicts-enter-set-name = Wpisz nazwę zestawu
# A row and a title.
dicts-folders = Foldery
dicts-hint-new = W nowym zestawie wszystkie słowniki są wyłączone. Włączaj je w kolejności, w jakiej mają być sprawdzane.
dicts-invalid-language-tag = Nieprawidłowy kod języka
# A label; the languages are beside it.
dicts-languages = Języki
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Do przygotowania
dicts-not-read = Błąd odczytu
# A dictionary whose files aren’t there any more.
dicts-missing = Brak
dicts-missing-details = Tego słownika nie ma już na dysku. Jego kolejność i wybór zostają w każdym zestawie, dopóki się go nie zapomni.
# A button: a new set of dictionaries.
dicts-new-set = Nowy zestaw
dicts-not-installed = Nie zainstalowano
dicts-note-checking = Sprawdzanie słowników…
dicts-note-empty-set = Nie znaleziono słowników. Dodaj folder albo skopiuj pliki StarDict do folderu słowników aplikacji.
dicts-wordforms-note = Przytrzymaj „went”, a słownik znajdzie „go”.
dicts-problems-title = Problemy ze słownikami
dicts-retry-reading = Odczytaj ponownie
dicts-save-prefs-error = Nie udało się zapisać ustawień słowników: { $error }
# The name of the set for every language without its own.
dicts-set-default = Domyślny
dicts-set-no-languages = Brak przypisanych języków
dicts-title = Słowniki
# A row and a title: dictionaries to download.
dicts-title-get-more = Pobierz więcej
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Zestawy dla języków
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Stuknij, aby zobaczyć, czego nie odczytano
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Sprawdzanie słów
# A field: what the set is called.
dicts-set-name = Nazwa
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } słowo.
        [few] { $shown } słowa.
       *[many] { $shown } słów.
    }
dicts-from-get-more = Z „Pobierz więcej”.
dicts-in-folder = Folder: { $folder }.
dicts-delete-pack-message = Usunąć „{ $name }”? Można go pobrać ponownie z „Pobierz więcej”.
dicts-missing-note = Brak słownika. Jego plików już nie ma.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Wyżej
dicts-move-down = Niżej
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Zapomnij
dicts-cannot-move = Nie udało się przesunąć tego słownika. Stuknij „Szukaj ponownie” w Folderach i spróbuj jeszcze raz.
# The size of the text in a lookup.
dicts-lookup-same-size = Jak w książce
dicts-lookup-same-search = Tekst słownika jak w książce
dicts-lookup-size-search = Rozmiar tekstu słownika
dicts-sets-default-sub = Dla wszystkich innych języków
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } włączony
        [few] { $count } włączone
       *[many] { $count } włączonych
    }
dicts-sets-note = Zestaw ma własne słowniki i ich kolejność.
dicts-new-set-search = Nowy zestaw słowników
dicts-languages-note = Książki w tych językach używają tego zestawu. Język ma jeden zestaw: włączenie go tutaj odbiera go innemu.
dicts-kw-get-more = pobierz słowniki, pobieranie, instalacja, wikisłownik, wiktionary, tezaurus, synonimy
dicts-kw-lookup-size = okienko słownika, mała karta, rozmiar czcionki, automatycznie, pop-up
dicts-kw-sets = zestawy słowników, języki, kolejność, przypisanie
dicts-kw-wordforms = hunspell, formy podstawowe, rdzenie, odmiana, fleksja, rosyjski
dicts-kw-folders = stardict, skanowanie, wyszukiwanie, koreader, pliki
dicts-title-new-set = Nowy zestaw
dicts-title-set = Zestaw słowników
dicts-title-set-languages = Języki zestawu
dicts-unavailable = Ten słownik nie jest już dostępny
dicts-unreadable-tap = Nie udało się odczytać · Stuknij po szczegóły
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Formy słów
dicts-wordforms-builtin-detail = Wbudowane w aplikację.
dicts-wordforms-details-title = Formy słów: { $language }
dicts-wordforms-unsupported-note = Słownik Hunspell { $dictionary } używa kodowania { $encoding }, którego aplikacja nie odczytuje, więc słowa w tym języku nie mają form podstawowych. Zainstaluj jego kopię w UTF-8, a potem stuknij „Szukaj ponownie” w Folderach.
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } do sprawdzenia
        [few] { $count } do sprawdzenia
       *[many] { $count } do sprawdzenia
    }
# The value of the row Word forms.
dicts-wordforms-none = Brak
dicts-wordforms-not-installed-note = Nie zainstalowano. Gdy wydanie oferuje formy słów tego języka, są one w menu Ustawienia → Ogólne → Aktualizacje → Dodatki.
dicts-wordforms-offer-sub = Nie zainstalowano · Do pobrania: { $size }
dicts-wordforms-russian-available = Dostępne: rosyjski
dicts-wordforms-unsupported-sub = Nieobsługiwane kodowanie { $encoding } · użyj kopii w UTF-8
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Wyróżnij
lookup-action-note = Notatka
lookup-action-search = Szukaj
lookup-action-select-more = Zaznacz więcej
# A button on the bar over a book: opens the search.
lookup-bar-search = Szukaj
lookup-base-forms-of =
    { $count ->
        [one] Forma podstawowa słowa „{ $query }”
        [few] Formy podstawowe słowa „{ $query }”
       *[many] Formy podstawowe słowa „{ $query }”
    }
lookup-char-count =
    { $count ->
        [one] { $count } znak
        [few] { $count } znaki
       *[many] { $count } znaków
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Wybrany
lookup-choice-this-book = Ta książka
lookup-choose-language = Wybierz język
# While an online lookup waits.
lookup-connecting-wifi = Łączenie z Wi-Fi…
# A button: gets a dictionary.
lookup-download = Pobierz
lookup-download-size = Pobierz ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } hasło
        [few] { $count } hasła
       *[many] { $count } haseł
    }
lookup-forms-hint = Rosyjskie formy słów znajdują formy podstawowe, na przykład читать dla читала.
lookup-incomplete = Wyniki niepełne: niektórych słowników nie udało się odczytać. Szczegóły są w Słownikach.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count =
    { $count ->
        [one] { $count } wynik
        [few] { $count } wyniki
       *[many] { $count } wyników
    }
lookup-layout-error = Nie udało się wyświetlić tego tekstu: { $error }
lookup-looking-up = Szukanie…
lookup-entry-no-text = To hasło nie ma definicji tekstowej, którą można pokazać.
lookup-entries-omitted = [Pominięto dalsze hasła]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (forma podstawowa)
lookup-match-parts = { $headwords } (części)
lookup-miss =
    { $count ->
        [one] Nie ma w słowniku.
        [few] Nie ma w żadnym z { $count } słowników.
       *[many] Nie ma w żadnym z { $count } słowników.
    }
lookup-miss-hint = Stuknij ołówek, aby poprawić słowo, albo zajrzyj do Wikipedii.
lookup-miss-long-hint = Wypróbuj inny zestaw słowników.
lookup-msg-disabled = Wszystkie słowniki są wyłączone. Włącz któryś w Słownikach.
lookup-msg-none-found = Nie znaleziono słowników. Pobierz słownik w menu Ustawienia → Czytanie → Słowniki → Pobierz więcej. Można też skopiować słownik StarDict do folderu słowników aplikacji, a potem stuknąć tam „Szukaj ponownie” w Folderach.
lookup-nothing-here = Nic tu nie ma
lookup-parts-of = Części słowa „{ $query }”
lookup-picker-choose-set = Wybierz zestaw dla tej książki
lookup-picker-no-languages = Brak przypisanych języków
lookup-provider-deepl-api-key = Z własnym kluczem API
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = Odpowiada Google. DeepL nie tłumaczy z języka: { $language }
lookup-provider-deepl-no-into = Odpowiada Google. DeepL nie tłumaczy na język: { $language }
lookup-provider-google = Tłumacz Google
lookup-provider-google-sub = Bez konfiguracji
lookup-read-error = Nie udało się odczytać tego hasła. Sprawdź szczegóły w Słownikach albo wybierz inny wynik.
lookup-save-prefs-error = Nie udało się zapisać ustawień słowników
# A button and a key: looks up the word typed.
lookup-submit = Sprawdź
# Tabs of a lookup: one word.
lookup-tab-dictionary = Słownik
lookup-tab-translate = Tłumacz
lookup-tab-wikipedia = Wikipedia
lookup-translate-already-in = Tekst jest już w tym języku: { $language }
lookup-translate-already-in-body = To język, na który ma być tłumaczony. Wybierz inny.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Auto
lookup-translate-auto-detected = Auto ({ $language })
lookup-translate-detect-auto = Wykryj automatycznie
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · DeepL nie tłumaczy z języka: { $language }
lookup-translate-fallback-into = { $service } · DeepL nie tłumaczy na język: { $language }
lookup-translate-fallback-no-key = { $service } · Brak zapisanego klucza DeepL
lookup-translate-into-which = Na jaki język tłumaczyć?
# In place of the translation.
lookup-translate-waiting = Tłumaczenie…
lookup-wifi-off = Wi-Fi jest wyłączone.
lookup-wifi-off-hint = Wikipedia i Tłumacz go wymagają. Słowniki działają bez niego.
lookup-wifi-on = Włącz Wi-Fi
lookup-wiki-empty-article = Ten artykuł nie ma tekstu do pokazania.
lookup-wiki-nothing-hint = Stuknij ołówek, aby zmienić słowa, albo wybierz inny język.
lookup-wiki-opening = Otwieranie „{ $title }”…
# A heading over more articles.
lookup-wiki-other-matches = Inne wyniki
lookup-wiki-redirected = Przekierowano z „{ $from }”
lookup-wiki-result-count =
    { $count ->
        [one] { $count } wynik
        [few] { $count } wyniki
       *[many] { $count } wyników
    }
lookup-wiki-searching = Przeszukiwanie Wikipedii ({ $language })…
online-err-busy = Za dużo zapytań z tej sieci. Poczekaj minutę i spróbuj ponownie.
online-err-choose-another-language = Wybierz inny język.
online-err-connecting = Spróbuj ponownie za chwilę.
online-err-no-article = Mógł zostać przeniesiony lub usunięty.
online-err-no-connection = Sprawdź, czy zapisana sieć jest w zasięgu, i spróbuj ponownie.
online-err-query-too-long = Sprawdzaj po kilka słów naraz.
online-err-quota = Miesięczny limit znaków został wyczerpany. Przełącz na Google w Ustawieniach albo spróbuj ponownie później.
online-err-refused = Odpowiedź: „{ $code }”. Spróbuj ponownie później.
online-err-status = Odpowiedź: błąd { $code }. Spróbuj ponownie później.
online-err-text-too-long = Zaznacz najwyżej 4000 znaków naraz.
online-err-timeout = Połączenie może być wolne.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = Usługa { $service } jest zajęta
online-err-title-connecting = Wi-Fi jeszcze się łączy
online-err-title-language = { $service } nie ma tego języka
online-err-title-no-article = Nie znaleziono artykułu
online-err-title-no-connection = Nie udało się połączyć z Wi-Fi
online-err-title-problem = Problem z usługą { $service }
online-err-title-query-too-long = Tekst jest za długi
online-err-title-quota = Limit usługi { $service } wyczerpany
online-err-title-same-language = Oba języki są takie same
online-err-title-text-too-long = Tekst jest za długi
online-err-title-timeout = { $service } zbyt długo nie odpowiada
online-err-title-tls = Brak bezpiecznego połączenia
online-err-title-unauthorized = { $service } odrzuca klucz API
online-err-title-unreachable = Brak połączenia z usługą { $service }
online-err-title-wifi-off = Wi-Fi jest wyłączone
online-err-tls = Sprawdź, czy data i godzina na urządzeniu { $device } są prawidłowe, i spróbuj ponownie.
online-err-too-large = Odpowiedź jest za duża, aby ją pokazać.
online-err-unauthorized-place = Sprawdź klucz API DeepL w menu Ustawienia → Czytanie → Słowniki → Usługa tłumaczenia albo wklej go w Transferze Wi-Fi.
online-err-unreachable = Ta sieć może nie mieć dostępu do internetu.
online-err-unreadable = Nie udało się odczytać odpowiedzi.
online-err-wifi-off-turn-on = Włącz je w szybkich ustawieniach lub w ustawieniach urządzenia { $device } i spróbuj ponownie.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Przewracanie stron
setup-page-books = Książki
setup-page-readers = Z innych czytników
setup-page-ready = Gotowe
setup-page-count = { $current } z { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Wstecz
setup-next = Dalej
setup-skip-setup = Pomiń konfigurację
# Where "Skip setup" doesn’t fit.
setup-skip = Pomiń
setup-start = Zacznij
setup-welcome-title = Witamy w { -app-name }
setup-welcome-subtitle = Kilka wyborów na początek. Wszystkie można później zmienić w Ustawieniach.
setup-hand-question = Która ręka trzyma { $device }?
setup-hand-note = Menu i przyciski otwierają się po tej stronie, pod kciukiem.
# The answers to the question which hand holds the device.
setup-hand-left = Lewa ręka
setup-hand-right = Prawa ręka
setup-turning-intro = Przesunięcie na bok zawsze przewraca stronę. Stuknięcie też może:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Bok strony
setup-tap-half = Połowa strony
setup-only-swipes = Tylko przesuwanie
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Wypróbuj
setup-try-next = Następna strona
setup-try-here = Stuknięto tutaj
setup-try-off = Stuknięcie nic nie robi
setup-corner = Zakładka po stuknięciu górnego rogu
setup-books-intro = Widać książki z tych folderów i z ich podfolderów.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = Na urządzeniu { $device } nie ma jeszcze książek?
# The same place when there are some.
setup-more-books = Więcej książek
setup-transfer-line = Z telefonu lub komputera
setup-catalogs-line = Darmowe książki i własny serwer
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Miejsca w { $count } książce
        [few] Miejsca w { $count } książkach
       *[many] Miejsca w { $count } książkach
    }
# $found is that list.
setup-koreader-found = { $found }. Pliki KOReadera się nie zmienią.
# A heading.
setup-amazon = Czytnik Amazona
setup-same-place = To samo miejsce w obu
setup-same-place-line = W książkach, które można otworzyć w obu
setup-store-books = Pokazuj książki ze Sklepu Kindle
setup-store-books-line = Otwierają się w czytniku Amazona
setup-amazon-bring = Skopiuj miejsca
setup-amazon-places =
    { $count ->
        [one] { $count } książka czytana tam
        [few] { $count } książki czytane tam
       *[many] { $count } książek czytanych tam
    }
setup-updates-line = Tylko przy włączonym Wi-Fi
setup-ready-again = Ta strona jest też w menu Ustawienia, Ogólne, Pomoc.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Przesuń w górę
gesture-menu-line = Menu książki: tekst, spis treści, notatki, szukanie, Biblioteka
gesture-drawer = Przesuń w dół od góry
gesture-drawer-line = Światło, Wi-Fi, tryb ciemny, Ustawienia
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, tryb ciemny, Ustawienia
gesture-word = Przytrzymaj słowo
gesture-word-line = Znaczenie. Przeciągnij dalej, aby zaznaczyć i wyróżnić tekst
gesture-mark = Stuknij słowo dwa razy
gesture-mark-line = Znacznik czytania, aby znów znaleźć wiersz
gesture-light = Przytrzymaj brzeg i przesuń
gesture-light-line = Więcej lub mniej światła
transfer-stop-title = Zatrzymać Transfer Wi-Fi?
transfer-stop-message = Trwa jeszcze odbieranie pliku. Zatrzymanie je przerwie.
transfer-keep-waiting = Czekaj dalej
# A button.
transfer-stop-button = Zatrzymaj
transfer-again-title = Uruchomić Transfer Wi-Fi ponownie?
transfer-again-message = Trwa jeszcze odbieranie pliku. Ponowne uruchomienie je przerwie.
transfer-starting-again = Ponowne uruchamianie…
transfer-restart-question = Zrestartować aplikację?
transfer-restart-button = Restartuj
transfer-exit-button = Wyjdź
transfer-restart-own-files = Zmieniono pliki aplikacji. Aplikacja wczytuje je przy uruchamianiu, a do tego czasu może nadpisać zmiany.
transfer-exit-message = Dane aplikacji zmieniono przez Wi-Fi. Aby zastosować zmiany, wyjdź i otwórz ją ponownie; do tego czasu może je nadpisać. Wyjście niczego nie zapisuje.
# A short message.
transfer-later-toast = Zmiany mogą przepaść, dopóki aplikacja się nie zrestartuje.
transfer-restarting = Restartowanie…
# While it works.
transfer-stopping = Zatrzymywanie…
transfer-start-again = Uruchom ponownie
transfer-saved-networks = Używane są sieci zapisane w ustawieniach urządzenia { $device }.
transfer-starting-title = Włączanie Wi-Fi…
transfer-waiting-title = Czekanie na połączenie z Wi-Fi…
transfer-no-network-title = Brak połączenia z Wi-Fi
transfer-no-network-note = Sprawdź sieć w ustawieniach urządzenia { $device } i spróbuj ponownie.
transfer-stopped-title = Transfer Wi-Fi zatrzymany
transfer-stopped-idle-note = Zatrzymuje się po 10 minutach bezczynności, aby oszczędzać baterię.
transfer-stopped-slept-note = Zatrzymuje się, gdy { $device } jest w uśpieniu.
transfer-failed-wifi-title = Nie udało się włączyć Wi-Fi
transfer-failed-wifi-note = Spróbuj ponownie albo włącz Wi-Fi w ustawieniach urządzenia { $device }.
transfer-failed-port-title = Port 80 jest zajęty
transfer-failed-port-note = Używa go inny program na urządzeniu { $device }.
transfer-failed-server-title = Transfer Wi-Fi się nie uruchomił
transfer-failed-server-note = Spróbuj ponownie. Szczegóły są w verso.log.
transfer-open-prompt = Na telefonie lub komputerze otwórz
# Under the address: another one that also works.
transfer-or-ip = lub { $ip }
# Over the number to type in the browser.
transfer-code-label = Kod
transfer-picture-note = Obrazek zawiera kod. Oba urządzenia muszą być w tej samej sieci Wi-Fi.
transfer-locked-back = Za dużo błędnych kodów. Stuknij „Wstecz” i otwórz Transfer Wi-Fi ponownie, aby dostać nowy kod.
transfer-no-code-open = Może to otworzyć każdy w tej sieci Wi-Fi.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = Odbieranie, { $percent }%
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = Folder: { $folder }
# In place of the code.
transfer-locked-label = Logowanie zablokowane
transfer-no-code-label = Bez kodu
# A heading over the books and files that came.
transfer-received-label = Odebrane
transfer-received-empty = Tu pojawią się przesłane książki i słowniki.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = Usunięto: { $name }
transfer-activity-dictionary = Słownik: { $name }
transfer-setting-catalogs-saved = Zapisano katalogi ze strony internetowej
transfer-setting-sync-saved = Zapisano dane synchronizacji
transfer-setting-translate = Tłumacz: { $provider }
# A button.
calibre-disconnect = Rozłącz
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Rozłączono
calibre-slept-note = Połączenie jest przerywane, gdy { $device } jest w uśpieniu.
calibre-searching-title = Szukanie calibre…
calibre-start-note = W calibre kliknij „Połącz/udostępnij”, a potem „Nawiąż bezprzewodowe połączenie z urządzeniem”.
calibre-connecting-title = Łączenie z { $host }…
calibre-connected-title = Połączono z „{ $library }”
calibre-connected-note = Komputer: { $host }. Wyślij książki z calibre, a pojawią się w bibliotece.
calibre-not-found-title = Nie znaleziono calibre
calibre-not-found-here = W calibre kliknij „Połącz/udostępnij”, a potem „Nawiąż bezprzewodowe połączenie z urządzeniem”. Komputer musi być w tej samej sieci Wi-Fi. Jeśli to nie pomoże, wpisz adres pokazany w calibre w polu „Adres” poniżej.
calibre-failed-address-here = Sprawdź „Adres” poniżej. Wygląda tak: 192.168.1.20:9090.
calibre-failed-connect-typed-here = Sprawdź „Adres” poniżej i to, czy w calibre działa połączenie bezprzewodowe z urządzeniem.
calibre-wrong-password-here = Calibre prosi o hasło. Sprawdź „Hasło” poniżej.
calibre-failed-address-title = Adres calibre jest nieprawidłowy
calibre-failed-connect-title = Nie udało się połączyć z { $host }
calibre-failed-connect-note = Sprawdź, czy w calibre nadal działa połączenie bezprzewodowe z urządzeniem, i spróbuj ponownie.
calibre-failed-library-title = Nie można odbierać książek
calibre-failed-lost-title = Utracono połączenie
calibre-failed-lost-note = Calibre lub sieć Wi-Fi przestały odpowiadać.
calibre-ended-title = Calibre się rozłączyło
calibre-ended-note = Calibre zakończyło połączenie.
calibre-wrong-password-title = Błędne hasło
calibre-busy-title = Calibre jest zajęte
calibre-busy-note = Calibre jest połączone z innym urządzeniem: { $device }. Rozłącz je tam i spróbuj ponownie.
# The same where the device’s name isn’t known.
calibre-busy-note-other = Calibre jest połączone z innym urządzeniem. Rozłącz je tam i spróbuj ponownie.
# A heading over the books that came.
calibre-received-label = Odebrane
calibre-received-empty = Tu pojawią się książki wysłane z calibre.
calibre-receiving = Odbieranie „{ $title }”
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } z { $total }
calibre-received =
    { $count ->
        [one] Odebrano { $count } książkę
        [few] Odebrano { $count } książki
       *[many] Odebrano { $count } książek
    }
calibre-deleted =
    { $count ->
        [one] Usunięto { $count } książkę
        [few] Usunięto { $count } książki
       *[many] Usunięto { $count } książek
    }
# After a book’s name.
calibre-not-received = nie odebrano
# A button.
calibre-connect = Połącz z calibre
calibre-connect-first = Najpierw w calibre: „Połącz/udostępnij”, potem „Nawiąż bezprzewodowe połączenie z urządzeniem”.
calibre-kw-connect = calibre, bezprzewodowe, wyślij na urządzenie
calibre-address = Adres calibre
# calibre’s address, on calibre’s own page.
calibre-row-address = Adres
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Automatyczny
calibre-kw-address = ip, host, port, serwer
calibre-address-invalid = Wpisz adres taki jak 192.168.1.20:9090.
calibre-address-is-catalog = Adresy katalogów wpisuje się w menu Biblioteka → Katalogi.
calibre-password = Hasło
# The value of the row Password: calibre asks for none.
calibre-password-none = Brak
calibre-kw-password = hasło
calibre-folder-default = W pierwszym folderze biblioteki
calibre-folder-default-sub = Folder: { $folder }
calibre-err-no-library-folder = Najpierw dodaj folder biblioteki.
calibre-err-records-read = Nie udało się odczytać listy książek wysłanych z calibre.
calibre-err-records-save = Nie udało się zapisać listy książek wysłanych z calibre: { $error }
calibre-err-file-name = Nie udało się dobrać nazwy pliku: { $error }
calibre-err-make-folder = Nie udało się utworzyć folderu { $folder }.
calibre-err-folder = Nie można wysyłać książek do { $folder }: { $error }.
calibre-err-restart-first = Najpierw zrestartuj aplikację na urządzeniu { $device }.
calibre-err-name-taken = Na urządzeniu { $device } jest już inna książka z calibre o tej nazwie.
calibre-err-format = Nie można czytać książek tego typu.
calibre-err-write = Nie udało się zapisać danych książki: { $error }
calibre-err-save-book = Nie udało się zapisać książki: { $error }
calibre-err-delete = Nie udało się usunąć { $name }: { $error }
# Buttons, here and in downloads-remove.
downloads-install = Zainstaluj
downloads-remove = Usuń
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } zainstalowany
        [few] { $count } zainstalowane
       *[many] { $count } zainstalowanych
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Zainstalowany, { $size }
downloads-line-from-file = Z pliku na urządzeniu { $device }, { $size }
downloads-line-update-first = { $size }, najpierw zaktualizuj aplikację
downloads-restarts-note = Instalacja i usuwanie restartują aplikację. Książki i miejsca zostają bez zmian.
downloads-checking = Szukanie dodatków…
downloads-empty-title = Nie ma jeszcze dodatków
downloads-empty-note = Opcjonalne czcionki i formy słów pojawią się tu, gdy wydanie je zaoferuje.
downloads-update-first = Najpierw zaktualizuj aplikację
downloads-update-first-note-place = Dodatki pochodzą z najnowszego wydania: { $version }. Zaktualizuj w menu Ustawienia → Ogólne → Aktualizacje.
module-remove-title = Usunąć { $name }?
module-remove-message = Aby usunąć dodatek, aplikacja uruchomi się ponownie na Głównej. Jego pliki ({ $size }) znikną przy następnej aktualizacji lub następnym dodatku.
# A button: closes the question.
module-not-now = Nie teraz
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }Do pobrania: { $download }, po instalacji: { $unpacked }. Aby zainstalować dodatek, aplikacja uruchomi się ponownie na Głównej.
module-install-from-file-message = { $about }Instalacja z pliku ({ $size }) na urządzeniu { $device }, bez pobierania. Po instalacji: { $unpacked }. Aby zainstalować dodatek, aplikacja uruchomi się ponownie na Głównej.
module-fonts-reopen-note = Układ książek powstanie od nowa. Pierwsze otwarcie może potrwać dłużej.
module-blocked-remove = Uruchom aplikację normalnie, aby usuwać dodatki.
module-blocked-install = Uruchom aplikację normalnie, aby instalować dodatki.
# Headings over dictionaries to download.
get-dicts-heading-books = W językach książek
get-dicts-heading-others = Inne języki
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Zainstalowany
get-dicts-state-update = Aktualizacja
get-dicts-state-waiting = W kolejce
get-dicts-state-preparing = Przygotowywanie
get-dicts-state-unpacking = Rozpakowywanie
get-dicts-state-installing = Instalowanie
get-dicts-state-removing = Usuwanie
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Tezaurus: { $language }
get-dicts-licence = Licencja: { $licence }.
get-dicts-source = Źródło: { $url }
get-dicts-search-placeholder = Język lub słownik
get-dicts-row-percent = { $percent }%
get-dicts-row-needs-newer = Wymaga nowszej wersji aplikacji
# The download failed.
get-dicts-failed = Nieudane
get-dicts-note-fetching = Pobieranie listy słowników…
get-dicts-note-stale = To lista z dnia { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = Usunięto { $name }
get-dicts-toast-ready = Gotowy: { $name }
get-dicts-empty-search = Brak pasujących słowników
get-dicts-empty = Brak słowników do pokazania
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, na urządzeniu { $device }: { $unpacked }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = Na urządzeniu { $device }: { $unpacked }.
pack-panel-first = Jest pierwszy na liście słowników.
pack-panel-last = Jest ostatni na liście słowników.
pack-panel-place = Na liście słowników ma numer { $place } z { $count }.
pack-panel-off = Na liście słowników jest wyłączony.
pack-panel-charge = To duży plik. Najpierw podłącz ładowarkę.
# A button: downloads the dictionary. One short word.
pack-panel-get = Pobierz
pack-sheet-needs-newer-verso = Wymaga nowszej wersji aplikacji.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Aktualizuj
get-dicts-action-stop = Stop

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = pon
weekday-short-2 = wt
weekday-short-3 = śr
weekday-short-4 = czw
weekday-short-5 = pt
weekday-short-6 = sob
weekday-short-7 = nd
weekday-long-1 = poniedziałek
weekday-long-2 = wtorek
weekday-long-3 = środa
weekday-long-4 = czwartek
weekday-long-5 = piątek
weekday-long-6 = sobota
weekday-long-7 = niedziela
stats-books-count =
    { $count ->
        [one] { $count } książka
        [few] { $count } książki
       *[many] { $count } książek
    }
stats-books-empty-finished = Nie ma jeszcze ukończonych książek.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes }m
stats-compact-pages = { $pages } s.
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Cel dzienny
stats-days =
    { $count ->
        [one] { $count } dzień
        [few] { $count } dni
       *[many] { $count } dni
    }
stats-empty-note = Otwórz książkę i przeczytaj kilka stron. Tu pojawią się czas czytania, passy i historia.
stats-empty-title = Nie ma jeszcze statystyk
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = Wszystkie
# A choice: only finished books are listed.
stats-filter-finished = Ukończone
# The title of the page that lists only finished books.
stats-books-finished-title = Ukończone
stats-finished-on = Ukończona: { $date }
# What the goal counts: pages, or time.
stats-goal-kind-pages = Strony
stats-goal-kind-time = Czas
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Cel osiągnięty
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } strona
        [few] { $formatted } strony
       *[many] { $formatted } stron
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = Mniej
stats-legend-more = Więcej
stats-no-time-logged = Brak zapisanego czasu
stats-pages =
    { $count ->
        [one] { $formatted } strona
        [few] { $formatted } strony
       *[many] { $formatted } stron
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Usunięta
# A button: deletes the statistics.
stats-reset = Wyzeruj
stats-reset-book-title = Wyzerować statystyki?
stats-reset-book-message = Czas czytania, strony i sesje książki { $title } zostaną usunięte. Daty ukończenia pozostaną. Tego nie można cofnąć.
stats-reset-done = Wyzerowano statystyki czytania
stats-reset-error = Nie udało się wyzerować statystyk
stats-save-goal-error = Nie udało się zapisać celu
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours }h
stats-short-hours-min = { $hours }h { $minutes }m
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = Cały czas
stats-span-month = Miesiąc
stats-span-week = Tydzień
stats-span-year = Rok
stats-status-finished = Ukończona
# A tab: the list of books.
stats-tab-books = Książki
# Between the thousands of a large number: 1,204.
stats-thousands-sep = { "\u00A0" }
stats-title = Statystyki czytania
# Less than a minute, in the shortest form.
stats-under-min-short = <1m
# In place of a book’s title.
stats-untitled = Bez tytułu
# Nothing was read.
stats-zero-mins = 0 min
# The titles of a week and a year; a month’s is its name.
stats-week-this = Ten tydzień
stats-week-last = Zeszły tydzień
stats-weeks-ago =
    { $count ->
        [one] { $count } tydzień temu
        [few] { $count } tygodnie temu
       *[many] { $count } tygodni temu
    }
stats-year-this = Ten rok
stats-year-last = Zeszły rok
stats-years-ago =
    { $count ->
        [one] { $count } rok temu
        [few] { $count } lata temu
       *[many] { $count } lat temu
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 } – { $d2 } { $month }
stats-week-dates-months = { $d1 } { $m1 } – { $d2 } { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = { $time } w tym tygodniu.
stats-week-now-part =
    { $time } w tym tygodniu, głównie { $part ->
        [morning] rano
        [afternoon] po południu
        [evening] wieczorem
       *[night] w nocy
    }.
stats-week-now-book = { $time } w tym tygodniu, głównie z książką { $book }.
stats-week-now-part-book =
    { $time } w tym tygodniu, głównie { $part ->
        [morning] rano
        [afternoon] po południu
        [evening] wieczorem
       *[night] w nocy
    } z książką { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, głównie { $part ->
        [morning] rano
        [afternoon] po południu
        [evening] wieczorem
       *[night] w nocy
    }.
stats-week-past-book = { $time }, głównie z książką { $book }.
stats-week-past-part-book =
    { $time }, głównie { $part ->
        [morning] rano
        [afternoon] po południu
        [evening] wieczorem
       *[night] w nocy
    } z książką { $book }.
stats-week-nothing = W tym tygodniu bez czytania.
stats-week-nothing-past = Ten tydzień minął bez czytania.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } dzień z rzędu
        [few] { $count } dni z rzędu
       *[many] { $count } dni z rzędu
    }
# Under a day’s bar.
stats-today = Dzisiaj
# Over a month: "22 days, 8 in a row". $days is stats-days.
stats-month-line =
    { $days }, { $streak ->
        [one] { $streak } z rzędu
        [few] { $streak } z rzędu
       *[many] { $streak } z rzędu
    }
# After a large number.
stats-total-hours =
    { $count ->
        [one] godzina
        [few] godziny
       *[many] godzin
    }
stats-total-minutes =
    { $count ->
        [one] minuta
        [few] minuty
       *[many] minut
    }
stats-year-finished =
    { $count ->
        [one] { $count } ukończona książka
        [few] { $count } ukończone książki
       *[many] { $count } ukończonych książek
    }
# When the statistics begin. $month is "March 2025".
stats-since = Od: { $month }
# The years before the ones listed.
stats-before-year = Przed { $year }
# Read while the clock was ahead, in more than one later year.
stats-after-year = Po { $year }
stats-when-title = Pora czytania
# Parts of the day, under a chart.
stats-part-morning = Ranek
stats-part-afternoon = Południe
stats-part-evening = Wieczór
stats-part-night = Noc
# $weekday is the full name of a day of the week.
stats-habit-morning = Najczęściej: { $weekday }, rano
stats-habit-afternoon = Najczęściej: { $weekday }, po południu
stats-habit-evening = Najczęściej: { $weekday }, wieczorem
stats-habit-night = Najczęściej: { $weekday }, w nocy
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = dziennie
stats-longest-day = najdłużej
stats-most-in-a-row =
    { $count ->
        [one] dzień z rzędu
        [few] dni z rzędu
       *[many] dni z rzędu
    }
stats-books-finished =
    { $count ->
        [one] ukończona
        [few] ukończone
       *[many] ukończonych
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
stats-book-read = czytania
stats-book-days =
    { $count ->
        [one] dzień
        [few] dni
       *[many] dni
    }
stats-book-pages =
    { $count ->
        [one] strona
        [few] strony
       *[many] stron
    }
# Under a number: words read in a minute.
stats-book-pace = słów na min
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Cel dzienny
# Little room: not longer than the English.
stats-goal-note = Co się liczy i ile
# In place of the daily goal: there is none.
stats-goal-off = Wył.

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = Dodano „{ $title }”.
web-book-added-as = Dodano „{ $title }” (zapisano jako { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = ukończona
web-book-done-rereading = ukończona · czytana ponownie { $percent }%
web-book-download-title = Pobierz { $name }
web-book-finished-title = Ukończona: { $date }
web-book-gave-up = porzucona
web-book-gave-up-progress = porzucona · { $percent }%
web-book-invalid-header = { $name }: ten plik nie jest prawidłowym plikiem { $format }. Inne pliki dodaje się na karcie Pliki.
web-book-new = nierozpoczęta
web-book-not-supported = { $name }: tutaj można dodawać tylko książki EPUB, PDF, FB2, MOBI, KFX, komiksy (CBZ, CBT), Markdown i tekst (TXT). Inne pliki dodaje się na karcie Pliki.
# In place of a file’s name in web-book-download-title.
web-book-word = książkę
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Upuść tu książki albo
web-books-empty = W bibliotece nie ma jeszcze książek.
web-books-formats = Obsługiwane pliki: .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown i .txt.
# A heading over books that aren’t in any folder.
web-books-group-loose = Książki poza folderami
web-books-group-root-loose = { $root } (poza folderami)
web-books-group-store-books = Książki ze sklepu
web-books-readonly-back = Książek nie można zmieniać do restartu aplikacji, ponieważ jej dane zmieniono w Plikach. Na urządzeniu { $device } stuknij „Wstecz”, a potem „Restartuj”.
web-books-search-empty = Żadna książka nie pasuje do „{ $query }”.
web-cancel = Anuluj
web-catalog-add = Dodaj katalog
web-catalog-address = Adres
web-catalog-confirm-delete = Katalog zostanie usunięty. Pobrane książki pozostaną w bibliotece.
web-catalog-delete-failed = Nie udało się usunąć katalogu.
web-catalog-edit = Edytuj { $name }
web-catalog-empty = Nie ma jeszcze katalogów. Dodaj katalog, aby pobierać z niego książki na urządzeniu { $device } przez Wi-Fi.
web-catalog-http-hint = Ten katalog nie jest szyfrowany: login i hasło można odczytać w sieci.
web-catalog-name = Nazwa
web-catalog-password = Hasło
web-catalog-password-hint = Hasło nigdy nie jest ponownie pokazywane: puste pole zachowa zapisane. Ta strona nie jest szyfrowana, więc inni w sieci mogliby odczytać dane logowania: wpisuj je tylko w zaufanej sieci.
web-catalog-password-placeholder = Zapisane (puste pole je zachowa)
# A field: what kind of catalog it is.
web-catalog-preset = Typ
web-catalog-readonly-back = Katalogów nie można zmieniać do restartu aplikacji, ponieważ jej dane zmieniono w Plikach. Na urządzeniu { $device } stuknij „Wstecz”, a potem „Restartuj”.
web-catalog-remove = Usuń
web-catalog-save = Dodaj katalog
web-catalog-save-edited = Zapisano katalog.
web-catalog-save-failed = Nie udało się zapisać katalogu.
web-catalog-saved = Dodano „{ $name }”.
web-catalog-username = Login
web-choose-dest-first = Najpierw wybierz folder docelowy.
web-choose-files = Wybierz pliki
web-close = Zamknij
web-confirm-delete-all-title = Usunąć całą zawartość „{ $name }”?
web-confirm-delete-book = Plik książki i postęp czytania zostaną usunięte z urządzenia { $device }.
web-confirm-delete-dict = Słownik i pamięć podręczna jego indeksu zostaną usunięte z urządzenia { $device }.
web-confirm-delete-file = Plik zostanie usunięty z urządzenia { $device }.
web-confirm-delete-folder-fallback = Folder i cała jego zawartość zostaną usunięte.
web-confirm-delete-koreader = KOReader, wszystkie jego ustawienia, postęp czytania i wyróżnienia znikną. Tego nie można cofnąć.
web-confirm-delete-library = To jest folder biblioteki lub zawiera taki folder: wszystkie książki w nim zostaną usunięte razem z postępem czytania. Tego nie można cofnąć.
web-confirm-delete-link = Łącze zostanie usunięte z urządzenia { $device } (bez pliku, na który wskazuje).
web-confirm-delete-shot = Zrzut ekranu zostanie usunięty z urządzenia { $device }.
web-confirm-delete-title = Usunąć „{ $name }”?
web-create = Utwórz
web-deepl-key-hint = Darmowe klucze (do 500 000 znaków miesięcznie na deepl.com) kończą się na :fx; klucze Pro są wykrywane automatycznie. Języki, których DeepL nie obsługuje, tłumaczy Tłumacz Google. Klucz jest zapisany tylko na tym urządzeniu { $device } i nie trafia do raportów o problemach. Ta strona nie jest szyfrowana, więc inni w sieci mogliby odczytać klucz: wklejaj go tylko w zaufanej sieci.
web-deepl-key-label = Klucz API DeepL
web-deepl-key-placeholder = Wklej klucz API DeepL (darmowe kończą się na :fx)
web-deepl-key-removed = Usunięto klucz API DeepL.
web-deepl-key-saved = Zapisano klucz API DeepL i przełączono na DeepL.
web-deepl-paste-first = Najpierw wklej klucz API DeepL.
web-deepl-remove = Usuń klucz
web-deepl-save = Zapisz klucz
web-deepl-saved-badge = ✓ Zapisano
web-delete = Usuń
web-delete-book-failed = Nie udało się usunąć książki.
web-delete-dict-failed = Nie udało się usunąć słownika.
web-delete-everything = Usuń wszystko
web-delete-failed = Nie udało się usunąć.
web-delete-label = Usuń { $name }
web-delete-shot-failed = Nie udało się usunąć zrzutu ekranu.
web-deleted-item = Usunięto „{ $name }”.
web-dict-fallback-name = słownik
web-dict-incomplete = Pliki słownika są niekompletne.
web-dict-installed = Zainstalowano { $name }.
web-dict-start-failed = Nie udało się rozpocząć przesyłania słownika.
web-dict-unpacking = rozpakowywanie…
web-dict-unsupported-archive = { $name }: nieobsługiwany format archiwum. Najpierw je rozpakuj albo spakuj ponownie jako .zip, .tar.gz lub .tar.bz2.
web-dict-unsupported-file = { $name }: wyślij archiwum .zip, .tar.gz lub .tar.bz2 albo osobne pliki StarDict. Inne pliki dodaje się na karcie Pliki.
web-dict-upload-cancelled = Anulowano przesyłanie słownika.
web-dict-upload-incomplete = Przesyłanie słownika nie zostało ukończone. Spróbuj ponownie.
web-dict-words =
    { $count ->
        [one] { $formatted } słowo
        [few] { $formatted } słowa
       *[many] { $formatted } słów
    }
# Before the button web-choose-files.
web-dicts-drop = Upuść tu archiwum StarDict lub osobne pliki albo
web-dicts-empty = Nie ma jeszcze zainstalowanych słowników.
web-dicts-formats = Obsługiwane pliki: .zip, .tar.gz, .tar.bz2 oraz osobne .ifo/.idx/.dict/.syn.
web-dicts-installed =
    { $count ->
        [one] { $count } zainstalowany słownik
        [few] { $count } zainstalowane słowniki
       *[many] { $count } zainstalowanych słowników
    }
web-dismiss = Zamknij
web-download = Pobierz
web-download-all-zip = Pobierz wszystko (.zip)
web-download-label = Pobierz { $name }
web-enter-name = Wpisz nazwę.
# Before the button web-choose-files.
web-files-drop = Upuść tu pliki albo
web-files-files-count =
    { $count ->
        [one] { $count } plik
        [few] { $count } pliki
       *[many] { $count } plików
    }
web-files-folders-count =
    { $count ->
        [one] { $count } folder
        [few] { $count } foldery
       *[many] { $count } folderów
    }
web-files-locked-place = Tylko do odczytu: aplikacja lub jailbreak wymaga, aby to pozostało bez zmian. Aby móc to zmieniać, włącz tryb programisty: na urządzeniu { $device } stuknij pięć razy wiersz z wersją w menu Ustawienia → Ogólne → Aktualizacje.
web-files-locked-system = Tylko do odczytu, nawet w trybie programisty: system urządzenia { $device } wymaga, aby to pozostało bez zmian.
web-files-live-note-back = Zmiany tutaj zadziałają po restarcie aplikacji: na urządzeniu { $device } stuknij „Wstecz”, a potem „Restartuj”. Do tego czasu karta Książki jest tylko do odczytu.
web-restart-first-back = Najpierw zrestartuj aplikację, aby zastosować zmiany: na urządzeniu { $device } stuknij „Wstecz”.
web-files-protected = Ten folder można otwierać i dodawać do niego pliki, ale nie można zmieniać jego nazwy, przenosić go ani usuwać: potrzebuje go w tym miejscu aplikacja lub { $device }.
web-files-show-hidden = Pokaż ukryte pliki
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Książki
web-files-shortcut-fonts = Czcionki
web-files-shortcut-dictionaries = Słowniki
web-files-shortcut-exports = Eksporty
web-files-shortcut-screenshots = Zrzuty ekranu
web-files-shortcut-sleep = Obrazy uśpienia
web-files-shortcut-reports = Raporty
web-files-shortcut-everything = Wszystko
web-folder-create-failed = Nie udało się utworzyć folderu.
web-folder-created = Utworzono folder „{ $name }”.
web-folder-empty = Ten folder jest pusty.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Cała zawartość tego folderu zostanie usunięta: { $files }, { $folders } ({ $size }).
web-folder-holds-more = Cała zawartość tego folderu zostanie usunięta. Jest w nim więcej, niż udało się policzyć: { $files }, { $folders } ({ $size }).
web-folder-name-placeholder = Nazwa folderu
web-folder-open-failed = Nie udało się otworzyć tego folderu.
web-folder-readonly = Ten folder jest tylko do odczytu.
web-footer-fork = Fork projektu { -original-name }
web-footer-source = Kod źródłowy (AGPLv3)
web-gone-body = Otwórz ponownie Transfer Wi-Fi na urządzeniu { $device }, a potem odśwież tę stronę.
web-gone-title = Transfer Wi-Fi został zatrzymany
web-hl-all = Wszystkie wyróżnienia
web-hl-all-error = Nie udało się wczytać wyróżnień.
web-hl-all-filter-empty = Żadne wyróżnienia nie pasują do tych filtrów.
web-hl-all-results =
    { $count ->
        [one] { $count } wynik
        [few] { $count } wyniki
       *[many] { $count } wyników
    }
web-hl-all-search-label = Szukaj we wszystkich wyróżnieniach
web-hl-all-search-placeholder = Szukaj we wszystkich wyróżnieniach…
web-hl-books-count =
    { $count ->
        [one] { $count } książka z wyróżnieniami
        [few] { $count } książki z wyróżnieniami
       *[many] { $count } książek z wyróżnieniami
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } zakładka
        [few] { $count } zakładki
       *[many] { $count } zakładek
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = Według książek
# Filters over the list: only these show.
web-hl-chip-bookmarks = Zakładki
web-hl-chip-notes = Notatki
web-hl-color-blue = Niebieski
web-hl-color-green = Zielony
web-hl-color-orange = Pomarańczowy
web-hl-color-pink = Różowy
web-hl-color-yellow = Żółty
web-hl-count =
    { $count ->
        [one] { $count } wyróżnienie
        [few] { $count } wyróżnienia
       *[many] { $count } wyróżnień
    }
# A button: copies the text.
web-hl-copy = Kopiuj
# On the same button, for a moment.
web-hl-copied = Skopiowano
web-hl-download-label = Pobierz wyróżnienia: { $name }
web-hl-download-title = Pobierz wyróżnienia w Markdown
web-hl-empty = Nie ma jeszcze wyróżnień.
web-hl-filter-label = Filtruj wyróżnienia
web-hl-notes-count =
    { $count ->
        [one] { $count } notatka
        [few] { $count } notatki
       *[many] { $count } notatek
    }
web-hl-preview-bookmark = Zakładka
web-hl-preview-error = Nie udało się wczytać wyróżnień z tej książki.
web-hl-preview-label = Podgląd wyróżnień: { $name }
web-hl-preview-loading = Wczytywanie wyróżnień…
web-hl-preview-note = Notatka
web-hl-preview-search-empty = Żadne wyróżnienia nie pasują do „{ $query }”.
web-hl-preview-search-label = Szukaj w wyróżnieniach z tej książki
web-hl-preview-search-placeholder = Szukaj w wyróżnieniach…
web-hl-preview-title = Podgląd wyróżnień
web-hl-preview-untitled = Bez tytułu
web-hl-preview-untitled-chapter = Rozdział bez tytułu
web-hl-search-empty = Żadna książka z wyróżnieniami nie pasuje do „{ $query }”.
web-hl-show-more =
    { $count ->
        [one] Pokaż więcej (jeszcze { $count })
        [few] Pokaż więcej (jeszcze { $count })
       *[many] Pokaż więcej (jeszcze { $count })
    }
web-hl-style-highlight = Wyróżnienie
web-hl-style-strikethrough = Przekreślenie
web-hl-style-underline = Podkreślenie
web-hl-view-label = Widok wyróżnień
web-kept-existing = Zachowano plik, który już tam był: { $name }.
web-loading = Wczytywanie…
web-login-busy = Poczekaj chwilę i spróbuj ponownie.
web-login-locked-back = Za dużo błędnych kodów. Logowanie jest zablokowane: na urządzeniu { $device } stuknij „Wstecz” i otwórz Transfer Wi-Fi ponownie, aby dostać nowy kod.
web-login-new-code = Za dużo prób. Urządzenie { $device } pokazuje teraz nowy kod.
web-login-wrong = Ten kod nie zadziałał. Sprawdź kod na urządzeniu { $device }.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
        [one] jeszcze { $count } w kolejce
        [few] jeszcze { $count } w kolejce
       *[many] jeszcze { $count } w kolejce
    }
web-move = Przenieś
web-move-confirm-title = Przenieść „{ $name }”?
web-move-dialog-title = Przenieś „{ $name }”
web-move-failed = Nie udało się przenieść.
web-move-here = Przenieś tutaj
web-move-label = Przenieś { $name }
web-needs-documents-move = { $device } trzyma książki w folderze „documents”: po jego przeniesieniu ekran główny urządzenia ich nie znajdzie.
web-needs-documents-rename = { $device } trzyma książki w folderze „documents”: po zmianie jego nazwy ekran główny urządzenia ich nie znajdzie.
web-needs-koreader-move = KOReader potrzebuje tego folderu: po jego przeniesieniu się nie uruchomi.
web-needs-koreader-rename = KOReader potrzebuje tego folderu: po zmianie jego nazwy się nie uruchomi.
web-needs-library-move-place = To jest folder biblioteki lub zawiera taki folder: po przeniesieniu jego książek nie będzie widać, dopóki nowe miejsce nie zostanie dodane w menu Ustawienia → Biblioteka → Foldery.
web-needs-library-rename-place = To jest folder biblioteki lub zawiera taki folder: po zmianie nazwy jego książek nie będzie widać, dopóki nowe miejsce nie zostanie dodane w menu Ustawienia → Biblioteka → Foldery.
# A button.
web-new-folder-btn = + Nowy folder
web-new-folder-label = Nazwa nowego folderu
web-new-name-label = Nowa nazwa
web-no-folders-here = Nie ma tu folderów.
web-ok = OK
web-provider-google = Tłumacz Google
web-rename = Zmień nazwę
web-rename-confirm-title = Zmienić nazwę „{ $name }”?
web-rename-dialog-title = Zmień nazwę „{ $name }”
web-rename-failed = Nie udało się zmienić nazwy.
web-rename-label = Zmień nazwę: { $name }
web-replace = Zastąp
web-replace-body = W tym folderze jest już plik o tej nazwie.
web-replace-title = Zastąpić „{ $name }”?
web-save = Zapisz
# Before the choice of a folder.
web-save-to = Zapisz w:
web-search-books-label = Szukaj książek
web-search-books-placeholder = Szukaj książek…
web-search-highlighted-label = Szukaj książek z wyróżnieniami
web-settings-catalogs = Katalogi
web-settings-sync = Synchronizacja
web-settings-translation = Tłumaczenie
web-shot-close = Zamknij podgląd
web-shot-next = Następny zrzut ekranu
web-shot-prev = Poprzedni zrzut ekranu
web-shot-view = Pokaż { $name }
web-shot-viewer-label = Podgląd zrzutu ekranu — strzałki w lewo i w prawo przeglądają, Escape zamyka
web-shots-count =
    { $count ->
        [one] { $count } zrzut ekranu
        [few] { $count } zrzuty ekranu
       *[many] { $count } zrzutów ekranu
    }
web-shots-none = Nie ma jeszcze zrzutów ekranu. Na urządzeniu { $device } stuknij kafelek „Zrzut ekranu” w szybkich ustawieniach. Obraz powstanie 5 sekund później.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Najnowsze
web-shots-oldest = Najstarsze
web-shots-sort-label = Sortuj zrzuty ekranu
# A field for the number the device shows.
web-signin-code-label = Kod
web-signin-connect = Połącz
web-signin-prompt = Wpisz kod widoczny na urządzeniu { $device }.
web-signin-warning = Ta strona nie jest szyfrowana: używaj Transferu Wi-Fi tylko w zaufanej sieci.
web-size-b = { $value } B
web-size-gb = { $value } GB
web-size-kb = { $value } KB
web-size-mb = { $value } MB
web-status-battery = bateria { $percent }%
web-status-battery-charging = bateria { $percent }%, ładowanie
# At the top of the page: how much storage is free.
web-status-free = wolne: { $size }
web-sync-address = Adres serwera
web-sync-address-needs-password = Wpisz ponownie hasło do nowego serwera.
web-sync-enter-password = Najpierw wpisz hasło.
web-sync-http-hint = Ten serwer nie jest szyfrowany: dane logowania i miejsca w książkach można odczytać w sieci.
web-sync-koreader-hint = Na urządzeniu { $device } wybrano publiczny serwer KOReadera, więc adres nie jest używany.
web-sync-crosspoint-hint = Na urządzeniu { $device } wybrano serwer CrossPoint Sync, więc adres nie jest używany.
web-sync-readest-hint-place = Logowanie do Readest odbywa się na urządzeniu { $device }: Ustawienia → Synchro → Telefon i inne czytniki.
web-sync-readest-signed-in-hint-place = Zalogowano do Readest. Logowanie i wylogowanie odbywa się na urządzeniu { $device }: Ustawienia → Synchro → Telefon i inne czytniki.
web-sync-login = Logowanie do synchronizacji postępu
web-sync-mode-off-place = Synchronizacja postępu jest wyłączona. Włącz ją i wybierz serwer na urządzeniu { $device }: Ustawienia → Synchro → Telefon i inne czytniki.
web-sync-mode-on-place = Synchronizację włącza się i wyłącza, a serwer wybiera na urządzeniu { $device }: Ustawienia → Synchro → Telefon i inne czytniki.
web-sync-password = Hasło
web-sync-password-hint = Na tym urządzeniu { $device } zapisany jest tylko skrót hasła, a samo hasło nigdy nie jest ponownie pokazywane: puste pole zachowa zapisane. Ta strona nie jest szyfrowana, więc inni w sieci mogliby odczytać dane logowania: wpisuj je tylko w zaufanej sieci.
web-sync-password-placeholder = Zapisane (puste pole je zachowa)
web-sync-readonly-back = Ustawień synchronizacji nie można zmieniać do restartu aplikacji, ponieważ jej dane zmieniono w Plikach. Na urządzeniu { $device } stuknij „Wstecz”, a potem „Restartuj”.
web-sync-save-failed = Nie udało się zapisać ustawień synchronizacji.
sync-web-address-too-long = Adres jest za długi.
sync-web-address-spaces = Adres nie może zawierać spacji.
sync-web-address-scheme = Zacznij adres od https:// lub http://.
sync-web-address-needs-password = Wpisz ponownie hasło do nowego serwera.
sync-web-invalid-username = Nieprawidłowy login.
sync-web-password-empty = Wpisz hasło.
sync-web-password-too-long = Hasło jest za długie.
web-sync-saved = Zapisano dane logowania. Aby je sprawdzić, stuknij „Sprawdź połączenie” na urządzeniu { $device }.
web-sync-username = Login
# Tabs of the page.
web-tab-books = Książki
web-tab-dictionaries = Słowniki
web-tab-files = Pliki
web-tab-highlights = Wyróżnienia
web-tab-screenshots = Zrzuty ekranu
web-tab-settings = Ustawienia
web-translate-hint-deepl = DeepL ({ $tier }) działa dla obsługiwanych języków; pozostałe tłumaczy Tłumacz Google.
web-translate-hint-deepl-no-key = Wybrano DeepL, ale nie zapisano jeszcze klucza API — do czasu wklejenia go poniżej działa Tłumacz Google.
web-translate-hint-google = Działa Tłumacz Google. Nie wymaga klucza API ani konfiguracji.
web-translate-readonly-back = Ustawień tłumaczenia nie można zmieniać do restartu aplikacji, ponieważ jej dane zmieniono w Plikach. Na urządzeniu { $device } stuknij „Wstecz”, a potem „Restartuj”.
web-translate-save-failed = Nie udało się zapisać ustawień tłumaczenia.
web-translate-switched-deepl = Przełączono na DeepL.
web-translate-switched-google = Przełączono na Tłumacza Google.
web-translation-provider = Usługa tłumaczenia
web-upload-cancelled = Anulowano { $name }.
web-upload-failed-status = Przesyłanie nie powiodło się ({ $status }).
web-upload-incomplete = { $name }: przesyłanie nie zostało ukończone. Spróbuj ponownie.
web-uploaded-file = Przesłano { $name }.
# The name of the file follows it.
web-uploading = Przesyłanie

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Tekst
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Czcionka
text-sheet-word-spacing = Odstęp słów
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Z książki
text-sheet-align-left = Do lewej
text-sheet-align-justify = Justuj
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Z książki
text-sheet-para-indent = Wcięcie
text-sheet-para-spaced = Odstęp
text-sheet-para-both = Oba
# A size of letters, in points.
text-sheet-pt = { $value } pt
# The font that is in the book.
font-publisher = Czcionka wydawcy
# In place of the list of fonts.
font-loading = Wczytywanie czcionek…
font-more = Więcej czcionek…
# Shows the next fonts in the same panel.
font-more-shown = Więcej czcionek
font-get-more = Pobierz więcej czcionek
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] { $count } strona do końca rozdziału
        [few] { $count } strony do końca rozdziału
       *[many] { $count } stron do końca rozdziału
    }
reading-bar-chapter-last-page = Ostatnia strona rozdziału
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } z { $total }, { $left }
reading-bar-chapter-count = { $number } z { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Strona { $page }
reading-bar-of-pages = z { $total }
# The time left in the book.
reading-bar-time-left = { $time } do końca
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Spis treści
reader-menu-notes = Notatki
reader-menu-view = Widok
reader-menu-layout = Układ
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Grubość
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Rozmiar
# Line spacing.
text-panel-line-spacing = Interlinia
text-panel-paragraphs = Akapity
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Odstęp akapitów
text-panel-lines = Wiersze
text-panel-hyphens = Dzielenie słów
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Zachowaj z książki
text-panel-keep-margins = Marginesy
# Line spacing.
text-panel-keep-spacing = Interlinia
text-panel-keep-styles = Style
layout-panel-one-more-line = Zmieść jeszcze wiersz
layout-panel-progress-line = Linia postępu
layout-panel-margins = Marginesy, mm
layout-panel-reset-margins = Domyślne marginesy
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Rozdział
layout-part-book = Książka
layout-part-kindle = Kindle
layout-part-title = Tytuł
layout-part-title-pages-left = Tytuł, ile do końca
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] jeszcze { $count }
        [few] jeszcze { $count }
       *[many] jeszcze { $count }
    }
layout-part-pages-left = Strony do końca
layout-part-page = Strona
layout-part-time-left = Czas do końca
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 h
layout-part-12-hours = 12 h
# The value under "Nothing".
layout-part-empty = puste
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Górny pasek
layout-bar-bottom = Dolny pasek
# The free space beside, over and under the text. One word.
layout-margin-side = Boczny
layout-margin-top = Górny
layout-margin-bottom = Dolny
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = Wył.
layout-progress-top = Góra
layout-progress-bottom = Dół
# A tile: this part of the bar stays empty.
layout-picker-nothing = Nic
# A switch: small marks on the progress line.
layout-chapter-marks = Znaczniki rozdziałów
layout-chapter-marks-note = Początki rozdziałów.
layout-two-pages = Dwie strony w poziomie
# While it works, here and in reader-laying-out.
reader-opening-book = Otwieranie książki
reader-laying-out = Układanie tekstu…
# In place of the title of a book that has none.
reader-book-fallback = Książka
reader-save-place-error = Nie udało się zapisać miejsca
reader-save-text-error = Nie udało się zapisać ustawień tekstu
reader-open-picture-error = Nie udało się otworzyć tego obrazu
reader-no-panels-found = Na tej stronie nie znaleziono kadrów
reader-select-text-error = Nie udało się zaznaczyć tekstu
reader-highlight-style-error = Nie udało się zapamiętać stylu wyróżnienia
reader-save-dict-set-error = Nie udało się zapisać zestawu słowników dla tej książki
reader-save-wiki-lang-error = Nie udało się zapisać języka Wikipedii dla tej książki
reader-save-translate-lang-error = Nie udało się zapisać języka tłumaczenia
reader-save-translate-service-error = Nie udało się zapisać usługi tłumaczenia
reader-save-card-size-error = Nie udało się zapisać rozmiaru okienka
# A tile that goes back to the place left before.
reader-way-back = Wstecz
# On a tile that goes back there, beside an arrow.
reader-way-page = Strona { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Cała strona
# A place another device sent. $device is its name.
reader-way-device = { $device }: strona { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $time }, w ciągu { $days } { $days ->
        [one] dnia
        [few] dni
       *[many] dni
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Główna
end-next-in-folder = Następna w folderze
end-finished = Ukończona
offer-lost = Nie znaleziono miejsca z KOReadera. Otwarto na początku.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Inne urządzenie
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } jest dalej
offer-is-behind = { $device } jest wcześniej
offer-amazon-ahead = Czytnik Amazona jest dalej
offer-amazon-behind = Czytnik Amazona jest wcześniej
# A device whose name isn’t known, here and below.
offer-other-ahead = Inne urządzenie jest dalej
offer-other-behind = Inne urządzenie jest wcześniej
# The place on the other device.
offer-page = Strona { $page }, { $percent }%
# The two answers: open that page, or not.
offer-go-there = Przejdź tam
offer-stay-here = Zostań tutaj
# The buttons under a picture shown full screen.
image-smaller = Pomniejsz
# The whole picture shows. The button is white then.
image-fit = Dopasuj
# Under "2×": back to the whole picture.
image-fit-again = Dopasuj
image-bigger = Powiększ
# A quarter turn.
image-turn = Obróć
# Cuts the empty edges off.
image-trim = Przytnij
bookmark-remove-question = Usunąć zakładkę?
# $note is the first words of it.
bookmark-remove-note = Zniknie też jej notatka: „{ $note }”
bookmark-remove-several = Usunąć zakładki z tej strony?
bookmark-remove-several-note = Znikną też notatki: „{ $note }”
bookmark-remove-action = Usuń
highlight-remove-question = Usunąć wyróżnienie?
# $note is the first words of it.
highlight-remove-note = Zniknie też jego notatka: „{ $note }”
# The title of the page that searches in a book.
search-page-title = Szukaj
search-placeholder = Słowo lub fraza
# A button: back to the list of what was found.
search-results = Wyniki
# A button on the bar over the page: end the search and keep reading here.
search-stay = Zostań tutaj
search-counter = { $current } z { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = Nie udało się przeszukać tej książki
search-nothing-line = Spróbuj innego słowa lub mniej liter.
search-searching = Szukanie… { $percent }%
search-found-so-far =
    { $count ->
        [one] { $count } wynik, { $percent }%
        [few] { $count } wyniki, { $percent }%
       *[many] { $count } wyników, { $percent }%
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] { $count } wynik
        [few] { $count } wyniki
       *[many] { $count } wyników
    }
search-first-matches =
    { $count ->
        [one] Pierwszy { $count } wynik
        [few] Pierwsze { $count } wyniki
       *[many] Pierwsze { $count } wyników
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Notatki
# The title of the page to write a note on.
notes-note-title = Notatka
notes-bookmark-label = Zakładka
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Wyróżnienie
bookmark-not-ready = Zakładki nie są jeszcze gotowe. Spróbuj ponownie za chwilę.
notes-not-ready = Wyróżnień nie można jeszcze zapisać. Spróbuj ponownie za chwilę.
notes-highlight-missing = Tego wyróżnienia już tu nie ma.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Wszystkie
notes-filter-highlights = Wyróżnienia
notes-filter-bookmarks = Zakładki
# Buttons, here and in notes-export.
notes-import = Importuj
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Pokaż
notes-export = Eksportuj
notes-exporting = Eksportowanie…
notes-exported-to = Wyeksportowano do { $path }
notes-export-error = Nie udało się wyeksportować: { $error }
notes-open-page = Otwórz stronę { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Usuń
notes-add-note = Dodaj notatkę
notes-edit-note = Edytuj notatkę
notes-delete-note = Usuń notatkę
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Zachować zmiany?
notes-leave-it = Odrzuć
# A button: changes where the highlight starts and ends.
notes-adjust = Zmień zakres
notes-retry-saving = Zapisz ponownie
notes-koreader-path-placeholder = Ścieżka metadanych KOReadera
notes-write-placeholder = Napisz notatkę
# In place of a page’s number, while it is looked for.
notes-locating = Szukanie…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Nie znaleziono
notes-unresolved-count =
    { $count ->
        [one] W książce nie znaleziono { $count } notatki
        [few] W książce nie znaleziono { $count } notatek
       *[many] W książce nie znaleziono { $count } notatek
    }
notes-blank-page = Strona bez tekstu
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (w książce { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Skreślenie
notes-no-highlights-in-color = Brak wyróżnień w tym kolorze
notes-empty-highlights = Nie ma jeszcze wyróżnień
notes-empty-bookmarks = Nie ma jeszcze zakładek
notes-empty-title = Nie ma jeszcze notatek
notes-empty-hint = Aby wyróżnić tekst, przytrzymaj słowo i przeciągnij. Aby dodać zakładkę, stuknij prawy górny róg strony.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Aby wyróżnić tekst, przytrzymaj słowo i przeciągnij. Aby dodać zakładkę, wybierz „Zakładka” w menu.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Aby dodać zakładkę, stuknij prawy górny róg strony.
notes-empty-bookmark-hint-menu = Aby dodać zakładkę, wybierz „Zakładka” w menu.
notes-loading = Wczytywanie notatek…
notes-load-error = Nie udało się wczytać wyróżnień: { $error }
# Short messages, here and in notes-removed.
notes-saved = Zapisano
notes-removed = Usunięto
notes-saved-after-retry = Zapisano przy kolejnej próbie
notes-save-error = Nie udało się zapisać wyróżnień i notatek: { $error }
notes-bookmark-error = Nie udało się dodać zakładki: { $error }
notes-limit-note =
    { $limit ->
        [one] Notatka może mieć najwyżej { $limit } znak.
        [few] Notatka może mieć najwyżej { $limit } znaki.
       *[many] Notatka może mieć najwyżej { $limit } znaków.
    }
notes-import-validating = Odczytywanie i sprawdzanie…
notes-import-error =
    Nie udało się pokazać podglądu importu: { $error }

    Aby kontynuować, otwórz podgląd ponownie.
notes-import-nothing = Nie znaleziono notatek KOReadera do tej książki.
notes-import-path-changed = Ścieżka się zmieniła. Otwórz podgląd nowego pliku, aby zobaczyć jego zawartość.
notes-import-choose-file = Wybierz plik metadata.epub.lua i otwórz podgląd importu.
notes-import-confirm = Potwierdź import
notes-import-preview = Podgląd importu
notes-import-text-changed = Układ tekstu się zmienił. Otwórz podgląd importu ponownie.
notes-import-highlights-changed = Wyróżnienia się zmieniły. Otwórz podgląd importu ponownie.
notes-import-summary =
    Nowe: { $highlights ->
        [one] { $highlights } wyróżnienie
        [few] { $highlights } wyróżnienia
       *[many] { $highlights } wyróżnień
    }, { $bookmarks ->
        [one] { $bookmarks } zakładka
        [few] { $bookmarks } zakładki
       *[many] { $bookmarks } zakładek
    } · Już zaimportowane: { $duplicates } · Nie znaleziono: { $unresolved } · Nieobsługiwane: { $unsupported }
notes-import-unresolved-highlights = Wyróżnienia, których nie znaleziono, są importowane bez strony.
notes-import-unresolved-bookmarks = Zakładki, których nie znaleziono, są pomijane.
notes-import-one-way = Import w jedną stronę. Pliki KOReadera się nie zmienią.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Poprzednia
extend-page-on = Następna
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Przeciągnij koniec albo zmień stronę
# Buttons that end the selection, here and to extend-cancel.
extend-done = Gotowe
extend-save = Zapisz
extend-cancel = Anuluj

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Usuń
# In place of an author’s name.
book-author-unknown = Nieznany autor
book-details-amazon = Otwiera się w czytniku Amazona.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Autor
book-fact-days-read = Dni czytania
book-fact-file = Plik
book-fact-first-read = Rozpoczęta
book-fact-format = Format
book-fact-language = Język
book-fact-metadata-error = Błąd metadanych
# How fast the book is read.
book-fact-pace = Tempo czytania
book-fact-pace-value = { $pace } słów/min
book-fact-pages-read = Przeczytane strony
book-fact-series = Seria
# Reading, finished and so on.
book-fact-status = Status
book-fact-status-pinned = { $status } (przypięta do Głównej)
book-fact-status-removed = { $status } (zdjęta z Głównej)
book-fact-time-read = Czas czytania
book-fact-title = Tytuł
book-stats-heading = Statystyki czytania
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Ukończona
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = czytana ponownie { $percent }%
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Dodano: { $when }
# A button at the bottom of Home.
home-card-library = Biblioteka
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Statystyki
home-catalogs-line = Pobierz książki z katalogów
home-choose-folders = Wybierz foldery
home-choose-folders-line = Jeśli książki są już na urządzeniu { $device }
home-empty-formats = Obsługiwane są EPUB, PDF, FB2, MOBI, AZW3, KFX, komiksy, Markdown i pliki tekstowe.
home-empty-line = Tu będą książki
home-empty-title = Nie ma jeszcze książek
home-folder-missing = Nie znaleziono folderu biblioteki. Mógł zostać przeniesiony, usunięty lub dostać inną nazwę.
home-looking-line = Pojawią się tutaj
home-looking-note = Przy wielu książkach może to potrwać kilka minut.
home-looking-title = Szukanie książek
home-open-library-prompt = Otwórz książkę z Biblioteki, aby zacząć czytać
home-page-of = Strona { $page } z { $pages }
home-send-books = Wyślij książki przez Wi-Fi
home-send-books-line = Z telefonu lub komputera
# Beside the cover of a book that isn’t started.
home-start-reading = Zacznij czytać
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = { $time } do końca
# The name of the page Home, on the bar at the bottom.
home-title = Główna
# A book of a series, on Home.
home-volume = Tom { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Ukończona
nav-goal-min = { $done } z { $goal } min
nav-goal-pages =
    { $count ->
        [one] { $done } z { $goal } strony
        [few] { $done } z { $goal } stron
       *[many] { $done } z { $goal } stron
    }
# A button while selecting books and folders: selects all of them.
library-action-all = Wszystkie
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Usuń
library-action-details = Szczegóły
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Ukończona
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Porzucona
library-action-move = Przenieś
library-action-open = Otwórz
library-action-select = Zaznacz
library-action-synopsis = Opis
# A button: to the page before.
library-back = Wstecz
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Przeglądaj
library-browse-files = Foldery i pliki
library-browse-show = Pokaż
library-browse-sort = Sortuj
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Zachowaj oba
library-count-finished =
    { $count ->
        [one] { $count } ukończona
        [few] { $count } ukończone
       *[many] { $count } ukończonych
    }
library-count-items =
    { $count ->
        [one] { $count } element
        [few] { $count } elementy
       *[many] { $count } elementów
    }
library-count-other-files =
    { $count ->
        [one] { $count } inny plik
        [few] { $count } inne pliki
       *[many] { $count } innych plików
    }
# While the contents of a folder are counted.
library-counting = Liczenie…
library-delete-book-error = Nie udało się usunąć książki: { $error }
library-delete-book-text = Książka zniknie z urządzenia { $device } razem z zapisanym w niej miejscem.
library-delete-folder-books =
    { $count ->
        [one] Folder i książka w nim znikną z urządzenia { $device } razem z zapisanym w niej miejscem.
        [few] Folder i { $count } książki w nim znikną z urządzenia { $device } razem z zapisanymi w nich miejscami.
       *[many] Folder i { $count } książek w nim znikną z urządzenia { $device } razem z zapisanymi w nich miejscami.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = Folder i cała jego zawartość znikną z urządzenia { $device }: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] Folder jest pusty. Zniknie z urządzenia { $device }.
        [one] Folder i pusty folder w nim znikną z urządzenia { $device }.
        [few] Folder i { $count } puste foldery w nim znikną z urządzenia { $device }.
       *[many] Folder i { $count } pustych folderów w nim znikną z urządzenia { $device }.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Usunięto przed zatrzymaniem: { $books }
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = Jest w nim też: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] Z urządzenia { $device } znikną: { $items }.
        [one] Z urządzenia { $device } znikną razem z miejscem zapisanym w książce: { $items }.
        [few] Z urządzenia { $device } znikną razem z miejscami zapisanymi w książkach: { $items }.
       *[many] Z urządzenia { $device } znikną razem z miejscami zapisanymi w książkach: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] Usunąć { $count } element?
        [few] Usunąć { $count } elementy?
       *[many] Usunąć { $count } elementów?
    }
library-delete-title = Usunąć „{ $name }”?
library-deleted-book-keep-sidecar = Usunięto „{ $name }”, ale nie udało się usunąć danych KOReadera
# $items is library-count-items: “3 items”.
library-deleted-items = Usunięto: { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = Usunięto: { $items } · Zostały dane KOReadera: { $books }
library-deleted-name = Usunięto „{ $name }”
# While it works, here and in the other short texts with “…”.
library-deleting = Usuwanie…
library-empty-folder = Ten folder jest pusty
library-empty-folder-line = Aby przenieść tu książkę, przytrzymaj ją w bibliotece i wybierz „Przenieś”.
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = Brak gatunków. Pochodzą ze znaczników w książkach: tematów EPUB, etykiet calibre, tagów Markdown.
library-empty-group = Ta grupa jest pusta
library-empty-series = Brak serii. Pochodzą z metadanych EPUB, FB2 i calibre.
library-finding-books = Szukanie książek
library-finish-body =
    { $count ->
        [one] Nieukończona jeszcze książka zostanie oznaczona jako ukończona. Zapisane w niej miejsce się nie zmieni.
        [few] { $count } nieukończone jeszcze książki zostaną oznaczone jako ukończone. Zapisane w nich miejsca się nie zmienią.
       *[many] { $count } nieukończonych jeszcze książek zostanie oznaczonych jako ukończone. Zapisane w nich miejsca się nie zmienią.
    }
library-finish-body-uncounted = Nieukończone jeszcze książki zostaną oznaczone jako ukończone. Zapisane w nich miejsca się nie zmienią.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] Ukończyć { $count } element?
        [few] Ukończyć { $count } elementy?
       *[many] Ukończyć { $count } elementów?
    }
library-finish-title = Ukończyć „{ $name }”?
# The answer that does it, under library-finish-title.
library-finish-answer = Ukończone
library-finished-of = Ukończone: { $finished } z { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = Utworzono folder
library-folder-renamed = Zmieniono nazwę folderu
# What became of a book: stopped reading without finishing it.
library-gave-up = Porzucona
library-go-to-a-letter = Przejdź do litery
library-go-to-a-page = Przejdź do strony
# Under the name of a held book: where it is.
library-held-in = Folder: { $place }
# Under Delete: changes nothing.
library-keep = Zachowaj
library-leave-as-is = Bez zmian
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } i { $last }
library-loading-states = Wczytywanie stanów czytania…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Oznaczono jako porzuconą
library-marked-finished = Oznaczono jako ukończoną
library-marked-books-finished =
    { $count ->
        [one] Oznaczono { $count } książkę jako ukończoną
        [few] Oznaczono { $count } książki jako ukończone
       *[many] Oznaczono { $count } książek jako ukończone
    }
library-marked-books-unfinished =
    { $count ->
        [one] Oznaczono { $count } książkę jako nieukończoną
        [few] Oznaczono { $count } książki jako nieukończone
       *[many] Oznaczono { $count } książek jako nieukończone
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] „{ $name }”: oznaczono { $count } książkę jako ukończoną
        [few] „{ $name }”: oznaczono { $count } książki jako ukończone
       *[many] „{ $name }”: oznaczono { $count } książek jako ukończone
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] „{ $name }”: oznaczono { $count } książkę jako nieukończoną
        [few] „{ $name }”: oznaczono { $count } książki jako nieukończone
       *[many] „{ $name }”: oznaczono { $count } książek jako nieukończone
    }
library-marked-unfinished = Oznaczono jako nieukończoną
library-marking-progress = Oznaczanie „{ $name }”…
library-marking-several = Oznaczanie…
library-missing-folders-hint =
    { $count ->
        [one] Wybierz foldery ponownie albo, jeśli folder wrócił, przeskanuj bibliotekę.
        [few] Wybierz foldery ponownie albo, jeśli wróciły, przeskanuj bibliotekę.
       *[many] Wybierz foldery ponownie albo, jeśli wróciły, przeskanuj bibliotekę.
    }
library-missing-folders-line1 =
    { $count ->
        [one] Nie znaleziono folderu biblioteki { $paths }. Mógł zostać przeniesiony, usunięty lub dostać inną nazwę.
        [few] Nie znaleziono folderów biblioteki { $paths }. Mogły zostać przeniesione, usunięte lub dostać inne nazwy.
       *[many] Nie znaleziono folderów biblioteki { $paths }. Mogły zostać przeniesione, usunięte lub dostać inne nazwy.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = Przenoszony
library-move-cancelled =
    { $skipped ->
        [0] Przeniesiono: { $moved } z { $total } · Reszta została na miejscu
        [one] Przeniesiono: { $moved } z { $total } · Pominięto: { $skipped } · Reszta została na miejscu
        [few] Przeniesiono: { $moved } z { $total } · Pominięto: { $skipped } · Reszta została na miejscu
       *[many] Przeniesiono: { $moved } z { $total } · Pominięto: { $skipped } · Reszta została na miejscu
    }
# What is asked, on the bar at the bottom.
library-move-choose = Wybierz folder
# A button.
library-move-here = Przenieś tutaj
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = Już tu jest
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = Nowy folder w { $folder }
library-move-one = Przenieś { $name }
library-move-one-to = Przenieś { $name } do { $folder }
library-move-several-to =
    { $count ->
        [one] Przenieś { $count } element do { $folder }
        [few] Przenieś { $count } elementy do { $folder }
       *[many] Przenieś { $count } elementów do { $folder }
    }
library-move-they-are-here = Już tu są
# The page to choose a folder on.
library-move-to = Przenieś do
library-moved-items =
    { $skipped ->
        [0] Przeniesiono: { $items }
        [one] Przeniesiono: { $items } · Pominięto: { $skipped }
        [few] Przeniesiono: { $items } · Pominięto: { $skipped }
       *[many] Przeniesiono: { $items } · Pominięto: { $skipped }
    }
# A button and a title.
library-new-folder-title = Nowy folder
# In place of a number of books.
library-no-books-short = Brak książek
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = Nieukończona
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Poza Główną
# A short message: the open book’s file is gone.
library-open-book-removed = Książka została usunięta
library-open-state-unreadable = Nie udało się odczytać zapisanego miejsca w tej książce. Spróbuj ponownie za chwilę.
# Why is on the line under it.
library-cannot-open = Nie można otworzyć „{ $name }”
library-looking = Szukanie książek…
# A group of the books that fit in no other.
library-other-books = Inne książki
# A button on a held book: keep it on Home.
library-pin = Przypnij
library-pin-limit =
    { $max ->
        [one] Można przypiąć najwyżej { $max } książkę. Najpierw odepnij jedną.
        [few] Można przypiąć najwyżej { $max } książki. Najpierw odepnij jedną.
       *[many] Można przypiąć najwyżej { $max } książek. Najpierw odepnij jedną.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Przypięto do Głównej
library-removed-from-home = Zdjęto z Głównej
# A button on a held folder: one short word.
library-rename = Zmień nazwę
# A button: looks for books once more.
library-rescan = Przeskanuj
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Tylko dane KOReadera
library-same-name-file = Plik o tej nazwie
library-same-name-folder = Folder o tej nazwie
# A switch: the next answer counts for the rest too.
library-same-name-others = Tak samo dla pozostałych
library-same-name-progress = Przeniesiono { $moved } z { $total }
library-same-name-skip = Pomiń
library-same-name-stop = Zatrzymaj
library-same-name-title = { $name } już tam jest
library-save-choices-error = Nie udało się zapisać sortowania i widoku: { $error }
library-save-nav-error = Nie udało się zapisać miejsca w bibliotece: { $error }
library-save-status-error = Nie udało się zapisać statusu książki: { $error }
# A heading over earlier searches.
library-search-before = Poprzednie wyszukiwania
# A heading over the parts of the library to search.
library-search-in = Szukaj w
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Ostatnio dodane
library-search-nothing = Brak wyników
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = Brak wyników w: { $place }
# A button under library-search-nothing-in.
library-search-everywhere = Szukaj wszędzie
library-search-nothing-line = Spróbuj mniej liter albo innego tytułu lub autora.
library-search-placeholder = Tytuł, autor, seria lub gatunek
# A button: takes an earlier search off the list.
library-search-remove = Usuń
library-search-remove-all = Usuń wszystkie
# A title and a button.
library-search-title = Szukaj
library-selection-changed = Zaznaczenie się zmieniło; wybierz ponownie
library-selection-count =
    { $count ->
        [one] Zaznaczono { $count }
        [few] Zaznaczono { $count }
       *[many] Zaznaczono { $count }
    }
library-selection-hint = Stuknij książkę lub folder, aby dodać
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Ukończona
library-synopsis-empty = Ta książka nie ma opisu
library-synopsis-empty-sheet = Ta książka nie ma opisu.
library-synopsis-error = Nie udało się odczytać opisu: { $error }
# The name of the page Library.
library-title = Biblioteka
library-unfinish-body =
    { $count ->
        [one] Książka zostanie oznaczona jako nieukończona. Otworzy się w miejscu, w którym przerwano czytanie.
        [few] { $count } książki zostaną oznaczone jako nieukończone. Każda otworzy się w miejscu, w którym przerwano czytanie.
       *[many] { $count } książek zostanie oznaczonych jako nieukończone. Każda otworzy się w miejscu, w którym przerwano czytanie.
    }
library-unfinish-body-uncounted = Książki zostaną oznaczone jako nieukończone. Każda otworzy się w miejscu, w którym przerwano czytanie.
library-unfinish-title = Cofnąć ukończenie?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Nieukończone
library-unpinned = Odpięto od Głównej
# A short message after Rescan.
library-updated = Zaktualizowano bibliotekę
# How the library looks: as covers, or as a list.
library-view-covers = Okładki
library-view-list = Lista
