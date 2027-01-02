### Verso UI Localization (Catalan)
### To add a new language, copy this file to `crates/verso/locales/<code>.ftl`,
### set `locale-name` to its autonym, and translate the messages.
### TRANSLATING.md at the top of the repository explains the details.

## Locale Metadata

locale-name = Català
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Cancel·la
# On the keyboard: closes it.
action-done = Fet
action-ok = D’acord
action-save = Desa
common-cancel = Cancel·la
common-close = Tanca
# A button that shows more about it.
common-details = Detalls
common-ok = D’acord
common-try-again = Torna-ho a provar
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Desactivat
# The same for one that is on.
switch-on = Activat

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = gen.
month-short-2 = febr.
month-short-3 = març
month-short-4 = abr.
month-short-5 = maig
month-short-6 = juny
month-short-7 = jul.
month-short-8 = ag.
month-short-9 = set.
month-short-10 = oct.
month-short-11 = nov.
month-short-12 = des.
# The name of a month alone or before the year: “January 2026”.
month-long-1 = gener
month-long-2 = febrer
month-long-3 = març
month-long-4 = abril
month-long-5 = maig
month-long-6 = juny
month-long-7 = juliol
month-long-8 = agost
month-long-9 = setembre
month-long-10 = octubre
month-long-11 = novembre
month-long-12 = desembre
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = de gener
month-genitive-2 = de febrer
month-genitive-3 = de març
month-genitive-4 = d’abril
month-genitive-5 = de maig
month-genitive-6 = de juny
month-genitive-7 = de juliol
month-genitive-8 = d’agost
month-genitive-9 = de setembre
month-genitive-10 = d’octubre
month-genitive-11 = de novembre
month-genitive-12 = de desembre
date-release = { $day } { $month } de { $year }
clock-date = { $day } { $month } de { $year }
clock-date-short = { $day } { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } a. m.
clock-pm = { $time } p. m.
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = avui a les { $time }
clock-since-yesterday = ahir a les { $time }
clock-since-month-day = { $day } { $month }
clock-since-date = { $day } { $month } de { $year }
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = avui
clock-ago-yesterday = ahir
clock-ago-days =
    { $count ->
        [one] fa { $count } dia
       *[other] fa { $count } dies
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
book-series-number = { $series } · Llibre { $number }
# How the library is grouped: names of lists, here and to browse-status.
browse-folders = Carpetes
browse-all-books = Tots els llibres
browse-authors = Autors
browse-series = Sèries
browse-genres = Gèneres
browse-status = Estat
browse-count-folders =
    { $count ->
        [one] { $count } carpeta
       *[other] { $count } carpetes
    }
browse-count-books =
    { $count ->
        [one] { $count } llibre
       *[other] { $count } llibres
    }
browse-count-authors =
    { $count ->
        [one] { $count } autor
       *[other] { $count } autors
    }
browse-count-series =
    { $count ->
        [one] { $count } sèrie
       *[other] { $count } sèries
    }
browse-count-genres =
    { $count ->
        [one] { $count } gènere
       *[other] { $count } gèneres
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Llegint
status-not-started = Sense començar
status-finished = Acabat
status-gave-up = Abandonat
library-unknown-author = Autor desconegut
# A group of the books that have no series.
library-not-in-a-series = Sense sèrie
# In place of a book’s language.
library-language-unknown = Desconegut
library-language-detected = { $language } (detecció automàtica)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (detecció automàtica; a les metadades: { $tagged })
language-name-af = afrikaans
language-name-ak = àkan
language-name-sq = albanès
language-name-am = amhàric
language-name-ar = àrab
language-name-hy = armeni
language-name-az = àzeri
language-name-eu = basc
language-name-be = belarús
language-name-bn = bengalí
language-name-bs = bosnià
language-name-br = bretó
language-name-bg = búlgar
language-name-my = birmà
language-name-ca = català
language-name-zh = xinès
language-name-hr = croat
language-name-cs = txec
language-name-da = danès
language-name-nl = neerlandès
language-name-en = anglès
language-name-eo = esperanto
language-name-et = estonià
language-name-fo = feroès
language-name-fi = finès
language-name-fr = francès
language-name-fy = frisó
language-name-gl = gallec
language-name-ka = georgià
language-name-de = alemany
language-name-el = grec
language-name-gu = gujarati
language-name-he = hebreu
language-name-hi = hindi
language-name-hu = hongarès
language-name-is = islandès
language-name-id = indonesi
language-name-ga = irlandès
language-name-it = italià
language-name-ja = japonès
language-name-jv = javanès
language-name-kn = kannada
language-name-kk = kazakh
language-name-km = khmer
language-name-ko = coreà
language-name-ky = kirguís
language-name-lo = lao
language-name-la = llatí
language-name-lv = letó
language-name-lt = lituà
language-name-lb = luxemburguès
language-name-mk = macedoni
language-name-ms = malai
language-name-ml = malaiàlam
language-name-mt = maltès
language-name-mr = marathi
language-name-mn = mongol
language-name-ne = nepalès
language-name-no = noruec
language-name-nb = noruec bokmål
language-name-nn = noruec nynorsk
language-name-oc = occità
language-name-or = odia
language-name-fa = persa
language-name-pl = polonès
language-name-pt = portuguès
language-name-pa = panjabi
language-name-ro = romanès
language-name-ru = rus
language-name-gd = gaèlic escocès
language-name-sr = serbi
language-name-sn = xona
language-name-si = singalès
language-name-sk = eslovac
language-name-sl = eslovè
language-name-es = castellà
language-name-sw = suahili
language-name-sv = suec
language-name-tl = tagal
language-name-tg = tadjik
language-name-ta = tàmil
language-name-tt = tàtar
language-name-te = telugu
language-name-th = tailandès
language-name-tr = turc
language-name-tk = turcman
language-name-uk = ucraïnès
language-name-ur = urdú
language-name-uz = uzbek
language-name-vi = vietnamita
language-name-cy = gal·lès
language-name-yi = ídix
language-name-zu = zulu
# What books are sorted by, here and to sort-recently-added.
sort-title = Títol
sort-author = Autor
sort-series = Sèrie
sort-recently-read = Llegit recentment
sort-recently-added = Afegit recentment
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Autor
bar-item-percent = Percentatge
bar-item-book-page = Pàgina del llibre
bar-item-battery = Bateria
reader-bar-pages-left =
    { $count ->
        [one] falta { $count } pàg.
       *[other] falten { $count } pàg.
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] falta { $count } pàg.
       *[other] falten { $count } pàg.
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, vinyeta { $number } de { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, part { $number } de { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = { $time } restants del capítol
reader-bar-time-left-book = { $time } restants del llibre
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Ressaltat
annotation-style-underline = Subratllat
annotation-style-strikethrough = Ratllat
color-yellow = Groc
color-orange = Taronja
color-blue = Blau
color-pink = Rosa
color-green = Verd
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = Desactivat
auto-rotate-portrait = Vertical
auto-rotate-landscape = Horitzontal
auto-rotate-all = Qualsevol

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = La Wi-Fi està desactivada. Activa-la per comprovar si hi ha actualitzacions.
update-err-not-connected = La Wi-Fi encara no s’ha connectat a cap xarxa.
update-err-no-connection = No s’ha pogut establir la connexió Wi-Fi. Comprova que tinguis una xarxa desada a l’abast.
update-err-timeout = El servidor d’actualitzacions ha trigat massa a respondre.
update-err-unreachable = No s’ha pogut contactar amb el servidor d’actualitzacions. La xarxa està connectada?
update-err-tls = No s’ha pogut establir una connexió segura. Comprova la data i l’hora del { $device }.
update-err-not-found = No s’ha trobat cap actualització al servidor.
update-err-http-status = Hi ha hagut un problema amb el servidor d’actualitzacions (error { $code }).
update-err-too-large = El servidor d’actualitzacions ha enviat un fitxer més gran del que s’esperava.
update-err-insecure = L’adreça d’actualització no és segura (HTTPS).
update-err-fetch-other = No s’ha pogut baixar la informació de la versió.
update-err-no-keys = Aquesta compilació no té claus de verificació i no pot comprovar si hi ha actualitzacions.
update-err-needs-newer = Aquesta versió requereix un { -app-name } més recent. Instal·la’l manualment.
update-err-manifest = La informació de la versió està malmesa.
update-err-unsigned = La versió no està signada per { -app-name } i s’ha ignorat.
update-err-stale = El servidor ha ofert una versió més antiga que l’anterior i s’ha ignorat.
update-err-unread = No s’ha pogut llegir el registre d’actualitzacions de { -app-name }. Torna-ho a provar d’aquí a un minut.
# What went wrong with the last check, a sentence.
update-err-unknown = L’última comprovació ha fallat.
update-status-checking = S’està comprovant…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Últim intent: { $tried }. { $error }
update-status-error-checked = { $error } Última comprovació: { $checked }.
update-status-error-tried-checked = Últim intent: { $tried }. { $error } Última comprovació: { $checked }.
update-status-available = Ja està disponible { -app-name } { $version } (baixada de { $size }).
update-status-available-checked = Ja està disponible { -app-name } { $version } (baixada de { $size }). Última comprovació: { $checked }.
update-status-available-skipped = Ja està disponible { -app-name } { $version } (baixada de { $size }). T’has saltat aquesta versió.
update-status-available-skipped-checked = Ja està disponible { -app-name } { $version } (baixada de { $size }). T’has saltat aquesta versió. Última comprovació: { $checked }.
update-status-from-file = Ja pots instal·lar { -app-name } { $version } des d’un fitxer del { $device }.
update-status-from-file-blocked = { -app-name } { $version } és al { $device }, però falten fitxers per instal·lar-lo.
update-status-up-to-date = Al dia. Última comprovació: { $checked }.
update-status-never-checked = Encara no s’ha comprovat.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = La Wi-Fi està desactivada
update-dl-title-not-connected = La Wi-Fi no està connectada
update-dl-title-no-connection = No s’ha pogut establir la connexió Wi-Fi
update-dl-title-tls = No s’ha pogut establir una connexió segura
update-dl-title-server = No s’ha pogut contactar amb el servidor d’actualitzacions
update-dl-title-verification = L’actualització no ha superat la verificació
update-dl-title-refused = No es pot instal·lar aquesta actualització
update-dl-title-unread = No s’ha pogut llegir el registre d’actualitzacions
update-dl-title-low-battery = Queda poca bateria
update-dl-title-no-space = No hi ha prou espai
update-dl-title-up-to-date = Ja està al dia
update-dl-title-newer = Ha sortit una versió més recent
update-dl-title-update-first = Actualitza { -app-name } primer
update-dl-title-already-installed = Ja està instal·lat
update-dl-title-unavailable = No disponible
update-dl-title-already-removed = Ja s’ha suprimit
update-dl-title-stopped = La baixada s’ha interromput
update-dl-title-save = No s’ha pogut desar l’actualització
update-dl-title-cancelled = Actualització cancel·lada
update-dl-err-wifi-off-place = Activa la Wi-Fi a Configuració → General → Wi-Fi i torna-ho a provar.
update-dl-err-not-connected = La Wi-Fi està activada, però encara no s’ha connectat a cap xarxa. Torna-ho a provar d’aquí a un moment.
update-dl-err-manifest = La informació de la versió estava malmesa i no s’ha baixat res. Torna-ho a provar més endavant.
update-dl-err-unsigned = La versió no està signada per { -app-name } i no s’ha baixat res.
update-dl-err-low-battery = La bateria és al { $percent } %. Carrega-la fins al { $min } % o connecta un carregador per actualitzar.
update-dl-err-no-space = L’actualització necessita { $size } més d’espai al { $device }. Suprimeix alguns llibres i torna-ho a provar.
update-dl-err-disk-full = L’emmagatzematge del { $device } s’ha omplert durant la baixada. Suprimeix alguns llibres i torna-ho a provar.
update-dl-err-up-to-date = { -app-name } ja està al dia.
update-dl-err-release-changed = Mentrestant ha sortit { -app-name } { $version }. Torna a actualitzar per obtenir-lo.
update-dl-err-module-update-first = Aquesta baixada requereix la versió més recent de { -app-name }. Actualitza { -app-name } i torna-ho a provar.
update-dl-err-module-installed = Aquesta baixada ja està instal·lada.
update-dl-err-module-unknown = Aquesta baixada ja no està disponible.
update-dl-err-not-installed = Aquesta baixada no està instal·lada.
update-dl-err-network = La baixada s’ha interromput. Torna-ho a provar per reprendre-la.
update-dl-err-damaged = L’actualització baixada estava malmesa i no s’ha canviat res. Torna-ho a provar més endavant.
update-dl-err-storage = No s’ha pogut desar l’actualització al { $device }.
update-dl-err-cancelled = Actualització cancel·lada.
update-dl-title-part-damaged = Un fitxer copiat està malmès
update-dl-title-files-changed = Un fitxer ha canviat
update-dl-title-blocked = Falten fitxers
update-dl-err-part-damaged = El fitxer { $file } està malmès i no s’ha canviat res. Torna’l a copiar.
update-dl-err-files-changed = El fitxer ha canviat o s’ha suprimit. Torna’l a copiar al { $device }.
# $files is a list of file names.
update-dl-err-blocked = Primer copia { $files } a la mateixa carpeta que l’actualització.
dict-dl-err-not-found = No s’ha trobat la llista de diccionaris al servidor.
dict-dl-err-http-status = Hi ha hagut un problema amb el servidor de diccionaris (error { $code }).
dict-dl-err-unreachable = No s’ha pogut contactar amb el servidor de diccionaris. La xarxa està connectada?
dict-dl-err-catalog-newer = La llista de diccionaris requereix una versió més recent de { -app-name }.
dict-dl-err-catalog-damaged = La llista de diccionaris està malmesa.
dict-dl-err-catalog-unsigned = La llista de diccionaris no està signada per { -app-name } i s’ha ignorat.
dict-dl-err-stale = El servidor ha enviat una llista de diccionaris més antiga i s’ha ignorat.
dict-dl-err-not-offered = Aquest diccionari ja no està disponible.
dict-dl-err-update-verso = Aquest diccionari requereix { -app-name } { $version } o posterior.
dict-dl-err-low-battery = La bateria és al { $percent } %. Carrega-la fins al { $min } % o connecta un carregador.
dict-dl-err-no-space = Calen { $needed } lliures i n’hi ha { $free }. Suprimeix primer alguns llibres o diccionaris.
dict-dl-err-disk-full = S’ha esgotat l’espai d’emmagatzematge. Allibera’n una mica i torna-ho a provar.
dict-dl-err-download = La baixada s’ha interromput. Torna-ho a provar per reprendre-la.
dict-dl-err-damaged = La baixada estava malmesa i no s’ha instal·lat res. Torna-ho a provar.
dict-dl-err-storage = No s’ha pogut desar el diccionari: { $error }
dict-dl-err-not-installed = Aquest diccionari no està instal·lat.
dict-dl-err-cancelled = S’ha cancel·lat.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = El nom d’usuari o la contrasenya no són correctes
sync-err-forbidden = El servidor ha denegat l’accés
sync-err-too-many-requests = El servidor està ocupat
sync-err-status = El servidor ha respost amb el codi { $code }
sync-err-network = No s’ha pogut contactar amb el servidor: { $error }
sync-err-unreadable = No s’ha pogut llegir la resposta del servidor
sync-err-not-sync-server = L’adreça ha respost, però no com a servidor de sincronització: comprova l’adreça
sync-err-conflict = Un altre dispositiu té una posició més recent
sync-err-not-kept = El servidor no ha desat la posició: comprova l’adreça i el nom d’usuari
sync-err-off = La sincronització del progrés està desactivada
sync-err-no-login = No s’han configurat les credencials del servidor
sync-err-storage = No s’ha pogut llegir l’estat de sincronització desat
sync-addr-spaces = L’adreça no pot contenir espais
sync-addr-scheme = Comença l’adreça amb https:// o http://
translate-key-too-long = La clau de l’API és massa llarga.
translate-key-invalid = No sembla una clau de l’API de DeepL.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = No s’ha pogut desactivar la Wi-Fi
net-err-wifi-on = No s’ha pogut activar la Wi-Fi
net-err-bluetooth-switch = No s’ha pogut canviar l’estat del Bluetooth
net-err-bluetooth-on = No s’ha pogut activar el Bluetooth
net-err-bluetooth-off = No s’ha pogut desactivar el Bluetooth
net-err-wifi-ssh = No s’ha pogut canviar l’estat de la Wi-Fi o de l’SSH
net-err-ssh-stop-wifi-on = No s’ha pogut aturar l’SSH. La Wi-Fi continua activada.
net-err-ssh-start = No s’ha pogut iniciar l’SSH
net-err-ssh-stop = No s’ha pogut aturar l’SSH
ssh-not-installed = No està instal·lat (falta { $path })
ssh-no-keys = No hi ha claus SSH: afegeix-ne una a { $path }

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = Vols sortir de { -app-name }?
# A button: closes the app.
exit-button = Surt
exit-home-opens = S’obrirà la pantalla d’inici del { $device }.
# A button: doesn’t exit.
exit-stay = Queda’t
exit-ssh-on-title = L’SSH encara està activat
exit-ssh-on-message = Continua actiu després de sortir i altres dispositius s’hi poden connectar.
exit-ssh-turning-off = S’està desactivant l’SSH…
exit-ssh-off-and-exit = Desactiva’l i surt
exit-ssh-leave-on = Surt i deixa’l activat
exit-ssh-off-failed = No s’ha pogut desactivar l’SSH. Torna-ho a provar o surt i deixa’l activat.
exit-dictionary-busy = Encara s’està desant la configuració dels diccionaris. Torna-ho a provar d’aquí a un moment.
usb-connected-title = Connectat a un ordinador
usb-connected-message = Per copiar fitxers, surt primer. Si el { $device } només s’està carregant, continua llegint.
# A button: closes the question.
usb-keep-reading = Continua llegint
sleep-refused-downloading = No pot entrar en repòs mentre es baixa una actualització
sleep-refused-kept-awake = No pot entrar en repòs amb «Mantén el dispositiu actiu» activat
sleep-refused-failed = No s’ha pogut posar el { $device } en repòs
# A short message; $name is the file’s.
report-saved = Informe desat: { $name }
report-failed = No s’ha pogut crear l’informe de problemes
report-saved-title = Informe desat
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = Per enviar-lo, escaneja el codi o obre:
# $path is the report’s file.
report-send-attach = Adjunta-hi { $path }. Es pot copiar des de Transferència per Wi-Fi → Fitxers → Informes o per USB. S’han eliminat els noms dels llibres, però tothom pot llegir el que s’hi publica.
screenshot-in =
    { $count ->
        [one] Captura d’aquí a { $count } segon
       *[other] Captura d’aquí a { $count } segons
    }
screenshot-still-saving = Encara s’està desant l’última captura
screenshot-save-failed = No s’ha pogut desar la captura
screenshot-saved = Captura desada: { $name }
screenshot-no-space = No hi ha prou espai per fer una captura
screenshot-frozen = No es pot desar mentre { -app-name } es reinicia
toast-save-auto-rotate-failed = No s’ha pogut desar la rotació automàtica
toast-save-auto-brightness-failed = No s’ha pogut desar la brillantor automàtica
toast-auto-brightness-refused = El Kindle no ha activat la brillantor automàtica
toast-save-dark-mode-failed = No s’ha pogut desar el mode fosc
toast-save-page-animation-failed = No s’ha pogut desar l’animació del pas de pàgina
toast-save-page-buttons-failed = No s’ha pogut desar la configuració dels botons de pàgina
toast-save-page-taps-failed = No s’han pogut desar els tocs a la pàgina
# Taps on the page of a book were turned off.
toast-only-swipes = Ara només lliscaments. Llisca amunt per al menú.
toast-save-swipe-flashes-failed = No s’ha pogut desar el flaix lliscant
toast-save-deep-blacks-failed = No s’han pogut desar els negres intensos
toast-save-orientation-failed = No s’ha pogut desar l’orientació
toast-creating-report = S’està creant l’informe de problemes…
toast-sync-setup-first = Configura primer la sincronització del progrés a Configuració
toast-syncing = S’està sincronitzant…
# A short message after sync.
toast-synced = Sincronització completada
untested-title = Encara no s’ha provat en aquest { $device }
untested-message-place = El model { $model } encara no s’ha provat. Si alguna cosa no va bé: Configuració → General → Ajuda → Informa d’un problema.
# A page of Settings for developers.
developer-title = Desenvolupament
developer-keep-awake = Mantén el dispositiu actiu
developer-keep-awake-note = El { $device } no entrarà en repòs per inactivitat fins que es reiniciï. Mentrestant, el botó d’encesa i la funda amb funció de repòs no funcionaran.
developer-keep-awake-error = No s’ha pogut canviar l’opció «Mantén el dispositiu actiu»

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Refresca
tile-transfer = Transferència per Wi-Fi
# The same where the tile is narrow.
tile-transfer-short = Transferir
tile-calibre = Calibre
tile-settings = Paràmetres
# Puts the device to sleep.
tile-sleep = Suspèn
# Also a row of Settings, General: closes the app.
tile-exit = Surt
# Saves a problem report.
tile-report = Informe
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Captura
# Opens the page about the device.
tile-about = Quant a
drawer-checking = S’està comprovant…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Fosc
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Gira
# The page slides when it is turned.
drawer-tile-animation = Animació
# The two page buttons change places.
drawer-tile-swap-keys = Inverteix
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Tocs a la pàgina
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Flaix lliscant
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Negre intens
# A button: syncs the place with other devices now.
drawer-tile-sync = Sincronitza
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Automàtica
# The title of the choice that Rotate opens.
drawer-rotation = Rotació
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Vertical
rotation-upside-down = Cap per avall
rotation-left-up = Esquerra amunt
rotation-right-up = Dreta amunt
rotation-left-up-note = Esquerra amunt: el costat esquerre del { $device } queda a dalt.
rotation-auto-rotate = Gir automàtic
# A key of the keyboard: starts the search. One word.
keyboard-search = Cerca
keyboard-languages-heading = Llengües de la tecla del globus
# The page of a list: “2 of 5”.
pager-counter = { $current } de { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = No s’ha pogut compondre aquest text: { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Enrere
# The title of a book’s table of contents.
contents-title = Índex
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Notes a peu de pàgina i notes finals
contents-notes-out = Exclou
# In place of the list.
contents-loading = S’està carregant l’índex…
contents-empty = Aquest llibre no té índex
contents-count-in = Inclou en el progrés
contents-leave-out = Exclou del progrés
contents-entry-pages =
    { $count ->
        [one] { $count } pàgina
       *[other] { $count } pàgines
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Ves-hi
footnote-empty = Aquesta nota no té text.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Retalla els marges
page-view-contrast = Contrast
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Mostra
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Pàgina
page-view-width = Amplada
page-view-columns = Columnes
page-view-grid = Quadrícula
page-view-panels = Vinyetes
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = De dreta a esquerra

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = Emmagatzematge del { $device }
folder-add-action = Afegeix aquesta carpeta
folder-use-instead = Fes servir aquesta carpeta
folder-overridden = Les carpetes de la biblioteca es defineixen amb VERSO_BOOKS.
folder-library-add-note = Els llibres d’aquesta carpeta i de les seves subcarpetes apareixeran a la biblioteca.
folder-library-narrow-note = La biblioteca mostrarà només aquesta carpeta en lloc de { $outer }.
folder-library-already = Aquesta carpeta ja és a la biblioteca.
# A short message; $name is a folder.
folder-added = S’ha afegit { $name }
folder-library-uses = Ara la biblioteca fa servir { $name }
folder-save-library-error = No s’han pogut desar les carpetes de la biblioteca
folder-open-error = No s’ha pogut obrir aquesta carpeta.
# A button: goes to the folder this one is in.
folder-up-to = Puja a { $folder }
# In place of the list.
folder-no-subfolders = No hi ha subcarpetes
folder-choice-no-books = Encara no hi ha llibres en aquest { $device }. Es poden llegir EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, còmics i Markdown, però no llibres amb DRM. Envia’n alguns per Wi-Fi des d’un ordinador o un mòbil.
folder-choice-loose-cap = Hi ha més de 1.000 llibres a l’arrel del { $device }, fora de qualsevol carpeta. { -app-name } no els hi cerca. Mou-los a una carpeta per USB o des de «Fitxers» a «Transferència per Wi-Fi».
folder-choice-loose =
    { $count ->
        [one] Hi ha { $count } llibre a l’arrel del { $device }, fora de qualsevol carpeta. { -app-name } no l’hi cerca. Mou-lo a una carpeta per USB o des de «Fitxers» a «Transferència per Wi-Fi».
       *[other] Hi ha { $count } llibres a l’arrel del { $device }, fora de qualsevol carpeta. { -app-name } no els hi cerca. Mou-los a una carpeta per USB o des de «Fitxers» a «Transferència per Wi-Fi».
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = No hi ha llibres
folder-choice-cap-books = Més de 1.000 llibres
folder-choice-books-count =
    { $count ->
        [one] { $count } llibre
       *[other] { $count } llibres
    }
folder-choice-looking = S’estan cercant llibres al { $device }…
folder-choice-inside-chosen = És dins de { $folder }, que ja està seleccionada
folder-choice-keep-one = Conserva almenys una carpeta
dict-folder-verso-always = Aquesta és la carpeta de diccionaris de { -app-name }, que sempre s’inclou.
dict-folder-already = Ja és a les carpetes de diccionaris amb el nom «{ $name }».
dict-folder-max =
    { $max ->
        [one] Es pot cercar en { $max } carpeta com a màxim. Treu-ne una primer.
       *[other] Es pot cercar en { $max } carpetes com a màxim. Treu-ne una primer.
    }
dict-folder-search-note = { -app-name } cercarà diccionaris StarDict en aquesta carpeta i en les seves subcarpetes.
dict-folder-already-simple = Ja és a les carpetes de diccionaris.
dict-folder-save-error = No s’han pogut desar les carpetes de diccionaris
# The title of a page: the folders with dictionaries.
dict-folders-title = Carpetes de diccionaris
dict-folders-add-koreader = Afegeix la carpeta de KOReader
# A button: reads the folders once more.
dict-folders-look-again = Torna a cercar
dict-folders-add-search = Afegeix una carpeta de diccionaris
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Baixades
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = No hi ha diccionaris
dict-folders-count =
    { $count ->
        [one] { $count } diccionari
       *[other] { $count } diccionaris
    }
dict-folders-not-installed = No instal·lat
dict-folders-not-found = No trobat
dict-folders-unreadable = No s’ha pogut llegir tot · { $count }
dict-folders-limit = Massa fitxers · { $count }
dict-folders-always-included = Sempre inclosa · { $status }
dict-folders-limit-detail = { -app-name } ha deixat d’escanejar la carpeta. Pot ser que hi faltin alguns diccionaris.
dict-folders-verso-detail = { -app-name } sempre cerca a la seva carpeta. Copia-hi els diccionaris StarDict, en qualsevol subcarpeta.
dict-folders-config-error = No s’ha pogut llegir la configuració de les carpetes de diccionaris. Només se cerca a la carpeta de { -app-name }. Si afegeixes una carpeta, substituiràs la configuració anterior. { $error }
dict-folders-note = { -app-name } cerca en aquestes carpetes i les seves subcarpetes. Treure una carpeta de la llista no suprimeix cap fitxer. Toca una carpeta per veure’n els detalls.
# A short message; $name is a folder.
dict-folder-removed = S’ha tret { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = No s’han pogut llegir les dades de KOReader.
ko-import-failed = No s’ha pogut importar des de KOReader.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }, però no s’ha pogut desar: { $error }.

    Torna a executar la importació per acabar la resta.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = No s’ha importat res de KOReader
ko-import-done-progress =
    { $count ->
        [one] S’ha importat el progrés de KOReader d’{ $count } llibre
       *[other] S’ha importat el progrés de KOReader de { $count } llibres
    }
ko-import-done-highlights =
    { $count ->
        [one] S’han importat els ressaltats de KOReader d’{ $count } llibre
       *[other] S’han importat els ressaltats de KOReader de { $count } llibres
    }
ko-import-done-both =
    { $progress ->
        [one] S’ha importat el progrés de KOReader d’{ $progress } llibre i els ressaltats de { $highlights }
       *[other] S’ha importat el progrés de KOReader de { $progress } llibres i els ressaltats de { $highlights }
    }
ko-import-partial-progress =
    { $total ->
        [one] S’ha importat el progrés de { $done } de { $total } llibre
       *[other] S’ha importat el progrés de { $done } de { $total } llibres
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] S’han importat els ressaltats de { $highlights-done } de { $highlights-total } llibre
       *[other] S’han importat els ressaltats de { $highlights-done } de { $highlights-total } llibres
    }
ko-import-partial-both =
    { $total ->
        [one] S’ha importat el progrés de { $done } de { $total } llibre
       *[other] S’ha importat el progrés de { $done } de { $total } llibres
    } i { $highlights-total ->
        [one] els ressaltats de { $highlights-done } de { $highlights-total } llibre
       *[other] els ressaltats de { $highlights-done } de { $highlights-total } llibres
    }
ko-import-empty = No s’ha trobat cap dada de progrés ni cap ressaltat de KOReader.
ko-import-empty-copy = KOReader desa aquestes dades al costat de cada llibre. Copia les seves carpetes juntament amb els llibres.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } ressaltat
       *[other] { $count } ressaltats
    }
ko-import-note-count =
    { $count ->
        [one] { $count } nota
       *[other] { $count } notes
    }
ko-import-bm-count =
    { $count ->
        [one] { $count } punt de llibre
       *[other] { $count } punts de llibre
    }
ko-import-unreadable =
    { $count ->
        [one] Llibre il·legible: { $names }
       *[other] { $count } llibres il·legibles: { $names }
    }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] No s’ha pogut llegir { $count } llibre. Entre d’altres: { $names }
       *[other] No s’han pogut llegir { $count } llibres. Entre d’altres: { $names }
    }
ko-import-note-up-to-date = Res per importar: { -app-name } ja ho té tot.
am-import-read-failed = No s’han pogut llegir les dades del lector d’Amazon.
am-import-failed = No s’ha pogut importar res del lector d’Amazon.
am-import-done-none = No s’ha importat res del lector d’Amazon
am-import-done-progress =
    { $count ->
        [one] S’ha importat el progrés del lector d’Amazon d’{ $count } llibre
       *[other] S’ha importat el progrés del lector d’Amazon de { $count } llibres
    }
am-import-empty = No s’ha trobat cap progrés del lector d’Amazon.
am-import-empty-note = El lector d’Amazon desa la posició de cada llibre KFX, AZW3 i MOBI que s’hi obre. El progrés dels llibres protegits es mostra igualment.
am-import-note = Només la posició de cada llibre. Els ressaltats i les notes es queden al lector d’Amazon.

## Updates, Rollback & What’s New

update-blocked = Inicia { -app-name } de la manera habitual per instal·lar actualitzacions.
# A button: installs the update.
update-action = Actualitza
# A button: closes the question.
update-later = Més tard
# The question before an update, and the line under it for a download.
update-question-title = Vols actualitzar a { -app-name } { $version }?
update-question-size = Es baixaran { $size }.
update-no-notes = No hi ha notes per a aquesta versió.
update-file-parts = També s’instal·larà: { $names }
# $files is a list of file names.
update-file-blocked = Primer copia { $files } a la mateixa carpeta que el ZIP o elimina la baixada a Baixades.
# The title of a page: optional parts of the app.
downloads-title = Baixades
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = S’està instal·lant { $name }
update-removing-module = S’està suprimint { $name }
update-refused-title = No s’ha pogut reiniciar
update-refused-body = { -app-name } no s’ha pogut tancar perquè no ha pogut desar l’estat de lectura. L’actualització ja s’ha baixat i s’instal·larà quan ho tornis a provar.
update-preparing = S’està preparant…
update-restarts-soon = { -app-name } es reiniciarà d’aquí a un moment.
# A title: the app is being updated.
update-to-version = Actualitza a la versió { $version }
update-note-unchanged = No s’ha canviat res: { -app-name } { $version } continua instal·lat.
go-back-title = Vols tornar a { -app-name } { $version }?
# A button: goes back to the older version.
go-back-confirm = Torna a la versió anterior
go-back-message = { -app-name } es reiniciarà amb la versió { $previous } i no tornarà a oferir la { $current }. Es conserven els llibres, la configuració i les posicions de lectura.
go-back-going = S’està restaurant la versió anterior…
# A button: keeps the newer version.
go-back-stay = Conserva la { $version }
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = S’ha aturat amb l’error { $code } durant l’inici.
rollback-reason-abort = S’ha aturat per un error intern durant l’inici.
rollback-reason-signal = Ha fallat durant l’inici (senyal { $signal }).
rollback-reason-hang = No s’ha obert en dos minuts.
rollback-reason-interrupted = L’inici s’ha interromput dos cops, per exemple a causa d’un reinici.
rollback-reason-install = No s’han pogut instal·lar els fitxers.
rollback-reason-other = El programa d’inici ha indicat aquest motiu: «{ $reason }».
rollback-download-undone = Baixada desfeta
rollback-module-asked = S’ha desfet el canvi fet a les baixades, tal com s’ha demanat.
rollback-module-undone = L’aplicació no s’ha iniciat després del canvi a les baixades, i el canvi s’ha desfet.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = La versió { $version } continua instal·lada.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = S’ha tornat a la versió anterior
rollback-title-version = S’ha tornat a { -app-name } { $version }
rollback-asked = L’aplicació torna a tenir la versió { $version }, tal com s’ha demanat.
# The same where its number isn’t known.
rollback-asked-previous = L’aplicació torna a tenir la versió anterior, tal com s’ha demanat.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = No es tornarà a oferir { $version }.

## News on Home

# A report of the crash waits to be sent.
news-crash = L’aplicació s’ha tancat sola
news-crash-line = S’ha desat un informe
# $place is a folder on the device.
news-crash-text = Hi ha un informe al { $device }, a { $place }. Per enviar-lo, copia’l per Wi-Fi.
# Under “Back to version …” on Home: why.
news-back-asked = Tal com s’ha demanat
news-back-download = L’aplicació no s’ha iniciat amb el canvi
news-back-failed-version = La versió { $version } no s’ha iniciat
# The same where its number isn’t known.
news-back-failed-new = La versió nova no s’ha iniciat
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = La versió { $version } no s’ha iniciat.
# The same where its number isn’t known.
rollback-failed-new = La versió nova no s’ha iniciat.
news-back-not-again = No es tornarà a oferir.
news-updated = Actualitzat a la versió { $version }
news-updated-line = Mira’n les novetats
news-untested-line = Què cal fer si alguna cosa no va bé
news-update = La versió { $version } està a punt
news-update-line = Les novetats i l’actualització
news-update-from-file = Des d’un fitxer

## Work That Takes a While

# A button: stops the work.
progress-stop = Atura
update-getting = S’està baixant { -app-name } { $version }
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } de { $total }. Després es reiniciarà.
update-waits-for-check = S’està esperant la comprovació…
update-checking = S’estan comprovant els fitxers…
import-looking = S’està cercant…
import-looked =
    { $total ->
        [one] Revisats { $done } de { $total } llibre
       *[other] Revisats { $done } de { $total } llibres
    }
import-books-done =
    { $total ->
        [one] { $done } de { $total } llibre
       *[other] { $done } de { $total } llibres
    }
import-highlights-done =
    { $total ->
        [one] Ressaltats: { $done } de { $total } llibre
       *[other] Ressaltats: { $done } de { $total } llibres
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } llibre amb una posició més recent
       *[other] { $count } llibres amb una posició més recent
    }
import-finished =
    { $count ->
        [one] { $count } llibre acabat
       *[other] { $count } llibres acabats
    }
import-given-up =
    { $count ->
        [one] { $count } llibre abandonat
       *[other] { $count } llibres abandonats
    }
import-open-skipped =
    { $count ->
        [one] { $count } llibre és obert i s’omet
       *[other] { $count } llibres són oberts i s’ometen
    }
import-one-way = Els fitxers de KOReader no canvien.
# A button: copies the places and highlights here.
import-bring-over = Importa
# A button: closes the question.
import-not-now = Ara no
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Moguts: { $done } de { $total }
stopped-deleted = Suprimits: { $done } de { $total }
stopped-marked-finished = Marcats com a acabats: { $done } de { $total }
stopped-marked-unfinished = Marcats com a no acabats: { $done } de { $total }
stopped-move-one = No s’ha pogut moure «{ $name }». Continua on era.
stopped-move-two = No s’ha pogut moure «{ $name }» i no s’ha continuat. «{ $name }» i «{ $other }» continuen on eren.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] No s’ha pogut moure «{ $name }» i no s’ha continuat. Aquest element i { $count } més continuen on eren.
       *[other] No s’ha pogut moure «{ $name }» i no s’ha continuat. Aquest element i { $count } més continuen on eren.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = «{ $name }» ja és a «{ $folder }», però no s’han pogut moure totes les seves dades de KOReader i no s’ha continuat.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] { $count } element més continua on era.
       *[other] { $count } elements més continuen on eren.
    }
