### Verso UI Localization (Ukrainian)

## Locale Metadata

locale-name = Українська
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = Скасувати
# On the keyboard: closes it.
action-done = Готово
action-ok = ОК
action-save = Зберегти
common-cancel = Скасувати
common-close = Закрити
# A button that shows more about it.
common-details = Деталі
common-ok = ОК
common-try-again = Повторити
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Вимкнено
# The same for one that is on.
switch-on = Увімкнено

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = січ
month-short-2 = лют
month-short-3 = бер
month-short-4 = кві
month-short-5 = тра
month-short-6 = чер
month-short-7 = лип
month-short-8 = сер
month-short-9 = вер
month-short-10 = жов
month-short-11 = лис
month-short-12 = гру
# The name of a month alone or before the year: “January 2026”.
month-long-1 = січень
month-long-2 = лютий
month-long-3 = березень
month-long-4 = квітень
month-long-5 = травень
month-long-6 = червень
month-long-7 = липень
month-long-8 = серпень
month-long-9 = вересень
month-long-10 = жовтень
month-long-11 = листопад
month-long-12 = грудень
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = січня
month-genitive-2 = лютого
month-genitive-3 = березня
month-genitive-4 = квітня
month-genitive-5 = травня
month-genitive-6 = червня
month-genitive-7 = липня
month-genitive-8 = серпня
month-genitive-9 = вересня
month-genitive-10 = жовтня
month-genitive-11 = листопада
month-genitive-12 = грудня
date-release = { $day } { $month } { $year }
clock-date = { $day } { $month } { $year }
clock-date-short = { $day } { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } AM
clock-pm = { $time } PM
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = сьогодні о { $time }
clock-since-yesterday = учора о { $time }
clock-since-month-day = { $day } { $month }
clock-since-date = { $day } { $month } { $year }
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = сьогодні
clock-ago-yesterday = учора
clock-ago-days =
    { $count ->
        [one] { $count } день тому
        [few] { $count } дні тому
       *[many] { $count } днів тому
    }

## Shared Formatting: Durations, Sizes & Domain Labels

# Lengths of time, here and to duration-hours-min. Very little room: use the shortest usual form.
duration-under-min = < 1 хв
duration-min = { $minutes } хв
duration-hours = { $hours } год
duration-hours-min = { $hours } год { $minutes } хв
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
browse-all-books = Усі книги
browse-authors = Автори
browse-series = Серії
browse-genres = Жанри
browse-status = Стан
browse-count-folders =
    { $count ->
        [one] { $count } папка
        [few] { $count } папки
       *[many] { $count } папок
    }
browse-count-books =
    { $count ->
        [one] { $count } книга
        [few] { $count } книги
       *[many] { $count } книг
    }
browse-count-authors =
    { $count ->
        [one] { $count } автор
        [few] { $count } автори
       *[many] { $count } авторів
    }
browse-count-series =
    { $count ->
        [one] { $count } серія
        [few] { $count } серії
       *[many] { $count } серій
    }
browse-count-genres =
    { $count ->
        [one] { $count } жанр
        [few] { $count } жанри
       *[many] { $count } жанрів
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Читаю
status-not-started = Не розпочато
status-finished = Прочитано
status-gave-up = Покинуто
library-unknown-author = Невідомий автор
# A group of the books that have no series.
library-not-in-a-series = Поза серіями
# In place of a book’s language.
library-language-unknown = Невідома
library-language-detected = { $language } (визначено)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (визначено; у файлі: { $tagged })
language-name-af = африкаанс
language-name-ak = акан
language-name-sq = албанська
language-name-am = амхарська
language-name-ar = арабська
language-name-hy = вірменська
language-name-az = азербайджанська
language-name-eu = баскська
language-name-be = білоруська
language-name-bn = бенгальська
language-name-bs = боснійська
language-name-br = бретонська
language-name-bg = болгарська
language-name-my = бірманська
language-name-ca = каталонська
language-name-zh = китайська
language-name-hr = хорватська
language-name-cs = чеська
language-name-da = данська
language-name-nl = нідерландська
language-name-en = англійська
language-name-eo = есперанто
language-name-et = естонська
language-name-fo = фарерська
language-name-fi = фінська
language-name-fr = французька
language-name-fy = фризька
language-name-gl = галісійська
language-name-ka = грузинська
language-name-de = німецька
language-name-el = грецька
language-name-gu = гуджараті
language-name-he = іврит
language-name-hi = гінді
language-name-hu = угорська
language-name-is = ісландська
language-name-id = індонезійська
language-name-ga = ірландська
language-name-it = італійська
language-name-ja = японська
language-name-jv = яванська
language-name-kn = каннада
language-name-kk = казахська
language-name-km = кхмерська
language-name-ko = корейська
language-name-ky = киргизька
language-name-lo = лаоська
language-name-la = латинська
language-name-lv = латиська
language-name-lt = литовська
language-name-lb = люксембурзька
language-name-mk = македонська
language-name-ms = малайська
language-name-ml = малаялам
language-name-mt = мальтійська
language-name-mr = маратхі
language-name-mn = монгольська
language-name-ne = непальська
language-name-no = норвезька
language-name-nb = норвезька (букмол)
language-name-nn = норвезька (нюношк)
language-name-oc = окситанська
language-name-or = орія
language-name-fa = перська
language-name-pl = польська
language-name-pt = португальська
language-name-pa = панджабі
language-name-ro = румунська
language-name-ru = російська
language-name-gd = шотландська гельська
language-name-sr = сербська
language-name-sn = шона
language-name-si = сингальська
language-name-sk = словацька
language-name-sl = словенська
language-name-es = іспанська
language-name-sw = суахілі
language-name-sv = шведська
language-name-tl = тагальська
language-name-tg = таджицька
language-name-ta = тамільська
language-name-tt = татарська
language-name-te = телугу
language-name-th = тайська
language-name-tr = турецька
language-name-tk = туркменська
language-name-uk = українська
language-name-ur = урду
language-name-uz = узбецька
language-name-vi = в’єтнамська
language-name-cy = валлійська
language-name-yi = їдиш
language-name-zu = зулуська
# What books are sorted by, here and to sort-recently-added.
sort-title = Назва
sort-author = Автор
sort-series = Серія
sort-recently-read = Дата читання
sort-recently-added = Дата додавання
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Автор
bar-item-percent = Відсоток
bar-item-book-page = Сторінка книги
bar-item-battery = Батарея
reader-bar-pages-left =
    { $count ->
        [one] { $count } сторінка до кінця
        [few] { $count } сторінки до кінця
       *[many] { $count } сторінок до кінця
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] ще { $count } сторінка
        [few] ще { $count } сторінки
       *[many] ще { $count } сторінок
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, кадр { $number } з { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, частина { $number } з { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = { $time } до кінця розділу
reader-bar-time-left-book = { $time } до кінця книги
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Маркер
annotation-style-underline = Підкреслено
annotation-style-strikethrough = Закреслено
color-yellow = Жовтий
color-orange = Помаранчевий
color-blue = Синій
color-pink = Рожевий
color-green = Зелений
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = Вимкнено
auto-rotate-portrait = Книжкова
auto-rotate-landscape = Альбомна
auto-rotate-all = Усі

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = Wi-Fi вимкнено. Увімкніть його, щоб перевірити.
update-err-not-connected = Wi-Fi ще не підключився до мережі.
update-err-no-connection = Не вдалося підключитися до Wi-Fi. Перевірте, чи є поруч збережена мережа.
update-err-timeout = Сервер оновлень надто довго не відповідав.
update-err-unreachable = Сервер оновлень недоступний. Чи є в мережі інтернет?
update-err-tls = Не вдалося встановити захищене з’єднання. Перевірте дату й час на { $device }.
update-err-not-found = На сервері оновлень не знайдено жодного випуску.
update-err-http-status = Сталася помилка на сервері оновлень (код { $code }).
update-err-too-large = Сервер оновлень надіслав несподівано великий файл.
update-err-insecure = Адреса оновлень незахищена (без HTTPS).
update-err-fetch-other = Не вдалося завантажити відомості про випуск.
update-err-no-keys = У цій збірці немає ключів випуску, тому перевірка неможлива.
update-err-needs-newer = Для цього випуску спершу потрібна новіша версія. Установіть її вручну.
update-err-manifest = Відомості про випуск пошкоджені.
update-err-unsigned = Підпис випуску неправильний, тому випуск пропущено.
update-err-stale = Сервер запропонував старіший випуск, ніж раніше, тому його пропущено.
update-err-unread = Не вдалося прочитати записи оновлень. Повторіть спробу за хвилину.
# What went wrong with the last check, a sentence.
update-err-unknown = Остання перевірка не вдалася.
update-status-checking = Перевірка…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Остання спроба: { $tried }. { $error }
update-status-error-checked = { $error } Остання перевірка: { $checked }.
update-status-error-tried-checked = Остання спроба: { $tried }. { $error } Остання перевірка: { $checked }.
update-status-available = Доступна версія { -app-name } { $version }, розмір: { $size }.
update-status-available-checked = Доступна версія { -app-name } { $version }, розмір: { $size }. Остання перевірка: { $checked }.
update-status-available-skipped = Доступна версія { -app-name } { $version }, розмір: { $size }. Її пропущено.
update-status-available-skipped-checked = Доступна версія { -app-name } { $version }, розмір: { $size }. Її пропущено. Остання перевірка: { $checked }.
update-status-from-file = Версію { -app-name } { $version } можна встановити з файлу на { $device }.
update-status-from-file-blocked = Версія { -app-name } { $version } вже на { $device }, але для встановлення бракує файлів.
update-status-up-to-date = Оновлень немає. Остання перевірка: { $checked }.
update-status-never-checked = Ще не перевірялося.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = Wi-Fi вимкнено
update-dl-title-not-connected = Wi-Fi не підключено
update-dl-title-no-connection = Не вдалося підключитися до Wi-Fi
update-dl-title-tls = Немає захищеного з’єднання
update-dl-title-server = Сервер оновлень недоступний
update-dl-title-verification = Оновлення не пройшло перевірку
update-dl-title-refused = Це оновлення не можна встановити
update-dl-title-unread = Не вдалося прочитати записи оновлень
update-dl-title-low-battery = Низький заряд батареї
update-dl-title-no-space = Недостатньо місця
update-dl-title-up-to-date = Уже найновіша версія
update-dl-title-newer = Вийшла новіша версія
update-dl-title-update-first = Спершу оновіть застосунок
update-dl-title-already-installed = Уже встановлено
update-dl-title-unavailable = Недоступно
update-dl-title-already-removed = Уже видалено
update-dl-title-stopped = Завантаження перервалося
update-dl-title-save = Не вдалося зберегти оновлення
update-dl-title-cancelled = Оновлення скасовано
update-dl-err-wifi-off-place = Увімкніть Wi-Fi (Параметри → Загальні → Wi-Fi) і повторіть спробу.
update-dl-err-not-connected = Wi-Fi увімкнено, але він ще не підключився до мережі. Повторіть спробу за мить.
update-dl-err-manifest = Відомості про випуск були пошкоджені, тому нічого не завантажено. Спробуйте пізніше.
update-dl-err-unsigned = Підпис випуску неправильний, тому нічого не завантажено.
update-dl-err-low-battery = Заряд батареї: { $percent }%. Щоб оновити, зарядіть до { $min }% або підключіть зарядний пристрій.
update-dl-err-no-space = Для оновлення на { $device } бракує місця: { $size }. Видаліть кілька книг і повторіть спробу.
update-dl-err-disk-full = Під час завантаження на { $device } скінчилося місце. Видаліть кілька книг і повторіть спробу.
update-dl-err-up-to-date = Найновішу версію вже встановлено.
update-dl-err-release-changed = Тим часом вийшла версія { $version }. Запустіть оновлення ще раз, щоб отримати її.
update-dl-err-module-update-first = Для цього завантаження потрібна найновіша версія застосунку. Оновіть його й повторіть спробу.
update-dl-err-module-installed = Це завантаження вже встановлено.
update-dl-err-module-unknown = Це завантаження більше не пропонується.
update-dl-err-not-installed = Це завантаження не встановлено.
update-dl-err-network = Завантаження перервалося. Повторіть спробу, щоб продовжити.
update-dl-err-damaged = Завантажене оновлення пошкоджене, тому нічого не змінено. Спробуйте пізніше.
update-dl-err-storage = Не вдалося зберегти оновлення в пам’яті { $device }.
update-dl-err-cancelled = Оновлення скасовано.
update-dl-title-part-damaged = Скопійований файл пошкоджено
update-dl-title-files-changed = Файл змінився
update-dl-title-blocked = Бракує файлів
update-dl-err-part-damaged = Файл { $file } пошкоджено, тому нічого не змінено. Скопіюйте його ще раз.
update-dl-err-files-changed = Файл змінили або видалили. Скопіюйте його на { $device } ще раз.
# $files is a list of file names.
update-dl-err-blocked = Поруч з оновленням бракує файлів: { $files }. Спершу скопіюйте їх туди.
dict-dl-err-not-found = На сервері не знайдено списку словників.
dict-dl-err-http-status = Сталася помилка на сервері словників (код { $code }).
dict-dl-err-unreachable = Сервер словників недоступний. Чи є в мережі інтернет?
dict-dl-err-catalog-newer = Для списку словників потрібна новіша версія застосунку.
dict-dl-err-catalog-damaged = Список словників пошкоджено.
dict-dl-err-catalog-unsigned = Підпис списку словників неправильний, тому список пропущено.
dict-dl-err-stale = Сервер надіслав старіший список словників, тому його пропущено.
dict-dl-err-not-offered = Цей словник більше не пропонується.
dict-dl-err-update-verso = Для цього словника потрібна версія застосунку { $version } або новіша.
dict-dl-err-low-battery = Заряд батареї: { $percent }%. Зарядіть до { $min }% або підключіть зарядний пристрій.
dict-dl-err-no-space = Потрібно місця: { $needed }, вільно: { $free }. Спершу видаліть кілька книг або словників.
dict-dl-err-disk-full = Скінчилося місце. Звільніть трохи й повторіть спробу.
dict-dl-err-download = Завантаження перервалося. Повторіть спробу, щоб продовжити з того самого місця.
dict-dl-err-damaged = Завантажений файл пошкоджено, тому нічого не встановлено. Повторіть спробу.
dict-dl-err-storage = Не вдалося зберегти словник: { $error }
dict-dl-err-not-installed = Цей словник не встановлено.
dict-dl-err-cancelled = Скасовано.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Неправильне ім’я користувача або пароль
sync-err-forbidden = Сервер відмовив у доступі
sync-err-too-many-requests = Сервер перевантажений
sync-err-status = Відповідь сервера: { $code }
sync-err-network = Сервер недоступний: { $error }
sync-err-unreadable = Не вдалося прочитати відповідь сервера
sync-err-not-sync-server = За цією адресою відповів не сервер синхронізації: перевірте адресу
sync-err-conflict = На іншому пристрої є новіше місце
sync-err-not-kept = Сервер не зберіг місце: перевірте адресу й ім’я користувача
sync-err-off = Синхронізацію прогресу вимкнено
sync-err-no-login = Не вказано даних для входу на сервер
sync-err-storage = Не вдалося прочитати збережений стан синхронізації
sync-addr-spaces = В адресі не може бути пробілів
sync-addr-scheme = Адреса має починатися з https:// або http://
translate-key-too-long = API-ключ задовгий.
translate-key-invalid = Це не схоже на API-ключ DeepL.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = Не вдалося вимкнути Wi-Fi
net-err-wifi-on = Не вдалося ввімкнути Wi-Fi
net-err-bluetooth-switch = Не вдалося перемкнути Bluetooth
net-err-bluetooth-on = Не вдалося ввімкнути Bluetooth
net-err-bluetooth-off = Не вдалося вимкнути Bluetooth
net-err-wifi-ssh = Не вдалося перемкнути Wi-Fi або SSH
net-err-ssh-stop-wifi-on = Не вдалося зупинити SSH. Wi-Fi залишено ввімкненим.
net-err-ssh-start = Не вдалося запустити SSH
net-err-ssh-stop = Не вдалося зупинити SSH
ssh-not-installed = Не встановлено (немає { $path })
ssh-no-keys = Немає SSH-ключів: додайте ключ до { $path }

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = Вийти з { -app-name }?
# A button: closes the app.
exit-button = Вийти
exit-home-opens = Відкриється головний екран { $device }.
# A button: doesn’t exit.
exit-stay = Залишитися
exit-ssh-on-title = SSH досі ввімкнено
exit-ssh-on-message = Після виходу він працюватиме далі, тож інші пристрої зможуть підключатися.
exit-ssh-turning-off = Вимкнення SSH…
exit-ssh-off-and-exit = Вимкнути й вийти
exit-ssh-leave-on = Вийти, не вимикати
exit-ssh-off-failed = Не вдалося вимкнути SSH. Можна повторити спробу або вийти, не вимикаючи його.
exit-dictionary-busy = Параметри словників ще зберігаються. Повторіть спробу за мить.
usb-connected-title = Підключено до комп’ютера
usb-connected-message = Щоб копіювати файли, спершу потрібно вийти. Якщо { $device } лише заряджається, можна читати далі.
# A button: closes the question.
usb-keep-reading = Читати далі
sleep-refused-downloading = Сон недоступний, поки завантажується оновлення
sleep-refused-kept-awake = Сон недоступний, поки ввімкнено «Не засинати»
sleep-refused-failed = Не вдалося перевести { $device } у режим сну
# A short message; $name is the file’s.
report-saved = Звіт збережено: { $name }
report-failed = Не вдалося створити звіт
report-saved-title = Звіт збережено
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = Щоб надіслати, відскануйте код або відкрийте:
# $path is the report’s file.
report-send-attach = Додайте там файл { $path }. Його можна скопіювати через USB або так: Передача через Wi-Fi → Файли → Звіти. Назви книг зі звіту прибрано, але опубліковане там може прочитати будь-хто.
screenshot-in =
    { $count ->
        [one] Знімок екрана за { $count } секунду
        [few] Знімок екрана за { $count } секунди
       *[many] Знімок екрана за { $count } секунд
    }
screenshot-still-saving = Попередній знімок екрана ще зберігається
screenshot-save-failed = Не вдалося зберегти знімок екрана
screenshot-saved = Знімок екрана збережено: { $name }
screenshot-no-space = Недостатньо місця для знімка екрана
screenshot-frozen = Під час перезапуску зберегти не можна
toast-save-auto-rotate-failed = Не вдалося зберегти автоповорот
toast-save-auto-brightness-failed = Не вдалося зберегти автояскравість
toast-auto-brightness-refused = Kindle не ввімкнув автояскравість
toast-save-dark-mode-failed = Не вдалося зберегти темний режим
toast-save-page-animation-failed = Не вдалося зберегти анімацію гортання
toast-save-page-buttons-failed = Не вдалося зберегти кнопки гортання
toast-save-page-taps-failed = Не вдалося зберегти дотики до сторінки
# Taps on the page of a book were turned off.
toast-only-swipes = Тепер лише свайпи. Меню — свайп угору.
toast-save-swipe-flashes-failed = Не вдалося зберегти зсув замість блимання
toast-save-deep-blacks-failed = Не вдалося зберегти глибший чорний
toast-save-orientation-failed = Не вдалося зберегти орієнтацію
toast-creating-report = Створення звіту…
toast-sync-setup-first = Спершу налаштуйте синхронізацію прогресу
toast-syncing = Синхронізація…
# A short message after sync.
toast-synced = Синхронізовано
untested-title = На цьому { $device } ще не перевірено
untested-message-place = Роботу на { $model } ще не перевірено. Якщо щось не так: Параметри → Загальні → Довідка → Повідомити про проблему.
# A page of Settings for developers.
developer-title = Для розробників
developer-keep-awake = Не засинати
developer-keep-awake-note = Автоматичного сну не буде до перезавантаження { $device }. Кнопка живлення й чохол тим часом не діють.
developer-keep-awake-error = Не вдалося змінити «Не засинати»

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Очистити екран
tile-transfer = Передача через Wi-Fi
# The same where the tile is narrow.
tile-transfer-short = Передача
tile-calibre = Calibre
tile-settings = Параметри
# Puts the device to sleep.
tile-sleep = Сон
# Also a row of Settings, General: closes the app.
tile-exit = Вихід
# Saves a problem report.
tile-report = Звіт
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Знімок
# Opens the page about the device.
tile-about = Про пристрій
drawer-checking = Перевірка…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Темний
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Повернути
# The page slides when it is turned.
drawer-tile-animation = Анімація
# The two page buttons change places.
drawer-tile-swap-keys = Поміняти кнопки
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Дотики
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Без блимання
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Глибший чорний
# A button: syncs the place with other devices now.
drawer-tile-sync = Надіслати місце
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Авто
# The title of the choice that Rotate opens.
drawer-rotation = Поворот екрана
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Книжкова
rotation-upside-down = Догори дном
rotation-left-up = Лівий бік угору
rotation-right-up = Правий бік угору
rotation-left-up-note = «Лівий бік угору»: лівий бік { $device } опиняється вгорі.
rotation-auto-rotate = Автоповорот
# A key of the keyboard: starts the search. One word.
keyboard-search = Шукати
keyboard-languages-heading = Мови на клавіші з глобусом
# The page of a list: “2 of 5”.
pager-counter = { $current } з { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = Не вдалося показати цей текст: { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Назад
# The title of a book’s table of contents.
contents-title = Зміст
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Виноски та примітки в кінці
contents-notes-out = Не рахувати
# In place of the list.
contents-loading = Завантаження змісту…
contents-empty = У цій книзі немає змісту
contents-count-in = Рахувати в прогресі
contents-leave-out = Не рахувати в прогресі
contents-entry-pages =
    { $count ->
        [one] { $count } сторінка
        [few] { $count } сторінки
       *[many] { $count } сторінок
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Перейти
footnote-empty = У цій виносці немає тексту.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Обрізати поля
page-view-contrast = Контраст
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Показувати
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Сторінка
page-view-width = Ширина
page-view-columns = Колонки
page-view-grid = Сітка
page-view-panels = Кадри
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = Справа наліво

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = Пам’ять { $device }
folder-add-action = Додати цю папку
folder-use-instead = Вибрати натомість цю папку
folder-overridden = Папки бібліотеки задано у VERSO_BOOKS.
folder-library-add-note = Книги з цієї папки та вкладених папок з’являться в бібліотеці.
folder-library-narrow-note = У бібліотеці буде лише ця папка замість { $outer }.
folder-library-already = Ця папка вже є в бібліотеці.
# A short message; $name is a folder.
folder-added = Додано { $name }
folder-library-uses = Тепер у бібліотеці { $name }
folder-save-library-error = Не вдалося зберегти папки бібліотеки
folder-open-error = Не вдалося відкрити цю папку.
# A button: goes to the folder this one is in.
folder-up-to = Угору: { $folder }
# In place of the list.
folder-no-subfolders = Немає вкладених папок
folder-choice-no-books = На цьому { $device } ще немає книг. Підтримуються EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, комікси й Markdown, але не книги з DRM. Надішліть кілька книг через Wi-Fi з комп’ютера чи телефона.
folder-choice-loose-cap = Понад 1000 книг лежать просто в пам’яті { $device }, поза папками, тому їх не видно. Перенесіть їх у папку через USB або на вкладці «Файли» передачі через Wi-Fi.
folder-choice-loose =
    { $count ->
        [one] { $count } книга лежить просто в пам’яті { $device }, поза папками, тому її не видно. Перенесіть її в папку через USB або на вкладці «Файли» передачі через Wi-Fi.
        [few] { $count } книги лежать просто в пам’яті { $device }, поза папками, тому їх не видно. Перенесіть їх у папку через USB або на вкладці «Файли» передачі через Wi-Fi.
       *[many] { $count } книг лежать просто в пам’яті { $device }, поза папками, тому їх не видно. Перенесіть їх у папку через USB або на вкладці «Файли» передачі через Wi-Fi.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = Немає книг
folder-choice-cap-books = Понад 1000 книг
folder-choice-books-count =
    { $count ->
        [one] { $count } книга
        [few] { $count } книги
       *[many] { $count } книг
    }
folder-choice-looking = Пошук книг на цьому { $device }…
folder-choice-inside-chosen = Вона всередині вибраної папки { $folder }
folder-choice-keep-one = Потрібна хоча б одна папка
dict-folder-verso-always = Це власна папка словників застосунку, вона завжди використовується.
dict-folder-already = Уже є серед папок словників як «{ $name }».
dict-folder-max =
    { $max ->
        [one] Пошук можливий щонайбільше в { $max } папці. Спершу приберіть одну.
        [few] Пошук можливий щонайбільше у { $max } папках. Спершу приберіть одну.
       *[many] Пошук можливий щонайбільше в { $max } папках. Спершу приберіть одну.
    }
dict-folder-search-note = Буде знайдено словники StarDict у цій папці та вкладених папках.
dict-folder-already-simple = Уже є серед папок словників.
dict-folder-save-error = Не вдалося зберегти папки словників
# The title of a page: the folders with dictionaries.
dict-folders-title = Папки словників
dict-folders-add-koreader = Додати папку KOReader
# A button: reads the folders once more.
dict-folders-look-again = Шукати знову
dict-folders-add-search = Додати папку словників
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = Завантаження
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = Немає словників
dict-folders-count =
    { $count ->
        [one] { $count } словник
        [few] { $count } словники
       *[many] { $count } словників
    }
dict-folders-not-installed = Не встановлено
dict-folders-not-found = Не знайдено
dict-folders-unreadable = Прочитано не все · { $count }
dict-folders-limit = Забагато файлів · { $count }
dict-folders-always-included = Завжди в пошуку · { $status }
dict-folders-limit-detail = Пошук зупинився тут, тому деяких словників може бракувати.
dict-folders-verso-detail = У цій папці пошук ведеться завжди. Словники StarDict можна копіювати сюди, у будь-яку вкладену папку.
dict-folders-config-error = Не вдалося прочитати параметри папок словників, тому пошук ведеться лише у власній папці застосунку. Додавання папки замінить їх. { $error }
dict-folders-note = Пошук ведеться в цих папках і вкладених у них. Якщо прибрати папку, нічого не видалиться. Торкніться папки, щоб побачити деталі.
# A short message; $name is a folder.
dict-folder-removed = Прибрано { $name }
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = Не вдалося прочитати дані KOReader.
ko-import-failed = Не вдалося нічого перенести з KOReader.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }. Далі сталася помилка збереження: { $error }.

    Перенесіть ще раз, щоб завершити решту.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = З KOReader нічого не перенесено
ko-import-done-progress =
    { $count ->
        [one] Перенесено з KOReader прогрес { $count } книги
        [few] Перенесено з KOReader прогрес { $count } книг
       *[many] Перенесено з KOReader прогрес { $count } книг
    }
ko-import-done-highlights =
    { $count ->
        [one] Перенесено з KOReader виділення { $count } книги
        [few] Перенесено з KOReader виділення { $count } книг
       *[many] Перенесено з KOReader виділення { $count } книг
    }
ko-import-done-both =
    Перенесено з KOReader: { $progress ->
        [one] прогрес { $progress } книги
        [few] прогрес { $progress } книг
       *[many] прогрес { $progress } книг
    }, { $highlights ->
        [one] виділення { $highlights } книги
        [few] виділення { $highlights } книг
       *[many] виділення { $highlights } книг
    }
ko-import-partial-progress =
    { $total ->
        [one] Перенесено прогрес { $done } з { $total } книги
        [few] Перенесено прогрес { $done } з { $total } книг
       *[many] Перенесено прогрес { $done } з { $total } книг
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] Перенесено виділення { $highlights-done } з { $highlights-total } книги
        [few] Перенесено виділення { $highlights-done } з { $highlights-total } книг
       *[many] Перенесено виділення { $highlights-done } з { $highlights-total } книг
    }
ko-import-partial-both =
    { $total ->
        [one] Перенесено прогрес { $done } з { $total } книги
        [few] Перенесено прогрес { $done } з { $total } книг
       *[many] Перенесено прогрес { $done } з { $total } книг
    } і { $highlights-total ->
        [one] виділення { $highlights-done } з { $highlights-total } книги
        [few] виділення { $highlights-done } з { $highlights-total } книг
       *[many] виділення { $highlights-done } з { $highlights-total } книг
    }
ko-import-empty = Прогресу чи виділень KOReader не знайдено.
ko-import-empty-copy = KOReader зберігає їх поруч із кожною книгою. Копіюйте його папки разом із книгами.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
        [one] { $count } виділення
        [few] { $count } виділення
       *[many] { $count } виділень
    }
ko-import-note-count =
    { $count ->
        [one] { $count } нотатка
        [few] { $count } нотатки
       *[many] { $count } нотаток
    }
ko-import-bm-count =
    { $count ->
        [one] { $count } закладка
        [few] { $count } закладки
       *[many] { $count } закладок
    }
ko-import-unreadable =
    { $count ->
        [one] Не вдалося прочитати { $count } книгу: { $names }
        [few] Не вдалося прочитати { $count } книги: { $names }
       *[many] Не вдалося прочитати { $count } книг: { $names }
    }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] Не вдалося прочитати { $count } книгу. Серед них: { $names }
        [few] Не вдалося прочитати { $count } книги. Серед них: { $names }
       *[many] Не вдалося прочитати { $count } книг. Серед них: { $names }
    }
ko-import-note-up-to-date = Переносити нічого: усе вже тут.
am-import-read-failed = Не вдалося прочитати дані читалки Amazon.
am-import-failed = Не вдалося нічого перенести з читалки Amazon.
am-import-done-none = З читалки Amazon нічого не перенесено
am-import-done-progress =
    { $count ->
        [one] Перенесено з читалки Amazon прогрес { $count } книги
        [few] Перенесено з читалки Amazon прогрес { $count } книг
       *[many] Перенесено з читалки Amazon прогрес { $count } книг
    }
am-import-empty = Прогресу з читалки Amazon не знайдено.
am-import-empty-note = Читалка Amazon зберігає місце в кожній книзі KFX, AZW3 і MOBI, відкритій у ній. Прогрес захищених книг видно й так.
am-import-note = Лише місце в кожній книзі. Виділення та нотатки залишаються в читалці Amazon.

## Updates, Rollback & What’s New

update-blocked = Щоб установлювати оновлення, запустіть застосунок звичайним способом.
# A button: installs the update.
update-action = Оновити
# A button: closes the question.
update-later = Пізніше
# The question before an update, and the line under it for a download.
update-question-title = Оновити до { -app-name } { $version }?
update-question-size = Буде завантажено { $size }.
update-no-notes = До цього випуску немає опису.
update-file-parts = Також установиться: { $names }
# $files is a list of file names.
update-file-blocked = Поруч із zip-файлом бракує файлів: { $files }. Спершу скопіюйте їх туди або видаліть відповідне завантаження в розділі «Завантаження».
# The title of a page: optional parts of the app.
downloads-title = Завантаження
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = Установлення: { $name }
update-removing-module = Видалення: { $name }
update-refused-title = Не вдалося перезапустити
update-refused-body = Не вдалося зберегти стан читання, тому перезапуску не було. Оновлення вже завантажено, воно встановиться під час наступної спроби.
update-preparing = Підготовка…
update-restarts-soon = Зараз буде перезапуск.
# A title: the app is being updated.
update-to-version = Оновлення до { $version }
update-note-unchanged = Нічого не змінено: досі встановлено версію { $version }.
go-back-title = Повернутися до { -app-name } { $version }?
# A button: goes back to the older version.
go-back-confirm = Повернутися
go-back-message = Застосунок перезапуститься з версією { $previous } і більше не пропонуватиме { $current }. Книги, параметри й місця в книгах не зміняться.
go-back-going = Повернення…
# A button: keeps the newer version.
go-back-stay = Лишити { $version }
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = Запуск перервала помилка { $code }.
rollback-reason-abort = Запуск перервала внутрішня помилка.
rollback-reason-signal = Під час запуску стався збій (сигнал { $signal }).
rollback-reason-hang = Запуск не завершився за дві хвилини.
rollback-reason-interrupted = Запуск двічі перервався, наприклад через перезавантаження.
rollback-reason-install = Не вдалося розмістити файли.
rollback-reason-other = Програма запуску назвала причину: «{ $reason }».
rollback-download-undone = Зміну скасовано
rollback-module-asked = Зміну в завантаженнях скасовано за запитом.
rollback-module-undone = Після зміни в завантаженнях застосунок не запустився, тому зміну скасовано.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = Досі встановлено версію { $version }.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Повернення до попередньої версії
rollback-title-version = Повернення до { -app-name } { $version }
rollback-asked = За запитом застосунок повернено до версії { $version }.
# The same where its number isn’t known.
rollback-asked-previous = За запитом застосунок повернено до попередньої версії.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = Версія { $version } більше не пропонуватиметься.

## News on Home

# A report of the crash waits to be sent.
news-crash = Застосунок закрився сам
news-crash-line = Звіт збережено
# $place is a folder on the device.
news-crash-text = Звіт лежить на { $device }, у { $place }. Щоб надіслати його, скопіюйте через Wi-Fi.
# Under “Back to version …” on Home: why.
news-back-asked = За запитом
news-back-download = Після зміни застосунок не запустився
news-back-failed-version = Версія { $version } не запустилася
# The same where its number isn’t known.
news-back-failed-new = Нова версія не запустилася
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = Версія { $version } не запустилася.
# The same where its number isn’t known.
rollback-failed-new = Нова версія не запустилася.
news-back-not-again = Вона більше не пропонуватиметься.
news-updated = Оновлено до версії { $version }
news-updated-line = Переглянути, що нового
news-untested-line = Що робити, якщо щось не так
news-update = Версія { $version } готова
news-update-line = Що нового та як оновити
news-update-from-file = З файлу

## Work That Takes a While

# A button: stops the work.
progress-stop = Зупинити
update-getting = Завантаження { -app-name } { $version }
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } з { $total }. Потім — перезапуск.
update-waits-for-check = Очікування перевірки…
update-checking = Перевірка файлів…
import-looking = Пошук…
import-looked =
    { $total ->
        [one] Переглянуто { $done } з { $total } книги
        [few] Переглянуто { $done } з { $total } книг
       *[many] Переглянуто { $done } з { $total } книг
    }
import-books-done =
    { $total ->
        [one] { $done } з { $total } книги
        [few] { $done } з { $total } книг
       *[many] { $done } з { $total } книг
    }
import-highlights-done =
    { $total ->
        [one] Виділення: { $done } з { $total } книги
        [few] Виділення: { $done } з { $total } книг
       *[many] Виділення: { $done } з { $total } книг
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] { $count } книга з новішим місцем
        [few] { $count } книги з новішим місцем
       *[many] { $count } книг із новішим місцем
    }
