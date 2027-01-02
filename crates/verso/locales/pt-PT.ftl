### Localização da interface do Verso (português de Portugal)

## Locale Metadata

locale-name = Português (Portugal)
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Cancelar
# On the keyboard: closes it.
action-done = Concluir
action-ok = OK
action-save = Guardar
common-cancel = Cancelar
common-close = Fechar
# A button that shows more about it.
common-details = Detalhes
common-ok = OK
common-try-again = Tentar novamente
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Desligado
# The same for one that is on.
switch-on = Ligado

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = jan.
month-short-2 = fev.
month-short-3 = mar.
month-short-4 = abr.
month-short-5 = mai.
month-short-6 = jun.
month-short-7 = jul.
month-short-8 = ago.
month-short-9 = set.
month-short-10 = out.
month-short-11 = nov.
month-short-12 = dez.
# The name of a month alone or before the year: “January 2026”.
month-long-1 = janeiro
month-long-2 = fevereiro
month-long-3 = março
month-long-4 = abril
month-long-5 = maio
month-long-6 = junho
month-long-7 = julho
month-long-8 = agosto
month-long-9 = setembro
month-long-10 = outubro
month-long-11 = novembro
month-long-12 = dezembro
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = janeiro
month-genitive-2 = fevereiro
month-genitive-3 = março
month-genitive-4 = abril
month-genitive-5 = maio
month-genitive-6 = junho
month-genitive-7 = julho
month-genitive-8 = agosto
month-genitive-9 = setembro
month-genitive-10 = outubro
month-genitive-11 = novembro
month-genitive-12 = dezembro
date-release = { $day } de { $month } de { $year }
clock-date = { $day } de { $month } de { $year }
clock-date-short = { $day } { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } AM
clock-pm = { $time } PM
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = hoje às { $time }
clock-since-yesterday = ontem às { $time }
clock-since-month-day = { $day } de { $month }
clock-since-date = { $day } de { $month } de { $year }
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = hoje
clock-ago-yesterday = ontem
clock-ago-days =
    { $count ->
        [one] há { $count } dia
       *[other] há { $count } dias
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
book-series-number = { $series } · Livro { $number }
# How the library is grouped: names of lists, here and to browse-status.
browse-folders = Pastas
browse-all-books = Todos os livros
browse-authors = Autores
browse-series = Séries
browse-genres = Géneros
browse-status = Estado de leitura
browse-count-folders =
    { $count ->
        [one] { $count } pasta
       *[other] { $count } pastas
    }
browse-count-books =
    { $count ->
        [one] { $count } livro
       *[other] { $count } livros
    }
browse-count-authors =
    { $count ->
        [one] { $count } autor
       *[other] { $count } autores
    }
browse-count-series =
    { $count ->
        [one] { $count } série
       *[other] { $count } séries
    }
browse-count-genres =
    { $count ->
        [one] { $count } género
       *[other] { $count } géneros
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Em leitura
status-not-started = Por ler
status-finished = Lido
status-gave-up = Abandonado
library-unknown-author = Autor desconhecido
# A group of the books that have no series.
library-not-in-a-series = Sem série
# In place of a book’s language.
library-language-unknown = Desconhecido
library-language-detected = { $language } (deteção automática)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (deteção automática; idioma indicado no ficheiro: { $tagged })
language-name-af = Africâner
language-name-ak = Acã
language-name-sq = Albanês
language-name-am = Amárico
language-name-ar = Árabe
language-name-hy = Arménio
language-name-az = Azerbaijano
language-name-eu = Basco
language-name-be = Bielorrusso
language-name-bn = Bengali
language-name-bs = Bósnio
language-name-br = Bretão
language-name-bg = Búlgaro
language-name-my = Birmanês
language-name-ca = Catalão
language-name-zh = Chinês
language-name-hr = Croata
language-name-cs = Checo
language-name-da = Dinamarquês
language-name-nl = Neerlandês
language-name-en = Inglês
language-name-eo = Esperanto
language-name-et = Estónio
language-name-fo = Feroês
language-name-fi = Finlandês
language-name-fr = Francês
language-name-fy = Frísio
language-name-gl = Galego
language-name-ka = Georgiano
language-name-de = Alemão
language-name-el = Grego
language-name-gu = Guzerate
language-name-he = Hebraico
language-name-hi = Hindi
language-name-hu = Húngaro
language-name-is = Islandês
language-name-id = Indonésio
language-name-ga = Irlandês
language-name-it = Italiano
language-name-ja = Japonês
language-name-jv = Javanês
language-name-kn = Canarês
language-name-kk = Cazaque
language-name-km = Khmer
language-name-ko = Coreano
language-name-ky = Quirguiz
language-name-lo = Laosiano
language-name-la = Latim
language-name-lv = Letão
language-name-lt = Lituano
language-name-lb = Luxemburguês
language-name-mk = Macedónio
language-name-ms = Malaio
language-name-ml = Malaiala
language-name-mt = Maltês
language-name-mr = Marata
language-name-mn = Mongol
language-name-ne = Nepalês
language-name-no = Norueguês
language-name-nb = Norueguês (Bokmål)
language-name-nn = Norueguês (Nynorsk)
language-name-oc = Occitano
language-name-or = Oriá
language-name-fa = Persa
language-name-pl = Polaco
language-name-pt = Português
language-name-pa = Panjabi
language-name-ro = Romeno
language-name-ru = Russo
language-name-gd = Gaélico escocês
language-name-sr = Sérvio
language-name-sn = Xona
language-name-si = Cingalês
language-name-sk = Eslovaco
language-name-sl = Esloveno
language-name-es = Espanhol
language-name-sw = Suaíli
language-name-sv = Sueco
language-name-tl = Tagalo
language-name-tg = Tajique
language-name-ta = Tâmil
language-name-tt = Tártaro
language-name-te = Telugo
language-name-th = Tailandês
language-name-tr = Turco
language-name-tk = Turcomeno
language-name-uk = Ucraniano
language-name-ur = Urdu
language-name-uz = Uzbeque
language-name-vi = Vietnamita
language-name-cy = Galês
language-name-yi = Iídiche
language-name-zu = Zulu
# What books are sorted by, here and to sort-recently-added.
sort-title = Título
sort-author = Autor
sort-series = Série
sort-recently-read = Leituras recentes
sort-recently-added = Adicionados recentemente
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Autor
bar-item-percent = Percentagem
bar-item-book-page = Página do livro
bar-item-battery = Bateria
reader-bar-pages-left =
    { $count ->
        [one] Falta { $count } página
       *[other] Faltam { $count } páginas
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] falta { $count } pág.
       *[other] faltam { $count } págs.
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, vinheta { $number } de { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, parte { $number } de { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = { $time } p/ fim do cap.
reader-bar-time-left-book = { $time } p/ fim do livro
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Realçar
annotation-style-underline = Sublinhar
annotation-style-strikethrough = Riscar
color-yellow = Amarelo
color-orange = Laranja
color-blue = Azul
color-pink = Rosa
color-green = Verde
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = Desativada
auto-rotate-portrait = Vertical
auto-rotate-landscape = Horizontal
auto-rotate-all = Todas

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = O Wi-Fi está desligado. Ligue-o para procurar atualizações.
update-err-not-connected = O Wi-Fi ainda não está ligado a nenhuma rede.
update-err-no-connection = Não foi possível ligar ao Wi-Fi. Verifique se há uma rede guardada ao alcance.
update-err-timeout = O servidor de atualizações demorou demasiado tempo a responder.
update-err-unreachable = Não foi possível contactar o servidor de atualizações. A rede tem acesso à Internet?
update-err-tls = Não foi possível estabelecer uma ligação segura. Verifique a data e a hora em { $device }.
update-err-not-found = Não foi encontrada nenhuma versão no servidor de atualizações.
update-err-http-status = O servidor de atualizações devolveu um erro ({ $code }).
update-err-too-large = O servidor de atualizações enviou um ficheiro maior do que o esperado.
update-err-insecure = O endereço de atualização não usa HTTPS.
update-err-fetch-other = Não foi possível descarregar as informações da versão.
update-err-no-keys = Esta compilação não tem chaves para verificar a assinatura das versões, pelo que não pode procurar atualizações.
update-err-needs-newer = Esta versão requer uma versão mais recente do { -app-name }. Instale-a manualmente.
update-err-manifest = As informações da versão estão danificadas.
update-err-unsigned = A versão foi ignorada porque não tem uma assinatura do { -app-name }.
update-err-stale = O servidor disponibilizou uma versão anterior à que já tinha indicado. Essa versão foi ignorada.
update-err-unread = Não foi possível ler o registo de atualizações do { -app-name }. Tente novamente daqui a um minuto.
# What went wrong with the last check, a sentence.
update-err-unknown = A última verificação falhou.
update-status-checking = A procurar atualizações…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Última tentativa: { $tried }. { $error }
update-status-error-checked = { $error } Última verificação: { $checked }.
update-status-error-tried-checked = Última tentativa: { $tried }. { $error } Última verificação: { $checked }.
update-status-available = O { -app-name } { $version } está disponível para descarregar ({ $size }).
update-status-available-checked = O { -app-name } { $version } está disponível para descarregar ({ $size }). Última verificação: { $checked }.
update-status-available-skipped = O { -app-name } { $version } está disponível para descarregar ({ $size }). Optou por ignorar esta versão.
update-status-available-skipped-checked = O { -app-name } { $version } está disponível para descarregar ({ $size }). Optou por ignorar esta versão. Última verificação: { $checked }.
update-status-from-file = O { -app-name } { $version } está pronto a ser instalado a partir de um ficheiro no dispositivo { $device }.
update-status-from-file-blocked = O { -app-name } { $version } já está no dispositivo { $device }, mas são necessários mais ficheiros para o instalar.
update-status-up-to-date = O { -app-name } está atualizado. Última verificação: { $checked }.
update-status-never-checked = Ainda não foi feita nenhuma verificação.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = Wi-Fi desligado
update-dl-title-not-connected = Wi-Fi sem ligação
update-dl-title-no-connection = Não foi possível ligar ao Wi-Fi
update-dl-title-tls = Não foi possível estabelecer uma ligação segura
update-dl-title-server = Não foi possível contactar o servidor de atualizações
update-dl-title-verification = A atualização não passou na verificação
update-dl-title-refused = Não é possível instalar esta atualização
update-dl-title-unread = Não foi possível ler o registo de atualizações
update-dl-title-low-battery = Bateria fraca
update-dl-title-no-space = Espaço insuficiente
update-dl-title-up-to-date = Já está atualizado
update-dl-title-newer = Já saiu uma versão mais recente
update-dl-title-update-first = Atualize primeiro o { -app-name }
update-dl-title-already-installed = Já está instalado
update-dl-title-unavailable = Indisponível
update-dl-title-already-removed = Já foi removido
update-dl-title-stopped = Descarga interrompida
update-dl-title-save = Não foi possível guardar a atualização
update-dl-title-cancelled = Atualização cancelada
update-dl-err-wifi-off-place = Ligue o Wi-Fi em Definições → Geral → Wi-Fi e tente novamente.
update-dl-err-not-connected = O Wi-Fi está ligado, mas ainda não se ligou a nenhuma rede. Tente novamente dentro de instantes.
update-dl-err-manifest = Não foi descarregado nada porque as informações da versão estavam danificadas. Tente novamente mais tarde.
update-dl-err-unsigned = Não foi descarregado nada porque a versão não tem uma assinatura do { -app-name }.
update-dl-err-low-battery = A bateria está a { $percent }%. Para atualizar, carregue-a até aos { $min }% ou ligue o carregador.
update-dl-err-no-space = Para atualizar, é preciso libertar mais { $size } de espaço em { $device }. Remova alguns livros e tente novamente.
update-dl-err-disk-full = O espaço de armazenamento em { $device } esgotou-se durante a descarga. Remova alguns livros e tente novamente.
update-dl-err-up-to-date = O { -app-name } já está atualizado.
update-dl-err-release-changed = Entretanto, saiu o { -app-name } { $version }. Volte a atualizar para instalar essa versão.
update-dl-err-module-update-first = Esta descarga requer a versão mais recente do { -app-name }. Atualize o { -app-name } e tente novamente.
update-dl-err-module-installed = Este componente já está instalado.
update-dl-err-module-unknown = Este componente já não está disponível.
update-dl-err-not-installed = Este componente não está instalado.
update-dl-err-network = A descarga foi interrompida. Tente novamente para a retomar.
update-dl-err-damaged = O ficheiro da atualização estava danificado. Não foi feita nenhuma alteração. Tente novamente mais tarde.
update-dl-err-storage = Não foi possível guardar a atualização em { $device }.
update-dl-err-cancelled = Atualização cancelada.
update-dl-title-part-damaged = Um ficheiro copiado está danificado
update-dl-title-files-changed = Um ficheiro foi alterado
update-dl-title-blocked = Faltam ficheiros
update-dl-err-part-damaged = O ficheiro { $file } está danificado, por isso nada foi alterado. Volte a copiá-lo.
update-dl-err-files-changed = O ficheiro foi alterado ou removido. Volte a copiá-lo para o dispositivo { $device }.
# $files is a list of file names.
update-dl-err-blocked = Copie primeiro { $files } para a pasta onde se encontra a atualização.
dict-dl-err-not-found = Não foi possível encontrar a lista de dicionários no servidor.
dict-dl-err-http-status = O servidor de dicionários devolveu um erro ({ $code }).
dict-dl-err-unreachable = Não foi possível contactar o servidor de dicionários. A rede tem acesso à Internet?
dict-dl-err-catalog-newer = A lista de dicionários requer uma versão mais recente do { -app-name }.
dict-dl-err-catalog-damaged = A lista de dicionários está danificada.
dict-dl-err-catalog-unsigned = A lista de dicionários foi ignorada porque não tem uma assinatura do { -app-name }.
dict-dl-err-stale = O servidor enviou uma lista de dicionários mais antiga. Essa lista foi ignorada.
dict-dl-err-not-offered = Este dicionário já não está disponível.
dict-dl-err-update-verso = Este dicionário requer o { -app-name } { $version } ou uma versão mais recente.
dict-dl-err-low-battery = A bateria está a { $percent }%. Carregue-a até aos { $min }% ou ligue o carregador.
dict-dl-err-no-space = São necessários { $needed } de espaço livre, mas só há { $free }. Remova primeiro alguns livros ou dicionários.
dict-dl-err-disk-full = O espaço de armazenamento esgotou-se. Liberte algum espaço e tente novamente.
dict-dl-err-download = A descarga foi interrompida. Tente novamente para a retomar.
dict-dl-err-damaged = O ficheiro descarregado estava danificado. Não foi instalado nada. Tente novamente.
dict-dl-err-storage = Não foi possível guardar o dicionário: { $error }
dict-dl-err-not-installed = Este dicionário não está instalado.
dict-dl-err-cancelled = Operação cancelada.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Nome de utilizador ou palavra-passe incorretos
sync-err-forbidden = O servidor recusou o acesso
sync-err-too-many-requests = O servidor está ocupado
sync-err-status = O servidor respondeu com o código { $code }
sync-err-network = Não foi possível contactar o servidor: { $error }
sync-err-unreadable = Não foi possível ler a resposta do servidor
sync-err-not-sync-server = O servidor respondeu, mas não como servidor de sincronização. Verifique o endereço.
sync-err-conflict = Outro dispositivo tem uma posição mais recente
sync-err-not-kept = O servidor não guardou a posição de leitura. Verifique o endereço e o nome de utilizador
sync-err-off = A sincronização do progresso de leitura está desativada
sync-err-no-login = Os dados de acesso ao servidor não estão configurados
sync-err-storage = Não foi possível ler o estado de sincronização guardado
sync-addr-spaces = O endereço não pode conter espaços
sync-addr-scheme = O endereço tem de começar por https:// ou http://
translate-key-too-long = A chave da API é demasiado longa.
translate-key-invalid = Esta chave não parece ser uma chave da API do DeepL.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = Não foi possível desligar o Wi-Fi
net-err-wifi-on = Não foi possível ligar o Wi-Fi
net-err-bluetooth-switch = Não foi possível alterar o estado do Bluetooth
net-err-bluetooth-on = Não foi possível ligar o Bluetooth
net-err-bluetooth-off = Não foi possível desligar o Bluetooth
net-err-wifi-ssh = Não foi possível alterar o estado do Wi-Fi ou do SSH
net-err-ssh-stop-wifi-on = Não foi possível parar o SSH. O Wi-Fi ficou ligado.
net-err-ssh-start = Não foi possível iniciar o SSH
net-err-ssh-stop = Não foi possível parar o SSH
ssh-not-installed = Não instalado (falta { $path })
ssh-no-keys = Não há chaves SSH. Adicione uma a { $path }

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = Sair do { -app-name }?
# A button: closes the app.
exit-button = Sair
exit-home-opens = Abre-se o ecrã inicial do { $device }.
# A button: doesn’t exit.
exit-stay = Ficar
exit-ssh-on-title = O SSH ainda está ligado
exit-ssh-on-message = Continua ativo depois de sair, por isso outros dispositivos ainda podem ligar-se.
exit-ssh-turning-off = A desligar o SSH…
exit-ssh-off-and-exit = Desligar e sair
exit-ssh-leave-on = Sair sem desligar
exit-ssh-off-failed = Não foi possível desligar o SSH. Tente novamente ou saia e deixe-o ligado.
exit-dictionary-busy = Ainda está a guardar as definições dos dicionários. Tente novamente dentro de instantes.
usb-connected-title = Ligado a um computador
usb-connected-message = Para copiar ficheiros, saia primeiro. Se o { $device } só estiver a carregar, pode continuar a ler.
# A button: closes the question.
usb-keep-reading = Continuar a ler
sleep-refused-downloading = Não é possível suspender enquanto decorre a descarga de uma atualização
sleep-refused-kept-awake = Não é possível suspender enquanto a opção Manter ativo estiver ligada
sleep-refused-failed = Não foi possível pôr { $device } em suspensão
# A short message; $name is the file’s.
report-saved = Relatório guardado: { $name }
report-failed = Não foi possível criar o relatório de problema
report-saved-title = Relatório guardado
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = Para o enviar, leia este código ou abra:
# $path is the report’s file.
report-send-attach = Anexe aí { $path }. Copie-o em Transferência por Wi-Fi → Ficheiros → Relatórios ou por USB. Os nomes dos livros foram retirados, mas qualquer pessoa pode ler o que lá publicar.
screenshot-in =
    { $count ->
        [one] Captura de ecrã dentro de { $count } segundo
       *[other] Captura de ecrã dentro de { $count } segundos
    }
screenshot-still-saving = A captura de ecrã anterior ainda está a ser guardada
screenshot-save-failed = Não foi possível guardar a captura de ecrã
screenshot-saved = Captura de ecrã guardada: { $name }
screenshot-no-space = Espaço insuficiente para guardar a captura de ecrã
screenshot-frozen = Não é possível guardar a captura de ecrã enquanto o { -app-name } reinicia
toast-save-auto-rotate-failed = Não foi possível guardar a definição de rotação automática
toast-save-auto-brightness-failed = Não foi possível guardar a definição de brilho automático
toast-auto-brightness-refused = O Kindle não ativou o brilho automático
toast-save-dark-mode-failed = Não foi possível guardar a definição de modo escuro
toast-save-page-animation-failed = Não foi possível guardar a definição de animação ao virar a página
toast-save-page-buttons-failed = Não foi possível guardar a configuração dos botões de página
toast-save-page-taps-failed = Não foi possível guardar os toques na página
# Taps on the page of a book were turned off.
toast-only-swipes = Agora só funciona deslizar. Deslize para cima para abrir o menu.
toast-save-swipe-flashes-failed = Não foi possível guardar a opção «Deslizar»
toast-save-deep-blacks-failed = Não foi possível guardar os pretos mais profundos
toast-save-orientation-failed = Não foi possível guardar a orientação
toast-creating-report = A criar o relatório de problema…
toast-sync-setup-first = Configure primeiro a sincronização do progresso de leitura nas Definições
toast-syncing = A sincronizar…
# A short message after sync.
toast-synced = Sincronização concluída
untested-title = Ainda não testado neste dispositivo ({ $device })
untested-message-place = Este modelo ainda não foi testado: { $model }. Se algo parecer errado: Definições → Geral → Ajuda → Comunicar um problema.
# A page of Settings for developers.
developer-title = Programador
developer-keep-awake = Manter ativo
developer-keep-awake-note = A suspensão por inatividade fica desativada até reiniciar { $device }. Entretanto, nem o botão de alimentação nem a capa de suspensão funcionam.
developer-keep-awake-error = Não foi possível alterar a opção Manter ativo

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Atualizar
tile-transfer = Transferência por Wi-Fi
# The same where the tile is narrow.
tile-transfer-short = Transferir
tile-calibre = Calibre
tile-settings = Definições
# Puts the device to sleep.
tile-sleep = Suspender
# Also a row of Settings, General: closes the app.
tile-exit = Sair
# Saves a problem report.
tile-report = Relatório
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Captura
# Opens the page about the device.
tile-about = Acerca de
drawer-checking = A verificar…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Escuro
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Rodar
# The page slides when it is turned.
drawer-tile-animation = Animação
# The two page buttons change places.
drawer-tile-swap-keys = Inverter
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Toques na página
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Deslizar
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Pretos profundos
# A button: syncs the place with other devices now.
drawer-tile-sync = Sincronizar
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Auto
# The title of the choice that Rotate opens.
drawer-rotation = Rotação
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Vertical
rotation-upside-down = Ao contrário
rotation-left-up = Esquerda em cima
rotation-right-up = Direita em cima
rotation-left-up-note = Esquerda em cima: o lado esquerdo do { $device } fica no topo.
rotation-auto-rotate = Rotação auto
# A key of the keyboard: starts the search. One word.
keyboard-search = Pesquisar
keyboard-languages-heading = Idiomas na tecla do globo
# The page of a list: “2 of 5”.
pager-counter = { $current } de { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = Não foi possível paginar este texto: { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Voltar
# The title of a book’s table of contents.
contents-title = Índice
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Notas de rodapé e finais
contents-notes-out = Excluir
# In place of the list.
contents-loading = A carregar o índice…
contents-empty = Este livro não tem índice
contents-count-in = Contar no progresso
contents-leave-out = Excluir do progresso
contents-entry-pages =
    { $count ->
        [one] { $count } página
       *[other] { $count } páginas
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Ir para a nota
footnote-empty = Esta nota não tem texto.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Recortar margens
page-view-contrast = Contraste
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Mostrar
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Página
page-view-width = Largura
page-view-columns = Colunas
page-view-grid = Grelha
page-view-panels = Vinhetas
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = Da direita para a esquerda

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = Armazenamento de { $device }
folder-add-action = Adicionar esta pasta
folder-use-instead = Usar esta pasta em vez da anterior
folder-overridden = A variável VERSO_BOOKS define as pastas da biblioteca.
folder-library-add-note = Os livros desta pasta e das suas subpastas aparecem na biblioteca.
folder-library-narrow-note = A biblioteca passa a mostrar apenas esta pasta em vez de { $outer }.
folder-library-already = Esta pasta já faz parte da biblioteca.
# A short message; $name is a folder.
folder-added = Pasta adicionada: { $name }
folder-library-uses = A biblioteca passou a usar { $name }
folder-save-library-error = Não foi possível guardar as pastas da biblioteca
folder-open-error = Não foi possível abrir esta pasta.
# A button: goes to the folder this one is in.
folder-up-to = Subir para { $folder }
# In place of the list.
folder-no-subfolders = Sem subpastas
folder-choice-no-books = Ainda não há livros neste { $device }. É possível ler EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, banda desenhada e Markdown, mas não livros com DRM. Envie alguns por Wi-Fi a partir de um computador ou telemóvel.
folder-choice-loose-cap = Há pelo menos 1000 livros na raiz do armazenamento de { $device }, fora das pastas. O { -app-name } não procura livros aí. Mova-os para uma pasta por USB ou em Transferência por Wi-Fi → Ficheiros.
folder-choice-loose =
    { $count ->
        [one] Há { $count } livro na raiz do armazenamento de { $device }, fora das pastas. O { -app-name } não procura livros aí. Mova-o para uma pasta por USB ou em Transferência por Wi-Fi → Ficheiros.
       *[other] Há { $count } livros na raiz do armazenamento de { $device }, fora das pastas. O { -app-name } não procura livros aí. Mova-os para uma pasta por USB ou em Transferência por Wi-Fi → Ficheiros.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = Sem livros
folder-choice-cap-books = 1000+ livros
folder-choice-books-count =
    { $count ->
        [one] { $count } livro
       *[other] { $count } livros
    }
folder-choice-looking = A procurar livros em { $device }…
folder-choice-inside-chosen = Esta pasta está dentro de { $folder }, que já está selecionada
folder-choice-keep-one = Mantenha pelo menos uma pasta selecionada
dict-folder-verso-always = Esta é a pasta de dicionários do { -app-name }. Está sempre incluída na pesquisa.
dict-folder-already = Esta pasta já consta da lista de pastas de dicionários com o nome «{ $name }».
dict-folder-max =
    { $max ->
        [one] Só é possível pesquisar até { $max } pasta. Remova primeiro uma pasta da lista.
       *[other] Só é possível pesquisar até { $max } pastas. Remova primeiro uma pasta da lista.
    }
dict-folder-search-note = O { -app-name } procura dicionários StarDict nesta pasta e nas suas subpastas.
dict-folder-already-simple = Esta pasta já consta da lista de pastas de dicionários.
dict-folder-save-error = Não foi possível guardar as pastas de dicionários
# The title of a page: the folders with dictionaries.
dict-folders-title = Pastas de dicionários
dict-folders-add-koreader = Adicionar pasta do KOReader
# A button: reads the folders once more.
dict-folders-look-again = Procurar de novo
dict-folders-add-search = Adicionar pasta de dicionários
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Descargas
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = Sem dicionários
dict-folders-count =
    { $count ->
        [one] { $count } dicionário
       *[other] { $count } dicionários
    }
dict-folders-not-installed = Não instalado
dict-folders-not-found = Não encontrado
dict-folders-unreadable = Leitura incompleta · { $count }
dict-folders-limit = Demasiados ficheiros · { $count }
dict-folders-always-included = Sempre incluída · { $status }
dict-folders-limit-detail = O { -app-name } interrompeu a pesquisa nesta pasta. Alguns dicionários podem não aparecer.
dict-folders-verso-detail = O { -app-name } pesquisa sempre na sua própria pasta. Pode copiar dicionários StarDict para esta pasta ou para qualquer uma das suas subpastas.
dict-folders-config-error = Não foi possível ler as definições das pastas de dicionários. O { -app-name } pesquisa apenas na sua própria pasta. Ao adicionar uma pasta, substitui as definições anteriores. { $error }
dict-folders-note = O { -app-name } pesquisa nestas pastas e nas respetivas subpastas. Remover uma pasta da lista não apaga ficheiros. Toque numa pasta para ver os detalhes.
# A short message; $name is a folder.
dict-folder-removed = Pasta removida da lista: { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = Não foi possível ler os dados do KOReader.
ko-import-failed = Não foi possível importar os dados do KOReader.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }. Não foi possível guardar os dados: { $error }.

    Volte a executar a importação para importar o que falta.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = Não foram importados dados do KOReader
ko-import-done-progress =
    { $count ->
        [one] Foi importado o progresso de leitura do KOReader para { $count } livro
       *[other] Foi importado o progresso de leitura do KOReader para { $count } livros
    }
ko-import-done-highlights =
    { $count ->
        [one] Foram importados os realces do KOReader de { $count } livro
       *[other] Foram importados os realces do KOReader de { $count } livros
    }
ko-import-done-both =
    { $progress ->
        [one] Foi importado o progresso de leitura do KOReader para { $progress } livro e os realces para { $highlights }
       *[other] Foi importado o progresso de leitura do KOReader para { $progress } livros e os realces para { $highlights }
    }
ko-import-partial-progress =
    { $total ->
        [one] Foi importado o progresso de leitura de { $done } de { $total } livro
       *[other] Foi importado o progresso de leitura de { $done } de { $total } livros
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] Foram importados os realces de { $highlights-done } de { $highlights-total } livro
       *[other] Foram importados os realces de { $highlights-done } de { $highlights-total } livros
    }
ko-import-partial-both =
    { $total ->
        [one] Foi importado o progresso de leitura de { $done } de { $total } livro
       *[other] Foi importado o progresso de leitura de { $done } de { $total } livros
    } e { $highlights-total ->
        [one] os realces de { $highlights-done } de { $highlights-total } livro
       *[other] os realces de { $highlights-done } de { $highlights-total } livros
    }
ko-import-empty = Não foi encontrado progresso de leitura nem realces do KOReader.
ko-import-empty-copy = O KOReader guarda-os junto de cada livro. Copie as respetivas pastas juntamente com os livros.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } realce
       *[other] { $count } realces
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
        [one] Não foi possível ler { $count } livro: { $names }
       *[other] Não foi possível ler { $count } livros: { $names }
    }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] Não foi possível ler { $count } livro. Entre eles: { $names }
       *[other] Não foi possível ler { $count } livros. Entre eles: { $names }
    }
ko-import-note-up-to-date = Não há nada a importar: o { -app-name } já tem todos os dados.
am-import-read-failed = Não foi possível ler os dados do leitor da Amazon.
am-import-failed = Não foi possível importar os dados do leitor da Amazon.
am-import-done-none = Não foram importados dados do leitor da Amazon
am-import-done-progress =
    { $count ->
        [one] Foi importado o progresso de leitura do leitor da Amazon para { $count } livro
       *[other] Foi importado o progresso de leitura do leitor da Amazon para { $count } livros
    }
am-import-empty = Não foi encontrado progresso de leitura do leitor da Amazon.
am-import-empty-note = O leitor da Amazon guarda a posição em cada livro KFX, AZW3 e MOBI que nele for aberto. Os livros protegidos mostram o progresso de qualquer forma.
am-import-note = Só a posição em cada livro. Os realces e as notas ficam no leitor da Amazon.

## Updates, Rollback & What’s New

update-blocked = Inicie o { -app-name } normalmente para instalar atualizações.
# A button: installs the update.
update-action = Atualizar
# A button: closes the question.
update-later = Mais tarde
# The question before an update, and the line under it for a download.
update-question-title = Atualizar para o { -app-name } { $version }?
update-question-size = Tamanho da descarga: { $size }.
update-no-notes = Não há notas para esta versão.
update-file-parts = Também instala: { $names }
# $files is a list of file names.
update-file-blocked = Copie primeiro { $files } para a pasta onde se encontra o ZIP ou remova essa descarga em «Descargas».
# The title of a page: optional parts of the app.
downloads-title = Descargas
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = A instalar { $name }
update-removing-module = A remover { $name }
update-refused-title = Não foi possível reiniciar
update-refused-body = O { -app-name } não conseguiu guardar o estado de leitura, por isso ficou aberto. A atualização já foi descarregada e será instalada quando tentar novamente.
update-preparing = A preparar…
update-restarts-soon = O { -app-name } vai reiniciar dentro de instantes.
# A title: the app is being updated.
update-to-version = Atualizar para { $version }
update-note-unchanged = Nada foi alterado: o { -app-name } { $version } continua instalado.
go-back-title = Voltar ao { -app-name } { $version }?
# A button: goes back to the older version.
go-back-confirm = Voltar
go-back-message = O { -app-name } reinicia com a versão { $previous } e não voltará a propor a versão { $current }. Os livros, as definições e as posições de leitura mantêm-se.
go-back-going = A repor a versão anterior…
# A button: keeps the newer version.
go-back-stay = Ficar na { $version }
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = A aplicação fechou com o erro { $code } durante o arranque.
rollback-reason-abort = Um erro interno interrompeu o arranque.
rollback-reason-signal = A aplicação falhou durante o arranque (sinal { $signal }).
rollback-reason-hang = A aplicação não abriu em dois minutos.
rollback-reason-interrupted = O arranque foi interrompido duas vezes, por exemplo, devido a um reinício.
rollback-reason-install = Não foi possível colocar os ficheiros no local correto.
rollback-reason-other = O iniciador indicou o motivo «{ $reason }».
rollback-download-undone = Descarga revertida
rollback-module-asked = A alteração às descargas foi anulada, como pedido.
rollback-module-undone = A aplicação não arrancou depois da alteração às descargas, por isso a alteração foi anulada.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = A versão { $version } continua instalada.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Versão anterior reposta
rollback-title-version = { -app-name } { $version } reposto
rollback-asked = A aplicação voltou à versão { $version }, como pedido.
# The same where its number isn’t known.
rollback-asked-previous = A aplicação voltou à versão anterior, como pedido.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = A versão { $version } não voltará a ser proposta.

## News on Home

# A report of the crash waits to be sent.
news-crash = A aplicação fechou-se sozinha
news-crash-line = Foi guardado um relatório
# $place is a folder on the device.
news-crash-text = Há um relatório no { $device }, em { $place }. Para o enviar, copie-o por Wi-Fi.
# Under “Back to version …” on Home: why.
news-back-asked = Como pedido
news-back-download = A aplicação não arrancou com a alteração
news-back-failed-version = A versão { $version } não arrancou
# The same where its number isn’t known.
news-back-failed-new = A nova versão não arrancou
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = A versão { $version } não arrancou.
# The same where its number isn’t known.
rollback-failed-new = A nova versão não arrancou.
news-back-not-again = Não voltará a ser proposta.
news-updated = Atualizado para a versão { $version }
news-updated-line = Ver as novidades
news-untested-line = O que fazer se algo parecer errado
news-update = A versão { $version } está pronta
news-update-line = As novidades e a atualização
news-update-from-file = De um ficheiro

## Work That Takes a While

# A button: stops the work.
progress-stop = Parar
update-getting = A descarregar o { -app-name } { $version }
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } de { $total }. Depois, reinicia.
update-waits-for-check = A aguardar a verificação…
update-checking = A verificar os ficheiros…
import-looking = A procurar…
import-looked =
    { $total ->
        [one] Verificados: { $done } de { $total } livro
       *[other] Verificados: { $done } de { $total } livros
    }
import-books-done =
    { $total ->
        [one] { $done } de { $total } livro
       *[other] { $done } de { $total } livros
    }
import-highlights-done =
    { $total ->
        [one] Realces: { $done } de { $total } livro
       *[other] Realces: { $done } de { $total } livros
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } livro com uma posição mais recente
       *[other] { $count } livros com uma posição mais recente
    }
import-finished =
    { $count ->
        [one] { $count } livro concluído
       *[other] { $count } livros concluídos
    }
import-given-up =
    { $count ->
        [one] { $count } livro abandonado
       *[other] { $count } livros abandonados
    }
import-open-skipped =
    { $count ->
        [one] { $count } livro está aberto e fica de fora
       *[other] { $count } livros estão abertos e ficam de fora
    }
import-one-way = Os ficheiros do KOReader não são alterados.
# A button: copies the places and highlights here.
import-bring-over = Importar
# A button: closes the question.
import-not-now = Agora não
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Movidos: { $done } de { $total }
stopped-deleted = Apagados: { $done } de { $total }
stopped-marked-finished = Marcados como concluídos: { $done } de { $total }
stopped-marked-unfinished = Marcados como não concluídos: { $done } de { $total }
stopped-move-one = Não foi possível mover «{ $name }». Continua onde estava.
stopped-move-two = Não foi possível mover «{ $name }», por isso a operação parou. Esse item e «{ $other }» continuam onde estavam.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] Não foi possível mover «{ $name }», por isso a operação parou. Esse item e mais { $count } continuam onde estavam.
       *[other] Não foi possível mover «{ $name }», por isso a operação parou. Esse item e mais { $count } continuam onde estavam.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = «{ $name }» já está em «{ $folder }», mas nem todos os seus dados do KOReader puderam ser movidos, por isso a operação parou.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] Mais { $count } item continua onde estava.
       *[other] Mais { $count } itens continuam onde estavam.
    }
