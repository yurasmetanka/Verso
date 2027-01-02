### Verso UI Localization (Bulgarian)
### To add a new language, copy this file to `crates/verso/locales/<code>.ftl`,
### set `locale-name` to its autonym, and translate the messages.
### TRANSLATING.md at the top of the repository explains the details.

## Locale Metadata

locale-name = Български
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Отказ
# On the keyboard: closes it.
action-done = Готово
action-ok = ОК
action-save = Запазване
common-cancel = Отказ
common-close = Затваряне
# A button that shows more about it.
common-details = Подробности
common-ok = ОК
common-try-again = Опитайте отново
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Изкл.
# The same for one that is on.
switch-on = Вкл.

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = яну
month-short-2 = фев
month-short-3 = мар
month-short-4 = апр
month-short-5 = май
month-short-6 = юни
month-short-7 = юли
month-short-8 = авг
month-short-9 = сеп
month-short-10 = окт
month-short-11 = ное
month-short-12 = дек
# The name of a month alone or before the year: “January 2026”.
month-long-1 = януари
month-long-2 = февруари
month-long-3 = март
month-long-4 = април
month-long-5 = май
month-long-6 = юни
month-long-7 = юли
month-long-8 = август
month-long-9 = септември
month-long-10 = октомври
month-long-11 = ноември
month-long-12 = декември
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = януари
month-genitive-2 = февруари
month-genitive-3 = март
month-genitive-4 = април
month-genitive-5 = май
month-genitive-6 = юни
month-genitive-7 = юли
month-genitive-8 = август
month-genitive-9 = септември
month-genitive-10 = октомври
month-genitive-11 = ноември
month-genitive-12 = декември
date-release = { $day } { $month } { $year } г.
clock-date = { $day } { $month } { $year } г.
clock-date-short = { $day } { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } пр.об.
clock-pm = { $time } сл.об.
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = днес в { $time }
clock-since-yesterday = вчера в { $time }
clock-since-month-day = { $day } { $month }
clock-since-date = { $day } { $month } { $year } г.
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = днес
clock-ago-yesterday = вчера
clock-ago-days =
    { $count ->
        [one] преди { $count } ден
       *[other] преди { $count } дни
    }

## Shared Formatting: Durations, Sizes & Domain Labels

# Lengths of time, here and to duration-hours-min. Very little room: use the shortest usual form.
duration-under-min = < 1 мин
duration-min = { $minutes } мин
duration-hours = { $hours } ч
duration-hours-min = { $hours } ч { $minutes } мин
# How two things of a list are joined: “time left, pages left”. $first can be several,
# joined already. For the last two parts of a sentence there is library-list-and.
list-comma = { $first }, { $next }
# A size: “1.2 GB”.
size-gb = { $value } ГБ
size-mb = { $value } МБ
# A series and the book’s number in it.
book-series-number = { $series } · Книга { $number }
# How the library is grouped: names of lists, here and to browse-status.
browse-folders = Папки
browse-all-books = Всички книги
browse-authors = Автори
browse-series = Серии
browse-genres = Жанрове
browse-status = Състояние
browse-count-folders =
    { $count ->
        [one] { $count } папка
       *[other] { $count } папки
    }
browse-count-books =
    { $count ->
        [one] { $count } книга
       *[other] { $count } книги
    }
browse-count-authors =
    { $count ->
        [one] { $count } автор
       *[other] { $count } автори
    }
browse-count-series =
    { $count ->
        [one] { $count } серия
       *[other] { $count } серии
    }
browse-count-genres =
    { $count ->
        [one] { $count } жанр
       *[other] { $count } жанра
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Чете се
status-not-started = Незапочната
status-finished = Прочетена
status-gave-up = Изоставена
library-unknown-author = Неизвестен автор
# A group of the books that have no series.
library-not-in-a-series = Без серия
# In place of a book’s language.
library-language-unknown = Неизвестен
library-language-detected = { $language } (разпознат)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (разпознат; отбелязан: { $tagged })
language-name-af = Африканс
language-name-ak = Акан
language-name-sq = Албански
language-name-am = Амхарски
language-name-ar = Арабски
language-name-hy = Арменски
language-name-az = Азербайджански
language-name-eu = Баски
language-name-be = Беларуски
language-name-bn = Бенгалски
language-name-bs = Босненски
language-name-br = Бретонски
language-name-bg = Български
language-name-my = Бирмански
language-name-ca = Каталонски
language-name-zh = Китайски
language-name-hr = Хърватски
language-name-cs = Чешки
language-name-da = Датски
language-name-nl = Нидерландски
language-name-en = Английски
language-name-eo = Есперанто
language-name-et = Естонски
language-name-fo = Фарьорски
language-name-fi = Фински
language-name-fr = Френски
language-name-fy = Фризийски
language-name-gl = Галисийски
language-name-ka = Грузински
language-name-de = Немски
language-name-el = Гръцки
language-name-gu = Гуджарати
language-name-he = Иврит
language-name-hi = Хинди
language-name-hu = Унгарски
language-name-is = Исландски
language-name-id = Индонезийски
language-name-ga = Ирландски
language-name-it = Италиански
language-name-ja = Японски
language-name-jv = Явански
language-name-kn = Каннада
language-name-kk = Казахски
language-name-km = Кхмерски
language-name-ko = Корейски
language-name-ky = Киргизки
language-name-lo = Лаоски
language-name-la = Латински
language-name-lv = Латвийски
language-name-lt = Литовски
language-name-lb = Люксембургски
language-name-mk = Македонски
language-name-ms = Малайски
language-name-ml = Малаялам
language-name-mt = Малтийски
language-name-mr = Маратхи
language-name-mn = Монголски
language-name-ne = Непалски
language-name-no = Норвежки
language-name-nb = Норвежки букмол
language-name-nn = Норвежки нюношк
language-name-oc = Окситански
language-name-or = Одия
language-name-fa = Персийски
language-name-pl = Полски
language-name-pt = Португалски
language-name-pa = Панджаби
language-name-ro = Румънски
language-name-ru = Руски
language-name-gd = Шотландски келтски
language-name-sr = Сръбски
language-name-sn = Шона
language-name-si = Сингалски
language-name-sk = Словашки
language-name-sl = Словенски
language-name-es = Испански
language-name-sw = Суахили
language-name-sv = Шведски
language-name-tl = Тагалог
language-name-tg = Таджикски
language-name-ta = Тамилски
language-name-tt = Татарски
language-name-te = Телугу
language-name-th = Тайландски
language-name-tr = Турски
language-name-tk = Туркменски
language-name-uk = Украински
language-name-ur = Урду
language-name-uz = Узбекски
language-name-vi = Виетнамски
language-name-cy = Уелски
language-name-yi = Идиш
language-name-zu = Зулу
# What books are sorted by, here and to sort-recently-added.
sort-title = Заглавие
sort-author = Автор
sort-series = Серия
sort-recently-read = Наскоро четени
sort-recently-added = Наскоро добавени
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Автор
bar-item-percent = Процент
bar-item-book-page = Страница в книгата
bar-item-battery = Батерия
reader-bar-pages-left =
    { $count ->
        [one] остава { $count } страница
       *[other] остават { $count } страници
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] ост. { $count } стр.
       *[other] ост. { $count } стр.
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, панел { $number } от { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, част { $number } от { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = { $time } до края на главата
reader-bar-time-left-book = { $time } до края на книгата
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Маркиране
annotation-style-underline = Подчертан
annotation-style-strikethrough = Зачертаване
color-yellow = Жълто
color-orange = Оранжево
color-blue = Синьо
color-pink = Розово
color-green = Зелено
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = Изкл.
auto-rotate-portrait = Портрет
auto-rotate-landscape = Пейзаж
auto-rotate-all = Всички

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = Wi-Fi е изключен. Включете го, за да проверите.
update-err-not-connected = Wi-Fi още не се е свързал с мрежа.
update-err-no-connection = Не може да се свърже с Wi-Fi. Проверете дали има запазена мрежа в обхват.
update-err-timeout = Сървърът за актуализации отговаря твърде дълго.
update-err-unreachable = Сървърът за актуализации е недостъпен. Мрежата има ли връзка с интернет?
update-err-tls = Не може да се установи защитена връзка. Проверете датата и часа на { $device }.
update-err-not-found = На сървъра за актуализации не е намерена версия.
update-err-http-status = Сървърът за актуализации има проблем (грешка { $code }).
update-err-too-large = Сървърът за актуализации изпрати неочаквано голям файл.
update-err-insecure = Адресът за актуализации не е защитен (HTTPS).
update-err-fetch-other = Информацията за версията не може да бъде изтеглена.
update-err-no-keys = Тази компилация няма ключове за версии, затова не може да проверява.
update-err-needs-newer = Тази версия изисква по-нов { -app-name }. Инсталирайте я ръчно.
update-err-manifest = Информацията за версията е повредена.
update-err-unsigned = Версията не е подписана от { -app-name } и затова е пренебрегната.
update-err-stale = Сървърът предложи по-стара версия от предишната и затова тя е пренебрегната.
update-err-unread = Записите за актуализации на { -app-name } не могат да бъдат прочетени. Опитайте отново след минута.
# What went wrong with the last check, a sentence.
update-err-unknown = Последната проверка е неуспешна.
update-status-checking = Проверява се…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Последен опит: { $tried }. { $error }
update-status-error-checked = { $error } Последна проверка: { $checked }.
update-status-error-tried-checked = Последен опит: { $tried }. { $error } Последна проверка: { $checked }.
update-status-available = { -app-name } { $version } е наличен, { $size } за изтегляне.
update-status-available-checked = { -app-name } { $version } е наличен, { $size } за изтегляне. Последна проверка: { $checked }.
update-status-available-skipped = { -app-name } { $version } е наличен, { $size } за изтегляне. Пропуснахте го.
update-status-available-skipped-checked = { -app-name } { $version } е наличен, { $size } за изтегляне. Пропуснахте го. Последна проверка: { $checked }.
update-status-from-file = { -app-name } { $version } е готов за инсталиране от файл на { $device }.
update-status-from-file-blocked = { -app-name } { $version } е на { $device }, но за инсталирането са нужни още файлове.
update-status-up-to-date = Актуален. Последна проверка: { $checked }.
update-status-never-checked = Още не е проверявано.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = Wi-Fi е изключен
update-dl-title-not-connected = Wi-Fi не е свързан
update-dl-title-no-connection = Не може да се свърже с Wi-Fi
update-dl-title-tls = Не може да се установи защитена връзка
update-dl-title-server = Сървърът за актуализации е недостъпен
update-dl-title-verification = Актуализацията не премина проверка
update-dl-title-refused = Тази актуализация не може да се инсталира
update-dl-title-unread = Записите за актуализации не могат да се прочетат
update-dl-title-low-battery = Батерията е слаба
update-dl-title-no-space = Няма достатъчно място
update-dl-title-up-to-date = Вече е актуален
update-dl-title-newer = Излезе по-нова версия
update-dl-title-update-first = Първо актуализирайте { -app-name }
update-dl-title-already-installed = Вече е инсталирано
update-dl-title-unavailable = Не е налично
update-dl-title-already-removed = Вече е премахнато
update-dl-title-stopped = Изтеглянето е спряно
update-dl-title-save = Актуализацията не може да се запази
update-dl-title-cancelled = Актуализацията е отказана
update-dl-err-wifi-off-place = Включете Wi-Fi от Настройки → Общи → Wi-Fi и опитайте отново.
update-dl-err-not-connected = Wi-Fi е включен, но още не се е присъединил към мрежа. Опитайте отново след малко.
update-dl-err-manifest = Информацията за версията беше повредена, затова нищо не е изтеглено. Опитайте отново по-късно.
update-dl-err-unsigned = Версията не е подписана от { -app-name }, затова нищо не е изтеглено.
update-dl-err-low-battery = Батерията е на { $percent }%. Заредете я до { $min }% или включете зарядно, за да актуализирате.
update-dl-err-no-space = Актуализацията изисква още { $size } място на { $device }. Премахнете няколко книги и опитайте отново.
update-dl-err-disk-full = Хранилището на { $device } се напълни по време на изтеглянето. Премахнете няколко книги и опитайте отново.
update-dl-err-up-to-date = { -app-name } вече е актуален.
update-dl-err-release-changed = Междувременно излезе { -app-name } { $version }. Актуализирайте отново, за да я получите.
update-dl-err-module-update-first = Това изтегляне изисква най-новия { -app-name }. Актуализирайте { -app-name } и опитайте отново.
update-dl-err-module-installed = Това изтегляне вече е инсталирано.
update-dl-err-module-unknown = Това изтегляне вече не се предлага.
update-dl-err-not-installed = Това изтегляне не е инсталирано.
update-dl-err-network = Изтеглянето беше прекъснато. Опитайте отново, за да продължи.
update-dl-err-damaged = Изтеглената актуализация беше повредена, затова нищо не е променено. Опитайте отново по-късно.
update-dl-err-storage = Актуализацията не може да се запази в хранилището на { $device }.
update-dl-err-cancelled = Актуализацията е отказана.
update-dl-title-part-damaged = Копиран файл е повреден
update-dl-title-files-changed = Променен файл
update-dl-title-blocked = Липсват файлове
update-dl-err-part-damaged = { $file } е повреден, затова нищо не е променено. Копирайте го отново.
update-dl-err-files-changed = Файлът е променен или премахнат. Копирайте го отново на { $device }.
# $files is a list of file names.
update-dl-err-blocked = До актуализацията липсват файлове: { $files }. Първо ги копирайте там.
dict-dl-err-not-found = Списъкът с речници не е намерен на сървъра.
dict-dl-err-http-status = Сървърът за речници има проблем (грешка { $code }).
dict-dl-err-unreachable = Сървърът за речници е недостъпен. Мрежата има ли връзка с интернет?
dict-dl-err-catalog-newer = Списъкът с речници изисква по-нов { -app-name }.
dict-dl-err-catalog-damaged = Списъкът с речници е повреден.
dict-dl-err-catalog-unsigned = Списъкът с речници не е подписан от { -app-name } и затова е пренебрегнат.
dict-dl-err-stale = Сървърът изпрати по-стар списък с речници и затова той е пренебрегнат.
dict-dl-err-not-offered = Този речник вече не се предлага.
dict-dl-err-update-verso = Този речник изисква { -app-name } { $version } или по-нов.
dict-dl-err-low-battery = Батерията е на { $percent }%. Заредете до { $min }% или включете зарядно.
dict-dl-err-no-space = Нужни са { $needed } свободно място, а има { $free }. Първо премахнете няколко книги или речника.
dict-dl-err-disk-full = Хранилището се напълни. Освободете място и опитайте отново.
dict-dl-err-download = Изтеглянето е спряно. Опитайте отново, за да продължи от мястото, на което е спряло.
dict-dl-err-damaged = Изтеглянето беше повредено, затова нищо не е инсталирано. Опитайте отново.
dict-dl-err-storage = Речникът не може да се запази: { $error }
dict-dl-err-not-installed = Този речник не е инсталиран.
dict-dl-err-cancelled = Отказано.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Грешно потребителско име или парола
sync-err-forbidden = Сървърът отказа достъп
sync-err-too-many-requests = Сървърът е зает
sync-err-status = Сървърът отговори { $code }
sync-err-network = Сървърът е недостъпен: { $error }
sync-err-unreadable = Отговорът на сървъра не може да се прочете
sync-err-not-sync-server = Адресът отговори, но не като сървър за синхронизиране: проверете го
sync-err-conflict = Друго устройство има по-нова позиция
sync-err-not-kept = Сървърът не запази позицията: проверете адреса и потребителското име
sync-err-off = Синхронизирането на напредъка е изключено
sync-err-no-login = Няма зададен вход за сървъра
sync-err-storage = Запазеното състояние на синхронизиране не може да се прочете
sync-addr-spaces = Адресът не може да съдържа интервали
sync-addr-scheme = Адресът трябва да започва с https:// или http://
translate-key-too-long = API ключът е твърде дълъг.
translate-key-invalid = Това не прилича на API ключ за DeepL.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = Wi-Fi не може да се изключи
net-err-wifi-on = Wi-Fi не може да се включи
net-err-bluetooth-switch = Bluetooth не може да се превключи
net-err-bluetooth-on = Bluetooth не може да се включи
net-err-bluetooth-off = Bluetooth не може да се изключи
net-err-wifi-ssh = Wi-Fi или SSH не могат да се превключат
net-err-ssh-stop-wifi-on = SSH не може да се спре. Wi-Fi остава включен.
net-err-ssh-start = SSH не може да се стартира
net-err-ssh-stop = SSH не може да се спре
ssh-not-installed = Не е инсталиран ({ $path } липсва)
ssh-no-keys = Няма SSH ключове: добавете един в { $path }

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = Изход от { -app-name }?
# A button: closes the app.
exit-button = Изход
exit-home-opens = Отваря се началният екран на { $device }.
# A button: doesn’t exit.
exit-stay = Оставане
exit-ssh-on-title = SSH още е включен
exit-ssh-on-message = Продължава да работи и след изхода, затова други устройства пак могат да се свързват.
exit-ssh-turning-off = SSH се изключва…
exit-ssh-off-and-exit = Изключване и изход
exit-ssh-leave-on = Изход без изключване
exit-ssh-off-failed = SSH не може да се изключи. Опитайте отново или излезте, без да го изключвате.
exit-dictionary-busy = Настройките на речника още се запазват. Опитайте отново след малко.
usb-connected-title = Свързано с компютър
usb-connected-message = За да копирате файлове, първо излезте. Ако { $device } само се зарежда, продължете да четете.
# A button: closes the question.
usb-keep-reading = Продължаване на четенето
sleep-refused-downloading = Не може да заспи, докато се изтегля актуализация
sleep-refused-kept-awake = Не може да заспи, докато „Без заспиване“ е включено
sleep-refused-failed = { $device } не може да премине в режим на заспиване
# A short message; $name is the file’s.
report-saved = Отчетът е запазен: { $name }
report-failed = Отчетът за проблем не може да се създаде
report-saved-title = Отчетът е запазен
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = За изпращане сканирайте това или отворете:
# $path is the report’s file.
report-send-attach = Прикачете { $path } там. Копирайте го с Wi-Fi пренос → Файлове → Отчети или през USB. Имената на книгите са премахнати, но всеки може да прочете публикуваното там.
screenshot-in =
    { $count ->
        [one] Екранна снимка след { $count } секунда
       *[other] Екранна снимка след { $count } секунди
    }
screenshot-still-saving = Предишната екранна снимка още се запазва
screenshot-save-failed = Екранната снимка не може да се запази
screenshot-saved = Екранната снимка е запазена: { $name }
screenshot-no-space = Няма достатъчно място за екранна снимка
screenshot-frozen = Не може да се запази, докато { -app-name } се рестартира
toast-save-auto-rotate-failed = Автоматичното завъртане не може да се запази
toast-save-auto-brightness-failed = Автоматичната яркост не може да се запази
toast-auto-brightness-refused = Kindle не включи автоматичната яркост
toast-save-dark-mode-failed = Тъмният режим не може да се запази
toast-save-page-animation-failed = Анимацията при обръщане на страница не може да се запази
toast-save-page-buttons-failed = Бутоните за страници не могат да се запазят
toast-save-page-taps-failed = Докосването на страница не може да се запази
# Taps on the page of a book were turned off.
toast-only-swipes = Вече само с плъзгане. Плъзнете нагоре за менюто.
toast-save-swipe-flashes-failed = Приплъзването вместо мигане не може да се запази
toast-save-deep-blacks-failed = Плътното черно не може да се запази
toast-save-orientation-failed = Ориентацията не може да се запази
toast-creating-report = Създава се отчет за проблем…
toast-sync-setup-first = Първо настройте синхронизирането на напредъка от Настройки
toast-syncing = Синхронизиране…
# A short message after sync.
toast-synced = Синхронизирано
untested-title = Още не е тествано на { $device }
untested-message-place = { $model } още не е тестван. Ако нещо изглежда нередно: Настройки → Общи → Помощ → Отчет за проблем.
# A page of Settings for developers.
developer-title = За разработчици
developer-keep-awake = Без заспиване
developer-keep-awake-note = Няма неактивно заспиване, докато { $device } не се рестартира. Бутонът за захранване и калъфът за заспиване не работят междувременно.
developer-keep-awake-error = „Без заспиване“ не може да се промени

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Опресни
tile-transfer = Wi-Fi пренос
# The same where the tile is narrow.
tile-transfer-short = Пренос
tile-calibre = Calibre
tile-settings = Настройки
# Puts the device to sleep.
tile-sleep = Заспиване
# Also a row of Settings, General: closes the app.
tile-exit = Изход
# Saves a problem report.
tile-report = Отчет
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Снимка
# Opens the page about the device.
tile-about = За { -app-name }
drawer-checking = Проверка…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Тъмен
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Завъртане
# The page slides when it is turned.
drawer-tile-animation = Анимация
# The two page buttons change places.
drawer-tile-swap-keys = Размяна
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Докосване
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Без мигане
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Плътно черно
# A button: syncs the place with other devices now.
drawer-tile-sync = Синхр.
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Авто
# The title of the choice that Rotate opens.
drawer-rotation = Завъртане
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Портрет
rotation-upside-down = Обърнато
rotation-left-up = Лявата горе
rotation-right-up = Дясната горе
rotation-left-up-note = „Лявата горе“: лявата страна на { $device } отива нагоре.
rotation-auto-rotate = Автозавъртане
# A key of the keyboard: starts the search. One word.
keyboard-search = Търсене
keyboard-languages-heading = Езици на клавиша с глобус
# The page of a list: “2 of 5”.
pager-counter = { $current } от { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = Този текст не може да се оформи: { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Назад
# The title of a book’s table of contents.
contents-title = Съдържание
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Бележки под линия и в края
contents-notes-out = Извън напредъка
# In place of the list.
contents-loading = Зареждане на съдържанието…
contents-empty = Тази книга няма съдържание
contents-count-in = Отчитане в напредъка
contents-leave-out = Извън напредъка
contents-entry-pages =
    { $count ->
        [one] { $count } страница
       *[other] { $count } страници
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Към нея
footnote-empty = Тази бележка няма текст.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Изрязване на полетата
page-view-contrast = Контраст
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Показване
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Страница
page-view-width = Ширина
page-view-columns = Колони
page-view-grid = Мрежа
page-view-panels = Панели
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = Отдясно наляво

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = Хранилище на { $device }
folder-add-action = Добавяне на тази папка
folder-use-instead = Използване на тази папка вместо това
folder-overridden = Папките на библиотеката са зададени чрез VERSO_BOOKS.
folder-library-add-note = Книгите в тази папка и нейните подпапки ще се показват във вашата библиотека.
folder-library-narrow-note = Библиотеката ви ще показва само тази папка вместо { $outer }.
folder-library-already = Тази папка вече е във вашата библиотека.
# A short message; $name is a folder.
folder-added = Добавена е { $name }
folder-library-uses = Библиотеката вече използва { $name }
folder-save-library-error = Папките на библиотеката не могат да се запазят
folder-open-error = Тази папка не може да се отвори.
# A button: goes to the folder this one is in.
folder-up-to = Нагоре до { $folder }
# In place of the list.
folder-no-subfolders = Няма подпапки
folder-choice-no-books = На { $device } още няма книги. Могат да се четат EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, комикси и Markdown, но не и книги с DRM. Изпратете няколко през Wi-Fi от компютър или телефон.
folder-choice-loose-cap = 1000+ книги са пръснати на най-горното ниво на { $device }, извън всяка папка, където { -app-name } не търси. Преместете ги в папка през USB или с Файлове в Wi-Fi пренос.
folder-choice-loose =
    { $count ->
        [one] { $count } книга е пръсната на най-горното ниво на { $device }, извън всяка папка, където { -app-name } не търси. Преместете я в папка през USB или с Файлове в Wi-Fi пренос.
       *[other] { $count } книги са пръснати на най-горното ниво на { $device }, извън всяка папка, където { -app-name } не търси. Преместете ги в папка през USB или с Файлове в Wi-Fi пренос.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = Няма книги
folder-choice-cap-books = 1000+ книги
folder-choice-books-count =
    { $count ->
        [one] { $count } книга
       *[other] { $count } книги
    }
folder-choice-looking = Търсене на книги на { $device }…
folder-choice-inside-chosen = Намира се в { $folder }, която е избрана
folder-choice-keep-one = Оставете поне една папка
dict-folder-verso-always = Това е папката за речници на { -app-name }, която винаги е включена.
dict-folder-already = Вече е във вашите папки за речници като „{ $name }“.
dict-folder-max =
    { $max ->
        [one] Може да се търси най-много в { $max } папка. Първо премахнете една.
       *[other] Може да се търси най-много в { $max } папки. Първо премахнете една.
    }
dict-folder-search-note = { -app-name } ще търси в тази папка и нейните подпапки за речници StarDict.
dict-folder-already-simple = Вече е във вашите папки за речници.
dict-folder-save-error = Папките за речници не могат да се запазят
# The title of a page: the folders with dictionaries.
dict-folders-title = Папки за речници
dict-folders-add-koreader = Добавяне на папката на KOReader
# A button: reads the folders once more.
dict-folders-look-again = Ново търсене
dict-folders-add-search = Добавяне на папка с речници
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Изтегляния
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = Няма речници
dict-folders-count =
    { $count ->
        [one] { $count } речник
       *[other] { $count } речника
    }
dict-folders-not-installed = Не е инсталиран
dict-folders-not-found = Не е намерена
dict-folders-unreadable = Не всичко може да се прочете · { $count }
dict-folders-limit = Твърде много файлове · { $count }
dict-folders-always-included = Винаги включена · { $status }
dict-folders-limit-detail = { -app-name } спря сканирането тук, затова може да липсват някои речници.
dict-folders-verso-detail = { -app-name } винаги търси в собствената си папка. Копирайте речници StarDict тук, във всяка подпапка.
dict-folders-config-error = Настройките на папките за речници не могат да се прочетат, затова се търси само в папката на { -app-name }. Добавянето на папка ги замества. { $error }
dict-folders-note = { -app-name } търси в тези папки и техните подпапки. Премахването на папка не изтрива нищо. Докоснете папка за подробности.
# A short message; $name is a folder.
dict-folder-removed = Премахната е { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = Данните на KOReader не могат да се прочетат.
ko-import-failed = Не може да се импортира от KOReader.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }, после не може да се запази: { $error }.

    Стартирайте импортирането отново, за да завършите останалото.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = Нищо не е импортирано от KOReader
ko-import-done-progress =
    { $count ->
        [one] Импортиран е напредъкът от KOReader за { $count } книга
       *[other] Импортиран е напредъкът от KOReader за { $count } книги
    }
ko-import-done-highlights =
    { $count ->
        [one] Импортирани са маркировките от KOReader за { $count } книга
       *[other] Импортирани са маркировките от KOReader за { $count } книги
    }
ko-import-done-both =
    Импортирани са от KOReader: { $progress ->
        [one] напредъкът за { $progress } книга
       *[other] напредъкът за { $progress } книги
    }, { $highlights ->
        [one] маркировките за { $highlights } книга
       *[other] маркировките за { $highlights } книги
    }
ko-import-partial-progress =
    { $total ->
        [one] Импортиран е напредъкът на { $done } от { $total } книга
       *[other] Импортиран е напредъкът на { $done } от { $total } книги
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] Импортирани са маркировките на { $highlights-done } от { $highlights-total } книга
       *[other] Импортирани са маркировките на { $highlights-done } от { $highlights-total } книги
    }
ko-import-partial-both =
    { $total ->
        [one] Импортирани са напредъкът на { $done } от { $total } книга
       *[other] Импортирани са напредъкът на { $done } от { $total } книги
    } и { $highlights-total ->
        [one] маркировките на { $highlights-done } от { $highlights-total } книга
       *[other] маркировките на { $highlights-done } от { $highlights-total } книги
    }
ko-import-empty = Не са намерени напредък или маркировки от KOReader.
ko-import-empty-copy = KOReader ги пази до всяка книга. Копирайте папките му заедно с книгите.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } маркировка
       *[other] { $count } маркировки
    }
ko-import-note-count =
    { $count ->
        [one] { $count } бележка
       *[other] { $count } бележки
    }
ko-import-bm-count =
    { $count ->
        [one] { $count } отметка
       *[other] { $count } отметки
    }
ko-import-unreadable =
    { $count ->
        [one] { $count } нечетима книга: { $names }
       *[other] { $count } нечетими книги: { $names }
    }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] { $count } книга не може да се прочете. Сред тях: { $names }
       *[other] { $count } книги не могат да се прочетат. Сред тях: { $names }
    }
ko-import-note-up-to-date = Няма какво да се импортира: { -app-name } вече има всичко.
am-import-read-failed = Данните на четеца на Amazon не могат да се прочетат.
am-import-failed = Не може да се импортира от четеца на Amazon.
am-import-done-none = Нищо не е импортирано от четеца на Amazon
am-import-done-progress =
    { $count ->
        [one] Импортиран е напредъкът от четеца на Amazon за { $count } книга
       *[other] Импортиран е напредъкът от четеца на Amazon за { $count } книги
    }
am-import-empty = Не е намерен напредък от четеца на Amazon.
am-import-empty-note = Четецът на Amazon пази позицията във всяка книга във формат KFX, AZW3 или MOBI, отворена в него. Защитените книги показват напредъка си и без това.
am-import-note = Само позицията във всяка книга. Маркировките и бележките остават в четеца на Amazon.

## Updates, Rollback & What’s New

update-blocked = Стартирайте { -app-name } нормално, за да инсталирате актуализации.
# A button: installs the update.
update-action = Актуализиране
# A button: closes the question.
update-later = По-късно
# The question before an update, and the line under it for a download.
update-question-title = Актуализиране до { -app-name } { $version }?
update-question-size = За изтегляне: { $size }.
update-no-notes = Няма бележки за тази версия.
update-file-parts = Инсталират се и: { $names }
# $files is a list of file names.
update-file-blocked = До файла zip липсват файлове: { $files }. Първо ги копирайте там или премахнете това изтегляне от Изтегляния.
# The title of a page: optional parts of the app.
downloads-title = Изтегляния
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = Инсталира се { $name }
update-removing-module = Премахва се { $name }
update-refused-title = Не може да се рестартира
update-refused-body = { -app-name } не можа да запази състоянието на четене, затова остана отворен. Актуализацията е изтеглена и ще се инсталира при следващия опит.
update-preparing = Подготовка…
update-restarts-soon = { -app-name } ще се рестартира след малко.
# A title: the app is being updated.
update-to-version = Актуализиране до { $version }
update-note-unchanged = Нищо не е променено: { -app-name } { $version } остава инсталиран.
go-back-title = Връщане към { -app-name } { $version }?
# A button: goes back to the older version.
go-back-confirm = Връщане
go-back-message = { -app-name } ще се рестартира с версия { $previous } и повече няма да предлага { $current }. Книгите, настройките и позициите ви за четене остават непроменени.
go-back-going = Връщане…
# A button: keeps the newer version.
go-back-stay = Оставане на { $version }
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = Спря с грешка { $code } при стартиране.
rollback-reason-abort = Спря поради вътрешна грешка при стартиране.
rollback-reason-signal = Срина се при стартиране (сигнал { $signal }).
rollback-reason-hang = Не се отвори в рамките на две минути.
rollback-reason-interrupted = Беше прекъсната два пъти при стартиране, например от рестартиране.
rollback-reason-install = Файловете ѝ не можаха да бъдат поставени на място.
rollback-reason-other = Стартовият модул даде причина „{ $reason }“.
rollback-download-undone = Изтеглянето е отменено
rollback-module-asked = Промяната в изтеглянията е отменена по ваше желание.
rollback-module-undone = Приложението не стартира след промяната в изтеглянията, затова тя е отменена.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = Версия { $version } остава инсталирана.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Обратно към предишната версия
rollback-title-version = Обратно към { -app-name } { $version }
rollback-asked = Приложението е върнато към версия { $version } по ваше желание.
# The same where its number isn’t known.
rollback-asked-previous = Приложението е върнато към предишната версия по ваше желание.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = Повече няма да предлага { $version }.

## News on Home

# A report of the crash waits to be sent.
news-crash = Приложението се затвори само
news-crash-line = Запазен е отчет
# $place is a folder on the device.
news-crash-text = Отчетът е на { $device }, в { $place }. За изпращане го копирайте през Wi-Fi.
# Under “Back to version …” on Home: why.
news-back-asked = По ваше желание
news-back-download = Приложението не стартира с промяната
news-back-failed-version = Версия { $version } не стартира
# The same where its number isn’t known.
news-back-failed-new = Новата версия не стартира
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = Версия { $version } не стартира.
# The same where its number isn’t known.
rollback-failed-new = Новата версия не стартира.
news-back-not-again = Повече няма да се предлага.
news-updated = Актуализирано до версия { $version }
news-updated-line = Какво е новото
news-untested-line = Помощ при проблем
news-update = Версия { $version } е готова
news-update-line = Новости и актуализация
news-update-from-file = От файл

## Work That Takes a While

# A button: stops the work.
progress-stop = Спиране
update-getting = Изтегля се { -app-name } { $version }
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } от { $total }. След това се рестартира.
update-waits-for-check = Изчаква се проверката…
update-checking = Проверка на файловете…
import-looking = Търсене…
import-looked =
    { $total ->
        [one] Прегледани: { $done } от { $total } книга
       *[other] Прегледани: { $done } от { $total } книги
    }
import-books-done =
    { $total ->
        [one] { $done } от { $total } книга
       *[other] { $done } от { $total } книги
    }
import-highlights-done =
    { $total ->
        [one] Маркировки: { $done } от { $total } книга
       *[other] Маркировки: { $done } от { $total } книги
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } книга с по-нова позиция
       *[other] { $count } книги с по-нова позиция
    }
