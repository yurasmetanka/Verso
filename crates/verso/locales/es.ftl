### Verso UI Localization (English)
### To add a new language, copy this file to `crates/verso/locales/<code>.ftl`,
### set `locale-name` to its autonym, and translate the messages.
### TRANSLATING.md at the top of the repository explains the details.

## Locale Metadata

locale-name = Español
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Cancelar
# On the keyboard: closes it.
action-done = Hecho
action-ok = Aceptar
action-save = Guardar
common-cancel = Cancelar
common-close = Cerrar
# A button that shows more about it.
common-details = Detalles
common-ok = Aceptar
common-try-again = Reintentar
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Apagado
# The same for one that is on.
switch-on = Encendido

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = ene
month-short-2 = feb
month-short-3 = mar
month-short-4 = abr
month-short-5 = may
month-short-6 = jun
month-short-7 = jul
month-short-8 = ago
month-short-9 = sept
month-short-10 = oct
month-short-11 = nov
month-short-12 = dic
# The name of a month alone or before the year: “January 2026”.
month-long-1 = Enero
month-long-2 = Febrero
month-long-3 = Marzo
month-long-4 = Abril
month-long-5 = Mayo
month-long-6 = Junio
month-long-7 = Julio
month-long-8 = Agosto
month-long-9 = Septiembre
month-long-10 = Octubre
month-long-11 = Noviembre
month-long-12 = Diciembre
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = enero
month-genitive-2 = febrero
month-genitive-3 = marzo
month-genitive-4 = abril
month-genitive-5 = mayo
month-genitive-6 = junio
month-genitive-7 = julio
month-genitive-8 = agosto
month-genitive-9 = septiembre
month-genitive-10 = octubre
month-genitive-11 = noviembre
month-genitive-12 = diciembre
date-release = { $day } de { $month } de { $year }
clock-date = { $day } de { $month } de { $year }
clock-date-short = { $day } de { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } AM
clock-pm = { $time } PM
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = hoy a las { $time }
clock-since-yesterday = ayer a las { $time }
clock-since-month-day = { $day } de { $month }
clock-since-date = { $day } de { $month } de { $year }
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = hoy
clock-ago-yesterday = ayer
clock-ago-days =
    { $count ->
        [one] hace { $count } día
       *[other] hace { $count } días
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
book-series-number = { $series } · Libro { $number }
# How the library is grouped: names of lists, here and to browse-status.
browse-folders = Carpetas
browse-all-books = Todos los libros
browse-authors = Autores
browse-series = Series
browse-genres = Géneros
browse-status = Estado
browse-count-folders =
    { $count ->
        [one] { $count } carpeta
       *[other] { $count } carpetas
    }
browse-count-books =
    { $count ->
        [one] { $count } libro
       *[other] { $count } libros
    }
browse-count-authors =
    { $count ->
        [one] { $count } autor
       *[other] { $count } autores
    }
browse-count-series =
    { $count ->
        [one] { $count } serie
       *[other] { $count } series
    }
browse-count-genres =
    { $count ->
        [one] { $count } género
       *[other] { $count } géneros
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Leyendo
status-not-started = Sin empezar
status-finished = Terminado
status-gave-up = Abandonado
library-unknown-author = Autor desconocido
# A group of the books that have no series.
library-not-in-a-series = Sin serie
# In place of a book’s language.
library-language-unknown = Desconocido
library-language-detected = { $language } (detectado)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (detectado; etiquetado { $tagged })
language-name-af = Afrikáans
language-name-ak = Akano
language-name-sq = Albanés
language-name-am = Amhárico
language-name-ar = Árabe
language-name-hy = Armenio
language-name-az = Azerí
language-name-eu = Euskera
language-name-be = Bielorruso
language-name-bn = Bengalí
language-name-bs = Bosnio
language-name-br = Bretón
language-name-bg = Búlgaro
language-name-my = Birmano
language-name-ca = Catalán
language-name-zh = Chino
language-name-hr = Croata
language-name-cs = Checo
language-name-da = Danés
language-name-nl = Neerlandés
language-name-en = Inglés
language-name-eo = Esperanto
language-name-et = Estonio
language-name-fo = Feroés
language-name-fi = Finés
language-name-fr = Francés
language-name-fy = Frisón
language-name-gl = Gallego
language-name-ka = Georgiano
language-name-de = Alemán
language-name-el = Griego
language-name-gu = Guyaratí
language-name-he = Hebreo
language-name-hi = Hindi
language-name-hu = Húngaro
language-name-is = Islandés
language-name-id = Indonesio
language-name-ga = Irlandés
language-name-it = Italiano
language-name-ja = Japonés
language-name-jv = Javanés
language-name-kn = Canarés
language-name-kk = Kazajo
language-name-km = Jemer
language-name-ko = Coreano
language-name-ky = Kirguís
language-name-lo = Laosiano
language-name-la = Latín
language-name-lv = Letón
language-name-lt = Lituano
language-name-lb = Luxemburgués
language-name-mk = Macedonio
language-name-ms = Malayo
language-name-ml = Malabar
language-name-mt = Maltés
language-name-mr = Maratí
language-name-mn = Mongol
language-name-ne = Nepalí
language-name-no = Noruego
language-name-nb = Noruego bokmål
language-name-nn = Noruego nynorsk
language-name-oc = Occitano
language-name-or = Odia
language-name-fa = Persa
language-name-pl = Polaco
language-name-pt = Portugués
language-name-pa = Punyabí
language-name-ro = Rumano
language-name-ru = Ruso
language-name-gd = Gaélico escocés
language-name-sr = Serbio
language-name-sn = Shona
language-name-si = Cingalés
language-name-sk = Eslovaco
language-name-sl = Esloveno
language-name-es = Español
language-name-sw = Suajili
language-name-sv = Sueco
language-name-tl = Tagalo
language-name-tg = Tayiko
language-name-ta = Tamil
language-name-tt = Tártaro
language-name-te = Telugu
language-name-th = Tailandés
language-name-tr = Turco
language-name-tk = Turcomano
language-name-uk = Ucraniano
language-name-ur = Urdu
language-name-uz = Uzbeko
language-name-vi = Vietnamita
language-name-cy = Galés
language-name-yi = Yidis
language-name-zu = Zulú
# What books are sorted by, here and to sort-recently-added.
sort-title = Título
sort-author = Autor
sort-series = Serie
sort-recently-read = Leídos hace poco
sort-recently-added = Añadidos recientemente
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Autor
bar-item-percent = Porcentaje
bar-item-book-page = Página del libro
bar-item-battery = Batería
reader-bar-pages-left =
    { $count ->
        [one] queda { $count } pág.
       *[other] quedan { $count } pág.
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] queda { $count } pág.
       *[other] quedan { $count } pág.
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, viñeta { $number } de { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, parte { $number } de { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = quedan { $time } en el cap.
reader-bar-time-left-book = quedan { $time } en el libro
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Resaltar
annotation-style-underline = Subrayar
annotation-style-strikethrough = Tachar
color-yellow = Amarillo
color-orange = Naranja
color-blue = Azul
color-pink = Rosa
color-green = Verde
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = No
auto-rotate-portrait = Vertical
auto-rotate-landscape = Horizontal
auto-rotate-all = Todo

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = El Wi-Fi está apagado. Enciéndelo para comprobar.
update-err-not-connected = El Wi-Fi aún no se ha conectado a una red.
update-err-no-connection = Sin conexión Wi-Fi. Comprueba que haya una red guardada al alcance.
update-err-timeout = El servidor de actualizaciones tardó demasiado en responder.
update-err-unreachable = Sin acceso al servidor. ¿Hay conexión a internet?
update-err-tls = Error de conexión segura. Revisa la fecha y hora del { $device }.
update-err-not-found = No se encontró ninguna versión en el servidor.
update-err-http-status = Error en el servidor de actualizaciones (error { $code }).
update-err-too-large = El servidor envió un archivo demasiado grande.
update-err-insecure = La dirección de actualización no es segura (HTTPS).
update-err-fetch-other = No se pudo descargar la información de la versión.
update-err-no-keys = Esta compilación no tiene claves para buscar versiones.
update-err-needs-newer = Esta versión requiere un { -app-name } más reciente. Instálala a mano.
update-err-manifest = La información de la versión está dañada.
update-err-unsigned = La versión no está firmada por { -app-name } y se ha ignorado.
update-err-stale = El servidor ofreció una versión antigua y se ha ignorado.
update-err-unread = No se pudieron leer los registros de actualización. Reintenta luego.
# What went wrong with the last check, a sentence.
update-err-unknown = Falló la última comprobación.
update-status-checking = Comprobando…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Último intento: { $tried }. { $error }
update-status-error-checked = { $error } Comprobado: { $checked }.
update-status-error-tried-checked = Último intento: { $tried }. { $error } Comprobado: { $checked }.
update-status-available = { -app-name } { $version } disponible ({ $size } de descarga).
update-status-available-checked = { -app-name } { $version } disponible ({ $size }). Comprobado: { $checked }.
update-status-available-skipped = { -app-name } { $version } disponible ({ $size }). La omitiste.
update-status-available-skipped-checked = { -app-name } { $version } disponible ({ $size }). Omitida. Comprobado: { $checked }.
update-status-from-file = { -app-name } { $version } listo para instalar desde tu { $device }.
update-status-from-file-blocked = { -app-name } { $version } está en tu { $device }, pero faltan archivos para instalar.
update-status-up-to-date = Actualizado. Comprobado: { $checked }.
update-status-never-checked = Aún sin comprobar.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = Wi-Fi apagado
update-dl-title-not-connected = Wi-Fi sin conectar
update-dl-title-no-connection = Sin conexión Wi-Fi
update-dl-title-tls = Error de conexión segura
update-dl-title-server = Servidor inaccesible
update-dl-title-verification = Falló la verificación
update-dl-title-refused = No se puede instalar
update-dl-title-unread = Error al leer registros
update-dl-title-low-battery = Batería baja
update-dl-title-no-space = Espacio insuficiente
update-dl-title-up-to-date = Ya está actualizado
update-dl-title-newer = Hay una versión nueva
update-dl-title-update-first = Actualiza { -app-name } primero
update-dl-title-already-installed = Ya instalado
update-dl-title-unavailable = No disponible
update-dl-title-already-removed = Ya eliminado
update-dl-title-stopped = Descarga detenida
update-dl-title-save = Error al guardar
update-dl-title-cancelled = Actualización cancelada
update-dl-err-wifi-off-place = Enciende el Wi-Fi en Ajustes → General → Wi-Fi y reintenta.
update-dl-err-not-connected = El Wi-Fi está activo pero sin red. Reintenta en un momento.
update-dl-err-manifest = Información dañada; no se descargó nada. Reintenta más tarde.
update-dl-err-unsigned = La versión no está firmada por { -app-name }; no se descargó nada.
update-dl-err-low-battery = Batería al { $percent }%. Cárgala al { $min }% o enchufa el cargador.
update-dl-err-no-space = Se necesitan { $size } más en el { $device }. Borra algún libro y reintenta.
update-dl-err-disk-full = Se llenó el almacenamiento del { $device }. Borra libros y reintenta.
update-dl-err-up-to-date = { -app-name } ya está en la última versión.
update-dl-err-release-changed = Ha salido { -app-name } { $version }. Actualiza de nuevo para obtenerla.
update-dl-err-module-update-first = Esta descarga requiere el último { -app-name }. Actualízalo y reintenta.
update-dl-err-module-installed = Esta descarga ya está instalada.
update-dl-err-module-unknown = Esta descarga ya no se ofrece.
update-dl-err-not-installed = Esta descarga no está instalada.
update-dl-err-network = Descarga interrumpida. Reintenta para continuar.
update-dl-err-damaged = La actualización descargada está dañada. Reintenta más tarde.
update-dl-err-storage = No se pudo guardar la actualización en el { $device }.
update-dl-err-cancelled = Actualización cancelada.
update-dl-title-part-damaged = Archivo copiado dañado
update-dl-title-files-changed = Un archivo ha cambiado
update-dl-title-blocked = Faltan archivos
update-dl-err-part-damaged = { $file } está dañado; no se cambió nada. Cópialo de nuevo.
update-dl-err-files-changed = El archivo cambió o se borró. Cópialo de nuevo al { $device }.
# $files is a list of file names.
update-dl-err-blocked = Copia primero { $files } junto a la actualización.
dict-dl-err-not-found = No se encontró la lista de diccionarios en el servidor.
dict-dl-err-http-status = Problema en el servidor de diccionarios (error { $code }).
dict-dl-err-unreachable = Sin acceso al servidor de diccionarios. ¿Hay internet?
dict-dl-err-catalog-newer = La lista de diccionarios requiere un { -app-name } más reciente.
dict-dl-err-catalog-damaged = La lista de diccionarios está dañada.
dict-dl-err-catalog-unsigned = La lista de diccionarios no está firmada y se ha ignorado.
dict-dl-err-stale = El servidor envió una lista antigua y se ha ignorado.
dict-dl-err-not-offered = Este diccionario ya no está disponible.
dict-dl-err-update-verso = Este diccionario requiere { -app-name } { $version } o superior.
dict-dl-err-low-battery = Batería al { $percent }%. Cárgala al { $min }% o conecta el cargador.
dict-dl-err-no-space = Se necesitan { $needed } libres y hay { $free }. Borra libros o diccionarios.
dict-dl-err-disk-full = Almacenamiento lleno. Libera espacio y reintenta.
dict-dl-err-download = Descarga detenida. Reintenta para seguir donde se quedó.
dict-dl-err-damaged = La descarga estaba dañada; no se instaló nada. Reintenta.
dict-dl-err-storage = No se pudo guardar el diccionario: { $error }
dict-dl-err-not-installed = Este diccionario no está instalado.
dict-dl-err-cancelled = Cancelado.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Usuario o contraseña incorrectos
sync-err-forbidden = El servidor denegó el acceso
sync-err-too-many-requests = El servidor está ocupado
sync-err-status = El servidor respondió { $code }
sync-err-network = Sin acceso al servidor: { $error }
sync-err-unreadable = No se pudo leer la respuesta del servidor
sync-err-not-sync-server = La dirección respondió, pero no como servidor de sincronización. Revisa la dirección
sync-err-conflict = Otro dispositivo tiene una posición más reciente
sync-err-not-kept = El servidor no guardó la posición: revisa dirección y usuario
sync-err-off = Sincronización de progreso desactivada
sync-err-no-login = Inicio de sesión no configurado
sync-err-storage = No se pudo leer el estado de sincronización
sync-addr-spaces = La dirección no puede tener espacios
sync-addr-scheme = Empieza la dirección con https:// o http://
translate-key-too-long = La clave API es demasiado larga.
translate-key-invalid = No parece una clave API de DeepL válida.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = No se pudo apagar el Wi-Fi
net-err-wifi-on = No se pudo encender el Wi-Fi
net-err-bluetooth-switch = No se pudo cambiar el Bluetooth
net-err-bluetooth-on = No se pudo encender el Bluetooth
net-err-bluetooth-off = No se pudo apagar el Bluetooth
net-err-wifi-ssh = No se pudo cambiar Wi-Fi o SSH
net-err-ssh-stop-wifi-on = No se pudo detener SSH. Wi-Fi sigue encendido.
net-err-ssh-start = No se pudo iniciar SSH
net-err-ssh-stop = No se pudo detener SSH
ssh-not-installed = No instalado (falta { $path })
ssh-no-keys = Sin claves SSH: añade una en { $path }

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = ¿Salir de { -app-name }?
# A button: closes the app.
exit-button = Salir
exit-home-opens = Se abrirá el inicio del { $device }.
# A button: doesn’t exit.
exit-stay = Quedarse
exit-ssh-on-title = SSH sigue encendido
exit-ssh-on-message = Sigue activo después de salir, así que otros dispositivos aún podrán conectarse.
exit-ssh-turning-off = Apagando SSH…
exit-ssh-off-and-exit = Apagarlo y salir
exit-ssh-leave-on = Salir sin apagarlo
exit-ssh-off-failed = No se pudo apagar SSH. Reintenta, o sal y déjalo encendido.
exit-dictionary-busy = Guardando ajustes de diccionarios. Reintenta luego.
usb-connected-title = Conectado a un ordenador
usb-connected-message = Para copiar archivos, sal primero. Si el { $device } solo se está cargando, sigue leyendo.
# A button: closes the question.
usb-keep-reading = Seguir leyendo
sleep-refused-downloading = No se puede suspender durante una descarga
sleep-refused-kept-awake = No se puede suspender con «Mantener activo»
sleep-refused-failed = No se pudo suspender el { $device }
# A short message; $name is the file’s.
report-saved = Informe guardado: { $name }
report-failed = No se pudo crear el informe de problemas
report-saved-title = Informe guardado
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = Para enviarlo, escanea esto o abre:
# $path is the report’s file.
report-send-attach = Adjunta allí { $path }. Cópialo con Transferencia Wi-Fi → Archivos → Informes o por USB. Se han quitado los nombres de los libros, pero cualquiera puede leer lo que publiques allí.
screenshot-in =
    { $count ->
        [one] Captura en { $count } segundo
       *[other] Captura en { $count } segundos
    }
screenshot-still-saving = Aún guardando la última captura
screenshot-save-failed = No se pudo guardar la captura
screenshot-saved = Captura guardada: { $name }
screenshot-no-space = Sin espacio para la captura
screenshot-frozen = No se puede guardar mientras { -app-name } se reinicia
toast-save-auto-rotate-failed = Error al guardar rotación automática
toast-save-auto-brightness-failed = Error al guardar brillo automático
toast-auto-brightness-refused = El Kindle no activó el brillo automático
toast-save-dark-mode-failed = Error al guardar modo oscuro
toast-save-page-animation-failed = Error al guardar animación de página
toast-save-page-buttons-failed = Error al guardar botones de página
toast-save-page-taps-failed = Error al guardar los toques
# Taps on the page of a book were turned off.
toast-only-swipes = Ahora solo funciona deslizar. Hacia arriba, el menú.
toast-save-swipe-flashes-failed = Error al guardar «Deslizar en vez de parpadear»
toast-save-deep-blacks-failed = Error al guardar negros más intensos
toast-save-orientation-failed = Error al guardar orientación
toast-creating-report = Creando informe…
toast-sync-setup-first = Configura primero la sincronización en Ajustes
toast-syncing = Sincronizando…
# A short message after sync.
toast-synced = Sincronizado
untested-title = Aún sin probar en este { $device }
untested-message-place = { $model } aún no se ha probado. Si algo se ve mal: Ajustes → General → Ayuda → Informar de un problema.
# A page of Settings for developers.
developer-title = Desarrollador
developer-keep-awake = Mantener activo
developer-keep-awake-note = Sin suspensión automática hasta reiniciar el { $device }. El botón de encendido y la funda magnética no funcionarán mientras tanto.
developer-keep-awake-error = No se pudo cambiar «Mantener activo»

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Refrescar
tile-transfer = Transf. Wi-Fi
# The same where the tile is narrow.
tile-transfer-short = Transferir
tile-calibre = Calibre
tile-settings = Ajustes
# Puts the device to sleep.
tile-sleep = Suspender
# Also a row of Settings, General: closes the app.
tile-exit = Salir
# Saves a problem report.
tile-report = Informe
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Captura
# Opens the page about the device.
tile-about = Acerca de
drawer-checking = Comprobando…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Oscuro
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Girar
# The page slides when it is turned.
drawer-tile-animation = Animación
# The two page buttons change places.
drawer-tile-swap-keys = Invertir
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Toques
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Sin parpadeo
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Negro intenso
# A button: syncs the place with other devices now.
drawer-tile-sync = Sincronizar
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Auto
# The title of the choice that Rotate opens.
drawer-rotation = Rotación
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Vertical
rotation-upside-down = Boca abajo
rotation-left-up = Izquierda arriba
rotation-right-up = Derecha arriba
rotation-left-up-note = Izquierda arriba: ese lado del { $device } queda arriba.
rotation-auto-rotate = Autorrotar
# A key of the keyboard: starts the search. One word.
keyboard-search = Buscar
keyboard-languages-heading = Idiomas en la tecla del globo
# The page of a list: “2 of 5”.
pager-counter = { $current } de { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = No se pudo maquetar el texto: { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Atrás
# The title of a book’s table of contents.
contents-title = Índice
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Notas al pie y notas finales
contents-notes-out = No contar
# In place of the list.
contents-loading = Cargando índice…
contents-empty = Este libro no tiene índice
contents-count-in = Contar en progreso
contents-leave-out = Excluir del progreso
contents-entry-pages =
    { $count ->
        [one] { $count } página
       *[other] { $count } páginas
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Ir a ella
footnote-empty = Esta nota no tiene texto.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Recortar márgenes
page-view-contrast = Contraste
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Mostrar
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Página
page-view-width = Ancho
page-view-columns = Columnas
page-view-grid = Cuadrícula
page-view-panels = Viñetas
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = Derecha a izquierda

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = Almacenamiento ({ $device })
folder-add-action = Añadir esta carpeta
folder-use-instead = Usar esta carpeta en su lugar
folder-overridden = Carpetas definidas por VERSO_BOOKS.
folder-library-add-note = Los libros de esta carpeta y sus subcarpetas saldrán en tu biblioteca.
folder-library-narrow-note = Tu biblioteca mostrará solo esta carpeta en lugar de { $outer }.
folder-library-already = Esta carpeta ya está en tu biblioteca.
# A short message; $name is a folder.
folder-added = Añadida { $name }
folder-library-uses = La biblioteca ahora usa { $name }
folder-save-library-error = Error al guardar carpetas de biblioteca
folder-open-error = No se pudo abrir esta carpeta.
# A button: goes to the folder this one is in.
folder-up-to = Subir a { $folder }
# In place of the list.
folder-no-subfolders = Sin subcarpetas
folder-choice-no-books = Aún no hay libros en este { $device }. Se pueden leer EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, cómics y Markdown, pero no libros con DRM. Envía algunos por Wi-Fi desde un ordenador o un móvil.
folder-choice-loose-cap = Hay más de 1.000 libros sueltos en la raíz del { $device }, fuera de carpetas, donde { -app-name } no busca. Muévelos a una carpeta por USB o con Archivos en Transferencia Wi-Fi.
folder-choice-loose =
    { $count ->
        [one] Hay { $count } libro suelto en la raíz del { $device }, fuera de carpetas, donde { -app-name } no busca. Muévelo a una carpeta por USB o con Archivos en Transferencia Wi-Fi.
       *[other] Hay { $count } libros sueltos en la raíz del { $device }, fuera de carpetas, donde { -app-name } no busca. Muévelos a una carpeta por USB o con Archivos en Transferencia Wi-Fi.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = Sin libros
folder-choice-cap-books = 1.000+ libros
folder-choice-books-count =
    { $count ->
        [one] { $count } libro
       *[other] { $count } libros
    }
folder-choice-looking = Buscando libros en este { $device }…
folder-choice-inside-chosen = Está dentro de { $folder }, ya elegida
folder-choice-keep-one = Mantén al menos una carpeta
dict-folder-verso-always = Es la carpeta de diccionarios de { -app-name } y siempre se incluye.
dict-folder-already = Ya está en tus carpetas como «{ $name }».
dict-folder-max =
    { $max ->
        [one] Se puede buscar en { $max } carpeta como máximo. Quita una antes.
       *[other] Se puede buscar en { $max } carpetas como máximo. Quita una antes.
    }
dict-folder-search-note = { -app-name } buscará diccionarios StarDict aquí y en sus subcarpetas.
dict-folder-already-simple = Ya está en tus carpetas de diccionarios.
dict-folder-save-error = Error al guardar carpetas de diccionarios
# The title of a page: the folders with dictionaries.
dict-folders-title = Carpetas de diccionarios
dict-folders-add-koreader = Añadir carpeta KOReader
# A button: reads the folders once more.
dict-folders-look-again = Buscar de nuevo
dict-folders-add-search = Añadir carpeta de diccionarios
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Descargas
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = Sin diccionarios
dict-folders-count =
    { $count ->
        [one] { $count } diccionario
       *[other] { $count } diccionarios
    }
dict-folders-not-installed = No instalado
dict-folders-not-found = No encontrado
dict-folders-unreadable = No se pudo leer todo · { $count }
dict-folders-limit = Demasiados archivos · { $count }
dict-folders-always-included = Siempre incluida · { $status }
dict-folders-limit-detail = { -app-name } detuvo el análisis aquí; pueden faltar diccionarios.
dict-folders-verso-detail = { -app-name } siempre busca en su carpeta. Copia aquí diccionarios StarDict en cualquier subcarpeta.
dict-folders-config-error = Error al leer ajustes de carpetas; solo se usa la de { -app-name }. Añadir una los reemplazará. { $error }
dict-folders-note = { -app-name } busca en estas carpetas y subcarpetas. Quitar una no borra archivos. Toca una para ver detalles.
# A short message; $name is a folder.
dict-folder-removed = Eliminada { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = No se pudieron leer datos de KOReader.
ko-import-failed = Error al importar desde KOReader.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }, pero falló al guardar: { $error }.

    Vuelve a importar para terminar el resto.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = Nada importado de KOReader
ko-import-done-progress =
    { $count ->
        [one] Progreso de KOReader importado para { $count } libro
       *[other] Progreso de KOReader importado para { $count } libros
    }
ko-import-done-highlights =
    { $count ->
        [one] Resaltados de KOReader importados para { $count } libro
       *[other] Resaltados de KOReader importados para { $count } libros
    }
ko-import-done-both =
    { $progress ->
        [one] Importado progreso de { $progress } libro y resaltados de { $highlights }
       *[other] Importado progreso de { $progress } libros y resaltados de { $highlights }
    }
ko-import-partial-progress =
    { $total ->
        [one] Importado progreso de { $done } de { $total } libro
       *[other] Importado progreso de { $done } de { $total } libros
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] Importados resaltados de { $highlights-done } de { $highlights-total } libro
       *[other] Importados resaltados de { $highlights-done } de { $highlights-total } libros
    }
ko-import-partial-both =
    { $total ->
        [one] Importado progreso de { $done } de { $total } libro
       *[other] Importado progreso de { $done } de { $total } libros
    } y resaltados de { $highlights-total ->
        [one] { $highlights-done } de { $highlights-total } libro
       *[other] { $highlights-done } de { $highlights-total } libros
    }
ko-import-empty = No se encontró progreso ni resaltados de KOReader.
ko-import-empty-copy = KOReader los guarda junto a cada libro. Copia sus carpetas junto con los libros.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } resaltado
       *[other] { $count } resaltados
    }
ko-import-note-count =
    { $count ->
        [one] { $count } nota
       *[other] { $count } notas
    }
ko-import-bm-count =
    { $count ->
        [one] { $count } marcador
       *[other] { $count } marcadores
    }
ko-import-unreadable =
    { $count ->
        [one] No se leyó { $count } libro: { $names }
       *[other] No se leyeron { $count } libros: { $names }
    }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] No se pudo leer { $count } libro. Entre ellos: { $names }
       *[other] No se pudieron leer { $count } libros. Entre ellos: { $names }
    }
ko-import-note-up-to-date = Nada que importar: { -app-name } ya lo tiene todo.
am-import-read-failed = No se pudieron leer los datos del lector de Amazon.
am-import-failed = No se pudo importar nada del lector de Amazon.
am-import-done-none = Nada importado del lector de Amazon
am-import-done-progress =
    { $count ->
        [one] Progreso del lector de Amazon importado para { $count } libro
       *[other] Progreso del lector de Amazon importado para { $count } libros
    }
am-import-empty = No se encontró progreso del lector de Amazon.
am-import-empty-note = El lector de Amazon guarda la posición en cada libro KFX, AZW3 y MOBI que se abre en él. Los libros protegidos muestran su progreso de todos modos.
am-import-note = Solo la posición en cada libro. Los resaltados y las notas se quedan en el lector de Amazon.

## Updates, Rollback & What’s New

update-blocked = Inicia { -app-name } normalmente para instalar actualizaciones.
# A button: installs the update.
update-action = Actualizar
# A button: closes the question.
update-later = Más tarde
# The question before an update, and the line under it for a download.
update-question-title = ¿Actualizar a { -app-name } { $version }?
update-question-size = Se descargarán { $size }.
update-no-notes = Sin notas para esta versión.
update-file-parts = También instala: { $names }
# $files is a list of file names.
update-file-blocked = Copia primero { $files } junto al zip, o borra la descarga en Descargas.
# The title of a page: optional parts of the app.
downloads-title = Descargas
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = Instalando { $name }
update-removing-module = Eliminando { $name }
update-refused-title = No se pudo reiniciar
update-refused-body = { -app-name } no pudo guardar tu lectura y siguió abierto. La actualización está descargada y se instalará al reintentar.
update-preparing = Preparando…
update-restarts-soon = { -app-name } se reiniciará en un momento.
# A title: the app is being updated.
update-to-version = Actualizar a { $version }
update-note-unchanged = Sin cambios: { -app-name } { $version } sigue instalado.
go-back-title = ¿Volver a { -app-name } { $version }?
# A button: goes back to the older version.
go-back-confirm = Volver
go-back-message = { -app-name } se reiniciará con la versión { $previous } y no volverá a ofrecer la { $current }. Tus libros, ajustes y lecturas se mantienen.
go-back-going = Volviendo…
# A button: keeps the newer version.
go-back-stay = Seguir con { $version }
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = Se detuvo con el error { $code } al iniciar.
rollback-reason-abort = Se detuvo por un error interno al iniciar.
rollback-reason-signal = Se cerró de golpe al iniciar (señal { $signal }).
rollback-reason-hang = No se abrió en dos minutos.
rollback-reason-interrupted = Se interrumpió dos veces al iniciar (p. ej., un reinicio).
rollback-reason-install = No se pudieron colocar sus archivos en su sitio.
rollback-reason-other = El lanzador indicó el motivo: «{ $reason }».
rollback-download-undone = Descarga deshecha
rollback-module-asked = El cambio en las descargas se deshizo, como pediste.
rollback-module-undone = La app no arrancó tras el cambio en las descargas, así que se deshizo.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = La versión { $version } sigue instalada.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Vuelta a la versión anterior
rollback-title-version = Vuelta a { -app-name } { $version }
rollback-asked = La app ha vuelto a la versión { $version }, como pediste.
# The same where its number isn’t known.
rollback-asked-previous = La app ha vuelto a la versión anterior, como pediste.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = No volverá a ofrecer { $version }.

## News on Home

# A report of the crash waits to be sent.
news-crash = La app se cerró sola
news-crash-line = Se guardó un informe
# $place is a folder on the device.
news-crash-text = Hay un informe en el { $device }, en { $place }. Para enviarlo, cópialo por Wi-Fi.
# Under “Back to version …” on Home: why.
news-back-asked = Como pediste
news-back-download = La app no arrancó con el cambio
news-back-failed-version = La versión { $version } no arrancó
# The same where its number isn’t known.
news-back-failed-new = La versión nueva no arrancó
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = La versión { $version } no arrancó.
# The same where its number isn’t known.
rollback-failed-new = La versión nueva no arrancó.
news-back-not-again = No se volverá a ofrecer.
news-updated = Actualizado a la versión { $version }
news-updated-line = Ver las novedades
news-untested-line = Qué hacer si algo se ve mal
news-update = La versión { $version } está lista
news-update-line = Las novedades y la actualización
news-update-from-file = Desde un archivo

## Work That Takes a While

# A button: stops the work.
progress-stop = Detener
update-getting = Descargando { -app-name } { $version }
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } de { $total }. Después se reiniciará.
update-waits-for-check = Esperando la comprobación…
update-checking = Comprobando los archivos…
import-looking = Buscando…
import-looked =
    { $total ->
        [one] { $done } de { $total } libro revisado
       *[other] { $done } de { $total } libros revisados
    }
import-books-done =
    { $total ->
        [one] { $done } de { $total } libro
       *[other] { $done } de { $total } libros
    }
import-highlights-done =
    { $total ->
        [one] Resaltados: { $done } de { $total } libro
       *[other] Resaltados: { $done } de { $total } libros
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } libro con una posición más reciente
       *[other] { $count } libros con una posición más reciente
    }
import-finished =
    { $count ->
        [one] { $count } libro terminado
       *[other] { $count } libros terminados
    }
import-given-up =
    { $count ->
        [one] { $count } libro abandonado
       *[other] { $count } libros abandonados
    }
import-open-skipped =
    { $count ->
        [one] { $count } libro está abierto y se omite
       *[other] { $count } libros están abiertos y se omiten
    }
import-one-way = Los archivos de KOReader no cambian.
# A button: copies the places and highlights here.
import-bring-over = Importar
# A button: closes the question.
import-not-now = Ahora no
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Movidos: { $done } de { $total }
stopped-deleted = Eliminados: { $done } de { $total }
stopped-marked-finished = Marcados como terminados: { $done } de { $total }
stopped-marked-unfinished = Marcados como sin terminar: { $done } de { $total }
stopped-move-one = No se pudo mover «{ $name }». Sigue donde estaba.
stopped-move-two = No se pudo mover «{ $name }» y el traslado se detuvo ahí. «{ $other }» también sigue donde estaba.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] No se pudo mover «{ $name }» y el traslado se detuvo ahí. { $count } más también sigue donde estaba.
       *[other] No se pudo mover «{ $name }» y el traslado se detuvo ahí. { $count } más también siguen donde estaban.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = «{ $name }» ya está en «{ $folder }», pero no se pudieron llevar todos sus datos de KOReader y el traslado se detuvo ahí.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] { $count } más sigue donde estaba.
       *[other] { $count } más siguen donde estaban.
    }