import-finished =
    { $count ->
        [one] { $count } прочитана книга
        [few] { $count } прочитані книги
       *[many] { $count } прочитаних книг
    }
import-given-up =
    { $count ->
        [one] { $count } покинута книга
        [few] { $count } покинуті книги
       *[many] { $count } покинутих книг
    }
import-open-skipped =
    { $count ->
        [one] { $count } відкриту книгу пропущено
        [few] { $count } відкриті книги пропущено
       *[many] { $count } відкритих книг пропущено
    }
import-one-way = Файли самого KOReader не змінюються.
# A button: copies the places and highlights here.
import-bring-over = Перенести
# A button: closes the question.
import-not-now = Не зараз
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Перенесено { $done } з { $total }
stopped-deleted = Видалено { $done } з { $total }
stopped-marked-finished = Позначено як прочитані: { $done } з { $total }
stopped-marked-unfinished = Позначено як непрочитані: { $done } з { $total }
stopped-move-one = Не вдалося перенести «{ $name }». Розташування не змінилося.
stopped-move-two = Не вдалося перенести «{ $name }», тому перенесення зупинено. Цей елемент і «{ $other }» залишилися на місці.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] Не вдалося перенести «{ $name }», тому перенесення зупинено. Цей і ще { $count } елемент залишилися на місці.
        [few] Не вдалося перенести «{ $name }», тому перенесення зупинено. Цей і ще { $count } елементи залишилися на місці.
       *[many] Не вдалося перенести «{ $name }», тому перенесення зупинено. Цей і ще { $count } елементів залишилися на місці.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = «{ $name }» тепер у папці «{ $folder }», але вдалося перенести не всі дані KOReader, тому перенесення зупинено.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] Ще { $count } елемент на старому місці.
        [few] Ще { $count } елементи на старому місці.
       *[many] Ще { $count } елементів на старому місці.
    }
stopped-delete-one = Не вдалося видалити «{ $name }». Усе залишилося на місці.
stopped-delete-two = Не вдалося видалити «{ $name }» і «{ $other }». Вони залишилися на місці.
stopped-delete-more =
    { $count ->
        [one] Не вдалося видалити «{ $name }» і ще { $count } елемент. Вони залишилися на місці.
        [few] Не вдалося видалити «{ $name }» і ще { $count } елементи. Вони залишилися на місці.
       *[many] Не вдалося видалити «{ $name }» і ще { $count } елементів. Вони залишилися на місці.
    }
stopped-mark-one = Не вдалося позначити «{ $name }». Усе залишилося, як було.
stopped-mark-two = Не вдалося позначити «{ $name }», тому позначення зупинено. Цей елемент і «{ $other }» залишилися без змін.
stopped-mark-more =
    { $count ->
        [one] Не вдалося позначити «{ $name }», тому позначення зупинено. Цей і ще { $count } елемент залишилися без змін.
        [few] Не вдалося позначити «{ $name }», тому позначення зупинено. Цей і ще { $count } елементи залишилися без змін.
       *[many] Не вдалося позначити «{ $name }», тому позначення зупинено. Цей і ще { $count } елементів залишилися без змін.
    }
stopped-skipped =
    { $count ->
        [one] { $count } елемент пропущено.
        [few] { $count } елементи пропущено.
       *[many] { $count } елементів пропущено.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] { $count } книгу всередині видалено.
        [few] { $count } книги всередині видалено.
       *[many] { $count } книг усередині видалено.
    }
