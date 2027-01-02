### Verso arayüz çevirisi (Türkçe)
### To add a new language, copy this file to `crates/verso/locales/<code>.ftl`,
### set `locale-name` to its autonym, and translate the messages.
### TRANSLATING.md at the top of the repository explains the details.

## Locale Metadata

locale-name = Türkçe
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

# Buttons, here and to common-try-again. “action” and “common” are the same words in different places.
action-cancel = İptal
# On the keyboard: closes it.
action-done = Tamam
action-ok = Tamam
action-save = Kaydet
common-cancel = İptal
common-close = Kapat
# A button that shows more about it.
common-details = Ayrıntılar
common-ok = Tamam
common-try-again = Yeniden dene
# A switch in Settings that is off, as the value of its row and in search. Off for one certain
# thing has its own message.
switch-off = Kapalı
# The same for one that is on.
switch-on = Açık

## Shared Formatting: Months & Dates

# A month beside a day, where there is little room: “5 May”. As it stands after the day.
month-short-1 = Oca
month-short-2 = Şub
month-short-3 = Mar
month-short-4 = Nis
month-short-5 = May
month-short-6 = Haz
month-short-7 = Tem
month-short-8 = Ağu
month-short-9 = Eyl
month-short-10 = Eki
month-short-11 = Kas
month-short-12 = Ara
# The name of a month alone or before the year: “January 2026”.
month-long-1 = Ocak
month-long-2 = Şubat
month-long-3 = Mart
month-long-4 = Nisan
month-long-5 = Mayıs
month-long-6 = Haziran
month-long-7 = Temmuz
month-long-8 = Ağustos
month-long-9 = Eylül
month-long-10 = Ekim
month-long-11 = Kasım
month-long-12 = Aralık
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = Ocak
month-genitive-2 = Şubat
month-genitive-3 = Mart
month-genitive-4 = Nisan
month-genitive-5 = Mayıs
month-genitive-6 = Haziran
month-genitive-7 = Temmuz
month-genitive-8 = Ağustos
month-genitive-9 = Eylül
month-genitive-10 = Ekim
month-genitive-11 = Kasım
month-genitive-12 = Aralık
date-release = { $day } { $month } { $year }
clock-date = { $day } { $month } { $year }
clock-date-short = { $day } { $month }
# The 12-hour clock in the reader’s bars; $time is the hour and minutes (2:41).
clock-am = { $time } ÖÖ
clock-pm = { $time } ÖS
# When something was, after a colon: “Last checked: today at 14:02”. The reader shows it
# on a line of its own too, with a capital letter.
clock-since-today = bugün saat { $time }
clock-since-yesterday = dün saat { $time }
clock-since-month-day = { $day } { $month }
clock-since-date = { $day } { $month } { $year }
# The day something was, after a colon: “Added: yesterday”.
clock-ago-today = bugün
clock-ago-yesterday = dün
clock-ago-days =
    { $count ->
       *[other] { $count } gün önce
    }

## Shared Formatting: Durations, Sizes & Domain Labels

# Lengths of time, here and to duration-hours-min. Very little room: use the shortest usual form.
duration-under-min = 1 dk’dan az
duration-min = { $minutes } dk
duration-hours = { $hours } sa
duration-hours-min = { $hours } sa { $minutes } dk
# How two things of a list are joined: “time left, pages left”. $first can be several,
# joined already. For the last two parts of a sentence there is library-list-and.
list-comma = { $first }, { $next }
# A size: “1.2 GB”.
size-gb = { $value } GB
size-mb = { $value } MB
# A series and the book’s number in it.
book-series-number = { $series } · Kitap { $number }
# How the library is grouped: names of lists, here and to browse-status.
browse-folders = Klasörler
browse-all-books = Tüm kitaplar
browse-authors = Yazarlar
browse-series = Seriler
browse-genres = Türler
browse-status = Durum
browse-count-folders =
    { $count ->
       *[other] { $count } klasör
    }
browse-count-books =
    { $count ->
       *[other] { $count } kitap
    }
browse-count-authors =
    { $count ->
       *[other] { $count } yazar
    }
browse-count-series =
    { $count ->
       *[other] { $count } seri
    }
browse-count-genres =
    { $count ->
       *[other] { $count } tür
    }
# A group of books in the library, by how far they are read, here and below.
status-reading = Okunuyor
status-not-started = Başlanmadı
status-finished = Bitti
status-gave-up = Bırakıldı
library-unknown-author = Bilinmeyen yazar
# A group of the books that have no series.
library-not-in-a-series = Serisi yok
# In place of a book’s language.
library-language-unknown = Bilinmiyor
library-language-detected = { $language } (algılandı)
# The language found in the text, and the other one the file says: “German (detected; tagged: English)”.
library-language-detected-tagged = { $language } (algılandı; etiketi: { $tagged })
language-name-af = Afrikaanca
language-name-ak = Akanca
language-name-sq = Arnavutça
language-name-am = Amharca
language-name-ar = Arapça
language-name-hy = Ermenice
language-name-az = Azerbaycanca
language-name-eu = Baskça
language-name-be = Belarusça
language-name-bn = Bengalce
language-name-bs = Boşnakça
language-name-br = Bretonca
language-name-bg = Bulgarca
language-name-my = Birmanca
language-name-ca = Katalanca
language-name-zh = Çince
language-name-hr = Hırvatça
language-name-cs = Çekçe
language-name-da = Danca
language-name-nl = Hollandaca
language-name-en = İngilizce
language-name-eo = Esperanto
language-name-et = Estonca
language-name-fo = Faroece
language-name-fi = Fince
language-name-fr = Fransızca
language-name-fy = Frizce
language-name-gl = Galiçyaca
language-name-ka = Gürcüce
language-name-de = Almanca
language-name-el = Yunanca
language-name-gu = Gujaratça
language-name-he = İbranice
language-name-hi = Hintçe
language-name-hu = Macarca
language-name-is = İzlandaca
language-name-id = Endonezce
language-name-ga = İrlandaca
language-name-it = İtalyanca
language-name-ja = Japonca
language-name-jv = Cavaca
language-name-kn = Kannadaca
language-name-kk = Kazakça
language-name-km = Kmerce
language-name-ko = Korece
language-name-ky = Kırgızca
language-name-lo = Laoca
language-name-la = Latince
language-name-lv = Letonca
language-name-lt = Litvanca
language-name-lb = Lüksemburgca
language-name-mk = Makedonca
language-name-ms = Malayca
language-name-ml = Malayalamca
language-name-mt = Maltaca
language-name-mr = Marathice
language-name-mn = Moğolca
language-name-ne = Nepalce
language-name-no = Norveççe
language-name-nb = Norveççe (Bokmål)
language-name-nn = Norveççe (Nynorsk)
language-name-oc = Oksitanca
language-name-or = Odiaca
language-name-fa = Farsça
language-name-pl = Lehçe
language-name-pt = Portekizce
language-name-pa = Pencapça
language-name-ro = Romence
language-name-ru = Rusça
language-name-gd = İskoç Gaelcesi
language-name-sr = Sırpça
language-name-sn = Şonaca
language-name-si = Sinhalaca
language-name-sk = Slovakça
language-name-sl = Slovence
language-name-es = İspanyolca
language-name-sw = Svahili
language-name-sv = İsveççe
language-name-tl = Tagalogca
language-name-tg = Tacikçe
language-name-ta = Tamilce
language-name-tt = Tatarca
language-name-te = Teluguca
language-name-th = Tayca
language-name-tr = Türkçe
language-name-tk = Türkmence
language-name-uk = Ukraynaca
language-name-ur = Urduca
language-name-uz = Özbekçe
language-name-vi = Vietnamca
language-name-cy = Galce
language-name-yi = Yidişçe
language-name-zu = Zuluca
# What books are sorted by, here and to sort-recently-added.
sort-title = Başlık
sort-author = Yazar
sort-series = Seri
sort-recently-read = Son okunan
sort-recently-added = Son eklenen
# What a part of the reader’s bars shows, here and to bar-item-battery.
bar-item-author = Yazar
bar-item-percent = Yüzde
bar-item-book-page = Kitap sayfası
bar-item-battery = Pil
reader-bar-pages-left =
    { $count ->
       *[other] { $count } sayfa kaldı
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
       *[other] { $count } sayfa kaldı
    }
# A comic zoomed into one panel of its page. $page is like "48 / 192".
reader-bar-page-panel = { $page }, panel { $number } / { $total }
# The same on a page shown in quarters.
reader-bar-page-part = { $page }, parça { $number } / { $total }
# In the bars over and under the page of a book: little room. $time is “12 min”.
reader-bar-time-left-chapter = Bölümde { $time } kaldı
reader-bar-time-left-book = Kitapta { $time } kaldı
# The styles of a highlight, all three nouns: how the passage is marked.
annotation-style-highlight = Vurgu
annotation-style-underline = Altı çizili
annotation-style-strikethrough = Üstü çizili
color-yellow = Sarı
color-orange = Turuncu
color-blue = Mavi
color-pink = Pembe
color-green = Yeşil
# How the page turns with the device, here and to auto-rotate-all: not at all, only between the two
# upright positions, only between the two sideways ones, or all four.
auto-rotate-off = Kapalı
auto-rotate-portrait = Dikey
auto-rotate-landscape = Yatay
auto-rotate-all = Tümü

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = Wi-Fi kapalı. Denetlemek için açın.
update-err-not-connected = Wi-Fi henüz bir ağa bağlanmadı.
update-err-no-connection = Wi-Fi’ye bağlanılamadı. Kayıtlı bir ağın erişim alanında olduğunu denetleyin.
update-err-timeout = Güncelleme sunucusu yanıt vermek için çok uzun sürdü.
update-err-unreachable = Güncelleme sunucusuna ulaşılamadı. Ağ çevrimiçi mi?
update-err-tls = Güvenli bağlantı kurulamadı. { $device } cihazının tarih ve saatini denetleyin.
update-err-not-found = Güncelleme sunucusunda sürüm bulunamadı.
update-err-http-status = Güncelleme sunucusunda bir sorun oluştu (hata { $code }).
update-err-too-large = Güncelleme sunucusu beklenmedik ölçüde büyük bir dosya gönderdi.
update-err-insecure = Güncelleme adresi güvenli değil (HTTPS).
update-err-fetch-other = Sürüm bilgileri indirilemedi.
update-err-no-keys = Bu sürümde yayın anahtarı yok, bu yüzden denetlenemiyor.
update-err-needs-newer = Bu sürüm daha yeni bir { -app-name } gerektiriyor. Elle kurun.
update-err-manifest = Sürüm bilgileri bozuk.
update-err-unsigned = Sürüm { -app-name } tarafından imzalanmamış, bu yüzden yok sayıldı.
update-err-stale = Sunucu, daha önce sunulandan daha eski bir sürüm verdi; yok sayıldı.
update-err-unread = Güncelleme kayıtları okunamadı. Bir dakika sonra yeniden deneyin.
# What went wrong with the last check, a sentence.
update-err-unknown = Son denetim başarısız oldu.
update-status-checking = Denetleniyor…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Denendi ({ $tried }): { $error }
update-status-error-checked = { $error } Son denetim: { $checked }.
update-status-error-tried-checked = Denendi ({ $tried }): { $error } Son denetim: { $checked }.
update-status-available = { -app-name } { $version } kullanılabilir, indirme boyutu { $size }.
update-status-available-checked = { -app-name } { $version } kullanılabilir, indirme boyutu { $size }. Denetlendi: { $checked }.
update-status-available-skipped = { -app-name } { $version } kullanılabilir, indirme boyutu { $size }. Bu sürümü atladınız.
update-status-available-skipped-checked = { -app-name } { $version } kullanılabilir, indirme boyutu { $size }. Bu sürümü atladınız. Denetlendi: { $checked }.
update-status-from-file = { -app-name } { $version }, { $device } cihazında bir dosyadan kurulmaya hazır.
update-status-from-file-blocked = { -app-name } { $version } { $device } cihazında, ama kurulması için daha fazla dosya gerekiyor.
update-status-up-to-date = Güncel. Denetlendi: { $checked }.
update-status-never-checked = Henüz denetlenmedi.
# Titles over what went wrong with an update or a download, here and to update-dl-title-cancelled.
# One line each. The sentence under each is one of update-dl-err-*.
update-dl-title-wifi-off = Wi-Fi kapalı
update-dl-title-not-connected = Wi-Fi bağlı değil
update-dl-title-no-connection = Wi-Fi’ye bağlanılamadı
update-dl-title-tls = Güvenli bağlantı kurulamadı
update-dl-title-server = Güncelleme sunucusuna ulaşılamadı
update-dl-title-verification = Güncelleme doğrulanamadı
update-dl-title-refused = Bu güncelleme kurulamıyor
update-dl-title-unread = Güncelleme kayıtları okunamadı
update-dl-title-low-battery = Pil az
update-dl-title-no-space = Yer yetersiz
update-dl-title-up-to-date = Zaten güncel
update-dl-title-newer = Daha yeni bir sürüm çıktı
update-dl-title-update-first = Önce uygulamayı güncelleyin
update-dl-title-already-installed = Zaten kurulu
update-dl-title-unavailable = Kullanılamıyor
update-dl-title-already-removed = Zaten kaldırıldı
update-dl-title-stopped = İndirme durdu
update-dl-title-save = Güncelleme kaydedilemedi
update-dl-title-cancelled = Güncelleme iptal edildi
update-dl-err-wifi-off-place = Ayarlar → Genel → Wi-Fi bölümünden Wi-Fi’yi açıp yeniden deneyin.
update-dl-err-not-connected = Wi-Fi açık ama henüz bir ağa katılmadı. Birazdan yeniden deneyin.
update-dl-err-manifest = Sürüm bilgileri bozuk olduğu için hiçbir şey indirilmedi. Daha sonra yeniden deneyin.
update-dl-err-unsigned = Sürüm { -app-name } tarafından imzalanmadığı için hiçbir şey indirilmedi.
update-dl-err-low-battery = Pil %{ $percent } seviyesinde. Güncellemek için en az %{ $min } seviyesine kadar şarj edin ya da şarj aletine takın.
update-dl-err-no-space = Güncelleme için { $device } cihazında { $size } daha yer gerekiyor. Bazı kitapları silip yeniden deneyin.
update-dl-err-disk-full = İndirme sırasında { $device } cihazının belleği doldu. Bazı kitapları silip yeniden deneyin.
update-dl-err-up-to-date = { -app-name } zaten güncel.
update-dl-err-release-changed = { -app-name } { $version } bu arada yayımlandı. Onu almak için yeniden güncelleyin.
update-dl-err-module-update-first = Bu indirme, uygulamanın en yeni sürümünü gerektiriyor. Uygulamayı güncelleyip yeniden deneyin.
update-dl-err-module-installed = Bu indirme zaten kurulu.
update-dl-err-module-unknown = Bu indirme artık sunulmuyor.
update-dl-err-not-installed = Bu indirme kurulu değil.
update-dl-err-network = İndirme kesildi. Kaldığı yerden devam etmek için yeniden deneyin.
update-dl-err-damaged = İndirilen güncelleme bozuktu, bu yüzden hiçbir şey değiştirilmedi. Daha sonra yeniden deneyin.
update-dl-err-storage = Güncelleme, { $device } cihazının belleğine kaydedilemedi.
update-dl-err-cancelled = Güncelleme iptal edildi.
update-dl-title-part-damaged = Kopyalanan bir dosya bozuk
update-dl-title-files-changed = Bir dosya değişti
update-dl-title-blocked = Dosyalar eksik
update-dl-err-part-damaged = { $file } bozuk, bu yüzden hiçbir şey değiştirilmedi. Yeniden kopyalayın.
update-dl-err-files-changed = Dosya değişti ya da kaldırıldı. { $device } cihazınıza yeniden kopyalayın.
# $files is a list of file names.
update-dl-err-blocked = Güncellemenin yanında eksik dosyalar var: { $files }. Önce bunları oraya kopyalayın.
dict-dl-err-not-found = Sözlük listesi sunucuda bulunamadı.
dict-dl-err-http-status = Sözlük sunucusunda bir sorun oluştu (hata { $code }).
dict-dl-err-unreachable = Sözlük sunucusuna ulaşılamadı. Ağ çevrimiçi mi?
dict-dl-err-catalog-newer = Sözlük listesi daha yeni bir { -app-name } gerektiriyor.
dict-dl-err-catalog-damaged = Sözlük listesi bozuk.
dict-dl-err-catalog-unsigned = Sözlük listesi { -app-name } tarafından imzalanmamış, bu yüzden yok sayıldı.
dict-dl-err-stale = Sunucu daha eski bir sözlük listesi gönderdi; yok sayıldı.
dict-dl-err-not-offered = Bu sözlük artık sunulmuyor.
dict-dl-err-update-verso = Bu sözlük, { -app-name } { $version } veya daha yeni bir sürüm gerektiriyor.
dict-dl-err-low-battery = Pil %{ $percent } seviyesinde. En az %{ $min } seviyesine kadar şarj edin ya da bir şarj aleti bağlayın.
dict-dl-err-no-space = Bunun için { $needed } boş yer gerekiyor, ama { $free } boş. Önce bazı kitapları ya da sözlükleri silin.
dict-dl-err-disk-full = Bellek doldu. Biraz yer açıp yeniden deneyin.
dict-dl-err-download = İndirme durdu. Kaldığı yerden devam etmek için yeniden deneyin.
dict-dl-err-damaged = İndirme bozuktu, bu yüzden hiçbir şey kurulmadı. Yeniden deneyin.
dict-dl-err-storage = Sözlük kaydedilemedi: { $error }
dict-dl-err-not-installed = Bu sözlük kurulu değil.
dict-dl-err-cancelled = İptal edildi.
# Why sync failed, here and to sync-err-storage. No full stop: they stand before one, or alone.
sync-err-unauthorized = Kullanıcı adı ya da parola yanlış
sync-err-forbidden = Sunucu erişimi reddetti
sync-err-too-many-requests = Sunucu meşgul
sync-err-status = Sunucu { $code } yanıtı verdi
sync-err-network = Sunucuya ulaşılamadı: { $error }
sync-err-unreadable = Sunucunun yanıtı okunamadı
sync-err-not-sync-server = Adres yanıt verdi, ama eşitleme sunucusu gibi değil: adresi denetleyin
sync-err-conflict = Başka bir cihazda daha yeni bir konum var
sync-err-not-kept = Sunucu konumu saklamadı: adresi ve kullanıcı adını denetleyin
sync-err-off = İlerleme eşitlemesi kapalı
sync-err-no-login = Sunucu girişi ayarlanmamış
sync-err-storage = Kayıtlı eşitleme durumu okunamadı
sync-addr-spaces = Adreste boşluk olamaz
sync-addr-scheme = Adresi https:// ya da http:// ile başlatın
translate-key-too-long = API anahtarı çok uzun.
translate-key-invalid = Bu bir DeepL API anahtarına benzemiyor.
# Short messages, here and to net-err-ssh-stop.
net-err-wifi-off = Wi-Fi kapatılamadı
net-err-wifi-on = Wi-Fi açılamadı
net-err-bluetooth-switch = Bluetooth değiştirilemedi
net-err-bluetooth-on = Bluetooth açılamadı
net-err-bluetooth-off = Bluetooth kapatılamadı
net-err-wifi-ssh = Wi-Fi ya da SSH değiştirilemedi
net-err-ssh-stop-wifi-on = SSH durdurulamadı. Wi-Fi açık bırakıldı.
net-err-ssh-start = SSH başlatılamadı
net-err-ssh-stop = SSH durdurulamadı
ssh-not-installed = Kurulu değil ({ $path } eksik)
ssh-no-keys = SSH anahtarı yok: { $path } dosyasına bir tane ekleyin

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = { -app-name } kapatılsın mı?
# A button: closes the app.
exit-button = Çık
exit-home-opens = { $device } cihazının kendi ana ekranı açılır.
# A button: doesn’t exit.
exit-stay = Kal
exit-ssh-on-title = SSH hâlâ açık
exit-ssh-on-message = Çıktıktan sonra da çalışır, bu yüzden diğer cihazlar bağlanmaya devam edebilir.
exit-ssh-turning-off = SSH kapatılıyor…
exit-ssh-off-and-exit = Kapat ve çık
exit-ssh-leave-on = Açık bırakıp çık
exit-ssh-off-failed = SSH kapatılamadı. Yeniden deneyin ya da açık bırakıp çıkın.
exit-dictionary-busy = Sözlük ayarları hâlâ kaydediliyor. Birazdan yeniden deneyin.
usb-connected-title = Bilgisayara bağlandı
usb-connected-message = Dosya kopyalamak için önce çıkın. { $device } yalnızca şarj oluyorsa okumaya devam edin.
# A button: closes the question.
usb-keep-reading = Okumaya devam et
sleep-refused-downloading = Güncelleme indirilirken uyku moduna geçilemez
sleep-refused-kept-awake = Uyanık tut açıkken uyku moduna geçilemez
sleep-refused-failed = { $device } uyku moduna geçirilemedi
# A short message; $name is the file’s.
report-saved = Rapor kaydedildi: { $name }
report-failed = Sorun raporu oluşturulamadı
report-saved-title = Rapor kaydedildi
# Above the address of the page to send a problem report on, which is also the QR code over it.
report-send-open = Göndermek için bunu tarayın ya da şunu açın:
# $path is the report’s file.
report-send-attach = { $path } dosyasını oraya ekleyin. Dosyayı Wi-Fi aktarımı → Dosyalar → Raporlar ile ya da USB üzerinden kopyalayın. Kitap adları çıkarıldı, ama oraya gönderilenleri herkes okuyabilir.
screenshot-in =
    { $count ->
        [one] Ekran görüntüsü { $count } saniye sonra
       *[other] Ekran görüntüsü { $count } saniye sonra
    }
screenshot-still-saving = Son ekran görüntüsü hâlâ kaydediliyor
screenshot-save-failed = Ekran görüntüsü kaydedilemedi
screenshot-saved = Ekran görüntüsü kaydedildi: { $name }
screenshot-no-space = Ekran görüntüsü için yer yetersiz
screenshot-frozen = { -app-name } yeniden başlarken kaydedilemez
toast-save-auto-rotate-failed = Otomatik döndürme kaydedilemedi
toast-save-auto-brightness-failed = Otomatik parlaklık kaydedilemedi
toast-auto-brightness-refused = Kindle otomatik parlaklığı açamadı
toast-save-dark-mode-failed = Karanlık mod kaydedilemedi
toast-save-page-animation-failed = Sayfa çevirme animasyonu kaydedilemedi
toast-save-page-buttons-failed = Sayfa düğmeleri kaydedilemedi
toast-save-page-taps-failed = Dokunma ayarı kaydedilemedi
# Taps on the page of a book were turned off.
toast-only-swipes = Artık yalnızca kaydırma. Menü için yukarı kaydırın.
toast-save-swipe-flashes-failed = Kayan yenileme ayarı kaydedilemedi
toast-save-deep-blacks-failed = Derin siyah ayarı kaydedilemedi
toast-save-orientation-failed = Yön kaydedilemedi
toast-creating-report = Sorun raporu oluşturuluyor…
toast-sync-setup-first = Önce Ayarlar’dan ilerleme eşitlemesini kurun
toast-syncing = Eşitleniyor…
# A short message after sync.
toast-synced = Eşitlendi
untested-title = Bu { $device } henüz test edilmedi
untested-message-place = { $model } henüz test edilmedi. Yanlış görünen bir şey olursa: Ayarlar → Genel → Yardım → Sorun bildir.
# A page of Settings for developers.
developer-title = Geliştirici
developer-keep-awake = Uyanık tut
developer-keep-awake-note = { $device } yeniden başlatılana kadar boşta uyku olmaz. Bu sürede güç düğmesi ve uyku kapağı çalışmaz.
developer-keep-awake-error = Uyanık tut değiştirilemedi

## Quick Settings & Rotation