stopped-delete-one = No se pudo eliminar «{ $name }». Sigue ahí.
stopped-delete-two = No se pudo eliminar «{ $name }» ni «{ $other }». Siguen ahí.
stopped-delete-more =
    { $count ->
        [one] No se pudo eliminar «{ $name }» ni { $count } más. Siguen ahí.
       *[other] No se pudo eliminar «{ $name }» ni { $count } más. Siguen ahí.
    }
stopped-mark-one = No se pudo marcar «{ $name }». Queda como estaba.
stopped-mark-two = No se pudo marcar «{ $name }» y el proceso se detuvo ahí. «{ $other }» también queda como estaba.
stopped-mark-more =
    { $count ->
        [one] No se pudo marcar «{ $name }» y el proceso se detuvo ahí. { $count } más también queda como estaba.
       *[other] No se pudo marcar «{ $name }» y el proceso se detuvo ahí. { $count } más también quedan como estaban.
    }
stopped-skipped =
    { $count ->
        [one] Se omitió { $count }.
       *[other] Se omitieron { $count }.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] Se eliminó { $count } libro que había dentro.
       *[other] Se eliminaron { $count } libros que había dentro.
    }
stopped-sidecars =
    { $count ->
        [one] Se conservaron los datos de KOReader de { $count } libro eliminado.
       *[other] Se conservaron los datos de KOReader de { $count } libros eliminados.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Buscar ajustes
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Sin ajustes coincidentes
# A short message over any page of Settings.
settings-save-error = No se pudo guardar este ajuste
settings-page-about = Acerca de este { $device }
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Lectura
settings-page-library = Biblioteca
settings-page-help = Ayuda
settings-page-gestures = Gestos
settings-page-advanced = Avanzado
settings-page-dark-mode = Modo oscuro
settings-page-sleep-picture = Imagen de reposo
settings-page-language = Idioma
settings-page-library-folders = Carpetas de libros
# What the page Home of the app shows.
settings-page-home = Inicio
# How the covers of books look.
settings-page-covers = Portadas
settings-page-text = Texto
settings-page-page-layout = Diseño pág.
settings-page-text-files = Archivos TXT
settings-page-interface-font = Fuente de la interfaz
interface-font-note = Para menús y botones, no para libros.
settings-page-sync-server = Servidor
settings-page-catalogs = Catálogos
# A row and a title; its value is the folder.
settings-page-catalog-folder = Guardar libros en
settings-page-calibre = Calibre
settings-page-calibre-folder = Enviar libros a
settings-page-screen = Pantalla
settings-page-sync = Sincronizar
settings-page-general = General
settings-page-highlights-marks = Resaltados y marcas
settings-page-tapping = Toques en la página
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Limpiar la página
# Which hand holds the device.
settings-page-hand = Tu mano
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Idiomas del teclado
settings-page-prepare = Preparar próximos libros
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Ajustes de lectura
settings-head-library = Ajustes de biblioteca
settings-head-screen = Ajustes de pantalla
settings-head-sync = Sincronización
settings-head-general = Ajustes generales
# Rows of Settings.
settings-row-calibre = calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Móvil y otros lectores
settings-row-quick-settings = Ajustes rápidos
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = Desde un navegador
settings-value-calibre = Desde calibre en un ordenador
settings-kw-rotation = orientación, rotar, girar, rotación, horizontal, vertical, apaisado, autorrotar, rotación automática
settings-kw-hand = zurdo, zurda, diestro, diestra, una mano, mano izquierda, mano derecha, lado, panel, zonas táctiles
# A row and a title.
settings-short-updates = Actualizaciones
settings-kw-display = pantalla, visualización, orientación, interfaz
settings-kw-library = libros, ubicación, carpetas, añadir carpeta, carpetas de libros, carpetas de biblioteca
settings-kw-lookup = buscar, definiciones, diccionarios, traducir, traducción, diccionarios y traducción, gestionar diccionarios, stardict, palabras
settings-kw-wifi = inalámbrico, red, transferencia, Wi-Fi y transferencia
settings-kw-updates = versión, mejorar, actualizaciones, actualizaciones y descargas
settings-kw-downloads = descargas, fuentes, tipografías, formas de palabras, instalar, eliminar, desinstalar
settings-kw-help = soporte, fallo, informe
settings-kw-gestures = toques, tocar, deslizar, mantener pulsado, gestos, cómo se usa, menú
settings-kw-dark-mode = noche, invertir, oscuro, ghosting
settings-kw-sleep-picture = salvapantallas, fondo, imagen, foto, elegida, fija, única
settings-kw-language = idioma, español, inglés, ruso, interfaz
settings-kw-translate = deepl, google, traducir, traducción
settings-kw-top-drawer = iconos, ajustes rápidos, panel, panel superior
settings-kw-home = recientes, estadísticas, lectura, empezar a leer
settings-kw-covers = miniaturas, insignias, estirar, proporción, márgenes, lectura, porcentaje, puntos, barras de progreso, vistas previas de carpeta
settings-kw-keyboard-layouts = escribir, idioma, teclado, distribución, escritura, teclados, distribuciones, inglés, alemán, español, danés, noruego, sueco, ruso, ucraniano, árabe, hebreo
settings-kw-text = fuente, tipografía, tamaño, grosor, negrita, interlineado, espaciado, espacio entre palabras, contraste, alineación, justificar, párrafos, sangría, guiones, estilos, css, ignorar los del libro, conservar del libro
settings-kw-page-layout = márgenes, barras, barra superior, barra inferior, encabezado, pie, línea de progreso, marcas de capítulo, barra de estado, dos páginas, horizontal, apaisado, ampliar texto, una línea más
settings-kw-pages = números de página, página del libro, editorial, páginas reales, numeración, notas al pie, notas finales, notas, páginas, caracteres, letras
settings-kw-tap-zones = tocar, pasar páginas, zurdo, mitades, marcador, rtl, árabe, hebreo, derecha a izquierda, zonas táctiles, toques, toques laterales, pasar página con un toque, solo deslizar, sin querer, zonas de toque
settings-kw-highlights = subrayado, tachado, resaltados, color, marca de lectura, marcador
settings-kw-text-files = txt, texto plano, readme, licencia, pequeños
settings-kw-interface-font = tipografía, interfaz, menús, inter, apariencia, idioma
settings-kw-server-settings = sincronizar, ajustes del servidor, bookorbit, koreader, crosspoint, servidor, kosync, posición, sincronización, sincronizar progreso, amazon, móvil, teléfono, celular, lector
settings-kw-sync-server = sincronizar, bookorbit, koreader, crosspoint, kosync, dirección, usuario, contraseña, detalles, título, metadatos
settings-kw-refresh = ghosting, parpadeo, refresco, tinta electrónica, refresco total, refresco completo de páginas, refresco completo de menús y biblioteca
settings-kw-catalogs = opds, calibre, descargar libros
settings-kw-catalog-folder = descargas, carpeta de libros
settings-kw-calibre = calibre, dispositivo inalámbrico, enviar al dispositivo, ordenador
settings-kw-calibre-folder = calibre, destino de los libros
settings-kw-about = dispositivo, sistema, modelo, memoria, ram, almacenamiento, cpu, firmware, actividad, ip, dirección, red, monitor, versión

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Modelo
about-firmware = Firmware
# How long the device has been on.
about-running-for = Tiempo activo
about-running-under-minute = Menos de un minuto
# Two of these stand together: “1 day 17 hours”.
about-running-minutes =
    { $count ->
        [one] { $count } minuto
       *[other] { $count } minutos
    }
about-running-hours =
    { $count ->
        [one] { $count } hora
       *[other] { $count } horas
    }
about-running-days =
    { $count ->
        [one] { $count } día
       *[other] { $count } días
    }
about-ip-address = Dirección IP
about-not-connected = Sin conexión
# A size: “256 MB”.
about-mib = { $value } MB
about-memory-and-storage = Memoria y almacenamiento
about-free-memory = Memoria libre
about-used-by-verso = Usada por esta app
about-free-storage = Espacio libre
# Free memory or storage, of all there is.
about-free-mb = { $free } de { $total } MB
about-free-mb-est = { $free } de { $total } MB (est.)
about-free-gb = { $free } de { $total } GB
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Procesador, total
about-cpu-verso = Procesador, esta app
# A switch: the numbers follow while the page is open.
about-keep-measuring = Seguir midiendo
about-kw-interval = en vivo, intervalo, cada

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Mejor
letters-normal = Normal
# A row and a title: how the letters are drawn.
advanced-letters = Dibujo de letras
advanced-note = Opciones técnicas. Todo funciona bien sin ellas.
letters-fast = Rápido
letters-best-note = Une letras como f e i, igual que en papel. Es lo más lento al abrir libros.
letters-normal-note = Se ve casi igual y abre más rápido. En caso de duda, deja esta.
letters-fast-note = Es lo más rápido al abrir, pero puede dejar huecos irregulares entre letras.
shaping-next-book = Desde el próximo libro que se abra.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Puntuación colgante
advanced-hanging-line = Las comas y los puntos sobresalen un poco para que el borde del texto se vea recto.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Automático
advanced-prelayout-charging = Solo cargando
# Books are never prepared ahead.
advanced-prelayout-off = Apagado
advanced-prepare-note = Los próximos libros se abren más rápido. Gasta un poco de batería.
advanced-kw-prelayout = batería, cargando, preparar libros, caché, rendimiento, premaquetado en segundo plano
general-ask-exit = Preguntar al salir
general-kw-exit = salir, cerrar, abandonar, confirmar
# The hand that holds the device, or the side its panels open on.
hand-left = Izquierda
hand-right = Derecha
hand-note = Los paneles se abren en este lado y las zonas táctiles lo siguen.
hand-note-panels = Los paneles se abren en este lado.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Detener Tienda Kindle
advanced-kindle-store-line = Libera algo de memoria. La Tienda vuelve a funcionar al salir.
# A heading over options for developers.
advanced-developer = Desarrollador
advanced-kw-shaping = ligaduras, escrituras, fuentes, freetype, harfbuzz, composición del texto, letras, letras unidas
advanced-kw-hanging = tipografía, margen
advanced-kw-confirm-exit = salir, cerrar, ssh, confirmar antes de salir
advanced-kw-kindle-store = memoria, ram, amazon, tienda, servicios
advanced-kw-developer = depuración

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Equilibrado
dark-use = Usar modo oscuro
# The value of the row Dark mode.
dark-mode-on = Encendido
dark-mode-off = Apagado
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Limpiar la página cada tantas páginas
# A tile under dark-clear-label.
dark-refresh-as-light = Como en modo claro
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Nunca
dark-chapter-flash-search = Parpadeo al inicio de capítulo en modo oscuro
dark-pictures = Imágenes y portadas
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = Menos
dark-cleaner = Más limpio
dark-flashes = Parpadeos en modo oscuro
dark-flashes-note = «Menos» deja más sombras. «Más limpio» parpadea más a menudo.
dark-kw-flashes = preajuste de modo oscuro
dark-clear-search = Limpiar la página en modo oscuro
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Solo la imagen
dark-chapter-tile = Parpadeo al inicio de capítulo
dark-pictures-no-flash = Sin parpadeo
dark-pictures-screen = Toda la pantalla
dark-pictures-search = Imágenes y portadas en modo oscuro
dark-kw-use = noche
dark-kw-refresh = ghosting, parpadeo, refresco completo en modo oscuro
dark-kw-pictures = parpadeo, imágenes
# A label: how the page is turned.
display-orientation = Orientación
display-auto-rotate-note = Vertical y Horizontal mantienen su forma y solo giran 180°.
display-refresh-every-page = Cada página
refresh-fast-turns = Paso rápido de página
refresh-clear-note = La tinta electrónica puede dejar sombras leves de páginas anteriores. Un breve parpadeo las quita.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = En libros, cada tantas páginas
refresh-books-search = Limpiar la página en libros
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = En listas y menús, cada tantas páginas
refresh-lists-search = Limpiar la página en listas y menús
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Nunca
refresh-swipe-tile = Deslizar en vez de parpadear (experimento)
refresh-swipe-search = Deslizar en vez de parpadear
refresh-every-pages =
    { $count ->
        [one] Cada página
       *[other] Cada { $count } páginas
    }
refresh-kw-swipe-flashes = deslizar en vez de parpadear, animación, parpadeo, ghosting, refresco completo, sin parpadeo
refresh-kw-fast-turns = velocidad, rápido, pasar páginas, hojear, lento, ghosting, parpadeo
display-page-animation = Animación de paso de página
display-page-animation-note = La página nueva se desliza.
advanced-sharper = Letras más nítidas
advanced-sharper-note = Algunas fuentes se ven más nítidas y otras, peor.
display-kw-hinting = nítido, píxeles, cuadrícula, glifos, hinting, hinting de la fuente
display-kw-orientation = rotar, horizontal, vertical
display-kw-auto-rotate = sensor, orientación, vertical, horizontal, bloquear
display-kw-flash = ghosting, parpadeo, refresco completo, páginas del libro, menús
display-kw-animation = animación, deslizar, paso de página
interface-font-not-found = No se encontró { $font }, usando Inter
interface-deep-blacks = Negros más intensos en imágenes
interface-deep-blacks-note = Portadas e imágenes se ven menos grises.
interface-kw-deep-blacks = contraste, oscuro, gris, grises, apagado, descolorido, portadas, cómics, manga, imágenes
keyboard-kw-layout = teclado, distribución, idioma
keyboard-languages-note = Puede haber varios activos. La tecla del globo cambia de uno a otro.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } icono
       *[other] { $count } iconos
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Toca un icono para ver qué hace.
drawer-edit-drag = Arrástralo para moverlo.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = En ajustes rápidos, mantén pulsado un icono para abrir sus ajustes.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Añadir
drawer-edit-take-out = Quitar
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Siempre incluido
drawer-edit-full = El máximo es 12. Quita uno antes.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Fuera del panel
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Enciende y apaga el Wi-Fi.
drawer-about-bluetooth = Lo enciende y lo apaga. Los dispositivos se vinculan en los ajustes del { $device }.
drawer-about-dark = Texto blanco sobre negro. Las portadas y las imágenes no cambian.
drawer-about-rotate = Pone la pantalla de lado o boca abajo.
drawer-about-refresh = La pantalla parpadea una vez para eliminar sombras.
drawer-about-transfer = Envía libros desde un móvil o un ordenador por Wi-Fi.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Apagado: en la página solo funciona deslizar.
drawer-about-exit = Vuelve a las pantallas normales del { $device }.
drawer-about-settings = Abre todos los ajustes.
drawer-about-sleep = Suspende el { $device }, como el botón de encendido.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Envía ahora la página actual a otros dispositivos.
drawer-about-calibre = Conecta con calibre en un ordenador.
# When the page is turned.
drawer-about-animation = La página nueva se desliza.
# When the screen is cleared.
drawer-about-slide-flash = Desliza la página en vez de parpadear. Es un experimento.
drawer-about-deep-blacks = Hace menos grises las portadas y las imágenes.
drawer-about-screenshot = Guarda una imagen de la pantalla a los 5 segundos.
drawer-about-report = Guarda un informe de un problema en el { $device }. No envía nada.
# The model of the device.
drawer-about-about = Muestra el modelo, la memoria y el espacio libre.
drawer-about-ssh = Para expertos: controlar el { $device } desde un ordenador.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = Los dos botones de página se intercambian.
help-report = Informar de un problema
help-report-sends = Guarda un informe y muestra dónde enviarlo
help-creating-report = Creando informe…
# Opens the user guide.
help-open-guide = Guía de usuario
help-guide-unread = No se puede leer la guía de usuario. Al reinstalar la app vuelve a estar disponible.
help-kw-guide = manual, guía, instrucciones
help-run-setup = Ejecutar configuración inicial
help-setup-about = Tu mano, el paso de página y tus libros
help-gestures-line = Qué hacer con el dedo en un libro
help-kw-setup = primera vez, bienvenido
help-kw-report = crear informe de problemas, fallo, error, registro, comentarios, soporte
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Pila
library-preview-icon = Icono
library-folders-about = También se encuentran los libros de las carpetas que hay dentro de estas. Apagar una carpeta oculta sus libros y conserva tu posición en ellos.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books }, sin mostrar
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, en { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = Carpeta de KOReader, { $books }
library-amazon-books = Libros de Amazon
library-amazon-books-line = De la Tienda Kindle. Se abren en el lector de Amazon
library-amazon-opening = Abriendo en el lector de Amazon…
library-amazon-failed = El lector de Amazon no abrió el libro.
library-amazon-restart = Sal y vuelve a iniciar la app para abrir libros de Amazon.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Libros de tienda
library-store-books-folder = Libros de tienda
library-store-books-note =
    { $count ->
        [one] { $count } libro protegido con DRM está oculto.
       *[other] { $count } libros protegidos con DRM están ocultos.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = números de serie
library-covers-formats = formatos
# A row and a title.
library-koreader-import = Importar de KOReader
library-amazon-import = Importar del lector de Amazon
library-kw-amazon-books = tienda kindle, kindle store, comprados, kindle unlimited, prestados, drm, protegidos
library-text-files-line = Muestra libros .txt. Los archivos diminutos y las notas como README siguen ocultos.
library-kw-store-books = kobo, kepub, drm, protegidos, ocultos, tienda
library-kw-koreader = progreso, posiciones, koreader, importar, resaltados, amazon
library-kw-amazon-import = progreso, posiciones, kindle, amazon, importar
library-reset-stats = Restablecer estadísticas
library-reset-stats-title = ¿Restablecer estadísticas?
library-reset-stats-message = Se borrarán el tiempo, páginas y sesiones de cada libro, junto a tus rachas y calendario. Las fechas de fin y la meta diaria se conservan. No se puede deshacer.
library-kw-reset-stats = estadísticas, tiempo de lectura, rachas, limpiar, borrar, empezar de cero, restablecer estadísticas de lectura
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Añadir libros
# The value of the row Catalogs: there are none.
catalog-none = Ninguno
catalog-count =
    { $count ->
        [one] { $count } catálogo
       *[other] { $count } catálogos
    }
# A button and a title.
catalog-add = Añadir catálogo
catalog-none-note = Un catálogo es una biblioteca en internet o en casa. Añade uno para descargar sus libros.
# A row; its value is a folder.
catalog-save-to = Guardar libros en
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Carpeta con más libros
# The same as a value, with less room.
catalog-folder-default-row = Carpeta con más libros
# The value when no folder has books yet.
catalog-folder-auto = Predeterminada
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Tipo
# A catalog of another kind.
catalog-preset-other = Otro
catalog-name = Nombre
catalog-name-and-password = Usuario y contraseña
# The value of Name and password: the catalog needs none.
catalog-login-none = Ninguno
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Aún sin dirección
catalog-address = Dirección
catalog-username = Usuario
catalog-password = Contraseña
# In the empty field, when a password is saved.
catalog-password-keep = Dejar vacía para mantener la guardada
catalog-test-connection = Probar conexión
# The value of "Test the connection".
catalog-test-checking = Comprobando…
# What the test found: the catalog answers.
catalog-test-works = Funciona
catalog-test-wifi-off = El Wi-Fi está apagado. Enciéndelo y reintenta.
catalog-test-login = Usuario o contraseña incorrectos
catalog-test-forbidden = El servidor rechazó este catálogo
catalog-test-not-a-catalog = Esta dirección no es un catálogo OPDS
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = El catálogo no respondió
catalog-no-answer-home = { $host }. Comprueba que el ordenador esté encendido y en la misma red Wi-Fi.
catalog-no-answer-web = { $host }. Esta red puede no tener acceso a internet.
catalog-check-login = { $host }. Revisa el usuario y la contraseña en Ajustes → Biblioteca → Catálogos.
catalog-test-unreachable = No se pudo conectar con el servidor en esta dirección.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Sin definir
# A button: takes the catalog off the list.
catalog-remove = Eliminar
catalog-remove-title = ¿Eliminar catálogo?
catalog-remove-message = ¿Eliminar «{ $name }»? Los libros descargados siguen en la biblioteca. No se puede deshacer.
catalog-save-failed = No se pudo guardar el catálogo
catalog-not-encrypted = Este catálogo no está cifrado: otros en la red pueden leer tu contraseña.
catalog-kw-open = opds, calibre, libros online, descargar libros
catalog-kw-add = nuevo catálogo, opds
catalog-kw-save-to = carpeta descargas, dónde van los libros
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, tipo
catalog-kw-name = nombre del catálogo
catalog-kw-address = url opds, dirección servidor
catalog-kw-login = usuario, contraseña
catalog-kw-test = comprobar conexión
catalog-kw-remove = borrar catálogo
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Añadir catálogo
# In place of the catalog’s list.
catalog-loading = Cargando…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = Buscar en { $name }
# The title of the page with what a search found.
catalog-search-for = «{ $words }»
catalog-truncated =
    { $limit ->
        [one] Mostrando primera { $limit } entrada; la lista sigue en el servidor
       *[other] Mostrando primeras { $limit } entradas; la lista sigue en el servidor
    }
catalog-search-failed = No se pudo buscar en este catálogo
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Descargar
catalog-sample = Muestra
catalog-other-files = Otros archivos
# Stops the download of a book.
catalog-book-stop = Detener
# What a catalog says about a book: each stands before its value.
catalog-about-series = Serie
catalog-about-language = Idioma
catalog-about-subject = Tema
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Archivos
# Under a file’s format, before its size.
catalog-file-best = Ideal para leer
# Little room: not longer than the English.
catalog-file-amazon = Abre también en Amazon
catalog-file-sample = Los primeros capítulos
catalog-file-sample-line = Muestra, { $format }
catalog-not-available = No disponible en { -app-name }
catalog-book-gone = Este libro ya no está en la biblioteca
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = En Biblioteca
catalog-row-downloading = Descargando, { $percent }%
# The download failed.
catalog-row-failed = Error
# The download hasn’t started.
catalog-state-waiting = Esperando
catalog-state-finishing = Finalizando…
catalog-sheet-error = { $error }
catalog-err-login = Usuario o contraseña incorrectos
catalog-err-wifi-off = Enciende el Wi-Fi para descargar este libro
catalog-err-not-connected = Conectando al Wi-Fi…
catalog-err-no-connection = No se pudo conectar al Wi-Fi
catalog-err-unreachable = Sin acceso al catálogo
catalog-err-timeout = El catálogo tardó demasiado en responder
catalog-err-busy = El catálogo está ocupado. Reintenta luego
catalog-err-status = El servidor respondió { $code }
catalog-err-forbidden = El servidor rechazó la descarga
catalog-err-not-found = Este libro ya no está en el catálogo
catalog-err-too-large = Este libro es demasiado grande
catalog-err-space = Espacio insuficiente en el { $device }
catalog-err-live-edited = Cambiaron los datos. Reintenta la descarga
catalog-err-unsupported = { -app-name } no puede leer este formato
catalog-err-unknown-catalog = Este catálogo ya no está guardado
catalog-err-disk = No se pudo guardar el libro
catalog-web-invalid = Revisa nombre, dirección y datos, y reintenta.
catalog-web-not-found = Este catálogo ya no está guardado
catalog-web-save-failed = No se pudo guardar el catálogo.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = libros recientes
# The value when Home shows only the open book.
home-current-only = Solo el libro actual
home-recent-books = Libros recientes
home-kw-recent = empezar a leer, estantería, portadas
home-kw-stats = estadísticas, tiempo, racha, tarjeta, estadísticas de lectura
home-kw-goal = meta, objetivo, minutos, páginas, días seguidos, racha, meta diaria
home-value-stats = estadísticas
# A heading and a switch: how long was read today.
home-today = Lectura de hoy
home-today-search = Lectura de hoy en Inicio
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Meta diaria: { $goal }
# A button: deletes the statistics.
home-reset-stats = Restablecer estadísticas
home-reset-stats-note = Borra todo el tiempo de lectura y las rachas. Antes pregunta.
covers-folder-previews = Vistas previas de carpeta
covers-stretch = Estirar portadas para rellenar
covers-series-badges = Números de serie en portadas
covers-kw-previews = miniaturas
covers-kw-stretch = proporción, márgenes, bordes, ajustar
covers-kw-series = insignias
covers-format-tags = Formatos en los libros
covers-kw-formats = pdf, epub, cbz, fb2, tipo archivo, extensión, insignias
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Pilas
covers-value-latest = Último leído
covers-value-icons = Iconos
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Aspecto de las carpetas
# Its cover stands for the folder.
covers-last-read = El último libro leído
# A heading over what is shown on a cover.
covers-on = En portadas
# A switch: each book of a series shows its number on the cover.
covers-series = Series
# A switch: the kind of file, such as PDF.
covers-format = Formato
covers-format-note = Una etiqueta pequeña, como PDF o FB2, en la portada.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Estirar para rellenar
# A heading: how far a book is read, under its cover.
covers-progress = Progreso
# A solid line, or dots.
covers-bar-line = Línea
covers-bar-dots = Puntos
# A switch: the line is longer for longer books.
covers-bar-longer = Más larga en libros largos
progress-style-search = Estilo de barra de progreso
progress-length = Largo según extensión del libro
progress-kw-style = lectura, porcentaje, puntos, estilo
progress-kw-length = tamaño, páginas, según extensión
# A button and a title.
folders-add = Añadir carpeta
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Obtener diccionarios

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Barras superior e inferior
page-layout-top = Barra superior
page-layout-bottom = Barra inferior
page-layout-progress-only = Solo línea de progreso
page-layout-none = Sin barras
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Toque para la página anterior
zones-side = Franja estrecha
zones-half = Media página
zones-swipes-note = Deslizar siempre funciona.
# Under the choice Off of Tapping the page.
zones-off-note = Solo funciona deslizar. Hacia los lados pasa página, hacia arriba abre el menú y hacia abajo, los ajustes rápidos. Los enlaces aún se abren con un toque.
zones-kw-label = toque, pasar páginas, zurdo
zones-kw-corner = quitar marcador, marcador, tocar la esquina superior derecha
zones-kw-word-mark = marca de lectura, doble toque, dónde me quedé, doble toque en una palabra, marcar la posición
zones-kw-rtl = rtl, árabe, hebreo, derecha a izquierda, dirección, invertir paso de página en libros RTL
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Atrás
tap-zone-menu = Menú
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Páginas de pantalla
pages-book = Páginas del libro
pages-numbers = Numeración de páginas
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = Para Índice, Notas y Buscar. El número al pie de la página se elige en Diseño.
pages-notes-out-search = No contar las notas en el progreso
pages-notes-skip-search = Saltar las notas al pasar página
# How many letters make one page.
pages-letters = Letras por página
pages-letters-label = Si un libro no tiene números de página
pages-notes-label = Notas al final de un libro
pages-notes-out = No contarlas en el progreso
pages-notes-skip = Saltarlas al pasar página
pages-kw-chars = generadas, caracteres, página libro, páginas estables, caracteres por página
pages-kw-hide-notes = notas al pie, notas finales, oculto, no lineal, porcentaje
pages-kw-skip-hidden = notas al pie, notas finales, notas, no lineal, paso página
reading-swap-buttons = Invertir botones de paso
reading-swap-buttons-note = Cada botón pasa página en sentido opuesto.
reading-double-tap = Doble toque para pasar página
reading-double-tap-note = Toca dos veces atrás o en el borde del Kindle para avanzar página.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Paso de página
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Encendido
# They do nothing.
tap-turns-off = Apagado
reading-fast-turns-line = Al pasar rápido, las páginas se ven toscas; al parar, nítidas.
reading-rtl-turns = Los libros de derecha a izquierda pasan al revés
reading-koreader = Comprobar progreso de KOReader
reading-kw-swap = invertir, teclas
reading-kw-double-tap = toque, atrás, marco, gesto, siguiente página
reading-kw-koreader = sincronizar, posición, koreader, sincronizar progreso, comprobar
highlights-kw-style = subrayado, tachado
highlights-kw-colour = color
# A heading over the style and the colour of new highlights.
highlights-new = Nuevos resaltados
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Resaltar
highlights-style-search = Estilo de los nuevos resaltados
highlights-colour-search = Color de los nuevos resaltados
# A heading over the marks a tap makes.
highlights-marks = Marcas
highlights-reading-mark = Doble toque en una palabra marca la posición
highlights-corner = Marcador al tocar la esquina superior
text-value = { $font }, { $size } pt
text-sample-1 = El mar yacía liso y pálido bajo la luz temprana, con una sola hilera de gaviotas girando despacio sobre el espigón.
text-sample-2 = Dobló la carta dos veces, la guardó entre las páginas y echó a andar por el sendero antes de que levantara la niebla.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Portada del libro
sleep-show-pictures = Imágenes
# Pictures come one after another, by their names.
sleep-order-in-order = En orden
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = Rellenar
# The same for a picture.
sleep-picture-fill = Rellenar
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = Blanco
sleep-bg-black = Negro
sleep-subfolders-note = No se usan imágenes en subcarpetas de verso/sleep.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Mostrar
sleep-show-search = Pantalla de reposo muestra
# A heading in Settings, Screen.
sleep-heading = En reposo
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Portada
sleep-cover-search = Portada en reposo
sleep-pictures-search = Imágenes en reposo
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Portada en un libro; si no, imágenes
# A tile and a value: all of the cover shows.
sleep-size-whole = Entera
# The same for a picture.
sleep-picture-whole = Entera
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Bandas negras
sleep-sides-white = Bandas blancas
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Entera, bandas negras
sleep-cover-value-white = Entera, bandas blancas
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Mostrarlas
# In random order.
sleep-order-shuffled = Al azar
# A tile that opens the choice of one picture.
sleep-always-one = Siempre la misma
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Tamaño
sleep-behind-label = Detrás de la imagen
# Behind a picture stays the page that showed before.
sleep-bg-page = Página
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Copia imágenes en verso/sleep por USB o transferencia Wi-Fi.
sleep-pictures-count =
    { $ready ->
        [0] Aún sin imágenes, así que se muestra la portada del libro. Copia archivos PNG o JPEG en verso/sleep por USB o transferencia Wi-Fi.
        [one] { $ready } imagen. Copia más en verso/sleep por USB o transferencia Wi-Fi.
       *[other] { $ready } imágenes. Copia más en verso/sleep por USB o transferencia Wi-Fi.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Aún sin imágenes, así que se muestra la portada del libro. Omitidas: { $skipped }. Copia archivos PNG o JPEG en verso/sleep por USB o transferencia Wi-Fi.
        [one] { $ready } imagen. Omitidas: { $skipped }. Copia más en verso/sleep por USB o transferencia Wi-Fi.
       *[other] { $ready } imágenes. Omitidas: { $skipped }. Copia más en verso/sleep por USB o transferencia Wi-Fi.
    }
sleep-kw-cover = pantalla de reposo, salvapantallas, protector de pantalla, suspensión, fondo, portada, rellenar, recortar, bandas, blanco, negro
sleep-kw-pictures = pantalla de reposo, salvapantallas, protector de pantalla, suspensión, fondo, foto, imagen, aleatorio, azar, orden, elegida, fija, única, ajustar, transparente
sleep-cover-fill-search = Portada rellena la pantalla
sleep-cover-background-search = Fondo de portada en reposo
sleep-order-search = Orden de imágenes en reposo
# A row: the one picture that shows.
sleep-picture = Imagen
sleep-fit-search = Ajuste de imagen en reposo
sleep-background-search = Fondo de imagen en reposo
sleep-kw-show = pantalla de reposo, salvapantallas, protector de pantalla, suspensión, fondo, portada, imágenes
sleep-kw-cover-fill = salvapantallas, recortar, zoom, escalar, bandas, ajustar
sleep-kw-cover-background = salvapantallas, blanco, negro, bandas
sleep-kw-order = salvapantallas, aleatorio, azar, única, fija, una
sleep-kw-fit = salvapantallas, recortar, escalar
sleep-kw-background = salvapantallas, transparente, superposición, blanco, negro

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = Quedan { $time } en este capítulo
sleep-line-book-time = Quedan { $time } en el libro
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Última página de este capítulo
        [one] Queda { $number } página en este capítulo
       *[other] Quedan { $number } páginas en este capítulo
    }
sleep-line-book-pages =
    { $count ->
        [0] Última página del libro
        [one] Queda { $number } página en el libro
       *[other] Quedan { $number } páginas en el libro
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Última página
        [one] Queda { $number } página
       *[other] Quedan { $number } páginas
    }
# A row and a title: a line of text about the book.
sleep-line = Línea bajo la portada
sleep-line-show = Mostrarla
sleep-line-show-search = Mostrar la línea bajo la portada
# The value of the row Line under the cover: there is no line.
sleep-line-off = Apagado
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = En este capítulo
sleep-line-book = En el libro
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Línea de progreso
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Tiempo restante
sleep-line-pages-left = Páginas restantes
sleep-line-title = Título
sleep-line-percent = Porcentaje
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Ninguna
sleep-line-progress-chapter = Capítulo
sleep-line-progress-book = Libro
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = tiempo restante
sleep-line-summary-pages = páginas restantes
sleep-line-summary-title = título
sleep-line-summary-percent = porcentaje
sleep-line-summary-progress = progreso
# The line under the cover of a finished book.
sleep-line-finished = Terminado
sleep-kw-line = reposo, pantalla de reposo, salvapantallas, protector de pantalla, suspensión, progreso, barra, tiempo restante, minutos, porcentaje, páginas, capítulo, título

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = Google Translate activo. Tu clave DeepL { $tier } se guarda por si vuelves.
translate-note-deepl-with-key = Usando tu clave API DeepL { $tier }. Los idiomas no soportados usan Google Translate.
# A row and a title; its value is Google or DeepL.
translate-title-with = Traducir con
translate-note-key = Google funciona sin más. DeepL necesita una clave gratuita de su web.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Escribir la clave
translate-change-the-key = Cambiar la clave
translate-remove-the-key = Eliminar la clave
translate-send-key = Enviarla por Wi-Fi
translate-send-key-search = Enviar la clave DeepL por Wi-Fi
translate-deepl-key = Clave API de DeepL
translate-key-saved = Clave API de DeepL guardada
translate-enter-api-key = Introduce una clave API
# A heading over Google and DeepL.
translate-provider = Proveedor
translate-provider-search = Proveedor de traducción
translate-remove-key-search = Eliminar clave DeepL
translate-key-removed = Clave API de DeepL eliminada
translate-kw-provider = deepl, google
translate-kw-key = token, clave
translate-kw-transfer = pegar, clave
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } disponible
# A button: opens the question about the update.
updates-button = Actualizar
# The top of Updates: the version that is ready, and the line under it.
updates-ready = { -app-name } { $version } está listo
updates-size-and-date = { $size }, del { $date }.
updates-file-ready = Listo para instalar desde un archivo en tu { $device }.
updates-file-waiting = En tu { $device }, a la espera de más archivos.
updates-you-skipped = La omitiste.
updates-you-have = Tienes la { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Tienes una compilación de desarrollo de la { $version }.
# In place of a version that is ready.
updates-up-to-date = Actualizado
# A row: what changed in every version.
updates-all-changes = Todos los cambios
# A button: this version isn’t offered again.
updates-skip = Omitir esta
updates-refused-older = { $name } es para un { -app-name } anterior.
updates-refused-not-release = { $name } no es un zip oficial de { -app-name } 0.6.0 o posterior.
updates-refused-needs-newer = { $name } requiere un { -app-name } más reciente.
updates-refused-not-ours = { $name } no es una versión oficial de esta app y se ha ignorado.
updates-refused-damaged = { $name } está dañado.
updates-dev-on = Modo desarrollador activado
updates-dev-off = Modo desarrollador desactivado
updates-dev-off-restart = Modo desarrollador desactivado. Reinicia el { $device } para que pueda suspenderse.
updates-install-search = Instalar actualización
# A row; its value is the version’s number.
updates-version = Versión
# A row and a heading.
updates-check = Buscar actualizaciones
# A button.
updates-check-now = Comprobar ahora
updates-checked = Comprobado: { $when }
# A row and a title.
updates-whats-new = Novedades
updates-auto-off = No. { -app-name } solo comprueba cuando se lo pides.
updates-auto-dev = Desactivado en compilaciones de desarrollo.
# Under updates-auto-check.
updates-auto-when = Al iniciar la app o al despertar con el Wi-Fi encendido
updates-auto-check = Comprobar automáticamente
updates-auto-check-search = Buscar actualizaciones automáticamente
updates-go-back = Volver a { $version }
updates-kw-version = acerca de, compilación
updates-kw-check = mejorar, nueva versión
updates-kw-whats-new = notas de versión, cambios
updates-kw-go-back = bajar versión, revertir, versión anterior
# Under Wi-Fi, while it changes.
wifi-note-turning-on = Activando…
wifi-note-turning-off = Desactivando…
wifi-note-checking = Comprobando Wi-Fi…
wifi-note-on-ssh = Encendido. Apagar el Wi-Fi también detiene SSH.
wifi-note-unknown = No se pudo leer el estado del Wi-Fi. Reabre Ajustes.
wifi-auto-label = Wi-Fi automático
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Encendido
# A tile, and the value of the row Wi-Fi.
wifi-off = Apagado
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Automático
wifi-off-about = Sigue apagado hasta que lo enciendas.
wifi-on-about = Siempre encendido.
wifi-automatic-about = Se enciende solo cuando algo lo necesita. Ahorra batería.
wifi-note-until-sleep = Encendido hasta que el { $device } se suspenda; luego, Automático.
wifi-transfer = Transferencia Wi-Fi
transfer-ask-code = Pedir un código
transfer-ask-code-note = Apagado: cualquiera en esta red Wi-Fi puede enviar libros y ver los tuyos
wifi-kw-wifi = inalámbrico, red, internet
wifi-kw-auto = inalámbrico, red, wi-fi automático, wifi
wifi-kw-transfer = subir, enviar, ordenador, computadora, móvil, celular, navegador, pedir código
wifi-kw-code = pedir código, código, pin, contraseña, emparejar, acceso
wifi-kw-ssh = terminal, remoto, desarrolladores, servidor SSH
# Under SSH, while it changes.
ssh-note-starting = Iniciando…
ssh-note-stopping = Deteniendo…
ssh-note-off = Para expertos: controlar el { $device } desde un ordenador.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    o root@{ $ip }. Sigue activo al cerrar { -app-name }. Apágalo para ahorrar batería.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    Sigue activo al cerrar { -app-name }. Apágalo para ahorrar batería.
ssh-note-waiting-wifi = Encendido. Esperando conexión Wi-Fi…
ssh-note-no-wifi-connection = Encendido, pero sin red Wi-Fi. Revisa la red en ajustes del { $device }.
ssh-note-no-network = Encendido, pero sin red. Enciende el Wi-Fi para conectar.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Automático
sync-dir-manual = Manual
# A choice: another server than the ones named.
sync-preset-another = Otro
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Apagado
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = ahora mismo
sync-ago-minutes =
    { $count ->
        [one] hace { $count } min
       *[other] hace { $count } min
    }
sync-ago-hours =
    { $count ->
        [one] hace { $count } hora
       *[other] hace { $count } horas
    }
sync-ago-earlier = antes
sync-note-wrong-login = Usuario o contraseña incorrectos. La sincr. automática esperará a que los cambies.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Sincronizado: { $when }
sync-note-unreachable = Sin acceso al servidor. Último intento: { $when }.
sync-note-error = { $error }. Último intento: { $when }.
sync-note-idle = Envía posiciones pendientes y comprueba el libro abierto.
# A button.
sync-now = Sincronizar ahora
sync-server-label = Sincronizar con servidor
sync-off-note = Sigue leyendo donde lo dejaste en un móvil, web u otro lector mediante un servidor BookOrbit o KOReader.
sync-amazon = Sincronizar con lector de Amazon
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Mantener la misma posición
sync-amazon-row = Lector de Amazon
sync-amazon-line = Mantiene la misma página en ambos.
sync-koreader-line = Si el libro se leyó allí por última vez, pregunta si ir a esa página.
sync-devices-line = Para seguir allí desde la misma página. Requiere una cuenta.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Sincronización
sync-when = Cuándo
sync-when-search = Cuándo sincronizar
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = al abrir
sync-when-waking = al despertar
sync-when-closing = al cerrar
sync-kw-when = sincronizar, opciones de sincronización, automático, manual, abrir, despertar, intervalo, wifi, wi-fi, batería
# The tiles of the panel When.
sync-get-label = Recibir posición más reciente
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = Al abrir un libro
sync-get-wake = Al despertar
# A heading: when the place is sent to the server.
sync-send-label = Enviar mi posición
sync-send-closing = Al cerrar un libro o suspender
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = También al leer
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Apagado
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [one] Cada minuto
       *[other] Cada { $count } minutos
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Batería mínima para encender el Wi-Fi al sincronizar
sync-what-to-send = Qué enviar
sync-what-to-send-search = Qué enviar al servidor
sync-kw-what = sincronizar, resaltados, notas, título, autor, detalles, metadatos
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Posición
sync-send-value-highlights = resaltados
sync-send-value-details = título
sync-send-highlights-tile = Resaltados y notas
sync-send-details-tile = Título y autor
sync-send-only-place = Este servidor solo admite la posición.
sync-send-with-place = Se envían junto con la posición.
sync-send-not-encrypted = Este servidor no está cifrado: otros en la red pueden leerlo.
sync-same-book = Cómo reconocer el mismo libro
sync-kw-match = sincronizar, coincidencia, nombre de archivo, contenido, documento, binario, calibre, identificar libros por
# How the same book is recognised on two devices.
sync-match-contents = Por el contenido del archivo
sync-match-filename = Por el nombre del archivo
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Importar una vez
sync-from-koreader = De KOReader
sync-from-koreader-line = Copia la última página de cada libro y los resaltados
sync-from-amazon = Del lector de Amazon
sync-from-amazon-line = Copia la última página de cada libro
sync-kw-amazon = sincronizar, posición, progreso, kindle, amazon, sincronizar progreso
sync-kw-sync = sincronizar, posición, bookorbit, koreader, crosspoint, readest, servidor, sincronizar progreso
sync-kw-send = sincronizar, posición, automático, manual, enviar
sync-kw-actions = comprobar, enviar
sync-koreader-note = Servidor público de KOReader. Crea primero la cuenta en KOReader.
sync-bookorbit-note = Usa los datos de acceso de Ajustes, KOReader en BookOrbit.
sync-crosspoint-library-note = Crea primero una cuenta en la app CrossPoint Sync o su web. Por defecto oculta libros sin título ni nombre de archivo.
# Rows and fields for the login to the server.
sync-username = Usuario
sync-password = Contraseña
sync-test-the-connection = Probar conexión
# The value of Test the connection.
sync-test-running = Probando…
sync-test-works = Funciona
sync-enter-password = Introduce una contraseña
sync-server-search = Servidor de sincronización
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Servidor
# In place of an address or a login that isn’t typed yet.
sync-not-set = Sin definir
sync-address = Dirección
sync-address-search = Dirección del servidor de sincr.
sync-login = Usuario y contraseña
sync-name-and-password = Usuario y contraseña
sync-password-missing = Falta la contraseña
sync-test-unreachable = No se pudo conectar con el servidor.
sync-test-error = { $error }.
sync-test-bookorbit-login = Usuario o contraseña incorrectos. Usa las credenciales de Ajustes → KOReader en BookOrbit, no las de tu cuenta de BookOrbit.
sync-server-kw-preset = bookorbit, koreader, crosspoint, kosync
sync-server-kw-address = servidor, url
sync-server-kw-login = acceso, cuenta, nombre de usuario
sync-server-kw-test = comprobar, acceso
sync-readest-note = Solo se sincronizan las posiciones de lectura de los EPUB. Readest las aplica al volver a abrir el libro.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Iniciar sesión con Readest
sync-readest-sign-in-again = Volver a iniciar sesión
sync-readest-account = Sesión iniciada como { $username }
sync-readest-getting-code = Obteniendo un código…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Escanea el código QR o abre { $link } e introduce este código:
sync-readest-waiting = Esperando aprobación…
sync-readest-sign-out = Cerrar sesión
sync-readest-signing-out = Cerrando sesión…
sync-readest-sign-out-anyway = Cerrar sesión de todos modos
sync-readest-signed-out = Readest cerró la sesión en este { $device }
sync-readest-note-signed-out = Readest cerró la sesión en este { $device }. La sincronización automática se reanudará cuando vuelvas a iniciar sesión.
sync-readest-err-expired = El código de acceso ha caducado
sync-readest-err-refused = Readest rechazó el inicio de sesión
sync-readest-err-network = No se pudo conectar con Readest: { $error }
sync-readest-err-status = Readest respondió con el código { $code }
sync-readest-err-unreadable = No se pudo leer la respuesta de Readest
sync-readest-err-storage = No se pudieron guardar las credenciales de Readest
sync-readest-err-key-id = El identificador de la clave guardada de Readest no es válido
sync-send-details = Enviar detalles del libro
sync-server-kw-details = sincronizar, metadatos, título, autor, archivo
sync-send-highlights = Enviar resaltados
sync-send-highlights-readest-note = No se transfieren las notas, los colores ni las modificaciones.
sync-send-highlights-unsupported = El servidor no admite resaltados.
sync-server-kw-highlights = sincronización, resaltados, notas, recortes
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Nunca
sync-opt-always = Siempre
sync-opt-check-open = Comprobar al abrir un libro
sync-opt-check-wake = Comprobar al despertar el { $device }
sync-opt-send-reading = Enviar mientras lees
sync-opt-turn-wifi = Encender Wi-Fi para sincronizar
sync-opt-wifi-manual-note-place = Solo se usa con el Wi-Fi en Automático (Ajustes → General → Wi-Fi).
sync-opt-kw-check-open = sincronizar, comprobar, abrir, libro
sync-opt-kw-check-wake = sincronizar, comprobar, despertar, reposo
sync-opt-kw-send-every = sincronizar, enviar, intervalo, lectura, minutos
sync-opt-kw-wifi = sincronizar, inalámbrico, batería
sync-opt-match-note = Usa el mismo criterio que en tus otros dispositivos.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Error al leer ajustes de carpetas; solo se busca en la de { -app-name }. { $error }
dicts-warn-folder-absent = { $folder } no está disponible.
dicts-warn-folder-limit = { $folder } tiene demasiados archivos; pueden faltar diccionarios.
dicts-warn-sets-not-added = No se pudieron añadir diccionarios nuevos a los conjuntos. { $error }
dicts-warn-prefs-unreadable = Error al leer preferencias; todos los diccionarios están activos por orden. Cambiar uno sobrescribe los ajustes. { $error }
dicts-err-forget-found = Solo se puede olvidar un diccionario ausente. Toca antes «Buscar de nuevo» en Carpetas.
dicts-err-delete-failed = No se pudo borrar el diccionario. { $error }
dicts-err-delete-missing = Este diccionario ya no está instalado.
dicts-err-delete-not-native = Solo se pueden borrar aquí diccionarios de la carpeta de { -app-name }.
dicts-err-delete-read-detail = No se pudieron leer los diccionarios instalados.
dicts-err-delete-stopped = El servicio de diccionarios se detuvo. Reintenta.
dicts-err-prefs-reread = Se releyeron las preferencias y no se guardó el cambio. Hazlo de nuevo.
dicts-err-prefs-too-big = Las preferencias superan 1 MiB. Borra conjuntos sin usar u olvida diccionarios ausentes.
dicts-assigned-to = Asignado a { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Integrado
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Encendido
dicts-dictionary-off = Apagado
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Tamaño del texto
# A button.
dicts-delete = Eliminar
dicts-delete-dictionary-message = ¿Eliminar «{ $name }»? Se borrarán sus archivos de { -app-name } y se olvidará en todos los conjuntos. No se puede deshacer.
dicts-delete-dictionary-title = Eliminar diccionario
dicts-delete-set-message = ¿Eliminar «{ $name }»? Se perderá su orden, activación e idiomas. Sus libros pasarán al conjunto de su idioma o Por defecto.
dicts-delete-set-title = Eliminar conjunto
dicts-deleting = Eliminando…
dicts-details = Detalles
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Dónde está
dicts-details-file-in-folder = El archivo { $file }, en la carpeta { $folder }.
# A label; the reason is under it.
dicts-details-not-read = No se pudo leer
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = Las palabras de este idioma no tendrán formas base hasta que se pueda leer. «Buscar de nuevo», en Carpetas, vuelve a intentarlo.
dicts-details-from-get-more = De «Obtener más»
# The page of a language’s word forms.
dicts-details-forms-from = De dónde vienen
dicts-details-hunspell = El diccionario Hunspell { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Archivos en la carpeta hunspell
# A label over files that aren’t used.
dicts-details-unused = Sin usar
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Este idioma tiene sus propias formas de palabras.
dicts-details-unused-first = { $files }. Solo se usa el primero por nombre.
dicts-edit-language-codes = Editar códigos de idioma
dicts-editor-languages-placeholder = Códigos de idioma
dicts-enter-set-name = Introduce un nombre de conjunto
# A row and a title.
dicts-folders = Carpetas
dicts-hint-new = Los conjuntos nuevos empiezan con todo desactivado. Actívalos en el orden que prefieras.
dicts-invalid-language-tag = Etiqueta de idioma no válida
# A label; the languages are beside it.
dicts-languages = Idiomas
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Falta prepararlo
dicts-not-read = Error de lectura
# A dictionary whose files aren’t there any more.
dicts-missing = Ausente
dicts-missing-details = Este diccionario ya no está en el disco. Su orden y estado se conservan hasta que lo olvides.
# A button: a new set of dictionaries.
dicts-new-set = Nuevo conjunto
dicts-not-installed = No instalado
dicts-note-checking = Comprobando diccionarios…
dicts-note-empty-set = No hay diccionarios. Añade una carpeta o copia archivos StarDict en la carpeta de { -app-name }.
dicts-wordforms-note = Al mantener pulsado «went», el diccionario encuentra «go».
dicts-problems-title = Problemas de diccionarios
dicts-retry-reading = Reintentar lectura
dicts-save-prefs-error = Error al guardar preferencias: { $error }
# The name of the set for every language without its own.
dicts-set-default = Por defecto
dicts-set-no-languages = Sin idiomas asignados
dicts-title = Diccionarios
# A row and a title: dictionaries to download.
dicts-title-get-more = Obtener más
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Conjuntos por idioma
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Toca para ver qué no se pudo leer
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Buscar palabras
# A field: what the set is called.
dicts-set-name = Nombre
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } palabra.
       *[other] { $shown } palabras.
    }
dicts-from-get-more = De «Obtener más».
dicts-in-folder = En { $folder }.
dicts-delete-pack-message = ¿Eliminar «{ $name }»? Se puede volver a descargar desde «Obtener más».
dicts-missing-note = Ausente. Sus archivos ya no están.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Subir
dicts-move-down = Bajar
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Olvidar
dicts-cannot-move = No se pudo mover este diccionario. Toca «Buscar de nuevo» en Carpetas y reintenta.
# The size of the text in a lookup.
dicts-lookup-same-size = Igual que el libro
dicts-lookup-same-search = Texto al buscar como en el libro
dicts-lookup-size-search = Tamaño del texto al buscar
dicts-sets-default-sub = Para todos los demás idiomas
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } activo
       *[other] { $count } activos
    }