stopped-sidecars =
    { $count ->
        [one] Залишилися дані KOReader для { $count } видаленої книги.
        [few] Залишилися дані KOReader для { $count } видалених книг.
       *[many] Залишилися дані KOReader для { $count } видалених книг.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Пошук параметрів
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Нічого не знайдено
# A short message over any page of Settings.
settings-save-error = Не вдалося зберегти цей параметр
settings-page-about = Про цей { $device }
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Читання
settings-page-library = Бібліотека
settings-page-help = Довідка
settings-page-gestures = Жести
settings-page-advanced = Додатково
settings-page-dark-mode = Темний режим
settings-page-sleep-picture = Зображення заставки
settings-page-language = Мова
settings-page-library-folders = Папки
# What the page Home of the app shows.
settings-page-home = Головна
# How the covers of books look.
settings-page-covers = Обкладинки
settings-page-text = Текст
settings-page-page-layout = Макет сторінки
settings-page-text-files = Текстові файли
settings-page-interface-font = Шрифт інтерфейсу
interface-font-note = Для меню та кнопок, не для книг.
settings-page-sync-server = Сервер
settings-page-catalogs = Каталоги
# A row and a title; its value is the folder.
settings-page-catalog-folder = Папка для книг
settings-page-calibre = calibre
settings-page-calibre-folder = Папка для книг
settings-page-screen = Екран
settings-page-sync = Синхро
settings-page-general = Загальні
settings-page-highlights-marks = Виділення й позначки
settings-page-tapping = Дотики до сторінки
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Очищення сторінки
# Which hand holds the device.
settings-page-hand = Рука
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Мови клавіатури
settings-page-prepare = Готувати книги наперед
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Читання
settings-head-library = Бібліотека
settings-head-screen = Екран
settings-head-sync = Синхронізація
settings-head-general = Загальні
# Rows of Settings.
settings-row-calibre = calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Телефон та інші читалки
settings-row-quick-settings = Швидкі налаштування
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = З браузера
settings-value-calibre = З calibre на комп’ютері
settings-kw-rotation = орієнтація, поворот, повернути, альбомна, книжкова, горизонтально, вертикально, автоповорот, rotate
settings-kw-hand = шульга, лівша, правша, ліва рука, права рука, одна рука, бік, панель, ділянки дотику
# A row and a title.
settings-short-updates = Оновлення
settings-kw-display = екран, дисплей, орієнтація, інтерфейс, screen
settings-kw-library = книги, розташування, папки, папки бібліотеки, додати папку, тека
settings-kw-lookup = словник, словники, визначення, значення слова, переклад, перекладач, stardict, слова
settings-kw-wifi = wifi, вайфай, бездротова мережа, мережа, інтернет, передача
settings-kw-updates = версія, оновити, оновлення, завантаження, update
settings-kw-downloads = завантаження, шрифти, словоформи, установити, встановити, видалити
settings-kw-help = підтримка, помилка, баг, звіт, допомога, довідка
settings-kw-gestures = жести, дотики, свайп, торкання, утримування, як користуватися, меню
settings-kw-dark-mode = ніч, нічний режим, інверсія, темна тема, dark mode, сліди, тіні
settings-kw-sleep-picture = заставка, шпалери, картинка, фото, зображення, вибране, одне, screensaver
settings-kw-language = мова, англійська, українська, інтерфейс, language
settings-kw-translate = deepl, google, перекладач, переклад, перекласти
settings-kw-top-drawer = плитки, швидкі налаштування, шторка, верхня панель, кнопки
settings-kw-home = головна, нещодавні, статистика, статистика читання, почати читати, домашній екран
settings-kw-covers = мініатюри, значки, розтягнути, пропорції, поля, смуга прогресу, вигляд папок, відсотки, крапки, читання
settings-kw-keyboard-layouts = набір тексту, мова, клавіатура, розкладка, розкладка клавіатури, англійська, німецька, іспанська, данська, норвезька, шведська, російська, українська, арабська, іврит
settings-kw-text = шрифт, гарнітура, розмір, насиченість, жирний, міжрядковий інтервал, міжслівний інтервал, контраст, вирівнювання, за шириною, абзаци, відступ, переноси, стилі книги, css, типографіка
settings-kw-page-layout = поля, верхній рядок, нижній рядок, верхня панель, нижня панель, колонтитул, лінія прогресу, позначки розділів, рядок стану, дві сторінки, альбомна, ще один рядок
settings-kw-pages = номери сторінок, сторінка книги, видавець, справжні сторінки, нумерація, виноски, зноски, примітки, сторінки, символи, літери
settings-kw-tap-zones = дотик, торкання, гортання, гортати, шульга, половина, закладка, rtl, арабська, іврит, справа наліво, зони дотику, ділянки дотику, лише свайпи, випадкові дотики
settings-kw-highlights = підкреслення, закреслення, виділення, колір, позначка читання, закладка
settings-kw-text-files = txt, звичайний текст, readme, license, малі файли
settings-kw-interface-font = шрифт, гарнітура, ui, меню, inter, інтерфейс, вигляд, мова
settings-kw-server-settings = синхронізація, налаштування сервера, bookorbit, koreader, crosspoint, сервер, kosync, місце, прогрес, amazon, телефон, читалка, sync
settings-kw-sync-server = синхронізація, bookorbit, koreader, crosspoint, kosync, адреса, логін, вхід, пароль, назва, метадані, sync
settings-kw-refresh = сліди, тіні, блимання, оновлення екрана, e-ink, повне оновлення, очищення, ghosting, refresh
settings-kw-catalogs = opds, calibre, завантажити книги, каталог
settings-kw-catalog-folder = завантаження, куди зберігати книги, папка
settings-kw-calibre = calibre, бездротовий пристрій, надіслати на пристрій, комп’ютер
settings-kw-calibre-folder = calibre, куди зберігати книги, папка
settings-kw-about = пристрій, система, модель, пам’ять, ram, сховище, процесор, cpu, прошивка, час роботи, ip, адреса, мережа, монітор, версія

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Модель
about-firmware = Прошивка
# How long the device has been on.
about-running-for = Час роботи
about-running-under-minute = Менше хвилини
# Two of these stand together: “1 day 17 hours”.
about-running-minutes =
    { $count ->
        [one] { $count } хвилина
        [few] { $count } хвилини
       *[many] { $count } хвилин
    }
about-running-hours =
    { $count ->
        [one] { $count } година
        [few] { $count } години
       *[many] { $count } годин
    }
about-running-days =
    { $count ->
        [one] { $count } день
        [few] { $count } дні
       *[many] { $count } днів
    }
about-ip-address = IP-адреса
about-not-connected = Не підключено
# A size: “256 MB”.
about-mib = { $value } МБ
about-memory-and-storage = Пам’ять і сховище
about-free-memory = Вільна пам’ять
about-used-by-verso = Зайнято застосунком
about-free-storage = Вільне місце
# Free memory or storage, of all there is.
about-free-mb = { $free } з { $total } МБ
about-free-mb-est = { $free } з { $total } МБ (прибл.)
about-free-gb = { $free } з { $total } ГБ
# How busy the processor is: with everything, and with this app.
about-cpu-everything = Процесор, загалом
about-cpu-verso = Процесор, застосунок
# A switch: the numbers follow while the page is open.
about-keep-measuring = Вимірювати постійно
about-kw-interval = наживо, інтервал, постійно, оновлювати

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = Найкраще
letters-normal = Звичайне
# A row and a title: how the letters are drawn.
advanced-letters = Малювання літер
advanced-note = Технічні параметри. Усе добре працює і без них.
letters-fast = Швидке
letters-best-note = Літери на зразок f та i з’єднуються, як у друкованій книзі. Книги відкриваються найповільніше.
letters-normal-note = Майже такий самий вигляд, але книги відкриваються швидше. Якщо є сумніви, залиште цей варіант.
letters-fast-note = Книги відкриваються найшвидше, але проміжки між літерами можуть бути нерівними.
shaping-next-book = Діятиме з наступної відкритої книги.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Висяча пунктуація
advanced-hanging-line = Коми й крапки трохи виступають, тому край тексту здається рівним.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Автоматично
advanced-prelayout-charging = Під час заряджання
# Books are never prepared ahead.
advanced-prelayout-off = Вимкнено
advanced-prepare-note = Наступні книги відкриваються швидше. Витрачає трохи заряду.
advanced-kw-prelayout = батарея, акумулятор, заряджання, підготовка книг, кеш, швидкодія, фонова підготовка
general-ask-exit = Запитувати перед виходом
general-kw-exit = вийти, вихід, закрити, підтвердження
# The hand that holds the device, or the side its panels open on.
hand-left = Ліва
hand-right = Права
hand-note = Панелі відкриваються з цього боку, і ділянки дотику теж змінюються.
hand-note-panels = Панелі відкриваються з цього боку.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Зупиняти магазин Kindle
advanced-kindle-store-line = Звільняє трохи пам’яті. Після виходу магазин знову працює.
# A heading over options for developers.
advanced-developer = Для розробників
advanced-kw-shaping = лігатури, писемності, шрифти, freetype, harfbuzz, літери, з’єднані літери, малювання літер
advanced-kw-hanging = типографіка, поля, розділові знаки, край тексту
advanced-kw-confirm-exit = вийти, закрити, ssh, підтвердження перед виходом, вихід
advanced-kw-kindle-store = пам’ять, ram, amazon, магазин, служби, kindle store
advanced-kw-developer = налагодження, розробник, debug

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Помірно
dark-use = Темний режим
# The value of the row Dark mode.
dark-mode-on = Увімкнено
dark-mode-off = Вимкнено
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Через скільки сторінок очищати
# A tile under dark-clear-label.
dark-refresh-as-light = Як у світлому
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Ніколи
dark-chapter-flash-search = Блимання на початку розділу в темному режимі
dark-pictures = Зображення й обкладинки
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = Рідше
dark-cleaner = Чистіше
dark-flashes = Блимання в темному режимі
dark-flashes-note = «Рідше» залишає більше тіней. «Чистіше» блимає частіше.
dark-kw-flashes = готовий варіант, тіні, сліди, менше блимання, менше тіней, темний режим
dark-clear-search = Очищення сторінки в темному режимі
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Лише зображення
dark-chapter-tile = Блимати на початку розділу
dark-pictures-no-flash = Без блимання
dark-pictures-screen = Увесь екран
dark-pictures-search = Зображення й обкладинки в темному режимі
dark-kw-use = ніч, нічний режим, темна тема, dark mode
dark-kw-refresh = тіні, сліди, блимання, повне оновлення, очищення, темний режим
dark-kw-pictures = блимання, зображення, картинки, обкладинки
# A label: how the page is turned.
display-orientation = Орієнтація
display-auto-rotate-note = «Книжкова» й «Альбомна» зберігають форму сторінки й лише перевертають її.
display-refresh-every-page = Щосторінки
refresh-fast-turns = Швидке гортання
refresh-clear-note = На e-ink можуть залишатися бліді тіні попередніх сторінок. Коротке блимання їх прибирає.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = У книгах, через стільки сторінок
refresh-books-search = Очищення сторінки в книгах
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = У списках і меню, через стільки сторінок
refresh-lists-search = Очищення сторінки в списках і меню
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Ніколи
refresh-swipe-tile = Зсув замість блимання (експеримент)
refresh-swipe-search = Зсув замість блимання
refresh-every-pages =
    { $count ->
        [1] Щосторінки
        [one] Кожну { $count } сторінку
        [few] Кожні { $count } сторінки
       *[many] Кожні { $count } сторінок
    }
refresh-kw-swipe-flashes = зсув, ковзання, анімація, блимання, тіні, повне оновлення
refresh-kw-fast-turns = швидкість, швидко, гортання, повільно, тіні, блимання
display-page-animation = Анімація гортання
display-page-animation-note = Нова сторінка насувається збоку.
advanced-sharper = Чіткіші літери
advanced-sharper-note = Деякі шрифти стають чіткішими, а деякі — гіршими.
display-kw-hinting = різкість, чіткість, пікселі, сітка, гліфи, хінтинг, hinting
display-kw-orientation = поворот, повернути, альбомна, книжкова, горизонтально, вертикально
display-kw-auto-rotate = датчик, орієнтація, книжкова, альбомна, блокування, автоповорот
display-kw-flash = тіні, сліди, блимання, повне оновлення, сторінки книг, меню
display-kw-animation = анімація, свайп, гортання, перегортання
interface-font-not-found = { $font } не знайдено, використано Inter
interface-deep-blacks = Глибший чорний у зображеннях
interface-deep-blacks-note = Обкладинки й зображення менш сірі.
interface-kw-deep-blacks = контраст, темний, сірий, бляклий, обкладинки, комікси, манга, зображення, картинки
keyboard-kw-layout = клавіатура, розкладка, мова
keyboard-languages-note = Можна ввімкнути кілька. Їх перемикає клавіша з глобусом.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
        [one] { $count } плитка
        [few] { $count } плитки
       *[many] { $count } плиток
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Торкніться плитки, щоб дізнатися, що вона робить.
drawer-edit-drag = Перетягніть її, щоб перемістити.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = Якщо у швидких налаштуваннях утримувати плитку, відкриються її параметри.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Додати
drawer-edit-take-out = Прибрати
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Завжди на панелі
drawer-edit-full = Плиток може бути не більше 12. Спершу приберіть одну.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Не на панелі
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Вмикає та вимикає Wi-Fi.
drawer-about-bluetooth = Вмикає та вимикає його. Нові пристрої додаються в налаштуваннях { $device }.
drawer-about-dark = Білий текст на чорному. Обкладинки й зображення не змінюються.
drawer-about-rotate = Повертає екран боком або догори дном.
drawer-about-refresh = Один раз блимає екраном, щоб прибрати тіні.
drawer-about-transfer = Надсилання книг із телефона чи комп’ютера через Wi-Fi.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Якщо вимкнено, на сторінці діють лише свайпи.
drawer-about-exit = Повертає до звичайних екранів { $device }.
drawer-about-settings = Відкриває всі параметри.
drawer-about-sleep = Переводить { $device } у режим сну, як кнопка живлення.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Надсилає поточну сторінку на інші пристрої.
drawer-about-calibre = Підключається до calibre на комп’ютері.
# When the page is turned.
drawer-about-animation = Нова сторінка насувається збоку.
# When the screen is cleared.
drawer-about-slide-flash = Зсуває сторінку замість блимання. Експеримент.
drawer-about-deep-blacks = Робить обкладинки й зображення менш сірими.
drawer-about-screenshot = Зберігає знімок екрана за 5 секунд.
drawer-about-report = Зберігає звіт про проблему на { $device }. Нічого не надсилає.
# The model of the device.
drawer-about-about = Показує модель, пам’ять і вільне місце.
drawer-about-ssh = Для знавців: керування { $device } з комп’ютера.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = Дві кнопки гортання міняються місцями.
help-report = Повідомити про проблему
help-report-sends = Зберігає звіт і показує, куди його надіслати
help-creating-report = Створення звіту…
# Opens the user guide.
help-open-guide = Посібник користувача
help-guide-unread = Не вдалося прочитати посібник. Установіть застосунок ще раз, щоб його повернути.
help-kw-guide = посібник, інструкція, довідник, як користуватися
help-run-setup = Повторити початкове налаштування
help-setup-about = Рука, гортання сторінок і книги
help-gestures-line = Що робити пальцем у книзі
help-kw-setup = перший запуск, початок, вітання, майстер
help-kw-report = створити звіт про проблему, помилка, баг, журнал, відгук, підтримка
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Стос
library-preview-icon = Значок
library-folders-about = Книги з вкладених папок теж знаходяться. Якщо вимкнути папку, її книги зникнуть із бібліотеки, але місце в них збережеться.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books }, приховано
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, у { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = Папка KOReader, { $books }
library-amazon-books = Книги Amazon
library-amazon-books-line = З магазину Kindle. Відкриваються в читалці Amazon
library-amazon-opening = Відкривається в читалці Amazon…
library-amazon-failed = Читалка Amazon не відкрила книгу.
library-amazon-restart = Щоб відкривати книги Amazon, вийдіть і запустіть застосунок знову.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Книги з магазину
library-store-books-folder = Книги з магазину
library-store-books-note =
    { $count ->
        [one] Приховано { $count } книгу із захистом DRM.
        [few] Приховано { $count } книги із захистом DRM.
       *[many] Приховано { $count } книг із захистом DRM.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = номери в серії
library-covers-formats = формати
# A row and a title.
library-koreader-import = Імпорт із KOReader
library-amazon-import = Імпорт із читалки Amazon
library-kw-amazon-books = магазин kindle, kindle store, придбані, kindle unlimited, позичені, drm, захищені
library-text-files-line = Показує книги .txt. Зовсім малі файли й такі, як README, залишаються прихованими.
library-kw-store-books = kobo, kepub, drm, захищені, приховані, магазин
library-kw-koreader = прогрес, місце, koreader, імпорт, виділення, amazon
library-kw-amazon-import = прогрес, місце, kindle, amazon, імпорт
library-reset-stats = Скинути статистику читання
library-reset-stats-title = Скинути всю статистику читання?
library-reset-stats-message = Час читання, сторінки й сеанси всіх книг буде видалено разом із днями поспіль і календарем. Дати завершення книг і щоденна ціль залишаться. Цю дію не можна скасувати.
library-kw-reset-stats = статистика, час читання, дні поспіль, очистити, видалити, почати спочатку, скинути статистику
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Додати книги
# The value of the row Catalogs: there are none.
catalog-none = Немає
catalog-count =
    { $count ->
        [one] { $count } каталог
        [few] { $count } каталоги
       *[many] { $count } каталогів
    }
# A button and a title.
catalog-add = Додати каталог
catalog-none-note = Каталог — це бібліотека в інтернеті або вдома. Додайте каталог, щоб завантажувати з нього книги.
# A row; its value is a folder.
catalog-save-to = Папка для книг
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = Папка, де найбільше книг
# The same as a value, with less room.
catalog-folder-default-row = Де найбільше книг
# The value when no folder has books yet.
catalog-folder-auto = Стандартна
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Тип
# A catalog of another kind.
catalog-preset-other = Інший
catalog-name = Назва
catalog-name-and-password = Ім’я та пароль
# The value of Name and password: the catalog needs none.
catalog-login-none = Немає
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Адреси ще немає
catalog-address = Адреса
catalog-username = Ім’я користувача
catalog-password = Пароль
# In the empty field, when a password is saved.
catalog-password-keep = Порожнє поле залишить збережений пароль
catalog-test-connection = Перевірити з’єднання
# The value of "Test the connection".
catalog-test-checking = Перевірка…
# What the test found: the catalog answers.
catalog-test-works = Працює
catalog-test-wifi-off = Wi-Fi вимкнено. Увімкніть його й повторіть спробу.
catalog-test-login = Неправильне ім’я користувача або пароль
catalog-test-forbidden = Сервер відмовив у доступі до каталогу
catalog-test-not-a-catalog = За цією адресою немає каталогу OPDS
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = Каталог не відповів
catalog-no-answer-home = { $host }. Перевірте, чи ввімкнено комп’ютер і чи він у тій самій мережі Wi-Fi.
catalog-no-answer-web = { $host }. Можливо, у цій мережі немає інтернету.
catalog-check-login = { $host }. Перевірте дані для входу: Параметри → Бібліотека → Каталоги.
catalog-test-unreachable = Сервер за цією адресою недоступний.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Не вказано
# A button: takes the catalog off the list.
catalog-remove = Видалити
catalog-remove-title = Видалити цей каталог?
catalog-remove-message = Видалити «{ $name }»? Завантажені книги залишаться в бібліотеці. Цю дію не можна скасувати.
catalog-save-failed = Не вдалося зберегти каталог
catalog-not-encrypted = З’єднання з цим каталогом незашифроване: інші в мережі можуть прочитати пароль.
catalog-kw-open = opds, calibre, книги онлайн, завантажити книги
catalog-kw-add = новий каталог, opds
catalog-kw-save-to = папка завантажень, куди зберігати книги
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, вид, тип
catalog-kw-name = назва каталогу
catalog-kw-address = opds url, адреса сервера, посилання
catalog-kw-login = ім’я користувача, логін, пароль
catalog-kw-test = перевірка з’єднання, тест
catalog-kw-remove = видалити каталог
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Додати каталог
# In place of the catalog’s list.
catalog-loading = Завантаження…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = Пошук: { $name }
# The title of the page with what a search found.
catalog-search-for = «{ $words }»
catalog-truncated =
    { $limit ->
        [one] Показано перший { $limit } запис. Решта списку — на сервері
        [few] Показано перші { $limit } записи. Решта списку — на сервері
       *[many] Показано перші { $limit } записів. Решта списку — на сервері
    }
catalog-search-failed = Не вдалося завантажити пошук цього каталогу
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = Завантажити
catalog-sample = Уривок
catalog-other-files = Інші файли
# Stops the download of a book.
catalog-book-stop = Зупинити
# What a catalog says about a book: each stands before its value.
catalog-about-series = Серія
catalog-about-language = Мова
catalog-about-subject = Тема
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Файли
# Under a file’s format, before its size.
catalog-file-best = Найкраще для читання
# Little room: not longer than the English.
catalog-file-amazon = І для читалки Amazon
catalog-file-sample = Перші розділи
catalog-file-sample-line = Уривок, { $format }
catalog-not-available = Тут прочитати не можна
catalog-book-gone = Цієї книги вже немає в бібліотеці
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = У бібліотеці
catalog-row-downloading = Завантаження, { $percent }%
# The download failed.
catalog-row-failed = Помилка
# The download hasn’t started.
catalog-state-waiting = Очікує
catalog-state-finishing = Завершення…
catalog-sheet-error = { $error }
catalog-err-login = Неправильне ім’я користувача або пароль
catalog-err-wifi-off = Увімкніть Wi-Fi, щоб завантажити цю книгу
catalog-err-not-connected = Підключення до Wi-Fi…
catalog-err-no-connection = Не вдалося підключитися до Wi-Fi
catalog-err-unreachable = Каталог недоступний
catalog-err-timeout = Каталог надто довго не відповідав
catalog-err-busy = Каталог перевантажений. Спробуйте пізніше
catalog-err-status = Відповідь сервера: { $code }
catalog-err-forbidden = Сервер відмовив у завантаженні
catalog-err-not-found = Цієї книги вже немає в каталозі
catalog-err-too-large = Ця книга завелика для завантаження
catalog-err-space = На { $device } недостатньо місця
catalog-err-live-edited = Дані застосунку змінилися. Завантажте ще раз
catalog-err-unsupported = Цей формат не підтримується
catalog-err-unknown-catalog = Цей каталог більше не збережено
catalog-err-disk = Не вдалося зберегти книгу
catalog-web-invalid = Перевірте назву, адресу й дані для входу та повторіть спробу.
catalog-web-not-found = Цей каталог більше не збережено
catalog-web-save-failed = Не вдалося зберегти каталог.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = нещодавні книги
# The value when Home shows only the open book.
home-current-only = Лише поточна книга
home-recent-books = Нещодавні книги
home-kw-recent = почати читати, полиця, обкладинки, останні книги
home-kw-stats = статистика, час, дні поспіль, картка, статистика читання
home-kw-goal = ціль, мета, хвилини, сторінки, дні поспіль, щоденна ціль
home-value-stats = статистика
# A heading and a switch: how long was read today.
home-today = Прочитано за сьогодні
home-today-search = Прочитано за сьогодні на Головній
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Щоденна ціль: { $goal }
# A button: deletes the statistics.
home-reset-stats = Скинути статистику
home-reset-stats-note = Видаляє весь час читання та дні поспіль. Спершу перепитує.
covers-folder-previews = Вигляд папок
covers-stretch = Розтягувати обкладинки до країв
covers-series-badges = Номери в серії на обкладинках
covers-kw-previews = мініатюри, папки, стос, значок
covers-kw-stretch = пропорції, поля, рамки, заповнити, розтягнути
covers-kw-series = значки, номер, серія
covers-format-tags = Формати на книгах
covers-kw-formats = pdf, epub, cbz, fb2, тип файлу, розширення, значки
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Стоси
covers-value-latest = Остання читана
covers-value-icons = Значки
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Вигляд папок
# Its cover stands for the folder.
covers-last-read = Остання читана книга
# A heading over what is shown on a cover.
covers-on = На обкладинках
# A switch: each book of a series shows its number on the cover.
covers-series = Серія
# A switch: the kind of file, such as PDF.
covers-format = Формат
covers-format-note = Невелика позначка на обкладинці, наприклад PDF чи FB2.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Розтягувати до країв
# A heading: how far a book is read, under its cover.
covers-progress = Прогрес
# A solid line, or dots.
covers-bar-line = Лінія
covers-bar-dots = Крапки
# A switch: the line is longer for longer books.
covers-bar-longer = Довша для довших книг
progress-style-search = Вигляд смуги прогресу
progress-length = Довжина смуги залежить від книги
progress-kw-style = читання, відсотки, крапки, вигляд
progress-kw-length = розмір, сторінки, за довжиною
# A button and a title.
folders-add = Додати папку
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Завантажити словники

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Верхній і нижній рядки
page-layout-top = Верхній рядок
page-layout-bottom = Нижній рядок
page-layout-progress-only = Лише лінія прогресу
page-layout-none = Без рядків
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Дотик, що гортає назад
zones-side = Вузька смуга
zones-half = Половина сторінки
zones-swipes-note = Свайпи діють завжди.
# Under the choice Off of Tapping the page.
zones-off-note = Діють лише свайпи: убік — гортання, угору — меню, униз — швидкі налаштування. Посилання, як і раніше, відкриваються дотиком.
zones-kw-label = дотик, торкання, гортання, шульга
zones-kw-corner = прибрати закладку, закладка, дотик до верхнього правого кута
zones-kw-word-mark = позначка читання, подвійний дотик, де я зупинився, подвійний дотик до слова, позначити місце
zones-kw-rtl = rtl, арабська, іврит, справа наліво, напрямок, гортання у зворотний бік
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Назад
tap-zone-menu = Меню
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Сторінки екрана
pages-book = Сторінки книги
pages-numbers = Номери сторінок
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = Для змісту, нотаток і пошуку. Номер унизу сторінки вибирається на панелі «Макет».
pages-notes-out-search = Не рахувати примітки в прогресі
pages-notes-skip-search = Пропускати примітки під час гортання
# How many letters make one page.
pages-letters = Літер на одній сторінці
pages-letters-label = Якщо в книзі немає номерів сторінок
pages-notes-label = Примітки в кінці книги
pages-notes-out = Не рахувати їх у прогресі
pages-notes-skip = Пропускати їх під час гортання
pages-kw-chars = згенеровані, символи, літери, сторінка книги, сталі сторінки, символів на сторінці
pages-kw-hide-notes = виноски, примітки, приховані, відсоток, прогрес
pages-kw-skip-hidden = виноски, примітки, пропускати, гортання
reading-swap-buttons = Поміняти кнопки гортання
reading-swap-buttons-note = Кожна кнопка гортає у зворотний бік.
reading-double-tap = Гортати подвійним дотиком
reading-double-tap-note = Подвійний дотик до задньої стінки або бічної грані Kindle гортає на наступну сторінку.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Гортання сторінок
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Увімкнено
# They do nothing.
tap-turns-off = Вимкнено
reading-fast-turns-line = Під час швидкого гортання сторінки нечіткі, а потім їх видно чітко.
reading-rtl-turns = Книги з письмом справа наліво гортаються навпаки
reading-koreader = Перевіряти прогрес KOReader
reading-kw-swap = навпаки, клавіші, кнопки
reading-kw-double-tap = дотик, стукнути, задня стінка, рамка, жест, наступна сторінка
reading-kw-koreader = синхронізація, місце, koreader, прогрес, перевірка
highlights-kw-style = підкреслення, закреслення, маркер, виділення
highlights-kw-colour = колір, кольори
# A heading over the style and the colour of new highlights.
highlights-new = Нові виділення
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Маркер
highlights-style-search = Стиль нових виділень
highlights-colour-search = Колір нових виділень
# A heading over the marks a tap makes.
highlights-marks = Позначки
highlights-reading-mark = Подвійний дотик до слова позначає місце
highlights-corner = Дотик до верхнього кута ставить закладку
text-value = { $font }, { $size } пт
text-sample-1 = Море лежало рівне й бліде в ранковому світлі, і лише низка чайок поволі кружляла над стіною гавані.
text-sample-2 = Вона двічі склала листа, сховала його між сторінками й рушила стежкою понад урвищем, поки не розвіявся туман.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Обкладинка книги
sleep-show-pictures = Зображення
# Pictures come one after another, by their names.
sleep-order-in-order = По черзі
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = На весь екран
# The same for a picture.
sleep-picture-fill = На весь екран
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = Біле
sleep-bg-black = Чорне
sleep-subfolders-note = Зображення з папок усередині verso/sleep не використовуються.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Показувати
sleep-show-search = Що показує заставка
# A heading in Settings, Screen.
sleep-heading = У режимі сну
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Обкладинка
sleep-cover-search = Обкладинка на заставці
sleep-pictures-search = Зображення заставки
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Обкладинка в книзі, інакше зображення
# A tile and a value: all of the cover shows.
sleep-size-whole = Цілком
# The same for a picture.
sleep-picture-whole = Цілком
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Чорні краї
sleep-sides-white = Білі краї
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Цілком, чорні краї
sleep-cover-value-white = Цілком, білі краї
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Порядок
# In random order.
sleep-order-shuffled = Випадково
# A tile that opens the choice of one picture.
sleep-always-one = Завжди одне й те саме
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Розмір
sleep-behind-label = Тло за зображенням
# Behind a picture stays the page that showed before.
sleep-bg-page = Сторінка
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Додайте зображення у verso/sleep через USB або Wi-Fi.
sleep-pictures-count =
    { $ready ->
        [0] Зображень ще немає, тому показується обкладинка книги. Додайте файли PNG або JPEG у verso/sleep через USB або Wi-Fi.
        [one] { $ready } зображення. Додати ще можна у verso/sleep через USB або Wi-Fi.
        [few] { $ready } зображення. Додати ще можна у verso/sleep через USB або Wi-Fi.
       *[many] { $ready } зображень. Додати ще можна у verso/sleep через USB або Wi-Fi.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Зображень ще немає, тому показується обкладинка книги. Пропущено: { $skipped }. Додайте файли PNG або JPEG у verso/sleep через USB або Wi-Fi.
        [one] { $ready } зображення. Пропущено: { $skipped }. Додати ще можна у verso/sleep через USB або Wi-Fi.
        [few] { $ready } зображення. Пропущено: { $skipped }. Додати ще можна у verso/sleep через USB або Wi-Fi.
       *[many] { $ready } зображень. Пропущено: { $skipped }. Додати ще можна у verso/sleep через USB або Wi-Fi.
    }
sleep-kw-cover = заставка, екран сну, шпалери, обкладинка, заповнити, обрізати, краї, білий, чорний, screensaver
sleep-kw-pictures = заставка, екран сну, шпалери, фото, картинка, зображення, випадково, порядок, вибране, одне, розмір, тло, фон, прозорий
sleep-cover-fill-search = Заставка: обкладинка на весь екран
sleep-cover-background-search = Тло обкладинки на заставці
sleep-order-search = Порядок зображень заставки
# A row: the one picture that shows.
sleep-picture = Зображення
sleep-fit-search = Розмір зображення заставки
sleep-background-search = Тло зображення заставки
sleep-kw-show = заставка, екран сну, шпалери, обкладинка, зображення, картинки, screensaver
sleep-kw-cover-fill = заставка, обрізати, масштаб, краї, заповнити, розмір
sleep-kw-cover-background = заставка, фон, білий, чорний, краї
sleep-kw-order = заставка, перемішати, випадково, одне, по черзі
sleep-kw-fit = заставка, обрізати, масштаб, заповнити
sleep-kw-background = заставка, фон, прозорий, накладання, білий, чорний

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = { $time } до кінця розділу
sleep-line-book-time = { $time } до кінця книги
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Остання сторінка розділу
        [one] { $number } сторінка до кінця розділу
        [few] { $number } сторінки до кінця розділу
       *[many] { $number } сторінок до кінця розділу
    }
sleep-line-book-pages =
    { $count ->
        [0] Остання сторінка книги
        [one] { $number } сторінка до кінця книги
        [few] { $number } сторінки до кінця книги
       *[many] { $number } сторінок до кінця книги
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Остання сторінка
        [one] { $number } сторінка до кінця
        [few] { $number } сторінки до кінця
       *[many] { $number } сторінок до кінця
    }
# A row and a title: a line of text about the book.
sleep-line = Рядок під обкладинкою
sleep-line-show = Показувати
sleep-line-show-search = Показувати рядок під обкладинкою
# The value of the row Line under the cover: there is no line.
sleep-line-off = Вимкнено
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = У цьому розділі
sleep-line-book = У книзі
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = Лінія прогресу
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Час до кінця
sleep-line-pages-left = Сторінок до кінця
sleep-line-title = Назва
sleep-line-percent = Відсоток
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Немає
sleep-line-progress-chapter = Розділ
sleep-line-progress-book = Книга
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = час до кінця
sleep-line-summary-pages = сторінок до кінця
sleep-line-summary-title = назва
sleep-line-summary-percent = відсоток
sleep-line-summary-progress = прогрес
# The line under the cover of a finished book.
sleep-line-finished = Прочитано
sleep-kw-line = сон, заставка, екран сну, прогрес, рядок, смуга, час до кінця, хвилини, відсоток, сторінки, розділ, назва

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = Працює Google Translate. Збережений ключ DeepL { $tier } залишиться на випадок повернення до DeepL.
translate-note-deepl-with-key = Використовується збережений API-ключ DeepL { $tier }. Мови, яких DeepL не підтримує, перекладає Google Translate.
# A row and a title; its value is Google or DeepL.
translate-title-with = Перекладач
translate-note-key = Google працює одразу. Для DeepL потрібен безкоштовний ключ з його сайту.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Ввести ключ
translate-change-the-key = Змінити ключ
translate-remove-the-key = Видалити ключ
translate-send-key = Надіслати через Wi-Fi
translate-send-key-search = Надіслати ключ DeepL через Wi-Fi
translate-deepl-key = API-ключ DeepL
translate-key-saved = API-ключ DeepL збережено
translate-enter-api-key = Введіть API-ключ
# A heading over Google and DeepL.
translate-provider = Служба
translate-provider-search = Служба перекладу
translate-remove-key-search = Видалити ключ DeepL
translate-key-removed = API-ключ DeepL видалено
translate-kw-provider = deepl, google, перекладач
translate-kw-key = токен, ключ, token
translate-kw-transfer = вставити, ключ
# The value of the row Updates. $version is a number.
updates-value-ready = Готова { $version }
# A button: opens the question about the update.
updates-button = Оновити
# The top of Updates: the version that is ready, and the line under it.
updates-ready = Готова версія { -app-name } { $version }
updates-size-and-date = { $size }, дата випуску: { $date }.
updates-file-ready = Можна встановити з файлу на { $device }.
updates-file-waiting = Уже на { $device }, але бракує ще файлів.
updates-you-skipped = Її пропущено.
updates-you-have = Зараз установлено { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Зараз установлено збірку для розробки { $version }.
# In place of a version that is ready.
updates-up-to-date = Оновлень немає
# A row: what changed in every version.
updates-all-changes = Усі зміни
# A button: this version isn’t offered again.
updates-skip = Пропустити цю
updates-refused-older = { $name } — для старішої версії.
updates-refused-not-release = { $name } — не zip-файл випуску 0.6.0 або новішого.
updates-refused-needs-newer = Для { $name } спершу потрібна новіша версія.
updates-refused-not-ours = { $name } — не офіційний випуск цього застосунку, тому його пропущено.
updates-refused-damaged = Файл { $name } пошкоджено.
updates-dev-on = Режим розробника ввімкнено
updates-dev-off = Режим розробника вимкнено
updates-dev-off-restart = Режим розробника вимкнено. Перезавантажте { $device }, щоб він міг засинати.
updates-install-search = Установити оновлення
# A row; its value is the version’s number.
updates-version = Версія
# A row and a heading.
updates-check = Перевірка оновлень
# A button.
updates-check-now = Перевірити зараз
updates-checked = Перевірено: { $when }
# A row and a title.
updates-whats-new = Що нового
updates-auto-off = Вимкнено. Оновлення шукає лише «Перевірити зараз».
updates-auto-dev = Вимкнено для збірок розробника.
# Under updates-auto-check.
updates-auto-when = Під час запуску або пробудження з увімкненим Wi-Fi
updates-auto-check = Перевіряти автоматично
updates-auto-check-search = Автоматично перевіряти оновлення
updates-go-back = Повернутися до { $version }
updates-kw-version = про застосунок, збірка
updates-kw-check = оновити, нова версія
updates-kw-whats-new = опис випуску, зміни, новинки
updates-kw-go-back = відкотити, стара версія, попередня версія, downgrade
# Under Wi-Fi, while it changes.
wifi-note-turning-on = Увімкнення…
wifi-note-turning-off = Вимкнення…
wifi-note-checking = Перевірка Wi-Fi…
wifi-note-on-ssh = Увімкнено. Вимкнення Wi-Fi зупинить і SSH.
wifi-note-unknown = Не вдалося прочитати стан Wi-Fi. Відкрийте параметри ще раз.
wifi-auto-label = Автоматичний Wi-Fi
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Увімкнено
# A tile, and the value of the row Wi-Fi.
wifi-off = Вимкнено
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Автоматично
wifi-off-about = Вимкнено, доки не ввімкнути вручну.
wifi-on-about = Завжди ввімкнено.
wifi-automatic-about = Вмикається лише за потреби. Заощаджує заряд.
wifi-note-until-sleep = Увімкнено, доки { $device } не засне, потім — автоматично.
wifi-transfer = Передача через Wi-Fi
transfer-ask-code = Запитувати код
transfer-ask-code-note = Якщо вимкнено, будь-хто в цій мережі Wi-Fi може надсилати книги й бачити наявні
wifi-kw-wifi = вайфай, бездротова мережа, мережа, інтернет
wifi-kw-auto = вайфай, бездротова мережа, мережа, автоматичний wi-fi, wifi
wifi-kw-transfer = завантажити, надіслати, передати, комп’ютер, телефон, браузер, код
wifi-kw-code = запитувати код, код, pin, пароль, з’єднання, вхід
wifi-kw-ssh = термінал, віддалений доступ, розробники, сервер ssh
# Under SSH, while it changes.
ssh-note-starting = Запуск…
ssh-note-stopping = Зупинення…
ssh-note-off = Для знавців: керування { $device } з комп’ютера.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    або root@{ $ip }. Працює й після виходу. Вимкніть, щоб заощадити заряд.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    Працює й після виходу. Вимкніть, щоб заощадити заряд.
ssh-note-waiting-wifi = Увімкнено. Очікування підключення до Wi-Fi…
ssh-note-no-wifi-connection = Увімкнено, але Wi-Fi не підключився. Перевірте мережу в налаштуваннях { $device }.
ssh-note-no-network = Увімкнено, але немає мережі. Увімкніть Wi-Fi, щоб підключитися.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Автоматично
sync-dir-manual = Вручну
# A choice: another server than the ones named.
sync-preset-another = Інший
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Вимкнено
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = щойно
sync-ago-minutes =
    { $count ->
        [one] { $count } хвилину тому
        [few] { $count } хвилини тому
       *[many] { $count } хвилин тому
    }
sync-ago-hours =
    { $count ->
        [one] { $count } годину тому
        [few] { $count } години тому
       *[many] { $count } годин тому
    }
sync-ago-earlier = раніше
sync-note-wrong-login = Неправильне ім’я користувача або пароль. Автоматична синхронізація чекає на нові дані для входу.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Синхронізовано: { $when }
sync-note-unreachable = Сервер недоступний. Остання спроба: { $when }.
sync-note-error = { $error }. Остання спроба: { $when }.
sync-note-idle = Надсилає ще не надіслані місця й перевіряє відкриту книгу.
# A button.
sync-now = Синхронізувати зараз
sync-server-label = Синхронізація із сервером
sync-off-note = Можна читати далі з того самого місця на телефоні, у вебчиталці чи на іншій читалці через сервер синхронізації BookOrbit або KOReader.
sync-amazon = Синхронізація з читалкою Amazon
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Те саме місце всюди
sync-amazon-row = Читалка Amazon
sync-amazon-line = Та сама сторінка тут і там.
sync-koreader-line = Якщо востаннє книгу читали там, пропонує перейти на ту сторінку.
sync-devices-line = Там можна читати далі з тієї самої сторінки. Потрібен обліковий запис.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Синхронізація
sync-when = Коли
sync-when-search = Коли синхронізувати
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = відкриття
sync-when-waking = пробудження
sync-when-closing = закриття
sync-kw-when = синхронізація, параметри синхронізації, автоматично, вручну, відкриття, пробудження, інтервал, wi-fi, батарея
# The tiles of the panel When.
sync-get-label = Отримувати новіше місце
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = Відкриття книги
sync-get-wake = Пробудження
# A heading: when the place is sent to the server.
sync-send-label = Надсилати місце
sync-send-closing = Закриття книги або сон
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = Також під час читання
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Ні
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [1] Щохвилини
        [one] Кожну { $count } хвилину
        [few] Кожні { $count } хвилини
       *[many] Кожні { $count } хвилин
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Мінімум заряду, щоб увімкнути Wi-Fi для синхронізації
sync-what-to-send = Що надсилати
sync-what-to-send-search = Що надсилати на сервер
sync-kw-what = синхронізація, виділення, нотатки, примітки, назва, автор, відомості, метадані
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Місце
sync-send-value-highlights = виділення
sync-send-value-details = назва
sync-send-highlights-tile = Виділення та нотатки
sync-send-details-tile = Назва й автор
sync-send-only-place = Цей сервер приймає лише місце.
sync-send-with-place = Надсилаються разом із місцем.
sync-send-not-encrypted = З’єднання з цим сервером незашифроване: інші в мережі можуть це прочитати.
sync-same-book = Як розпізнавати ту саму книгу
sync-kw-match = синхронізація, збіг, назва файлу, вміст, документ, calibre, та сама книга, шукати книги за
# How the same book is recognised on two devices.
sync-match-contents = За вмістом файлу
sync-match-filename = За назвою файлу
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Перенести один раз
sync-from-koreader = З KOReader
sync-from-koreader-line = Копіює останню сторінку кожної книги та виділення
sync-from-amazon = З читалки Amazon
sync-from-amazon-line = Копіює останню сторінку кожної книги
sync-kw-amazon = синхронізація, місце, прогрес, kindle, amazon, синхронізація прогресу
sync-kw-sync = синхронізація, місце, bookorbit, koreader, crosspoint, readest, сервер, прогрес, sync
sync-kw-send = синхронізація, місце, автоматично, вручну, надіслати
sync-kw-actions = перевірити, надіслати
sync-koreader-note = Загальнодоступний сервер KOReader. Спершу створіть обліковий запис у KOReader.
sync-bookorbit-note = Потрібні дані для входу з BookOrbit: Settings, KOReader.
sync-crosspoint-library-note = Спершу створіть обліковий запис у застосунку CrossPoint Sync або на його сайті. За замовчуванням цей застосунок приховує книги без назви або без назви файлу.
# Rows and fields for the login to the server.
sync-username = Ім’я користувача
sync-password = Пароль
sync-test-the-connection = Перевірити з’єднання
# The value of Test the connection.
sync-test-running = Перевірка…
sync-test-works = Працює
sync-enter-password = Введіть пароль
sync-server-search = Сервер синхронізації
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Сервер синхронізації
# In place of an address or a login that isn’t typed yet.
sync-not-set = Не вказано
sync-address = Адреса
sync-address-search = Адреса сервера синхронізації
sync-login = Ім’я користувача та пароль
sync-name-and-password = Ім’я та пароль
sync-password-missing = Немає пароля
sync-test-unreachable = Сервер недоступний.
sync-test-error = { $error }.
sync-test-bookorbit-login = Неправильне ім’я користувача або пароль. Потрібні дані з BookOrbit: Settings → KOReader, а не ті, з якими входять у сам BookOrbit.
sync-server-kw-preset = bookorbit, koreader, crosspoint, readest, kosync
sync-server-kw-address = сервер, url, посилання
sync-server-kw-login = логін, обліковий запис, акаунт, ім’я користувача, увійти, вийти
sync-server-kw-test = перевірити, вхід, з’єднання
sync-readest-note = Лише місце в книгах EPUB. Readest застосовує його під час наступного відкриття книги.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Увійти через Readest
sync-readest-sign-in-again = Увійти знову
sync-readest-account = Виконано вхід: { $username }
sync-readest-getting-code = Отримання коду…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = Відскануйте QR-код або відкрийте { $link } і введіть цей код:
sync-readest-waiting = Очікування підтвердження…
sync-readest-sign-out = Вийти
sync-readest-signing-out = Вихід…
sync-readest-sign-out-anyway = Усе одно вийти
sync-readest-signed-out = Readest завершив сеанс на цьому { $device }
sync-readest-note-signed-out = Readest завершив сеанс на цьому { $device }. Автоматична синхронізація чекає на новий вхід.
sync-readest-err-expired = Термін дії коду для входу минув
sync-readest-err-refused = Readest відхилив вхід
sync-readest-err-network = Readest недоступний: { $error }
sync-readest-err-status = Відповідь Readest: { $code }
sync-readest-err-unreadable = Не вдалося прочитати відповідь Readest
sync-readest-err-storage = Не вдалося зберегти дані для входу в Readest
sync-readest-err-key-id = Збережений ідентифікатор ключа Readest недійсний
sync-send-details = Надсилати відомості про книгу
sync-server-kw-details = синхронізація, метадані, назва, автор, назва файлу
sync-send-highlights = Надсилати виділення
sync-send-highlights-readest-note = Нотатки, кольори та зміни не передаються.
sync-send-highlights-unsupported = Сервер не приймає виділень.
sync-server-kw-highlights = синхронізація, виділення, нотатки, примітки, цитати
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Ніколи
sync-opt-always = Завжди
sync-opt-check-open = Перевіряти під час відкриття книги
sync-opt-check-wake = Перевіряти, коли { $device } прокидається
sync-opt-send-reading = Надсилати під час читання
sync-opt-turn-wifi = Вмикати Wi-Fi для синхронізації
sync-opt-wifi-manual-note-place = Діє лише з автоматичним Wi-Fi (Параметри → Загальні → Wi-Fi).
sync-opt-kw-check-open = синхронізація, перевірка, відкриття, книга
sync-opt-kw-check-wake = синхронізація, перевірка, пробудження, сон
sync-opt-kw-send-every = синхронізація, надіслати, інтервал, читання, хвилини
sync-opt-kw-wifi = синхронізація, бездротова мережа, батарея, заряд
sync-opt-match-note = Виберіть однаковий варіант на всіх пристроях.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Не вдалося прочитати параметри папок словників, тому пошук ведеться лише у власній папці застосунку. { $error }
dicts-warn-folder-absent = Папка { $folder } недоступна.
dicts-warn-folder-limit = У папці { $folder } забагато файлів; деяких словників може бракувати.
dicts-warn-sets-not-added = Не вдалося додати нові словники до наборів. { $error }
dicts-warn-prefs-unreadable = Не вдалося прочитати параметри словників, тому всі словники ввімкнено в порядку, у якому їх знайдено. Зміна будь-якого словника замінить збережені параметри. { $error }
dicts-err-forget-found = Забути можна лише відсутній словник. Спершу торкніться «Шукати знову» на сторінці «Папки».
dicts-err-delete-failed = Не вдалося видалити словник. { $error }
dicts-err-delete-missing = Цей словник більше не встановлено.
dicts-err-delete-not-native = Тут можна видалити лише словник із власної папки застосунку.
dicts-err-delete-read-detail = Не вдалося прочитати встановлені словники.
dicts-err-delete-stopped = Служба словників зупинилася. Повторіть спробу.
dicts-err-prefs-reread = Параметри словників знову вдалося прочитати, тому нічого не змінено. Внесіть зміну ще раз.
dicts-err-prefs-too-big = Параметри словників перевищують ліміт 1 МіБ. Спершу видаліть непотрібні набори або забудьте відсутні словники.
dicts-assigned-to = Призначено набору { $name }
# Where a dictionary is from: part of the app.
dicts-built-in = Вбудований
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Увімкнено
dicts-dictionary-off = Вимкнено
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Розмір тексту
# A button.
dicts-delete = Видалити
dicts-delete-dictionary-message = Видалити «{ $name }»? Файли буде видалено з папки словників застосунку, а сам словник забуто в усіх наборах. Цю дію не можна скасувати.
dicts-delete-dictionary-title = Видалення словника
dicts-delete-set-message = Видалити «{ $name }»? Порядок словників, вибір увімкнених і мови буде видалено. Книги з цим набором перейдуть на набір для своєї мови або на «Стандартний».
dicts-delete-set-title = Видалення набору
dicts-deleting = Видалення…
dicts-details = Деталі
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Де він
dicts-details-file-in-folder = Файл { $file } у папці { $folder }.
# A label; the reason is under it.
dicts-details-not-read = Не вдалося прочитати
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = Поки файл не прочитано, слова цією мовою не зводяться до початкової форми. «Шукати знову» на сторінці «Папки» повторює спробу.
dicts-details-from-get-more = Із «Завантажити ще»
# The page of a language’s word forms.
dicts-details-forms-from = Звідки вони
dicts-details-hunspell = Словник Hunspell { $dictionary } ({ $encoding }).
dicts-details-hunspell-files = Файли в папці hunspell
# A label over files that aren’t used.
dicts-details-unused = Не використовуються
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Ця мова має власні словоформи.
dicts-details-unused-first = { $files }. Використовується лише перший за назвою.
dicts-edit-language-codes = Редагувати коди мов
dicts-editor-languages-placeholder = Коди мов
dicts-enter-set-name = Введіть назву набору
# A row and a title.
dicts-folders = Папки
dicts-hint-new = У новому наборі всі словники вимкнено. Увімкніть їх у тому порядку, у якому в них слід шукати.
dicts-invalid-language-tag = Неправильний код мови
# A label; the languages are beside it.
dicts-languages = Мови
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Потрібна підготовка
dicts-not-read = Помилка читання
# A dictionary whose files aren’t there any more.
dicts-missing = Відсутній
dicts-missing-details = Цього словника вже немає на диску. Його місце в порядку та стан увімкнення зберігаються в кожному наборі, доки його не забути.
# A button: a new set of dictionaries.
dicts-new-set = Новий набір
dicts-not-installed = Не встановлено
dicts-note-checking = Перевірка словників…
dicts-note-empty-set = Словників не знайдено. Додайте папку або скопіюйте файли StarDict у папку словників застосунку.
dicts-wordforms-note = Утримуйте «пішла», і словник знайде «піти».
dicts-problems-title = Проблеми зі словниками
dicts-retry-reading = Прочитати ще раз
dicts-save-prefs-error = Не вдалося зберегти параметри словників: { $error }
# The name of the set for every language without its own.
dicts-set-default = Стандартний
dicts-set-no-languages = Мов не призначено
dicts-title = Словники
# A row and a title: dictionaries to download.
dicts-title-get-more = Завантажити ще
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Набори для мов
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Торкніться, щоб побачити, що не вдалося прочитати
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Пошук слів
# A field: what the set is called.
dicts-set-name = Назва
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } слово.
        [few] { $shown } слова.
       *[many] { $shown } слів.
    }