stopped-delete-one = Não foi possível apagar «{ $name }». Continua no mesmo local.
stopped-delete-two = Não foi possível apagar «{ $name }» e «{ $other }». Continuam no mesmo local.
stopped-delete-more =
    { $count ->
        [one] Não foi possível apagar «{ $name }» e mais { $count } item. Continuam no mesmo local.
       *[other] Não foi possível apagar «{ $name }» e mais { $count } itens. Continuam no mesmo local.
    }
stopped-mark-one = Não foi possível marcar «{ $name }». Fica como estava.
stopped-mark-two = Não foi possível marcar «{ $name }», por isso a operação parou. Esse item e «{ $other }» ficam como estavam.
stopped-mark-more =
    { $count ->
        [one] Não foi possível marcar «{ $name }», por isso a operação parou. Esse item e mais { $count } ficam como estavam.
       *[other] Não foi possível marcar «{ $name }», por isso a operação parou. Esse item e mais { $count } ficam como estavam.
    }
stopped-skipped =
    { $count ->
        [one] { $count } item foi ignorado.
       *[other] { $count } itens foram ignorados.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] { $count } livro que estava dentro foi apagado.
       *[other] { $count } livros que estavam dentro foram apagados.
    }
stopped-sidecars =
    { $count ->
        [one] Os dados do KOReader de { $count } livro apagado foram mantidos.
       *[other] Os dados do KOReader de { $count } livros apagados foram mantidos.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Pesquisar nas definições
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Nenhuma definição encontrada
# A short message over any page of Settings.
settings-save-error = Não foi possível guardar esta definição
settings-page-about = Acerca de { $device }
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Leitura
settings-page-library = Biblioteca
settings-page-help = Ajuda
settings-page-gestures = Gestos
settings-page-advanced = Avançadas
settings-page-dark-mode = Modo escuro
settings-page-sleep-picture = Imagem de suspensão
settings-page-language = Idioma
settings-page-library-folders = Pastas
# What the page Home of the app shows.
settings-page-home = Início
# How the covers of books look.
settings-page-covers = Capas
settings-page-text = Texto
settings-page-page-layout = Layout
settings-page-text-files = Ficheiros TXT
settings-page-interface-font = Tipo de letra da interface
interface-font-note = Para os menus e botões, não para os livros.
settings-page-sync-server = Servidor
settings-page-catalogs = Catálogos
# A row and a title; its value is the folder.
settings-page-catalog-folder = Guardar livros em
settings-page-calibre = Calibre
settings-page-calibre-folder = Enviar livros para
settings-page-screen = Ecrã
settings-page-sync = Sincronizar
settings-page-general = Geral
settings-page-highlights-marks = Realces e marcas
settings-page-tapping = Tocar na página
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Limpar a página
# Which hand holds the device.
settings-page-hand = Mão usada
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Idiomas do teclado
settings-page-prepare = Preparar os livros
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Opções de leitura
settings-head-library = Opções da biblioteca
settings-head-screen = Opções do ecrã
settings-head-sync = Opções de sincronização
settings-head-general = Opções gerais
# Rows of Settings.
settings-row-calibre = Calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Telemóvel e outros leitores
settings-row-quick-settings = Definições rápidas
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = Do navegador
settings-value-calibre = Do Calibre, num computador
settings-kw-rotation = orientação, rodar, virar, horizontal, vertical, rotação automática
settings-kw-hand = canhoto, esquerdino, destro, uma mão, lado, painel, zonas de toque
# A row and a title.
settings-short-updates = Atualizações
settings-kw-display = ecrã, visualização, orientação, interface
settings-kw-library = livros, localização, pastas, pastas da biblioteca, adicionar pasta
settings-kw-lookup = consulta, definições, dicionários, traduzir, dicionários e tradução, gerir dicionários, stardict, palavras
settings-kw-wifi = sem fios, rede, transferência, Wi-Fi e transferência
settings-kw-updates = versão, atualizar, atualizações, atualizações e descargas
settings-kw-downloads = descargas, tipos de letra, formas das palavras, instalar, remover
settings-kw-help = apoio, erro, relatório
settings-kw-gestures = toques, deslizar, tocar, manter premido, como se faz, menu
settings-kw-dark-mode = noite, inverter, escuro, imagem residual
settings-kw-sleep-picture = proteção de ecrã, papel de parede, imagem, fotografia, selecionada, fixa, única
settings-kw-language = idioma, inglês, russo, português, interface
settings-kw-translate = deepl, google, traduzir, tradução
settings-kw-top-drawer = mosaicos, definições rápidas, painel, painel superior
settings-kw-home = recentes, estatísticas, estatísticas de leitura, começar a ler
settings-kw-covers = miniaturas, distintivos, esticar, proporções, margens, leitura, percentagem, pontos, barras de progresso, pré-visualizações de pastas
settings-kw-keyboard-layouts = escrever, idioma, teclado, disposição, escrita, teclados, disposições do teclado, inglês, alemão, espanhol, dinamarquês, norueguês, sueco, russo, ucraniano, árabe, hebraico
settings-kw-text = tipo de letra, fonte, tamanho, peso, negrito, espaçamento entre linhas, espaçamento entre palavras, contraste, alinhamento, justificar, parágrafos, avanço, hifenização, estilos do livro, css, tipografia, ignorar o do livro, manter do livro
settings-kw-page-layout = margens, barras, barra superior, barra inferior, cabeçalho, rodapé, linha de progresso, marcas de capítulo, barra de estado, duas páginas, horizontal, de lado, prolongar o texto, mais uma linha
settings-kw-pages = números de página, página do livro, editora, páginas reais, numeração, notas de rodapé, notas finais, notas, páginas, caracteres, letras
settings-kw-tap-zones = toque, virar páginas, canhoto, metades, marcador, rtl, árabe, hebraico, direita para a esquerda, zonas de toque, toques laterais, virar páginas com um toque, toques na página, só deslizar, sem querer, áreas de toque
settings-kw-highlights = sublinhar, riscar, realces, cor, marca de leitura, marcador
settings-kw-text-files = txt, texto simples, readme, licença, pequenos
settings-kw-interface-font = tipo de letra, interface, menus, inter, aspeto, idioma
settings-kw-server-settings = sincronização, definições do servidor, bookorbit, koreader, crosspoint, servidor, kosync, posição, sincronização do progresso, amazon, um servidor, telemóvel, leitor
settings-kw-sync-server = sincronização, bookorbit, koreader, crosspoint, kosync, endereço, sessão, palavra-passe, dados, título, metadados
settings-kw-refresh = imagem residual, piscar, atualização, e-ink, atualização completa, atualização completa das páginas dos livros, atualização completa dos menus e da biblioteca
settings-kw-catalogs = opds, calibre, descarregar livros
settings-kw-catalog-folder = descargas, destino dos livros
settings-kw-calibre = calibre, dispositivo sem fios, enviar para o dispositivo, computador
settings-kw-calibre-folder = calibre, onde guardar os livros
settings-kw-about = dispositivo, sistema, modelo, memória, ram, armazenamento, cpu, firmware, tempo de funcionamento, ip, endereço, rede, monitor, versão

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Modelo
about-firmware = Firmware
# How long the device has been on.
about-running-for = Ligado há
about-running-under-minute = Menos de um minuto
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
        [one] { $count } dia
       *[other] { $count } dias
    }