dicts-sets-note = Cada conjunto tiene sus propios diccionarios y su orden.
dicts-new-set-search = Nuevo conjunto de diccionarios
dicts-languages-note = Los libros en estos idiomas usan este conjunto. Cada idioma tiene un solo conjunto: al activarlo aquí, se quita del otro.
dicts-kw-get-more = obtener diccionarios, descargar, instalar, wiktionary, wikcionario, sinónimos
dicts-kw-lookup-size = ficha, ficha pequeña, tamaño de letra, tamaño de fuente, automático, ventana emergente
dicts-kw-sets = conjuntos de diccionarios, idiomas, orden, asignar
dicts-kw-wordforms = hunspell, formas base, raíces, lemas, flexión, conjugación, ruso
dicts-kw-folders = stardict, analizar, buscar de nuevo, koreader, archivos
dicts-title-new-set = Nuevo conjunto
dicts-title-set = Conjunto de diccionarios
dicts-title-set-languages = Idiomas del conjunto
dicts-unavailable = Ese diccionario ya no está disponible
dicts-unreadable-tap = No se pudo leer · Toca para detalles
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Formas de palabras
dicts-wordforms-builtin-detail = Integrado en { -app-name }.
dicts-wordforms-details-title = Formas de palabras ({ $language })
dicts-wordforms-unsupported-note = El diccionario Hunspell { $dictionary } usa la codificación { $encoding }, que la app no puede leer, así que las palabras de este idioma no tienen formas base. Instala una copia en UTF-8 y toca «Buscar de nuevo» en Carpetas.
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } requiere atención
       *[other] { $count } requieren atención
    }
