### Localisation française de Verso — traduction partielle
### To add a new language, copy this file to `crates/verso/locales/<code>.ftl`,
### set `locale-name` to its autonym, and translate the messages.
### TRANSLATING.md at the top of the repository explains the details.

## Locale Metadata

locale-name = Français
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Annuler
# On the keyboard: closes it.
action-done = OK
action-ok = OK
action-save = Enregistrer
common-cancel = Annuler
common-close = Fermer
# A button that shows more about it.
common-details = Détails
common-ok = OK
common-try-again = Réessayer
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Désactivé
# The same for one that is on.
switch-on = Activé

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = janv.
month-short-2 = févr.
month-short-3 = mars
month-short-4 = avr.
month-short-5 = mai
month-short-6 = juin
month-short-7 = juil.
month-short-8 = août
month-short-9 = sept.
month-short-10 = oct.
month-short-11 = nov.
month-short-12 = déc.
# The name of a month alone or before the year: “January 2026”.
month-long-1 = janvier
month-long-2 = février
month-long-3 = mars
month-long-4 = avril
month-long-5 = mai
month-long-6 = juin
month-long-7 = juillet
month-long-8 = août
month-long-9 = septembre
month-long-10 = octobre
month-long-11 = novembre
month-long-12 = décembre
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = janvier
month-genitive-2 = février
month-genitive-3 = mars
month-genitive-4 = avril
month-genitive-5 = mai
month-genitive-6 = juin
month-genitive-7 = juillet
month-genitive-8 = août
month-genitive-9 = septembre
month-genitive-10 = octobre
month-genitive-11 = novembre
month-genitive-12 = décembre
date-release = { $day } { $month } { $year }
clock-date = { $day } { $month } { $year }
clock-date-short = { $day } { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } AM
clock-pm = { $time } PM
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = aujourd’hui à { $time }
clock-since-yesterday = hier à { $time }
clock-since-month-day = { $day } { $month }
clock-since-date = { $day } { $month } { $year }
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = aujourd’hui
clock-ago-yesterday = hier
clock-ago-days =
    { $count ->
        [one] il y a { $count } jour
       *[other] il y a { $count } jours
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
size-gb = { $value } Go
size-mb = { $value } Mo
# A series and the book’s number in it.
book-series-number = { $series } · Tome { $number }
# How the library is grouped: names of lists, here and to browse-status.
browse-folders = Dossiers
browse-all-books = Tous les livres
browse-authors = Auteurs
browse-series = Séries
browse-genres = Genres
browse-status = Statut
browse-count-folders =
    { $count ->
        [one] { $count } dossier
       *[other] { $count } dossiers
    }
browse-count-books =
    { $count ->
        [one] { $count } livre
       *[other] { $count } livres
    }
browse-count-authors =
    { $count ->
        [one] { $count } auteur
       *[other] { $count } auteurs
    }
browse-count-series =
    { $count ->
        [one] { $count } série
       *[other] { $count } séries
    }
browse-count-genres =
    { $count ->
        [one] { $count } genre
       *[other] { $count } genres
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = En cours
status-not-started = Non commencé
status-finished = Terminé
status-gave-up = Abandonné
library-unknown-author = Auteur inconnu
# A group of the books that have no series.
library-not-in-a-series = Sans série
# In place of a book’s language.
library-language-unknown = Inconnue
library-language-detected = { $language } (détectée)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (détectée ; langue déclarée : { $tagged })
language-name-af = afrikaans
language-name-ak = akan
language-name-sq = albanais
language-name-am = amharique
language-name-ar = arabe
language-name-hy = arménien
language-name-az = azéri
language-name-eu = basque
language-name-be = biélorusse
language-name-bn = bengali
language-name-bs = bosnien
language-name-br = breton
language-name-bg = bulgare
language-name-my = birman
language-name-ca = catalan
language-name-zh = chinois
language-name-hr = croate
language-name-cs = tchèque
language-name-da = danois
language-name-nl = néerlandais
language-name-en = anglais
language-name-eo = espéranto
language-name-et = estonien
language-name-fo = féroïen
language-name-fi = finnois
language-name-fr = français
language-name-fy = frison
language-name-gl = galicien
language-name-ka = géorgien
language-name-de = allemand
language-name-el = grec
language-name-gu = goudjarati
language-name-he = hébreu
language-name-hi = hindi
language-name-hu = hongrois
language-name-is = islandais
language-name-id = indonésien
language-name-ga = irlandais
language-name-it = italien
language-name-ja = japonais
language-name-jv = javanais
language-name-kn = kannada
language-name-kk = kazakh
language-name-km = khmer
language-name-ko = coréen
language-name-ky = kirghize
language-name-lo = lao
language-name-la = latin
language-name-lv = letton
language-name-lt = lituanien
language-name-lb = luxembourgeois
language-name-mk = macédonien
language-name-ms = malais
language-name-ml = malayalam
language-name-mt = maltais
language-name-mr = marathi
language-name-mn = mongol
language-name-ne = népalais
language-name-no = norvégien
language-name-nb = norvégien bokmål
language-name-nn = norvégien nynorsk
language-name-oc = occitan
language-name-or = odia
language-name-fa = persan
language-name-pl = polonais
language-name-pt = portugais
language-name-pa = pendjabi
language-name-ro = roumain
language-name-ru = russe
language-name-gd = gaélique écossais
language-name-sr = serbe
language-name-sn = shona
language-name-si = cinghalais
language-name-sk = slovaque
language-name-sl = slovène
language-name-es = espagnol
language-name-sw = swahili
language-name-sv = suédois
language-name-tl = tagalog
language-name-tg = tadjik
language-name-ta = tamoul
language-name-tt = tatar
language-name-te = télougou
language-name-th = thaï
language-name-tr = turc
language-name-tk = turkmène
language-name-uk = ukrainien
language-name-ur = ourdou
language-name-uz = ouzbek
language-name-vi = vietnamien
language-name-cy = gallois
language-name-yi = yiddish
language-name-zu = zoulou
# What books are sorted by, here and to sort-recently-added.
sort-title = Titre
sort-author = Auteur
sort-series = Série
sort-recently-read = Lus récemment
sort-recently-added = Ajoutés récemment
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Auteur
bar-item-percent = Pourcentage
bar-item-book-page = Page du livre
bar-item-battery = Batterie
reader-bar-pages-left =
    { $count ->
        [one] { $count } page restante
       *[other] { $count } pages restantes
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] Reste { $count } p.
       *[other] Reste { $count } p.
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, case { $number } sur { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, partie { $number } sur { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = { $time } restant dans le chapitre
reader-bar-time-left-book = { $time } restant dans le livre
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Surlignage
annotation-style-underline = Soulignement
annotation-style-strikethrough = Texte barré
color-yellow = Jaune
color-orange = Orange
color-blue = Bleu
color-pink = Rose
color-green = Vert
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = Désactivée
auto-rotate-portrait = Portrait
auto-rotate-landscape = Paysage
auto-rotate-all = Toutes

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = Le Wi-Fi est désactivé. Activez-le pour rechercher les mises à jour.
update-err-not-connected = Le Wi-Fi n’est pas encore connecté à un réseau.
update-err-no-connection = Impossible de se connecter au Wi-Fi. Vérifiez qu’un réseau enregistré est à portée.
update-err-timeout = Le serveur de mises à jour a mis trop de temps à répondre.
update-err-unreachable = Impossible de joindre le serveur de mises à jour. Le réseau est-il connecté à Internet ?
update-err-tls = Impossible d’établir une connexion sécurisée. Vérifiez la date et l’heure sur { $device }.
update-err-not-found = Aucune version n’a été trouvée sur le serveur de mises à jour.
update-err-http-status = Le serveur de mises à jour a rencontré un problème (erreur { $code }).
update-err-too-large = Le serveur de mises à jour a envoyé un fichier anormalement volumineux.
update-err-insecure = L’adresse de mise à jour n’utilise pas le protocole sécurisé HTTPS.
update-err-fetch-other = Impossible de télécharger les informations sur la version.
update-err-no-keys = Cette version ne contient pas les clés nécessaires pour vérifier les mises à jour.
update-err-needs-newer = Cette mise à jour nécessite une version plus récente de { -app-name }. Installez-la manuellement.
update-err-manifest = Les informations sur la version sont endommagées.
update-err-unsigned = Cette version a été ignorée, car elle n’est pas signée par { -app-name }.
update-err-stale = Le serveur a proposé une version antérieure à celle déjà proposée. Elle a été ignorée.
update-err-unread = Impossible de lire l’historique des mises à jour de { -app-name }. Réessayez dans une minute.
# What went wrong with the last check, a sentence.
update-err-unknown = La dernière vérification a échoué.
update-status-checking = Vérification en cours…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Dernière tentative : { $tried }. { $error }
update-status-error-checked = { $error } Dernière vérification : { $checked }.
update-status-error-tried-checked = Dernière tentative : { $tried }. { $error } Dernière vérification : { $checked }.
update-status-available = { -app-name } { $version } est disponible (téléchargement de { $size }).
update-status-available-checked = { -app-name } { $version } est disponible (téléchargement de { $size }). Dernière vérification : { $checked }.
update-status-available-skipped = { -app-name } { $version } est disponible (téléchargement de { $size }). Vous avez ignoré cette version.
update-status-available-skipped-checked = { -app-name } { $version } est disponible (téléchargement de { $size }). Vous avez ignoré cette version. Dernière vérification : { $checked }.
update-status-from-file = { -app-name } { $version } peut être installé à partir d’un fichier sur { $device }.
update-status-from-file-blocked = { -app-name } { $version } est sur { $device }, mais il manque des fichiers pour l’installation.
update-status-up-to-date = À jour. Dernière vérification : { $checked }.
update-status-never-checked = Aucune vérification pour le moment.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = Wi-Fi désactivé
update-dl-title-not-connected = Wi-Fi non connecté
update-dl-title-no-connection = Impossible de se connecter au Wi-Fi
update-dl-title-tls = Impossible d’établir une connexion sécurisée
update-dl-title-server = Impossible de joindre le serveur de mises à jour
update-dl-title-verification = Échec de la vérification de la mise à jour
update-dl-title-refused = Impossible d’installer cette mise à jour
update-dl-title-unread = Impossible de lire l’historique des mises à jour
update-dl-title-low-battery = Batterie faible
update-dl-title-no-space = Espace insuffisant
update-dl-title-up-to-date = Déjà à jour
update-dl-title-newer = Une version plus récente est disponible
update-dl-title-update-first = Mettez d’abord { -app-name } à jour
update-dl-title-already-installed = Déjà installé
update-dl-title-unavailable = Non disponible
update-dl-title-already-removed = Déjà supprimé
update-dl-title-stopped = Téléchargement interrompu
update-dl-title-save = Impossible d’enregistrer la mise à jour
update-dl-title-cancelled = Mise à jour annulée
update-dl-err-wifi-off-place = Activez le Wi-Fi dans Paramètres → Général → Wi-Fi, puis réessayez.
update-dl-err-not-connected = Le Wi-Fi est activé, mais il n’est pas encore connecté à un réseau. Réessayez dans un instant.
update-dl-err-manifest = Les informations sur la version étaient endommagées. Aucun fichier n’a été téléchargé. Réessayez plus tard.
update-dl-err-unsigned = La version n’est pas signée par { -app-name }. Aucun fichier n’a été téléchargé.
update-dl-err-low-battery = La batterie est à { $percent } %. Pour lancer la mise à jour, chargez-la jusqu’à { $min } % ou branchez un chargeur.
update-dl-err-no-space = La mise à jour nécessite { $size } d’espace supplémentaire sur { $device }. Supprimez quelques livres, puis réessayez.
update-dl-err-disk-full = L’espace de stockage de { $device } a été saturé pendant le téléchargement. Supprimez quelques livres, puis réessayez.
update-dl-err-up-to-date = { -app-name } est déjà à jour.
update-dl-err-release-changed = { -app-name } { $version } est sorti entre-temps. Relancez la mise à jour pour obtenir cette version.
update-dl-err-module-update-first = Ce téléchargement nécessite la dernière version de { -app-name }. Mettez { -app-name } à jour, puis réessayez.
update-dl-err-module-installed = Ce téléchargement est déjà installé.
update-dl-err-module-unknown = Ce téléchargement n’est plus proposé.
update-dl-err-not-installed = Ce téléchargement n’est pas installé.
update-dl-err-network = Le téléchargement a été interrompu. Réessayez pour le reprendre.
update-dl-err-damaged = La mise à jour téléchargée était endommagée. Aucune modification n’a été apportée. Réessayez plus tard.
update-dl-err-storage = Impossible d’enregistrer la mise à jour dans l’espace de stockage de { $device }.
update-dl-err-cancelled = Mise à jour annulée.
update-dl-title-part-damaged = Un fichier copié est endommagé
update-dl-title-files-changed = Un fichier a été modifié
update-dl-title-blocked = Des fichiers sont manquants
update-dl-err-part-damaged = Le fichier { $file } est endommagé. Aucune modification n’a été apportée. Copiez-le à nouveau.
update-dl-err-files-changed = Le fichier a été modifié ou supprimé. Copiez-le à nouveau sur { $device }.
# $files is a list of file names.
update-dl-err-blocked = Copiez d’abord { $files } dans le même dossier que la mise à jour.
dict-dl-err-not-found = La liste des dictionnaires est introuvable sur le serveur.
dict-dl-err-http-status = Le serveur de dictionnaires a rencontré un problème (erreur { $code }).
dict-dl-err-unreachable = Impossible de joindre le serveur de dictionnaires. Le réseau est-il connecté à Internet ?
dict-dl-err-catalog-newer = La liste des dictionnaires nécessite une version plus récente de { -app-name }.
dict-dl-err-catalog-damaged = La liste des dictionnaires est endommagée.
dict-dl-err-catalog-unsigned = La liste des dictionnaires a été ignorée, car elle n’est pas signée par { -app-name }.
dict-dl-err-stale = Le serveur a envoyé une liste de dictionnaires plus ancienne. Elle a été ignorée.
dict-dl-err-not-offered = Ce dictionnaire n’est plus proposé.
dict-dl-err-update-verso = Ce dictionnaire nécessite { -app-name } { $version } ou une version ultérieure.
dict-dl-err-low-battery = La batterie est à { $percent } %. Chargez-la jusqu’à { $min } % ou branchez un chargeur.
dict-dl-err-no-space = Il faut { $needed } d’espace libre ; il reste { $free }. Retirez d’abord des livres ou dictionnaires.
dict-dl-err-disk-full = L’espace de stockage est saturé. Libérez de l’espace, puis réessayez.
dict-dl-err-download = Le téléchargement a été interrompu. Réessayez pour le reprendre là où il s’est arrêté.
dict-dl-err-damaged = Le fichier téléchargé était endommagé. Rien n’a été installé. Réessayez.
dict-dl-err-storage = Impossible d’enregistrer le dictionnaire : { $error }
dict-dl-err-not-installed = Ce dictionnaire n’est pas installé.
dict-dl-err-cancelled = Opération annulée.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Nom d’utilisateur ou mot de passe incorrect
sync-err-forbidden = Le serveur a refusé l’accès
sync-err-too-many-requests = Le serveur est occupé
sync-err-status = Le serveur a renvoyé le code { $code }
sync-err-network = Impossible de joindre le serveur : { $error }
sync-err-unreadable = Impossible de lire la réponse du serveur
sync-err-not-sync-server = Le serveur à cette adresse a répondu, mais ce n’est pas un serveur de synchronisation. Vérifiez l’adresse.
sync-err-conflict = Un autre appareil a enregistré une position de lecture plus récente
sync-err-not-kept = Le serveur n’a pas enregistré la position de lecture : vérifiez l’adresse et le nom d’utilisateur
sync-err-off = La synchronisation de la progression de lecture est désactivée
sync-err-no-login = Les identifiants du serveur ne sont pas configurés
sync-err-storage = Impossible de lire l’état de synchronisation enregistré
sync-addr-spaces = Une adresse ne peut pas contenir d’espaces
sync-addr-scheme = L’adresse doit commencer par https:// ou http://
translate-key-too-long = La clé API est trop longue.
translate-key-invalid = Cette clé ne semble pas être une clé API DeepL.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = Impossible de désactiver le Wi-Fi
net-err-wifi-on = Impossible d’activer le Wi-Fi
net-err-bluetooth-switch = Impossible de modifier l’état du Bluetooth
net-err-bluetooth-on = Impossible d’activer le Bluetooth
net-err-bluetooth-off = Impossible de désactiver le Bluetooth
net-err-wifi-ssh = Impossible de modifier l’état du Wi-Fi ou de SSH
net-err-ssh-stop-wifi-on = Impossible d’arrêter SSH. Le Wi-Fi est resté activé.
net-err-ssh-start = Impossible de démarrer SSH
net-err-ssh-stop = Impossible d’arrêter SSH
ssh-not-installed = Non installé ({ $path } est introuvable)
ssh-no-keys = Aucune clé SSH : ajoutez-en une dans { $path }

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = Quitter { -app-name } ?
# A button: closes the app.
exit-button = Quitter
exit-home-opens = L’accueil de { $device } s’ouvrira.
# A button: doesn’t exit.
exit-stay = Rester
exit-ssh-on-title = SSH est toujours actif
exit-ssh-on-message = Il reste actif après la fermeture : d’autres appareils peuvent encore se connecter.
exit-ssh-turning-off = Arrêt de SSH…
exit-ssh-off-and-exit = L’arrêter et quitter
exit-ssh-leave-on = Quitter sans l’arrêter
exit-ssh-off-failed = Impossible d’arrêter SSH. Réessayez, ou quittez sans l’arrêter.
exit-dictionary-busy = Les paramètres des dictionnaires sont encore en cours d’enregistrement. Réessayez dans un instant.
usb-connected-title = Connecté à un ordinateur
usb-connected-message = Pour copier des fichiers, quittez d’abord. Si { $device } est seulement en charge, continuez la lecture.
# A button: closes the question.
usb-keep-reading = Continuer la lecture
sleep-refused-downloading = Impossible de mettre l’appareil en veille pendant le téléchargement d’une mise à jour
sleep-refused-kept-awake = Impossible de mettre l’appareil en veille tant que le maintien en éveil est activé
sleep-refused-failed = Impossible de mettre { $device } en veille
# A short message; $name is the file’s.
report-saved = Rapport enregistré : { $name }
report-failed = Impossible de créer un rapport de problème
report-saved-title = Rapport enregistré
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = Pour l’envoyer, scannez ce code ou ouvrez :
# $path is the report’s file.
report-send-attach = Joignez-y { $path }. Copiez-le via Transfert Wi-Fi → Fichiers → Rapports, ou par USB. Les titres des livres ont été retirés, mais tout le monde peut lire ce qui y est publié.
screenshot-in =
    { $count ->
        [one] Capture d’écran dans { $count } seconde
       *[other] Capture d’écran dans { $count } secondes
    }
screenshot-still-saving = La dernière capture d’écran est encore en cours d’enregistrement
screenshot-save-failed = Impossible d’enregistrer la capture d’écran
screenshot-saved = Capture d’écran enregistrée : { $name }
screenshot-no-space = Espace insuffisant pour une capture d’écran
screenshot-frozen = Impossible d’enregistrer la capture pendant le redémarrage de { -app-name }
toast-save-auto-rotate-failed = Impossible d’enregistrer le réglage de la rotation automatique
toast-save-auto-brightness-failed = Impossible d’enregistrer le réglage de la luminosité automatique
toast-auto-brightness-refused = Le Kindle n’a pas activé la luminosité automatique
toast-save-dark-mode-failed = Impossible d’enregistrer le réglage du mode nuit
toast-save-page-animation-failed = Impossible d’enregistrer le réglage de l’animation de page
toast-save-page-buttons-failed = Impossible d’enregistrer le réglage des boutons de changement de page
toast-save-page-taps-failed = Impossible d’enregistrer le réglage du toucher
# Taps on the page of a book were turned off.
toast-only-swipes = Balayages uniquement. Vers le haut : menu.
toast-save-swipe-flashes-failed = Impossible d’enregistrer le réglage du glissement
toast-save-deep-blacks-failed = Impossible d’enregistrer le réglage des noirs profonds
toast-save-orientation-failed = Impossible d’enregistrer l’orientation
toast-creating-report = Création du rapport de problème…
toast-sync-setup-first = Configurez d’abord la synchronisation de la progression de lecture dans les Paramètres
toast-syncing = Synchronisation en cours…
# A short message after sync.
toast-synced = Synchronisation terminée
untested-title = Pas encore testé sur cet appareil ({ $device })
untested-message-place = { $model } n’a pas encore été testé. En cas de problème : Paramètres → Général → Aide → Signaler un problème.
# A page of Settings for developers.
developer-title = Développeur
developer-keep-awake = Maintenir en éveil
developer-keep-awake-note = La mise en veille automatique est désactivée jusqu’au redémarrage de { $device }. D’ici là, le bouton d’alimentation et l’étui de mise en veille ne fonctionnent pas.
developer-keep-awake-error = Impossible de modifier le réglage de maintien en éveil

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Actualiser
tile-transfer = Transfert Wi-Fi
# The same where the tile is narrow.
tile-transfer-short = Transfert
tile-calibre = Calibre
tile-settings = Paramètres
# Puts the device to sleep.
tile-sleep = Veille
# Also a row of Settings, General: closes the app.
tile-exit = Quitter
# Saves a problem report.
tile-report = Rapport
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Capture
# Opens the page about the device.
tile-about = À propos
drawer-checking = Vérification…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Mode nuit
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Pivoter
# The page slides when it is turned.
drawer-tile-animation = Animation
# The two page buttons change places.
drawer-tile-swap-keys = Inverser
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Toucher
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Glisser
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Noir profond
# A button: syncs the place with other devices now.
drawer-tile-sync = Synchro
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Auto
# The title of the choice that Rotate opens.
drawer-rotation = Rotation
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Portrait
rotation-upside-down = À l’envers
rotation-left-up = Gauche en haut
rotation-right-up = Droite en haut
rotation-left-up-note = Gauche en haut : le côté gauche de { $device } se place en haut.
rotation-auto-rotate = Rotation auto
# A key of the keyboard: starts the search. One word.
keyboard-search = Chercher
keyboard-languages-heading = Langues de la touche Globe
# The page of a list: “2 of 5”.
pager-counter = { $current } sur { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = Impossible de mettre ce texte en page : { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Retour
# The title of a book’s table of contents.
contents-title = Table des matières
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Notes de bas de page et de fin
contents-notes-out = Exclure
# In place of the list.
contents-loading = Chargement de la table des matières…
contents-empty = Ce livre n’a pas de table des matières
contents-count-in = Inclure dans le calcul
contents-leave-out = Exclure du calcul
contents-entry-pages =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Aller à la note
footnote-empty = Cette note ne contient pas de texte.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Rogner les marges
page-view-contrast = Contraste
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Afficher
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Page
page-view-width = Largeur
page-view-columns = Colonnes
page-view-grid = Grille
page-view-panels = Cases
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = De droite à gauche

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = Stockage de { $device }
folder-add-action = Ajouter ce dossier
folder-use-instead = Utiliser ce dossier à la place
folder-overridden = Les dossiers de livres sont définis par VERSO_BOOKS.
folder-library-add-note = Les livres de ce dossier et de ses sous-dossiers apparaîtront dans votre bibliothèque.
folder-library-narrow-note = Votre bibliothèque affichera uniquement ce dossier au lieu de { $outer }.
folder-library-already = Ce dossier figure déjà dans votre bibliothèque.
# A short message; $name is a folder.
folder-added = Dossier ajouté : { $name }
folder-library-uses = La bibliothèque utilise désormais { $name }
folder-save-library-error = Impossible d’enregistrer les dossiers de livres
folder-open-error = Impossible d’ouvrir ce dossier.
# A button: goes to the folder this one is in.
folder-up-to = Remonter à { $folder }
# In place of the list.
folder-no-subfolders = Aucun sous-dossier
folder-choice-no-books = Aucun livre sur { $device } pour l’instant. Formats lus : EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, bandes dessinées et Markdown, mais pas les livres avec DRM. Envoyez des livres par Wi-Fi depuis un ordinateur ou un téléphone.
folder-choice-loose-cap = Au moins 1 000 livres sont à la racine de { $device }, hors des dossiers où { -app-name } cherche. Déplacez-les dans un dossier via USB ou depuis Fichiers dans le transfert Wi-Fi.
folder-choice-loose =
    { $count ->
        [one] { $count } livre est à la racine de { $device }, hors des dossiers où { -app-name } cherche. Déplacez-le dans un dossier via USB ou depuis Fichiers dans le transfert Wi-Fi.
       *[other] { $count } livres sont à la racine de { $device }, hors des dossiers où { -app-name } cherche. Déplacez-les dans un dossier via USB ou depuis Fichiers dans le transfert Wi-Fi.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = Aucun livre
folder-choice-cap-books = 1 000 livres ou plus
folder-choice-books-count =
    { $count ->
        [one] { $count } livre
       *[other] { $count } livres
    }
folder-choice-looking = Recherche de livres sur { $device }…
folder-choice-inside-chosen = Ce dossier se trouve dans { $folder }, qui est déjà sélectionné
folder-choice-keep-one = Conservez au moins un dossier
dict-folder-verso-always = Il s’agit du dossier de dictionnaires de { -app-name }. Il est toujours inclus.
dict-folder-already = Ce dossier figure déjà dans vos dossiers de dictionnaires sous le nom « { $name } ».
dict-folder-max =
    { $max ->
        [one] La recherche est limitée à { $max } dossier. Retirez-en d’abord un.
       *[other] La recherche est limitée à { $max } dossiers. Retirez-en d’abord un.
    }
dict-folder-search-note = { -app-name } recherchera les dictionnaires StarDict dans ce dossier et ses sous-dossiers.
dict-folder-already-simple = Ce dossier figure déjà dans vos dossiers de dictionnaires.
dict-folder-save-error = Impossible d’enregistrer les dossiers de dictionnaires
# The title of a page: the folders with dictionaries.
dict-folders-title = Dossiers de dictionnaires
dict-folders-add-koreader = Ajouter le dossier de KOReader
# A button: reads the folders once more.
dict-folders-look-again = Actualiser
dict-folders-add-search = Ajouter un dossier de dictionnaires
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Téléchargements
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = Aucun dictionnaire
dict-folders-count =
    { $count ->
        [one] { $count } dictionnaire
       *[other] { $count } dictionnaires
    }
dict-folders-not-installed = Non installé
dict-folders-not-found = Introuvable
dict-folders-unreadable = Lecture incomplète · { $count }
dict-folders-limit = Trop de fichiers · { $count }
dict-folders-always-included = Toujours inclus · { $status }
dict-folders-limit-detail = { -app-name } a arrêté la recherche dans ce dossier. Certains dictionnaires peuvent manquer.
dict-folders-verso-detail = { -app-name } effectue toujours une recherche dans son propre dossier. Vous pouvez copier vos dictionnaires StarDict ici ou dans un sous-dossier.
dict-folders-config-error = Impossible de lire la configuration des dossiers de dictionnaires. La recherche est limitée au dossier de { -app-name }. Ajouter un dossier remplace cette configuration. { $error }
dict-folders-note = { -app-name } parcourt ces dossiers et leurs sous-dossiers. Retirer un dossier de la liste ne supprime aucun fichier. Touchez un dossier pour afficher ses détails.
# A short message; $name is a folder.
dict-folder-removed = Dossier retiré : { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = Impossible de lire les données de KOReader.
ko-import-failed = Impossible d’importer les données de KOReader.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }, puis échec de l’enregistrement : { $error }.

    Relancez l’importation pour traiter le reste.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = Aucune donnée importée depuis KOReader
ko-import-done-progress =
    { $count ->
        [one] Progression de lecture importée de KOReader pour { $count } livre
       *[other] Progression de lecture importée de KOReader pour { $count } livres
    }
ko-import-done-highlights =
    { $count ->
        [one] Surlignages importés de KOReader pour { $count } livre
       *[other] Surlignages importés de KOReader pour { $count } livres
    }
ko-import-done-both =
    { $progress ->
        [one] Importation depuis KOReader : progression de lecture pour { $progress } livre et surlignages pour { $highlights }
       *[other] Importation depuis KOReader : progression de lecture pour { $progress } livres et surlignages pour { $highlights }
    }
ko-import-partial-progress =
    { $done ->
        [one] Progression importée : { $done } livre sur { $total }
       *[other] Progression importée : { $done } livres sur { $total }
    }
ko-import-partial-highlights =
    { $highlights-done ->
        [one] Surlignages importés : { $highlights-done } livre sur { $highlights-total }
       *[other] Surlignages importés : { $highlights-done } livres sur { $highlights-total }
    }
ko-import-partial-both =
    { $done ->
        [one] Progression importée : { $done } livre sur { $total }
       *[other] Progression importée : { $done } livres sur { $total }
    } ; surlignages : { $highlights-done ->
        [one] { $highlights-done } livre sur { $highlights-total }
       *[other] { $highlights-done } livres sur { $highlights-total }
    }
ko-import-empty = Aucune progression de lecture ni aucun surlignage trouvé dans KOReader.
ko-import-empty-copy = KOReader les garde à côté de chaque livre. Copiez ses dossiers en même temps que les livres.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } surlignage
       *[other] { $count } surlignages
    }
ko-import-note-count =
    { $count ->
        [one] { $count } note
       *[other] { $count } notes
    }
ko-import-bm-count =
    { $count ->
        [one] { $count } marque-page
       *[other] { $count } marque-pages
    }
ko-import-unreadable =
    { $count ->
        [one] Impossible de lire { $count } livre : { $names }
       *[other] Impossible de lire { $count } livres : { $names }
    }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] Impossible de lire { $count } livre. Entre autres : { $names }
       *[other] Impossible de lire { $count } livres. Entre autres : { $names }
    }
ko-import-note-up-to-date = Rien à importer : toutes les données sont déjà dans { -app-name }.
am-import-read-failed = Impossible de lire les données du lecteur Amazon.
am-import-failed = Impossible d’importer les données du lecteur Amazon.
am-import-done-none = Aucune donnée importée depuis le lecteur Amazon
am-import-done-progress =
    { $count ->
        [one] Progression importée du lecteur Amazon pour { $count } livre
       *[other] Progression importée du lecteur Amazon pour { $count } livres
    }
am-import-empty = Aucune progression trouvée dans le lecteur Amazon.
am-import-empty-note = Le lecteur Amazon garde la position de lecture des livres KFX, AZW3 et MOBI ouverts avec lui. Les livres protégés affichent quand même leur progression.
am-import-note = Seule la position dans chaque livre est importée. Les surlignages et les notes restent dans le lecteur Amazon.

## Updates, Rollback & What’s New

update-blocked = Démarrez { -app-name } normalement pour installer les mises à jour.
# A button: installs the update.
update-action = Mettre à jour
# A button: closes the question.
update-later = Plus tard
# The question before an update, and the line under it for a download.
update-question-title = Mettre à jour vers { -app-name } { $version } ?
update-question-size = { $size } à télécharger.
update-no-notes = Aucune note pour cette version.
update-file-parts = Installe aussi : { $names }
# $files is a list of file names.
update-file-blocked = Copiez d’abord { $files } dans le même dossier que l’archive ZIP, ou supprimez ce téléchargement dans Téléchargements.
# The title of a page: optional parts of the app.
downloads-title = Téléchargements
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = Installation de { $name }
update-removing-module = Suppression de { $name }
update-refused-title = Impossible de redémarrer
update-refused-body = { -app-name } n’a pas pu enregistrer votre position de lecture et est resté ouvert. La mise à jour est déjà téléchargée et s’installera lorsque vous réessayerez.
update-preparing = Préparation…
update-restarts-soon = { -app-name } va redémarrer dans un instant.
# A title: the app is being updated.
update-to-version = Mettre à jour vers la version { $version }
update-note-unchanged = Aucun changement : { -app-name } { $version } est toujours installé.
go-back-title = Revenir à { -app-name } { $version } ?
# A button: goes back to the older version.
go-back-confirm = Revenir en arrière
go-back-message = { -app-name } redémarrera avec la version { $previous } et ne proposera plus la version { $current }. Vos livres, vos paramètres et vos positions de lecture sont conservés.
go-back-going = Retour à la version précédente…
# A button: keeps the newer version.
go-back-stay = Garder { $version }
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = Une erreur ({ $code }) a interrompu le démarrage.
rollback-reason-abort = Une erreur interne a interrompu le démarrage.
rollback-reason-signal = Le programme a planté au démarrage (signal { $signal }).
rollback-reason-hang = Le programme ne s’est pas ouvert dans les deux minutes.
rollback-reason-interrupted = Le démarrage a été interrompu deux fois, par exemple par un redémarrage.
rollback-reason-install = Impossible de mettre les fichiers en place.
rollback-reason-other = Motif indiqué par le lanceur : « { $reason } ».
rollback-download-undone = Téléchargement annulé
rollback-module-asked = La modification des téléchargements a été annulée, comme demandé.
rollback-module-undone = L’application n’a pas démarré après la modification des téléchargements, qui a donc été annulée.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = La version { $version } est toujours installée.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Retour à la version précédente
rollback-title-version = Retour à { -app-name } { $version }
rollback-asked = L’application est revenue à la version { $version }, comme demandé.
# The same where its number isn’t known.
rollback-asked-previous = L’application est revenue à la version précédente, comme demandé.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = La version { $version } ne sera plus proposée.

## News on Home

# A report of the crash waits to be sent.
news-crash = Fermeture inattendue
news-crash-line = Rapport enregistré
# $place is a folder on the device.
news-crash-text = Un rapport se trouve sur { $device }, dans { $place }. Pour l’envoyer, copiez-le par Wi-Fi.
# Under “Back to version …” on Home: why.
news-back-asked = Comme demandé
news-back-download = Échec du démarrage après ce changement
news-back-failed-version = La version { $version } n’a pas démarré
# The same where its number isn’t known.
news-back-failed-new = La nouvelle version n’a pas démarré
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = La version { $version } n’a pas démarré.
# The same where its number isn’t known.
rollback-failed-new = La nouvelle version n’a pas démarré.
news-back-not-again = Cette version ne sera plus proposée.
news-updated = Version { $version } installée
news-updated-line = Voir les nouveautés
news-untested-line = Que faire en cas de problème
news-update = La version { $version } est prête
news-update-line = Les nouveautés et la mise à jour
news-update-from-file = Depuis un fichier

## Work That Takes a While

# A button: stops the work.
progress-stop = Arrêter
update-getting = Téléchargement : { -app-name } { $version }
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } sur { $total }. Redémarrage ensuite.
update-waits-for-check = En attente de vérification…
update-checking = Vérification des fichiers…
import-looking = Recherche…
import-looked =
    { $done ->
        [one] { $done } livre examiné sur { $total }
       *[other] { $done } livres examinés sur { $total }
    }
import-books-done =
    { $done ->
        [one] { $done } livre sur { $total }
       *[other] { $done } livres sur { $total }
    }
import-highlights-done =
    { $done ->
        [one] Surlignages : { $done } livre sur { $total }
       *[other] Surlignages : { $done } livres sur { $total }
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } livre avec une position plus récente
       *[other] { $count } livres avec une position plus récente
    }
import-finished =
    { $count ->
        [one] { $count } livre terminé
       *[other] { $count } livres terminés
    }
import-given-up =
    { $count ->
        [one] { $count } livre abandonné
       *[other] { $count } livres abandonnés
    }
import-open-skipped =
    { $count ->
        [one] { $count } livre est ouvert et sera ignoré
       *[other] { $count } livres sont ouverts et seront ignorés
    }
import-one-way = Les fichiers de KOReader ne sont pas modifiés.
# A button: copies the places and highlights here.
import-bring-over = Importer
# A button: closes the question.
import-not-now = Pas maintenant
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Déplacés : { $done } sur { $total }
stopped-deleted = Supprimés : { $done } sur { $total }
stopped-marked-finished = Marqués comme terminés : { $done } sur { $total }
stopped-marked-unfinished = Marqués comme non terminés : { $done } sur { $total }
stopped-move-one = Impossible de déplacer « { $name } ». Cet élément est resté à sa place.
stopped-move-two = Impossible de déplacer « { $name } » : le déplacement s’est arrêté. Cet élément et « { $other } » sont restés à leur place.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] Impossible de déplacer « { $name } » : le déplacement s’est arrêté. Cet élément et { $count } autre sont restés à leur place.
       *[other] Impossible de déplacer « { $name } » : le déplacement s’est arrêté. Cet élément et { $count } autres sont restés à leur place.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = « { $name } » est maintenant dans « { $folder } », mais une partie de ses données KOReader n’a pas pu suivre : le déplacement s’est arrêté.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] { $count } autre élément est resté à sa place.
       *[other] { $count } autres éléments sont restés à leur place.
    }