stopped-delete-one = No s’ha pogut suprimir «{ $name }». Encara hi és.
stopped-delete-two = No s’han pogut suprimir «{ $name }» i «{ $other }». Encara hi són.
stopped-delete-more =
    { $count ->
        [one] No s’han pogut suprimir «{ $name }» i { $count } element més. Encara hi són.
       *[other] No s’han pogut suprimir «{ $name }» i { $count } elements més. Encara hi són.
    }
stopped-mark-one = No s’ha pogut marcar «{ $name }». Es queda com estava.
stopped-mark-two = No s’ha pogut marcar «{ $name }» i no s’ha continuat. «{ $name }» i «{ $other }» es queden com estaven.
stopped-mark-more =
    { $count ->
        [one] No s’ha pogut marcar «{ $name }» i no s’ha continuat. Aquest element i { $count } més es queden com estaven.
       *[other] No s’ha pogut marcar «{ $name }» i no s’ha continuat. Aquest element i { $count } més es queden com estaven.
    }
stopped-skipped =
    { $count ->
        [one] Se n’ha omès { $count }.
       *[other] Se n’han omès { $count }.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] S’ha suprimit { $count } llibre que contenia.
       *[other] S’han suprimit { $count } llibres que contenia.
    }
stopped-sidecars =
    { $count ->
        [one] S’han conservat les dades de KOReader d’{ $count } llibre suprimit.
       *[other] S’han conservat les dades de KOReader de { $count } llibres suprimits.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Cerca a la configuració
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Cap opció coincideix amb la cerca
# A short message over any page of Settings.
settings-save-error = No s’ha pogut desar aquesta opció
settings-page-about = Quant a aquest { $device }
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Lectura
settings-page-library = Biblioteca
settings-page-help = Ajuda
settings-page-gestures = Gestos
settings-page-advanced = Opcions avançades
settings-page-dark-mode = Mode fosc
settings-page-sleep-picture = Imatge de repòs
settings-page-language = Llengua
settings-page-library-folders = Carpetes
# What the page Home of the app shows.
settings-page-home = Inici
# How the covers of books look.
settings-page-covers = Cobertes
settings-page-text = Text
settings-page-page-layout = Disposició
settings-page-text-files = Fitxers de text
settings-page-interface-font = Lletra de la interfície
interface-font-note = Per als menús i els botons, no per als llibres.
settings-page-sync-server = Servidor
settings-page-catalogs = Catàlegs
# A row and a title; its value is the folder.
settings-page-catalog-folder = Desa els llibres a
settings-page-calibre = calibre
settings-page-calibre-folder = Envia els llibres a
settings-page-screen = Pantalla
settings-page-sync = Sincronitza
settings-page-general = General
settings-page-highlights-marks = Ressaltats i marques
settings-page-tapping = Tocs a la pàgina
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Neteja la pàgina
# Which hand holds the device.
settings-page-hand = La teva mà
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Llengües del teclat
settings-page-prepare = Preparació de llibres
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Opcions de lectura
settings-head-library = Opcions de biblioteca
settings-head-screen = Opcions de pantalla
settings-head-sync = Sincronització
settings-head-general = Opcions generals
# Rows of Settings.
settings-row-calibre = calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Mòbil i altres lectors
settings-row-quick-settings = Configuració ràpida
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = Des d’un navegador
settings-value-calibre = Des del calibre en un ordinador
settings-kw-rotation = orientació, rotació, gira, girar, horitzontal, vertical, apaïsat, gir automàtic
settings-kw-hand = esquerrà, dretà, una mà, costat, tauler, zones tàctils
# A row and a title.
settings-short-updates = Actualitzacions
settings-kw-display = pantalla, visualització, orientació, interfície
settings-kw-library = llibres, ubicació, carpetes, carpetes de la biblioteca, afegeix una carpeta
settings-kw-lookup = consulta, definicions, diccionaris, traducció, diccionaris i traducció, gestiona els diccionaris, stardict, paraules
settings-kw-wifi = sense fil, xarxa, transferència, Wi-Fi i transferència
settings-kw-updates = versió, actualització, actualitzacions, actualitzacions i baixades
settings-kw-downloads = baixades, descàrregues, tipus de lletra, formes de paraules, instal·la, suprimeix
settings-kw-help = assistència, error, informe
settings-kw-gestures = tocs, lliscar, toc, mantenir premut, com funciona, menú
settings-kw-dark-mode = nit, inverteix, fosc, imatge residual
settings-kw-sleep-picture = estalvi de pantalla, fons de pantalla, imatge, foto, selecció, fixa, única
settings-kw-language = llengua, idioma, anglès, rus, català, interfície
settings-kw-translate = deepl, google, traducció, tradueix, traductor
settings-kw-top-drawer = botons, configuració ràpida, tauler, tauler superior
settings-kw-home = recents, estadístiques, estadístiques de lectura, comença a llegir
settings-kw-covers = miniatures, distintius, estira, proporció, marges, lectura, percentatge, punts, barres de progrés, previsualització de carpetes
settings-kw-keyboard-layouts = escriptura, llengua, teclat, disposició, disposicions, disposicions de teclat, anglès, alemany, castellà, danès, noruec, suec, rus, ucraïnès, àrab, hebreu
settings-kw-text = lletra, tipus de lletra, mida, gruix, negreta, interlineat, espai entre paraules, contrast, alineació, justificació, paràgrafs, sagnat, partició de paraules, guionets, estils del llibre, css, tipografia, ignora els del llibre, conserva del llibre
settings-kw-page-layout = marges, barres, barra superior, barra inferior, capçalera, peu, línia de progrés, marques de capítol, barra d’estat, dues pàgines, horitzontal, apaïsat, allarga el text, encabeix una línia més
settings-kw-pages = números de pàgina, pàgina del llibre, editorial, pàgines reals, numeració, notes a peu de pàgina, notes finals, notes, pàgines, caràcters, lletres
settings-kw-tap-zones = tacte, passar pàgina, esquerrans, meitats, punt de llibre, rtl, àrab, hebreu, de dreta a esquerra, zones tàctils, tocs, tocs a la pàgina, toc lateral, passar pàgina amb un toc, només lliscar, sense voler
settings-kw-highlights = subratllat, ratllat, ressaltats, color, marca de lectura, punt de llibre
settings-kw-text-files = txt, text sense format, readme, llicència, petits
settings-kw-interface-font = tipografia, interfície, menús, inter, aparença, llengua
settings-kw-server-settings = sincronització, configuració del servidor, bookorbit, koreader, crosspoint, servidor, kosync, posició, sincronització del progrés, amazon, un servidor, mòbil, telèfon, lector electrònic
settings-kw-sync-server = sincronització, bookorbit, koreader, crosspoint, kosync, adreça, inici de sessió, contrasenya, detalls, títol, metadades
settings-kw-refresh = imatge residual, flaix, refresc, tinta electrònica, refresc complet, refresc complet de les pàgines dels llibres, refresc complet dels menús i la biblioteca
settings-kw-catalogs = opds, calibre, baixar llibres
settings-kw-catalog-folder = baixades, on van els llibres
settings-kw-calibre = calibre, dispositiu sense fil, envia al dispositiu, ordinador
settings-kw-calibre-folder = calibre, destinació dels llibres
settings-kw-about = dispositiu, sistema, model, memòria, ram, emmagatzematge, cpu, microprogramari, temps d’activitat, ip, adreça, xarxa, monitor, versió

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Model
about-firmware = Microprogramari
# How long the device has been on.
about-running-for = Temps en marxa
about-running-under-minute = Menys d’un minut
# Two of these stand together: “1 day 17 hours”.
about-running-minutes =
    { $count ->
        [one] { $count } minut
       *[other] { $count } minuts
    }
about-running-hours =
    { $count ->
        [one] { $count } hora
       *[other] { $count } hores
    }
about-running-days =
    { $count ->
        [one] { $count } dia
       *[other] { $count } dies
    }
about-ip-address = Adreça IP
about-not-connected = Sense connexió
# A size: “256 MB”.
about-mib = { $value } MB
about-memory-and-storage = Memòria i emmagatzematge
about-free-memory = Memòria lliure
about-used-by-verso = Usada per l’aplicació
about-free-storage = Espai lliure
# Free memory or storage, of all there is.
about-free-mb = { $free } de { $total } MB
about-free-mb-est = { $free } de { $total } MB (aprox.)
about-free-gb = { $free } de { $total } GB
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Processador, total
about-cpu-verso = Processador, aplicació
# A switch: the numbers follow while the page is open.
about-keep-measuring = Mesura contínua
about-kw-interval = en directe, interval, freqüència

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Òptim
letters-normal = Normal
# A row and a title: how the letters are drawn.
advanced-letters = Dibuix de lletres
advanced-note = Opcions tècniques. Tot funciona bé sense tocar-les.
letters-fast = Ràpid
letters-best-note = Lletres com la «f» i la «i» s’uneixen, com en un text imprès. És l’opció més lenta per obrir llibres.
letters-normal-note = Es veu gairebé igual i els llibres s’obren més de pressa. En cas de dubte, deixa-ho així.
letters-fast-note = L’opció més ràpida, però l’espai entre lletres pot ser irregular.
shaping-next-book = A partir del pròxim llibre que s’obri.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Puntuació penjant
advanced-hanging-line = Les comes i els punts sobresurten una mica perquè la vora del text es vegi recta.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Automàtica
advanced-prelayout-charging = En càrrega
# Books are never prepared ahead.
advanced-prelayout-off = Desactivat
advanced-prepare-note = Els pròxims llibres s’obren més de pressa. Gasta una mica de bateria.
advanced-kw-prelayout = bateria, càrrega, prepara llibres, memòria cau, rendiment, composició anticipada en segon pla
general-ask-exit = Confirma abans de sortir
general-kw-exit = surt, sortir, tanca, tancar, abandona
# The hand that holds the device, or the side its panels open on.
hand-left = Esquerra
hand-right = Dreta
hand-note = Els taulers s’obren en aquest costat i les zones tàctils s’hi adapten.
hand-note-panels = Els taulers s’obren en aquest costat.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Atura la botiga Kindle
advanced-kindle-store-line = Allibera memòria. La botiga torna a funcionar després de sortir.
# A heading over options for developers.
advanced-developer = Desenvolupament
advanced-kw-shaping = lligadures, escriptures, tipus de lletra, freetype, harfbuzz, composició del text, lletres, lletres unides
advanced-kw-hanging = tipografia, marge
advanced-kw-confirm-exit = surt, tanca, ssh, confirma abans de sortir
advanced-kw-kindle-store = memòria, ram, amazon, botiga, serveis
advanced-kw-developer = depuració

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Equilibrat
dark-use = Fes servir el mode fosc
# The value of the row Dark mode.
dark-mode-on = Activat
dark-mode-off = Desactivat
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Pàgines entre neteges
# A tile under dark-clear-label.
dark-refresh-as-light = Com al mode clar
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Mai
dark-chapter-flash-search = Fes un flaix a l’inici dels capítols en mode fosc
dark-pictures = Imatges i cobertes
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = Menys
dark-cleaner = Més net
dark-flashes = Flaixos en mode fosc
dark-flashes-note = «Menys» deixa més ombres. «Més net» fa flaixos més sovint.
dark-kw-flashes = perfil del mode fosc
dark-clear-search = Neteja la pàgina en mode fosc
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Només la imatge
dark-chapter-tile = Flaix a l’inici dels capítols
dark-pictures-no-flash = Sense flaix
dark-pictures-screen = Tota la pantalla
dark-pictures-search = Imatges i cobertes en mode fosc
dark-kw-use = nit
dark-kw-refresh = imatge residual, flaix, refresc complet en mode fosc
dark-kw-pictures = flaix, imatges
# A label: how the page is turned.
display-orientation = Orientació
display-auto-rotate-note = Els modes vertical i horitzontal mantenen l’orientació i només es poden invertir.
display-refresh-every-page = Cada pàgina
refresh-fast-turns = Pas de pàgina ràpid
refresh-clear-note = La tinta electrònica pot conservar ombres de pàgines anteriors. Un flaix breu les elimina.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = Als llibres, pàgines entre neteges
refresh-books-search = Neteja la pàgina als llibres
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = A les llistes i els menús, pàgines entre neteges
refresh-lists-search = Neteja la pàgina a les llistes i els menús
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Mai
refresh-swipe-tile = Lliscament en lloc de flaix (experiment)
refresh-swipe-search = Lliscament en lloc de flaix
refresh-every-pages =
    { $count ->
        [one] Cada pàgina
       *[other] Cada { $count } pàgines
    }
refresh-kw-swipe-flashes = lliscament en lloc de flaix, flaix lliscant, animació, flaix, imatge residual, refresc complet
refresh-kw-fast-turns = velocitat, ràpid, fullejar, lent, imatge residual, flaix
display-page-animation = Animació del pas de pàgina
display-page-animation-note = La pàgina nova entra lliscant.
advanced-sharper = Lletres més nítides
advanced-sharper-note = Millora alguns tipus de lletra i n’empitjora d’altres.
display-kw-hinting = definit, nítid, píxels, quadrícula, glifs, hinting, hinting del tipus de lletra
display-kw-orientation = gira, horitzontal, vertical
display-kw-auto-rotate = sensor, orientació, vertical, horitzontal, bloqueig
display-kw-flash = imatge residual, flaix, refresc complet, pàgines dels llibres, menús
display-kw-animation = animació, lliscament, pas de pàgina
interface-font-not-found = No s’ha trobat { $font }. Es farà servir Inter.
interface-deep-blacks = Negres intensos a les imatges
interface-deep-blacks-note = Les cobertes i les imatges es veuen menys grises.
interface-kw-deep-blacks = contrast, fosc, gris, negre, descolorit, cobertes, còmics, manga, imatges
keyboard-kw-layout = teclat, disposició, llengua
keyboard-languages-note = Se’n poden activar unes quantes. La tecla del globus passa de l’una a l’altra.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } botó
       *[other] { $count } botons
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Toca un botó per veure què fa.
drawer-edit-drag = Arrossega’l per moure’l.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = A la configuració ràpida, mantén premut un botó per obrir-ne les opcions.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Afegeix-lo
drawer-edit-take-out = Treu-lo
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Sempre hi és
drawer-edit-full = El màxim és 12. Treu-ne un primer.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Fora del tauler
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Activa i desactiva la Wi-Fi.
drawer-about-bluetooth = L’activa i el desactiva. Vincula els dispositius a la configuració del { $device }.
drawer-about-dark = Text blanc sobre negre. Les cobertes i les imatges no canvien.
drawer-about-rotate = Posa la pantalla de costat o cap per avall.
drawer-about-refresh = Fa un flaix a la pantalla per eliminar les ombres.
drawer-about-transfer = Envia llibres des d’un mòbil o un ordinador per Wi-Fi.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Desactivat: a la pàgina només es pot lliscar.
drawer-about-exit = Torna a les pantalles normals del { $device }.
drawer-about-settings = Obre tota la configuració.
drawer-about-sleep = Posa el { $device } en repòs, com el botó d’encesa.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Envia ara la pàgina actual als altres dispositius.
drawer-about-calibre = Es connecta al calibre d’un ordinador.
# When the page is turned.
drawer-about-animation = La pàgina nova entra lliscant.
# When the screen is cleared.
drawer-about-slide-flash = La pàgina llisca en lloc de fer un flaix. És un experiment.
drawer-about-deep-blacks = Fa menys grises les cobertes i les imatges.
drawer-about-screenshot = Desa una imatge de la pantalla al cap de 5 segons.
drawer-about-report = Desa un informe d’un problema al { $device }. No envia res.
# The model of the device.
drawer-about-about = Mostra el model, la memòria i l’espai lliure.
drawer-about-ssh = Per a experts: controla el { $device } des d’un ordinador.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = Intercanvia els dos botons de pàgina.
help-report = Informa d’un problema
help-report-sends = Desa un informe i mostra on es pot enviar
help-creating-report = S’està creant l’informe…
# Opens the user guide.
help-open-guide = Guia d’usuari
help-guide-unread = No es pot llegir la guia d’usuari. Es recupera tornant a instal·lar l’aplicació.
help-kw-guide = manual, guia, instruccions
help-run-setup = Torna a fer la configuració inicial
help-setup-about = La mà, el pas de pàgina i els llibres
help-gestures-line = Què es pot fer amb un dit en un llibre
help-kw-setup = primer ús, benvinguda
help-kw-report = crea un informe de problemes, error, registre, comentaris, assistència
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Pila
library-preview-icon = Icona
library-folders-about = També s’inclouen els llibres de les carpetes que hi ha a dins. Si es desactiva una carpeta, els seus llibres s’amaguen i se’n conserva la posició.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books }, sense mostrar
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, a { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = Carpeta de KOReader, { $books }
library-amazon-books = Llibres d’Amazon
library-amazon-books-line = De la botiga Kindle. S’obren al lector d’Amazon
library-amazon-opening = S’està obrint al lector d’Amazon…
library-amazon-failed = El lector d’Amazon no ha obert el llibre.
library-amazon-restart = Surt i torna a iniciar l’aplicació per obrir llibres d’Amazon.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Llibres de la botiga
library-store-books-folder = Llibres de la botiga
library-store-books-note =
    { $count ->
        [one] { $count } llibre protegit amb DRM no es mostra.
       *[other] { $count } llibres protegits amb DRM no es mostren.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = números de la sèrie
library-covers-formats = formats
# A row and a title.
library-koreader-import = importació de KOReader
library-amazon-import = Importació del lector d’Amazon
library-kw-amazon-books = botiga kindle, comprats, kindle unlimited, préstec, drm, protegit
library-text-files-line = Mostra els llibres .txt. Els fitxers molt petits i les notes com README no es mostren.
library-kw-store-books = kobo, kepub, drm, protegit, ocult
library-kw-koreader = progrés, posicions, koreader, importa, ressaltats, amazon
library-kw-amazon-import = progrés, posicions, kindle, amazon, importa
library-reset-stats = Restableix les estadístiques de lectura
library-reset-stats-title = Vols restablir totes les estadístiques de lectura?
library-reset-stats-message = Se suprimiran el temps de lectura, les pàgines i les sessions de tots els llibres, juntament amb les ratxes i el calendari. Les dates en què els vas acabar i l’objectiu diari es conserven. No es pot desfer.
library-kw-reset-stats = estadístiques, temps de lectura, ratxes, esborrar, suprimir, començar de nou, restableix les estadístiques de lectura
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Afegeix llibres
# The value of the row Catalogs: there are none.
catalog-none = Cap
catalog-count =
    { $count ->
        [one] { $count } catàleg
       *[other] { $count } catàlegs
    }
# A button and a title.
catalog-add = Afegeix un catàleg
catalog-none-note = Un catàleg és una biblioteca a internet o a casa. Afegeix-ne un per baixar-ne els llibres.
# A row; its value is a folder.
catalog-save-to = Desa els llibres a
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Carpeta amb més llibres
# The same as a value, with less room.
catalog-folder-default-row = Carpeta amb més llibres
# The value when no folder has books yet.
catalog-folder-auto = Per defecte
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Tipus
# A catalog of another kind.
catalog-preset-other = Altres
catalog-name = Nom
catalog-name-and-password = Nom i contrasenya
# The value of Name and password: the catalog needs none.
catalog-login-none = Cap
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Encara sense adreça
catalog-address = Adreça
catalog-username = Nom d’usuari
catalog-password = Contrasenya
# In the empty field, when a password is saved.
catalog-password-keep = Deixa-ho buit per conservar la contrasenya
catalog-test-connection = Prova la connexió
# The value of "Test the connection".
catalog-test-checking = S’està comprovant…
# What the test found: the catalog answers.
catalog-test-works = Funciona
catalog-test-wifi-off = La Wi-Fi està desactivada. Activa-la i torna-ho a provar.
catalog-test-login = El nom d’usuari o la contrasenya no són correctes
catalog-test-forbidden = El servidor ha rebutjat aquest catàleg
catalog-test-not-a-catalog = Aquesta adreça no és un catàleg OPDS
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = El catàleg no ha respost
catalog-no-answer-home = { $host }. Comprova que l’ordinador estigui engegat i a la mateixa Wi-Fi.
catalog-no-answer-web = { $host }. Pot ser que aquesta xarxa no tingui accés a internet.
catalog-check-login = { $host }. Comprova les credencials a Configuració → Biblioteca → Catàlegs.
catalog-test-unreachable = No s’ha pogut connectar amb el servidor en aquesta adreça.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Sense configurar
# A button: takes the catalog off the list.
catalog-remove = Treu
catalog-remove-title = Vols treure el catàleg?
catalog-remove-message = Vols treure «{ $name }»? Els llibres baixats es queden a la biblioteca. No es pot desfer.
catalog-save-failed = No s’ha pogut desar el catàleg
catalog-not-encrypted = Aquest catàleg no està xifrat: altres persones de la xarxa poden llegir la contrasenya.
catalog-kw-open = opds, calibre, llibres en línia, baixar llibres
catalog-kw-add = catàleg nou, opds
catalog-kw-save-to = carpeta de baixades, on van els llibres
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, tipus
catalog-kw-name = nom del catàleg
catalog-kw-address = url opds, adreça del servidor
catalog-kw-login = nom d’usuari, contrasenya, credencials
catalog-kw-test = comprova la connexió
catalog-kw-remove = suprimir el catàleg, treure el catàleg
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Afegeix un catàleg
# In place of the catalog’s list.
catalog-loading = S’està carregant…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = Cerca a { $name }
# The title of the page with what a search found.
catalog-search-for = «{ $words }»
catalog-truncated =
    { $limit ->
        [one] Es mostra només { $limit } entrada; la llista continua al servidor
       *[other] Es mostren les primeres { $limit } entrades; la llista continua al servidor
    }
catalog-search-failed = No s’ha pogut obtenir la cerca d’aquest catàleg
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Baixa
catalog-sample = Mostra
catalog-other-files = Altres fitxers
# Stops the download of a book.
catalog-book-stop = Atura
# What a catalog says about a book: each stands before its value.
catalog-about-series = Sèrie
catalog-about-language = Llengua
catalog-about-subject = Tema
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Fitxers
# Under a file’s format, before its size.
catalog-file-best = El millor per llegir
# Little room: not longer than the English.
catalog-file-amazon = També per a Amazon
catalog-file-sample = Els primers capítols
catalog-file-sample-line = Una mostra, { $format }
catalog-not-available = No disponible a { -app-name }
catalog-book-gone = Aquest llibre ja no és a la biblioteca
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = A la biblioteca
catalog-row-downloading = S’està baixant, { $percent } %
# The download failed.
catalog-row-failed = Ha fallat
# The download hasn’t started.
catalog-state-waiting = En espera
catalog-state-finishing = S’està acabant…
catalog-sheet-error = { $error }
catalog-err-login = El nom d’usuari o la contrasenya no són correctes
catalog-err-wifi-off = Activa la Wi-Fi per baixar aquest llibre
catalog-err-not-connected = S’està connectant a la Wi-Fi…
catalog-err-no-connection = No s’ha pogut connectar a la Wi-Fi
catalog-err-unreachable = No s’ha pogut contactar amb el catàleg
catalog-err-timeout = El catàleg ha trigat massa a respondre
catalog-err-busy = El catàleg està ocupat. Torna-ho a provar més tard
catalog-err-status = El servidor ha respost amb el codi { $code }
catalog-err-forbidden = El servidor ha rebutjat aquesta baixada
catalog-err-not-found = Aquest llibre ja no és al catàleg
catalog-err-too-large = Aquest llibre és massa gran per baixar-lo
catalog-err-space = No hi ha prou espai al { $device }
catalog-err-live-edited = Les dades en directe han canviat. Torna a provar de baixar-lo
catalog-err-unsupported = { -app-name } no pot llegir aquest format
catalog-err-unknown-catalog = Aquest catàleg ja no està desat
catalog-err-disk = No s’ha pogut desar el llibre
catalog-web-invalid = Comprova el nom, l’adreça i les credencials i torna-ho a provar.
catalog-web-not-found = Aquest catàleg ja no està desat
catalog-web-save-failed = No s’ha pogut desar el catàleg.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = llibres recents
# The value when Home shows only the open book.
home-current-only = Només el llibre actual
home-recent-books = Llibres recents
home-kw-recent = comença a llegir, prestatgeria, cobertes
home-kw-stats = estadístiques, temps, ratxa, targeta, estadístiques de lectura
home-kw-goal = objectiu, meta, minuts, pàgines, dies seguits, ratxa, objectiu diari
home-value-stats = estadístiques
# A heading and a switch: how long was read today.
home-today = Lectura d’avui
home-today-search = Lectura d’avui a Inici
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Objectiu diari: { $goal }
# A button: deletes the statistics.
home-reset-stats = Restableix estadístiques
home-reset-stats-note = Suprimeix tot el temps de lectura i les ratxes. Demana confirmació.
covers-folder-previews = Previsualització de carpetes
covers-stretch = Estira les cobertes
covers-series-badges = Número de la sèrie a les cobertes
covers-kw-previews = miniatures
covers-kw-stretch = proporció, marges, vores, ajust
covers-kw-series = distintius
covers-format-tags = Format dels llibres
covers-kw-formats = pdf, epub, cbz, fb2, tipus de fitxer, extensió, etiquetes
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Piles
covers-value-latest = Últim llegit
covers-value-icons = Icones
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Aspecte de les carpetes
# Its cover stands for the folder.
covers-last-read = L’últim llibre llegit
# A heading over what is shown on a cover.
covers-on = A les cobertes
# A switch: each book of a series shows its number on the cover.
covers-series = Sèries
# A switch: the kind of file, such as PDF.
covers-format = Format
covers-format-note = Una etiqueta petita, com ara PDF o FB2, a la coberta.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Estira per omplir
# A heading: how far a book is read, under its cover.
covers-progress = Progrés
# A solid line, or dots.
covers-bar-line = Línia
covers-bar-dots = Punts
# A switch: the line is longer for longer books.
covers-bar-longer = Més llarga en llibres llargs
progress-style-search = Estil de la barra de progrés
progress-length = Longitud de la barra segons la del llibre
progress-kw-style = lectura, percentatge, punts, estil
progress-kw-length = mida, pàgines, segons la llargada
# A button and a title.
folders-add = Afegeix una carpeta
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Obtén diccionaris

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Barres superior i inferior
page-layout-top = Barra superior
page-layout-bottom = Barra inferior
page-layout-progress-only = Només la línia de progrés
page-layout-none = Sense barres
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Toc per a la pàgina anterior
zones-side = Franja estreta
zones-half = Mitja pàgina
zones-swipes-note = Lliscar funciona sempre.
# Under the choice Off of Tapping the page.
zones-off-note = Només funcionen els lliscaments. De costat passen pàgina, amunt obren el menú i avall obren la configuració ràpida. Els enllaços encara s’obren amb un toc.
zones-kw-label = tacte, passa pàgina, esquerrans
zones-kw-corner = treu el punt de llibre, punt de llibre, toca el racó superior dret
zones-kw-word-mark = marca de lectura, doble toc, on ho he deixat, doble toc en una paraula, marca la posició
zones-kw-rtl = rtl, àrab, hebreu, de dreta a esquerra, sentit, inverteix el pas de pàgina en llibres de dreta a esquerra
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Enrere
tap-zone-menu = Menú
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Pàgines en pantalla
pages-book = Pàgines del llibre
pages-numbers = Números de pàgina
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = Per a l’índex, les notes i la cerca. El número de la part inferior de la pàgina es configura a «Pàgina».
pages-notes-out-search = No comptis les notes en el progrés
pages-notes-skip-search = Salta les notes en passar pàgina
# How many letters make one page.
pages-letters = Lletres per pàgina
pages-letters-label = Si un llibre no té números de pàgina
pages-notes-label = Notes al final d’un llibre
pages-notes-out = No les comptis en el progrés
pages-notes-skip = Salta-les en passar pàgina
pages-kw-chars = generades, caràcters, pàgina del llibre, pàgines estables, caràcters per pàgina, lletres per pàgina
pages-kw-hide-notes = notes a peu de pàgina, notes finals, ocultes, no lineal, percentatge
pages-kw-skip-hidden = notes a peu de pàgina, notes finals, notes, no lineal, pas de pàgina
reading-swap-buttons = Intercanvia els botons de pàgina
reading-swap-buttons-note = Cada botó passa pàgina en el sentit contrari.
reading-double-tap = Fes un doble toc per passar pàgina
reading-double-tap-note = Toca dos cops la part posterior o el lateral del Kindle per anar a la pàgina següent.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Pas de pàgina
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Activat
# They do nothing.
tap-turns-off = Desactivat
reading-fast-turns-line = En fullejar de pressa, les pàgines es veuen bastes; després, nítides.
reading-rtl-turns = Pas invertit en llibres de dreta a esquerra
reading-koreader = Comprova el progrés de KOReader
reading-kw-swap = inverteix, botons
reading-kw-double-tap = toc, darrere, marc, gest, pàgina següent
reading-kw-koreader = sincronització, posició, koreader, sincronització del progrés, comprova
highlights-kw-style = subratllat, ratllat
highlights-kw-colour = color
# A heading over the style and the colour of new highlights.
highlights-new = Ressaltats nous
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Ressaltat
highlights-style-search = Estil dels ressaltats nous
highlights-colour-search = Color dels ressaltats nous
# A heading over the marks a tap makes.
highlights-marks = Marques
highlights-reading-mark = Doble toc en una paraula: marca de lectura
highlights-corner = Toc al racó superior: punt de llibre
text-value = { $font }, { $size } pt
text-sample-1 = El mar era pla i pàl·lid sota la llum de l’alba, i una filera de gavines girava lentament sobre el dic del port.
text-sample-2 = Va plegar la carta dues vegades, la va ficar entre les pàgines i va agafar el camí del penya-segat abans que s’aixequés la boira.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Coberta del llibre
sleep-show-pictures = Imatges
# Pictures come one after another, by their names.
sleep-order-in-order = En ordre
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = Omple
# The same for a picture.
sleep-picture-fill = Omple
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = Blanc
sleep-bg-black = Negre
sleep-subfolders-note = No es fan servir les imatges de les subcarpetes de verso/sleep.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Mostra
sleep-show-search = La pantalla de repòs mostra
# A heading in Settings, Screen.
sleep-heading = En repòs
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Coberta
sleep-cover-search = Coberta de repòs
sleep-pictures-search = Imatges de repòs
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Coberta en un llibre; si no, imatges
# A tile and a value: all of the cover shows.
sleep-size-whole = Sencera
# The same for a picture.
sleep-picture-whole = Sencera
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Costats negres
sleep-sides-white = Costats blancs
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Sencera, costats negres
sleep-cover-value-white = Sencera, costats blancs
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Mostra-les
# In random order.
sleep-order-shuffled = A l’atzar
# A tile that opens the choice of one picture.
sleep-always-one = Sempre la mateixa
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Mida
sleep-behind-label = Darrere la imatge
# Behind a picture stays the page that showed before.
sleep-bg-page = Pàgina
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Posa imatges a verso/sleep per USB o amb la transferència per Wi-Fi.
sleep-pictures-count =
    { $ready ->
        [0] Encara no hi ha imatges i es mostra la coberta del llibre. Posa fitxers PNG o JPEG a verso/sleep per USB o amb la transferència per Wi-Fi.
        [one] { $ready } imatge. Posa’n més a verso/sleep per USB o amb la transferència per Wi-Fi.
       *[other] { $ready } imatges. Posa’n més a verso/sleep per USB o amb la transferència per Wi-Fi.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Encara no hi ha imatges i es mostra la coberta del llibre. Omeses: { $skipped }. Posa fitxers PNG o JPEG a verso/sleep per USB o amb la transferència per Wi-Fi.
        [one] { $ready } imatge. Omeses: { $skipped }. Posa’n més a verso/sleep per USB o amb la transferència per Wi-Fi.
       *[other] { $ready } imatges. Omeses: { $skipped }. Posa’n més a verso/sleep per USB o amb la transferència per Wi-Fi.
    }
sleep-kw-cover = pantalla de repòs, estalvi de pantalla, fons de pantalla, coberta, omple, retalla, franges, blanc, negre
sleep-kw-pictures = pantalla de repòs, estalvi de pantalla, fons de pantalla, foto, imatge, barreja, atzar, aleatori, ordre, seleccionada, fixa, única, ajust, fons, transparent
sleep-cover-fill-search = La coberta de repòs omple la pantalla
sleep-cover-background-search = Fons de la coberta de repòs
sleep-order-search = Ordre de les imatges de repòs
# A row: the one picture that shows.
sleep-picture = Imatge
sleep-fit-search = Ajust de la imatge de repòs
sleep-background-search = Fons de les imatges de repòs
sleep-kw-show = pantalla de repòs, estalvi de pantalla, fons de pantalla, coberta, imatges
sleep-kw-cover-fill = estalvi de pantalla, retall, zoom, escala, franges, ajust
sleep-kw-cover-background = estalvi de pantalla, blanc, negre, franges
sleep-kw-order = estalvi de pantalla, barreja, aleatori, única, fixa, una
sleep-kw-fit = estalvi de pantalla, retall, escala
sleep-kw-background = estalvi de pantalla, transparent, superposició, blanc, negre

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = { $time } restants del capítol
sleep-line-book-time = { $time } restants del llibre
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Última pàgina del capítol
        [one] Falta { $number } pàgina del capítol
       *[other] Falten { $number } pàgines del capítol
    }
sleep-line-book-pages =
    { $count ->
        [0] Última pàgina del llibre
        [one] Falta { $number } pàgina del llibre
       *[other] Falten { $number } pàgines del llibre
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Última pàgina
        [one] Falta { $number } pàgina
       *[other] Falten { $number } pàgines
    }
# A row and a title: a line of text about the book.
sleep-line = Línia sota la coberta
sleep-line-show = Mostra-la
sleep-line-show-search = Mostra la línia sota la coberta
# The value of the row Line under the cover: there is no line.
sleep-line-off = Desactivat
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = Del capítol
sleep-line-book = Del llibre
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Línia de progrés
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Temps restant
sleep-line-pages-left = Pàgines restants
sleep-line-title = Títol
sleep-line-percent = Percentatge
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Cap
sleep-line-progress-chapter = Capítol
sleep-line-progress-book = Llibre
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = temps restant
sleep-line-summary-pages = pàgines restants
sleep-line-summary-title = títol
sleep-line-summary-percent = percentatge
sleep-line-summary-progress = progrés
# The line under the cover of a finished book.
sleep-line-finished = Acabat
sleep-kw-line = repòs, pantalla de repòs, estalvi de pantalla, progrés, barra, temps restant, minuts, percentatge, pàgines, capítol, títol

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = El Traductor de Google està actiu. La clau de DeepL { $tier } es conserva per si hi tornes.
translate-note-deepl-with-key = Es fa servir la clau desada de l’API de DeepL { $tier }. Per a les llengües que DeepL no admet, es fa servir el Traductor de Google.
# A row and a title; its value is Google or DeepL.
translate-title-with = Tradueix amb
translate-note-key = Google funciona directament. DeepL necessita una clau gratuïta del seu web.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Escriu la clau
translate-change-the-key = Canvia la clau
translate-remove-the-key = Suprimeix la clau
translate-send-key = Envia-la per Wi-Fi
translate-send-key-search = Envia la clau de DeepL per Wi-Fi
translate-deepl-key = Clau de l’API de DeepL
translate-key-saved = S’ha desat la clau de l’API de DeepL
translate-enter-api-key = Introdueix una clau de l’API
# A heading over Google and DeepL.
translate-provider = Proveïdor
translate-provider-search = Proveïdor de traducció
translate-remove-key-search = Suprimeix la clau de DeepL
translate-key-removed = S’ha suprimit la clau de l’API de DeepL
translate-kw-provider = deepl, google
translate-kw-key = testimoni, token
translate-kw-transfer = enganxa, clau
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } a punt
# A button: opens the question about the update.
updates-button = Actualitza
# The top of Updates: the version that is ready, and the line under it.
updates-ready = { -app-name } { $version } està a punt
updates-size-and-date = { $size }, { $date }.
updates-file-ready = A punt per instal·lar des d’un fitxer del { $device }.
updates-file-waiting = És al { $device }, però encara hi falten fitxers.
updates-you-skipped = S’ha omès aquesta versió.
updates-you-have = Instal·lada: { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Instal·lada: compilació de desenvolupament { $version }.
# In place of a version that is ready.
updates-up-to-date = Al dia
# A row: what changed in every version.
updates-all-changes = Tots els canvis
# A button: this version isn’t offered again.
updates-skip = Omet aquesta
updates-refused-older = { $name } és per a una versió anterior de { -app-name }.
updates-refused-not-release = { $name } no és un ZIP de cap versió de { -app-name } a partir de la 0.6.0.
updates-refused-needs-newer = { $name } requereix una versió més recent de { -app-name }.
updates-refused-not-ours = { $name } no és una versió pròpia d’aquesta aplicació i s’ha ignorat.
updates-refused-damaged = { $name } està malmès.
updates-dev-on = Mode de desenvolupament activat
updates-dev-off = Mode de desenvolupament desactivat
updates-dev-off-restart = S’ha desactivat el mode de desenvolupament. Reinicia el { $device } perquè pugui entrar en repòs.
updates-install-search = Instal·la l’actualització
# A row; its value is the version’s number.
updates-version = Versió
# A row and a heading.
updates-check = Comprova si hi ha actualitzacions
# A button.
updates-check-now = Comprova-ho ara
updates-checked = Comprovat: { $when }
# A row and a title.
updates-whats-new = Novetats
updates-auto-off = Desactivat. { -app-name } només ho comprova quan l’hi demanes.
updates-auto-dev = Desactivat en instal·lacions de desenvolupament.
# Under updates-auto-check.
updates-auto-when = En iniciar l’aplicació o en despertar-se amb la Wi-Fi activada
updates-auto-check = Comprovació automàtica
updates-auto-check-search = Comprova automàticament si hi ha actualitzacions
updates-go-back = Torna a la versió { $version }
updates-kw-version = informació, compilació
updates-kw-check = actualització, versió nova
updates-kw-whats-new = notes de versió, canvis
updates-kw-go-back = retrocés, restauració, versió anterior
# Under Wi-Fi, while it changes.
wifi-note-turning-on = S’està activant…
wifi-note-turning-off = S’està desactivant…
wifi-note-checking = S’està comprovant la Wi-Fi…
wifi-note-on-ssh = Activada. Si desactives la Wi-Fi, també s’atura l’SSH.
wifi-note-unknown = No s’ha pogut llegir l’estat de la Wi-Fi. Torna a obrir la configuració per reintentar-ho.
wifi-auto-label = Wi-Fi automàtica
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Activat
# A tile, and the value of the row Wi-Fi.
wifi-off = Desactivat
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Automàtica
wifi-off-about = Es queda desactivada fins que l’activis.
wifi-on-about = Sempre activada.
wifi-automatic-about = S’activa només quan cal. Estalvia bateria.
wifi-note-until-sleep = Activada fins que el { $device } entri en repòs; després, Automàtica.
wifi-transfer = Transferència per Wi-Fi
transfer-ask-code = Demana un codi
transfer-ask-code-note = Desactivat: tothom en aquesta Wi-Fi pot enviar llibres i veure els que hi ha
wifi-kw-wifi = sense fil, xarxa, internet
wifi-kw-auto = sense fil, xarxa, wi-fi automàtica, wifi
wifi-kw-transfer = puja, envia, ordinador, navegador, demana un codi
wifi-kw-code = demana un codi, codi, pin, contrasenya, vinculació, inici de sessió
wifi-kw-ssh = terminal, remot, desenvolupadors, servidor SSH
# Under SSH, while it changes.
ssh-note-starting = S’està iniciant…
ssh-note-stopping = S’està aturant…
ssh-note-off = Per a experts: controla el { $device } des d’un ordinador.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    o root@{ $ip }. Continua actiu quan es tanca { -app-name }. Desactiva’l per estalviar bateria.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    Continua actiu quan es tanca { -app-name }. Desactiva’l per estalviar bateria.
ssh-note-waiting-wifi = Activat. S’està esperant que es connecti la Wi-Fi…
ssh-note-no-wifi-connection = Activat, però la Wi-Fi no s’ha connectat. Comprova la xarxa a la configuració del { $device }.
ssh-note-no-network = Activat, però no hi ha xarxa. Activa la Wi-Fi per connectar-t’hi.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Automàtic
sync-dir-manual = Manual
# A choice: another server than the ones named.
sync-preset-another = Un altre
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Desactivat
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = ara mateix
sync-ago-minutes =
    { $count ->
        [one] fa { $count } min
       *[other] fa { $count } min
    }
sync-ago-hours =
    { $count ->
        [one] fa { $count } hora
       *[other] fa { $count } hores
    }
sync-ago-earlier = fa estona
sync-note-wrong-login = El nom d’usuari o la contrasenya no són correctes. La sincronització automàtica esperarà que canviïs les credencials.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Sincronitzat: { $when }
sync-note-unreachable = No s’ha pogut contactar amb el servidor. Últim intent: { $when }.
sync-note-error = { $error }. Últim intent: { $when }.
sync-note-idle = Envia les posicions pendents i comprova el llibre obert.
# A button.
sync-now = Sincronitza ara
sync-server-label = Sincronització amb servidor
sync-off-note = Reprèn la lectura on la vas deixar en un mòbil, un lector web o un altre lector electrònic, mitjançant un servidor de sincronització BookOrbit o KOReader.
sync-amazon = Sincronitza amb el lector d’Amazon
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Mantén la mateixa posició
sync-amazon-row = Lector d’Amazon
sync-amazon-line = Manté la mateixa pàgina en tots dos.
sync-koreader-line = Si l’última lectura del llibre ha estat allà, pregunta si cal anar a aquella pàgina.
sync-devices-line = Permet continuar-hi des de la mateixa pàgina. Cal un compte.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Sincronització
sync-when = Quan
sync-when-search = Quan se sincronitza
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = en obrir
sync-when-waking = en despertar-se
sync-when-closing = en tancar
sync-kw-when = sincronització, opcions de sincronització, automàtica, manual, obrir, despertar, interval, wifi, wi-fi, bateria
# The tiles of the panel When.
sync-get-label = Obtén la posició més recent
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = En obrir un llibre
sync-get-wake = En despertar-se
# A heading: when the place is sent to the server.
sync-send-label = Envia la meva posició
sync-send-closing = En tancar un llibre o entrar en repòs
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = També durant la lectura
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Desactivat
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [one] Cada minut
       *[other] Cada { $count } minuts
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Bateria mínima per activar la Wi-Fi i sincronitzar
sync-what-to-send = Què s’envia
sync-what-to-send-search = Què s’envia al servidor
sync-kw-what = sincronització, ressaltats, notes, títol, autor, dades, detalls, metadades
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Posició
sync-send-value-highlights = ressaltats
sync-send-value-details = títol
sync-send-highlights-tile = Ressaltats i notes
sync-send-details-tile = Títol i autor
sync-send-only-place = Aquest servidor només accepta la posició.
sync-send-with-place = S’envien juntament amb la posició.
sync-send-not-encrypted = Aquest servidor no fa servir xifratge: altres persones de la xarxa ho poden llegir.
sync-same-book = Com es reconeix el mateix llibre
sync-kw-match = sincronització, coincidència, nom de fitxer, contingut, document, binari, calibre, cerca llibres per
# How the same book is recognised on two devices.
sync-match-contents = Pel contingut del fitxer
sync-match-filename = Pel nom del fitxer
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Importa una sola vegada
sync-from-koreader = Des de KOReader
sync-from-koreader-line = Copia l’última pàgina de cada llibre i els ressaltats
sync-from-amazon = Des del lector d’Amazon
sync-from-amazon-line = Copia l’última pàgina de cada llibre
sync-kw-amazon = sincronització, posició, progrés, kindle, amazon, sincronització del progrés
sync-kw-sync = sincronització, posició, bookorbit, koreader, crosspoint, readest, servidor, sincronització del progrés
sync-kw-send = sincronització, posició, automàtica, manual, enviament
sync-kw-actions = comprova, envia
sync-koreader-note = Servidor públic de KOReader. Crea el compte a KOReader abans de continuar.
sync-bookorbit-note = Fes servir les credencials de Configuració → KOReader de BookOrbit.
sync-crosspoint-library-note = Crea primer un compte a l’aplicació CrossPoint Sync o al seu web. Per defecte, l’aplicació amaga els llibres sense títol o nom de fitxer.
# Rows and fields for the login to the server.
sync-username = Nom d’usuari
sync-password = Contrasenya
sync-test-the-connection = Prova la connexió
# The value of Test the connection.
sync-test-running = S’està provant…
sync-test-works = Funciona
sync-enter-password = Introdueix una contrasenya
sync-server-search = Servidor de sincronització
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Servidor
# In place of an address or a login that isn’t typed yet.
sync-not-set = Sense configurar
sync-address = Adreça
sync-address-search = Adreça del servidor de sincronització
sync-login = Nom d’usuari i contrasenya
sync-name-and-password = Nom i contrasenya
sync-password-missing = Falta la contrasenya
sync-test-unreachable = No s’ha pogut contactar amb el servidor.
sync-test-error = { $error }.
sync-test-bookorbit-login = El nom d’usuari o la contrasenya no són correctes. Fes servir les credencials de Configuració → KOReader de BookOrbit, no les del compte de BookOrbit.
sync-server-kw-preset = bookorbit, koreader, crosspoint, kosync
sync-server-kw-address = servidor, url
sync-server-kw-login = inici de sessió, compte, nom d’usuari
sync-server-kw-test = comprova, inicia sessió
sync-readest-note = Només se sincronitzen les posicions de lectura dels EPUB. Readest les aplica quan tornes a obrir el llibre.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Inicia la sessió amb Readest
sync-readest-sign-in-again = Torna a iniciar la sessió
sync-readest-account = Sessió iniciada com a { $username }
sync-readest-getting-code = S’està obtenint un codi…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Escaneja el codi QR o obre { $link } i introdueix aquest codi:
sync-readest-waiting = S’està esperant l’aprovació…
sync-readest-sign-out = Tanca la sessió
sync-readest-signing-out = S’està tancant la sessió…
sync-readest-sign-out-anyway = Tanca la sessió igualment
sync-readest-signed-out = Readest ha tancat la sessió en aquest { $device }
sync-readest-note-signed-out = Readest ha tancat la sessió en aquest { $device }. La sincronització automàtica es reprendrà quan tornis a iniciar la sessió.
sync-readest-err-expired = El codi d’accés ha caducat
sync-readest-err-refused = Readest ha rebutjat l’inici de sessió
sync-readest-err-network = No s’ha pogut contactar amb Readest: { $error }
sync-readest-err-status = Readest ha respost amb el codi { $code }
sync-readest-err-unreadable = No s’ha pogut llegir la resposta de Readest
sync-readest-err-storage = No s’han pogut desar les credencials de Readest
sync-readest-err-key-id = L’identificador de la clau desada de Readest no és vàlid
sync-send-details = Envia les dades del llibre
sync-server-kw-details = sincronització, metadades, títol, autor, nom de fitxer
sync-send-highlights = Envia els ressaltats
sync-send-highlights-readest-note = No es transfereixen les notes, els colors ni les modificacions.
sync-send-highlights-unsupported = El servidor no accepta ressaltats.
sync-server-kw-highlights = sincronització, ressaltats, notes, retalls
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Mai
sync-opt-always = Sempre
sync-opt-check-open = Comprova en obrir un llibre
sync-opt-check-wake = Comprova quan el { $device } surti del repòs
sync-opt-send-reading = Envia durant la lectura
sync-opt-turn-wifi = Activa la Wi-Fi per sincronitzar
sync-opt-wifi-manual-note-place = Només amb la Wi-Fi automàtica (Configuració → General → Wi-Fi).
sync-opt-kw-check-open = sincronització, comprova, obre, llibre
sync-opt-kw-check-wake = sincronització, comprova, despertar, repòs
sync-opt-kw-send-every = sincronització, enviament, interval, lectura, minuts
sync-opt-kw-wifi = sincronització, sense fil, bateria
sync-opt-match-note = Fes servir el mateix criteri que als altres dispositius.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = No s’ha pogut llegir la configuració de les carpetes de diccionaris. Només se cerca a la carpeta de { -app-name }. { $error }
dicts-warn-folder-absent = { $folder } no està disponible.
dicts-warn-folder-limit = { $folder } conté massa fitxers. Pot ser que hi faltin alguns diccionaris.
dicts-warn-sets-not-added = No s’han pogut afegir els diccionaris nous als conjunts. { $error }
dicts-warn-prefs-unreadable = No s’han pogut llegir les preferències dels diccionaris. Tots els diccionaris estan activats en l’ordre en què s’han trobat. Si canvies un diccionari, se substituiran les preferències desades. { $error }
dicts-err-forget-found = Només es pot oblidar un diccionari que falta. Toca primer «Torna a cercar» a «Carpetes».
dicts-err-delete-failed = No s’ha pogut suprimir el diccionari. { $error }
dicts-err-delete-missing = Aquest diccionari ja no està instal·lat.
dicts-err-delete-not-native = Aquí només es poden suprimir els diccionaris de la carpeta de { -app-name }.
dicts-err-delete-read-detail = No s’han pogut llegir els diccionaris instal·lats.
dicts-err-delete-stopped = El servei de diccionaris s’ha aturat. Torna-ho a provar.
dicts-err-prefs-reread = S’han tornat a poder llegir les preferències dels diccionaris i no s’ha canviat res. Torna a aplicar el canvi.
dicts-err-prefs-too-big = Les preferències dels diccionaris superen el límit d’1 MiB. Suprimeix els conjunts que no fas servir o oblida els diccionaris que falten abans de continuar.
dicts-assigned-to = Assignat a { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Integrat
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Activat
dicts-dictionary-off = Desactivat
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Mida del text
# A button.
dicts-delete = Suprimeix
dicts-delete-dictionary-message = Vols suprimir «{ $name }»? Se suprimiran els fitxers de la carpeta de diccionaris de { -app-name } i s’oblidarà el diccionari de tots els conjunts. No es pot desfer.
dicts-delete-dictionary-title = Suprimeix el diccionari
dicts-delete-set-message = Vols suprimir «{ $name }»? Se’n suprimiran l’ordre dels diccionaris, les opcions d’activació i les llengües. Els llibres que el feien servir passaran al conjunt de la seva llengua o al conjunt per defecte.
dicts-delete-set-title = Suprimeix el conjunt
dicts-deleting = S’està suprimint…
dicts-details = Detalls
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = On és
dicts-details-file-in-folder = El fitxer { $file }, a la carpeta { $folder }.
# A label; the reason is under it.
dicts-details-not-read = No s’ha pogut llegir
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = Les paraules d’aquesta llengua no tindran formes bàsiques fins que es pugui llegir. «Torna a cercar», a «Carpetes», ho torna a provar.
dicts-details-from-get-more = De «Més diccionaris»
# The page of a language’s word forms.
dicts-details-forms-from = D’on venen
dicts-details-hunspell = El diccionari Hunspell { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Fitxers de la carpeta hunspell
# A label over files that aren’t used.
dicts-details-unused = No es fan servir
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Aquesta llengua té formes de paraules pròpies.
dicts-details-unused-first = { $files }. Només es fa servir el primer per ordre de nom.
dicts-edit-language-codes = Edita els codis de llengua
dicts-editor-languages-placeholder = Codis de llengua
dicts-enter-set-name = Introdueix un nom per al conjunt
# A row and a title.
dicts-folders = Carpetes
dicts-hint-new = Els conjunts nous tenen tots els diccionaris desactivats. Activa’ls en l’ordre en què vols que es consultin.
dicts-invalid-language-tag = L’etiqueta de llengua no és vàlida
# A label; the languages are beside it.
dicts-languages = Llengües
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Cal preparar-lo
dicts-not-read = Error de lectura
# A dictionary whose files aren’t there any more.
dicts-missing = Falta
dicts-missing-details = Aquest diccionari ja no és al disc. Se’n conserven l’ordre i les opcions d’activació a cada conjunt fins que l’oblidis.
# A button: a new set of dictionaries.
dicts-new-set = Conjunt nou
dicts-not-installed = No instal·lat
dicts-note-checking = S’estan comprovant els diccionaris…
dicts-note-empty-set = No s’ha trobat cap diccionari. Afegeix una carpeta o copia els fitxers StarDict a la carpeta de diccionaris de { -app-name }.
dicts-wordforms-note = Mantén premut «vaig» i el diccionari trobarà «anar».
dicts-problems-title = Problemes dels diccionaris
dicts-retry-reading = Torna a provar la lectura
dicts-save-prefs-error = No s’han pogut desar les preferències dels diccionaris: { $error }
# The name of the set for every language without its own.
dicts-set-default = Per defecte
dicts-set-no-languages = Cap llengua assignada
dicts-title = Diccionaris
# A row and a title: dictionaries to download.
dicts-title-get-more = Més diccionaris
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Conjunts per llengua
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Toca per veure què no s’ha pogut llegir
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Consulta
# A field: what the set is called.
dicts-set-name = Nom
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } paraula.
       *[other] { $shown } paraules.
    }
dicts-from-get-more = De «Més diccionaris».
dicts-in-folder = A { $folder }.
dicts-delete-pack-message = Vols suprimir «{ $name }»? Es pot tornar a baixar des de «Més diccionaris».
dicts-missing-note = Falta. Els seus fitxers ja no hi són.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Mou amunt
dicts-move-down = Mou avall
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Oblida
dicts-cannot-move = No s’ha pogut moure aquest diccionari. Toca «Torna a cercar» a «Carpetes» i torna-ho a provar.
# The size of the text in a lookup.
dicts-lookup-same-size = Igual que el llibre
dicts-lookup-same-search = Text de la consulta com el del llibre
dicts-lookup-size-search = Mida del text de la consulta
dicts-sets-default-sub = Per a totes les altres llengües
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } activat
       *[other] { $count } activats
    }
