### Localização da interface do Verso (português do Brasil)

## Locale Metadata

locale-name = Português (Brasil)
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Cancelar
# On the keyboard: closes it.
action-done = Concluir
action-ok = OK
action-save = Salvar
common-cancel = Cancelar
common-close = Fechar
# A button that shows more about it.
common-details = Detalhes
common-ok = OK
common-try-again = Tentar novamente
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Não
# The same for one that is on.
switch-on = Sim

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
browse-genres = Gêneros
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
        [one] { $count } gênero
       *[other] { $count } gêneros
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Em leitura
status-not-started = Não iniciado
status-finished = Lido
status-gave-up = Abandonado
library-unknown-author = Autor desconhecido
# A group of the books that have no series.
library-not-in-a-series = Sem série
# In place of a book’s language.
library-language-unknown = Desconhecido
library-language-detected = { $language } (detecção automática)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (detecção automática; idioma indicado no arquivo: { $tagged })
language-name-af = Africâner
language-name-ak = Acã
language-name-sq = Albanês
language-name-am = Amárico
language-name-ar = Árabe
language-name-hy = Armênio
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
language-name-cs = Tcheco
language-name-da = Dinamarquês
language-name-nl = Neerlandês
language-name-en = Inglês
language-name-eo = Esperanto
language-name-et = Estoniano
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
language-name-mk = Macedônio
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
language-name-pl = Polonês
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
sort-recently-read = Lidos há pouco
sort-recently-added = Adicionados recentemente
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Autor
bar-item-percent = Porcentagem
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
        [one] resta { $count }
       *[other] restam { $count }
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, vinheta { $number } de { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, parte { $number } de { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = { $time } p/ fim do cap.
reader-bar-time-left-book = { $time } p/ fim do livro
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Destacar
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
update-err-not-connected = O Wi-Fi ainda não está conectado a nenhuma rede.
update-err-no-connection = Não foi possível conectar ao Wi-Fi. Verifique se há uma rede salva ao alcance.
update-err-timeout = O servidor de atualizações demorou demais para responder.
update-err-unreachable = Não foi possível contatar o servidor de atualizações. A rede tem acesso à Internet?
update-err-tls = Não foi possível estabelecer uma conexão segura. Verifique a data e a hora em { $device }.
update-err-not-found = Não foi encontrada nenhuma versão no servidor de atualizações.
update-err-http-status = O servidor de atualizações respondeu com erro ({ $code }).
update-err-too-large = O servidor de atualizações enviou um arquivo maior do que o esperado.
update-err-insecure = O endereço de atualização não usa HTTPS.
update-err-fetch-other = Não foi possível baixar as informações da versão.
update-err-no-keys = Esta compilação não tem chaves para verificar a assinatura das versões, por isso não pode procurar atualizações.
update-err-needs-newer = Esta versão requer uma versão mais recente do { -app-name }. Instale-a manualmente.
update-err-manifest = As informações da versão estão danificadas.
update-err-unsigned = A versão foi ignorada porque não tem uma assinatura do { -app-name }.
update-err-stale = O servidor disponibilizou uma versão anterior à que já tinha indicado. Essa versão foi ignorada.
update-err-unread = Não foi possível ler o registro de atualizações do { -app-name }. Tente novamente daqui a um minuto.
# What went wrong with the last check, a sentence.
update-err-unknown = A última verificação falhou.
update-status-checking = Procurando atualizações…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Última tentativa: { $tried }. { $error }
update-status-error-checked = { $error } Última verificação: { $checked }.
update-status-error-tried-checked = Última tentativa: { $tried }. { $error } Última verificação: { $checked }.
update-status-available = O { -app-name } { $version } está disponível para baixar ({ $size }).
update-status-available-checked = O { -app-name } { $version } está disponível para baixar ({ $size }). Última verificação: { $checked }.
update-status-available-skipped = O { -app-name } { $version } está disponível para baixar ({ $size }). Você ignorou esta versão.
update-status-available-skipped-checked = O { -app-name } { $version } está disponível para baixar ({ $size }). Você ignorou esta versão. Última verificação: { $checked }.
update-status-from-file = O { -app-name } { $version } está pronto para ser instalado a partir de um arquivo no dispositivo { $device }.
update-status-from-file-blocked = O { -app-name } { $version } já está no dispositivo { $device }, mas são necessários mais arquivos para instalá-lo.
update-status-up-to-date = O { -app-name } está atualizado. Última verificação: { $checked }.
update-status-never-checked = Ainda não foi feita nenhuma verificação.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = Wi-Fi desligado
update-dl-title-not-connected = Wi-Fi sem conexão
update-dl-title-no-connection = Não foi possível conectar ao Wi-Fi
update-dl-title-tls = Não foi possível estabelecer uma conexão segura
update-dl-title-server = Não foi possível contatar o servidor de atualizações
update-dl-title-verification = A atualização não passou na verificação
update-dl-title-refused = Não é possível instalar esta atualização
update-dl-title-unread = Não foi possível ler o registro de atualizações
update-dl-title-low-battery = Bateria fraca
update-dl-title-no-space = Espaço insuficiente
update-dl-title-up-to-date = Já está atualizado
update-dl-title-newer = Já saiu uma versão mais recente
update-dl-title-update-first = Atualize primeiro o { -app-name }
update-dl-title-already-installed = Já está instalado
update-dl-title-unavailable = Indisponível
update-dl-title-already-removed = Já foi removido
update-dl-title-stopped = Transferência interrompida
update-dl-title-save = Não foi possível salvar a atualização
update-dl-title-cancelled = Atualização cancelada
update-dl-err-wifi-off-place = Ligue o Wi-Fi em Configurações → Geral → Wi-Fi e tente novamente.
update-dl-err-not-connected = O Wi-Fi está ligado, mas ainda não se conectou a nenhuma rede. Tente novamente em instantes.
update-dl-err-manifest = Não foi baixado nada porque as informações da versão estavam danificadas. Tente novamente mais tarde.
update-dl-err-unsigned = Não foi baixado nada porque a versão não tem uma assinatura do { -app-name }.
update-dl-err-low-battery = A bateria está em { $percent }%. Para atualizar, carregue-a até { $min }% ou ligue o carregador.
update-dl-err-no-space = Para atualizar, é preciso liberar mais { $size } de espaço em { $device }. Remova alguns livros e tente novamente.
update-dl-err-disk-full = O espaço de armazenamento em { $device } acabou durante a transferência. Remova alguns livros e tente novamente.
update-dl-err-up-to-date = O { -app-name } já está atualizado.
update-dl-err-release-changed = Enquanto isso, o { -app-name } { $version } foi lançado. Atualize novamente para instalar essa versão.
update-dl-err-module-update-first = Esta transferência requer a versão mais recente do { -app-name }. Atualize o { -app-name } e tente novamente.
update-dl-err-module-installed = Este componente já está instalado.
update-dl-err-module-unknown = Este componente não está mais disponível.
update-dl-err-not-installed = Este componente não está instalado.
update-dl-err-network = A transferência foi interrompida. Tente novamente para retomá-la.
update-dl-err-damaged = O arquivo da atualização estava danificado. Não foi feita nenhuma alteração. Tente novamente mais tarde.
update-dl-err-storage = Não foi possível salvar a atualização em { $device }.
update-dl-err-cancelled = Atualização cancelada.
update-dl-title-part-damaged = Um arquivo copiado está danificado
update-dl-title-files-changed = Um arquivo foi alterado
update-dl-title-blocked = Faltam arquivos
update-dl-err-part-damaged = O arquivo { $file } está danificado, por isso nada foi alterado. Copie-o novamente.
update-dl-err-files-changed = O arquivo foi alterado ou removido. Copie-o novamente para o dispositivo { $device }.
# $files is a list of file names.
update-dl-err-blocked = Copie primeiro { $files } para a pasta onde se encontra a atualização.
dict-dl-err-not-found = Não foi possível encontrar a lista de dicionários no servidor.
dict-dl-err-http-status = O servidor de dicionários respondeu com erro ({ $code }).
dict-dl-err-unreachable = Não foi possível contatar o servidor de dicionários. A rede tem acesso à Internet?
dict-dl-err-catalog-newer = A lista de dicionários requer uma versão mais recente do { -app-name }.
dict-dl-err-catalog-damaged = A lista de dicionários está danificada.
dict-dl-err-catalog-unsigned = A lista de dicionários foi ignorada porque não tem uma assinatura do { -app-name }.
dict-dl-err-stale = O servidor enviou uma lista de dicionários mais antiga. Essa lista foi ignorada.
dict-dl-err-not-offered = Este dicionário não está mais disponível.
dict-dl-err-update-verso = Este dicionário requer o { -app-name } { $version } ou uma versão mais recente.
dict-dl-err-low-battery = A bateria está em { $percent }%. Carregue-a até { $min }% ou ligue o carregador.
dict-dl-err-no-space = Precisa de { $needed } livre; só há { $free }. Remova livros ou dicionários.
dict-dl-err-disk-full = O espaço de armazenamento acabou. Libere algum espaço e tente novamente.
dict-dl-err-download = A transferência foi interrompida. Tente novamente para retomá-la.
dict-dl-err-damaged = O arquivo baixado estava danificado. Não foi instalado nada. Tente novamente.
dict-dl-err-storage = Não foi possível salvar o dicionário: { $error }
dict-dl-err-not-installed = Este dicionário não está instalado.
dict-dl-err-cancelled = Operação cancelada.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Nome de usuário ou senha incorretos
sync-err-forbidden = O servidor recusou o acesso
sync-err-too-many-requests = O servidor está ocupado
sync-err-status = O servidor respondeu com o código { $code }
sync-err-network = Não foi possível contatar o servidor: { $error }
sync-err-unreadable = Não foi possível ler a resposta do servidor
sync-err-not-sync-server = O servidor respondeu, mas não como servidor de sincronização. Verifique o endereço.
sync-err-conflict = Outro dispositivo tem uma posição mais recente
sync-err-not-kept = O servidor não salvou a posição de leitura. Verifique o endereço e o nome de usuário
sync-err-off = A sincronização do progresso de leitura está desativada
sync-err-no-login = Os dados de acesso ao servidor não estão configurados
sync-err-storage = Não foi possível ler o estado de sincronização salvo
sync-addr-spaces = O endereço não pode conter espaços
sync-addr-scheme = O endereço precisa começar com https:// ou http://
translate-key-too-long = A chave da API é longa demais.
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
exit-home-opens = A tela inicial do { $device } será aberta.
# A button: doesn’t exit.
exit-stay = Ficar
exit-ssh-on-title = O SSH ainda está ligado
exit-ssh-on-message = Ele continua ativo depois da saída, e outros dispositivos ainda podem se conectar.
exit-ssh-turning-off = Desligando o SSH…
exit-ssh-off-and-exit = Desligar e sair
exit-ssh-leave-on = Sair e deixar ligado
exit-ssh-off-failed = Não foi possível desligar o SSH. Tente novamente ou saia e deixe-o ligado.
exit-dictionary-busy = As configurações dos dicionários ainda estão sendo salvas. Tente novamente em instantes.
usb-connected-title = Conectado a um computador
usb-connected-message = Para copiar arquivos, saia primeiro. Se o { $device } estiver só carregando, continue lendo.
# A button: closes the question.
usb-keep-reading = Continuar lendo
sleep-refused-downloading = Não é possível suspender enquanto uma atualização está sendo transferida
sleep-refused-kept-awake = Não é possível suspender enquanto a opção Manter ativo estiver ligada
sleep-refused-failed = Não foi possível colocar { $device } em suspensão
# A short message; $name is the file’s.
report-saved = Relatório salvo: { $name }
report-failed = Não foi possível criar o relatório de problema
report-saved-title = Relatório salvo
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = Para enviar, leia este código ou abra:
# $path is the report’s file.
report-send-attach = Anexe { $path } lá. Copie o arquivo com Transferência por Wi-Fi → Arquivos → Relatórios ou por USB. Os nomes dos livros foram removidos, mas qualquer pessoa pode ler o que for publicado lá.
screenshot-in =
    { $count ->
        [one] Captura de tela em { $count } segundo
       *[other] Captura de tela em { $count } segundos
    }
screenshot-still-saving = A captura de tela anterior ainda está sendo salva
screenshot-save-failed = Não foi possível salvar a captura de tela
screenshot-saved = Captura de tela salva: { $name }
screenshot-no-space = Espaço insuficiente para salvar a captura de tela
screenshot-frozen = Não é possível salvar a captura de tela enquanto o { -app-name } reinicia
toast-save-auto-rotate-failed = Não foi possível salvar a configuração de rotação automática
toast-save-auto-brightness-failed = Não foi possível salvar a configuração de brilho automático
toast-auto-brightness-refused = O Kindle não ativou o brilho automático
toast-save-dark-mode-failed = Não foi possível salvar a configuração de modo escuro
toast-save-page-animation-failed = Não foi possível salvar a configuração de animação ao virar a página
toast-save-page-buttons-failed = Não foi possível salvar a configuração dos botões de página
toast-save-page-taps-failed = Não foi possível salvar os toques na página
# Taps on the page of a book were turned off.
toast-only-swipes = Agora só deslizando. Deslize para cima para abrir o menu.
toast-save-swipe-flashes-failed = Não foi possível salvar a opção de deslizar em vez de piscar
toast-save-deep-blacks-failed = Não foi possível salvar os pretos mais intensos
toast-save-orientation-failed = Não foi possível salvar a orientação
toast-creating-report = Criando o relatório de problema…
toast-sync-setup-first = Configure primeiro a sincronização do progresso de leitura nas Configurações
toast-syncing = Sincronizando…
# A short message after sync.
toast-synced = Sincronização concluída
untested-title = Ainda não testado neste dispositivo ({ $device })
untested-message-place = O { $model } ainda não foi testado. Se algo parecer errado: Configurações → Geral → Ajuda → Relatar um problema.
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
tile-settings = Ajustes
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
tile-about = Sobre
drawer-checking = Verificando…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Escuro
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Girar
# The page slides when it is turned.
drawer-tile-animation = Animação
# The two page buttons change places.
drawer-tile-swap-keys = Inverter
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Toques
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Sem piscar
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Preto intenso
# A button: syncs the place with other devices now.
drawer-tile-sync = Sincronizar
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Auto
# The title of the choice that Rotate opens.
drawer-rotation = Rotação
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Vertical
rotation-upside-down = De ponta-cabeça
rotation-left-up = Esquerda no alto
rotation-right-up = Direita no alto
rotation-left-up-note = Esquerda no alto: o lado esquerdo do { $device } fica para cima.
rotation-auto-rotate = Automática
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
contents-notes-label = Notas de rodapé e notas finais
contents-notes-out = Não contar
# In place of the list.
contents-loading = Carregando o índice…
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
page-view-grid = Grade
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
folder-save-library-error = Não foi possível salvar as pastas da biblioteca
folder-open-error = Não foi possível abrir esta pasta.
# A button: goes to the folder this one is in.
folder-up-to = Subir para { $folder }
# In place of the list.
folder-no-subfolders = Sem subpastas
folder-choice-no-books = Ainda não há livros neste { $device }. É possível ler EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, quadrinhos e Markdown, mas não livros com DRM. Envie alguns por Wi-Fi de um computador ou celular.
folder-choice-loose-cap = Há pelo menos 1000 livros na raiz do armazenamento de { $device }, fora das pastas. O { -app-name } não procura livros aí. Mova-os para uma pasta por USB ou em Transferência por Wi-Fi → Arquivos.
folder-choice-loose =
    { $count ->
        [one] Há { $count } livro na raiz do armazenamento de { $device }, fora das pastas. O { -app-name } não procura livros aí. Mova-o para uma pasta por USB ou em Transferência por Wi-Fi → Arquivos.
       *[other] Há { $count } livros na raiz do armazenamento de { $device }, fora das pastas. O { -app-name } não procura livros aí. Mova-os para uma pasta por USB ou em Transferência por Wi-Fi → Arquivos.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = Sem livros
folder-choice-cap-books = 1000+ livros
folder-choice-books-count =
    { $count ->
        [one] { $count } livro
       *[other] { $count } livros
    }
folder-choice-looking = Procurando livros em { $device }…
folder-choice-inside-chosen = Esta pasta está dentro de { $folder }, que já está selecionada
folder-choice-keep-one = Mantenha pelo menos uma pasta selecionada
dict-folder-verso-always = Esta é a pasta de dicionários do { -app-name }. Está sempre incluída na pesquisa.
dict-folder-already = Esta pasta já consta da lista de pastas de dicionários com o nome “{ $name }”.
dict-folder-max =
    { $max ->
        [one] Só é possível pesquisar até { $max } pasta. Remova primeiro uma pasta da lista.
       *[other] Só é possível pesquisar até { $max } pastas. Remova primeiro uma pasta da lista.
    }
dict-folder-search-note = O { -app-name } procura dicionários StarDict nesta pasta e nas suas subpastas.
dict-folder-already-simple = Esta pasta já consta da lista de pastas de dicionários.
dict-folder-save-error = Não foi possível salvar as pastas de dicionários
# The title of a page: the folders with dictionaries.
dict-folders-title = Pastas de dicionários
dict-folders-add-koreader = Adicionar pasta do KOReader
# A button: reads the folders once more.
dict-folders-look-again = Procurar de novo
dict-folders-add-search = Adicionar uma pasta de dicionários
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Transferências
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
dict-folders-limit = Arquivos demais · { $count }
dict-folders-always-included = Sempre incluída · { $status }
dict-folders-limit-detail = O { -app-name } interrompeu a pesquisa nesta pasta. Alguns dicionários podem não aparecer.
dict-folders-verso-detail = O { -app-name } sempre pesquisa na própria pasta. Você pode copiar dicionários StarDict para esta pasta ou qualquer uma de suas subpastas.
dict-folders-config-error = Não foi possível ler as configurações das pastas de dicionários. O { -app-name } pesquisa apenas na sua própria pasta. Ao adicionar uma pasta, substitui as configurações anteriores. { $error }
dict-folders-note = O { -app-name } pesquisa nestas pastas e nas respectivas subpastas. Remover uma pasta da lista não apaga arquivos. Toque em uma pasta para ver os detalhes.
# A short message; $name is a folder.
dict-folder-removed = Pasta removida da lista: { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = Não foi possível ler os dados do KOReader.
ko-import-failed = Não foi possível importar os dados do KOReader.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }. Não foi possível salvar os dados: { $error }.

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
        [one] Foram importados os destaques do KOReader de { $count } livro
       *[other] Foram importados os destaques do KOReader de { $count } livros
    }
ko-import-done-both =
    { $progress ->
        [one] Foi importado o progresso de leitura do KOReader para { $progress } livro e os destaques para { $highlights }
       *[other] Foi importado o progresso de leitura do KOReader para { $progress } livros e os destaques para { $highlights }
    }
ko-import-partial-progress =
    { $total ->
        [one] Foi importado o progresso de leitura de { $done } de { $total } livro
       *[other] Foi importado o progresso de leitura de { $done } de { $total } livros
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] Foram importados os destaques de { $highlights-done } de { $highlights-total } livro
       *[other] Foram importados os destaques de { $highlights-done } de { $highlights-total } livros
    }
ko-import-partial-both =
    { $total ->
        [one] Foi importado o progresso de leitura de { $done } de { $total } livro
       *[other] Foi importado o progresso de leitura de { $done } de { $total } livros
    } e { $highlights-total ->
        [one] os destaques de { $highlights-done } de { $highlights-total } livro
       *[other] os destaques de { $highlights-done } de { $highlights-total } livros
    }
ko-import-empty = Não foi encontrado progresso de leitura nem destaques do KOReader.
ko-import-empty-copy = O KOReader guarda esses dados ao lado de cada livro. Copie as pastas dele junto com os livros.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } destaque
       *[other] { $count } destaques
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
am-import-failed = Não foi possível importar nada do leitor da Amazon.
am-import-done-none = Não foram importados dados do leitor da Amazon
am-import-done-progress =
    { $count ->
        [one] Foi importado o progresso do leitor da Amazon para { $count } livro
       *[other] Foi importado o progresso do leitor da Amazon para { $count } livros
    }