stopped-delete-one = Impossible de supprimer « { $name } ». Cet élément est toujours là.
stopped-delete-two = Impossible de supprimer « { $name } » et « { $other } ». Ces éléments sont toujours là.
stopped-delete-more =
    { $count ->
        [one] Impossible de supprimer « { $name } » et { $count } autre élément. Ils sont toujours là.
       *[other] Impossible de supprimer « { $name } » et { $count } autres éléments. Ils sont toujours là.
    }
stopped-mark-one = Impossible de changer le statut de « { $name } ». Il reste tel quel.
stopped-mark-two = Impossible de changer le statut de « { $name } » : l’opération s’est arrêtée. Cet élément et « { $other } » restent tels quels.
stopped-mark-more =
    { $count ->
        [one] Impossible de changer le statut de « { $name } » : l’opération s’est arrêtée. Cet élément et { $count } autre restent tels quels.
       *[other] Impossible de changer le statut de « { $name } » : l’opération s’est arrêtée. Cet élément et { $count } autres restent tels quels.
    }
stopped-skipped =
    { $count ->
        [one] { $count } ignoré.
       *[other] { $count } ignorés.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] { $count } livre à l’intérieur a été supprimé.
       *[other] { $count } livres à l’intérieur ont été supprimés.
    }
stopped-sidecars =
    { $count ->
        [one] Les données KOReader de { $count } livre supprimé ont été conservées.
       *[other] Les données KOReader de { $count } livres supprimés ont été conservées.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Rechercher dans les paramètres
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Aucun paramètre ne correspond
# A short message over any page of Settings.
settings-save-error = Impossible d’enregistrer ce paramètre
settings-page-about = À propos de { $device }
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Lecture
settings-page-library = Bibliothèque
settings-page-help = Aide
settings-page-gestures = Gestes
settings-page-advanced = Paramètres avancés
settings-page-dark-mode = Mode nuit
settings-page-sleep-picture = Image de veille
settings-page-language = Langue
settings-page-library-folders = Dossiers de livres
# What the page Home of the app shows.
settings-page-home = Accueil
# How the covers of books look.
settings-page-covers = Couvertures
settings-page-text = Texte
settings-page-page-layout = Mise en page
settings-page-text-files = Fichiers texte
settings-page-interface-font = Police de l’interface
interface-font-note = Pour les menus et les boutons, pas pour les livres.
settings-page-sync-server = Serveur
settings-page-catalogs = Catalogues
# A row and a title; its value is the folder.
settings-page-catalog-folder = Dossier d’enregistrement des livres
settings-page-calibre = Calibre
settings-page-calibre-folder = Envoyer les livres vers
settings-page-screen = Écran
settings-page-sync = Synchro
settings-page-general = Général
settings-page-highlights-marks = Surlignages et repères
settings-page-tapping = Toucher la page
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Rafraîchir la page
# Which hand holds the device.
settings-page-hand = Main utilisée
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Langues du clavier
settings-page-prepare = Préparer les livres
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Options de lecture
settings-head-library = Options bibliothèque
settings-head-screen = Options d’écran
settings-head-sync = Options de synchro
settings-head-general = Options générales
# Rows of Settings.
settings-row-calibre = Calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Téléphone et autres liseuses
settings-row-quick-settings = Paramètres rapides
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = Depuis un navigateur
settings-value-calibre = Depuis Calibre sur un ordinateur
settings-kw-rotation = orientation, rotation, pivoter, tourner, paysage, portrait, rotation automatique
settings-kw-hand = gaucher, droitier, une main, main gauche, main droite, côté, panneau, zones tactiles
# A row and a title.
settings-short-updates = Mises à jour
settings-kw-display = écran, affichage, orientation, interface
settings-kw-library = livres, emplacement, dossiers, dossiers de livres, dossiers de bibliothèque, ajouter un dossier
settings-kw-lookup = recherche, définitions, dictionnaires, traduction, traduire, dictionnaires et traduction, gérer les dictionnaires, stardict, mots
settings-kw-wifi = sans fil, réseau, transfert, Wi-Fi et transfert
settings-kw-updates = version, mise à niveau, mises à jour, téléchargements, mises à jour et téléchargements
settings-kw-downloads = téléchargements, polices, formes des mots, installer, retirer, supprimer
settings-kw-help = assistance, bug, signalement
settings-kw-gestures = toucher, balayer, balayage, appui long, maintenir, mode d’emploi, menu, gestes
settings-kw-dark-mode = nuit, inversion, sombre, rémanence, traces
settings-kw-sleep-picture = économiseur d’écran, fond d’écran, image, photo, sélection, fixe, unique
settings-kw-language = langue, français, anglais, russe, interface
settings-kw-translate = deepl, google, traduire, traduction
settings-kw-top-drawer = tuiles, paramètres rapides, volet, volet supérieur
settings-kw-home = récents, statistiques, statistiques de lecture, commencer à lire
settings-kw-covers = miniatures, badges, étirement, proportions, marges, lecture, pourcentage, points, barre d’avancement, barre de progression, aperçus des dossiers
settings-kw-keyboard-layouts = saisie, langue, clavier, disposition, dispositions du clavier, azerty, français, anglais, allemand, espagnol, danois, norvégien, suédois, russe, ukrainien, arabe, hébreu
settings-kw-text = police, caractères, taille, graisse, gras, interligne, espacement des mots, contraste, alignement, justification, paragraphes, retrait, césure, styles du livre, css, typographie, garder du livre, ignorer les styles du livre
settings-kw-page-layout = marges, barres, barre supérieure, barre inférieure, en-tête, pied de page, progression, ligne de progression, repères de chapitre, barre d’état, deux pages, paysage, étendre le texte, une ligne de plus
settings-kw-pages = numéros de page, page du livre, éditeur, pages réelles, numérotation, notes de bas de page, notes de fin, notes, pages, caractères, lettres
settings-kw-tap-zones = tactile, toucher, tourner les pages, gaucher, moitiés, marque-page, rtl, arabe, hébreu, droite à gauche, zones tactiles, bord, toucher la page, balayage seul, balayer, sans toucher, par accident
settings-kw-highlights = soulignement, texte barré, surlignages, couleur, repère de lecture, marque-page
settings-kw-text-files = txt, texte brut, readme, licence, license, petits fichiers
settings-kw-interface-font = police, interface, menus, inter, apparence, langue
settings-kw-server-settings = synchronisation, sync, synchro, paramètres du serveur, bookorbit, koreader, crosspoint, serveur, kosync, position, progression, amazon, téléphone, liseuse
settings-kw-sync-server = synchronisation, sync, bookorbit, koreader, crosspoint, kosync, adresse, identifiant, mot de passe, détails, titre, métadonnées
settings-kw-refresh = rémanence, flash, rafraîchissement, encre électronique, e-ink, rafraîchissement complet, rafraîchissement complet des pages du livre, rafraîchissement complet des menus et de la bibliothèque
settings-kw-catalogs = opds, calibre, télécharger des livres
settings-kw-catalog-folder = téléchargements, emplacement des livres
settings-kw-calibre = calibre, appareil sans fil, envoyer vers un appareil, ordinateur
settings-kw-calibre-folder = calibre, dossier de destination des livres
settings-kw-about = appareil, système, modèle, mémoire, ram, stockage, processeur, cpu, micrologiciel, temps de fonctionnement, ip, adresse, réseau, surveillance, version

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Modèle
about-firmware = Micrologiciel
# How long the device has been on.
about-running-for = En marche depuis
about-running-under-minute = Moins d’une minute
# Two of these stand together: “1 day 17 hours”.
about-running-minutes =
    { $count ->
        [one] { $count } minute
       *[other] { $count } minutes
    }
about-running-hours =
    { $count ->
        [one] { $count } heure
       *[other] { $count } heures
    }
about-running-days =
    { $count ->
        [one] { $count } jour
       *[other] { $count } jours
    }
about-ip-address = Adresse IP
about-not-connected = Non connecté
# A size: “256 MB”.
about-mib = { $value } Mo
about-memory-and-storage = Mémoire et stockage
about-free-memory = Mémoire libre
about-used-by-verso = Utilisée par l’appli
about-free-storage = Stockage libre
# Free memory or storage, of all there is.
about-free-mb = { $free } sur { $total } Mo
about-free-mb-est = { $free } sur { $total } Mo (estim.)
about-free-gb = { $free } sur { $total } Go
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Processeur, au total
about-cpu-verso = Processeur, appli
# A switch: the numbers follow while the page is open.
about-keep-measuring = Mesurer en continu
about-kw-interval = temps réel, intervalle, fréquence

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Optimal
letters-normal = Normal
# A row and a title: how the letters are drawn.
advanced-letters = Tracé des lettres
advanced-note = Options techniques. Tout fonctionne bien sans y toucher.
letters-fast = Rapide
letters-best-note = Les lettres comme f et i sont liées, comme en imprimerie. Ouverture la plus lente.
letters-normal-note = Presque identique, avec une ouverture plus rapide. À garder en cas de doute.
letters-fast-note = Ouverture la plus rapide, mais l’écart entre les lettres peut être irrégulier.
shaping-next-book = À partir du prochain livre ouvert.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Ponctuation suspendue
advanced-hanging-line = Les virgules et les points débordent un peu, pour que le bord du texte paraisse droit.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Automatique
advanced-prelayout-charging = En charge seulement
# Books are never prepared ahead.
advanced-prelayout-off = Désactivé
advanced-prepare-note = Les livres suivants s’ouvrent plus vite. Consomme un peu de batterie.
advanced-kw-prelayout = batterie, charge, préparation des livres, cache, performances, préparation de la mise en page en arrière-plan
general-ask-exit = Confirmer pour quitter
general-kw-exit = quitter, fermer, sortir, confirmer avant de quitter
# The hand that holds the device, or the side its panels open on.
hand-left = Gauche
hand-right = Droite
hand-note = Les panneaux s’ouvrent de ce côté, et les zones tactiles suivent.
hand-note-panels = Les panneaux s’ouvrent de ce côté.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Arrêter la boutique Kindle
advanced-kindle-store-line = Libère un peu de mémoire. La boutique fonctionne à nouveau après la fermeture.
# A heading over options for developers.
advanced-developer = Développeur
advanced-kw-shaping = ligatures, écritures, polices, freetype, harfbuzz, composition du texte, lettres, lettres liées
advanced-kw-hanging = typographie, marge
advanced-kw-confirm-exit = quitter, fermer, ssh, confirmer avant de quitter
advanced-kw-kindle-store = mémoire, ram, amazon, boutique, services
advanced-kw-developer = débogage, debug

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Équilibré
dark-use = Activer le mode nuit
# The value of the row Dark mode.
dark-mode-on = Activé
dark-mode-off = Désactivé
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Rafraîchir après ce nombre de pages
# A tile under dark-clear-label.
dark-refresh-as-light = Comme en mode clair
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Jamais
dark-chapter-flash-search = Rafraîchir au début des chapitres en mode nuit
dark-pictures = Images et couvertures
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = Moins
dark-cleaner = Plus net
dark-flashes = Clignotements en mode nuit
dark-flashes-note = « Moins » laisse plus de traces. « Plus net » clignote plus souvent.
dark-kw-flashes = préréglage du mode nuit
dark-clear-search = Rafraîchir la page en mode nuit
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Image seule
dark-chapter-tile = Rafraîchir au début des chapitres
dark-pictures-no-flash = Sans clignotement
dark-pictures-screen = Tout l’écran
dark-pictures-search = Images et couvertures en mode nuit
dark-kw-use = nuit
dark-kw-refresh = rémanence, clignotement, rafraîchissement complet en mode nuit
dark-kw-pictures = clignotement, images
# A label: how the page is turned.
display-orientation = Orientation
display-auto-rotate-note = Les modes portrait et paysage conservent leur orientation : seule une rotation de 180° est possible.
display-refresh-every-page = À chaque page
refresh-fast-turns = Défilement rapide
refresh-clear-note = L’encre électronique peut garder des traces des pages précédentes. Un bref clignotement les efface.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = Dans les livres, après ce nombre de pages
refresh-books-search = Rafraîchir la page dans les livres
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = Dans les listes et les menus, après ce nombre de pages
refresh-lists-search = Rafraîchir la page dans les listes et les menus
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Jamais
refresh-swipe-tile = Glisser au lieu de clignoter (essai)
refresh-swipe-search = Glisser au lieu de clignoter
refresh-every-pages =
    { $count ->
        [one] À chaque page
       *[other] Toutes les { $count } pages
    }
refresh-kw-swipe-flashes = glisser au lieu de clignoter, glissement, balayage, animation, clignotement, flash, rémanence, rafraîchissement complet
refresh-kw-fast-turns = vitesse, rapide, défiler, feuilleter, lent, rémanence, clignotement, flash, changement de page
display-page-animation = Animation de page
display-page-animation-note = La nouvelle page arrive en glissant.
advanced-sharper = Lettres plus nettes
advanced-sharper-note = Améliore certaines polices, en dégrade d’autres.
display-kw-hinting = netteté, pixels, grille, glyphes, hinting, hinting de la police
display-kw-orientation = rotation, paysage, portrait
display-kw-auto-rotate = capteur, orientation, portrait, paysage, verrouillage
display-kw-flash = rémanence, clignotement, flash, rafraîchissement complet, pages du livre, menus
display-kw-animation = animation, balayage, changement de page
interface-font-not-found = Police { $font } introuvable ; Inter est utilisée à la place
interface-deep-blacks = Noirs profonds dans les images
interface-deep-blacks-note = Couvertures et images moins grises.
interface-kw-deep-blacks = contraste, noir, sombre, gris, délavé, terne, couvertures, bd, bandes dessinées, manga, images
keyboard-kw-layout = clavier, disposition, langue
keyboard-languages-note = Plusieurs langues peuvent être activées. La touche Globe passe de l’une à l’autre.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } tuile
       *[other] { $count } tuiles
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Touchez une tuile pour voir son rôle.
drawer-edit-drag = Glissez-la pour la déplacer.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = Dans les paramètres rapides, un appui long sur une tuile ouvre ses paramètres.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Ajouter
drawer-edit-take-out = Retirer
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Toujours là
drawer-edit-full = 12 tuiles au maximum. Retirez-en d’abord une.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Hors du panneau
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Active ou désactive le Wi-Fi.
drawer-about-bluetooth = Active ou désactive le Bluetooth. Association dans les paramètres de { $device }.
drawer-about-dark = Texte blanc sur fond noir. Les couvertures et les images ne changent pas.
drawer-about-rotate = Tourne l’écran sur le côté ou à l’envers.
drawer-about-refresh = Fait clignoter l’écran une fois pour effacer les traces.
drawer-about-transfer = Envoyer des livres par Wi-Fi depuis un téléphone ou un ordinateur.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Désactivé : la page ne réagit qu’aux balayages.
drawer-about-exit = Revient aux écrans habituels de { $device }.
drawer-about-settings = Ouvre tous les paramètres.
drawer-about-sleep = Met { $device } en veille, comme le bouton d’alimentation.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Envoie maintenant la page actuelle aux autres appareils.
drawer-about-calibre = Se connecte à Calibre sur un ordinateur.
# When the page is turned.
drawer-about-animation = La nouvelle page arrive en glissant.
# When the screen is cleared.
drawer-about-slide-flash = Fait glisser la page au lieu de la faire clignoter. À l’essai.
drawer-about-deep-blacks = Rend les couvertures et les images moins grises.
drawer-about-screenshot = Enregistre une image de l’écran après 5 secondes.
drawer-about-report = Enregistre un rapport de problème sur { $device }. N’envoie rien.
# The model of the device.
drawer-about-about = Affiche le modèle, la mémoire et l’espace libre.
drawer-about-ssh = Pour les geeks : contrôler { $device } depuis un ordinateur.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = Inverse les deux boutons de page.
help-report = Signaler un problème
help-report-sends = Enregistre un rapport et indique où l’envoyer
help-creating-report = Création du rapport…
# Opens the user guide.
help-open-guide = Guide d’utilisation
help-guide-unread = Impossible de lire le guide d’utilisation. Réinstaller l’application permet de le rétablir.
help-kw-guide = manuel, guide, instructions
help-run-setup = Relancer la configuration
help-setup-about = Main utilisée, changement de page et livres
help-gestures-line = Les gestes à faire dans un livre
help-kw-setup = première utilisation, bienvenue
help-kw-report = créer un rapport de problème, signaler, bug, journal, commentaires, assistance
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Pile
library-preview-icon = Icône
library-folders-about = Les livres des sous-dossiers sont aussi trouvés. Désactiver un dossier masque ses livres, mais conserve leur position de lecture.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books } (dossier masqué)
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, dans { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = Dossier de KOReader, { $books }
library-amazon-books = Livres Amazon
library-amazon-books-line = De la boutique Kindle. Ils s’ouvrent dans le lecteur Amazon
library-amazon-opening = Ouverture dans le lecteur Amazon…
library-amazon-failed = Le lecteur Amazon n’a pas ouvert le livre.
library-amazon-restart = Quittez et relancez l’application pour ouvrir les livres Amazon.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Livres de la boutique
library-store-books-folder = Livres de la boutique
library-store-books-note =
    { $count ->
        [one] { $count } livre protégé par DRM est masqué.
       *[other] { $count } livres protégés par DRM sont masqués.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = numéros de série
library-covers-formats = formats
# A row and a title.
library-koreader-import = Importation depuis KOReader
library-amazon-import = Importation depuis Amazon
library-kw-amazon-books = boutique kindle, kindle store, achetés, achats, kindle unlimited, empruntés, drm, protégés
library-text-files-line = Affiche les livres .txt. Les très petits fichiers et les notes comme README restent masqués.
library-kw-store-books = kobo, kepub, drm, protégés, masqués, boutique, achats
library-kw-koreader = progression, positions, koreader, importer, importation, surlignages, amazon
library-kw-amazon-import = progression, positions, kindle, amazon, importer, importation
library-reset-stats = Réinitialiser les statistiques de lecture
library-reset-stats-title = Réinitialiser toutes les statistiques de lecture ?
library-reset-stats-message = Le temps de lecture, les pages lues et les sessions de tous les livres seront supprimés, ainsi que vos séries de jours consécutifs et votre calendrier. Les dates de fin de lecture et votre objectif quotidien sont conservés. Cette action est irréversible.
library-kw-reset-stats = statistiques, temps de lecture, jours consécutifs, effacer, supprimer, recommencer, réinitialiser les statistiques de lecture
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Ajouter des livres
# The value of the row Catalogs: there are none.
catalog-none = Aucun
catalog-count =
    { $count ->
        [one] { $count } catalogue
       *[other] { $count } catalogues
    }
# A button and a title.
catalog-add = Ajouter un catalogue
catalog-none-note = Un catalogue est une bibliothèque sur Internet ou à la maison. Ajoutez-en un pour télécharger ses livres.
# A row; its value is a folder.
catalog-save-to = Enregistrer les livres dans
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Dossier contenant le plus de livres
# The same as a value, with less room.
catalog-folder-default-row = Dossier avec le plus de livres
# The value when no folder has books yet.
catalog-folder-auto = Dossier par défaut
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Type
# A catalog of another kind.
catalog-preset-other = Autre
catalog-name = Nom
catalog-name-and-password = Nom et mot de passe
# The value of Name and password: the catalog needs none.
catalog-login-none = Aucun
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Aucune adresse
catalog-address = Adresse
catalog-username = Nom d’utilisateur
catalog-password = Mot de passe
# In the empty field, when a password is saved.
catalog-password-keep = Laisser vide pour garder le mot de passe actuel
catalog-test-connection = Tester la connexion
# The value of "Test the connection".
catalog-test-checking = Vérification…
# What the test found: the catalog answers.
catalog-test-works = Réussi
catalog-test-wifi-off = Le Wi-Fi est désactivé. Activez-le, puis réessayez.
catalog-test-login = Nom d’utilisateur ou mot de passe incorrect
catalog-test-forbidden = Le serveur a refusé l’accès à ce catalogue
catalog-test-not-a-catalog = Cette adresse ne correspond pas à un catalogue OPDS
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = Le catalogue n’a pas répondu
catalog-no-answer-home = { $host }. Vérifiez que l’ordinateur est allumé et connecté au même Wi-Fi.
catalog-no-answer-web = { $host }. Ce réseau n’a peut-être pas accès à Internet.
catalog-check-login = { $host }. Vérifiez les identifiants dans Paramètres → Bibliothèque → Catalogues.
catalog-test-unreachable = Impossible de joindre le serveur à cette adresse.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Non défini
# A button: takes the catalog off the list.
catalog-remove = Retirer
catalog-remove-title = Retirer le catalogue ?
catalog-remove-message = Retirer « { $name } » ? Les livres téléchargés restent dans la bibliothèque. Cette action est irréversible.
catalog-save-failed = Impossible d’enregistrer le catalogue
catalog-not-encrypted = Ce catalogue n’est pas chiffré : d’autres personnes sur le réseau peuvent lire le mot de passe.
catalog-kw-open = opds, calibre, livres en ligne, télécharger des livres
catalog-kw-add = nouveau catalogue, opds
catalog-kw-save-to = dossier de téléchargement, emplacement des livres
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, type, préréglage
catalog-kw-name = nom du catalogue
catalog-kw-address = url opds, adresse du serveur
catalog-kw-login = nom d’utilisateur, mot de passe
catalog-kw-test = vérifier la connexion
catalog-kw-remove = supprimer le catalogue
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Ajouter un catalogue
# In place of the catalog’s list.
catalog-loading = Chargement…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = Chercher dans { $name }
# The title of the page with what a search found.
catalog-search-for = « { $words } »
catalog-truncated =
    { $limit ->
        [one] Affichage de { $limit } entrée ; la liste se poursuit sur le serveur
       *[other] Affichage des { $limit } premières entrées ; la liste se poursuit sur le serveur
    }
catalog-search-failed = Impossible de récupérer la recherche de ce catalogue
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Télécharger
catalog-sample = Extrait
catalog-other-files = Autres fichiers
# Stops the download of a book.
catalog-book-stop = Arrêter
# What a catalog says about a book: each stands before its value.
catalog-about-series = Série
catalog-about-language = Langue
catalog-about-subject = Sujet
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Fichiers
# Under a file’s format, before its size.
catalog-file-best = Idéal pour lire
# Little room: not longer than the English.
catalog-file-amazon = Lecteur Amazon aussi
catalog-file-sample = Premiers chapitres
catalog-file-sample-line = Extrait, { $format }
catalog-not-available = Non disponible dans { -app-name }
catalog-book-gone = Ce livre ne se trouve plus dans la bibliothèque
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = Déjà ajouté
catalog-row-downloading = Téléchargement, { $percent } %
# The download failed.
catalog-row-failed = Échec
# The download hasn’t started.
catalog-state-waiting = En attente
catalog-state-finishing = Finalisation…
catalog-sheet-error = { $error }
catalog-err-login = Nom d’utilisateur ou mot de passe incorrect
catalog-err-wifi-off = Activez le Wi-Fi pour télécharger ce livre
catalog-err-not-connected = Connexion au Wi-Fi…
catalog-err-no-connection = Impossible de se connecter au Wi-Fi
catalog-err-unreachable = Impossible de joindre le catalogue
catalog-err-timeout = Le catalogue a mis trop de temps à répondre
catalog-err-busy = Le catalogue est occupé. Réessayez plus tard
catalog-err-status = Le serveur a répondu avec le code { $code }
catalog-err-forbidden = Le serveur a refusé ce téléchargement
catalog-err-not-found = Ce livre ne figure plus dans le catalogue
catalog-err-too-large = Ce livre est trop volumineux pour être téléchargé
catalog-err-space = Espace insuffisant sur { $device }
catalog-err-live-edited = Les données ont changé. Relancez le téléchargement
catalog-err-unsupported = { -app-name } ne peut pas lire ce format
catalog-err-unknown-catalog = Ce catalogue n’est plus enregistré
catalog-err-disk = Impossible d’enregistrer le livre
catalog-web-invalid = Vérifiez le nom, l’adresse et les identifiants, puis réessayez.
catalog-web-not-found = Ce catalogue n’est plus enregistré
catalog-web-save-failed = Impossible d’enregistrer le catalogue.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = livres récents
# The value when Home shows only the open book.
home-current-only = Seul le livre en cours
home-recent-books = Livres récents
home-kw-recent = commencer à lire, étagère, couvertures
home-kw-stats = statistiques, temps, jours consécutifs, carte, statistiques de lecture
home-kw-goal = objectif, but, cible, minutes, pages, jours consécutifs, objectif quotidien
home-value-stats = stats
# A heading and a switch: how long was read today.
home-today = Lecture du jour
home-today-search = Lecture du jour sur l’accueil
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Objectif quotidien : { $goal }
# A button: deletes the statistics.
home-reset-stats = Effacer les stats
home-reset-stats-note = Supprime le temps de lecture et les séries de jours. Demande confirmation.
covers-folder-previews = Aperçus des dossiers
covers-stretch = Étirer les couvertures
covers-series-badges = Numéros de série
covers-kw-previews = miniatures
covers-kw-stretch = proportions, marges, bordures, ajustement
covers-kw-series = badges
covers-format-tags = Formats des livres
covers-kw-formats = pdf, epub, cbz, fb2, type de fichier, extension, badges
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Piles
covers-value-latest = Dernier lu
covers-value-icons = Icônes
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Apparence des dossiers
# Its cover stands for the folder.
covers-last-read = Le dernier livre lu
# A heading over what is shown on a cover.
covers-on = Sur les couvertures
# A switch: each book of a series shows its number on the cover.
covers-series = Séries
# A switch: the kind of file, such as PDF.
covers-format = Format
covers-format-note = Une petite étiquette, comme PDF ou FB2, sur la couverture.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Étirer pour remplir
# A heading: how far a book is read, under its cover.
covers-progress = Progression
# A solid line, or dots.
covers-bar-line = Ligne
covers-bar-dots = Points
# A switch: the line is longer for longer books.
covers-bar-longer = Plus longue pour les longs livres
progress-style-search = Style de la barre de progression
progress-length = Barre proportionnelle à la longueur du livre
progress-kw-style = lecture, pourcentage, points, style
progress-kw-length = taille, pages, selon la longueur
# A button and a title.
folders-add = Ajouter un dossier
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Obtenir des dictionnaires

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Barres supérieure et inférieure
page-layout-top = Barre supérieure
page-layout-bottom = Barre inférieure
page-layout-progress-only = Ligne de progression uniquement
page-layout-none = Aucune barre
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Toucher pour la page précédente
zones-side = Bande étroite
zones-half = Moitié de la page
zones-swipes-note = Le balayage fonctionne toujours.
# Under the choice Off of Tapping the page.
zones-off-note = Seuls les balayages fonctionnent. De côté : tourner la page ; vers le haut : menu ; vers le bas : paramètres rapides. Les liens s’ouvrent toujours au toucher.
zones-kw-label = tactile, tourner les pages, gaucher
zones-kw-corner = retirer un marque-page, marque-page, toucher le coin supérieur droit
zones-kw-word-mark = repère de lecture, toucher deux fois, double appui, où je me suis arrêté, toucher deux fois un mot, marquer la position
zones-kw-rtl = rtl, arabe, hébreu, droite à gauche, sens, inverser le sens de changement de page pour les livres de droite à gauche
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Retour
tap-zone-menu = Menu
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Pages à l’écran
pages-book = Pages du livre
pages-numbers = Numéros de page
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = Pour le Sommaire, les Notes et la Recherche. Le numéro en bas de la page se règle dans « Page ».
pages-notes-out-search = Ne pas compter les notes dans la progression
pages-notes-skip-search = Sauter les notes en tournant les pages
# How many letters make one page.
pages-letters = Lettres par page
pages-letters-label = Si un livre n’a pas de numéros de page
pages-notes-label = Notes à la fin d’un livre
pages-notes-out = Ne pas les compter dans la progression
pages-notes-skip = Les sauter en tournant les pages
pages-kw-chars = pages générées, caractères, pages du livre, pagination stable, caractères par page, lettres par page
pages-kw-hide-notes = notes de bas de page, notes de fin, masqué, non linéaire, pourcentage
pages-kw-skip-hidden = notes de bas de page, notes de fin, notes, non linéaire, changement de page
reading-swap-buttons = Inverser les boutons de changement de page
reading-swap-buttons-note = Chaque bouton tourne les pages dans le sens inverse.
reading-double-tap = Toucher deux fois pour tourner les pages
reading-double-tap-note = Touchez deux fois le dos ou le côté du Kindle pour passer à la page suivante.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Tourner les pages
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Activé
# They do nothing.
tap-turns-off = Désactivé
reading-fast-turns-line = Les pages défilent en qualité réduite, puis deviennent nettes.
reading-rtl-turns = Sens inversé pour les livres de droite à gauche
reading-koreader = Vérifier la progression dans KOReader
reading-kw-swap = inverser, touches
reading-kw-double-tap = toucher, dos, bord, geste, page suivante
reading-kw-koreader = synchronisation, position, koreader, progression, vérifier
highlights-kw-style = soulignement, texte barré
highlights-kw-colour = couleur
# A heading over the style and the colour of new highlights.
highlights-new = Nouveaux surlignages
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Marqueur
highlights-style-search = Style des nouveaux surlignages
highlights-colour-search = Couleur des nouveaux surlignages
# A heading over the marks a tap makes.
highlights-marks = Repères
highlights-reading-mark = Repère de lecture : toucher un mot deux fois
highlights-corner = Marque-page : toucher le coin du haut
text-value = { $font }, { $size } pt
text-sample-1 = La mer, étale et pâle dans la lumière du matin, s’étendait sous une file de mouettes qui viraient lentement au-dessus de la digue.
text-sample-2 = Elle plia la lettre deux fois, la glissa entre les pages et emprunta le sentier de la falaise avant que la brume se lève.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Couverture du livre
sleep-show-pictures = Images
# Pictures come one after another, by their names.
sleep-order-in-order = Dans l’ordre
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = Remplir
# The same for a picture.
sleep-picture-fill = Remplir
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = Blanc
sleep-bg-black = Noir
sleep-subfolders-note = Les images placées dans les sous-dossiers de verso/sleep ne sont pas utilisées.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Afficher
sleep-show-search = Contenu de l’écran de veille
# A heading in Settings, Screen.
sleep-heading = En veille
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Couverture
sleep-cover-search = Couverture de veille
sleep-pictures-search = Images de veille
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Couverture dans un livre, sinon images
# A tile and a value: all of the cover shows.
sleep-size-whole = Entière
# The same for a picture.
sleep-picture-whole = Entière
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Bords noirs
sleep-sides-white = Bords blancs
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Entière, bords noirs
sleep-cover-value-white = Entière, bords blancs
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Affichage
# In random order.
sleep-order-shuffled = Au hasard
# A tile that opens the choice of one picture.
sleep-always-one = Toujours la même
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Taille
sleep-behind-label = Derrière l’image
# Behind a picture stays the page that showed before.
sleep-bg-page = Page
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Placez des images dans verso/sleep par USB ou transfert Wi-Fi.
sleep-pictures-count =
    { $ready ->
        [0] Aucune image pour l’instant : la couverture du livre s’affiche. Placez des fichiers PNG ou JPEG dans verso/sleep par USB ou transfert Wi-Fi.
        [one] { $ready } image. Ajoutez-en dans verso/sleep par USB ou transfert Wi-Fi.
       *[other] { $ready } images. Ajoutez-en dans verso/sleep par USB ou transfert Wi-Fi.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Aucune image pour l’instant : la couverture du livre s’affiche. Ignorées : { $skipped }. Placez des fichiers PNG ou JPEG dans verso/sleep par USB ou transfert Wi-Fi.
        [one] { $ready } image. Ignorées : { $skipped }. Ajoutez-en dans verso/sleep par USB ou transfert Wi-Fi.
       *[other] { $ready } images. Ignorées : { $skipped }. Ajoutez-en dans verso/sleep par USB ou transfert Wi-Fi.
    }
sleep-kw-cover = écran de veille, économiseur d’écran, fond d’écran, couverture, remplir, recadrer, bandes, bords, blanc, noir
sleep-kw-pictures = écran de veille, économiseur d’écran, fond d’écran, photo, image, aléatoire, hasard, ordre, sélection, fixe, unique, ajuster, arrière-plan, transparent
sleep-cover-fill-search = Couverture de veille en plein écran
sleep-cover-background-search = Fond de la couverture de veille
sleep-order-search = Ordre des images de veille
# A row: the one picture that shows.
sleep-picture = Image
sleep-fit-search = Ajustement de l’image de veille
sleep-background-search = Arrière-plan de l’image de veille
sleep-kw-show = écran de veille, économiseur d’écran, fond d’écran, couverture, images
sleep-kw-cover-fill = économiseur d’écran, recadrage, zoom, échelle, bandes, ajustement
sleep-kw-cover-background = économiseur d’écran, blanc, noir, bandes
sleep-kw-order = économiseur d’écran, mélange, aléatoire, unique, fixe
sleep-kw-fit = économiseur d’écran, recadrage, échelle
sleep-kw-background = économiseur d’écran, transparent, superposition, blanc, noir

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = Reste { $time } dans ce chapitre
sleep-line-book-time = Reste { $time } dans le livre
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Dernière page de ce chapitre
        [one] { $number } page restante dans ce chapitre
       *[other] { $number } pages restantes dans ce chapitre
    }
sleep-line-book-pages =
    { $count ->
        [0] Dernière page du livre
        [one] { $number } page restante dans le livre
       *[other] { $number } pages restantes dans le livre
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Dernière page
        [one] { $number } page restante
       *[other] { $number } pages restantes
    }
# A row and a title: a line of text about the book.
sleep-line = Ligne sous la couverture
sleep-line-show = L’afficher
sleep-line-show-search = Afficher la ligne sous la couverture
# The value of the row Line under the cover: there is no line.
sleep-line-off = Désactivé
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = Dans ce chapitre
sleep-line-book = Dans le livre
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Ligne de progression
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Temps restant
sleep-line-pages-left = Pages restantes
sleep-line-title = Titre
sleep-line-percent = Pourcentage
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Aucune
sleep-line-progress-chapter = Chapitre
sleep-line-progress-book = Livre
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = temps restant
sleep-line-summary-pages = pages restantes
sleep-line-summary-title = titre
sleep-line-summary-percent = pourcentage
sleep-line-summary-progress = progression
# The line under the cover of a finished book.
sleep-line-finished = Terminé
sleep-kw-line = veille, écran de veille, économiseur d’écran, progression, barre, temps restant, minutes, pourcentage, pages, chapitre, titre

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = Google Traduction est actif. Votre clé DeepL { $tier } reste enregistrée si vous revenez à DeepL.
translate-note-deepl-with-key = Utilise votre clé API DeepL { $tier } enregistrée. Google Traduction prend le relais pour les langues non prises en charge par DeepL.
# A row and a title; its value is Google or DeepL.
translate-title-with = Traduire avec
translate-note-key = Google fonctionne tout de suite. DeepL exige une clé gratuite, fournie sur son site.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Saisir la clé
translate-change-the-key = Changer la clé
translate-remove-the-key = Supprimer la clé
translate-send-key = L’envoyer par Wi-Fi
translate-send-key-search = Envoyer la clé DeepL par Wi-Fi
translate-deepl-key = Clé API DeepL
translate-key-saved = Clé API DeepL enregistrée
translate-enter-api-key = Saisissez une clé API
# A heading over Google and DeepL.
translate-provider = Service
translate-provider-search = Service de traduction
translate-remove-key-search = Supprimer la clé DeepL
translate-key-removed = Clé API DeepL supprimée
translate-kw-provider = deepl, google
translate-kw-key = jeton
translate-kw-transfer = coller, clé
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } disponible
# A button: opens the question about the update.
updates-button = Mettre à jour
# The top of Updates: the version that is ready, and the line under it.
updates-ready = { -app-name } { $version } est disponible
updates-size-and-date = { $size }, version du { $date }.
updates-file-ready = Prêt à être installé depuis un fichier sur { $device }.
updates-file-waiting = Sur { $device }, en attente d’autres fichiers.
updates-you-skipped = Version ignorée.
updates-you-have = Version installée : { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Version de développement installée : { $version }.
# In place of a version that is ready.
updates-up-to-date = À jour
# A row: what changed in every version.
updates-all-changes = Historique
# A button: this version isn’t offered again.
updates-skip = Ignorer celle-ci
updates-refused-older = { $name } est destiné à une version antérieure de { -app-name }.
updates-refused-not-release = { $name } n’est pas une archive ZIP de { -app-name } 0.6.0 ou d’une version ultérieure.
updates-refused-needs-newer = { $name } nécessite une version plus récente de { -app-name }.
updates-refused-not-ours = { $name } a été ignoré, car ce n’est pas une version officielle de l’application.
updates-refused-damaged = { $name } est endommagé.
updates-dev-on = Mode développeur activé
updates-dev-off = Mode développeur désactivé
updates-dev-off-restart = Mode développeur désactivé. Redémarrez { $device } pour rétablir la mise en veille.
updates-install-search = Installer la mise à jour
# A row; its value is the version’s number.
updates-version = Version
# A row and a heading.
updates-check = Rechercher des mises à jour
# A button.
updates-check-now = Vérifier
updates-checked = Vérification : { $when }
# A row and a title.
updates-whats-new = Nouveautés
updates-auto-off = Désactivée. { -app-name } recherche les mises à jour uniquement sur demande.
updates-auto-dev = Désactivée pour les installations de développement.
# Under updates-auto-check.
updates-auto-when = Au démarrage ou à la sortie de veille, si le Wi-Fi est activé
updates-auto-check = Vérifier automatiquement
updates-auto-check-search = Vérifier automatiquement les mises à jour
updates-go-back = Revenir à la version { $version }
updates-kw-version = à propos, build, compilation
updates-kw-check = mise à niveau, nouvelle version
updates-kw-whats-new = notes de version, changements
updates-kw-go-back = retour en arrière, version précédente
# Under Wi-Fi, while it changes.
wifi-note-turning-on = Activation…
wifi-note-turning-off = Désactivation…
wifi-note-checking = Vérification du Wi-Fi…
wifi-note-on-ssh = Activé. Désactiver le Wi-Fi arrête aussi le serveur SSH.
wifi-note-unknown = Impossible de lire l’état du Wi-Fi. Rouvrez les paramètres pour réessayer.
wifi-auto-label = Wi-Fi automatique
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Activé
# A tile, and the value of the row Wi-Fi.
wifi-off = Désactivé
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Automatique
wifi-off-about = Reste désactivé jusqu’à son activation.
wifi-on-about = Reste activé.
wifi-automatic-about = S’active seulement en cas de besoin. Économise la batterie.
wifi-note-until-sleep = Activé jusqu’à la mise en veille de { $device }, puis automatique.
wifi-transfer = Transfert Wi-Fi
transfer-ask-code = Demander un code
transfer-ask-code-note = Désactivé : sur ce Wi-Fi, chacun peut envoyer des livres et voir la bibliothèque
wifi-kw-wifi = sans fil, réseau, internet
wifi-kw-auto = sans fil, réseau, wi-fi automatique, wifi
wifi-kw-transfer = téléverser, envoyer, ordinateur, navigateur, exiger un code, demander un code
wifi-kw-code = demander un code, exiger un code, code, pin, mot de passe, appairage, connexion
wifi-kw-ssh = terminal, accès à distance, développeurs, serveur SSH
# Under SSH, while it changes.
ssh-note-starting = Démarrage…
ssh-note-stopping = Arrêt…
ssh-note-off = Pour les geeks : contrôler { $device } depuis un ordinateur.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    ou root@{ $ip }. Le serveur reste actif après la fermeture de { -app-name }. Arrêtez-le pour économiser la batterie.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    Le serveur reste actif après la fermeture de { -app-name }. Arrêtez-le pour économiser la batterie.
ssh-note-waiting-wifi = Activé. En attente de la connexion Wi-Fi…
ssh-note-no-wifi-connection = Activé, mais le Wi-Fi n’est pas connecté. Vérifiez le réseau dans les paramètres de { $device }.
ssh-note-no-network = Activé, mais aucun réseau n’est disponible. Activez le Wi-Fi pour vous connecter.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Automatique
sync-dir-manual = Manuel
# A choice: another server than the ones named.
sync-preset-another = Autre
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Désactivé
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = à l’instant
sync-ago-minutes =
    { $count ->
        [one] il y a { $count } min
       *[other] il y a { $count } min
    }
sync-ago-hours =
    { $count ->
        [one] il y a { $count } heure
       *[other] il y a { $count } heures
    }
sync-ago-earlier = plus tôt
sync-note-wrong-login = Nom d’utilisateur ou mot de passe incorrect. La synchronisation automatique est suspendue jusqu’à ce que vous modifiiez les identifiants.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Synchronisation : { $when }.
sync-note-unreachable = Impossible de joindre le serveur. Dernière tentative : { $when }.
sync-note-error = { $error }. Dernière tentative : { $when }.
sync-note-idle = Envoie les positions qui ne l’ont pas encore été et vérifie celle du livre ouvert.
# A button.
sync-now = Synchroniser maintenant
sync-server-label = Synchro par serveur
sync-off-note = Reprenez votre lecture sur un téléphone, un lecteur Web ou une autre liseuse via un serveur de synchronisation BookOrbit ou KOReader.
sync-amazon = Synchro avec le lecteur Amazon
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Garder la même position
sync-amazon-row = Lecteur Amazon
sync-amazon-line = Garde la même page dans les deux.
sync-koreader-line = Si le livre y a été lu en dernier, propose d’aller à cette page.
sync-devices-line = Reprendre la lecture à la même page. Compte nécessaire.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Synchronisation
sync-when = Quand
sync-when-search = Quand synchroniser
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = ouverture
sync-when-waking = réveil
sync-when-closing = fermeture
sync-kw-when = synchronisation, sync, synchro, options, automatique, manuel, ouvrir, réveil, sortie de veille, intervalle, wi-fi, wifi, batterie
# The tiles of the panel When.
sync-get-label = Récupérer la dernière position
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = Ouverture d’un livre
sync-get-wake = Sortie de veille
# A heading: when the place is sent to the server.
sync-send-label = Envoyer la position
sync-send-closing = Fermeture d’un livre ou mise en veille
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = Aussi pendant la lecture
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Désactivé
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [one] Chaque minute
       *[other] Toutes les { $count } minutes
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Batterie minimale pour activer le Wi-Fi et synchroniser
sync-what-to-send = Données à envoyer
sync-what-to-send-search = Données à envoyer au serveur
sync-kw-what = synchronisation, sync, synchro, surlignages, notes, titre, auteur, détails, métadonnées
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Position
sync-send-value-highlights = surlignages
sync-send-value-details = titre
sync-send-highlights-tile = Surlignages et notes
sync-send-details-tile = Titre et auteur
sync-send-only-place = Ce serveur n’accepte que la position.
sync-send-with-place = Envoyés avec la position.
sync-send-not-encrypted = Ce serveur n’est pas chiffré : d’autres personnes sur le réseau peuvent lire ces données.
sync-same-book = Reconnaître un même livre
sync-kw-match = synchronisation, correspondance, identifier, nom de fichier, contenu, document, binaire, calibre, identifier les livres par
# How the same book is recognised on two devices.
sync-match-contents = Par le contenu du fichier
sync-match-filename = Par le nom du fichier
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Importer une fois
sync-from-koreader = Depuis KOReader
sync-from-koreader-line = Copie la dernière page de chaque livre et les surlignages
sync-from-amazon = Depuis le lecteur Amazon
sync-from-amazon-line = Copie la dernière page de chaque livre
sync-kw-amazon = synchronisation, sync, synchro, position, progression, kindle, amazon
sync-kw-sync = synchronisation, sync, synchro, position, progression, bookorbit, koreader, crosspoint, readest, serveur
sync-kw-send = synchronisation, position, automatique, manuel, transmettre
sync-kw-actions = vérifier, envoyer
sync-koreader-note = Serveur public de KOReader. Créez d’abord votre compte dans KOReader.
sync-bookorbit-note = Utilisez les identifiants indiqués dans BookOrbit, sous Paramètres → KOReader.
sync-crosspoint-library-note = Créez d’abord un compte dans l’application CrossPoint Sync ou sur son site Web. Par défaut, l’application masque les livres sans titre ni nom de fichier.
# Rows and fields for the login to the server.
sync-username = Nom d’utilisateur
sync-password = Mot de passe
sync-test-the-connection = Tester la connexion
# The value of Test the connection.
sync-test-running = Test en cours…
sync-test-works = Réussi
sync-enter-password = Saisissez un mot de passe
sync-server-search = Serveur de synchronisation
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Serveur de synchro
# In place of an address or a login that isn’t typed yet.
sync-not-set = Non défini
sync-address = Adresse
sync-address-search = Adresse du serveur de synchronisation
sync-login = Nom d’utilisateur et mot de passe
sync-name-and-password = Nom et mot de passe
sync-password-missing = Mot de passe manquant
sync-test-unreachable = Impossible de joindre le serveur.
sync-test-error = { $error }.
sync-test-bookorbit-login = Nom d’utilisateur ou mot de passe incorrect. Utilisez les identifiants indiqués dans « Paramètres → KOReader » dans BookOrbit, et non ceux de votre compte BookOrbit.
sync-server-kw-preset = bookorbit, koreader, crosspoint, kosync
sync-server-kw-address = serveur, url
sync-server-kw-login = connexion, compte, nom d’utilisateur
sync-server-kw-test = vérifier, identifiants
sync-readest-note = Seules les positions de lecture des EPUB sont synchronisées. Readest les applique à la prochaine ouverture du livre.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Se connecter avec Readest
sync-readest-sign-in-again = Se reconnecter
sync-readest-account = Connecté en tant que { $username }
sync-readest-getting-code = Obtention d’un code…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Scannez le code QR ou ouvrez { $link } et saisissez ce code :
sync-readest-waiting = En attente de confirmation…
sync-readest-sign-out = Se déconnecter
sync-readest-signing-out = Déconnexion…
sync-readest-sign-out-anyway = Se déconnecter quand même
sync-readest-signed-out = Readest a fermé la session sur l’appareil { $device }
sync-readest-note-signed-out = Readest a fermé la session sur l’appareil { $device }. La synchronisation automatique reprendra lorsque vous vous reconnecterez.
sync-readest-err-expired = Le code de connexion a expiré
sync-readest-err-refused = Readest a refusé la connexion
sync-readest-err-network = Impossible de joindre Readest : { $error }
sync-readest-err-status = Readest a renvoyé le code { $code }
sync-readest-err-unreadable = Impossible de lire la réponse de Readest
sync-readest-err-storage = Impossible d’enregistrer les données de connexion à Readest
sync-readest-err-key-id = L’identifiant de la clé Readest enregistrée est invalide
sync-send-details = Envoyer les informations des livres
sync-server-kw-details = synchronisation, métadonnées, titre, auteur, nom de fichier
sync-send-highlights = Envoyer les surlignages
sync-send-highlights-readest-note = Les notes, les couleurs et les modifications ne sont pas transférées.
sync-send-highlights-unsupported = Le serveur ne prend pas en charge les surlignages.
sync-server-kw-highlights = synchronisation, surlignages, notes, extraits
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Jamais
sync-opt-always = Toujours
sync-opt-check-open = Vérifier à l’ouverture d’un livre
sync-opt-check-wake = Vérifier à la sortie de veille de { $device }
sync-opt-send-reading = Envoyer pendant la lecture
sync-opt-turn-wifi = Activer le Wi-Fi pour synchroniser
sync-opt-wifi-manual-note-place = S’applique uniquement avec le Wi-Fi automatique (Paramètres → Général → Wi-Fi).
sync-opt-kw-check-open = synchronisation, vérifier, ouvrir, livre
sync-opt-kw-check-wake = synchronisation, vérifier, réveil, veille
sync-opt-kw-send-every = synchronisation, envoyer, intervalle, lecture, minutes
sync-opt-kw-wifi = synchronisation, sans fil, batterie
sync-opt-match-note = Choisissez la même option que sur vos autres appareils.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Impossible de lire les paramètres des dossiers de dictionnaires. La recherche est limitée au dossier de { -app-name }. { $error }
dicts-warn-folder-absent = { $folder } n’est pas disponible.
dicts-warn-folder-limit = { $folder } contient trop de fichiers ; certains dictionnaires peuvent manquer.
dicts-warn-sets-not-added = Impossible d’ajouter les nouveaux dictionnaires aux groupes. { $error }
dicts-warn-prefs-unreadable = Impossible de lire les préférences des dictionnaires. Tous les dictionnaires sont donc activés dans leur ordre de détection. Modifier un dictionnaire remplace les préférences enregistrées. { $error }
dicts-err-forget-found = Seul un dictionnaire manquant peut être oublié. Touchez d’abord Actualiser dans Dossiers.
dicts-err-delete-failed = Impossible de supprimer le dictionnaire. { $error }
dicts-err-delete-missing = Ce dictionnaire n’est plus installé.
dicts-err-delete-not-native = Seul un dictionnaire du dossier de { -app-name } peut être supprimé ici.
dicts-err-delete-read-detail = Impossible de lire les dictionnaires installés.
dicts-err-delete-stopped = Le service de dictionnaires s’est arrêté. Réessayez.
dicts-err-prefs-reread = Les préférences des dictionnaires sont de nouveau lisibles. Rien n’a été modifié. Refaites la modification.
dicts-err-prefs-too-big = Les préférences des dictionnaires dépassent la limite de 1 Mio. Supprimez d’abord les groupes inutilisés ou oubliez les dictionnaires manquants.
dicts-assigned-to = Attribué à { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Intégré
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Activé
dicts-dictionary-off = Désactivé
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Taille du texte
# A button.
dicts-delete = Supprimer
dicts-delete-dictionary-message = Supprimer « { $name } » ? Ses fichiers seront supprimés du dossier de dictionnaires de { -app-name } et il sera oublié dans tous les groupes. Cette action est irréversible.
dicts-delete-dictionary-title = Supprimer le dictionnaire
dicts-delete-set-message = Supprimer « { $name } » ? L’ordre, l’état d’activation et les langues de ce groupe seront supprimés. Les livres qui l’utilisaient passeront au groupe de leur langue ou au groupe Par défaut.
dicts-delete-set-title = Supprimer le groupe
dicts-deleting = Suppression…
dicts-details = Détails
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Emplacement
dicts-details-file-in-folder = Le fichier { $file }, dans le dossier { $folder }.
# A label; the reason is under it.
dicts-details-not-read = Lecture impossible
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = Les mots de cette langue n’ont pas de formes de base tant que la lecture échoue. Actualiser, dans Dossiers, permet de réessayer.
dicts-details-from-get-more = Depuis « En obtenir plus »
# The page of a language’s word forms.
dicts-details-forms-from = Origine
dicts-details-hunspell = Le dictionnaire Hunspell { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Fichiers du dossier hunspell
# A label over files that aren’t used.
dicts-details-unused = Non utilisés
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Cette langue a ses propres formes des mots.
dicts-details-unused-first = { $files }. Seul le premier par ordre alphabétique est utilisé.
dicts-edit-language-codes = Modifier les codes de langue
dicts-editor-languages-placeholder = Codes de langue
dicts-enter-set-name = Saisissez un nom de groupe
# A row and a title.
dicts-folders = Dossiers
dicts-hint-new = Dans un nouveau groupe, tous les dictionnaires sont désactivés. Activez-les dans l’ordre où vous souhaitez les consulter.
dicts-invalid-language-tag = Code de langue non valide
# A label; the languages are beside it.
dicts-languages = Langues
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Préparation nécessaire
dicts-not-read = Erreur de lecture
# A dictionary whose files aren’t there any more.
dicts-missing = Manquant
dicts-missing-details = Ce dictionnaire n’est plus sur le disque. Sa position et son état d’activation sont conservés dans chaque groupe jusqu’à ce que vous l’oubliiez.
# A button: a new set of dictionaries.
dicts-new-set = Nouveau groupe
dicts-not-installed = Non installé
dicts-note-checking = Vérification des dictionnaires…
dicts-note-empty-set = Aucun dictionnaire trouvé. Ajoutez un dossier ou copiez des fichiers StarDict dans le dossier de dictionnaires de { -app-name }.
dicts-wordforms-note = Maintenez le doigt sur « allait » : le dictionnaire trouve « aller ».
dicts-problems-title = Problèmes de dictionnaires
dicts-retry-reading = Réessayer la lecture
dicts-save-prefs-error = Impossible d’enregistrer les préférences des dictionnaires : { $error }
# The name of the set for every language without its own.
dicts-set-default = Par défaut
dicts-set-no-languages = Aucune langue attribuée
dicts-title = Dictionnaires
# A row and a title: dictionaries to download.
dicts-title-get-more = En obtenir plus
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Groupes par langue
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Touchez pour voir ce qui n’a pas pu être lu
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Recherche
# A field: what the set is called.
dicts-set-name = Nom
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } mot.
       *[other] { $shown } mots.
    }
dicts-from-get-more = Depuis « En obtenir plus ».
dicts-in-folder = Dans { $folder }.
dicts-delete-pack-message = Supprimer « { $name } » ? Il peut être téléchargé à nouveau depuis « En obtenir plus ».
dicts-missing-note = Manquant. Ses fichiers ne sont plus là.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Monter
dicts-move-down = Descendre
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Oublier
dicts-cannot-move = Impossible de déplacer ce dictionnaire. Touchez Actualiser dans Dossiers, puis réessayez.
# The size of the text in a lookup.
dicts-lookup-same-size = Comme dans le livre
dicts-lookup-same-search = Texte de la recherche comme dans le livre
dicts-lookup-size-search = Taille du texte de la recherche
dicts-sets-default-sub = Pour toutes les autres langues
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } activé
       *[other] { $count } activés
    }