dicts-sets-note = Cada conjunt té els seus diccionaris en un ordre propi.
dicts-new-set-search = Conjunt de diccionaris nou
dicts-languages-note = Els llibres en aquestes llengües fan servir aquest conjunt. Cada llengua té un sol conjunt: si s’activa aquí, es treu de l’altre.
dicts-kw-get-more = obtén diccionaris, baixa, instal·la, viccionari, wiktionary, tesaurus
dicts-kw-lookup-size = targeta de consulta, targeta petita, mida de la lletra, automàtica, finestra emergent
dicts-kw-sets = conjunts de diccionaris, llengües, ordre, assigna
dicts-kw-wordforms = hunspell, formes bàsiques, arrels, flexió, rus
dicts-kw-folders = stardict, torna a escanejar, escaneja, koreader, fitxers
dicts-title-new-set = Conjunt nou
dicts-title-set = Conjunt de diccionaris
dicts-title-set-languages = Llengües del conjunt
dicts-unavailable = Aquest diccionari ja no està disponible
dicts-unreadable-tap = No s’ha pogut llegir · Toca per veure’n els detalls
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Formes de paraules
dicts-wordforms-builtin-detail = Integrat a { -app-name }.
dicts-wordforms-details-title = Formes de paraules: { $language }
dicts-wordforms-unsupported-note = El diccionari Hunspell { $dictionary } fa servir la codificació { $encoding }, que l’aplicació no pot llegir. Les paraules d’aquesta llengua no tenen formes bàsiques. Instal·la’n una còpia en UTF-8 i toca «Torna a cercar» a «Carpetes».
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } necessita atenció
       *[other] { $count } necessiten atenció
    }