# The value of the row Word forms.
dicts-wordforms-none = Ninguno instalado
dicts-wordforms-not-installed-note = No instalado. Cuando una versión ofrezca las formas de palabras de este idioma, estarán en Ajustes → General → Actualizaciones → Descargas.
dicts-wordforms-offer-sub = No instalado · Descarga de { $size }
dicts-wordforms-russian-available = Ruso disponible
dicts-wordforms-unsupported-sub = Codificación { $encoding } no admitida · usa copia UTF-8
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Resaltar
lookup-action-note = Nota
lookup-action-search = Buscar
lookup-action-select-more = Seleccionar más
# A button on the bar over a book: opens the search.
lookup-bar-search = Buscar
lookup-base-forms-of =
    { $count ->
        [one] Forma base de «{ $query }»
       *[other] Formas base de «{ $query }»
    }
lookup-char-count =
    { $count ->
        [one] { $count } carácter
       *[other] { $count } caracteres
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Elegido
lookup-choice-this-book = Este libro
lookup-choose-language = Elegir idioma
# While an online lookup waits.
lookup-connecting-wifi = Conectando al Wi-Fi…
# A button: gets a dictionary.
lookup-download = Descargar
lookup-download-size = Descargar ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } entrada
       *[other] { $count } entradas
    }