dicts-sets-note = Chaque groupe a ses propres dictionnaires et leur ordre.
dicts-new-set-search = Nouveau groupe de dictionnaires
dicts-languages-note = Les livres dans ces langues utilisent ce groupe. Une langue n’a qu’un groupe : l’activer ici la retire de l’autre.
dicts-kw-get-more = obtenir des dictionnaires, télécharger, installer, wiktionnaire, wiktionary, synonymes, thésaurus
dicts-kw-lookup-size = fiche de recherche, petite fiche, taille de police, taille du texte, automatique, fenêtre
dicts-kw-sets = groupes de dictionnaires, langues, ordre, attribuer
dicts-kw-wordforms = hunspell, formes de base, radicaux, conjugaison, déclinaison, flexion, russe
dicts-kw-folders = stardict, relancer la recherche, actualiser, analyser, koreader, fichiers
dicts-title-new-set = Nouveau groupe
dicts-title-set = Groupe de dictionnaires
dicts-title-set-languages = Langues du groupe
dicts-unavailable = Ce dictionnaire n’est plus disponible
dicts-unreadable-tap = Lecture impossible · Touchez pour afficher les détails
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Formes des mots
dicts-wordforms-builtin-detail = Intégré à { -app-name }.
dicts-wordforms-details-title = Formes des mots ({ $language })
dicts-wordforms-unsupported-note = Le dictionnaire Hunspell { $dictionary } utilise l’encodage { $encoding }, que l’application ne peut pas lire : les mots de cette langue n’ont donc pas de formes de base. Installez-en une copie en UTF-8, puis touchez Actualiser dans Dossiers.
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } élément à vérifier
       *[other] { $count } éléments à vérifier
    }