am-import-empty = Não foi encontrado progresso do leitor da Amazon.
am-import-empty-note = O leitor da Amazon guarda a posição em cada livro KFX, AZW3 e MOBI aberto nele. Os livros protegidos mostram o progresso de qualquer forma.
am-import-note = Só a posição em cada livro. Os destaques e as notas ficam no leitor da Amazon.

## Updates, Rollback & What’s New

update-blocked = Inicie o { -app-name } normalmente para instalar atualizações.
# A button: installs the update.
update-action = Atualizar
# A button: closes the question.
update-later = Mais tarde
# The question before an update, and the line under it for a download.
update-question-title = Atualizar para o { -app-name } { $version }?
update-question-size = O download tem { $size }.
update-no-notes = Não há notas para esta versão.
update-file-parts = Também instala: { $names }
# $files is a list of file names.
update-file-blocked = Copie primeiro { $files } para a pasta onde se encontra o ZIP ou remova essa transferência em “Transferências”.
# The title of a page: optional parts of the app.
downloads-title = Transferências
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = Instalando { $name }
update-removing-module = Removendo { $name }
update-refused-title = Não foi possível reiniciar
update-refused-body = O { -app-name } não conseguiu salvar o estado de leitura, por isso ficou aberto. A atualização já foi baixada e será instalada quando tentar novamente.
update-preparing = Preparando…
update-restarts-soon = O { -app-name } vai reiniciar dentro de instantes.
# A title: the app is being updated.
update-to-version = Atualizar para { $version }
update-note-unchanged = Nada foi alterado: o { -app-name } { $version } continua instalado.
go-back-title = Voltar ao { -app-name } { $version }?
# A button: goes back to the older version.
go-back-confirm = Voltar
go-back-message = O { -app-name } reinicia com a versão { $previous } e não oferecerá novamente a versão { $current }. Os livros, as configurações e as posições de leitura são mantidos.
go-back-going = Restaurando a versão anterior…
# A button: keeps the newer version.
go-back-stay = Ficar na { $version }
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = O aplicativo fechou com o erro { $code } durante a inicialização.
rollback-reason-abort = Um erro interno interrompeu a inicialização.
rollback-reason-signal = O aplicativo falhou durante a inicialização (sinal { $signal }).
rollback-reason-hang = O aplicativo não abriu em dois minutos.
rollback-reason-interrupted = A inicialização foi interrompida duas vezes, por exemplo, devido a um reinício.
rollback-reason-install = Não foi possível colocar os arquivos no local correto.
rollback-reason-other = O iniciador indicou o motivo “{ $reason }”.
rollback-download-undone = Transferência revertida
rollback-module-asked = A alteração nos componentes baixados foi desfeita, como solicitado.
rollback-module-undone = O aplicativo não abriu depois da alteração nos componentes baixados, por isso ela foi desfeita.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = A versão { $version } continua instalada.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Retorno à versão anterior
rollback-title-version = Retorno ao { -app-name } { $version }
rollback-asked = O aplicativo voltou à versão { $version }, como solicitado.
# The same where its number isn’t known.
rollback-asked-previous = O aplicativo voltou à versão anterior, como solicitado.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = A versão { $version } não será oferecida novamente.

## News on Home

# A report of the crash waits to be sent.
news-crash = O aplicativo fechou sozinho
news-crash-line = Um relatório foi salvo
# $place is a folder on the device.
news-crash-text = Há um relatório no { $device }, em { $place }. Para enviá-lo, copie-o por Wi-Fi.
# Under “Back to version …” on Home: why.
news-back-asked = Como solicitado
news-back-download = O aplicativo não abriu com a alteração
news-back-failed-version = A versão { $version } não abriu
# The same where its number isn’t known.
news-back-failed-new = A nova versão não abriu
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = A versão { $version } não abriu.
# The same where its number isn’t known.
rollback-failed-new = A nova versão não abriu.
news-back-not-again = Ela não será oferecida novamente.
news-updated = Atualizado para a versão { $version }
news-updated-line = Ver as novidades
news-untested-line = O que fazer se algo parecer errado
news-update = A versão { $version } está pronta
news-update-line = As novidades e a atualização
news-update-from-file = De um arquivo

## Work That Takes a While

# A button: stops the work.
progress-stop = Parar
update-getting = Baixando o { -app-name } { $version }
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } de { $total }. Depois, o aplicativo reinicia.
update-waits-for-check = Aguardando a verificação…
update-checking = Verificando os arquivos…
import-looking = Procurando…
import-looked =
    { $total ->
        [one] Verificado: { $done } de { $total } livro
       *[other] Verificados: { $done } de { $total } livros
    }
import-books-done =
    { $total ->
        [one] { $done } de { $total } livro
       *[other] { $done } de { $total } livros
    }
import-highlights-done =
    { $total ->
        [one] Destaques: { $done } de { $total } livro
       *[other] Destaques: { $done } de { $total } livros
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } livro com posição mais recente
       *[other] { $count } livros com posição mais recente
    }
import-finished =
    { $count ->
        [one] { $count } livro lido
       *[other] { $count } livros lidos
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
import-one-way = Os arquivos do KOReader não são alterados.
# A button: copies the places and highlights here.
import-bring-over = Importar
# A button: closes the question.
import-not-now = Agora não
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Movidos: { $done } de { $total }
stopped-deleted = Apagados: { $done } de { $total }
stopped-marked-finished = Marcados como lidos: { $done } de { $total }
stopped-marked-unfinished = Marcados como não lidos: { $done } de { $total }
stopped-move-one = Não foi possível mover “{ $name }”. Esse item continua onde estava.
stopped-move-two = Não foi possível mover “{ $name }”, por isso a operação parou. Esse item e “{ $other }” continuam onde estavam.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] Não foi possível mover “{ $name }”, por isso a operação parou. Esse item e mais { $count } continuam onde estavam.
       *[other] Não foi possível mover “{ $name }”, por isso a operação parou. Esse item e mais { $count } continuam onde estavam.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = “{ $name }” já está em “{ $folder }”, mas parte dos dados do KOReader não pôde ir junto, por isso a operação parou.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] Mais { $count } item continua onde estava.
       *[other] Mais { $count } itens continuam onde estavam.
    }
stopped-delete-one = Não foi possível apagar “{ $name }”. Esse item continua lá.
stopped-delete-two = Não foi possível apagar “{ $name }” e “{ $other }”. Esses itens continuam lá.
stopped-delete-more =
    { $count ->
        [one] Não foi possível apagar “{ $name }” e mais { $count }. Esses itens continuam lá.
       *[other] Não foi possível apagar “{ $name }” e mais { $count }. Esses itens continuam lá.
    }
stopped-mark-one = Não foi possível marcar “{ $name }”. Esse item fica como estava.
stopped-mark-two = Não foi possível marcar “{ $name }”, por isso a operação parou. Esse item e “{ $other }” ficam como estavam.
stopped-mark-more =
    { $count ->
        [one] Não foi possível marcar “{ $name }”, por isso a operação parou. Esse item e mais { $count } ficam como estavam.
       *[other] Não foi possível marcar “{ $name }”, por isso a operação parou. Esse item e mais { $count } ficam como estavam.
    }
stopped-skipped =
    { $count ->
        [one] { $count } foi ignorado.
       *[other] { $count } foram ignorados.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] { $count } livro da pasta foi apagado.
       *[other] { $count } livros da pasta foram apagados.
    }