lookup-forms-hint = Las formas rusas hallan formas base como читать para читала.
lookup-incomplete = Búsqueda incompleta: no se pudieron leer algunos diccionarios. Abre Diccionarios para ver los detalles.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count =
    { $count ->
        [one] { $count } hallada
       *[other] { $count } halladas
    }
lookup-layout-error = No se pudo maquetar el texto: { $error }
lookup-looking-up = Buscando…
lookup-entry-no-text = Esta entrada no tiene definición de texto admitida.
lookup-entries-omitted = [Más entradas omitidas]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (forma base)
lookup-match-parts = { $headwords } (partes)
lookup-miss =
    { $count ->
        [one] No está en tu diccionario.
       *[other] No está en tus { $count } diccionarios.
    }
lookup-miss-hint = Toca el lápiz para corregir la palabra o búscala en Wikipedia.
lookup-miss-long-hint = Prueba otro conjunto de diccionarios.
lookup-msg-disabled = Todos los diccionarios están desactivados. Abre Diccionarios para activar uno.
lookup-msg-none-found = No hay diccionarios. Consigue uno en Ajustes → Lectura → Diccionarios → Obtener más. O copia un diccionario StarDict en la carpeta de diccionarios de la app y toca allí «Buscar de nuevo» en Carpetas.
lookup-nothing-here = Aquí no hay nada
lookup-parts-of = Partes de «{ $query }»
lookup-picker-choose-set = Elige un conjunto para este libro
lookup-picker-no-languages = Sin idiomas asignados
lookup-provider-deepl-api-key = Con tu clave API
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = No traduce desde { $language }, responde Google
lookup-provider-deepl-no-into = No traduce a { $language }, responde Google
lookup-provider-google = Google Translate
lookup-provider-google-sub = Sin configuración
lookup-read-error = No se pudo leer esta entrada. Abre Diccionarios para ver los detalles o elige otro resultado.
lookup-save-prefs-error = No se pudieron guardar las preferencias
# A button and a key: looks up the word typed.
lookup-submit = Buscar
# Tabs of a lookup: one word.
lookup-tab-dictionary = Diccionario
lookup-tab-translate = Traducción
lookup-tab-wikipedia = Wikipedia
lookup-translate-already-in = Ya está en { $language }
lookup-translate-already-in-body = Está en el idioma al que traduces. Elige otro idioma.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Auto
lookup-translate-auto-detected = Auto ({ $language })
lookup-translate-detect-auto = Detectar automáticamente
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · DeepL no traduce desde { $language }
lookup-translate-fallback-into = { $service } · DeepL no traduce a { $language }
lookup-translate-fallback-no-key = { $service } · Sin clave DeepL
lookup-translate-into-which = ¿A qué idioma traducir?
# In place of the translation.
lookup-translate-waiting = Traduciendo…
lookup-wifi-off = El Wi-Fi está apagado.
lookup-wifi-off-hint = Wikipedia y Traducción lo necesitan. Los diccionarios funcionan sin él.
lookup-wifi-on = Encender Wi-Fi
lookup-wiki-empty-article = Este artículo no tiene texto para mostrar.
lookup-wiki-nothing-hint = Toca el lápiz para cambiar las palabras o elige otro idioma.
lookup-wiki-opening = Abriendo «{ $title }»…
# A heading over more articles.
lookup-wiki-other-matches = Otras coincidencias
lookup-wiki-redirected = Redirigido desde «{ $from }»
lookup-wiki-result-count =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
lookup-wiki-searching = Buscando en Wikipedia ({ $language })…
online-err-busy = Demasiadas peticiones desde esta red. Espera un minuto y reintenta.
online-err-choose-another-language = Elige otro idioma.
online-err-connecting = Reintenta en un momento.
online-err-no-article = Puede haberse movido o borrado.
online-err-no-connection = Comprueba que haya una red guardada y reintenta.
online-err-query-too-long = Busca pocas palabras cada vez.
online-err-quota = Has alcanzado tu límite mensual de caracteres. Cambia a Google en Ajustes o reintenta más tarde.
online-err-refused = Respondió «{ $code }». Reintenta más tarde.
online-err-status = Respondió con el error { $code }. Reintenta más tarde.
online-err-text-too-long = Selecciona hasta 4.000 caracteres cada vez.
online-err-timeout = La conexión puede ir lenta.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = { $service } está ocupado
online-err-title-connecting = El Wi-Fi aún se está conectando
online-err-title-language = { $service } no tiene este idioma
online-err-title-no-article = Artículo no encontrado
online-err-title-no-connection = Sin conexión Wi-Fi
online-err-title-problem = { $service } tuvo un problema
online-err-title-query-too-long = Demasiado largo para buscar
online-err-title-quota = Cuota de { $service } superada
online-err-title-same-language = Ambos idiomas son iguales
online-err-title-text-too-long = Demasiado largo para traducir
online-err-title-timeout = { $service } tardó mucho en responder
online-err-title-tls = Error de conexión segura
online-err-title-unauthorized = { $service } rechazó la clave API
online-err-title-unreachable = Sin acceso a { $service }
online-err-title-wifi-off = Wi-Fi apagado
online-err-tls = Revisa la fecha y hora del { $device } y reintenta.
online-err-too-large = La respuesta es demasiado grande para mostrarla.
online-err-unauthorized-place = Revisa tu clave API de DeepL en Ajustes → Lectura → Diccionarios → Traducir con, o pégala en Transferencia Wi-Fi.
online-err-unreachable = Esta red puede no tener acceso a internet.
online-err-unreadable = No se pudo leer la respuesta.
online-err-wifi-off-turn-on = Enciéndelo en los ajustes rápidos o en los ajustes del { $device } y reintenta.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Paso de página
setup-page-books = Tus libros
setup-page-readers = De tus otros lectores
setup-page-ready = Listo
setup-page-count = { $current } de { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Atrás
setup-next = Siguiente
setup-skip-setup = Omitir configuración
# Where "Skip setup" doesn’t fit.
setup-skip = Omitir
setup-start = Empezar
setup-welcome-title = Te damos la bienvenida a { -app-name }
setup-welcome-subtitle = Unos pocos ajustes antes de empezar. Podrás cambiarlos luego en Ajustes.
setup-hand-question = ¿Con qué mano se sujeta el { $device }?
setup-hand-note = Los menús y los botones se abren en ese lado, bajo el pulgar.
# The answers to the question which hand holds the device.
setup-hand-left = Mano izquierda
setup-hand-right = Mano derecha
setup-turning-intro = Deslizar a un lado siempre pasa página. Un toque también puede:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Tocar un lado
setup-tap-half = Tocar una mitad
setup-only-swipes = Solo deslizar
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Pruébalo
setup-try-next = Página siguiente
setup-try-here = Tocaste aquí
setup-try-off = Tocar no hace nada
setup-corner = Marcador al tocar la esquina superior
setup-books-intro = Se muestran los libros de estas carpetas y de las que hay dentro de ellas.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = ¿Aún sin libros en el { $device }?
# The same place when there are some.
setup-more-books = Más libros
setup-transfer-line = Desde un móvil o un ordenador
setup-catalogs-line = Libros gratis y tu propio servidor
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Posiciones en { $count } libro
       *[other] Posiciones en { $count } libros
    }
# $found is that list.
setup-koreader-found = { $found }. Los archivos de KOReader no cambian.
# A heading.
setup-amazon = Lector de Amazon
setup-same-place = Mantener la misma posición en ambos
setup-same-place-line = Para libros que ambos pueden abrir
setup-store-books = Mostrar libros de la Tienda Kindle
setup-store-books-line = Se abren en el lector de Amazon
setup-amazon-bring = Importar posiciones
setup-amazon-places =
    { $count ->
        [one] { $count } libro leído allí
       *[other] { $count } libros leídos allí
    }