import-finished =
    { $count ->
        [one] { $count } прочетена книга
       *[other] { $count } прочетени книги
    }
import-given-up =
    { $count ->
        [one] { $count } изоставена книга
       *[other] { $count } изоставени книги
    }
import-open-skipped =
    { $count ->
        [one] { $count } книга е отворена и се пропуска
       *[other] { $count } книги са отворени и се пропускат
    }
import-one-way = Файловете на KOReader не се променят.
# A button: copies the places and highlights here.
import-bring-over = Импортиране
# A button: closes the question.
import-not-now = Не сега
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Преместени: { $done } от { $total }
stopped-deleted = Изтрити: { $done } от { $total }
stopped-marked-finished = Отбелязани като прочетени: { $done } от { $total }
stopped-marked-unfinished = Отбелязани като незавършени: { $done } от { $total }
stopped-move-one = „{ $name }“ не може да се премести. Остава на старото си място.
stopped-move-two = „{ $name }“ не може да се премести, затова преместването спря. Заедно с „{ $other }“ остава на старото си място.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] „{ $name }“ не може да се премести, затова преместването спря. Заедно с още { $count } остава на старото си място.
       *[other] „{ $name }“ не може да се премести, затова преместването спря. Заедно с още { $count } остава на старото си място.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = „{ $name }“ вече е в „{ $folder }“, но не всички данни от KOReader можаха да се преместят, затова преместването спря.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] Още { $count } остава на старото си място.
       *[other] Още { $count } остават на старото си място.
    }
stopped-delete-one = „{ $name }“ не може да се изтрие и още е там.
stopped-delete-two = „{ $name }“ и „{ $other }“ не могат да се изтрият и още са там.
stopped-delete-more =
    { $count ->
        [one] „{ $name }“ и още { $count } не могат да се изтрият и още са там.
       *[other] „{ $name }“ и още { $count } не могат да се изтрият и още са там.
    }
stopped-mark-one = „{ $name }“ не може да се отбележи. Остава без промяна.
stopped-mark-two = „{ $name }“ не може да се отбележи, затова отбелязването спря. Заедно с „{ $other }“ остава без промяна.
stopped-mark-more =
    { $count ->
        [one] „{ $name }“ не може да се отбележи, затова отбелязването спря. Заедно с още { $count } остава без промяна.
       *[other] „{ $name }“ не може да се отбележи, затова отбелязването спря. Заедно с още { $count } остава без промяна.
    }
stopped-skipped =
    { $count ->
        [one] Пропусната е { $count }.
       *[other] Пропуснати са { $count }.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] Вътре е изтрита { $count } книга.
       *[other] Вътре са изтрити { $count } книги.
    }