# The value of the row Word forms.
dicts-wordforms-none = Aucune installée
dicts-wordforms-not-installed-note = Non installées. Quand une version propose les formes des mots de cette langue, elles se trouvent dans Paramètres → Général → Mises à jour → Téléchargements.
dicts-wordforms-offer-sub = Non installé · Téléchargement de { $size }
dicts-wordforms-russian-available = Russe disponible
dicts-wordforms-unsupported-sub = Encodage { $encoding } non pris en charge · Utilisez une copie en UTF-8
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Surligner
lookup-action-note = Note
lookup-action-search = Chercher
lookup-action-select-more = Étendre
# A button on the bar over a book: opens the search.
lookup-bar-search = Chercher
lookup-base-forms-of =
    { $count ->
        [one] Forme de base de « { $query } »
       *[other] Formes de base de « { $query } »
    }
lookup-char-count =
    { $count ->
        [one] { $count } caractère
       *[other] { $count } caractères
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Sélectionné
lookup-choice-this-book = Ce livre
lookup-choose-language = Choisir une langue
# While an online lookup waits.
lookup-connecting-wifi = Connexion au Wi-Fi…
# A button: gets a dictionary.
lookup-download = Télécharger
lookup-download-size = Télécharger ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } entrée
       *[other] { $count } entrées
    }