dicts-from-get-more = Із «Завантажити ще».
dicts-in-folder = У { $folder }.
dicts-delete-pack-message = Видалити «{ $name }»? Його можна знову отримати через «Завантажити ще».
dicts-missing-note = Відсутній. Його файлів уже немає.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Вище
dicts-move-down = Нижче
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Забути
dicts-cannot-move = Не вдалося перемістити цей словник. Торкніться «Шукати знову» на сторінці «Папки» і повторіть спробу.
# The size of the text in a lookup.
dicts-lookup-same-size = Як у книзі
dicts-lookup-same-search = Текст словника як у книзі
dicts-lookup-size-search = Розмір тексту словника
dicts-sets-default-sub = Для всіх інших мов
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } увімкнено
        [few] { $count } увімкнено
       *[many] { $count } увімкнено
    }
dicts-sets-note = Набір має власні словники та їхній порядок.
dicts-new-set-search = Новий набір словників
dicts-languages-note = Книги цими мовами використовують цей набір. Мова належить одному набору: якщо ввімкнути її тут, в іншому вона вимкнеться.
dicts-kw-get-more = завантажити словники, установити, встановити, wiktionary, вікісловник, тезаурус, синоніми
dicts-kw-lookup-size = картка словника, мала картка, розмір шрифту, автоматично, спливне вікно
dicts-kw-sets = набори словників, мови, порядок, призначити
dicts-kw-wordforms = hunspell, початкові форми, основи, відмінювання, словозміна, російська
dicts-kw-folders = stardict, сканувати, пошук, koreader, файли, папки
dicts-title-new-set = Новий набір
dicts-title-set = Набір словників
dicts-title-set-languages = Мови набору
dicts-unavailable = Цей словник більше недоступний
dicts-unreadable-tap = Не вдалося прочитати · Торкніться, щоб дізнатися більше
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Словоформи
dicts-wordforms-builtin-detail = Вбудовано в застосунок.
dicts-wordforms-details-title = Словоформи: { $language }
dicts-wordforms-unsupported-note = Словник Hunspell { $dictionary } має кодування { $encoding }, якого застосунок не читає, тому слова цією мовою не зводяться до початкової форми. Установіть його копію в UTF-8 і торкніться «Шукати знову» на сторінці «Папки».
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } потребує уваги
        [few] { $count } потребують уваги
       *[many] { $count } потребують уваги
    }