about-ip-address = Endereço IP
about-not-connected = Sem ligação
# A size: “256 MB”.
about-mib = { $value } MB
about-memory-and-storage = Memória e armazenamento
about-free-memory = Memória livre
about-used-by-verso = Usada por esta aplicação
about-free-storage = Espaço livre
# Free memory or storage, of all there is.
about-free-mb = { $free } de { $total } MB
about-free-mb-est = { $free } de { $total } MB (est.)
about-free-gb = { $free } de { $total } GB
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Processador, no total
about-cpu-verso = Processador, esta aplicação
# A switch: the numbers follow while the page is open.
about-keep-measuring = Medir continuamente
about-kw-interval = em tempo real, intervalo, frequência

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Melhor
letters-normal = Normal
# A row and a title: how the letters are drawn.
advanced-letters = Desenho das letras
advanced-note = Opções técnicas. Tudo funciona bem sem mexer nelas.
letters-fast = Rápido
letters-best-note = Letras como f e i unem-se, como nos livros impressos. É a que demora mais a abrir os livros.
letters-normal-note = Fica quase igual e abre mais depressa. Em caso de dúvida, deixe esta opção.
letters-fast-note = É a que abre mais depressa, mas os espaços entre as letras podem ficar irregulares.
shaping-next-book = A partir do próximo livro que for aberto.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Pontuação suspensa
advanced-hanging-line = As vírgulas e os pontos saem um pouco para a margem, para que a borda do texto pareça alinhada.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Automática
advanced-prelayout-charging = Só durante o carregamento
# Books are never prepared ahead.
advanced-prelayout-off = Desligado
advanced-prepare-note = Os próximos livros abrem mais depressa. Gasta um pouco de bateria.
advanced-kw-prelayout = bateria, carregamento, preparar livros, cache, desempenho, pré-paginação em segundo plano
general-ask-exit = Perguntar antes de sair
general-kw-exit = sair, fechar, terminar, confirmar
# The hand that holds the device, or the side its panels open on.
hand-left = Esquerda
hand-right = Direita
hand-note = Os painéis abrem deste lado e as zonas de toque mudam com ele.
hand-note-panels = Os painéis abrem deste lado.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Parar a loja Kindle
advanced-kindle-store-line = Liberta alguma memória. A loja volta a funcionar depois de sair.
# A heading over options for developers.
advanced-developer = Programador
advanced-kw-shaping = ligaduras, sistemas de escrita, tipos de letra, freetype, harfbuzz, composição do texto, letras, letras ligadas
advanced-kw-hanging = tipografia, margem
advanced-kw-confirm-exit = sair, fechar, ssh, confirmar antes de sair
advanced-kw-kindle-store = memória, ram, amazon, loja, serviços
advanced-kw-developer = depuração

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Equilibrado
dark-use = Usar o modo escuro
# The value of the row Dark mode.
dark-mode-on = Ligado
dark-mode-off = Desligado
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Limpar a página após este número de páginas
# A tile under dark-clear-label.
dark-refresh-as-light = Como no modo claro
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Nunca
dark-chapter-flash-search = Piscar no início dos capítulos no modo escuro
dark-pictures = Imagens e capas
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = Menos
dark-cleaner = Mais limpo
dark-flashes = Cintilação no modo escuro
dark-flashes-note = «Menos» deixa mais sombras. «Mais limpo» pisca mais vezes.
dark-kw-flashes = predefinição do modo escuro
dark-clear-search = Limpar a página no modo escuro
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Só a imagem
dark-chapter-tile = Piscar no início dos capítulos
dark-pictures-no-flash = Sem cintilação
dark-pictures-screen = Todo o ecrã
dark-pictures-search = Imagens e capas no modo escuro
dark-kw-use = noite
dark-kw-refresh = imagem residual, cintilação, atualização completa no modo escuro
dark-kw-pictures = cintilação, imagens
# A label: how the page is turned.
display-orientation = Orientação
display-auto-rotate-note = Na vertical ou na horizontal, o ecrã mantém a orientação escolhida e só pode rodar 180 graus.
display-refresh-every-page = Todas as páginas
refresh-fast-turns = Virar páginas depressa
refresh-clear-note = O ecrã E-ink pode manter sombras ténues das páginas anteriores. Uma breve cintilação remove-as.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = Nos livros, após este número de páginas
refresh-books-search = Limpar a página nos livros
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = Nas listas e menus, após este número de páginas
refresh-lists-search = Limpar a página nas listas e menus
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Nunca
refresh-swipe-tile = Deslizar em vez de piscar (experiência)
refresh-swipe-search = Deslizar em vez de piscar
refresh-every-pages =
    { $count ->
        [one] Todas as páginas
       *[other] A cada { $count } páginas
    }