stopped-sidecars =
    { $count ->
        [one] Данните от KOReader за { $count } изтрита книга са запазени.
       *[other] Данните от KOReader за { $count } изтрити книги са запазени.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Търсене в настройките
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Няма съвпадащи настройки
# A short message over any page of Settings.
settings-save-error = Тази настройка не може да се запази
settings-page-about = Информация за { $device }
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Четене
settings-page-library = Библиотека
settings-page-help = Помощ
settings-page-gestures = Жестове
settings-page-advanced = Разширени
settings-page-dark-mode = Тъмен режим
settings-page-sleep-picture = Изображение за заспиване
settings-page-language = Език
settings-page-library-folders = Папки за книги
# What the page Home of the app shows.
settings-page-home = Начало
# How the covers of books look.
settings-page-covers = Корици
settings-page-text = Текст
settings-page-page-layout = Оформление
settings-page-text-files = Текстови файлове
settings-page-interface-font = Шрифт на интерфейса
interface-font-note = За менютата и бутоните, не за книгите.
settings-page-sync-server = Сървър
settings-page-catalogs = Каталози
# A row and a title; its value is the folder.
settings-page-catalog-folder = Запазване на книги в
settings-page-calibre = calibre
settings-page-calibre-folder = Книгите отиват в
settings-page-screen = Екран
settings-page-sync = Синхрон
settings-page-general = Общи
settings-page-highlights-marks = Маркировки и знаци
settings-page-tapping = Докосване на страница
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Изчистване на екрана
# Which hand holds the device.
settings-page-hand = Ръка при четене
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Езици на клавиатурата
settings-page-prepare = Подготовка на книги
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Настройки: четене
settings-head-library = Настройки: библиотека
settings-head-screen = Настройки: екран
settings-head-sync = Настройки: синхрон
settings-head-general = Общи настройки
# Rows of Settings.
settings-row-calibre = calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Телефон и други четци
settings-row-quick-settings = Бързи настройки
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = От браузър
settings-value-calibre = От calibre на компютър
settings-kw-rotation = ориентация, завъртане, обръщане, пейзаж, портрет, автозавъртане
settings-kw-hand = левичари, лява ръка, дясна ръка, една ръка, страна, панел, зони за допир, зони за докосване
# A row and a title.
settings-short-updates = Актуализации
settings-kw-display = екран, дисплей, ориентация, интерфейс
settings-kw-library = книги, местоположение, папки, папки за книги, добавяне на папка
settings-kw-lookup = справка, дефиниции, речници, превод, речници и превод, управление на речници, stardict, думи
settings-kw-wifi = безжична, мрежа, пренос, Wi-Fi и пренос
settings-kw-updates = версия, надграждане, актуализации, изтегляния
settings-kw-downloads = изтегляния, шрифтове, словоформи, инсталиране, премахване
settings-kw-help = поддръжка, грешка, отчет
settings-kw-gestures = докосване, плъзгане, задържане, пръст, как се, меню, жест
settings-kw-dark-mode = нощ, инверсия, тъмен, остатъчни следи, dark mode
settings-kw-sleep-picture = скрийнсейвър, тапет, картина, снимка, изображение, избрано, фиксирано, единично
settings-kw-language = език, английски, руски, български, интерфейс
settings-kw-translate = deepl, google, превод, преводач
settings-kw-top-drawer = плочки, бързи настройки, панел, горен панел
settings-kw-home = скорошни, статистика, статистика за четене, започване на четене
settings-kw-covers = миниатюри, значки, разтягане, съотношение, полета, четене, процент, точки, ленти за напредък, прегледи на папки
settings-kw-keyboard-layouts = писане, език, клавиатура, подредба, клавиатурни подредби, български, английски, немски, испански, датски, норвежки, шведски, руски, украински, арабски, иврит
settings-kw-text = шрифт, гарнитура, размер, дебелина, удебелен, междуредие, междудумие, контраст, подравняване, двустранно подравняване, абзаци, отстъп, сричкопренасяне, стилове на книгата, css, типография, запазване от книгата, пренебрегване на стиловете
settings-kw-page-layout = полета, ленти, горна лента, долна лента, заглавна част, долна част, линия на напредъка, маркери на глави, лента на състоянието, две страници, пейзаж, настрани, още един ред
settings-kw-pages = номера на страници, страница в книгата, издател, реални страници, номерация, бележки под линия, крайни бележки, бележки, страници, знаци, букви
settings-kw-tap-zones = докосване, обръщане на страници, левичари, половини, отметка, rtl, арабски, иврит, отдясно наляво, зони за допир, зони за докосване, докосване отстрани, прелистване, само плъзгане, по погрешка, случайно
settings-kw-highlights = подчертаване, зачертаване, маркировки, цвят, знак за четене, отметка
settings-kw-text-files = txt, обикновен текст, readme, лиценз, малки
settings-kw-interface-font = гарнитура, потребителски интерфейс, менюта, inter, външен вид, език
settings-kw-server-settings = синхронизиране, настройки на сървъра, bookorbit, koreader, crosspoint, сървър, kosync, позиция, напредък, amazon, телефон, четец
settings-kw-sync-server = синхронизиране, bookorbit, koreader, crosspoint, kosync, адрес, вход, парола, подробности, заглавие, метаданни
settings-kw-refresh = остатъчни следи, мигане, опресняване, e-ink, пълно опресняване, пълно опресняване на страниците на книгата, пълно опресняване на менюта и библиотека
settings-kw-catalogs = opds, calibre, изтегляне на книги
settings-kw-catalog-folder = изтегляния, къде отиват книгите
settings-kw-calibre = calibre, безжично устройство, изпращане към устройството, компютър
settings-kw-calibre-folder = calibre, къде отиват книгите, папка
settings-kw-about = устройство, система, модел, памет, ram, хранилище, процесор, фърмуер, време на работа, ip, адрес, мрежа, монитор, версия

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Модел
about-firmware = Фърмуер
# How long the device has been on.
about-running-for = Работи от
about-running-under-minute = По-малко от минута
# Two of these stand together: “1 day 17 hours”.
about-running-minutes =
    { $count ->
        [one] { $count } минута
       *[other] { $count } минути
    }
about-running-hours =
    { $count ->
        [one] { $count } час
       *[other] { $count } часа
    }
about-running-days =
    { $count ->
        [one] { $count } ден
       *[other] { $count } дни
    }
about-ip-address = IP адрес
about-not-connected = Няма връзка
# A size: “256 MB”.
about-mib = { $value } МБ
about-memory-and-storage = Памет и хранилище
about-free-memory = Свободна памет
about-used-by-verso = Заета от приложението
about-free-storage = Свободно място
# Free memory or storage, of all there is.
about-free-mb = { $free } от { $total } МБ
about-free-mb-est = { $free } от { $total } МБ (прибл.)
about-free-gb = { $free } от { $total } ГБ
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Процесор, общо
about-cpu-verso = Процесор, приложението
# A switch: the numbers follow while the page is open.
about-keep-measuring = Постоянно измерване
about-kw-interval = на живо, интервал, такт

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Най-добро
letters-normal = Нормално
# A row and a title: how the letters are drawn.
advanced-letters = Изобразяване на букви
advanced-note = Технически настройки. Всичко работи добре и без тях.
letters-fast = Бързо
letters-best-note = Букви като f и i се свързват, както в печата. Книгите се отварят най-бавно.
letters-normal-note = Изглежда почти същото, а отварянето е по-бързо. При колебание оставете това.
letters-fast-note = Най-бързо отваряне, но разстоянията между буквите може да са неравномерни.
shaping-next-book = Важи от следващата отворена книга.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Висяща пунктуация
advanced-hanging-line = Запетаите и точките се подават малко навън, за да изглежда краят на текста прав.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Автоматично
advanced-prelayout-charging = Само при зареждане
# Books are never prepared ahead.
advanced-prelayout-off = Изкл.
advanced-prepare-note = Следващите книги се отварят по-бързо. Използва малко батерия.
advanced-kw-prelayout = батерия, зареждане, подготовка на книги, кеш, производителност, предварително оформяне на заден план
general-ask-exit = Въпрос преди изход
general-kw-exit = изход, затваряне, напускане, потвърждаване
# The hand that holds the device, or the side its panels open on.
hand-left = Лява
hand-right = Дясна
hand-note = Панелите се отварят от тази страна и зоните за докосване я следват.
hand-note-panels = Панелите се отварят от тази страна.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Спиране на Kindle Store
advanced-kindle-store-line = Освобождава малко памет. Магазинът работи отново след „Изход“.
# A heading over options for developers.
advanced-developer = За разработчици
advanced-kw-shaping = лигатури, писмености, шрифтове, freetype, harfbuzz, оформяне на текст, букви, свързани букви
advanced-kw-hanging = типография, поле
advanced-kw-confirm-exit = изход, затваряне, ssh, потвърждаване преди изход
advanced-kw-kindle-store = памет, ram, amazon, съхранени, услуги
advanced-kw-developer = дебъг

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Балансирано
dark-use = Използване на тъмен режим
# The value of the row Dark mode.
dark-mode-on = Вкл.
dark-mode-off = Изкл.
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Изчистване на екрана след толкова страници
# A tile under dark-clear-label.
dark-refresh-as-light = Като светъл
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Никога
dark-chapter-flash-search = Мигане в началото на главите в тъмен режим
dark-pictures = Изображения и корици
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = По-рядко
dark-cleaner = По-чисто
dark-flashes = Мигане в тъмен режим
dark-flashes-note = „По-рядко“ оставя повече следи. „По-чисто“ мига по-често.
dark-kw-flashes = предварителна настройка на тъмния режим
dark-clear-search = Изчистване на екрана в тъмен режим
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Само изображението
dark-chapter-tile = Мигане в началото на глава
dark-pictures-no-flash = Без мигане
dark-pictures-screen = Целият екран
dark-pictures-search = Изображения и корици в тъмен режим
dark-kw-use = нощ
dark-kw-refresh = остатъчни следи, мигане, пълно опресняване в тъмен режим
dark-kw-pictures = мигане, изображения
# A label: how the page is turned.
display-orientation = Ориентация
display-auto-rotate-note = „Портрет“ и „Пейзаж“ запазват тази форма и само се обръщат с главата надолу.
display-refresh-every-page = На всяка страница
refresh-fast-turns = Бързо прелистване
refresh-clear-note = E-ink екранът може да пази бледи следи от предишни страници. Кратко мигане ги премахва.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = В книги, след толкова страници
refresh-books-search = Изчистване на екрана в книги
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = В списъци и менюта, след толкова страници
refresh-lists-search = Изчистване на екрана в списъци и менюта
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Никога
refresh-swipe-tile = Приплъзване вместо мигане (експеримент)
refresh-swipe-search = Приплъзване вместо мигане
refresh-every-pages =
    { $count ->
        [one] На всяка страница
       *[other] На всеки { $count } страници
    }
refresh-kw-swipe-flashes = приплъзване, плъзгане вместо мигане, анимация, мигане, остатъчни следи, пълно опресняване
refresh-kw-fast-turns = скорост, бързо, прелистване, бавно, остатъчни следи, мигане
display-page-animation = Анимация при обръщане на страница
display-page-animation-note = Новата страница се приплъзва.
advanced-sharper = По-остри букви
advanced-sharper-note = Някои шрифтове стават по-ясни, а други – по-лоши.
display-kw-hinting = остри, резки, ясни, пиксели, мрежа, глифове, хинтинг, hinting
display-kw-orientation = завъртане, пейзаж, портрет
display-kw-auto-rotate = сензор, ориентация, портрет, пейзаж, заключване
display-kw-flash = остатъчни следи, мигане, пълно опресняване, страници на книгата, менюта
display-kw-animation = анимация, плъзгане, обръщане на страница
interface-font-not-found = { $font } не е намерен, използва се Inter
interface-deep-blacks = По-плътно черно в изображенията
interface-deep-blacks-note = Кориците и изображенията изглеждат по-малко сиви.
interface-kw-deep-blacks = контраст, тъмно, сиво, черно, избледняло, корици, комикси, манга, изображения, снимки
keyboard-kw-layout = клавиатура, подредба, език
keyboard-languages-note = Може да са включени няколко. Клавишът с глобус превключва между тях.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } плочка
       *[other] { $count } плочки
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Докоснете плочка, за да видите какво прави.
drawer-edit-drag = Плъзнете я, за да я преместите.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = В бързите настройки задръжте плочка, за да отворите настройките ѝ.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Добавяне
drawer-edit-take-out = Премахване
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Винаги е там
drawer-edit-full = Най-много 12. Първо премахнете една.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Извън панела
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Включва и изключва Wi-Fi.
drawer-about-bluetooth = Включва го и го изключва. Сдвояването е в настройките на { $device }.
drawer-about-dark = Бял текст на черен фон. Кориците и изображенията не се променят.
drawer-about-rotate = Завърта екрана настрани или с главата надолу.
drawer-about-refresh = Екранът мига веднъж, за да изчезнат следите.
drawer-about-transfer = Изпращане на книги от телефон или компютър през Wi-Fi.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Изкл.: на страницата работи само плъзгането.
drawer-about-exit = Връща към обичайните екрани на { $device }.
drawer-about-settings = Отваря всички настройки.
drawer-about-sleep = Приспива { $device } като бутона за захранване.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Изпраща текущата страница на другите устройства сега.
drawer-about-calibre = Свързва се с calibre на компютър.
# When the page is turned.
drawer-about-animation = Новата страница се приплъзва.
# When the screen is cleared.
drawer-about-slide-flash = Страницата се приплъзва, вместо да мига. Експеримент.
drawer-about-deep-blacks = Кориците и изображенията стават по-малко сиви.
drawer-about-screenshot = Запазва снимка на екрана след 5 секунди.
drawer-about-report = Запазва отчет за проблем на { $device }. Не изпраща нищо.
# The model of the device.
drawer-about-about = Показва модела, паметта и свободното място.
drawer-about-ssh = За напреднали: управление на { $device } от компютър.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = Двата бутона за страници си разменят местата.
help-report = Отчет за проблем
help-report-sends = Запазва отчет и показва къде да се изпрати
help-creating-report = Създава се отчет…
# Opens the user guide.
help-open-guide = Ръководство
help-guide-unread = Ръководството не може да се прочете. Повторното инсталиране на приложението ще го върне.
help-kw-guide = наръчник, ръководство, инструкции
help-run-setup = Повторно стартиране на първоначалната настройка
help-setup-about = Книги, ръка и обръщане на страници
help-gestures-line = Какво се прави с пръст в книга
help-kw-setup = първоначално, добре дошли
help-kw-report = отчет за проблем, грешка, дневник, обратна връзка, поддръжка
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Купчина
library-preview-icon = Иконка
library-folders-about = Намират се и книгите в подпапките им. Изключването на папка скрива книгите ѝ, но пази позициите в тях.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books } (скрито)
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, в { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = Папка на KOReader, { $books }
library-amazon-books = Книги от Amazon
library-amazon-books-line = От Kindle Store. Отварят се в четеца на Amazon
library-amazon-opening = Отваряне в четеца на Amazon…
library-amazon-failed = Четецът на Amazon не отвори книгата.
library-amazon-restart = Излезте и стартирайте приложението отново, за да отваряте книги от Amazon.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Книги от магазина
library-store-books-folder = Книги от магазина
library-store-books-note =
    { $count ->
        [one] { $count } книга с DRM защита е скрита.
       *[other] { $count } книги с DRM защита са скрити.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = номера на серии
library-covers-formats = формати
# A row and a title.
library-koreader-import = Импортиране от KOReader
library-amazon-import = Импорт от четеца на Amazon
library-kw-amazon-books = kindle store, купени, kindle unlimited, заети, drm, защитени, магазин
library-text-files-line = Показва книги .txt. Много малките файлове и бележки като README остават скрити.
library-kw-store-books = kobo, kepub, drm, защитени, скрити, магазин
library-kw-koreader = напредък, позиции, koreader, импортиране, маркировки, amazon
library-kw-amazon-import = напредък, позиции, kindle, amazon, импортиране, прехвърляне
library-reset-stats = Нулиране на статистиката за четене
library-reset-stats-title = Да се нулира ли цялата статистика за четене?
library-reset-stats-message = Времето за четене, страниците и сесиите на всяка книга ще бъдат изтрити, заедно с вашите поредици и календара. Датите на прочитане и дневната ви цел остават. Това не може да се отмени.
library-kw-reset-stats = статистика, време за четене, поредици, изчистване, изтриване, започване отначало, нулиране на статистиката
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Добавяне на книги
# The value of the row Catalogs: there are none.
catalog-none = Няма
catalog-count =
    { $count ->
        [one] { $count } каталог
       *[other] { $count } каталога
    }
# A button and a title.
catalog-add = Добавяне на каталог
catalog-none-note = Каталогът е библиотека в интернет или вкъщи. Добавете един, за да изтегляте книгите му.
# A row; its value is a folder.
catalog-save-to = Запазване на книги в
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Папка с най-много книги
# The same as a value, with less room.
catalog-folder-default-row = Папка с най-много книги
# The value when no folder has books yet.
catalog-folder-auto = Вградено по подразбиране
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Вид
# A catalog of another kind.
catalog-preset-other = Друг
catalog-name = Име
catalog-name-and-password = Име и парола
# The value of Name and password: the catalog needs none.
catalog-login-none = Няма
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Още няма адрес
catalog-address = Адрес
catalog-username = Потребителско име
catalog-password = Парола
# In the empty field, when a password is saved.
catalog-password-keep = Оставете празно, за да остане запазената парола
catalog-test-connection = Проверка на връзката
# The value of "Test the connection".
catalog-test-checking = Проверка…
# What the test found: the catalog answers.
catalog-test-works = Работи
catalog-test-wifi-off = Wi-Fi е изключен. Включете го и опитайте отново.
catalog-test-login = Грешно потребителско име или парола
catalog-test-forbidden = Сървърът отказа този каталог
catalog-test-not-a-catalog = Този адрес не е OPDS каталог
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = Каталогът не отговори
catalog-no-answer-home = { $host }. Проверете дали компютърът е включен и е в същата Wi-Fi мрежа.
catalog-no-answer-web = { $host }. Тази мрежа може да няма достъп до интернет.
catalog-check-login = { $host }. Проверете данните за вход в Настройки → Библиотека → Каталози.
catalog-test-unreachable = Сървърът на този адрес е недостъпен.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Не е зададено
# A button: takes the catalog off the list.
catalog-remove = Премахване
catalog-remove-title = Да се премахне ли каталогът?
catalog-remove-message = Да се премахне ли „{ $name }“? Изтеглените книги остават в библиотеката. Това не може да се отмени.
catalog-save-failed = Каталогът не може да се запази
catalog-not-encrypted = Този каталог не е шифрован: други в мрежата могат да прочетат паролата.
catalog-kw-open = opds, calibre, книги онлайн, изтегляне на книги
catalog-kw-add = нов каталог, opds
catalog-kw-save-to = папка за изтегляния, където отиват книгите
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, вид
catalog-kw-name = име на каталог
catalog-kw-address = opds url, адрес на сървъра
catalog-kw-login = потребителско име, парола
catalog-kw-test = проверка на връзката
catalog-kw-remove = изтриване на каталог
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Добавяне на каталог
# In place of the catalog’s list.
catalog-loading = Зареждане…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = Търсене в { $name }
# The title of the page with what a search found.
catalog-search-for = „{ $words }“
catalog-truncated =
    { $limit ->
        [one] Показан е само { $limit } запис. Списъкът продължава на сървъра
       *[other] Показани са първите { $limit } записа. Списъкът продължава на сървъра
    }
catalog-search-failed = Търсенето в този каталог не успя
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Изтегляне
catalog-sample = Откъс
catalog-other-files = Други файлове
# Stops the download of a book.
catalog-book-stop = Спиране
# What a catalog says about a book: each stands before its value.
catalog-about-series = Серия
catalog-about-language = Език
catalog-about-subject = Тема
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Файлове
# Under a file’s format, before its size.
catalog-file-best = Най-добър за четене
# Little room: not longer than the English.
catalog-file-amazon = И за четеца на Amazon
catalog-file-sample = Първите глави
catalog-file-sample-line = Откъс, { $format }
catalog-not-available = Не е налично във { -app-name }
catalog-book-gone = Тази книга вече не е в библиотеката
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = В библиотеката
catalog-row-downloading = Изтегляне, { $percent }%
# The download failed.
catalog-row-failed = Неуспешно
# The download hasn’t started.
catalog-state-waiting = Изчакване
catalog-state-finishing = Завършване…
catalog-sheet-error = { $error }
catalog-err-login = Грешно потребителско име или парола
catalog-err-wifi-off = Включете Wi-Fi, за да изтеглите тази книга
catalog-err-not-connected = Свързване с Wi-Fi…
catalog-err-no-connection = Не може да се свърже с Wi-Fi
catalog-err-unreachable = Каталогът е недостъпен
catalog-err-timeout = Каталогът се забави твърде много с отговора
catalog-err-busy = Каталогът е зает. Опитайте отново по-късно
catalog-err-status = Сървърът отговори с { $code }
catalog-err-forbidden = Сървърът отказа това изтегляне
catalog-err-not-found = Тази книга вече не е в каталога
catalog-err-too-large = Тази книга е твърде голяма за изтегляне
catalog-err-space = Няма достатъчно място на { $device }
catalog-err-live-edited = Данните на { -app-name } се промениха. Опитайте изтеглянето отново
catalog-err-unsupported = { -app-name } не може да прочете този формат
catalog-err-unknown-catalog = Този каталог вече не е запазен
catalog-err-disk = Книгата не може да се запази
catalog-web-invalid = Проверете името, адреса и входа, после опитайте отново.
catalog-web-not-found = Този каталог вече не е запазен
catalog-web-save-failed = Каталогът не може да се запази.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = скорошни книги
# The value when Home shows only the open book.
home-current-only = Само текущата книга
home-recent-books = Скорошни книги
home-kw-recent = започване на четене, рафт, корици
home-kw-stats = статистика, време, поредица, карта, статистика за четене
home-kw-goal = цел, минути, страници, поредни дни, дневна цел
home-value-stats = статистика
# A heading and a switch: how long was read today.
home-today = Днешно четене
home-today-search = Днешно четене в Начало
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Дневна цел: { $goal }
# A button: deletes the statistics.
home-reset-stats = Нулиране
home-reset-stats-note = Изтрива цялото време за четене и поредиците. Първо пита.
covers-folder-previews = Прегледи на папки
covers-stretch = Разтягане на кориците
covers-series-badges = Номера на серии
covers-kw-previews = миниатюри
covers-kw-stretch = съотношение, полета, рамки, побиране
covers-kw-series = значки
covers-format-tags = Формати върху книгите
covers-kw-formats = pdf, epub, cbz, fb2, файлов тип, разширение, значки
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Купчини
covers-value-latest = Последно четена
covers-value-icons = Иконки
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Папките изглеждат като
# Its cover stands for the folder.
covers-last-read = Последно четената книга
# A heading over what is shown on a cover.
covers-on = На кориците
# A switch: each book of a series shows its number on the cover.
covers-series = Серии
# A switch: the kind of file, such as PDF.
covers-format = Формат
covers-format-note = Малък етикет като PDF или FB2 върху корицата.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Разтягане докрай
# A heading: how far a book is read, under its cover.
covers-progress = Напредък
# A solid line, or dots.
covers-bar-line = Линия
covers-bar-dots = Точки
# A switch: the line is longer for longer books.
covers-bar-longer = По-дълга при по-дълги книги
progress-style-search = Стил на лентата за напредък
progress-length = Дължината на лентата следва дължината на книгата
progress-kw-style = четене, процент, точки, стил
progress-kw-length = размер, страници, по дължина
# A button and a title.
folders-add = Добавяне на папка
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Изтегляне на речници

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Горна и долна лента
page-layout-top = Горна лента
page-layout-bottom = Долна лента
page-layout-progress-only = Само линия на напредъка
page-layout-none = Без ленти
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Докосване за предишната страница
zones-side = Тясна ивица
zones-half = Половин страница
zones-swipes-note = Плъзгането винаги работи.
# Under the choice Off of Tapping the page.
zones-off-note = Работи само плъзгането. Настрани обръща страницата, нагоре отваря менюто, надолу отваря бързите настройки. Връзките пак се отварят с докосване.
zones-kw-label = докосване, обръщане на страници, левичари
zones-kw-corner = премахване на отметка, отметка, докосване на горния десен ъгъл
zones-kw-word-mark = знак за четене, двойно докосване, докъде стигнах, докосване на дума, отбелязване на мястото, белег
zones-kw-rtl = rtl, арабски, иврит, отдясно наляво, посока, обратно, обръщане на страниците за книги отдясно наляво
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Назад
tap-zone-menu = Меню
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Екранни страници
pages-book = Страници на книгата
pages-numbers = Номера на страници
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = За оглавлението, бележките и търсенето. Номерът в долния край на страницата се задава в „Макет“.
pages-notes-out-search = Бележките да не се броят в напредъка
pages-notes-skip-search = Прескачане на бележките при прелистване
# How many letters make one page.
pages-letters = Букви на една страница
pages-letters-label = Ако книгата няма номера на страници
pages-notes-label = Бележки в края на книгата
pages-notes-out = Да не се броят в напредъка
pages-notes-skip = Прескачане при прелистване
pages-kw-chars = генерирани, знаци, страница в книгата, стабилни страници, знаци на страница, букви
pages-kw-hide-notes = бележки под линия, крайни бележки, скрити, нелинейни, процент
pages-kw-skip-hidden = бележки под линия, крайни бележки, бележки, нелинейни, обръщане на страници
reading-swap-buttons = Размяна на бутоните за страници
reading-swap-buttons-note = Всеки бутон обръща в другата посока.
reading-double-tap = Двойно докосване за обръщане на страници
reading-double-tap-note = Докоснете два пъти гърба или страната на Kindle, за да преминете на следващата страница.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Обръщане на страници
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Вкл.
# They do nothing.
tap-turns-off = Изкл.
reading-fast-turns-line = При бързо прелистване страниците са неясни, после се избистрят.
reading-rtl-turns = Обратна посока за книги отдясно наляво
reading-koreader = Проверка на напредъка от KOReader
reading-kw-swap = обратно, клавиши
reading-kw-double-tap = докосване, гръб, рамка, жест, следваща страница
reading-kw-koreader = синхронизиране, позиция, koreader, напредък, проверка
highlights-kw-style = подчертаване, зачертаване
highlights-kw-colour = цвят, color
# A heading over the style and the colour of new highlights.
highlights-new = Нови маркировки
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Маркер
highlights-style-search = Стил на новите маркировки
highlights-colour-search = Цвят на новите маркировки
# A heading over the marks a tap makes.
highlights-marks = Знаци
highlights-reading-mark = Двойно докосване на дума отбелязва мястото
highlights-corner = Докосване на горния ъгъл слага отметка
text-value = { $font }, { $size } пт
text-sample-1 = Морето лежеше плоско и бледо под ранната светлина, а редица чайки бавно кръжеше над стената на пристанището.
text-sample-2 = Тя сгъна писмото два пъти, пъхна го между страниците и тръгна по пътеката над скалите, преди мъглата да се вдигне.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Корица на книгата
sleep-show-pictures = Изображения
# Pictures come one after another, by their names.
sleep-order-in-order = По ред
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = Запълване
# The same for a picture.
sleep-picture-fill = Запълване
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = Бял
sleep-bg-black = Черен
sleep-subfolders-note = Изображенията в подпапки на verso/sleep не се използват.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Показване
sleep-show-search = Екранът за заспиване показва
# A heading in Settings, Screen.
sleep-heading = При заспиване
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Корица
sleep-cover-search = Корица при заспиване
sleep-pictures-search = Изображения за заспиване
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Корица в книга, иначе изображения
# A tile and a value: all of the cover shows.
sleep-size-whole = Цяла
# The same for a picture.
sleep-picture-whole = Цяло
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Черно отстрани
sleep-sides-white = Бяло отстрани
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Цяла, черно отстрани
sleep-cover-value-white = Цяла, бяло отстрани
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Показване
# In random order.
sleep-order-shuffled = Разбъркано
# A tile that opens the choice of one picture.
sleep-always-one = Винаги едно и също
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Размер
sleep-behind-label = Зад изображението
# Behind a picture stays the page that showed before.
sleep-bg-page = Страница
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Сложете изображения в verso/sleep през USB или с Wi-Fi пренос.
sleep-pictures-count =
    { $ready ->
        [0] Още няма изображения, затова се показва корицата на книгата. Сложете файлове PNG или JPEG в verso/sleep през USB или с Wi-Fi пренос.
        [one] { $ready } изображение. Сложете още в verso/sleep през USB или с Wi-Fi пренос.
       *[other] { $ready } изображения. Сложете още в verso/sleep през USB или с Wi-Fi пренос.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Още няма изображения, затова се показва корицата на книгата. Пропуснати: { $skipped }. Сложете файлове PNG или JPEG в verso/sleep през USB или с Wi-Fi пренос.
        [one] { $ready } изображение. Пропуснати: { $skipped }. Сложете още в verso/sleep през USB или с Wi-Fi пренос.
       *[other] { $ready } изображения. Пропуснати: { $skipped }. Сложете още в verso/sleep през USB или с Wi-Fi пренос.
    }
sleep-kw-cover = заспиване, скрийнсейвър, тапет, корица, запълване, изрязване, ленти, бял, черен
sleep-kw-pictures = заспиване, скрийнсейвър, тапет, снимка, изображение, разбъркване, случаен, ред, избрано, фиксирано, единично, побиране, фон, прозрачен
sleep-cover-fill-search = Корицата при заспиване запълва екрана
sleep-cover-background-search = Фон на корицата при заспиване
sleep-order-search = Ред на изображенията за заспиване
# A row: the one picture that shows.
sleep-picture = Изображение
sleep-fit-search = Побиране на изображението за заспиване
sleep-background-search = Фон на изображението за заспиване
sleep-kw-show = заспиване, скрийнсейвър, тапет, корица, изображения
sleep-kw-cover-fill = скрийнсейвър, изрязване, мащаб, ленти, побиране
sleep-kw-cover-background = скрийнсейвър, бял, черен, ленти
sleep-kw-order = скрийнсейвър, разбъркване, случаен, единично, фиксирано, едно
sleep-kw-fit = скрийнсейвър, изрязване, мащаб
sleep-kw-background = скрийнсейвър, прозрачен, насложен, бял, черен

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = { $time } до края на главата
sleep-line-book-time = { $time } до края на книгата
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Последна страница от главата
        [one] { $number } страница до края на главата
       *[other] { $number } страници до края на главата
    }
sleep-line-book-pages =
    { $count ->
        [0] Последна страница от книгата
        [one] { $number } страница до края на книгата
       *[other] { $number } страници до края на книгата
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Последна страница
        [one] Остава { $number } страница
       *[other] Остават { $number } страници
    }
# A row and a title: a line of text about the book.
sleep-line = Ред под корицата
sleep-line-show = Показване
sleep-line-show-search = Показване на реда под корицата
# The value of the row Line under the cover: there is no line.
sleep-line-off = Изкл.
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = В тази глава
sleep-line-book = В книгата
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Линия на напредъка
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Оставащо време
sleep-line-pages-left = Оставащи страници
sleep-line-title = Заглавие
sleep-line-percent = Процент
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Няма
sleep-line-progress-chapter = Глава
sleep-line-progress-book = Книга
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = оставащо време
sleep-line-summary-pages = оставащи страници
sleep-line-summary-title = заглавие
sleep-line-summary-percent = процент
sleep-line-summary-progress = напредък
# The line under the cover of a finished book.
sleep-line-finished = Прочетена
sleep-kw-line = заспиване, скрийнсейвър, напредък, лента, оставащо време, минути, процент, страници, глава, заглавие

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = Google Translate е активен. Запазеният ви ключ за DeepL { $tier } се пази, ако превключите обратно.
translate-note-deepl-with-key = Използва се запазеният ви API ключ за DeepL { $tier }. Езиците, които DeepL не поддържа, използват Google Translate.
# A row and a title; its value is Google or DeepL.
translate-title-with = Услуга за превод
translate-note-key = Google работи веднага. За DeepL е нужен безплатен ключ от уебсайта му.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Въвеждане на ключа
translate-change-the-key = Смяна на ключа
translate-remove-the-key = Премахване на ключа
translate-send-key = Изпращане през Wi-Fi
translate-send-key-search = Изпращане на ключа за DeepL през Wi-Fi
translate-deepl-key = API ключ за DeepL
translate-key-saved = API ключът за DeepL е запазен
translate-enter-api-key = Въведете API ключ
# A heading over Google and DeepL.
translate-provider = Доставчик
translate-provider-search = Доставчик на превод
translate-remove-key-search = Премахване на ключа за DeepL
translate-key-removed = API ключът за DeepL е премахнат
translate-kw-provider = deepl, google
translate-kw-key = токен
translate-kw-transfer = поставяне, ключ
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } е готова
# A button: opens the question about the update.
updates-button = Актуализиране
# The top of Updates: the version that is ready, and the line under it.
updates-ready = { -app-name } { $version } е готов
updates-size-and-date = { $size }, от { $date }.
updates-file-ready = Може да се инсталира от файл на { $device }.
updates-file-waiting = Намира се на { $device } и чака още файлове.
updates-you-skipped = Версията е пропусната.
updates-you-have = Инсталирана е { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Инсталирана е компилация за разработка на { $version }.
# In place of a version that is ready.
updates-up-to-date = Актуална версия
# A row: what changed in every version.
updates-all-changes = Всички промени
# A button: this version isn’t offered again.
updates-skip = Пропускане
updates-refused-older = { $name } е за по-стара версия.
updates-refused-not-release = { $name } не е zip файл на версия 0.6.0 или по-нова.
updates-refused-needs-newer = { $name } първо изисква по-нова версия.
updates-refused-not-ours = { $name } не е издание на това приложение и затова е пренебрегнат.
updates-refused-damaged = { $name } е повреден.
updates-dev-on = Режимът за разработчици е включен
updates-dev-off = Режимът за разработчици е изключен
updates-dev-off-restart = Режимът за разработчици е изключен. Рестартирайте { $device }, за да може да заспива.
updates-install-search = Инсталиране на актуализацията
# A row; its value is the version’s number.
updates-version = Версия
# A row and a heading.
updates-check = Проверка за актуализации
# A button.
updates-check-now = Проверка сега
updates-checked = Проверено: { $when }
# A row and a title.
updates-whats-new = Какво е новото
updates-auto-off = Изключено. { -app-name } проверява само при поискване.
updates-auto-dev = Изключено за инсталации за разработка.
# Under updates-auto-check.
updates-auto-when = При стартиране или събуждане с включен Wi-Fi
updates-auto-check = Автоматична проверка
updates-auto-check-search = Автоматична проверка за актуализации
updates-go-back = Връщане към { $version }
updates-kw-version = информация, компилация
updates-kw-check = надграждане, нова версия
updates-kw-whats-new = бележки към версията, промени
updates-kw-go-back = понижаване, връщане, предишна версия
# Under Wi-Fi, while it changes.
wifi-note-turning-on = Включване…
wifi-note-turning-off = Изключване…
wifi-note-checking = Проверка на Wi-Fi…
wifi-note-on-ssh = Включен. Изключването на Wi-Fi спира и SSH.
wifi-note-unknown = Състоянието на Wi-Fi не може да се прочете. Отворете Настройки отново, за да опитате пак.
wifi-auto-label = Автоматичен Wi-Fi
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Вкл.
# A tile, and the value of the row Wi-Fi.
wifi-off = Изкл.
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Автоматично
wifi-off-about = Остава изключен, докато не го включите.
wifi-on-about = Остава включен.
wifi-automatic-about = Включва се само когато е нужен. Пести батерията.
wifi-note-until-sleep = Включен, докато { $device } не заспи, после „Автоматично“.
wifi-transfer = Wi-Fi пренос
transfer-ask-code = Изискване на код
transfer-ask-code-note = Изкл.: всеки в тази Wi-Fi мрежа може да изпраща и да вижда книги
wifi-kw-wifi = безжична, мрежа, интернет
wifi-kw-auto = безжична, мрежа, автоматичен wi-fi, wifi
wifi-kw-transfer = качване, изпращане, компютър, браузър, изискване на код
wifi-kw-code = изискване на код, код, пин, парола, сдвояване, вход
wifi-kw-ssh = терминал, отдалечен, разработчици, SSH сървър
# Under SSH, while it changes.
ssh-note-starting = Стартиране…
ssh-note-stopping = Спиране…
ssh-note-off = За напреднали: управление на { $device } от компютър.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    или root@{ $ip }. Продължава да работи след затваряне на { -app-name }. Изключете го, за да спестите батерия.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    Продължава да работи след затваряне на { -app-name }. Изключете го, за да спестите батерия.
ssh-note-waiting-wifi = Включен. Изчакване на свързване на Wi-Fi…
ssh-note-no-wifi-connection = Включен, но Wi-Fi не се е свързал. Проверете мрежата в настройките на { $device }.
ssh-note-no-network = Включен, но няма мрежа. Включете Wi-Fi, за да се свържете.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Автоматично
sync-dir-manual = Ръчно
# A choice: another server than the ones named.
sync-preset-another = Друг
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Изкл.
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = току-що
sync-ago-minutes =
    { $count ->
        [one] преди { $count } мин
       *[other] преди { $count } мин
    }
sync-ago-hours =
    { $count ->
        [one] преди { $count } час
       *[other] преди { $count } часа
    }
sync-ago-earlier = по-рано
sync-note-wrong-login = Грешно потребителско име или парола. Автоматичното синхронизиране изчаква, докато смените данните за вход.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Синхронизирано: { $when }
sync-note-unreachable = Сървърът е недостъпен. Последен опит: { $when }.
sync-note-error = { $error }. Последен опит: { $when }.
sync-note-idle = Изпраща позициите, които още не са изпратени, и проверява отворената книга.
# A button.
sync-now = Синхронизиране сега
sync-server-label = Синхронизиране със сървър
sync-off-note = Продължете оттам, докъдето сте стигнали, на телефон, уеб четец или друг електронен четец чрез сървър за синхронизиране BookOrbit или KOReader.
sync-amazon = Синхронизиране с четеца на Amazon
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Една и съща позиция навсякъде
sync-amazon-row = Четец на Amazon
sync-amazon-line = Пази една и съща страница и в двата.
sync-koreader-line = Ако книгата е четена последно там, пита дали да се отвори онази страница.
sync-devices-line = Продължаване от същата страница там. Нужен е акаунт.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Синхронизиране
sync-when = Кога
sync-when-search = Кога да се синхронизира
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = отваряне
sync-when-waking = събуждане
sync-when-closing = затваряне
sync-kw-when = синхронизиране, автоматично, ръчно, отваряне, събуждане, интервал, wi-fi, wifi, батерия
# The tiles of the panel When.
sync-get-label = Вземане на по-новата позиция
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = При отваряне на книга
sync-get-wake = При събуждане
# A heading: when the place is sent to the server.
sync-send-label = Изпращане на позицията
sync-send-closing = При затваряне или заспиване
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = И при четене
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Изкл.
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [one] Всяка минута
       *[other] През { $count } минути
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Минимална батерия за Wi-Fi
sync-what-to-send = Какво се изпраща
sync-what-to-send-search = Какво се изпраща на сървъра
sync-kw-what = синхронизиране, маркировки, бележки, заглавие, автор, подробности, метаданни
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Позиция
sync-send-value-highlights = маркировки
sync-send-value-details = заглавие
sync-send-highlights-tile = Маркировки и бележки
sync-send-details-tile = Заглавие и автор
sync-send-only-place = Този сървър приема само позицията.
sync-send-with-place = Изпращат се заедно с позицията.
sync-send-not-encrypted = Този сървър не е шифрован: други в мрежата могат да прочетат изпратеното.
sync-same-book = Разпознаване на същата книга
sync-kw-match = синхронизиране, съвпадение, име на файл, съдържание, документ, двоично, calibre, откриване на книги по
# How the same book is recognised on two devices.
sync-match-contents = По съдържанието на файла
sync-match-filename = По името на файла
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Еднократно импортиране
sync-from-koreader = От KOReader
sync-from-koreader-line = Копира последната страница на всяка книга и маркировките
sync-from-amazon = От четеца на Amazon
sync-from-amazon-line = Копира последната страница на всяка книга
sync-kw-amazon = синхронизиране, позиция, напредък, kindle, amazon
sync-kw-sync = синхронизиране, позиция, bookorbit, koreader, crosspoint, readest, сървър, напредък
sync-kw-send = синхронизиране, позиция, автоматично, ръчно, изпращане
sync-kw-actions = проверка, изпращане
sync-koreader-note = Публичният сървър на KOReader. Първо създайте акаунта в KOReader.
sync-bookorbit-note = Използвайте данните за вход от Settings, KOReader в BookOrbit.
sync-crosspoint-library-note = Първо създайте акаунт в приложението CrossPoint Sync или на неговия уебсайт. Приложението по подразбиране скрива книги без заглавие или име на файл.
# Rows and fields for the login to the server.
sync-username = Потребителско име
sync-password = Парола
sync-test-the-connection = Проверка на връзката
# The value of Test the connection.
sync-test-running = Проверка…
sync-test-works = Работи
sync-enter-password = Въведете парола
sync-server-search = Сървър за синхронизиране
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Сървър за синхрон
# In place of an address or a login that isn’t typed yet.
sync-not-set = Не е зададено
sync-address = Адрес
sync-address-search = Адрес на сървъра за синхронизиране
sync-login = Потребителско име и парола
sync-name-and-password = Име и парола
sync-password-missing = Липсва паролата
sync-test-unreachable = Сървърът е недостъпен.
sync-test-error = { $error }.
sync-test-bookorbit-login = Грешно потребителско име или парола. Използвайте данните за вход от Settings → KOReader в BookOrbit, а не тези за самия BookOrbit.
sync-server-kw-preset = bookorbit, koreader, crosspoint, kosync
sync-server-kw-address = сървър, url
sync-server-kw-login = вход, акаунт, потребителско име
sync-server-kw-test = проверка, вход
sync-readest-note = Само позицията в книги EPUB. Readest я прилага при следващото отваряне на книгата.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Вход с Readest
sync-readest-sign-in-again = Влизане отново
sync-readest-account = Влезли сте като { $username }
sync-readest-getting-code = Получаване на код…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Сканирайте QR кода или отворете { $link } и въведете този код:
sync-readest-waiting = Изчакване на одобрение…
sync-readest-sign-out = Излизане
sync-readest-signing-out = Излизане…
sync-readest-sign-out-anyway = Излизане все пак
sync-readest-signed-out = Readest прекрати входа на { $device }
sync-readest-note-signed-out = Readest прекрати входа на { $device }. Автоматичното синхронизиране изчаква, докато не влезете отново.
sync-readest-err-expired = Кодът за вход е изтекъл
sync-readest-err-refused = Readest отказа входа
sync-readest-err-network = Readest е недостъпен: { $error }
sync-readest-err-status = Readest отговори { $code }
sync-readest-err-unreadable = Отговорът на Readest не може да се прочете
sync-readest-err-storage = Данните за вход в Readest не могат да се запазят
sync-readest-err-key-id = Запазеният идентификатор на ключа за Readest е невалиден
sync-send-details = Изпращане на подробности за книгата
sync-server-kw-details = синхронизиране, метаданни, заглавие, автор, име на файл
sync-send-highlights = Изпращане на маркировки
sync-send-highlights-readest-note = Бележките, цветовете и редакциите не се прехвърлят.
sync-send-highlights-unsupported = Сървърът не приема маркировки.
sync-server-kw-highlights = синхронизиране, маркировки, бележки, изрезки
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Никога
sync-opt-always = Винаги
sync-opt-check-open = Проверка при отваряне на книга
sync-opt-check-wake = Проверка при събуждане на { $device }
sync-opt-send-reading = Изпращане по време на четене
sync-opt-turn-wifi = Включване на Wi-Fi за синхронизиране
sync-opt-wifi-manual-note-place = Само при автоматичен Wi-Fi: Настройки → Общи → Wi-Fi.
sync-opt-kw-check-open = синхронизиране, проверка, отваряне, книга
sync-opt-kw-check-wake = синхронизиране, проверка, събуждане, заспиване
sync-opt-kw-send-every = синхронизиране, изпращане, интервал, четене, минути
sync-opt-kw-wifi = синхронизиране, безжична, батерия
sync-opt-match-note = Използвайте същото като на другите си устройства.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Настройките на папките за речници не могат да се прочетат, затова се търси само в папката на { -app-name }. { $error }
dicts-warn-folder-absent = { $folder } не е налична.
dicts-warn-folder-limit = { $folder } има твърде много файлове; може да липсват някои речници.
dicts-warn-sets-not-added = Новите речници не могат да се добавят към набори. { $error }
dicts-warn-prefs-unreadable = Предпочитанията за речници не могат да се прочетат, затова всеки речник е включен, в намерения ред. Промяната на речник замества запазените предпочитания. { $error }
dicts-err-forget-found = Само липсващ речник може да се забрави. Първо докоснете „Ново търсене“ в Папки.
dicts-err-delete-failed = Речникът не може да се изтрие. { $error }
dicts-err-delete-missing = Този речник вече не е инсталиран.
dicts-err-delete-not-native = Тук може да се изтрие само речник от папката на { -app-name }.
dicts-err-delete-read-detail = Инсталираните речници не могат да се прочетат.
dicts-err-delete-stopped = Услугата за речници спря. Опитайте отново.
dicts-err-prefs-reread = Предпочитанията за речници можаха да се прочетат отново, затова нищо не е променено. Направете промяната пак.
dicts-err-prefs-too-big = Предпочитанията за речници надвишават лимита от 1 МиБ. Първо премахнете неизползваните набори или забравете липсващите речници.
dicts-assigned-to = Зададен на { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Вграден
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Вкл.
dicts-dictionary-off = Изкл.
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Размер на текста
# A button.
dicts-delete = Изтриване
dicts-delete-dictionary-message = Да се изтрие ли „{ $name }“? Файловете му се премахват от папката за речници на { -app-name } и то се забравя във всеки набор. Това не може да се отмени.
dicts-delete-dictionary-title = Изтриване на речник
dicts-delete-set-message = Да се изтрие ли „{ $name }“? Редът на речниците, изборът вкл./изкл. и езиците му се премахват. Книгите, които са го използвали, преминават към набора за своя език или към По подразбиране.
dicts-delete-set-title = Изтриване на набор
dicts-deleting = Изтриване…
dicts-details = Подробности
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Къде се намира
dicts-details-file-in-folder = Файлът { $file }, в папката { $folder }.
# A label; the reason is under it.
dicts-details-not-read = Не може да се прочете
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = Докато словоформите не могат да се прочетат, думите на този език са без основни форми. „Ново търсене“ в Папки опитва отново.
dicts-details-from-get-more = От „Още речници“
# The page of a language’s word forms.
dicts-details-forms-from = Откъде са
dicts-details-hunspell = Речникът Hunspell { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Файлове в папката hunspell
# A label over files that aren’t used.
dicts-details-unused = Не се използват
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Този език има собствени словоформи.
dicts-details-unused-first = { $files }. Използва се само първият по име.
dicts-edit-language-codes = Промяна на кодовете
dicts-editor-languages-placeholder = Езикови кодове
dicts-enter-set-name = Въведете име на набор
# A row and a title.
dicts-folders = Папки
dicts-hint-new = Новите набори започват с изключени всички речници. Включете ги в реда, в който искате да се претърсват.
dicts-invalid-language-tag = Невалиден езиков код
# A label; the languages are beside it.
dicts-languages = Езици
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Нужна е подготовка
dicts-not-read = Нечетим
# A dictionary whose files aren’t there any more.
dicts-missing = Липсва
dicts-missing-details = Този речник вече не е на диска. Редът му и изборът вкл./изкл. се пазят във всеки набор, докато не го забравите.
# A button: a new set of dictionaries.
dicts-new-set = Нов набор
dicts-not-installed = Не е инсталиран
dicts-note-checking = Проверка на речниците…
dicts-note-empty-set = Няма намерени речници. Добавете папка или копирайте файлове StarDict в папката за речници на { -app-name }.
dicts-wordforms-note = Задръжте „отидох“ и речникът намира „отида“.
dicts-problems-title = Проблеми с речниците
dicts-retry-reading = Повторен опит за четене
dicts-save-prefs-error = Предпочитанията за речници не могат да се запазят: { $error }
# The name of the set for every language without its own.
dicts-set-default = По подразбиране
dicts-set-no-languages = Няма зададени езици
dicts-title = Речници
# A row and a title: dictionaries to download.
dicts-title-get-more = Още речници
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Набори за езици
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Докоснете, за да видите какво не може да се прочете
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Справка
# A field: what the set is called.
dicts-set-name = Име
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } дума.
       *[other] { $shown } думи.
    }
dicts-from-get-more = От „Още речници“.
dicts-in-folder = В { $folder }.
dicts-delete-pack-message = Да се изтрие ли „{ $name }“? Може да се изтегли отново от „Още речници“.
dicts-missing-note = Липсва. Файловете му вече ги няма.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Нагоре
dicts-move-down = Надолу
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Забравяне
dicts-cannot-move = Този речник не може да се премести. Докоснете „Ново търсене“ в Папки и опитайте отново.
# The size of the text in a lookup.
dicts-lookup-same-size = Като в книгата
dicts-lookup-same-search = Текст на справката като в книгата
dicts-lookup-size-search = Размер на текста в справката
dicts-sets-default-sub = За всички други езици
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } включен
       *[other] { $count } включени
    }