# The value of the row Word forms.
dicts-wordforms-none = No n’hi ha cap d’instal·lat
dicts-wordforms-not-installed-note = No instal·lades. Quan una versió ofereixi les formes de paraules d’aquesta llengua, seran a Configuració → General → Actualitzacions → Baixades.
dicts-wordforms-offer-sub = No instal·lat · Baixada de { $size }
dicts-wordforms-russian-available = Rus disponible
dicts-wordforms-unsupported-sub = Codificació no compatible: { $encoding } · fes servir una còpia en UTF-8
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Ressalta
lookup-action-note = Nota
lookup-action-search = Cerca
lookup-action-select-more = Selecciona més
# A button on the bar over a book: opens the search.
lookup-bar-search = Cerca
lookup-base-forms-of =
    { $count ->
        [one] Forma bàsica de «{ $query }»
       *[other] Formes bàsiques de «{ $query }»
    }
lookup-char-count =
    { $count ->
        [one] { $count } caràcter
       *[other] { $count } caràcters
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Seleccionada
lookup-choice-this-book = Aquest llibre
lookup-choose-language = Tria una llengua
# While an online lookup waits.
lookup-connecting-wifi = S’està connectant a la Wi-Fi…
# A button: gets a dictionary.
lookup-download = Baixa
lookup-download-size = Baixa ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } entrada
       *[other] { $count } entrades
    }