# Tiles in quick settings, here and to tile-about. One or two short words under an icon.
# This one clears the screen by a flash.
tile-refresh = Yenile
tile-transfer = Wi-Fi aktarımı
# The same where the tile is narrow.
tile-transfer-short = Aktarım
tile-calibre = Calibre
tile-settings = Ayarlar
# Puts the device to sleep.
tile-sleep = Uyku
# Also a row of Settings, General: closes the app.
tile-exit = Çık
# Saves a problem report.
tile-report = Rapor
# A noun: takes a picture of the screen.
# Very little room: 10 letters fit, 12 don’t.
tile-screenshot = Yakala
# Opens the page about the device.
tile-about = Hakkında
drawer-checking = Denetleniyor…
# Switches in quick settings, here and to drawer-tile-sync. One or two short words. This one is dark mode.
drawer-tile-dark = Karanlık
# A command: opens the choice of how the page is turned.
drawer-tile-rotate = Döndür
# The page slides when it is turned.
drawer-tile-animation = Animasyon
# The two page buttons change places.
drawer-tile-swap-keys = Tuş takası
# Taps on the page of a book: they turn it and open the menu.
drawer-tile-page-taps = Dokunma
# The page slides in place of the flash that clears the screen.
drawer-tile-slide-flash = Kayan yenileme
# Pictures have deeper blacks.
drawer-tile-deep-blacks = Derin siyah
# A button: syncs the place with other devices now.
drawer-tile-sync = Eşitle
# A small button under the light: brightness is set by itself. Very short.
drawer-auto-brightness = Otomatik
# The title of the choice that Rotate opens.
drawer-rotation = Döndürme
# Ways to turn the page, here and to rotation-right-up. “Left up” means that the left side is on top.
orientation-portrait = Dikey
rotation-upside-down = Baş aşağı
rotation-left-up = Sol yukarı
rotation-right-up = Sağ yukarı
rotation-left-up-note = Sol yukarı: { $device } cihazının sol kenarı üste gelir.
rotation-auto-rotate = Otomatik dönüş
# A key of the keyboard: starts the search. One word.
keyboard-search = Ara
keyboard-languages-heading = Küre tuşundaki diller
# The page of a list: “2 of 5”.
pager-counter = { $current } / { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn’t be laid out; $error is technical.
paged-text-error = Bu metin düzenlenemedi: { $error }
# The first button of the bar on Contents and Notes, when the page’s number
# isn’t known. It is "Page 107" otherwise.
book-page-back = Geri
# The title of a book’s table of contents.
contents-title = İçindekiler
# Over the choice between contents-count-in and contents-notes-out.
contents-notes-label = Dipnotlar ve sonnotlar
contents-notes-out = Dışarıda bırak
# In place of the list.
contents-loading = İçindekiler yükleniyor…
contents-empty = Bu kitabın içindekiler tablosu yok
contents-count-in = İlerlemede say
contents-leave-out = İlerlemenin dışında bırak
contents-entry-pages =
    { $count ->
        [one] { $count } sayfa
       *[other] { $count } sayfa
    }
# How long a chapter is: "49 pages, 1 h 5 min".
contents-entry-size = { $pages }, { $time }
# Beside a footnote: goes to it in the book.
footnote-go-to-it = Nota git
footnote-empty = Bu notun metni yok.
# Labels in the panel View of a PDF or a comic, here and below. Little room.
page-view-crop = Kenar boşluklarını kırp
page-view-contrast = Kontrast
# How a PDF or comic is shown: one of the whole page ("Page"), its width, its columns,
# and for comics quarters (Grid) or panels.
page-view-show = Göster
# All of the page, its width, one column of its text, a quarter, or one panel of a comic.
page-view-page = Sayfa
page-view-width = Genişlik
page-view-columns = Sütunlar
page-view-grid = Izgara
page-view-panels = Paneller
# A switch: pages and panels go from right to left, as in manga.
page-view-direction = Sağdan sola

## Folders, Folder Choice, Dictionary Folders & KOReader Import

# The top folder: “Kindle storage”.
folder-storage = { $device } belleği
folder-add-action = Bu klasörü ekle
folder-use-instead = Bunun yerine bu klasörü kullan
folder-overridden = Kitaplık klasörleri VERSO_BOOKS ile belirlenir.
folder-library-add-note = Bu klasördeki ve alt klasörlerindeki kitaplar kitaplığınızda görünür.
folder-library-narrow-note = Kitaplığınızda { $outer } yerine yalnızca bu klasör görünür.
folder-library-already = Bu klasör zaten kitaplığınızda.
# A short message; $name is a folder.
folder-added = { $name } eklendi
folder-library-uses = Kitaplık artık { $name } klasörünü kullanıyor
folder-save-library-error = Kitaplık klasörleri kaydedilemedi
folder-open-error = Bu klasör açılamadı.
# A button: goes to the folder this one is in.
folder-up-to = Üst: { $folder }
# In place of the list.
folder-no-subfolders = Alt klasör yok
folder-choice-no-books = Bu { $device } cihazında henüz kitap yok. EPUB, PDF, FB2, MOBI, AZW3, KFX, TXT, çizgi roman ve Markdown okunabilir, ama DRM’li kitaplar okunamaz. Bilgisayardan ya da telefondan Wi-Fi ile kitap gönderin.
folder-choice-loose-cap = { $device } cihazının en üstünde, hiçbir klasörde olmayan 1.000’den fazla kitap var. { -app-name } buraya bakmaz. Bunları USB ile ya da Wi-Fi aktarımındaki Dosyalar ile bir klasöre taşıyın.
folder-choice-loose =
    { $count ->
       *[other] { $count } kitap, { $device } cihazının en üstünde ve hiçbir klasörde değil. { -app-name } buraya bakmaz. Klasöre taşımak için USB ya da Wi-Fi aktarımındaki Dosyalar’ı kullanın.
    }
# At the end of a folder’s row: how many books are in it.
folder-choice-zero-books = Kitap yok
folder-choice-cap-books = 1.000’den fazla kitap
folder-choice-books-count =
    { $count ->
       *[other] { $count } kitap
    }
folder-choice-looking = Bu { $device } cihazında kitap aranıyor…
folder-choice-inside-chosen = Seçili { $folder } klasörünün içinde
folder-choice-keep-one = En az bir klasör bırakın
dict-folder-verso-always = Bu, uygulamanın kendi sözlük klasörüdür ve her zaman dahildir.
dict-folder-already = “{ $name }” adıyla sözlük klasörlerinizde zaten var.
dict-folder-max = { -app-name } en fazla { $max } klasörde arama yapabilir. Önce birini kaldırın.
dict-folder-search-note = { -app-name } bu klasörü ve alt klasörlerini StarDict sözlükleri için tarayacak.
dict-folder-already-simple = Sözlük klasörlerinizde zaten var.
dict-folder-save-error = Sözlük klasörleri kaydedilemedi
# The title of a page: the folders with dictionaries.
dict-folders-title = Sözlük klasörleri
dict-folders-add-koreader = KOReader klasörü ekle
# A button: reads the folders once more.
dict-folders-look-again = Yeniden tara
dict-folders-add-search = Sözlük klasörü ekle
# The name of the place with the dictionaries from Get more.
dict-folders-downloads = İndirilenler
# Under a folder’s name, here and to dict-folders-always-included. $count is dict-folders-count.
dict-folders-zero = Sözlük yok
dict-folders-count =
    { $count ->
       *[other] { $count } sözlük
    }
dict-folders-not-installed = Kurulu değil
dict-folders-not-found = Bulunamadı
dict-folders-unreadable = Her şey okunamadı · { $count }
dict-folders-limit = Çok fazla dosya · { $count }
dict-folders-always-included = Her zaman dahil · { $status }
dict-folders-limit-detail = { -app-name } burada taramayı durdurdu, bu yüzden bazı sözlükler eksik olabilir.
dict-folders-verso-detail = { -app-name } kendi klasörünü her zaman tarar. StarDict sözlüklerini buraya, herhangi bir alt klasöre kopyalayın.
dict-folders-config-error = Sözlük klasörü ayarları okunamadı, bu yüzden yalnızca uygulamanın kendi klasörü taranıyor. Bir klasör eklemek bunları değiştirir. { $error }
dict-folders-note = { -app-name } bu klasörleri ve alt klasörlerini tarar. Bir klasörü kaldırmak hiçbir şeyi silmez. Ayrıntılar için bir klasöre dokunun.
# A short message; $name is a folder.
dict-folder-removed = { $name } kaldırıldı
# Bringing over what KOReader keeps about books: messages in a panel.
ko-import-read-failed = KOReader verileri okunamadı.
ko-import-failed = KOReader’dan içe aktarılamadı.
# $imported is one of ko-import-partial-* or ko-import-done-*, a sentence of its own.
ko-import-save-failed =
    { $imported }, ardından kaydedilemedi: { $error }.

    Kalanı tamamlamak için içe aktarmayı yeniden çalıştırın.
# What an import did. These have no full stop: one is added after them.
ko-import-done-none = KOReader’dan hiçbir şey içe aktarılmadı
ko-import-done-progress =
    { $count ->
       *[other] { $count } kitabın KOReader ilerlemesi içe aktarıldı
    }
ko-import-done-highlights =
    { $count ->
       *[other] { $count } kitabın KOReader vurguları içe aktarıldı
    }
ko-import-done-both =
    { $progress ->
       *[other] { $progress } kitabın ilerlemesi ve { $highlights } kitabın vurguları içe aktarıldı
    }
ko-import-partial-progress =
    { $total ->
       *[other] { $total } kitaptan { $done } tanesinin ilerlemesi içe aktarıldı
    }
ko-import-partial-highlights =
    { $highlights-total ->
       *[other] { $highlights-total } kitaptan { $highlights-done } tanesinin vurguları içe aktarıldı
    }
ko-import-partial-both = { $total } kitaptan { $done } tanesinin ilerlemesi ve { $highlights-total } kitaptan { $highlights-done } tanesinin vurguları içe aktarıldı
ko-import-empty = KOReader ilerlemesi ya da vurgusu bulunamadı.
ko-import-empty-copy = KOReader bunları her kitabın yanında tutar. Klasörlerini kitaplarla birlikte kopyalayın.
# Parts of a list, here and to ko-import-bm-count: “2 highlights, 3 notes and 1 bookmark”.
ko-import-hl-count =
    { $count ->
       *[other] { $count } vurgu
    }
ko-import-note-count =
    { $count ->
       *[other] { $count } not
    }
ko-import-bm-count =
    { $count ->
       *[other] { $count } yer imi
    }
ko-import-unreadable = { $count } kitap okunamadı: { $names }
# The same with too many to name all.
ko-import-unreadable-some =
    { $count ->
        [one] { $count } kitap okunamadı. Bunlardan bazıları: { $names }
       *[other] { $count } kitap okunamadı. Bunlardan bazıları: { $names }
    }
ko-import-note-up-to-date = İçe aktarılacak bir şey yok: hepsi zaten burada.
am-import-read-failed = Amazon okuyucusunun verileri okunamadı.
am-import-failed = Amazon okuyucusundan içe aktarılamadı.
am-import-done-none = Amazon okuyucusundan hiçbir şey içe aktarılmadı
am-import-done-progress =
    { $count ->
        [one] { $count } kitabın Amazon okuyucusu ilerlemesi içe aktarıldı
       *[other] { $count } kitabın Amazon okuyucusu ilerlemesi içe aktarıldı
    }
am-import-empty = Amazon okuyucusu ilerlemesi bulunamadı.
am-import-empty-note = Amazon okuyucusu, orada açılan her KFX, AZW3 ve MOBI kitabındaki konumu saklar. Korumalı kitapların ilerlemesi zaten görünür.
am-import-note = Yalnızca her kitaptaki konum. Vurgular ve notlar Amazon okuyucusunda kalır.

## Updates, Rollback & What’s New

update-blocked = Güncellemeleri kurmak için uygulamayı normal şekilde başlatın.
# A button: installs the update.
update-action = Güncelle
# A button: closes the question.
update-later = Sonra
# The question before an update, and the line under it for a download.
update-question-title = { -app-name } { $version } sürümüne güncellensin mi?
update-question-size = { $size } indirilecek.
update-no-notes = Bu sürüm için not yok.
update-file-parts = Ayrıca kurar: { $names }
# $files is a list of file names.
update-file-blocked = Zip’in yanında eksik dosyalar var: { $files }. Önce bunları oraya kopyalayın ya da İndirilenler’den o indirmeyi kaldırın.
# The title of a page: optional parts of the app.
downloads-title = İndirilenler
# While it works, here and to update-to-version. $name is a download’s name.
update-installing-module = { $name } kuruluyor
update-removing-module = { $name } kaldırılıyor
update-refused-title = Yeniden başlatılamadı
update-refused-body = { -app-name } okuma durumunuzu kaydedemedi, bu yüzden açık kaldı. Güncelleme indirildi ve yeniden denediğinizde kurulur.
update-preparing = Hazırlanıyor…
update-restarts-soon = { -app-name } birazdan yeniden başlayacak.
# A title: the app is being updated.
update-to-version = { $version } sürümüne güncelle
update-note-unchanged = Hiçbir şey değiştirilmedi: { -app-name } { $version } hâlâ kurulu.
go-back-title = { -app-name } { $version } sürümüne geri dönülsün mü?
# A button: goes back to the older version.
go-back-confirm = Geri dön
go-back-message = { -app-name } { $previous } sürümüyle yeniden başlar ve { $current } sürümünü bir daha önermez. Kitaplarınız, ayarlarınız ve okuma konumlarınız olduğu gibi kalır.
go-back-going = Geri dönülüyor…
# A button: keeps the newer version.
go-back-stay = { $version } sürümünde kal
# Why the new version was given up, or a download undone. “It” is the app: each stands after
# rollback-failed-*, or after rollback-module-undone.
rollback-reason-exit = Başlarken { $code } hatasıyla durdu.
rollback-reason-abort = Başlarken dahili bir hatayla durdu.
rollback-reason-signal = Başlarken çöktü (sinyal { $signal }).
rollback-reason-hang = İki dakika içinde açılamadı.
rollback-reason-interrupted = Başlarken iki kez kesildi; örneğin yeniden başlatma nedeniyle.
rollback-reason-install = Dosyaları yerine konamadı.
rollback-reason-other = Başlatıcı “{ $reason }” nedenini verdi.
rollback-download-undone = İndirme geri alındı
rollback-module-asked = İndirmelerdeki değişiklik, isteğiniz üzerine geri alındı.
rollback-module-undone = İndirmeler değiştikten sonra uygulama başlamadı, bu yüzden değişiklik geri alındı.
# After rollback-module-asked or rollback-module-undone.
rollback-still-installed = { $version } sürümü hâlâ kurulu.
# Titles of the panel after it, here and in rollback-title-version.
rollback-title-previous = Önceki sürüme dönüldü
rollback-title-version = { -app-name } { $version } sürümüne dönüldü
rollback-asked = Uygulama, isteğiniz üzerine { $version } sürümüne döndü.
# The same where its number isn’t known.
rollback-asked-previous = Uygulama, isteğiniz üzerine önceki sürüme döndü.
# After rollback-asked: “it” is the app, $version a version’s number.
rollback-wont-offer-again = { $version } sürümünü bir daha önermeyecek.

## News on Home

# A report of the crash waits to be sent.
news-crash = Uygulama kendiliğinden kapandı
news-crash-line = Bir rapor kaydedildi
# $place is a folder on the device.
news-crash-text = { $device } cihazında bir rapor var, yeri: { $place }. Göndermek için Wi-Fi ile kopyalayın.
# Under “Back to version …” on Home: why.
news-back-asked = İstek üzerine
news-back-download = Uygulama bu değişiklikle başlamadı
news-back-failed-version = { $version } sürümü başlamadı
# The same where its number isn’t known.
news-back-failed-new = Yeni sürüm başlamadı
# The first sentence about it, before one of rollback-reason-*.
rollback-failed-version = { $version } sürümü başlamadı.
# The same where its number isn’t known.
rollback-failed-new = Yeni sürüm başlamadı.
news-back-not-again = Bir daha önerilmeyecek.
news-updated = { $version } sürümüne güncellendi
news-updated-line = Yeniliklere bakın
news-untested-line = Bir şey yanlış görünürse ne yapmalı
news-update = { $version } sürümü hazır
news-update-line = Yenilikler ve güncelleme
news-update-from-file = Dosyadan

## Work That Takes a While

# A button: stops the work.
progress-stop = Durdur
update-getting = { -app-name } { $version } indiriliyor
# $done has no unit where $total has the same one: "5 of 8.4 MB".
update-downloading = { $done } / { $total }. Ardından yeniden başlar.
update-waits-for-check = Denetim bekleniyor…
update-checking = Dosyalar denetleniyor…
import-looking = Taranıyor…
import-looked =
    { $total ->
        [one] Taranan: { $done } / { $total } kitap
       *[other] Taranan: { $done } / { $total } kitap
    }
import-books-done =
    { $total ->
        [one] { $done } / { $total } kitap
       *[other] { $done } / { $total } kitap
    }
import-highlights-done =
    { $total ->
        [one] Vurgular: { $done } / { $total } kitap
       *[other] Vurgular: { $done } / { $total } kitap
    }
# Lines about what was found, here and to import-open-skipped.
import-newer-places =
    { $count ->
        [one] Konumu daha yeni olan { $count } kitap
       *[other] Konumu daha yeni olan { $count } kitap
    }
import-finished =
    { $count ->
        [one] { $count } bitmiş kitap
       *[other] { $count } bitmiş kitap
    }
import-given-up =
    { $count ->
        [one] { $count } yarım bırakılmış kitap
       *[other] { $count } yarım bırakılmış kitap
    }
import-open-skipped =
    { $count ->
        [one] { $count } kitap açık, dışarıda bırakılacak
       *[other] { $count } kitap açık, dışarıda bırakılacak
    }
import-one-way = KOReader’ın kendi dosyaları değişmez.
# A button: copies the places and highlights here.
import-bring-over = İçe aktar
# A button: closes the question.
import-not-now = Şimdi değil
# Moving, deleting or marking several books ended before all of it was done.
stopped-moved = Taşınan: { $done } / { $total }
stopped-deleted = Silinen: { $done } / { $total }
stopped-marked-finished = Bitti olarak işaretlenen: { $done } / { $total }
stopped-marked-unfinished = Bitmemiş olarak işaretlenen: { $done } / { $total }
stopped-move-one = “{ $name }” taşınamadı. Hâlâ eski yerinde.
stopped-move-two = “{ $name }” taşınamadığı için taşıma durdu. Bu öğe ve “{ $other }” hâlâ eski yerinde.
# $count is 2 or more, here and below. It counts books and folders.
stopped-move-more =
    { $count ->
        [one] “{ $name }” taşınamadığı için taşıma durdu. Bu öğe ve diğer { $count } öğe hâlâ eski yerinde.
       *[other] “{ $name }” taşınamadığı için taşıma durdu. Bu öğe ve diğer { $count } öğe hâlâ eski yerinde.
    }
# The book did move, to $folder, but its place and highlights from KOReader didn’t all.
stopped-move-without-data = “{ $name }” artık “{ $folder }” klasöründe, ama KOReader verilerinin tümü taşınamadığı için taşıma durdu.
# After stopped-move-without-data: how many weren’t moved.
stopped-move-rest =
    { $count ->
        [one] Diğer { $count } öğe hâlâ eski yerinde.
       *[other] Diğer { $count } öğe hâlâ eski yerinde.
    }
stopped-delete-one = “{ $name }” silinemedi. Hâlâ yerinde.
stopped-delete-two = “{ $name }” ve “{ $other }” silinemedi. Hâlâ yerlerinde.
stopped-delete-more =
    { $count ->
        [one] “{ $name }” ve { $count } öğe daha silinemedi. Hâlâ yerlerinde.
       *[other] “{ $name }” ve { $count } öğe daha silinemedi. Hâlâ yerlerinde.
    }
stopped-mark-one = “{ $name }” işaretlenemedi. Olduğu gibi kaldı.
stopped-mark-two = “{ $name }” işaretlenemediği için işaretleme durdu. Bu öğe ve “{ $other }” olduğu gibi kaldı.
stopped-mark-more =
    { $count ->
        [one] “{ $name }” işaretlenemediği için işaretleme durdu. Bu öğe ve diğer { $count } öğe olduğu gibi kaldı.
       *[other] “{ $name }” işaretlenemediği için işaretleme durdu. Bu öğe ve diğer { $count } öğe olduğu gibi kaldı.
    }
stopped-skipped =
    { $count ->
        [one] { $count } öğe atlandı.
       *[other] { $count } öğe atlandı.
    }
# After stopped-delete-*: a folder that couldn’t be deleted lost some of its books.
stopped-inside =
    { $count ->
        [one] İçindeki { $count } kitap silindi.
       *[other] İçindeki { $count } kitap silindi.
    }
stopped-sidecars =
    { $count ->
        [one] Silinen { $count } kitabın KOReader verileri kaldı.
       *[other] Silinen { $count } kitabın KOReader verileri kaldı.
    }

## Settings: Top-Level, Pages & Shared

settings-search-placeholder = Ayarlarda ara
# In place of the list, when a search in Settings finds nothing.
settings-no-match = Eşleşen ayar yok
# A short message over any page of Settings.
settings-save-error = Bu ayar kaydedilemedi
settings-page-about = Bu { $device } hakkında
# Names of pages in Settings, here and to settings-page-prepare: titles, and the rows that open them.
# The first five are also the tabs at the bottom, with room for one word.
settings-page-reading = Okuma
settings-page-library = Kitaplık
settings-page-help = Yardım
settings-page-gestures = Hareketler
settings-page-advanced = Gelişmiş
settings-page-dark-mode = Karanlık mod
settings-page-sleep-picture = Uyku resmi
settings-page-language = Dil
settings-page-library-folders = Klasörler
# What the page Home of the app shows.
settings-page-home = Ana sayfa
# How the covers of books look.
settings-page-covers = Kapaklar
settings-page-text = Metin
settings-page-page-layout = Sayfa düzeni
settings-page-text-files = Metin dosyaları
settings-page-interface-font = Arayüz yazı tipi
interface-font-note = Menüler ve düğmeler için; kitaplar için değil.
settings-page-sync-server = Sunucu
settings-page-catalogs = Kataloglar
# A row and a title; its value is the folder.
settings-page-catalog-folder = Kitapları şuraya kaydet
settings-page-calibre = Calibre
settings-page-calibre-folder = Kitapları şuraya gönder
settings-page-screen = Ekran
settings-page-sync = Eşitleme
settings-page-general = Genel
settings-page-highlights-marks = Vurgular ve işaretler
settings-page-tapping = Sayfaya dokunma
# A command: clears the traces of earlier pages from the screen.
settings-page-clear = Sayfayı temizle
# Which hand holds the device.
settings-page-hand = Hangi el
settings-page-wi-fi = Wi-Fi
settings-page-keyboard-languages = Klavye dilleri
settings-page-prepare = Kitapları önceden hazırla
# Titles of the five pages of Settings.
# Little room: up to 20 letters.
settings-head-reading = Okuma ayarları
settings-head-library = Kitaplık ayarları
settings-head-screen = Ekran ayarları
settings-head-sync = Eşitleme ayarları
settings-head-general = Genel ayarlar
# Rows of Settings.
settings-row-calibre = Calibre
# The sync server’s row, under the heading Keep your place the same.
settings-row-devices = Telefon ve diğer e-okuyucular
settings-row-quick-settings = Hızlı ayarlar
# The value of the row Wi-Fi transfer: where the books come from.
settings-value-transfer = Tarayıcıdan
settings-value-calibre = Bilgisayardaki Calibre’dan
settings-kw-rotation = yön, döndür, çevir, yatay, dikey, otomatik döndürme, ekran döndürme
settings-kw-hand = solak, sağ el, sol el, tek el, taraf, panel, dokunma alanları
# A row and a title.
settings-short-updates = Güncellemeler
settings-kw-display = ekran, görüntü, yön, arayüz
settings-kw-library = kitaplar, konum, klasörler, kitaplık klasörleri, klasör ekle
settings-kw-lookup = arama, tanımlar, sözlükler, çeviri, sözlükler ve çeviri, sözlük yönetimi, stardict, kelimeler
settings-kw-wifi = kablosuz, ağ, aktarım, Wi-Fi ve aktarım
settings-kw-updates = sürüm, yükseltme, güncellemeler, güncellemeler ve indirmeler
settings-kw-downloads = indirilenler, indirmeler, yazı tipleri, kelime biçimleri, kur, kaldır
settings-kw-help = destek, hata, rapor
settings-kw-gestures = dokunma, kaydırma, basılı tutma, hareketler, nasıl yapılır, menü
settings-kw-dark-mode = gece, ters çevir, karanlık, koyu, dark mode, hayalet görüntü
settings-kw-sleep-picture = ekran koruyucu, duvar kağıdı, resim, fotoğraf, görüntü, seçili, sabit, tek
settings-kw-language = dil, İngilizce, Rusça, arayüz
settings-kw-translate = deepl, google, çeviri, çevir, tercüme
settings-kw-top-drawer = kutucuklar, hızlı ayarlar, çekmece, üst çekmece
settings-kw-home = son okunanlar, istatistik, okuma istatistikleri, okumaya başla
settings-kw-covers = küçük resimler, rozetler, gerdirme, en boy oranı, kenar boşlukları, okuma, yüzde, noktalar, ilerleme çubukları, klasör önizlemeleri
settings-kw-keyboard-layouts = yazma, dil, klavye, düzen, klavye düzenleri, düzenler, ingilizce, almanca, ispanyolca, danca, norveççe, isveççe, rusça, ukraynaca, arapça, ibranice
settings-kw-text = yazı tipi, punto, boyut, kalınlık, kalın, satır aralığı, kelime aralığı, kontrast, hizalama, iki yana yaslama, paragraflar, girinti, tire ile bölme, heceleme, kitap stilleri, css, tipografi, kitabınkini yok say, kitaptan koru
settings-kw-page-layout = kenar boşlukları, çubuklar, üst çubuk, alt çubuk, üstbilgi, altbilgi, ilerleme çizgisi, bölüm işaretleri, durum çubuğu, iki sayfa, yatay, yana, metni uzat, bir satır daha sığdır
settings-kw-pages = sayfa numaraları, kitap sayfası, yayıncı, gerçek sayfalar, numaralandırma, dipnotlar, sonnotlar, notlar, sayfalar, karakterler, harfler
settings-kw-tap-zones = dokunma, sayfa çevirme, solak, yarımlar, yer imi, sağdan sola, rtl, arapça, ibranice, dokunma alanları, dokunarak çevirme, kenara dokunma, sayfaya dokunma, yalnızca kaydırma, sadece kaydırma, yanlışlıkla
settings-kw-highlights = altı çizili, üstü çizili, vurgular, renk, okuma işareti, yer imi
settings-kw-text-files = txt, düz metin, readme, lisans, küçük
settings-kw-interface-font = yazı tipi, arayüz, menüler, inter, görünüm, dil
settings-kw-server-settings = eşitleme, sunucu ayarları, bookorbit, koreader, crosspoint, sunucu, kosync, konum, ilerleme eşitlemesi, amazon, telefon, e-okuyucu
settings-kw-sync-server = eşitleme, bookorbit, koreader, crosspoint, kosync, adres, giriş, parola, ayrıntılar, başlık, üst veri
settings-kw-refresh = hayalet görüntü, parlama, yenile, e-ink, tam yenileme, kitap sayfalarının tam yenilemesi, menü ve kitaplığın tam yenilemesi
settings-kw-catalogs = opds, calibre, kitap indir
settings-kw-catalog-folder = indirmeler, kitapların gittiği yer
settings-kw-calibre = calibre, kablosuz cihaz, cihaza gönder, bilgisayar
settings-kw-calibre-folder = calibre, kitapların gittiği yer
settings-kw-about = cihaz, sistem, model, bellek, ram, depolama, cpu, işlemci, yazılım, çalışma süresi, ip, adres, ağ, izleme, sürüm

## Settings: About

# Names of facts about the device, here and below; what each is stands beside it.
about-model = Model
about-firmware = Yazılım
# How long the device has been on.
about-running-for = Çalışma süresi
about-running-under-minute = Bir dakikadan az
# Two of these stand together: “1 day 17 hours”.
about-running-minutes =
    { $count ->
        [one] { $count } dakika
       *[other] { $count } dakika
    }
about-running-hours =
    { $count ->
        [one] { $count } saat
       *[other] { $count } saat
    }
about-running-days =
    { $count ->
        [one] { $count } gün
       *[other] { $count } gün
    }
about-ip-address = IP adresi
about-not-connected = Bağlı değil
# A size: “256 MB”.
about-mib = { $value } MB
about-memory-and-storage = Bellek ve depolama
about-free-memory = Boş bellek
about-used-by-verso = Uygulamanın kullandığı
about-free-storage = Boş depolama
# Free memory or storage, of all there is.
about-free-mb = { $free } / { $total } MB
about-free-mb-est = { $free } / { $total } MB (tahmini)
about-free-gb = { $free } / { $total } GB
# How busy the processor is: with everything, and with this app.
about-cpu-everything = İşlemci, toplam
about-cpu-verso = İşlemci, bu uygulama
# A switch: the numbers follow while the page is open.
about-keep-measuring = Ölçmeye devam et
about-kw-interval = canlı, aralık, tik

## Settings: Advanced

# How letters are drawn, one of three: Best, Normal, Fast.
letters-best = En iyi
letters-normal = Normal
# A row and a title: how the letters are drawn.
advanced-letters = Harf çizimi
advanced-note = Teknik seçenekler. Bunlar olmadan da her şey iyi çalışır.
letters-fast = Hızlı
letters-best-note = f ve i gibi harfler baskıdaki gibi birleşir. Kitaplar en yavaş böyle açılır.
letters-normal-note = Neredeyse aynı görünür ve daha hızlı açılır. Emin değilseniz bu seçili kalsın.
letters-fast-note = En hızlı böyle açılır, ama harf araları eşit olmayabilir.
shaping-next-book = Bundan sonra açılan kitaplarda geçerli.
# A term of typesetting: punctuation marks stick out into the margin.
advanced-hanging = Asılı noktalama
advanced-hanging-line = Virgül ve noktalar biraz dışarı taşar; böylece metnin kenarı düz görünür.
# When books are prepared ahead, here and to advanced-prelayout-off.
advanced-prelayout-auto = Otomatik
advanced-prelayout-charging = Yalnızca şarj olurken
# Books are never prepared ahead.
advanced-prelayout-off = Kapalı
advanced-prepare-note = Sıradaki kitaplar daha hızlı açılır. Biraz pil kullanır.
advanced-kw-prelayout = pil, şarj, kitapları hazırla, önbellek, performans, arka plan ön düzeni
general-ask-exit = Çıkmadan önce sor
general-kw-exit = çık, çıkış, kapat, ayrıl
# The hand that holds the device, or the side its panels open on.
hand-left = Sol
hand-right = Sağ
hand-note = Paneller bu tarafta açılır, dokunma alanları da buna uyar.
hand-note-panels = Paneller bu tarafta açılır.
# A switch: the Kindle Store’s programs don’t run while the app does.
advanced-kindle-store = Kindle Mağazası’nı durdur
advanced-kindle-store-line = Biraz bellek boşaltır. Mağaza, uygulamadan çıkınca yeniden çalışır.
# A heading over options for developers.
advanced-developer = Geliştirici
advanced-kw-shaping = ligatür, yazılar, yazı tipleri, freetype, harfbuzz, metin şekillendirme, harfler, birleşik harfler
advanced-kw-hanging = tipografi, kenar boşluğu
advanced-kw-confirm-exit = kapat, çık, ssh, çıkmadan önce onayla
advanced-kw-kindle-store = bellek, ram, amazon, depolanan, hizmetler
advanced-kw-developer = hata ayıklama

## Settings: Dark Mode & Display & Interface

# How much the screen flashes, between dark-fewer and dark-cleaner. An adjective.
dark-preset-balanced = Dengeli
dark-use = Karanlık modu kullan
# The value of the row Dark mode.
dark-mode-on = Açık
dark-mode-off = Kapalı
# Over the tiles dark-refresh-as-light, 6, 12, 24 and dark-refresh-never.
dark-clear-label = Sayfa kaç sayfada bir temizlensin
# A tile under dark-clear-label.
dark-refresh-as-light = Açık moddaki gibi
# A choice under dark-clear-label: the page is never cleared.
dark-refresh-never = Hiçbir zaman
dark-chapter-flash-search = Karanlık modda bölüm başlarında parla
dark-pictures = Resimler ve kapaklar
# Pages, lists or pictures that flash: the least often, and with the cleanest page.
dark-fewer = Daha az
dark-cleaner = Daha temiz
dark-flashes = Karanlık modda parlama
dark-flashes-note = “Daha az” daha çok gölge bırakır. “Daha temiz” daha sık parlar.
dark-kw-flashes = karanlık mod ön ayarı
dark-clear-search = Karanlık modda sayfayı temizle
# What flashes when a page has a picture, here and to dark-pictures-screen.
dark-only-picture = Yalnızca resim
dark-chapter-tile = Bölüm başlarında parla
dark-pictures-no-flash = Parlama yok
dark-pictures-screen = Tüm ekran
dark-pictures-search = Karanlık modda resimler ve kapaklar
dark-kw-use = gece
dark-kw-refresh = hayalet görüntü, parlama, karanlık modda tam yenileme
dark-kw-pictures = parlama, görseller
# A label: how the page is turned.
display-orientation = Yön
display-auto-rotate-note = Dikey ve Yatay bu biçimi korur ve yalnızca baş aşağı döner.
display-refresh-every-page = Her sayfa
refresh-fast-turns = Hızlı sayfa çevirme
refresh-clear-note = E-ink ekranda önceki sayfaların soluk gölgeleri kalabilir. Kısa bir parlama bunları giderir.
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never.
refresh-books-label = Kitaplarda, kaç sayfada bir
refresh-books-search = Kitaplarda sayfayı temizle
# Over tiles with the numbers 1, 3, 6 and 12, and refresh-never; so is refresh-books-label.
refresh-lists-label = Listelerde ve menülerde, kaç sayfada bir
refresh-lists-search = Listelerde ve menülerde sayfayı temizle
# A choice: the page is never cleared by a flash. Also the value of the row Clear the page.
refresh-never = Hiçbir zaman
refresh-swipe-tile = Parlama yerine kaydır (deneysel)
refresh-swipe-search = Parlama yerine kaydır
refresh-every-pages =
    { $count ->
        [one] Her sayfa
       *[other] { $count } sayfada bir
    }
refresh-kw-swipe-flashes = parlama yerine kaydırma, kayan yenileme, animasyon, parlama, hayalet görüntü, gölge, tam yenileme
refresh-kw-fast-turns = hız, hızlı, çevirme, yavaş, hayalet görüntü, gölge, parlama
display-page-animation = Sayfa çevirme animasyonu
display-page-animation-note = Yeni sayfa kayarak gelir.
advanced-sharper = Daha keskin harfler
advanced-sharper-note = Bazı yazı tiplerini netleştirir, bazılarını bozar.
display-kw-hinting = keskin, net, piksel, ızgara, glif, hinting, yazı tipinin kendi hinting’i
display-kw-orientation = döndür, yatay, dikey
display-kw-auto-rotate = sensör, yön, dikey, yatay, kilitle
display-kw-flash = hayalet görüntü, parlama, tam yenileme, kitap sayfaları, menüler
display-kw-animation = animasyon, kaydırma, sayfa çevirme
interface-font-not-found = { $font } bulunamadı, Inter kullanılıyor
interface-deep-blacks = Resimlerde daha derin siyah
interface-deep-blacks-note = Kapaklar ve resimler daha az gri görünür.
interface-kw-deep-blacks = kontrast, koyu, gri, soluk, solgun, derin siyah, kapaklar, çizgi roman, manga, resimler, görseller
keyboard-kw-layout = klavye, düzen, dil
keyboard-languages-note = Birkaçı birden açık olabilir. Küre tuşu aralarında geçiş yapar.

## Settings: Quick Settings, Help, Library, Lookup & Text Files

drawer-tiles-count =
    { $count ->
       *[other] { $count } kutucuk
    }
# The page where the tiles of quick settings are chosen. “It” is a tile.
drawer-edit-tap = Açıklaması için kutucuğa dokunun.
drawer-edit-drag = Taşımak için sürükleyin.
# Not on this page, but in the panel itself.
drawer-edit-hold-there = Hızlı ayarlarda kutucuk basılı tutulunca ayarları açılır.
# Two buttons under the name of a tile: into quick settings, and out of it.
drawer-edit-put-in = Ekle
drawer-edit-take-out = Çıkar
# In the place of these buttons, for the tile that can’t be taken out.
drawer-edit-stays = Hep panelde
drawer-edit-full = En fazla 12 olabilir. Önce birini çıkarın.
# A heading over the tiles that aren’t in quick settings.
drawer-edit-out = Panelde olmayanlar
# What each tile does, under its name, here and to drawer-about-swap-keys. At most two short lines.
drawer-about-wifi = Wi-Fi’yi açar ve kapatır.
drawer-about-bluetooth = Bluetooth’u açar ve kapatır. Cihazlar { $device } ayarlarında eşleştirilir.
drawer-about-dark = Siyah üzerine beyaz metin. Kapaklar ve resimler olduğu gibi kalır.
drawer-about-rotate = Ekranı yana ya da baş aşağı döndürür.
drawer-about-refresh = Ekran bir kez parlar ve gölgeler gider.
drawer-about-transfer = Telefondan ya da bilgisayardan Wi-Fi ile kitap gönderin.
# The tile is “Page taps”: while it is off, tapping the page of a book does nothing.
drawer-about-page-taps = Kapalı: sayfada yalnızca kaydırma çalışır.
drawer-about-exit = Normal { $device } ekranlarına döner.
drawer-about-settings = Tüm ayarları açar.
drawer-about-sleep = Güç düğmesi gibi, { $device } cihazını uyutur.
# The place in the book goes to the reader’s other devices.
drawer-about-sync = Geçerli sayfayı diğer cihazlara hemen gönderir.
drawer-about-calibre = Bilgisayardaki Calibre’a bağlanır.
# When the page is turned.
drawer-about-animation = Yeni sayfa kayarak gelir.
# When the screen is cleared.
drawer-about-slide-flash = Parlama yerine sayfayı kaydırır. Deneysel.
drawer-about-deep-blacks = Kapakları ve resimleri daha az gri gösterir.
drawer-about-screenshot = 5 saniye sonra ekranın resmini kaydeder.
drawer-about-report = Sorun raporunu { $device } cihazına kaydeder. Hiçbir şey göndermez.
# The model of the device.
drawer-about-about = Modeli, belleği ve boş alanı gösterir.
drawer-about-ssh = Meraklısına: { $device } cihazını bilgisayardan yönetin.
# The buttons beside the screen that turn the page.
drawer-about-swap-keys = İki sayfa düğmesi yer değiştirir.
help-report = Sorun bildir
help-report-sends = Rapor kaydeder ve nereye gönderileceğini gösterir
help-creating-report = Rapor oluşturuluyor…
# Opens the user guide.
help-open-guide = Kullanım kılavuzu
help-guide-unread = Kullanım kılavuzu okunamıyor. Uygulamayı yeniden kurmak onu geri getirir.
help-kw-guide = kılavuz, el kitabı, talimatlar
help-run-setup = Kurulumu yeniden çalıştır
help-setup-about = Hangi el, sayfa çevirme ve kitaplar
help-gestures-line = Kitapta parmakla neler yapılır
help-kw-setup = ilk kurulum, hoş geldiniz
help-kw-report = sorun raporu oluştur, sorun bildir, hata, günlük, geri bildirim, destek
# How a folder looks: a stack of covers, or an icon of a folder.
library-preview-stack = Yığın
library-preview-icon = Simge
library-folders-about = Bunların alt klasörlerindeki kitaplar da bulunur. Bir klasörü kapatmak kitaplarını gizler ve içlerindeki konumu korur.
# $books is how many there are, e.g. "31 books".
library-folders-hidden = { $books }, gizli
# Where a folder is: $books as above, or dict-folders-not-found.
library-folders-place = { $books }, yeri: { $place }
# KOReader’s own folder: $books as above, or library-folders-hidden or library-folders-place.
library-folders-koreader = KOReader’ın klasörü, { $books }
library-amazon-books = Amazon kitapları
library-amazon-books-line = Kindle Mağazası’ndan. Amazon okuyucusunda açılır
library-amazon-opening = Amazon okuyucusunda açılıyor…
library-amazon-failed = Amazon okuyucusu kitabı açmadı.
library-amazon-restart = Amazon kitaplarını açmak için uygulamadan çıkıp yeniden başlatın.
# A switch: shows books that only the store’s own reader opens.
library-store-books = Mağaza kitapları
library-store-books-folder = Mağaza kitapları
library-store-books-note =
    { $count ->
       *[other] { $count } DRM korumalı kitap gizli.
    }
# After a comma in the value of the row Covers, here and in library-covers-formats:
# “Stacks, series numbers, formats”.
library-covers-series = seri numaraları
library-covers-formats = biçimler
# A row and a title.
library-koreader-import = KOReader içe aktarma
library-amazon-import = Amazon okuyucusundan içe aktarma
library-kw-amazon-books = kindle mağazası, satın alınan, kindle unlimited, ödünç, drm, korumalı, amazon
library-text-files-line = .txt kitapları gösterir. Çok küçük dosyalar ve README gibi notlar gizli kalır.
library-kw-store-books = kobo, kepub, drm, korumalı, gizli
library-kw-koreader = ilerleme, konumlar, koreader, içe aktarma, vurgular, amazon
library-kw-amazon-import = ilerleme, konumlar, kindle, amazon, içe aktarma
library-reset-stats = Okuma istatistiklerini sıfırla
library-reset-stats-title = Tüm okuma istatistikleri sıfırlansın mı?
library-reset-stats-message = Her kitabın okuma süresi, sayfaları ve oturumları; serileriniz ve takviminizle birlikte silinecek. Bitirme tarihleriniz ve günlük hedefiniz kalır. Bu geri alınamaz.
library-kw-reset-stats = istatistik, okuma süresi, seriler, temizle, sil, baştan başla, okuma istatistiklerini sıfırla
# The heading over Wi-Fi transfer, calibre and Catalogs.
library-add-books = Kitap ekle
# The value of the row Catalogs: there are none.
catalog-none = Yok
catalog-count =
    { $count ->
       *[other] { $count } katalog
    }
# A button and a title.
catalog-add = Katalog ekle
catalog-none-note = Katalog, internetteki ya da evdeki bir kitaplıktır. Kitaplarını indirmek için bir tane ekleyin.
# A row; its value is a folder.
catalog-save-to = Kitapları şuraya kaydet
# A choice under Save books to: the folder that has the most books.
catalog-folder-default = En çok kitap olan klasör
# The same as a value, with less room.
catalog-folder-default-row = En çok kitabı olan klasör
# The value when no folder has books yet.
catalog-folder-auto = Yerleşik varsayılan
# What kind of catalog it is: a row; its value is Calibre, Kavita, Other and so on.
catalog-kind = Tür
# A catalog of another kind.
catalog-preset-other = Diğer
catalog-name = Ad
catalog-name-and-password = Ad ve parola
# The value of Name and password: the catalog needs none.
catalog-login-none = Yok
# Under the name of a catalog whose address isn’t typed yet.
catalog-no-address = Henüz adres yok
catalog-address = Adres
catalog-username = Kullanıcı adı
catalog-password = Parola
# In the empty field, when a password is saved.
catalog-password-keep = Kayıtlı parolayı korumak için boş bırakın
catalog-test-connection = Bağlantıyı sına
# The value of "Test the connection".
catalog-test-checking = Denetleniyor…
# What the test found: the catalog answers.
catalog-test-works = Çalışıyor
catalog-test-wifi-off = Wi-Fi kapalı. Açıp yeniden deneyin.
catalog-test-login = Kullanıcı adı ya da parola yanlış
catalog-test-forbidden = Sunucu bu kataloğu reddetti
catalog-test-not-a-catalog = Bu adres bir OPDS kataloğu değil
# { $host } is the address without the rest of it: "192.168.1.20:8083".
catalog-no-answer = Katalog yanıt vermedi
catalog-no-answer-home = { $host }. Bilgisayarın açık ve aynı Wi-Fi ağında olduğunu denetleyin.
catalog-no-answer-web = { $host }. Bu ağın internet erişimi olmayabilir.
catalog-check-login = { $host }. Girişi Ayarlar → Kitaplık → Kataloglar bölümünde denetleyin.
catalog-test-unreachable = Bu adresteki sunucuya ulaşılamadı.
# In place of a name or an address that isn’t typed yet.
catalog-not-set = Ayarlanmadı
# A button: takes the catalog off the list.
catalog-remove = Kaldır
catalog-remove-title = Katalog kaldırılsın mı?
catalog-remove-message = “{ $name }” kaldırılsın mı? İndirilen kitaplar kitaplıkta kalır. Bu geri alınamaz.
catalog-save-failed = Katalog kaydedilemedi
catalog-not-encrypted = Bu katalog şifrelenmemiş: ağdaki başkaları parolayı okuyabilir.
catalog-kw-open = opds, calibre, çevrimiçi kitaplar, kitap indir
catalog-kw-add = yeni katalog, opds
catalog-kw-save-to = indirmeler klasörü, kitapların gittiği yer
catalog-kw-preset = calibre, calibre-web, cops, kavita, komga, gutenberg, standard ebooks, tür
catalog-kw-name = katalog adı
catalog-kw-address = opds url, sunucu adresi
catalog-kw-login = kullanıcı adı, parola
catalog-kw-test = bağlantıyı denetle
catalog-kw-remove = kataloğu sil
# The page that lists the catalogs: opens the page in Settings that adds one.
catalogs-add = Katalog ekle
# In place of the catalog’s list.
catalog-loading = Yükleniyor…
# On the button that opens the search, and in its empty field. { $name } is the catalog’s name.
catalog-search-in = { $name } içinde ara
# The title of the page with what a search found.
catalog-search-for = “{ $words }”
catalog-truncated = İlk { $limit } kayıt gösteriliyor; liste sunucuda devam ediyor
catalog-search-failed = Bu katalogda arama yapılamadı
# Buttons on a book’s page: downloads the book, or its first chapters.
catalog-download = İndir
catalog-sample = Örnek
catalog-other-files = Diğer dosyalar
# Stops the download of a book.
catalog-book-stop = Durdur
# What a catalog says about a book: each stands before its value.
catalog-about-series = Seri
catalog-about-language = Dil
catalog-about-subject = Konu
# The formats of a book: "EPUB, Kindle".
catalog-about-files = Dosyalar
# Under a file’s format, before its size.
catalog-file-best = Okumak için en iyisi
# Little room: not longer than the English.
catalog-file-amazon = Amazon okuyucusunda da
catalog-file-sample = İlk bölümler
catalog-file-sample-line = Örnek, { $format }
catalog-not-available = Burada okunamaz
catalog-book-gone = Bu kitap artık kitaplıkta değil
# How far a book is, at the end of its row and on its page.
catalog-row-in-library = Kitaplıkta
catalog-row-downloading = İndiriliyor, %{ $percent }
# The download failed.
catalog-row-failed = Başarısız
# The download hasn’t started.
catalog-state-waiting = Bekleniyor
catalog-state-finishing = Tamamlanıyor…
catalog-sheet-error = { $error }
catalog-err-login = Kullanıcı adı ya da parola yanlış
catalog-err-wifi-off = Bu kitabı indirmek için Wi-Fi’yi açın
catalog-err-not-connected = Wi-Fi’ye bağlanılıyor…
catalog-err-no-connection = Wi-Fi’ye bağlanılamadı
catalog-err-unreachable = Kataloğa ulaşılamadı
catalog-err-timeout = Katalog yanıt vermek için çok uzun sürdü
catalog-err-busy = Katalog meşgul. Daha sonra yeniden deneyin
catalog-err-status = Sunucu { $code } yanıtı verdi
catalog-err-forbidden = Sunucu bu indirmeyi reddetti
catalog-err-not-found = Bu kitap artık katalogda yok
catalog-err-too-large = Bu kitap indirilemeyecek kadar büyük
catalog-err-space = { $device } cihazında yer yetersiz
catalog-err-live-edited = Canlı veriler değişti. Yeniden indirmeyi deneyin
catalog-err-unsupported = { -app-name } bu biçimi okuyamaz
catalog-err-unknown-catalog = Bu katalog artık kayıtlı değil
catalog-err-disk = Kitap kaydedilemedi
catalog-web-invalid = Adı, adresi ve girişi denetleyip yeniden deneyin.
catalog-web-not-found = Bu katalog artık kayıtlı değil
catalog-web-save-failed = Katalog kaydedilemedi.
# In the value of the row Home, here and in home-value-stats: “Recent books, stats”.
home-recent-books-summary = son kitaplar
# The value when Home shows only the open book.
home-current-only = Yalnızca açık kitap
home-recent-books = Son kitaplar
home-kw-recent = okumaya başla, raf, kapaklar
home-kw-stats = istatistik, süre, seri, kart, okuma istatistikleri
home-kw-goal = hedef, dakika, sayfa, üst üste gün, seri, günlük hedef
home-value-stats = istatistik
# A heading and a switch: how long was read today.
home-today = Bugünkü okuma
home-today-search = Ana sayfada bugünkü okuma
# $goal is “45 min”, “50 pages” or stats-goal-off.
home-goal-tile = Günlük hedef: { $goal }
# A button: deletes the statistics.
home-reset-stats = İstatistikleri sıfırla
home-reset-stats-note = Tüm okuma süresini ve serileri siler. Önce sorar.
covers-folder-previews = Klasör önizlemeleri
covers-stretch = Kapakları doldurmak için gerdir
covers-series-badges = Kapaklardaki seri numaraları
covers-kw-previews = küçük resimler
covers-kw-stretch = en boy oranı, kenar boşlukları, kenarlıklar, sığdırma
covers-kw-series = rozetler
covers-format-tags = Kitaplardaki biçimler
covers-kw-formats = pdf, epub, cbz, fb2, dosya türü, uzantı, rozetler
# What folders look like, in the value of the row Covers: as stacks of covers, as the cover of the
# book read last, or as icons.
covers-value-stacks = Yığın
covers-value-latest = Son okunan
covers-value-icons = Simge
# A heading over the choice library-preview-stack, covers-last-read, library-preview-icon.
covers-folders = Klasör görünümü
# Its cover stands for the folder.
covers-last-read = Son okunan kitap
# A heading over what is shown on a cover.
covers-on = Kapaklarda
# A switch: each book of a series shows its number on the cover.
covers-series = Seriler
# A switch: the kind of file, such as PDF.
covers-format = Biçim
covers-format-note = Kapakta PDF ya da FB2 gibi küçük bir etiket.
# A switch: covers are stretched to the same shape.
covers-stretch-tile = Gerdirip doldur
# A heading: how far a book is read, under its cover.
covers-progress = İlerleme
# A solid line, or dots.
covers-bar-line = Çizgi
covers-bar-dots = Noktalar
# A switch: the line is longer for longer books.
covers-bar-longer = Uzun kitaplarda daha uzun
progress-style-search = İlerleme çubuğu stili
progress-length = Çubuk uzunluğu kitap uzunluğunu izler
progress-kw-style = okuma, yüzde, noktalar, stil
progress-kw-length = boyut, sayfalar, uzunluğa göre
# A button and a title.
folders-add = Klasör ekle
# A button and a title: dictionaries to download.
lookup-get-dictionaries = Sözlük indir

## Settings: Reading, Page Layout, Text, Tapping the page, Highlights

# Which bars a page has, here and to page-layout-none: the value of the row Page layout.
page-layout-top-bottom = Üst ve alt çubuklar
page-layout-top = Üst çubuk
page-layout-bottom = Alt çubuk
page-layout-progress-only = Yalnızca ilerleme çizgisi
page-layout-none = Çubuk yok
# Over two pictures of a page: a strip at its side or its left half turns back.
zones-back = Önceki sayfa için dokunma
zones-side = Dar şerit
zones-half = Yarım sayfa
zones-swipes-note = Kaydırma her zaman çalışır.
# Under the choice Off of Tapping the page.
zones-off-note = Yalnızca kaydırma çalışır. Yana kaydırmak sayfayı çevirir, yukarı kaydırmak menüyü, aşağı kaydırmak hızlı ayarları açar. Bağlantılar yine dokunuşla açılır.
zones-kw-label = dokunma, sayfa çevirme, solak
zones-kw-corner = yer imini kaldır, yer imi, sağ üst köşeye dokun
zones-kw-word-mark = okuma işareti, çift dokunma, nerede kaldım, kelimeye çift dokunma, yeri işaretle, kaldığım yer
zones-kw-rtl = rtl, arapça, ibranice, sağdan sola, yön, sağdan sola kitaplarda sayfa çevirmeyi ters çevir
# What a tap there does, written on a picture of a page. One short word.
tap-zone-back = Geri
tap-zone-menu = Menü
# A choice: numbers count screens, or the pages of the printed book.
pages-screen = Ekran sayfaları
pages-book = Kitap sayfaları
pages-numbers = Sayfa numaraları
# Under the choice between pages-screen and pages-book. Layout is the page
# reader-menu-layout.
pages-numbers-note = İçindekiler, Notlar ve Ara için. Sayfanın altındaki numara Düzen bölümünde ayarlanır.
pages-notes-out-search = Notları ilerlemede sayma
pages-notes-skip-search = Sayfa çevirirken notları atla
# How many letters make one page.
pages-letters = Sayfa başına harf
pages-letters-label = Kitapta sayfa numarası yoksa
pages-notes-label = Kitabın sonundaki notlar
pages-notes-out = İlerlemede sayma
pages-notes-skip = Sayfa çevirirken atla
pages-kw-chars = oluşturulan, karakterler, kitap sayfası, kararlı sayfalar, sayfa başına karakter
pages-kw-hide-notes = dipnotlar, sonnotlar, gizli, doğrusal olmayan, yüzde
pages-kw-skip-hidden = dipnotlar, sonnotlar, notlar, doğrusal olmayan, sayfa çevirme
reading-swap-buttons = Sayfa düğmelerini değiştir
reading-swap-buttons-note = Her düğme ters yönde çalışır.
reading-double-tap = Sayfa çevirmek için çift dokunun
reading-double-tap-note = Cihazın arkasına ya da kenarına çift dokunarak sonraki sayfaya geçin.
# The heading over Tapping the page, Fast page turns and so on.
reading-turning-pages = Sayfa çevirme
# Taps on the page turn it: a tile, and the value of the row Tapping the page.
tap-turns-on = Açık
# They do nothing.
tap-turns-off = Kapalı
reading-fast-turns-line = Hızlı çevirirken sayfalar kaba görünür, sonra netleşir.
reading-rtl-turns = Sağdan sola kitaplar ters yönde çevrilir
reading-koreader = KOReader ilerlemesini denetle
reading-kw-swap = ters, tuşlar
reading-kw-double-tap = dokunma, geri, çerçeve, hareket, sonraki sayfa
reading-kw-koreader = eşitleme, konum, koreader, ilerleme eşitlemesi, denetle
highlights-kw-style = altı çizili, üstü çizili
highlights-kw-colour = renk
# A heading over the style and the colour of new highlights.
highlights-new = Yeni vurgular
# The style that looks like a highlighter pen; the others are Underline and Strike.
highlights-mark = Vurgu
highlights-style-search = Yeni vurguların stili
highlights-colour-search = Yeni vurguların rengi
# A heading over the marks a tap makes.
highlights-marks = İşaretler
highlights-reading-mark = Kelimeye çift dokununca yeri işaretle
highlights-corner = Üst köşeye dokununca yer imi ekle
text-value = { $font }, { $size } pt
text-sample-1 = Deniz erken ışığın altında düz ve solgun uzanıyordu; liman duvarının üstünde tek sıra halinde martılar yavaşça dönüyordu.
text-sample-2 = Mektubu iki kez katlayıp sayfaların arasına koydu ve sis dağılmadan uçurum yolunda yürümeye başladı.

## Settings: Sleep Screen

# What the screen shows while the device sleeps, here and in sleep-show-pictures.
sleep-show-book-cover = Kitap kapağı
sleep-show-pictures = Resimler
# Pictures come one after another, by their names.
sleep-order-in-order = Sırayla
# A tile and a value: the cover fills the screen, and its edges are cut off.
sleep-fit-fill = Doldur
# The same for a picture.
sleep-picture-fill = Doldur
# What shows behind a picture that doesn’t fill the screen, here and in sleep-bg-black and sleep-bg-page.
sleep-bg-white = Beyaz
sleep-bg-black = Siyah
sleep-subfolders-note = verso/sleep klasörünün alt klasörlerindeki resimler kullanılmaz.
# A row and a title: what the screen shows while the device sleeps.
sleep-show = Göster
sleep-show-search = Uyku ekranında gösterilenler
# A heading in Settings, Screen.
sleep-heading = Uyurken
# A row and a title: how a book’s cover shows while the device sleeps.
sleep-cover = Kapak
sleep-cover-search = Uyku kapağı
sleep-pictures-search = Uyku resimleri
# While a book is open its cover shows, and elsewhere the pictures.
sleep-show-cover-else-pictures = Kitapta kapak, değilse resimler
# A tile and a value: all of the cover shows.
sleep-size-whole = Tamamı
# The same for a picture.
sleep-picture-whole = Tamamı
# What is beside a cover that doesn’t fill the screen.
sleep-sides-black = Siyah kenar
sleep-sides-white = Beyaz kenar
# The value of the row Cover: all of the cover shows, and what stays free beside it is black.
sleep-cover-value-black = Tamamı, siyah kenar
sleep-cover-value-white = Tamamı, beyaz kenar
# A heading over sleep-order-shuffled and sleep-order-in-order: how the pictures come.
sleep-order-label = Sıralama
# In random order.
sleep-order-shuffled = Karışık
# A tile that opens the choice of one picture.
sleep-always-one = Hep aynı resim
# A heading over sleep-size-whole and sleep-fit-fill.
sleep-size-label = Boyut
sleep-behind-label = Resmin arkası
# Behind a picture stays the page that showed before.
sleep-bg-page = Sayfa
# Nothing is known of the folder while only the book cover shows.
sleep-pictures-where = Resimleri USB ya da Wi-Fi aktarımıyla verso/sleep klasörüne koyun.
sleep-pictures-count =
    { $ready ->
        [0] Henüz resim yok, bu yüzden kitap kapağı gösteriliyor. PNG ya da JPEG dosyalarını USB ya da Wi-Fi aktarımıyla verso/sleep klasörüne koyun.
        [one] { $ready } resim. Daha fazlasını USB ya da Wi-Fi aktarımıyla verso/sleep klasörüne koyun.
       *[other] { $ready } resim. Daha fazlasını USB ya da Wi-Fi aktarımıyla verso/sleep klasörüne koyun.
    }
sleep-pictures-count-skipped =
    { $ready ->
        [0] Henüz resim yok, bu yüzden kitap kapağı gösteriliyor. Atlanan: { $skipped }. PNG ya da JPEG dosyalarını USB ya da Wi-Fi aktarımıyla verso/sleep klasörüne koyun.
        [one] { $ready } resim. Atlanan: { $skipped }. Daha fazlasını USB ya da Wi-Fi aktarımıyla verso/sleep klasörüne koyun.
       *[other] { $ready } resim. Atlanan: { $skipped }. Daha fazlasını USB ya da Wi-Fi aktarımıyla verso/sleep klasörüne koyun.
    }
sleep-kw-cover = uyku ekranı, ekran koruyucu, duvar kağıdı, kapak, doldur, kırp, çubuklar, kenarlar, beyaz, siyah
sleep-kw-pictures = uyku ekranı, ekran koruyucu, duvar kağıdı, fotoğraf, görüntü, resim, karıştır, rastgele, sıra, seçili, sabit, tek, sığdır, arka plan, saydam
sleep-cover-fill-search = Uyku kapağı ekranı doldursun
sleep-cover-background-search = Uyku kapağı arka planı
sleep-order-search = Uyku resmi sırası
# A row: the one picture that shows.
sleep-picture = Resim
sleep-fit-search = Uyku resmi sığdırma
sleep-background-search = Uyku resmi arka planı
sleep-kw-show = uyku ekranı, ekran koruyucu, duvar kağıdı, kapak, resimler
sleep-kw-cover-fill = ekran koruyucu, kırp, yakınlaştır, ölçek, çubuklar, sığdır
sleep-kw-cover-background = ekran koruyucu, beyaz, siyah, çubuklar
sleep-kw-order = ekran koruyucu, karıştır, rastgele, tek, sabit, bir
sleep-kw-fit = ekran koruyucu, kırp, ölçek
sleep-kw-background = ekran koruyucu, saydam, kaplama, beyaz, siyah

## The line under the cover while it sleeps

# $time is “31 min” or “7 h 30 min”, with a “~” before it while it is a guess.
# Where the line has no room, “7 h 30 min left” alone shows (home-time-left).
sleep-line-chapter-time = Bu bölümde { $time } kaldı
sleep-line-book-time = Kitapta { $time } kaldı
# $number is $count as it is shown: “1,204”.
sleep-line-chapter-pages =
    { $count ->
        [0] Bu bölümün son sayfası
        [one] Bu bölümde { $number } sayfa kaldı
       *[other] Bu bölümde { $number } sayfa kaldı
    }
sleep-line-book-pages =
    { $count ->
        [0] Kitabın son sayfası
        [one] Kitapta { $number } sayfa kaldı
       *[other] Kitapta { $number } sayfa kaldı
    }
# The same where the line has no room for what the pages are of.
sleep-line-pages =
    { $count ->
        [0] Son sayfa
        [one] { $number } sayfa kaldı
       *[other] { $number } sayfa kaldı
    }
# A row and a title: a line of text about the book.
sleep-line = Kapağın altındaki satır
sleep-line-show = Göster
sleep-line-show-search = Kapağın altındaki satırı göster
# The value of the row Line under the cover: there is no line.
sleep-line-off = Kapalı
# Headings over what the line can say, about the chapter and about the book.
sleep-line-chapter = Bu bölümde
sleep-line-book = Kitapta
# A heading over the next three: a line that shows how far the book or the chapter is read.
sleep-line-progress = İlerleme çizgisi
# Tiles: what the line says, here and to sleep-line-percent.
sleep-line-time-left = Kalan süre
sleep-line-pages-left = Kalan sayfa
sleep-line-title = Başlık
sleep-line-percent = Yüzde
# Tiles under Progress line: there is none, or it is the chapter’s or the book’s.
sleep-line-progress-none = Yok
sleep-line-progress-chapter = Bölüm
sleep-line-progress-book = Kitap
# The value on the settings row, joined with commas: “Time left, progress”.
sleep-line-summary-time = kalan süre
sleep-line-summary-pages = kalan sayfa
sleep-line-summary-title = başlık
sleep-line-summary-percent = yüzde
sleep-line-summary-progress = ilerleme
# The line under the cover of a finished book.
sleep-line-finished = Bitti
sleep-kw-line = uyku, uyku ekranı, ekran koruyucu, ilerleme, çubuk, kalan süre, dakika, yüzde, sayfalar, bölüm, başlık

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-note-google-with-key = Google Çeviri etkin. Kayıtlı DeepL { $tier } anahtarınız, geri dönerseniz saklanır.
translate-note-deepl-with-key = Kayıtlı DeepL { $tier } API anahtarınız kullanılıyor. DeepL’in desteklemediği diller Google Çeviri’ye döner.
# A row and a title; its value is Google or DeepL.
translate-title-with = Çeviri hizmeti
translate-note-key = Google hemen çalışır. DeepL için web sitesinden alınan ücretsiz bir anahtar gerekir.
# Buttons, here and to translate-send-key. The key is a password for the service.
translate-type-the-key = Anahtarı yaz
translate-change-the-key = Anahtarı değiştir
translate-remove-the-key = Anahtarı kaldır
translate-send-key = Wi-Fi ile gönder
translate-send-key-search = DeepL anahtarını Wi-Fi ile gönder
translate-deepl-key = DeepL API anahtarı
translate-key-saved = DeepL API anahtarı kaydedildi
translate-enter-api-key = Bir API anahtarı girin
# A heading over Google and DeepL.
translate-provider = Sağlayıcı
translate-provider-search = Çeviri sağlayıcısı
translate-remove-key-search = DeepL anahtarını kaldır
translate-key-removed = DeepL API anahtarı kaldırıldı
translate-kw-provider = deepl, google
translate-kw-key = belirteç
translate-kw-transfer = yapıştır, anahtar
# The value of the row Updates. $version is a number.
updates-value-ready = { $version } hazır
# A button: opens the question about the update.
updates-button = Güncelle
# The top of Updates: the version that is ready, and the line under it.
updates-ready = { -app-name } { $version } hazır
updates-size-and-date = { $size }, tarih: { $date }.
updates-file-ready = { $device } cihazındaki bir dosyadan kurulmaya hazır.
updates-file-waiting = { $device } cihazında, başka dosyalar bekleniyor.
updates-you-skipped = Bu sürüm atlandı.
updates-you-have = Kurulu sürüm: { $version }.
# After an install with scripts/deploy.sh.
updates-you-have-dev = Kurulu geliştirme derlemesi: { $version }.
# In place of a version that is ready.
updates-up-to-date = Güncel
# A row: what changed in every version.
updates-all-changes = Tüm yenilikler
# A button: this version isn’t offered again.
updates-skip = Bu sürümü atla
updates-refused-older = { $name } eski bir { -app-name } için.
updates-refused-not-release = { $name }, 0.6.0 ya da daha yeni bir { -app-name } sürüm zip’i değil.
updates-refused-needs-newer = { $name } daha yeni bir { -app-name } gerektiriyor.
updates-refused-not-ours = { $name } bu uygulamanın kendi sürümlerinden değil, bu yüzden yok sayıldı.
updates-refused-damaged = { $name } bozuk.
updates-dev-on = Geliştirici modu açık
updates-dev-off = Geliştirici modu kapalı
updates-dev-off-restart = Geliştirici modu kapalı. Uyumasına izin vermek için { $device } cihazını yeniden başlatın.
updates-install-search = Güncellemeyi kur
# A row; its value is the version’s number.
updates-version = Sürüm
# A row and a heading.
updates-check = Güncellemeleri denetle
# A button.
updates-check-now = Şimdi denetle
updates-checked = Son denetim: { $when }
# A row and a title.
updates-whats-new = Yenilikler
updates-auto-off = Kapalı. { -app-name } yalnızca siz istediğinizde denetler.
updates-auto-dev = Geliştirme kurulumlarında kapalı.
# Under updates-auto-check.
updates-auto-when = Uygulama Wi-Fi açıkken başladığında ya da uyandığında
updates-auto-check = Güncellemeleri otomatik denetle
updates-auto-check-search = Güncellemeleri otomatik denetle
updates-go-back = { $version } sürümüne dön
updates-kw-version = hakkında, derleme
updates-kw-check = yükseltme, yeni sürüm
updates-kw-whats-new = sürüm notları, değişiklikler
updates-kw-go-back = sürüm düşürme, geri alma, önceki sürüm
# Under Wi-Fi, while it changes.
wifi-note-turning-on = Açılıyor…
wifi-note-turning-off = Kapanıyor…
wifi-note-checking = Wi-Fi denetleniyor…
wifi-note-on-ssh = Açık. Wi-Fi’yi kapatmak SSH’yi de durdurur.
wifi-note-unknown = Wi-Fi durumu okunamadı. Yeniden denemek için Ayarlar’ı yeniden açın.
wifi-auto-label = Otomatik Wi-Fi
# A tile: Wi-Fi stays on. Beside it are wifi-off and wifi-automatic.
wifi-on = Açık
# A tile, and the value of the row Wi-Fi.
wifi-off = Kapalı
# A tile beside wifi-on and wifi-off: Wi-Fi turns on only when needed.
wifi-automatic = Otomatik
wifi-off-about = Elle açılana kadar kapalı kalır.
wifi-on-about = Açık kalır.
wifi-automatic-about = Yalnızca gerektiğinde açılır. Pil tasarrufu sağlar.
wifi-note-until-sleep = { $device } uyuyana kadar açık, sonra Otomatik.
wifi-transfer = Wi-Fi aktarımı
transfer-ask-code = Kod iste
transfer-ask-code-note = Kapalı: bu Wi-Fi ağındaki herkes kitap gönderebilir ve buradakileri görebilir
wifi-kw-wifi = kablosuz, ağ, internet
wifi-kw-auto = kablosuz, ağ, otomatik wi-fi, wifi
wifi-kw-transfer = yükleme, gönderme, bilgisayar, tarayıcı, kod iste
wifi-kw-code = kod iste, kod, pin, parola, eşleştirme, oturum açma
wifi-kw-ssh = terminal, uzak, geliştiriciler, SSH sunucusu
# Under SSH, while it changes.
ssh-note-starting = Başlatılıyor…
ssh-note-stopping = Durduruluyor…
ssh-note-off = Meraklısına: { $device } cihazını bilgisayardan yönetin.
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    ya da root@{ $ip }. { -app-name } kapandıktan sonra da çalışmaya devam eder. Pilden tasarruf için kapatın.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    { -app-name } kapandıktan sonra da çalışmaya devam eder. Pilden tasarruf için kapatın.
ssh-note-waiting-wifi = Açık. Wi-Fi’nin bağlanması bekleniyor…
ssh-note-no-wifi-connection = Açık, ama Wi-Fi bağlanmadı. { $device } ayarlarında ağı denetleyin.
ssh-note-no-network = Açık, ama ağ yok. Bağlanmak için Wi-Fi’yi açın.
# The value of the row When: everything syncs by itself, or nothing does.
sync-dir-auto = Otomatik
sync-dir-manual = Elle
# A choice: another server than the ones named.
sync-preset-another = Başka
# In place of a sync server: a tile, and the value of the server’s row.
sync-server-off = Kapalı
# When a sync or a check was, after a colon, here and to sync-ago-earlier: “Synced: 5 minutes ago”.
sync-ago-just-now = az önce
sync-ago-minutes =
    { $count ->
       *[other] { $count } dk önce
    }
sync-ago-hours =
    { $count ->
       *[other] { $count } saat önce
    }
sync-ago-earlier = daha önce
sync-note-wrong-login = Kullanıcı adı ya da parola yanlış. Kullanıcı girişini değiştirene kadar otomatik eşitleme beklenir.
# $when is sync-ago-*, clock-ago-* or a date, here and below.
sync-note-synced = Eşitlendi: { $when }
sync-note-unreachable = Sunucuya ulaşılamadı. Son deneme: { $when }.
sync-note-error = { $error }. Son deneme: { $when }.
sync-note-idle = Henüz gönderilmemiş konumları gönderir ve açık kitabı denetler.
# A button.
sync-now = Şimdi eşitle
sync-server-label = Sunucuyla eşitleme
sync-off-note = BookOrbit ya da KOReader eşitleme sunucusu üzerinden; bir telefonda, web okuyucuda ya da başka bir e-okuyucuda kaldığınız yerden devam edin.
sync-amazon = Amazon okuyucusuyla eşitle
# Rows of Settings, Sync, each under its heading.
sync-keep-heading = Aynı yerden devam et
sync-amazon-row = Amazon okuyucusu
sync-amazon-line = İkisinde de aynı sayfada kalır.
sync-koreader-line = Kitap en son orada okunduysa o sayfaya gitmeyi önerir.
sync-devices-line = Orada aynı sayfadan devam edin. Hesap gerektirir.
# A heading over When, What to send and Sync now.
sync-syncing-heading = Eşitleme
sync-when = Ne zaman
sync-when-search = Eşitleme zamanı
# The value of the row When, joined with commas: “Opening, closing”.
sync-when-opening = açılınca
sync-when-waking = uyanınca
sync-when-closing = kapanınca
sync-kw-when = eşitleme, eşitleme seçenekleri, otomatik, elle, aç, uyandır, aralık, wi-fi, wifi, pil
# The tiles of the panel When.
sync-get-label = Daha yeni konumu al
# Tiles: at which moment, here and to sync-send-closing.
sync-get-open = Kitap açılınca
sync-get-wake = Uyanınca
# A heading: when the place is sent to the server.
sync-send-label = Konumu gönder
sync-send-closing = Kitap kapanınca ya da cihaz uyuyunca
# A heading over sync-reading-off and sync-every-minutes: the place is also sent while reading.
sync-send-reading-label = Okurken de
# A tile before sync-every-minutes: nothing is sent while reading.
sync-reading-off = Kapalı
# How often, after "Off".
sync-every-minutes =
    { $count ->
        [one] Her dakika
       *[other] { $count } dakikada bir
    }
# A heading over sync-opt-never, 10%, 20%, 30% and sync-opt-always.
sync-wifi-label = Eşitlerken Wi-Fi’yi açmak için en düşük pil
sync-what-to-send = Gönderilenler
sync-what-to-send-search = Sunucuya gönderilenler
sync-kw-what = eşitleme, vurgular, notlar, başlık, yazar, ayrıntılar, üst veri
# The value of the row What to send, joined with commas: “Place, highlights”.
sync-send-place = Konum
sync-send-value-highlights = vurgular
sync-send-value-details = başlık
sync-send-highlights-tile = Vurgular ve notlar
sync-send-details-tile = Başlık ve yazar
sync-send-only-place = Bu sunucu yalnızca konumu kabul eder.
sync-send-with-place = Konumla birlikte gönderilirler.
sync-send-not-encrypted = Bu sunucu şifrelenmemiş: ağdaki başkaları bunları okuyabilir.
sync-same-book = Aynı kitap nasıl tanınsın
sync-kw-match = eşitleme, eşleştirme, dosya adı, içerik, belge, ikili, binary, calibre, kitapları bulma yöntemi
# How the same book is recognised on two devices.
sync-match-contents = Dosyanın içeriğine göre
sync-match-filename = Dosya adına göre
# A heading over From KOReader and From Amazon’s reader: a copy made once.
sync-bring-heading = Bir kez içe aktar
sync-from-koreader = KOReader’dan
sync-from-koreader-line = Her kitabın son sayfasını ve vurguları kopyalar
sync-from-amazon = Amazon okuyucusundan
sync-from-amazon-line = Her kitabın son sayfasını kopyalar
sync-kw-amazon = eşitleme, konum, ilerleme, kindle, amazon, ilerleme eşitlemesi
sync-kw-sync = eşitleme, konum, bookorbit, koreader, crosspoint, readest, sunucu, ilerleme eşitlemesi
sync-kw-send = eşitleme, konum, otomatik, elle, it
sync-kw-actions = denetle, gönder
sync-koreader-note = KOReader’ın herkese açık sunucusu. Önce KOReader’da hesap oluşturun.
sync-bookorbit-note = BookOrbit’teki Ayarlar, KOReader bölümündeki girişi kullanın.
sync-crosspoint-library-note = Önce CrossPoint Sync uygulamasında ya da web sitesinde bir hesap oluşturun. Uygulama, varsayılan olarak başlığı ya da dosya adı olmayan kitapları gizler.
# Rows and fields for the login to the server.
sync-username = Kullanıcı adı
sync-password = Parola
sync-test-the-connection = Bağlantıyı sına
# The value of Test the connection.
sync-test-running = Sınanıyor…
sync-test-works = Çalışıyor
sync-enter-password = Bir parola girin
sync-server-search = Eşitleme sunucusu
# The title of its page; shares the line with ‹ 1 of 2 › on small screens.
sync-server-title = Sunucu
# In place of an address or a login that isn’t typed yet.
sync-not-set = Ayarlanmadı
sync-address = Adres
sync-address-search = Eşitleme sunucusu adresi
sync-login = Kullanıcı adı ve parola
sync-name-and-password = Ad ve parola
sync-password-missing = Parola eksik
sync-test-unreachable = Sunucuya ulaşılamadı.
sync-test-error = { $error }.
sync-test-bookorbit-login = Kullanıcı adı ya da parola yanlış. BookOrbit’teki Ayarlar → KOReader bölümündeki girişi kullanın, BookOrbit oturum açma bilginizi değil.
sync-server-kw-preset = bookorbit, koreader, crosspoint, readest, kosync
sync-server-kw-address = sunucu, url
sync-server-kw-login = giriş, hesap, kullanıcı adı, oturum aç, oturumu kapat
sync-server-kw-test = denetle, giriş
sync-readest-note = Yalnızca EPUB okuma konumları. Readest, kitap bir sonraki açıldığında bunları uygular.
# A button, here and to sync-readest-sign-out-anyway. Readest is a name.
sync-readest-sign-in = Readest ile oturum açın
sync-readest-sign-in-again = Yeniden oturum açın
sync-readest-account = { $username } olarak oturum açıldı
sync-readest-getting-code = Kod alınıyor…
# { $link } is a short web address, such as web.readest.com/link. The code is shown below in large letters.
sync-readest-open = QR kodunu tarayın ya da { $link } adresini açıp bu kodu girin:
sync-readest-waiting = Onay bekleniyor…
sync-readest-sign-out = Oturumu kapat
sync-readest-signing-out = Oturum kapatılıyor…
sync-readest-sign-out-anyway = Yine de oturumu kapat
sync-readest-signed-out = Readest, bu { $device } cihazının oturumunu kapattı
sync-readest-note-signed-out = Readest, bu { $device } cihazının oturumunu kapattı. Otomatik eşitleme, yeniden oturum açana kadar beklenir.
sync-readest-err-expired = Oturum açma kodunun süresi doldu
sync-readest-err-refused = Readest oturum açmayı reddetti
sync-readest-err-network = Readest’e ulaşılamadı: { $error }
sync-readest-err-status = Readest { $code } yanıtı verdi
sync-readest-err-unreadable = Readest’in yanıtı okunamadı
sync-readest-err-storage = Readest girişi kaydedilemedi
sync-readest-err-key-id = Kayıtlı Readest anahtar kimliği geçersiz
sync-send-details = Kitap ayrıntılarını gönder
sync-server-kw-details = eşitleme, üst veri, başlık, yazar, dosya adı
sync-send-highlights = Vurguları gönder
sync-send-highlights-readest-note = Notlar, renkler ve düzenlemeler aktarılmaz.
sync-send-highlights-unsupported = Sunucu vurguları kabul etmez.
sync-server-kw-highlights = eşitleme, vurgular, notlar, alıntılar
# Wi-Fi is never turned on for it, or always.
sync-opt-never = Asla
sync-opt-always = Daima
sync-opt-check-open = Bir kitap açıldığında denetle
sync-opt-check-wake = { $device } uyandığında denetle
sync-opt-send-reading = Okurken gönder
sync-opt-turn-wifi = Eşitlemek için Wi-Fi’yi açın
sync-opt-wifi-manual-note-place = Yalnızca Otomatik Wi-Fi ile kullanılır (Ayarlar → Genel → Wi-Fi).
sync-opt-kw-check-open = eşitleme, denetle, aç, kitap
sync-opt-kw-check-wake = eşitleme, denetle, uyandır, uyku
sync-opt-kw-send-every = eşitleme, gönder, aralık, okuma, dakika
sync-opt-kw-wifi = eşitleme, kablosuz, pil
sync-opt-match-note = Diğer cihazlarınızdakiyle aynı seçeneği kullanın.

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Sözlük klasörü ayarları okunamadı, bu yüzden yalnızca uygulamanın kendi klasörü taranıyor. { $error }
dicts-warn-folder-absent = { $folder } kullanılamıyor.
dicts-warn-folder-limit = { $folder } çok fazla dosya içeriyor; bazı sözlükler eksik olabilir.
dicts-warn-sets-not-added = Yeni sözlükler kümelere eklenemedi. { $error }
dicts-warn-prefs-unreadable = Sözlük tercihleri okunamadı, bu yüzden her sözlük açık ve bulunduğu sırada. Bir sözlüğü değiştirmek kayıtlı tercihlerin yerini alır. { $error }
dicts-err-forget-found = Yalnızca eksik bir sözlük unutulabilir. Önce Klasörler’de Yeniden tara’ya dokunun.
dicts-err-delete-failed = Sözlük silinemedi. { $error }
dicts-err-delete-missing = Bu sözlük artık kurulu değil.
dicts-err-delete-not-native = Buradan yalnızca uygulamanın kendi klasöründeki bir sözlük silinebilir.
dicts-err-delete-read-detail = Kurulu sözlükler okunamadı.
dicts-err-delete-stopped = Sözlük hizmeti durdu. Yeniden deneyin.
dicts-err-prefs-reread = Sözlük tercihleri yeniden okunabildi, bu yüzden hiçbir şey değiştirilmedi. Değişikliği yeniden yapın.
dicts-err-prefs-too-big = Sözlük tercihleri 1 MiB sınırını aşıyor. Önce kullanılmayan kümeleri kaldırın ya da eksik sözlükleri unutun.
dicts-assigned-to = { $name } kümesine atandı
# Where a dictionary is from: part of the app.
dicts-built-in = Yerleşik
# A switch in a dictionary’s panel: words are looked up in it.
dicts-dictionary-on = Açık
dicts-dictionary-off = Kapalı
# A row and a title: the size of the text in a lookup.
dicts-card-text-size = Metin boyutu
# A button.
dicts-delete = Sil
dicts-delete-dictionary-message = “{ $name }” silinsin mi? Dosyaları uygulamanın sözlükler klasöründen kaldırılır ve sözlük her kümede unutulur. Bu geri alınamaz.
dicts-delete-dictionary-title = Sözlüğü sil
dicts-delete-set-message = “{ $name }” silinsin mi? Sözlük sırası, açık/kapalı seçimleri ve diller kaldırılır. Bunu kullanan kitaplar, dillerine ait kümeye ya da Varsayılan’a geçer.
dicts-delete-set-title = Kümeyi sil
dicts-deleting = Siliniyor…
dicts-details = Ayrıntılar
# A dictionary’s page of details: what each row says stands under these.
dicts-details-place = Yeri
dicts-details-file-in-folder = { $folder } klasöründeki { $file } dosyası.
# A label; the reason is under it.
dicts-details-not-read = Okunamadı
# On the page of a language’s word forms, under the error.
dicts-details-forms-unread = Dosya okunana kadar bu dildeki kelimelerin temel biçimleri bulunamaz. Klasörler’deki Yeniden tara, okumayı yeniden dener.
dicts-details-from-get-more = Sözlük indir’den
# The page of a language’s word forms.
dicts-details-forms-from = Kaynağı
dicts-details-hunspell = { $dictionary } adlı Hunspell sözlüğü ({ $encoding }).
dicts-details-hunspell-files = hunspell klasöründeki dosyalar
# A label over files that aren’t used.
dicts-details-unused = Kullanılmıyor
# $files is a list of file names, here and below.
dicts-details-unused-installed = { $files }. Bu dilin kendi kelime biçimleri var.
dicts-details-unused-first = { $files }. Yalnızca ada göre ilki kullanılır.
dicts-edit-language-codes = Dil kodlarını düzenle
dicts-editor-languages-placeholder = Dil kodları
dicts-enter-set-name = Bir küme adı girin
# A row and a title.
dicts-folders = Klasörler
dicts-hint-new = Yeni kümeler, her sözlüğü kapalı olarak başlar. Denemek istediğiniz sırayla açın.
dicts-invalid-language-tag = Geçersiz dil etiketi
# A label; the languages are beside it.
dicts-languages = Diller
# What is wrong with a dictionary, at the end of its row, here and in dicts-not-read, dicts-missing
# and dicts-not-installed.
dicts-needs-preparation = Hazırlık gerekiyor
dicts-not-read = Okuma hatası
# A dictionary whose files aren’t there any more.
dicts-missing = Eksik
dicts-missing-details = Bu sözlük artık diskte değil. Sıra ve açık/kapalı seçimleri, siz unutana kadar her kümede tutulur.
# A button: a new set of dictionaries.
dicts-new-set = Yeni küme
dicts-not-installed = Kurulu değil
dicts-note-checking = Sözlükler denetleniyor…
dicts-note-empty-set = Sözlük bulunamadı. Bir klasör ekleyin ya da StarDict dosyalarını uygulamanın sözlükler klasörüne kopyalayın.
dicts-wordforms-note = “went” basılı tutulunca sözlük “go” kelimesini bulur.
dicts-problems-title = Sözlük sorunları
dicts-retry-reading = Okumayı yeniden dene
dicts-save-prefs-error = Sözlük tercihleri kaydedilemedi: { $error }
# The name of the set for every language without its own.
dicts-set-default = Varsayılan
dicts-set-no-languages = Dil atanmadı
dicts-title = Sözlükler
# A row and a title: dictionaries to download.
dicts-title-get-more = Sözlük indir
# A row and a title: a set is a list of dictionaries, used for some languages.
dicts-title-sets = Dillere göre kümeler
# Under the title Dictionaries, when a folder or a file couldn’t be read.
dicts-problems-sub = Nelerin okunamadığını görmek için dokunun
# The heading over the rows for translation, the small card, sets, word forms and folders.
dicts-looking-up = Arama
# A field: what the set is called.
dicts-set-name = Ad
# "English. 147,306 words. From Get more." or "… In KOReader/data/dict."
dicts-words =
    { $count ->
        [one] { $shown } kelime.
       *[other] { $shown } kelime.
    }
dicts-from-get-more = Sözlük indir’den.
dicts-in-folder = Klasör: { $folder }.
dicts-delete-pack-message = “{ $name }” silinsin mi? Sözlük indir’den yeniden indirilebilir.
dicts-missing-note = Eksik. Dosyaları artık yerinde değil.
# Buttons in a dictionary’s panel, here and to dicts-forget-it.
dicts-move-up = Yukarı taşı
dicts-move-down = Aşağı taşı
# A command: takes a dictionary that isn’t there any more off the list.
dicts-forget-it = Unut
dicts-cannot-move = Bu sözlük taşınamadı. Klasörler’de Yeniden tara’ya dokunup yeniden deneyin.
# The size of the text in a lookup.
dicts-lookup-same-size = Kitaptaki gibi
dicts-lookup-same-search = Arama metni kitaptaki gibi
dicts-lookup-size-search = Arama metni boyutu
dicts-sets-default-sub = Diğer tüm diller için
# How many of a set’s dictionaries are switched on.
dicts-sets-on =
    { $count ->
        [one] { $count } açık
       *[other] { $count } açık
    }
dicts-sets-note = Her kümenin kendi sözlükleri ve sırası vardır.
dicts-new-set-search = Yeni sözlük kümesi
dicts-languages-note = Bu dillerdeki kitaplar bu kümeyi kullanır. Her dilin tek kümesi olur: burada açılan dil diğer kümeden çıkar.
dicts-kw-get-more = sözlük indir, indirme, kur, wiktionary, vikisözlük, eş anlamlılar
dicts-kw-lookup-size = arama kartı, küçük kart, punto, metin boyutu, otomatik, açılır pencere
dicts-kw-sets = sözlük kümeleri, diller, sıra, atama
dicts-kw-wordforms = hunspell, temel biçimler, kökler, çekim, ekler, rusça
dicts-kw-folders = stardict, yeniden tara, tarama, koreader, dosyalar
dicts-title-new-set = Yeni küme
dicts-title-set = Sözlük kümesi
dicts-title-set-languages = Küme dilleri
dicts-unavailable = Bu sözlük artık kullanılamıyor
dicts-unreadable-tap = Okunamadı · Ayrıntılar için dokunun
# A row and a title: files that find “go” for “went”.
dicts-wordforms = Kelime biçimleri
dicts-wordforms-builtin-detail = Uygulamada yerleşik.
dicts-wordforms-details-title = { $language } kelime biçimleri
dicts-wordforms-unsupported-note = { $dictionary } adlı Hunspell sözlüğü, uygulamanın okuyamadığı { $encoding } kodlamasını kullanıyor; bu yüzden bu dildeki kelimelerin temel biçimleri bulunamaz. UTF-8 kopyasını kurun, sonra Klasörler’de Yeniden tara’ya dokunun.
dicts-wordforms-need-attention =
    { $count ->
       *[other] { $count } dikkat gerektiriyor
    }
# The value of the row Word forms.
dicts-wordforms-none = Kurulu değil
dicts-wordforms-not-installed-note = Kurulu değil. Bir sürüm bu dilin kelime biçimlerini sunduğunda bunlar Ayarlar → Genel → Güncellemeler → İndirilenler bölümünde olur.
dicts-wordforms-offer-sub = Kurulu değil · { $size } indirme
dicts-wordforms-russian-available = Rusça kullanılabilir
dicts-wordforms-unsupported-sub = Desteklenmeyen kodlama { $encoding } · UTF-8 kopyasını kullanın
# Commands for the selected text, on small tiles, here and to lookup-action-select-more.
# Two are nouns in English: make a highlight, write a note.
lookup-action-highlight = Vurgu
lookup-action-note = Not
lookup-action-search = Ara
lookup-action-select-more = Daha çok seç
# A button on the bar over a book: opens the search.
lookup-bar-search = Ara
lookup-base-forms-of =
    { $count ->
        [one] “{ $query }” kelimesinin temel biçimi
       *[other] “{ $query }” kelimesinin temel biçimleri
    }
lookup-char-count =
    { $count ->
       *[other] { $count } karakter
    }
# Under a language in a list, here and in lookup-choice-this-book: it is the one in use, or the
# book’s own.
lookup-choice-chosen = Seçildi
lookup-choice-this-book = Bu kitap
lookup-choose-language = Dil seç
# While an online lookup waits.
lookup-connecting-wifi = Wi-Fi’ye bağlanılıyor…
# A button: gets a dictionary.
lookup-download = İndir
lookup-download-size = İndir ({ $size })
lookup-entry-count =
    { $count ->
       *[other] { $count } madde
    }
lookup-forms-hint = Rusça kelime biçimleri, читала için читать gibi temel biçimleri bulur.
lookup-incomplete = Arama eksik kaldı: bazı sözlükler okunamadı. Ayrıntılar için Sözlükler’i açın.
# Beside the field on a page that finds something: how many results there are.
lookup-found-count = { $count } bulundu
lookup-layout-error = Bu metin düzenlenemedi: { $error }
lookup-looking-up = Aranıyor…
lookup-entry-no-text = Bu maddenin desteklenen bir metin tanımı yok.
lookup-entries-omitted = [Diğer maddeler atlandı]
# What was found: the base form of the word, or its parts. $headwords is a word, or several with commas.
lookup-match-base-form = { $headwords } (temel biçim)
lookup-match-parts = { $headwords } (parçalar)
lookup-miss =
    { $count ->
        [one] Sözlükte yok.
       *[other] { $count } sözlüğün hiçbirinde yok.
    }
lookup-miss-hint = Kelimeyi düzeltmek için kaleme dokunun ya da Vikipedi’ye bakın.
lookup-miss-long-hint = Başka bir sözlük kümesi deneyin.
lookup-msg-disabled = Tüm sözlükler kapalı. Birini açmak için Sözlükler’i açın.
lookup-msg-none-found = Sözlük bulunamadı. Ayarlar → Okuma → Sözlükler → Sözlük indir bölümünden bir tane indirin. Ya da uygulamanın sözlükler klasörüne bir StarDict sözlüğü kopyalayıp oradaki Klasörler’de Yeniden tara’ya dokunun.
lookup-nothing-here = Burada bir şey yok
lookup-parts-of = “{ $query }” parçaları
lookup-picker-choose-set = Bu kitap için bir küme seçin
lookup-picker-no-languages = Atanmış dil yok
lookup-provider-deepl-api-key = Kendi API anahtarınızla
# Under DeepL in the choice of a service.
lookup-provider-deepl-no-from = { $language } dilinden çeviri yapmaz, bu yüzden Google yanıtlar
lookup-provider-deepl-no-into = { $language } diline çeviri yapmaz, bu yüzden Google yanıtlar
lookup-provider-google = Google Çeviri
lookup-provider-google-sub = Kurulum gerekmez
lookup-read-error = Bu madde okunamadı. Ayrıntılar için Sözlükler’i açın ya da başka bir sonuç seçin.
lookup-save-prefs-error = Sözlük tercihleri kaydedilemedi
# A button and a key: looks up the word typed.
lookup-submit = Ara
# Tabs of a lookup: one word.
lookup-tab-dictionary = Sözlük
lookup-tab-translate = Çeviri
lookup-tab-wikipedia = Vikipedi
lookup-translate-already-in = Bu zaten { $language } dilinde
lookup-translate-already-in-body = Çevireceğiniz dil bu. Başka bir dil seçin.
# The language the text is in: found by itself. Very short.
lookup-translate-auto = Otomatik
lookup-translate-auto-detected = Otomatik ({ $language })
lookup-translate-detect-auto = Otomatik algıla
# Under a translation: the service that made it, and why it isn’t DeepL.
lookup-translate-fallback-from = { $service } · DeepL { $language } dilinden çeviri yapmaz
lookup-translate-fallback-into = { $service } · DeepL { $language } diline çeviri yapmaz
lookup-translate-fallback-no-key = { $service } · Kayıtlı DeepL anahtarı yok
lookup-translate-into-which = Hangi dile çevrilsin?
# In place of the translation.
lookup-translate-waiting = Çevriliyor…
lookup-wifi-off = Wi-Fi kapalı.
lookup-wifi-off-hint = Vikipedi ve Çeviri için gerekli. Sözlükler onsuz da çalışır.
lookup-wifi-on = Wi-Fi’yi aç
lookup-wiki-empty-article = Bu makalede gösterilecek metin yok.
lookup-wiki-nothing-hint = Kelimeleri değiştirmek için kaleme dokunun ya da başka bir dil seçin.
lookup-wiki-opening = “{ $title }” açılıyor…
# A heading over more articles.
lookup-wiki-other-matches = Diğer eşleşmeler
lookup-wiki-redirected = “{ $from }” adresinden yönlendirildi
lookup-wiki-result-count =
    { $count ->
       *[other] { $count } sonuç
    }
lookup-wiki-searching = { $language } Vikipedi’de aranıyor…
online-err-busy = Bu ağdan çok fazla istek geliyor. Bir dakika bekleyip yeniden deneyin.
online-err-choose-another-language = Başka bir dil seçin.
online-err-connecting = Birazdan yeniden deneyin.
online-err-no-article = Taşınmış ya da silinmiş olabilir.
online-err-no-connection = Kayıtlı bir ağın erişim alanında olduğunu denetleyip yeniden deneyin.
online-err-query-too-long = Birkaç kelimeyi bir seferde arayın.
online-err-quota = Aylık karakter sınırınıza ulaştınız. Ayarlar’dan Google’a geçin ya da daha sonra yeniden deneyin.
online-err-refused = “{ $code }” yanıtı verdi. Daha sonra yeniden deneyin.
online-err-status = { $code } hatasıyla yanıt verdi. Daha sonra yeniden deneyin.
online-err-text-too-long = Bir seferde en fazla 4.000 karakter seçin.
online-err-timeout = Bağlantı yavaş olabilir.
# Titles over what went wrong online, here and to online-err-title-wifi-off. $service is Google
# Translate, DeepL or Wikipedia. The sentence under each is another online-err-*.
online-err-title-busy = { $service } meşgul
online-err-title-connecting = Wi-Fi hâlâ bağlanıyor
online-err-title-language = { $service } bu dili desteklemiyor
online-err-title-no-article = Makale bulunamadı
online-err-title-no-connection = Wi-Fi’ye bağlanılamadı
online-err-title-problem = { $service } bir sorunla karşılaştı
online-err-title-query-too-long = Aramak için çok uzun
online-err-title-quota = { $service } kotası aşıldı
online-err-title-same-language = İki dil aynı
online-err-title-text-too-long = Çevirmek için çok uzun
online-err-title-timeout = { $service } yanıt vermek için çok uzun sürdü
online-err-title-tls = Güvenli bağlantı kurulamadı
online-err-title-unauthorized = { $service } API anahtarını reddetti
online-err-title-unreachable = { $service } hizmetine ulaşılamadı
online-err-title-wifi-off = Wi-Fi kapalı
online-err-tls = { $device } cihazının tarih ve saatinin doğru olduğunu denetleyip yeniden deneyin.
online-err-too-large = Yanıt göstermek için çok büyük.
online-err-unauthorized-place = DeepL API anahtarını Ayarlar → Okuma → Sözlükler → Çeviri hizmeti bölümünde denetleyin ya da Wi-Fi aktarımında yapıştırın.
online-err-unreachable = Bu ağın internet erişimi olmayabilir.
online-err-unreadable = Yanıt okunamadı.
online-err-wifi-off-turn-on = Hızlı ayarlardan ya da { $device } ayarlarından açıp yeniden deneyin.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

# Pages of first-time setup. Ready is also in Settings → General → Help, called settings-page-gestures there.
setup-page-turning = Sayfa çevirme
setup-page-books = Kitaplar
setup-page-readers = Diğer okuyuculardan
setup-page-ready = Hazır
setup-page-count = { $current } / { $total }
# Buttons under each page, here and to setup-start. One word.
setup-back = Geri
setup-next = İleri
setup-skip-setup = Kurulumu atla
# Where "Skip setup" doesn’t fit.
setup-skip = Atla
setup-start = Başla
setup-welcome-title = { -app-name } uygulamasına hoş geldiniz
setup-welcome-subtitle = Başlamadan önce birkaç seçim. Her birini daha sonra Ayarlar’dan değiştirebilirsiniz.
setup-hand-question = { $device } hangi elde tutuluyor?
setup-hand-note = Menüler ve düğmeler o tarafta, başparmağın altında açılır.
# The answers to the question which hand holds the device.
setup-hand-left = Sol el
setup-hand-right = Sağ el
setup-turning-intro = Yana kaydırmak sayfayı her zaman çevirir. Dokunuşlar da çevirebilir:
# Three pictures of a page: where a tap turns it.
setup-tap-side = Kenara dokun
setup-tap-half = Yarıya dokun
setup-only-swipes = Sadece kaydır
# Over a large field that shows what a tap there would do in a book. Its parts are tap-zone-back, setup-try-next and tap-zone-menu.
setup-try = Deneyin
setup-try-next = Sonraki sayfa
setup-try-here = Buraya dokundunuz
setup-try-off = Dokunuş bir şey yapmaz
setup-corner = Üst köşeye dokununca yer imi ekle
setup-books-intro = Bu klasörlerdeki ve alt klasörlerindeki kitaplar görünür.
# Over Wi-Fi transfer and Catalogs, when no folder has books.
setup-no-books = { $device } cihazında henüz kitap yok mu?
# The same place when there are some.
setup-more-books = Başka kitaplar
setup-transfer-line = Telefondan ya da bilgisayardan
setup-catalogs-line = Ücretsiz kitaplar ve kendi sunucunuz
# One of a list, e.g. "Places in 4 books, 1 finished book, 2 highlights and 2 notes".
setup-koreader-places =
    { $count ->
        [one] { $count } kitabın konumu
       *[other] { $count } kitabın konumu
    }
# $found is that list.
setup-koreader-found = { $found }. KOReader’ın kendi dosyaları değişmez.
# A heading.
setup-amazon = Amazon okuyucusu
setup-same-place = İkisinde de aynı yerde kal
setup-same-place-line = İkisinin de açabildiği kitaplar için
setup-store-books = Kindle Mağazası kitaplarını göster
setup-store-books-line = Amazon okuyucusunda açılırlar
setup-amazon-bring = Konumları içe aktar
setup-amazon-places =
    { $count ->
        [one] Orada okunan { $count } kitap
       *[other] Orada okunan { $count } kitap
    }
setup-updates-line = Yalnızca Wi-Fi açıkken
setup-ready-again = Bu sayfa şurada da bulunur: Ayarlar, Genel, Yardım.
# What to do with a finger on a page, and what comes of it.
gesture-menu = Yukarı kaydırın
gesture-menu-line = Kitabın menüsü: metin, içindekiler, notlar, arama, Kitaplık
gesture-drawer = Üstten aşağı kaydırın
gesture-drawer-line = Işık, Wi-Fi, karanlık mod, Ayarlar
# The same on a device without a light.
gesture-drawer-no-light = Wi-Fi, karanlık mod, Ayarlar
gesture-word = Kelimeyi basılı tutun
gesture-word-line = Anlamını gösterir. Metin seçip vurgulamak için sürükleyin
gesture-mark = Kelimeye çift dokunun
gesture-mark-line = Satırı yeniden bulmak için okuma işareti
gesture-light = Kenarı basılı tutup kaydırın
gesture-light-line = Işığı artırır ya da azaltır
transfer-stop-title = Wi-Fi aktarımı durdurulsun mu?
transfer-stop-message = Bir dosya hâlâ alınıyor. Şimdi durdurursanız iptal edilir.
transfer-keep-waiting = Beklemeye devam et
# A button.
transfer-stop-button = Durdur
transfer-again-title = Wi-Fi aktarımı yeniden başlatılsın mı?
transfer-again-message = Bir dosya hâlâ alınıyor. Yeniden başlatmak onu iptal eder.
transfer-starting-again = Yeniden başlatılıyor…
transfer-restart-question = Uygulama yeniden başlatılsın mı?
transfer-restart-button = Yeniden başlat
transfer-exit-button = Çık
transfer-restart-own-files = Uygulamanın kendi dosyaları değiştirildi. Uygulama bunları başlarken okur ve o zamana kadar değişikliklerin üzerine yazabilir.
transfer-exit-message = Uygulamanın verileri Wi-Fi üzerinden değiştirildi. Değişikliklerin geçerli olması için çıkıp yeniden açın; o zamana kadar bunların üzerine yazılabilir. “Çık” düğmesi kaydetmez.
# A short message.
transfer-later-toast = { -app-name }, yeniden başlayana kadar değişikliklerinizin üzerine yazabilir.
transfer-restarting = Yeniden başlatılıyor…
# While it works.
transfer-stopping = Durduruluyor…
transfer-start-again = Yeniden başlat
transfer-saved-networks = { -app-name }, { $device } ayarlarında kayıtlı ağları kullanır.
transfer-starting-title = Wi-Fi açılıyor…
transfer-waiting-title = Wi-Fi’nin bağlanması bekleniyor…
transfer-no-network-title = Wi-Fi bağlanmadı
transfer-no-network-note = { $device } ayarlarında ağı denetleyip yeniden deneyin.
transfer-stopped-title = Wi-Fi aktarımı durdu
transfer-stopped-idle-note = Pil tasarrufu için 10 dakika etkinlik olmazsa durur.
transfer-stopped-slept-note = { $device } uyuduğunda durur.
transfer-failed-wifi-title = Wi-Fi açılamadı
transfer-failed-wifi-note = Yeniden deneyin ya da { $device } ayarlarından Wi-Fi’yi açın.
transfer-failed-port-title = 80 numaralı bağlantı noktası kullanımda
transfer-failed-port-note = { $device } üzerindeki başka bir program bunu kullanıyor.
transfer-failed-server-title = Wi-Fi aktarımı başlatılamadı
transfer-failed-server-note = Yeniden deneyin. Ayrıntılar için verso.log dosyasına bakın.
transfer-open-prompt = Telefonunuzda ya da bilgisayarınızda şunu açın:
# Under the address: another one that also works.
transfer-or-ip = ya da { $ip }
# Over the number to type in the browser.
transfer-code-label = Kod
transfer-picture-note = Kod bu resmin içinde. İki cihaz da aynı Wi-Fi ağında olmalı.
transfer-locked-back = Çok fazla yanlış kod girildi. Geri’ye dokunun, sonra yeni kod için Wi-Fi aktarımını yeniden açın.
transfer-no-code-open = Bu Wi-Fi ağındaki herkes açabilir.
# A book or file on its way, in the Received list. $percent: how much of it has arrived.
transfer-receiving-percent = Alınıyor, %{ $percent }
# Under a received book’s name, unless it went straight into a library folder.
transfer-received-in = Klasör: { $folder }
# In place of the code.
transfer-locked-label = Oturum açma kilitlendi
transfer-no-code-label = Kod gerekmiyor
# A heading over the books and files that came.
transfer-received-label = Alınanlar
transfer-received-empty = Gönderdiğiniz kitaplar ve sözlükler burada görünür.
# Rows about what was done from the web page, here and below.
transfer-activity-deleted = Silindi: { $name }
transfer-activity-dictionary = Sözlük: { $name }
transfer-setting-catalogs-saved = Web sayfasından kaydedilen kataloglar
transfer-setting-sync-saved = Eşitleme girişi kaydedildi
transfer-setting-translate = Çeviri: { $provider }
# A button.
calibre-disconnect = Bağlantıyı kes
# Titles that say how the connection is, here and to calibre-busy-title.
calibre-slept-title = Bağlantı kesildi
calibre-slept-note = { $device } uyuduğunda bağlantı durur.
calibre-searching-title = Calibre aranıyor…
calibre-start-note = Calibre’da Bağlan/Paylaş’a, ardından Kablosuz cihaz bağlantısını başlat’a tıklayın.
calibre-connecting-title = { $host } adresine bağlanılıyor…
calibre-connected-title = “{ $library }” kitaplığına bağlanıldı
calibre-connected-note = { $host } üzerinde. Calibre’dan kitap gönderin; kitaplığınızda görünürler.
calibre-not-found-title = Calibre bulunamadı
calibre-not-found-here = Calibre’da Bağlan/Paylaş’a, ardından Kablosuz cihaz bağlantısını başlat’a tıklayın. Bilgisayar aynı Wi-Fi ağında olmalı. Yine bulunamazsa Calibre’ın gösterdiği adresi aşağıdaki Adres alanına yazın.
calibre-failed-address-here = Aşağıdaki Adres alanını denetleyin. Şuna benzer: 192.168.1.20:9090.
calibre-failed-connect-typed-here = Aşağıdaki Adres alanını ve Calibre’ın kablosuz cihaz bağlantısının açık olduğunu denetleyin.
calibre-wrong-password-here = Calibre parola istiyor. Aşağıdaki Parola alanını denetleyin.
calibre-failed-address-title = Calibre’ın adresi geçersiz
calibre-failed-connect-title = { $host } adresine bağlanılamadı
calibre-failed-connect-note = Calibre’ın kablosuz cihaz bağlantısının hâlâ açık olduğunu denetleyip yeniden deneyin.
calibre-failed-library-title = Kitap alınamıyor
calibre-failed-lost-title = Bağlantı koptu
calibre-failed-lost-note = Calibre ya da Wi-Fi ağı yanıt vermeyi kesti.
calibre-ended-title = Calibre bağlantıyı kesti
calibre-ended-note = Calibre bağlantıyı sonlandırdı.
calibre-wrong-password-title = Parola yanlış
calibre-busy-title = Calibre meşgul
calibre-busy-note = Calibre, { $device } cihazına bağlı. Orada bağlantıyı kesip yeniden deneyin.
# The same where the device’s name isn’t known.
calibre-busy-note-other = Calibre başka bir cihaza bağlı. Orada bağlantıyı kesip yeniden deneyin.
# A heading over the books that came.
calibre-received-label = Alınanlar
calibre-received-empty = Calibre’dan gönderdiğiniz kitaplar burada görünür.
calibre-receiving = “{ $title }” alınıyor
# “3 of 12”: which book is on its way.
calibre-receiving-count = { $this } / { $total }
calibre-received =
    { $count ->
       *[other] { $count } kitap alındı
    }
calibre-deleted =
    { $count ->
       *[other] { $count } kitap silindi
    }
# After a book’s name.
calibre-not-received = alınmadı
# A button.
calibre-connect = Calibre’a bağlan
calibre-connect-first = Önce Calibre’da: Bağlan/Paylaş, ardından Kablosuz cihaz bağlantısını başlat.
calibre-kw-connect = calibre, kablosuz, cihaza gönder
calibre-address = Calibre adresi
# calibre’s address, on calibre’s own page.
calibre-row-address = Adres
# The value of the row Address: calibre is found by itself.
calibre-address-automatic = Otomatik
calibre-kw-address = ip, ana bilgisayar, bağlantı noktası, sunucu
calibre-address-invalid = 192.168.1.20:9090 gibi bir adres yazın.
calibre-address-is-catalog = Katalog adresleri, Kitaplık → Kataloglar bölümüne girilir.
calibre-password = Parola
# The value of the row Password: calibre asks for none.
calibre-password-none = Yok
calibre-kw-password = parola
calibre-folder-default = İlk kitaplık klasöründe
calibre-folder-default-sub = { $folder } içinde
calibre-err-no-library-folder = Önce bir kitaplık klasörü ekleyin.
calibre-err-records-read = Calibre’ın gönderdiği kitap listesi okunamadı.
calibre-err-records-save = Calibre’ın gönderdiği kitap listesi kaydedilemedi: { $error }
calibre-err-file-name = Dosya adı seçilemedi: { $error }
calibre-err-make-folder = { $folder } klasörü oluşturulamadı.
calibre-err-folder = Kitaplar { $folder } klasörüne gönderilemiyor: { $error }.
calibre-err-restart-first = Önce { $device } üzerinde uygulamayı yeniden başlatın.
calibre-err-name-taken = Calibre’dan başka bir kitap bu adla { $device } cihazında zaten var.
calibre-err-format = { -app-name } bu tür kitabı okuyamaz.
calibre-err-write = Kitap yazılamadı: { $error }
calibre-err-save-book = Kitap kaydedilemedi: { $error }
calibre-err-delete = { $name } silinemedi: { $error }
# Buttons, here and in downloads-remove.
downloads-install = Kur
downloads-remove = Kaldır
# The value of the row Downloads: how many downloads are installed.
downloads-value-installed =
    { $count ->
        [one] { $count } kurulu
       *[other] { $count } kurulu
    }
# Under a download’s name, here and to downloads-line-update-first.
downloads-line-installed = Kurulu, { $size }
downloads-line-from-file = { $device } cihazındaki dosyadan, { $size }
downloads-line-update-first = { $size }, önce uygulamayı güncelleyin
downloads-restarts-note = Kurmak ve kaldırmak uygulamayı yeniden başlatır. Kitaplar ve konumlar olduğu gibi kalır.
downloads-checking = İndirmeler denetleniyor…
downloads-empty-title = Henüz indirme yok
downloads-empty-note = Bir sürüm sunduğunda isteğe bağlı yazı tipleri ve kelime biçimleri burada görünür.
downloads-update-first = Önce uygulamayı güncelleyin
downloads-update-first-note-place = İndirmeler en yeni sürümden gelir: { $version }. Ayarlar → Genel → Güncellemeler bölümünden güncelleyin.
module-remove-title = { $name } kaldırılsın mı?
module-remove-message = { -app-name }, kaldırmak için ana ekrana yeniden başlar. Dosyaları ({ $size }) bir sonraki güncelleme ya da indirmede silinir.
# A button: closes the question.
module-not-now = Şimdi değil
# $about is a sentence about the download with a space after it, or nothing. $download and $unpacked
# are sizes.
module-install-message = { $about }{ $download } indirme, kurulunca { $unpacked }. Kurmak için { -app-name } ana ekrana yeniden başlar.
module-install-from-file-message = { $about }{ $device } cihazınızdaki { $size } dosyadan kurulur, indirme gerekmez. Kurulunca { $unpacked }. Kurmak için { -app-name } ana ekrana yeniden başlar.
module-fonts-reopen-note = { -app-name } kitapları yeniden yerleştirmek zorunda. İlk açılışta daha uzun sürebilir.
module-blocked-remove = İndirmeleri kaldırmak için uygulamayı normal şekilde başlatın.
module-blocked-install = İndirmeleri kurmak için uygulamayı normal şekilde başlatın.
# Headings over dictionaries to download.
get-dicts-heading-books = Kitaplarınızın dillerinde
get-dicts-heading-others = Diğer diller
# How far a dictionary is, at the end of its row, here and to get-dicts-state-removing.
get-dicts-state-installed = Kurulu
get-dicts-state-update = Güncelle
get-dicts-state-waiting = Bekleniyor
get-dicts-state-preparing = Hazırlanıyor…
get-dicts-state-unpacking = Açılıyor…
get-dicts-state-installing = Kuruluyor…
get-dicts-state-removing = Kaldırılıyor…
# What kind of dictionary it is, in its row. Others show only their languages.
get-dicts-thesaurus = { $language } eş anlamlılar sözlüğü
get-dicts-licence = Lisans: { $licence }.
get-dicts-source = Kaynak: { $url }
get-dicts-search-placeholder = Dil ya da sözlük
get-dicts-row-percent = %{ $percent }
get-dicts-row-needs-newer = Daha yeni bir uygulama sürümü gerekiyor
# The download failed.
get-dicts-failed = Başarısız
get-dicts-note-fetching = Sözlük listesi alınıyor…
get-dicts-note-stale = { $date } tarihli liste gösteriliyor. { $error }
# Short messages; $name is a dictionary.
get-dicts-toast-removed = { $name } kaldırıldı
get-dicts-toast-ready = { $name } hazır
get-dicts-empty-search = Eşleşen sözlük yok
get-dicts-empty = Gösterilecek sözlük yok
# The panel of a dictionary to download: its size here and to download, then
# where it is from ("From Open English WordNet") and its licence.
pack-panel-sizes = { $download }, { $device } cihazında { $unpacked }.
pack-panel-from = { $attribution }, { $licence }.
# One that is installed, and after it one of the four lines about its place.
pack-panel-installed = { $device } cihazında { $unpacked }.
pack-panel-first = Sözlük listesinde ilk sırada.
pack-panel-last = Sözlük listesinde son sırada.
pack-panel-place = Sözlük listesindeki sırası: { $place } / { $count }.
pack-panel-off = Sözlük listesinde kapalı.
pack-panel-charge = Bu büyük bir indirme. Önce şarj aletini bağlayın.
# A button: downloads the dictionary. One short word.
pack-panel-get = İndir
pack-sheet-needs-newer-verso = Daha yeni bir uygulama sürümü gerektiriyor.
# Buttons, here and in get-dicts-action-stop.
get-dicts-action-update = Güncelle
get-dicts-action-stop = Durdur

## Weekdays & Reading Stats (#25)

# A day of the week, under a bar or over a column of the calendar. Very little room.
weekday-short-1 = Pzt
weekday-short-2 = Sal
weekday-short-3 = Çar
weekday-short-4 = Per
weekday-short-5 = Cum
weekday-short-6 = Cmt
weekday-short-7 = Paz
weekday-long-1 = Pazartesi
weekday-long-2 = Salı
weekday-long-3 = Çarşamba
weekday-long-4 = Perşembe
weekday-long-5 = Cuma
weekday-long-6 = Cumartesi
weekday-long-7 = Pazar
stats-books-count =
    { $count ->
       *[other] { $count } kitap
    }
stats-books-empty-finished = Henüz kitap bitirilmedi.
# In a day of the calendar: minutes or pages. The shortest form.
stats-compact-min = { $minutes } dk
stats-compact-pages = { $pages }s
# The name of the daily goal’s button in the search of Settings.
stats-daily-goal-label = Günlük hedef
stats-days =
    { $count ->
       *[other] { $count } gün
    }
stats-empty-note = Bir kitap açın ve birkaç sayfa okuyun. Okuma süreniz, serileriniz ve geçmişiniz burada görünür.
stats-empty-title = Henüz okuma istatistiği yok
# A choice: every book is listed. Beside it is stats-filter-finished.
stats-filter-all = Tümü
# A choice: only finished books are listed.
stats-filter-finished = Bitenler
# The title of the page that lists only finished books.
stats-books-finished-title = Bitenler
stats-finished-on = { $date } tarihinde bitti
# What the goal counts: pages, or time.
stats-goal-kind-pages = Sayfa
stats-goal-kind-time = Süre
# On the button Stats at the bottom of Home, when enough was read today.
stats-goal-met = Hedef tamamlandı
stats-goal-pages-label =
    { $count ->
       *[other] { $formatted } sayfa
    }
# At the two ends of a scale of grays: less read, more read.
stats-legend-less = Az
stats-legend-more = Çok
stats-no-time-logged = Süre kaydedilmedi
stats-pages =
    { $count ->
       *[other] { $formatted } sayfa
    }
# The title of a month: “March 2025”.
stats-period-month = { $month } { $year }
# At the end of a book’s row: it is no longer in the library.
stats-removed-tag = Kaldırıldı
# A button: deletes the statistics.
stats-reset = Sıfırla
stats-reset-book-title = Okuma istatistikleri sıfırlansın mı?
stats-reset-book-message = { $title } kitabının okuma süresi, sayfaları ve oturumları silinecek. Bitirme tarihleri kalır. Bu geri alınamaz.
stats-reset-done = Okuma istatistikleri sıfırlandı
stats-reset-error = Okuma istatistikleri sıfırlanamadı
stats-save-goal-error = Hedef kaydedilemedi
# Over a bar, here and below: “2h”, “1h 5m”. The shortest form.
stats-short-hours = { $hours }sa
stats-short-hours-min = { $hours }sa { $minutes }dk
# What the statistics are about: tabs, one or two short words.
stats-span-all-time = Tüm zamanlar
stats-span-month = Ay
stats-span-week = Hafta
stats-span-year = Yıl
stats-status-finished = Bitti
# A tab: the list of books.
stats-tab-books = Kitaplar
# Between the thousands of a large number: 1,204.
stats-thousands-sep = .
stats-title = Okuma istatistikleri
# Less than a minute, in the shortest form.
stats-under-min-short = <1dk
# In place of a book’s title.
stats-untitled = Adsız
# Nothing was read.
stats-zero-mins = 0 dk
# The titles of a week and a year; a month’s is its name.
stats-week-this = Bu hafta
stats-week-last = Geçen hafta
stats-weeks-ago =
    { $count ->
        [one] { $count } hafta önce
       *[other] { $count } hafta önce
    }
stats-year-this = Bu yıl
stats-year-last = Geçen yıl
stats-years-ago =
    { $count ->
        [one] { $count } yıl önce
       *[other] { $count } yıl önce
    }
# Beside the title: "21 – 27 Dec", and "28 Dec – 3 Jan" across two months.
stats-week-dates = { $d1 } – { $d2 } { $month }
stats-week-dates-months = { $d1 } { $m1 } – { $d2 } { $m2 }
# The sentence that opens a week. $time is "2 h 54 min" and $book is a book’s
# title, both in bold. It has two lines: a long title is shortened.
stats-week-now = Bu hafta { $time }.
stats-week-now-part =
    Bu hafta { $time }, çoğunlukla { $part ->
        [morning] sabahları
        [afternoon] öğleden sonraları
        [evening] akşamları
       *[night] geceleri
    }.
stats-week-now-book = Bu hafta { $time }, çoğunlukla { $book } ile.
stats-week-now-part-book =
    Bu hafta { $time }, çoğunlukla { $part ->
        [morning] sabahları
        [afternoon] öğleden sonraları
        [evening] akşamları
       *[night] geceleri
    } { $book } ile.
# The same about an earlier week, whose title already says which.
stats-week-past = { $time }.
stats-week-past-part =
    { $time }, çoğunlukla { $part ->
        [morning] sabahları
        [afternoon] öğleden sonraları
        [evening] akşamları
       *[night] geceleri
    }.
stats-week-past-book = { $time }, çoğunlukla { $book } ile.
stats-week-past-part-book =
    { $time }, çoğunlukla { $part ->
        [morning] sabahları
        [afternoon] öğleden sonraları
        [evening] akşamları
       *[night] geceleri
    } { $book } ile.
stats-week-nothing = Bu hafta hiçbir şey okunmadı.
stats-week-nothing-past = O hafta hiçbir şey okunmadı.
# Under the sentence. $streak is stats-days-in-a-row, $pages is stats-pages.
stats-week-line = { $streak }, { $pages }
stats-days-in-a-row =
    { $count ->
        [one] { $count } gün üst üste
       *[other] { $count } gün üst üste
    }
# Under a day’s bar.
stats-today = Bugün
# Over a month: "22 days, 8 in a row". $days is stats-days.
stats-month-line =
    { $days }, { $streak ->
        [one] üst üste { $streak }
       *[other] üst üste { $streak }
    }
# After a large number.
stats-total-hours =
    { $count ->
        [one] saat
       *[other] saat
    }
stats-total-minutes =
    { $count ->
        [one] dakika
       *[other] dakika
    }
stats-year-finished =
    { $count ->
        [one] { $count } kitap bitirildi
       *[other] { $count } kitap bitirildi
    }
# When the statistics begin. $month is "March 2025".
stats-since = Başlangıç: { $month }
# The years before the ones listed.
stats-before-year = { $year } öncesi
# Read while the clock was ahead, in more than one later year.
stats-after-year = { $year } sonrası
stats-when-title = Okuma zamanları
# Parts of the day, under a chart.
stats-part-morning = Sabah
stats-part-afternoon = Öğle
stats-part-evening = Akşam
stats-part-night = Gece
# $weekday is the full name of a day of the week.
stats-habit-morning = En çok: { $weekday }, sabah
stats-habit-afternoon = En çok: { $weekday }, öğleden sonra
stats-habit-evening = En çok: { $weekday }, akşam
stats-habit-night = En çok: { $weekday }, gece
# Under four large numbers: the average for a day read, the longest day, the
# most days in a row, and the books finished.
stats-per-day = günde
stats-longest-day = en uzun gün
stats-most-in-a-row =
    { $count ->
        [one] gün üst üste
       *[other] gün üst üste
    }
stats-books-finished =
    { $count ->
        [one] biten kitap
       *[other] biten kitap
    }
# "3 h 12", among large numbers. $minutes has two digits.
stats-hours-and = { $hours } sa { $minutes }
# A day’s panel: "Wednesday 23", "1 h 10 min, 45 pages", and for each book
# "52 min, 21:18 – 22:10".
stats-day-heading = { $day } { $weekday }
stats-time-pages = { $time }, { $pages }
stats-time-range = { $time }, { $from } – { $to }
# A book’s panel: "Arthur Conan Doyle, 64%", what its numbers are, and when a
# session started: "23 Dec, 12:36".
stats-author-status = { $author }, { $status }
# Under a length of time in large letters: “3 h 12” read.
stats-book-read = okundu
stats-book-days =
    { $count ->
        [one] gün
       *[other] gün
    }
stats-book-pages =
    { $count ->
        [one] sayfa
       *[other] sayfa
    }
# Under a number: words read in a minute.
stats-book-pace = kelime/dk
stats-session-start = { $date }, { $time }
# The daily goal’s panel.
stats-goal-title = Günlük hedef
# Little room: not longer than the English.
stats-goal-note = Ne sayılır, ne kadar
# In place of the daily goal: there is none.
stats-goal-off = Kapalı

## Wi-Fi Transfer Web App (#27)

# Messages of the web page, which opens in a browser. There is more room than on the device.
web-book-added = “{ $title }” eklendi.
web-book-added-as = “{ $title }” eklendi (şu adla kaydedildi: { $filename }).
# How far a book is read, small, under its title, here and in the other web-book-* states.
web-book-done = bitti
web-book-done-rereading = bitti · yeniden okunuyor %{ $percent }
web-book-download-title = { $name } indir
web-book-finished-title = { $date } tarihinde bitti
web-book-gave-up = bırakıldı
web-book-gave-up-progress = bırakıldı · %{ $percent }
web-book-invalid-header = { $name }: Bu dosya geçerli bir { $format } dosyası değil. Diğer dosyalar için Dosyalar sekmesini kullanın.
web-book-new = başlanmadı
web-book-not-supported = { $name }: buraya yalnızca EPUB, PDF, FB2, MOBI, KFX, çizgi roman (CBZ, CBT), Markdown ve metin (TXT) kitapları eklenebilir. Diğer dosyalar için Dosyalar sekmesini kullanın.
# In place of a file’s name in web-book-download-title.
web-book-word = kitap
# Before the button web-choose-files: “Drop books here, or [Choose files]”.
web-books-drop = Kitapları buraya bırakın ya da
web-books-empty = Kitaplıkta henüz kitap yok.
web-books-formats = .epub, .pdf, .fb2, .fbz, .fb2.zip, .mobi, .prc, .azw3, .kfx, .cbz, .cbt, .md, .markdown ve .txt dosyalarını kabul eder.
# A heading over books that aren’t in any folder.
web-books-group-loose = Klasörsüz kitaplar
web-books-group-root-loose = { $root } (klasörsüz)
web-books-group-store-books = Mağaza kitapları
web-books-readonly-back = Uygulama yeniden başlayana kadar kitaplar salt okunur, çünkü uygulamanın verileri Dosyalar sekmesinde değiştirildi. { $device } cihazında Geri’ye, ardından Yeniden başlat’a dokunun.
web-books-search-empty = “{ $query }” ile eşleşen kitap yok.
web-cancel = İptal
web-catalog-add = Katalog ekle
web-catalog-address = Adres
web-catalog-confirm-delete = Bu, kataloğu kaldırır. İndirilen kitaplar kitaplıkta kalır.
web-catalog-delete-failed = Katalog kaldırılamadı.
web-catalog-edit = { $name } düzenle
web-catalog-empty = Henüz katalog yok. Bu { $device } cihazında, Wi-Fi üzerinden kitap indirmek için bir katalog ekleyin.
web-catalog-http-hint = Bu katalog şifrelenmemiş: giriş bilginiz ağda okunabilir.
web-catalog-name = Ad
web-catalog-password = Parola
web-catalog-password-hint = Parola bir daha gösterilmez: kayıtlı parolayı korumak için boş bırakın. Bu sayfa şifrelenmiyor; ağdaki başkaları girişi okuyabilir, bu yüzden yalnızca güvendiğiniz bir ağda girin.
web-catalog-password-placeholder = Kayıtlı (korumak için boş bırakın)
# A field: what kind of catalog it is.
web-catalog-preset = Ön ayar
web-catalog-readonly-back = Uygulama yeniden başlayana kadar kataloglar salt okunur, çünkü uygulamanın verileri Dosyalar sekmesinde değiştirildi. { $device } cihazında Geri’ye, ardından Yeniden başlat’a dokunun.
web-catalog-remove = Kaldır
web-catalog-save = Katalog ekle
web-catalog-save-edited = Katalog kaydedildi.
web-catalog-save-failed = Katalog kaydedilemedi.
web-catalog-saved = “{ $name }” eklendi.
web-catalog-username = Kullanıcı adı
web-choose-dest-first = Önce bir hedef klasör seçin.
web-choose-files = Dosya seç
web-close = Kapat
web-confirm-delete-all-title = “{ $name }” klasörünün tamamı silinsin mi?
web-confirm-delete-book = Bu, kitap dosyasını ve okuma ilerlemenizi { $device } cihazından kaldırır.
web-confirm-delete-dict = Bu, sözlüğü ve dizin önbelleğini { $device } cihazından kaldırır.
web-confirm-delete-file = Bu, dosyayı { $device } cihazından kaldırır.
web-confirm-delete-folder-fallback = Bu, klasörü ve içindeki her şeyi kaldırır.
web-confirm-delete-koreader = KOReader ve tüm ayarları, okuma ilerlemesi ve vurguları silinecek. Bu geri alınamaz.
web-confirm-delete-library = Bu bir kitaplık klasörü ya da bir kitaplık klasörünü içeriyor: içindeki her kitap, okuma ilerlemesiyle birlikte silinir. Bu geri alınamaz.
web-confirm-delete-link = Bu, bağlantıyı { $device } cihazından kaldırır (hedef silinmez).
web-confirm-delete-shot = Bu, ekran görüntüsünü { $device } cihazından kaldırır.
web-confirm-delete-title = “{ $name }” silinsin mi?
web-create = Oluştur
web-deepl-key-hint = Ücretsiz anahtarlar (deepl.com’da ayda 500.000 karaktere kadar) :fx ile biter; Pro anahtarları otomatik algılanır. DeepL’in desteklemediği diller Google Çeviri’ye döner. Anahtarınız yalnızca bu { $device } cihazında saklanır ve sorun raporlarından çıkarılır. Bu sayfa şifrelenmiyor; ağdaki başkaları anahtarı okuyabilir, bu yüzden yalnızca güvendiğiniz bir ağda yapıştırın.
web-deepl-key-label = DeepL API anahtarı
web-deepl-key-placeholder = DeepL API anahtarını yapıştırın (ücretsiz anahtarlar :fx ile biter)
web-deepl-key-removed = DeepL API anahtarı kaldırıldı.
web-deepl-key-saved = DeepL API anahtarı kaydedildi ve DeepL’e geçildi.
web-deepl-paste-first = Önce bir DeepL API anahtarı yapıştırın.
web-deepl-remove = Anahtarı kaldır
web-deepl-save = Anahtarı kaydet
web-deepl-saved-badge = ✓ Kaydedildi
web-delete = Sil
web-delete-book-failed = Kitap silinemedi.
web-delete-dict-failed = Sözlük silinemedi.
web-delete-everything = Her şeyi sil
web-delete-failed = Silinemedi.
web-delete-label = { $name } sil
web-delete-shot-failed = Ekran görüntüsü silinemedi.
web-deleted-item = “{ $name }” silindi.
web-dict-fallback-name = sözlük
web-dict-incomplete = Sözlük dosyaları eksik.
web-dict-installed = { $name } kuruldu.
web-dict-start-failed = Sözlük yüklemesi başlatılamadı.
web-dict-unpacking = açılıyor…
web-dict-unsupported-archive = { $name }: desteklenmeyen arşiv biçimi. Önce açın ya da .zip, .tar.gz veya .tar.bz2 olarak yeniden paketleyin.
web-dict-unsupported-file = { $name }: bir .zip, .tar.gz ya da .tar.bz2 arşivi ya da tek tek StarDict dosyaları gönderin. Diğer dosyalar için Dosyalar sekmesini kullanın.
web-dict-upload-cancelled = Sözlük yüklemesi iptal edildi.
web-dict-upload-incomplete = Sözlük yüklemesi tamamlanmadı. Yeniden deneyin.
web-dict-words =
    { $count ->
       *[other] { $formatted } kelime
    }
# Before the button web-choose-files.
web-dicts-drop = Bir StarDict arşivini ya da tek tek dosyaları buraya bırakın ya da
web-dicts-empty = Henüz kurulu sözlük yok.
web-dicts-formats = .zip, .tar.gz, .tar.bz2 arşivlerini ya da tek tek .ifo/.idx/.dict/.syn dosyalarını kabul eder.
web-dicts-installed =
    { $count ->
       *[other] { $count } sözlük kuruldu
    }
web-dismiss = Kapat
web-download = İndir
web-download-all-zip = Tümünü indir (.zip)
web-download-label = { $name } indir
web-enter-name = Bir ad girin.
# Before the button web-choose-files.
web-files-drop = Dosyaları buraya bırakın ya da
web-files-files-count =
    { $count ->
       *[other] { $count } dosya
    }
web-files-folders-count =
    { $count ->
       *[other] { $count } klasör
    }
web-files-locked-place = Salt okunur: uygulama ya da jailbreak için bunun olduğu gibi kalması gerekiyor. Değiştirmek için geliştirici modunu açın: { $device } cihazında Ayarlar → Genel → Güncellemeler bölümündeki sürüm satırına beş kez dokunun.
web-files-locked-system = Geliştirici modunda bile salt okunur: { $device } sisteminin bunun olduğu gibi kalması gerekiyor.
web-files-live-note-back = Buradaki değişiklikler uygulama yeniden başlayınca geçerli olur: { $device } cihazında Geri’ye, ardından Yeniden başlat’a dokunun. O zamana kadar Kitaplar sekmesi salt okunur.
web-restart-first-back = Değişikliklerin geçerli olması için önce uygulamayı yeniden başlatın: { $device } cihazında Geri’ye dokunun.
web-files-protected = Bu klasörü açabilir ve dosya ekleyebilirsiniz, ama yeniden adlandıramaz, taşıyamaz ya da silemezsiniz: { -app-name } ya da { $device } onu bulunduğu yerde istiyor.
web-files-show-hidden = Gizli dosyaları göster
# Buttons that open a folder, here and to web-files-shortcut-everything.
web-files-shortcut-books = Kitaplar
web-files-shortcut-fonts = Yazı tipleri
web-files-shortcut-dictionaries = Sözlükler
web-files-shortcut-exports = Dışa aktarmalar
web-files-shortcut-screenshots = Ekran görüntüleri
web-files-shortcut-sleep = Uyku resimleri
web-files-shortcut-reports = Raporlar
web-files-shortcut-everything = Her şey
web-folder-create-failed = Klasör oluşturulamadı.
web-folder-created = “{ $name }” klasörü oluşturuldu.
web-folder-empty = Bu klasör boş.
# $files and $folders are web-files-files-count and web-files-folders-count.
web-folder-holds = Bu klasörde { $files } ve { $folders } var ({ $size }). İçindeki her şey silinir.
web-folder-holds-more = Bu klasörde { $files } ve { $folders } dışında da öğeler var ({ $size }). İçindeki her şey silinir.
web-folder-name-placeholder = Klasör adı
web-folder-open-failed = Bu klasör açılamadı.
web-folder-readonly = Bu klasör salt okunur.
web-footer-fork = { -original-name } projesinin bir çatalı
web-footer-source = Kaynak kodu (AGPLv3)
web-gone-body = Bu { $device } cihazında Wi-Fi aktarımını yeniden açın, sonra bu sayfayı yenileyin.
web-gone-title = Wi-Fi aktarımı durdu
web-hl-all = Tüm vurgular
web-hl-all-error = Vurgular yüklenemedi.
web-hl-all-filter-empty = Bu filtrelerle eşleşen vurgu yok.
web-hl-all-results =
    { $count ->
       *[other] { $count } sonuç
    }
web-hl-all-search-label = Tüm vurgularda ara
web-hl-all-search-placeholder = Tüm vurgularda ara…
web-hl-books-count =
    { $count ->
       *[other] { $count } vurgulu kitap
    }
web-hl-bookmarks-count =
    { $count ->
       *[other] { $count } yer imi
    }
# A choice: highlights book by book. The other is web-hl-all.
web-hl-by-book = Kitaba göre
# Filters over the list: only these show.
web-hl-chip-bookmarks = Yer imleri
web-hl-chip-notes = Notlar
web-hl-color-blue = Mavi
web-hl-color-green = Yeşil
web-hl-color-orange = Turuncu
web-hl-color-pink = Pembe
web-hl-color-yellow = Sarı
web-hl-count =
    { $count ->
       *[other] { $count } vurgu
    }
# A button: copies the text.
web-hl-copy = Kopyala
# On the same button, for a moment.
web-hl-copied = Kopyalandı
web-hl-download-label = { $name } için vurguları indir
web-hl-download-title = Markdown vurgularını indir
web-hl-empty = Henüz vurgu yok.
web-hl-filter-label = Vurguları filtrele
web-hl-notes-count =
    { $count ->
       *[other] { $count } not
    }
web-hl-preview-bookmark = Yer imi
web-hl-preview-error = Bu kitabın vurguları yüklenemedi.
web-hl-preview-label = { $name } için vurguları önizle
web-hl-preview-loading = Vurgular yükleniyor…
web-hl-preview-note = Not
web-hl-preview-search-empty = “{ $query }” ile eşleşen vurgu yok.
web-hl-preview-search-label = Bu kitabın vurgularında ara
web-hl-preview-search-placeholder = Vurgularda ara…
web-hl-preview-title = Vurguları önizle
web-hl-preview-untitled = Adsız
web-hl-preview-untitled-chapter = Adsız bölüm
web-hl-search-empty = “{ $query }” ile eşleşen vurgulu kitap yok.
web-hl-show-more = Daha fazla göster ({ $count } kaldı)
web-hl-style-highlight = Vurgu
web-hl-style-strikethrough = Üstü çizili
web-hl-style-underline = Altı çizili
web-hl-view-label = Vurgular görünümü
web-kept-existing = Zaten orada olan dosya korundu: { $name }.
web-loading = Yükleniyor…
web-login-busy = Bir an bekleyip yeniden deneyin.
web-login-locked-back = Çok fazla yanlış kod girildi. Oturum açma kilitlendi: { $device } cihazında Geri’ye dokunun, sonra yeni kod için Wi-Fi aktarımını yeniden açın.
web-login-new-code = Çok fazla deneme yapıldı. { $device } cihazı şimdi yeni bir kod gösteriyor.
web-login-wrong = Bu kod işe yaramadı. { $device } cihazındaki kodu denetleyin.
# Beside the file on its way: how many more wait.
web-more-queued =
    { $count ->
       *[other] { $count } tane daha sırada
    }
web-move = Taşı
web-move-confirm-title = “{ $name }” taşınsın mı?
web-move-dialog-title = “{ $name }” taşı
web-move-failed = Taşınamadı.
web-move-here = Buraya taşı
web-move-label = { $name } taşı
web-needs-documents-move = { $device } kitaplarını “documents” klasöründe tutar: taşınırsa { $device } ana ekranı onları bulamaz.
web-needs-documents-rename = { $device } kitaplarını “documents” klasöründe tutar: adı değiştirilirse { $device } ana ekranı onları bulamaz.
web-needs-koreader-move = KOReader bu klasöre ihtiyaç duyar: taşınırsa KOReader açılmaz.
web-needs-koreader-rename = KOReader bu klasöre ihtiyaç duyar: adı değiştirilirse KOReader açılmaz.
web-needs-library-move-place = Bu bir kitaplık klasörü ya da bir kitaplık klasörünü içeriyor: taşınırsa, yeni yeri Ayarlar → Kitaplık → Klasörler bölümünde eklenene kadar kitapları görünmez.
web-needs-library-rename-place = Bu bir kitaplık klasörü ya da bir kitaplık klasörünü içeriyor: adı değiştirilirse, yeni yeri Ayarlar → Kitaplık → Klasörler bölümünde eklenene kadar kitapları görünmez.
# A button.
web-new-folder-btn = + Yeni klasör
web-new-folder-label = Yeni klasör adı
web-new-name-label = Yeni ad
web-no-folders-here = Burada klasör yok.
web-ok = Tamam
web-provider-google = Google Çeviri
web-rename = Yeniden adlandır
web-rename-confirm-title = “{ $name }” yeniden adlandırılsın mı?
web-rename-dialog-title = “{ $name }” yeniden adlandır
web-rename-failed = Yeniden adlandırılamadı.
web-rename-label = { $name } yeniden adlandır
web-replace = Değiştir
web-replace-body = Bu klasörde bu adla bir dosya zaten var.
web-replace-title = “{ $name }” değiştirilsin mi?
web-save = Kaydet
# Before the choice of a folder.
web-save-to = Şuraya kaydet:
web-search-books-label = Kitaplarda ara
web-search-books-placeholder = Kitaplarda ara…
web-search-highlighted-label = Vurgulu kitaplarda ara
web-settings-catalogs = Kataloglar
web-settings-sync = Eşitleme
web-settings-translation = Çeviri
web-shot-close = Önizlemeyi kapat
web-shot-next = Sonraki ekran görüntüsü
web-shot-prev = Önceki ekran görüntüsü
web-shot-view = { $name } görüntüle
web-shot-viewer-label = Ekran görüntüsü önizlemesi — gezinmek için sol ve sağ oklar, kapatmak için Escape
web-shots-count =
    { $count ->
       *[other] { $count } ekran görüntüsü
    }
web-shots-none = Henüz ekran görüntüsü yok. { $device } cihazında, hızlı ayarlardaki Yakala kutucuğuna dokunun. Görüntü 5 saniye sonra alınır.
# In which order the pictures are, here and in web-shots-oldest.
web-shots-newest = En yeni
web-shots-oldest = En eski
web-shots-sort-label = Ekran görüntülerini sırala
# A field for the number the device shows.
web-signin-code-label = Kod
web-signin-connect = Bağlan
web-signin-prompt = { $device } cihazınızda görünen kodu girin.
web-signin-warning = Bu sayfa şifrelenmiyor: Wi-Fi aktarımını yalnızca güvendiğiniz bir ağda kullanın.
web-size-b = { $value } B
web-size-gb = { $value } GB
web-size-kb = { $value } KB
web-size-mb = { $value } MB
web-status-battery = %{ $percent } pil
web-status-battery-charging = %{ $percent } pil, şarj oluyor
# At the top of the page: how much storage is free.
web-status-free = { $size } boş
web-sync-address = Sunucu adresi
web-sync-address-needs-password = Yeni sunucu için parolayı yeniden girin.
web-sync-enter-password = Önce parolayı girin.
web-sync-http-hint = Bu sunucu şifrelenmemiş: giriş bilginiz ve konumlar ağda okunabilir.
web-sync-koreader-hint = KOReader’ın herkese açık sunucusu { $device } cihazında seçilir, bu yüzden adres kullanılmaz.
web-sync-crosspoint-hint = CrossPoint Sync’in barındırılan sunucusu { $device } cihazında seçilir, bu yüzden adres kullanılmaz.
web-sync-readest-hint-place = Readest oturumu { $device } cihazında açılır: Ayarlar → Eşitleme → Telefon ve diğer e-okuyucular.
web-sync-readest-signed-in-hint-place = Readest oturumu açık. Oturum { $device } cihazında açılır ve yine orada kapatılır: Ayarlar → Eşitleme → Telefon ve diğer e-okuyucular.
web-sync-login = İlerleme eşitlemesi girişi
web-sync-mode-off-place = İlerleme eşitlemesi kapalı. { $device } cihazında açın ve sunucuyu seçin: Ayarlar → Eşitleme → Telefon ve diğer e-okuyucular.
web-sync-mode-on-place = Eşitlemeyi { $device } cihazında açıp kapatın ve sunucuyu orada seçin: Ayarlar → Eşitleme → Telefon ve diğer e-okuyucular.
web-sync-password = Parola
web-sync-password-hint = Parolanın yalnızca özeti bu { $device } cihazında saklanır ve bir daha gösterilmez: kayıtlı parolayı korumak için boş bırakın. Bu sayfa şifrelenmiyor; ağdaki başkaları girişi okuyabilir, bu yüzden yalnızca güvendiğiniz bir ağda girin.
web-sync-password-placeholder = Kayıtlı (korumak için boş bırakın)
web-sync-readonly-back = Uygulama yeniden başlayana kadar eşitleme ayarları salt okunur, çünkü uygulamanın verileri Dosyalar sekmesinde değiştirildi. { $device } cihazında Geri’ye, ardından Yeniden başlat’a dokunun.
web-sync-save-failed = Eşitleme ayarları kaydedilemedi.
sync-web-address-too-long = Adres çok uzun.
sync-web-address-spaces = Adreste boşluk olamaz.
sync-web-address-scheme = Adresi https:// ya da http:// ile başlatın.
sync-web-address-needs-password = Yeni sunucu için parolayı yeniden girin.
sync-web-invalid-username = Geçersiz kullanıcı adı.
sync-web-password-empty = Bir parola girin.
sync-web-password-too-long = Parola çok uzun.
web-sync-saved = Eşitleme girişi kaydedildi. Denetlemek için { $device } cihazında Bağlantıyı sına’ya dokunun.
web-sync-username = Kullanıcı adı
# Tabs of the page.
web-tab-books = Kitaplar
web-tab-dictionaries = Sözlükler
web-tab-files = Dosyalar
web-tab-highlights = Vurgular
web-tab-screenshots = Ekran görüntüleri
web-tab-settings = Ayarlar
web-translate-hint-deepl = DeepL ({ $tier }) desteklenen diller için etkin; diğer diller Google Çeviri’ye döner.
web-translate-hint-deepl-no-key = DeepL seçili, ama henüz API anahtarı kaydedilmedi. Aşağıya bir tane yapıştırana kadar Google Çeviri kullanılıyor.
web-translate-hint-google = Google Çeviri etkin. API anahtarı gerektirmeden hazır çalışır.
web-translate-readonly-back = Uygulama yeniden başlayana kadar çeviri ayarları salt okunur, çünkü uygulamanın verileri Dosyalar sekmesinde değiştirildi. { $device } cihazında Geri’ye, ardından Yeniden başlat’a dokunun.
web-translate-save-failed = Çeviri ayarları kaydedilemedi.
web-translate-switched-deepl = DeepL’e geçildi.
web-translate-switched-google = Google Çeviri’ye geçildi.
web-translation-provider = Çeviri sağlayıcısı
web-upload-cancelled = { $name } iptal edildi.
web-upload-failed-status = Yükleme başarısız ({ $status }).
web-upload-incomplete = { $name }: yükleme tamamlanmadı. Yeniden deneyin.
web-uploaded-file = { $name } yüklendi.
# The name of the file follows it.
web-uploading = Yükleniyor

## Text Sheet, Book Menu, Layout, Reader, Search & Notes (#29)

# A button on the bar over a book: opens the choice of font and size.
text-sheet-tab-text = Metin
# A part of the panel Text, as “Size” and “Lines” are.
text-sheet-font = Yazı tipi
text-sheet-word-spacing = Kelime aralığı
# How lines are aligned: as the book says, at the left, or at both sides.
text-sheet-align-book = Kitap
text-sheet-align-left = Sola
text-sheet-align-justify = İki yana
# How paragraphs are told apart, here and to text-sheet-para-both: as the book says, by an indented
# first line, by a space between them, or by both.
text-sheet-para-book = Kitap
text-sheet-para-indent = Girinti
text-sheet-para-spaced = Aralıklı
text-sheet-para-both = Her ikisi
# A size of letters, in points.
text-sheet-pt = { $value } pt
# The font that is in the book.
font-publisher = Yayıncının yazı tipi
# In place of the list of fonts.
font-loading = Yazı tipleri yükleniyor…
font-more = Daha fazla yazı tipi…
# Shows the next fonts in the same panel.
font-more-shown = Daha fazla yazı tipi
font-get-more = Yazı tipi indir
# The reading bar, at the bottom while the Book Menu is open. Two short
# texts share each of its lines: keep them short.
reading-bar-chapter-pages-left =
    { $count ->
        [one] Bölümde { $count } sayfa kaldı
       *[other] Bölümde { $count } sayfa kaldı
    }
reading-bar-chapter-last-page = Bölümün son sayfası
# A book with too many chapters to show each: "1,204 of 2,400, 2 pages left".
# $left is reader-bar-pages-left.
reading-bar-chapter-count-left = { $number } / { $total }, { $left }
reading-bar-chapter-count = { $number } / { $total }
# A book without chapters: "Page 107", and "of 565" under it.
reading-bar-page = Sayfa { $page }
reading-bar-of-pages = toplam { $total }
# The time left in the book.
reading-bar-time-left = { $time } kaldı
# Buttons on the bar over a book, here and to reader-menu-layout. One word.
reader-menu-contents = İçindekiler
reader-menu-notes = Notlar
reader-menu-view = Sayfa
reader-menu-layout = Düzen
# The Text, View and Layout panels in a book. Each label is on a small tile:
# keep it short. The numbers are under their value.
text-panel-weight = Kalınlık
# Under the number, and on the button for the part of the panel with it. The
# other parts are "Font" and "Lines".
text-panel-size = Boyut
# Line spacing.
text-panel-line-spacing = Aralık
text-panel-paragraphs = Paragraflar
# The space between paragraphs, with Spaced or Both.
text-panel-gap = Aradaki boşluk
text-panel-lines = Satırlar
text-panel-hyphens = Heceleme
# Over the next three: what of the book’s own formatting is kept.
text-panel-keep = Kitaptan koru
text-panel-keep-margins = Kenarlar
# Line spacing.
text-panel-keep-spacing = Aralık
text-panel-keep-styles = Stiller
layout-panel-one-more-line = Bir satır daha sığdır
layout-panel-progress-line = İlerleme çizgisi
layout-panel-margins = Kenarlar, mm
layout-panel-reset-margins = Kenarları sıfırla
# What a part of the top or bottom bar can show, under "Chapter", "Book" and
# "Kindle", each over its value now. "Page" is over "26 / 37".
layout-part-chapter = Bölüm
layout-part-book = Kitap
layout-part-kindle = Kindle
layout-part-title = Başlık
layout-part-title-pages-left = Başlık, kalan sayfa
# The pages left after a chapter’s title: "A Case of Identity, 12 left".
layout-part-left =
    { $count ->
        [one] { $count } kaldı
       *[other] { $count } kaldı
    }
layout-part-pages-left = Kalan sayfa
layout-part-page = Sayfa
layout-part-time-left = Kalan süre
# The clock, over the time now: "21:47" and "9:47 PM". Very short.
layout-part-24-hours = 24 sa
layout-part-12-hours = 12 sa
# The value under "Nothing".
layout-part-empty = boş
# What the panel shows, here and in layout-bar-bottom: the bar at the top or the bottom of a page.
layout-bar-top = Üst çubuk
layout-bar-bottom = Alt çubuk
# The free space beside, over and under the text. One word.
layout-margin-side = Yan
layout-margin-top = Üst
layout-margin-bottom = Alt
# Where the progress line is: nowhere, at the top, or at the bottom of a page.
layout-progress-off = Kapalı
layout-progress-top = Üst
layout-progress-bottom = Alt
# A tile: this part of the bar stays empty.
layout-picker-nothing = Yok
# A switch: small marks on the progress line.
layout-chapter-marks = Bölüm işaretleri
layout-chapter-marks-note = Bölümlerin başladığı yerler.
layout-two-pages = Yatayda iki sayfa
# While it works, here and in reader-laying-out.
reader-opening-book = Kitap açılıyor
reader-laying-out = Sayfalar düzenleniyor…
# In place of the title of a book that has none.
reader-book-fallback = Kitap
reader-save-place-error = Yeriniz kaydedilemedi
reader-save-text-error = Metin ayarları kaydedilemedi
reader-open-picture-error = Bu resim açılamadı
reader-no-panels-found = Bu sayfada kare bulunamadı
reader-select-text-error = Metin seçilemedi
reader-highlight-style-error = Vurgu stili kaydedilemedi
reader-save-dict-set-error = Bu kitap için sözlük seti kaydedilemedi
reader-save-wiki-lang-error = Bu kitap için Vikipedi dili kaydedilemedi
reader-save-translate-lang-error = Çeviri dili kaydedilemedi
reader-save-translate-service-error = Çeviri hizmeti kaydedilemedi
reader-save-card-size-error = Kart boyutu kaydedilemedi
# A tile that goes back to the place left before.
reader-way-back = Geri
# On a tile that goes back there, beside an arrow.
reader-way-page = Sayfa { $page }
# On a tile: from one panel of a comic back to its whole page.
reader-whole-page = Tüm sayfa
# A place another device sent. $device is its name.
reader-way-device = { $device }: sayfa { $page }
# How long a book took. $time is like "6 h 12 min".
end-read-over-days =
    { $time }, { $days } { $days ->
        [one] günde
       *[other] günde
    }
# Tiles at the end of a book: to Home, and the next book in the folder.
end-home = Ana sayfa
end-next-in-folder = Bu klasörde sıradaki
end-finished = Bitti
offer-lost = KOReader konumunuz bulunamadı. Başlangıçta açıldı.
# In place of a device’s name in reader-way-device: “Another device: page 12”.
offer-another-device = Başka bir cihaz
# The book was read further there. $device is a device’s own name, or KOReader.
offer-is-ahead = { $device } daha ileride
offer-is-behind = { $device } daha geride
offer-amazon-ahead = Amazon okuyucusu daha ileride
offer-amazon-behind = Amazon okuyucusu daha geride
# A device whose name isn’t known, here and below.
offer-other-ahead = Başka bir cihaz daha ileride
offer-other-behind = Başka bir cihaz daha geride
# The place on the other device.
offer-page = Sayfa { $page }, %{ $percent }
# The two answers: open that page, or not.
offer-go-there = Oraya git
offer-stay-here = Burada kal
# The buttons under a picture shown full screen.
image-smaller = Küçült
# The whole picture shows. The button is white then.
image-fit = Sığdır
# Under "2×": back to the whole picture.
image-fit-again = Yine sığdır
image-bigger = Büyüt
# A quarter turn.
image-turn = Döndür
# Cuts the empty edges off.
image-trim = Kırp
bookmark-remove-question = Yer imi kaldırılsın mı?
# $note is the first words of it.
bookmark-remove-note = Notu da silinir: “{ $note }”
bookmark-remove-several = Bu sayfanın yer imleri kaldırılsın mı?
bookmark-remove-several-note = Yazılan not da silinir: “{ $note }”
bookmark-remove-action = Kaldır
highlight-remove-question = Vurgu kaldırılsın mı?
# $note is the first words of it.
highlight-remove-note = Notu da silinir: “{ $note }”
# The title of the page that searches in a book.
search-page-title = Ara
search-placeholder = Kelime ya da ifade
# A button: back to the list of what was found.
search-results = Sonuç
# A button on the bar over the page: end the search and keep reading here.
search-stay = Burada kal
search-counter = { $current } / { $total }
# The bar over the page when it is small: "Hosmer, 1 of 23".
search-bar-small = { $query }, { $counter }
search-failed = Bu kitapta arama yapılamadı
search-nothing-line = Başka bir kelime ya da daha az harf deneyin.
search-searching = Aranıyor… %{ $percent }
search-found-so-far =
    { $count ->
        [one] { $count } bulundu, %{ $percent }
       *[other] { $count } bulundu, %{ $percent }
    }
# How many times the words are in the book.
search-found =
    { $count ->
        [one] { $count } bulundu
       *[other] { $count } bulundu
    }
search-first-matches =
    { $count ->
       *[other] İlk { $count } eşleşme
    }
# The title of the page with highlights, notes and bookmarks.
notes-title = Notlar
# The title of the page to write a note on.
notes-note-title = Not
notes-bookmark-label = Yer imi
# What an entry in Notes is, where it has no chapter; so is notes-bookmark-label.
notes-highlight-label = Vurgu
bookmark-not-ready = Yer imleri henüz hazır değil. Birazdan yeniden deneyin.
notes-not-ready = Vurgular henüz kaydedilemiyor. Birazdan yeniden deneyin.
notes-highlight-missing = Bu vurgu artık burada değil.
# What the list shows, here and to notes-filter-bookmarks.
notes-filter-all = Tümü
notes-filter-highlights = Vurgular
notes-filter-bookmarks = Yer imleri
# Buttons, here and in notes-export.
notes-import = İçe aktar
# Over the choice between notes-filter-bookmarks, -highlights and -all.
notes-show-label = Göster
notes-export = Dışa aktar
notes-exporting = Dışa aktarılıyor…
notes-exported-to = { $path } konumuna aktarıldı
notes-export-error = Dışa aktarılamadı: { $error }
notes-open-page = Sayfayı aç: { $page }
# Buttons about one highlight or bookmark, here and to notes-delete-note.
notes-remove = Kaldır
notes-add-note = Not ekle
notes-edit-note = Notu düzenle
notes-delete-note = Notu sil
# Asked when a note is closed with changes. Its answers are action-save and
# notes-leave-it, which drops them.
notes-keep-written = Yazılanlar kaydedilsin mi?
notes-leave-it = Kaydetme
# A button: changes where the highlight starts and ends.
notes-adjust = Ayarla
notes-retry-saving = Kaydetmeyi yeniden dene
notes-koreader-path-placeholder = KOReader meta veri yolu
notes-write-placeholder = Bir not yazın
# In place of a page’s number, while it is looked for.
notes-locating = Konum bulunuyor…
# In place of a page’s number: the passage isn’t found in the book.
notes-unresolved = Çözülmemiş
notes-unresolved-count =
    { $count ->
        [one] { $count } not kitapta bulunamadı
       *[other] { $count } not kitapta bulunamadı
    }
notes-blank-page = Metni olmayan bir sayfa
# A screen page with the printed book’s page beside it, after "Page ".
notes-page-and-book = { $screen } (kitapta { $book })
# In the panel about an entry: "Page 10, 24 December". $place is
# reading-bar-page, notes-unresolved or notes-locating.
notes-place-and-date = { $place }, { $date }
# annotation-style-strikethrough where that is too long.
notes-strike-short = Çizili
notes-no-highlights-in-color = Bu renkte vurgu yok
notes-empty-highlights = Henüz vurgu yok
notes-empty-bookmarks = Henüz yer imi yok
notes-empty-title = Henüz not yok
notes-empty-hint = Vurgulamak için kelimeyi basılı tutup sürükleyin. Yer imi eklemek için sayfanın sağ üst köşesine dokunun.
# The same where a tap on the corner does nothing. Bookmark is the button with that name.
notes-empty-hint-menu = Vurgulamak için kelimeyi basılı tutup sürükleyin. Sayfaya yer imi eklemek için menüden Yer imi’ni seçin.
# The two again for a PDF or a comic, which has no highlights.
notes-empty-bookmark-hint = Yer imi eklemek için sayfanın sağ üst köşesine dokunun.
notes-empty-bookmark-hint-menu = Sayfaya yer imi eklemek için menüden Yer imi’ni seçin.
notes-loading = Notlar yükleniyor…
notes-load-error = Vurgular yüklenemedi: { $error }
# Short messages, here and in notes-removed.
notes-saved = Kaydedildi
notes-removed = Kaldırıldı
notes-saved-after-retry = Yeniden denemeden sonra kaydedildi
notes-save-error = Vurgular ve notlar kaydedilemedi: { $error }
notes-bookmark-error = Sayfaya yer imi eklenemedi: { $error }
notes-limit-note = Bir not en fazla { $limit } karakter tutabilir.
notes-import-validating = Okunuyor ve doğrulanıyor…
notes-import-error =
    Bu içe aktarma önizlenemedi: { $error }

    Devam etmek için yeniden önizleyin.
notes-import-nothing = Bu kitap için KOReader notu bulunamadı.
notes-import-path-changed = Yol değişti. İçeriğini görmek için yeni dosyayı önizleyin.
notes-import-choose-file = Bir metadata.epub.lua dosyası seçin ve içe aktarmayı önizleyin.
notes-import-confirm = İçe aktarmayı onayla
notes-import-preview = İçe aktarmayı önizle
notes-import-text-changed = Metin düzeni değişti. İçe aktarmayı yeniden önizleyin.
notes-import-highlights-changed = Vurgular değişti. İçe aktarmayı yeniden önizleyin.
notes-import-summary =
    Yeni: { $highlights ->
       *[other] { $highlights } vurgu
    }, { $bookmarks ->
       *[other] { $bookmarks } yer imi
    } · { $duplicates } zaten içe aktarılmış · { $unresolved } çözülmemiş · { $unsupported } desteklenmiyor
notes-import-unresolved-highlights = Çözülmemiş vurgular sayfasız içe aktarılır.
notes-import-unresolved-bookmarks = Çözülmemiş yer imleri dışarıda bırakılır.
notes-import-one-way = Tek yönlü içe aktarma. KOReader dosyaları değişmeden kalır.
# Buttons while a selection goes over several pages: to the page before, and to the next.
extend-page-back = Önceki sayfa
extend-page-on = Sonraki sayfa
# Says how to select more, in a short line over the page’s buttons.
extend-hint = Bir ucu sürükleyin ya da sayfayı çevirin
# Buttons that end the selection, here and to extend-cancel.
extend-done = Tamam
extend-save = Kaydet
extend-cancel = İptal

## Home, Books, Library & Book Details (#31)

# A button.
common-delete = Sil
# In place of an author’s name.
book-author-unknown = Yazar bilinmiyor
book-details-amazon = Amazon okuyucusunda açılır.
# Names of facts on a book’s page, here and to book-fact-title; what each is stands beside it.
book-fact-author = Yazar
book-fact-days-read = Okunan gün
book-fact-file = Dosya
book-fact-first-read = İlk okunma
book-fact-format = Biçim
book-fact-language = Dil
book-fact-metadata-error = Meta veri hatası
# How fast the book is read.
book-fact-pace = Okuma hızı
book-fact-pace-value = dakikada { $pace } kelime
book-fact-pages-read = Okunan sayfa
book-fact-series = Seri
# Reading, finished and so on.
book-fact-status = Durum
book-fact-status-pinned = { $status } (Ana sayfaya sabitlendi)
book-fact-status-removed = { $status } (Ana sayfadan kaldırıldı)
book-fact-time-read = Okuma süresi
book-fact-title = Başlık
book-stats-heading = Okuma istatistikleri
# The value of Status on a book’s page: “Finished · 23 Nov 2026”.
book-status-finished = Bitti
# After book-status-finished: “Finished · 23 Nov 2026 · re-reading 34%”.
book-status-rereading = yeniden okunuyor %{ $percent }
# Under a new book on Home. $when is clock-ago-* or a date.
home-added = Eklendi: { $when }
# A button at the bottom of Home.
home-card-library = Kitaplık
# A button at the bottom of Home: opens the reading stats. One short word.
home-card-stats-short = İstatistik
home-catalogs-line = Kataloglardan kitap indirin
home-choose-folders = Klasörleri seç
home-choose-folders-line = Kitaplar zaten bu { $device } cihazındaysa
home-empty-formats = EPUB, PDF, FB2, MOBI, AZW3, KFX, çizgi roman, Markdown ve metin dosyaları okunabilir.
home-empty-line = Kitaplar burada olacak
home-empty-title = Henüz kitap yok
home-folder-missing = { -app-name } kitaplık klasörünüzü bulamıyor. Adı değiştirilmiş, taşınmış ya da silinmiş olabilir.
home-looking-line = Burada görünecekler
home-looking-note = Çok kitap varsa bu birkaç dakika sürebilir.
home-looking-title = Kitaplar aranıyor
home-open-library-prompt = Okumaya başlamak için Kitaplık’tan bir kitap açın
home-page-of = Sayfa { $page } / { $pages }
home-send-books = Wi-Fi üzerinden kitap gönder
home-send-books-line = Telefondan ya da bilgisayardan
# Beside the cover of a book that isn’t started.
home-start-reading = Okumaya başla
# Minutes read today and the goal: “12/45”.
home-stats-goal-min-short = { $done }/{ $goal }
home-time-left = { $time } kaldı
# The name of the page Home, on the bar at the bottom.
home-title = Ana sayfa
# A book of a series, on Home.
home-volume = Cilt { $number }
# Under a book on Home, in place of how far it is read.
home-book-finished = Bitti
nav-goal-min = { $done } / { $goal } dk
nav-goal-pages =
    { $count ->
        [one] { $done } / { $goal } sayfa
       *[other] { $done } / { $goal } sayfa
    }
# A button while selecting books and folders: selects all of them.
library-action-all = Tümü
# Commands on held or selected books and folders, here and to library-action-synopsis. One word each.
library-action-delete = Sil
library-action-details = Ayrıntılar
# A button on held or selected books that marks them. It is black when they are finished: another
# tap takes that back.
library-action-finished = Bitti
# A button on a held book: stopped reading without finishing it. Black when it is so.
library-action-gave-up = Bırakıldı
library-action-move = Taşı
library-action-open = Aç
library-action-select = Seç
library-action-synopsis = Özet
# A button: to the page before.
library-back = Geri
# Headings in the panel that says what the library shows, here and to library-browse-sort.
library-browse-by = Gruplama
library-browse-files = Klasörler ve dosyalar
library-browse-show = Göster
library-browse-sort = Sırala
# A button: a book with the same name is there already, and both stay.
library-clash-keep-both = İkisini de tut
library-count-finished =
    { $count ->
        [one] { $count } bitti
       *[other] { $count } bitti
    }
library-count-items =
    { $count ->
       *[other] { $count } öğe
    }
library-count-other-files =
    { $count ->
       *[other] { $count } başka dosya
    }
# While the contents of a folder are counted.
library-counting = Sayılıyor…
library-delete-book-error = Kitap silinemedi: { $error }
library-delete-book-text = Kitap, okuma konumuyla birlikte bu { $device } cihazından silinir.
library-delete-folder-books =
    { $count ->
        [one] Klasör ve içindeki { $count } kitap, okuma konumuyla birlikte bu { $device } cihazından silinir.
       *[other] Klasör ve içindeki { $count } kitap, okuma konumlarıyla birlikte bu { $device } cihazından silinir.
    }
# For a folder without books; $items is library-list-and.
library-delete-folder-files = Klasör ve içindeki her şey bu { $device } cihazından silinir: { $items }.
library-delete-folder-nothing =
    { $count ->
        [0] Klasör boş. Bu { $device } cihazından silinir.
        [1] Klasör ve içindeki boş klasör bu { $device } cihazından silinir.
       *[other] Klasör ve içindeki { $count } boş klasör bu { $device } cihazından silinir.
    }
# $error is a technical reason; $books is browse-count-books.
library-delete-folder-partial = { $error }. Durmadan önce silinen: { $books }
# After library-delete-folder-books: the folders and other files in it.
library-delete-folder-rest = İçindeki diğer öğeler: { $items }.
# $items is library-list-and: "1 folder and 4 books". $books is how many books that is.
library-delete-several-text =
    { $books ->
        [0] Bunlar bu { $device } cihazından silinir: { $items }.
        [1] Bunlar, kitabın okuma konumuyla birlikte bu { $device } cihazından silinir: { $items }.
       *[other] Bunlar, kitapların okuma konumlarıyla birlikte bu { $device } cihazından silinir: { $items }.
    }
# Books and folders; $count is 2 or more.
library-delete-several-title =
    { $count ->
        [one] { $count } öğe silinsin mi?
       *[other] { $count } öğe silinsin mi?
    }
library-delete-title = “{ $name }” silinsin mi?
library-deleted-book-keep-sidecar = “{ $name }” silindi, ama KOReader verisi kaldırılamadı
# $items is library-count-items: “3 items”.
library-deleted-items = { $items } silindi
# $books is browse-count-books: how many of the books’ KOReader data couldn’t be deleted.
library-deleted-items-sidecars = { $items } silindi · KOReader verileri korundu: { $books }
library-deleted-name = “{ $name }” silindi
# While it works, here and in the other short texts with “…”.
library-deleting = Siliniyor…
library-empty-folder = Bu klasör boş
library-empty-folder-line = Buraya kitap taşımak için kitaplıkta kitabı basılı tutup Taşı’yı seçin.
# In place of a list, here and in library-empty-group and library-empty-series.
library-empty-genres = Tür yok. Türler kitapların kendi etiketlerinden gelir: EPUB konuları, calibre etiketleri, Markdown etiketleri.
library-empty-group = Bu grup boş
library-empty-series = Seri yok. Seriler EPUB, FB2 ve calibre meta verilerinden gelir.
library-finding-books = Kitaplar bulunuyor
library-finish-body =
    { $count ->
        [one] Henüz bitmemiş { $count } kitap bitti olarak işaretlenecek. Okuma konumu korunur.
       *[other] Henüz bitmemiş { $count } kitap bitti olarak işaretlenecek. Okuma konumları korunur.
    }
library-finish-body-uncounted = Henüz bitmemiş kitaplar bitti olarak işaretlenecek. Okuma konumları korunur.
# Books and folders; $count is 2 or more. The answers are library-finish-answer and library-leave-as-is.
library-finish-several-title =
    { $count ->
        [one] { $count } öğe bitti mi?
       *[other] { $count } öğe bitti mi?
    }
library-finish-title = “{ $name }” bitti mi?
# The answer that does it, under library-finish-title.
library-finish-answer = Bitti
library-finished-of = Biten: { $finished } / { $books }
# Short messages, here and in library-folder-renamed.
library-folder-created = Klasör oluşturuldu
library-folder-renamed = Klasörün adı değiştirildi
# What became of a book: stopped reading without finishing it.
library-gave-up = Bırakıldı
library-go-to-a-letter = Harfe git
library-go-to-a-page = Sayfaya git
# Under the name of a held book: where it is.
library-held-in = Yeri: { $place }
# Under Delete: changes nothing.
library-keep = Kalsın
library-leave-as-is = Öyle kalsın
# The last two parts of a list; $first can be several with commas: "1 folder, 4 books and 2 other files".
library-list-and = { $first } ve { $last }
library-loading-states = Okuma durumları yükleniyor…
# Short messages after a book is marked, here and to library-marked-unfinished.
library-marked-gave-up = Bırakıldı olarak işaretlendi
library-marked-finished = Bitti olarak işaretlendi
library-marked-books-finished =
    { $count ->
        [one] { $count } kitap bitti olarak işaretlendi
       *[other] { $count } kitap bitti olarak işaretlendi
    }
library-marked-books-unfinished =
    { $count ->
        [one] { $count } kitap bitmemiş olarak işaretlendi
       *[other] { $count } kitap bitmemiş olarak işaretlendi
    }
# $name is a folder, an author or a series, here and below.
library-marked-books-finished-in =
    { $count ->
        [one] “{ $name }”: { $count } kitap bitti olarak işaretlendi
       *[other] “{ $name }”: { $count } kitap bitti olarak işaretlendi
    }
library-marked-books-unfinished-in =
    { $count ->
        [one] “{ $name }”: { $count } kitap bitmemiş olarak işaretlendi
       *[other] “{ $name }”: { $count } kitap bitmemiş olarak işaretlendi
    }
library-marked-unfinished = Bitmemiş olarak işaretlendi
library-marking-progress = “{ $name }” işaretleniyor…
library-marking-several = İşaretleniyor…
library-missing-folders-hint =
    { $count ->
        [1] Klasörleri yeniden seçin ya da klasör geri geldiyse yeniden tarayın.
       *[other] Klasörleri yeniden seçin ya da klasörler geri geldiyse yeniden tarayın.
    }
library-missing-folders-line1 =
    { $count ->
        [1] { -app-name } “{ $paths }” kitaplık klasörünü bulamıyor. Adı değiştirilmiş, taşınmış ya da silinmiş olabilir.
       *[other] { -app-name } “{ $paths }” kitaplık klasörlerini bulamıyor. Adları değiştirilmiş, taşınmış ya da silinmiş olabilir.
    }
# In place of a folder’s number of books: it is moved itself, or the folder it is in is.
library-move-being-moved = Taşınıyor
library-move-cancelled =
    { $skipped ->
        [0] { $total } öğeden { $moved } tanesi taşındı · geri kalanı yerinde bırakıldı
       *[other] { $total } öğeden { $moved } tanesi taşındı · { $skipped } atlandı · geri kalanı yerinde bırakıldı
    }
# What is asked, on the bar at the bottom.
library-move-choose = Klasör seçin
# A button.
library-move-here = Buraya taşı
# In place of a folder’s number of books: what is moved is in it already.
library-move-it-is-here = Zaten burada
# In place of “Move … to …” once the folder chosen has all that is moved already: only New folder works there.
library-move-new-folder-in = { $folder } içinde yeni klasör
library-move-one = Taşı: { $name }
library-move-one-to = Taşı: { $name } → { $folder }
library-move-several-to =
    { $count ->
        [one] Taşı: { $count } öğe → { $folder }
       *[other] Taşı: { $count } öğe → { $folder }
    }
library-move-they-are-here = Zaten buradalar
# The page to choose a folder on.
library-move-to = Şuraya taşı
library-moved-items =
    { $skipped ->
        [0] { $items } taşındı
       *[other] { $items } taşındı · { $skipped } atlandı
    }
# A button and a title.
library-new-folder-title = Yeni klasör
# In place of a number of books.
library-no-books-short = Kitap yok
# A button at the end of a book, which marks it as finished by itself: takes that back.
library-not-finished = Bitmedi
# A button on a held book: take it off Home. Two short words at most.
library-off-home = Buradan çıkar
# A short message: the open book’s file is gone.
library-open-book-removed = Kitap kaldırıldı
library-open-state-unreadable = Bu kitabın kayıtlı konumu okunamadı. Birazdan yeniden deneyin.
# Why is on the line under it.
library-cannot-open = “{ $name }” açılamıyor
library-looking = Kitaplar aranıyor…
# A group of the books that fit in no other.
library-other-books = Diğer kitaplar
# A button on a held book: keep it on Home.
library-pin = Sabitle
library-pin-limit = En fazla { $max } kitap sabitlenebilir. Önce birinin sabitlemesini kaldırın.
# Short messages, here and in library-removed-from-home.
library-pinned = Ana sayfaya sabitlendi
library-removed-from-home = Ana sayfadan kaldırıldı
# A button on a held folder: one short word.
library-rename = Adlandır
# A button: looks for books once more.
library-rescan = Yeniden tara
# Under library-same-name-title, where only a book’s KOReader data has that name.
library-same-name-data = Yalnızca KOReader verileri
library-same-name-file = Bu adda bir dosya
library-same-name-folder = Bu adda bir klasör
# A switch: the next answer counts for the rest too.
library-same-name-others = Diğerleri için de aynısı
library-same-name-progress = Taşınan: { $moved } / { $total }
library-same-name-skip = Bunu atla
library-same-name-stop = Burada dur
library-same-name-title = { $name } orada zaten var
library-save-choices-error = Sıralama ve görünüm kaydedilemedi: { $error }
library-save-nav-error = Kitaplık gezinmesi kaydedilemedi: { $error }
library-save-status-error = Kitap durumu kaydedilemedi: { $error }
# A heading over earlier searches.
library-search-before = Önceki aramalar
# A heading over the parts of the library to search.
library-search-in = Aranacak yer
# Over the covers of the newest books, while nothing is typed.
library-search-lately = Son eklenenler
library-search-nothing = Sonuç bulunamadı
# $place is the folder, author, series or genre Search was opened in.
library-search-nothing-in = { $place } içinde sonuç bulunamadı
# A button under library-search-nothing-in.
library-search-everywhere = Tüm kitaplarda ara
library-search-nothing-line = Daha az harf ya da başka bir başlık veya yazar deneyin.
library-search-placeholder = Başlık, yazar, seri ya da tür
# A button: takes an earlier search off the list.
library-search-remove = Kaldır
library-search-remove-all = Tümünü kaldır
# A title and a button.
library-search-title = Ara
library-selection-changed = Seçim değişti; yeniden seçin
library-selection-count =
    { $count ->
       *[other] { $count } seçili
    }
library-selection-hint = Eklemek için bir kitaba ya da klasöre dokunun
library-series-line = { $author }, { $books }
# At the end of a book’s row in the library, in place of its percentage.
library-row-finished = Bitti
library-synopsis-empty = Bu kitabın özeti yok
library-synopsis-empty-sheet = Bu kitabın özeti yok.
library-synopsis-error = Özet okunamadı: { $error }
# The name of the page Library.
library-title = Kitaplık
library-unfinish-body =
    { $count ->
        [one] { $count } kitap bitmemiş olarak işaretlenecek. Okumanın kaldığı yerden açılır.
       *[other] { $count } kitap bitmemiş olarak işaretlenecek. Her biri okumanın kaldığı yerden açılır.
    }
library-unfinish-body-uncounted = Kitaplar bitmemiş olarak işaretlenecek. Her biri okumanın kaldığı yerden açılır.
library-unfinish-title = Henüz bitmedi mi?
# The answer that does it, under library-unfinish-title.
library-unfinish-answer = Bitmedi
library-unpinned = Ana sayfadan sabitlemesi kaldırıldı
# A short message after Rescan.
library-updated = Kitaplık güncellendi
# How the library looks: as covers, or as a list.
library-view-covers = Kapaklar
library-view-list = Liste