dicts-sets-note = Всеки набор има свои речници и своя подредба.
dicts-new-set-search = Нов набор от речници
dicts-languages-note = Книгите на тези езици използват този набор. Всеки език е само в един набор: включването му тук го премахва от другия.
dicts-kw-get-more = изтегляне на речници, сваляне, инсталиране, wiktionary, уикиречник, тезаурус, синоними
dicts-kw-lookup-size = справка, малка карта, размер на шрифта, автоматично, изскачащ прозорец
dicts-kw-sets = набори от речници, езици, ред, задаване
dicts-kw-wordforms = hunspell, основни форми, корени, склонение, спрежение, руски
dicts-kw-folders = stardict, ново сканиране, сканиране, koreader, файлове
dicts-title-new-set = Нов набор
dicts-title-set = Набор от речници
dicts-title-set-languages = Езици на набора
dicts-unavailable = Този речник вече не е наличен
dicts-unreadable-tap = Не може да се прочете · Докоснете за подробности
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Словоформи
dicts-wordforms-builtin-detail = Вградени във { -app-name }.
dicts-wordforms-details-title = Словоформи: { $language }
dicts-wordforms-unsupported-note = Речникът Hunspell { $dictionary } използва кодировката { $encoding }, която приложението не може да чете, затова думите на този език остават без основни форми. Инсталирайте негово копие в UTF-8, после докоснете „Ново търсене“ в Папки.
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } изисква внимание
       *[other] { $count } изискват внимание
    }