lookup-forms-hint = Les formes de paraules en rus permeten trobar formes bàsiques com читать a partir de читала.
lookup-incomplete = Cerca incompleta: no s’han pogut llegir alguns diccionaris. Obre «Diccionaris» per veure’n els detalls.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count =
    { $count ->
        [one] { $count } coincidència
       *[other] { $count } coincidències
    }
lookup-layout-error = No s’ha pogut compondre aquest text: { $error }
lookup-looking-up = S’està consultant…
lookup-entry-no-text = Aquesta entrada no conté cap definició en un format de text compatible.
lookup-entries-omitted = [S’han omès les altres entrades]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (forma bàsica)
lookup-match-parts = { $headwords } (parts)
lookup-miss =
    { $count ->
        [one] No és al diccionari.
       *[other] No és en cap dels { $count } diccionaris.
    }
lookup-miss-hint = Toca el llapis per corregir la paraula o cerca-la a la Viquipèdia.
lookup-miss-long-hint = Prova un altre conjunt de diccionaris.
lookup-msg-disabled = Tots els diccionaris estan desactivats. Obre «Diccionaris» per activar-ne un.
lookup-msg-none-found = No s’ha trobat cap diccionari. Baixa’n un a Configuració → Lectura → Diccionaris → Més diccionaris. O copia un diccionari StarDict a la carpeta de diccionaris de l’aplicació i toca «Torna a cercar» a «Carpetes» allà mateix.
lookup-nothing-here = Aquí no hi ha res
lookup-parts-of = Parts de «{ $query }»
lookup-picker-choose-set = Tria un conjunt per a aquest llibre
lookup-picker-no-languages = Cap llengua assignada
lookup-provider-deepl-api-key = Amb la teva clau de l’API
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = DeepL no tradueix des d’aquesta llengua ({ $language }); respon el Traductor de Google
lookup-provider-deepl-no-into = DeepL no tradueix a aquesta llengua ({ $language }); respon el Traductor de Google
lookup-provider-google = Traductor de Google
lookup-provider-google-sub = No cal configurar-lo
lookup-read-error = No s’ha pogut llegir aquesta entrada. Obre «Diccionaris» per veure’n els detalls o tria un altre resultat.
lookup-save-prefs-error = No s’han pogut desar les preferències dels diccionaris
# A button and a key: looks up the word typed.
lookup-submit = Consulta
# Tabs of a lookup: one word.
lookup-tab-dictionary = Diccionari
lookup-tab-translate = Tradueix
lookup-tab-wikipedia = Viquipèdia
lookup-translate-already-in = El text ja és en { $language }
lookup-translate-already-in-body = El text ja és en la llengua de destinació. Tria’n una altra.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Automàtic
lookup-translate-auto-detected = Automàtic ({ $language })
lookup-translate-detect-auto = Detecta automàticament
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · DeepL no tradueix des d’aquesta llengua ({ $language })
lookup-translate-fallback-into = { $service } · DeepL no tradueix a aquesta llengua ({ $language })
lookup-translate-fallback-no-key = { $service } · No hi ha cap clau de DeepL desada
lookup-translate-into-which = A quina llengua vols traduir?
# In place of the translation.
lookup-translate-waiting = S’està traduint…
lookup-wifi-off = La Wi-Fi està desactivada.
lookup-wifi-off-hint = La Viquipèdia i la traducció la necessiten. Els diccionaris funcionen sense.
lookup-wifi-on = Activa la Wi-Fi
lookup-wiki-empty-article = Aquest article no conté text per mostrar.
lookup-wiki-nothing-hint = Toca el llapis per canviar les paraules o tria una altra llengua.
lookup-wiki-opening = S’està obrint «{ $title }»…
# A heading over more articles.
lookup-wiki-other-matches = Altres coincidències
lookup-wiki-redirected = Redirigit des de «{ $from }»
lookup-wiki-result-count =
    { $count ->
        [one] { $count } resultat
       *[other] { $count } resultats
    }
lookup-wiki-searching = S’està cercant a la Viquipèdia en { $language }…
online-err-busy = Massa sol·licituds des d’aquesta xarxa. Espera un minut i torna-ho a provar.
online-err-choose-another-language = Tria una altra llengua.
online-err-connecting = Torna-ho a provar d’aquí a un moment.
online-err-no-article = Pot ser que s’hagi mogut o suprimit.
online-err-no-connection = Comprova que tinguis una xarxa desada a l’abast i torna-ho a provar.
online-err-query-too-long = Consulta poques paraules alhora.
online-err-quota = Has arribat al límit mensual de caràcters. Canvia al Traductor de Google a Configuració o torna-ho a provar més endavant.
online-err-refused = Ha respost «{ $code }». Torna-ho a provar més endavant.
online-err-status = Ha respost amb l’error { $code }. Torna-ho a provar més endavant.
online-err-text-too-long = Selecciona com a màxim 4.000 caràcters alhora.
online-err-timeout = Pot ser que la connexió sigui lenta.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = El servei { $service } està ocupat
online-err-title-connecting = La Wi-Fi encara s’està connectant
online-err-title-language = { $service } no admet aquesta llengua
online-err-title-no-article = No s’ha trobat cap article
online-err-title-no-connection = No s’ha pogut establir la connexió Wi-Fi
online-err-title-problem = Hi ha hagut un problema amb { $service }
online-err-title-query-too-long = El text és massa llarg per consultar-lo
online-err-title-quota = S’ha superat la quota de { $service }
online-err-title-same-language = Les dues llengües coincideixen
online-err-title-text-too-long = El text és massa llarg per traduir-lo
online-err-title-timeout = { $service } ha trigat massa a respondre
online-err-title-tls = No s’ha pogut establir una connexió segura
online-err-title-unauthorized = { $service } ha rebutjat la clau de l’API
online-err-title-unreachable = No s’ha pogut contactar amb { $service }
online-err-title-wifi-off = La Wi-Fi està desactivada
online-err-tls = Comprova que la data i l’hora del { $device } siguin correctes i torna-ho a provar.
online-err-too-large = La resposta és massa gran per mostrar-la.
online-err-unauthorized-place = Comprova la clau de l’API de DeepL a Configuració → Lectura → Diccionaris → Tradueix amb, o enganxa-la des de la transferència per Wi-Fi.
online-err-unreachable = Pot ser que aquesta xarxa no tingui accés a internet.
online-err-unreadable = No s’ha pogut llegir la resposta.
online-err-wifi-off-turn-on = Activa-la a la configuració ràpida o a la configuració del { $device } i torna-ho a provar.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Pas de pàgina
setup-page-books = Els teus llibres
setup-page-readers = Dels altres lectors
setup-page-ready = Tot a punt
setup-page-count = { $current } de { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Enrere
setup-next = Següent
setup-skip-setup = Omet la configuració inicial
# Where "Skip setup" doesn’t fit.
setup-skip = Omet
setup-start = Comença
setup-welcome-title = Et donem la benvinguda a { -app-name }
setup-welcome-subtitle = Tria unes quantes opcions abans de començar. Les pots canviar més endavant a Configuració.
setup-hand-question = Amb quina mà subjectes el { $device }?
setup-hand-note = Els menús i els botons s’obren en aquell costat, sota el polze.
# The answers to the question which hand holds the device.
setup-hand-left = Mà esquerra
setup-hand-right = Mà dreta
setup-turning-intro = Lliscar de costat sempre passa pàgina. Els tocs també ho poden fer:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Toc en un costat
setup-tap-half = Toc en una meitat
setup-only-swipes = Només lliscar
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Prova-ho
setup-try-next = Pàgina següent
setup-try-here = Has tocat aquí
setup-try-off = Un toc no fa res
setup-corner = Punt de llibre amb un toc al racó superior
setup-books-intro = Es mostren els llibres d’aquestes carpetes i de les que hi ha a dins.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = Encara no hi ha llibres al { $device }?
# The same place when there are some.
setup-more-books = Més llibres
setup-transfer-line = Des d’un mòbil o un ordinador
setup-catalogs-line = Llibres gratuïts i el servidor propi
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Posició en { $count } llibre
       *[other] Posicions en { $count } llibres
    }
# $found is that list.
setup-koreader-found = { $found }. Els fitxers de KOReader no canvien.
# A heading.
setup-amazon = Lector d’Amazon
setup-same-place = Mantén la mateixa posició en tots dos
setup-same-place-line = Per als llibres que tots dos poden obrir
setup-store-books = Mostra els llibres de la botiga Kindle
setup-store-books-line = S’obren al lector d’Amazon
setup-amazon-bring = Importa les posicions
setup-amazon-places =
    { $count ->
        [one] { $count } llibre que s’hi ha llegit
       *[other] { $count } llibres que s’hi han llegit
    }