lookup-forms-hint = Les formes des mots russes permettent de retrouver des formes de base, par exemple читать à partir de читала.
lookup-incomplete = Recherche incomplète : certains dictionnaires n’ont pas pu être lus. Ouvrez Dictionnaires pour afficher les détails.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count = Résultats trouvés : { $count }
lookup-layout-error = Impossible de mettre ce texte en page : { $error }
lookup-looking-up = Recherche…
lookup-entry-no-text = Cette entrée ne contient pas de définition dans un format texte pris en charge.
lookup-entries-omitted = [Autres entrées non affichées]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (forme de base)
lookup-match-parts = { $headwords } (parties)
lookup-miss =
    { $count ->
        [one] Absent du dictionnaire.
       *[other] Absent des { $count } dictionnaires.
    }
lookup-miss-hint = Touchez le crayon pour corriger le mot, ou cherchez dans Wikipédia.
lookup-miss-long-hint = Essayez un autre groupe de dictionnaires.
lookup-msg-disabled = Tous les dictionnaires sont désactivés. Ouvrez Dictionnaires pour en activer un.
lookup-msg-none-found = Aucun dictionnaire trouvé. Obtenez-en un dans Paramètres → Lecture → Dictionnaires → En obtenir plus. Ou copiez un dictionnaire StarDict dans le dossier de dictionnaires de l’application, puis touchez Actualiser dans Dossiers au même endroit.
lookup-nothing-here = Rien ici
lookup-parts-of = Parties de « { $query } »
lookup-picker-choose-set = Choisir un groupe pour ce livre
lookup-picker-no-languages = Aucune langue attribuée
lookup-provider-deepl-api-key = Avec votre clé API
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = Langue source non prise en charge ({ $language }) : Google prend le relais
lookup-provider-deepl-no-into = Langue cible non prise en charge ({ $language }) : Google prend le relais
lookup-provider-google = Google Traduction
lookup-provider-google-sub = Aucune configuration nécessaire
lookup-read-error = Impossible de lire cette entrée. Ouvrez Dictionnaires pour afficher les détails ou choisissez un autre résultat.
lookup-save-prefs-error = Impossible d’enregistrer les préférences des dictionnaires
# A button and a key: looks up the word typed.
lookup-submit = Chercher
# Tabs of a lookup: one word.
lookup-tab-dictionary = Dictionnaire
lookup-tab-translate = Traduire
lookup-tab-wikipedia = Wikipédia
lookup-translate-already-in = Le texte est déjà dans cette langue ({ $language })
lookup-translate-already-in-body = La langue du texte et la langue cible sont identiques. Choisissez une autre langue cible.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Auto
lookup-translate-auto-detected = Auto ({ $language })
lookup-translate-detect-auto = Détecter automatiquement
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · Langue source non prise en charge par DeepL ({ $language })
lookup-translate-fallback-into = { $service } · Langue cible non prise en charge par DeepL ({ $language })
lookup-translate-fallback-no-key = { $service } · Aucune clé DeepL enregistrée
lookup-translate-into-which = Vers quelle langue traduire ?
# In place of the translation.
lookup-translate-waiting = Traduction…
lookup-wifi-off = Le Wi-Fi est désactivé.
lookup-wifi-off-hint = Wikipédia et la traduction en ont besoin. Les dictionnaires fonctionnent sans.
lookup-wifi-on = Activer le Wi-Fi
lookup-wiki-empty-article = Cet article ne contient aucun texte à afficher.
lookup-wiki-nothing-hint = Touchez le crayon pour modifier les mots, ou choisissez une autre langue.
lookup-wiki-opening = Ouverture de « { $title } »…
# A heading over more articles.
lookup-wiki-other-matches = Autres correspondances
lookup-wiki-redirected = Redirection depuis « { $from } »
lookup-wiki-result-count =
    { $count ->
        [one] { $count } résultat
       *[other] { $count } résultats
    }
lookup-wiki-searching = Recherche dans Wikipédia ({ $language })…
online-err-busy = Trop de requêtes depuis ce réseau. Attendez une minute, puis réessayez.
online-err-choose-another-language = Choisissez une autre langue.
online-err-connecting = Réessayez dans un instant.
online-err-no-article = Il a peut-être été déplacé ou supprimé.
online-err-no-connection = Vérifiez qu’un réseau enregistré est à portée, puis réessayez.
online-err-query-too-long = Recherchez quelques mots à la fois.
online-err-quota = Vous avez atteint votre limite mensuelle de caractères. Passez à Google dans les paramètres ou réessayez plus tard.
online-err-refused = Le service a répondu « { $code } ». Réessayez plus tard.
online-err-status = Le service a renvoyé l’erreur { $code }. Réessayez plus tard.
online-err-text-too-long = Sélectionnez jusqu’à 4 000 caractères à la fois.
online-err-timeout = La connexion est peut-être lente.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = { $service } est occupé
online-err-title-connecting = Connexion au Wi-Fi encore en cours
online-err-title-language = { $service } ne prend pas en charge cette langue
online-err-title-no-article = Aucun article trouvé
online-err-title-no-connection = Impossible de se connecter au Wi-Fi
online-err-title-problem = Un problème est survenu avec { $service }
online-err-title-query-too-long = Recherche trop longue
online-err-title-quota = Quota de { $service } dépassé
online-err-title-same-language = Les deux langues sont identiques
online-err-title-text-too-long = Texte trop long à traduire
online-err-title-timeout = { $service } a mis trop de temps à répondre
online-err-title-tls = Impossible d’établir une connexion sécurisée
online-err-title-unauthorized = { $service } a rejeté la clé API
online-err-title-unreachable = Impossible de joindre { $service }
online-err-title-wifi-off = Le Wi-Fi est désactivé
online-err-tls = Vérifiez la date et l’heure de { $device }, puis réessayez.
online-err-too-large = La réponse est trop volumineuse pour être affichée.
online-err-unauthorized-place = Vérifiez la clé API DeepL dans Paramètres → Lecture → Dictionnaires → Traduire avec, ou collez-la dans le transfert Wi-Fi.
online-err-unreachable = Ce réseau n’a peut-être pas accès à Internet.
online-err-unreadable = Impossible de lire la réponse.
online-err-wifi-off-turn-on = Activez-le dans les paramètres rapides ou dans les paramètres de { $device }, puis réessayez.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Tourner les pages
setup-page-books = Livres
setup-page-readers = Depuis d’autres lecteurs
setup-page-ready = Tout est prêt
setup-page-count = { $current } sur { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Retour
setup-next = Suivant
setup-skip-setup = Ignorer la configuration
# Where "Skip setup" doesn’t fit.
setup-skip = Passer
setup-start = Démarrer
setup-welcome-title = Bienvenue dans { -app-name }
setup-welcome-subtitle = Quelques choix avant de commencer. Vous pourrez les modifier plus tard dans les paramètres.
setup-hand-question = Quelle main tient l’appareil { $device } ?
setup-hand-note = Les menus et les boutons s’ouvrent de ce côté, sous le pouce.
# The answers to the question which hand holds the device.
setup-hand-left = Main gauche
setup-hand-right = Main droite
setup-turning-intro = Un balayage latéral tourne toujours la page. Toucher peut aussi le faire :
# Three pictures of a page: where a tap turns it.
setup-tap-side = Un bord
setup-tap-half = Une moitié
setup-only-swipes = Balayage seul
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Essayer
setup-try-next = Page suivante
setup-try-here = Touché ici
setup-try-off = Toucher ne fait rien
setup-corner = Marque-page : toucher le coin du haut
setup-books-intro = Les livres viennent de ces dossiers et de leurs sous-dossiers.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = Pas encore de livres sur { $device } ?
# The same place when there are some.
setup-more-books = Autres livres
setup-transfer-line = Depuis un téléphone ou un ordinateur
setup-catalogs-line = Livres gratuits et serveur personnel
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Position dans { $count } livre
       *[other] Positions dans { $count } livres
    }
# $found is that list.
setup-koreader-found = { $found }. Les fichiers de KOReader ne sont pas modifiés.
# A heading.
setup-amazon = Lecteur Amazon
setup-same-place = Garder la même position dans les deux
setup-same-place-line = Pour les livres lisibles dans les deux
setup-store-books = Afficher les livres de la boutique Kindle
setup-store-books-line = Ils s’ouvrent dans le lecteur Amazon
setup-amazon-bring = Importer les positions
setup-amazon-places =
    { $count ->
        [one] { $count } livre lu dans ce lecteur
       *[other] { $count } livres lus dans ce lecteur
    }