# The value of the row Word forms.
dicts-wordforms-none = Няма инсталирани
dicts-wordforms-not-installed-note = Не са инсталирани. Когато дадена версия предлага словоформи за този език, те са в Настройки → Общи → Актуализации → Изтегляния.
dicts-wordforms-offer-sub = Не е инсталирано · Изтегляне от { $size }
dicts-wordforms-russian-available = Руски е наличен
dicts-wordforms-unsupported-sub = Неподдържана кодировка { $encoding } · използвайте копие в UTF-8
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Маркиране
lookup-action-note = Бележка
lookup-action-search = Търсене
lookup-action-select-more = Още текст
# A button on the bar over a book: opens the search.
lookup-bar-search = Търсене
lookup-base-forms-of =
    { $count ->
        [one] Основна форма на „{ $query }“
       *[other] Основни форми на „{ $query }“
    }
lookup-char-count =
    { $count ->
        [one] { $count } знак
       *[other] { $count } знака
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Избран
lookup-choice-this-book = Тази книга
lookup-choose-language = Избор на език
# While an online lookup waits.
lookup-connecting-wifi = Свързване с Wi-Fi…
# A button: gets a dictionary.
lookup-download = Изтегляне
lookup-download-size = Изтегляне ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } запис
       *[other] { $count } записа
    }
lookup-forms-hint = Руските словоформи намират основни форми като читать за читала.
lookup-incomplete = Търсенето е непълно: някои речници не могат да се прочетат. Отворете Речници за подробности.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count =
    { $count ->
        [one] { $count } намерена
       *[other] { $count } намерени
    }
lookup-layout-error = Този текст не може да се оформи: { $error }
lookup-looking-up = Търсене…
lookup-entry-no-text = Този запис няма поддържано текстово определение.
lookup-entries-omitted = [Следващите записи са пропуснати]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (основна форма)
lookup-match-parts = { $headwords } (части)
lookup-miss =
    { $count ->
        [one] Няма я в речника.
       *[other] Няма я в нито един от { $count } речника.
    }
lookup-miss-hint = Докоснете молива, за да поправите думата, или потърсете в Уикипедия.
lookup-miss-long-hint = Опитайте с друг набор от речници.
lookup-msg-disabled = Всички речници са изключени. Отворете Речници, за да включите някой.
lookup-msg-none-found = Няма намерени речници. Изтеглете речник от Настройки → Четене → Речници → Още речници. Или копирайте речник StarDict в папката за речници на приложението и после докоснете „Ново търсене“ в Папки там.
lookup-nothing-here = Тук няма нищо
lookup-parts-of = Части на „{ $query }“
lookup-picker-choose-set = Изберете набор за тази книга
lookup-picker-no-languages = Няма зададени езици
lookup-provider-deepl-api-key = С вашия API ключ
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = Отговаря Google. DeepL не превежда от: { $language }
lookup-provider-deepl-no-into = Отговаря Google. DeepL не превежда на: { $language }
lookup-provider-google = Google Translate
lookup-provider-google-sub = Не е нужна настройка
lookup-read-error = Този запис не може да се прочете. Отворете Речници за подробности или изберете друг резултат.
lookup-save-prefs-error = Предпочитанията за речници не могат да се запазят
# A button and a key: looks up the word typed.
lookup-submit = Търсене
# Tabs of a lookup: one word.
lookup-tab-dictionary = Речник
lookup-tab-translate = Превод
lookup-tab-wikipedia = Уикипедия
lookup-translate-already-in = Вече е на този език: { $language }
lookup-translate-already-in-body = То е на езика, на който превеждате. Изберете друг за него.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Авто
lookup-translate-auto-detected = Авто ({ $language })
lookup-translate-detect-auto = Автоматично разпознаване
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · DeepL не превежда от: { $language }
lookup-translate-fallback-into = { $service } · DeepL не превежда на: { $language }
lookup-translate-fallback-no-key = { $service } · Няма запазен ключ за DeepL
lookup-translate-into-which = На кой език да се преведе?
# In place of the translation.
lookup-translate-waiting = Превеждане…
lookup-wifi-off = Wi-Fi е изключен.
lookup-wifi-off-hint = Нужен е за Уикипедия и превода. Речниците работят и без него.
lookup-wifi-on = Включване на Wi-Fi
lookup-wiki-empty-article = Тази статия няма текст за показване.
lookup-wiki-nothing-hint = Докоснете молива, за да промените думите, или изберете друг език.
lookup-wiki-opening = Отваряне на „{ $title }“…
# A heading over more articles.
lookup-wiki-other-matches = Други съвпадения
lookup-wiki-redirected = Пренасочено от „{ $from }“
lookup-wiki-result-count =
    { $count ->
        [one] { $count } резултат
       *[other] { $count } резултата
    }
lookup-wiki-searching = Търсене в Уикипедия ({ $language })…
online-err-busy = Твърде много заявки от тази мрежа. Изчакайте минута и опитайте отново.
online-err-choose-another-language = Изберете друг език.
online-err-connecting = Опитайте отново след малко.
online-err-no-article = Може да е преместена или изтрита.
online-err-no-connection = Проверете дали има запазена мрежа в обхват и опитайте отново.
online-err-query-too-long = Търсете по няколко думи наведнъж.
online-err-quota = Достигнахте месечния си лимит на знаци. Превключете към Google в Настройки или опитайте по-късно.
online-err-refused = Отговори „{ $code }“. Опитайте отново по-късно.
online-err-status = Отговори с грешка { $code }. Опитайте отново по-късно.
online-err-text-too-long = Изберете до 4000 знака наведнъж.
online-err-timeout = Връзката може да е бавна.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = { $service } е зает
online-err-title-connecting = Wi-Fi все още се свързва
online-err-title-language = { $service } няма този език
online-err-title-no-article = Не е намерена статия
online-err-title-no-connection = Не може да се свърже с Wi-Fi
online-err-title-problem = { $service } има проблем
online-err-title-query-too-long = Твърде дълго за търсене
online-err-title-quota = Квотата на { $service } е надвишена
online-err-title-same-language = И двата езика са един и същ
online-err-title-text-too-long = Твърде дълго за превод
online-err-title-timeout = { $service } отговаря твърде дълго
online-err-title-tls = Не може да се установи защитена връзка
online-err-title-unauthorized = { $service } отхвърли API ключа
online-err-title-unreachable = { $service } е недостъпен
online-err-title-wifi-off = Wi-Fi е изключен
online-err-tls = Проверете дали датата и часът на { $device } са верни и опитайте отново.
online-err-too-large = Отговорът е твърде голям, за да се покаже.
online-err-unauthorized-place = Проверете API ключа за DeepL в Настройки → Четене → Речници → Услуга за превод или го поставете чрез Wi-Fi пренос.
online-err-unreachable = Тази мрежа може да няма достъп до интернет.
online-err-unreadable = Отговорът не може да се прочете.
online-err-wifi-off-turn-on = Включете го от бързите настройки или от настройките на { $device } и опитайте отново.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Обръщане на страници
setup-page-books = Книги
setup-page-readers = От другите четци
setup-page-ready = Готово
setup-page-count = { $current } от { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Назад
setup-next = Напред
setup-skip-setup = Пропускане на настройката
# Where "Skip setup" doesn’t fit.
setup-skip = Пропускане
setup-start = Старт
setup-welcome-title = Добре дошли в { -app-name }
setup-welcome-subtitle = Няколко избора, преди да започнете. Всеки може да се промени по-късно от Настройки.
setup-hand-question = С коя ръка се държи { $device }?
setup-hand-note = Менютата и бутоните се отварят от тази страна, под палеца.
# The answers to the question which hand holds the device.
setup-hand-left = Лява ръка
setup-hand-right = Дясна ръка
setup-turning-intro = Плъзгането настрани винаги обръща страницата. Може и с докосване:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Отстрани
setup-tap-half = Половин страница
setup-only-swipes = Само плъзгане
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Опитайте
setup-try-next = Напред
setup-try-here = Докоснахте тук
setup-try-off = Докосването не действа
setup-corner = Отметка с докосване на горния ъгъл
setup-books-intro = Показват се книгите от тези папки и от папките в тях.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = Още няма книги на { $device }?
# The same place when there are some.
setup-more-books = Още книги
setup-transfer-line = От телефон или компютър
setup-catalogs-line = Безплатни книги и собствен сървър
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Позиции в { $count } книга
       *[other] Позиции в { $count } книги
    }
# $found is that list.
setup-koreader-found = { $found }. Файловете на KOReader не се променят.
# A heading.
setup-amazon = Четец на Amazon
setup-same-place = Една и съща позиция и в двата
setup-same-place-line = За книги, които и двата могат да отворят
setup-store-books = Показване на книги от Kindle Store
setup-store-books-line = Отварят се в четеца на Amazon
setup-amazon-bring = Импортиране на позиции
setup-amazon-places =
    { $count ->
        [one] { $count } книга, четена там
       *[other] { $count } книги, четени там
    }