setup-updates-line = Només amb la Wi-Fi activada
setup-ready-again = Aquesta pàgina també és a Configuració → General → Ajuda.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Llisca amunt
gesture-menu-line = Menú del llibre: text, índex, notes, cerca, biblioteca
gesture-drawer = Llisca avall des de dalt
gesture-drawer-line = Llum, Wi-Fi, mode fosc, configuració
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, mode fosc, configuració
gesture-word = Mantén premuda una paraula
gesture-word-line = El significat. Arrossega per seleccionar text i ressaltar-lo
gesture-mark = Doble toc en una paraula
gesture-mark-line = Una marca de lectura per retrobar la línia
gesture-light = Mantén premuda la vora i llisca
gesture-light-line = Més llum o menys
transfer-stop-title = Vols aturar la transferència per Wi-Fi?
transfer-stop-message = Encara s’està rebent un fitxer. Si atures la transferència ara, es cancel·larà.
transfer-keep-waiting = Continua esperant
# A button.
transfer-stop-button = Atura
transfer-again-title = Vols tornar a iniciar la transferència per Wi-Fi?
transfer-again-message = Encara s’està rebent un fitxer. Si es torna a iniciar, es cancel·larà.
transfer-starting-again = S’està tornant a iniciar…
transfer-restart-question = Vols reiniciar l’aplicació?
transfer-restart-button = Reinicia
transfer-exit-button = Surt
transfer-restart-own-files = Has modificat fitxers propis de l’aplicació. Els llegeix quan s’inicia i, fins aleshores, pot sobreescriure els canvis.
transfer-exit-message = Has modificat les dades de { -app-name } per Wi-Fi. Surt de { -app-name } i torna’l a obrir per aplicar els canvis. Fins aleshores, { -app-name } els pot sobreescriure. En sortir, no es desen les dades.
# A short message.
transfer-later-toast = { -app-name } pot sobreescriure els canvis fins que es torni a iniciar.
transfer-restarting = S’està reiniciant…
# While it works.
transfer-stopping = S’està aturant…
transfer-start-again = Torna a iniciar
transfer-saved-networks = { -app-name } fa servir les xarxes desades a la configuració del { $device }.
transfer-starting-title = S’està activant la Wi-Fi…
transfer-waiting-title = S’està esperant que es connecti la Wi-Fi…
transfer-no-network-title = La Wi-Fi no s’ha connectat
transfer-no-network-note = Comprova la xarxa a la configuració del { $device } i torna-ho a provar.
transfer-stopped-title = S’ha aturat la transferència per Wi-Fi
transfer-stopped-idle-note = S’atura després de 10 minuts d’inactivitat per estalviar bateria.
transfer-stopped-slept-note = S’atura mentre el { $device } està en repòs.
transfer-failed-wifi-title = No s’ha pogut activar la Wi-Fi
transfer-failed-wifi-note = Torna-ho a provar o activa la Wi-Fi a la configuració del { $device }.
transfer-failed-port-title = El port 80 està ocupat
transfer-failed-port-note = Un altre programa del { $device } està fent servir aquest port.
transfer-failed-server-title = No s’ha pogut iniciar la transferència per Wi-Fi
transfer-failed-server-note = Torna-ho a provar. Trobaràs els detalls a verso.log.
transfer-open-prompt = Al mòbil o a l’ordinador, obre
# Under the address: another one that also works.
transfer-or-ip = o { $ip }
# Over the number to type in the browser.
transfer-code-label = Codi
transfer-picture-note = La imatge ja inclou el codi. Tots dos dispositius han de ser a la mateixa Wi-Fi.
transfer-locked-back = Massa codis incorrectes. Toca «Enrere» i torna a obrir la transferència per Wi-Fi per obtenir un codi nou.
transfer-no-code-open = Tothom en aquesta Wi-Fi la pot obrir.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = S’està rebent, { $percent } %
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = A { $folder }
# In place of the code.
transfer-locked-label = Accés blocat
transfer-no-code-label = No cal cap codi
# A heading over the books and files that came.
transfer-received-label = Rebuts
transfer-received-empty = Els llibres i els diccionaris que enviïs apareixeran aquí.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = S’ha suprimit: { $name }
transfer-activity-dictionary = Diccionari: { $name }
transfer-setting-catalogs-saved = Catàlegs desats des de la pàgina web
transfer-setting-sync-saved = S’han desat les credencials de sincronització
transfer-setting-translate = Traducció: { $provider }
# A button.
calibre-disconnect = Desconnecta
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Sense connexió
calibre-slept-note = La connexió s’interromp mentre el { $device } està en repòs.
calibre-searching-title = S’està cercant el calibre…
calibre-start-note = Al calibre, obre el menú de connexió i compartició i inicia la connexió amb un dispositiu sense fil.
calibre-connecting-title = S’està connectant a { $host }…
calibre-connected-title = Connexió establerta amb «{ $library }»
calibre-connected-note = A { $host }. Envia llibres des del calibre i apareixeran a la biblioteca.
calibre-not-found-title = No s’ha trobat el calibre
calibre-not-found-here = Al calibre, obre el menú de connexió i compartició i inicia la connexió amb un dispositiu sense fil. L’ordinador ha de ser a la mateixa xarxa Wi-Fi. Si encara no es troba, escriu a «Adreça», aquí sota, l’adreça que mostra el calibre.
calibre-failed-address-here = Comprova «Adreça», aquí sota. Ha de ser com ara 192.168.1.20:9090.
calibre-failed-connect-typed-here = Comprova «Adreça», aquí sota, i que la connexió amb dispositius sense fil del calibre estigui activada.
calibre-wrong-password-here = El calibre demana una contrasenya. Comprova «Contrasenya», aquí sota.
calibre-failed-address-title = L’adreça del calibre no és vàlida
calibre-failed-connect-title = No s’ha pogut connectar a { $host }
calibre-failed-connect-note = Comprova que la connexió amb dispositius sense fil del calibre continuï activa i torna-ho a provar.
calibre-failed-library-title = No es poden rebre llibres
calibre-failed-lost-title = S’ha perdut la connexió
calibre-failed-lost-note = El calibre o la xarxa Wi-Fi ha deixat de respondre.
calibre-ended-title = El calibre s’ha desconnectat
calibre-ended-note = El calibre ha tancat la connexió.
calibre-wrong-password-title = Contrasenya incorrecta
calibre-busy-title = El calibre està ocupat
calibre-busy-note = El calibre està connectat a { $device }. Desconnecta’l des d’allà i torna-ho a provar.
# The same where the device’s name isn’t known.
calibre-busy-note-other = El calibre està connectat a un altre dispositiu. Desconnecta’l des d’allà i torna-ho a provar.
# A heading over the books that came.
calibre-received-label = Rebuts
calibre-received-empty = Aquí apareixeran els llibres que enviïs des del calibre.
calibre-receiving = S’està rebent «{ $title }»
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } de { $total }
calibre-received =
    { $count ->
        [one] { $count } llibre rebut
       *[other] { $count } llibres rebuts
    }
calibre-deleted =
    { $count ->
        [one] { $count } llibre suprimit
       *[other] { $count } llibres suprimits
    }
# After a book’s name.
calibre-not-received = no rebut
# A button.
calibre-connect = Connecta’t al calibre
calibre-connect-first = Primer, al calibre: obre el menú de connexió i compartició i inicia la connexió amb un dispositiu sense fil.
calibre-kw-connect = calibre, sense fil, envia al dispositiu
calibre-address = Adreça del calibre
# calibre’s address, on calibre’s own page.
calibre-row-address = Adreça
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Automàtica
calibre-kw-address = ip, amfitrió, port, servidor
calibre-address-invalid = Escriu una adreça com ara 192.168.1.20:9090.
calibre-address-is-catalog = Les adreces de catàleg van a Biblioteca → Catàlegs.
calibre-password = Contrasenya
# The value of the row Password: calibre asks for none.
calibre-password-none = Cap
calibre-kw-password = contrasenya
calibre-folder-default = A la primera carpeta de la biblioteca
calibre-folder-default-sub = A { $folder }
calibre-err-no-library-folder = Primer afegeix una carpeta a la biblioteca.
calibre-err-records-read = No s’ha pogut llegir la llista de llibres enviats pel calibre.
calibre-err-records-save = No s’ha pogut desar la llista de llibres enviats pel calibre: { $error }
calibre-err-file-name = No s’ha pogut triar un nom de fitxer: { $error }
calibre-err-make-folder = No s’ha pogut crear la carpeta { $folder }.
calibre-err-folder = No es poden enviar llibres a { $folder }: { $error }.
calibre-err-restart-first = Primer reinicia { -app-name } al { $device }.
calibre-err-name-taken = Ja hi ha un altre llibre del calibre amb aquest nom al { $device }.
calibre-err-format = { -app-name } no pot llegir aquest tipus de llibre.
calibre-err-write = No s’ha pogut escriure el llibre: { $error }
calibre-err-save-book = No s’ha pogut desar el llibre: { $error }
calibre-err-delete = No s’ha pogut suprimir { $name }: { $error }
# Buttons, here and in downloads-remove.
downloads-install = Instal·la
downloads-remove = Suprimeix
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } instal·lada
       *[other] { $count } instal·lades
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Instal·lada, { $size }
downloads-line-from-file = Des d’un fitxer del { $device }, { $size }
downloads-line-update-first = { $size }, cal actualitzar l’aplicació
downloads-restarts-note = En instal·lar o suprimir una baixada, l’aplicació es reinicia. Els llibres i les posicions no canvien.
downloads-checking = S’està comprovant si hi ha baixades…
downloads-empty-title = Encara no hi ha baixades
downloads-empty-note = Si una versió ofereix tipus de lletra o formes de paraules opcionals, apareixeran aquí.
downloads-update-first = Actualitza { -app-name } primer
downloads-update-first-note-place = Les baixades són de la versió més recent, la { $version }. Actualitza a Configuració → General → Actualitzacions.
module-remove-title = Vols suprimir { $name }?
module-remove-message = { -app-name } es reiniciarà i tornarà a la pantalla d’inici per suprimir-lo. Els seus fitxers ({ $size }) se suprimiran amb l’actualització o baixada següent.
# A button: closes the question.
module-not-now = Ara no
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }Baixada de { $download }, { $unpacked } un cop instal·lat. { -app-name } es reiniciarà i tornarà a la pantalla d’inici per instal·lar-lo.
module-install-from-file-message = { $about }S’instal·la del fitxer de { $size } del { $device }, sense baixar res. { $unpacked } un cop instal·lat. { -app-name } es reiniciarà a l’inici per instal·lar-lo.
module-fonts-reopen-note = { -app-name } ha de tornar a compondre els llibres. Poden trigar més a obrir-se la primera vegada.
module-blocked-remove = Inicia { -app-name } de la manera habitual per suprimir baixades.
module-blocked-install = Inicia { -app-name } de la manera habitual per instal·lar baixades.
# Headings over dictionaries to download.
get-dicts-heading-books = En les llengües dels teus llibres
get-dicts-heading-others = Altres llengües
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Instal·lat
get-dicts-state-update = Actualització disponible
get-dicts-state-waiting = En espera
get-dicts-state-preparing = S’està preparant…
get-dicts-state-unpacking = S’està descomprimint…
get-dicts-state-installing = S’està instal·lant…
get-dicts-state-removing = S’està suprimint…
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Tesaurus: { $language }
get-dicts-licence = Llicència: { $licence }.
get-dicts-source = Font: { $url }
get-dicts-search-placeholder = Llengua o diccionari
get-dicts-row-percent = { $percent } %
get-dicts-row-needs-newer = Requereix una versió més recent de l’aplicació
# The download failed.
get-dicts-failed = Ha fallat
get-dicts-note-fetching = S’està obtenint la llista de diccionaris…
get-dicts-note-stale = Es mostra la llista de { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = S’ha suprimit { $name }
get-dicts-toast-ready = { $name } ja està a punt
get-dicts-empty-search = Cap diccionari coincideix amb la cerca
get-dicts-empty = No hi ha cap diccionari per mostrar
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, { $unpacked } al { $device }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = { $unpacked } al { $device }.
pack-panel-first = És el primer de la llista de diccionaris.
pack-panel-last = És l’últim de la llista de diccionaris.
pack-panel-place = És el número { $place } de { $count } de la llista de diccionaris.
pack-panel-off = Està desactivat a la llista de diccionaris.
pack-panel-charge = És una baixada gran. Connecta primer el carregador.
# A button: downloads the dictionary. One short word.
pack-panel-get = Baixa
pack-sheet-needs-newer-verso = Requereix una versió més recent de l’aplicació.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Actualitza
get-dicts-action-stop = Atura

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = dl.
weekday-short-2 = dt.
weekday-short-3 = dc.
weekday-short-4 = dj.
weekday-short-5 = dv.
weekday-short-6 = ds.
weekday-short-7 = dg.
weekday-long-1 = dilluns
weekday-long-2 = dimarts
weekday-long-3 = dimecres
weekday-long-4 = dijous
weekday-long-5 = divendres
weekday-long-6 = dissabte
weekday-long-7 = diumenge
stats-books-count =
    { $count ->
        [one] { $count } llibre
       *[other] { $count } llibres
    }
stats-books-empty-finished = Encara no hi ha cap llibre acabat.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes } min
stats-compact-pages = { $pages } p
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Objectiu diari
stats-days =
    { $count ->
        [one] { $count } dia
       *[other] { $count } dies
    }
stats-empty-note = Obre un llibre i llegeix unes quantes pàgines. Aquí apareixeran el temps de lectura, les ratxes i l’historial.
stats-empty-title = Encara no hi ha estadístiques de lectura
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = Tots
# A choice: only finished books are listed.
stats-filter-finished = Acabats
# The title of the page that lists only finished books.
stats-books-finished-title = Acabats
stats-finished-on = Acabat: { $date }
# What the goal counts: pages, or time.
stats-goal-kind-pages = Pàgines
stats-goal-kind-time = Temps
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Objectiu assolit
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } pàgina
       *[other] { $formatted } pàgines
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = Menys
stats-legend-more = Més
stats-no-time-logged = Cap temps registrat
stats-pages =
    { $count ->
        [one] { $formatted } pàgina
       *[other] { $formatted } pàgines
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } de { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Tret
# A button: deletes the statistics.
stats-reset = Restableix
stats-reset-book-title = Vols restablir les estadístiques de lectura?
stats-reset-book-message = Se suprimiran el temps de lectura, les pàgines i les sessions de { $title }. Les dates en què el vas acabar es conserven. No es pot desfer.
stats-reset-done = S’han restablert les estadístiques de lectura
stats-reset-error = No s’han pogut restablir les estadístiques de lectura
stats-save-goal-error = No s’ha pogut desar l’objectiu
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours } h
stats-short-hours-min = { $hours } h { $minutes }
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = Tot el període
stats-span-month = Mes
stats-span-week = Setmana
stats-span-year = Any
stats-status-finished = Acabat
# A tab: the list of books.
stats-tab-books = Llibres
# Between the thousands of a large number: 1,204.
stats-thousands-sep = .
stats-title = Estadístiques de lectura
# Less than a minute, in the shortest form.
stats-under-min-short = < 1 min
# In place of a book’s title.
stats-untitled = Sense títol
# Nothing was read.
stats-zero-mins = 0 min
# The titles of a week and a year; a month’s is its name.
stats-week-this = Aquesta setmana
stats-week-last = Setmana passada
stats-weeks-ago =
    { $count ->
        [one] Fa { $count } setmana
       *[other] Fa { $count } setmanes
    }
stats-year-this = Aquest any
stats-year-last = Any passat
stats-years-ago =
    { $count ->
        [one] Fa { $count } any
       *[other] Fa { $count } anys
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 } – { $d2 } { $month }
stats-week-dates-months = { $d1 } { $m1 } – { $d2 } { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = { $time } aquesta setmana.
stats-week-now-part =
    { $time } aquesta setmana, sobretot { $part ->
        [morning] al matí
        [afternoon] a la tarda
        [evening] al vespre
       *[night] a la nit
    }.
stats-week-now-book = { $time } aquesta setmana, sobretot amb { $book }.
stats-week-now-part-book =
    { $time } aquesta setmana, sobretot { $part ->
        [morning] al matí
        [afternoon] a la tarda
        [evening] al vespre
       *[night] a la nit
    } amb { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, sobretot { $part ->
        [morning] al matí
        [afternoon] a la tarda
        [evening] al vespre
       *[night] a la nit
    }.
stats-week-past-book = { $time }, sobretot amb { $book }.
stats-week-past-part-book =
    { $time }, sobretot { $part ->
        [morning] al matí
        [afternoon] a la tarda
        [evening] al vespre
       *[night] a la nit
    } amb { $book }.
stats-week-nothing = Cap lectura aquesta setmana.
stats-week-nothing-past = Cap lectura aquella setmana.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } dia seguit
       *[other] { $count } dies seguits
    }
# Under a day’s bar.
stats-today = Avui
# Over a month: "22 days, 8 in a row". $days is stats-days.
stats-month-line =
    { $days }, { $streak ->
        [one] { $streak } seguit
       *[other] { $streak } seguits
    }
# After a large number.
stats-total-hours =
    { $count ->
        [one] hora
       *[other] hores
    }
stats-total-minutes =
    { $count ->
        [one] minut
       *[other] minuts
    }
stats-year-finished =
    { $count ->
        [one] { $count } llibre acabat
       *[other] { $count } llibres acabats
    }
# When the statistics begin. $month is "March 2025".
stats-since = Des de: { $month }
# The years before the ones listed.
stats-before-year = Abans del { $year }
# Read while the clock was ahead, in more than one later year.
stats-after-year = Després del { $year }
stats-when-title = Quan llegeixes
# Parts of the day, under a chart.
stats-part-morning = Matí
stats-part-afternoon = Tarda
stats-part-evening = Vespre
stats-part-night = Nit
# $weekday is the full name of a day of the week.
stats-habit-morning = Sobretot: { $weekday }, al matí
stats-habit-afternoon = Sobretot: { $weekday }, a la tarda
stats-habit-evening = Sobretot: { $weekday }, al vespre
stats-habit-night = Sobretot: { $weekday }, a la nit
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = al dia
stats-longest-day = dia més llarg
stats-most-in-a-row =
    { $count ->
        [one] dia seguit
       *[other] dies seguits
    }
stats-books-finished =
    { $count ->
        [one] acabat
       *[other] acabats
    }
# "3 h 12", among large numbers. $minutes has two digits.
stats-hours-and = { $hours } h { $minutes }
# A day’s panel: "Wednesday 23", "1 h 10 min, 45 pages", and for each book
# "52 min, 21:18 – 22:10".
stats-day-heading = Dia { $day }, { $weekday }
stats-time-pages = { $time }, { $pages }
stats-time-range = { $time }, { $from } – { $to }
# A book’s panel: "Arthur Conan Doyle, 64%", what its numbers are, and when a
# session started: "23 Dec, 12:36".
stats-author-status = { $author }, { $status }
# Under a length of time in large letters: “3 h 12” read.
stats-book-read = de lectura
stats-book-days =
    { $count ->
        [one] dia
       *[other] dies
    }
stats-book-pages =
    { $count ->
        [one] pàgina
       *[other] pàgines
    }