refresh-kw-swipe-flashes = deslizar em vez de piscar, animação, cintilação, imagem residual, sombras, atualização completa
refresh-kw-fast-turns = velocidade, rápido, lento, folhear, virar páginas, imagem residual, cintilação
display-page-animation = Animação ao virar a página
display-page-animation-note = A nova página entra a deslizar.
advanced-sharper = Letras mais nítidas
advanced-sharper-note = Torna alguns tipos de letra mais nítidos e outros piores.
display-kw-hinting = nitidez, definição, píxeis, grelha, glifos, hinting, hinting do tipo de letra
display-kw-orientation = rodar, horizontal, vertical
display-kw-auto-rotate = sensor, orientação, vertical, horizontal, bloquear
display-kw-flash = imagem residual, cintilação, atualização completa, páginas dos livros, menus
display-kw-animation = animação, deslizar, virar página
interface-font-not-found = Não foi possível encontrar { $font }. A usar Inter.
interface-deep-blacks = Pretos mais profundos nas imagens
interface-deep-blacks-note = As capas e as imagens ficam menos cinzentas.
interface-kw-deep-blacks = contraste, escuro, cinzento, cinza, desbotado, capas, banda desenhada, bd, manga, imagens
keyboard-kw-layout = teclado, disposição, idioma
keyboard-languages-note = É possível ativar vários. A tecla do globo alterna entre eles.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } mosaico
       *[other] { $count } mosaicos
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Toque num mosaico para ver o que faz.
drawer-edit-drag = Arraste-o para o mover.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = Nas definições rápidas, mantenha um mosaico premido para abrir as suas definições.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Adicionar
drawer-edit-take-out = Retirar
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Sempre presente
drawer-edit-full = O máximo é 12. Retire um primeiro.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Fora do painel
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Liga e desliga o Wi-Fi.
drawer-about-bluetooth = Liga e desliga o Bluetooth. Emparelhe dispositivos nas definições do { $device }.
drawer-about-dark = Texto branco sobre preto. As capas e as imagens ficam como estão.
drawer-about-rotate = Põe o ecrã de lado ou ao contrário.
drawer-about-refresh = Faz piscar o ecrã uma vez para remover sombras.
drawer-about-transfer = Enviar livros de um telemóvel ou computador por Wi-Fi.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Desligado: na página, só funciona deslizar.
drawer-about-exit = Volta aos ecrãs normais do { $device }.
drawer-about-settings = Abre todas as definições.
drawer-about-sleep = Suspende o { $device }, como o botão de alimentação.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Envia agora a página atual para os outros dispositivos.
drawer-about-calibre = Liga-se ao Calibre num computador.
# When the page is turned.
drawer-about-animation = A nova página entra a deslizar.
# When the screen is cleared.
drawer-about-slide-flash = Desliza a página em vez de piscar. Uma experiência.
drawer-about-deep-blacks = Torna as capas e as imagens menos cinzentas.
drawer-about-screenshot = Guarda uma imagem do ecrã após 5 segundos.
drawer-about-report = Guarda no { $device } um relatório de um problema. Não envia nada.
# The model of the device.
drawer-about-about = Mostra o modelo, a memória e o espaço livre.
drawer-about-ssh = Para entusiastas: controlar o { $device } a partir de um computador.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = Os dois botões de página trocam de lugar.
help-report = Comunicar um problema
help-report-sends = Guarda um relatório e mostra para onde o enviar
help-creating-report = A criar o relatório…
# Opens the user guide.
help-open-guide = Manual do utilizador
help-guide-unread = Não é possível ler o manual do utilizador. Para o recuperar, instale novamente a aplicação.
help-kw-guide = manual, guia, instruções
help-run-setup = Repetir a configuração inicial
help-setup-about = A mão usada, virar páginas e os livros
help-gestures-line = O que cada gesto faz num livro
help-kw-setup = primeira utilização, boas-vindas
help-kw-report = criar relatório de problema, erro, registo, comentários, apoio
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Em pilha
library-preview-icon = Ícone
library-folders-about = Os livros em pastas dentro destas também são encontrados. Desligar uma pasta esconde os seus livros e mantém a posição em cada um.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books }, pasta oculta
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, em { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = Pasta do KOReader, { $books }
library-amazon-books = Livros da Amazon
library-amazon-books-line = Da loja Kindle. Abrem no leitor da Amazon
library-amazon-opening = A abrir no leitor da Amazon…
library-amazon-failed = O leitor da Amazon não abriu o livro.
library-amazon-restart = Saia e volte a iniciar a aplicação para abrir livros da Amazon.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Livros da loja
library-store-books-folder = Livros da loja
library-store-books-note =
    { $count ->
        [one] { $count } livro protegido por DRM está oculto.
       *[other] { $count } livros protegidos por DRM estão ocultos.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = numeração das séries
library-covers-formats = formatos
# A row and a title.
library-koreader-import = Importação do KOReader
library-amazon-import = Importação do leitor da Amazon
library-kw-amazon-books = loja kindle, comprados, kindle unlimited, emprestados, drm, protegidos
library-text-files-line = Mostra livros .txt. Os ficheiros minúsculos e as notas como README continuam ocultos.
library-kw-store-books = kobo, kepub, drm, protegidos, ocultos
library-kw-koreader = progresso, posições, koreader, importar, realces, amazon
library-kw-amazon-import = progresso, posições, kindle, amazon, importar
library-reset-stats = Repor estatísticas de leitura
library-reset-stats-title = Repor todas as estatísticas de leitura?
library-reset-stats-message = O tempo de leitura, as páginas e as sessões de todos os livros serão apagados, juntamente com os dias consecutivos e o calendário. As datas de conclusão e a meta diária mantêm-se. Esta ação não pode ser desfeita.
library-kw-reset-stats = estatísticas, tempo de leitura, dias consecutivos, apagar, eliminar, começar de novo, repor estatísticas de leitura
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Adicionar livros
# The value of the row Catalogs: there are none.
catalog-none = Nenhum
catalog-count =
    { $count ->
        [one] { $count } catálogo
       *[other] { $count } catálogos
    }
# A button and a title.
catalog-add = Adicionar catálogo
catalog-none-note = Um catálogo é uma biblioteca na Internet ou em casa. Adicione um para descarregar os seus livros.
# A row; its value is a folder.
catalog-save-to = Guardar livros em
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Pasta com mais livros
# The same as a value, with less room.
catalog-folder-default-row = Pasta com mais livros
# The value when no folder has books yet.
catalog-folder-auto = Predefinição integrada
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Tipo
# A catalog of another kind.
catalog-preset-other = Outro
catalog-name = Nome
catalog-name-and-password = Nome e palavra-passe
# The value of Name and password: the catalog needs none.
catalog-login-none = Nenhum
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Ainda sem endereço
catalog-address = Endereço
catalog-username = Nome de utilizador
catalog-password = Palavra-passe
# In the empty field, when a password is saved.
catalog-password-keep = Deixe em branco para manter a palavra-passe guardada
catalog-test-connection = Testar ligação
# The value of "Test the connection".
catalog-test-checking = A verificar…
# What the test found: the catalog answers.
catalog-test-works = Funciona
catalog-test-wifi-off = O Wi-Fi está desligado. Ligue-o e tente novamente.
catalog-test-login = Nome de utilizador ou palavra-passe incorretos
catalog-test-forbidden = O servidor recusou este catálogo
catalog-test-not-a-catalog = Este endereço não é um catálogo OPDS
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = O catálogo não respondeu
catalog-no-answer-home = { $host }. Verifique se o computador está ligado e na mesma rede Wi-Fi.
catalog-no-answer-web = { $host }. Esta rede pode não ter acesso à Internet.
catalog-check-login = { $host }. Verifique os dados de acesso em Definições → Biblioteca → Catálogos.
catalog-test-unreachable = Não foi possível contactar o servidor neste endereço.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Por configurar
# A button: takes the catalog off the list.
catalog-remove = Remover
catalog-remove-title = Remover o catálogo?
catalog-remove-message = Remover «{ $name }»? Os livros descarregados ficam na biblioteca. Esta ação não pode ser desfeita.
catalog-save-failed = Não foi possível guardar o catálogo
catalog-not-encrypted = Este catálogo não é cifrado: outras pessoas na rede podem ler a palavra-passe.
catalog-kw-open = opds, calibre, livros online, descarregar livros
catalog-kw-add = novo catálogo, opds
catalog-kw-save-to = pasta de descargas, destino dos livros
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, tipo
catalog-kw-name = nome do catálogo
catalog-kw-address = url opds, endereço do servidor
catalog-kw-login = nome de utilizador, palavra-passe
catalog-kw-test = verificar ligação
catalog-kw-remove = apagar catálogo
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Adicionar catálogo
# In place of the catalog’s list.
catalog-loading = A carregar…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = Pesquisar em { $name }
# The title of the page with what a search found.
catalog-search-for = «{ $words }»
catalog-truncated =
    { $limit ->
        [one] A mostrar { $limit } entrada; esta lista continua no servidor
       *[other] A mostrar as primeiras { $limit } entradas; esta lista continua no servidor
    }
catalog-search-failed = Não foi possível obter a pesquisa deste catálogo
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Descarregar
catalog-sample = Amostra
catalog-other-files = Outros ficheiros
# Stops the download of a book.
catalog-book-stop = Parar
# What a catalog says about a book: each stands before its value.
catalog-about-series = Série
catalog-about-language = Idioma
catalog-about-subject = Tema
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Ficheiros
# Under a file’s format, before its size.
catalog-file-best = Melhor para ler
# Little room: not longer than the English.
catalog-file-amazon = Também no leitor Amazon
catalog-file-sample = Os primeiros capítulos
catalog-file-sample-line = Amostra, { $format }
catalog-not-available = Indisponível no { -app-name }
catalog-book-gone = Este livro já não está na biblioteca
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = Na biblioteca
catalog-row-downloading = A descarregar, { $percent }%
# The download failed.
catalog-row-failed = Falhou
# The download hasn’t started.
catalog-state-waiting = Em espera
catalog-state-finishing = A concluir…
catalog-sheet-error = { $error }
catalog-err-login = Nome de utilizador ou palavra-passe incorretos
catalog-err-wifi-off = Ligue o Wi-Fi para descarregar este livro
catalog-err-not-connected = A ligar ao Wi-Fi…
catalog-err-no-connection = Não foi possível ligar ao Wi-Fi
catalog-err-unreachable = Não foi possível contactar o catálogo
catalog-err-timeout = O catálogo demorou demasiado tempo a responder
catalog-err-busy = O catálogo está ocupado. Tente novamente mais tarde
catalog-err-status = O servidor respondeu com o código { $code }
catalog-err-forbidden = O servidor recusou esta descarga
catalog-err-not-found = Este livro já não está no catálogo
catalog-err-too-large = Este livro é demasiado grande para descarregar
catalog-err-space = Espaço insuficiente em { $device }
catalog-err-live-edited = Os dados ao vivo foram alterados. Tente descarregar novamente
catalog-err-unsupported = O { -app-name } não consegue ler este formato
catalog-err-unknown-catalog = Este catálogo já não está guardado
catalog-err-disk = Não foi possível guardar o livro
catalog-web-invalid = Verifique o nome, o endereço e os dados de acesso e tente novamente.
catalog-web-not-found = Este catálogo já não está guardado
catalog-web-save-failed = Não foi possível guardar o catálogo.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = livros recentes
# The value when Home shows only the open book.
home-current-only = Só o livro atual
home-recent-books = Livros recentes
home-kw-recent = começar a ler, estante, capas
home-kw-stats = estatísticas, tempo, dias consecutivos, cartão, estatísticas de leitura
home-kw-goal = meta, objetivo, minutos, páginas, dias seguidos, dias consecutivos, meta diária
home-value-stats = estatísticas
# A heading and a switch: how long was read today.
home-today = Leitura de hoje
home-today-search = Leitura de hoje no Início
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Meta diária: { $goal }
# A button: deletes the statistics.
home-reset-stats = Repor estatísticas
home-reset-stats-note = Apaga todo o tempo de leitura e os dias consecutivos. Pede confirmação.
covers-folder-previews = Pré-visualizações de pastas
covers-stretch = Esticar as capas para preencher a moldura
covers-series-badges = Números das séries nas capas
covers-kw-previews = miniaturas
covers-kw-stretch = proporções, margens, contornos, ajuste
covers-kw-series = distintivos
covers-format-tags = Formatos nos livros
covers-kw-formats = pdf, epub, cbz, fb2, tipo de ficheiro, extensão, distintivos
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Pilhas
covers-value-latest = Último lido
covers-value-icons = Ícones
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Aspeto das pastas
# Its cover stands for the folder.
covers-last-read = O último livro lido
# A heading over what is shown on a cover.
covers-on = Nas capas
# A switch: each book of a series shows its number on the cover.
covers-series = Séries
# A switch: the kind of file, such as PDF.
covers-format = Formato
covers-format-note = Uma pequena etiqueta na capa, como PDF ou FB2.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Esticar até encher
# A heading: how far a book is read, under its cover.
covers-progress = Progresso
# A solid line, or dots.
covers-bar-line = Linha
covers-bar-dots = Pontos
# A switch: the line is longer for longer books.
covers-bar-longer = Maior nos livros mais longos
progress-style-search = Estilo da barra de progresso
progress-length = A barra varia com a extensão do livro
progress-kw-style = leitura, percentagem, pontos, estilo
progress-kw-length = tamanho, páginas, por extensão do livro
# A button and a title.
folders-add = Adicionar pasta
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Obter dicionários

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Barras superior e inferior
page-layout-top = Barra superior
page-layout-bottom = Barra inferior
page-layout-progress-only = Só a linha de progresso
page-layout-none = Sem barras
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Tocar para a página anterior
zones-side = Faixa estreita
zones-half = Metade da página
zones-swipes-note = Deslizar funciona sempre.
# Under the choice Off of Tapping the page.
zones-off-note = Só funciona deslizar. Para os lados vira a página, para cima abre o menu, para baixo abre as definições rápidas. As ligações continuam a abrir com um toque.
zones-kw-label = toque, virar páginas, canhoto
zones-kw-corner = remover marcador, marcador, tocar no canto superior direito
zones-kw-word-mark = marca de leitura, toque duplo, onde parei, tocar duas vezes numa palavra, marcar a posição
zones-kw-rtl = rtl, árabe, hebraico, direita para a esquerda, sentido, inverter o sentido da mudança de página em livros da direita para a esquerda
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Recuar
tap-zone-menu = Menu
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Páginas do ecrã
pages-book = Páginas do livro
pages-numbers = Números de página
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = Para o Índice, as Notas e a Pesquisa. O número no fundo da página escolhe-se em «Página».
pages-notes-out-search = Não contar as notas no progresso
pages-notes-skip-search = Saltar as notas ao virar páginas
# How many letters make one page.
pages-letters = Letras por página
pages-letters-label = Se um livro não tiver números de página
pages-notes-label = Notas no fim de um livro
pages-notes-out = Não as contar no progresso
pages-notes-skip = Saltá-las ao virar páginas
pages-kw-chars = geradas, caracteres, página do livro, páginas fixas, caracteres por página
pages-kw-hide-notes = notas de rodapé, notas finais, ocultas, não linear, percentagem
pages-kw-skip-hidden = notas de rodapé, notas finais, notas, não linear, virar páginas
reading-swap-buttons = Inverter botões de página
reading-swap-buttons-note = Cada botão passa a virar a página no sentido oposto.
reading-double-tap = Tocar duas vezes para virar a página
reading-double-tap-note = Toque duas vezes na parte de trás ou na lateral do Kindle para avançar para a página seguinte.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Virar páginas
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Ligado
# They do nothing.
tap-turns-off = Desligado
reading-fast-turns-line = Ao folhear depressa, as páginas perdem nitidez e depois recuperam-na.
reading-rtl-turns = Livros da direita para a esquerda viram ao contrário
reading-koreader = Verificar o progresso de leitura no KOReader
reading-kw-swap = inverter, teclas
reading-kw-double-tap = toque, parte de trás, moldura, gesto, página seguinte
reading-kw-koreader = sincronizar, posição, koreader, sincronização do progresso, verificar
highlights-kw-style = sublinhar, riscar
highlights-kw-colour = cor
# A heading over the style and the colour of new highlights.
highlights-new = Novos realces
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Realçar
highlights-style-search = Estilo dos novos realces
highlights-colour-search = Cor dos novos realces
# A heading over the marks a tap makes.
highlights-marks = Marcas
highlights-reading-mark = Tocar duas vezes numa palavra para marcar a posição
highlights-corner = Tocar no canto superior para pôr um marcador
text-value = { $font }, { $size } pt
text-sample-1 = O mar, liso e pálido à primeira luz da manhã, mal se mexia. Uma fila de gaivotas descrevia círculos lentos sobre o molhe.
text-sample-2 = Dobrou a carta duas vezes, guardou-a entre as páginas e seguiu pelo caminho da falésia antes de o nevoeiro se dissipar.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Capa do livro
sleep-show-pictures = Imagens
# Pictures come one after another, by their names.
sleep-order-in-order = Sequencial
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = Preencher
# The same for a picture.
sleep-picture-fill = Preencher
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = Branco
sleep-bg-black = Preto
sleep-subfolders-note = As imagens nas subpastas de verso/sleep não são utilizadas.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Mostrar
sleep-show-search = Conteúdo do ecrã de suspensão
# A heading in Settings, Screen.
sleep-heading = Em suspensão
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Capa
sleep-cover-search = Capa de suspensão
sleep-pictures-search = Imagens de suspensão
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Capa num livro, senão imagens
# A tile and a value: all of the cover shows.
sleep-size-whole = Inteira
# The same for a picture.
sleep-picture-whole = Inteira
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Faixas pretas
sleep-sides-white = Faixas brancas
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Inteira, faixas pretas
sleep-cover-value-white = Inteira, faixas brancas
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Ordem
# In random order.
sleep-order-shuffled = Aleatória
# A tile that opens the choice of one picture.
sleep-always-one = Sempre a mesma
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Tamanho
sleep-behind-label = Atrás da imagem
# Behind a picture stays the page that showed before.
sleep-bg-page = Página
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Coloque imagens em verso/sleep por USB ou Transferência por Wi-Fi.
sleep-pictures-count =
    { $ready ->
        [0] Ainda não há imagens, por isso aparece a capa do livro. Coloque ficheiros PNG ou JPEG em verso/sleep por USB ou Transferência por Wi-Fi.
        [one] { $ready } imagem. Coloque mais em verso/sleep por USB ou Transferência por Wi-Fi.
       *[other] { $ready } imagens. Coloque mais em verso/sleep por USB ou Transferência por Wi-Fi.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Ainda não há imagens, por isso aparece a capa do livro. Ignoradas: { $skipped }. Coloque ficheiros PNG ou JPEG em verso/sleep por USB ou Transferência por Wi-Fi.
        [one] { $ready } imagem. Ignoradas: { $skipped }. Coloque mais em verso/sleep por USB ou Transferência por Wi-Fi.
       *[other] { $ready } imagens. Ignoradas: { $skipped }. Coloque mais em verso/sleep por USB ou Transferência por Wi-Fi.
    }
sleep-kw-cover = ecrã de suspensão, proteção de ecrã, papel de parede, capa, preencher, recortar, faixas, branco, preto
sleep-kw-pictures = ecrã de suspensão, proteção de ecrã, papel de parede, fotografia, imagem, baralhar, aleatório, ordem, selecionada, fixa, única, ajustar, fundo, transparente
sleep-cover-fill-search = Capa a preencher o ecrã de suspensão
sleep-cover-background-search = Fundo da capa no ecrã de suspensão
sleep-order-search = Ordem das imagens de suspensão
# A row: the one picture that shows.
sleep-picture = Imagem
sleep-fit-search = Ajuste da imagem de suspensão
sleep-background-search = Fundo da imagem de suspensão
sleep-kw-show = ecrã de suspensão, proteção de ecrã, papel de parede, capa, imagens
sleep-kw-cover-fill = proteção de ecrã, recortar, ampliar, escala, faixas, ajustar
sleep-kw-cover-background = proteção de ecrã, branco, preto, faixas
sleep-kw-order = proteção de ecrã, baralhar, aleatório, única, fixa, uma
sleep-kw-fit = proteção de ecrã, recortar, escala
sleep-kw-background = proteção de ecrã, transparente, sobreposição, branco, preto

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = { $time } até ao fim do capítulo
sleep-line-book-time = { $time } até ao fim do livro
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Última página deste capítulo
        [one] Falta { $number } página neste capítulo
       *[other] Faltam { $number } páginas neste capítulo
    }
sleep-line-book-pages =
    { $count ->
        [0] Última página do livro
        [one] Falta { $number } página no livro
       *[other] Faltam { $number } páginas no livro
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Última página
        [one] Falta { $number } página
       *[other] Faltam { $number } páginas
    }
# A row and a title: a line of text about the book.
sleep-line = Linha sob a capa
sleep-line-show = Mostrar
sleep-line-show-search = Mostrar a linha sob a capa
# The value of the row Line under the cover: there is no line.
sleep-line-off = Desligado
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = Neste capítulo
sleep-line-book = No livro
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Linha de progresso
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Tempo restante
sleep-line-pages-left = Páginas restantes
sleep-line-title = Título
sleep-line-percent = Percentagem
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Nenhuma
sleep-line-progress-chapter = Capítulo
sleep-line-progress-book = Livro
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = tempo restante
sleep-line-summary-pages = páginas restantes
sleep-line-summary-title = título
sleep-line-summary-percent = percentagem
sleep-line-summary-progress = progresso
# The line under the cover of a finished book.
sleep-line-finished = Concluído
sleep-kw-line = suspensão, ecrã de suspensão, proteção de ecrã, progresso, barra, tempo restante, minutos, percentagem, páginas, capítulo, título

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = O Google Tradutor está ativo. A chave do DeepL ({ $tier }) fica guardada caso volte a mudar de serviço.
translate-note-deepl-with-key = Está a ser usada a chave da API do DeepL ({ $tier }) que guardou. Para idiomas não suportados pelo DeepL, é usado o Google Tradutor.
# A row and a title; its value is Google or DeepL.
translate-title-with = Traduzir com
translate-note-key = O Google funciona de imediato. O DeepL precisa de uma chave gratuita do respetivo site.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Escrever a chave
translate-change-the-key = Mudar a chave
translate-remove-the-key = Remover a chave
translate-send-key = Enviá-la por Wi-Fi
translate-send-key-search = Enviar a chave do DeepL por Wi-Fi
translate-deepl-key = Chave da API do DeepL
translate-key-saved = Chave da API do DeepL guardada
translate-enter-api-key = Introduza uma chave da API
# A heading over Google and DeepL.
translate-provider = Serviço
translate-provider-search = Serviço de tradução
translate-remove-key-search = Remover chave do DeepL
translate-key-removed = Chave da API do DeepL removida
translate-kw-provider = deepl, google
translate-kw-key = token
translate-kw-transfer = colar, chave
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } pronta
# A button: opens the question about the update.
updates-button = Atualizar
# The top of Updates: the version that is ready, and the line under it.
updates-ready = { -app-name } { $version } pronto a instalar
updates-size-and-date = { $size }, de { $date }.
updates-file-ready = Pronto a instalar a partir de um ficheiro no { $device }.
updates-file-waiting = No { $device }, à espera de mais ficheiros.
updates-you-skipped = Esta versão foi ignorada.
updates-you-have = Versão instalada: { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Instalada: uma compilação de desenvolvimento da versão { $version }.
# In place of a version that is ready.
updates-up-to-date = Tudo atualizado
# A row: what changed in every version.
updates-all-changes = Todas as alterações
# A button: this version isn’t offered again.
updates-skip = Ignorar esta
updates-refused-older = O ficheiro { $name } destina-se a uma versão anterior do { -app-name }.
updates-refused-not-release = O ficheiro { $name } não é um ZIP de uma versão 0.6.0 ou posterior do { -app-name }.
updates-refused-needs-newer = O ficheiro { $name } requer uma versão mais recente do { -app-name }.
updates-refused-not-ours = O ficheiro { $name } não é uma versão desta aplicação, por isso foi ignorado.
updates-refused-damaged = O ficheiro { $name } está danificado.
updates-dev-on = Modo de programador ativado
updates-dev-off = Modo de programador desativado
updates-dev-off-restart = Modo de programador desativado. Reinicie { $device } para voltar a permitir a suspensão.
updates-install-search = Instalar atualização
# A row; its value is the version’s number.
updates-version = Versão
# A row and a heading.
updates-check = Procurar atualizações
# A button.
updates-check-now = Verificar agora
updates-checked = Verificado: { $when }
# A row and a title.
updates-whats-new = Novidades
updates-auto-off = Desativada. O { -app-name } só procura atualizações quando lhe pedir.
updates-auto-dev = Desativada em instalações de desenvolvimento.
# Under updates-auto-check.
updates-auto-when = Quando a aplicação inicia ou sai da suspensão com o Wi-Fi ligado
updates-auto-check = Procurar automaticamente
updates-auto-check-search = Procurar atualizações automaticamente
updates-go-back = Voltar à versão { $version }
updates-kw-version = informações, compilação
updates-kw-check = atualizar, nova versão
updates-kw-whats-new = notas da versão, alterações
updates-kw-go-back = reverter, repor, versão anterior
# Under Wi-Fi, while it changes.
wifi-note-turning-on = A ligar…
wifi-note-turning-off = A desligar…
wifi-note-checking = A verificar o Wi-Fi…
wifi-note-on-ssh = Ligado. Desligar o Wi-Fi também para o SSH.
wifi-note-unknown = Não foi possível ler o estado do Wi-Fi. Volte a abrir as Definições para tentar novamente.
wifi-auto-label = Wi-Fi automático
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Ligado
# A tile, and the value of the row Wi-Fi.
wifi-off = Desligado
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Automático
wifi-off-about = Fica desligado até ser ligado aqui.
wifi-on-about = Fica ligado.
wifi-automatic-about = Liga-se só quando é preciso. Poupa bateria.
wifi-note-until-sleep = Ligado até o { $device } entrar em suspensão, depois Automático.
wifi-transfer = Transferência por Wi-Fi
transfer-ask-code = Pedir um código
transfer-ask-code-note = Desligado: qualquer pessoa nesta rede Wi-Fi pode enviar livros e ver os da biblioteca
wifi-kw-wifi = sem fios, rede, internet
wifi-kw-auto = sem fios, rede, wi-fi automático, wifi
wifi-kw-transfer = carregar, enviar, computador, navegador, pedir código
wifi-kw-code = pedir código, código, pin, palavra-passe, emparelhamento, início de sessão
wifi-kw-ssh = terminal, remoto, programadores, servidor SSH
# Under SSH, while it changes.
ssh-note-starting = A iniciar…
ssh-note-stopping = A parar…
ssh-note-off = Para entusiastas: controlar o { $device } a partir de um computador.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    ou root@{ $ip }. O SSH continua ativo depois de fechar o { -app-name }. Desligue-o para poupar bateria.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    O SSH continua ativo depois de fechar o { -app-name }. Desligue-o para poupar bateria.
ssh-note-waiting-wifi = Ligado. À espera de ligação Wi-Fi…
ssh-note-no-wifi-connection = Ligado, mas o Wi-Fi ainda não se ligou. Verifique a rede nas definições de { $device }.
ssh-note-no-network = Ligado, mas sem rede. Ligue o Wi-Fi para estabelecer ligação.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Automático
sync-dir-manual = Manual
# A choice: another server than the ones named.
sync-preset-another = Outro
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Desligado
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = agora mesmo
sync-ago-minutes =
    { $count ->
        [one] há { $count } min
       *[other] há { $count } min
    }
sync-ago-hours =
    { $count ->
        [one] há { $count } hora
       *[other] há { $count } horas
    }
sync-ago-earlier = anteriormente
sync-note-wrong-login = Nome de utilizador ou palavra-passe incorretos. A sincronização automática fica em pausa até alterar os dados de acesso.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Sincronização concluída: { $when }
sync-note-unreachable = Não foi possível contactar o servidor. Última tentativa: { $when }.
sync-note-error = { $error }. Última tentativa: { $when }.
sync-note-idle = Envia as posições ainda não enviadas e consulta o progresso do livro aberto.
# A button.
sync-now = Sincronizar agora
sync-server-label = Sincronização com servidor
sync-off-note = Retome a leitura onde ficou num telemóvel, num leitor Web ou noutro leitor de livros digitais através de um servidor de sincronização BookOrbit ou KOReader.
sync-amazon = Sincronizar com o leitor da Amazon
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Manter a mesma posição
sync-amazon-row = Leitor da Amazon
sync-amazon-line = Mantém a mesma página em ambos.
sync-koreader-line = Se o livro foi lido lá por último, propõe ir para essa página.
sync-devices-line = Continuar lá na mesma página. Requer uma conta.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Sincronização
sync-when = Quando
sync-when-search = Quando sincronizar
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = ao abrir
sync-when-waking = ao despertar
sync-when-closing = ao fechar
sync-kw-when = sincronização, opções de sincronização, automático, manual, abrir, despertar, intervalo, wi-fi, wifi, bateria
# The tiles of the panel When.
sync-get-label = Obter a posição mais recente
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = Ao abrir um livro
sync-get-wake = Ao despertar
# A heading: when the place is sent to the server.
sync-send-label = Enviar a posição
sync-send-closing = Ao fechar um livro ou suspender
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = Também durante a leitura
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Desligado
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [one] A cada minuto
       *[other] A cada { $count } minutos
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Bateria mínima para ligar o Wi-Fi e sincronizar
sync-what-to-send = O que enviar
sync-what-to-send-search = O que enviar ao servidor
sync-kw-what = sincronização, realces, notas, título, autor, detalhes, metadados
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Posição
sync-send-value-highlights = realces
sync-send-value-details = título
sync-send-highlights-tile = Realces e notas
sync-send-details-tile = Título e autor
sync-send-only-place = Este servidor só aceita a posição.
sync-send-with-place = São enviados com a posição.
sync-send-not-encrypted = Este servidor não é cifrado: outras pessoas na rede podem ler estes dados.
sync-same-book = Como reconhecer o mesmo livro
sync-kw-match = sincronização, correspondência, nome do ficheiro, conteúdo, documento, binário, calibre, encontrar livros por
# How the same book is recognised on two devices.
sync-match-contents = Pelo conteúdo do ficheiro
sync-match-filename = Pelo nome do ficheiro
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Importar uma vez
sync-from-koreader = Do KOReader
sync-from-koreader-line = Copia a última página de cada livro e os realces
sync-from-amazon = Do leitor da Amazon
sync-from-amazon-line = Copia a última página de cada livro
sync-kw-amazon = sincronização, posição, progresso, kindle, amazon, sincronização do progresso
sync-kw-sync = sincronização, posição, bookorbit, koreader, crosspoint, readest, servidor, sincronização do progresso
sync-kw-send = sincronização, posição, automático, manual, enviar
sync-kw-actions = consultar, enviar
sync-koreader-note = Servidor público do KOReader. Crie primeiro uma conta no KOReader.
sync-bookorbit-note = Use os dados de acesso de «Definições → KOReader» no BookOrbit.
sync-crosspoint-library-note = Crie primeiro uma conta na aplicação CrossPoint Sync ou no respetivo site. Por predefinição, a aplicação oculta os livros sem título ou nome de ficheiro.
# Rows and fields for the login to the server.
sync-username = Nome de utilizador
sync-password = Palavra-passe
sync-test-the-connection = Testar ligação
# The value of Test the connection.
sync-test-running = A testar…
sync-test-works = Funciona
sync-enter-password = Introduza uma palavra-passe
sync-server-search = Servidor de sincronização
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Servidor
# In place of an address or a login that isn’t typed yet.
sync-not-set = Por configurar
sync-address = Endereço
sync-address-search = Endereço do servidor de sincronização
sync-login = Nome de utilizador e palavra-passe
sync-name-and-password = Nome e palavra-passe
sync-password-missing = Falta a palavra-passe
sync-test-unreachable = Não foi possível contactar o servidor.
sync-test-error = { $error }.
sync-test-bookorbit-login = Nome de utilizador ou palavra-passe incorretos. Use os dados de acesso de «Definições → KOReader» no BookOrbit, não os da sua conta BookOrbit.
sync-server-kw-preset = bookorbit, koreader, crosspoint, kosync
sync-server-kw-address = servidor, url
sync-server-kw-login = início de sessão, conta, nome de utilizador
sync-server-kw-test = verificar, dados de acesso
sync-readest-note = Sincroniza apenas as posições de leitura de ficheiros EPUB. O Readest aplica-as da próxima vez que abrir o livro.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Iniciar sessão com o Readest
sync-readest-sign-in-again = Iniciar sessão novamente
sync-readest-account = Sessão iniciada como { $username }
sync-readest-getting-code = A obter um código…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Leia o código QR ou abra { $link } e introduza este código:
sync-readest-waiting = A aguardar aprovação…
sync-readest-sign-out = Terminar sessão
sync-readest-signing-out = A terminar sessão…
sync-readest-sign-out-anyway = Terminar sessão mesmo assim
sync-readest-signed-out = O Readest terminou a sessão no dispositivo { $device }
sync-readest-note-signed-out = O Readest terminou a sessão no dispositivo { $device }. A sincronização automática só será retomada depois de voltar a iniciar sessão.
sync-readest-err-expired = O código de início de sessão expirou
sync-readest-err-refused = O Readest recusou o início de sessão
sync-readest-err-network = Não foi possível contactar o Readest: { $error }
sync-readest-err-status = O Readest respondeu com o código { $code }
sync-readest-err-unreadable = Não foi possível ler a resposta do Readest
sync-readest-err-storage = Não foi possível guardar os dados de acesso ao Readest
sync-readest-err-key-id = O identificador da chave guardada do Readest não é válido
sync-send-details = Enviar dados dos livros
sync-server-kw-details = sincronização, metadados, título, autor, nome do ficheiro
sync-send-highlights = Enviar realces
sync-send-highlights-readest-note = As notas, as cores e as alterações não são transferidas.
sync-send-highlights-unsupported = O servidor não aceita realces.
sync-server-kw-highlights = sincronização, realces, notas, excertos
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Nunca
sync-opt-always = Sempre
sync-opt-check-open = Consultar ao abrir um livro
sync-opt-check-wake = Consultar quando { $device } sair da suspensão
sync-opt-send-reading = Enviar durante a leitura
sync-opt-turn-wifi = Ligar o Wi-Fi para sincronizar
sync-opt-wifi-manual-note-place = Só se aplica com o Wi-Fi em Automático (Definições → Geral → Wi-Fi).
sync-opt-kw-check-open = sincronização, consultar, abrir, livro
sync-opt-kw-check-wake = sincronização, consultar, despertar, suspensão
sync-opt-kw-send-every = sincronização, enviar, intervalo, leitura, minutos
sync-opt-kw-wifi = sincronização, sem fios, bateria
sync-opt-match-note = Use a mesma opção que nos outros dispositivos.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Não foi possível ler as definições das pastas de dicionários. Só será pesquisada a pasta do { -app-name }. { $error }
dicts-warn-folder-absent = { $folder } não está disponível.
dicts-warn-folder-limit = A pasta { $folder } tem demasiados ficheiros. Alguns dicionários podem não aparecer.
dicts-warn-sets-not-added = Não foi possível adicionar os novos dicionários aos conjuntos. { $error }
dicts-warn-prefs-unreadable = Não foi possível ler as preferências dos dicionários. Todos ficam ativos, pela ordem em que foram encontrados. Qualquer alteração a um dicionário substitui as preferências guardadas. { $error }
dicts-err-forget-found = Só é possível esquecer um dicionário em falta. Toque primeiro em «Procurar de novo» em «Pastas».
dicts-err-delete-failed = Não foi possível apagar o dicionário. { $error }
dicts-err-delete-missing = Este dicionário já não está instalado.
dicts-err-delete-not-native = Aqui só pode apagar dicionários na pasta do { -app-name }.
dicts-err-delete-read-detail = Não foi possível ler os dicionários instalados.
dicts-err-delete-stopped = O serviço de dicionários parou. Tente novamente.
dicts-err-prefs-reread = Foi possível voltar a ler as preferências dos dicionários, pelo que nada foi alterado. Faça a alteração novamente.
dicts-err-prefs-too-big = As preferências dos dicionários excedem o limite de 1 MiB. Remova primeiro conjuntos não utilizados ou esqueça dicionários em falta.
dicts-assigned-to = Atribuído a { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Integrado
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Ligado
dicts-dictionary-off = Desligado
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Tamanho do texto
# A button.
dicts-delete = Apagar
dicts-delete-dictionary-message = Apagar «{ $name }»? Os ficheiros serão apagados da pasta de dicionários do { -app-name } e o dicionário será esquecido em todos os conjuntos. Esta ação não pode ser desfeita.
dicts-delete-dictionary-title = Apagar dicionário
dicts-delete-set-message = Apagar «{ $name }»? Serão removidos a ordem dos dicionários, os estados de ativação e os idiomas do conjunto. Os livros que o usavam passam a usar o conjunto do respetivo idioma ou o conjunto Predefinido.
dicts-delete-set-title = Apagar conjunto
dicts-deleting = A apagar…
dicts-details = Detalhes
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Onde está
dicts-details-file-in-folder = O ficheiro { $file }, na pasta { $folder }.
# A label; the reason is under it.
dicts-details-not-read = Não foi possível ler
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = As palavras neste idioma ficam sem formas de base até que seja possível ler o ficheiro. «Procurar de novo», em «Pastas», volta a tentar.
dicts-details-from-get-more = De «Obter mais»
# The page of a language’s word forms.
dicts-details-forms-from = Origem
dicts-details-hunspell = O dicionário Hunspell { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Ficheiros na pasta hunspell
# A label over files that aren’t used.
dicts-details-unused = Não usados
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Este idioma tem as suas próprias formas das palavras.
dicts-details-unused-first = { $files }. Só é usado o primeiro por ordem de nome.
dicts-edit-language-codes = Editar códigos de idioma
dicts-editor-languages-placeholder = Códigos de idioma
dicts-enter-set-name = Introduza um nome para o conjunto
# A row and a title.
dicts-folders = Pastas
dicts-hint-new = Nos novos conjuntos, todos os dicionários começam desativados. Ative-os pela ordem em que devem ser consultados.
dicts-invalid-language-tag = Código de idioma inválido
# A label; the languages are beside it.
dicts-languages = Idiomas
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Por preparar
dicts-not-read = Erro de leitura
# A dictionary whose files aren’t there any more.
dicts-missing = Em falta
dicts-missing-details = Este dicionário já não está no armazenamento. A sua posição e o estado de ativação mantêm-se em todos os conjuntos até o esquecer.
# A button: a new set of dictionaries.
dicts-new-set = Novo conjunto
dicts-not-installed = Não instalado
dicts-note-checking = A verificar os dicionários…
dicts-note-empty-set = Não foram encontrados dicionários. Adicione uma pasta ou copie ficheiros StarDict para a pasta de dicionários do { -app-name }.
dicts-wordforms-note = Mantenha «fui» premido e o dicionário encontra «ir».
dicts-problems-title = Problemas com os dicionários
dicts-retry-reading = Voltar a tentar ler
dicts-save-prefs-error = Não foi possível guardar as preferências dos dicionários: { $error }
# The name of the set for every language without its own.
dicts-set-default = Predefinido
dicts-set-no-languages = Sem idiomas atribuídos
dicts-title = Dicionários
# A row and a title: dictionaries to download.
dicts-title-get-more = Obter mais
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Conjuntos por idioma
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Toque para ver o que não foi possível ler
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Consulta
# A field: what the set is called.
dicts-set-name = Nome
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } palavra.
       *[other] { $shown } palavras.
    }
dicts-from-get-more = De «Obter mais».
dicts-in-folder = Em { $folder }.
dicts-delete-pack-message = Apagar «{ $name }»? É possível voltar a descarregá-lo em «Obter mais».
dicts-missing-note = Em falta. Os ficheiros já não estão lá.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Subir
dicts-move-down = Descer
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Esquecer
dicts-cannot-move = Não foi possível mover este dicionário. Toque em «Procurar de novo» em «Pastas» e tente novamente.
# The size of the text in a lookup.
dicts-lookup-same-size = Igual ao do livro
dicts-lookup-same-search = Texto da consulta igual ao do livro
dicts-lookup-size-search = Tamanho do texto da consulta
dicts-sets-default-sub = Para todos os outros idiomas
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } ativo
       *[other] { $count } ativos
    }