# The value of the row Word forms.
dicts-wordforms-none = Не встановлено
dicts-wordforms-not-installed-note = Не встановлено. Коли словоформи цієї мови з’являться у випуску, вони будуть тут: Параметри → Загальні → Оновлення → Завантаження.
dicts-wordforms-offer-sub = Не встановлено · Розмір: { $size }
dicts-wordforms-russian-available = Доступна російська
dicts-wordforms-unsupported-sub = Непідтримуване кодування { $encoding } · потрібна копія в UTF-8
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Виділити
lookup-action-note = Нотатка
lookup-action-search = Пошук
lookup-action-select-more = Вибрати більше
# A button on the bar over a book: opens the search.
lookup-bar-search = Пошук
lookup-base-forms-of =
    { $count ->
        [one] Початкова форма «{ $query }»
        [few] Початкові форми «{ $query }»
       *[many] Початкові форми «{ $query }»
    }
lookup-char-count =
    { $count ->
        [one] { $count } символ
        [few] { $count } символи
       *[many] { $count } символів
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Вибрано
lookup-choice-this-book = Ця книга
lookup-choose-language = Вибрати мову
# While an online lookup waits.
lookup-connecting-wifi = Підключення до Wi-Fi…
# A button: gets a dictionary.
lookup-download = Завантажити
lookup-download-size = Завантажити ({ $size })
lookup-entry-count =
    { $count ->
        [one] { $count } стаття
        [few] { $count } статті
       *[many] { $count } статей
    }
lookup-forms-hint = Російські словоформи знаходять початкові форми, наприклад читать для читала.
lookup-incomplete = Пошук неповний: деякі словники не вдалося прочитати. Деталі — у розділі «Словники».
# Beside the field on a page that finds something: how many results there are.
lookup-found-count =
    { $count ->
        [one] Знайдено { $count }
        [few] Знайдено { $count }
       *[many] Знайдено { $count }
    }
lookup-layout-error = Не вдалося показати цей текст: { $error }
lookup-looking-up = Пошук…
lookup-entry-no-text = У цій статті немає підтримуваного тексту.
lookup-entries-omitted = [Решту статей пропущено]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (початкова форма)
lookup-match-parts = { $headwords } (частини)
lookup-miss =
    { $count ->
        [1] Немає в словнику.
        [one] Немає в жодному з { $count } словника.
        [few] Немає в жодному з { $count } словників.
       *[many] Немає в жодному з { $count } словників.
    }
lookup-miss-hint = Торкніться олівця, щоб виправити слово, або пошукайте у Вікіпедії.
lookup-miss-long-hint = Спробуйте інший набір словників.
lookup-msg-disabled = Усі словники вимкнено. Відкрийте «Словники» й увімкніть хоча б один.
lookup-msg-none-found = Словників не знайдено. Їх можна завантажити: Параметри → Читання → Словники → Завантажити ще. Або скопіюйте словник StarDict у папку словників застосунку й торкніться там «Шукати знову» на сторінці «Папки».
lookup-nothing-here = Тут нічого немає
lookup-parts-of = Частини «{ $query }»
lookup-picker-choose-set = Вибрати набір для цієї книги
lookup-picker-no-languages = Мов не призначено
lookup-provider-deepl-api-key = З API-ключем
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = Відповідає Google. DeepL не перекладає з мови: { $language }
lookup-provider-deepl-no-into = Відповідає Google. DeepL не перекладає на мову: { $language }
lookup-provider-google = Google Translate
lookup-provider-google-sub = Без налаштування
lookup-read-error = Не вдалося прочитати цю статтю. Деталі — у розділі «Словники», або виберіть інший результат.
lookup-save-prefs-error = Не вдалося зберегти параметри словників
# A button and a key: looks up the word typed.
lookup-submit = Шукати
# Tabs of a lookup: one word.
lookup-tab-dictionary = Словник
lookup-tab-translate = Переклад
lookup-tab-wikipedia = Вікіпедія
lookup-translate-already-in = Уже цією мовою: { $language }
lookup-translate-already-in-body = Мова тексту та мова перекладу збігаються. Виберіть для перекладу іншу.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Авто
lookup-translate-auto-detected = Авто ({ $language })
lookup-translate-detect-auto = Визначати автоматично
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · DeepL не перекладає з мови: { $language }
lookup-translate-fallback-into = { $service } · DeepL не перекладає на мову: { $language }
lookup-translate-fallback-no-key = { $service } · Немає ключа DeepL
lookup-translate-into-which = Якою мовою перекласти?
# In place of the translation.
lookup-translate-waiting = Переклад…
lookup-wifi-off = Wi-Fi вимкнено.
lookup-wifi-off-hint = Він потрібен для Вікіпедії та перекладу. Словники працюють без нього.
lookup-wifi-on = Увімкнути Wi-Fi
lookup-wiki-empty-article = У цій статті немає тексту.
lookup-wiki-nothing-hint = Торкніться олівця, щоб змінити слова, або виберіть іншу мову.
lookup-wiki-opening = Відкривається «{ $title }»…
# A heading over more articles.
lookup-wiki-other-matches = Інші збіги
lookup-wiki-redirected = Перенаправлено з «{ $from }»
lookup-wiki-result-count =
    { $count ->
        [one] { $count } результат
        [few] { $count } результати
       *[many] { $count } результатів
    }
lookup-wiki-searching = Пошук у Вікіпедії ({ $language })…
online-err-busy = Забагато запитів із цієї мережі. Зачекайте хвилину й повторіть спробу.
online-err-choose-another-language = Виберіть іншу мову.
online-err-connecting = Повторіть спробу за мить.
online-err-no-article = Можливо, її перемістили або видалили.
online-err-no-connection = Перевірте, чи є поруч збережена мережа, і повторіть спробу.
online-err-query-too-long = Шукайте по кілька слів за раз.
online-err-quota = Місячний ліміт символів вичерпано. Перейдіть на Google в параметрах або спробуйте пізніше.
online-err-refused = Отримано відповідь «{ $code }». Спробуйте пізніше.
online-err-status = Отримано відповідь із помилкою { $code }. Спробуйте пізніше.
online-err-text-too-long = За раз можна вибрати не більше 4000 символів.
online-err-timeout = Можливо, з’єднання повільне.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = { $service }: забагато запитів
online-err-title-connecting = Wi-Fi ще підключається
online-err-title-language = { $service }: немає цієї мови
online-err-title-no-article = Статтю не знайдено
online-err-title-no-connection = Не вдалося підключитися до Wi-Fi
online-err-title-problem = { $service }: сталася помилка
online-err-title-query-too-long = Задовгий запит
online-err-title-quota = { $service }: ліміт вичерпано
online-err-title-same-language = Обидві мови однакові
online-err-title-text-too-long = Задовгий текст для перекладу
online-err-title-timeout = { $service } надто довго не відповідає
online-err-title-tls = Немає захищеного з’єднання
online-err-title-unauthorized = { $service }: API-ключ відхилено
online-err-title-unreachable = { $service }: немає зв’язку
online-err-title-wifi-off = Wi-Fi вимкнено
online-err-tls = Перевірте, чи правильні дата й час на { $device }, і повторіть спробу.
online-err-too-large = Відповідь завелика, щоб її показати.
online-err-unauthorized-place = Перевірте API-ключ DeepL: Параметри → Читання → Словники → Перекладач. Або вставте його на вебсторінці передачі через Wi-Fi.
online-err-unreachable = Можливо, у цій мережі немає інтернету.
online-err-unreadable = Не вдалося прочитати відповідь.
online-err-wifi-off-turn-on = Увімкніть його у швидких налаштуваннях або в налаштуваннях { $device } і повторіть спробу.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Гортання сторінок
setup-page-books = Книги
setup-page-readers = З інших читалок
setup-page-ready = Готово
setup-page-count = { $current } з { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Назад
setup-next = Далі
setup-skip-setup = Пропустити все
# Where "Skip setup" doesn’t fit.
setup-skip = Пропустити
setup-start = Почати
setup-welcome-title = Вітаємо в { -app-name }
setup-welcome-subtitle = Кілька запитань перед початком. Усе це можна змінити пізніше в параметрах.
setup-hand-question = У якій руці буде { $device }?
setup-hand-note = Меню та кнопки відкриваються з цього боку, під великим пальцем.
# The answers to the question which hand holds the device.
setup-hand-left = Ліва рука
setup-hand-right = Права рука
setup-turning-intro = Свайп убік гортає сторінку завжди. Дотик теж може:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Дотик збоку
setup-tap-half = Дотик до половини
setup-only-swipes = Лише свайпи
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Спробувати
setup-try-next = Наступна сторінка
setup-try-here = Дотик був тут
setup-try-off = Дотик нічого не робить
setup-corner = Закладка дотиком до верхнього кута
setup-books-intro = Показуються книги з цих папок і з папок усередині них.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = На { $device } ще немає книг?
# The same place when there are some.
setup-more-books = Більше книг
setup-transfer-line = З телефона чи комп’ютера
setup-catalogs-line = Безкоштовні книги та власний сервер
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] Місця в { $count } книзі
        [few] Місця в { $count } книгах
       *[many] Місця в { $count } книгах
    }
# $found is that list.
setup-koreader-found = { $found }. Файли самого KOReader не змінюються.
# A heading.
setup-amazon = Читалка Amazon
setup-same-place = Те саме місце тут і там
setup-same-place-line = Для книг, які відкриваються і тут, і там
setup-store-books = Показувати книги з магазину Kindle
setup-store-books-line = Відкриваються в читалці Amazon
setup-amazon-bring = Перенести місця
setup-amazon-places =
    { $count ->
        [one] { $count } книга, яку там читали
        [few] { $count } книги, які там читали
       *[many] { $count } книг, які там читали
    }