# Under a number: words read in a minute.
stats-book-pace = paraules/min
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Objectiu diari
# Little room: not longer than the English.
stats-goal-note = Què compta i quant
# In place of the daily goal: there is none.
stats-goal-off = Desactivat

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = S’ha afegit «{ $title }».
web-book-added-as = S’ha afegit «{ $title }» (desat com a { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = acabat
web-book-done-rereading = acabat · relectura al { $percent } %
web-book-download-title = Baixa { $name }
web-book-finished-title = Acabat: { $date }
web-book-gave-up = abandonat
web-book-gave-up-progress = abandonat · { $percent } %
web-book-invalid-header = { $name }: no és un fitxer { $format } vàlid. Fes servir la pestanya «Fitxers» per a altres fitxers.
web-book-new = sense començar
web-book-not-supported = { $name }: aquí només es poden afegir llibres EPUB, PDF, FB2, MOBI, KFX, còmics (CBZ, CBT), Markdown i text (TXT). Fes servir la pestanya «Fitxers» per a altres fitxers.
# In place of a file’s name in web-book-download-title.
web-book-word = llibre
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Deixa anar els llibres aquí o
web-books-empty = Encara no hi ha llibres a la biblioteca.
web-books-formats = Admet els formats .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown i .txt.
# A heading over books that aren’t in any folder.
web-books-group-loose = Llibres fora de les carpetes
web-books-group-root-loose = { $root } (fora de carpetes)
web-books-group-store-books = Llibres de la botiga
web-books-readonly-back = Els llibres són només de lectura fins que es reiniciï l’aplicació, perquè se n’han modificat les dades a «Fitxers». Toca «Enrere» al { $device } i després «Reinicia».
web-books-search-empty = Cap llibre coincideix amb «{ $query }».
web-cancel = Cancel·la
web-catalog-add = Afegeix un catàleg
web-catalog-address = Adreça
web-catalog-confirm-delete = Es traurà el catàleg de { -app-name }. Els llibres baixats es queden a la biblioteca.
web-catalog-delete-failed = No s’ha pogut treure el catàleg.
web-catalog-edit = Edita { $name }
web-catalog-empty = Encara no hi ha catàlegs. Afegeix-ne un per baixar-ne llibres en aquest { $device } per Wi-Fi.
web-catalog-http-hint = Aquest catàleg no està xifrat: altres persones de la xarxa podrien llegir les credencials.
web-catalog-name = Nom
web-catalog-password = Contrasenya
web-catalog-password-hint = La contrasenya no es torna a mostrar. Deixa el camp buit per conservar la desada. Aquesta pàgina no està xifrada i altres persones de la xarxa en podrien llegir les credencials. Introdueix-les només en una xarxa de confiança.
web-catalog-password-placeholder = Desada (deixa-ho buit per conservar-la)
# A field: what kind of catalog it is.
web-catalog-preset = Perfil
web-catalog-readonly-back = Els catàlegs són només de lectura fins que es reiniciï l’aplicació, perquè se n’han modificat les dades a «Fitxers». Toca «Enrere» al { $device } i després «Reinicia».
web-catalog-remove = Treu
web-catalog-save = Afegeix el catàleg
web-catalog-save-edited = S’ha desat el catàleg.
web-catalog-save-failed = No s’ha pogut desar el catàleg.
web-catalog-saved = S’ha afegit «{ $name }».
web-catalog-username = Nom d’usuari
web-choose-dest-first = Tria primer una carpeta de destinació.
web-choose-files = Tria fitxers
web-close = Tanca
web-confirm-delete-all-title = Vols suprimir tot el contingut de «{ $name }»?
web-confirm-delete-book = Se suprimiran el fitxer del llibre i el seu progrés de lectura del { $device }.
web-confirm-delete-dict = Se suprimiran el diccionari i la memòria cau del seu índex de la carpeta de { -app-name }.
web-confirm-delete-file = Se suprimirà el fitxer del { $device }.
web-confirm-delete-folder-fallback = Se suprimiran la carpeta i tot el seu contingut.
web-confirm-delete-koreader = Se suprimiran KOReader i tota la seva configuració, el progrés de lectura i els ressaltats. No es pot desfer.
web-confirm-delete-library = És una carpeta de la biblioteca o en conté una. Se’n suprimiran tots els llibres i el progrés de lectura. No es pot desfer.
web-confirm-delete-link = Se suprimirà l’enllaç del { $device }, però no la destinació.
web-confirm-delete-shot = Se suprimirà la captura del { $device }.
web-confirm-delete-title = Vols suprimir «{ $name }»?
web-create = Crea
web-deepl-key-hint = Les claus gratuïtes (fins a 500.000 caràcters al mes a deepl.com) acaben en :fx. Les claus Pro es detecten automàticament. Per a les llengües que DeepL no admet, es fa servir el Traductor de Google. La clau només es desa en aquest { $device } i no s’inclou als informes de problemes. Aquesta pàgina no està xifrada i altres persones de la xarxa podrien llegir la clau. Enganxa-la només en una xarxa de confiança.
web-deepl-key-label = Clau de l’API de DeepL
web-deepl-key-placeholder = Enganxa la clau de l’API de DeepL (les gratuïtes acaben en :fx)
web-deepl-key-removed = S’ha suprimit la clau de l’API de DeepL.
web-deepl-key-saved = S’ha desat la clau de l’API de DeepL i s’ha activat DeepL.
web-deepl-paste-first = Enganxa primer una clau de l’API de DeepL.
web-deepl-remove = Suprimeix la clau
web-deepl-save = Desa la clau
web-deepl-saved-badge = ✓ Desat
web-delete = Suprimeix
web-delete-book-failed = No s’ha pogut suprimir el llibre.
web-delete-dict-failed = No s’ha pogut suprimir el diccionari.
web-delete-everything = Suprimeix-ho tot
web-delete-failed = No s’ha pogut suprimir.
web-delete-label = Suprimeix { $name }
web-delete-shot-failed = No s’ha pogut suprimir la captura.
web-deleted-item = S’ha suprimit «{ $name }».
web-dict-fallback-name = diccionari
web-dict-incomplete = Els fitxers del diccionari no estan complets.
web-dict-installed = S’ha instal·lat { $name }.
web-dict-start-failed = No s’ha pogut començar a pujar el diccionari.
web-dict-unpacking = s’està descomprimint…
web-dict-unsupported-archive = { $name }: format de fitxer comprimit no compatible. Descomprimeix-lo abans o torna’l a comprimir en .zip, .tar.gz o .tar.bz2.
web-dict-unsupported-file = { $name }: envia un fitxer .zip, .tar.gz o .tar.bz2, o els fitxers StarDict per separat. Fes servir la pestanya «Fitxers» per a altres fitxers.
web-dict-upload-cancelled = S’ha cancel·lat la pujada del diccionari.
web-dict-upload-incomplete = No s’ha acabat de pujar el diccionari. Torna-ho a provar.
web-dict-words =
    { $count ->
        [one] { $formatted } paraula
       *[other] { $formatted } paraules
    }
# Before the button web-choose-files.
web-dicts-drop = Deixa anar aquí un arxiu StarDict o els fitxers per separat, o bé
web-dicts-empty = Encara no hi ha diccionaris instal·lats.
web-dicts-formats = Admet fitxers .zip, .tar.gz i .tar.bz2, i fitxers .ifo, .idx, .dict i .syn per separat.
web-dicts-installed =
    { $count ->
        [one] { $count } diccionari instal·lat
       *[other] { $count } diccionaris instal·lats
    }
web-dismiss = Tanca
web-download = Baixa
web-download-all-zip = Baixa-ho tot (.zip)
web-download-label = Baixa { $name }
web-enter-name = Introdueix un nom.
# Before the button web-choose-files.
web-files-drop = Deixa anar els fitxers aquí o
web-files-files-count =
    { $count ->
        [one] { $count } fitxer
       *[other] { $count } fitxers
    }
web-files-folders-count =
    { $count ->
        [one] { $count } carpeta
       *[other] { $count } carpetes
    }
web-files-locked-place = Només de lectura: l’aplicació o el jailbreak necessiten que es mantingui tal com està. Per canviar-ho, activa el mode de desenvolupament: al { $device }, toca cinc vegades la línia de la versió a Configuració → General → Actualitzacions.
web-files-locked-system = Només de lectura, fins i tot en mode de desenvolupador: el sistema del { $device } necessita que es mantingui tal com està.
web-files-live-note-back = Els canvis fets aquí s’apliquen quan es reinicia l’aplicació: toca «Enrere» al { $device } i després «Reinicia». Fins aleshores, la pestanya «Llibres» és només de lectura.
web-restart-first-back = Primer reinicia l’aplicació per aplicar els canvis: toca «Enrere» al { $device }.
web-files-protected = Pots obrir aquesta carpeta i afegir-hi fitxers, però no pots canviar-li el nom, moure-la ni suprimir-la. { -app-name } o el { $device } necessiten que es mantingui on és.
web-files-show-hidden = Mostra els fitxers ocults
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Llibres
web-files-shortcut-fonts = Tipus de lletra
web-files-shortcut-dictionaries = Diccionaris
web-files-shortcut-exports = Exportacions
web-files-shortcut-screenshots = Captures de pantalla
web-files-shortcut-sleep = Imatges de repòs
web-files-shortcut-reports = Informes
web-files-shortcut-everything = Tot
web-folder-create-failed = No s’ha pogut crear la carpeta.
web-folder-created = S’ha creat la carpeta «{ $name }».
web-folder-empty = Aquesta carpeta és buida.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Aquesta carpeta conté { $files } i { $folders } ({ $size }). Se’n suprimirà tot el contingut.
web-folder-holds-more = Aquesta carpeta conté més de { $files } i { $folders } ({ $size }). Se’n suprimirà tot el contingut.
web-folder-name-placeholder = Nom de la carpeta
web-folder-open-failed = No s’ha pogut obrir aquesta carpeta.
web-folder-readonly = Aquesta carpeta és de només lectura.
web-footer-fork = Una bifurcació de { -original-name }
web-footer-source = Codi font (AGPLv3)
web-gone-body = Torna a obrir «Transferència per Wi-Fi» al { $device } i recarrega aquesta pàgina.
web-gone-title = S’ha aturat la transferència per Wi-Fi
web-hl-all = Tots els ressaltats
web-hl-all-error = No s’han pogut carregar els ressaltats.
web-hl-all-filter-empty = Cap ressaltat no coincideix amb aquests filtres.
web-hl-all-results =
    { $count ->
        [one] { $count } resultat
       *[other] { $count } resultats
    }
web-hl-all-search-label = Cerca a tots els ressaltats
web-hl-all-search-placeholder = Cerca a tots els ressaltats…
web-hl-books-count =
    { $count ->
        [one] { $count } llibre amb ressaltats
       *[other] { $count } llibres amb ressaltats
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } punt de llibre
       *[other] { $count } punts de llibre
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = Per llibre
# Filters over the list: only these show.
web-hl-chip-bookmarks = Punts de llibre
web-hl-chip-notes = Notes
web-hl-color-blue = Blau
web-hl-color-green = Verd
web-hl-color-orange = Taronja
web-hl-color-pink = Rosa
web-hl-color-yellow = Groc
web-hl-count =
    { $count ->
        [one] { $count } ressaltat
       *[other] { $count } ressaltats
    }
# A button: copies the text.
web-hl-copy = Copia
# On the same button, for a moment.
web-hl-copied = Copiat
web-hl-download-label = Baixa els ressaltats de { $name }
web-hl-download-title = Baixa els ressaltats en Markdown
web-hl-empty = Encara no hi ha ressaltats.
web-hl-filter-label = Filtra els ressaltats
web-hl-notes-count =
    { $count ->
        [one] { $count } nota
       *[other] { $count } notes
    }
web-hl-preview-bookmark = Punt de llibre
web-hl-preview-error = No s’han pogut carregar els ressaltats d’aquest llibre.
web-hl-preview-label = Previsualitza els ressaltats de { $name }
web-hl-preview-loading = S’estan carregant els ressaltats…
web-hl-preview-note = Nota
web-hl-preview-search-empty = Cap ressaltat no coincideix amb «{ $query }».
web-hl-preview-search-label = Cerca als ressaltats d’aquest llibre
web-hl-preview-search-placeholder = Cerca als ressaltats…
web-hl-preview-title = Previsualitza els ressaltats
web-hl-preview-untitled = Sense títol
web-hl-preview-untitled-chapter = Capítol sense títol
web-hl-search-empty = Cap llibre amb ressaltats coincideix amb «{ $query }».
web-hl-show-more =
    { $count ->
        [one] Mostra’n més (en queda { $count })
       *[other] Mostra’n més (en queden { $count })
    }
web-hl-style-highlight = Ressaltat
web-hl-style-strikethrough = Ratllat
web-hl-style-underline = Subratllat
web-hl-view-label = Vista dels ressaltats
web-kept-existing = S’ha conservat el fitxer que ja hi havia: { $name }.
web-loading = S’està carregant…
web-login-busy = Espera un moment i torna-ho a provar.
web-login-locked-back = Massa codis incorrectes. L’accés està blocat: al { $device }, toca «Enrere» i torna a obrir la transferència per Wi-Fi per obtenir un codi nou.
web-login-new-code = Massa intents. Ara el { $device } mostra un codi nou.
web-login-wrong = El codi no és correcte. Comprova el codi que mostra el { $device }.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
       *[other] { $count } més a la cua
    }
web-move = Mou
web-move-confirm-title = Vols moure «{ $name }»?
web-move-dialog-title = Mou «{ $name }»
web-move-failed = No s’ha pogut moure.
web-move-here = Mou aquí
web-move-label = Mou { $name }
web-needs-documents-move = El { $device } desa els llibres a «documents». Si mous la carpeta, la pantalla d’inici del { $device } deixarà de trobar-los.
web-needs-documents-rename = El { $device } desa els llibres a «documents». Si canvies el nom de la carpeta, la pantalla d’inici del { $device } deixarà de trobar-los.
web-needs-koreader-move = KOReader necessita aquesta carpeta. Si la mous, KOReader no s’iniciarà.
web-needs-koreader-rename = KOReader necessita aquesta carpeta. Si li canvies el nom, KOReader no s’iniciarà.
web-needs-library-move-place = És una carpeta de la biblioteca o en conté una. Si es mou, els seus llibres no es mostraran fins que s’afegeixi la ubicació nova a Configuració → Biblioteca → Carpetes.
web-needs-library-rename-place = És una carpeta de la biblioteca o en conté una. Si se’n canvia el nom, els seus llibres no es mostraran fins que s’afegeixi la ubicació nova a Configuració → Biblioteca → Carpetes.
# A button.
web-new-folder-btn = + Carpeta nova
web-new-folder-label = Nom de la carpeta nova
web-new-name-label = Nom nou
web-no-folders-here = No hi ha carpetes aquí.
web-ok = D’acord
web-provider-google = Traductor de Google
web-rename = Canvia el nom
web-rename-confirm-title = Vols canviar el nom de «{ $name }»?
web-rename-dialog-title = Canvia el nom de «{ $name }»
web-rename-failed = No s’ha pogut canviar el nom.
web-rename-label = Canvia el nom de { $name }
web-replace = Substitueix
web-replace-body = Ja hi ha un fitxer amb aquest nom en aquesta carpeta.
web-replace-title = Vols substituir «{ $name }»?
web-save = Desa
# Before the choice of a folder.
web-save-to = Desa a:
web-search-books-label = Cerca llibres
web-search-books-placeholder = Cerca llibres…
web-search-highlighted-label = Cerca llibres amb ressaltats
web-settings-catalogs = Catàlegs
web-settings-sync = Sincronització
web-settings-translation = Traducció
web-shot-close = Tanca la previsualització
web-shot-next = Captura següent
web-shot-prev = Captura anterior
web-shot-view = Mostra { $name }
web-shot-viewer-label = Previsualització de la captura: fes servir les fletxes esquerra i dreta per navegar i la tecla Esc per tancar
web-shots-count =
    { $count ->
        [one] { $count } captura
       *[other] { $count } captures
    }
web-shots-none = Encara no hi ha captures de pantalla. Al { $device }, toca el botó «Captura» de la configuració ràpida. La captura es fa al cap de 5 segons.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Més recents
web-shots-oldest = Més antigues
web-shots-sort-label = Ordena les captures de pantalla
# A field for the number the device shows.
web-signin-code-label = Codi
web-signin-connect = Connecta
web-signin-prompt = Introdueix el codi que mostra el { $device }.
web-signin-warning = Aquesta pàgina no està xifrada. Fes servir la transferència per Wi-Fi només en una xarxa de confiança.
web-size-b = { $value } B
web-size-gb = { $value } GB
web-size-kb = { $value } KB
web-size-mb = { $value } MB
web-status-battery = Bateria: { $percent } %
web-status-battery-charging = Bateria: { $percent } %, en càrrega
# At the top of the page: how much storage is free.
web-status-free = { $size } lliures
web-sync-address = Adreça del servidor
web-sync-address-needs-password = Torna a introduir la contrasenya per al servidor nou.
web-sync-enter-password = Introdueix primer la contrasenya.
web-sync-http-hint = Aquest servidor no fa servir xifratge: algú podria llegir les teves credencials i posicions de lectura a la xarxa.
web-sync-koreader-hint = Al { $device } hi ha seleccionat el servidor públic de KOReader. Aquesta adreça no es fa servir.
web-sync-crosspoint-hint = Al { $device } hi ha seleccionat el servidor allotjat de CrossPoint Sync. Aquesta adreça no es fa servir.
web-sync-readest-hint-place = La sessió de Readest s’inicia al { $device }: Configuració → Sincronitza → Mòbil i altres lectors.
web-sync-readest-signed-in-hint-place = Sessió iniciada a Readest. La sessió s’inicia al { $device }: Configuració → Sincronitza → Mòbil i altres lectors. També s’hi tanca.
web-sync-login = Credencials de sincronització del progrés
web-sync-mode-off-place = La sincronització del progrés està desactivada. Activa-la i tria el servidor al { $device }: Configuració → Sincronitza → Mòbil i altres lectors.
web-sync-mode-on-place = Activa o desactiva la sincronització i tria el servidor al { $device }: Configuració → Sincronitza → Mòbil i altres lectors.
web-sync-password = Contrasenya
web-sync-password-hint = En aquest { $device } només es desa un resum criptogràfic de la contrasenya, que no es torna a mostrar. Deixa el camp buit per conservar la contrasenya desada. Aquesta pàgina no està xifrada i altres persones de la xarxa en podrien llegir les credencials. Introdueix-les només en una xarxa de confiança.
web-sync-password-placeholder = Desada (deixa el camp buit per conservar-la)
web-sync-readonly-back = La configuració de sincronització és només de lectura fins que es reiniciï l’aplicació, perquè se n’han modificat les dades a «Fitxers». Toca «Enrere» al { $device } i després «Reinicia».
web-sync-save-failed = No s’ha pogut desar la configuració de sincronització.
sync-web-address-too-long = L’adreça és massa llarga.
sync-web-address-spaces = L’adreça no pot contenir espais.
sync-web-address-scheme = Comença l’adreça amb https:// o http://.
sync-web-address-needs-password = Torna a introduir la contrasenya per al servidor nou.
sync-web-invalid-username = El nom d’usuari no és vàlid.
sync-web-password-empty = Introdueix una contrasenya.
sync-web-password-too-long = La contrasenya és massa llarga.
web-sync-saved = S’han desat les credencials de sincronització. Toca «Prova la connexió» al { $device } per comprovar-les.
web-sync-username = Nom d’usuari
# Tabs of the page.
web-tab-books = Llibres
web-tab-dictionaries = Diccionaris
web-tab-files = Fitxers
web-tab-highlights = Ressaltats
web-tab-screenshots = Captures de pantalla
web-tab-settings = Configuració
web-translate-hint-deepl = DeepL ({ $tier }) està actiu per a les llengües compatibles. Per a la resta es fa servir el Traductor de Google.
web-translate-hint-deepl-no-key = Has seleccionat DeepL, però encara no hi ha cap clau de l’API desada. Es farà servir el Traductor de Google fins que n’enganxis una a sota.
web-translate-hint-google = El Traductor de Google està actiu. Funciona sense clau de l’API ni configuració prèvia.
web-translate-readonly-back = La configuració de traducció és només de lectura fins que es reiniciï l’aplicació, perquè se n’han modificat les dades a «Fitxers». Toca «Enrere» al { $device } i després «Reinicia».
web-translate-save-failed = No s’ha pogut desar la configuració de traducció.
web-translate-switched-deepl = S’ha activat DeepL.
web-translate-switched-google = S’ha activat el Traductor de Google.
web-translation-provider = Proveïdor de traducció
web-upload-cancelled = S’ha cancel·lat { $name }.
web-upload-failed-status = No s’ha pogut pujar el fitxer ({ $status }).
web-upload-incomplete = { $name }: no s’ha acabat de pujar el fitxer. Torna-ho a provar.
web-uploaded-file = S’ha pujat { $name }.
# The name of the file follows it.
web-uploading = S’està pujant

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Text
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Tipus de lletra
text-sheet-word-spacing = Espai entre paraules
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Del llibre
text-sheet-align-left = A l’esquerra
text-sheet-align-justify = Justificat
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Del llibre
text-sheet-para-indent = Amb sagnat
text-sheet-para-spaced = Amb separació
text-sheet-para-both = Tots dos
# A size of letters, in points.
text-sheet-pt = { $value } pt
# The font that is in the book.
font-publisher = Lletra de l’editorial
# In place of the list of fonts.
font-loading = S’estan carregant els tipus de lletra…
font-more = Més tipus de lletra…
# Shows the next fonts in the same panel.
font-more-shown = Més tipus de lletra
font-get-more = Baixa tipus de lletra
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] Falta { $count } pàg. del capítol
       *[other] Falten { $count } pàg. del capítol
    }
reading-bar-chapter-last-page = Última pàgina del capítol
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } de { $total }, { $left }
reading-bar-chapter-count = { $number } de { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Pàgina { $page }
reading-bar-of-pages = de { $total }
# The time left in the book.
reading-bar-time-left = { $time } restants
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Índex
reader-menu-notes = Notes
reader-menu-view = Vista
reader-menu-layout = Pàgina
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Gruix
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Mida
# Line spacing.
text-panel-line-spacing = Interlineat
text-panel-paragraphs = Paràgrafs
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Separació
text-panel-lines = Línies
text-panel-hyphens = Guionets
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Conserva del llibre
text-panel-keep-margins = Marges
# Line spacing.
text-panel-keep-spacing = Interlineat
text-panel-keep-styles = Estils
layout-panel-one-more-line = Encabeix una línia més
layout-panel-progress-line = Línia de progrés
layout-panel-margins = Marges, mm
layout-panel-reset-margins = Restableix marges
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Capítol
layout-part-book = Llibre
layout-part-kindle = Kindle
layout-part-title = Títol
layout-part-title-pages-left = Títol i pàg. restants
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] en queda { $count }
       *[other] en queden { $count }
    }