dicts-sets-note = Cada conjunto tem os seus dicionários e a respetiva ordem.
dicts-new-set-search = Novo conjunto de dicionários
dicts-languages-note = Os livros nestes idiomas usam este conjunto. Cada idioma tem um só conjunto: ao ativá-lo aqui, sai do outro.
dicts-kw-get-more = obter dicionários, descarregar, instalar, wiktionary, wikcionário, sinónimos
dicts-kw-lookup-size = cartão de consulta, cartão pequeno, tamanho da letra, automático, janela
dicts-kw-sets = conjuntos de dicionários, idiomas, ordem, atribuir
dicts-kw-wordforms = hunspell, formas de base, radicais, flexão, conjugação, russo
dicts-kw-folders = stardict, procurar de novo, analisar, koreader, ficheiros
dicts-title-new-set = Novo conjunto
dicts-title-set = Conjunto de dicionários
dicts-title-set-languages = Idiomas do conjunto
dicts-unavailable = Esse dicionário já não está disponível
dicts-unreadable-tap = Não foi possível ler · Toque para ver os detalhes
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Formas das palavras
dicts-wordforms-builtin-detail = Integradas no { -app-name }.
dicts-wordforms-details-title = Formas das palavras: { $language }
dicts-wordforms-unsupported-note = O dicionário Hunspell { $dictionary } usa a codificação { $encoding }, que a aplicação não consegue ler, por isso as palavras neste idioma ficam sem formas de base. Instale uma cópia em UTF-8 e toque em «Procurar de novo» em «Pastas».
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } requer atenção
       *[other] { $count } requerem atenção
    }
# The value of the row Word forms.
dicts-wordforms-none = Nenhuma instalada
dicts-wordforms-not-installed-note = Não instaladas. Quando uma versão oferecer as formas das palavras deste idioma, estarão em Definições → Geral → Atualizações → Descargas.
dicts-wordforms-offer-sub = Não instaladas · Descarga de { $size }
dicts-wordforms-russian-available = Russo disponível
dicts-wordforms-unsupported-sub = Codificação { $encoding } não suportada · use uma cópia em UTF-8
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Realçar
lookup-action-note = Nota
lookup-action-search = Pesquisar
lookup-action-select-more = Selecionar mais
# A button on the bar over a book: opens the search.
lookup-bar-search = Pesquisar
lookup-base-forms-of =
    { $count ->
        [one] Forma de base de «{ $query }»
       *[other] Formas de base de «{ $query }»
    }
lookup-char-count =
    { $count ->
        [one] { $count } carácter
       *[other] { $count } caracteres
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Selecionado
lookup-choice-this-book = Este livro
lookup-choose-language = Escolher idioma
# While an online lookup waits.
lookup-connecting-wifi = A ligar ao Wi-Fi…
# A button: gets a dictionary.
lookup-download = Descarregar
lookup-download-size = Descarregar ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } entrada
       *[other] { $count } entradas
    }
lookup-forms-hint = As formas das palavras em russo permitem encontrar, por exemplo, a forma de base читать a partir de читала.
lookup-incomplete = Pesquisa incompleta: não foi possível ler alguns dicionários. Abra «Dicionários» para ver os detalhes.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count = Encontrados: { $count }
lookup-layout-error = Não foi possível compor este texto: { $error }
lookup-looking-up = A consultar…
lookup-entry-no-text = Esta entrada não tem uma definição de texto num formato suportado.
lookup-entries-omitted = [Outras entradas omitidas]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (forma de base)
lookup-match-parts = { $headwords } (partes)
lookup-miss =
    { $count ->
        [one] Não está no dicionário.
       *[other] Não está em nenhum dos { $count } dicionários.
    }
lookup-miss-hint = Toque no lápis para corrigir a palavra ou procure na Wikipédia.
lookup-miss-long-hint = Experimente outro conjunto de dicionários.
lookup-msg-disabled = Todos os dicionários estão desativados. Abra Dicionários para ativar um.
lookup-msg-none-found = Não foram encontrados dicionários. Obtenha um em Definições → Leitura → Dicionários → Obter mais. Ou copie um dicionário StarDict para a pasta de dicionários da aplicação e toque em «Procurar de novo» em «Pastas», no mesmo local.
lookup-nothing-here = Nada aqui
lookup-parts-of = Partes de «{ $query }»
lookup-picker-choose-set = Escolher um conjunto para este livro
lookup-picker-no-languages = Sem idiomas atribuídos
lookup-provider-deepl-api-key = Com a sua chave da API
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = O DeepL não traduz a partir de { $language }, por isso é usado o Google Tradutor
lookup-provider-deepl-no-into = O DeepL não traduz para { $language }, por isso é usado o Google Tradutor
lookup-provider-google = Google Tradutor
lookup-provider-google-sub = Não requer configuração
lookup-read-error = Não foi possível ler esta entrada. Abra «Dicionários» para ver os detalhes ou escolha outro resultado.
lookup-save-prefs-error = Não foi possível guardar as preferências dos dicionários
# A button and a key: looks up the word typed.
lookup-submit = Consultar
# Tabs of a lookup: one word.
lookup-tab-dictionary = Dicionário
lookup-tab-translate = Traduzir
lookup-tab-wikipedia = Wikipédia
lookup-translate-already-in = O texto já está em { $language }
lookup-translate-already-in-body = O texto já está no idioma de destino. Escolha outro idioma para a tradução.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Auto
lookup-translate-auto-detected = Auto ({ $language })
lookup-translate-detect-auto = Detetar automaticamente
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · O DeepL não traduz a partir de { $language }
lookup-translate-fallback-into = { $service } · O DeepL não traduz para { $language }
lookup-translate-fallback-no-key = { $service } · Não há nenhuma chave do DeepL guardada
lookup-translate-into-which = Para que idioma quer traduzir?
# In place of the translation.
lookup-translate-waiting = A traduzir…
lookup-wifi-off = O Wi-Fi está desligado.
lookup-wifi-off-hint = A Wikipédia e a tradução precisam dele. Os dicionários funcionam sem ele.
lookup-wifi-on = Ligar o Wi-Fi
lookup-wiki-empty-article = Este artigo não tem texto para apresentar.
lookup-wiki-nothing-hint = Toque no lápis para alterar as palavras ou escolha outro idioma.
lookup-wiki-opening = A abrir «{ $title }»…
# A heading over more articles.
lookup-wiki-other-matches = Outras correspondências
lookup-wiki-redirected = Redirecionado de «{ $from }»
lookup-wiki-result-count =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
lookup-wiki-searching = A pesquisar na Wikipédia em { $language }…
online-err-busy = Foram enviados demasiados pedidos a partir desta rede. Aguarde um minuto e tente novamente.
online-err-choose-another-language = Escolha outro idioma.
online-err-connecting = Tente novamente dentro de instantes.
online-err-no-article = O artigo pode ter sido movido ou eliminado.
online-err-no-connection = Verifique se há uma rede guardada ao alcance e tente novamente.
online-err-query-too-long = Consulte poucas palavras de cada vez.
online-err-quota = Atingiu o limite mensal de caracteres. Mude para o Google Tradutor nas Definições ou tente novamente mais tarde.
online-err-refused = O serviço respondeu «{ $code }». Tente novamente mais tarde.
online-err-status = O serviço devolveu o erro { $code }. Tente novamente mais tarde.
online-err-text-too-long = Selecione até 4 000 caracteres de cada vez.
online-err-timeout = A ligação pode estar lenta.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = O serviço { $service } está ocupado
online-err-title-connecting = A ligação ao Wi-Fi ainda está em curso
online-err-title-language = O serviço { $service } não tem este idioma
online-err-title-no-article = Não foi encontrado nenhum artigo
online-err-title-no-connection = Não foi possível ligar ao Wi-Fi
online-err-title-problem = Ocorreu um problema no serviço { $service }
online-err-title-query-too-long = Texto demasiado longo para consultar
online-err-title-quota = Limite do serviço { $service } excedido
online-err-title-same-language = Os dois idiomas são iguais
online-err-title-text-too-long = Texto demasiado longo para traduzir
online-err-title-timeout = O serviço { $service } demorou demasiado tempo a responder
online-err-title-tls = Não foi possível estabelecer uma ligação segura
online-err-title-unauthorized = O serviço { $service } rejeitou a chave da API
online-err-title-unreachable = Não foi possível contactar { $service }
online-err-title-wifi-off = O Wi-Fi está desligado
online-err-tls = Verifique se a data e a hora de { $device } estão certas e tente novamente.
online-err-too-large = A resposta é demasiado grande para ser apresentada.
online-err-unauthorized-place = Verifique a chave da API do DeepL em Definições → Leitura → Dicionários → Traduzir com, ou cole-a em Transferência por Wi-Fi.
online-err-unreachable = Esta rede pode não ter acesso à Internet.
online-err-unreadable = Não foi possível ler a resposta.
online-err-wifi-off-turn-on = Ligue-o nas definições rápidas ou nas definições do { $device } e tente novamente.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Virar páginas
setup-page-books = Os livros
setup-page-readers = De outros leitores
setup-page-ready = Tudo a postos
setup-page-count = { $current } de { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Voltar
setup-next = Seguinte
setup-skip-setup = Saltar a configuração
# Where "Skip setup" doesn’t fit.
setup-skip = Saltar
setup-start = Começar
setup-welcome-title = Boas-vindas ao { -app-name }
setup-welcome-subtitle = Escolha algumas opções antes de começar. Pode alterá-las mais tarde nas Definições.
setup-hand-question = Que mão segura o { $device }?
setup-hand-note = Os menus e os botões abrem desse lado, sob o polegar.
# The answers to the question which hand holds the device.
setup-hand-left = Mão esquerda
setup-hand-right = Mão direita
setup-turning-intro = Deslizar para o lado vira sempre a página. Os toques também podem virá-la:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Tocar num lado
setup-tap-half = Tocar numa metade
setup-only-swipes = Só deslizar
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Experimentar
setup-try-next = Página seguinte
setup-try-here = O toque foi aqui
setup-try-off = Um toque não faz nada
setup-corner = Pôr um marcador com um toque no canto superior
setup-books-intro = Aparecem os livros destas pastas e das pastas dentro delas.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = Ainda não há livros no { $device }?
# The same place when there are some.
setup-more-books = Mais livros
setup-transfer-line = De um telemóvel ou computador
setup-catalogs-line = Livros gratuitos e um servidor próprio
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Posições em { $count } livro
       *[other] Posições em { $count } livros
    }
# $found is that list.
setup-koreader-found = { $found }. Os ficheiros do KOReader não são alterados.
# A heading.
setup-amazon = Leitor da Amazon
setup-same-place = Manter a mesma posição em ambos
setup-same-place-line = Para livros que ambos conseguem abrir
setup-store-books = Mostrar livros da loja Kindle
setup-store-books-line = Abrem no leitor da Amazon
setup-amazon-bring = Importar posições
setup-amazon-places =
    { $count ->
        [one] { $count } livro lido lá
       *[other] { $count } livros lidos lá
    }