setup-updates-line = Лише коли Wi-Fi увімкнено
setup-ready-again = Ця сторінка є також у параметрах: Загальні, Довідка.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Провести вгору
gesture-menu-line = Меню книги: текст, зміст, нотатки, пошук, бібліотека
gesture-drawer = Провести вниз від верхнього краю
gesture-drawer-line = Світло, Wi-Fi, темний режим, параметри
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, темний режим, параметри
gesture-word = Утримувати слово
gesture-word-line = Його значення. Якщо вести далі, можна вибрати й виділити текст
gesture-mark = Двічі торкнутися слова
gesture-mark-line = Позначка читання, щоб знайти свій рядок
gesture-light = Утримувати край і вести
gesture-light-line = Більше або менше світла
transfer-stop-title = Зупинити передачу через Wi-Fi?
transfer-stop-message = Файл ще надходить. Якщо зупинити зараз, його буде скасовано.
transfer-keep-waiting = Чекати далі
# A button.
transfer-stop-button = Зупинити
transfer-again-title = Почати передачу через Wi-Fi знову?
transfer-again-message = Файл ще надходить. Якщо почати знову, його буде скасовано.
transfer-starting-again = Повторний запуск…
transfer-restart-question = Перезапустити застосунок?
transfer-restart-button = Перезапустити
transfer-exit-button = Вийти
transfer-restart-own-files = Власні файли застосунку змінено. Він читає їх під час запуску, а доти може перезаписати ці зміни.
transfer-exit-message = Дані застосунку змінено через Wi-Fi. Вийдіть і відкрийте його знову, щоб застосувати зміни; доти він може їх перезаписати. Під час виходу нічого не зберігається.
# A short message.
transfer-later-toast = Зміни можуть загубитися, доки застосунок не запуститься знову.
transfer-restarting = Перезапуск…
# While it works.
transfer-stopping = Зупинення…
transfer-start-again = Почати знову
transfer-saved-networks = Використовуються мережі, збережені в налаштуваннях { $device }.
transfer-starting-title = Увімкнення Wi-Fi…
transfer-waiting-title = Очікування підключення до Wi-Fi…
transfer-no-network-title = Wi-Fi не підключився
transfer-no-network-note = Перевірте мережу в налаштуваннях { $device } і повторіть спробу.
transfer-stopped-title = Передачу через Wi-Fi зупинено
transfer-stopped-idle-note = Вона зупиняється після 10 хвилин бездіяльності, щоб заощадити заряд.
transfer-stopped-slept-note = Вона зупиняється, коли { $device } засинає.
transfer-failed-wifi-title = Не вдалося ввімкнути Wi-Fi
transfer-failed-wifi-note = Повторіть спробу або ввімкніть Wi-Fi в налаштуваннях { $device }.
transfer-failed-port-title = Порт 80 зайнятий
transfer-failed-port-note = Його використовує інша програма на { $device }.
transfer-failed-server-title = Не вдалося почати передачу через Wi-Fi
transfer-failed-server-note = Повторіть спробу. Подробиці — у verso.log.
transfer-open-prompt = На телефоні чи комп’ютері відкрийте
# Under the address: another one that also works.
transfer-or-ip = або { $ip }
# Over the number to type in the browser.
transfer-code-label = Код
transfer-picture-note = Код уже є в цьому зображенні. Обидва пристрої мають бути в одній мережі Wi-Fi.
transfer-locked-back = Забагато неправильних кодів. Торкніться «Назад» і знову відкрийте передачу через Wi-Fi, щоб отримати новий код.
transfer-no-code-open = Відкрити може будь-хто в цій мережі Wi-Fi.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = Отримання, { $percent }%
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = У { $folder }
# In place of the code.
transfer-locked-label = Вхід заблоковано
transfer-no-code-label = Код не потрібен
# A heading over the books and files that came.
transfer-received-label = Отримано
transfer-received-empty = Тут з’являться надіслані книги та словники.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = Видалено: { $name }
transfer-activity-dictionary = Словник: { $name }
transfer-setting-catalogs-saved = Каталоги збережено з вебсторінки
transfer-setting-sync-saved = Дані для синхронізації збережено
transfer-setting-translate = Переклад: { $provider }
# A button.
calibre-disconnect = Від’єднати
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Від’єднано
calibre-slept-note = З’єднання розривається, коли { $device } засинає.
calibre-searching-title = Пошук calibre…
calibre-start-note = У calibre натисніть «З’єднатись/Роздати», а потім «Створити бездротове з’єднання з пристроєм».
calibre-connecting-title = Підключення до { $host }…
calibre-connected-title = Підключено до «{ $library }»
calibre-connected-note = На { $host }. Надсилайте книги з calibre, і вони з’являться в бібліотеці.
calibre-not-found-title = Calibre не знайдено
calibre-not-found-here = У calibre натисніть «З’єднатись/Роздати», а потім «Створити бездротове з’єднання з пристроєм». Комп’ютер має бути в тій самій мережі Wi-Fi. Якщо це не допоможе, введіть адресу, яку показує calibre, у полі «Адреса» нижче.
calibre-failed-address-here = Перевірте поле «Адреса» нижче. Приклад: 192.168.1.20:9090.
calibre-failed-connect-typed-here = Перевірте поле «Адреса» нижче, а також чи ввімкнено в calibre бездротове з’єднання з пристроєм.
calibre-wrong-password-here = Calibre запитує пароль. Перевірте поле «Пароль» нижче.
calibre-failed-address-title = Неправильна адреса calibre
calibre-failed-connect-title = Не вдалося підключитися до { $host }
calibre-failed-connect-note = Перевірте, чи ввімкнено в calibre бездротове з’єднання з пристроєм, і повторіть спробу.
calibre-failed-library-title = Не можна отримати книги
calibre-failed-lost-title = З’єднання втрачено
calibre-failed-lost-note = Calibre або мережа Wi-Fi перестали відповідати.
calibre-ended-title = Calibre від’єднався
calibre-ended-note = Calibre завершив з’єднання.
calibre-wrong-password-title = Неправильний пароль
calibre-busy-title = Calibre зайнятий
calibre-busy-note = Calibre підключений до { $device }. Від’єднайте його там і повторіть спробу.
# The same where the device’s name isn’t known.
calibre-busy-note-other = Calibre підключений до іншого пристрою. Від’єднайте його там і повторіть спробу.
# A heading over the books that came.
calibre-received-label = Отримано
calibre-received-empty = Тут з’являться книги, надіслані з calibre.
calibre-receiving = Отримання «{ $title }»
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } з { $total }
calibre-received =
    { $count ->
        [one] Отримано { $count } книгу
        [few] Отримано { $count } книги
       *[many] Отримано { $count } книг
    }
calibre-deleted =
    { $count ->
        [one] Видалено { $count } книгу
        [few] Видалено { $count } книги
       *[many] Видалено { $count } книг
    }
# After a book’s name.
calibre-not-received = не отримано
# A button.
calibre-connect = Підключитися до calibre
calibre-connect-first = Спершу в calibre: «З’єднатись/Роздати», потім «Створити бездротове з’єднання з пристроєм».
calibre-kw-connect = calibre, бездротове з’єднання, надіслати на пристрій
calibre-address = Адреса calibre
# calibre’s address, on calibre’s own page.
calibre-row-address = Адреса
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Автоматично
calibre-kw-address = ip, хост, порт, сервер
calibre-address-invalid = Введіть адресу на зразок 192.168.1.20:9090.
calibre-address-is-catalog = Адреси каталогів вводяться тут: Бібліотека → Каталоги.
calibre-password = Пароль
# The value of the row Password: calibre asks for none.
calibre-password-none = Немає
calibre-kw-password = пароль
calibre-folder-default = У першій папці бібліотеки
calibre-folder-default-sub = У { $folder }
calibre-err-no-library-folder = Спершу додайте папку бібліотеки.
calibre-err-records-read = Не вдалося прочитати список книг, надісланих із calibre.
calibre-err-records-save = Не вдалося зберегти список книг, надісланих із calibre: { $error }
calibre-err-file-name = Не вдалося дібрати назву файлу: { $error }
calibre-err-make-folder = Не вдалося створити папку { $folder }.
calibre-err-folder = Не можна надсилати книги в папку { $folder }: { $error }.
calibre-err-restart-first = Спершу перезапустіть застосунок на { $device }.
calibre-err-name-taken = На { $device } вже є інша книга з calibre під такою назвою.
calibre-err-format = Книги цього типу не підтримуються.
calibre-err-write = Не вдалося записати книгу: { $error }
calibre-err-save-book = Не вдалося зберегти книгу: { $error }
calibre-err-delete = Не вдалося видалити { $name }: { $error }
# Buttons, here and in downloads-remove.
downloads-install = Установити
downloads-remove = Видалити
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } встановлено
        [few] { $count } встановлено
       *[many] { $count } встановлено
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Установлено, { $size }
downloads-line-from-file = З файлу на { $device }, { $size }
downloads-line-update-first = { $size }, спершу оновіть застосунок
downloads-restarts-note = Після встановлення та видалення застосунок перезапускається. Книги й місця в них не змінюються.
downloads-checking = Перевірка завантажень…
downloads-empty-title = Завантажень ще немає
downloads-empty-note = Тут з’являться додаткові шрифти та словоформи, коли вони будуть у випуску.
downloads-update-first = Спершу оновіть застосунок
downloads-update-first-note-place = Завантаження беруться з найновішого випуску, { $version }. Оновити можна тут: Параметри → Загальні → Оновлення.
module-remove-title = Видалити { $name }?
module-remove-message = Для видалення застосунок перезапуститься й відкриє Головну. Його файли ({ $size }) буде видалено з наступним оновленням або завантаженням.
# A button: closes the question.
module-not-now = Не зараз
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }Завантаження: { $download }, після встановлення: { $unpacked }. Щоб установити, застосунок перезапуститься й відкриє Головну.
module-install-from-file-message = { $about }Установиться з файлу на { $device } ({ $size }), без завантаження. Після встановлення: { $unpacked }. Щоб установити, застосунок перезапуститься й відкриє Головну.
module-fonts-reopen-note = Книги верстаються заново. Перше відкриття може тривати довше.
module-blocked-remove = Щоб видаляти завантаження, запустіть застосунок звичайним способом.
module-blocked-install = Щоб установлювати завантаження, запустіть застосунок звичайним способом.
# Headings over dictionaries to download.
get-dicts-heading-books = Мови книг у бібліотеці
get-dicts-heading-others = Інші мови
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Установлено
get-dicts-state-update = Є оновлення
get-dicts-state-waiting = Очікує
get-dicts-state-preparing = Підготовка
get-dicts-state-unpacking = Розпакування
get-dicts-state-installing = Установлення
get-dicts-state-removing = Видалення
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = Тезаурус: { $language }
get-dicts-licence = Ліцензія: { $licence }.
get-dicts-source = Джерело: { $url }
get-dicts-search-placeholder = Мова або словник
get-dicts-row-percent = { $percent }%
get-dicts-row-needs-newer = Потрібна новіша версія застосунку
# The download failed.
get-dicts-failed = Помилка
get-dicts-note-fetching = Отримання списку словників…
get-dicts-note-stale = Показано список за { $date }. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = Видалено { $name }
get-dicts-toast-ready = Готово: { $name }
get-dicts-empty-search = Словників не знайдено
get-dicts-empty = Немає словників для показу
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, на { $device }: { $unpacked }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = Займає на { $device }: { $unpacked }.
pack-panel-first = Він перший у списку словників.
pack-panel-last = Він останній у списку словників.
pack-panel-place = Його номер у списку словників: { $place } з { $count }.
pack-panel-off = У списку словників його вимкнено.
pack-panel-charge = Це велике завантаження. Спершу підключіть зарядний пристрій.
# A button: downloads the dictionary. One short word.
pack-panel-get = Отримати
pack-sheet-needs-newer-verso = Потрібна новіша версія застосунку.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Оновити
get-dicts-action-stop = Зупинити

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = Пн
weekday-short-2 = Вт
weekday-short-3 = Ср
weekday-short-4 = Чт
weekday-short-5 = Пт
weekday-short-6 = Сб
weekday-short-7 = Нд
weekday-long-1 = понеділок
weekday-long-2 = вівторок
weekday-long-3 = середа
weekday-long-4 = четвер
weekday-long-5 = п’ятниця
weekday-long-6 = субота
weekday-long-7 = неділя
stats-books-count =
    { $count ->
        [one] { $count } книга
        [few] { $count } книги
       *[many] { $count } книг
    }
stats-books-empty-finished = Прочитаних книг ще немає.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes }хв
stats-compact-pages = { $pages }с
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Щоденна ціль
stats-days =
    { $count ->
        [one] { $count } день
        [few] { $count } дні
       *[many] { $count } днів
    }
stats-empty-note = Відкрийте книгу й прочитайте кілька сторінок. Тут з’являться час читання, дні поспіль та історія.
stats-empty-title = Статистики читання ще немає
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = Усі
# A choice: only finished books are listed.
stats-filter-finished = Прочитані
# The title of the page that lists only finished books.
stats-books-finished-title = Прочитані
stats-finished-on = Прочитано: { $date }
# What the goal counts: pages, or time.
stats-goal-kind-pages = Сторінки
stats-goal-kind-time = Час
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Ціль досягнуто
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } сторінка
        [few] { $formatted } сторінки
       *[many] { $formatted } сторінок
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = Менше
stats-legend-more = Більше
stats-no-time-logged = Час не записано
stats-pages =
    { $count ->
        [one] { $formatted } сторінка
        [few] { $formatted } сторінки
       *[many] { $formatted } сторінок
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Видалено
# A button: deletes the statistics.
stats-reset = Скинути
stats-reset-book-title = Скинути статистику читання?
stats-reset-book-message = Час читання, сторінки й сеанси книги { $title } буде видалено. Дати завершення залишаться. Цю дію не можна скасувати.
stats-reset-done = Статистику читання скинуто
stats-reset-error = Не вдалося скинути статистику читання
stats-save-goal-error = Не вдалося зберегти ціль
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours }год
stats-short-hours-min = { $hours }год { $minutes }хв
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = Увесь час
stats-span-month = Місяць
stats-span-week = Тиждень
stats-span-year = Рік
stats-status-finished = Прочитано
# A tab: the list of books.
stats-tab-books = Книги
# Between the thousands of a large number: 1,204.
stats-thousands-sep = { "\u00A0" }
stats-title = Статистика читання
# Less than a minute, in the shortest form.
stats-under-min-short = <1хв
# In place of a book’s title.
stats-untitled = Без назви
# Nothing was read.
stats-zero-mins = 0 хв
# The titles of a week and a year; a month’s is its name.
stats-week-this = Цей тиждень
stats-week-last = Минулий тиждень
stats-weeks-ago =
    { $count ->
        [one] { $count } тиждень тому
        [few] { $count } тижні тому
       *[many] { $count } тижнів тому
    }
stats-year-this = Цей рік
stats-year-last = Минулий рік
stats-years-ago =
    { $count ->
        [one] { $count } рік тому
        [few] { $count } роки тому
       *[many] { $count } років тому
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 } – { $d2 } { $month }
stats-week-dates-months = { $d1 } { $m1 } – { $d2 } { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = { $time } цього тижня.
stats-week-now-part =
    { $time } цього тижня, здебільшого { $part ->
        [morning] вранці
        [afternoon] вдень
        [evening] ввечері
       *[night] вночі
    }.
stats-week-now-book = { $time } цього тижня, здебільшого з книгою { $book }.
stats-week-now-part-book =
    { $time } цього тижня, здебільшого { $part ->
        [morning] вранці
        [afternoon] вдень
        [evening] ввечері
       *[night] вночі
    } з книгою { $book }.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, здебільшого { $part ->
        [morning] вранці
        [afternoon] вдень
        [evening] ввечері
       *[night] вночі
    }.
stats-week-past-book = { $time }, здебільшого з книгою { $book }.
stats-week-past-part-book =
    { $time }, здебільшого { $part ->
        [morning] вранці
        [afternoon] вдень
        [evening] ввечері
       *[night] вночі
    } з книгою { $book }.
stats-week-nothing = Цього тижня нічого не прочитано.
stats-week-nothing-past = Того тижня нічого не прочитано.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } день поспіль
        [few] { $count } дні поспіль
       *[many] { $count } днів поспіль
    }
# Under a day’s bar.
stats-today = Сьогодні
# Over a month: "22 days, 8 in a row". $days is stats-days.
stats-month-line =
    { $days }, { $streak ->
        [one] { $streak } поспіль
        [few] { $streak } поспіль
       *[many] { $streak } поспіль
    }
# After a large number.
stats-total-hours =
    { $count ->
        [one] година
        [few] години
       *[many] годин
    }
stats-total-minutes =
    { $count ->
        [one] хвилина
        [few] хвилини
       *[many] хвилин
    }
stats-year-finished =
    { $count ->
        [one] Прочитано { $count } книгу
        [few] Прочитано { $count } книги
       *[many] Прочитано { $count } книг
    }
# When the statistics begin. $month is "March 2025".
stats-since = Початок: { $month }
# The years before the ones listed.
stats-before-year = До { $year }
# Read while the clock was ahead, in more than one later year.
stats-after-year = Після { $year }
stats-when-title = Коли читаю
# Parts of the day, under a chart.
stats-part-morning = Ранок
stats-part-afternoon = День
stats-part-evening = Вечір
stats-part-night = Ніч
# $weekday is the full name of a day of the week.
stats-habit-morning = Здебільшого: { $weekday }, вранці
stats-habit-afternoon = Здебільшого: { $weekday }, вдень
stats-habit-evening = Здебільшого: { $weekday }, ввечері
stats-habit-night = Здебільшого: { $weekday }, вночі
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = на день
stats-longest-day = день-рекорд
stats-most-in-a-row =
    { $count ->
        [one] день поспіль
        [few] дні поспіль
       *[many] днів поспіль
    }
stats-books-finished =
    { $count ->
        [one] прочитано
        [few] прочитано
       *[many] прочитано
    }
# "3 h 12", among large numbers. $minutes has two digits.
stats-hours-and = { $hours } год { $minutes }
# A day’s panel: "Wednesday 23", "1 h 10 min, 45 pages", and for each book
# "52 min, 21:18 – 22:10".
stats-day-heading = { $day }, { $weekday }
stats-time-pages = { $time }, { $pages }
stats-time-range = { $time }, { $from } – { $to }
# A book’s panel: "Arthur Conan Doyle, 64%", what its numbers are, and when a
# session started: "23 Dec, 12:36".
stats-author-status = { $author }, { $status }
# Under a length of time in large letters: “3 h 12” read.
stats-book-read = читання
stats-book-days =
    { $count ->
        [one] день
        [few] дні
       *[many] днів
    }
stats-book-pages =
    { $count ->
        [one] сторінка
        [few] сторінки
       *[many] сторінок
    }