setup-updates-line = Seulement si le Wi-Fi est activé
setup-ready-again = Cette page se trouve aussi dans Paramètres, Général, Aide.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Balayer vers le haut
gesture-menu-line = Le menu du livre : texte, sommaire, notes, recherche, Bibliothèque
gesture-drawer = Balayer depuis le haut
gesture-drawer-line = Éclairage, Wi-Fi, mode nuit, Paramètres
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, mode nuit, Paramètres
gesture-word = Appui long sur un mot
gesture-word-line = Sa définition. Glisser pour sélectionner du texte et le surligner
gesture-mark = Toucher un mot deux fois
gesture-mark-line = Un repère de lecture, pour retrouver la ligne
gesture-light = Maintenir le bord et glisser
gesture-light-line = Plus ou moins de lumière
transfer-stop-title = Arrêter le transfert Wi-Fi ?
transfer-stop-message = Un fichier est encore en cours de réception. Si vous arrêtez maintenant, le transfert sera annulé.
transfer-keep-waiting = Continuer à attendre
# A button.
transfer-stop-button = Arrêter
transfer-again-title = Relancer le transfert Wi-Fi ?
transfer-again-message = Un fichier est encore en cours de réception. Relancer le transfert l’annulera.
transfer-starting-again = Relance en cours…
transfer-restart-question = Redémarrer l’application ?
transfer-restart-button = Redémarrer
transfer-exit-button = Quitter
transfer-restart-own-files = Les fichiers de l’application ont été modifiés. Elle les lit au démarrage et risque, d’ici là, d’écraser ces modifications.
transfer-exit-message = Vous avez modifié les données de { -app-name } via le Wi-Fi. Quittez { -app-name } et rouvrez-le pour appliquer vos modifications. D’ici là, { -app-name } risque de les écraser. En quittant, { -app-name } n’enregistre rien.
# A short message.
transfer-later-toast = { -app-name } risque d’écraser vos modifications avant son prochain démarrage.
transfer-restarting = Redémarrage…
# While it works.
transfer-stopping = Arrêt…
transfer-start-again = Relancer
transfer-saved-networks = { -app-name } utilise les réseaux enregistrés dans les paramètres de { $device }.
transfer-starting-title = Activation du Wi-Fi…
transfer-waiting-title = En attente de la connexion Wi-Fi…
transfer-no-network-title = Le Wi-Fi ne s’est pas connecté
transfer-no-network-note = Vérifiez le réseau dans les paramètres de { $device }, puis réessayez.
transfer-stopped-title = Transfert Wi-Fi arrêté
transfer-stopped-idle-note = Le transfert s’arrête après 10 minutes d’inactivité pour économiser la batterie.
transfer-stopped-slept-note = Le transfert s’arrête quand { $device } se met en veille.
transfer-failed-wifi-title = Impossible d’activer le Wi-Fi
transfer-failed-wifi-note = Réessayez ou activez le Wi-Fi dans les paramètres de { $device }.
transfer-failed-port-title = Le port 80 est déjà utilisé
transfer-failed-port-note = Un autre programme sur { $device } utilise ce port.
transfer-failed-server-title = Impossible de démarrer le transfert Wi-Fi
transfer-failed-server-note = Réessayez. Consultez verso.log pour plus de détails.
transfer-open-prompt = Sur votre téléphone ou votre ordinateur, ouvrez
# Under the address: another one that also works.
transfer-or-ip = ou { $ip }
# Over the number to type in the browser.
transfer-code-label = Code
transfer-picture-note = L’image contient le code. Les deux appareils doivent être sur le même Wi-Fi.
transfer-locked-back = Trop de codes incorrects. Touchez Retour, puis rouvrez le transfert Wi-Fi pour obtenir un nouveau code.
transfer-no-code-open = Toute personne sur ce Wi-Fi peut y accéder.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = Réception, { $percent } %
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = Dans { $folder }
# In place of the code.
transfer-locked-label = Connexion verrouillée
transfer-no-code-label = Aucun code requis
# A heading over the books and files that came.
transfer-received-label = Reçus
transfer-received-empty = Les livres et dictionnaires que vous envoyez s’affichent ici.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = Supprimé : { $name }
transfer-activity-dictionary = Dictionnaire : { $name }
transfer-setting-catalogs-saved = Catalogues enregistrés depuis la page Web
transfer-setting-sync-saved = Identifiants de synchronisation enregistrés
transfer-setting-translate = Traduction : { $provider }
# A button.
calibre-disconnect = Se déconnecter
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Déconnecté
calibre-slept-note = La connexion est interrompue lorsque l’appareil { $device } se met en veille.
calibre-searching-title = Recherche de Calibre…
calibre-start-note = Dans Calibre, cliquez sur « Connecter/partager », puis sur « Activer la connexion aux périphériques sans-fil ».
calibre-connecting-title = Connexion à { $host }…
calibre-connected-title = Connecté à « { $library } »
calibre-connected-note = Sur { $host }. Les livres envoyés depuis Calibre apparaissent dans votre bibliothèque.
calibre-not-found-title = Calibre introuvable
calibre-not-found-here = Dans Calibre, cliquez sur « Connecter/partager », puis sur « Activer la connexion aux périphériques sans-fil ». L’ordinateur doit être sur le même réseau Wi-Fi. Si Calibre reste introuvable, saisissez ci-dessous, dans le champ Adresse, celle qu’il affiche.
calibre-failed-address-here = Vérifiez l’adresse ci-dessous. Exemple : 192.168.1.20:9090.
calibre-failed-connect-typed-here = Vérifiez l’adresse ci-dessous, et que la connexion sans fil à un appareil est activée dans Calibre.
calibre-wrong-password-here = Calibre demande un mot de passe. Vérifiez le mot de passe ci-dessous.
calibre-failed-address-title = L’adresse de Calibre est invalide
calibre-failed-connect-title = Impossible de se connecter à { $host }
calibre-failed-connect-note = Vérifiez que la connexion sans fil à un appareil est toujours activée dans Calibre, puis réessayez.
calibre-failed-library-title = Impossible de recevoir des livres
calibre-failed-lost-title = Connexion perdue
calibre-failed-lost-note = Calibre ou le réseau Wi-Fi ne répond plus.
calibre-ended-title = Connexion à Calibre fermée
calibre-ended-note = Calibre a mis fin à la connexion.
calibre-wrong-password-title = Mot de passe incorrect
calibre-busy-title = Calibre est occupé
calibre-busy-note = Calibre est connecté à { $device }. Déconnectez l’appareil, puis réessayez.
# The same where the device’s name isn’t known.
calibre-busy-note-other = Calibre est connecté à un autre appareil. Déconnectez-le dans Calibre, puis réessayez.
# A heading over the books that came.
calibre-received-label = Livres reçus
calibre-received-empty = Les livres que vous envoyez depuis Calibre apparaissent ici.
calibre-receiving = Réception de « { $title } »
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } sur { $total }
calibre-received =
    { $count ->
        [one] { $count } livre reçu
       *[other] { $count } livres reçus
    }
calibre-deleted =
    { $count ->
        [one] { $count } livre supprimé
       *[other] { $count } livres supprimés
    }
# After a book’s name.
calibre-not-received = non reçu
# A button.
calibre-connect = Se connecter à Calibre
calibre-connect-first = D’abord, dans Calibre : « Connecter/partager », puis « Activer la connexion aux périphériques sans-fil ».
calibre-kw-connect = calibre, sans fil, envoyer vers un appareil
calibre-address = Adresse de Calibre
# calibre’s address, on calibre’s own page.
calibre-row-address = Adresse
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Automatique
calibre-kw-address = ip, hôte, port, serveur
calibre-address-invalid = Saisissez une adresse au format 192.168.1.20:9090.
calibre-address-is-catalog = Adresse de catalogue : voir Bibliothèque → Catalogues.
calibre-password = Mot de passe
# The value of the row Password: calibre asks for none.
calibre-password-none = Aucun
calibre-kw-password = mot de passe
calibre-folder-default = Dans le premier dossier de la bibliothèque
calibre-folder-default-sub = Dans { $folder }
calibre-err-no-library-folder = Ajoutez d’abord un dossier à la bibliothèque.
calibre-err-records-read = Impossible de lire la liste des livres envoyée par Calibre.
calibre-err-records-save = Impossible d’enregistrer la liste des livres envoyée par Calibre : { $error }
calibre-err-file-name = Impossible de choisir un nom de fichier : { $error }
calibre-err-make-folder = Impossible de créer le dossier { $folder }.
calibre-err-folder = Impossible d’envoyer les livres vers { $folder } : { $error }.
calibre-err-restart-first = Redémarrez d’abord { -app-name } sur l’appareil { $device }.
calibre-err-name-taken = Un autre livre envoyé par Calibre porte déjà ce nom sur l’appareil { $device }.
calibre-err-format = { -app-name } ne peut pas lire ce format de livre.
calibre-err-write = Impossible d’écrire le fichier du livre : { $error }
calibre-err-save-book = Impossible d’enregistrer le livre : { $error }
calibre-err-delete = Impossible de supprimer { $name } : { $error }
# Buttons, here and in downloads-remove.
downloads-install = Installer
downloads-remove = Retirer
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } installé
       *[other] { $count } installés
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Installé, { $size }
downloads-line-from-file = Depuis un fichier sur { $device }, { $size }
downloads-line-update-first = { $size }, mise à jour requise
downloads-restarts-note = Installer ou retirer un téléchargement redémarre l’application. Les livres et les positions sont conservés.
downloads-checking = Recherche des téléchargements disponibles…
downloads-empty-title = Aucun téléchargement pour l’instant
downloads-empty-note = Les polices et formes de mots facultatives s’affichent ici lorsqu’une version les propose.
downloads-update-first = Mettre d’abord { -app-name } à jour
downloads-update-first-note-place = Les téléchargements proviennent de la dernière version, { $version }. Mettez l’application à jour dans Paramètres → Général → Mises à jour.
module-remove-title = Retirer { $name } ?
module-remove-message = { -app-name } redémarre à l’accueil pour le retirer. Ses fichiers ({ $size }) seront supprimés à la prochaine mise à jour ou au prochain téléchargement.
# A button: closes the question.
module-not-now = Pas maintenant
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }Téléchargement de { $download }, { $unpacked } après installation. { -app-name } redémarre à l’accueil pour l’installer.
module-install-from-file-message = { $about }Depuis le fichier de { $size } sur { $device }, sans téléchargement. { $unpacked } après installation. { -app-name } redémarre à l’accueil pour l’installer.
module-fonts-reopen-note = { -app-name } doit refaire la mise en page des livres. Leur première ouverture peut être plus longue.
module-blocked-remove = Démarrez { -app-name } normalement pour retirer les téléchargements.
module-blocked-install = Démarrez { -app-name } normalement pour installer les téléchargements.
# Headings over dictionaries to download.
get-dicts-heading-books = Dans les langues de vos livres
get-dicts-heading-others = Autres langues
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Installé
get-dicts-state-update = Mettre à jour
get-dicts-state-waiting = En attente
get-dicts-state-preparing = Préparation…
get-dicts-state-unpacking = Décompression…
get-dicts-state-installing = Installation…
get-dicts-state-removing = Suppression…
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Dictionnaire de synonymes ({ $language })
get-dicts-licence = Licence : { $licence }.
get-dicts-source = Source : { $url }
get-dicts-search-placeholder = Langue ou dictionnaire
get-dicts-row-percent = { $percent } %
get-dicts-row-needs-newer = Mise à jour de l’application requise
# The download failed.
get-dicts-failed = Échec
get-dicts-note-fetching = Récupération de la liste des dictionnaires…
get-dicts-note-stale = Affichage de la liste du { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = Dictionnaire retiré : { $name }
get-dicts-toast-ready = { $name } est prêt
get-dicts-empty-search = Aucun dictionnaire ne correspond
get-dicts-empty = Aucun dictionnaire à afficher
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, { $unpacked } sur { $device }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = { $unpacked } sur { $device }.
pack-panel-first = Il est le premier de la liste des dictionnaires.
pack-panel-last = Il est le dernier de la liste des dictionnaires.
pack-panel-place = Il est en position { $place } sur { $count } dans la liste des dictionnaires.
pack-panel-off = Il est désactivé dans la liste des dictionnaires.
pack-panel-charge = Le téléchargement est volumineux. Branchez d’abord le chargeur.
# A button: downloads the dictionary. One short word.
pack-panel-get = Obtenir
pack-sheet-needs-newer-verso = Il nécessite une version plus récente de l’application.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Mettre à jour
get-dicts-action-stop = Arrêter

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = lun.
weekday-short-2 = mar.
weekday-short-3 = mer.
weekday-short-4 = jeu.
weekday-short-5 = ven.
weekday-short-6 = sam.
weekday-short-7 = dim.
weekday-long-1 = Lundi
weekday-long-2 = Mardi
weekday-long-3 = Mercredi
weekday-long-4 = Jeudi
weekday-long-5 = Vendredi
weekday-long-6 = Samedi
weekday-long-7 = Dimanche
stats-books-count =
    { $count ->
        [one] { $count } livre
       *[other] { $count } livres
    }
stats-books-empty-finished = Aucun livre terminé pour l’instant.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes } min
stats-compact-pages = { $pages } p.
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Objectif quotidien
stats-days =
    { $count ->
        [one] { $count } jour
       *[other] { $count } jours
    }
stats-empty-note = Ouvrez un livre et lisez quelques pages. Votre temps de lecture, vos séries de jours consécutifs et votre historique s’afficheront ici.
stats-empty-title = Aucune statistique de lecture pour l’instant
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = Tous
# A choice: only finished books are listed.
stats-filter-finished = Terminés
# The title of the page that lists only finished books.
stats-books-finished-title = Terminés
stats-finished-on = Terminé le { $date }
# What the goal counts: pages, or time.
stats-goal-kind-pages = Pages
stats-goal-kind-time = Temps
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Objectif atteint
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } page
       *[other] { $formatted } pages
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = Moins
stats-legend-more = Plus
stats-no-time-logged = Aucun temps enregistré
stats-pages =
    { $count ->
        [one] { $formatted } page
       *[other] { $formatted } pages
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Retiré
# A button: deletes the statistics.
stats-reset = Réinitialiser
stats-reset-book-title = Réinitialiser les statistiques de lecture ?
stats-reset-book-message = Le temps de lecture, les pages lues et les sessions de « { $title } » seront supprimés. Les dates de fin de lecture sont conservées. Cette action est irréversible.
stats-reset-done = Statistiques de lecture réinitialisées
stats-reset-error = Impossible de réinitialiser les statistiques de lecture
stats-save-goal-error = Impossible d’enregistrer l’objectif
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours }h
stats-short-hours-min = { $hours }h{ $minutes }
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = Depuis le début
stats-span-month = Mois
stats-span-week = Semaine
stats-span-year = Année
stats-status-finished = Terminé
# A tab: the list of books.
stats-tab-books = Livres
# Between the thousands of a large number: 1,204.
stats-thousands-sep = { " " }
stats-title = Statistiques de lecture
# Less than a minute, in the shortest form.
stats-under-min-short = < 1 min
# In place of a book’s title.
stats-untitled = Sans titre
# Nothing was read.
stats-zero-mins = 0 min
# The titles of a week and a year; a month’s is its name.
stats-week-this = Cette semaine
stats-week-last = Semaine dernière
stats-weeks-ago =
    { $count ->
        [one] Il y a { $count } semaine
       *[other] Il y a { $count } semaines
    }
stats-year-this = Cette année
stats-year-last = Année dernière
stats-years-ago =
    { $count ->
        [one] Il y a { $count } an
       *[other] Il y a { $count } ans
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 } – { $d2 } { $month }
stats-week-dates-months = { $d1 } { $m1 } – { $d2 } { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = { $time } cette semaine.
stats-week-now-part =
    { $time } cette semaine, surtout { $part ->
        [morning] le matin
        [afternoon] l’après-midi
        [evening] le soir
       *[night] la nuit
    }.
stats-week-now-book = { $time } cette semaine, surtout avec { $book }.
stats-week-now-part-book =
    { $time } cette semaine, surtout { $part ->
        [morning] le matin
        [afternoon] l’après-midi
        [evening] le soir
       *[night] la nuit
    } avec { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, surtout { $part ->
        [morning] le matin
        [afternoon] l’après-midi
        [evening] le soir
       *[night] la nuit
    }.
stats-week-past-book = { $time }, surtout avec { $book }.
stats-week-past-part-book =
    { $time }, surtout { $part ->
        [morning] le matin
        [afternoon] l’après-midi
        [evening] le soir
       *[night] la nuit
    } avec { $book }.
stats-week-nothing = Rien lu cette semaine.
stats-week-nothing-past = Rien lu cette semaine-là.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } jour de suite
       *[other] { $count } jours de suite
    }
# Under a day’s bar.
stats-today = Aujourd’hui
# Over a month: "22 days, 8 in a row". $days is stats-days.
stats-month-line =
    { $days }, { $streak ->
        [one] { $streak } de suite
       *[other] { $streak } de suite
    }
# After a large number.
stats-total-hours =
    { $count ->
        [one] heure
       *[other] heures
    }
stats-total-minutes =
    { $count ->
        [one] minute
       *[other] minutes
    }
stats-year-finished =
    { $count ->
        [one] { $count } livre terminé
       *[other] { $count } livres terminés
    }
# When the statistics begin. $month is "March 2025".
stats-since = Depuis { $month }
# The years before the ones listed.
stats-before-year = Avant { $year }
# Read while the clock was ahead, in more than one later year.
stats-after-year = Après { $year }
stats-when-title = Moments de lecture
# Parts of the day, under a chart.
stats-part-morning = Matin
stats-part-afternoon = Après-midi
stats-part-evening = Soir
stats-part-night = Nuit
# $weekday is the full name of a day of the week.
stats-habit-morning = { $weekday } matin, surtout
stats-habit-afternoon = { $weekday } après-midi, surtout
stats-habit-evening = { $weekday } soir, surtout
stats-habit-night = { $weekday }, la nuit surtout
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = par jour
stats-longest-day = jour record
stats-most-in-a-row =
    { $count ->
        [one] jour de suite
       *[other] jours de suite
    }