setup-updates-line = Само при включен Wi-Fi
setup-ready-again = Тази страница е и в Настройки, Общи, Помощ.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Плъзгане нагоре
gesture-menu-line = Менюто на книгата: текст, оглавление, бележки, търсене, Библиотека
gesture-drawer = Плъзгане отгоре надолу
gesture-drawer-line = Осветление, Wi-Fi, тъмен режим, Настройки
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, тъмен режим, Настройки
gesture-word = Задържане на дума
gesture-word-line = Значението ѝ. С плъзгане се избира текст за маркиране
gesture-mark = Двойно докосване на дума
gesture-mark-line = Знак за четене, по който редът се намира отново
gesture-light = Задържане на ръба и плъзгане
gesture-light-line = Повече или по-малко светлина
transfer-stop-title = Спиране на Wi-Fi пренос?
transfer-stop-message = Все още се получава файл. Спирането сега ще го отмени.
transfer-keep-waiting = Продължаване на чакането
# A button.
transfer-stop-button = Спиране
transfer-again-title = Ново стартиране на Wi-Fi пренос?
transfer-again-message = Все още се получава файл. Новото стартиране ще го отмени.
transfer-starting-again = Стартиране отново…
transfer-restart-question = Рестартиране на приложението?
transfer-restart-button = Рестартиране
transfer-exit-button = Изход
transfer-restart-own-files = Променихте файлове на самото приложение. То ги чете при стартиране, а дотогава може да презапише промените.
transfer-exit-message = Променихте данните на { -app-name } през Wi-Fi. Излезте от { -app-name } и го отворете отново, за да се приложат промените; дотогава може да ги презапише. „Изход“ не запазва.
# A short message.
transfer-later-toast = { -app-name } може да презапише промените ви, докато не стартира отново.
transfer-restarting = Рестартиране…
# While it works.
transfer-stopping = Спиране…
transfer-start-again = Стартиране отново
transfer-saved-networks = { -app-name } използва мрежите, запазени в настройките на { $device }.
transfer-starting-title = Включване на Wi-Fi…
transfer-waiting-title = Изчакване на свързване на Wi-Fi…
transfer-no-network-title = Wi-Fi не се е свързал
transfer-no-network-note = Проверете мрежата в настройките на { $device } и опитайте отново.
transfer-stopped-title = Wi-Fi преносът е спрян
transfer-stopped-idle-note = Спира след 10 минути без активност, за да пести батерията.
transfer-stopped-slept-note = Спира, докато { $device } спи.
transfer-failed-wifi-title = Wi-Fi не може да се включи
transfer-failed-wifi-note = Опитайте отново или включете Wi-Fi от настройките на { $device }.
transfer-failed-port-title = Порт 80 се използва
transfer-failed-port-note = Друга програма на { $device } го използва.
transfer-failed-server-title = Wi-Fi преносът не може да стартира
transfer-failed-server-note = Опитайте отново. Подробности има в verso.log.
transfer-open-prompt = На телефона или компютъра си отворете
# Under the address: another one that also works.
transfer-or-ip = или { $ip }
# Over the number to type in the browser.
transfer-code-label = Код
transfer-picture-note = Кодът е и в изображението. Двете устройства трябва да са в една и съща Wi-Fi мрежа.
transfer-locked-back = Твърде много грешни кодове. Докоснете „Назад“, после отворете Wi-Fi пренос отново за нов код.
transfer-no-code-open = Всеки в тази Wi-Fi мрежа може да го отвори.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = Получаване, { $percent }%
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = В { $folder }
# In place of the code.
transfer-locked-label = Входът е заключен
transfer-no-code-label = Не е нужен код
# A heading over the books and files that came.
transfer-received-label = Получени
transfer-received-empty = Изпратените от вас книги и речници се показват тук.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = Изтрит: { $name }
transfer-activity-dictionary = Речник: { $name }
transfer-setting-catalogs-saved = Каталозите са запазени от уеб страницата
transfer-setting-sync-saved = Данните за вход за синхронизиране са запазени
transfer-setting-translate = Превод: { $provider }
# A button.
calibre-disconnect = Прекъсване
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Прекъсната връзка
calibre-slept-note = Връзката спира, докато { $device } спи.
calibre-searching-title = Търсене на calibre…
calibre-start-note = В calibre щракнете върху „Свързване/споделяне“, после върху „Старт на връзка с безжично устройство“.
calibre-connecting-title = Свързване с { $host }…
calibre-connected-title = Свързано с „{ $library }“
calibre-connected-note = На { $host }. Изпратете книги от calibre и те ще се появят в библиотеката.
calibre-not-found-title = Calibre не е намерен
calibre-not-found-here = В calibre щракнете върху „Свързване/споделяне“, после върху „Старт на връзка с безжично устройство“. Компютърът трябва да е в същата Wi-Fi мрежа. Ако пак не бъде намерен, въведете адреса, който calibre показва, в „Адрес“ по-долу.
calibre-failed-address-here = Проверете „Адрес“ по-долу. Изглежда като 192.168.1.20:9090.
calibre-failed-connect-typed-here = Проверете „Адрес“ по-долу и дали безжичната връзка с устройства в calibre е включена.
calibre-wrong-password-here = Calibre изисква парола. Проверете „Парола“ по-долу.
calibre-failed-address-title = Адресът на calibre е невалиден
calibre-failed-connect-title = Не може да се свърже с { $host }
calibre-failed-connect-note = Проверете дали безжичната връзка с устройства в calibre още е включена и опитайте отново.
calibre-failed-library-title = Книгите не могат да се получат
calibre-failed-lost-title = Връзката е изгубена
calibre-failed-lost-note = Calibre или Wi-Fi мрежата спря да отговаря.
calibre-ended-title = Calibre прекъсна връзката
calibre-ended-note = Calibre приключи връзката.
calibre-wrong-password-title = Грешна парола
calibre-busy-title = Calibre е зает
calibre-busy-note = Calibre е свързан с { $device }. Прекъснете връзката там и опитайте отново.
# The same where the device’s name isn’t known.
calibre-busy-note-other = Calibre е свързан с друго устройство. Прекъснете връзката там и опитайте отново.
# A heading over the books that came.
calibre-received-label = Получени
calibre-received-empty = Изпратените от calibre книги се показват тук.
calibre-receiving = Получаване на „{ $title }“
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } от { $total }
calibre-received =
    { $count ->
        [one] { $count } получена книга
       *[other] { $count } получени книги
    }
calibre-deleted =
    { $count ->
        [one] { $count } изтрита книга
       *[other] { $count } изтрити книги
    }
# After a book’s name.
calibre-not-received = не е получена
# A button.
calibre-connect = Свързване с calibre
calibre-connect-first = Първо в calibre: „Свързване/споделяне“, после „Старт на връзка с безжично устройство“.
calibre-kw-connect = calibre, безжично, изпращане към устройството
calibre-address = Адрес на calibre
# calibre’s address, on calibre’s own page.
calibre-row-address = Адрес
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Автоматично
calibre-kw-address = ip, хост, порт, сървър
calibre-address-invalid = Въведете адрес като 192.168.1.20:9090.
calibre-address-is-catalog = Адресите на каталози се въвеждат в Библиотека → Каталози.
calibre-password = Парола
# The value of the row Password: calibre asks for none.
calibre-password-none = Няма
calibre-kw-password = парола
calibre-folder-default = В първата папка за книги
calibre-folder-default-sub = В { $folder }
calibre-err-no-library-folder = Първо добавете папка за книги.
calibre-err-records-read = Списъкът с книги, изпратени от calibre, не може да се прочете.
calibre-err-records-save = Списъкът с книги, изпратени от calibre, не може да се запази: { $error }
calibre-err-file-name = Не може да се избере име на файл: { $error }
calibre-err-make-folder = Папката { $folder } не може да се създаде.
calibre-err-folder = Не може да се изпращат книги в { $folder }: { $error }.
calibre-err-restart-first = Първо рестартирайте приложението на { $device }.
calibre-err-name-taken = На { $device } вече има друга книга от calibre с това име.
calibre-err-format = Този вид книга не може да се чете.
calibre-err-write = Книгата не може да се запише: { $error }
calibre-err-save-book = Книгата не може да се запази: { $error }
calibre-err-delete = { $name } не може да се изтрие: { $error }
# Buttons, here and in downloads-remove.
downloads-install = Инсталиране
downloads-remove = Премахване
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } инсталирано
       *[other] { $count } инсталирани
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Инсталирано, { $size }
downloads-line-from-file = От файл на { $device }, { $size }
downloads-line-update-first = { $size }, първо актуализирайте приложението
downloads-restarts-note = Инсталирането и премахването рестартират приложението. Книгите и позициите остават непроменени.
downloads-checking = Проверка за изтегляния…
downloads-empty-title = Още няма изтегляния
downloads-empty-note = Допълнителни шрифтове и словоформи се показват тук, когато версия ги предлага.
downloads-update-first = Първо актуализирайте { -app-name }
downloads-update-first-note-place = Изтеглянията идват от най-новата версия, { $version }. Актуализирайте от Настройки → Общи → Актуализации.
module-remove-title = Премахване на { $name }?
module-remove-message = { -app-name } се рестартира към Начало, за да го премахне. Неговите { $size } файлове се изтриват със следващата актуализация или изтегляне.
# A button: closes the question.
module-not-now = Не сега
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }{ $download } за изтегляне, { $unpacked } след инсталиране. { -app-name } се рестартира към Начало, за да го инсталира.
module-install-from-file-message = { $about }Инсталира се от файла с размер { $size } на { $device }, без изтегляне. { $unpacked } след инсталиране. Приложението се рестартира към Начало, за да го инсталира.
module-fonts-reopen-note = { -app-name } трябва да оформи книгите наново. Първото им отваряне може да отнеме повече време.
module-blocked-remove = Стартирайте { -app-name } нормално, за да премахвате изтегляния.
module-blocked-install = Стартирайте { -app-name } нормално, за да инсталирате изтегляния.
# Headings over dictionaries to download.
get-dicts-heading-books = На езиците на вашите книги
get-dicts-heading-others = Други езици
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Инсталиран
get-dicts-state-update = Актуализиране
get-dicts-state-waiting = Изчакване
get-dicts-state-preparing = Подготовка…
get-dicts-state-unpacking = Разархивиране…
get-dicts-state-installing = Инсталиране…
get-dicts-state-removing = Премахване…
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Тезаурус: { $language }
get-dicts-licence = Лиценз: { $licence }.
get-dicts-source = Източник: { $url }
get-dicts-search-placeholder = Език или речник
get-dicts-row-percent = { $percent }%
get-dicts-row-needs-newer = Изисква по-нова версия на приложението
# The download failed.
get-dicts-failed = Неуспешно
get-dicts-note-fetching = Извлича се списъкът с речници…
get-dicts-note-stale = Показва се списъкът от { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = Премахнат е { $name }
get-dicts-toast-ready = { $name } е готов
get-dicts-empty-search = Няма съвпадащи речници
get-dicts-empty = Няма речници за показване
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, { $unpacked } на { $device }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = { $unpacked } на { $device }.
pack-panel-first = Първи е в списъка с речници.
pack-panel-last = Последен е в списъка с речници.
pack-panel-place = Номер { $place } от { $count } в списъка с речници.
pack-panel-off = Изключен е в списъка с речници.
pack-panel-charge = Изтеглянето е голямо. Първо включете зарядното.
# A button: downloads the dictionary. One short word.
pack-panel-get = Изтегляне
pack-sheet-needs-newer-verso = Изисква по-нова версия на приложението.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Актуализиране
get-dicts-action-stop = Спиране

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = пон
weekday-short-2 = вто
weekday-short-3 = сря
weekday-short-4 = чет
weekday-short-5 = пет
weekday-short-6 = съб
weekday-short-7 = нед
weekday-long-1 = понеделник
weekday-long-2 = вторник
weekday-long-3 = сряда
weekday-long-4 = четвъртък
weekday-long-5 = петък
weekday-long-6 = събота
weekday-long-7 = неделя
stats-books-count =
    { $count ->
        [one] { $count } книга
       *[other] { $count } книги
    }
stats-books-empty-finished = Още няма прочетени книги.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes }м
stats-compact-pages = { $pages }с
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Дневна цел
stats-days =
    { $count ->
        [one] { $count } ден
       *[other] { $count } дни
    }
stats-empty-note = Отворете книга и прочетете няколко страници. Времето за четене, поредиците и историята ви ще се появят тук.
stats-empty-title = Още няма статистика за четене
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = Всички
# A choice: only finished books are listed.
stats-filter-finished = Прочетени
# The title of the page that lists only finished books.
stats-books-finished-title = Прочетени
stats-finished-on = Прочетена на { $date }
# What the goal counts: pages, or time.
stats-goal-kind-pages = Страници
stats-goal-kind-time = Време
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Целта е изпълнена
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } страница
       *[other] { $formatted } страници
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = По-малко
stats-legend-more = Повече
stats-no-time-logged = Няма записано време
stats-pages =
    { $count ->
        [one] { $formatted } страница
       *[other] { $formatted } страници
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Премахната
# A button: deletes the statistics.
stats-reset = Нулиране
stats-reset-book-title = Да се нулира ли статистиката за четене?
stats-reset-book-message = Времето за четене, прочетените страници и сесиите на { $title } ще бъдат изтрити. Датите ѝ на прочитане остават. Това не може да се отмени.
stats-reset-done = Статистиката за четене е нулирана
stats-reset-error = Статистиката за четене не може да се нулира
stats-save-goal-error = Целта не може да се запази
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours }ч
stats-short-hours-min = { $hours }ч { $minutes }м
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = За всичко
stats-span-month = Месец
stats-span-week = Седмица
stats-span-year = Година
stats-status-finished = Прочетена
# A tab: the list of books.
stats-tab-books = Книги
# Between the thousands of a large number: 1,204.
stats-thousands-sep = { "\u00A0" }
stats-title = Статистика за четене
# Less than a minute, in the shortest form.
stats-under-min-short = <1м
# In place of a book’s title.
stats-untitled = Без заглавие
# Nothing was read.
stats-zero-mins = 0 мин
# The titles of a week and a year; a month’s is its name.
stats-week-this = Тази седмица
stats-week-last = Миналата седмица
stats-weeks-ago =
    { $count ->
        [one] Преди { $count } седмица
       *[other] Преди { $count } седмици
    }
stats-year-this = Тази година
stats-year-last = Миналата година
stats-years-ago =
    { $count ->
        [one] Преди { $count } година
       *[other] Преди { $count } години
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 } – { $d2 } { $month }
stats-week-dates-months = { $d1 } { $m1 } – { $d2 } { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = { $time } тази седмица.
stats-week-now-part =
    { $time } тази седмица, най-вече { $part ->
        [morning] сутрин
        [afternoon] следобед
        [evening] вечер
       *[night] през нощта
    }.
stats-week-now-book = { $time } тази седмица, най-вече с книгата { $book }.
stats-week-now-part-book =
    { $time } тази седмица, най-вече { $part ->
        [morning] сутрин
        [afternoon] следобед
        [evening] вечер
       *[night] през нощта
    } с книгата { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, най-вече { $part ->
        [morning] сутрин
        [afternoon] следобед
        [evening] вечер
       *[night] през нощта
    }.
stats-week-past-book = { $time }, най-вече с книгата { $book }.
stats-week-past-part-book =
    { $time }, най-вече { $part ->
        [morning] сутрин
        [afternoon] следобед
        [evening] вечер
       *[night] през нощта
    } с книгата { $book }.
stats-week-nothing = Тази седмица нищо не е четено.
stats-week-nothing-past = Онази седмица нищо не е четено.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } пореден ден
       *[other] { $count } поредни дни
    }
# Under a day’s bar.
stats-today = Днес
# Over a month: "22 days, 8 in a row". $days is stats-days.
stats-month-line =
    { $days }, { $streak ->
        [one] { $streak } пореден
       *[other] { $streak } поредни
    }
# After a large number.
stats-total-hours =
    { $count ->
        [one] час
       *[other] часа
    }
stats-total-minutes =
    { $count ->
        [one] минута
       *[other] минути
    }
stats-year-finished =
    { $count ->
        [one] { $count } прочетена книга
       *[other] { $count } прочетени книги
    }
# When the statistics begin. $month is "March 2025".
stats-since = От: { $month }
# The years before the ones listed.
stats-before-year = Преди { $year } г.
# Read while the clock was ahead, in more than one later year.
stats-after-year = След { $year } г.
stats-when-title = Кога се чете
# Parts of the day, under a chart.
stats-part-morning = Сутрин
stats-part-afternoon = Следобед
stats-part-evening = Вечер
stats-part-night = Нощ
# $weekday is the full name of a day of the week.
stats-habit-morning = Най-често: { $weekday }, сутрин
stats-habit-afternoon = Най-често: { $weekday }, следобед
stats-habit-evening = Най-често: { $weekday }, вечер
stats-habit-night = Най-често: { $weekday }, през нощта
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = на ден
stats-longest-day = най-дълъг ден
stats-most-in-a-row =
    { $count ->
        [one] пореден ден
       *[other] поредни дни
    }
stats-books-finished =
    { $count ->
        [one] прочетена
       *[other] прочетени
    }
# "3 h 12", among large numbers. $minutes has two digits.
stats-hours-and = { $hours } ч { $minutes }
# A day’s panel: "Wednesday 23", "1 h 10 min, 45 pages", and for each book
# "52 min, 21:18 – 22:10".
stats-day-heading = { $weekday } { $day }
stats-time-pages = { $time }, { $pages }
stats-time-range = { $time }, { $from } – { $to }
# A book’s panel: "Arthur Conan Doyle, 64%", what its numbers are, and when a
# session started: "23 Dec, 12:36".
stats-author-status = { $author }, { $status }
# Under a length of time in large letters: “3 h 12” read.
stats-book-read = четене
stats-book-days =
    { $count ->
        [one] ден
       *[other] дни
    }
stats-book-pages =
    { $count ->
        [one] страница
       *[other] страници
    }