stopped-sidecars =
    { $count ->
        [one] Os dados do KOReader de { $count } livro apagado foram mantidos.
       *[other] Os dados do KOReader de { $count } livros apagados foram mantidos.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Pesquisar nas configurações
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Nenhuma configuração encontrada
# A short message over any page of Settings.
settings-save-error = Não foi possível salvar esta configuração
settings-page-about = Sobre { $device }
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
settings-page-library-folders = Pastas da biblioteca
# What the page Home of the app shows.
settings-page-home = Início
# How the covers of books look.
settings-page-covers = Capas
settings-page-text = Texto
settings-page-page-layout = Layout de pág.
settings-page-text-files = Texto simples
settings-page-interface-font = Fonte da interface
interface-font-note = Para menus e botões, não para livros.
settings-page-sync-server = Servidor
settings-page-catalogs = Catálogos
# A row and a title; its value is the folder.
settings-page-catalog-folder = Salvar livros em
settings-page-calibre = Calibre
settings-page-calibre-folder = Enviar livros para
settings-page-screen = Tela
settings-page-sync = Sincronizar
settings-page-general = Geral
settings-page-highlights-marks = Destaques e marcas
settings-page-tapping = Toques na página
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Limpar a página
# Which hand holds the device.
settings-page-hand = Mão que segura
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Idiomas do teclado
settings-page-prepare = Preparar próximos livros
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Ajustes de leitura
settings-head-library = Ajustes da biblioteca
settings-head-screen = Ajustes da tela
settings-head-sync = Ajustes de sincronização
settings-head-general = Ajustes gerais
# Rows of Settings.
settings-row-calibre = Calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Celular e outros e-readers
settings-row-quick-settings = Configurações rápidas
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = De um navegador
settings-value-calibre = Do Calibre em um computador
settings-kw-rotation = orientação, girar, rotação, virar, horizontal, vertical, paisagem, retrato, rotação automática
settings-kw-hand = canhoto, destro, uma mão, mão, lado, painel, zonas de toque, áreas de toque
# A row and a title.
settings-short-updates = Atualizações
settings-kw-display = tela, visualização, orientação, interface
settings-kw-library = livros, localização, pastas, adicionar pasta
settings-kw-lookup = consulta, definições, dicionários, traduzir, dicionários e tradução, gerenciar dicionários, stardict, palavras
settings-kw-wifi = sem fio, rede, transferência, Wi-Fi e transferência
settings-kw-updates = versão, atualizar, atualizações, atualizações e downloads, baixar
settings-kw-downloads = downloads, baixar, transferências, fontes, formas das palavras, instalar, remover
settings-kw-help = apoio, erro, relatório
settings-kw-gestures = toques, deslizar, tocar, segurar, pressionar, como usar, menu
settings-kw-dark-mode = noite, noturno, inverter, escuro, imagem residual, sombras, dark mode
settings-kw-sleep-picture = proteção de tela, papel de parede, imagem, fotografia, selecionada, fixa, única
settings-kw-language = idioma, inglês, russo, português, interface
settings-kw-translate = deepl, google, traduzir, tradução
settings-kw-top-drawer = mosaicos, configurações rápidas, painel, painel superior
settings-kw-home = recentes, estatísticas, estatísticas de leitura, começar a ler
settings-kw-covers = miniaturas, distintivos, selos, etiquetas, esticar, proporções, margens, leitura, porcentagem, pontos, barras de progresso, pré-visualizações de pastas
settings-kw-keyboard-layouts = escrever, idioma, teclado, disposição, escrita, teclados, layouts de teclado, inglês, alemão, espanhol, dinamarquês, norueguês, sueco, russo, ucraniano, árabe, hebraico
settings-kw-text = fonte, tipo de letra, tamanho, peso, negrito, espaçamento entre linhas, entrelinha, espaçamento entre palavras, contraste, alinhamento, justificar, parágrafos, recuo, hifenização, estilos do livro, css, tipografia, ignorar os do livro, manter do livro
settings-kw-page-layout = margens, barras, barra superior, barra inferior, cabeçalho, rodapé, linha de progresso, marcas de capítulo, barra de status, duas páginas, horizontal, paisagem, layout, estender o texto, encaixar mais uma linha
settings-kw-pages = números de página, página do livro, editora, páginas reais, numeração, notas de rodapé, notas finais, notas, páginas, caracteres, letras
settings-kw-tap-zones = toque, virar páginas, canhoto, metades, marcador, rtl, árabe, hebraico, direita para a esquerda, zonas de toque, áreas de toque, toques na página, toques laterais, virar páginas com toque, só deslizar, sem querer
settings-kw-highlights = sublinhar, riscar, destaques, cor, marca de leitura, marcador
settings-kw-text-files = txt, texto simples, readme, licença, pequenos
settings-kw-interface-font = fonte, interface, menus, inter, aspecto, idioma
settings-kw-server-settings = sincronização, bookorbit, koreader, crosspoint, servidor, kosync, posição, configurações do servidor, sincronização do progresso, amazon, um servidor, celular, e-reader
settings-kw-sync-server = sincronização, bookorbit, koreader, crosspoint, kosync, endereço, sessão, senha, dados, título, metadados
settings-kw-refresh = imagem residual, piscar, atualização, e-ink, atualização completa das páginas dos livros, atualização completa dos menus e da biblioteca
settings-kw-catalogs = opds, calibre, baixar livros
settings-kw-catalog-folder = downloads, onde os livros vão
settings-kw-calibre = calibre, dispositivo sem fio, enviar para o dispositivo, computador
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
about-not-connected = Sem conexão
# A size: “256 MB”.
about-mib = { $value } MB
about-memory-and-storage = Memória e armazenamento
about-free-memory = Memória livre
about-used-by-verso = Usada pelo aplicativo
about-free-storage = Espaço livre
# Free memory or storage, of all there is.
about-free-mb = { $free } de { $total } MB
about-free-mb-est = { $free } de { $total } MB (est.)
about-free-gb = { $free } de { $total } GB
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Processador, tudo
about-cpu-verso = Processador, aplicativo
# A switch: the numbers follow while the page is open.
about-keep-measuring = Continuar medindo
about-kw-interval = em tempo real, intervalo, frequência

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Melhor
letters-normal = Normal
# A row and a title: how the letters are drawn.
advanced-letters = Desenho das letras
advanced-note = Opções técnicas. Tudo funciona bem sem elas.
letters-fast = Rápido
letters-best-note = Letras como f e i se unem, como no papel. Os livros demoram mais para abrir.
letters-normal-note = Parece quase igual e abre mais rápido. Na dúvida, mantenha esta opção.
letters-fast-note = É o que abre mais rápido, mas o espaço entre as letras pode ficar irregular.
shaping-next-book = A partir do próximo livro aberto.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Pontuação suspensa
advanced-hanging-line = Vírgulas e pontos avançam um pouco na margem, para que a borda do texto pareça reta.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Automática
advanced-prelayout-charging = Ao carregar
# Books are never prepared ahead.
advanced-prelayout-off = Não
advanced-prepare-note = Os próximos livros abrem mais rápido. Gasta um pouco de bateria.
advanced-kw-prelayout = bateria, carregamento, preparar livros, cache, desempenho, preparação em segundo plano
general-ask-exit = Perguntar antes de sair
general-kw-exit = sair, fechar, encerrar, confirmar
# The hand that holds the device, or the side its panels open on.
hand-left = Esquerda
hand-right = Direita
hand-note = Os painéis abrem deste lado, e as áreas de toque também mudam.
hand-note-panels = Os painéis abrem deste lado.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Parar a loja Kindle
advanced-kindle-store-line = Libera um pouco de memória. A loja volta a funcionar depois de Sair.
# A heading over options for developers.
advanced-developer = Programador
advanced-kw-shaping = ligaduras, sistemas de escrita, fontes, freetype, harfbuzz, letras, letras unidas
advanced-kw-hanging = tipografia, margem
advanced-kw-confirm-exit = sair, fechar, ssh, confirmar antes de sair
advanced-kw-kindle-store = memória, ram, amazon, loja, serviços
advanced-kw-developer = depuração

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Equilibrado
dark-use = Usar o modo escuro
# The value of the row Dark mode.
dark-mode-on = Sim
dark-mode-off = Não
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
dark-cleaner = Mais limpa
dark-flashes = Piscadas no modo escuro
dark-flashes-note = “Menos” deixa mais sombras. “Mais limpa” pisca com mais frequência.
dark-kw-flashes = padrão do modo escuro, predefinição, imagem residual, sombras, menos piscadas, menos sombras, ghosting
dark-clear-search = Limpar a página no modo escuro
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Só a imagem
dark-chapter-tile = Piscar no início dos capítulos
dark-pictures-no-flash = Sem cintilação
dark-pictures-screen = Tela inteira
dark-pictures-search = Imagens e capas no modo escuro
dark-kw-use = noite
dark-kw-refresh = imagem residual, cintilação, atualização completa no modo escuro
dark-kw-pictures = cintilação, imagens
# A label: how the page is turned.
display-orientation = Orientação
display-auto-rotate-note = Mantém a orientação e permite girar 180 graus.
display-refresh-every-page = Todas as páginas
refresh-fast-turns = Virada rápida
refresh-clear-note = A tela de e-ink pode guardar sombras leves das páginas anteriores. Uma piscada rápida as remove.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = Nos livros, após este número de páginas
refresh-books-search = Limpar a página nos livros
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = Nas listas e menus, após este número de páginas
refresh-lists-search = Limpar a página nas listas e menus
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Nunca
refresh-swipe-tile = Deslizar em vez de piscar (experimental)
refresh-swipe-search = Deslizar em vez de piscar
refresh-every-pages =
    { $count ->
        [one] A cada página
       *[other] A cada { $count } páginas
    }
refresh-kw-swipe-flashes = deslizar em vez de piscar, animação, piscar, imagem residual, sombras, ghosting, atualização completa, sem piscar
refresh-kw-fast-turns = velocidade, rápido, folhear, virar, lento, imagem residual, piscar
display-page-animation = Animação ao virar a página
display-page-animation-note = A nova página entra deslizando.
advanced-sharper = Letras mais nítidas
advanced-sharper-note = Deixa algumas fontes mais nítidas e outras piores.
display-kw-hinting = nitidez, nítido, pixels, grade, glifos, hinting
display-kw-orientation = rodar, horizontal, vertical
display-kw-auto-rotate = sensor, orientação, vertical, horizontal, bloquear
display-kw-flash = imagem residual, cintilação, piscar, atualização completa, páginas dos livros, menus
display-kw-animation = animação, deslizar, virar página
interface-font-not-found = Não foi possível encontrar { $font }. Usando Inter.
interface-deep-blacks = Pretos mais intensos nas imagens
interface-deep-blacks-note = As capas e as imagens ficam menos acinzentadas.
interface-kw-deep-blacks = contraste, escuro, preto, cinza, desbotado, lavado, capas, quadrinhos, mangá, imagens
keyboard-kw-layout = teclado, disposição, idioma
keyboard-languages-note = É possível ativar vários. A tecla do globo alterna entre eles.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } mosaico
       *[other] { $count } mosaicos
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Toque em um mosaico para ver o que ele faz.
drawer-edit-drag = Arraste para mudar de lugar.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = Nas configurações rápidas, segure um mosaico para abrir as opções dele.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Colocar
drawer-edit-take-out = Tirar
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Sempre presente
drawer-edit-full = O máximo é 12. Tire um primeiro.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Fora do painel
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Liga e desliga o Wi-Fi.
drawer-about-bluetooth = Liga e desliga. Pareie dispositivos nas configurações do { $device }.
drawer-about-dark = Texto branco no preto. Capas e imagens não mudam.
drawer-about-rotate = Gira a tela para o lado ou de ponta-cabeça.
drawer-about-refresh = Pisca a tela uma vez para remover sombras.
drawer-about-transfer = Envia livros de um celular ou computador por Wi-Fi.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Desligado: só deslizar funciona na página.
drawer-about-exit = Volta às telas normais do { $device }.
drawer-about-settings = Abre todas as configurações.
drawer-about-sleep = Suspende o { $device }, como o botão liga/desliga.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Envia a página atual a outros dispositivos agora.
drawer-about-calibre = Conecta ao Calibre em um computador.
# When the page is turned.
drawer-about-animation = A nova página entra deslizando.
# When the screen is cleared.
drawer-about-slide-flash = Desliza a página em vez de piscar. Experimental.
drawer-about-deep-blacks = Deixa capas e imagens menos acinzentadas.
drawer-about-screenshot = Salva uma imagem da tela após 5 segundos.
drawer-about-report = Salva no { $device } um relatório de problema. Não envia nada.
# The model of the device.
drawer-about-about = Mostra o modelo, a memória e o espaço livre.
drawer-about-ssh = Para geeks: controlar o { $device } de um computador.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = Os dois botões de página trocam de função.
help-report = Relatar um problema
help-report-sends = Salva um relatório e mostra para onde enviá-lo
help-creating-report = Criando o relatório…
# Opens the user guide.
help-open-guide = Manual do usuário
help-guide-unread = Não foi possível ler o manual do usuário. Reinstale o aplicativo para recuperá-lo.
help-kw-guide = manual, guia, instruções
help-run-setup = Repetir a configuração inicial
help-setup-about = A mão que segura, a virada de páginas e os livros
help-gestures-line = O que fazer com o dedo em um livro
help-kw-setup = primeira utilização, boas-vindas
help-kw-report = criar relatório de problema, relatar, problema, erro, bug, registro, log, comentários, feedback, suporte
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Em pilha
library-preview-icon = Ícone
library-folders-about = Os livros nas subpastas também são encontrados. Ao desativar uma pasta, os livros dela ficam ocultos, mas a posição de leitura neles é mantida.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books }, oculta
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, em { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = Pasta do KOReader, { $books }
library-amazon-books = Livros da Amazon
library-amazon-books-line = Da loja Kindle. Abrem no leitor da Amazon
library-amazon-opening = Abrindo no leitor da Amazon…
library-amazon-failed = O leitor da Amazon não abriu o livro.
library-amazon-restart = Saia e abra o aplicativo de novo para abrir livros da Amazon.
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
library-kw-amazon-books = loja kindle, comprados, kindle unlimited, emprestados, drm, protegido, kindle store
library-text-files-line = Mostra livros .txt. Arquivos minúsculos e notas como README continuam ocultos.
library-kw-store-books = kobo, kepub, drm, protegido, oculto
library-kw-koreader = progresso, posições, koreader, importar, destaques, amazon
library-kw-amazon-import = progresso, posições, kindle, amazon, importar
library-reset-stats = Redefinir estatísticas de leitura
library-reset-stats-title = Redefinir todas as estatísticas de leitura?
library-reset-stats-message = O tempo de leitura, as páginas e as sessões de todos os livros serão apagados, junto com seus dias consecutivos e calendário. As datas de término e sua meta diária ficam. Esta ação não pode ser desfeita.
library-kw-reset-stats = estatísticas, tempo de leitura, dias consecutivos, limpar, apagar, zerar, recomeçar, redefinir estatísticas de leitura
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
catalog-none-note = Um catálogo é uma biblioteca na internet ou em casa. Adicione um para baixar os livros dele.
# A row; its value is a folder.
catalog-save-to = Salvar livros em
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Pasta com mais livros
# The same as a value, with less room.
catalog-folder-default-row = Pasta com mais livros
# The value when no folder has books yet.
catalog-folder-auto = Padrão integrado
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Tipo
# A catalog of another kind.
catalog-preset-other = Outro
catalog-name = Nome
catalog-name-and-password = Nome e senha
# The value of Name and password: the catalog needs none.
catalog-login-none = Nenhum
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Ainda sem endereço
catalog-address = Endereço
catalog-username = Nome de usuário
catalog-password = Senha
# In the empty field, when a password is saved.
catalog-password-keep = Deixe em branco para manter a senha salva
catalog-test-connection = Testar conexão
# The value of "Test the connection".
catalog-test-checking = Verificando…
# What the test found: the catalog answers.
catalog-test-works = Funciona
catalog-test-wifi-off = O Wi-Fi está desligado. Ligue-o e tente novamente.
catalog-test-login = Nome de usuário ou senha incorretos
catalog-test-forbidden = O servidor recusou este catálogo
catalog-test-not-a-catalog = Este endereço não é um catálogo OPDS
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = O catálogo não respondeu
catalog-no-answer-home = { $host }. Verifique se o computador está ligado e no mesmo Wi-Fi.
catalog-no-answer-web = { $host }. Esta rede pode não ter acesso à Internet.
catalog-check-login = { $host }. Verifique os dados de acesso em Configurações → Biblioteca → Catálogos.
catalog-test-unreachable = Não foi possível contatar o servidor neste endereço.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Não definido
# A button: takes the catalog off the list.
catalog-remove = Remover
catalog-remove-title = Remover catálogo?
catalog-remove-message = Remover “{ $name }”? Os livros baixados ficam na biblioteca. Esta ação não pode ser desfeita.
catalog-save-failed = Não foi possível salvar o catálogo
catalog-not-encrypted = Este catálogo não usa criptografia: outras pessoas na rede podem ler a senha.
catalog-kw-open = opds, calibre, livros online, baixar livros
catalog-kw-add = novo catálogo, opds
catalog-kw-save-to = pasta de downloads, onde os livros vão
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, tipo
catalog-kw-name = nome do catálogo
catalog-kw-address = url opds, endereço do servidor
catalog-kw-login = nome de usuário, senha
catalog-kw-test = verificar conexão
catalog-kw-remove = apagar catálogo
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Adicionar catálogo
# In place of the catalog’s list.
catalog-loading = Carregando…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = Pesquisar em { $name }
# The title of the page with what a search found.
catalog-search-for = “{ $words }”
catalog-truncated =
    { $limit ->
        [one] Mostrando a primeira { $limit } entrada; a lista continua no servidor
       *[other] Mostrando as primeiras { $limit } entradas; a lista continua no servidor
    }
catalog-search-failed = Não foi possível pesquisar neste catálogo
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Baixar
catalog-sample = Amostra
catalog-other-files = Outros arquivos
# Stops the download of a book.
catalog-book-stop = Parar
# What a catalog says about a book: each stands before its value.
catalog-about-series = Série
catalog-about-language = Idioma
catalog-about-subject = Assunto
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Arquivos
# Under a file’s format, before its size.
catalog-file-best = Melhor para ler
# Little room: not longer than the English.
catalog-file-amazon = Leitor da Amazon também
catalog-file-sample = Primeiros capítulos
catalog-file-sample-line = Uma amostra, { $format }
catalog-not-available = Não disponível no { -app-name }
catalog-book-gone = Este livro não está mais na biblioteca
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = Na biblioteca
catalog-row-downloading = Baixando, { $percent }%
# The download failed.
catalog-row-failed = Falhou
# The download hasn’t started.
catalog-state-waiting = Aguardando
catalog-state-finishing = Concluindo…
catalog-sheet-error = { $error }
catalog-err-login = Nome de usuário ou senha incorretos
catalog-err-wifi-off = Ative o Wi-Fi para baixar este livro
catalog-err-not-connected = Conectando ao Wi-Fi…
catalog-err-no-connection = Não foi possível conectar ao Wi-Fi
catalog-err-unreachable = Não foi possível acessar o catálogo
catalog-err-timeout = O catálogo demorou demais para responder
catalog-err-busy = O catálogo está ocupado. Tente novamente mais tarde
catalog-err-status = O servidor respondeu com o código { $code }
catalog-err-forbidden = O servidor recusou este download
catalog-err-not-found = Este livro não está mais no catálogo
catalog-err-too-large = Este livro é grande demais para baixar
catalog-err-space = Espaço insuficiente em { $device }
catalog-err-live-edited = Os dados ao vivo mudaram. Tente baixar novamente
catalog-err-unsupported = O { -app-name } não lê este formato
catalog-err-unknown-catalog = Este catálogo não está mais salvo
catalog-err-disk = Não foi possível salvar o livro
catalog-web-invalid = Verifique o nome, o endereço e o acesso e tente novamente.
catalog-web-not-found = Este catálogo não está mais salvo
catalog-web-save-failed = Não foi possível salvar o catálogo.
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
home-reset-stats = Redefinir estatísticas
home-reset-stats-note = Apaga todo o tempo de leitura e os dias consecutivos. Pergunta antes.
covers-folder-previews = Pré-visualizações de pastas
covers-stretch = Esticar as capas para preencher a moldura
covers-series-badges = Números das séries nas capas
covers-kw-previews = miniaturas
covers-kw-stretch = proporções, margens, contornos, ajuste
covers-kw-series = distintivos
covers-format-tags = Formatos nos livros
covers-kw-formats = pdf, epub, cbz, fb2, tipo de arquivo, extensão, distintivos
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Pilhas
covers-value-latest = Último lido
covers-value-icons = Ícones
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Aparência das pastas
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
covers-stretch-tile = Esticar para preencher
# A heading: how far a book is read, under its cover.
covers-progress = Progresso
# A solid line, or dots.
covers-bar-line = Linha
covers-bar-dots = Pontos
# A switch: the line is longer for longer books.
covers-bar-longer = Mais longa em livros longos
progress-style-search = Estilo da barra de progresso
progress-length = A barra varia com a extensão do livro
progress-kw-style = leitura, porcentagem, pontos, estilo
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
zones-back = Toque para a página anterior
zones-side = Faixa estreita
zones-half = Metade da página
zones-swipes-note = Deslizar sempre funciona.
# Under the choice Off of Tapping the page.
zones-off-note = Só funciona deslizar. Para o lado vira a página, para cima abre o menu e para baixo abre as configurações rápidas. Os links ainda abrem com um toque.
zones-kw-label = toque, virar páginas, canhoto
zones-kw-corner = remover marcador, marcador, tocar no canto superior direito
zones-kw-word-mark = marca de leitura, toque duplo, tocar duas vezes, onde parei, tocar duas vezes em uma palavra, marcar a posição, tocar duas vezes em uma palavra para marcar a posição
zones-kw-rtl = rtl, árabe, hebraico, direita para a esquerda, sentido, inverter o sentido da mudança de página em livros da direita para a esquerda
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Recuar
tap-zone-menu = Menu
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Páginas da tela
pages-book = Páginas do livro
pages-numbers = Números de página
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = Para Índice, Notas e Pesquisa. O número na parte inferior da página é definido em “Página”.
pages-notes-out-search = Não contar as notas no progresso
pages-notes-skip-search = Pular as notas ao virar páginas
# How many letters make one page.
pages-letters = Letras por página
pages-letters-label = Se o livro não tiver números de página
pages-notes-label = Notas no fim de um livro
pages-notes-out = Não contar no progresso
pages-notes-skip = Pular ao virar páginas
pages-kw-chars = geradas, caracteres, página do livro, páginas fixas, caracteres por página, letras por página
pages-kw-hide-notes = notas de rodapé, notas finais, ocultas, não linear, porcentagem
pages-kw-skip-hidden = notas de rodapé, notas finais, notas, não linear, virar páginas
reading-swap-buttons = Inverter botões de página
reading-swap-buttons-note = Cada botão passa a virar a página no sentido oposto.
reading-double-tap = Tocar duas vezes para virar a página
reading-double-tap-note = Toque duas vezes na parte de trás ou na lateral do Kindle para avançar para a página seguinte.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Virar páginas
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Sim
# They do nothing.
tap-turns-off = Não
reading-fast-turns-line = As páginas aparecem sem nitidez ao folhear rápido e depois ficam nítidas.
reading-rtl-turns = Livros da direita para a esquerda viram ao contrário
reading-koreader = Verificar o progresso de leitura no KOReader
reading-kw-swap = inverter, teclas
reading-kw-double-tap = toque, parte de trás, moldura, gesto, página seguinte
reading-kw-koreader = sincronizar, posição, koreader, sincronização do progresso, verificar
highlights-kw-style = sublinhar, riscar
highlights-kw-colour = cor
# A heading over the style and the colour of new highlights.
highlights-new = Novos destaques
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Destacar
highlights-style-search = Estilo dos novos destaques
highlights-colour-search = Cor dos novos destaques
# A heading over the marks a tap makes.
highlights-marks = Marcas
highlights-reading-mark = Tocar duas vezes em uma palavra marca a posição
highlights-corner = Tocar no canto superior adiciona um marcador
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
sleep-show-search = Conteúdo da tela de suspensão
# A heading in Settings, Screen.
sleep-heading = Em suspensão
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Capa
sleep-cover-search = Capa na suspensão
sleep-pictures-search = Imagens de suspensão
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Capa em um livro, imagens fora dele
# A tile and a value: all of the cover shows.
sleep-size-whole = Inteira
# The same for a picture.
sleep-picture-whole = Inteira
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Laterais pretas
sleep-sides-white = Laterais brancas
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Inteira, laterais pretas
sleep-cover-value-white = Inteira, laterais brancas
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
sleep-pictures-where = Coloque imagens em verso/sleep por USB ou pela transferência por Wi-Fi.
sleep-pictures-count =
    { $ready ->
        [0] Ainda não há imagens, por isso a capa do livro é mostrada. Coloque arquivos PNG ou JPEG em verso/sleep por USB ou pela transferência por Wi-Fi.
        [one] { $ready } imagem. Coloque mais em verso/sleep por USB ou pela transferência por Wi-Fi.
       *[other] { $ready } imagens. Coloque mais em verso/sleep por USB ou pela transferência por Wi-Fi.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Ainda não há imagens, por isso a capa do livro é mostrada. Ignoradas: { $skipped }. Coloque arquivos PNG ou JPEG em verso/sleep por USB ou pela transferência por Wi-Fi.
        [one] { $ready } imagem. Ignoradas: { $skipped }. Coloque mais em verso/sleep por USB ou pela transferência por Wi-Fi.
       *[other] { $ready } imagens. Ignoradas: { $skipped }. Coloque mais em verso/sleep por USB ou pela transferência por Wi-Fi.
    }
sleep-kw-cover = tela de suspensão, proteção de tela, protetor de tela, papel de parede, capa, preencher, recortar, faixas, laterais, branco, preto
sleep-kw-pictures = tela de suspensão, proteção de tela, protetor de tela, papel de parede, foto, imagem, aleatório, embaralhar, ordem, selecionada, fixa, única, ajustar, fundo, transparente
sleep-cover-fill-search = Capa preenchendo a tela de suspensão
sleep-cover-background-search = Fundo da capa na tela de suspensão
sleep-order-search = Ordem das imagens de suspensão
# A row: the one picture that shows.
sleep-picture = Imagem
sleep-fit-search = Ajuste da imagem de suspensão
sleep-background-search = Fundo da imagem de suspensão
sleep-kw-show = tela de suspensão, proteção de tela, papel de parede, capa, imagens
sleep-kw-cover-fill = proteção de tela, recortar, ampliar, escala, faixas, ajustar
sleep-kw-cover-background = proteção de tela, branco, preto, faixas
sleep-kw-order = proteção de tela, baralhar, aleatório, única, fixa, uma
sleep-kw-fit = proteção de tela, recortar, escala
sleep-kw-background = proteção de tela, transparente, sobreposição, branco, preto

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = { $time } até o fim do capítulo
sleep-line-book-time = { $time } até o fim do livro
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Última página do capítulo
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
sleep-line = Linha abaixo da capa
sleep-line-show = Mostrar
sleep-line-show-search = Mostrar a linha abaixo da capa
# The value of the row Line under the cover: there is no line.
sleep-line-off = Não
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = No capítulo
sleep-line-book = No livro
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Linha de progresso
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Tempo restante
sleep-line-pages-left = Páginas restantes
sleep-line-title = Título
sleep-line-percent = Porcentagem
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Nenhuma
sleep-line-progress-chapter = Capítulo
sleep-line-progress-book = Livro
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = tempo restante
sleep-line-summary-pages = páginas restantes
sleep-line-summary-title = título
sleep-line-summary-percent = porcentagem
sleep-line-summary-progress = progresso
# The line under the cover of a finished book.
sleep-line-finished = Lido
sleep-kw-line = suspensão, tela de suspensão, proteção de tela, progresso, barra, tempo restante, minutos, porcentagem, páginas, capítulo, título

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = O Google Tradutor está ativo. A chave do DeepL ({ $tier }) fica salva caso volte a mudar de serviço.
translate-note-deepl-with-key = Está sendo usada a chave da API do DeepL ({ $tier }) que você salvou. Para idiomas não suportados pelo DeepL, é usado o Google Tradutor.
# A row and a title; its value is Google or DeepL.
translate-title-with = Traduzir com
translate-note-key = O Google funciona na hora. O DeepL precisa de uma chave gratuita do site dele.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Digitar a chave
translate-change-the-key = Alterar a chave
translate-remove-the-key = Remover a chave
translate-send-key = Enviar por Wi-Fi
translate-send-key-search = Enviar a chave do DeepL por Wi-Fi
translate-deepl-key = Chave da API do DeepL
translate-key-saved = Chave da API do DeepL salva
translate-enter-api-key = Digite uma chave da API
# A heading over Google and DeepL.
translate-provider = Serviço
translate-provider-search = Serviço de tradução
translate-remove-key-search = Remover chave do DeepL
translate-key-removed = Chave da API do DeepL removida
translate-kw-provider = deepl, google
translate-kw-key = token
translate-kw-transfer = colar, chave
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } disponível
# A button: opens the question about the update.
updates-button = Atualizar
# The top of Updates: the version that is ready, and the line under it.
updates-ready = { -app-name } { $version } disponível
updates-size-and-date = { $size }, de { $date }.
updates-file-ready = Pronta para instalar de um arquivo neste { $device }.
updates-file-waiting = Já neste { $device }, aguardando mais arquivos.
updates-you-skipped = Versão ignorada.
updates-you-have = Versão instalada: { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Versão instalada: uma compilação de desenvolvimento da { $version }.
# In place of a version that is ready.
updates-up-to-date = Atualizado
# A row: what changed in every version.
updates-all-changes = Todas as alterações
# A button: this version isn’t offered again.
updates-skip = Ignorar esta
updates-refused-older = O arquivo { $name } é para uma versão anterior do { -app-name }.
updates-refused-not-release = O arquivo { $name } não é um ZIP de uma versão 0.6.0 ou posterior do { -app-name }.
updates-refused-needs-newer = O arquivo { $name } precisa de uma versão mais recente do { -app-name }.
updates-refused-not-ours = O arquivo { $name } não é uma versão oficial deste aplicativo e foi ignorado.
updates-refused-damaged = O arquivo { $name } está danificado.
updates-dev-on = Modo de programador ativado
updates-dev-off = Modo de programador desativado
updates-dev-off-restart = Modo de programador desativado. Reinicie { $device } para voltar a permitir a suspensão.
updates-install-search = Instalar atualização
# A row; its value is the version’s number.
updates-version = Versão
# A row and a heading.
updates-check = Procurar atualizações
# A button.
updates-check-now = Procurar agora
updates-checked = Verificado: { $when }
# A row and a title.
updates-whats-new = Novidades
updates-auto-off = Desativada. O { -app-name } só procura atualizações quando você solicitar.
updates-auto-dev = Desativada em instalações de desenvolvimento.
# Under updates-auto-check.
updates-auto-when = Quando o aplicativo abre ou sai da suspensão com o Wi-Fi ligado
updates-auto-check = Procurar automaticamente
updates-auto-check-search = Procurar atualizações automaticamente
updates-go-back = Voltar à versão { $version }
updates-kw-version = informações, compilação
updates-kw-check = atualizar, nova versão
updates-kw-whats-new = notas da versão, alterações
updates-kw-go-back = reverter, restaurar, versão anterior
# Under Wi-Fi, while it changes.
wifi-note-turning-on = Ligando…
wifi-note-turning-off = Desligando…
wifi-note-checking = Verificando o Wi-Fi…
wifi-note-on-ssh = Ligado. Desligar o Wi-Fi também para o SSH.
wifi-note-unknown = Não foi possível ler o estado do Wi-Fi. Abra as Configurações novamente para tentar outra vez.
wifi-auto-label = Wi-Fi automático
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Sim
# A tile, and the value of the row Wi-Fi.
wifi-off = Não
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Automático
wifi-off-about = Fica desligado até ser ligado de novo.
wifi-on-about = Fica ligado.
wifi-automatic-about = Só liga quando algo precisa dele. Economiza bateria.
wifi-note-until-sleep = Ligado até o { $device } entrar em suspensão; depois, Automático.
wifi-transfer = Transferência por Wi-Fi
transfer-ask-code = Pedir um código
transfer-ask-code-note = Sem código, qualquer pessoa neste Wi-Fi pode enviar livros e ver os que estão aqui
wifi-kw-wifi = sem fio, rede, internet
wifi-kw-auto = sem fio, rede, wi-fi automático, wifi
wifi-kw-transfer = carregar, upload, enviar, computador, celular, navegador, pedir um código
wifi-kw-code = pedir um código, código, pin, senha, parear, pareamento, emparelhamento, login, entrar
wifi-kw-ssh = terminal, remoto, programadores, servidor SSH
# Under SSH, while it changes.
ssh-note-starting = Iniciando…
ssh-note-stopping = Parando…
ssh-note-off = Para geeks: controlar o { $device } de um computador.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    ou root@{ $ip }. O SSH continua ativo depois de fechar o { -app-name }. Desligue-o para poupar bateria.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    O SSH continua ativo depois de fechar o { -app-name }. Desligue-o para poupar bateria.
ssh-note-waiting-wifi = Ligado. Aguardando conexão Wi-Fi…
ssh-note-no-wifi-connection = Ligado, mas o Wi-Fi ainda não se conectou. Verifique a rede nas configurações de { $device }.
ssh-note-no-network = Ligado, mas sem rede. Ligue o Wi-Fi para estabelecer conexão.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Automático
sync-dir-manual = Manual
# A choice: another server than the ones named.
sync-preset-another = Outro
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Não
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
sync-note-wrong-login = Nome de usuário ou senha incorretos. A sincronização automática fica em pausa até alterar os dados de acesso.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Sincronizado: { $when }
sync-note-unreachable = Não foi possível contatar o servidor. Última tentativa: { $when }.
sync-note-error = { $error }. Última tentativa: { $when }.
sync-note-idle = Envia as posições ainda não enviadas e consulta o progresso do livro aberto.
# A button.
sync-now = Sincronizar agora
sync-server-label = Sincronização com servidor
sync-off-note = Retome a leitura onde ficou em um celular, em um leitor Web ou em outro leitor de livros digitais através de um servidor de sincronização BookOrbit ou KOReader.
sync-amazon = Sincronizar com o leitor da Amazon
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Manter a mesma posição
sync-amazon-row = Leitor da Amazon
sync-amazon-line = Mantém a mesma página nos dois.
sync-koreader-line = Se o livro foi lido por último lá, pergunta se deve ir para aquela página.
sync-devices-line = Continuar da mesma página neles. Requer uma conta.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Sincronização
sync-when = Quando
sync-when-search = Quando sincronizar
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = ao abrir
sync-when-waking = ao despertar
sync-when-closing = ao fechar
sync-kw-when = sincronização, opções de sincronização, automático, manual, abrir, despertar, suspensão, intervalo, wi-fi, bateria
# The tiles of the panel When.
sync-get-label = Receber a posição mais recente
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = Ao abrir um livro
sync-get-wake = Ao despertar
# A heading: when the place is sent to the server.
sync-send-label = Enviar a posição
sync-send-closing = Ao fechar um livro ou suspender
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = Também durante a leitura
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Não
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
sync-kw-what = sincronização, destaques, notas, título, autor, dados, metadados
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Posição
sync-send-value-highlights = destaques
sync-send-value-details = título
sync-send-highlights-tile = Destaques e notas
sync-send-details-tile = Título e autor
sync-send-only-place = Este servidor só recebe a posição.
sync-send-with-place = São enviados junto com a posição.
sync-send-not-encrypted = Este servidor não usa criptografia: outras pessoas na rede podem ler os dados.
sync-same-book = Como reconhecer o mesmo livro
sync-kw-match = sincronização, correspondência, nome do arquivo, conteúdo, documento, binário, calibre, identificar livros por
# How the same book is recognised on two devices.
sync-match-contents = Pelo conteúdo do arquivo
sync-match-filename = Pelo nome do arquivo
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Importar uma vez
sync-from-koreader = Do KOReader
sync-from-koreader-line = Copia a última página de cada livro e os destaques
sync-from-amazon = Do leitor da Amazon
sync-from-amazon-line = Copia a última página de cada livro
sync-kw-amazon = sincronização, posição, progresso, kindle, amazon, sincronização do progresso
sync-kw-sync = sincronização, posição, bookorbit, koreader, crosspoint, readest, servidor, sincronização do progresso
sync-kw-send = sincronização, posição, automático, manual, enviar
sync-kw-actions = consultar, enviar
sync-koreader-note = Servidor público do KOReader. Crie primeiro uma conta no KOReader.
sync-bookorbit-note = Use os dados de acesso de “Configurações → KOReader” no BookOrbit.
sync-crosspoint-library-note = Crie primeiro uma conta no aplicativo CrossPoint Sync ou no respectivo site. Por padrão, o aplicativo oculta os livros sem título ou nome de arquivo.
# Rows and fields for the login to the server.
sync-username = Nome de usuário
sync-password = Senha
sync-test-the-connection = Testar conexão
# The value of Test the connection.
sync-test-running = Testando…
sync-test-works = Funciona
sync-enter-password = Digite uma senha
sync-server-search = Servidor de sincronização
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Servidor
# In place of an address or a login that isn’t typed yet.
sync-not-set = Não configurado
sync-address = Endereço
sync-address-search = Endereço do servidor de sincronização
sync-login = Nome de usuário e senha
sync-name-and-password = Nome e senha
sync-password-missing = Falta a senha
sync-test-unreachable = Não foi possível contatar o servidor.
sync-test-error = { $error }.
sync-test-bookorbit-login = Nome de usuário ou senha incorretos. Use os dados de acesso de “Configurações → KOReader” no BookOrbit, não os da sua conta BookOrbit.
sync-server-kw-preset = bookorbit, koreader, crosspoint, readest, kosync
sync-server-kw-address = servidor, url
sync-server-kw-login = início de sessão, conta, nome de usuário
sync-server-kw-test = verificar, dados de acesso
sync-readest-note = Sincroniza apenas as posições de leitura de arquivos EPUB. O Readest aplica cada posição na próxima vez que o livro for aberto.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Iniciar sessão com o Readest
sync-readest-sign-in-again = Iniciar sessão novamente
sync-readest-account = Sessão iniciada como { $username }
sync-readest-getting-code = Obtendo um código…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Leia o código QR ou abra { $link } e digite este código:
sync-readest-waiting = Aguardando aprovação…
sync-readest-sign-out = Encerrar sessão
sync-readest-signing-out = Encerrando a sessão…
sync-readest-sign-out-anyway = Encerrar sessão mesmo assim
sync-readest-signed-out = O Readest encerrou a sessão no dispositivo { $device }
sync-readest-note-signed-out = O Readest encerrou a sessão no dispositivo { $device }. A sincronização automática será retomada quando você entrar novamente.
sync-readest-err-expired = O código de início de sessão expirou
sync-readest-err-refused = O Readest recusou o início de sessão
sync-readest-err-network = Não foi possível contatar o Readest: { $error }
sync-readest-err-status = O Readest respondeu com o código { $code }
sync-readest-err-unreadable = Não foi possível ler a resposta do Readest
sync-readest-err-storage = Não foi possível guardar os dados de acesso ao Readest
sync-readest-err-key-id = O identificador da chave guardada do Readest não é válido
sync-send-details = Enviar dados dos livros
sync-server-kw-details = sincronização, metadados, título, autor, nome do arquivo
sync-send-highlights = Enviar destaques
sync-send-highlights-readest-note = As notas, as cores e as alterações não são transferidas.
sync-send-highlights-unsupported = O servidor não aceita destaques.
sync-server-kw-highlights = sincronização, destaques, notas, trechos
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Nunca
sync-opt-always = Sempre
sync-opt-check-open = Consultar ao abrir um livro
sync-opt-check-wake = Consultar quando { $device } sair da suspensão
sync-opt-send-reading = Enviar durante a leitura
sync-opt-turn-wifi = Ligar o Wi-Fi para sincronizar
sync-opt-wifi-manual-note-place = Só usado com o Wi-Fi automático (Configurações → Geral → Wi-Fi).
sync-opt-kw-check-open = sincronização, consultar, abrir, livro
sync-opt-kw-check-wake = sincronização, consultar, despertar, suspensão
sync-opt-kw-send-every = sincronização, enviar, intervalo, leitura, minutos
sync-opt-kw-wifi = sincronização, sem fio, bateria
sync-opt-match-note = Use a mesma opção que nos outros dispositivos.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Não foi possível ler as configurações das pastas de dicionários. Só será pesquisada a pasta do { -app-name }. { $error }
dicts-warn-folder-absent = { $folder } não está disponível.
dicts-warn-folder-limit = A pasta { $folder } tem arquivos demais. Alguns dicionários podem não aparecer.
dicts-warn-sets-not-added = Não foi possível adicionar os novos dicionários aos conjuntos. { $error }
dicts-warn-prefs-unreadable = Não foi possível ler as preferências dos dicionários. Todos ficam ativos, pela ordem em que foram encontrados. Qualquer alteração a um dicionário substitui as preferências salvas. { $error }
dicts-err-forget-found = Só é possível esquecer um dicionário ausente. Primeiro, toque em Procurar de novo, em Pastas.
dicts-err-delete-failed = Não foi possível apagar o dicionário. { $error }
dicts-err-delete-missing = Este dicionário não está mais instalado.
dicts-err-delete-not-native = Aqui só é possível apagar dicionários da pasta do { -app-name }.
dicts-err-delete-read-detail = Não foi possível ler os dicionários instalados.
dicts-err-delete-stopped = O serviço de dicionários parou. Tente novamente.
dicts-err-prefs-reread = Foi possível voltar a ler as preferências dos dicionários, por isso nada foi alterado. Faça a alteração novamente.
dicts-err-prefs-too-big = As preferências dos dicionários excedem o limite de 1 MiB. Remova conjuntos não utilizados ou esqueça dicionários ausentes.
dicts-assigned-to = Atribuído a { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Integrado
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Sim
dicts-dictionary-off = Não
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Tamanho do texto
# A button.
dicts-delete = Apagar
dicts-delete-dictionary-message = Apagar “{ $name }”? Os arquivos serão apagados da pasta de dicionários do { -app-name } e o dicionário será esquecido em todos os conjuntos. Esta ação não pode ser desfeita.
dicts-delete-dictionary-title = Apagar dicionário
dicts-delete-set-message = Apagar “{ $name }”? Serão removidos a ordem dos dicionários, os estados de ativação e os idiomas do conjunto. Os livros que o usavam passam a usar o conjunto do respectivo idioma ou o conjunto Padrão.
dicts-delete-set-title = Apagar conjunto
dicts-deleting = Apagando…
dicts-details = Detalhes
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Onde está
dicts-details-file-in-folder = O arquivo { $file }, na pasta { $folder }.
# A label; the reason is under it.
dicts-details-not-read = Não foi possível ler
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = As palavras deste idioma ficam sem formas de base até que seja possível ler o arquivo. Procurar de novo, em Pastas, faz outra tentativa.
dicts-details-from-get-more = Baixado em Obter mais
# The page of a language’s word forms.
dicts-details-forms-from = De onde vêm
dicts-details-hunspell = O dicionário Hunspell { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Arquivos na pasta hunspell
# A label over files that aren’t used.
dicts-details-unused = Não usados
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Este idioma já tem suas próprias formas das palavras.
dicts-details-unused-first = { $files }. Só o primeiro por ordem de nome é usado.
dicts-edit-language-codes = Editar códigos de idioma
dicts-editor-languages-placeholder = Códigos de idioma
dicts-enter-set-name = Digite um nome para o conjunto
# A row and a title.
dicts-folders = Pastas
dicts-hint-new = Nos novos conjuntos, todos os dicionários começam desativados. Ative-os pela ordem em que devem ser consultados.
dicts-invalid-language-tag = Código de idioma inválido
# A label; the languages are beside it.
dicts-languages = Idiomas
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Requer preparação
dicts-not-read = Erro de leitura
# A dictionary whose files aren’t there any more.
dicts-missing = Ausente
dicts-missing-details = Este dicionário não está mais no armazenamento. Sua posição e o estado de ativação são mantidos em todos os conjuntos até você esquecê-lo.
# A button: a new set of dictionaries.
dicts-new-set = Novo conjunto
dicts-not-installed = Não instalado
dicts-note-checking = Verificando os dicionários…
dicts-note-empty-set = Não foram encontrados dicionários. Adicione uma pasta ou copie arquivos StarDict para a pasta de dicionários do { -app-name }.
dicts-wordforms-note = Segure “fui”, e o dicionário encontra “ir”.
dicts-problems-title = Problemas com os dicionários
dicts-retry-reading = Tentar ler novamente
dicts-save-prefs-error = Não foi possível salvar as preferências dos dicionários: { $error }
# The name of the set for every language without its own.
dicts-set-default = Padrão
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
dicts-from-get-more = Baixado em Obter mais.
dicts-in-folder = Em { $folder }.
dicts-delete-pack-message = Apagar “{ $name }”? É possível baixá-lo novamente em Obter mais.
dicts-missing-note = Ausente. Os arquivos dele não estão mais lá.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Mover para cima
dicts-move-down = Mover para baixo
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Esquecer
dicts-cannot-move = Não foi possível mover este dicionário. Toque em Procurar de novo, em Pastas, e tente novamente.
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
dicts-sets-note = Cada conjunto tem seus próprios dicionários e a ordem deles.
dicts-new-set-search = Novo conjunto de dicionários
dicts-languages-note = Os livros nestes idiomas usam este conjunto. Cada idioma tem um só conjunto: ativá-lo aqui o retira do outro.
dicts-kw-get-more = obter dicionários, baixar, instalar, wiktionary, wikcionário, sinônimos
dicts-kw-lookup-size = cartão de consulta, cartão pequeno, tamanho da fonte, tamanho da letra, automático, pop-up
dicts-kw-sets = conjuntos de dicionários, idiomas, ordem, atribuir
dicts-kw-wordforms = hunspell, formas de base, radicais, flexão, conjugação, russo
dicts-kw-folders = stardict, procurar de novo, atualizar, verificar, koreader, arquivos
dicts-title-new-set = Novo conjunto
dicts-title-set = Conjunto de dicionários
dicts-title-set-languages = Idiomas do conjunto
dicts-unavailable = Esse dicionário não está mais disponível
dicts-unreadable-tap = Não foi possível ler · Toque para ver os detalhes
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Formas das palavras
dicts-wordforms-builtin-detail = Integradas no { -app-name }.
dicts-wordforms-details-title = Formas das palavras: { $language }
dicts-wordforms-unsupported-note = O dicionário Hunspell { $dictionary } usa a codificação { $encoding }, que o aplicativo não consegue ler, por isso as palavras deste idioma ficam sem formas de base. Instale uma cópia em UTF-8 e toque em Procurar de novo, em Pastas.
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } requer atenção
       *[other] { $count } requerem atenção
    }
# The value of the row Word forms.
dicts-wordforms-none = Nenhuma instalada
dicts-wordforms-not-installed-note = Não instaladas. Quando uma versão oferecer as formas das palavras deste idioma, elas estarão em Configurações → Geral → Atualizações → Transferências.
dicts-wordforms-offer-sub = Não instaladas · Transferência de { $size }
dicts-wordforms-russian-available = Russo disponível
dicts-wordforms-unsupported-sub = Codificação { $encoding } não suportada · use uma cópia em UTF-8
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Destacar
lookup-action-note = Nota
lookup-action-search = Pesquisar
lookup-action-select-more = Selecionar mais
# A button on the bar over a book: opens the search.
lookup-bar-search = Pesquisar
lookup-base-forms-of =
    { $count ->
        [one] Forma de base de “{ $query }”
       *[other] Formas de base de “{ $query }”
    }
lookup-char-count =
    { $count ->
        [one] { $count } caractere
       *[other] { $count } caracteres
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Selecionado
lookup-choice-this-book = Este livro
lookup-choose-language = Escolher idioma
# While an online lookup waits.
lookup-connecting-wifi = Conectando ao Wi-Fi…
# A button: gets a dictionary.
lookup-download = Baixar
lookup-download-size = Baixar ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } entrada
       *[other] { $count } entradas
    }