stats-books-finished =
    { $count ->
        [one] terminé
       *[other] terminés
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
stats-book-read = de lecture
stats-book-days =
    { $count ->
        [one] jour
       *[other] jours
    }
stats-book-pages =
    { $count ->
        [one] page
       *[other] pages
    }
# Under a number: words read in a minute.
stats-book-pace = mots par min
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Objectif quotidien
# Little room: not longer than the English.
stats-goal-note = Ce qui compte, et combien
# In place of the daily goal: there is none.
stats-goal-off = Désactivé

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = « { $title } » ajouté.
web-book-added-as = « { $title } » ajouté (enregistré sous { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = terminé
web-book-done-rereading = terminé · relecture : { $percent } %
web-book-download-title = Télécharger { $name }
web-book-finished-title = Terminé le { $date }
web-book-gave-up = abandonné
web-book-gave-up-progress = abandonné · { $percent } %
web-book-invalid-header = { $name } : ce fichier n’est pas un fichier { $format } valide. Pour les autres fichiers, utilisez l’onglet Fichiers.
web-book-new = non commencé
web-book-not-supported = { $name } : seuls les livres EPUB, PDF, FB2, MOBI, KFX, les bandes dessinées (CBZ, CBT) et les livres Markdown et texte (TXT) peuvent être ajoutés ici. Pour les autres fichiers, utilisez l’onglet Fichiers.
# In place of a file’s name in web-book-download-title.
web-book-word = livre
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Déposez des livres ici ou
web-books-empty = La bibliothèque ne contient encore aucun livre.
web-books-formats = Formats acceptés : .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown et .txt.
# A heading over books that aren’t in any folder.
web-books-group-loose = Livres hors dossier
web-books-group-root-loose = { $root } (hors dossier)
web-books-group-store-books = Livres de la boutique
web-books-readonly-back = Les livres sont en lecture seule jusqu’au redémarrage de l’application, car ses données ont été modifiées dans Fichiers. Sur { $device }, touchez Retour, puis Redémarrer.
web-books-search-empty = Aucun livre ne correspond à « { $query } ».
web-cancel = Annuler
web-catalog-add = Ajouter un catalogue
web-catalog-address = Adresse
web-catalog-confirm-delete = Le catalogue sera retiré de { -app-name }. Les livres téléchargés restent dans la bibliothèque.
web-catalog-delete-failed = Impossible de retirer le catalogue.
web-catalog-edit = Modifier { $name }
web-catalog-empty = Aucun catalogue pour l’instant. Ajoutez-en un pour télécharger des livres sur { $device } via le Wi-Fi.
web-catalog-http-hint = La connexion à ce catalogue n’est pas chiffrée : vos identifiants peuvent être lus sur le réseau.
web-catalog-name = Nom
web-catalog-password = Mot de passe
web-catalog-password-hint = Le mot de passe n’est plus affiché après son enregistrement. Laissez le champ vide pour le conserver. Cette page n’est pas chiffrée : d’autres personnes sur le réseau pourraient lire vos identifiants. Ne les saisissez que sur un réseau de confiance.
web-catalog-password-placeholder = Enregistré (laissez vide pour le conserver)
# A field: what kind of catalog it is.
web-catalog-preset = Préréglage
web-catalog-readonly-back = Les catalogues sont en lecture seule jusqu’au redémarrage de l’application, car ses données ont été modifiées dans Fichiers. Sur { $device }, touchez Retour, puis Redémarrer.
web-catalog-remove = Retirer
web-catalog-save = Ajouter un catalogue
web-catalog-save-edited = Catalogue enregistré.
web-catalog-save-failed = Impossible d’enregistrer le catalogue.
web-catalog-saved = « { $name } » ajouté.
web-catalog-username = Nom d’utilisateur
web-choose-dest-first = Choisissez d’abord un dossier de destination.
web-choose-files = Choisir des fichiers
web-close = Fermer
web-confirm-delete-all-title = Supprimer tout le contenu de « { $name } » ?
web-confirm-delete-book = Le fichier du livre et votre progression de lecture seront supprimés de { $device }.
web-confirm-delete-dict = Le dictionnaire et son cache d’index seront supprimés du dossier de { -app-name }.
web-confirm-delete-file = Le fichier sera supprimé de { $device }.
web-confirm-delete-folder-fallback = Le dossier et tout son contenu seront supprimés.
web-confirm-delete-koreader = KOReader, ses paramètres, votre progression de lecture et vos surlignages seront supprimés. Cette action est irréversible.
web-confirm-delete-library = Ce dossier est un dossier de bibliothèque ou en contient un. Tous ses livres et leur progression de lecture seront supprimés. Cette action est irréversible.
web-confirm-delete-link = Le lien sera supprimé de { $device }, mais pas sa cible.
web-confirm-delete-shot = La capture d’écran sera supprimée de { $device }.
web-confirm-delete-title = Supprimer « { $name } » ?
web-create = Créer
web-deepl-key-hint = Les clés gratuites (jusqu’à 500 000 caractères par mois sur deepl.com) se terminent par :fx. Les clés Pro sont détectées automatiquement. Google Traduction prend le relais pour les langues non prises en charge par DeepL. Votre clé est stockée uniquement sur { $device } et ne figure pas dans les rapports de problème. Cette page n’est pas chiffrée : d’autres personnes sur le réseau pourraient lire la clé. Ne la collez que sur un réseau de confiance.
web-deepl-key-label = Clé API DeepL
web-deepl-key-placeholder = Collez la clé API DeepL (les clés gratuites se terminent par :fx)
web-deepl-key-removed = Clé API DeepL supprimée.
web-deepl-key-saved = Clé API DeepL enregistrée. DeepL est maintenant actif.
web-deepl-paste-first = Collez d’abord une clé API DeepL.
web-deepl-remove = Supprimer la clé
web-deepl-save = Enregistrer la clé
web-deepl-saved-badge = ✓ Enregistrée
web-delete = Supprimer
web-delete-book-failed = Impossible de supprimer le livre.
web-delete-dict-failed = Impossible de supprimer le dictionnaire.
web-delete-everything = Tout supprimer
web-delete-failed = Impossible de supprimer cet élément.
web-delete-label = Supprimer { $name }
web-delete-shot-failed = Impossible de supprimer la capture d’écran.
web-deleted-item = « { $name } » supprimé.
web-dict-fallback-name = dictionnaire
web-dict-incomplete = Les fichiers du dictionnaire sont incomplets.
web-dict-installed = { $name } installé.
web-dict-start-failed = Impossible de démarrer l’envoi du dictionnaire.
web-dict-unpacking = décompression…
web-dict-unsupported-archive = { $name } : format d’archive non pris en charge. Décompressez l’archive ou recréez-la au format .zip, .tar.gz ou .tar.bz2.
web-dict-unsupported-file = { $name } : envoyez une archive .zip, .tar.gz ou .tar.bz2, ou des fichiers StarDict séparés. Pour les autres fichiers, utilisez l’onglet Fichiers.
web-dict-upload-cancelled = Envoi du dictionnaire annulé.
web-dict-upload-incomplete = L’envoi du dictionnaire n’a pas abouti. Réessayez.
web-dict-words =
    { $count ->
        [one] { $formatted } mot
       *[other] { $formatted } mots
    }
# Before the button web-choose-files.
web-dicts-drop = Déposez une archive StarDict ou des fichiers séparés ici ou
web-dicts-empty = Aucun dictionnaire installé pour l’instant.
web-dicts-formats = Formats acceptés : archives .zip, .tar.gz et .tar.bz2, ou fichiers .ifo, .idx, .dict et .syn séparés.
web-dicts-installed =
    { $count ->
        [one] { $count } dictionnaire installé
       *[other] { $count } dictionnaires installés
    }
web-dismiss = Fermer
web-download = Télécharger
web-download-all-zip = Tout télécharger (.zip)
web-download-label = Télécharger { $name }
web-enter-name = Saisissez un nom.
# Before the button web-choose-files.
web-files-drop = Déposez des fichiers ici ou
web-files-files-count =
    { $count ->
        [one] { $count } fichier
       *[other] { $count } fichiers
    }
web-files-folders-count =
    { $count ->
        [one] { $count } dossier
       *[other] { $count } dossiers
    }
web-files-locked-place = Lecture seule : l’application ou le jailbreak a besoin de cet élément tel quel. Pour le modifier, activez le mode développeur : sur { $device }, touchez cinq fois la ligne de version dans Paramètres → Général → Mises à jour.
web-files-locked-system = Lecture seule, même en mode développeur : le système de l’appareil { $device } a besoin de cet élément tel quel.
web-files-live-note-back = Les modifications faites ici s’appliquent après le redémarrage de l’application : sur { $device }, touchez Retour, puis Redémarrer. D’ici là, l’onglet Livres est en lecture seule.
web-restart-first-back = Redémarrez d’abord l’application pour appliquer les modifications : sur { $device }, touchez Retour.
web-files-protected = Vous pouvez ouvrir ce dossier et y ajouter des fichiers, mais pas le renommer, le déplacer ni le supprimer : { -app-name } ou l’appareil { $device } en a besoin à cet emplacement.
web-files-show-hidden = Afficher les fichiers masqués
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Livres
web-files-shortcut-fonts = Polices
web-files-shortcut-dictionaries = Dictionnaires
web-files-shortcut-exports = Exports
web-files-shortcut-screenshots = Captures d’écran
web-files-shortcut-sleep = Images de veille
web-files-shortcut-reports = Rapports
web-files-shortcut-everything = Tout
web-folder-create-failed = Impossible de créer le dossier.
web-folder-created = Dossier « { $name } » créé.
web-folder-empty = Ce dossier est vide.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Ce dossier contient { $files } et { $folders } ({ $size }). Tout son contenu sera supprimé.
web-folder-holds-more = Ce dossier contient plus de { $files } et { $folders } ({ $size }). Tout son contenu sera supprimé.
web-folder-name-placeholder = Nom du dossier
web-folder-open-failed = Impossible d’ouvrir ce dossier.
web-folder-readonly = Ce dossier est en lecture seule.
web-footer-fork = Un fork de { -original-name }
web-footer-source = Code source (AGPLv3)
web-gone-body = Rouvrez le transfert Wi-Fi sur { $device }, puis rechargez cette page.
web-gone-title = Le transfert Wi-Fi est arrêté
web-hl-all = Tous les surlignages
web-hl-all-error = Impossible de charger les surlignages.
web-hl-all-filter-empty = Aucun surlignage ne correspond à ces filtres.
web-hl-all-results =
    { $count ->
        [one] { $count } résultat
       *[other] { $count } résultats
    }
web-hl-all-search-label = Rechercher dans tous les surlignages
web-hl-all-search-placeholder = Rechercher dans tous les surlignages…
web-hl-books-count =
    { $count ->
        [one] { $count } livre avec des surlignages
       *[other] { $count } livres avec des surlignages
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } marque-page
       *[other] { $count } marque-pages
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = Par livre
# Filters over the list: only these show.
web-hl-chip-bookmarks = Marque-pages
web-hl-chip-notes = Notes
web-hl-color-blue = Bleu
web-hl-color-green = Vert
web-hl-color-orange = Orange
web-hl-color-pink = Rose
web-hl-color-yellow = Jaune
web-hl-count =
    { $count ->
        [one] { $count } surlignage
       *[other] { $count } surlignages
    }
# A button: copies the text.
web-hl-copy = Copier
# On the same button, for a moment.
web-hl-copied = Copié
web-hl-download-label = Télécharger les surlignages de { $name }
web-hl-download-title = Télécharger les surlignages en Markdown
web-hl-empty = Aucun surlignage pour l’instant.
web-hl-filter-label = Filtrer les surlignages
web-hl-notes-count =
    { $count ->
        [one] { $count } note
       *[other] { $count } notes
    }
web-hl-preview-bookmark = Marque-page
web-hl-preview-error = Impossible de charger les surlignages de ce livre.
web-hl-preview-label = Aperçu des surlignages de { $name }
web-hl-preview-loading = Chargement des surlignages…
web-hl-preview-note = Note
web-hl-preview-search-empty = Aucun surlignage ne correspond à « { $query } ».
web-hl-preview-search-label = Rechercher dans les surlignages de ce livre
web-hl-preview-search-placeholder = Rechercher dans les surlignages…
web-hl-preview-title = Aperçu des surlignages
web-hl-preview-untitled = Sans titre
web-hl-preview-untitled-chapter = Chapitre sans titre
web-hl-search-empty = Aucun livre avec surlignages ne correspond à « { $query } ».
web-hl-show-more = Afficher la suite ({ $count } à afficher)
web-hl-style-highlight = Surlignage
web-hl-style-strikethrough = Texte barré
web-hl-style-underline = Soulignement
web-hl-view-label = Affichage des surlignages
web-kept-existing = Fichier existant conservé : { $name }.
web-loading = Chargement…
web-login-busy = Patientez un instant, puis réessayez.
web-login-locked-back = Trop de codes incorrects. La connexion est verrouillée : sur { $device }, touchez Retour, puis rouvrez le transfert Wi-Fi pour obtenir un nouveau code.
web-login-new-code = Trop de tentatives. Un nouveau code s’affiche sur { $device }.
web-login-wrong = Code incorrect. Vérifiez le code affiché sur { $device }.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
       *[other] { $count } de plus en attente
    }
web-move = Déplacer
web-move-confirm-title = Déplacer « { $name } » ?
web-move-dialog-title = Déplacer « { $name } »
web-move-failed = Impossible de déplacer cet élément.
web-move-here = Déplacer ici
web-move-label = Déplacer { $name }
web-needs-documents-move = Les livres de { $device } sont stockés dans « documents ». Si vous déplacez ce dossier, ils n’apparaîtront plus sur l’accueil de { $device }.
web-needs-documents-rename = Les livres de { $device } sont stockés dans « documents ». Si vous renommez ce dossier, ils n’apparaîtront plus sur l’accueil de { $device }.
web-needs-koreader-move = KOReader a besoin de ce dossier. Si vous le déplacez, KOReader ne démarrera plus.
web-needs-koreader-rename = KOReader a besoin de ce dossier. Si vous le renommez, KOReader ne démarrera plus.
web-needs-library-move-place = Ce dossier est un dossier de bibliothèque ou en contient un. Après le déplacement, ses livres n’apparaîtront plus tant que le nouvel emplacement n’aura pas été ajouté dans Paramètres → Bibliothèque → Dossiers de livres.
web-needs-library-rename-place = Ce dossier est un dossier de bibliothèque ou en contient un. S’il est renommé, ses livres n’apparaîtront plus tant que le nouvel emplacement n’aura pas été ajouté dans Paramètres → Bibliothèque → Dossiers de livres.
# A button.
web-new-folder-btn = + Nouveau dossier
web-new-folder-label = Nom du nouveau dossier
web-new-name-label = Nouveau nom
web-no-folders-here = Aucun dossier ici.
web-ok = OK
web-provider-google = Google Traduction
web-rename = Renommer
web-rename-confirm-title = Renommer « { $name } » ?
web-rename-dialog-title = Renommer « { $name } »
web-rename-failed = Impossible de renommer cet élément.
web-rename-label = Renommer { $name }
web-replace = Remplacer
web-replace-body = Un fichier portant ce nom existe déjà dans ce dossier.
web-replace-title = Remplacer « { $name } » ?
web-save = Enregistrer
# Before the choice of a folder.
web-save-to = Enregistrer dans :
web-search-books-label = Rechercher des livres
web-search-books-placeholder = Rechercher des livres…
web-search-highlighted-label = Rechercher des livres avec des surlignages
web-settings-catalogs = Catalogues
web-settings-sync = Synchronisation
web-settings-translation = Traduction
web-shot-close = Fermer l’aperçu
web-shot-next = Capture suivante
web-shot-prev = Capture précédente
web-shot-view = Afficher { $name }
web-shot-viewer-label = Aperçu de la capture d’écran : utilisez les flèches gauche et droite pour naviguer, et Échap pour fermer
web-shots-count =
    { $count ->
        [one] { $count } capture d’écran
       *[other] { $count } captures d’écran
    }
web-shots-none = Aucune capture d’écran pour l’instant. Sur { $device }, touchez la tuile Capture dans les paramètres rapides. L’image est prise 5 secondes plus tard.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Les plus récentes
web-shots-oldest = Les plus anciennes
web-shots-sort-label = Trier les captures d’écran
# A field for the number the device shows.
web-signin-code-label = Code
web-signin-connect = Se connecter
web-signin-prompt = Saisissez le code affiché sur { $device }.
web-signin-warning = Cette page n’est pas chiffrée : utilisez le transfert Wi-Fi uniquement sur un réseau de confiance.
web-size-b = { $value } o
web-size-gb = { $value } Go
web-size-kb = { $value } Ko
web-size-mb = { $value } Mo
web-status-battery = Batterie : { $percent } %
web-status-battery-charging = Batterie : { $percent } % (en charge)
# At the top of the page: how much storage is free.
web-status-free = { $size } libres
web-sync-address = Adresse du serveur
web-sync-address-needs-password = Saisissez de nouveau le mot de passe pour le nouveau serveur.
web-sync-enter-password = Saisissez d’abord le mot de passe.
web-sync-http-hint = La connexion à ce serveur n’est pas chiffrée : vos identifiants et vos positions de lecture peuvent être lus sur le réseau.
web-sync-koreader-hint = Le serveur public de KOReader est sélectionné sur { $device } : cette adresse n’est donc pas utilisée.
web-sync-crosspoint-hint = Le serveur hébergé par CrossPoint Sync est sélectionné sur { $device } : cette adresse n’est donc pas utilisée.
web-sync-readest-hint-place = La connexion à Readest se fait sur { $device } : Paramètres → Synchro → Téléphone et autres liseuses.
web-sync-readest-signed-in-hint-place = Connecté à Readest. La connexion et la déconnexion se font sur { $device } : Paramètres → Synchro → Téléphone et autres liseuses.
web-sync-login = Identifiants de synchronisation de la progression
web-sync-mode-off-place = La synchronisation de la progression est désactivée. Activez-la et choisissez le serveur sur { $device } : Paramètres → Synchro → Téléphone et autres liseuses.
web-sync-mode-on-place = Activez ou désactivez la synchronisation et choisissez le serveur sur { $device } : Paramètres → Synchro → Téléphone et autres liseuses.
web-sync-password = Mot de passe
web-sync-password-hint = Seule une empreinte du mot de passe est conservée sur { $device }. Le mot de passe n’est plus affiché : laissez le champ vide pour conserver celui déjà enregistré. Cette page n’est pas chiffrée : d’autres personnes sur le réseau pourraient lire vos identifiants. Ne les saisissez que sur un réseau de confiance.
web-sync-password-placeholder = Enregistré (laissez vide pour le conserver)
web-sync-readonly-back = Les paramètres de synchronisation sont en lecture seule jusqu’au redémarrage de l’application, car ses données ont été modifiées dans Fichiers. Sur { $device }, touchez Retour, puis Redémarrer.
web-sync-save-failed = Impossible d’enregistrer les paramètres de synchronisation.
sync-web-address-too-long = L’adresse est trop longue.
sync-web-address-spaces = L’adresse ne peut pas contenir d’espaces.
sync-web-address-scheme = L’adresse doit commencer par https:// ou http://.
sync-web-address-needs-password = Saisissez de nouveau le mot de passe pour le nouveau serveur.
sync-web-invalid-username = Nom d’utilisateur non valide.
sync-web-password-empty = Saisissez un mot de passe.
sync-web-password-too-long = Le mot de passe est trop long.
web-sync-saved = Identifiants de synchronisation enregistrés. Sur { $device }, touchez Tester la connexion pour les vérifier.
web-sync-username = Nom d’utilisateur
# Tabs of the page.
web-tab-books = Livres
web-tab-dictionaries = Dictionnaires
web-tab-files = Fichiers
web-tab-highlights = Surlignages
web-tab-screenshots = Captures d’écran
web-tab-settings = Paramètres
web-translate-hint-deepl = DeepL ({ $tier }) est actif pour les langues prises en charge. Google Traduction prend le relais pour les autres langues.
web-translate-hint-deepl-no-key = DeepL est sélectionné, mais aucune clé API n’est enregistrée. Google Traduction est utilisé jusqu’à ce que vous colliez une clé ci-dessous.
web-translate-hint-google = Google Traduction est actif et fonctionne sans configuration ni clé API.
web-translate-readonly-back = Les paramètres de traduction sont en lecture seule jusqu’au redémarrage de l’application, car ses données ont été modifiées dans Fichiers. Sur { $device }, touchez Retour, puis Redémarrer.
web-translate-save-failed = Impossible d’enregistrer les paramètres de traduction.
web-translate-switched-deepl = DeepL est maintenant actif.
web-translate-switched-google = Google Traduction est maintenant actif.
web-translation-provider = Service de traduction
web-upload-cancelled = Envoi de { $name } annulé.
web-upload-failed-status = Échec de l’envoi ({ $status }).
web-upload-incomplete = { $name } : l’envoi n’a pas abouti. Réessayez.
web-uploaded-file = { $name } envoyé.
# The name of the file follows it.
web-uploading = Envoi en cours

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Texte
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Police
text-sheet-word-spacing = Espacement des mots
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Du livre
text-sheet-align-left = À gauche
text-sheet-align-justify = Justifié
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Du livre
text-sheet-para-indent = Retrait
text-sheet-para-spaced = Espacé
text-sheet-para-both = Les deux
# A size of letters, in points.
text-sheet-pt = { $value } pt
# The font that is in the book.
font-publisher = Police de l’éditeur
# In place of the list of fonts.
font-loading = Chargement des polices…
font-more = Plus de polices…
# Shows the next fonts in the same panel.
font-more-shown = Autres polices
font-get-more = Obtenir des polices
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] Reste { $count } p. dans le chapitre
       *[other] Reste { $count } p. dans le chapitre
    }
reading-bar-chapter-last-page = Dernière page du chapitre
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } sur { $total }, { $left }
reading-bar-chapter-count = { $number } sur { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Page { $page }
reading-bar-of-pages = sur { $total }
# The time left in the book.
reading-bar-time-left = Reste { $time }
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Sommaire
reader-menu-notes = Notes
reader-menu-view = Vue
reader-menu-layout = Page
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Graisse
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Taille
# Line spacing.
text-panel-line-spacing = Interligne
text-panel-paragraphs = Paragraphes
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Espacement
text-panel-lines = Lignes
text-panel-hyphens = Césures
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Garder du livre
text-panel-keep-margins = Marges
# Line spacing.
text-panel-keep-spacing = Interligne
text-panel-keep-styles = Styles
layout-panel-one-more-line = Une ligne de plus
layout-panel-progress-line = Ligne de progression
layout-panel-margins = Marges, mm
layout-panel-reset-margins = Marges par défaut
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Chapitre
layout-part-book = Livre
layout-part-kindle = Kindle
layout-part-title = Titre
layout-part-title-pages-left = Titre, pages restantes
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] reste { $count } p.
       *[other] reste { $count } p.
    }