# Under a number: words read in a minute.
stats-book-pace = думи/мин
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Дневна цел
# Little room: not longer than the English.
stats-goal-note = Какво се брои и колко
# In place of the daily goal: there is none.
stats-goal-off = Изкл.

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = Добавена е „{ $title }“.
web-book-added-as = Добавена е „{ $title }“ (запазена като { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = прочетена
web-book-done-rereading = прочетена · препрочита се { $percent }%
web-book-download-title = Изтегляне на { $name }
web-book-finished-title = Прочетена { $date }
web-book-gave-up = изоставена
web-book-gave-up-progress = изоставена · { $percent }%
web-book-invalid-header = { $name }: Този файл не е валиден { $format }. Използвайте раздела „Файлове“ за други файлове.
web-book-new = незапочната
web-book-not-supported = { $name }: тук може да се добавят само книги EPUB, PDF, FB2, MOBI, KFX, комикси (CBZ, CBT), Markdown и текст (TXT). Използвайте раздела „Файлове“ за други файлове.
# In place of a file’s name in web-book-download-title.
web-book-word = книга
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Пуснете книги тук или
web-books-empty = В библиотеката още няма книги.
web-books-formats = Приема файлове .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown и .txt.
# A heading over books that aren’t in any folder.
web-books-group-loose = Книги извън папки
web-books-group-root-loose = { $root } (извън папки)
web-books-group-store-books = Книги от магазина
web-books-readonly-back = Книгите са само за четене до рестартиране на приложението, защото данните му са променени във „Файлове“. Докоснете „Назад“ на { $device }, после „Рестартиране“.
web-books-search-empty = Няма книги, съвпадащи с „{ $query }“.
web-cancel = Отказ
web-catalog-add = Добавяне на каталог
web-catalog-address = Адрес
web-catalog-confirm-delete = Това премахва каталога от { -app-name }. Изтеглените книги остават в библиотеката.
web-catalog-delete-failed = Каталогът не може да се премахне.
web-catalog-edit = Редактиране на { $name }
web-catalog-empty = Още няма каталози. Добавете един, за да изтегляте книги от него на { $device } през Wi-Fi.
web-catalog-http-hint = Този каталог не е шифрован: вашият вход може да се прочете в мрежата.
web-catalog-name = Име
web-catalog-password = Парола
web-catalog-password-hint = Паролата никога не се показва отново: оставете я празна, за да остане запазената. Тази страница не е шифрована, така че други в мрежата могат да прочетат вашия вход: въведете го само в мрежа, на която имате доверие.
web-catalog-password-placeholder = Запазена (оставете празно, за да я запазите)
# A field: what kind of catalog it is.
web-catalog-preset = Предварителна настройка
web-catalog-readonly-back = Каталозите са само за четене до рестартиране на приложението, защото данните му са променени във „Файлове“. Докоснете „Назад“ на { $device }, после „Рестартиране“.
web-catalog-remove = Премахване
web-catalog-save = Добавяне на каталог
web-catalog-save-edited = Каталогът е запазен.
web-catalog-save-failed = Каталогът не може да се запази.
web-catalog-saved = Добавен е „{ $name }“.
web-catalog-username = Потребителско име
web-choose-dest-first = Първо изберете папка за местоназначение.
web-choose-files = Изберете файлове
web-close = Затваряне
web-confirm-delete-all-title = Да се изтрие ли всичко от „{ $name }“?
web-confirm-delete-book = Това премахва файла на книгата и напредъка ви в четенето от { $device }.
web-confirm-delete-dict = Това премахва речника и кеша на индекса му от папката на { -app-name }.
web-confirm-delete-file = Това премахва файла от { $device }.
web-confirm-delete-folder-fallback = Това премахва папката и всичко в нея.
web-confirm-delete-koreader = KOReader и всичките му настройки, напредък в четенето и маркировки ще изчезнат. Това не може да се отмени.
web-confirm-delete-library = Това е или съдържа папка на библиотеката: всяка книга в нея се изтрива заедно с напредъка ѝ в четенето. Това не може да се отмени.
web-confirm-delete-link = Това премахва връзката от { $device } (целта не се изтрива).
web-confirm-delete-shot = Това премахва екранната снимка от { $device }.
web-confirm-delete-title = Да се изтрие ли „{ $name }“?
web-create = Създаване
web-deepl-key-hint = Безплатните ключове (до 500 000 знака/месец на deepl.com) завършват на :fx; ключовете Pro се разпознават автоматично. Езиците, които DeepL не поддържа, използват Google Translate. Ключът ви се съхранява само на { $device } и е изключен от отчетите за проблеми. Тази страница не е шифрована, затова други в мрежата биха могли да прочетат ключа: поставяйте го само в мрежа, на която имате доверие.
web-deepl-key-label = API ключ за DeepL
web-deepl-key-placeholder = Поставете API ключ за DeepL (безплатните завършват на :fx)
web-deepl-key-removed = API ключът за DeepL е премахнат.
web-deepl-key-saved = API ключът за DeepL е запазен и е избран DeepL.
web-deepl-paste-first = Първо поставете API ключ за DeepL.
web-deepl-remove = Премахване на ключа
web-deepl-save = Запазване на ключа
web-deepl-saved-badge = ✓ Запазен
web-delete = Изтриване
web-delete-book-failed = Книгата не може да се изтрие.
web-delete-dict-failed = Речникът не може да се изтрие.
web-delete-everything = Изтриване на всичко
web-delete-failed = Не може да се изтрие.
web-delete-label = Изтриване на { $name }
web-delete-shot-failed = Екранната снимка не може да се изтрие.
web-deleted-item = Изтрит е „{ $name }“.
web-dict-fallback-name = речник
web-dict-incomplete = Файловете на речника са непълни.
web-dict-installed = Инсталиран е { $name }.
web-dict-start-failed = Качването на речник не може да започне.
web-dict-unpacking = разархивиране…
web-dict-unsupported-archive = { $name }: неподдържан формат на архива. Първо го разархивирайте или го пакетирайте наново като .zip, .tar.gz или .tar.bz2.
web-dict-unsupported-file = { $name }: изпратете архив .zip, .tar.gz или .tar.bz2 или отделни файлове StarDict. Използвайте раздела „Файлове“ за други файлове.
web-dict-upload-cancelled = Качването на речник е отказано.
web-dict-upload-incomplete = Качването на речника не завърши. Опитайте отново.
web-dict-words =
    { $count ->
        [one] { $formatted } дума
       *[other] { $formatted } думи
    }
# Before the button web-choose-files.
web-dicts-drop = Пуснете архив StarDict или отделни файлове тук или
web-dicts-empty = Още няма инсталирани речници.
web-dicts-formats = Приема .zip, .tar.gz, .tar.bz2 или отделни файлове .ifo/.idx/.dict/.syn.
web-dicts-installed =
    { $count ->
        [one] { $count } инсталиран речник
       *[other] { $count } инсталирани речника
    }
web-dismiss = Отхвърляне
web-download = Изтегляне
web-download-all-zip = Изтегляне на всичко (.zip)
web-download-label = Изтегляне на { $name }
web-enter-name = Въведете име.
# Before the button web-choose-files.
web-files-drop = Пуснете файлове тук или
web-files-files-count =
    { $count ->
        [one] { $count } файл
       *[other] { $count } файла
    }
web-files-folders-count =
    { $count ->
        [one] { $count } папка
       *[other] { $count } папки
    }
web-files-locked-place = Само за четене: това трябва да остане непроменено заради приложението или джейлбрейка. За промяна включете режима за разработчици: на { $device } докоснете пет пъти реда с версията в Настройки → Общи → Актуализации.
web-files-locked-system = Само за четене, дори в режима за разработчици: системата на { $device } изисква това да остане непроменено.
web-files-live-note-back = Промените тук важат след рестартиране на приложението: докоснете „Назад“ на { $device }, после „Рестартиране“. Дотогава разделът „Книги“ е само за четене.
web-restart-first-back = Първо рестартирайте приложението, за да се приложат промените: докоснете „Назад“ на { $device }.
web-files-protected = Тази папка може да се отваря и в нея могат да се добавят файлове, но не може да се преименува, премества или изтрива: приложението или { $device } я търси на това място.
web-files-show-hidden = Показване на скритите файлове
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Книги
web-files-shortcut-fonts = Шрифтове
web-files-shortcut-dictionaries = Речници
web-files-shortcut-exports = Експорти
web-files-shortcut-screenshots = Екранни снимки
web-files-shortcut-sleep = Изображения за заспиване
web-files-shortcut-reports = Отчети
web-files-shortcut-everything = Всичко
web-folder-create-failed = Папката не може да се създаде.
web-folder-created = Създадена е папка „{ $name }“.
web-folder-empty = Тази папка е празна.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Тази папка съдържа { $files } и { $folders } ({ $size }). Всичко в нея се изтрива.
web-folder-holds-more = Тази папка съдържа повече от { $files } и { $folders } ({ $size }). Всичко в нея се изтрива.
web-folder-name-placeholder = Име на папка
web-folder-open-failed = Тази папка не може да се отвори.
web-folder-readonly = Тази папка е само за четене.
web-footer-fork = Разклонение на { -original-name }
web-footer-source = Изходен код (AGPLv3)
web-gone-body = Отворете отново Wi-Fi пренос на { $device }, после презаредете тази страница.
web-gone-title = Wi-Fi преносът е спрян
web-hl-all = Всички маркировки
web-hl-all-error = Маркировките не могат да се заредят.
web-hl-all-filter-empty = Няма маркировки, съвпадащи с тези филтри.
web-hl-all-results =
    { $count ->
        [one] { $count } резултат
       *[other] { $count } резултата
    }
web-hl-all-search-label = Търсене във всички маркировки
web-hl-all-search-placeholder = Търсене във всички маркировки…
web-hl-books-count =
    { $count ->
        [one] { $count } книга с маркировки
       *[other] { $count } книги с маркировки
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } отметка
       *[other] { $count } отметки
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = По книги
# Filters over the list: only these show.
web-hl-chip-bookmarks = Отметки
web-hl-chip-notes = Бележки
web-hl-color-blue = Синьо
web-hl-color-green = Зелено
web-hl-color-orange = Оранжево
web-hl-color-pink = Розово
web-hl-color-yellow = Жълто
web-hl-count =
    { $count ->
        [one] { $count } маркировка
       *[other] { $count } маркировки
    }
# A button: copies the text.
web-hl-copy = Копиране
# On the same button, for a moment.
web-hl-copied = Копирано
web-hl-download-label = Изтегляне на маркировките за { $name }
web-hl-download-title = Изтегляне на маркировки в Markdown
web-hl-empty = Още няма маркировки.
web-hl-filter-label = Филтриране на маркировките
web-hl-notes-count =
    { $count ->
        [one] { $count } бележка
       *[other] { $count } бележки
    }
web-hl-preview-bookmark = Отметка
web-hl-preview-error = Маркировките на тази книга не могат да се заредят.
web-hl-preview-label = Преглед на маркировките за { $name }
web-hl-preview-loading = Зареждане на маркировките…
web-hl-preview-note = Бележка
web-hl-preview-search-empty = Няма маркировки, съвпадащи с „{ $query }“.
web-hl-preview-search-label = Търсене в маркировките на тази книга
web-hl-preview-search-placeholder = Търсене в маркировките…
web-hl-preview-title = Преглед на маркировките
web-hl-preview-untitled = Без заглавие
web-hl-preview-untitled-chapter = Глава без заглавие
web-hl-search-empty = Няма книги с маркировки, съвпадащи с „{ $query }“.
web-hl-show-more =
    { $count ->
        [one] Показване на още (остава { $count })
       *[other] Показване на още (остават { $count })
    }
web-hl-style-highlight = Маркиране
web-hl-style-strikethrough = Зачертаване
web-hl-style-underline = Подчертаване
web-hl-view-label = Изглед на маркировките
web-kept-existing = Запазен е файлът, който вече е там: { $name }.
web-loading = Зареждане…
web-login-busy = Изчакайте малко и опитайте отново.
web-login-locked-back = Твърде много грешни кодове. Входът е заключен: на { $device } докоснете „Назад“, после отворете Wi-Fi пренос отново за нов код.
web-login-new-code = Твърде много опити. { $device } вече показва нов код.
web-login-wrong = Този код не работи. Проверете кода на { $device }.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
       *[other] още { $count } на опашка
    }
web-move = Преместване
web-move-confirm-title = Да се премести ли „{ $name }“?
web-move-dialog-title = Преместване на „{ $name }“
web-move-failed = Не може да се премести.
web-move-here = Преместване тук
web-move-label = Преместване на { $name }
web-needs-documents-move = { $device } пази книгите си в „documents“: след преместването Начало на { $device } няма да ги намери.
web-needs-documents-rename = { $device } пази книгите си в „documents“: след преименуването Начало на { $device } няма да ги намери.
web-needs-koreader-move = KOReader се нуждае от тази папка: след преместването KOReader няма да стартира.
web-needs-koreader-rename = KOReader се нуждае от тази папка: след преименуването KOReader няма да стартира.
web-needs-library-move-place = Това е или съдържа папка на библиотеката: след преместването книгите ѝ няма да се показват, докато не добавите новото място в Настройки → Библиотека → Папки за книги.
web-needs-library-rename-place = Това е или съдържа папка на библиотеката: след преименуването книгите ѝ няма да се показват, докато не добавите новото място в Настройки → Библиотека → Папки за книги.
# A button.
web-new-folder-btn = + Нова папка
web-new-folder-label = Име на новата папка
web-new-name-label = Ново име
web-no-folders-here = Тук няма папки.
web-ok = ОК
web-provider-google = Google Translate
web-rename = Преименуване
web-rename-confirm-title = Да се преименува ли „{ $name }“?
web-rename-dialog-title = Преименуване на „{ $name }“
web-rename-failed = Не може да се преименува.
web-rename-label = Преименуване на { $name }
web-replace = Замяна
web-replace-body = В тази папка вече има файл с това име.
web-replace-title = Да се замени ли „{ $name }“?
web-save = Запазване
# Before the choice of a folder.
web-save-to = Запазване в:
web-search-books-label = Търсене на книги
web-search-books-placeholder = Търсене на книги…
web-search-highlighted-label = Търсене на книги с маркировки
web-settings-catalogs = Каталози
web-settings-sync = Синхронизиране
web-settings-translation = Превод
web-shot-close = Затваряне на прегледа
web-shot-next = Следваща екранна снимка
web-shot-prev = Предишна екранна снимка
web-shot-view = Преглед на { $name }
web-shot-viewer-label = Преглед на екранна снимка — използвайте стрелките наляво и надясно за разглеждане, Escape за затваряне
web-shots-count =
    { $count ->
        [one] { $count } екранна снимка
       *[other] { $count } екранни снимки
    }
web-shots-none = Още няма екранни снимки. На { $device } докоснете плочката „Снимка“ в бързите настройки. Снимката се прави след 5 секунди.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Най-нови
web-shots-oldest = Най-стари
web-shots-sort-label = Сортиране на екранните снимки
# A field for the number the device shows.
web-signin-code-label = Код
web-signin-connect = Свързване
web-signin-prompt = Въведете кода, показан на { $device }.
web-signin-warning = Тази страница не е шифрована: използвайте Wi-Fi пренос само в мрежа, на която имате доверие.
web-size-b = { $value } Б
web-size-gb = { $value } ГБ
web-size-kb = { $value } КБ
web-size-mb = { $value } МБ
web-status-battery = { $percent }% батерия
web-status-battery-charging = { $percent }% батерия, зарежда се
# At the top of the page: how much storage is free.
web-status-free = { $size } свободни
web-sync-address = Адрес на сървъра
web-sync-address-needs-password = Въведете отново паролата за новия сървър.
web-sync-enter-password = Първо въведете паролата.
web-sync-http-hint = Този сървър не е шифрован: данните ви за вход и позициите могат да бъдат прочетени в мрежата.
web-sync-koreader-hint = Публичният сървър на KOReader се избира на { $device }, затова адресът не се използва.
web-sync-crosspoint-hint = Хостваният сървър на CrossPoint Sync се избира на { $device }, затова адресът не се използва.
web-sync-readest-hint-place = Входът в Readest става на { $device }: Настройки → Синхрон → Телефон и други четци.
web-sync-readest-signed-in-hint-place = Входът в Readest е активен. Влизането и излизането стават на { $device }: Настройки → Синхрон → Телефон и други четци.
web-sync-login = Данни за вход за синхронизиране на напредъка
web-sync-mode-off-place = Синхронизирането на напредъка е изключено. Включете го и изберете сървъра на { $device }: Настройки → Синхрон → Телефон и други четци.
web-sync-mode-on-place = Включвайте и изключвайте синхронизирането и избирайте сървъра на { $device }: Настройки → Синхрон → Телефон и други четци.
web-sync-password = Парола
web-sync-password-hint = На { $device } се пази само хеш на паролата и тя никога не се показва отново: оставете полето за парола празно, за да запазите записаната. Тази страница не е шифрована, затова други в мрежата биха могли да прочетат данните за вход: въвеждайте ги само в мрежа, на която имате доверие.
web-sync-password-placeholder = Запазена (оставете празно, за да я запазите)
web-sync-readonly-back = Настройките за синхронизиране са само за четене до рестартиране на приложението, защото данните му са променени във „Файлове“. Докоснете „Назад“ на { $device }, после „Рестартиране“.
web-sync-save-failed = Настройките за синхронизиране не могат да се запазят.
sync-web-address-too-long = Адресът е твърде дълъг.
sync-web-address-spaces = Адресът не може да съдържа интервали.
sync-web-address-scheme = Адресът трябва да започва с https:// или http://.
sync-web-address-needs-password = Въведете отново паролата за новия сървър.
sync-web-invalid-username = Невалидно потребителско име.
sync-web-password-empty = Въведете парола.
sync-web-password-too-long = Паролата е твърде дълга.
web-sync-saved = Данните за вход за синхронизиране са запазени. Докоснете „Проверка на връзката“ на { $device }, за да ги проверите.
web-sync-username = Потребителско име
# Tabs of the page.
web-tab-books = Книги
web-tab-dictionaries = Речници
web-tab-files = Файлове
web-tab-highlights = Маркировки
web-tab-screenshots = Екранни снимки
web-tab-settings = Настройки
web-translate-hint-deepl = DeepL ({ $tier }) е активен за поддържаните езици; другите езици използват Google Translate.
web-translate-hint-deepl-no-key = Избран е DeepL, но още няма запазен API ключ — използва се Google Translate, докато не поставите такъв по-долу.
web-translate-hint-google = Google Translate е активен. Работи веднага, без API ключ.
web-translate-readonly-back = Настройките за превод са само за четене до рестартиране на приложението, защото данните му са променени във „Файлове“. Докоснете „Назад“ на { $device }, после „Рестартиране“.
web-translate-save-failed = Настройките за превод не могат да се запазят.
web-translate-switched-deepl = Превключено към DeepL.
web-translate-switched-google = Превключено към Google Translate.
web-translation-provider = Доставчик на превод
web-upload-cancelled = Отказано: { $name }.
web-upload-failed-status = Качването е неуспешно ({ $status }).
web-upload-incomplete = { $name }: качването не завърши. Опитайте отново.
web-uploaded-file = Качен е { $name }.
# The name of the file follows it.
web-uploading = Качване

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Текст
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Шрифт
text-sheet-word-spacing = Междудумие
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Книга
text-sheet-align-left = Ляво
text-sheet-align-justify = Двустранно
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Книга
text-sheet-para-indent = Отстъп
text-sheet-para-spaced = С интервал
text-sheet-para-both = И двете
# A size of letters, in points.
text-sheet-pt = { $value } пт
# The font that is in the book.
font-publisher = Издателски шрифт
# In place of the list of fonts.
font-loading = Зареждане на шрифтовете…
font-more = Още шрифтове…
# Shows the next fonts in the same panel.
font-more-shown = Още шрифтове
font-get-more = Изтегляне на шрифтове
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] Още { $count } страница в главата
       *[other] Още { $count } страници в главата
    }
reading-bar-chapter-last-page = Последна страница в главата
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } от { $total }, { $left }
reading-bar-chapter-count = { $number } от { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Страница { $page }
reading-bar-of-pages = от { $total }
# The time left in the book.
reading-bar-time-left = { $time } до края
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Оглавление
reader-menu-notes = Бележки
reader-menu-view = Вид
reader-menu-layout = Макет
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Дебелина
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Размер
# Line spacing.
text-panel-line-spacing = Междуредие
text-panel-paragraphs = Абзаци
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Разстояние
text-panel-lines = Редове
text-panel-hyphens = Пренасяне
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Запазване от книгата
text-panel-keep-margins = Полета
# Line spacing.
text-panel-keep-spacing = Междуредие
text-panel-keep-styles = Стилове
layout-panel-one-more-line = Побиране на още ред
layout-panel-progress-line = Линия на напредъка
layout-panel-margins = Полета, мм
layout-panel-reset-margins = Нулиране на полетата
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Глава
layout-part-book = Книга
layout-part-kindle = Kindle
layout-part-title = Заглавие
layout-part-title-pages-left = Заглавие и остатък
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] остава { $count }
       *[other] остават { $count }
    }