lookup-forms-hint = As formas das palavras em russo permitem encontrar, por exemplo, a forma de base читать a partir de читала.
lookup-incomplete = Consulta incompleta: não foi possível ler alguns dicionários. Abra Dicionários para ver os detalhes.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count =
    { $count ->
        [one] Encontrado: { $count }
       *[other] Encontrados: { $count }
    }
lookup-layout-error = Não foi possível compor este texto: { $error }
lookup-looking-up = Consultando…
lookup-entry-no-text = Esta entrada não tem uma definição de texto em um formato suportado.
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
lookup-miss-long-hint = Tente outro conjunto de dicionários.
lookup-msg-disabled = Todos os dicionários estão desativados. Abra Dicionários para ativar um.
lookup-msg-none-found = Não foram encontrados dicionários. Baixe um em Configurações → Leitura → Dicionários → Obter mais. Ou copie um dicionário StarDict para a pasta de dicionários do aplicativo e toque em Procurar de novo, em Pastas, nessa mesma página.
lookup-nothing-here = Nada aqui
lookup-parts-of = Partes de “{ $query }”
lookup-picker-choose-set = Escolher um conjunto para este livro
lookup-picker-no-languages = Sem idiomas atribuídos
lookup-provider-deepl-api-key = Com sua chave da API
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = O DeepL não traduz a partir de { $language }, por isso é usado o Google Tradutor
lookup-provider-deepl-no-into = O DeepL não traduz para { $language }, por isso é usado o Google Tradutor
lookup-provider-google = Google Tradutor
lookup-provider-google-sub = Não requer configuração
lookup-read-error = Não foi possível ler esta entrada. Abra Dicionários para ver os detalhes ou escolha outro resultado.
lookup-save-prefs-error = Não foi possível salvar as preferências dos dicionários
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
lookup-translate-detect-auto = Detectar automaticamente
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · O DeepL não traduz a partir de { $language }
lookup-translate-fallback-into = { $service } · O DeepL não traduz para { $language }
lookup-translate-fallback-no-key = { $service } · Não há nenhuma chave do DeepL salva
lookup-translate-into-which = Para qual idioma você quer traduzir?
# In place of the translation.
lookup-translate-waiting = Traduzindo…
lookup-wifi-off = O Wi-Fi está desligado.
lookup-wifi-off-hint = A Wikipédia e a tradução precisam dele. Os dicionários funcionam sem ele.
lookup-wifi-on = Ligar o Wi-Fi
lookup-wiki-empty-article = Este artigo não tem texto para apresentar.
lookup-wiki-nothing-hint = Toque no lápis para mudar as palavras ou escolha outro idioma.
lookup-wiki-opening = Abrindo “{ $title }”…
# A heading over more articles.
lookup-wiki-other-matches = Outras correspondências
lookup-wiki-redirected = Redirecionado de “{ $from }”
lookup-wiki-result-count =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
lookup-wiki-searching = Pesquisando na Wikipédia em { $language }…
online-err-busy = Foram enviados pedidos demais a partir desta rede. Aguarde um minuto e tente novamente.
online-err-choose-another-language = Escolha outro idioma.
online-err-connecting = Tente novamente em instantes.
online-err-no-article = O artigo pode ter sido movido ou apagado.
online-err-no-connection = Verifique se há uma rede salva ao alcance e tente novamente.
online-err-query-too-long = Consulte poucas palavras de cada vez.
online-err-quota = Você atingiu o limite mensal de caracteres. Mude para o Google Tradutor nas Configurações ou tente novamente mais tarde.
online-err-refused = O serviço respondeu “{ $code }”. Tente novamente mais tarde.
online-err-status = O serviço respondeu com o erro { $code }. Tente novamente mais tarde.
online-err-text-too-long = Selecione até 4 000 caracteres de cada vez.
online-err-timeout = A conexão pode estar lenta.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = O serviço { $service } está ocupado
online-err-title-connecting = A conexão ao Wi-Fi ainda está em andamento
online-err-title-language = O serviço { $service } não tem este idioma
online-err-title-no-article = Não foi encontrado nenhum artigo
online-err-title-no-connection = Não foi possível conectar ao Wi-Fi
online-err-title-problem = Ocorreu um problema no serviço { $service }
online-err-title-query-too-long = Texto longo demais para consultar
online-err-title-quota = Limite do serviço { $service } excedido
online-err-title-same-language = Os dois idiomas são iguais
online-err-title-text-too-long = Texto longo demais para traduzir
online-err-title-timeout = O serviço { $service } demorou demais para responder
online-err-title-tls = Não foi possível estabelecer uma conexão segura
online-err-title-unauthorized = O serviço { $service } rejeitou a chave da API
online-err-title-unreachable = Não foi possível contatar { $service }
online-err-title-wifi-off = O Wi-Fi está desligado
online-err-tls = Verifique se a data e a hora de { $device } estão certas e tente novamente.
online-err-too-large = A resposta é grande demais para ser exibida.
online-err-unauthorized-place = Verifique a chave da API do DeepL em Configurações → Leitura → Dicionários → Traduzir com, ou cole-a na página da transferência por Wi-Fi.
online-err-unreachable = Esta rede pode não ter acesso à Internet.
online-err-unreadable = Não foi possível ler a resposta.
online-err-wifi-off-turn-on = Ligue-o nas configurações rápidas ou nas configurações do { $device } e tente novamente.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Virar páginas
setup-page-books = Livros
setup-page-readers = De outros leitores
setup-page-ready = Tudo a postos
setup-page-count = { $current } de { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Voltar
setup-next = Seguinte
setup-skip-setup = Pular configuração
# Where "Skip setup" doesn’t fit.
setup-skip = Pular
setup-start = Começar
setup-welcome-title = Boas-vindas ao { -app-name }
setup-welcome-subtitle = Escolha algumas opções antes de começar. Você pode alterá-las mais tarde nas Configurações.
setup-hand-question = Qual mão segura o { $device }?
setup-hand-note = Os menus e botões abrem desse lado, ao alcance do polegar.
# The answers to the question which hand holds the device.
setup-hand-left = Mão esquerda
setup-hand-right = Mão direita
setup-turning-intro = Deslizar para o lado sempre vira a página. Os toques também podem virar:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Tocar no lado
setup-tap-half = Tocar na metade
setup-only-swipes = Só deslizar
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Experimentar
setup-try-next = Próxima página
setup-try-here = O toque foi aqui
setup-try-off = Um toque não faz nada
setup-corner = Adicionar um marcador com um toque no canto superior
setup-books-intro = São mostrados os livros destas pastas e das pastas dentro delas.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = Ainda não há livros no { $device }?
# The same place when there are some.
setup-more-books = Mais livros
setup-transfer-line = De um celular ou computador
setup-catalogs-line = Livros grátis e seu próprio servidor
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Posições em { $count } livro
       *[other] Posições em { $count } livros
    }