layout-part-pages-left = Pages restantes
layout-part-page = Page
layout-part-time-left = Temps restant
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 h
layout-part-12-hours = 12 h
# The value under "Nothing".
layout-part-empty = vide
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Barre supérieure
layout-bar-bottom = Barre inférieure
# The free space beside, over and under the text. One word.
layout-margin-side = Latérales
layout-margin-top = Haut
layout-margin-bottom = Bas
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = Désactivée
layout-progress-top = En haut
layout-progress-bottom = En bas
# A tile: this part of the bar stays empty.
layout-picker-nothing = Aucun
# A switch: small marks on the progress line.
layout-chapter-marks = Repères de chapitre
layout-chapter-marks-note = Le début des chapitres.
layout-two-pages = Deux pages en paysage
# While it works, here and in reader-laying-out.
reader-opening-book = Ouverture du livre
reader-laying-out = Mise en page…
# In place of the title of a book that has none.
reader-book-fallback = Livre
reader-save-place-error = Impossible d’enregistrer votre position de lecture
reader-save-text-error = Impossible d’enregistrer les paramètres du texte
reader-open-picture-error = Impossible d’ouvrir cette image
reader-no-panels-found = Aucune case détectée sur cette page
reader-select-text-error = Impossible de sélectionner le texte
reader-highlight-style-error = Impossible de mémoriser le style de surlignage
reader-save-dict-set-error = Impossible d’enregistrer le groupe de dictionnaires pour ce livre
reader-save-wiki-lang-error = Impossible d’enregistrer la langue de Wikipédia pour ce livre
reader-save-translate-lang-error = Impossible d’enregistrer la langue de traduction
reader-save-translate-service-error = Impossible d’enregistrer le service de traduction
reader-save-card-size-error = Impossible d’enregistrer la taille de la fiche
# A tile that goes back to the place left before.
reader-way-back = Retour
# On a tile that goes back there, beside an arrow.
reader-way-page = Page { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Page entière
# A place another device sent. $device is its name.
reader-way-device = { $device } : page { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $days ->
        [one] { $time }, sur { $days } jour
       *[other] { $time }, sur { $days } jours
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Accueil
end-next-in-folder = Suivant dans ce dossier
end-finished = Terminé
offer-lost = Position de lecture KOReader introuvable. Le livre s’est ouvert au début.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Autre appareil
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } est en avance
offer-is-behind = { $device } est en retard
offer-amazon-ahead = Le lecteur Amazon est en avance
offer-amazon-behind = Le lecteur Amazon est en retard
# A device whose name isn’t known, here and below.
offer-other-ahead = Un autre appareil est en avance
offer-other-behind = Un autre appareil est en retard
# The place on the other device.
offer-page = Page { $page }, { $percent } %
# The two answers: open that page, or not.
offer-go-there = Aller à cette page
offer-stay-here = Rester ici
# The buttons under a picture shown full screen.
image-smaller = Réduire
# The whole picture shows. The button is white then.
image-fit = Ajuster
# Under "2×": back to the whole picture.
image-fit-again = Réajuster
image-bigger = Agrandir
# A quarter turn.
image-turn = Pivoter
# Cuts the empty edges off.
image-trim = Rogner
bookmark-remove-question = Retirer le marque-page ?
# $note is the first words of it.
bookmark-remove-note = Sa note sera aussi supprimée : « { $note } »
bookmark-remove-several = Retirer les marque-pages de cette page ?
bookmark-remove-several-note = Ce qui y est noté sera aussi supprimé : « { $note } »
bookmark-remove-action = Retirer
highlight-remove-question = Retirer le surlignage ?
# $note is the first words of it.
highlight-remove-note = Sa note sera aussi supprimée : « { $note } »
# The title of the page that searches in a book.
search-page-title = Recherche
search-placeholder = Mot ou expression
# A button: back to the list of what was found.
search-results = Liste
# A button on the bar over the page: end the search and keep reading here.
search-stay = Rester ici
search-counter = { $current } sur { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = Impossible de chercher dans ce livre
search-nothing-line = Essayez un autre mot ou moins de lettres.
search-searching = Recherche… { $percent } %
search-found-so-far =
    { $count ->
        [one] { $count } résultat, { $percent } %
       *[other] { $count } résultats, { $percent } %
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] { $count } résultat
       *[other] { $count } résultats
    }
search-first-matches =
    { $count ->
        [one] Premier résultat ({ $count })
       *[other] { $count } premiers résultats
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Notes
# The title of the page to write a note on.
notes-note-title = Note
notes-bookmark-label = Marque-page
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Surlignage
bookmark-not-ready = Les marque-pages ne sont pas encore prêts. Réessayez dans un instant.
notes-not-ready = Les surlignages ne sont pas encore prêts à être enregistrés. Réessayez dans un instant.
notes-highlight-missing = Ce surlignage n’est plus disponible.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Tous
notes-filter-highlights = Surlignages
notes-filter-bookmarks = Marque-pages
# Buttons, here and in notes-export.
notes-import = Importer
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Afficher
notes-export = Exporter
notes-exporting = Exportation…
notes-exported-to = Exporté vers { $path }
notes-export-error = Impossible d’exporter : { $error }
notes-open-page = Ouvrir la page { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Retirer
notes-add-note = Ajouter une note
notes-edit-note = Modifier la note
notes-delete-note = Supprimer la note
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Garder le texte saisi ?
notes-leave-it = Ne pas garder
# A button: changes where the highlight starts and ends.
notes-adjust = Ajuster
notes-retry-saving = Réessayer l’enregistrement
notes-koreader-path-placeholder = Chemin des métadonnées KOReader
notes-write-placeholder = Écrire une note
# In place of a page’s number, while it is looked for.
notes-locating = Recherche de l’emplacement…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Non localisé
notes-unresolved-count =
    { $count ->
        [one] { $count } note est introuvable dans le livre
       *[other] { $count } notes sont introuvables dans le livre
    }
notes-blank-page = Page sans texte
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (livre : { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Barré
notes-no-highlights-in-color = Aucun surlignage de cette couleur
notes-empty-highlights = Aucun surlignage pour l’instant
notes-empty-bookmarks = Aucun marque-page pour l’instant
notes-empty-title = Pas encore de notes
notes-empty-hint = Maintenez le doigt sur un mot et faites-le glisser pour surligner. Touchez le coin supérieur droit d’une page pour ajouter un marque-page.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Maintenez le doigt sur un mot et faites-le glisser pour surligner. Choisissez Marque-page dans le menu pour marquer une page.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Touchez le coin supérieur droit d’une page pour ajouter un marque-page.
notes-empty-bookmark-hint-menu = Choisissez Marque-page dans le menu pour marquer une page.
notes-loading = Chargement des notes…
notes-load-error = Impossible de charger les surlignages : { $error }
# Short messages, here and in notes-removed.
notes-saved = Enregistré
notes-removed = Retiré
notes-saved-after-retry = Enregistré après une nouvelle tentative
notes-save-error = Impossible d’enregistrer les surlignages et les notes : { $error }
notes-bookmark-error = Impossible de marquer cette page : { $error }
notes-limit-note =
    { $limit ->
        [one] Une note peut contenir jusqu’à { $limit } caractère.
       *[other] Une note peut contenir jusqu’à { $limit } caractères.
    }
notes-import-validating = Lecture et validation…
notes-import-error =
    Impossible de prévisualiser cette importation : { $error }

    Relancez l’aperçu pour continuer.
notes-import-nothing = Aucune note KOReader trouvée pour ce livre.
notes-import-path-changed = Le chemin a changé. Affichez l’aperçu du nouveau fichier pour voir son contenu.
notes-import-choose-file = Choisissez un fichier metadata.epub.lua et affichez l’aperçu de l’importation.
notes-import-confirm = Confirmer l’importation
notes-import-preview = Prévisualiser l’importation
notes-import-text-changed = La mise en page a changé. Relancez l’aperçu de l’importation.
notes-import-highlights-changed = Les surlignages ont changé. Relancez l’aperçu de l’importation.
notes-import-summary =
    Nouveaux éléments : { $highlights ->
        [one] { $highlights } surlignage
       *[other] { $highlights } surlignages
    }, { $bookmarks ->
        [one] { $bookmarks } marque-page
       *[other] { $bookmarks } marque-pages
    } · { $duplicates ->
        [one] { $duplicates } déjà importé
       *[other] { $duplicates } déjà importés
    } · { $unresolved ->
        [one] { $unresolved } non localisé
       *[other] { $unresolved } non localisés
    } · { $unsupported } non pris en charge
notes-import-unresolved-highlights = Les surlignages non localisés sont importés sans numéro de page.
notes-import-unresolved-bookmarks = Les marque-pages non localisés ne sont pas importés.
notes-import-one-way = Importation à sens unique. Les fichiers de KOReader ne sont pas modifiés.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Précédente
extend-page-on = Suivante
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Tirez une extrémité ou tournez la page
# Buttons that end the selection, here and to extend-cancel.
extend-done = Terminé
extend-save = Enregistrer
extend-cancel = Annuler

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Supprimer
# In place of an author’s name.
book-author-unknown = Auteur inconnu
book-details-amazon = S’ouvre dans le lecteur Amazon.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Auteur
book-fact-days-read = Jours de lecture
book-fact-file = Fichier
book-fact-first-read = Première lecture
book-fact-format = Format
book-fact-language = Langue
book-fact-metadata-error = Erreur de métadonnées
# How fast the book is read.
book-fact-pace = Vitesse de lecture
book-fact-pace-value = { $pace } mots/min
book-fact-pages-read = Pages lues
book-fact-series = Série
# Reading, finished and so on.
book-fact-status = Statut
book-fact-status-pinned = { $status } (épinglé à l’accueil)
book-fact-status-removed = { $status } (retiré de l’accueil)
book-fact-time-read = Temps de lecture
book-fact-title = Titre
book-stats-heading = Statistiques de lecture
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Terminé
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = relecture : { $percent } %
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Ajouté : { $when }
# A button at the bottom of Home.
home-card-library = Bibliothèque
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Stats
home-catalogs-line = Télécharger des livres depuis les catalogues
home-choose-folders = Choisir les dossiers
home-choose-folders-line = Si des livres sont déjà sur { $device }
home-empty-formats = Formats lus : EPUB, PDF, FB2, MOBI, AZW3, KFX, bandes dessinées, Markdown et fichiers texte.
home-empty-line = Les livres s’afficheront ici
home-empty-title = Pas encore de livres
home-folder-missing = { -app-name } ne trouve pas le dossier de votre bibliothèque. Il a peut-être été renommé, déplacé ou supprimé.
home-looking-line = Ils s’afficheront ici
home-looking-note = Avec beaucoup de livres, cela peut prendre quelques minutes.
home-looking-title = Recherche de livres
home-open-library-prompt = Ouvrez un livre dans la bibliothèque pour commencer à lire
home-page-of = Page { $page } sur { $pages }
home-send-books = Envoyer des livres par Wi-Fi
home-send-books-line = Depuis un téléphone ou un ordinateur
# Beside the cover of a book that isn’t started.
home-start-reading = Commencer à lire
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = Reste { $time }
# The name of the page Home, on the bar at the bottom.
home-title = Accueil
# A book of a series, on Home.
home-volume = Tome { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Terminé
nav-goal-min = { $done } sur { $goal } min
nav-goal-pages =
    { $count ->
        [one] { $done } sur { $goal } page
       *[other] { $done } sur { $goal } pages
    }
# A button while selecting books and folders: selects all of them.
library-action-all = Tout
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Effacer
library-action-details = Détails
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Terminé
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Abandonné
library-action-move = Placer
library-action-open = Ouvrir
library-action-select = Sélectionner
library-action-synopsis = Résumé
# A button: to the page before.
library-back = Retour
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Parcourir par
library-browse-files = Dossiers et fichiers
library-browse-show = Afficher
library-browse-sort = Trier par
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Garder les deux
library-count-finished =
    { $count ->
        [one] { $count } terminé
       *[other] { $count } terminés
    }
library-count-items =
    { $count ->
        [one] { $count } élément
       *[other] { $count } éléments
    }
library-count-other-files =
    { $count ->
        [one] { $count } autre fichier
       *[other] { $count } autres fichiers
    }
# While the contents of a folder are counted.
library-counting = Comptage…
library-delete-book-error = Impossible de supprimer le livre : { $error }
library-delete-book-text = Le livre sera supprimé de { $device }, avec sa position de lecture.
library-delete-folder-books =
    { $count ->
        [one] Le dossier et le livre qu’il contient seront supprimés de { $device }, avec sa position de lecture.
       *[other] Le dossier et les { $count } livres qu’il contient seront supprimés de { $device }, avec leurs positions de lecture.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = Le dossier et tout son contenu seront supprimés de { $device } : { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] Le dossier est vide. Il sera supprimé de { $device }.
        [1] Le dossier et le dossier vide qu’il contient seront supprimés de { $device }.
       *[other] Le dossier et les { $count } dossiers vides qu’il contient seront supprimés de { $device }.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Éléments supprimés avant l’arrêt : { $books }.
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = Il contient aussi : { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] Ces éléments seront supprimés de { $device } : { $items }.
        [1] Ces éléments seront supprimés de { $device }, avec la position de lecture du livre : { $items }.
       *[other] Ces éléments seront supprimés de { $device }, avec la position de lecture de chaque livre : { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] Supprimer { $count } élément ?
       *[other] Supprimer { $count } éléments ?
    }
library-delete-title = Supprimer « { $name } » ?
library-deleted-book-keep-sidecar = « { $name } » a été supprimé, mais pas ses données KOReader
# $items is library-count-items: “3 items”.
library-deleted-items = Éléments supprimés : { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = Éléments supprimés : { $items } (données KOReader conservées pour { $books })
library-deleted-name = « { $name } » supprimé
# While it works, here and in the other short texts with “…”.
library-deleting = Suppression…
library-empty-folder = Ce dossier est vide
library-empty-folder-line = Pour placer un livre ici, maintenez le doigt dessus dans la bibliothèque et choisissez Placer.
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = Aucun genre. Les genres proviennent des étiquettes des livres : sujets EPUB, étiquettes calibre et Markdown.
library-empty-group = Ce groupe est vide
library-empty-series = Aucune série. Les séries proviennent des métadonnées EPUB, FB2 et calibre.
library-finding-books = Recherche de livres
library-finish-body =
    { $count ->
        [one] Le livre non terminé sera marqué comme terminé. Sa position de lecture est conservée.
       *[other] Les { $count } livres non terminés seront marqués comme terminés. Leurs positions de lecture sont conservées.
    }
library-finish-body-uncounted = Les livres non terminés seront marqués comme terminés. Leurs positions de lecture sont conservées.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] Marquer { $count } élément comme terminé ?
       *[other] Marquer { $count } éléments comme terminés ?
    }
library-finish-title = Marquer « { $name } » comme terminé ?
# The answer that does it, under library-finish-title.
library-finish-answer = Terminé
library-finished-of = Terminés : { $finished } sur { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = Dossier créé
library-folder-renamed = Dossier renommé
# What became of a book: stopped reading without finishing it.
library-gave-up = Abandonné
library-go-to-a-letter = Aller à une lettre
library-go-to-a-page = Aller à une page
# Under the name of a held book: where it is.
library-held-in = Dans { $place }
# Under Delete: changes nothing.
library-keep = Garder
library-leave-as-is = Laisser tel quel
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } et { $last }
library-loading-states = Chargement des statuts de lecture…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Marqué comme abandonné
library-marked-finished = Marqué comme terminé
library-marked-books-finished =
    { $count ->
        [one] { $count } livre marqué comme terminé
       *[other] { $count } livres marqués comme terminés
    }
library-marked-books-unfinished =
    { $count ->
        [one] { $count } livre marqué comme non terminé
       *[other] { $count } livres marqués comme non terminés
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] { $count } livre de « { $name } » marqué comme terminé
       *[other] { $count } livres de « { $name } » marqués comme terminés
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] { $count } livre de « { $name } » marqué comme non terminé
       *[other] { $count } livres de « { $name } » marqués comme non terminés
    }
library-marked-unfinished = Marqué comme non terminé
library-marking-progress = Mise à jour des statuts dans « { $name } »…
library-marking-several = Marquage…
library-missing-folders-hint =
    { $count ->
        [1] Choisissez de nouveau les dossiers, ou touchez Actualiser s’il est de retour.
       *[other] Choisissez de nouveau les dossiers, ou touchez Actualiser s’ils sont de retour.
    }
library-missing-folders-line1 =
    { $count ->
        [1] { -app-name } ne trouve pas le dossier de bibliothèque { $paths }. Il a peut-être été renommé, déplacé ou supprimé.
       *[other] { -app-name } ne trouve pas les dossiers de bibliothèque { $paths }. Ils ont peut-être été renommés, déplacés ou supprimés.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = À déplacer
library-move-cancelled =
    { $skipped ->
        [0] Déplacement : { $moved } sur { $total } · le reste est resté en place
        [one] Déplacement : { $moved } sur { $total } · { $skipped } ignoré · le reste est resté en place
       *[other] Déplacement : { $moved } sur { $total } · { $skipped } ignorés · le reste est resté en place
    }
# What is asked, on the bar at the bottom.
library-move-choose = Choisir un dossier
# A button.
library-move-here = Déplacer ici
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = Déjà ici
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = Nouveau dossier dans { $folder }
library-move-one = Déplacer { $name }
library-move-one-to = Déplacer { $name } vers { $folder }
library-move-several-to =
    { $count ->
        [one] Déplacer { $count } élément vers { $folder }
       *[other] Déplacer { $count } éléments vers { $folder }
    }
library-move-they-are-here = Déjà ici
# The page to choose a folder on.
library-move-to = Déplacer vers
library-moved-items =
    { $skipped ->
        [0] Éléments déplacés : { $items }
        [one] Éléments déplacés : { $items } · { $skipped } ignoré
       *[other] Éléments déplacés : { $items } · { $skipped } ignorés
    }
# A button and a title.
library-new-folder-title = Créer dossier
# In place of a number of books.
library-no-books-short = Aucun livre
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = Non terminé
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Hors accueil
# A short message: the open book’s file is gone.
library-open-book-removed = Le livre a été retiré
library-open-state-unreadable = Impossible de lire la position enregistrée pour ce livre. Réessayez dans un instant.
# Why is on the line under it.
library-cannot-open = Impossible d’ouvrir « { $name } »
library-looking = Recherche de livres…
# A group of the books that fit in no other.
library-other-books = Autres livres
# A button on a held book: keep it on Home.
library-pin = Épingler
library-pin-limit =
    { $max ->
        [one] Vous pouvez épingler jusqu’à { $max } livre. Désépinglez-en d’abord un.
       *[other] Vous pouvez épingler jusqu’à { $max } livres. Désépinglez-en d’abord un.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Épinglé à l’accueil
library-removed-from-home = Retiré de l’accueil
# A button on a held folder: one short word.
library-rename = Renommer
# A button: looks for books once more.
library-rescan = Actualiser
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Seulement ses données KOReader
library-same-name-file = Un fichier de ce nom
library-same-name-folder = Un dossier de ce nom
# A switch: the next answer counts for the rest too.
library-same-name-others = Idem pour les autres
library-same-name-progress = Déplacés : { $moved } sur { $total }
library-same-name-skip = Ignorer
library-same-name-stop = Arrêter ici
library-same-name-title = { $name } s’y trouve déjà
library-save-choices-error = Impossible d’enregistrer le tri et l’affichage : { $error }
library-save-nav-error = Impossible d’enregistrer la navigation dans la bibliothèque : { $error }
library-save-status-error = Impossible d’enregistrer le statut du livre : { $error }
# A heading over earlier searches.
library-search-before = Recherches passées
# A heading over the parts of the library to search.
library-search-in = Chercher dans
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Ajoutés récemment
library-search-nothing = Aucun résultat
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = Aucun résultat dans { $place }
# A button under library-search-nothing-in.
library-search-everywhere = Chercher partout
library-search-nothing-line = Essayez moins de lettres, ou un autre titre ou auteur.
library-search-placeholder = Titre, auteur, série ou genre
# A button: takes an earlier search off the list.
library-search-remove = Retirer
library-search-remove-all = Tout retirer
# A title and a button.
library-search-title = Trouver
library-selection-changed = La sélection a changé. Sélectionnez de nouveau les éléments.
library-selection-count =
    { $count ->
        [one] { $count } élément sélectionné
       *[other] { $count } éléments sélectionnés
    }
library-selection-hint = Touchez un livre ou un dossier pour l’ajouter
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Terminé
library-synopsis-empty = Ce livre n’a pas de résumé
library-synopsis-empty-sheet = Ce livre n’a pas de résumé.
library-synopsis-error = Impossible de lire le résumé : { $error }
# The name of the page Library.
library-title = Bibliothèque
library-unfinish-body =
    { $count ->
        [one] Le livre sera marqué comme non terminé. Il s’ouvrira là où la lecture s’est arrêtée.
       *[other] Les { $count } livres seront marqués comme non terminés. Chacun s’ouvrira là où la lecture s’est arrêtée.
    }
library-unfinish-body-uncounted = Les livres seront marqués comme non terminés. Chacun s’ouvrira là où la lecture s’est arrêtée.
library-unfinish-title = Marquer comme non terminé ?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Non terminé
library-unpinned = Désépinglé de l’accueil
# A short message after Rescan.
library-updated = Bibliothèque actualisée
# How the library looks: as covers, or as a list.
library-view-covers = Couvertures
library-view-list = Liste