layout-part-pages-left = Оставащи страници
layout-part-page = Страница
layout-part-time-left = Оставащо време
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 ч
layout-part-12-hours = 12 ч
# The value under "Nothing".
layout-part-empty = празно
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Горна лента
layout-bar-bottom = Долна лента
# The free space beside, over and under the text. One word.
layout-margin-side = Странично
layout-margin-top = Горно
layout-margin-bottom = Долно
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = Изкл.
layout-progress-top = Горе
layout-progress-bottom = Долу
# A tile: this part of the bar stays empty.
layout-picker-nothing = Нищо
# A switch: small marks on the progress line.
layout-chapter-marks = Маркери на глави
layout-chapter-marks-note = Къде започват главите.
layout-two-pages = Две страници (хор.)
# While it works, here and in reader-laying-out.
reader-opening-book = Отваряне на книгата
reader-laying-out = Оформяне…
# In place of the title of a book that has none.
reader-book-fallback = Книга
reader-save-place-error = Мястото ви не може да се запази
reader-save-text-error = Текстовите настройки не могат да се запазят
reader-open-picture-error = Това изображение не може да се отвори
reader-no-panels-found = На тази страница няма намерени панели
reader-select-text-error = Текстът не може да се избере
reader-highlight-style-error = Стилът на маркиране не може да се запомни
reader-save-dict-set-error = Наборът от речници за тази книга не може да се запази
reader-save-wiki-lang-error = Езикът на Уикипедия за тази книга не може да се запази
reader-save-translate-lang-error = Езикът за превод не може да се запази
reader-save-translate-service-error = Услугата за превод не може да се запази
reader-save-card-size-error = Размерът на картата не може да се запази
# A tile that goes back to the place left before.
reader-way-back = Назад
# On a tile that goes back there, beside an arrow.
reader-way-page = Страница { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Цяла страница
# A place another device sent. $device is its name.
reader-way-device = { $device }: страница { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $time }, за { $days } { $days ->
        [one] ден
       *[other] дни
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Начало
end-next-in-folder = Следваща в папката
end-finished = Прочетена
offer-lost = Позицията ви в KOReader не може да се намери. Отворена в началото.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Друго устройство
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } е напред
offer-is-behind = { $device } е назад
offer-amazon-ahead = Четецът на Amazon е напред
offer-amazon-behind = Четецът на Amazon е назад
# A device whose name isn’t known, here and below.
offer-other-ahead = Друго устройство е напред
offer-other-behind = Друго устройство е назад
# The place on the other device.
offer-page = Страница { $page }, { $percent }%
# The two answers: open that page, or not.
offer-go-there = Отиване там
offer-stay-here = Оставане тук
# The buttons under a picture shown full screen.
image-smaller = По-малко
# The whole picture shows. The button is white then.
image-fit = Побиране
# Under "2×": back to the whole picture.
image-fit-again = Отново цяло
image-bigger = По-голямо
# A quarter turn.
image-turn = Завъртане
# Cuts the empty edges off.
image-trim = Изрязване
bookmark-remove-question = Да се премахне ли отметката?
# $note is the first words of it.
bookmark-remove-note = Премахва се и бележката към нея: „{ $note }“
bookmark-remove-several = Да се премахнат ли отметките на страницата?
bookmark-remove-several-note = Премахва се и записаното към тях: „{ $note }“
bookmark-remove-action = Премахване
highlight-remove-question = Да се премахне ли маркировката?
# $note is the first words of it.
highlight-remove-note = Премахва се и бележката към нея: „{ $note }“
# The title of the page that searches in a book.
search-page-title = Търсене
search-placeholder = Дума или фраза
# A button: back to the list of what was found.
search-results = Обзор
# A button on the bar over the page: end the search and keep reading here.
search-stay = Четене тук
search-counter = { $current } от { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = Търсенето в тази книга не успя
search-nothing-line = Опитайте с друга дума или с по-малко букви.
search-searching = Търсене… { $percent }%
search-found-so-far =
    { $count ->
        [one] { $count } съвпадение, { $percent }%
       *[other] { $count } съвпадения, { $percent }%
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] { $count } съвпадение
       *[other] { $count } съвпадения
    }
search-first-matches =
    { $count ->
        [one] Първо { $count } съвпадение
       *[other] Първите { $count } съвпадения
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Бележки
# The title of the page to write a note on.
notes-note-title = Бележка
notes-bookmark-label = Отметка
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Маркиране
bookmark-not-ready = Отметките още не са готови. Опитайте отново след малко.
notes-not-ready = Маркировките още не са готови за запазване. Опитайте отново след малко.
notes-highlight-missing = Тази маркировка вече я няма.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Всички
notes-filter-highlights = Маркировки
notes-filter-bookmarks = Отметки
# Buttons, here and in notes-export.
notes-import = Импорт
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Показване
notes-export = Експорт
notes-exporting = Експортиране…
notes-exported-to = Експортирано в { $path }
notes-export-error = Не може да се експортира: { $error }
notes-open-page = Към страница { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Премахване
notes-add-note = Добавяне на бележка
notes-edit-note = Редактиране на бележка
notes-delete-note = Изтриване на бележка
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Да се запази ли написаното?
notes-leave-it = Без запазване
# A button: changes where the highlight starts and ends.
notes-adjust = Коригиране
notes-retry-saving = Повторен опит за запазване
notes-koreader-path-placeholder = Път до метаданните на KOReader
notes-write-placeholder = Напишете бележка
# In place of a page’s number, while it is looked for.
notes-locating = Намиране…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Неразрешена
notes-unresolved-count =
    { $count ->
        [one] { $count } бележка не е намерена в книгата
       *[other] { $count } бележки не са намерени в книгата
    }
notes-blank-page = Страница без текст
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (в книгата { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Зачертан
notes-no-highlights-in-color = Няма маркировки в този цвят
notes-empty-highlights = Още няма маркировки
notes-empty-bookmarks = Още няма отметки
notes-empty-title = Още няма бележки
notes-empty-hint = Задръжте дума и плъзнете, за да маркирате. Докоснете горния десен ъгъл на страница, за да ѝ сложите отметка.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Задръжте дума и плъзнете, за да маркирате. Изберете „Отметка“ в менюто, за да сложите отметка на страница.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Докоснете горния десен ъгъл на страница, за да ѝ сложите отметка.
notes-empty-bookmark-hint-menu = Изберете „Отметка“ в менюто, за да сложите отметка на страница.
notes-loading = Зареждане на бележките…
notes-load-error = Маркировките не могат да се заредят: { $error }
# Short messages, here and in notes-removed.
notes-saved = Запазено
notes-removed = Премахнато
notes-saved-after-retry = Запазено след повторен опит
notes-save-error = Маркировките и бележките не могат да се запазят: { $error }
notes-bookmark-error = Страницата не може да се отбележи с отметка: { $error }
notes-limit-note =
    { $limit ->
        [one] Една бележка може да съдържа до { $limit } знак.
       *[other] Една бележка може да съдържа до { $limit } знака.
    }
notes-import-validating = Четене и проверка…
notes-import-error =
    Прегледът на този импорт не може да се направи: { $error }

    Прегледайте отново, за да продължите.
notes-import-nothing = Няма намерени бележки от KOReader за тази книга.
notes-import-path-changed = Пътят се промени. Прегледайте новия файл, за да видите какво съдържа.
notes-import-choose-file = Изберете файл metadata.epub.lua и прегледайте импорта.
notes-import-confirm = Потвърждаване на импорта
notes-import-preview = Преглед на импорта
notes-import-text-changed = Оформлението на текста се промени. Прегледайте импорта отново.
notes-import-highlights-changed = Маркировките се промениха. Прегледайте импорта отново.
notes-import-summary =
    Нови: { $highlights ->
        [one] { $highlights } маркировка
       *[other] { $highlights } маркировки
    }, { $bookmarks ->
        [one] { $bookmarks } отметка
       *[other] { $bookmarks } отметки
    } · вече импортирани: { $duplicates } · неразрешени: { $unresolved } · неподдържани: { $unsupported }
notes-import-unresolved-highlights = Неразрешените маркировки се импортират без страница.
notes-import-unresolved-bookmarks = Неразрешените отметки се пропускат.
notes-import-one-way = Еднопосочен импорт. Файловете на KOReader остават непроменени.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Предишна
extend-page-on = Следваща
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Плъзнете края или обърнете страницата
# Buttons that end the selection, here and to extend-cancel.
extend-done = Готово
extend-save = Запазване
extend-cancel = Отказ

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Изтриване
# In place of an author’s name.
book-author-unknown = Неизвестен автор
book-details-amazon = Отваря се в четеца на Amazon.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Автор
book-fact-days-read = Дни с четене
book-fact-file = Файл
book-fact-first-read = Първо четене
book-fact-format = Формат
book-fact-language = Език
book-fact-metadata-error = Грешка в метаданните
# How fast the book is read.
book-fact-pace = Темп на четене
book-fact-pace-value = { $pace } думи/мин
book-fact-pages-read = Прочетени страници
book-fact-series = Серия
# Reading, finished and so on.
book-fact-status = Състояние
book-fact-status-pinned = { $status } (закачена в Начало)
book-fact-status-removed = { $status } (премахната от Начало)
book-fact-time-read = Време за четене
book-fact-title = Заглавие
book-stats-heading = Статистика за четене
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Прочетена
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = препрочита се { $percent }%
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Добавена: { $when }
# A button at the bottom of Home.
home-card-library = Библиотека
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Статистика
home-catalogs-line = Изтегляне на книги от каталозите
home-choose-folders = Избор на папки
home-choose-folders-line = Ако книгите вече са на { $device }
home-empty-formats = Могат да се четат EPUB, PDF, FB2, MOBI, AZW3, KFX, комикси, Markdown и текстови файлове.
home-empty-line = Книгите ще са тук
home-empty-title = Още няма книги
home-folder-missing = { -app-name } не може да намери папката на вашата библиотека. Може да е преименувана, преместена или изтрита.
home-looking-line = Ще се появят тук
home-looking-note = При много книги това може да отнеме няколко минути.
home-looking-title = Търсене на книги
home-open-library-prompt = Отворете книга от Библиотека, за да започнете да четете
home-page-of = Страница { $page } от { $pages }
home-send-books = Изпращане на книги през Wi-Fi
home-send-books-line = От телефон или компютър
# Beside the cover of a book that isn’t started.
home-start-reading = Започване на четенето
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = { $time } до края
# The name of the page Home, on the bar at the bottom.
home-title = Начало
# A book of a series, on Home.
home-volume = Книга { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Прочетена
nav-goal-min = { $done } от { $goal } мин
nav-goal-pages =
    { $count ->
        [one] { $done } от { $goal } страница
       *[other] { $done } от { $goal } страници
    }
# A button while selecting books and folders: selects all of them.
library-action-all = Всички
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Изтрий
library-action-details = Детайли
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Прочетена
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Изоставена
library-action-move = Къде
library-action-open = Отваряне
library-action-select = Избиране
library-action-synopsis = Резюме
# A button: to the page before.
library-back = Назад
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Преглед по
library-browse-files = Папки и файлове
library-browse-show = Показване
library-browse-sort = Сортиране
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Запазване и на двете
library-count-finished =
    { $count ->
        [one] { $count } прочетена
       *[other] { $count } прочетени
    }
library-count-items =
    { $count ->
        [one] 1 елемент
       *[other] { $count } елемента
    }
library-count-other-files =
    { $count ->
        [one] 1 друг файл
       *[other] { $count } други файла
    }
# While the contents of a folder are counted.
library-counting = Броене…
library-delete-book-error = Книгата не може да се изтрие: { $error }
library-delete-book-text = Книгата се изтрива от { $device } заедно с позицията в нея.
library-delete-folder-books =
    { $count ->
        [one] Папката и книгата в нея се изтриват от { $device } заедно с позицията в книгата.
       *[other] Папката и книгите в нея ({ $count }) се изтриват от { $device } заедно с позицията във всяка.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = Папката и всичко в нея се изтриват от { $device }: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] Папката е празна. Изтрива се от { $device }.
        [1] Папката и празната папка в нея се изтриват от { $device }.
       *[other] Папката и празните папки в нея ({ $count }) се изтриват от { $device }.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Преди спирането са премахнати: { $books }.
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = В нея има и: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] От { $device } се изтриват: { $items }.
        [1] От { $device } се изтриват заедно с позицията в книгата: { $items }.
       *[other] От { $device } се изтриват заедно с позицията във всяка книга: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] Да се изтрие ли { $count } елемент?
       *[other] Да се изтрият ли { $count } елемента?
    }
library-delete-title = Да се изтрие ли „{ $name }“?
library-deleted-book-keep-sidecar = Изтрита е „{ $name }“, но данните ѝ от KOReader не могат да се премахнат
# $items is library-count-items: “3 items”.
library-deleted-items = Изтрити: { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = Изтрити: { $items } (запазени данни от KOReader за { $books })
library-deleted-name = Изтрита е „{ $name }“
# While it works, here and in the other short texts with “…”.
library-deleting = Изтриване…
library-empty-folder = Тази папка е празна
library-empty-folder-line = За да преместите книга тук, задръжте я в библиотеката и изберете „Къде“.
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = Няма жанрове. Те идват от собствените етикети на книгите: теми на EPUB, етикети на calibre, етикети на Markdown.
library-empty-group = Тази група е празна
library-empty-series = Няма серии. Те идват от метаданните на EPUB, FB2 и calibre.
library-finding-books = Търсене на книги
library-finish-body =
    { $count ->
        [one] Незавършената книга ще се отбележи като прочетена. Позицията в нея остава.
       *[other] Незавършените { $count } книги ще се отбележат като прочетени. Позицията във всяка остава.
    }
library-finish-body-uncounted = Незавършените книги ще се отбележат като прочетени. Позицията във всяка остава.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] Завършване на { $count } елемент?
       *[other] Завършване на { $count } елемента?
    }
library-finish-title = Завършване на „{ $name }“?
# The answer that does it, under library-finish-title.
library-finish-answer = Прочетена
library-finished-of = Прочетени: { $finished } от { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = Папката е създадена
library-folder-renamed = Папката е преименувана
# What became of a book: stopped reading without finishing it.
library-gave-up = Изоставена
library-go-to-a-letter = Към буква
library-go-to-a-page = Към страница
# Under the name of a held book: where it is.
library-held-in = В { $place }
# Under Delete: changes nothing.
library-keep = Оставяне
library-leave-as-is = Без промяна
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } и { $last }
library-loading-states = Зареждане на състоянията на четене…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Отбелязана като изоставена
library-marked-finished = Отбелязана като прочетена
library-marked-books-finished =
    { $count ->
        [one] { $count } книга е отбелязана като прочетена
       *[other] { $count } книги са отбелязани като прочетени
    }
library-marked-books-unfinished =
    { $count ->
        [one] { $count } книга е отбелязана като незавършена
       *[other] { $count } книги са отбелязани като незавършени
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] { $count } книга в „{ $name }“ е отбелязана като прочетена
       *[other] { $count } книги в „{ $name }“ са отбелязани като прочетени
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] { $count } книга в „{ $name }“ е отбелязана като незавършена
       *[other] { $count } книги в „{ $name }“ са отбелязани като незавършени
    }
library-marked-unfinished = Отбелязана като незавършена
library-marking-progress = Отбелязване на „{ $name }“…
library-marking-several = Отбелязване…
library-missing-folders-hint =
    { $count ->
        [1] Изберете папките отново или обновете, ако се е върнала.
       *[other] Изберете папките отново или обновете, ако са се върнали.
    }
library-missing-folders-line1 =
    { $count ->
        [1] { -app-name } не може да намери папката на библиотеката { $paths }. Може да е преименувана, преместена или изтрита.
       *[other] { -app-name } не може да намери папките на библиотеката { $paths }. Може да са преименувани, преместени или изтрити.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = Премества се
library-move-cancelled =
    { $skipped ->
        [0] Преместени { $moved } от { $total } · останалите са оставени на място
       *[other] Преместени { $moved } от { $total } · пропуснати: { $skipped } · останалите са оставени на място
    }
# What is asked, on the bar at the bottom.
library-move-choose = Изберете папка
# A button.
library-move-here = Преместване тук
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = Вече е тук
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = Нова папка в { $folder }
library-move-one = Преместване на { $name }
library-move-one-to = Преместване на { $name } в { $folder }
library-move-several-to =
    { $count ->
        [one] Преместване на { $count } елемент в { $folder }
       *[other] Преместване на { $count } елемента в { $folder }
    }
library-move-they-are-here = Вече са тук
# The page to choose a folder on.
library-move-to = Преместване в
library-moved-items =
    { $skipped ->
        [0] Преместени: { $items }
       *[other] Преместени: { $items } · пропуснати: { $skipped }
    }
# A button and a title.
library-new-folder-title = Нова папка
# In place of a number of books.
library-no-books-short = Няма книги
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = Незавършена
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Не в Начало
# A short message: the open book’s file is gone.
library-open-book-removed = Книгата е премахната
library-open-state-unreadable = Запазеното място на тази книга не може да се прочете. Опитайте отново след малко.
# Why is on the line under it.
library-cannot-open = „{ $name }“ не може да се отвори
library-looking = Търсене на книги…
# A group of the books that fit in no other.
library-other-books = Други книги
# A button on a held book: keep it on Home.
library-pin = Закачане
library-pin-limit =
    { $max ->
        [one] Може да се закачи най-много { $max } книга. Първо откачете една.
       *[other] Могат да се закачат най-много { $max } книги. Първо откачете една.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Закачена в Начало
library-removed-from-home = Премахната от Начало
# A button on a held folder: one short word.
library-rename = Ново име
# A button: looks for books once more.
library-rescan = Обновяване
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Само данните ѝ от KOReader
library-same-name-file = Файл с това име
library-same-name-folder = Папка с това име
# A switch: the next answer counts for the rest too.
library-same-name-others = Същото и за останалите
library-same-name-progress = Преместени: { $moved } от { $total }
library-same-name-skip = Пропускане
library-same-name-stop = Спиране тук
library-same-name-title = { $name } вече е там
library-save-choices-error = Сортирането и изгледът не могат да се запазят: { $error }
library-save-nav-error = Навигацията в библиотеката не може да се запази: { $error }
library-save-status-error = Състоянието на книгата не може да се запази: { $error }
# A heading over earlier searches.
library-search-before = Предишни търсения
# A heading over the parts of the library to search.
library-search-in = Търсене в
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Добавени наскоро
library-search-nothing = Няма резултати
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = Няма резултати в { $place }
# A button under library-search-nothing-in.
library-search-everywhere = Във всички книги
library-search-nothing-line = Опитайте с по-малко букви или с друго заглавие или автор.
library-search-placeholder = Заглавие, автор, серия или жанр
# A button: takes an earlier search off the list.
library-search-remove = Премахване
library-search-remove-all = Изчистване
# A title and a button.
library-search-title = Търси
library-selection-changed = Изборът се промени; изберете отново
library-selection-count =
    { $count ->
        [one] 1 избрана
       *[other] { $count } избрани
    }
library-selection-hint = Докоснете книга или папка, за да я добавите
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Прочетена
library-synopsis-empty = Тази книга няма резюме
library-synopsis-empty-sheet = Тази книга няма резюме.
library-synopsis-error = Резюмето не може да се прочете: { $error }
# The name of the page Library.
library-title = Библиотека
library-unfinish-body =
    { $count ->
        [one] Книгата ще се отбележи като незавършена. Отваря се там, докъдето е стигнало четенето.
       *[other] Тези { $count } книги ще се отбележат като незавършени. Всяка се отваря там, докъдето е стигнало четенето.
    }
library-unfinish-body-uncounted = Книгите ще се отбележат като незавършени. Всяка се отваря там, докъдето е стигнало четенето.
library-unfinish-title = Вече не е завършена?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Незавършена
library-unpinned = Откачена от Начало
# A short message after Rescan.
library-updated = Библиотеката е актуализирана
# How the library looks: as covers, or as a list.
library-view-covers = Корици
library-view-list = Списък