setup-updates-line = Só com o Wi-Fi ligado
setup-ready-again = Esta página também está em Definições → Geral → Ajuda.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Deslizar para cima
gesture-menu-line = O menu do livro: texto, índice, notas, pesquisa, Biblioteca
gesture-drawer = Deslizar do topo para baixo
gesture-drawer-line = Luz, Wi-Fi, modo escuro, Definições
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, modo escuro, Definições
gesture-word = Manter uma palavra premida
gesture-word-line = O seu significado. Arraste para selecionar texto e realçá-lo
gesture-mark = Tocar duas vezes numa palavra
gesture-mark-line = Uma marca de leitura, para reencontrar a linha
gesture-light = Premir a borda e deslizar
gesture-light-line = Mais ou menos luz
transfer-stop-title = Parar a transferência por Wi-Fi?
transfer-stop-message = Ainda está a ser recebido um ficheiro. Se parar agora, a transferência será cancelada.
transfer-keep-waiting = Continuar a aguardar
# A button.
transfer-stop-button = Parar
transfer-again-title = Iniciar novamente a transferência por Wi-Fi?
transfer-again-message = Ainda está a ser recebido um ficheiro. Iniciar novamente cancela a sua receção.
transfer-starting-again = A iniciar novamente…
transfer-restart-question = Reiniciar a aplicação?
transfer-restart-button = Reiniciar
transfer-exit-button = Sair
transfer-restart-own-files = Os ficheiros da própria aplicação foram alterados. Só são lidos no arranque e, até lá, as alterações podem ser substituídas.
transfer-exit-message = Alterou os dados do { -app-name } por Wi-Fi. Saia do { -app-name } e volte a abri-lo para aplicar as alterações. Até lá, o { -app-name } pode substituir as alterações ao guardar. Ao sair, não são guardados dados.
# A short message.
transfer-later-toast = O { -app-name } pode substituir as suas alterações ao guardar até voltar a arrancar.
transfer-restarting = A reiniciar…
# While it works.
transfer-stopping = A parar…
transfer-start-again = Iniciar novamente
transfer-saved-networks = O { -app-name } usa as redes guardadas nas definições de { $device }.
transfer-starting-title = A ligar o Wi-Fi…
transfer-waiting-title = À espera de ligação Wi-Fi…
transfer-no-network-title = Não foi estabelecida ligação ao Wi-Fi
transfer-no-network-note = Verifique a rede nas definições de { $device } e tente novamente.
transfer-stopped-title = Transferência por Wi-Fi parada
transfer-stopped-idle-note = A transferência para após 10 minutos de inatividade para poupar bateria.
transfer-stopped-slept-note = A transferência para enquanto { $device } está em suspensão.
transfer-failed-wifi-title = Não foi possível ligar o Wi-Fi
transfer-failed-wifi-note = Tente novamente ou ligue o Wi-Fi nas definições de { $device }.
transfer-failed-port-title = A porta 80 está em uso
transfer-failed-port-note = Outro programa em { $device } está a usar esta porta.
transfer-failed-server-title = Não foi possível iniciar a transferência por Wi-Fi
transfer-failed-server-note = Tente novamente. Consulte verso.log para ver os detalhes.
transfer-open-prompt = No telemóvel ou no computador, abra
# Under the address: another one that also works.
transfer-or-ip = ou { $ip }
# Over the number to type in the browser.
transfer-code-label = Código
transfer-picture-note = A imagem já inclui o código. Ambos os dispositivos têm de estar na mesma rede Wi-Fi.
transfer-locked-back = Demasiados códigos errados. Toque em Voltar e abra novamente Transferência por Wi-Fi para obter um novo código.
transfer-no-code-open = Qualquer pessoa nesta rede Wi-Fi pode abri-la.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = A receber, { $percent }%
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = Em { $folder }
# In place of the code.
transfer-locked-label = Acesso bloqueado
transfer-no-code-label = Não é necessário código
# A heading over the books and files that came.
transfer-received-label = Recebidos
transfer-received-empty = Os livros e dicionários que enviar aparecem aqui.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = Apagado: { $name }
transfer-activity-dictionary = Dicionário: { $name }
transfer-setting-catalogs-saved = Catálogos guardados a partir da página Web
transfer-setting-sync-saved = Dados de acesso da sincronização guardados
transfer-setting-translate = Traduzir: { $provider }
# A button.
calibre-disconnect = Desligar
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Ligação terminada
calibre-slept-note = A ligação é interrompida enquanto o dispositivo { $device } está em suspensão.
calibre-searching-title = À procura do Calibre…
calibre-start-note = No Calibre, clique em «Ligar/Partilhar» e depois em «Iniciar ligação sem fios a dispositivo».
calibre-connecting-title = A estabelecer ligação a { $host }…
calibre-connected-title = Ligação estabelecida a «{ $library }»
calibre-connected-note = Em { $host }. Envie livros do Calibre para que apareçam na sua biblioteca.
calibre-not-found-title = Não foi possível encontrar o Calibre
calibre-not-found-here = No Calibre, clique em «Ligar/Partilhar» e depois em «Iniciar ligação sem fios a dispositivo». O computador tem de estar na mesma rede Wi-Fi. Se ainda assim não for encontrado, escreva em Endereço, abaixo, o endereço que o Calibre mostra.
calibre-failed-address-here = Verifique o Endereço, abaixo. Tem o formato 192.168.1.20:9090.
calibre-failed-connect-typed-here = Verifique o Endereço, abaixo, e se a ligação a dispositivos sem fios está ativa no Calibre.
calibre-wrong-password-here = O Calibre pede uma palavra-passe. Verifique a Palavra-passe, abaixo.
calibre-failed-address-title = O endereço do Calibre não é válido
calibre-failed-connect-title = Não foi possível estabelecer ligação a { $host }
calibre-failed-connect-note = Verifique se a ligação a dispositivos sem fios continua ativa no Calibre e tente novamente.
calibre-failed-library-title = Não é possível receber livros
calibre-failed-lost-title = Ligação perdida
calibre-failed-lost-note = O Calibre ou a rede Wi-Fi deixou de responder.
calibre-ended-title = Ligação ao Calibre terminada
calibre-ended-note = O Calibre terminou a ligação.
calibre-wrong-password-title = Palavra-passe incorreta
calibre-busy-title = O Calibre está ocupado
calibre-busy-note = O Calibre está ligado a { $device }. Termine a ligação nesse dispositivo e tente novamente.
# The same where the device’s name isn’t known.
calibre-busy-note-other = O Calibre está ligado a outro dispositivo. Termine a ligação nesse dispositivo e tente novamente.
# A heading over the books that came.
calibre-received-label = Recebidos
calibre-received-empty = Os livros que enviar do Calibre aparecem aqui.
calibre-receiving = A receber «{ $title }»
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } de { $total }
calibre-received =
    { $count ->
        [one] { $count } livro recebido
       *[other] { $count } livros recebidos
    }
calibre-deleted =
    { $count ->
        [one] { $count } livro apagado
       *[other] { $count } livros apagados
    }
# After a book’s name.
calibre-not-received = não recebido
# A button.
calibre-connect = Ligar ao Calibre
calibre-connect-first = Primeiro, no Calibre: «Ligar/Partilhar» e depois «Iniciar ligação sem fios a dispositivo».
calibre-kw-connect = calibre, sem fios, enviar para o dispositivo
calibre-address = Endereço do Calibre
# calibre’s address, on calibre’s own page.
calibre-row-address = Endereço
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Automático
calibre-kw-address = ip, anfitrião, porta, servidor
calibre-address-invalid = Introduza um endereço no formato 192.168.1.20:9090.
calibre-address-is-catalog = Os endereços de catálogos ficam em Biblioteca → Catálogos.
calibre-password = Palavra-passe
# The value of the row Password: calibre asks for none.
calibre-password-none = Nenhuma
calibre-kw-password = palavra-passe
calibre-folder-default = Na primeira pasta da biblioteca
calibre-folder-default-sub = Em { $folder }
calibre-err-no-library-folder = Adicione primeiro uma pasta da biblioteca.
calibre-err-records-read = Não foi possível ler a lista de livros enviada pelo Calibre.
calibre-err-records-save = Não foi possível guardar a lista de livros enviada pelo Calibre: { $error }
calibre-err-file-name = Não foi possível escolher um nome de ficheiro: { $error }
calibre-err-make-folder = Não foi possível criar a pasta { $folder }.
calibre-err-folder = Não é possível enviar livros para { $folder }: { $error }.
calibre-err-restart-first = Reinicie primeiro o { -app-name } no dispositivo { $device }.
calibre-err-name-taken = Já existe outro livro do Calibre com este nome no dispositivo { $device }.
calibre-err-format = O { -app-name } não consegue ler este formato de livro.
calibre-err-write = Não foi possível escrever o ficheiro do livro: { $error }
calibre-err-save-book = Não foi possível guardar o livro: { $error }
calibre-err-delete = Não foi possível apagar { $name }: { $error }
# Buttons, here and in downloads-remove.
downloads-install = Instalar
downloads-remove = Remover
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } instalada
       *[other] { $count } instaladas
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Instalado, { $size }
downloads-line-from-file = De um ficheiro no { $device }, { $size }
downloads-line-update-first = { $size }, atualize primeiro a aplicação
downloads-restarts-note = Instalar e remover reinicia a aplicação. Os livros e as posições ficam como estão.
downloads-checking = A procurar descargas…
downloads-empty-title = Ainda não há descargas disponíveis
downloads-empty-note = Os tipos de letra e as formas das palavras opcionais aparecem aqui quando estão disponíveis numa versão.
downloads-update-first = Atualize primeiro o { -app-name }
downloads-update-first-note-place = As descargas vêm da versão mais recente, { $version }. Atualize em Definições → Geral → Atualizações.
module-remove-title = Remover { $name }?
module-remove-message = O { -app-name } reinicia e volta ao ecrã inicial para remover este componente. Os seus ficheiros ({ $size }) serão apagados na próxima atualização ou descarga.
# A button: closes the question.
module-not-now = Agora não
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }Descarga de { $download }; { $unpacked } depois de instalado. O { -app-name } reinicia no Início para o instalar.
module-install-from-file-message = { $about }Instala do ficheiro de { $size } no { $device }, sem descarregar. { $unpacked } após instalar. O { -app-name } reinicia no Início para o instalar.
module-fonts-reopen-note = O { -app-name } precisa de voltar a paginar os livros. Da primeira vez, podem demorar mais tempo a abrir.
module-blocked-remove = Inicie o { -app-name } normalmente para remover componentes descarregados.
module-blocked-install = Inicie o { -app-name } normalmente para instalar componentes descarregados.
# Headings over dictionaries to download.
get-dicts-heading-books = Nos idiomas dos seus livros
get-dicts-heading-others = Outros idiomas
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Instalado
get-dicts-state-update = Atualizar
get-dicts-state-waiting = Em espera
get-dicts-state-preparing = A preparar…
get-dicts-state-unpacking = A descompactar…
get-dicts-state-installing = A instalar…
get-dicts-state-removing = A remover…
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Dicionário de sinónimos: { $language }
get-dicts-licence = Licença: { $licence }.
get-dicts-source = Origem: { $url }
get-dicts-search-placeholder = Idioma ou dicionário
get-dicts-row-percent = { $percent }%
get-dicts-row-needs-newer = Requer uma versão mais recente da aplicação
# The download failed.
get-dicts-failed = Falhou
get-dicts-note-fetching = A obter a lista de dicionários…
get-dicts-note-stale = A mostrar a lista de { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = Removido: { $name }
get-dicts-toast-ready = Já pode usar { $name }
get-dicts-empty-search = Nenhum dicionário corresponde à pesquisa
get-dicts-empty = Não há dicionários para mostrar
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, { $unpacked } no { $device }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = { $unpacked } no { $device }.
pack-panel-first = É o primeiro na lista de dicionários.
pack-panel-last = É o último na lista de dicionários.
pack-panel-place = É o número { $place } de { $count } na lista de dicionários.
pack-panel-off = Está desligado na lista de dicionários.
pack-panel-charge = É uma descarga grande. Ligue primeiro o carregador.
# A button: downloads the dictionary. One short word.
pack-panel-get = Obter
pack-sheet-needs-newer-verso = Requer uma versão mais recente da aplicação.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Atualizar
get-dicts-action-stop = Parar

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = Seg
weekday-short-2 = Ter
weekday-short-3 = Qua
weekday-short-4 = Qui
weekday-short-5 = Sex
weekday-short-6 = Sáb
weekday-short-7 = Dom
weekday-long-1 = Segunda-feira
weekday-long-2 = Terça-feira
weekday-long-3 = Quarta-feira
weekday-long-4 = Quinta-feira
weekday-long-5 = Sexta-feira
weekday-long-6 = Sábado
weekday-long-7 = Domingo
stats-books-count =
    { $count ->
        [one] { $count } livro
       *[other] { $count } livros
    }
stats-books-empty-finished = Ainda não terminou nenhum livro.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes } min
stats-compact-pages = { $pages }p
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Meta diária
stats-days =
    { $count ->
        [one] { $count } dia
       *[other] { $count } dias
    }
stats-empty-note = Abra um livro e leia algumas páginas. O tempo de leitura, os dias consecutivos e o histórico aparecem aqui.
stats-empty-title = Ainda não há estatísticas de leitura
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = Todos
# A choice: only finished books are listed.
stats-filter-finished = Terminados
# The title of the page that lists only finished books.
stats-books-finished-title = Terminados
stats-finished-on = Terminado em { $date }
# What the goal counts: pages, or time.
stats-goal-kind-pages = Páginas
stats-goal-kind-time = Tempo
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Meta atingida
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } página
       *[other] { $formatted } páginas
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = Menos
stats-legend-more = Mais
stats-no-time-logged = Sem tempo registado
stats-pages =
    { $count ->
        [one] { $formatted } página
       *[other] { $formatted } páginas
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } de { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Removido
# A button: deletes the statistics.
stats-reset = Repor
stats-reset-book-title = Repor as estatísticas de leitura?
stats-reset-book-message = O tempo de leitura, as páginas e as sessões de «{ $title }» serão apagados. As datas de conclusão mantêm-se. Esta ação não pode ser desfeita.
stats-reset-done = Estatísticas de leitura repostas
stats-reset-error = Não foi possível repor as estatísticas de leitura
stats-save-goal-error = Não foi possível guardar a meta
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours } h
stats-short-hours-min = { $hours } h { $minutes } min
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = Desde sempre
stats-span-month = Mês
stats-span-week = Semana
stats-span-year = Ano
stats-status-finished = Terminado
# A tab: the list of books.
stats-tab-books = Livros
# Between the thousands of a large number: 1,204.
stats-thousands-sep = { " " }
stats-title = Estatísticas de leitura
# Less than a minute, in the shortest form.
stats-under-min-short = < 1 min
# In place of a book’s title.
stats-untitled = Sem título
# Nothing was read.
stats-zero-mins = 0 min
# The titles of a week and a year; a month’s is its name.
stats-week-this = Esta semana
stats-week-last = Semana passada
stats-weeks-ago =
    { $count ->
        [one] Há { $count } semana
       *[other] Há { $count } semanas
    }
stats-year-this = Este ano
stats-year-last = Ano passado
stats-years-ago =
    { $count ->
        [one] Há { $count } ano
       *[other] Há { $count } anos
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 } – { $d2 } { $month }
stats-week-dates-months = { $d1 } { $m1 } – { $d2 } { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = { $time } esta semana.
stats-week-now-part =
    { $time } esta semana, sobretudo { $part ->
        [morning] de manhã
        [afternoon] à tarde
        [evening] ao fim do dia
       *[night] à noite
    }.
stats-week-now-book = { $time } esta semana, sobretudo com { $book }.
stats-week-now-part-book =
    { $time } esta semana, sobretudo { $part ->
        [morning] de manhã
        [afternoon] à tarde
        [evening] ao fim do dia
       *[night] à noite
    }, com { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, sobretudo { $part ->
        [morning] de manhã
        [afternoon] à tarde
        [evening] ao fim do dia
       *[night] à noite
    }.
stats-week-past-book = { $time }, sobretudo com { $book }.
stats-week-past-part-book =
    { $time }, sobretudo { $part ->
        [morning] de manhã
        [afternoon] à tarde
        [evening] ao fim do dia
       *[night] à noite
    }, com { $book }.
stats-week-nothing = Nada lido esta semana.
stats-week-nothing-past = Nada lido nessa semana.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } dia seguido
       *[other] { $count } dias seguidos
    }
# Under a day’s bar.
stats-today = Hoje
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
        [one] { $count } livro concluído
       *[other] { $count } livros concluídos
    }
# When the statistics begin. $month is "March 2025".
stats-since = Desde: { $month }
# The years before the ones listed.
stats-before-year = Antes de { $year }
# Read while the clock was ahead, in more than one later year.
stats-after-year = Depois de { $year }
stats-when-title = Momentos de leitura
# Parts of the day, under a chart.
stats-part-morning = Manhã
stats-part-afternoon = Tarde
stats-part-evening = Fim do dia
stats-part-night = Noite
# $weekday is the full name of a day of the week.
stats-habit-morning = Sobretudo: { $weekday }, de manhã
stats-habit-afternoon = Sobretudo: { $weekday }, à tarde
stats-habit-evening = Sobretudo: { $weekday }, ao fim do dia
stats-habit-night = Sobretudo: { $weekday }, à noite
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = por dia
stats-longest-day = dia mais longo
stats-most-in-a-row =
    { $count ->
        [one] dia seguido
       *[other] dias seguidos
    }
stats-books-finished =
    { $count ->
        [one] concluído
       *[other] concluídos
    }
# "3 h 12", among large numbers. $minutes has two digits.
stats-hours-and = { $hours } h { $minutes }
# A day’s panel: "Wednesday 23", "1 h 10 min, 45 pages", and for each book
# "52 min, 21:18 – 22:10".
stats-day-heading = { $weekday }, { $day }
stats-time-pages = { $time }, { $pages }
stats-time-range = { $time }, { $from } – { $to }
# A book’s panel: "Arthur Conan Doyle, 64%", what its numbers are, and when a
# session started: "23 Dec, 12:36".
stats-author-status = { $author }, { $status }
# Under a length of time in large letters: “3 h 12” read.
stats-book-read = de leitura
stats-book-days =
    { $count ->
        [one] dia
       *[other] dias
    }
stats-book-pages =
    { $count ->
        [one] página
       *[other] páginas
    }