setup-updates-line = Solo con el Wi-Fi encendido
setup-ready-again = Esta página también está en Ajustes, General, Ayuda.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Deslizar hacia arriba
gesture-menu-line = El menú del libro: texto, índice, notas, búsqueda, Biblioteca
gesture-drawer = Deslizar desde arriba
gesture-drawer-line = Luz, Wi-Fi, modo oscuro, Ajustes
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, modo oscuro, Ajustes
gesture-word = Mantener pulsada una palabra
gesture-word-line = Su significado. Arrastra para seleccionar texto y marcarlo
gesture-mark = Doble toque en una palabra
gesture-mark-line = Una marca de lectura para volver a tu línea
gesture-light = Mantener pulsado el borde
gesture-light-line = Al deslizar, más luz o menos
transfer-stop-title = ¿Detener transferencia Wi-Fi?
transfer-stop-message = Aún se está recibiendo un archivo. Detenerla ahora lo cancelará.
transfer-keep-waiting = Seguir esperando
# A button.
transfer-stop-button = Detener
transfer-again-title = ¿Iniciar transferencia de nuevo?
transfer-again-message = Aún se está recibiendo un archivo. Iniciarla de nuevo lo cancelará.
transfer-starting-again = Iniciando de nuevo…
transfer-restart-question = ¿Reiniciar la app?
transfer-restart-button = Reiniciar
transfer-exit-button = Salir
transfer-restart-own-files = Has cambiado archivos propios de la app. Los lee al iniciarse y, hasta entonces, podría sobrescribir tus cambios.
transfer-exit-message = Has cambiado datos de { -app-name } por Wi-Fi. Sal y vuelve a abrirlo para aplicar cambios; hasta entonces podría sobrescribirlos. Salir no guarda.
# A short message.
transfer-later-toast = { -app-name } podría sobrescribir tus cambios hasta que se reinicie.
transfer-restarting = Reiniciando…
# While it works.
transfer-stopping = Deteniendo…
transfer-start-again = Iniciar de nuevo
transfer-saved-networks = { -app-name } usa las redes guardadas en ajustes del { $device }.
transfer-starting-title = Encendiendo Wi-Fi…
transfer-waiting-title = Esperando conexión Wi-Fi…
transfer-no-network-title = Wi-Fi sin conectar
transfer-no-network-note = Comprueba la red en ajustes del { $device } y reintenta.
transfer-stopped-title = Transferencia Wi-Fi detenida
transfer-stopped-idle-note = Se detiene tras 10 minutos sin actividad para ahorrar batería.
transfer-stopped-slept-note = Se detiene mientras el { $device } está en reposo.
transfer-failed-wifi-title = No se pudo encender el Wi-Fi
transfer-failed-wifi-note = Reintenta o enciende el Wi-Fi en ajustes del { $device }.
transfer-failed-port-title = El puerto 80 está en uso
transfer-failed-port-note = Otro programa del { $device } lo está usando.
transfer-failed-server-title = Error al iniciar transferencia Wi-Fi
transfer-failed-server-note = Reintenta. Tienes los detalles en verso.log.
transfer-open-prompt = En tu móvil u ordenador, abre
# Under the address: another one that also works.
transfer-or-ip = o { $ip }
# Over the number to type in the browser.
transfer-code-label = Código
transfer-picture-note = La imagen ya incluye el código. Ambos deben estar en la misma red Wi-Fi.
transfer-locked-back = Demasiados códigos erróneos. Toca Atrás y vuelve a abrir Transferencia Wi-Fi para obtener otro código.
transfer-no-code-open = Cualquiera en esta red Wi-Fi puede abrirla.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = Recibiendo, { $percent }%
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = En { $folder }
# In place of the code.
transfer-locked-label = Acceso bloqueado
transfer-no-code-label = Sin código necesario
# A heading over the books and files that came.
transfer-received-label = Recibido
transfer-received-empty = Los libros y diccionarios que envíes saldrán aquí.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = Eliminado: { $name }
transfer-activity-dictionary = Diccionario: { $name }
transfer-setting-catalogs-saved = Catálogos guardados desde la web
transfer-setting-sync-saved = Datos de sincronización guardados
transfer-setting-translate = Traducción: { $provider }
# A button.
calibre-disconnect = Desconectar
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Sin conexión
calibre-slept-note = La conexión se interrumpe mientras el { $device } está en reposo.
calibre-searching-title = Buscando calibre…
calibre-start-note = En calibre, haz clic en «Conectar y compartir» y luego en «Iniciar conexión con dispositivo inalámbrico».
calibre-connecting-title = Conectando con { $host }…
calibre-connected-title = Conectado a «{ $library }»
calibre-connected-note = En { $host }. Los libros que envíes desde calibre aparecerán en tu biblioteca.
calibre-not-found-title = No se encontró calibre
calibre-not-found-here = En calibre, haz clic en «Conectar y compartir» y luego en «Iniciar conexión con dispositivo inalámbrico». El ordenador debe estar en la misma red Wi-Fi. Si aun así no se encuentra, escribe abajo, en Dirección, la que muestra calibre.
calibre-failed-address-here = Revisa Dirección más abajo. Debe parecerse a 192.168.1.20:9090.
calibre-failed-connect-typed-here = Revisa Dirección más abajo y que la conexión con dispositivos inalámbricos esté activa en calibre.
calibre-wrong-password-here = Calibre pide una contraseña. Revisa Contraseña más abajo.
calibre-failed-address-title = Dirección de calibre no válida
calibre-failed-connect-title = No se pudo conectar con { $host }
calibre-failed-connect-note = Comprueba que la conexión con dispositivos inalámbricos siga activa en calibre y vuelve a intentarlo.
calibre-failed-library-title = No se pueden recibir libros
calibre-failed-lost-title = Se perdió la conexión
calibre-failed-lost-note = Calibre o la red Wi-Fi dejó de responder.
calibre-ended-title = Calibre se desconectó
calibre-ended-note = Calibre cerró la conexión.
calibre-wrong-password-title = Contraseña incorrecta
calibre-busy-title = Calibre está ocupado
calibre-busy-note = Calibre está conectado a { $device }. Desconéctalo desde allí y vuelve a intentarlo.
# The same where the device’s name isn’t known.
calibre-busy-note-other = Calibre está conectado a otro dispositivo. Desconéctalo desde allí y vuelve a intentarlo.
# A heading over the books that came.
calibre-received-label = Recibidos
calibre-received-empty = Aquí aparecerán los libros que envíes desde calibre.
calibre-receiving = Recibiendo «{ $title }»
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } de { $total }
calibre-received =
    { $count ->
        [one] { $count } libro recibido
       *[other] { $count } libros recibidos
    }
calibre-deleted =
    { $count ->
        [one] { $count } libro eliminado
       *[other] { $count } libros eliminados
    }
# After a book’s name.
calibre-not-received = no recibido
# A button.
calibre-connect = Conectar con calibre
calibre-connect-first = Primero, en calibre: «Conectar y compartir» y luego «Iniciar conexión con dispositivo inalámbrico».
calibre-kw-connect = calibre, inalámbrico, enviar al dispositivo
calibre-address = Dirección de calibre
# calibre’s address, on calibre’s own page.
calibre-row-address = Dirección
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Automática
calibre-kw-address = ip, host, puerto, servidor
calibre-address-invalid = Escribe una dirección como 192.168.1.20:9090.
calibre-address-is-catalog = Las direcciones de catálogos van en Biblioteca → Catálogos.
calibre-password = Contraseña
# The value of the row Password: calibre asks for none.
calibre-password-none = Ninguna
calibre-kw-password = contraseña
calibre-folder-default = En la primera carpeta de libros
calibre-folder-default-sub = En { $folder }
calibre-err-no-library-folder = Primero añade una carpeta de libros.
calibre-err-records-read = No se pudo leer la lista de libros enviados por calibre.
calibre-err-records-save = No se pudo guardar la lista de libros enviados por calibre: { $error }
calibre-err-file-name = No se pudo elegir un nombre de archivo: { $error }
calibre-err-make-folder = No se pudo crear la carpeta { $folder }.
calibre-err-folder = No se pueden enviar libros a { $folder }: { $error }.
calibre-err-restart-first = Primero reinicia { -app-name } en el { $device }.
calibre-err-name-taken = Ya hay otro libro de calibre con este nombre en el { $device }.
calibre-err-format = { -app-name } no puede leer este tipo de libro.
calibre-err-write = No se pudo escribir el libro: { $error }
calibre-err-save-book = No se pudo guardar el libro: { $error }
calibre-err-delete = No se pudo eliminar { $name }: { $error }
# Buttons, here and in downloads-remove.
downloads-install = Instalar
downloads-remove = Eliminar
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } instalada
       *[other] { $count } instaladas
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Instalada, { $size }
downloads-line-from-file = Desde un archivo en tu { $device }, { $size }
downloads-line-update-first = { $size }, actualiza antes la app
downloads-restarts-note = Instalar y eliminar reinicia la app. Tus libros y posiciones no cambian.
downloads-checking = Buscando descargas…
downloads-empty-title = Aún sin descargas
downloads-empty-note = Aquí aparecerán fuentes y formas de palabras opcionales cuando haya disponibles.
downloads-update-first = Actualiza { -app-name } primero
downloads-update-first-note-place = Las descargas son de la versión más reciente, { $version }. Actualiza en Ajustes → General → Actualizaciones.
module-remove-title = ¿Eliminar { $name }?
module-remove-message = { -app-name } se reiniciará al Inicio para quitarlo. Sus { $size } de archivos se borrarán en la próxima actualización o descarga.
# A button: closes the question.
module-not-now = Ahora no
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }Descarga de { $download }, { $unpacked } instalado. { -app-name } se reiniciará al Inicio para instalarlo.
module-install-from-file-message = { $about }Se instala desde el archivo de { $size } en tu { $device }, sin descarga. { $unpacked } instalado. { -app-name } se reiniciará al Inicio.
module-fonts-reopen-note = { -app-name } debe volver a maquetar los libros. Puede que tarden más en abrirse la primera vez.
module-blocked-remove = Inicia { -app-name } normalmente para quitar descargas.
module-blocked-install = Inicia { -app-name } normalmente para instalar descargas.
# Headings over dictionaries to download.
get-dicts-heading-books = En los idiomas de tus libros
get-dicts-heading-others = Otros idiomas
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Instalado
get-dicts-state-update = Actualización
get-dicts-state-waiting = Esperando
get-dicts-state-preparing = Preparando…
get-dicts-state-unpacking = Desempaquetando…
get-dicts-state-installing = Instalando…
get-dicts-state-removing = Eliminando…
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Sinónimos de { $language }
get-dicts-licence = Licencia: { $licence }.
get-dicts-source = Origen: { $url }
get-dicts-search-placeholder = Idioma o diccionario
get-dicts-row-percent = { $percent }%
get-dicts-row-needs-newer = Requiere una versión más reciente de la app
# The download failed.
get-dicts-failed = Error
get-dicts-note-fetching = Obteniendo lista de diccionarios…
get-dicts-note-stale = Mostrando lista del { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = Eliminado { $name }
get-dicts-toast-ready = { $name } está listo
get-dicts-empty-search = Sin diccionarios coincidentes
get-dicts-empty = No hay diccionarios para mostrar
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, { $unpacked } en el { $device }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = { $unpacked } en el { $device }.
pack-panel-first = Es el primero de tu lista de diccionarios.
pack-panel-last = Es el último de tu lista de diccionarios.
pack-panel-place = Es el número { $place } de { $count } en tu lista de diccionarios.
pack-panel-off = Está apagado en tu lista de diccionarios.
pack-panel-charge = Es una descarga grande. Conecta antes el cargador.
# A button: downloads the dictionary. One short word.
pack-panel-get = Obtener
pack-sheet-needs-newer-verso = Requiere una versión más reciente de la app.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Actualizar
get-dicts-action-stop = Detener

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = lun
weekday-short-2 = mar
weekday-short-3 = mié
weekday-short-4 = jue
weekday-short-5 = vie
weekday-short-6 = sáb
weekday-short-7 = dom
weekday-long-1 = Lunes
weekday-long-2 = Martes
weekday-long-3 = Miércoles
weekday-long-4 = Jueves
weekday-long-5 = Viernes
weekday-long-6 = Sábado
weekday-long-7 = Domingo
stats-books-count =
    { $count ->
        [one] { $count } libro
       *[other] { $count } libros
    }
stats-books-empty-finished = Aún no has terminado ningún libro.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes }m
stats-compact-pages = { $pages }p
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Meta diaria
stats-days =
    { $count ->
        [one] { $count } día
       *[other] { $count } días
    }
stats-empty-note = Abre un libro y lee unas páginas. Aquí saldrán tu tiempo de lectura, rachas e historial.
stats-empty-title = Aún sin estadísticas
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = Todos
# A choice: only finished books are listed.
stats-filter-finished = Terminados
# The title of the page that lists only finished books.
stats-books-finished-title = Terminados
stats-finished-on = Terminado el { $date }
# What the goal counts: pages, or time.
stats-goal-kind-pages = Páginas
stats-goal-kind-time = Tiempo
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Meta cumplida
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } página
       *[other] { $formatted } páginas
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = Menos
stats-legend-more = Más
stats-no-time-logged = Sin tiempo registrado
stats-pages =
    { $count ->
        [one] { $formatted } página
       *[other] { $formatted } páginas
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } de { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Eliminado
# A button: deletes the statistics.
stats-reset = Restablecer
stats-reset-book-title = ¿Restablecer estadísticas?
stats-reset-book-message = Se eliminarán el tiempo de lectura, las páginas y las sesiones de { $title }. Se conservarán las fechas de finalización. Esta acción no se puede deshacer.
stats-reset-done = Estadísticas restablecidas
stats-reset-error = Error al restablecer estadísticas
stats-save-goal-error = No se pudo guardar la meta
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours }h
stats-short-hours-min = { $hours }h { $minutes }m
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = Histórico
stats-span-month = Mes
stats-span-week = Semana
stats-span-year = Año
stats-status-finished = Terminado
# A tab: the list of books.
stats-tab-books = Libros
# Between the thousands of a large number: 1,204.
stats-thousands-sep = .
stats-title = Estadísticas de lectura
# Less than a minute, in the shortest form.
stats-under-min-short = <1m
# In place of a book’s title.
stats-untitled = Sin título
# Nothing was read.
stats-zero-mins = 0 min
# The titles of a week and a year; a month’s is its name.
stats-week-this = Esta semana
stats-week-last = Semana pasada
stats-weeks-ago =
    { $count ->
        [one] Hace { $count } semana
       *[other] Hace { $count } semanas
    }
stats-year-this = Este año
stats-year-last = Año pasado
stats-years-ago =
    { $count ->
        [one] Hace { $count } año
       *[other] Hace { $count } años
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 } – { $d2 } { $month }
stats-week-dates-months = { $d1 } { $m1 } – { $d2 } { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = { $time } esta semana.
stats-week-now-part =
    { $time } esta semana, sobre todo { $part ->
        [morning] por la mañana
        [afternoon] por la tarde
        [evening] al atardecer
       *[night] por la noche
    }.
stats-week-now-book = { $time } esta semana, sobre todo con { $book }.
stats-week-now-part-book =
    { $time } esta semana, sobre todo { $part ->
        [morning] por la mañana
        [afternoon] por la tarde
        [evening] al atardecer
       *[night] por la noche
    } con { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, sobre todo { $part ->
        [morning] por la mañana
        [afternoon] por la tarde
        [evening] al atardecer
       *[night] por la noche
    }.
stats-week-past-book = { $time }, sobre todo con { $book }.
stats-week-past-part-book =
    { $time }, sobre todo { $part ->
        [morning] por la mañana
        [afternoon] por la tarde
        [evening] al atardecer
       *[night] por la noche
    } con { $book }.
stats-week-nothing = Sin lecturas esta semana.
stats-week-nothing-past = Sin lecturas esa semana.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } día seguido
       *[other] { $count } días seguidos
    }
# Under a day’s bar.
stats-today = Hoy
# Over a month: "22 days, 8 in a row". $days is stats-days.
stats-month-line =
    { $days }, { $streak ->
        [one] { $streak } seguido
       *[other] { $streak } seguidos
    }
# After a large number.
stats-total-hours =
    { $count ->
        [one] hora
       *[other] horas
    }
stats-total-minutes =
    { $count ->
        [one] minuto
       *[other] minutos
    }
stats-year-finished =
    { $count ->
        [one] { $count } libro terminado
       *[other] { $count } libros terminados
    }
# When the statistics begin. $month is "March 2025".
stats-since = Desde: { $month }
# The years before the ones listed.
stats-before-year = Antes de { $year }
# Read while the clock was ahead, in more than one later year.
stats-after-year = Después de { $year }
stats-when-title = Cuándo lees
# Parts of the day, under a chart.
stats-part-morning = Mañana
stats-part-afternoon = Tarde
stats-part-evening = Atardecer
stats-part-night = Noche
# $weekday is the full name of a day of the week.
stats-habit-morning = { $weekday } por la mañana, sobre todo
stats-habit-afternoon = { $weekday } por la tarde, sobre todo
stats-habit-evening = { $weekday } al atardecer, sobre todo
stats-habit-night = { $weekday } por la noche, sobre todo
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = al día
stats-longest-day = día más largo
stats-most-in-a-row =
    { $count ->
        [one] día seguido
       *[other] días seguidos
    }