layout-part-pages-left = Pàgines restants
layout-part-page = Pàgina
layout-part-time-left = Temps restant
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 h
layout-part-12-hours = 12 h
# The value under "Nothing".
layout-part-empty = buit
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Barra superior
layout-bar-bottom = Barra inferior
# The free space beside, over and under the text. One word.
layout-margin-side = Lateral
layout-margin-top = Superior
layout-margin-bottom = Inferior
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = Desactivada
layout-progress-top = A dalt
layout-progress-bottom = A baix
# A tile: this part of the bar stays empty.
layout-picker-nothing = Res
# A switch: small marks on the progress line.
layout-chapter-marks = Marques de capítol
layout-chapter-marks-note = On comencen els capítols.
layout-two-pages = 2 pàgines en horitzontal
# While it works, here and in reader-laying-out.
reader-opening-book = S’està obrint el llibre
reader-laying-out = S’està component…
# In place of the title of a book that has none.
reader-book-fallback = Llibre
reader-save-place-error = No s’ha pogut desar la posició de lectura
reader-save-text-error = No s’ha pogut desar la configuració del text
reader-open-picture-error = No s’ha pogut obrir aquesta imatge
reader-no-panels-found = No s’ha trobat cap vinyeta en aquesta pàgina
reader-select-text-error = No s’ha pogut seleccionar el text
reader-highlight-style-error = No s’ha pogut desar l’estil del ressaltat
reader-save-dict-set-error = No s’ha pogut desar el conjunt de diccionaris per a aquest llibre
reader-save-wiki-lang-error = No s’ha pogut desar la llengua de la Viquipèdia per a aquest llibre
reader-save-translate-lang-error = No s’ha pogut desar la llengua de traducció
reader-save-translate-service-error = No s’ha pogut desar el servei de traducció
reader-save-card-size-error = No s’ha pogut desar la mida de la targeta
# A tile that goes back to the place left before.
reader-way-back = Enrere
# On a tile that goes back there, beside an arrow.
reader-way-page = Pàgina { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Pàgina sencera
# A place another device sent. $device is its name.
reader-way-device = { $device }: pàgina { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $time }, en { $days } { $days ->
        [one] dia
       *[other] dies
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Inici
end-next-in-folder = Següent de la carpeta
end-finished = Acabat
offer-lost = No s’ha trobat la teva posició de KOReader. S’ha obert el llibre pel començament.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Un altre dispositiu
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } va més endavant
offer-is-behind = { $device } va més enrere
offer-amazon-ahead = El lector d’Amazon va més endavant
offer-amazon-behind = El lector d’Amazon va més enrere
# A device whose name isn’t known, here and below.
offer-other-ahead = Un altre dispositiu va més endavant
offer-other-behind = Un altre dispositiu va més enrere
# The place on the other device.
offer-page = Pàgina { $page }, { $percent } %
# The two answers: open that page, or not.
offer-go-there = Ves-hi
offer-stay-here = Queda’t aquí
# The buttons under a picture shown full screen.
image-smaller = Més petita
# The whole picture shows. The button is white then.
image-fit = Ajusta
# Under "2×": back to the whole picture.
image-fit-again = Ajusta-la
image-bigger = Més gran
# A quarter turn.
image-turn = Gira
# Cuts the empty edges off.
image-trim = Retalla
bookmark-remove-question = Vols treure el punt de llibre?
# $note is the first words of it.
bookmark-remove-note = També se’n traurà la nota: «{ $note }»
bookmark-remove-several = Vols treure els punts de llibre d’aquesta pàgina?
bookmark-remove-several-note = També se’n traurà el que has anotat: «{ $note }»
bookmark-remove-action = Treu
highlight-remove-question = Vols treure el ressaltat?
# $note is the first words of it.
highlight-remove-note = També se’n traurà la nota: «{ $note }»
# The title of the page that searches in a book.
search-page-title = Cerca
search-placeholder = Paraula o expressió
# A button: back to the list of what was found.
search-results = Llista
# A button on the bar over the page: end the search and keep reading here.
search-stay = Queda’t aquí
search-counter = { $current } de { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = No s’ha pogut cercar en aquest llibre
search-nothing-line = Prova una altra paraula o menys lletres.
search-searching = S’està cercant… { $percent } %
search-found-so-far =
    { $count ->
        [one] { $count } coincidència, { $percent } %
       *[other] { $count } coincidències, { $percent } %
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] { $count } coincidència
       *[other] { $count } coincidències
    }
search-first-matches =
    { $count ->
        [one] Primera coincidència ({ $count })
       *[other] Primeres { $count } coincidències
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Notes
# The title of the page to write a note on.
notes-note-title = Nota
notes-bookmark-label = Punt de llibre
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Ressaltat
bookmark-not-ready = Els punts de llibre encara no estan a punt. Torna-ho a provar d’aquí a un moment.
notes-not-ready = Els ressaltats encara no estan a punt per desar-los. Torna-ho a provar d’aquí a un moment.
notes-highlight-missing = Aquest ressaltat ja no hi és.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Tot
notes-filter-highlights = Ressaltats
notes-filter-bookmarks = Punts de llibre
# Buttons, here and in notes-export.
notes-import = Importa
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Mostra
notes-export = Exporta
notes-exporting = S’està exportant…
notes-exported-to = S’ha exportat a { $path }
notes-export-error = No s’ha pogut exportar: { $error }
notes-open-page = Obre la pàgina { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Treu
notes-add-note = Afegeix una nota
notes-edit-note = Edita la nota
notes-delete-note = Suprimeix la nota
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Vols conservar el que has escrit?
notes-leave-it = Descarta
# A button: changes where the highlight starts and ends.
notes-adjust = Ajusta
notes-retry-saving = Torna a provar de desar
notes-koreader-path-placeholder = Camí de les metadades de KOReader
notes-write-placeholder = Escriu una nota
# In place of a page’s number, while it is looked for.
notes-locating = S’està localitzant…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Sense localitzar
notes-unresolved-count =
    { $count ->
        [one] { $count } nota no s’ha trobat al llibre
       *[other] { $count } notes no s’han trobat al llibre
    }
notes-blank-page = Pàgina sense text
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (llibre { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Ratllat
notes-no-highlights-in-color = No hi ha ressaltats d’aquest color
notes-empty-highlights = Encara no hi ha ressaltats
notes-empty-bookmarks = Encara no hi ha punts de llibre
notes-empty-title = Encara no hi ha notes
notes-empty-hint = Mantén premuda una paraula i arrossega per ressaltar. Toca el racó superior dret d’una pàgina per afegir-hi un punt de llibre.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Mantén premuda una paraula i arrossega per ressaltar. Tria «Punt de llibre» al menú per afegir-ne un a la pàgina.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Toca el racó superior dret d’una pàgina per afegir-hi un punt de llibre.
notes-empty-bookmark-hint-menu = Tria «Punt de llibre» al menú per afegir-ne un a la pàgina.
notes-loading = S’estan carregant les notes…
notes-load-error = No s’han pogut carregar els ressaltats: { $error }
# Short messages, here and in notes-removed.
notes-saved = Desat
notes-removed = S’ha tret
notes-saved-after-retry = Desat després de tornar-ho a provar
notes-save-error = No s’han pogut desar els ressaltats i les notes: { $error }
notes-bookmark-error = No s’ha pogut afegir el punt de llibre: { $error }
notes-limit-note =
    { $limit ->
        [one] Una nota pot contenir fins a { $limit } caràcter.
       *[other] Una nota pot contenir fins a { $limit } caràcters.
    }
notes-import-validating = S’està llegint i validant…
notes-import-error =
    No s’ha pogut previsualitzar la importació: { $error }

    Torna a previsualitzar la importació per continuar.
notes-import-nothing = No s’han trobat notes de KOReader per a aquest llibre.
notes-import-path-changed = El camí ha canviat. Previsualitza el fitxer nou per veure’n el contingut.
notes-import-choose-file = Tria un fitxer metadata.epub.lua i previsualitza la importació.
notes-import-confirm = Confirma la importació
notes-import-preview = Previsualitza la importació
notes-import-text-changed = La disposició del text ha canviat. Torna a previsualitzar la importació.
notes-import-highlights-changed = Els ressaltats han canviat. Torna a previsualitzar la importació.
notes-import-summary =
    Nous: { $highlights ->
        [one] { $highlights } ressaltat
       *[other] { $highlights } ressaltats
    }, { $bookmarks ->
        [one] { $bookmarks } punt de llibre
       *[other] { $bookmarks } punts de llibre
    } · { $duplicates } ja importats · { $unresolved } sense localitzar · { $unsupported } no compatibles
notes-import-unresolved-highlights = Els ressaltats que no s’han pogut localitzar s’importen sense pàgina.
notes-import-unresolved-bookmarks = Els punts de llibre que no s’han pogut localitzar no s’importen.
notes-import-one-way = La importació és unidireccional: no es modifiquen els fitxers de KOReader.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Pàgina enrere
extend-page-on = Passa pàgina
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Arrossega un extrem o passa pàgina
# Buttons that end the selection, here and to extend-cancel.
extend-done = Fet
extend-save = Desa
extend-cancel = Cancel·la

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Suprimeix
# In place of an author’s name.
book-author-unknown = Autor desconegut
book-details-amazon = S’obre al lector d’Amazon.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Autor
book-fact-days-read = Dies de lectura
book-fact-file = Fitxer
book-fact-first-read = Primera lectura
book-fact-format = Format
book-fact-language = Llengua
book-fact-metadata-error = Error de metadades
# How fast the book is read.
book-fact-pace = Ritme de lectura
book-fact-pace-value = { $pace } paraules/min
book-fact-pages-read = Pàgines llegides
book-fact-series = Sèrie
# Reading, finished and so on.
book-fact-status = Estat
book-fact-status-pinned = { $status } (fixat a Inici)
book-fact-status-removed = { $status } (tret d’Inici)
book-fact-time-read = Temps de lectura
book-fact-title = Títol
book-stats-heading = Estadístiques de lectura
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Acabat
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = relectura al { $percent } %
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Afegit: { $when }
# A button at the bottom of Home.
home-card-library = Biblioteca
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Estadístiques
home-catalogs-line = Baixa llibres dels teus catàlegs
home-choose-folders = Tria les carpetes
home-choose-folders-line = Si els llibres ja són en aquest { $device }
home-empty-formats = Es poden llegir EPUB, PDF, FB2, MOBI, AZW3, KFX, còmics, Markdown i fitxers de text.
home-empty-line = Els teus llibres seran aquí
home-empty-title = Encara no hi ha llibres
home-folder-missing = { -app-name } no troba la carpeta de la biblioteca. Pot ser que s’hagi mogut, suprimit o que se n’hagi canviat el nom.
home-looking-line = Apareixeran aquí
home-looking-note = Si hi ha molts llibres, pot trigar uns quants minuts.
home-looking-title = S’estan cercant llibres
home-open-library-prompt = Obre un llibre des de la biblioteca per començar a llegir
home-page-of = Pàgina { $page } de { $pages }
home-send-books = Envia llibres per Wi-Fi
home-send-books-line = Des d’un mòbil o un ordinador
# Beside the cover of a book that isn’t started.
home-start-reading = Comença a llegir
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = { $time } restants
# The name of the page Home, on the bar at the bottom.
home-title = Inici
# A book of a series, on Home.
home-volume = Volum { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Acabat
nav-goal-min = { $done } de { $goal } min
nav-goal-pages =
    { $count ->
        [one] { $done } de { $goal } pàgina
       *[other] { $done } de { $goal } pàgines
    }
# A button while selecting books and folders: selects all of them.
library-action-all = Tot
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Esborra
library-action-details = Detalls
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Acabat
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Abandonat
library-action-move = Mou
library-action-open = Obre
library-action-select = Selecciona
library-action-synopsis = Sinopsi
# A button: to the page before.
library-back = Enrere
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Explora per
library-browse-files = Carpetes i fitxers
library-browse-show = Mostra
library-browse-sort = Ordena
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Conserva tots dos
library-count-finished =
    { $count ->
        [one] { $count } acabat
       *[other] { $count } acabats
    }
library-count-items =
    { $count ->
        [one] 1 element
       *[other] { $count } elements
    }
library-count-other-files =
    { $count ->
        [one] 1 altre fitxer
       *[other] { $count } fitxers més
    }
# While the contents of a folder are counted.
library-counting = S’està comptant…
library-delete-book-error = No s’ha pogut suprimir el llibre: { $error }
library-delete-book-text = El llibre se suprimirà d’aquest { $device }, juntament amb la posició de lectura.
library-delete-folder-books =
    { $count ->
        [one] La carpeta i el llibre que conté se suprimiran d’aquest { $device }, juntament amb la posició de lectura.
       *[other] La carpeta i els { $count } llibres que conté se suprimiran d’aquest { $device }, juntament amb les posicions de lectura.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = La carpeta i tot el que conté se suprimiran d’aquest { $device }: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] La carpeta és buida. Se suprimirà d’aquest { $device }.
        [one] La carpeta i la carpeta buida que conté se suprimiran d’aquest { $device }.
       *[other] La carpeta i les { $count } carpetes buides que conté se suprimiran d’aquest { $device }.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Abans d’aturar-se s’ha suprimit: { $books }.
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = També conté: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] Se suprimirà d’aquest { $device }: { $items }.
        [one] Se suprimirà d’aquest { $device }, juntament amb la posició de lectura: { $items }.
       *[other] Se suprimirà d’aquest { $device }, juntament amb les posicions de lectura: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] Vols suprimir { $count } element?
       *[other] Vols suprimir { $count } elements?
    }
library-delete-title = Vols suprimir «{ $name }»?
library-deleted-book-keep-sidecar = S’ha suprimit «{ $name }», però no se n’han pogut suprimir les dades de KOReader
# $items is library-count-items: “3 items”.
library-deleted-items = S’ha suprimit: { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = S’ha suprimit: { $items } (s’han conservat les dades de KOReader de { $books })
library-deleted-name = S’ha suprimit «{ $name }»
# While it works, here and in the other short texts with “…”.
library-deleting = S’està suprimint…
library-empty-folder = Aquesta carpeta és buida
library-empty-folder-line = Per moure un llibre aquí, mantén-lo premut a la biblioteca i tria «Mou».
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = No hi ha gèneres. Es prenen de les etiquetes dels llibres: temes d’EPUB i etiquetes de calibre i Markdown.
library-empty-group = Aquest grup és buit
library-empty-series = No hi ha sèries. Es prenen de les metadades d’EPUB, FB2 i calibre.
library-finding-books = S’estan cercant llibres
library-finish-body =
    { $count ->
        [one] El llibre que encara no està acabat es marcarà com a acabat. Se’n conservarà la posició.
       *[other] Els { $count } llibres que encara no estan acabats es marcaran com a acabats. Se’n conservaran les posicions.
    }
library-finish-body-uncounted = Els llibres que encara no estan acabats es marcaran com a acabats. Se’n conservaran les posicions.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] Vols marcar { $count } com a acabat?
       *[other] Vols marcar { $count } com a acabats?
    }
library-finish-title = Vols marcar «{ $name }» com a acabat?
# The answer that does it, under library-finish-title.
library-finish-answer = Acabat
library-finished-of = Acabats: { $finished } de { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = S’ha creat la carpeta
library-folder-renamed = S’ha canviat el nom de la carpeta
# What became of a book: stopped reading without finishing it.
library-gave-up = Abandonat
library-go-to-a-letter = Ves a una lletra
library-go-to-a-page = Ves a una pàgina
# Under the name of a held book: where it is.
library-held-in = A { $place }
# Under Delete: changes nothing.
library-keep = Conserva
library-leave-as-is = Deixa-ho així
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } i { $last }
library-loading-states = S’estan carregant els estats de lectura…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Marcat com a abandonat
library-marked-finished = Marcat com a acabat
library-marked-books-finished =
    { $count ->
        [one] S’ha marcat { $count } llibre com a acabat
       *[other] S’han marcat { $count } llibres com a acabats
    }
library-marked-books-unfinished =
    { $count ->
        [one] S’ha marcat { $count } llibre com a no acabat
       *[other] S’han marcat { $count } llibres com a no acabats
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] S’ha marcat { $count } llibre de «{ $name }» com a acabat
       *[other] S’han marcat { $count } llibres de «{ $name }» com a acabats
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] S’ha marcat { $count } llibre de «{ $name }» com a no acabat
       *[other] S’han marcat { $count } llibres de «{ $name }» com a no acabats
    }
library-marked-unfinished = Marcat com a no acabat
library-marking-progress = S’està marcant «{ $name }»…
library-marking-several = S’està marcant…
library-missing-folders-hint =
    { $count ->
        [one] Torna a triar les carpetes o torna a escanejar si ja hi és.
       *[other] Torna a triar les carpetes o torna a escanejar si ja hi són.
    }
library-missing-folders-line1 =
    { $count ->
        [one] { -app-name } no troba la carpeta de la biblioteca { $paths }. Pot ser que s’hagi mogut, suprimit o que se n’hagi canviat el nom.
       *[other] { -app-name } no troba les carpetes de la biblioteca { $paths }. Pot ser que s’hagin mogut, suprimit o que se n’hagi canviat el nom.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = S’està movent
library-move-cancelled =
    { $skipped ->
        [0] S’han mogut { $moved } de { $total } · la resta s’ha deixat on era
       *[other] S’han mogut { $moved } de { $total } · se n’han omès { $skipped } · la resta s’ha deixat on era
    }
# What is asked, on the bar at the bottom.
library-move-choose = Tria una carpeta
# A button.
library-move-here = Mou aquí
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = Ja és aquí
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = Carpeta nova a { $folder }
library-move-one = Mou { $name }
library-move-one-to = Mou { $name } a { $folder }
library-move-several-to =
    { $count ->
        [one] Mou { $count } element a { $folder }
       *[other] Mou { $count } elements a { $folder }
    }
library-move-they-are-here = Ja són aquí
# The page to choose a folder on.
library-move-to = Mou a
library-moved-items =
    { $skipped ->
        [0] S’ha mogut: { $items }
       *[other] S’ha mogut: { $items } · se n’han omès { $skipped }
    }
# A button and a title.
library-new-folder-title = Carpeta nova
# In place of a number of books.
library-no-books-short = No hi ha llibres
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = No acabat
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Treu d’Inici
# A short message: the open book’s file is gone.
library-open-book-removed = S’ha tret el llibre
library-open-state-unreadable = No s’ha pogut llegir la posició desada d’aquest llibre. Torna-ho a provar d’aquí a un moment.
# Why is on the line under it.
library-cannot-open = No es pot obrir «{ $name }»
library-looking = S’estan cercant llibres…
# A group of the books that fit in no other.
library-other-books = Altres llibres
# A button on a held book: keep it on Home.
library-pin = Fixa
library-pin-limit =
    { $max ->
        [one] Es pot fixar fins a { $max } llibre. Desfixa’n un abans de continuar.
       *[other] Es poden fixar fins a { $max } llibres. Desfixa’n un abans de continuar.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Fixat a Inici
library-removed-from-home = Tret d’Inici
# A button on a held folder: one short word.
library-rename = Reanomena
# A button: looks for books once more.
library-rescan = Torna a escanejar
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Només les seves dades de KOReader
library-same-name-file = Un fitxer amb aquest nom
library-same-name-folder = Una carpeta amb aquest nom
# A switch: the next answer counts for the rest too.
library-same-name-others = El mateix per a la resta
library-same-name-progress = Moguts: { $moved } de { $total }
library-same-name-skip = Omet-lo
library-same-name-stop = Atura-ho aquí
library-same-name-title = { $name } ja hi és
library-save-choices-error = No s’han pogut desar l’ordre i la vista: { $error }
library-save-nav-error = No s’ha pogut desar la navegació de la biblioteca: { $error }
library-save-status-error = No s’ha pogut desar l’estat del llibre: { $error }
# A heading over earlier searches.
library-search-before = Cerques anteriors
# A heading over the parts of the library to search.
library-search-in = Cerca a
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Afegits fa poc
library-search-nothing = No s’ha trobat res
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = No s’ha trobat res a { $place }
# A button under library-search-nothing-in.
library-search-everywhere = Cerca a tots els llibres
library-search-nothing-line = Prova menys lletres o un altre títol o autor.
library-search-placeholder = Títol, autor, sèrie o gènere
# A button: takes an earlier search off the list.
library-search-remove = Treu
library-search-remove-all = Treu-les totes
# A title and a button.
library-search-title = Cerca
library-selection-changed = La selecció ha canviat. Torna a triar.
library-selection-count =
    { $count ->
        [0] Cap seleccionat
        [one] 1 seleccionat
       *[other] { $count } seleccionats
    }
library-selection-hint = Toca llibres o carpetes per afegir-los
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Acabat
library-synopsis-empty = Aquest llibre no té sinopsi
library-synopsis-empty-sheet = Aquest llibre no té sinopsi.
library-synopsis-error = No s’ha pogut llegir la sinopsi: { $error }
# The name of the page Library.
library-title = Biblioteca
library-unfinish-body =
    { $count ->
        [one] El llibre es marcarà com a no acabat. S’obrirà on es va deixar la lectura.
       *[other] Els { $count } llibres es marcaran com a no acabats. Cadascun s’obrirà on es va deixar la lectura.
    }
library-unfinish-body-uncounted = Els llibres es marcaran com a no acabats. Cadascun s’obrirà on es va deixar la lectura.
library-unfinish-title = Vols marcar-ho com a no acabat?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = No acabat
library-unpinned = Desfixat d’Inici
# A short message after Rescan.
library-updated = Biblioteca actualitzada
# How the library looks: as covers, or as a list.
library-view-covers = Cobertes
library-view-list = Llista