# Under a number: words read in a minute.
stats-book-pace = слів за хв
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Щоденна ціль
# Little room: not longer than the English.
stats-goal-note = Що рахувати й скільки
# In place of the daily goal: there is none.
stats-goal-off = Немає

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = Додано «{ $title }».
web-book-added-as = Додано «{ $title }» (збережено як { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = прочитано
web-book-done-rereading = прочитано · повторно { $percent }%
web-book-download-title = Завантажити { $name }
web-book-finished-title = Прочитано: { $date }
web-book-gave-up = покинуто
web-book-gave-up-progress = покинуто · { $percent }%
web-book-invalid-header = { $name }: це не справжній файл { $format }. Для інших файлів є вкладка «Файли».
web-book-new = не розпочато
web-book-not-supported = { $name }: сюди можна додавати лише книги EPUB, PDF, FB2, MOBI, KFX, комікси (CBZ, CBT), Markdown і текст (TXT). Для інших файлів є вкладка «Файли».
# In place of a file’s name in web-book-download-title.
web-book-word = книгу
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Перетягніть книги сюди або
web-books-empty = У бібліотеці ще немає книг.
web-books-formats = Приймає файли .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown і .txt.
# A heading over books that aren’t in any folder.
web-books-group-loose = Книги поза папками
web-books-group-root-loose = { $root } (поза папками)
web-books-group-store-books = Книги з магазину
web-books-readonly-back = Книги доступні лише для читання, доки застосунок не перезапуститься, бо на вкладці «Файли» змінено його дані. Торкніться «Назад» на { $device }, а потім «Перезапустити».
web-books-search-empty = Немає книг за запитом «{ $query }».
web-cancel = Скасувати
web-catalog-add = Додати каталог
web-catalog-address = Адреса
web-catalog-confirm-delete = Каталог буде видалено. Завантажені книги залишаться в бібліотеці.
web-catalog-delete-failed = Не вдалося видалити каталог.
web-catalog-edit = Змінити { $name }
web-catalog-empty = Каталогів ще немає. Додайте каталог, щоб завантажувати з нього книги на цей { $device } через Wi-Fi.
web-catalog-http-hint = З’єднання з цим каталогом незашифроване: дані для входу можна прочитати в мережі.
web-catalog-name = Назва
web-catalog-password = Пароль
web-catalog-password-hint = Пароль більше не показується: залиште поле порожнім, щоб зберегти наявний. Ця сторінка незашифрована, тому інші в мережі можуть прочитати дані для входу: вводьте їх лише в надійній мережі.
web-catalog-password-placeholder = Збережено (порожнє поле його залишить)
# A field: what kind of catalog it is.
web-catalog-preset = Тип
web-catalog-readonly-back = Каталоги доступні лише для читання, доки застосунок не перезапуститься, бо на вкладці «Файли» змінено його дані. Торкніться «Назад» на { $device }, а потім «Перезапустити».
web-catalog-remove = Видалити
web-catalog-save = Додати каталог
web-catalog-save-edited = Каталог збережено.
web-catalog-save-failed = Не вдалося зберегти каталог.
web-catalog-saved = Додано «{ $name }».
web-catalog-username = Ім’я користувача
web-choose-dest-first = Спершу виберіть папку призначення.
web-choose-files = Вибрати файли
web-close = Закрити
web-confirm-delete-all-title = Видалити все в «{ $name }»?
web-confirm-delete-book = Файл книги та прогрес читання буде видалено з { $device }.
web-confirm-delete-dict = Словник і кеш його індексу буде видалено з { $device }.
web-confirm-delete-file = Файл буде видалено з { $device }.
web-confirm-delete-folder-fallback = Папку й усе в ній буде видалено.
web-confirm-delete-koreader = KOReader і всі його налаштування, прогрес читання та виділення зникнуть. Цю дію не можна скасувати.
web-confirm-delete-library = Це папка бібліотеки або в ній є така папка: усі книги буде видалено разом із прогресом читання. Цю дію не можна скасувати.
web-confirm-delete-link = Посилання буде видалено з { $device } (те, на що воно вказує, залишиться).
web-confirm-delete-shot = Знімок екрана буде видалено з { $device }.
web-confirm-delete-title = Видалити «{ $name }»?
web-create = Створити
web-deepl-key-hint = Безкоштовні ключі (до 500 000 символів на місяць на deepl.com) закінчуються на :fx; ключі Pro розпізнаються автоматично. Мови, яких DeepL не підтримує, перекладає Google Translate. Ключ зберігається лише на цьому { $device } і не потрапляє у звіти про проблеми. Ця сторінка незашифрована, тому інші в мережі можуть прочитати ключ: вставляйте його лише в надійній мережі.
web-deepl-key-label = API-ключ DeepL
web-deepl-key-placeholder = Вставте API-ключ DeepL (безкоштовні закінчуються на :fx)
web-deepl-key-removed = API-ключ DeepL видалено.
web-deepl-key-saved = API-ключ DeepL збережено, тепер перекладає DeepL.
web-deepl-paste-first = Спершу вставте API-ключ DeepL.
web-deepl-remove = Видалити ключ
web-deepl-save = Зберегти ключ
web-deepl-saved-badge = ✓ Збережено
web-delete = Видалити
web-delete-book-failed = Не вдалося видалити книгу.
web-delete-dict-failed = Не вдалося видалити словник.
web-delete-everything = Видалити все
web-delete-failed = Не вдалося видалити.
web-delete-label = Видалити { $name }
web-delete-shot-failed = Не вдалося видалити знімок екрана.
web-deleted-item = Видалено «{ $name }».
web-dict-fallback-name = словник
web-dict-incomplete = Бракує файлів словника.
web-dict-installed = Установлено { $name }.
web-dict-start-failed = Не вдалося почати надсилання словника.
web-dict-unpacking = розпакування…
web-dict-unsupported-archive = { $name }: формат архіву не підтримується. Розпакуйте його або перепакуйте в .zip, .tar.gz чи .tar.bz2.
web-dict-unsupported-file = { $name }: надішліть архів .zip, .tar.gz чи .tar.bz2 або окремі файли StarDict. Для інших файлів є вкладка «Файли».
web-dict-upload-cancelled = Надсилання словника скасовано.
web-dict-upload-incomplete = Словник надіслано не повністю. Повторіть спробу.
web-dict-words =
    { $count ->
        [one] { $formatted } слово
        [few] { $formatted } слова
       *[many] { $formatted } слів
    }
# Before the button web-choose-files.
web-dicts-drop = Перетягніть сюди архів StarDict чи окремі файли або
web-dicts-empty = Словників ще не встановлено.
web-dicts-formats = Приймає .zip, .tar.gz, .tar.bz2 або окремі файли .ifo/.idx/.dict/.syn.
web-dicts-installed =
    { $count ->
        [one] Установлено { $count } словник
        [few] Установлено { $count } словники
       *[many] Установлено { $count } словників
    }
web-dismiss = Сховати
web-download = Завантажити
web-download-all-zip = Завантажити все (.zip)
web-download-label = Завантажити { $name }
web-enter-name = Введіть назву.
# Before the button web-choose-files.
web-files-drop = Перетягніть файли сюди або
web-files-files-count =
    { $count ->
        [one] { $count } файл
        [few] { $count } файли
       *[many] { $count } файлів
    }
web-files-folders-count =
    { $count ->
        [one] { $count } папка
        [few] { $count } папки
       *[many] { $count } папок
    }
web-files-locked-place = Лише для читання: це потрібно застосунку або джейлбрейку в незмінному вигляді. Щоб змінювати, увімкніть режим розробника: на { $device } п’ять разів торкніться рядка версії (Параметри → Загальні → Оновлення).
web-files-locked-system = Лише для читання, навіть у режимі розробника: це потрібно системі { $device } в незмінному вигляді.
web-files-live-note-back = Зміни тут почнуть діяти після перезапуску застосунку: торкніться «Назад» на { $device }, а потім «Перезапустити». Доти вкладка «Книги» доступна лише для читання.
web-restart-first-back = Спершу перезапустіть застосунок, щоб застосувати зміни: торкніться «Назад» на { $device }.
web-files-protected = Цю папку можна відкривати й додавати в неї файли, але не можна перейменувати, перенести чи видалити: вона потрібна застосунку або { $device } саме тут.
web-files-show-hidden = Показувати приховані файли
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Книги
web-files-shortcut-fonts = Шрифти
web-files-shortcut-dictionaries = Словники
web-files-shortcut-exports = Експорт
web-files-shortcut-screenshots = Знімки екрана
web-files-shortcut-sleep = Зображення заставки
web-files-shortcut-reports = Звіти
web-files-shortcut-everything = Усе
web-folder-create-failed = Не вдалося створити папку.
web-folder-created = Створено папку «{ $name }».
web-folder-empty = Ця папка порожня.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Усе в цій папці буде видалено: { $files }, { $folders } ({ $size }).
web-folder-holds-more = Усе в цій папці буде видалено. Там більше, ніж вдалося порахувати: { $files }, { $folders } ({ $size }).
web-folder-name-placeholder = Назва папки
web-folder-open-failed = Не вдалося відкрити цю папку.
web-folder-readonly = Ця папка лише для читання.
web-footer-fork = Форк { -original-name }
web-footer-source = Вихідний код (AGPLv3)
web-gone-body = Знову відкрийте передачу через Wi-Fi на { $device } і перезавантажте цю сторінку.
web-gone-title = Передачу через Wi-Fi зупинено
web-hl-all = Усі виділення
web-hl-all-error = Не вдалося завантажити виділення.
web-hl-all-filter-empty = Немає виділень за цими фільтрами.
web-hl-all-results =
    { $count ->
        [one] { $count } результат
        [few] { $count } результати
       *[many] { $count } результатів
    }
web-hl-all-search-label = Пошук серед усіх виділень
web-hl-all-search-placeholder = Пошук серед усіх виділень…
web-hl-books-count =
    { $count ->
        [one] { $count } книга з виділеннями
        [few] { $count } книги з виділеннями
       *[many] { $count } книг із виділеннями
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } закладка
        [few] { $count } закладки
       *[many] { $count } закладок
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = За книгами
# Filters over the list: only these show.
web-hl-chip-bookmarks = Закладки
web-hl-chip-notes = Нотатки
web-hl-color-blue = Синій
web-hl-color-green = Зелений
web-hl-color-orange = Помаранчевий
web-hl-color-pink = Рожевий
web-hl-color-yellow = Жовтий
web-hl-count =
    { $count ->
        [one] { $count } виділення
        [few] { $count } виділення
       *[many] { $count } виділень
    }
# A button: copies the text.
web-hl-copy = Копіювати
# On the same button, for a moment.
web-hl-copied = Скопійовано
web-hl-download-label = Завантажити виділення: { $name }
web-hl-download-title = Завантажити виділення в Markdown
web-hl-empty = Виділень ще немає.
web-hl-filter-label = Фільтрувати виділення
web-hl-notes-count =
    { $count ->
        [one] { $count } нотатка
        [few] { $count } нотатки
       *[many] { $count } нотаток
    }
web-hl-preview-bookmark = Закладка
web-hl-preview-error = Не вдалося завантажити виділення цієї книги.
web-hl-preview-label = Переглянути виділення: { $name }
web-hl-preview-loading = Завантаження виділень…
web-hl-preview-note = Нотатка
web-hl-preview-search-empty = Немає виділень за запитом «{ $query }».
web-hl-preview-search-label = Пошук у виділеннях цієї книги
web-hl-preview-search-placeholder = Пошук у виділеннях…
web-hl-preview-title = Переглянути виділення
web-hl-preview-untitled = Без назви
web-hl-preview-untitled-chapter = Розділ без назви
web-hl-search-empty = Немає книг із виділеннями за запитом «{ $query }».
web-hl-show-more =
    { $count ->
        [one] Показати більше (ще { $count })
        [few] Показати більше (ще { $count })
       *[many] Показати більше (ще { $count })
    }
web-hl-style-highlight = Маркер
web-hl-style-strikethrough = Закреслено
web-hl-style-underline = Підкреслено
web-hl-view-label = Режим перегляду виділень
web-kept-existing = Залишено наявний файл: { $name }.
web-loading = Завантаження…
web-login-busy = Зачекайте трохи й повторіть спробу.
web-login-locked-back = Забагато неправильних кодів. Вхід заблоковано: на { $device } торкніться «Назад» і знову відкрийте передачу через Wi-Fi, щоб отримати новий код.
web-login-new-code = Забагато спроб. Тепер на { $device } показано новий код.
web-login-wrong = Код не підійшов. Перевірте код на { $device }.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
        [one] ще { $count } у черзі
        [few] ще { $count } у черзі
       *[many] ще { $count } у черзі
    }
web-move = Перенести
web-move-confirm-title = Перенести «{ $name }»?
web-move-dialog-title = Перенесення «{ $name }»
web-move-failed = Не вдалося перенести.
web-move-here = Перенести сюди
web-move-label = Перенести { $name }
web-needs-documents-move = { $device } зберігає книги в «documents»: якщо перенести цю папку, головний екран { $device } їх не знайде.
web-needs-documents-rename = { $device } зберігає книги в «documents»: якщо перейменувати цю папку, головний екран { $device } їх не знайде.
web-needs-koreader-move = Ця папка потрібна KOReader: якщо її перенести, KOReader не запуститься.
web-needs-koreader-rename = Ця папка потрібна KOReader: якщо її перейменувати, KOReader не запуститься.
web-needs-library-move-place = Це папка бібліотеки або в ній є така папка: після перенесення її книги не показуватимуться, доки не додати нове місце (Параметри → Бібліотека → Папки).
web-needs-library-rename-place = Це папка бібліотеки або в ній є така папка: після перейменування її книги не показуватимуться, доки не додати нове місце (Параметри → Бібліотека → Папки).
# A button.
web-new-folder-btn = + Нова папка
web-new-folder-label = Назва нової папки
web-new-name-label = Нова назва
web-no-folders-here = Тут немає папок.
web-ok = ОК
web-provider-google = Google Translate
web-rename = Перейменувати
web-rename-confirm-title = Перейменувати «{ $name }»?
web-rename-dialog-title = Перейменування «{ $name }»
web-rename-failed = Не вдалося перейменувати.
web-rename-label = Перейменувати { $name }
web-replace = Замінити
web-replace-body = Файл із такою назвою вже є в цій папці.
web-replace-title = Замінити «{ $name }»?
web-save = Зберегти
# Before the choice of a folder.
web-save-to = Зберегти в:
web-search-books-label = Пошук книг
web-search-books-placeholder = Пошук книг…
web-search-highlighted-label = Пошук книг із виділеннями
web-settings-catalogs = Каталоги
web-settings-sync = Синхронізація
web-settings-translation = Переклад
web-shot-close = Закрити перегляд
web-shot-next = Наступний знімок екрана
web-shot-prev = Попередній знімок екрана
web-shot-view = Переглянути { $name }
web-shot-viewer-label = Перегляд знімків екрана — гортайте стрілками ліворуч і праворуч, закрити можна клавішею Escape
web-shots-count =
    { $count ->
        [one] { $count } знімок екрана
        [few] { $count } знімки екрана
       *[many] { $count } знімків екрана
    }
web-shots-none = Знімків екрана ще немає. На { $device } торкніться плитки «Знімок» у швидких налаштуваннях. Знімок буде зроблено за 5 секунд.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = Найновіші
web-shots-oldest = Найстаріші
web-shots-sort-label = Упорядкувати знімки екрана
# A field for the number the device shows.
web-signin-code-label = Код
web-signin-connect = Підключитися
web-signin-prompt = Введіть код, показаний на { $device }.
web-signin-warning = Ця сторінка незашифрована: користуйтеся передачею через Wi-Fi лише в надійній мережі.
web-size-b = { $value } Б
web-size-gb = { $value } ГБ
web-size-kb = { $value } КБ
web-size-mb = { $value } МБ
web-status-battery = Батарея { $percent }%
web-status-battery-charging = Батарея { $percent }%, заряджається
# At the top of the page: how much storage is free.
web-status-free = Вільно { $size }
web-sync-address = Адреса сервера
web-sync-address-needs-password = Введіть пароль ще раз для нового сервера.
web-sync-enter-password = Спершу введіть пароль.
web-sync-http-hint = З’єднання з цим сервером незашифроване: дані для входу та місця в книгах можна прочитати в мережі.
web-sync-koreader-hint = На { $device } вибрано загальнодоступний сервер KOReader, тому адреса не використовується.
web-sync-crosspoint-hint = На { $device } вибрано сервер CrossPoint Sync, тому адреса не використовується.
web-sync-readest-hint-place = Вхід у Readest виконується на { $device }: Параметри → Синхро → Телефон та інші читалки.
web-sync-readest-signed-in-hint-place = Вхід у Readest виконано. Увійти й вийти можна на { $device }: Параметри → Синхро → Телефон та інші читалки.
web-sync-login = Вхід для синхронізації прогресу
web-sync-mode-off-place = Синхронізацію прогресу вимкнено. Увімкніть її та виберіть сервер на { $device }: Параметри → Синхро → Телефон та інші читалки.
web-sync-mode-on-place = Увімкнути чи вимкнути синхронізацію та вибрати сервер можна на { $device }: Параметри → Синхро → Телефон та інші читалки.
web-sync-password = Пароль
web-sync-password-hint = На цьому { $device } зберігається лише хеш пароля, і він більше не показується: залиште поле порожнім, щоб зберегти наявний пароль. Ця сторінка незашифрована, тому інші в мережі можуть прочитати дані для входу: вводьте їх лише в надійній мережі.
web-sync-password-placeholder = Збережено (порожнє поле його залишить)
web-sync-readonly-back = Параметри синхронізації доступні лише для читання, доки застосунок не перезапуститься, бо на вкладці «Файли» змінено його дані. Торкніться «Назад» на { $device }, а потім «Перезапустити».
web-sync-save-failed = Не вдалося зберегти параметри синхронізації.
sync-web-address-too-long = Адреса задовга.
sync-web-address-spaces = В адресі не може бути пробілів.
sync-web-address-scheme = Адреса має починатися з https:// або http://.
sync-web-address-needs-password = Введіть пароль ще раз для нового сервера.
sync-web-invalid-username = Неправильне ім’я користувача.
sync-web-password-empty = Введіть пароль.
sync-web-password-too-long = Пароль задовгий.
web-sync-saved = Дані для входу збережено. Щоб перевірити їх, торкніться «Перевірити з’єднання» на { $device }.
web-sync-username = Ім’я користувача
# Tabs of the page.
web-tab-books = Книги
web-tab-dictionaries = Словники
web-tab-files = Файли
web-tab-highlights = Виділення
web-tab-screenshots = Знімки екрана
web-tab-settings = Параметри
web-translate-hint-deepl = DeepL ({ $tier }) перекладає підтримувані мови; решту — Google Translate.
web-translate-hint-deepl-no-key = Вибрано DeepL, але API-ключа ще немає — доки його не вставити нижче, перекладає Google Translate.
web-translate-hint-google = Перекладає Google Translate. Працює одразу, без API-ключа.
web-translate-readonly-back = Параметри перекладу доступні лише для читання, доки застосунок не перезапуститься, бо на вкладці «Файли» змінено його дані. Торкніться «Назад» на { $device }, а потім «Перезапустити».
web-translate-save-failed = Не вдалося зберегти параметри перекладу.
web-translate-switched-deepl = Тепер перекладає DeepL.
web-translate-switched-google = Тепер перекладає Google Translate.
web-translation-provider = Служба перекладу
web-upload-cancelled = Скасовано { $name }.
web-upload-failed-status = Не вдалося надіслати ({ $status }).
web-upload-incomplete = { $name }: файл надіслано не повністю. Повторіть спробу.
web-uploaded-file = Надіслано { $name }.
# The name of the file follows it.
web-uploading = Надсилання

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Текст
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Шрифт
text-sheet-word-spacing = Між словами
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Як у книзі
text-sheet-align-left = Ліворуч
text-sheet-align-justify = За шириною
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Як у книзі
text-sheet-para-indent = Відступ
text-sheet-para-spaced = Інтервал
text-sheet-para-both = Обидва
# A size of letters, in points.
text-sheet-pt = { $value } пт
# The font that is in the book.
font-publisher = Шрифт видавця
# In place of the list of fonts.
font-loading = Завантаження шрифтів…
font-more = Інші шрифти…
# Shows the next fonts in the same panel.
font-more-shown = Інші шрифти
font-get-more = Завантажити ще шрифти
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] { $count } сторінка до кінця розділу
        [few] { $count } сторінки до кінця розділу
       *[many] { $count } сторінок до кінця розділу
    }
reading-bar-chapter-last-page = Остання сторінка розділу
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } з { $total }, { $left }
reading-bar-chapter-count = { $number } з { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Сторінка { $page }
reading-bar-of-pages = з { $total }
# The time left in the book.
reading-bar-time-left = Ще { $time }
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = Зміст
reader-menu-notes = Нотатки
reader-menu-view = Вигляд
reader-menu-layout = Макет
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Товщина
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Розмір
# Line spacing.
text-panel-line-spacing = Інтервал
text-panel-paragraphs = Абзаци
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Між абзацами
text-panel-lines = Рядки
text-panel-hyphens = Переноси
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Залишити з книги
text-panel-keep-margins = Поля
# Line spacing.
text-panel-keep-spacing = Інтервал
text-panel-keep-styles = Стилі
layout-panel-one-more-line = Ще один рядок
layout-panel-progress-line = Лінія прогресу
layout-panel-margins = Поля, мм
layout-panel-reset-margins = Скинути поля
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Розділ
layout-part-book = Книга
layout-part-kindle = Kindle
layout-part-title = Назва
layout-part-title-pages-left = Назва, ще сторінок
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] ще { $count }
        [few] ще { $count }
       *[many] ще { $count }
    }