stats-books-finished =
    { $count ->
        [one] terminado
       *[other] terminados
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
stats-book-read = de lectura
stats-book-days =
    { $count ->
        [one] día
       *[other] días
    }
stats-book-pages =
    { $count ->
        [one] página
       *[other] páginas
    }
# Under a number: words read in a minute.
stats-book-pace = palabras/min
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Meta diaria
# Little room: not longer than the English.
stats-goal-note = Qué cuenta y cuánto
# In place of the daily goal: there is none.
stats-goal-off = Apagado

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = Añadido «{ $title }».
web-book-added-as = Añadido «{ $title }» (guardado como { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = terminado
web-book-done-rereading = terminado · releyendo { $percent }%
web-book-download-title = Descargar { $name }
web-book-finished-title = Terminado el { $date }
web-book-gave-up = abandonado
web-book-gave-up-progress = abandonado · { $percent }%
web-book-invalid-header = { $name }: No es un archivo { $format } válido. Usa la pestaña Archivos para otros archivos.
web-book-new = sin empezar
web-book-not-supported = { $name }: aquí solo se pueden añadir libros EPUB, PDF, FB2, MOBI, KFX, cómics (CBZ, CBT), Markdown y texto (TXT). Usa la pestaña Archivos para otros archivos.
# In place of a file’s name in web-book-download-title.
web-book-word = libro
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Suelta libros aquí o
web-books-empty = Aún no hay libros en la biblioteca.
web-books-formats = Admite .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown y .txt.
# A heading over books that aren’t in any folder.
web-books-group-loose = Libros sueltos
web-books-group-root-loose = { $root } (sueltos)
web-books-group-store-books = Libros de tienda
web-books-readonly-back = Los libros son de solo lectura hasta que la app se reinicie, porque has cambiado datos de la app en Archivos. Toca Atrás en el { $device } y luego Reiniciar.
web-books-search-empty = Ningún libro coincide con «{ $query }».
web-cancel = Cancelar
web-catalog-add = Añadir catálogo
web-catalog-address = Dirección
web-catalog-confirm-delete = Esto elimina el catálogo de { -app-name }. Los libros descargados siguen en la biblioteca.
web-catalog-delete-failed = No se pudo eliminar el catálogo.
web-catalog-edit = Editar { $name }
web-catalog-empty = Sin catálogos aún. Añade uno para descargar libros por Wi-Fi en este { $device }.
web-catalog-http-hint = Catálogo sin cifrar: tus datos pueden verse en la red.
web-catalog-name = Nombre
web-catalog-password = Contraseña
web-catalog-password-hint = La contraseña no vuelve a mostrarse: déjala vacía para conservarla. Página sin cifrar; úsala solo en una red de confianza.
web-catalog-password-placeholder = Guardada (dejar vacía para mantener)
# A field: what kind of catalog it is.
web-catalog-preset = Preajuste
web-catalog-readonly-back = Los catálogos son de solo lectura hasta que la app se reinicie, porque has cambiado datos de la app en Archivos. Toca Atrás en el { $device } y luego Reiniciar.
web-catalog-remove = Eliminar
web-catalog-save = Añadir catálogo
web-catalog-save-edited = Catálogo guardado.
web-catalog-save-failed = No se pudo guardar el catálogo.
web-catalog-saved = Añadido «{ $name }».
web-catalog-username = Usuario
web-choose-dest-first = Elige antes una carpeta de destino.
web-choose-files = Elegir archivos
web-close = Cerrar
web-confirm-delete-all-title = ¿Eliminar todo en «{ $name }»?
web-confirm-delete-book = Esto elimina el archivo del libro y tu progreso del { $device }.
web-confirm-delete-dict = Esto elimina el diccionario y su caché de índices de la carpeta de { -app-name }.
web-confirm-delete-file = Esto elimina el archivo del { $device }.
web-confirm-delete-folder-fallback = Esto elimina la carpeta y todo su contenido.
web-confirm-delete-koreader = Se borrarán KOReader y todos sus ajustes, progreso y resaltados. No se puede deshacer.
web-confirm-delete-library = Es o contiene una carpeta de biblioteca: se borrarán todos sus libros y progreso. No se puede deshacer.
web-confirm-delete-link = Esto elimina el enlace del { $device } (el destino no se borra).
web-confirm-delete-shot = Esto elimina la captura del { $device }.
web-confirm-delete-title = ¿Eliminar «{ $name }»?
web-create = Crear
web-deepl-key-hint = Las claves gratuitas (hasta 500.000 caracteres/mes en deepl.com) acaban en :fx; las Pro se detectan solas. Los idiomas sin soporte usan Google Translate. Tu clave se guarda solo en este { $device } y no sale en informes. Página sin cifrar: pégala solo en una red de confianza.
web-deepl-key-label = Clave API de DeepL
web-deepl-key-placeholder = Pega tu clave API de DeepL (las gratuitas acaban en :fx)
web-deepl-key-removed = Clave API de DeepL eliminada.
web-deepl-key-saved = Clave guardada y cambiado a DeepL.
web-deepl-paste-first = Pega antes una clave API de DeepL.
web-deepl-remove = Eliminar clave
web-deepl-save = Guardar clave
web-deepl-saved-badge = ✓ Guardada
web-delete = Eliminar
web-delete-book-failed = No se pudo eliminar el libro.
web-delete-dict-failed = No se pudo eliminar el diccionario.
web-delete-everything = Eliminar todo
web-delete-failed = No se pudo eliminar.
web-delete-label = Eliminar { $name }
web-delete-shot-failed = No se pudo eliminar la captura.
web-deleted-item = Eliminado «{ $name }».
web-dict-fallback-name = diccionario
web-dict-incomplete = Faltan archivos del diccionario.
web-dict-installed = Instalado { $name }.
web-dict-start-failed = Error al iniciar subida de diccionario.
web-dict-unpacking = desempaquetando…
web-dict-unsupported-archive = { $name }: archivo comprimido no admitido. Descomprímelo antes o usa .zip, .tar.gz o .tar.bz2.
web-dict-unsupported-file = { $name }: envía un .zip, .tar.gz, .tar.bz2 o archivos StarDict sueltos. Usa Archivos para el resto.
web-dict-upload-cancelled = Subida de diccionario cancelada.
web-dict-upload-incomplete = La subida del diccionario no terminó. Reinténtalo.
web-dict-words =
    { $count ->
        [one] { $formatted } palabra
       *[other] { $formatted } palabras
    }
# Before the button web-choose-files.
web-dicts-drop = Suelta aquí un paquete StarDict o archivos sueltos, o
web-dicts-empty = Aún no hay diccionarios instalados.
web-dicts-formats = Admite .zip, .tar.gz, .tar.bz2 o archivos .ifo/.idx/.dict/.syn sueltos.
web-dicts-installed =
    { $count ->
        [one] { $count } diccionario instalado
       *[other] { $count } diccionarios instalados
    }
web-dismiss = Cerrar
web-download = Descargar
web-download-all-zip = Descargar todo (.zip)
web-download-label = Descargar { $name }
web-enter-name = Introduce un nombre.
# Before the button web-choose-files.
web-files-drop = Suelta archivos aquí o
web-files-files-count =
    { $count ->
        [one] { $count } archivo
       *[other] { $count } archivos
    }
web-files-folders-count =
    { $count ->
        [one] { $count } carpeta
       *[other] { $count } carpetas
    }
web-files-locked-place = Solo lectura: la app o el jailbreak necesitan que siga tal como está. Para cambiarlo, activa el modo desarrollador: en el { $device }, toca cinco veces la línea de la versión en Ajustes → General → Actualizaciones.
web-files-locked-system = Solo lectura, incluso en modo de desarrollador: el sistema del { $device } necesita que se mantenga tal como está.
web-files-live-note-back = Los cambios hechos aquí se aplican al reiniciar la app: toca Atrás en el { $device } y luego Reiniciar. Hasta entonces, la pestaña Libros es de solo lectura.
web-restart-first-back = Reinicia antes la app para aplicar tus cambios: toca Atrás en el { $device }.
web-files-protected = Puedes abrir esta carpeta y añadir archivos, pero no cambiarle el nombre, moverla ni eliminarla. { -app-name } o el { $device } necesitan que siga donde está.
web-files-show-hidden = Mostrar archivos ocultos
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Libros
web-files-shortcut-fonts = Fuentes
web-files-shortcut-dictionaries = Diccionarios
web-files-shortcut-exports = Exportaciones
web-files-shortcut-screenshots = Capturas
web-files-shortcut-sleep = Imágenes de reposo
web-files-shortcut-reports = Informes
web-files-shortcut-everything = Todo
web-folder-create-failed = No se pudo crear la carpeta.
web-folder-created = Carpeta «{ $name }» creada.
web-folder-empty = Esta carpeta está vacía.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Esta carpeta contiene { $files } y { $folders } ({ $size }). Se borrará todo su contenido.
web-folder-holds-more = Esta carpeta contiene más de { $files } y { $folders } ({ $size }). Se borrará todo su contenido.
web-folder-name-placeholder = Nombre de carpeta
web-folder-open-failed = No se pudo abrir esa carpeta.
web-folder-readonly = Esta carpeta es de solo lectura.
web-footer-fork = Un fork de { -original-name }
web-footer-source = Código fuente (AGPLv3)
web-gone-body = Abre de nuevo Transferencia Wi-Fi en el { $device } y recarga esta página.
web-gone-title = La transferencia Wi-Fi se ha detenido
web-hl-all = Todos los resaltados
web-hl-all-error = No se pudieron cargar los resaltados.
web-hl-all-filter-empty = Ningún resaltado coincide con estos filtros.
web-hl-all-results =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
web-hl-all-search-label = Buscar en todos los resaltados
web-hl-all-search-placeholder = Buscar en todos los resaltados…
web-hl-books-count =
    { $count ->
        [one] { $count } libro con resaltados
       *[other] { $count } libros con resaltados
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } marcador
       *[other] { $count } marcadores
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = Por libro
# Filters over the list: only these show.
web-hl-chip-bookmarks = Marcadores
web-hl-chip-notes = Notas
web-hl-color-blue = Azul
web-hl-color-green = Verde
web-hl-color-orange = Naranja
web-hl-color-pink = Rosa
web-hl-color-yellow = Amarillo
web-hl-count =
    { $count ->
        [one] { $count } resaltado
       *[other] { $count } resaltados
    }
# A button: copies the text.
web-hl-copy = Copiar
# On the same button, for a moment.
web-hl-copied = Copiado
web-hl-download-label = Descargar resaltados de { $name }
web-hl-download-title = Descargar resaltados en Markdown
web-hl-empty = Aún no hay resaltados.
web-hl-filter-label = Filtrar resaltados
web-hl-notes-count =
    { $count ->
        [one] { $count } nota
       *[other] { $count } notas
    }
web-hl-preview-bookmark = Marcador
web-hl-preview-error = No se pudieron cargar los resaltados de este libro.
web-hl-preview-label = Vista previa de resaltados de { $name }
web-hl-preview-loading = Cargando resaltados…
web-hl-preview-note = Nota
web-hl-preview-search-empty = Ningún resaltado coincide con «{ $query }».
web-hl-preview-search-label = Buscar en los resaltados de este libro
web-hl-preview-search-placeholder = Buscar resaltados…
web-hl-preview-title = Vista previa de resaltados
web-hl-preview-untitled = Sin título
web-hl-preview-untitled-chapter = Capítulo sin título
web-hl-search-empty = Ningún libro resaltado coincide con «{ $query }».
web-hl-show-more =
    { $count ->
        [one] Mostrar más (restante: { $count })
       *[other] Mostrar más (restantes: { $count })
    }
web-hl-style-highlight = Resaltar
web-hl-style-strikethrough = Tachar
web-hl-style-underline = Subrayar
web-hl-view-label = Vista de resaltados
web-kept-existing = Se conservó el archivo existente: { $name }.
web-loading = Cargando…
web-login-busy = Espera un momento y reintenta.
web-login-locked-back = Demasiados códigos erróneos. El acceso está bloqueado: en el { $device }, toca Atrás y vuelve a abrir Transferencia Wi-Fi para obtener otro código.
web-login-new-code = Demasiados intentos. El { $device } muestra ahora un nuevo código.
web-login-wrong = Ese código no funciona. Revisa el código en el { $device }.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
       *[other] { $count } más en cola
    }
web-move = Mover
web-move-confirm-title = ¿Mover «{ $name }»?
web-move-dialog-title = Mover «{ $name }»
web-move-failed = No se pudo mover.
web-move-here = Mover aquí
web-move-label = Mover { $name }
web-needs-documents-move = El { $device } guarda sus libros en «documents»: si la mueves, el inicio del { $device } no los verá.
web-needs-documents-rename = El { $device } guarda sus libros en «documents»: si la renombras, el inicio del { $device } no los verá.
web-needs-koreader-move = KOReader necesita esta carpeta: si la mueves, KOReader no arrancará.
web-needs-koreader-rename = KOReader necesita esta carpeta: si la renombras, KOReader no arrancará.
web-needs-library-move-place = Es o contiene una carpeta de biblioteca: si la mueves, sus libros no se mostrarán hasta que añadas la nueva ubicación en Ajustes → Biblioteca → Carpetas de libros.
web-needs-library-rename-place = Es o contiene una carpeta de biblioteca: si la renombras, sus libros no se mostrarán hasta que añadas la nueva ubicación en Ajustes → Biblioteca → Carpetas de libros.
# A button.
web-new-folder-btn = + Nueva carpeta
web-new-folder-label = Nombre de la nueva carpeta
web-new-name-label = Nuevo nombre
web-no-folders-here = Aquí no hay carpetas.
web-ok = Aceptar
web-provider-google = Google Translate
web-rename = Renombrar
web-rename-confirm-title = ¿Renombrar «{ $name }»?
web-rename-dialog-title = Renombrar «{ $name }»
web-rename-failed = No se pudo renombrar.
web-rename-label = Renombrar { $name }
web-replace = Reemplazar
web-replace-body = Ya existe un archivo con este nombre en esta carpeta.
web-replace-title = ¿Reemplazar «{ $name }»?
web-save = Guardar
# Before the choice of a folder.
web-save-to = Guardar en:
web-search-books-label = Buscar libros
web-search-books-placeholder = Buscar libros…
web-search-highlighted-label = Buscar libros resaltados
web-settings-catalogs = Catálogos
web-settings-sync = Sincronizar
web-settings-translation = Traducción
web-shot-close = Cerrar vista previa
web-shot-next = Captura siguiente
web-shot-prev = Captura anterior
web-shot-view = Ver { $name }
web-shot-viewer-label = Vista previa — usa flechas izquierda y derecha para navegar, Escape para cerrar
web-shots-count =
    { $count ->
        [one] { $count } captura
       *[other] { $count } capturas
    }
web-shots-none = Aún no hay capturas. En el { $device }, toca el icono Captura en los ajustes rápidos. La imagen se toma 5 segundos después.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Más recientes
web-shots-oldest = Más antiguas
web-shots-sort-label = Ordenar capturas
# A field for the number the device shows.
web-signin-code-label = Código
web-signin-connect = Conectar
web-signin-prompt = Introduce el código mostrado en tu { $device }.
web-signin-warning = Esta página no está cifrada: usa Transferencia Wi-Fi solo en redes de confianza.
web-size-b = { $value } B
web-size-gb = { $value } GB
web-size-kb = { $value } KB
web-size-mb = { $value } MB
web-status-battery = { $percent }% de batería
web-status-battery-charging = { $percent }% de batería, cargando
# At the top of the page: how much storage is free.
web-status-free = { $size } libres
web-sync-address = Dirección del servidor
web-sync-address-needs-password = Vuelve a introducir la contraseña para el nuevo servidor.
web-sync-enter-password = Introduce antes la contraseña.
web-sync-http-hint = Servidor sin cifrar: tus datos y posiciones pueden verse en la red.
web-sync-koreader-hint = El servidor público de KOReader está elegido en el { $device }, así que esta dirección no se usa.
web-sync-crosspoint-hint = El servidor de CrossPoint Sync está elegido en el { $device }, así que esta dirección no se usa.
web-sync-readest-hint-place = La sesión de Readest se inicia en el { $device }: Ajustes → Sincronizar → Móvil y otros lectores.
web-sync-readest-signed-in-hint-place = Sesión iniciada en Readest. La sesión de Readest se inicia en el { $device }: Ajustes → Sincronizar → Móvil y otros lectores; ciérrala también allí.
web-sync-login = Acceso de sincronización
web-sync-mode-off-place = La sincronización de progreso está apagada. Enciéndela y elige el servidor en el { $device }: Ajustes → Sincronizar → Móvil y otros lectores.
web-sync-mode-on-place = Enciende o apaga la sincronización y elige el servidor en el { $device }: Ajustes → Sincronizar → Móvil y otros lectores.
web-sync-password = Contraseña
web-sync-password-hint = Solo se guarda un resumen criptográfico en este { $device } y no vuelve a mostrarse: déjala vacía para mantenerla. Página sin cifrar; úsala solo en una red de confianza.
web-sync-password-placeholder = Guardada (dejar vacía para mantener)
web-sync-readonly-back = Los ajustes de sincronización son de solo lectura hasta que la app se reinicie, porque has cambiado datos de la app en Archivos. Toca Atrás en el { $device } y luego Reiniciar.
web-sync-save-failed = No se pudieron guardar los ajustes de sincr.
sync-web-address-too-long = La dirección es demasiado larga.
sync-web-address-spaces = La dirección no puede tener espacios.
sync-web-address-scheme = Empieza la dirección con https:// o http://.
sync-web-address-needs-password = Vuelve a introducir la contraseña para el nuevo servidor.
sync-web-invalid-username = Usuario no válido.
sync-web-password-empty = Introduce una contraseña.
sync-web-password-too-long = La contraseña es demasiado larga.
web-sync-saved = Acceso guardado. Toca Probar conexión en el { $device } para verificarlo.
web-sync-username = Usuario
# Tabs of the page.
web-tab-books = Libros
web-tab-dictionaries = Diccionarios
web-tab-files = Archivos
web-tab-highlights = Resaltados
web-tab-screenshots = Capturas
web-tab-settings = Ajustes
web-translate-hint-deepl = DeepL ({ $tier }) activo para idiomas admitidos; el resto usa Google Translate.
web-translate-hint-deepl-no-key = DeepL seleccionado, pero sin clave API: se usa Google Translate hasta que pegues una abajo.
web-translate-hint-google = Google Translate activo. Funciona de serie sin clave API.
web-translate-readonly-back = Los ajustes de traducción son de solo lectura hasta que la app se reinicie, porque has cambiado datos de la app en Archivos. Toca Atrás en el { $device } y luego Reiniciar.
web-translate-save-failed = No se pudieron guardar los ajustes de traducción.
web-translate-switched-deepl = Cambiado a DeepL.
web-translate-switched-google = Cambiado a Google Translate.
web-translation-provider = Proveedor de traducción
web-upload-cancelled = Cancelado { $name }.
web-upload-failed-status = Falló la subida ({ $status }).
web-upload-incomplete = { $name }: la subida no terminó. Reinténtalo.
web-uploaded-file = Subido { $name }.
# The name of the file follows it.
web-uploading = Subiendo

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Texto
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Fuente
text-sheet-word-spacing = Espacio entre palabras
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Libro
text-sheet-align-left = Izquierda
text-sheet-align-justify = Justificado
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Libro
text-sheet-para-indent = Sangría
text-sheet-para-spaced = Espaciado
text-sheet-para-both = Ambos
# A size of letters, in points.
text-sheet-pt = { $value } pt
# The font that is in the book.
font-publisher = Fuente de la editorial
# In place of the list of fonts.
font-loading = Cargando fuentes…
font-more = Más fuentes…
# Shows the next fonts in the same panel.
font-more-shown = Más fuentes
font-get-more = Obtener más fuentes
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] Queda { $count } pág. en el capítulo
       *[other] Quedan { $count } pág. en el capítulo
    }
reading-bar-chapter-last-page = Última página del capítulo
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } de { $total }, { $left }
reading-bar-chapter-count = { $number } de { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Página { $page }
reading-bar-of-pages = de { $total }
# The time left in the book.
reading-bar-time-left = Quedan { $time }
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Índice
reader-menu-notes = Notas
reader-menu-view = Vista
reader-menu-layout = Diseño
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Grosor
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Tamaño
# Line spacing.
text-panel-line-spacing = Interlínea
text-panel-paragraphs = Párrafos
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Separación
text-panel-lines = Líneas
text-panel-hyphens = Guiones
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Conservar del libro
text-panel-keep-margins = Márgenes
# Line spacing.
text-panel-keep-spacing = Interlínea
text-panel-keep-styles = Estilos
layout-panel-one-more-line = Una línea más
layout-panel-progress-line = Línea de progreso
layout-panel-margins = Márgenes, mm
layout-panel-reset-margins = Restablecer márgenes
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Capítulo
layout-part-book = Libro
layout-part-kindle = Kindle
layout-part-title = Título
layout-part-title-pages-left = Título, pág. restantes
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] queda { $count }
       *[other] quedan { $count }
    }