# Under a number: words read in a minute.
stats-book-pace = palavras/min
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Meta diária
# Little room: not longer than the English.
stats-goal-note = O que conta e quanto
# In place of the daily goal: there is none.
stats-goal-off = Desligado

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = Adicionado «{ $title }».
web-book-added-as = Adicionado «{ $title }» (guardado como { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = terminado
web-book-done-rereading = terminado · em releitura { $percent }%
web-book-download-title = Descarregar { $name }
web-book-finished-title = Terminado em { $date }
web-book-gave-up = abandonado
web-book-gave-up-progress = abandonado · { $percent }%
web-book-invalid-header = { $name }: este ficheiro não é um { $format } válido. Para outros ficheiros, use o separador Ficheiros.
web-book-new = por ler
web-book-not-supported = { $name }: aqui só é possível adicionar livros EPUB, PDF, FB2, MOBI, KFX, de banda desenhada (CBZ, CBT), Markdown e de texto (TXT). Para outros ficheiros, use o separador Ficheiros.
# In place of a file’s name in web-book-download-title.
web-book-word = livro
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Arraste os livros para aqui ou
web-books-empty = Ainda não há livros na biblioteca.
web-books-formats = Aceita ficheiros .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown e .txt.
# A heading over books that aren’t in any folder.
web-books-group-loose = Livros fora das pastas
web-books-group-root-loose = { $root } (fora das pastas)
web-books-group-store-books = Livros da loja
web-books-readonly-back = Os livros são só de leitura até a aplicação reiniciar, porque os dados dela foram alterados em Ficheiros. No { $device }, toque em Voltar e depois em Reiniciar.
web-books-search-empty = Nenhum livro corresponde a «{ $query }».
web-cancel = Cancelar
web-catalog-add = Adicionar catálogo
web-catalog-address = Endereço
web-catalog-confirm-delete = Isto remove o catálogo do { -app-name }. Os livros descarregados ficam na biblioteca.
web-catalog-delete-failed = Não foi possível remover o catálogo.
web-catalog-edit = Editar { $name }
web-catalog-empty = Ainda não há catálogos. Adicione um para descarregar livros dele neste dispositivo ({ $device }), por Wi-Fi.
web-catalog-http-hint = Este catálogo não é cifrado: os dados de acesso podem ser lidos na rede.
web-catalog-name = Nome
web-catalog-password = Palavra-passe
web-catalog-password-hint = A palavra-passe nunca volta a ser mostrada: deixe o campo em branco para manter a guardada. Esta ligação não é cifrada, pelo que outras pessoas na rede podem ler os dados de acesso. Introduza-os apenas numa rede de confiança.
web-catalog-password-placeholder = Guardada (deixe em branco para a manter)
# A field: what kind of catalog it is.
web-catalog-preset = Predefinição
web-catalog-readonly-back = Os catálogos são só de leitura até a aplicação reiniciar, porque os dados dela foram alterados em Ficheiros. No { $device }, toque em Voltar e depois em Reiniciar.
web-catalog-remove = Remover
web-catalog-save = Adicionar catálogo
web-catalog-save-edited = Catálogo guardado.
web-catalog-save-failed = Não foi possível guardar o catálogo.
web-catalog-saved = Adicionado «{ $name }».
web-catalog-username = Nome de utilizador
web-choose-dest-first = Escolha primeiro uma pasta de destino.
web-choose-files = Escolher ficheiros
web-close = Fechar
web-confirm-delete-all-title = Apagar todo o conteúdo de «{ $name }»?
web-confirm-delete-book = O ficheiro do livro e o respetivo progresso de leitura serão apagados de { $device }.
web-confirm-delete-dict = O dicionário e a cache do respetivo índice serão removidos da pasta do { -app-name }.
web-confirm-delete-file = O ficheiro será apagado de { $device }.
web-confirm-delete-folder-fallback = A pasta e todo o seu conteúdo serão apagados.
web-confirm-delete-koreader = O KOReader e todas as suas definições, progresso de leitura e realces serão apagados. Esta ação não pode ser desfeita.
web-confirm-delete-library = Esta pasta faz parte da biblioteca ou contém uma pasta da biblioteca. Todos os livros que contém serão apagados, juntamente com o respetivo progresso de leitura. Esta ação não pode ser desfeita.
web-confirm-delete-link = A ligação será removida de { $device }. O destino não será apagado.
web-confirm-delete-shot = A captura de ecrã será apagada de { $device }.
web-confirm-delete-title = Apagar «{ $name }»?
web-create = Criar
web-deepl-key-hint = As chaves gratuitas (até 500 000 caracteres por mês em deepl.com) terminam em :fx. As chaves Pro são detetadas automaticamente. Para idiomas não suportados pelo DeepL, é usado o Google Tradutor. A sua chave é guardada apenas neste dispositivo ({ $device }) e não é incluída nos relatórios de problemas. A ligação a esta página não é cifrada, pelo que outras pessoas na rede podem ler a chave. Cole-a apenas numa rede de confiança.
web-deepl-key-label = Chave da API do DeepL
web-deepl-key-placeholder = Cole a chave da API do DeepL (as chaves gratuitas terminam em :fx)
web-deepl-key-removed = A chave da API do DeepL foi removida.
web-deepl-key-saved = A chave da API do DeepL foi guardada. O DeepL está agora ativo.
web-deepl-paste-first = Cole primeiro uma chave da API do DeepL.
web-deepl-remove = Remover chave
web-deepl-save = Guardar chave
web-deepl-saved-badge = ✓ Guardada
web-delete = Apagar
web-delete-book-failed = Não foi possível apagar o livro.
web-delete-dict-failed = Não foi possível apagar o dicionário.
web-delete-everything = Apagar tudo
web-delete-failed = Não foi possível apagar.
web-delete-label = Apagar { $name }
web-delete-shot-failed = Não foi possível apagar a captura de ecrã.
web-deleted-item = «{ $name }» foi apagado.
web-dict-fallback-name = dicionário
web-dict-incomplete = Os ficheiros do dicionário estão incompletos.
web-dict-installed = Instalado: { $name }.
web-dict-start-failed = Não foi possível iniciar o envio do dicionário.
web-dict-unpacking = a descompactar…
web-dict-unsupported-archive = { $name }: formato de arquivo não suportado. Extraia primeiro os ficheiros ou volte a compactá-los em .zip, .tar.gz ou .tar.bz2.
web-dict-unsupported-file = { $name }: envie um arquivo .zip, .tar.gz ou .tar.bz2, ou ficheiros StarDict avulsos. Para outros ficheiros, use o separador Ficheiros.
web-dict-upload-cancelled = O envio do dicionário foi cancelado.
web-dict-upload-incomplete = O envio do dicionário não foi concluído. Tente novamente.
web-dict-words =
    { $count ->
        [one] { $formatted } palavra
       *[other] { $formatted } palavras
    }
# Before the button web-choose-files.
web-dicts-drop = Arraste para aqui um arquivo StarDict ou ficheiros avulsos, ou
web-dicts-empty = Ainda não há dicionários instalados.
web-dicts-formats = Aceita arquivos .zip, .tar.gz e .tar.bz2 ou ficheiros avulsos .ifo, .idx, .dict e .syn.
web-dicts-installed =
    { $count ->
        [one] { $count } dicionário instalado
       *[other] { $count } dicionários instalados
    }
web-dismiss = Dispensar
web-download = Descarregar
web-download-all-zip = Descarregar tudo (.zip)
web-download-label = Descarregar { $name }
web-enter-name = Introduza um nome.
# Before the button web-choose-files.
web-files-drop = Arraste os ficheiros para aqui ou
web-files-files-count =
    { $count ->
        [one] { $count } ficheiro
       *[other] { $count } ficheiros
    }
web-files-folders-count =
    { $count ->
        [one] { $count } pasta
       *[other] { $count } pastas
    }
web-files-locked-place = Só de leitura: a aplicação ou o jailbreak precisa que este elemento fique como está. Para o alterar, ative o modo de programador: no { $device }, toque cinco vezes na linha da versão em Definições → Geral → Atualizações.
web-files-locked-system = Só de leitura, mesmo no modo de programador: o sistema do dispositivo { $device } precisa que este elemento fique como está.
web-files-live-note-back = As alterações feitas aqui só contam depois de a aplicação reiniciar: no { $device }, toque em Voltar e depois em Reiniciar. Até lá, o separador Livros é só de leitura.
web-restart-first-back = Reinicie primeiro a aplicação para aplicar as alterações: toque em Voltar no { $device }.
web-files-protected = Pode abrir esta pasta e adicionar-lhe ficheiros, mas não pode mudar-lhe o nome, movê-la ou apagá-la: o { -app-name } ou o dispositivo { $device } precisa dela neste local.
web-files-show-hidden = Mostrar ficheiros ocultos
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Livros
web-files-shortcut-fonts = Tipos de letra
web-files-shortcut-dictionaries = Dicionários
web-files-shortcut-exports = Exportações
web-files-shortcut-screenshots = Capturas de ecrã
web-files-shortcut-sleep = Imagens de suspensão
web-files-shortcut-reports = Relatórios
web-files-shortcut-everything = Tudo
web-folder-create-failed = Não foi possível criar a pasta.
web-folder-created = Pasta criada: «{ $name }».
web-folder-empty = Esta pasta está vazia.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Esta pasta contém { $files } e { $folders } ({ $size }). Todo o conteúdo será apagado.
web-folder-holds-more = Esta pasta contém mais de { $files } e { $folders } ({ $size }). Todo o conteúdo será apagado.
web-folder-name-placeholder = Nome da pasta
web-folder-open-failed = Não foi possível abrir essa pasta.
web-folder-readonly = Esta pasta é só de leitura.
web-footer-fork = Um fork do { -original-name }
web-footer-source = Código-fonte (AGPLv3)
web-gone-body = Volte a abrir Transferência por Wi-Fi em { $device } e recarregue esta página.
web-gone-title = A transferência por Wi-Fi foi interrompida
web-hl-all = Todos os realces
web-hl-all-error = Não foi possível carregar os realces.
web-hl-all-filter-empty = Nenhum realce corresponde a estes filtros.
web-hl-all-results =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
web-hl-all-search-label = Pesquisar em todos os realces
web-hl-all-search-placeholder = Pesquisar em todos os realces…
web-hl-books-count =
    { $count ->
        [one] { $count } livro com realces
       *[other] { $count } livros com realces
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } marcador
       *[other] { $count } marcadores
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = Por livro
# Filters over the list: only these show.
web-hl-chip-bookmarks = Marcadores
web-hl-chip-notes = Notas
web-hl-color-blue = Azul
web-hl-color-green = Verde
web-hl-color-orange = Laranja
web-hl-color-pink = Rosa
web-hl-color-yellow = Amarelo
web-hl-count =
    { $count ->
        [one] { $count } realce
       *[other] { $count } realces
    }
# A button: copies the text.
web-hl-copy = Copiar
# On the same button, for a moment.
web-hl-copied = Copiado
web-hl-download-label = Descarregar os realces de { $name }
web-hl-download-title = Descarregar realces em Markdown
web-hl-empty = Ainda não há realces.
web-hl-filter-label = Filtrar realces
web-hl-notes-count =
    { $count ->
        [one] { $count } nota
       *[other] { $count } notas
    }
web-hl-preview-bookmark = Marcador
web-hl-preview-error = Não foi possível carregar os realces deste livro.
web-hl-preview-label = Pré-visualizar os realces de { $name }
web-hl-preview-loading = A carregar os realces…
web-hl-preview-note = Nota
web-hl-preview-search-empty = Nenhum realce corresponde a «{ $query }».
web-hl-preview-search-label = Pesquisar nos realces deste livro
web-hl-preview-search-placeholder = Pesquisar nos realces…
web-hl-preview-title = Pré-visualizar realces
web-hl-preview-untitled = Sem título
web-hl-preview-untitled-chapter = Capítulo sem título
web-hl-search-empty = Nenhum livro com realces corresponde a «{ $query }».
web-hl-show-more = Mostrar mais (por mostrar: { $count })
web-hl-style-highlight = Realce
web-hl-style-strikethrough = Rasurado
web-hl-style-underline = Sublinhado
web-hl-view-label = Vista de realces
web-kept-existing = Foi mantido o ficheiro existente: { $name }.
web-loading = A carregar…
web-login-busy = Aguarde um momento e tente novamente.
web-login-locked-back = Demasiados códigos errados. O acesso está bloqueado: no { $device }, toque em Voltar e abra novamente Transferência por Wi-Fi para obter um novo código.
web-login-new-code = Demasiadas tentativas. Já está disponível um novo código em { $device }.
web-login-wrong = O código não foi aceite. Verifique o código apresentado em { $device }.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
       *[other] Mais { $count } em fila de espera
    }
web-move = Mover
web-move-confirm-title = Mover «{ $name }»?
web-move-dialog-title = Mover «{ $name }»
web-move-failed = Não foi possível mover o item.
web-move-here = Mover para aqui
web-move-label = Mover { $name }
web-needs-documents-move = Os livros de { $device } estão na pasta «documents». Se a mover, os livros deixarão de aparecer no ecrã inicial de { $device }.
web-needs-documents-rename = Os livros de { $device } estão na pasta «documents». Se lhe mudar o nome, os livros deixarão de aparecer no ecrã inicial de { $device }.
web-needs-koreader-move = O KOReader precisa desta pasta. Se a mover, o KOReader deixará de arrancar.
web-needs-koreader-rename = O KOReader precisa desta pasta. Se lhe mudar o nome, o KOReader deixará de arrancar.
web-needs-library-move-place = Esta pasta é uma pasta da biblioteca ou contém uma: depois de movida, os seus livros não aparecem até adicionar o novo local em Definições → Biblioteca → Pastas.
web-needs-library-rename-place = Esta pasta é uma pasta da biblioteca ou contém uma: depois de mudar de nome, os seus livros não aparecem até adicionar o novo local em Definições → Biblioteca → Pastas.
# A button.
web-new-folder-btn = + Nova pasta
web-new-folder-label = Nome da nova pasta
web-new-name-label = Novo nome
web-no-folders-here = Não há pastas aqui.
web-ok = OK
web-provider-google = Google Tradutor
web-rename = Mudar o nome
web-rename-confirm-title = Mudar o nome de «{ $name }»?
web-rename-dialog-title = Mudar o nome de «{ $name }»
web-rename-failed = Não foi possível mudar o nome.
web-rename-label = Mudar o nome de { $name }
web-replace = Substituir
web-replace-body = Já existe um ficheiro com este nome nesta pasta.
web-replace-title = Substituir «{ $name }»?
web-save = Guardar
# Before the choice of a folder.
web-save-to = Guardar em:
web-search-books-label = Pesquisar livros
web-search-books-placeholder = Pesquisar livros…
web-search-highlighted-label = Pesquisar livros com realces
web-settings-catalogs = Catálogos
web-settings-sync = Sincronização
web-settings-translation = Tradução
web-shot-close = Fechar pré-visualização
web-shot-next = Captura de ecrã seguinte
web-shot-prev = Captura de ecrã anterior
web-shot-view = Ver { $name }
web-shot-viewer-label = Pré-visualização da captura de ecrã — use as setas para a esquerda e para a direita para navegar e a tecla Esc para fechar
web-shots-count =
    { $count ->
        [one] { $count } captura de ecrã
       *[other] { $count } capturas de ecrã
    }
web-shots-none = Ainda não há capturas de ecrã. No { $device }, toque no mosaico Captura nas definições rápidas. A imagem é captada 5 segundos depois.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Mais recentes primeiro
web-shots-oldest = Mais antigas primeiro
web-shots-sort-label = Ordenar capturas de ecrã
# A field for the number the device shows.
web-signin-code-label = Código
web-signin-connect = Ligar
web-signin-prompt = Introduza o código apresentado em { $device }.
web-signin-warning = Esta ligação não é cifrada. Use a transferência por Wi-Fi apenas numa rede de confiança.
web-size-b = { $value } B
web-size-gb = { $value } GB
web-size-kb = { $value } KB
web-size-mb = { $value } MB
web-status-battery = Bateria: { $percent }%
web-status-battery-charging = Bateria: { $percent }% (a carregar)
# At the top of the page: how much storage is free.
web-status-free = { $size } livres
web-sync-address = Endereço do servidor
web-sync-address-needs-password = Volte a introduzir a palavra-passe para o novo servidor.
web-sync-enter-password = Introduza primeiro a palavra-passe.
web-sync-http-hint = A ligação a este servidor não é cifrada: os dados de acesso e as posições de leitura podem ser lidos na rede.
web-sync-koreader-hint = O servidor público do KOReader está selecionado em { $device }. O endereço indicado aqui não é usado.
web-sync-crosspoint-hint = O servidor alojado pelo CrossPoint Sync está selecionado em { $device }. O endereço indicado aqui não é usado.
web-sync-readest-hint-place = A sessão no Readest é iniciada no { $device }: Definições → Sincronizar → Telemóvel e outros leitores.
web-sync-readest-signed-in-hint-place = Sessão iniciada no Readest. A sessão é iniciada no { $device }: Definições → Sincronizar → Telemóvel e outros leitores; é também aí que se termina.
web-sync-login = Dados de acesso da sincronização do progresso de leitura
web-sync-mode-off-place = A sincronização do progresso está desligada. Ligue-a e escolha o servidor no { $device }: Definições → Sincronizar → Telemóvel e outros leitores.
web-sync-mode-on-place = Para ligar ou desligar a sincronização e escolher o servidor, use o { $device }: Definições → Sincronizar → Telemóvel e outros leitores.
web-sync-password = Palavra-passe
web-sync-password-hint = Em { $device }, só é guardado um resumo criptográfico da palavra-passe, que nunca volta a ser apresentada. Deixe o campo em branco para manter a palavra-passe guardada. A ligação a esta página não é cifrada, pelo que outras pessoas na rede podem ler os dados de acesso. Introduza-os apenas numa rede de confiança.
web-sync-password-placeholder = Guardada (deixe em branco para a manter)
web-sync-readonly-back = As definições de sincronização são só de leitura até a aplicação reiniciar, porque os dados dela foram alterados em Ficheiros. No { $device }, toque em Voltar e depois em Reiniciar.
web-sync-save-failed = Não foi possível guardar as definições de sincronização.
sync-web-address-too-long = O endereço é demasiado longo.
sync-web-address-spaces = O endereço não pode conter espaços.
sync-web-address-scheme = Comece o endereço por https:// ou http://.
sync-web-address-needs-password = Volte a introduzir a palavra-passe para o novo servidor.
sync-web-invalid-username = Nome de utilizador inválido.
sync-web-password-empty = Introduza uma palavra-passe.
sync-web-password-too-long = A palavra-passe é demasiado longa.
web-sync-saved = Dados de acesso da sincronização guardados. Em { $device }, toque em Testar ligação para os verificar.
web-sync-username = Nome de utilizador
# Tabs of the page.
web-tab-books = Livros
web-tab-dictionaries = Dicionários
web-tab-files = Ficheiros
web-tab-highlights = Realces
web-tab-screenshots = Capturas de ecrã
web-tab-settings = Definições
web-translate-hint-deepl = O DeepL ({ $tier }) está ativo para os idiomas suportados. Para os restantes, é usado o Google Tradutor.
web-translate-hint-deepl-no-key = O DeepL está selecionado, mas ainda não há nenhuma chave da API guardada. Até colar uma abaixo, será usado o Google Tradutor.
web-translate-hint-google = O Google Tradutor está ativo e não precisa de uma chave da API.
web-translate-readonly-back = As definições de tradução são só de leitura até a aplicação reiniciar, porque os dados dela foram alterados em Ficheiros. No { $device }, toque em Voltar e depois em Reiniciar.
web-translate-save-failed = Não foi possível guardar as definições de tradução.
web-translate-switched-deepl = O DeepL está agora ativo.
web-translate-switched-google = O Google Tradutor está agora ativo.
web-translation-provider = Serviço de tradução
web-upload-cancelled = Envio cancelado: { $name }.
web-upload-failed-status = O envio falhou ({ $status }).
web-upload-incomplete = { $name }: o envio não foi concluído. Tente novamente.
web-uploaded-file = Enviado: { $name }.
# The name of the file follows it.
web-uploading = A enviar

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Texto
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Tipo de letra
text-sheet-word-spacing = Espaçamento entre palavras
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Do livro
text-sheet-align-left = À esquerda
text-sheet-align-justify = Justificado
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Do livro
text-sheet-para-indent = Avanço
text-sheet-para-spaced = Com espaço
text-sheet-para-both = Ambos
# A size of letters, in points.
text-sheet-pt = { $value } pt
# The font that is in the book.
font-publisher = Tipo de letra da editora
# In place of the list of fonts.
font-loading = A carregar os tipos de letra…
font-more = Mais tipos de letra…
# Shows the next fonts in the same panel.
font-more-shown = Mais tipos de letra
font-get-more = Obter mais tipos de letra
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] Falta { $count } página no capítulo
       *[other] Faltam { $count } páginas no capítulo
    }
reading-bar-chapter-last-page = Última página do capítulo
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } de { $total } · { $left }
reading-bar-chapter-count = { $number } de { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Página { $page }
reading-bar-of-pages = de { $total }
# The time left in the book.
reading-bar-time-left = { $time } até ao fim
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Índice
reader-menu-notes = Notas
reader-menu-view = Vista
reader-menu-layout = Página
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Peso
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Tamanho
# Line spacing.
text-panel-line-spacing = Entrelinha
text-panel-paragraphs = Parágrafos
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Espaço entre eles
text-panel-lines = Linhas
text-panel-hyphens = Hifenização
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Manter do livro
text-panel-keep-margins = Margens
# Line spacing.
text-panel-keep-spacing = Entrelinha
text-panel-keep-styles = Estilos
layout-panel-one-more-line = Mais uma linha
layout-panel-progress-line = Linha de progresso
layout-panel-margins = Margens, mm
layout-panel-reset-margins = Repor margens
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Capítulo
layout-part-book = Livro
layout-part-kindle = Kindle
layout-part-title = Título
layout-part-title-pages-left = Título, págs. restantes
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] falta { $count }
       *[other] faltam { $count }
    }