layout-part-pages-left = Ще сторінок
layout-part-page = Сторінка
layout-part-time-left = Час до кінця
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 год
layout-part-12-hours = 12 год
# The value under "Nothing".
layout-part-empty = порожньо
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Верхній рядок
layout-bar-bottom = Нижній рядок
# The free space beside, over and under the text. One word.
layout-margin-side = Збоку
layout-margin-top = Зверху
layout-margin-bottom = Знизу
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = Немає
layout-progress-top = Угорі
layout-progress-bottom = Унизу
# A tile: this part of the bar stays empty.
layout-picker-nothing = Нічого
# A switch: small marks on the progress line.
layout-chapter-marks = Позначки розділів
layout-chapter-marks-note = Де починаються розділи.
layout-two-pages = Альбомна: дві сторінки
# While it works, here and in reader-laying-out.
reader-opening-book = Відкриття книги
reader-laying-out = Верстання…
# In place of the title of a book that has none.
reader-book-fallback = Книга
reader-save-place-error = Не вдалося зберегти місце
reader-save-text-error = Не вдалося зберегти параметри тексту
reader-open-picture-error = Не вдалося відкрити це зображення
reader-no-panels-found = На цій сторінці не знайдено кадрів
reader-select-text-error = Не вдалося вибрати текст
reader-highlight-style-error = Не вдалося запам’ятати стиль виділення
reader-save-dict-set-error = Не вдалося зберегти набір словників для цієї книги
reader-save-wiki-lang-error = Не вдалося зберегти мову Вікіпедії для цієї книги
reader-save-translate-lang-error = Не вдалося зберегти мову перекладу
reader-save-translate-service-error = Не вдалося зберегти службу перекладу
reader-save-card-size-error = Не вдалося зберегти розмір картки
# A tile that goes back to the place left before.
reader-way-back = Назад
# On a tile that goes back there, beside an arrow.
reader-way-page = Сторінка { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Уся сторінка
# A place another device sent. $device is its name.
reader-way-device = { $device }: сторінка { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $time }, за { $days } { $days ->
        [one] день
        [few] дні
       *[many] днів
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Головна
end-next-in-folder = Наступна в цій папці
end-finished = Прочитано
offer-lost = Не вдалося знайти місце з KOReader. Книгу відкрито на початку.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Інший пристрій
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } попереду
offer-is-behind = { $device } позаду
offer-amazon-ahead = Читалка Amazon попереду
offer-amazon-behind = Читалка Amazon позаду
# A device whose name isn’t known, here and below.
offer-other-ahead = Інший пристрій попереду
offer-other-behind = Інший пристрій позаду
# The place on the other device.
offer-page = Сторінка { $page }, { $percent }%
# The two answers: open that page, or not.
offer-go-there = Перейти туди
offer-stay-here = Залишитися тут
# The buttons under a picture shown full screen.
image-smaller = Менше
# The whole picture shows. The button is white then.
image-fit = Цілком
# Under "2×": back to the whole picture.
image-fit-again = Цілком
image-bigger = Більше
# A quarter turn.
image-turn = Повернути
# Cuts the empty edges off.
image-trim = Обрізати
bookmark-remove-question = Прибрати закладку?
# $note is the first words of it.
bookmark-remove-note = Її нотатка теж зникне: «{ $note }»
bookmark-remove-several = Прибрати закладки цієї сторінки?
bookmark-remove-several-note = Нотатки теж зникнуть: «{ $note }»
bookmark-remove-action = Прибрати
highlight-remove-question = Прибрати виділення?
# $note is the first words of it.
highlight-remove-note = Його нотатка теж зникне: «{ $note }»
# The title of the page that searches in a book.
search-page-title = Пошук
search-placeholder = Слово або фраза
# A button: back to the list of what was found.
search-results = Результати
# A button on the bar over the page: end the search and keep reading here.
search-stay = Читати тут
search-counter = { $current } з { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = Не вдалося виконати пошук у цій книзі
search-nothing-line = Спробуйте інше слово або менше літер.
search-searching = Пошук… { $percent }%
search-found-so-far =
    { $count ->
        [one] Знайдено { $count }, { $percent }%
        [few] Знайдено { $count }, { $percent }%
       *[many] Знайдено { $count }, { $percent }%
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] Знайдено { $count }
        [few] Знайдено { $count }
       *[many] Знайдено { $count }
    }
search-first-matches =
    { $count ->
        [one] Перший { $count } збіг
        [few] Перші { $count } збіги
       *[many] Перші { $count } збігів
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Нотатки
# The title of the page to write a note on.
notes-note-title = Нотатка
notes-bookmark-label = Закладка
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Виділення
bookmark-not-ready = Закладки ще не готові. Повторіть спробу за мить.
notes-not-ready = Виділення ще не можна зберегти. Повторіть спробу за мить.
notes-highlight-missing = Цього виділення вже немає.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Усі
notes-filter-highlights = Виділення
notes-filter-bookmarks = Закладки
# Buttons, here and in notes-export.
notes-import = Імпорт
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Показувати
notes-export = Експорт
notes-exporting = Експортування…
notes-exported-to = Експортовано в { $path }
notes-export-error = Не вдалося експортувати: { $error }
notes-open-page = До сторінки { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Прибрати
notes-add-note = Додати нотатку
notes-edit-note = Змінити нотатку
notes-delete-note = Видалити нотатку
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Зберегти написане?
notes-leave-it = Не зберігати
# A button: changes where the highlight starts and ends.
notes-adjust = Змінити межі
notes-retry-saving = Зберегти ще раз
notes-koreader-path-placeholder = Шлях до метаданих KOReader
notes-write-placeholder = Написати нотатку
# In place of a page’s number, while it is looked for.
notes-locating = Пошук місця…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Місце не знайдено
notes-unresolved-count =
    { $count ->
        [one] { $count } нотатку не знайдено в книзі
        [few] { $count } нотатки не знайдено в книзі
       *[many] { $count } нотаток не знайдено в книзі
    }
notes-blank-page = Сторінка без тексту
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (у книзі { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Закреслено
notes-no-highlights-in-color = Немає виділень цього кольору
notes-empty-highlights = Виділень ще немає
notes-empty-bookmarks = Закладок ще немає
notes-empty-title = Нотаток ще немає
notes-empty-hint = Утримуйте слово й ведіть пальцем, щоб виділити текст. Торкніться правого верхнього кута сторінки, щоб поставити закладку.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Утримуйте слово й ведіть пальцем, щоб виділити текст. Виберіть «Закладка» в меню, щоб поставити закладку.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Торкніться правого верхнього кута сторінки, щоб поставити закладку.
notes-empty-bookmark-hint-menu = Виберіть «Закладка» в меню, щоб поставити закладку.
notes-loading = Завантаження нотаток…
notes-load-error = Не вдалося завантажити виділення: { $error }
# Short messages, here and in notes-removed.
notes-saved = Збережено
notes-removed = Прибрано
notes-saved-after-retry = Збережено з повторної спроби
notes-save-error = Не вдалося зберегти виділення та нотатки: { $error }
notes-bookmark-error = Не вдалося поставити закладку: { $error }
notes-limit-note =
    { $limit ->
        [one] Нотатка може мати не більше { $limit } символу.
        [few] Нотатка може мати не більше { $limit } символів.
       *[many] Нотатка може мати не більше { $limit } символів.
    }
notes-import-validating = Читання та перевірка…
notes-import-error =
    Не вдалося переглянути цей імпорт: { $error }

    Перегляньте ще раз, щоб продовжити.
notes-import-nothing = Нотаток KOReader для цієї книги не знайдено.
notes-import-path-changed = Шлях змінився. Перегляньте новий файл, щоб побачити, що в ньому.
notes-import-choose-file = Виберіть файл metadata.epub.lua і перегляньте імпорт.
notes-import-confirm = Підтвердити імпорт
notes-import-preview = Переглянути імпорт
notes-import-text-changed = Верстка тексту змінилася. Перегляньте імпорт ще раз.
notes-import-highlights-changed = Виділення змінилися. Перегляньте імпорт ще раз.
notes-import-summary =
    Нове: { $highlights ->
        [one] { $highlights } виділення
        [few] { $highlights } виділення
       *[many] { $highlights } виділень
    }, { $bookmarks ->
        [one] { $bookmarks } закладка
        [few] { $bookmarks } закладки
       *[many] { $bookmarks } закладок
    } · Уже імпортовано: { $duplicates } · Місце не знайдено: { $unresolved } · Не підтримується: { $unsupported }
notes-import-unresolved-highlights = Виділення, місце яких не знайдено, імпортуються без сторінки.
notes-import-unresolved-bookmarks = Закладки, місце яких не знайдено, пропускаються.
notes-import-one-way = Імпорт в один бік. Файли KOReader не змінюються.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Попередня
extend-page-on = Наступна
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Перетягніть край або перегорніть сторінку
# Buttons that end the selection, here and to extend-cancel.
extend-done = Готово
extend-save = Зберегти
extend-cancel = Скасувати

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Видалити
# In place of an author’s name.
book-author-unknown = Невідомий автор
book-details-amazon = Відкривається в читалці Amazon.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Автор
book-fact-days-read = Днів читання
book-fact-file = Файл
book-fact-first-read = Перше читання
book-fact-format = Формат
book-fact-language = Мова
book-fact-metadata-error = Помилка метаданих
# How fast the book is read.
book-fact-pace = Темп читання
book-fact-pace-value = { $pace } слів/хв
book-fact-pages-read = Прочитано сторінок
book-fact-series = Серія
# Reading, finished and so on.
book-fact-status = Стан
book-fact-status-pinned = { $status } (закріплено на Головній)
book-fact-status-removed = { $status } (прибрано з Головної)
book-fact-time-read = Час читання
book-fact-title = Назва
book-stats-heading = Статистика читання
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Прочитано
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = повторно { $percent }%
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Додано: { $when }
# A button at the bottom of Home.
home-card-library = Бібліотека
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = Статистика
home-catalogs-line = Завантажити книги з каталогів
home-choose-folders = Вибрати папки
home-choose-folders-line = Якщо книги вже є на цьому { $device }
home-empty-formats = Підтримуються EPUB, PDF, FB2, MOBI, AZW3, KFX, комікси, Markdown і текстові файли.
home-empty-line = Тут будуть книги
home-empty-title = Книг ще немає
home-folder-missing = Не вдалося знайти папку бібліотеки. Можливо, її перейменували, перенесли або видалили.
home-looking-line = Вони з’являться тут
home-looking-note = Якщо книг багато, це може тривати кілька хвилин.
home-looking-title = Пошук книг
home-open-library-prompt = Відкрийте книгу з бібліотеки, щоб почати читати
home-page-of = Сторінка { $page } з { $pages }
home-send-books = Надіслати книги через Wi-Fi
home-send-books-line = З телефона чи комп’ютера
# Beside the cover of a book that isn’t started.
home-start-reading = Почати читати
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = { $time } до кінця
# The name of the page Home, on the bar at the bottom.
home-title = Головна
# A book of a series, on Home.
home-volume = Том { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Прочитано
nav-goal-min = { $done } з { $goal } хв
nav-goal-pages =
    { $count ->
        [one] { $done } з { $goal } сторінки
        [few] { $done } з { $goal } сторінок
       *[many] { $done } з { $goal } сторінок
    }
# A button while selecting books and folders: selects all of them.
library-action-all = Усі
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Видалити
library-action-details = Деталі
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Прочитано
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Покинуто
library-action-move = Перенести
library-action-open = Відкрити
library-action-select = Вибрати
library-action-synopsis = Анотація
# A button: to the page before.
library-back = Назад
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Групування
library-browse-files = Папки та файли
library-browse-show = Показувати
library-browse-sort = Сортування
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = Залишити обидві
library-count-finished =
    { $count ->
        [one] { $count } прочитано
        [few] { $count } прочитано
       *[many] { $count } прочитано
    }
library-count-items =
    { $count ->
        [one] { $count } елемент
        [few] { $count } елементи
       *[many] { $count } елементів
    }
library-count-other-files =
    { $count ->
        [one] { $count } інший файл
        [few] { $count } інші файли
       *[many] { $count } інших файлів
    }
# While the contents of a folder are counted.
library-counting = Підрахунок…
library-delete-book-error = Не вдалося видалити книгу: { $error }
library-delete-book-text = Книгу буде видалено з цього { $device } разом із місцем читання.
library-delete-folder-books =
    { $count ->
        [1] Папку й книгу в ній буде видалено з цього { $device } разом із місцем читання.
        [one] Папку й { $count } книгу в ній буде видалено з цього { $device } разом із місцем читання в кожній.
        [few] Папку й { $count } книги в ній буде видалено з цього { $device } разом із місцем читання в кожній.
       *[many] Папку й { $count } книг у ній буде видалено з цього { $device } разом із місцем читання в кожній.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = Папку й усе в ній буде видалено з цього { $device }: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] Папка порожня. Її буде видалено з цього { $device }.
        [1] Папку й порожню папку в ній буде видалено з цього { $device }.
        [one] Папку й { $count } порожню папку в ній буде видалено з цього { $device }.
        [few] Папку й { $count } порожні папки в ній буде видалено з цього { $device }.
       *[many] Папку й { $count } порожніх папок у ній буде видалено з цього { $device }.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Видалено до зупинки: { $books }
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = Також у ній: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] Буде видалено з цього { $device }: { $items }.
        [1] Буде видалено з цього { $device } разом із місцем читання в книзі: { $items }.
        [one] Буде видалено з цього { $device } разом із місцем читання в кожній книзі: { $items }.
        [few] Буде видалено з цього { $device } разом із місцем читання в кожній книзі: { $items }.
       *[many] Буде видалено з цього { $device } разом із місцем читання в кожній книзі: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] Видалити { $count } елемент?
        [few] Видалити { $count } елементи?
       *[many] Видалити { $count } елементів?
    }
library-delete-title = Видалити «{ $name }»?
library-deleted-book-keep-sidecar = «{ $name }» видалено, але дані KOReader видалити не вдалося
# $items is library-count-items: “3 items”.
library-deleted-items = Видалено: { $items }
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = Видалено: { $items } · Дані KOReader залишилися: { $books }
library-deleted-name = Видалено «{ $name }»
# While it works, here and in the other short texts with “…”.
library-deleting = Видалення…
library-empty-folder = Ця папка порожня
library-empty-folder-line = Щоб перенести сюди книгу, утримуйте її в бібліотеці й виберіть «Перенести».
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = Жанрів немає. Вони беруться з міток самих книг: теми EPUB, мітки calibre, мітки Markdown.
library-empty-group = Ця група порожня
library-empty-series = Серій немає. Вони беруться з метаданих EPUB, FB2 і calibre.
library-finding-books = Пошук книг
library-finish-body =
    { $count ->
        [1] Ще не прочитану книгу буде позначено як прочитану. Місце в ній збережеться.
        [one] { $count } ще не прочитану книгу буде позначено як прочитану. Місце в кожній збережеться.
        [few] { $count } ще не прочитані книги буде позначено як прочитані. Місце в кожній збережеться.
       *[many] { $count } ще не прочитаних книг буде позначено як прочитані. Місце в кожній збережеться.
    }
library-finish-body-uncounted = Ще не прочитані книги буде позначено як прочитані. Місце в кожній збережеться.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] Позначити { $count } елемент?
        [few] Позначити { $count } елементи?
       *[many] Позначити { $count } елементів?
    }
library-finish-title = Позначити, що «{ $name }» прочитано?
# The answer that does it, under library-finish-title.
library-finish-answer = Прочитано
library-finished-of = Прочитано: { $finished } з { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = Папку створено
library-folder-renamed = Папку перейменовано
# What became of a book: stopped reading without finishing it.
library-gave-up = Покинуто
library-go-to-a-letter = Перейти до літери
library-go-to-a-page = Перейти до сторінки
# Under the name of a held book: where it is.
library-held-in = У { $place }
# Under Delete: changes nothing.
library-keep = Залишити
library-leave-as-is = Залишити як є
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } і { $last }
library-loading-states = Завантаження станів читання…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Позначено як покинуту
library-marked-finished = Позначено як прочитану
library-marked-books-finished =
    { $count ->
        [one] Позначено { $count } книгу як прочитану
        [few] Позначено { $count } книги як прочитані
       *[many] Позначено { $count } книг як прочитані
    }
library-marked-books-unfinished =
    { $count ->
        [one] Позначено { $count } книгу як непрочитану
        [few] Позначено { $count } книги як непрочитані
       *[many] Позначено { $count } книг як непрочитані
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] Позначено { $count } книгу в «{ $name }» як прочитану
        [few] Позначено { $count } книги в «{ $name }» як прочитані
       *[many] Позначено { $count } книг у «{ $name }» як прочитані
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] Позначено { $count } книгу в «{ $name }» як непрочитану
        [few] Позначено { $count } книги в «{ $name }» як непрочитані
       *[many] Позначено { $count } книг у «{ $name }» як непрочитані
    }
library-marked-unfinished = Позначено як непрочитану
library-marking-progress = Позначення «{ $name }»…
library-marking-several = Позначення…
library-missing-folders-hint =
    { $count ->
        [1] Виберіть папки знову або повторіть пошук, якщо вона вже на місці.
        [one] Виберіть папки знову або повторіть пошук, якщо вони вже на місці.
        [few] Виберіть папки знову або повторіть пошук, якщо вони вже на місці.
       *[many] Виберіть папки знову або повторіть пошук, якщо вони вже на місці.
    }
library-missing-folders-line1 =
    { $count ->
        [1] Не вдалося знайти папку бібліотеки { $paths }. Можливо, її перейменували, перенесли або видалили.
        [one] Не вдалося знайти папки бібліотеки { $paths }. Можливо, їх перейменували, перенесли або видалили.
        [few] Не вдалося знайти папки бібліотеки { $paths }. Можливо, їх перейменували, перенесли або видалили.
       *[many] Не вдалося знайти папки бібліотеки { $paths }. Можливо, їх перейменували, перенесли або видалили.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = Переноситься
library-move-cancelled =
    { $skipped ->
        [0] Перенесено: { $moved } з { $total } · Решта залишилася на місці
        [one] Перенесено: { $moved } з { $total } · Пропущено: { $skipped } · Решта залишилася на місці
        [few] Перенесено: { $moved } з { $total } · Пропущено: { $skipped } · Решта залишилася на місці
       *[many] Перенесено: { $moved } з { $total } · Пропущено: { $skipped } · Решта залишилася на місці
    }
# What is asked, on the bar at the bottom.
library-move-choose = Виберіть папку
# A button.
library-move-here = Перенести сюди
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = Уже тут
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = Нова папка в «{ $folder }»
library-move-one = Перенести «{ $name }»
library-move-one-to = Перенести «{ $name }» у «{ $folder }»
library-move-several-to =
    { $count ->
        [one] Перенести { $count } елемент у «{ $folder }»
        [few] Перенести { $count } елементи у «{ $folder }»
       *[many] Перенести { $count } елементів у «{ $folder }»
    }
library-move-they-are-here = Уже тут
# The page to choose a folder on.
library-move-to = Куди перенести
library-moved-items =
    { $skipped ->
        [0] Перенесено: { $items }
        [one] Перенесено: { $items } · Пропущено: { $skipped }
        [few] Перенесено: { $items } · Пропущено: { $skipped }
       *[many] Перенесено: { $items } · Пропущено: { $skipped }
    }
# A button and a title.
library-new-folder-title = Нова папка
# In place of a number of books.
library-no-books-short = Немає книг
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = Не прочитано
# A button on a held book: take it off Home. Two short words at most.
library-off-home = З Головної
# A short message: the open book’s file is gone.
library-open-book-removed = Книгу видалено
library-open-state-unreadable = Не вдалося прочитати збережене місце в цій книзі. Повторіть спробу за мить.
# Why is on the line under it.
library-cannot-open = Не можна відкрити «{ $name }»
library-looking = Пошук книг…
# A group of the books that fit in no other.
library-other-books = Інші книги
# A button on a held book: keep it on Home.
library-pin = Закріпити
library-pin-limit =
    { $max ->
        [one] Можна закріпити не більше { $max } книги. Спершу відкріпіть одну.
        [few] Можна закріпити не більше { $max } книг. Спершу відкріпіть одну.
       *[many] Можна закріпити не більше { $max } книг. Спершу відкріпіть одну.
    }
# Short messages, here and in library-removed-from-home.
library-pinned = Закріплено на Головній
library-removed-from-home = Прибрано з Головної
# A button on a held folder: one short word.
library-rename = Нова назва
# A button: looks for books once more.
library-rescan = Шукати знову
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Лише дані KOReader
library-same-name-file = Файл із такою назвою
library-same-name-folder = Папка з такою назвою
# A switch: the next answer counts for the rest too.
library-same-name-others = Так само з рештою
library-same-name-progress = Перенесено { $moved } з { $total }
library-same-name-skip = Пропустити
library-same-name-stop = Зупинитися тут
library-same-name-title = «{ $name }» там уже є
library-save-choices-error = Не вдалося зберегти сортування та вигляд: { $error }
library-save-nav-error = Не вдалося зберегти місце в бібліотеці: { $error }
library-save-status-error = Не вдалося зберегти стан книги: { $error }
# A heading over earlier searches.
library-search-before = Попередні пошуки
# A heading over the parts of the library to search.
library-search-in = Де шукати
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Нещодавно додані
library-search-nothing = Нічого не знайдено
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = Нічого не знайдено в «{ $place }»
# A button under library-search-nothing-in.
library-search-everywhere = Шукати в усіх книгах
library-search-nothing-line = Спробуйте менше літер, іншу назву чи іншого автора.
library-search-placeholder = Назва, автор, серія або жанр
# A button: takes an earlier search off the list.
library-search-remove = Прибрати
library-search-remove-all = Прибрати всі
# A title and a button.
library-search-title = Пошук
library-selection-changed = Вибір змінився; виберіть ще раз
library-selection-count =
    { $count ->
        [one] Вибрано { $count }
        [few] Вибрано { $count }
       *[many] Вибрано { $count }
    }
library-selection-hint = Торкніться книги або папки, щоб додати її
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Прочитано
library-synopsis-empty = У цієї книги немає анотації
library-synopsis-empty-sheet = У цієї книги немає анотації.
library-synopsis-error = Не вдалося прочитати анотацію: { $error }
# The name of the page Library.
library-title = Бібліотека
library-unfinish-body =
    { $count ->
        [1] Книгу буде позначено як непрочитану. Вона відкриється там, де читання зупинилося.
        [one] { $count } книгу буде позначено як непрочитану. Кожна відкриється там, де читання зупинилося.
        [few] { $count } книги буде позначено як непрочитані. Кожна відкриється там, де читання зупинилося.
       *[many] { $count } книг буде позначено як непрочитані. Кожна відкриється там, де читання зупинилося.
    }
library-unfinish-body-uncounted = Книги буде позначено як непрочитані. Кожна відкриється там, де читання зупинилося.
library-unfinish-title = Зняти позначку «Прочитано»?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Не прочитано
library-unpinned = Відкріплено від Головної
# A short message after Rescan.
library-updated = Бібліотеку оновлено
# How the library looks: as covers, or as a list.
library-view-covers = Обкладинки
library-view-list = Список