layout-part-pages-left = Páginas restantes
layout-part-page = Página
layout-part-time-left = Tiempo restante
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 h
layout-part-12-hours = 12 h
# The value under "Nothing".
layout-part-empty = vacío
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Barra superior
layout-bar-bottom = Barra inferior
# The free space beside, over and under the text. One word.
layout-margin-side = Lateral
layout-margin-top = Superior
layout-margin-bottom = Inferior
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = No
layout-progress-top = Arriba
layout-progress-bottom = Abajo
# A tile: this part of the bar stays empty.
layout-picker-nothing = Nada
# A switch: small marks on the progress line.
layout-chapter-marks = Marcas de capítulo
layout-chapter-marks-note = Inicio de cada capítulo.
layout-two-pages = Dos páginas en horizontal
# While it works, here and in reader-laying-out.
reader-opening-book = Abriendo libro
reader-laying-out = Maquetando…
# In place of the title of a book that has none.
reader-book-fallback = Libro
reader-save-place-error = No se pudo guardar tu posición
reader-save-text-error = No se pudieron guardar los ajustes de texto
reader-open-picture-error = No se pudo abrir esta imagen
reader-no-panels-found = No hay viñetas en esta página
reader-select-text-error = No se pudo seleccionar el texto
reader-highlight-style-error = No se pudo recordar el estilo de resaltado
reader-save-dict-set-error = No se pudo guardar el conjunto de diccionarios para este libro
reader-save-wiki-lang-error = No se pudo guardar el idioma de Wikipedia
reader-save-translate-lang-error = No se pudo guardar el idioma de traducción
reader-save-translate-service-error = No se pudo guardar el servicio de traducción
reader-save-card-size-error = No se pudo guardar el tamaño de ficha
# A tile that goes back to the place left before.
reader-way-back = Volver
# On a tile that goes back there, beside an arrow.
reader-way-page = Página { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Página entera
# A place another device sent. $device is its name.
reader-way-device = { $device }: página { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $time }, en { $days } { $days ->
        [one] día
       *[other] días
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Inicio
end-next-in-folder = Siguiente en la carpeta
end-finished = Terminado
offer-lost = No se halló tu posición de KOReader. Abierto al inicio.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Otro dispositivo
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } va delante
offer-is-behind = { $device } va detrás
offer-amazon-ahead = El lector de Amazon va delante
offer-amazon-behind = El lector de Amazon va detrás
# A device whose name isn’t known, here and below.
offer-other-ahead = Otro dispositivo va delante
offer-other-behind = Otro dispositivo va detrás
# The place on the other device.
offer-page = Página { $page }, { $percent }%
# The two answers: open that page, or not.
offer-go-there = Ir allí
offer-stay-here = Quedarse aquí
# The buttons under a picture shown full screen.
image-smaller = Reducir
# The whole picture shows. The button is white then.
image-fit = Ajustar
# Under "2×": back to the whole picture.
image-fit-again = Reajustar
image-bigger = Ampliar
# A quarter turn.
image-turn = Girar
# Cuts the empty edges off.
image-trim = Recortar
bookmark-remove-question = ¿Quitar el marcador?
# $note is the first words of it.
bookmark-remove-note = También se quita su nota: «{ $note }»
bookmark-remove-several = ¿Quitar los marcadores de esta página?
bookmark-remove-several-note = También se quita lo anotado: «{ $note }»
bookmark-remove-action = Quitar
highlight-remove-question = ¿Quitar el resaltado?
# $note is the first words of it.
highlight-remove-note = También se quita su nota: «{ $note }»
# The title of the page that searches in a book.
search-page-title = Buscar
search-placeholder = Palabra o frase
# A button: back to the list of what was found.
search-results = Lista
# A button on the bar over the page: end the search and keep reading here.
search-stay = Seguir aquí
search-counter = { $current } de { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = No se pudo buscar en este libro
search-nothing-line = Prueba con otra palabra o con menos letras.
search-searching = Buscando… { $percent }%
search-found-so-far =
    { $count ->
        [one] { $count } resultado, { $percent }%
       *[other] { $count } resultados, { $percent }%
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
search-first-matches =
    { $count ->
        [one] Primera { $count } coincidencia
       *[other] Primeras { $count } coincidencias
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Notas
# The title of the page to write a note on.
notes-note-title = Nota
notes-bookmark-label = Marcador
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Resaltar
bookmark-not-ready = Los marcadores aún no están listos. Reintenta en un momento.
notes-not-ready = Los resaltados aún no pueden guardarse. Reintenta luego.
notes-highlight-missing = Este resaltado ya no está aquí.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Todo
notes-filter-highlights = Resaltados
notes-filter-bookmarks = Marcadores
# Buttons, here and in notes-export.
notes-import = Importar
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Mostrar
notes-export = Exportar
notes-exporting = Exportando…
notes-exported-to = Exportado a { $path }
notes-export-error = No se pudo exportar: { $error }
notes-open-page = Abrir la página { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Quitar
notes-add-note = Añadir nota
notes-edit-note = Editar nota
notes-delete-note = Borrar nota
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = ¿Conservar lo escrito?
notes-leave-it = Descartar
# A button: changes where the highlight starts and ends.
notes-adjust = Ajustar
notes-retry-saving = Reintentar guardado
notes-koreader-path-placeholder = Ruta de metadatos de KOReader
notes-write-placeholder = Escribe una nota
# In place of a page’s number, while it is looked for.
notes-locating = Localizando…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Sin resolver
notes-unresolved-count =
    { $count ->
        [one] { $count } nota no se encuentra en el libro
       *[other] { $count } notas no se encuentran en el libro
    }
notes-blank-page = Página sin texto
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (libro { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Tachar
notes-no-highlights-in-color = Sin resaltados de este color
notes-empty-highlights = Aún sin resaltados
notes-empty-bookmarks = Aún sin marcadores
notes-empty-title = Aún sin notas
notes-empty-hint = Mantén pulsada una palabra y arrastra para resaltar. Toca la esquina superior derecha para marcar la página.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Mantén pulsada una palabra y arrastra para resaltar. Elige Marcador en el menú para marcar una página.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Toca la esquina superior derecha de una página para marcarla.
notes-empty-bookmark-hint-menu = Elige Marcador en el menú para marcar una página.
notes-loading = Cargando notas…
notes-load-error = No se pudieron cargar los resaltados: { $error }
# Short messages, here and in notes-removed.
notes-saved = Guardado
notes-removed = Quitado
notes-saved-after-retry = Guardado tras reintentar
notes-save-error = No se pudieron guardar resaltados y notas: { $error }
notes-bookmark-error = No se pudo marcar la página: { $error }
notes-limit-note =
    { $limit ->
        [one] Una nota admite hasta { $limit } carácter.
       *[other] Una nota admite hasta { $limit } caracteres.
    }
notes-import-validating = Leyendo y validando…
notes-import-error =
    No se pudo previsualizar la importación: { $error }

    Previsualiza de nuevo para seguir.
notes-import-nothing = Sin notas de KOReader para este libro.
notes-import-path-changed = La ruta cambió. Previsualiza el nuevo archivo para ver su contenido.
notes-import-choose-file = Elige un archivo metadata.epub.lua y previsualiza la importación.
notes-import-confirm = Confirmar importación
notes-import-preview = Previsualizar importación
notes-import-text-changed = Cambió el diseño del texto. Previsualiza de nuevo.
notes-import-highlights-changed = Cambiaron los resaltados. Previsualiza de nuevo.
notes-import-summary =
    Nuevo: { $highlights ->
        [one] { $highlights } resaltado
       *[other] { $highlights } resaltados
    }, { $bookmarks ->
        [one] { $bookmarks } marcador
       *[other] { $bookmarks } marcadores
    } · ya importados: { $duplicates } · sin resolver: { $unresolved } · no admitidos: { $unsupported }
notes-import-unresolved-highlights = Los resaltados sin resolver se importan sin página.
notes-import-unresolved-bookmarks = Los marcadores sin resolver se omiten.
notes-import-one-way = Solo importa; no toca KOReader.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Anterior
extend-page-on = Siguiente
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Arrastra un extremo o pasa la página
# Buttons that end the selection, here and to extend-cancel.
extend-done = Hecho
extend-save = Guardar
extend-cancel = Cancelar

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Eliminar
# In place of an author’s name.
book-author-unknown = Autor desconocido
book-details-amazon = Se abre en el lector de Amazon.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Autor
book-fact-days-read = Días leídos
book-fact-file = Archivo
book-fact-first-read = Primera lectura
book-fact-format = Formato
book-fact-language = Idioma
book-fact-metadata-error = Error de metadatos
# How fast the book is read.
book-fact-pace = Ritmo
book-fact-pace-value = { $pace } palabras/min
book-fact-pages-read = Páginas leídas
book-fact-series = Serie
# Reading, finished and so on.
book-fact-status = Estado
book-fact-status-pinned = { $status } (fijado en Inicio)
book-fact-status-removed = { $status } (quitado de Inicio)
book-fact-time-read = Tiempo leído
book-fact-title = Título
book-stats-heading = Estadísticas de lectura
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Terminado
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = releyendo { $percent }%
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Añadido: { $when }
# A button at the bottom of Home.
home-card-library = Biblioteca
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Estadísticas
home-catalogs-line = Descargar libros de tus catálogos
home-choose-folders = Elegir carpetas
home-choose-folders-line = Si tus libros ya están en este { $device }
home-empty-formats = Se pueden leer EPUB, PDF, FB2, MOBI, AZW3, KFX, cómics, Markdown y archivos de texto.
home-empty-line = Aquí estarán tus libros
home-empty-title = Aún sin libros
home-folder-missing = { -app-name } no halla tu carpeta de biblioteca. Pudo renombrarse, moverse o borrarse.
home-looking-line = Aparecerán aquí
home-looking-note = Con muchos libros puede tardar unos minutos.
home-looking-title = Buscando libros
home-open-library-prompt = Abre un libro de la Biblioteca para empezar a leer
home-page-of = Página { $page } de { $pages }
home-send-books = Enviar libros por Wi-Fi
home-send-books-line = Desde un móvil o un ordenador
# Beside the cover of a book that isn’t started.
home-start-reading = Empezar a leer
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = Quedan { $time }
# The name of the page Home, on the bar at the bottom.
home-title = Inicio
# A book of a series, on Home.
home-volume = Volumen { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Terminado
nav-goal-min = { $done } de { $goal } min
nav-goal-pages =
    { $count ->
        [one] { $done } de { $goal } página
       *[other] { $done } de { $goal } páginas
    }
# A button while selecting books and folders: selects all of them.
library-action-all = Todo
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Eliminar
library-action-details = Detalles
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Terminado
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Abandonado
library-action-move = Mover
library-action-open = Abrir
library-action-select = Seleccionar
library-action-synopsis = Sinopsis
# A button: to the page before.
library-back = Atrás
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Explorar por
library-browse-files = Carpetas y archivos
library-browse-show = Mostrar
library-browse-sort = Ordenar
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Conservar ambos
library-count-finished =
    { $count ->
        [one] { $count } terminado
       *[other] { $count } terminados
    }
library-count-items =
    { $count ->
        [one] 1 elemento
       *[other] { $count } elementos
    }
library-count-other-files =
    { $count ->
        [one] 1 otro archivo
       *[other] { $count } otros archivos
    }
# While the contents of a folder are counted.
library-counting = Contando…
library-delete-book-error = No se pudo eliminar el libro: { $error }
library-delete-book-text = El libro se borrará de este { $device }, junto con tu posición en él.
library-delete-folder-books =
    { $count ->
        [one] La carpeta y el libro que contiene se borrarán de este { $device }, junto con tu posición en él.
       *[other] La carpeta y los { $count } libros que contiene se borrarán de este { $device }, junto con tu posición en cada uno.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = La carpeta y todo su contenido se borrarán de este { $device }: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] La carpeta está vacía. Se borrará de este { $device }.
        [1] La carpeta y la carpeta vacía que contiene se borrarán de este { $device }.
       *[other] La carpeta y las { $count } carpetas vacías que contiene se borrarán de este { $device }.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Eliminados antes de detenerse: { $books }.
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = También contiene: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] Se borrará de este { $device }: { $items }.
        [1] Se borrará de este { $device }, junto con tu posición en el libro: { $items }.
       *[other] Se borrará de este { $device }, junto con tu posición en cada libro: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] ¿Eliminar { $count } elemento?
       *[other] ¿Eliminar { $count } elementos?
    }
library-delete-title = ¿Eliminar «{ $name }»?
library-deleted-book-keep-sidecar = Eliminado «{ $name }», pero no se pudieron borrar sus datos KOReader
# $items is library-count-items: “3 items”.
library-deleted-items = Eliminado: { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = Eliminado: { $items } (conservados datos KOReader de { $books })
library-deleted-name = Eliminado «{ $name }»
# While it works, here and in the other short texts with “…”.
library-deleting = Eliminando…
library-empty-folder = Esta carpeta está vacía
library-empty-folder-line = Para mover un libro aquí, mantenlo pulsado en la biblioteca y elige Mover.
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = Sin géneros. Vienen de las etiquetas del libro: temas EPUB, calibre o Markdown.
library-empty-group = Este grupo está vacío
library-empty-series = Sin series. Vienen de los metadatos EPUB, FB2 y calibre.
library-finding-books = Buscando libros
library-finish-body =
    { $count ->
        [one] El libro sin terminar se marcará como terminado. Tu posición en él se conserva.
       *[other] Los { $count } libros sin terminar se marcarán como terminados. Tu posición en cada uno se conserva.
    }
library-finish-body-uncounted = Los libros sin terminar se marcarán como terminados. Tu posición en cada uno se conserva.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] ¿Dar por terminado { $count } elemento?
       *[other] ¿Dar por terminados { $count } elementos?
    }
library-finish-title = ¿Dar por terminado «{ $name }»?
# The answer that does it, under library-finish-title.
library-finish-answer = Terminado
library-finished-of = Terminados: { $finished } de { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = Carpeta creada
library-folder-renamed = Carpeta renombrada
# What became of a book: stopped reading without finishing it.
library-gave-up = Abandonado
library-go-to-a-letter = Ir a una letra
library-go-to-a-page = Ir a una página
# Under the name of a held book: where it is.
library-held-in = En { $place }
# Under Delete: changes nothing.
library-keep = Conservar
library-leave-as-is = Dejar como está
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } y { $last }
library-loading-states = Cargando estados de lectura…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Marcado como abandonado
library-marked-finished = Marcado terminado
library-marked-books-finished =
    { $count ->
        [one] { $count } libro marcado como terminado
       *[other] { $count } libros marcados como terminados
    }
library-marked-books-unfinished =
    { $count ->
        [one] { $count } libro marcado como sin terminar
       *[other] { $count } libros marcados como sin terminar
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] { $count } libro de «{ $name }» marcado como terminado
       *[other] { $count } libros de «{ $name }» marcados como terminados
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] { $count } libro de «{ $name }» marcado como sin terminar
       *[other] { $count } libros de «{ $name }» marcados como sin terminar
    }
library-marked-unfinished = Marcado sin terminar
library-marking-progress = Marcando «{ $name }»…
library-marking-several = Marcando…
library-missing-folders-hint =
    { $count ->
        [1] Elige de nuevo tus carpetas o, si ya ha vuelto, toca «Buscar de nuevo».
       *[other] Elige de nuevo tus carpetas o, si ya han vuelto, toca «Buscar de nuevo».
    }
library-missing-folders-line1 =
    { $count ->
        [1] { -app-name } no halla la carpeta { $paths }. Pudo renombrarse, moverse o borrarse.
       *[other] { -app-name } no halla las carpetas { $paths }. Pudieron renombrarse, moverse o borrarse.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = Moviéndose
library-move-cancelled =
    { $skipped ->
        [0] Movidos: { $moved } de { $total } · resto sin mover
       *[other] Movidos: { $moved } de { $total } · omitidos: { $skipped } · resto sin mover
    }
# What is asked, on the bar at the bottom.
library-move-choose = Elige una carpeta
# A button.
library-move-here = Mover aquí
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = Está aquí
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = Nueva carpeta en { $folder }
library-move-one = Mover { $name }
library-move-one-to = Mover { $name } a { $folder }
library-move-several-to =
    { $count ->
        [one] Mover { $count } elemento a { $folder }
       *[other] Mover { $count } elementos a { $folder }
    }
library-move-they-are-here = Están aquí
# The page to choose a folder on.
library-move-to = Mover a
library-moved-items =
    { $skipped ->
        [0] Movido: { $items }
       *[other] Movido: { $items } · omitidos: { $skipped }
    }
# A button and a title.
library-new-folder-title = Crear carpeta
# In place of a number of books.
library-no-books-short = Sin libros
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = Sin terminar
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Quitar de aquí
# A short message: the open book’s file is gone.
library-open-book-removed = El libro fue eliminado
library-open-state-unreadable = No se pudo leer la posición guardada. Reintenta luego.
# Why is on the line under it.
library-cannot-open = No se puede abrir «{ $name }»
library-looking = Buscando libros…
# A group of the books that fit in no other.
library-other-books = Otros libros
# A button on a held book: keep it on Home.
library-pin = Fijar
library-pin-limit =
    { $max ->
        [one] Máximo { $max } libro fijado. Desfíjalo antes.
       *[other] Máximo { $max } libros fijados. Desfija uno antes.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Fijado en Inicio
library-removed-from-home = Quitado de Inicio
# A button on a held folder: one short word.
library-rename = Renombrar
# A button: looks for books once more.
library-rescan = Buscar de nuevo
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Solo sus datos de KOReader
library-same-name-file = Un archivo con ese nombre
library-same-name-folder = Una carpeta con ese nombre
# A switch: the next answer counts for the rest too.
library-same-name-others = Lo mismo para los demás
library-same-name-progress = Movidos: { $moved } de { $total }
library-same-name-skip = Omitir
library-same-name-stop = Detener aquí
library-same-name-title = { $name } ya está allí
library-save-choices-error = Error al guardar orden y vista: { $error }
library-save-nav-error = Error al guardar navegación: { $error }
library-save-status-error = Error al guardar estado del libro: { $error }
# A heading over earlier searches.
library-search-before = Búsquedas anteriores
# A heading over the parts of the library to search.
library-search-in = Buscar en
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Añadidos hace poco
library-search-nothing = Sin resultados
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = Sin resultados en { $place }
# A button under library-search-nothing-in.
library-search-everywhere = Buscar en todos los libros
library-search-nothing-line = Prueba con menos letras, o con otro título o autor.
library-search-placeholder = Título, autor, serie o género
# A button: takes an earlier search off the list.
library-search-remove = Quitar
library-search-remove-all = Quitar todas
# A title and a button.
library-search-title = Buscar
library-selection-changed = Cambió la selección; elige de nuevo
library-selection-count =
    { $count ->
        [one] 1 seleccionado
       *[other] { $count } seleccionados
    }
library-selection-hint = Toca un libro o una carpeta para añadirlos
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Terminado
library-synopsis-empty = Este libro no tiene sinopsis
library-synopsis-empty-sheet = Este libro no tiene sinopsis.
library-synopsis-error = No se pudo leer la sinopsis: { $error }
# The name of the page Library.
library-title = Biblioteca
library-unfinish-body =
    { $count ->
        [one] El libro se marcará como sin terminar. Se abrirá donde dejaste de leer.
       *[other] Los { $count } libros se marcarán como sin terminar. Cada uno se abrirá donde dejaste de leer.
    }
library-unfinish-body-uncounted = Los libros se marcarán como sin terminar. Cada uno se abrirá donde dejaste de leer.
library-unfinish-title = ¿Marcar como sin terminar?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Sin terminar
library-unpinned = Desfijado de Inicio
# A short message after Rescan.
library-updated = Biblioteca actualizada
# How the library looks: as covers, or as a list.
library-view-covers = Portadas
library-view-list = Lista