layout-part-pages-left = Páginas restantes
layout-part-page = Página
layout-part-time-left = Tempo restante
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 h
layout-part-12-hours = 12 h
# The value under "Nothing".
layout-part-empty = vazio
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Barra superior
layout-bar-bottom = Barra inferior
# The free space beside, over and under the text. One word.
layout-margin-side = Laterais
layout-margin-top = Superior
layout-margin-bottom = Inferior
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = Desativada
layout-progress-top = Em cima
layout-progress-bottom = Em baixo
# A tile: this part of the bar stays empty.
layout-picker-nothing = Nada
# A switch: small marks on the progress line.
layout-chapter-marks = Marcas de capítulo
layout-chapter-marks-note = Onde começam os capítulos.
layout-two-pages = 2 páginas na horizontal
# While it works, here and in reader-laying-out.
reader-opening-book = A abrir o livro
reader-laying-out = A preparar a disposição…
# In place of the title of a book that has none.
reader-book-fallback = Livro
reader-save-place-error = Não foi possível guardar a posição de leitura
reader-save-text-error = Não foi possível guardar as definições de texto
reader-open-picture-error = Não foi possível abrir esta imagem
reader-no-panels-found = Não foram encontradas vinhetas nesta página
reader-select-text-error = Não foi possível selecionar o texto
reader-highlight-style-error = Não foi possível guardar o estilo de realce
reader-save-dict-set-error = Não foi possível guardar o conjunto de dicionários deste livro
reader-save-wiki-lang-error = Não foi possível guardar o idioma da Wikipédia para este livro
reader-save-translate-lang-error = Não foi possível guardar o idioma de tradução
reader-save-translate-service-error = Não foi possível guardar o serviço de tradução
reader-save-card-size-error = Não foi possível guardar o tamanho do cartão
# A tile that goes back to the place left before.
reader-way-back = Voltar
# On a tile that goes back there, beside an arrow.
reader-way-page = Página { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Página inteira
# A place another device sent. $device is its name.
reader-way-device = { $device }: página { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $time }, em { $days } { $days ->
        [one] dia
       *[other] dias
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Início
end-next-in-folder = Seguinte nesta pasta
end-finished = Concluído
offer-lost = Não foi possível encontrar a posição de leitura do KOReader. O livro foi aberto no início.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Outro dispositivo
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } está mais à frente
offer-is-behind = { $device } está mais atrás
offer-amazon-ahead = O leitor da Amazon está mais à frente
offer-amazon-behind = O leitor da Amazon está mais atrás
# A device whose name isn’t known, here and below.
offer-other-ahead = Outro dispositivo está mais à frente
offer-other-behind = Outro dispositivo está mais atrás
# The place on the other device.
offer-page = Página { $page }, { $percent }%
# The two answers: open that page, or not.
offer-go-there = Ir para lá
offer-stay-here = Ficar aqui
# The buttons under a picture shown full screen.
image-smaller = Reduzir
# The whole picture shows. The button is white then.
image-fit = Ajustar
# Under "2×": back to the whole picture.
image-fit-again = Ajustar
image-bigger = Ampliar
# A quarter turn.
image-turn = Rodar
# Cuts the empty edges off.
image-trim = Recortar
bookmark-remove-question = Remover o marcador?
# $note is the first words of it.
bookmark-remove-note = A sua nota também é removida: «{ $note }»
bookmark-remove-several = Remover os marcadores desta página?
bookmark-remove-several-note = O que foi anotado também é removido: «{ $note }»
bookmark-remove-action = Remover
highlight-remove-question = Remover o realce?
# $note is the first words of it.
highlight-remove-note = A sua nota também é removida: «{ $note }»
# The title of the page that searches in a book.
search-page-title = Pesquisa
search-placeholder = Palavra ou expressão
# A button: back to the list of what was found.
search-results = Lista
# A button on the bar over the page: end the search and keep reading here.
search-stay = Ficar aqui
search-counter = { $current } de { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = Não foi possível pesquisar neste livro
search-nothing-line = Experimente outra palavra ou menos letras.
search-searching = A pesquisar… { $percent }%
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
        [one] Primeiro { $count } resultado
       *[other] Primeiros { $count } resultados
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Notas
# The title of the page to write a note on.
notes-note-title = Nota
notes-bookmark-label = Marcador
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Realçar
bookmark-not-ready = Os marcadores ainda não estão prontos. Tente novamente dentro de instantes.
notes-not-ready = Ainda não é possível guardar os realces. Tente novamente dentro de instantes.
notes-highlight-missing = Este realce já não está disponível.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Tudo
notes-filter-highlights = Realces
notes-filter-bookmarks = Marcadores
# Buttons, here and in notes-export.
notes-import = Importar
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Mostrar
notes-export = Exportar
notes-exporting = A exportar…
notes-exported-to = Exportado para { $path }
notes-export-error = Não foi possível exportar: { $error }
notes-open-page = Abrir a página { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Remover
notes-add-note = Adicionar nota
notes-edit-note = Editar nota
notes-delete-note = Apagar nota
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Guardar o que foi escrito?
notes-leave-it = Descartar
# A button: changes where the highlight starts and ends.
notes-adjust = Ajustar
notes-retry-saving = Voltar a tentar guardar
notes-koreader-path-placeholder = Caminho dos metadados do KOReader
notes-write-placeholder = Escreva uma nota
# In place of a page’s number, while it is looked for.
notes-locating = A localizar…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Por localizar
notes-unresolved-count =
    { $count ->
        [one] { $count } nota não foi encontrada no livro
       *[other] { $count } notas não foram encontradas no livro
    }
notes-blank-page = Página sem texto
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (livro: { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Riscar
notes-no-highlights-in-color = Não há realces desta cor
notes-empty-highlights = Ainda não há realces
notes-empty-bookmarks = Ainda não há marcadores
notes-empty-title = Ainda não há notas
notes-empty-hint = Mantenha uma palavra premida e arraste para realçar. Toque no canto superior direito de uma página para lhe pôr um marcador.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Mantenha uma palavra premida e arraste para realçar. Escolha «Marcador» no menu para pôr um marcador numa página.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Toque no canto superior direito de uma página para lhe pôr um marcador.
notes-empty-bookmark-hint-menu = Escolha «Marcador» no menu para pôr um marcador numa página.
notes-loading = A carregar as notas…
notes-load-error = Não foi possível carregar os realces: { $error }
# Short messages, here and in notes-removed.
notes-saved = Guardado
notes-removed = Removido
notes-saved-after-retry = Guardado após nova tentativa
notes-save-error = Não foi possível guardar os realces e as notas: { $error }
notes-bookmark-error = Não foi possível adicionar um marcador à página: { $error }
notes-limit-note =
    { $limit ->
        [one] Uma nota pode ter até { $limit } carácter.
       *[other] Uma nota pode ter até { $limit } caracteres.
    }
notes-import-validating = A ler e a validar…
notes-import-error =
    Não foi possível pré-visualizar a importação: { $error }

    Volte a pré-visualizar a importação para continuar.
notes-import-nothing = Não foram encontradas notas do KOReader para este livro.
notes-import-path-changed = O caminho foi alterado. Pré-visualize o novo ficheiro para ver o seu conteúdo.
notes-import-choose-file = Escolha um ficheiro metadata.epub.lua e pré-visualize a importação.
notes-import-confirm = Confirmar importação
notes-import-preview = Pré-visualizar importação
notes-import-text-changed = A disposição do texto foi alterada. Volte a pré-visualizar a importação.
notes-import-highlights-changed = Os realces foram alterados. Volte a pré-visualizar a importação.
notes-import-summary =
    Novos: { $highlights ->
        [one] { $highlights } realce
       *[other] { $highlights } realces
    }, { $bookmarks ->
        [one] { $bookmarks } marcador
       *[other] { $bookmarks } marcadores
    } · { $duplicates ->
        [one] { $duplicates } já importado
       *[other] { $duplicates } já importados
    } · { $unresolved } por localizar · { $unsupported ->
        [one] { $unsupported } não suportado
       *[other] { $unsupported } não suportados
    }
notes-import-unresolved-highlights = Os realces por localizar são importados sem indicação de página.
notes-import-unresolved-bookmarks = Os marcadores por localizar não são importados.
notes-import-one-way = A importação é unidirecional. Os ficheiros do KOReader não são alterados.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Recuar
extend-page-on = Avançar
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Arraste uma ponta ou vire a página
# Buttons that end the selection, here and to extend-cancel.
extend-done = Concluir
extend-save = Guardar
extend-cancel = Cancelar

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Apagar
# In place of an author’s name.
book-author-unknown = Autor desconhecido
book-details-amazon = Abre no leitor da Amazon.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Autor
book-fact-days-read = Dias de leitura
book-fact-file = Ficheiro
book-fact-first-read = Primeira leitura
book-fact-format = Formato
book-fact-language = Idioma
book-fact-metadata-error = Erro nos metadados
# How fast the book is read.
book-fact-pace = Ritmo de leitura
book-fact-pace-value = { $pace } palavras/min
book-fact-pages-read = Páginas lidas
book-fact-series = Série
# Reading, finished and so on.
book-fact-status = Estado
book-fact-status-pinned = { $status } (afixado no Início)
book-fact-status-removed = { $status } (removido do Início)
book-fact-time-read = Tempo de leitura
book-fact-title = Título
book-stats-heading = Estatísticas de leitura
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Concluído
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = Em releitura: { $percent }%
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Adicionado: { $when }
# A button at the bottom of Home.
home-card-library = Biblioteca
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Estatísticas
home-catalogs-line = Descarregar livros dos catálogos
home-choose-folders = Escolher pastas
home-choose-folders-line = Se os livros já estão neste { $device }
home-empty-formats = É possível ler ficheiros EPUB, PDF, FB2, MOBI, AZW3, KFX, de banda desenhada, Markdown e de texto.
home-empty-line = Os livros vão aparecer aqui
home-empty-title = Ainda não há livros
home-folder-missing = O { -app-name } não encontra a pasta da biblioteca. A pasta pode ter sido movida, apagada ou ter mudado de nome.
home-looking-line = Vão aparecer aqui
home-looking-note = Com muitos livros, pode demorar alguns minutos.
home-looking-title = À procura de livros
home-open-library-prompt = Abra um livro na Biblioteca para começar a ler
home-page-of = Página { $page } de { $pages }
home-send-books = Enviar livros por Wi-Fi
home-send-books-line = De um telemóvel ou computador
# Beside the cover of a book that isn’t started.
home-start-reading = Começar a ler
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = { $time } até ao fim
# The name of the page Home, on the bar at the bottom.
home-title = Início
# A book of a series, on Home.
home-volume = Volume { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Concluído
nav-goal-min = { $done } de { $goal } min
nav-goal-pages =
    { $count ->
        [one] { $done } de { $goal } página
       *[other] { $done } de { $goal } páginas
    }
# A button while selecting books and folders: selects all of them.
library-action-all = Tudo
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Apagar
library-action-details = Detalhes
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Concluído
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Abandonado
library-action-move = Mover
library-action-open = Abrir
library-action-select = Selecionar
library-action-synopsis = Sinopse
# A button: to the page before.
library-back = Voltar
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Ver por
library-browse-files = Pastas e ficheiros
library-browse-show = Mostrar
library-browse-sort = Ordenar
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Manter ambos
library-count-finished =
    { $count ->
        [one] { $count } concluído
       *[other] { $count } concluídos
    }
library-count-items =
    { $count ->
        [one] 1 item
       *[other] { $count } itens
    }
library-count-other-files =
    { $count ->
        [one] 1 outro ficheiro
       *[other] { $count } outros ficheiros
    }
# While the contents of a folder are counted.
library-counting = A contar…
library-delete-book-error = Não foi possível apagar o livro: { $error }
library-delete-book-text = O livro é apagado deste { $device }, juntamente com a posição de leitura.
library-delete-folder-books =
    { $count ->
        [one] A pasta e o livro que contém são apagados deste { $device }, juntamente com a posição de leitura.
       *[other] A pasta e os { $count } livros que contém são apagados deste { $device }, juntamente com a posição de leitura de cada um.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = A pasta e tudo o que contém são apagados deste { $device }: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] A pasta está vazia. É apagada deste { $device }.
        [1] A pasta e a pasta vazia que contém são apagadas deste { $device }.
       *[other] A pasta e as { $count } pastas vazias que contém são apagadas deste { $device }.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Removidos antes da interrupção: { $books }.
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = Também contém: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] Vão ser apagados deste { $device }: { $items }.
        [1] Vão ser apagados deste { $device }, juntamente com a posição de leitura do livro: { $items }.
       *[other] Vão ser apagados deste { $device }, juntamente com a posição de leitura de cada livro: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] Apagar { $count } item?
       *[other] Apagar { $count } itens?
    }
library-delete-title = Apagar «{ $name }»?
library-deleted-book-keep-sidecar = «{ $name }» foi apagado, mas não foi possível remover os respetivos dados do KOReader
# $items is library-count-items: “3 items”.
library-deleted-items = Itens apagados: { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = Itens apagados: { $items } (dados do KOReader mantidos: { $books })
library-deleted-name = «{ $name }» foi apagado
# While it works, here and in the other short texts with “…”.
library-deleting = A apagar…
library-empty-folder = Esta pasta está vazia
library-empty-folder-line = Para mover um livro para aqui, mantenha-o premido na biblioteca e escolha «Mover».
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = Não há géneros. Os géneros são extraídos das etiquetas dos livros: temas EPUB, etiquetas do calibre e etiquetas Markdown.
library-empty-group = Este grupo está vazio
library-empty-series = Não há séries. As séries são extraídas dos metadados EPUB, FB2 e do calibre.
library-finding-books = A procurar livros
library-finish-body =
    { $count ->
        [one] O livro ainda não concluído será marcado como concluído. A posição de leitura mantém-se.
       *[other] Os { $count } livros ainda não concluídos serão marcados como concluídos. A posição de leitura de cada um mantém-se.
    }
library-finish-body-uncounted = Os livros ainda não concluídos serão marcados como concluídos. A posição de leitura de cada um mantém-se.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] Concluir { $count } item?
       *[other] Concluir { $count } itens?
    }
library-finish-title = Concluir «{ $name }»?
# The answer that does it, under library-finish-title.
library-finish-answer = Concluído
library-finished-of = Concluídos: { $finished } de { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = Pasta criada
library-folder-renamed = Nome da pasta alterado
# What became of a book: stopped reading without finishing it.
library-gave-up = Abandonado
library-go-to-a-letter = Ir para uma letra
library-go-to-a-page = Ir para uma página
# Under the name of a held book: where it is.
library-held-in = Em { $place }
# Under Delete: changes nothing.
library-keep = Manter
library-leave-as-is = Deixar como está
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } e { $last }
library-loading-states = A carregar os estados de leitura…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Marcado como abandonado
library-marked-finished = Marcado como concluído
library-marked-books-finished =
    { $count ->
        [one] { $count } livro marcado como concluído
       *[other] { $count } livros marcados como concluídos
    }
library-marked-books-unfinished =
    { $count ->
        [one] { $count } livro marcado como não concluído
       *[other] { $count } livros marcados como não concluídos
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] { $count } livro em «{ $name }» marcado como concluído
       *[other] { $count } livros em «{ $name }» marcados como concluídos
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] { $count } livro em «{ $name }» marcado como não concluído
       *[other] { $count } livros em «{ $name }» marcados como não concluídos
    }
library-marked-unfinished = Marcado como não concluído
library-marking-progress = A atualizar o estado de «{ $name }»…
library-marking-several = A marcar…
library-missing-folders-hint =
    { $count ->
        [1] Escolha novamente as pastas ou, se ela já estiver de volta, toque em «Procurar de novo».
       *[other] Escolha novamente as pastas ou, se já estiverem de volta, toque em «Procurar de novo».
    }
library-missing-folders-line1 =
    { $count ->
        [1] O { -app-name } não encontra a pasta da biblioteca { $paths }. A pasta pode ter sido movida, apagada ou ter mudado de nome.
       *[other] O { -app-name } não encontra as pastas da biblioteca { $paths }. As pastas podem ter sido movidas, apagadas ou ter mudado de nome.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = A ser movida
library-move-cancelled =
    { $skipped ->
        [0] Movidos: { $moved } de { $total } · os restantes ficaram no mesmo local
       *[other] Movidos: { $moved } de { $total } · ignorados: { $skipped } · os restantes ficaram no mesmo local
    }
# What is asked, on the bar at the bottom.
library-move-choose = Escolha uma pasta
# A button.
library-move-here = Mover para aqui
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = Já está aqui
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = Nova pasta em { $folder }
library-move-one = Mover { $name }
library-move-one-to = Mover { $name } para { $folder }
library-move-several-to =
    { $count ->
        [one] Mover { $count } item para { $folder }
       *[other] Mover { $count } itens para { $folder }
    }
library-move-they-are-here = Já estão aqui
# The page to choose a folder on.
library-move-to = Mover para
library-moved-items =
    { $skipped ->
        [0] Movidos: { $items }
       *[other] Movidos: { $items } · ignorados: { $skipped }
    }
# A button and a title.
library-new-folder-title = Nova pasta
# In place of a number of books.
library-no-books-short = Sem livros
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = Não concluído
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Tirar do Início
# A short message: the open book’s file is gone.
library-open-book-removed = O livro foi removido
library-open-state-unreadable = Não foi possível ler a posição de leitura guardada deste livro. Tente novamente dentro de instantes.
# Why is on the line under it.
library-cannot-open = Não é possível abrir «{ $name }»
library-looking = A procurar livros…
# A group of the books that fit in no other.
library-other-books = Outros livros
# A button on a held book: keep it on Home.
library-pin = Afixar
library-pin-limit =
    { $max ->
        [one] Pode afixar até { $max } livro. Desafixe um primeiro.
       *[other] Pode afixar até { $max } livros. Desafixe um primeiro.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Afixado no Início
library-removed-from-home = Removido do Início
# A button on a held folder: one short word.
library-rename = Renomear
# A button: looks for books once more.
library-rescan = Procurar de novo
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Só os seus dados do KOReader
library-same-name-file = Um ficheiro com esse nome
library-same-name-folder = Uma pasta com esse nome
# A switch: the next answer counts for the rest too.
library-same-name-others = O mesmo para os restantes
library-same-name-progress = Movidos: { $moved } de { $total }
library-same-name-skip = Ignorar
library-same-name-stop = Parar aqui
library-same-name-title = { $name } já existe lá
library-save-choices-error = Não foi possível guardar a ordenação e a vista: { $error }
library-save-nav-error = Não foi possível guardar a navegação na biblioteca: { $error }
library-save-status-error = Não foi possível guardar o estado de leitura: { $error }
# A heading over earlier searches.
library-search-before = Pesquisas anteriores
# A heading over the parts of the library to search.
library-search-in = Pesquisar em
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Adicionados há pouco
library-search-nothing = Nada encontrado
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = Nada encontrado em { $place }
# A button under library-search-nothing-in.
library-search-everywhere = Pesquisar em todos os livros
library-search-nothing-line = Experimente menos letras ou outro título ou autor.
library-search-placeholder = Título, autor, série ou género
# A button: takes an earlier search off the list.
library-search-remove = Remover
library-search-remove-all = Remover tudo
# A title and a button.
library-search-title = Busca
library-selection-changed = A seleção mudou. Volte a selecionar.
library-selection-count =
    { $count ->
        [one] 1 selecionado
       *[other] { $count } selecionados
    }
library-selection-hint = Toque num livro ou numa pasta para adicionar
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Concluído
library-synopsis-empty = Este livro não tem sinopse
library-synopsis-empty-sheet = Este livro não tem sinopse.
library-synopsis-error = Não foi possível ler a sinopse: { $error }
# The name of the page Library.
library-title = Biblioteca
library-unfinish-body =
    { $count ->
        [one] O livro será marcado como não concluído. Abre onde a leitura parou.
       *[other] Os { $count } livros serão marcados como não concluídos. Cada um abre onde a leitura parou.
    }
library-unfinish-body-uncounted = Os livros serão marcados como não concluídos. Cada um abre onde a leitura parou.
library-unfinish-title = Marcar como não concluído?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Não concluído
library-unpinned = Desafixado do Início
# A short message after Rescan.
library-updated = Biblioteca atualizada
# How the library looks: as covers, or as a list.
library-view-covers = Capas
library-view-list = Lista