# $found is that list.
setup-koreader-found = { $found }. Os arquivos do KOReader não são alterados.
# A heading.
setup-amazon = Leitor da Amazon
setup-same-place = Manter a mesma posição nos dois
setup-same-place-line = Para livros que os dois conseguem abrir
setup-store-books = Mostrar livros da loja Kindle
setup-store-books-line = Abrem no leitor da Amazon
setup-amazon-bring = Importar posições
setup-amazon-places =
    { $count ->
        [one] { $count } livro lido lá
       *[other] { $count } livros lidos lá
    }
setup-updates-line = Só com o Wi-Fi ligado
setup-ready-again = Esta página também está em Configurações, Geral, Ajuda.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Deslizar para cima
gesture-menu-line = O menu do livro: texto, índice, notas, pesquisa, Biblioteca
gesture-drawer = Deslizar do topo para baixo
gesture-drawer-line = Luz, Wi-Fi, modo escuro, Configurações
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, modo escuro, Configurações
gesture-word = Segurar uma palavra
gesture-word-line = Mostra o significado. Arraste para selecionar e destacar texto
gesture-mark = Tocar duas vezes em uma palavra
gesture-mark-line = Uma marca de leitura, para reencontrar a linha
gesture-light = Segurar a borda e deslizar
gesture-light-line = Mais ou menos luz
transfer-stop-title = Parar a transferência por Wi-Fi?
transfer-stop-message = Um arquivo ainda está sendo recebido. Se parar agora, a transferência será cancelada.
transfer-keep-waiting = Continuar aguardando
# A button.
transfer-stop-button = Parar
transfer-again-title = Iniciar a transferência por Wi-Fi novamente?
transfer-again-message = Um arquivo ainda está sendo recebido. Iniciar novamente vai cancelá-lo.
transfer-starting-again = Iniciando novamente…
transfer-restart-question = Reiniciar o aplicativo?
transfer-restart-button = Reiniciar
transfer-exit-button = Sair
transfer-restart-own-files = Os arquivos do próprio aplicativo foram alterados. Ele os lê ao iniciar e, até lá, pode substituir as alterações.
transfer-exit-message = Você alterou os dados do { -app-name } por Wi-Fi. Saia do { -app-name } e abra-o novamente para aplicar as alterações. Até lá, o { -app-name } pode substituir as alterações ao salvar. Ao sair, nenhum dado é salvo.
# A short message.
transfer-later-toast = O { -app-name } pode substituir suas alterações ao salvar até voltar a iniciar.
transfer-restarting = Reiniciando…
# While it works.
transfer-stopping = Parando…
transfer-start-again = Iniciar novamente
transfer-saved-networks = O { -app-name } usa as redes salvas nas configurações de { $device }.
transfer-starting-title = Ligando o Wi-Fi…
transfer-waiting-title = Aguardando conexão Wi-Fi…
transfer-no-network-title = Não foi estabelecida conexão ao Wi-Fi
transfer-no-network-note = Verifique a rede nas configurações de { $device } e tente novamente.
transfer-stopped-title = Transferência por Wi-Fi parada
transfer-stopped-idle-note = A transferência para após 10 minutos de inatividade para poupar bateria.
transfer-stopped-slept-note = A transferência para enquanto { $device } está em suspensão.
transfer-failed-wifi-title = Não foi possível ligar o Wi-Fi
transfer-failed-wifi-note = Tente novamente ou ligue o Wi-Fi nas configurações de { $device }.
transfer-failed-port-title = A porta 80 está em uso
transfer-failed-port-note = Outro programa em { $device } está usando esta porta.
transfer-failed-server-title = Não foi possível iniciar a transferência por Wi-Fi
transfer-failed-server-note = Tente novamente. Consulte verso.log para ver os detalhes.
transfer-open-prompt = No celular ou no computador, abra
# Under the address: another one that also works.
transfer-or-ip = ou { $ip }
# Over the number to type in the browser.
transfer-code-label = Código
transfer-picture-note = A imagem já contém o código. Os dois dispositivos precisam estar no mesmo Wi-Fi.
transfer-locked-back = Muitos códigos errados. Toque em Voltar e abra Transferência por Wi-Fi de novo para obter um novo código.
transfer-no-code-open = Qualquer pessoa neste Wi-Fi tem acesso.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = Recebendo, { $percent }%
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
transfer-setting-catalogs-saved = Catálogos salvos da página web
transfer-setting-sync-saved = Dados de acesso da sincronização salvos
transfer-setting-translate = Traduzir: { $provider }
# A button.
calibre-disconnect = Desconectar
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Conexão terminada
calibre-slept-note = A conexão é interrompida enquanto o dispositivo { $device } está em suspensão.
calibre-searching-title = Procurando o Calibre…
calibre-start-note = No Calibre, clique em “Conectar/compartilhar” e depois em “Iniciar conexão de dispositivo de rede sem fio”.
calibre-connecting-title = Conectando a { $host }…
calibre-connected-title = Conectado a “{ $library }”
calibre-connected-note = Servidor: { $host }. Os livros enviados pelo Calibre aparecem na sua biblioteca.
calibre-not-found-title = Não foi possível encontrar o Calibre
calibre-not-found-here = No Calibre, clique em “Conectar/compartilhar” e depois em “Iniciar conexão de dispositivo de rede sem fio”. O computador precisa estar na mesma rede Wi-Fi. Se ainda assim não for encontrado, digite abaixo, em Endereço, o endereço que o Calibre mostra.
calibre-failed-address-here = Verifique o Endereço abaixo. O formato é 192.168.1.20:9090.
calibre-failed-connect-typed-here = Verifique o Endereço abaixo e se a conexão a dispositivos sem fio está ativa no Calibre.
calibre-wrong-password-here = O Calibre pede uma senha. Verifique a Senha abaixo.
calibre-failed-address-title = O endereço do Calibre não é válido
calibre-failed-connect-title = Não foi possível conectar a { $host }
calibre-failed-connect-note = Verifique se a conexão a dispositivos sem fio continua ativa no Calibre e tente novamente.
calibre-failed-library-title = Não é possível receber livros
calibre-failed-lost-title = Conexão perdida
calibre-failed-lost-note = O Calibre ou a rede Wi-Fi deixou de responder.
calibre-ended-title = Calibre desconectado
calibre-ended-note = O Calibre terminou a conexão.
calibre-wrong-password-title = Senha incorreta
calibre-busy-title = O Calibre está ocupado
calibre-busy-note = O Calibre está conectado a { $device }. Desconecte-o nesse dispositivo e tente novamente.
# The same where the device’s name isn’t known.
calibre-busy-note-other = O Calibre está conectado a outro dispositivo. Desconecte-o nesse dispositivo e tente novamente.
# A heading over the books that came.
calibre-received-label = Recebidos
calibre-received-empty = Os livros que você enviar pelo Calibre aparecem aqui.
calibre-receiving = Recebendo “{ $title }”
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
calibre-connect = Conectar ao Calibre
calibre-connect-first = Primeiro, no Calibre: “Conectar/compartilhar” e depois “Iniciar conexão de dispositivo de rede sem fio”.
calibre-kw-connect = calibre, sem fio, enviar para o dispositivo
calibre-address = Endereço do Calibre
# calibre’s address, on calibre’s own page.
calibre-row-address = Endereço
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Automático
calibre-kw-address = ip, host, porta, servidor
calibre-address-invalid = Digite um endereço no formato 192.168.1.20:9090.
calibre-address-is-catalog = Os endereços de catálogos ficam em Biblioteca → Catálogos.
calibre-password = Senha
# The value of the row Password: calibre asks for none.
calibre-password-none = Nenhuma
calibre-kw-password = senha
calibre-folder-default = Na primeira pasta da biblioteca
calibre-folder-default-sub = Em { $folder }
calibre-err-no-library-folder = Adicione primeiro uma pasta da biblioteca.
calibre-err-records-read = Não foi possível ler a lista de livros enviada pelo Calibre.
calibre-err-records-save = Não foi possível guardar a lista de livros enviada pelo Calibre: { $error }
calibre-err-file-name = Não foi possível escolher um nome de arquivo: { $error }
calibre-err-make-folder = Não foi possível criar a pasta { $folder }.
calibre-err-folder = Não é possível enviar livros para { $folder }: { $error }.
calibre-err-restart-first = Reinicie primeiro o { -app-name } no dispositivo { $device }.
calibre-err-name-taken = Já existe outro livro do Calibre com este nome no dispositivo { $device }.
calibre-err-format = O { -app-name } não consegue ler este formato de livro.
calibre-err-write = Não foi possível escrever o arquivo do livro: { $error }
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
downloads-line-from-file = De um arquivo neste { $device }, { $size }
downloads-line-update-first = { $size }, atualize primeiro o aplicativo
downloads-restarts-note = Instalar e remover reinicia o aplicativo. Os livros e as posições de leitura são mantidos.
downloads-checking = Procurando transferências…
downloads-empty-title = Ainda não há transferências disponíveis
downloads-empty-note = As fontes e as formas das palavras opcionais aparecem aqui quando estão disponíveis em uma versão.
downloads-update-first = Atualize primeiro o { -app-name }
downloads-update-first-note-place = Estes componentes vêm da versão mais recente, { $version }. Atualize em Configurações → Geral → Atualizações.
module-remove-title = Remover { $name }?
module-remove-message = O { -app-name } reinicia no Início para remover este componente. Seus arquivos ({ $size }) serão apagados na próxima atualização ou download.
# A button: closes the question.
module-not-now = Agora não
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }Download de { $download }; { $unpacked } após instalar. O { -app-name } reinicia no Início para instalar.
module-install-from-file-message = { $about }Instala a partir do arquivo de { $size } no dispositivo { $device }, sem precisar baixar nada. Após a instalação, ocupa { $unpacked }. O { -app-name } reinicia no Início para instalar.
module-fonts-reopen-note = Os livros serão repaginados; a primeira abertura pode demorar mais.
module-blocked-remove = Inicie o { -app-name } normalmente para remover componentes baixados.
module-blocked-install = Inicie o { -app-name } normalmente para instalar componentes baixados.
# Headings over dictionaries to download.
get-dicts-heading-books = Nos idiomas dos seus livros
get-dicts-heading-others = Outros idiomas
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Instalado
get-dicts-state-update = Atualizar
get-dicts-state-waiting = Em espera
get-dicts-state-preparing = Preparando…
get-dicts-state-unpacking = Descompactando…
get-dicts-state-installing = Instalando…
get-dicts-state-removing = Removendo…
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Dicionário de sinônimos: { $language }
get-dicts-licence = Licença: { $licence }.
get-dicts-source = Origem: { $url }
get-dicts-search-placeholder = Idioma ou dicionário
get-dicts-row-percent = { $percent }%
get-dicts-row-needs-newer = Requer uma versão mais recente do aplicativo
# The download failed.
get-dicts-failed = Falhou
get-dicts-note-fetching = Obtendo a lista de dicionários…
get-dicts-note-stale = Mostrando a lista de { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = Removido: { $name }
get-dicts-toast-ready = { $name } já está disponível
get-dicts-empty-search = Nenhum dicionário corresponde à pesquisa
get-dicts-empty = Não há dicionários para mostrar
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, { $unpacked } no { $device }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = { $unpacked } no { $device }.
pack-panel-first = É o primeiro da lista de dicionários.
pack-panel-last = É o último da lista de dicionários.
pack-panel-place = É o número { $place } de { $count } na lista de dicionários.
pack-panel-off = Está desativado na lista de dicionários.
pack-panel-charge = O download é grande. Conecte primeiro o carregador.
# A button: downloads the dictionary. One short word.
pack-panel-get = Baixar
pack-sheet-needs-newer-verso = Requer uma versão mais recente do aplicativo.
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
stats-compact-pages = { $pages }p.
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
stats-no-time-logged = Sem tempo registrado
stats-pages =
    { $count ->
        [one] { $formatted } pág.
       *[other] { $formatted } págs.
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } de { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Removido
# A button: deletes the statistics.
stats-reset = Redefinir
stats-reset-book-title = Redefinir as estatísticas de leitura?
stats-reset-book-message = O tempo de leitura, as páginas e as sessões de { $title } serão apagados. As datas de término ficam. Esta ação não pode ser desfeita.
stats-reset-done = Estatísticas de leitura redefinidas
stats-reset-error = Não foi possível redefinir as estatísticas de leitura
stats-save-goal-error = Não foi possível salvar a meta
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours }h
stats-short-hours-min = { $hours }h { $minutes }min
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = Desde sempre
stats-span-month = Mês
stats-span-week = Semana
stats-span-year = Ano
stats-status-finished = Terminado
# A tab: the list of books.
stats-tab-books = Livros
# Between the thousands of a large number: 1,204.
stats-thousands-sep = .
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
stats-week-now = { $time } nesta semana.
stats-week-now-part =
    { $time } nesta semana, sobretudo { $part ->
        [morning] de manhã
        [afternoon] à tarde
        [evening] à noite
       *[night] tarde da noite
    }.
stats-week-now-book = { $time } nesta semana, sobretudo com { $book }.
stats-week-now-part-book =
    { $time } nesta semana, sobretudo { $part ->
        [morning] de manhã
        [afternoon] à tarde
        [evening] à noite
       *[night] tarde da noite
    }, com { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, sobretudo { $part ->
        [morning] de manhã
        [afternoon] à tarde
        [evening] à noite
       *[night] tarde da noite
    }.
stats-week-past-book = { $time }, sobretudo com { $book }.
stats-week-past-part-book =
    { $time }, sobretudo { $part ->
        [morning] de manhã
        [afternoon] à tarde
        [evening] à noite
       *[night] tarde da noite
    }, com { $book }.
stats-week-nothing = Nenhuma leitura nesta semana.
stats-week-nothing-past = Nenhuma leitura naquela semana.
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
        [one] { $count } livro terminado
       *[other] { $count } livros terminados
    }
# When the statistics begin. $month is "March 2025".
stats-since = Desde: { $month }
# The years before the ones listed.
stats-before-year = Antes de { $year }
# Read while the clock was ahead, in more than one later year.
stats-after-year = Depois de { $year }
stats-when-title = Horários de leitura
# Parts of the day, under a chart.
stats-part-morning = Manhã
stats-part-afternoon = Tarde
stats-part-evening = Noite
stats-part-night = Alta noite
# $weekday is the full name of a day of the week.
stats-habit-morning = Sobretudo: { $weekday }, de manhã
stats-habit-afternoon = Sobretudo: { $weekday }, à tarde
stats-habit-evening = Sobretudo: { $weekday }, à noite
stats-habit-night = Sobretudo: { $weekday }, tarde da noite
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = por dia
stats-longest-day = dia recorde
stats-most-in-a-row =
    { $count ->
        [one] dia seguido
       *[other] dias seguidos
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
stats-goal-off = Não

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = Adicionado “{ $title }”.
web-book-added-as = Adicionado “{ $title }” (salvo como { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = terminado
web-book-done-rereading = terminado · em releitura { $percent }%
web-book-download-title = Baixar { $name }
web-book-finished-title = Terminado em { $date }
web-book-gave-up = abandonado
web-book-gave-up-progress = abandonado · { $percent }%
web-book-invalid-header = { $name }: este arquivo não é um { $format } válido. Para outros arquivos, use a aba Arquivos.
web-book-new = não iniciado
web-book-not-supported = { $name }: aqui só é possível adicionar livros EPUB, PDF, FB2, MOBI, KFX, quadrinhos (CBZ, CBT), Markdown e texto (TXT). Para outros arquivos, use a aba Arquivos.
# In place of a file’s name in web-book-download-title.
web-book-word = livro
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Arraste os livros para cá ou
web-books-empty = Ainda não há livros na biblioteca.
web-books-formats = Aceita arquivos .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown e .txt.
# A heading over books that aren’t in any folder.
web-books-group-loose = Livros fora das pastas
web-books-group-root-loose = { $root } (fora das pastas)
web-books-group-store-books = Livros da loja
web-books-readonly-back = Os livros são somente leitura até o aplicativo reiniciar, porque os dados dele foram alterados em Arquivos. Toque em Voltar no { $device } e depois em Reiniciar.
web-books-search-empty = Nenhum livro corresponde a “{ $query }”.
web-cancel = Cancelar
web-catalog-add = Adicionar catálogo
web-catalog-address = Endereço
web-catalog-confirm-delete = Isso remove o catálogo do { -app-name }. Os livros baixados ficam na biblioteca.
web-catalog-delete-failed = Não foi possível remover o catálogo.
web-catalog-edit = Editar { $name }
web-catalog-empty = Ainda não há catálogos. Adicione um para baixar livros dele neste { $device }, por Wi-Fi.
web-catalog-http-hint = Este catálogo não usa criptografia: seus dados de acesso podem ser lidos na rede.
web-catalog-name = Nome
web-catalog-password = Senha
web-catalog-password-hint = A senha nunca volta a ser mostrada: deixe o campo em branco para manter a senha salva. Esta página não é criptografada, então outras pessoas na rede podem ler os dados de acesso: digite-os só em uma rede confiável.
web-catalog-password-placeholder = Salva (deixe em branco para mantê-la)
# A field: what kind of catalog it is.
web-catalog-preset = Predefinição
web-catalog-readonly-back = Os catálogos são somente leitura até o aplicativo reiniciar, porque os dados dele foram alterados em Arquivos. Toque em Voltar no { $device } e depois em Reiniciar.
web-catalog-remove = Remover
web-catalog-save = Adicionar catálogo
web-catalog-save-edited = Catálogo salvo.
web-catalog-save-failed = Não foi possível salvar o catálogo.
web-catalog-saved = Adicionado “{ $name }”.
web-catalog-username = Nome de usuário
web-choose-dest-first = Escolha primeiro uma pasta de destino.
web-choose-files = Escolher arquivos
web-close = Fechar
web-confirm-delete-all-title = Apagar todo o conteúdo de “{ $name }”?
web-confirm-delete-book = O arquivo do livro e o respectivo progresso de leitura serão apagados de { $device }.
web-confirm-delete-dict = O dicionário e o cache do respectivo índice serão removidos da pasta do { -app-name }.
web-confirm-delete-file = O arquivo será apagado de { $device }.
web-confirm-delete-folder-fallback = A pasta e todo seu conteúdo serão apagados.
web-confirm-delete-koreader = O KOReader e todas suas configurações, progresso de leitura e destaques serão apagados. Esta ação não pode ser desfeita.
web-confirm-delete-library = Esta pasta faz parte da biblioteca ou contém uma pasta da biblioteca. Todos os livros nela serão apagados, junto com seu progresso de leitura. Esta ação não pode ser desfeita.
web-confirm-delete-link = O link será removido de { $device }. O destino não será apagado.
web-confirm-delete-shot = A captura de tela será apagada de { $device }.
web-confirm-delete-title = Apagar “{ $name }”?
web-create = Criar
web-deepl-key-hint = As chaves gratuitas (até 500 000 caracteres por mês em deepl.com) terminam em :fx. As chaves Pro são detectadas automaticamente. Para idiomas não suportados pelo DeepL, é usado o Google Tradutor. Sua chave é salva apenas neste dispositivo ({ $device }) e não é incluída nos relatórios de problemas. A conexão a esta página não é criptografada, por isso outras pessoas na rede podem ler a chave. Cole-a apenas em uma rede de confiança.
web-deepl-key-label = Chave da API do DeepL
web-deepl-key-placeholder = Cole a chave da API do DeepL (as chaves gratuitas terminam em :fx)
web-deepl-key-removed = A chave da API do DeepL foi removida.
web-deepl-key-saved = A chave da API do DeepL foi salva. O DeepL está agora ativo.
web-deepl-paste-first = Cole primeiro uma chave da API do DeepL.
web-deepl-remove = Remover chave
web-deepl-save = Salvar chave
web-deepl-saved-badge = ✓ Salva
web-delete = Apagar
web-delete-book-failed = Não foi possível apagar o livro.
web-delete-dict-failed = Não foi possível apagar o dicionário.
web-delete-everything = Apagar tudo
web-delete-failed = Não foi possível apagar.
web-delete-label = Apagar { $name }
web-delete-shot-failed = Não foi possível apagar a captura de tela.
web-deleted-item = Item apagado: “{ $name }”.
web-dict-fallback-name = dicionário
web-dict-incomplete = Os arquivos do dicionário estão incompletos.
web-dict-installed = Instalado: { $name }.
web-dict-start-failed = Não foi possível iniciar o envio do dicionário.
web-dict-unpacking = descompactando…
web-dict-unsupported-archive = { $name }: formato de arquivo não suportado. Extraia primeiro os arquivos ou volte a compactá-los em .zip, .tar.gz ou .tar.bz2.
web-dict-unsupported-file = { $name }: envie um arquivo .zip, .tar.gz ou .tar.bz2, ou arquivos StarDict avulsos. Para outros arquivos, use a aba Arquivos.
web-dict-upload-cancelled = O envio do dicionário foi cancelado.
web-dict-upload-incomplete = O envio do dicionário não foi concluído. Tente novamente.
web-dict-words =
    { $count ->
        [one] { $formatted } palavra
       *[other] { $formatted } palavras
    }
# Before the button web-choose-files.
web-dicts-drop = Arraste para cá um arquivo StarDict ou arquivos avulsos, ou
web-dicts-empty = Ainda não há dicionários instalados.
web-dicts-formats = Aceita arquivos .zip, .tar.gz e .tar.bz2 ou arquivos avulsos .ifo, .idx, .dict e .syn.
web-dicts-installed =
    { $count ->
        [one] { $count } dicionário instalado
       *[other] { $count } dicionários instalados
    }
web-dismiss = Dispensar
web-download = Baixar
web-download-all-zip = Baixar tudo (.zip)
web-download-label = Baixar { $name }
web-enter-name = Digite um nome.
# Before the button web-choose-files.
web-files-drop = Arraste os arquivos para cá ou
web-files-files-count =
    { $count ->
        [one] { $count } arquivo
       *[other] { $count } arquivos
    }
web-files-folders-count =
    { $count ->
        [one] { $count } pasta
       *[other] { $count } pastas
    }
web-files-locked-place = Somente leitura: o aplicativo ou o jailbreak precisa que este item fique como está. Para alterá-lo, ative o modo de desenvolvedor: no { $device }, toque cinco vezes na linha da versão em Configurações → Geral → Atualizações.
web-files-locked-system = Somente leitura, mesmo no modo de desenvolvedor: o sistema do dispositivo { $device } precisa que este elemento fique como está.
web-files-live-note-back = As alterações feitas aqui valem depois que o aplicativo reiniciar: toque em Voltar no { $device } e depois em Reiniciar. Até lá, a aba Livros é somente leitura.
web-restart-first-back = Reinicie primeiro o aplicativo para aplicar as alterações: toque em Voltar no { $device }.
web-files-protected = Pode abrir esta pasta e adicionar arquivos a ela, mas não pode renomeá-la, movê-la ou apagá-la: o { -app-name } ou o dispositivo { $device } precisa dela neste local.
web-files-show-hidden = Mostrar arquivos ocultos
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Livros
web-files-shortcut-fonts = Fontes
web-files-shortcut-dictionaries = Dicionários
web-files-shortcut-exports = Exportações
web-files-shortcut-screenshots = Capturas de tela
web-files-shortcut-sleep = Imagens de suspensão
web-files-shortcut-reports = Relatórios
web-files-shortcut-everything = Tudo
web-folder-create-failed = Não foi possível criar a pasta.
web-folder-created = Pasta criada: “{ $name }”.
web-folder-empty = Esta pasta está vazia.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Esta pasta contém { $files } e { $folders } ({ $size }). Todo o conteúdo será apagado.
web-folder-holds-more = Esta pasta contém mais de { $files } e { $folders } ({ $size }). Todo o conteúdo será apagado.
web-folder-name-placeholder = Nome da pasta
web-folder-open-failed = Não foi possível abrir essa pasta.
web-folder-readonly = Esta pasta é somente leitura.
web-footer-fork = Um fork do { -original-name }
web-footer-source = Código-fonte (AGPLv3)
web-gone-body = Volte a abrir Transferência por Wi-Fi em { $device } e recarregue esta página.
web-gone-title = A transferência por Wi-Fi foi interrompida
web-hl-all = Todos os destaques
web-hl-all-error = Não foi possível carregar os destaques.
web-hl-all-filter-empty = Nenhum destaque corresponde a estes filtros.
web-hl-all-results =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
web-hl-all-search-label = Pesquisar em todos os destaques
web-hl-all-search-placeholder = Pesquisar em todos os destaques…
web-hl-books-count =
    { $count ->
        [one] { $count } livro com destaques
       *[other] { $count } livros com destaques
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
        [one] { $count } destaque
       *[other] { $count } destaques
    }
# A button: copies the text.
web-hl-copy = Copiar
# On the same button, for a moment.
web-hl-copied = Copiado
web-hl-download-label = Baixar os destaques de { $name }
web-hl-download-title = Baixar destaques em Markdown
web-hl-empty = Ainda não há destaques.
web-hl-filter-label = Filtrar destaques
web-hl-notes-count =
    { $count ->
        [one] { $count } nota
       *[other] { $count } notas
    }
web-hl-preview-bookmark = Marcador
web-hl-preview-error = Não foi possível carregar os destaques deste livro.
web-hl-preview-label = Pré-visualizar os destaques de { $name }
web-hl-preview-loading = Carregando os destaques…
web-hl-preview-note = Nota
web-hl-preview-search-empty = Nenhum destaque corresponde a “{ $query }”.
web-hl-preview-search-label = Pesquisar nos destaques deste livro
web-hl-preview-search-placeholder = Pesquisar nos destaques…
web-hl-preview-title = Pré-visualizar destaques
web-hl-preview-untitled = Sem título
web-hl-preview-untitled-chapter = Capítulo sem título
web-hl-search-empty = Nenhum livro com destaques corresponde a “{ $query }”.
web-hl-show-more =
    { $count ->
        [one] Mostrar mais (resta { $count })
       *[other] Mostrar mais (restam { $count })
    }
web-hl-style-highlight = Destaque
web-hl-style-strikethrough = Riscado
web-hl-style-underline = Sublinhado
web-hl-view-label = Visualização dos destaques
web-kept-existing = Foi mantido o arquivo existente: { $name }.
web-loading = Carregando…
web-login-busy = Aguarde um momento e tente novamente.
web-login-locked-back = Muitos códigos errados. O acesso está bloqueado: no { $device }, toque em Voltar e abra Transferência por Wi-Fi de novo para obter um novo código.
web-login-new-code = Muitas tentativas. Um novo código já está disponível em { $device }.
web-login-wrong = O código não foi aceito. Verifique o código apresentado em { $device }.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
       *[other] Mais { $count } na fila
    }
web-move = Mover
web-move-confirm-title = Mover “{ $name }”?
web-move-dialog-title = Mover “{ $name }”
web-move-failed = Não foi possível mover o item.
web-move-here = Mover para cá
web-move-label = Mover { $name }
web-needs-documents-move = Os livros de { $device } estão na pasta “documents”. Se mover a pasta, os livros deixarão de aparecer na tela inicial de { $device }.
web-needs-documents-rename = Os livros de { $device } estão na pasta “documents”. Se renomear a pasta, os livros deixarão de aparecer na tela inicial de { $device }.
web-needs-koreader-move = O KOReader precisa desta pasta. Se mover esta pasta, o KOReader deixará de iniciar.
web-needs-koreader-rename = O KOReader precisa desta pasta. Se renomear esta pasta, o KOReader deixará de iniciar.
web-needs-library-move-place = Esta pasta faz parte da biblioteca ou contém uma pasta da biblioteca. Se ela for movida, os livros só voltarão a aparecer quando o novo local for adicionado em Configurações → Biblioteca → Pastas da biblioteca.
web-needs-library-rename-place = Esta pasta faz parte da biblioteca ou contém uma pasta da biblioteca. Se ela for renomeada, os livros só voltarão a aparecer quando o novo local for adicionado em Configurações → Biblioteca → Pastas da biblioteca.
# A button.
web-new-folder-btn = + Nova pasta
web-new-folder-label = Nome da nova pasta
web-new-name-label = Novo nome
web-no-folders-here = Não há pastas aqui.
web-ok = OK
web-provider-google = Google Tradutor
web-rename = Renomear
web-rename-confirm-title = Renomear “{ $name }”?
web-rename-dialog-title = Renomear “{ $name }”
web-rename-failed = Não foi possível renomear.
web-rename-label = Renomear { $name }
web-replace = Substituir
web-replace-body = Já existe um arquivo com este nome nesta pasta.
web-replace-title = Substituir “{ $name }”?
web-save = Salvar
# Before the choice of a folder.
web-save-to = Salvar em:
web-search-books-label = Pesquisar livros
web-search-books-placeholder = Pesquisar livros…
web-search-highlighted-label = Pesquisar livros com destaques
web-settings-catalogs = Catálogos
web-settings-sync = Sincronização
web-settings-translation = Tradução
web-shot-close = Fechar pré-visualização
web-shot-next = Captura de tela seguinte
web-shot-prev = Captura de tela anterior
web-shot-view = Ver { $name }
web-shot-viewer-label = Pré-visualização da captura de tela — use as setas para a esquerda e para a direita para navegar e a tecla Esc para fechar
web-shots-count =
    { $count ->
        [one] { $count } captura de tela
       *[other] { $count } capturas de tela
    }
web-shots-none = Ainda não há capturas de tela. No { $device }, toque no mosaico Captura nas configurações rápidas. A imagem é salva 5 segundos depois.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Mais recentes primeiro
web-shots-oldest = Mais antigas primeiro
web-shots-sort-label = Ordenar capturas de tela
# A field for the number the device shows.
web-signin-code-label = Código
web-signin-connect = Conectar
web-signin-prompt = Digite o código apresentado em { $device }.
web-signin-warning = Esta conexão não é criptografada. Use a transferência por Wi-Fi apenas em uma rede de confiança.
web-size-b = { $value } B
web-size-gb = { $value } GB
web-size-kb = { $value } KB
web-size-mb = { $value } MB
web-status-battery = Bateria: { $percent }%
web-status-battery-charging = Bateria: { $percent }% (carregando)
# At the top of the page: how much storage is free.
web-status-free = { $size } livres
web-sync-address = Endereço do servidor
web-sync-address-needs-password = Digite novamente a senha para o novo servidor.
web-sync-enter-password = Digite primeiro a senha.
web-sync-http-hint = A conexão a este servidor não é criptografada: os dados de acesso e as posições de leitura podem ser lidos na rede.
web-sync-koreader-hint = O servidor público do KOReader está selecionado em { $device }. O endereço indicado aqui não é usado.
web-sync-crosspoint-hint = O servidor hospedado pelo CrossPoint Sync está selecionado em { $device }. O endereço indicado aqui não é usado.
web-sync-readest-hint-place = O início de sessão do Readest é feito no { $device }: Configurações → Sincronizar → Celular e outros e-readers.
web-sync-readest-signed-in-hint-place = Sessão iniciada no Readest. O início de sessão do Readest é feito no { $device }: Configurações → Sincronizar → Celular e outros e-readers; encerre a sessão lá também.
web-sync-login = Dados de acesso da sincronização do progresso de leitura
web-sync-mode-off-place = A sincronização do progresso de leitura está desativada. Ative-a e escolha o servidor no { $device }: Configurações → Sincronizar → Celular e outros e-readers.
web-sync-mode-on-place = Ative ou desative a sincronização e escolha o servidor no { $device }: Configurações → Sincronizar → Celular e outros e-readers.
web-sync-password = Senha
web-sync-password-hint = Em { $device }, só é salvo um resumo criptográfico da senha, que nunca volta a ser apresentada. Deixe o campo em branco para manter a senha salva. A conexão a esta página não é criptografada, por isso outras pessoas na rede podem ler os dados de acesso. Digite-os apenas em uma rede confiável.
web-sync-password-placeholder = Salva (deixe em branco para mantê-la)
web-sync-readonly-back = As configurações de sincronização são somente leitura até o aplicativo reiniciar, porque os dados dele foram alterados em Arquivos. Toque em Voltar no { $device } e depois em Reiniciar.
web-sync-save-failed = Não foi possível salvar as configurações de sincronização.
sync-web-address-too-long = O endereço é longo demais.
sync-web-address-spaces = O endereço não pode conter espaços.
sync-web-address-scheme = Comece o endereço com https:// ou http://.
sync-web-address-needs-password = Digite novamente a senha para o novo servidor.
sync-web-invalid-username = Nome de usuário inválido.
sync-web-password-empty = Digite uma senha.
sync-web-password-too-long = A senha é longa demais.
web-sync-saved = Dados de acesso da sincronização salvos. Em { $device }, toque em Testar conexão para verificá-los.
web-sync-username = Nome de usuário
# Tabs of the page.
web-tab-books = Livros
web-tab-dictionaries = Dicionários
web-tab-files = Arquivos
web-tab-highlights = Destaques
web-tab-screenshots = Capturas de tela
web-tab-settings = Configurações
web-translate-hint-deepl = O DeepL ({ $tier }) está ativo para os idiomas suportados. Para os demais, é usado o Google Tradutor.
web-translate-hint-deepl-no-key = O DeepL está selecionado, mas ainda não há nenhuma chave da API salva. Até colar uma abaixo, será usado o Google Tradutor.
web-translate-hint-google = O Google Tradutor está ativo e não precisa de uma chave da API.
web-translate-readonly-back = As configurações de tradução são somente leitura até o aplicativo reiniciar, porque os dados dele foram alterados em Arquivos. Toque em Voltar no { $device } e depois em Reiniciar.
web-translate-save-failed = Não foi possível salvar as configurações de tradução.
web-translate-switched-deepl = O DeepL está agora ativo.
web-translate-switched-google = O Google Tradutor está agora ativo.
web-translation-provider = Serviço de tradução
web-upload-cancelled = Envio cancelado: { $name }.
web-upload-failed-status = O envio falhou ({ $status }).
web-upload-incomplete = { $name }: o envio não foi concluído. Tente novamente.
web-uploaded-file = Enviado: { $name }.
# The name of the file follows it.
web-uploading = Enviando

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Texto
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Fonte
text-sheet-word-spacing = Espaçamento entre palavras
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Do livro
text-sheet-align-left = À esquerda
text-sheet-align-justify = Justificado
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Do livro
text-sheet-para-indent = Com recuo
text-sheet-para-spaced = Com espaço
text-sheet-para-both = Ambos
# A size of letters, in points.
text-sheet-pt = { $value } pt
# The font that is in the book.
font-publisher = Fonte da editora
# In place of the list of fonts.
font-loading = Carregando as fontes…
font-more = Mais fontes…
# Shows the next fonts in the same panel.
font-more-shown = Mais fontes
font-get-more = Obter mais fontes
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
reading-bar-time-left = { $time } até o fim
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Índice
reader-menu-notes = Notas
reader-menu-view = Ver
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
text-panel-gap = Distância
text-panel-lines = Linhas
text-panel-hyphens = Hifenização
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Manter do livro
text-panel-keep-margins = Margens
# Line spacing.
text-panel-keep-spacing = Entrelinha
text-panel-keep-styles = Estilos
layout-panel-one-more-line = Encaixar mais uma linha
layout-panel-progress-line = Linha de progresso
layout-panel-margins = Margens, mm
layout-panel-reset-margins = Redefinir margens
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Capítulo
layout-part-book = Livro
layout-part-kindle = Kindle
layout-part-title = Título
layout-part-title-pages-left = Título e páginas a ler
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] resta { $count }
       *[other] restam { $count }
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
layout-progress-top = Na parte superior
layout-progress-bottom = Na parte inferior
# A tile: this part of the bar stays empty.
layout-picker-nothing = Nada
# A switch: small marks on the progress line.
layout-chapter-marks = Marcas de capítulo
layout-chapter-marks-note = Onde começam os capítulos.
layout-two-pages = 2 páginas na horizontal
# While it works, here and in reader-laying-out.
reader-opening-book = Abrindo o livro
reader-laying-out = Preparando a disposição…
# In place of the title of a book that has none.
reader-book-fallback = Livro
reader-save-place-error = Não foi possível salvar a posição de leitura
reader-save-text-error = Não foi possível salvar as configurações de texto
reader-open-picture-error = Não foi possível abrir esta imagem
reader-no-panels-found = Não foram encontrados painéis nesta página
reader-select-text-error = Não foi possível selecionar o texto
reader-highlight-style-error = Não foi possível salvar o estilo de destaque
reader-save-dict-set-error = Não foi possível salvar o conjunto de dicionários deste livro
reader-save-wiki-lang-error = Não foi possível salvar o idioma da Wikipédia para este livro
reader-save-translate-lang-error = Não foi possível salvar o idioma de tradução
reader-save-translate-service-error = Não foi possível salvar o serviço de tradução
reader-save-card-size-error = Não foi possível salvar o tamanho do cartão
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
end-next-in-folder = Próximo nesta pasta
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
image-smaller = Menor
# The whole picture shows. The button is white then.
image-fit = Ajustar
# Under "2×": back to the whole picture.
image-fit-again = Inteira
image-bigger = Maior
# A quarter turn.
image-turn = Girar
# Cuts the empty edges off.
image-trim = Recortar
bookmark-remove-question = Remover o marcador?
# $note is the first words of it.
bookmark-remove-note = A nota dele também será removida: “{ $note }”
bookmark-remove-several = Remover os marcadores desta página?
bookmark-remove-several-note = O que foi anotado também será removido: “{ $note }”
bookmark-remove-action = Remover
highlight-remove-question = Remover o destaque?
# $note is the first words of it.
highlight-remove-note = A nota dele também será removida: “{ $note }”
# The title of the page that searches in a book.
search-page-title = Pesquisar
search-placeholder = Palavra ou expressão
# A button: back to the list of what was found.
search-results = Lista
# A button on the bar over the page: end the search and keep reading here.
search-stay = Ficar aqui
search-counter = { $current } de { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = Não foi possível pesquisar neste livro
search-nothing-line = Tente outra palavra ou menos letras.
search-searching = Pesquisando… { $percent }%
search-found-so-far =
    { $count ->
        [one] { $count } encontrado, { $percent }%
       *[other] { $count } encontrados, { $percent }%
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] { $count } encontrado
       *[other] { $count } encontrados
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
notes-highlight-label = Destacar
bookmark-not-ready = Ainda não é possível usar os marcadores. Tente novamente em instantes.
notes-not-ready = Ainda não é possível salvar os destaques. Tente novamente em instantes.
notes-highlight-missing = Este destaque não está mais disponível.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Tudo
notes-filter-highlights = Destaques
notes-filter-bookmarks = Marcadores
# Buttons, here and in notes-export.
notes-import = Importar
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Mostrar
notes-export = Exportar
notes-exporting = Exportando…
notes-exported-to = Exportado para { $path }
notes-export-error = Não foi possível exportar: { $error }
notes-open-page = Abrir página { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Remover
notes-add-note = Adicionar nota
notes-edit-note = Editar nota
notes-delete-note = Apagar nota
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Manter o que foi escrito?
notes-leave-it = Descartar
# A button: changes where the highlight starts and ends.
notes-adjust = Ajustar
notes-retry-saving = Tentar salvar novamente
notes-koreader-path-placeholder = Caminho dos metadados do KOReader
notes-write-placeholder = Escreva uma nota
# In place of a page’s number, while it is looked for.
notes-locating = Localizando…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Não localizados
notes-unresolved-count =
    { $count ->
        [one] { $count } nota não foi encontrada no livro
       *[other] { $count } notas não foram encontradas no livro
    }
notes-blank-page = Página sem texto
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (livro { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Riscar
notes-no-highlights-in-color = Não há destaques nesta cor
notes-empty-highlights = Ainda não há destaques
notes-empty-bookmarks = Ainda não há marcadores
notes-empty-title = Ainda não há notas
notes-empty-hint = Segure uma palavra e arraste para destacar. Toque no canto superior direito de uma página para adicionar um marcador.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Segure uma palavra e arraste para destacar. Escolha Marcador no menu para marcar uma página.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Toque no canto superior direito de uma página para adicionar um marcador.
notes-empty-bookmark-hint-menu = Escolha Marcador no menu para marcar uma página.
notes-loading = Carregando as notas…
notes-load-error = Não foi possível carregar os destaques: { $error }
# Short messages, here and in notes-removed.
notes-saved = Salvo
notes-removed = Removido
notes-saved-after-retry = Salvo após nova tentativa
notes-save-error = Não foi possível salvar os destaques e as notas: { $error }
notes-bookmark-error = Não foi possível adicionar um marcador à página: { $error }
notes-limit-note =
    { $limit ->
        [one] Uma nota pode ter até { $limit } caractere.
       *[other] Uma nota pode ter até { $limit } caracteres.
    }
notes-import-validating = Lendo e validando…
notes-import-error =
    Não foi possível pré-visualizar a importação: { $error }

    Volte a pré-visualizar a importação para continuar.
notes-import-nothing = Não foram encontradas notas do KOReader para este livro.
notes-import-path-changed = O caminho foi alterado. Pré-visualize o novo arquivo para ver seu conteúdo.
notes-import-choose-file = Escolha um arquivo metadata.epub.lua e pré-visualize a importação.
notes-import-confirm = Confirmar importação
notes-import-preview = Pré-visualizar importação
notes-import-text-changed = A disposição do texto foi alterada. Volte a pré-visualizar a importação.
notes-import-highlights-changed = Os destaques foram alterados. Volte a pré-visualizar a importação.
notes-import-summary =
    Novos: { $highlights ->
        [one] { $highlights } destaque
       *[other] { $highlights } destaques
    }, { $bookmarks ->
        [one] { $bookmarks } marcador
       *[other] { $bookmarks } marcadores
    } · Já importados: { $duplicates } · Não localizados: { $unresolved } · Não suportados: { $unsupported }
notes-import-unresolved-highlights = Os destaques não localizados são importados sem indicação de página.
notes-import-unresolved-bookmarks = Os marcadores não localizados não são importados.
notes-import-one-way = A importação é unidirecional. Os arquivos do KOReader não são alterados.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Anterior
extend-page-on = Próxima
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Arraste uma ponta ou vire a página
# Buttons that end the selection, here and to extend-cancel.
extend-done = Concluir
extend-save = Salvar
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
book-fact-file = Arquivo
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
book-fact-status-pinned = { $status } (fixado no Início)
book-fact-status-removed = { $status } (removido do Início)
book-fact-time-read = Tempo de leitura
book-fact-title = Título
book-stats-heading = Estatísticas de leitura
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Lido
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = Em releitura: { $percent }%
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Adicionado: { $when }
# A button at the bottom of Home.
home-card-library = Biblioteca
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Estatísticas
home-catalogs-line = Baixar livros dos catálogos
home-choose-folders = Escolher pastas
home-choose-folders-line = Se os livros já estão neste { $device }
home-empty-formats = É possível ler EPUB, PDF, FB2, MOBI, AZW3, KFX, quadrinhos, Markdown e arquivos de texto.
home-empty-line = Os livros vão aparecer aqui
home-empty-title = Ainda não há livros
home-folder-missing = O { -app-name } não encontra a pasta da biblioteca. A pasta pode ter sido movida, apagada ou ter mudado de nome.
home-looking-line = Eles vão aparecer aqui
home-looking-note = Com muitos livros, isso pode levar alguns minutos.
home-looking-title = Procurando livros
home-open-library-prompt = Abra um livro na Biblioteca para começar a ler
home-page-of = Página { $page } de { $pages }
home-send-books = Enviar livros por Wi-Fi
home-send-books-line = De um celular ou computador
# Beside the cover of a book that isn’t started.
home-start-reading = Começar a ler
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = { $time } até o fim
# The name of the page Home, on the bar at the bottom.
home-title = Início
# A book of a series, on Home.
home-volume = Volume { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Lido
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
library-action-finished = Lido
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Abandonado
library-action-move = Mover
library-action-open = Abrir
library-action-select = Selecionar
library-action-synopsis = Sinopse
# A button: to the page before.
library-back = Voltar
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Navegar por
library-browse-files = Pastas e arquivos
library-browse-show = Mostrar
library-browse-sort = Ordenar
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Manter ambos
library-count-finished =
    { $count ->
        [one] { $count } lido
       *[other] { $count } lidos
    }
library-count-items =
    { $count ->
        [one] 1 item
       *[other] { $count } itens
    }
library-count-other-files =
    { $count ->
        [one] 1 outro arquivo
       *[other] { $count } outros arquivos
    }
# While the contents of a folder are counted.
library-counting = Contando…
library-delete-book-error = Não foi possível apagar o livro: { $error }
library-delete-book-text = O livro será apagado deste { $device }, junto com a posição de leitura.
library-delete-folder-books =
    { $count ->
        [one] A pasta e o livro dela serão apagados deste { $device }, junto com a posição de leitura.
       *[other] A pasta e os { $count } livros dela serão apagados deste { $device }, junto com a posição de leitura em cada um.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = A pasta e todo o conteúdo dela serão apagados deste { $device }: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] A pasta está vazia. Ela será apagada deste { $device }.
        [1] A pasta e a pasta vazia dentro dela serão apagadas deste { $device }.
       *[other] A pasta e as { $count } pastas vazias dentro dela serão apagadas deste { $device }.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Removidos antes da interrupção: { $books }.
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = Ela também contém: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] Estes itens serão apagados deste { $device }: { $items }.
        [1] Estes itens serão apagados deste { $device }, junto com a posição de leitura no livro: { $items }.
       *[other] Estes itens serão apagados deste { $device }, junto com a posição de leitura em cada livro: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] Apagar { $count } item?
       *[other] Apagar { $count } itens?
    }
library-delete-title = Apagar “{ $name }”?
library-deleted-book-keep-sidecar = “{ $name }” foi apagado, mas não foi possível remover os respectivos dados do KOReader
# $items is library-count-items: “3 items”.
library-deleted-items = Itens apagados: { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = Itens apagados: { $items } (dados do KOReader mantidos: { $books })
library-deleted-name = Item apagado: “{ $name }”
# While it works, here and in the other short texts with “…”.
library-deleting = Apagando…
library-empty-folder = Esta pasta está vazia
library-empty-folder-line = Para mover um livro para cá, segure-o na biblioteca e escolha Mover.
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = Não há gêneros. Os gêneros são extraídos das tags dos livros: temas EPUB, tags do calibre e tags Markdown.
library-empty-group = Este grupo está vazio
library-empty-series = Não há séries. As séries são extraídas dos metadados EPUB, FB2 e do calibre.
library-finding-books = Procurando livros
library-finish-body =
    { $count ->
        [one] O livro ainda não lido será marcado como lido. A posição de leitura é mantida.
       *[other] Os { $count } livros ainda não lidos serão marcados como lidos. A posição de leitura em cada um é mantida.
    }
library-finish-body-uncounted = Os livros ainda não lidos serão marcados como lidos. A posição de leitura em cada um é mantida.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] Marcar { $count } item como lido?
       *[other] Marcar { $count } itens como lidos?
    }
library-finish-title = Marcar “{ $name }” como lido?
# The answer that does it, under library-finish-title.
library-finish-answer = Lido
library-finished-of = Lidos: { $finished } de { $books }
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
library-loading-states = Carregando os estados de leitura…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Marcado como abandonado
library-marked-finished = Marcado como concluído
library-marked-books-finished =
    { $count ->
        [one] { $count } livro marcado como lido
       *[other] { $count } livros marcados como lidos
    }
library-marked-books-unfinished =
    { $count ->
        [one] { $count } livro marcado como não lido
       *[other] { $count } livros marcados como não lidos
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] { $count } livro em “{ $name }” marcado como lido
       *[other] { $count } livros em “{ $name }” marcados como lidos
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] { $count } livro em “{ $name }” marcado como não lido
       *[other] { $count } livros em “{ $name }” marcados como não lidos
    }
library-marked-unfinished = Marcado como não concluído
library-marking-progress = Atualizando o estado de “{ $name }”…
library-marking-several = Marcando…
library-missing-folders-hint =
    { $count ->
        [1] Escolha as pastas de novo ou, se ela já voltou, toque em Atualizar.
       *[other] Escolha as pastas de novo ou, se elas já voltaram, toque em Atualizar.
    }
library-missing-folders-line1 =
    { $count ->
        [1] O { -app-name } não encontra a pasta da biblioteca { $paths }. A pasta pode ter sido movida, apagada ou ter mudado de nome.
       *[other] O { -app-name } não encontra as pastas da biblioteca { $paths }. As pastas podem ter sido movidas, apagadas ou ter mudado de nome.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = Sendo movida
library-move-cancelled =
    { $skipped ->
        [0] Movidos: { $moved } de { $total } · os demais ficaram no mesmo local
       *[other] Movidos: { $moved } de { $total } · ignorados: { $skipped } · os demais ficaram no mesmo local
    }
# What is asked, on the bar at the bottom.
library-move-choose = Escolha uma pasta
# A button.
library-move-here = Mover para cá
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
library-not-finished = Não lido
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Tirar do Início
# A short message: the open book’s file is gone.
library-open-book-removed = O livro foi removido
library-open-state-unreadable = Não foi possível ler a posição de leitura salva deste livro. Tente novamente em instantes.
# Why is on the line under it.
library-cannot-open = Não foi possível abrir “{ $name }”
library-looking = Procurando livros…
# A group of the books that fit in no other.
library-other-books = Outros livros
# A button on a held book: keep it on Home.
library-pin = Fixar
library-pin-limit =
    { $max ->
        [one] Você pode fixar até { $max } livro. Desafixe um primeiro.
       *[other] Você pode fixar até { $max } livros. Desafixe um primeiro.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Fixado no Início
library-removed-from-home = Removido do Início
# A button on a held folder: one short word.
library-rename = Renomear
# A button: looks for books once more.
library-rescan = Atualizar
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Só os dados do KOReader
library-same-name-file = Um arquivo com esse nome
library-same-name-folder = Uma pasta com esse nome
# A switch: the next answer counts for the rest too.
library-same-name-others = Fazer o mesmo com os demais
library-same-name-progress = Movidos: { $moved } de { $total }
library-same-name-skip = Pular
library-same-name-stop = Parar aqui
library-same-name-title = { $name } já existe lá
library-save-choices-error = Não foi possível salvar a ordenação e a visualização: { $error }
library-save-nav-error = Não foi possível salvar a navegação na biblioteca: { $error }
library-save-status-error = Não foi possível salvar o estado de leitura: { $error }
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
library-search-everywhere = Pesquisar todos os livros
library-search-nothing-line = Tente menos letras ou outro título ou autor.
library-search-placeholder = Título, autor, série ou gênero
# A button: takes an earlier search off the list.
library-search-remove = Remover
library-search-remove-all = Remover tudo
# A title and a button.
library-search-title = Buscar
library-selection-changed = A seleção mudou. Volte a selecionar.
library-selection-count =
    { $count ->
        [one] 1 selecionado
       *[other] { $count } selecionados
    }
library-selection-hint = Toque em um livro ou pasta para selecionar
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Lido
library-synopsis-empty = Este livro não tem sinopse
library-synopsis-empty-sheet = Este livro não tem sinopse.
library-synopsis-error = Não foi possível ler a sinopse: { $error }
# The name of the page Library.
library-title = Biblioteca
library-unfinish-body =
    { $count ->
        [one] O livro será marcado como não lido. Ele abre onde a leitura parou.
       *[other] Os { $count } livros serão marcados como não lidos. Cada um abre onde a leitura parou.
    }
library-unfinish-body-uncounted = Os livros serão marcados como não lidos. Cada um abre onde a leitura parou.
library-unfinish-title = Marcar como não lido?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Não lido
library-unpinned = Desafixado do Início
# A short message after Rescan.
library-updated = Biblioteca atualizada
# How the library looks: as covers, or as a list.
library-view-covers = Capas
library-view-list = Lista
