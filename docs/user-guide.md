# Verso User Guide

Verso is a fast, modern e-reader for jailbroken Kindles. This version of Verso is a
fork of [the original project](https://github.com/ShaderCompilation/Verso). The
latest guide is [on
GitHub](https://github.com/yurasmetanka/Verso/blob/master/docs/user-guide.md).

The same guide is in Verso, under **Settings → General → Help → User guide**.
There it shows only what your device has, and leaves out how to install Verso.

<!-- only:web -->
## Install, start and uninstall

### Install

**Requirements:** a jailbroken Kindle on firmware **5.16.3** or later (or the
final firmware for older supported models, listed below), with one of these
ways to start Verso:

- the **Universal Hotfix**, which lets you start Verso straight from your
  Kindle library, with no KUAL needed;
- **KPM**, recommended on 5.19.4 and later, where KUAL is broken;
- **KUAL**.

Older models whose final update came earlier are supported on that firmware,
starting Verso from the Kindle library (with the Universal Hotfix) or from KUAL:
**5.16.2.1.1** on the Paperwhite 3, Basic 2, Oasis 1 and Oasis 2, **5.13.6** on the
Voyage, and **5.12.2.2** on the Paperwhite 2 and Basic (2014). The full list of
supported devices is at
[github.com/yurasmetanka/Verso](https://github.com/yurasmetanka/Verso#supported-kindles).

1. Plug the Kindle into your computer over USB, download `verso-<version>.zip`
   from [GitHub Releases](https://github.com/yurasmetanka/Verso/releases), and
   unpack it into the top folder of the Kindle drive (`/mnt/us/` on the
   Kindle). This adds `verso/`, `extensions/verso/` and `documents/Verso.sh`.
2. Eject the Kindle and tap **Verso** in your Kindle library (with the
   Universal Hotfix), or start it with KUAL or KPM below.

**If an "Application Error" dialog appears after you quit Verso:** this can
happen on firmware 5.12.2.2, the last firmware for older Kindles such as the
Paperwhite 2, when you start Verso from the Kindle library with an old
Universal Hotfix. Versions before v2.3.5 show the dialog. Update the Universal
Hotfix to v2.3.7 or newer to fix it. You can also start Verso from KUAL
instead.

**Copying from Windows to newer Kindles:** newer Kindles connect to a
computer over MTP instead of as a USB drive. On these, Windows may copy the
`verso` folder as a single file named `verso` instead of a folder. It may
also hang when deleting or replacing files in the `documents` folder. If this
happens, install with KPM over Wi-Fi instead, which copies nothing.

### Other ways to install and start Verso

- **KPM:** use this on 5.19.4 and later if `.sh` items don't show up in your
  library, or if you prefer a package manager. It installs Verso over Wi-Fi, with no
  computer. The Kindle's search bar silently drops any command with a `.` or `:` in
  it, so you add Verso's repository from kTerm, a terminal app. Connect the Kindle
  to Wi-Fi. Type `;kpm install kterm` in the search bar, and then `;kpm launch
  kterm` to open kTerm. In kTerm, type `/var/local/kmc/bin/kpm add-repo
  https://github.com/yurasmetanka/Verso/releases/latest/download/kpm.json` and then
  `/var/local/kmc/bin/kpm install verso`. Close kTerm and start Verso with `;kpm
  launch verso` in the search bar. You only need to add the repository once. Over
  SSH, run the same two commands. If KPM reports a permission or database error, run
  each one as `/var/local/kmc/bin/su -c "<command>"` instead.
- **KPM without Wi-Fi:** this needs kTerm already installed, or SSH. Download
  the `.kpkg` file from the release, such as `verso-<version>.kpkg`. Copy it over
  USB to the top folder of the Kindle drive, next to the `documents` folder,
  not inside it. Keep its name exactly as it is; some browsers add `.gz` or
  `.tar` to it, so remove anything added. Eject the Kindle, open kTerm and run
  the command with the real file name, for example
  `/var/local/kmc/bin/kpm install file:///mnt/us/verso-<version>.kpkg`.
- **KUAL:** the same zip adds a KUAL entry. Open **KUAL → Verso → Start Verso**.

### Uninstall

If you want to keep your progress, highlights, notes and
exports, first copy `verso/data/` (`/mnt/us/verso/data/`) somewhere safe.
Then, over USB, delete `verso`, `extensions/verso`, `documents/Verso.sh` and
`documents/Verso.sh.sdr` from the top folder of the Kindle drive. If you
installed with KPM, you can run `;kpm uninstall verso` instead; it keeps
`/mnt/us/verso/data/`. Verso never touches system files or your books.

<!-- end -->

## Start here

### The first things to know

- **Open a book:** tap its cover. Hold the cover to see what else you can do with the
  book.
- **Turn pages:** swipe left for the next page and right for the one before, or tap
  the sides of the page.
- **Open the book menu:** tap the middle of the page, or swipe up. The menu has the contents, your
  notes, the search, and how the text and the page look. See [Book
  menu](#book-menu).
- **Look a word up:** hold a finger on it. See [Looking up a
  word](#looking-up-a-word).
- **Change the light:** swipe down anywhere. This opens [quick
  settings](#opening-quick-settings), where Wi-Fi, dark mode and **Exit** are too.
- **Change how Verso works:** tap **Settings** in quick settings. The magnifying
  glass there finds a setting by its name.
- **See that a tap counted:** what you touch changes at once. A button or a row turns
  black, a button in a gray bar turns white, and a cover gets a thick frame. It
  stays that way until the result is on the screen, and another tap on it does
  nothing until then. If the result takes longer than about a second, a message or
  dots show that Verso is working. A finger that slides a little still counts as a
  tap if it lifts on the same button. To change your mind, slide off the button
  before you lift your finger.

### First setup

The first time you start Verso, a short setup asks for a few choices, on up to
five pages.

- **Welcome** has the language, and which hand holds the Kindle. Menus and
  buttons, setup's own **Next** too, then open on that side.
- **Turning pages** has what a tap does besides a sideways swipe: **Tap a
  side**, **Tap a half** or **Only swipes**. Tap in the field below to see
  what a tap there would do in a book.
- **Your books** has the folders with your books. Verso finds them and turns
  them on for you. The page also opens Wi-Fi transfer and Catalogs, for when
  there are no books on the Kindle yet.
- **From your other readers** brings over what you read in KOReader and in
  Amazon's reader. It shows only the readers that are on the device.
- **Ready** shows the gestures to use while reading.

**Back** and **Next** go from page to page, and so does swiping sideways.
**Skip setup** and **Start** end setup.

Every choice is saved right away. If you close Verso before setup ends, it starts at
Welcome the next time, with your choices kept. To go through it again, use
**Settings → General → Help → Run setup again**. It shows what is set now, and
changes only what you change.

### Starting and leaving Verso

While Verso runs, its launcher pauses Amazon's interface in the background.
When you exit Verso, or if it crashes, you always return to Amazon's home
screen.

Verso won't start while KOReader is running or while the Kindle is
asleep.

There are two ways to leave Verso. Both do the same:

- Tap the **Exit** tile in [quick settings](#opening-quick-settings).
- Tap **Settings → General → Exit**. It is always there, also when you take the
  tile [out of the panel](#choosing-the-tiles).

With **Ask before exit** on (**Settings → General**, off by default), Exit asks
before leaving, and offers to turn the SSH server off if it is on. **Stay**, or a
tap beside the question, keeps Verso open. When the setting is off, SSH keeps
running after you exit.

### USB and files

When you plug the Kindle into a computer, Verso asks what to do. **Exit** goes back
to Amazon's interface so you can copy files over USB. **Keep reading**, or a tap
beside the question, stays in Verso and charges. A wall charger just charges,
without asking.

This is where Verso keeps its files. `/mnt/us/` on the Kindle is the top folder of
the USB drive.

- the app and its logs: `/mnt/us/verso/`
- your data: `/mnt/us/verso/data/`
- problem reports: `/mnt/us/verso/reports/`
- the KUAL entry: `/mnt/us/extensions/verso/`
- the library launcher: `/mnt/us/documents/Verso.sh`

## Home and Library

### Home

Four buttons at the bottom of the screen take you to **Home**, **Library**,
**Search** and **Stats**. The button of the page you're on is white. Verso
opens on **Home**:

- **Status bar:** the time, and the battery. Tap the battery to open quick
  settings.
- **Current book:** the book in progress (or being re-read) that you opened
  last is shown large. Beside its cover are the title and author, the start of
  its synopsis when there is room for it, the chapter you're in, and how much
  is left. A comic, or another book without chapters, shows its page instead.
  Tap it to go on reading.
- **Recent books:** up to four more books follow in a list, or three on a 6" screen.
  In landscape there is room for up to six: two under the current book and four
  beside it. If the current book has a synopsis, the synopsis takes the place of two
  of those four. A Scribe has room for two more, and a 6" screen shows up to three
  beside the current book. You can pin up to four books: hold a book and tap
  **Pin**. Pinned books come first (most recently pinned first), and unpinned recent
  books fill any rows left. While a pinned book is the current one, it shows only
  there. When there is room for only three books, a fourth pin waits until you unpin
  another. Books you gave up can't be pinned.
- **Nothing in progress:** the first of your pinned or recent books is shown
  large. If you haven't opened any book yet, Home shows the newest one large,
  with **Start reading** and when it was added, and more new books under it.
- **No books yet:** Home offers **Send books over Wi-Fi** and **Choose
  folders**, and your catalogs if you have added any. While Verso is still
  looking through your folders, Home says so.
- **News from Verso:** when Verso has something to tell you, it shows a row in
  place of the last book. Tap the row for more. If there is more than one piece
  of news, the next one shows when you're done with the first.

Verso never opens a message over your book or over Home when it starts. If it
starts in a book, you see the news the next time you're on Home. These are the
things it tells you:

- **The app closed by itself:** Verso crashed and saved a report. The panel says
  where the report is. **Wi-Fi transfer** opens the page to copy it to your
  computer.
- **Back to an older version:** the new version didn't start, or you asked to go
  back. The panel says why. **Details** shows what the new version wrote before
  it stopped.
- **Updated to version** and its number: the row opens **What's new**.
- **Not tested on this Kindle yet:** nobody has tried Verso on your Kindle model.
  The panel says what to do if something looks wrong.
- **An update is ready:** the row opens the page **Updates**.

**OK** in a panel ends that piece of news. A tap beside the panel closes it and
keeps the row.

In **Settings → Library → Home** you can turn **Recent books** off, to see only
the current book. Pinning isn't offered then.

### Library

**Library** shows all your books, either in your folders or grouped in other
ways:

- **Title:** at the top left, it says what you're looking at, such as
  **Folders** or an author's name. Tap it to open the [browse
  panel](#browse-panel), where you choose what Library shows and how.
- **Page buttons:** at the top right, beside the number of books. You can also
  swipe left or right to turn pages. The buttons turn gray on the first and the
  last page. Tap the page number (`1 of 5`) to go to a letter or a page.
- **Current book:** the book you're reading stays above the bottom buttons.
  Tap it to go on reading.
- **Back:** inside a folder or a group, **Back** takes you up one level. It is
  beside the current book, at the edge near your hand. To go straight to the top,
  tap **Library** at the bottom. At the top, another tap goes to the first page.
- **No books:** if Verso finds no books at all, Library offers the same ways to
  add some as Home.

In landscape, Library shows six covers in a row. Lists have two columns:
Library's list, Search, the settings, and a book's contents, notes and search
results. Read the first column down, then the second. On a 6" screen lists keep
one column.

- **Ordering:** subfolders come first, by name, including empty ones. Books
  follow, in the order you chose under **Sort**.
- **Counts:** beside the page number, Library says how many folders and books
  the list has on all its pages. Books inside those folders aren't counted.
- **Going to a letter or a page:** tap the page number. When the list is in
  alphabetical order, such as sorted by title or author, **Go to a letter** has a
  button for every letter a name starts with. Tap one to go to the page where it
  starts. Accented letters count as plain ones, and every digit is under `#`. In a
  folder with both folders and books, the letters are those of whichever there are
  more of. Under **Go to a page**, **−** and **+** turn the page behind the panel,
  and so does swiping sideways on the panel. Hold a button to count through the
  pages quickly; the page turns when you let go. Tap outside the panel to close it.
- **Full location:** inside a folder, tap the title to see which folders it is
  in. Holding a folder shows that too.

### Covers and progress

Choose how they look in **Settings → Library → Covers**:

- **Folders look like**: **Stack** (default, up to three covers with the book
  you read last in front), **The book read last** (its cover under a folder
  tab), or **Icon** (a folder icon with the number of books). A book without
  a cover shows its title and author on a plain card, as it does on its own.
- **Series** (on by default): shows each book's series number in the
  top-right corner of its cover.
- **Format** (on by default): shows a book's format, such as PDF, CBZ or
  FB2, in the bottom-left corner of its cover. In List view the format
  follows the author. EPUB books show no format, since most books are EPUBs.
  A book's **Details** always name its format.
- **Stretch to fill** (off by default): stretches book covers to fill their
  2:3 frame without margins, instead of keeping their original aspect ratio.
- **Progress bars** appear under the covers of books you've started, and in
  their rows in a list. Under **Progress** in **Settings → Library → Covers**,
  choose **Line** (default) or **Dots**, where the read part shows as larger
  dots. **Longer for longer books** (off by default) gives longer books longer
  bars, with about a million characters filling the full width. It also shows
  empty bars under books you haven't opened.
- **Finished books** show a check mark on their cover. If you
  open a finished book and turn a page forward, Verso treats it as
  **re-reading**: it becomes Home's current book again, with its real progress. The
  book still counts as finished. To clear that, hold the book and tap
  **Finished**.
- **Books you gave up** leave Home and the **Reading** group, but keep your
  place. To mark a book, hold it and tap **Gave up**. Turning a page forward in
  it, or tapping **Gave up** again, brings it back.

### Browse panel

Tap the title at the top of Library, or swipe up on the page, to open the browse
panel. It opens on the right. A swipe near the left edge opens it on the left.
If **Settings → General → Your hand** is **Left**, the sides are swapped. What
you've chosen is black. The panel stays open while you choose, so you can see
the result behind it. Tap outside to close it.

**Browse by** shows your library in different ways:

- **All books:** every book in one list, without folders.
- **Folders:** your folders, as they are on the Kindle.
- **Authors**, **Series**, **Genres** or **Status:** the whole library in
  groups. The Status groups are **Reading**, **Not started**, **Finished** and
  **Gave up**.

**Sort** puts the books in order. Search has the same choices in its own
panel:

- **Title** (default). When a book has a sort title in its metadata, Verso uses
  it, so *The Hobbit* is filed under H.
- **Author**
- **Series:** books whose metadata names a series (calibre or EPUB 3 metadata)
  come first, ordered by series and then by number in the series. The rest
  follow, ordered by the first number in their file name or title. When only
  some books of a series have this metadata, check that the order looks right.
  To show series numbers on covers, turn on **Series** in **Settings →
  Library → Covers**.
- **Recently read**
- **Recently added** (the newest files first)

**Show** switches between **Covers** and a **List** with each book's title,
author, series and progress. Authors, series, genres and statuses are always a
list; Show changes only the books inside them. Search always shows a list. Verso
remembers what you choose under Sort and Show.

**Folders and files** has the rest:

- **New folder** makes a folder inside the one you're in. From a view without
  folders, it goes into your first library folder.
- **Rescan** picks up books you've added, moved or changed.
- **Catalogs** opens your catalogs, if you have added any.

Groups work like folders, and Verso remembers which view you chose and your
place in it.

- Authors are sorted by surname, and a book with several authors appears under
  each of them.
- On an author's or genre's page, two or more books from the same series are
  together under the name of the series, in series order. All the other books
  follow under **Other books**, in the order you chose under **Sort**.
- In **Series**, each row says how many of the books you've finished. Books
  without a series name are together in **Not in a series** at the end of the
  list. You can sort those.
- Genres come from the tags inside the books. Verso merges different spellings
  of the same genre and drops labels such as *Retail*. A genre appears only
  when at least two books have it.
- Hold a group, or the name of a series on an author's or genre's page, to
  search in it or to mark all its books as finished.

### Search

Tap **Search** at the bottom of the screen to find books by title, author,
series, genre or file name. The keyboard opens, and what you type shows in the
field above it. The books appear on the page as you type, and the field shows
how many there are.

Accents don't matter: `di tim` finds *Đi tìm*, and `елка` finds *Ёлка*.

- **Open a book:** tap it. Hold it for the same panel as in Library.
- **More books:** if they don't fit on one page, turn pages with the buttons at
  the top right, or swipe left or right. Tap the page number to go to a letter
  or a page, as in Library.
- **Put the keyboard away:** press **Search** on it, or tap an empty part of the
  page. The page then has room for more books, and the field stays above the
  bottom buttons. Tap the field to type again.
- **Empty the field:** tap `×` at its end.
- **Order and place:** tap the title **Search**, or swipe up, to open a panel
  with the sort order. If you opened Search from a folder or a group, the panel
  also has **Search in**. There you choose between that folder or group, with
  everything inside it, and **All books**. Search starts with the folder or
  group. If it finds nothing there, the page says where it looked, for example
  *Nothing found in Mystery*. **Search all books** below looks everywhere.

**Added lately:** while the field is empty, the page shows the covers of the
four books you added last, with the newest first. If you opened Search from a
folder or a group, they are the newest books in there. Tap a cover to open the
book, or hold it for the same panel as in Library.

**Searched before:** under the covers, the page lists your last five searches,
with the newest first. If there isn't room for all of them, the oldest are left
out. More fit when you put the keyboard away. On a screen turned on its side,
the covers and the searches may not both fit above the keyboard. The page then
shows the searches, and the covers come back when you put the keyboard away.

Tap a search to search for it again. Verso keeps a search when you press
**Search** on the keyboard or open a book you found. To forget a search, hold it
and tap **Remove**. **Remove all** clears the list.

When you come back from a book, your search is still there. If you go to Home,
Library or Stats, the next search starts empty.

### Folders with books

Verso looks for books in the folders chosen during setup (or `/mnt/us/documents` if
you skipped it). It searches these folders and all their subfolders for `.epub`,
`.fb2`, `.fbz`, `.fb2.zip`, `.mobi`, `.prc`, `.azw3`, `.kfx`, `.pdf`, `.cbz`,
`.cbt`, `.md`, `.markdown` and `.txt` files, skipping hidden files, `.sdr` folders
and symlinks. When a library folder is the whole Kindle storage, Verso also skips
the folders of apps that live there (`extensions`, `koreader`, `verso`, `system`,
`fonts` and a few more) so their files never show up as books.

**Settings → Library → Folders** lists these folders, along with any
other folders where books were found. Each shows its number of books and a
switch. When two folders have the same name, each also shows where it is.
**Not found** means that the folder isn't there any more. Switching a folder off
hides its books without deleting any files or reading progress. When a
switched-on folder holds other listed folders, as the whole Kindle storage does,
they show as on too. Switching one of them off switches the wider folder off and
keeps the others on. To add another folder, tap **Add a folder**, open the
folder you want, and tap **Add this folder**. You can also open a folder
inside one of your library folders and tap **Use this folder instead**. The
library then shows only that folder's books. This is how you narrow a library
that was set to the whole Kindle storage. Books sitting loose at the top of the
Kindle's storage, outside any folder, aren't shown; setup and the list of folders
tell you when there are some.

If a library folder is renamed, moved or deleted, for example from a computer,
Verso can no longer find it. When that leaves your library empty, Home and
Library say so and show **Choose folders**. It opens the list of folders, so
you can pick your library folders again. You can't make new folders inside the
missing one. If the folder comes back, tap **Rescan** in the browse panel. Verso
also looks for it again each time the Kindle wakes.

A library folder without any books in it still shows in Library, marked **No
books**. This happens when it's empty or holds only files Verso can't open. Inside a
library folder, a subfolder that holds only such files is hidden.

### Amazon books

Verso can list the books you bought or borrowed from the Kindle store and downloaded
to this Kindle. They show in an **Amazon books** folder in Library, and in Authors,
Series, Status, All books and Search, with their covers and how far you've read.
Books that aren't downloaded, samples and documents you sent to your Kindle aren't
listed. To hide them all, turn off **Settings → Library → Amazon books** (on by
default).

These books are protected, so Verso can't show their pages. Tap one, and Verso
closes and opens it in Amazon's reader. When you close the book and get back to
the Kindle's Home or library, Verso starts again where you were. Each way takes
several seconds. Verso's last page stays on the screen until the book opens, and
the book's last page stays until Verso is back. If you close a book within a few
seconds of opening it, you may see the Kindle's Home for a moment.

- Opening the Kindle's Settings, the store or a menu from the book doesn't bring
  Verso back, and neither does putting the Kindle to sleep.
- Verso comes back only once. To stay in the Kindle's own interface, exit Verso as
  usual after it comes back.
- If the book doesn't open within about 20 seconds, Verso comes back and says so. If
  the Kindle shows a message of its own, such as for a loan that has ended, the
  Kindle's interface stays so that you can read it.
- If Verso's SSH server is on, it stays on while you read the book. Turn it off
  first if you want to connect the Kindle to a computer by USB meanwhile.
- If the Kindle restarts while the book is open, Verso doesn't come back by itself.
  Start it as usual.
- You can't mark, pin, move, rename or delete these books in Verso. Highlights,
  dictionaries, reading statistics and progress sync are Amazon's too. Verso reads
  the list of books again each time it starts, and when you tap **Rescan** in
  Library's browse panel.

<!-- only:kobo -->

### Store books

On a Kobo, or a Tolino running Kobo firmware, Verso also scans the folder where the
store keeps its downloads (`/mnt/onboard/.kobo/kepub`). Books downloaded there
appear automatically when they aren't protected by DRM, without copying or renaming
them. They show in a **Store books** folder in Library, and in Authors, Series,
Genres, Status, All books and Search. The folder appears only when at least one
readable store book is there. Store books and the Store books folder are read-only:
you can't select, move, rename or delete them in Verso, and the folder isn't offered
as an upload or download destination in Wi-Fi transfer. In the Wi-Fi transfer
**Books** tab they download as `.epub` files and have no **Delete** button.

Encrypted store books stay hidden. **Settings → Library → Store books** (on by
default) turns scanning of the store folder on or off, and shows how many
protected store books are hidden, such as *12 DRM-protected books are hidden.*
Turning it off hides the store books and the count without touching the files.

<!-- end -->

### Holding a book or folder

Hold a book, a folder or a group to open a panel with what you can do with it.
Tap outside the panel to close it.

- **Books:**
  - **Details** opens a page with the cover, author, series, language, format,
    status and file of the book, and your reading stats for it. **Synopsis**
    opens a page with the book's synopsis, and is there when the book has one.
    On either page, turn a long text with the arrows under it or by swiping
    sideways, and tap **Back** to return to where you were.
  - **Finished** marks the book as finished, and **Gave up** as one you won't
    finish. **Gave up** is offered once you've started the book. The button is
    black while the mark is on. Tap it again to take the mark off.
  - **Pin** keeps the book on Home, for up to four books. It's black while the
    book is pinned. A finished book stays pinned, but giving a book up unpins
    it.
  - **Off Home** takes the book off Home until you open it again. It's there
    when you hold a book on Home.
  - **Select** and **Move** are explained in [Selecting and
    moving](#selecting-and-moving).
  - **Delete** asks first. It removes the book's file, your place in it and its
    KOReader `.sdr` folder. Choose **Keep** to change nothing.
- **Folders:** the panel says how many books the folder has, counting those in
  the folders inside it, and where it is.
  - **Search** looks for books inside the folder.
  - **Finished** marks all its books as finished. Verso first tells you how
    many will change, and you can still choose **Leave as is**. Your place in
    each book stays. When all of them are finished the button is black, and
    tapping it takes the marks off.
  - **Rename** opens the keyboard with the folder's name in a field above it.
    Tap **Save** when you're done. To leave the name as it was, tap the page
    above the field.
  - **Select** and **Move** are explained in [Selecting and
    moving](#selecting-and-moving).
  - **Delete** first counts what is in the folder and tells you. Then choose
    **Delete** or **Keep**.
  - Your library's top-level folders can't be selected, moved, renamed or
    deleted, so these buttons are gray.
  - To make a new folder inside it, open the folder, tap the title and choose
    **New folder**.
- **Authors, series, genres and statuses:** the panel says how many books there
  are and how many of them you've finished. It has **Search** and **Finished**,
  which work as they do for a folder.

### Selecting and moving

**Select** puts a circle on every book and folder. Tap a book or folder to
select it, and tap it again to take it out. You can go to other pages and
select more there. The bottom bar shows what you can do with your selection:

- **All** selects everything on every page. When everything is selected, it
  clears the selection.
- **Finished** marks the books as finished, with the books in the folders you
  selected. Verso asks first. If all of them are finished already, it offers
  to take the marks off.
- **Move** and **Delete** work as they do for one book or folder.
- **Cancel** ends selecting.

Selecting also works on the books that Search finds. Your top-level
folders<!-- only:kobo --> and store books<!-- end --> have no circle, because Verso
can't move or delete them.

**Move** opens the page **Move to**, with all the folders in your library. A folder
inside another one starts further to the right. Tap the folder you want, then **Move
here**. **New folder** makes a folder inside the one you chose, or in your first
library folder if you haven't chosen one. The folder your books are already in works
only for **New folder**. A folder is gray when you're moving it, or a folder it is
in. **Cancel** goes back without moving anything. After a move you're back where you
started.

If something with the same name is already in that folder, Verso asks what to
do:

- **Skip it** leaves the book or folder where it is.
- **Keep both** moves it and gives it a new name.
- **The same for the others** turns black when you tap it. Your next answer
  then counts for everything that is left.
- **Stop here** ends the move. What has been moved stays in the new folder, and
  the rest stays where it was.

Moving keeps your place in each book, and its `.sdr` folder goes along.

If a book can't be moved, Verso stops there and tells you which book it was, how
many were moved, and what stayed where it was. It does the same when it can't
mark several books as finished. When it can't delete one of several books, it
still deletes the others, and then tells you what is left.

### Reading stats

Tap **Stats** at the bottom of Home or Library to see how much you've read.
Time counts only while a page is on screen with no menu or card over it, and only
for pages you stay on for between 2 seconds and 5 minutes; a page left longer
than that means you stepped away, so it doesn't count at all.

Pages count the same way: a page counts once when you leave it after staying
between 2 seconds and 5 minutes (and at sleep, close or quit), including back
turns and pages with pictures. These are screen pages, not the book's printed
pages, so a bigger font needs fewer pages for the same text and landscape
holds more text per page than portrait.

Stats opens on this week. A row of tabs above the bottom bar has five pages:

- **Week:** a sentence says how long you read, at what time of day you read
  most, and which book took most of the time. Under it, each day has a bar made
  of the covers of the books you read that day. The taller a cover is, the
  longer you read that book.
- **Month:** a calendar where each day shows the cover of the book you read.
  A day with several books shows the two you read most. The day's number is
  white on black when you met your goal that day. Without a goal, 30 minutes
  count.
- **Year:** the hours, days and pages of the year, and a small square for each
  day. A darker square means you read more that day. Below are the books you
  finished that year. When there are more than five, tap the last tile to see
  them all.
- **All time:** your totals since you started, a bar for each year, and the
  days and times of day when you read most. A bigger dot means more time.
  If the clock was ahead for a while, what you read then counts here too, under
  the later year.
- **Books:** every book you've read or finished, with the most time first. It
  includes books you've deleted, which say *Removed*. Tap the title at the top
  to see only the **Finished** books.

In landscape, the bars, the calendar or the squares are on the left, and the
numbers are beside them on the right. Books shows its list in two columns.

On Week, Month and Year, tap the arrows at the top right to go to an earlier or
later one. You can also swipe sideways. On Books the same arrows turn the pages of
the list.

Tap something to see more of it:

- Tap a day in Week or Month to see its books, with how long and when you read
  each one.
- Tap a month in Year, or a year in All time, to open it.
- Tap a book to see its time, days, pages, reading speed and sessions. **Open**
  opens the book, and **Reset** clears its stats.

These details open in a panel on the side of the hand you hold the device with.
That is the right side, or the left one when **Settings → General → Your hand**
is **Left**. A book you opened from a day has **Back**, which returns to the
day. Tap anywhere outside the panel to close it.

### Daily goal

Swipe up on any page of Stats to set a goal for each day. Choose **Time** or
**Pages**, then tap **−** or **+**. Hold a button to change the goal faster. A
time goal goes up to 8 hours, and a page goal up to 1,000 pages. Below the
smallest goal is **Off**. Verso remembers the time and the page goal separately,
so you can switch between them. You can set the same goal in **Settings →
Library → Home → Daily goal**.

If you start the swipe near the other side of the screen, the panel opens on
that side.

With a goal, days in a row are the days you met it. Without one, every day you
read counts. With a page goal, the bars, the calendar and the days in a row
count pages instead of time. Totals always show time.

With a goal set, the **Stats** button shows today's reading against it, such as
*24 of 30 min* or *32 of 50 pages*. Once you've reached the goal it says *Goal
met*. With no goal, or with **Settings → Library → Home → Today’s reading** off,
the button just says *Stats*. Your reading time is still recorded.

A book's *Details* also show its stats, and the **Finished** panel at the end of
a book shows how long you spent reading it, and over how many days.

### Starting stats over

To start a book's stats over, for example before rereading it, tap **Reset
stats** in its *Details*, or tap the book in Stats and then **Reset** in its
panel. To start every book's over, use **Settings → Library → Home → Reset
stats**. Both ask first. A reset deletes the reading time, pages and sessions,
which also changes your totals, days in a row and calendar. The dates you
finished books stay, and so does your daily goal. A reset can't be undone.
Reading starts counting again the next time you read.

### Keyboard

The keyboard opens wherever Verso needs text, such as in Search, notes and
passwords. It types in **English** by default. Verso also has **Deutsch**,
**Español**, **Dansk**, **Norsk**, **Svenska / Suomi** (one layout for Swedish
and Finnish), **Русский**, **Українська**, **العربية** (Arabic) and **עברית**
(Hebrew).

- **Choose languages:** hold the globe key to see them all. The black ones are
  on. Tap a language to turn it on or off. The keyboard switches to a language
  when you turn it on. One language always stays on. Tap outside the list to
  close it. The same choice is in **Settings → General → Keyboard
  languages**.
- **Switch languages:** tap the globe key to go to the next language that is on.
  If only one is on, a tap opens the list. The keyboard opens in the language
  you used last.
- **Capitals:** tap Shift for one capital letter. Double-tap it for Caps Lock.
- **Symbols:** `123` shows numbers and symbols, and `ABC` brings the letters
  back.
- **Cursor:** `←` and `→` move the cursor.
- **In Settings:** what you type stands above the keys, with its name. **×**
  empties it, and **Save** keeps it. A tap anywhere else leaves it as it was.

## Turning pages and menus

### Turning pages

- **Tap areas:** a tap in the centre of the page opens the **book menu**, and
  the rest of the screen turns pages. In **Settings → Reading → Tapping
  the page**, **Tap for the previous page** sets where a tap goes back:
  - **Narrow strip** (default): a strip along one side, 30% of the screen wide,
    goes back. The rest goes forward. For the right hand the strip is on the left.
    For the left hand it is on the right.
  - **Half of the page**: the left half goes back, and the right half goes forward.
    This is the same for both hands.
- **Your hand** (**Settings → General → Your hand**): choose the hand you hold
  the Kindle with, **Right** (default) or **Left**. Panels open on that side,
  so you can reach them with your thumb. **Close** in Settings is there too. With
  **Narrow strip**, the tap areas follow.
- **Only swipes:** if taps turn pages by accident, choose **Off** in **Settings →
  Reading → Tapping the page**, or tap the **Page taps** tile in
  [quick settings](#opening-quick-settings). A tap on the page then does nothing: it
  doesn't turn the page, open the **book menu** or add a bookmark in the corner.
  Swipes and remotes<!-- only:page-buttons -->, and page-turn buttons,<!-- end -->
  still turn pages.
  - **What a tap still does:** it opens links, footnotes and highlights. While the
    **book menu** or a panel is open, a tap on the page closes it. Double-tapping
    a word for the reading mark still works, and so does holding a word or the
    edge of the page.
  - **Turning taps on again:** choose **On** in the same place. Your tap areas
    are as they were.
- **Swipes:** swipe left for the next page and right for the previous one.
  Swipe up anywhere on the page for the **book menu**, and down for
  **quick settings**.
- **Right-to-left books:** books in Arabic, Hebrew, Persian, Urdu and other
  right-to-left languages turn pages the other way. The tap areas swap sides, so
  where a tap went back, it goes forward. Swiping right goes to the next page. The
  progress bar on the page and in the **book menu** fills from the right. Verso uses
  the direction the book declares, and otherwise the book's language. To keep
  left-to-right page turns for every book, turn off **Settings → Reading →
  Right-to-left books turn the other way**. Remotes<!-- only:page-buttons --> and
  page-turn buttons<!-- end --> always go forward and back as labelled.

<!-- only:page-buttons -->
- **Page-turn buttons:** on an Oasis, the top button turns to the next page and
  the bottom one goes back (in landscape, the right button is next and the left
  one is back). If you turn the screen to hold the Oasis in your other hand,
  the button that ends up on top or on the right still turns forward. To
  reverse them, turn on **Settings → Reading → Swap page buttons**; this
  doesn't affect remotes. The buttons also turn pages in the library, and in
  any list or sheet with pages, such as **Contents**. On a Voyage, Verso turns
  on all four page-press buttons while it runs. When you leave Verso, they go
  back to how the Kindle had them.
<!-- end -->

<!-- only:frame-tap -->
- **Double-tap to turn pages:** on a Kindle Colorsoft or a Kindle Paperwhite
  Signature Edition (12th generation), you can double-tap the back or the
  side of the Kindle to go to the next page. It's off by default. Turn it on
  in **Settings → Reading → Double-tap to turn pages**. A double-tap always
  goes forward. It works in the library and in lists with pages too. The
  setting only appears when the Kindle reports double-taps, which needs
  Kindle firmware 5.18.3 or later. A single tap does nothing.
<!-- end -->

- **Remotes:** Verso doesn't pair remotes itself, but it reads the ones paired
  with the Kindle. Amazon's **Kindle Click** works without any setup. With the
  **HID Passthrough** Kindle extension, a paired remote's page, arrow, volume,
  Enter and Space keys turn pages. To remap buttons, use the **Button Mapper**
  extension (1.6.0 or later), and map them to *Next page* and *Previous page*
  on its **Auto** tab. Mappings on its **Kindle** tab either don't reach Verso
  or follow your tap areas. Those that follow your tap areas stop turning pages
  while **Page taps** is off.

### Speed and flashes

- **Fast page turns** (**Settings → Reading**, off by default): when on, a page
  of text appears at once in plain black and white, so its letters look a little
  rougher at first. When you stop on a page for about half a second, Verso
  cleans it up without a flash. You can turn the next page at any time, even
  before the clean-up. While you flip through pages quickly, the regular flashes
  and the flash at a chapter start wait until you turn a page after a pause.
  Pages with pictures and dark mode keep the normal page turn. Faint traces of
  earlier pages can build up sooner than with normal page turns. If you notice
  them, choose a lower number in **Settings → Screen → Clear the page**. With
  the page turn animation also on, a turn after a pause plays the animation, and
  only quick flipping is in black and white.
- **Page turn animation** (**Settings → Reading**, off by default): when on, a
  page slides in from the side as it turns. The setting is only on Kindles with
  a MediaTek chip: Paperwhite 5, 6 and 7, Colorsoft, Basic 4 and 5, and the
  Scribes. Page turns that flash, such as chapter starts and the regular flashes
  that clear the page, don't animate. Pages with pictures slide in too, instead
  of flashing each time, so they can leave more traces. **Settings → Screen →
  Clear the page** sets how often a page flashes. In dark mode they keep their
  usual refresh. In dark mode, some Kindles play the animation and others, such
  as the Paperwhite 6, turn the page without it. The Colorsoft never animates
  dark pages.
- **Slide instead of flash** (**Settings → Screen → Clear the page**, off by
  default, experimental): with the page turn animation on, page turns that flash
  slide in too, while they clear the traces. Whether the screen can do both at
  once depends on the Kindle: if not, the page flashes as usual. It does nothing
  in dark mode or on the Colorsoft.
- **Clear the page** (**Settings → Screen → Clear the page**) sets how often the
  whole screen flashes to clear the traces of earlier pages. A flash takes a
  moment, so more flashes mean cleaner screens but slower changes.
  - **In books, after this many pages** counts the pages you turn: *1*, *3*,
    *6*, *12* or *Never* (default). Chapter starts always flash, and so do
    pictures unless the page turn animation is on. When you flip pages quickly,
    the regular flashes wait until you stop.
  - **In lists and menus, after this many pages** counts each screen you open or
    close, such as a page of Settings, and each page of a list. The lists in a
    book, such as Contents, Notes and Search, count too. It has the same
    choices, and *Never* is the default. Library covers already flash when their
    page changes.
  - Dark mode has its own choices for books: see [Dark mode](#dark-mode).
- **Deeper blacks in pictures** (**Settings → Screen**, on by default): makes
  the dark parts of pictures darker, because black on an e-ink screen looks a
  little gray. It applies to covers, manga and comic pages, pictures in books
  and sleep screen pictures. Light parts and the text of books don't change.
  Very faint detail in the darkest shadows can disappear. Turn it off to see
  pictures as they are in the file. The setting is only on devices with a black
  and white screen.

### Light from the edge of the page

Hold a finger on the left or right edge of the page for about a third of a second. A
small pop-up with the light's level appears beside your finger. Without lifting it,
slide up for more light or down for less. The pop-up goes away 2.5 seconds after you
lift your finger, or when you touch the page.

- **Warmth:** the button at the bottom of the pop-up switches it to warmth,
  on Kindles that have it. Hold the same edge again to slide it. Tap the button
  once more to go back to the light.
- **What stays the same:** a quick tap or swipe that starts at the edge still
  turns the page or opens a menu. The bookmark corner and the status bar at the
  bottom keep their own touches.
- **Words at the very edge:** the strip is 8 mm wide. To look up or highlight
  a word that is inside it, hold the part of the word nearer the middle of the
  page, or start the highlight from a word further in.

### Marks and messages

- **Bookmark corner:** tapping the top-right corner adds or removes a bookmark
  on the page. To turn this off, open **Settings → Reading → Highlights and
  marks** and tap **Tap the top corner to bookmark**. The corner does nothing while
  **Tapping the page** is off, and this setting is hidden then. The **book menu**
  has **Bookmark** too.
- **Reading mark:** double-tap a word to mark where you stopped. The word turns
  black with white letters. Double-tap it again to remove the mark, or double-tap
  another word to move the mark there. A book has one mark, and it doesn't appear in
  **Notes**. It stays on its word when you change the text size or rotate the
  device. It also stays when you close the book, let the device sleep, follow a link
  or jump to another page. It clears on its own when you turn a page. A highlight
  under the word isn't changed. While the reading mark is on, a single tap on a word
  waits about a third of a second for a second tap before it turns the page or opens
  the menu. Swipes, links, and taps outside the text or between words don't wait for
  a second one. To turn the mark off, tap **Double tap a word to mark the place** in
  **Settings → Reading → Highlights and marks**. Then no tap waits. Comics and PDF
  pages without text have no reading mark.
- **The way back:** after you jump somewhere (from Contents, Notes, the chapter
  arrows, the slider or a link), a gray tab at the bottom of the screen has the
  page you came from, such as `← Page 107`. Tap it to go back. It follows
  **Settings → Reading → Page numbers** and goes away once you turn the page. To
  stay where you are and uncover the text under it, tap its `×`.
- **Messages and questions:** a short message is a gray tab at the bottom of the
  screen, on the side where your hand isn't. It goes away by itself after a few
  seconds, or when you tap it. A message about something that went wrong stays a
  little longer. Questions, and messages with buttons, open on the side of your
  hand, so that your thumb reaches them. The last button of a question is the
  way out, and a tap beside the question leaves things as they are.
  **Settings → General → Your hand** sets which hand you hold the device with.

### Book menu

Tap the middle of the page or swipe up anywhere on it. With **Tapping the page**
off, only the swipe opens it. The menu is a panel at the
side of the page, above a bar with your place in the book. Tap the page beside it to
close it.

- **Side:** the panel opens on the right. If **Settings → General → Your
  hand** is **Left**, it opens on the left. To open it on the other side once,
  swipe up along that edge of the page.
- **Contents**, **Notes** and **Search** open those screens. **Text** and
  **Layout** open a panel in the menu's place. PDFs and comics have **View**
  in place of **Text**. Comics have no **Contents** or **Search**.
- **Bookmark** adds a bookmark to the page or removes it. The button is black
  while the page has one.
- **Library** closes the book and shows the Library.
- **The bar at the bottom** shows the chapter, how much of the book you have
  read, and the pages and time left. `‹` and `›` go to the chapter before and
  after. Swiping sideways on the bar, above the line with the knob, does the
  same. Drag the knob to go anywhere in the book. The way back then takes
  you to where you were. The bar is divided into chapters, or into parts
  when the book has too many chapters to show. A book without chapters has a
  plain bar, and no `‹` and `›`.
- Tap the battery in the top corner for **quick settings**.

### Contents

The table of contents fills the screen. It opens at the chapter you're reading. That
chapter is bold, has a black mark at the edge of the screen or of its column, and
shows how many pages of it are left. If the chapter is inside a closed part, the
part has the mark. Tap a title to go there. Page numbers follow **Settings → Reading
→ Page numbers**.

- **Parts:** a part has an arrow at its left. Tap the arrow to open or close
  the part. A table longer than two pages opens with its parts closed, except
  the one you're reading.
- **Holding a chapter** opens a panel with its name, its number of pages and the
  time it takes to read. **Open** goes there. [Leaving notes
  out](#leaving-notes-out) explains **Leave out of progress**. PDFs and comics have
  only **Open**.
- **Very large books:** the contents can arrive a few seconds after the first
  page, when the book opens or after you change the text. Until then, Contents
  shows "Loading contents…" and the bars show no chapter.
- **The bar below Contents, Notes and Search** has four buttons. **Contents**,
  **Notes** and **Search** open those pages. Contents and Notes keep their place in
  the list while you change between them. The button with a page number, such as
  **Page 107**, takes you back to the page you were on. On the page **Search**, it
  takes you to the page where you began to search. This button is at the right. If
  **Settings → General → Your hand** is **Left**, it is at the left. Comics have no
  **Search** in this bar, and a book without a table of contents has no
  **Contents**.
- **Pages of a list:** when a list has more than one page, turn them
  with the buttons at the top right or by swiping sideways.
- **Panels on Contents and Notes** open on the side where a panel last opened.
  Tap beside a panel to close it.

### Search in a book

**Search** finds a word or a phrase in the book. Type it and press **Search**
on the keyboard. The results appear as they're found, under the names of their
chapters. Each has the text around the match and its page (following **Page
numbers**). The field shows how many there are. Verso shows the first 500 at
most.

- **Accents:** a search typed without accents or vowel marks also finds words
  written with them, so "cafe" finds "café". A search with accents finds only
  that spelling. In Thai and the Indian scripts, vowel signs always count.
- **Searched before:** while the field is empty, the page lists your last five
  searches in this book. Each book has its own. Tap one to search for it
  again, or hold it to remove it.
- **Opening a result:** tap it. The page opens with the match in black and a
  bar below it. `‹` and `›` go to the result before and after. Swiping sideways
  on the bar does the same, also when the bar is small. **Results**
  opens the list again, at the result you opened last.
- **Leaving the search:** the button with a page number, such as **Page 95**,
  takes you back to the page where you began to search, and ends the search.
  **Stay here** ends the search and leaves you on this page.
- **For the left hand:** if **Settings → General → Your hand** is **Left**, `‹`
  and `›` are at the left of the bar and the other buttons at the right.
- **Making the bar small:** the bar covers the last lines of the page. Swipe
  down on it, or tap the short line at its top. It then takes the place of the
  page's own bottom bar, with `‹`, `›` and your place in the results, and
  covers no text. Tap its middle or swipe up on it to make it large again. If
  you turned the page's bottom bar off, only the short line stays, at the edge
  of the screen. The bar opens small when it would cover the match.

### Footnotes and pictures

- **Footnotes and links:** tap a footnote's number to read the note at the
  bottom of the page. The number is gray on the page while the note is open. If
  the note would cover it, the page moves up. A long note has pages: use the
  arrows under it or swipe sideways. The note's text is in your reading font.
  With **Publisher font** it is in Literata. It is a little smaller than the
  book's text, from 9 to 14 pt. **Go to it** shows the note in its own place in
  the book. **Close**, or a tap on the page, closes it. Other links inside the
  book jump straight to their target, and the way back brings you back.
- **Image viewer:** long-press a diagram, illustration or inline SVG to open it
  full screen. Long-pressing a tiny inline icon, or text near an image, still
  selects text, and tapping an image that is a link follows the link. The
  buttons are in a bar at the bottom:
  - **Bigger** and **Smaller** zoom in steps, up to `4×`.
  - **Fit** is white while the whole picture shows. When you zoom in, it shows
    how close you are, such as `2×`, and becomes **Fit again**. Tap it to see
    the whole picture.
  - **Turn** turns the picture 90°, and a second tap turns it back.
  - **Trim** is there only when the picture has wide empty edges. They are cut
    off when the picture opens, and the button is white. Tap it to bring them
    back.
  - **Close** is at the side of your hand.

  Drag to move a zoomed picture. It moves when you lift your finger. A small map
  on the other side from your hand shows which part you see. Tap the picture to
  hide the bar and the map, and tap again to bring them back.

### End of a book

Turning to the last page marks the book **Finished**. Tapping forward once more
opens the **Finished** panel. It has the next book in the folder, if there is one,
then **Home** and **Not finished**, which takes the mark off again. A tap beside the
panel closes it, and the book stays finished.

## Text and layout

### Text and Layout panels

Typography and layout settings are **global**: they apply to every book, so
books reopen instantly.

While you read, **Text**, **Layout** and, for PDFs and comics, **View** open as
panels at the side of the page. They open from the book menu, on the side the
menu is on.

- Every tap in a panel changes the page beside it at once, and the panel stays
  open.
- Hold `−` or `+` beside a number to keep changing it. A gray `−` or `+` means
  the number is at its limit.
- **Back**, the arrow in the panel's lowest row, returns to the book menu. It
  is at the edge of the screen: on the right when the panel is on the right, and
  on the left when it is on the left.
- To close a panel, tap the page beside it.
- **To see the whole page, press and hold it.** The panel and the bars around
  it disappear, and the page looks as it does while you read. They come back
  when you lift your finger. While a panel is open, holding the page doesn't
  select a word.

The same panels are in **Settings → Reading**, under **Text** and **Layout**. The
page beside them is from the book you have open, or from the one you read last.
When there is none, or when that book is a PDF or a comic, it is a page of sample
text. **Back** is in the bar at the bottom of the screen there, and tapping beside
the panel goes back too.

### Font and size

The panel has three parts, **Font**, **Size** and **Lines**. The
buttons at the bottom switch between them, and the open one is black. The
panel opens on **Size**, or on the part you used last since Verso started.
On a book with several sections a change takes a fraction of a second. After a
change, the bar at the bottom shows no page numbers and no time left. When you
close the panel or go back to the menu, Verso finishes laying out the whole
book in the background and the numbers come back. If you turn a page or use
the bar before that, Verso goes there as soon as it has finished.

- **Font** is a list where each name is written in its own font. Tap one to use it.
  The list stays open, so you can try several. The list has the bundled **Literata**
  (default), the Kindle's reading fonts, font packs from [Downloads](#downloads),
  and `.ttf` or `.otf` files you put in `/mnt/us/fonts/`. Fonts for other scripts
  appear only while a book in that language is open. These are the Kindle's fonts
  for Arabic, Hebrew, Indian scripts, Chinese, Japanese and Korean, and the fonts
  from the **Scripts** download. The Kindle's other fonts are left out of the list.
  To use one of them anyway, copy its file into `/mnt/us/fonts/`. **Publisher font**
  is there when the book has its own fonts, and always in Settings. **More fonts…**,
  at the end of the list, opens Downloads while there are font packs you haven't
  installed.
- **Size** has four numbers:
  - **Weight:** 300 to 700, where 400 is regular. A font that doesn't have
    the chosen weight is drawn thicker or thinner.
  - **Contrast:** makes the letters darker or lighter, without laying the
    book out again. It goes from `−5` to `+34`. Above `+16`, each tap changes
    it by 6.
  - **Spacing:** the space between lines, from 90 to 200%.
  - **Size:** 6 to 48 pt. Above 24 pt, each tap changes the size by 2 pt.

### Lines and paragraphs

**Lines** has the settings for paragraphs and lines:

- **Paragraphs:** the book's own, *Indent*, *Spaced* or *Both*. *Indent*
  and *Both* indent a paragraph only when it follows another one, as
  printed books do. The first paragraph after a heading stays flush.
  Centered and right-aligned lines are never indented, so chapter numbers
  and scene breaks stay in place.
- **Gap between:** the gap between paragraphs for *Spaced* and *Both*, from
  20 to 200% of the text size. The default is 60%. It is gray for the
  other two choices.
- **Lines:** the book's own alignment, *Left* or *Justify*.
- **Word spacing**, from 50 to 200%, and **Hyphens**, which lets words
  break at the end of a line.
- **Keep from the book:** some of what a book sets for itself can get in
  the way of your own settings. A black button means that the book decides.
  Tap it to leave the book's own out.
  - **Margins:** many books add page margins of their own on top of
    Verso's. Turn this off so that only the margins you set in **Layout**
    apply. Margins the book puts on individual parts, such as quotations,
    stay.
  - **Spacing:** many books set a line spacing of their own, and your
    **Spacing** is applied on top of it. The same percentage can then look
    different from book to book. Turn this off so that your setting
    looks the same in every book with the same font. In some books, a large
    first letter at the start of a chapter may then sit too low.
  - **Styles:** everything else the book's own style sheet (CSS) sets. Turn this
    off to leave all of it out.

### PDF and comic view

**View**, for PDFs and comics, is in the place of **Text** in the book menu.
Verso remembers it for each book.

- **Show:** *Page* fits the whole page on the screen. *Width* fills the
  screen's width and steps down the page in screen-high parts that overlap a
  little. *Columns* steps down the left half of the page, then the right
  half. *Grid*, for comics only, shows each page in four quarters, two
  across and two down, read row by row. The quarters overlap a little, so
  art on a seam shows whole in one of them. *Grid* doesn't depend on
  finding panels, so it works on any page. *Panels*, for comics only, is
  described below. A comic opens in *Page* until you choose another view.
- **Panels** shows the panels of each comic page one at a time, zoomed to fit the
  screen, in reading order. Turning the page steps to the next panel, and after the
  last panel to the first panel of the next page. There is no whole-page view first,
  so the next panels aren't spoiled. A page where Verso finds no panels, such as a
  splash page or a page of text, shows whole. While a comic is zoomed like this,
  **Whole page** is at the bottom, at the side of your hand. Tap it to go back to
  the view you had before. The page number at the bottom also says which panel
  you're on, such as *48 / 192, panel 2 of 6*. Steps between panels of the same page
  don't flash; the first panel of a new page does, as comic page turns always have.
- **Long-press a panel** in any view, while the View panel is closed, to zoom
  straight into it: the comic switches to *Panels* at that panel. Long-press
  again, or tap **Whole page**, to go back to the view you had before. When
  Verso finds no panels on the page, the long-press zooms into the quarter
  you pressed instead, in *Grid*. The page number then says *part 2 of 4*.
  Long-press again, or tap **Whole page**, to go back. When you choose *Grid*
  yourself, a long-press on a page without panels shows a message and
  nothing changes.
- **Right to left**, for comics: reads the comic as manga. Panels go right to left,
  *Columns* shows the right half first, *Grid* shows the right quarter of each row
  first, and page turns, swipes and the progress line work as in right-to-left
  books. It starts on when the comic's `ComicInfo.xml` says
  `<Manga>YesAndRightToLeft</Manga>`, and off otherwise. With **Right-to-left books
  turn the other way** in **Settings → Reading** off, your taps and swipes stay left
  to right, but the panels and columns still go right to left.
- **Crop margins** trims blank margins automatically.
- **Contrast**, from `-3` to `+5`.

### Bars and margins

Open the panel **Layout** from the book menu, or hold the bottom bar while
reading. When the bottom bar is off, holding the progress line at the bottom
works too. If you opened it with a hold, **Back** closes the panel. In a PDF
or a comic, the panel leaves out what doesn't apply to them.

- **Top bar** (off by default) and **Bottom bar** (on by default, showing the
  chapter title, page / total and percent) each have three parts: left,
  centre and right. While Layout is open, each part is a gray button in its
  place on the page. Tap one to choose what it shows, such as the chapter or
  book title, pages or time left, percent, clock or battery, or *Nothing*.
  The list shows what each choice says at the moment. Tap another part to
  change that one. **Back**, or the same part again, returns to the panel.
- **Chapter title:** the bar shows the title of the deepest Contents entry you're in.
  When that title is only a number, such as *Chapter 8*, the title of the
  part around it comes first, as in *The Silent Witness · Chapter 8*. The
  book menu, search results and new highlights name chapters the same way.
- **Book page** shows the publisher's page numbers, which don't change with your
  font settings. Only some EPUBs have them. In a book without them, *Book page*
  shows generated pages instead: the length of one is
  **Letters on one page** (see [Page numbers](#page-numbers)), so the number stays the same when you change
  your font, size, margins or spacing, including while you change them in the Text
  panel. The bar items stay independent of **Page numbers**, so you can still show
  screen pages, book pages, or both in the bars.
- **Time left** starts from a typical reading speed and is marked with *~* until
  Verso has timed a few pages of your reading. After that, it uses your own
  speed, and carries it over to the next books you open.
- **Progress line:** *Off*, *Top* or *Bottom* (default), with optional
  **Chapter marks**. With them, the line has one piece for each chapter. What you
  have read is dark, the rest is gray, and the chapter you are in is a little
  thicker. Even a very short chapter has its own piece. When a book has more
  chapters than fit on the line, the pieces stand for its parts instead, or the
  line is plain if the book has no parts. The line is also plain without chapter
  marks and in a book without chapters. It runs in a thin strip between the text
  and that edge's bar, or on its own when the bar is off. The bars sit close to
  the screen edge, so they take little room from the text.
- **Margins:** Side (default 3 mm), Top (default 2 mm) and Bottom (default
  2 mm), each from 2 to 20 mm. **Reset margins** brings back the defaults. The side
  margin is the same in portrait and landscape, so in landscape a wider side
  margin gives shorter lines. PDFs and comics ignore text margins,
  leaving space only for enabled bars and the progress line.
- **Fit one more line** (off by default) removes the part of the bottom margin between the
  text and the progress line or bottom bar. Some pages then fit one more line, which
  helps most with large text. Whether a line fits depends on your font, size and
  line spacing. Some books ask to keep the first or last line of a paragraph from
  standing alone on a page, which can leave a gap one line tall. With the switch on,
  Verso ignores that request and fills the gap. The switch does nothing when both
  the bottom bar and a bottom progress line are off.
- **Two pages in landscape** (off by default) lays out reflowable books as two pages
  side by side, like an open book. It works only when the screen is wide, so in
  portrait you still see one page. You also see one page when the font is so large
  that the screen is narrower than 20 times the font size, and in right-to-left
  books. A page turn moves a whole screen, which is two pages. Selecting, looking up
  words, highlights, notes, links, images and search work on both pages, and a
  selection can run from the left page into the right one. **Page numbers** and
  reading stats count both pages. PDFs and comics aren't affected: they keep their
  own **View**.

### Page numbers

- **Page numbers** (**Settings → Reading → Page numbers**) chooses whether
  Contents, the book menu, the Notes page, Search results and the way back
  show *Screen pages* (default) or *Book pages*. *Book pages* uses the
  publisher's page numbers when the book has them. A book without them gets
  generated pages instead. Each one is as long as **Letters on one page**
  says, counted in the book's text, so the numbers stay the same when you
  change your font, size, margins or spacing. Generated numbers are not
  printed pages, and they look the same as publisher numbers. They are
  stable across your settings, but a Verso update that changes how text is
  counted can move them. All of the book's text counts, notes included, so
  the numbers do not move when you leave notes out of progress. Front
  matter before the first numbered page leaves the page number blank
  rather than mixing in screen pages. PDFs, comics and books with almost
  no text per page (picture books) always show screen pages.
- **Letters on one page** (**Settings → Reading → Page numbers**, under **If a
  book has no page numbers**) sets how many characters of text make one generated
  page, spaces and punctuation included, from 500 to 5,000 (default
  1,800, about a paperback page in Latin script). It applies to every book.
  Characters are counted one by one, so a Chinese, Japanese or Korean book
  needs a much lower value for a generated page to hold a similar amount
  of text.

### Leaving notes out

Footnotes and endnotes often sit at the end of a chapter or of the book. They
count as ordinary pages, so the book looks longer than what you have left to
read. Verso can leave them out.

- **The choice:** open **Contents**, then tap its title or swipe up. Under
  **Footnotes and endnotes**, choose **Count in progress** or **Leave out**. It
  is remembered for that book.
- **The default:** **Don’t count them in progress** in **Settings → Reading → Page
  numbers** sets the choice for books where you never changed it. It is off at
  first. Home shows a book's new percentage after you next open it.
- **Which books have the choice:** Verso finds only notes that the book marks as
  notes. These are the marked footnotes and side sections of an EPUB, the notes
  at the end of an FB2 book, and Markdown footnotes. Books without such marks
  have no choice, and no arrow beside the title of Contents.
- **Leaving out anything else:** hold a chapter in **Contents** and tap
  **Leave out of progress**. This leaves out everything up to the next entry at
  the same level or higher, so a part takes its chapters with it. The entry
  turns gray. Hold it again and tap **Count in progress** to undo. This works
  whichever choice you made for footnotes. PDFs and comics don't have it.
- **What changes:** the percentage, the progress line, the time left, and the
  page numbers and totals count only the rest of the book. The book is marked
  **Finished** when you reach the last page that counts. A page that also has
  some counted text still counts.
- **What stays the same:** page numbers on highlights and in exports still count
  every page. So do publisher's page numbers, generated pages and the
  *Book page* bar item: generated pages count all of the book's text,
  notes included, so leaving notes out does not move them.
  Reading notes still adds to your reading stats.
- **Page numbers in brackets:** a left-out page shows its place among the
  left-out pages around it. For example, `[3 / 12]` is the third of 12 pages.
  In **Contents** and search results it shows as `[3]`.
- **Turning pages:** you can still turn through left-out pages. To jump over
  them, turn on **Jump over them when turning** in **Settings → Reading → Page
  numbers** (off by default). Links, **Contents** and **Go to it** in a footnote
  still take you there. From there, you turn through that section and then return to the
  pages that count.

### How letters are drawn

- **Letter drawing** (**Settings → General → Advanced**) takes effect the next
  time you open a book:
  - *Best*: joins letters such as *f* and *i*, as in print. Books open slowest.
  - *Normal* (default): even gaps between letters, without joined letters. Books
    in Arabic, Hebrew, Indic, Thai and similar scripts are drawn with *Best*
    anyway, because they can't be read without it.
  - *Fast*: books open fastest, but the gaps between letters and the hyphenation
    are rougher. Don't choose it for Arabic, Hebrew, Indic, Thai and similar
    scripts, because their letters are then drawn wrongly.
- **Hanging punctuation** (**Settings → General → Advanced**, on by default) lets
  punctuation at the end of a line sit in the margin. It also takes effect the
  next time you open a book.
- **Sharper letters** (**Settings → General → Advanced**, off by default):
  when on, letters use the hints the font carries, as its designer drew them.
  This makes some fonts crisper and some worse. Off, Verso adjusts letters to the
  pixel grid itself. It takes effect at once and never changes where lines and pages break.
  PDFs and comics are drawn as they are and don't change.

## Highlights, notes and bookmarks

### Highlighting text

- **Single word:** long-press a word and lift your finger to look it up. A
  block opens at the bottom of the page. Beside the text it has *Highlight*,
  *Note*, *Search* and *Select more*.
- **Longer matches:** when a dictionary has a phrase that starts with the word you
  pressed, such as *in spite of*, the lookup shows the phrase and the selection
  grows to cover it. In Japanese, Thai and other languages written without spaces, a
  long-press selects one character, and the lookup shows the longest dictionary word
  around it. In Chinese, a long-press also selects one character, and the lookup
  shows the word that character belongs to in the sentence. For example, pressing 生
  in 研究生命 finds 生命 ("life"), not 研究生 ("graduate student"). Words of up to eight
  characters, such as four-character idioms, are found from any of their characters.
  In Vietnamese, pressing any syllable of a word, such as *Quốc* in *Liên Hợp Quốc*,
  finds the whole word. Each dictionary can match a different length, so the
  selection follows the dictionary you pick. Words you tap inside a definition are
  looked up the same way.
- **Passage:** long-press and drag across the text. When you lift your finger, a
  panel opens at the edge of the screen, on the side of your hand. Look the
  passage up with **Dictionary**, **Wikipedia** or **Translate**. Tap **Note**
  to write a note about it, or **Search** to find it in the book.
  **Highlight**, **Underline** and **Strike** mark it at once. The panel opens
  below the passage, or above it when there is no room below. You can still drag
  the two ends of the selection while it is open. Tap the page to give the
  selection up.
- **Selecting more than one page:** tap **Select more** in the panel. Four buttons
  at the bottom take its place. Turn pages with **Page back** and **Page on**, or by
  swiping sideways on the bar with the buttons. Then drag an end, or tap where the
  passage should end. If an end would be behind the buttons, the page moves up.
  **Done** brings the panel back, and **Cancel** gives the selection up.

### Notes

- **Writing a note:** the keyboard opens with a field above it, and you still see
  the passage. **Save** on the keyboard keeps the note and highlights the
  passage. The × empties the field. Tap the page to close the keyboard. If you
  changed something, Verso asks whether to keep it. A note can hold up to 4,000
  characters.
- **Deleting a note:** open it with **Edit note** and tap **Delete note** beside
  the field. The note goes at once. The highlight or bookmark stays.

### Changing a highlight

- **Changing a highlight:** tap it on the page. A panel opens beside the text,
  and does not cover the highlight if there is room elsewhere. Your note is at
  the top of the panel. **Remove** deletes the highlight. If it has a note,
  Verso asks first, because the note goes with it. **Add note** or **Edit note**
  opens the note. Tap beside the panel to close it. If several
  highlights are under your finger, the Notes page opens with only those.
- **Adjusting a highlight:** to change where a highlight starts or ends, tap
  it and then tap **Adjust**. You can also start from the highlight's panel on
  the Notes page. The highlight becomes a selection with two
  handles, on the page where it starts. Its shading is hidden while you
  adjust, so you see only the new range. Drag a handle to make the highlight
  longer or shorter. To carry it onto another page, tap **Page on**, then tap
  where it should end. Tap **Save** to keep the change. The highlight keeps
  its note, style and creation date, and its place on the Notes
  page. Tap **Cancel** to leave it as it was. If the Kindle goes to sleep
  while you adjust, nothing is saved. Adjust is greyed out while Verso is
  still finding the book's highlights or laying the book out again.
- **Styles:** a highlight can be a **Highlight** (a shaded background), an
  **Underline** or a **Strikethrough**. To change a highlight's style, tap it
  and pick one of the three styles in its panel. The page changes at once, and
  the panel stays open so that you can try another.

<!-- only:color -->
- **Colours:** on a colour Kindle, such as the Kindle Colorsoft, a highlight can
  also be yellow, orange, blue, pink or green. The colour applies to every
  style, so underlines and strikethroughs can be coloured too. Pick a colour in
  the row of colours above the styles.
- **Gray screens:** on a Kindle without a colour screen, the colours don't
  appear. Every highlight is drawn in the same gray, and underlines and
  strikethroughs are black (white in dark mode). A highlight that has a
  colour, such as one imported from KOReader, keeps it. The colour shows in
  the export and on a colour Kindle.
<!-- end -->

- **Choosing a style as you highlight:** the panel for a passage has the three
  styles. Tap one to mark the passage in that style.<!-- only:color --> On a colour
  Kindle, the five colours are in a row above them. A style marks the passage with
  your current colour, and a colour marks it with your current style.<!-- end -->
- **Your last choice is remembered:** **Highlight** in the lookup saves with the
  style<!-- only:color --> and colour<!-- end --> you last picked. You can pick it
  in the panel for a passage, in a highlight's panel or in **Settings → Reading →
  Highlights and marks**. New highlights are shaded until you pick something else.

### Bookmarks and Notes

- **Bookmarks:** tap the top-right corner of the page, or **Bookmark** in the
  book menu, to add or remove a bookmark. With
  **Tapping the page** off, only the book menu does it. If the bookmark has a note, Verso
  asks before it removes both.
- **Notes page** (book menu → **Notes**): your highlights and bookmarks in
  reading order, under the names of their chapters. It opens near the page
  you're reading. A highlight looks as it does in the book, with your note
  below it. A bookmark shows the first words of its page. The page number at the
  right counts every page, also those left out of progress.
  - **Tap an entry** to open its panel. It has the same buttons as a highlight on
    the page, and **Open page** to go there. It also shows the whole text when
    the list has room for only part of it. Turn a long text with the arrows below
    it or by swiping sideways on the panel. A bookmark has **Remove**,
    **Add note** and **Open page**.
  - **Tap the title or swipe up** to choose what the page shows: **All**,
    **Highlights** or **Bookmarks**. **Import** and **Export** are there too.
  - **Entries without a page number:** Verso looks for each entry's place after
    the book opens, and the number appears when it is found. A line at the bottom
    says how many entries aren't found in the book. You can still read, edit and
    remove them.

<!-- only:color -->
- **Showing one colour:** on a colour Kindle, tap the title of the Notes page and
  then a colour to see only highlights of that colour, whatever their style. Tap
  the colour again to see all highlights. The page shows everything again the
  next time you open it from the book.
<!-- end -->

### Export

**Export** writes a Markdown file to `/mnt/us/verso/data/exports/<Title> (<id>).md`,
grouped by chapter. Each entry includes its page number in the current layout (*p.
57 of 412*), plus the publisher's page when the book has them. When a highlight
isn't a yellow shaded one, its line starts with its style and colour, for example
*Underline · Yellow · p. 57 of 412*. You can also download highlights from the Wi-Fi
transfer web app, for one book or for all books as a zip, without page numbers.

### Highlights from KOReader

KOReader's underlined and struck-out highlights become underlines and
strikethroughs, and its other highlights become shaded highlights. If you imported
highlights before Verso had styles, import again to bring them in.

<!-- only:color -->
Colours are kept where Verso has them. KOReader's red and purple become pink, cyan
becomes blue, olive becomes green, and gray or any other colour becomes yellow.
<!-- end -->

## Dictionaries and translation

### Looking up a word

A lookup has three parts: **Dictionary**, **Wikipedia** and **Translate**.
**Dictionary** works offline; you can download free dictionaries straight from Verso
or add your own **StarDict** files.

Long-press a word in a book. The block with its definition stands at the bottom
of the page, on a bar with **Dictionary**, **Wikipedia**, **Translate** and
**Close**. **Close** is at the edge near your hand, and so are the four buttons
beside the text. If the block would hide the word, the page moves up until you
can see the word and the line under it. The page moves back when you close the
lookup, and your place in the book stays the same. To close it, tap **Close** or
the page above it.

- **A taller block:** tap the short line at the top of the block, or drag it up.
  Tap it again, or drag it down, for the low block. The next lookup opens at the
  height you left.
- **Long definitions:** `‹` and `›` turn the pages. After the last page, `›`
  goes on to the next dictionary that has the word. Swiping does the same.
- **Choosing a dictionary:** tap the dictionary's name under the text. The list
  shows the dictionaries that have the word, and in gray the ones that don't.
  If you have more than one set, you can choose the set for this book there
  too. **Dictionaries**, under the list, opens their settings. Holding the name
  opens them directly.
- **A word in a definition:** tap any word in the text to look it up too, up to
  24 levels deep. The first button then has an arrow and the word before it,
  and goes back one step.
- **Another word:** tap the word at the top, which has a pencil beside it, to
  change it. Type the word and tap **Look up**. To leave without looking
  anything up, tap `×` until the field closes, or tap the page.
- **No result:** if you have no dictionary for the book's language, **Get
  dictionaries** opens the page with the ones you can download.

In landscape the block is at the side of the screen near your hand. It opens on
the other side if it would hide the word, and it has one height.

You choose the size of the text in **Settings → Reading → Dictionaries → Text
size**, from 7 to 32 pt, for every book. It applies to definitions, Wikipedia
articles and translations. **Same as the book**, the default, follows the book's
text and makes this one a little smaller, from 9 to 14 pt.

### Installing dictionaries

- **Get more:** open **Settings → Reading → Dictionaries → Get more**. It lists free
  packs (Wiktionary, WordNet, Webster's 1913 and Moby Thesaurus, plus
  Chinese–English (CC-CEDICT), Vietnamese–English and Thai–English), with your
  books' languages first. Tap one to see what is in it, how big it is, where it is
  from and its licence, then tap **Get**. You can get several: they wait for each
  other, and go on when you leave the page. The row shows how far each one is. To
  end one, tap its row and then **Stop**. An interrupted download picks up where it
  left off. Packs unpack into `/mnt/us/verso/dictionaries/` and are ready the next
  time you look a word up.
- **Finding a pack:** tap the magnifying glass on that page and type a language, by
  its English or native name, or a pair such as `de-en`.
- **A pack you have:** a new version shows as **Update**. The panel of an
  installed pack says where it is in your list of dictionaries. **Dictionaries**
  there opens that list, where you can put them in order. **Remove** deletes the
  pack at once, without a question; you can get it again. To remove a pack that
  shows **Update**, open it in **Dictionaries**.
- **Your own StarDict files:** Verso reads `.ifo`, `.idx` and `.dict` files
  (with an optional `.syn`), plain or gzipped, with plain-text, HTML, XDXF or
  Pango entries. Put unpacked dictionary folders in
  `/mnt/us/verso/data/dictionaries/`, or upload `.zip`, `.tar.gz` or `.tar.bz2`
  archives (or loose files) in the **Dictionaries** tab of the Wi-Fi transfer
  web app. Verso also uses KOReader's dictionaries in
  `/mnt/us/koreader/data/dict`. Add or remove folders in **Dictionaries →
  Folders**, and tap **Look again** there after copying files over USB.
- **Deleting a dictionary:** in **Settings → Reading → Dictionaries**, tap the
  dictionary's name, then **Delete** in the panel that opens. This removes its
  files, and every set forgets it. A dictionary from **Get more** can be
  downloaded again. One that you uploaded or copied into
  `/mnt/us/verso/data/dictionaries/` can't be brought back. A dictionary in
  KOReader's folder or another folder you added can only be turned off in
  Verso. If other dictionaries are downloading, deleting one from **Get more**
  waits until they are done. Its row says **Deleting…** until then, and you can
  still change the others. **Delete** is gray while that dictionary itself is
  being updated.

If you exit Verso while a pack is still installing or being removed, Verso
may stay open and show *"Still saving dictionary settings. Try again in a
moment."* Wait a moment, then exit again.

### Order and sets

**Settings → Reading → Dictionaries** lists your dictionaries in the order Verso
tries them. The one at the top is tried first. To open the list from a lookup, tap
the dictionary's name and then **Dictionaries**. If the book uses another set, this
opens that set's list.

- Use the switch in a dictionary's row to turn it on or off. Those that are off
  come last in the list.
- To move a dictionary, put your finger on the three lines at the start of its
  row and drag it up or down. You can also hold anywhere on the row and then
  drag.
- To move it without dragging, tap its name. The panel that opens has **Move up**
  and **Move down**. It also says how many words the dictionary has and where it
  is from. **Details** there opens a page that says in which folder its files
  are, and why it couldn't be read if something is wrong with it.
- **Missing** means that the dictionary's files aren't there any more. Verso
  remembers its place in case they come back. To remove it from the list, tap its
  name, then **Forget**.

**Sets for languages** gives books in some languages dictionaries of their own.
Tap **New set**, type a name, and turn on the dictionaries you want. Then tap
**Languages** and turn on the languages the set is for. A language has only one
set, so turning it on here takes it from the other one. To pick the set for a
lookup, Verso tries these in order: the set you chose for the book, the book's
detected language, the script of the word, and finally **Default**.

### Word forms

Verso matches inflected words (such as *ran* or *mice*) to their dictionary
headwords automatically:

- **English:** built-in rules, plus WordNet 3.0's list of irregular forms.
- **Russian:** the OpenCorpora pack from [Downloads](#downloads), which handles
  `ё`/`е` and stress marks.
- **Arabic and Hebrew:** vowel marks are ignored, so fully vocalized text
  matches plain dictionary entries.
- **German, Dutch, Scandinavian languages, Afrikaans and Finnish:** an
  unlisted compound such as *Lebensversicherung* is split into its parts,
  shown under "Parts of" in the lookup.
- **Other languages:** copy **Hunspell** `.aff` and `.dic` files, in UTF-8 or
  ISO-8859-1, into `/mnt/us/verso/data/hunspell/` or one subfolder below it.
  Name them by language, for example `de_DE.aff` and `de_DE.dic`. Each file
  can be up to 16 MiB.

**Settings → Reading → Dictionaries → Word forms** lists these languages. Tap one
to see where its word forms are from, which files it uses, and what is wrong if
they couldn't be read.

### Wikipedia and Translate

These send the word or passage to Wikipedia or Google only when you open them.
If the request fails, tap **Try again**. With Automatic Wi-Fi on, opening one of
them turns Wi-Fi on (“Connecting to Wi-Fi…”). With it off and Wi-Fi off, tap
**Turn on Wi-Fi**. Wi-Fi then stays on until you turn it off.

- **Wikipedia** opens the article when there's a clear match, and otherwise lists
  the results; **Other matches** switches between them. An article opens in a tall
  block. You can make it lower with the short line at the top, until you leave
  Wikipedia. It searches in the book's language, or in English if that's unknown,
  and remembers the language you pick for each book. It takes up to 300 characters,
  while dictionaries take any length.
- **Translate** uses Google Translate, for up to 4,000 characters. It can use
  **DeepL** instead if you add a DeepL Free or Pro API key in **Settings →
  Reading → Dictionaries → Translate with**, or paste one in the **Settings** tab
  of Wi-Fi transfer. Keys ending in `:fx` use DeepL Free. When DeepL doesn't
  support a language, or the key is empty, Verso uses Google instead, and a line
  under the translation says why. The service's name is under the translation,
  beside the languages. With a key saved it is a button that switches the
  service for every book and translates again. The first time, Translate asks
  which language to translate into; it detects the source language itself. The
  languages of Verso and of your keyboards are at the start of that list.
  Google may refuse some shared or VPN connections, saying it's busy.

## Adding books

### Books Verso can open

Verso reads these formats:

- **EPUB** (`.epub`), versions 2 and 3
- **PDF** (`.pdf`)
- **CBZ and CBT comics** (`.cbz`, `.cbt`)
- **FB2** (`.fb2`, and zipped as `.fbz` or `.fb2.zip`)
- **MOBI** (`.mobi`, `.prc`), the older Kindle format
- **AZW3** (`.azw3`), also called KF8, the Kindle format that followed MOBI
- **KFX** (`.kfx`), Amazon's current format
- **Text** (`.txt`)
- **Markdown** (`.md`, `.markdown`): CommonMark, with GFM tables,
  strikethrough, task lists and footnotes

Books must be free of DRM. A DRM-protected EPUB, MOBI or KFX shows a notice instead
of opening. Most books bought from Amazon are protected. The Library doesn't list a
protected AZW3 among your files. A book you downloaded from the Kindle store is in
[Amazon books](#amazon-books) instead.

- **PDFs** support **Contents**, **Search** and page **Bookmarks**. You can't
  select text or look words up in a PDF yet. A PDF or comic that is
  password-protected or can't be read shows a notice instead of opening.
- **Comics:** a comic is a `.cbz` (ZIP) or `.cbt` (TAR) file of page images.
  Its pages are read in order, with the same **View** settings as PDFs.
  Pages can be JPEG, PNG, GIF, TIFF, BMP, JPEG 2000 or WebP; animated WebP pages
  stay blank. The title and writer come from the comic's `ComicInfo.xml`, or
  from the file name when it has none. A comic whose `ComicInfo.xml` says
  `<Manga>YesAndRightToLeft</Manga>` reads right to left; you can also set
  this yourself in **View**. Comics have no Search or Contents. In dark
  mode only the bars go dark, and the pages stay as they were drawn. CBR and
  CB7 files aren't supported.
- **FB2 books** show the title, authors, series, genres, synopsis, cover and
  language from the book's own description. Footnotes open as in an EPUB. A
  book in `windows-1251` or another common encoding reads correctly.

### MOBI, AZW3 and KFX

- **MOBI books** show the title, authors, synopsis, cover and language from the
  book. Contents, links, pictures, search, highlights, the dictionary and text
  settings work as in an EPUB. A MOBI without a contents list gets one from its
  headings.
- **Manga and comics in MOBI and AZW3:** a book that is only page pictures, such
  as manga sent with Send to Kindle, opens as a comic. It has the same **View**
  settings and opens without laying out any text. It reads right to left
  when the file says so; you can change that in **View**.
- **AZW3 books** show the title, authors, synopsis, cover and language from the
  book. Contents, links, pictures, the book's own styles and fonts, search,
  highlights, the dictionary and text settings work as in an EPUB. Verso
  translates the book the first time you open it. After that it opens like any
  other book. Nothing is written beside the book.
- **Two books in one file:** some `.mobi` files hold the same book twice, as an
  older MOBI and as an AZW3. Verso opens the older one.
- **MOBI files that don't open:** some older MOBI files use a compression called
  HUFF/CDIC. Verso can read it only when the file also holds an AZW3. It lists
  the other files in the Library and shows a notice when you open them. Convert
  them to EPUB, for example with calibre, to read them.
- **KFX books** show the title, authors, synopsis, cover and language from the
  book. Contents, links, footnotes, pictures, tables, search, highlights, the
  dictionary and text settings work as in an EPUB. The first time you open a
  KFX book, Verso translates it, which takes longer for a large book. After
  that it opens like any other book. Nothing is written beside the book.
- **KFX books in several files:** a Kindle can keep parts of a KFX book in a
  folder next to it with the same name ending in `.sdr`. Verso reads them from
  there. If you copy such a book yourself, copy that folder too. When text is
  missing, Verso shows a notice instead of opening the book with gaps.
- **KFX files that don't open:** books with a fixed page layout, such as comics
  and some textbooks, show a notice. So do damaged files.
- **What looks different in a KFX:** pictures in the JPEG XR format show as
  their description or `[Picture]`, and drawings made of vector shapes aren't
  shown. Japanese reading aids (ruby) appear in brackets after the word.
  Vertical text is laid out horizontally. Text that the book doesn't place on
  any page is added at the end, under its own heading.

### Text and Markdown files

- **Text files** have the file name as their title and a plain title-card
  cover. Verso detects the language from the text, so hyphenation and
  dictionaries match it. Verso lays the text out itself, so line breaks in the
  file don't show as page breaks.
- **Text files in the Library:** a `.txt` file is often a README, a licence or a
  note rather than a book, so Verso lists only the ones that look like books. A
  text file shows when it is at least 50 KB and
  its name isn't one of `README`, `LICENSE`, `COPYING`, `CHANGELOG`, `NOTICE`,
  `AUTHORS`, `INSTALL` and similar (also with a suffix, such as `LICENSE-OFL` or
  `readme_ru`). Amazon's `My Clippings.txt` never shows. To hide all
  text files, turn off **Settings → Library → Text files**. Hiding a file keeps its reading progress, which returns
  when the file shows again.
- **Markdown frontmatter:** a Markdown file can start with optional YAML
  frontmatter on its first line, with these fields:
  - `title`; without it, Verso uses the first `#` heading, then the file name
  - `author` or `authors`
  - `lang` or `language`
  - `description` or `synopsis`
  - `series` and `series_index`
  - `tags`, as a list or separated by commas; these become the book's genres
  - `cover`
- **Markdown images and covers:** a relative `cover:` path, and images such as
  `![](image.png)`, are looked up in the folder of the `.md` file. Uploading
  a single file in Wi-Fi transfer's **Books** tab sends only the `.md`, so copy
  its images over USB or with the **Files** tab.

### Wi-Fi transfer

Open **Settings → Library → Wi-Fi transfer**, or tap **Transfer** in quick
settings, which opens the same page. Transfer starts when the page opens and stops
when you leave it.

On a phone or computer on the same Wi-Fi network, scan the **QR code** on the
Kindle's screen to sign straight in, or open **`http://verso.local`** (or the
IP address shown) in a browser and enter the **4-digit pairing code**. If you
don't want to type the code each time, turn **Ask for a code** off on the same
page. Then anyone on the same Wi-Fi network can open the web page without a code,
so only do that on a network you trust. Changing the switch starts transfer again,
so a phone or computer that is already connected has to open the page again.

**Received**, lower on the page, lists what has arrived while the page is open, and
how much of a file has arrived while it is on its way.

After 50 wrong codes in one transfer session, from any device, sign-in
locks. The Kindle then shows **Sign-in locked** instead of the code. To get a
new code, tap **Back** and open Wi-Fi transfer again. Browsers that are
already signed in keep working.

Verso turns Wi-Fi on if needed; if it turned Wi-Fi on itself, it turns it off
again afterwards (right away when Automatic Wi-Fi is off, or after 90 seconds
when it's on). Transfer stops when you leave its page, when the Kindle sleeps,
when you exit to connect over USB, or after 10 minutes without activity.

### Wi-Fi transfer web page

The page uses the same language as Verso's interface.

Each tab, open picture, highlights view and Files folder has its own place
in the page address. The browser's **Back** and **Forward** move between
them, so Back closes an open picture or preview instead of leaving the
page. Back closes an open dialog first, without closing the picture or
preview under it. Reloading the page, or opening an address you copied or
bookmarked, takes you back to where you were.

- **Books:** drag and drop EPUB, FB2, MOBI, AZW3, KFX, PDF, CBZ, CBT, Markdown or
  text files into any folder, or make a new one with **+ New folder**. The library
  folder with the most books is chosen for you to start with. A plain FB2 or a text
  file can be at most 256 MB, and a text file the Library would hide (see [Text and
  Markdown files](#text-and-markdown-files)) is refused with the reason. You can
  also search books (accents don't matter), download them or delete
  them.<!-- only:kobo --> Store books are read-only: they have no **Delete** button,
  and downloading one saves it with an `.epub` name.<!-- end --> Amazon books aren't
  in the web app.
- **Highlights:** the books you highlighted in, with a search of their own.
  Tap a book's title or its eye button to preview its highlights, notes and
  bookmarks on the page, grouped by chapter and shown in each highlight's
  style<!-- only:color --> and colour<!-- end -->. The preview has no page numbers, and you can search
  inside it. Chapters appear in the order you first highlighted in them,
  which can differ from the book's order. **Copy** on a highlight card copies
  its text, its note when it has one, and the book's title and author.
  Download one book's highlights as Markdown, or all of them with **Download
  all (.zip)**. The **All highlights** view searches the text of every
  highlight and note in every book. You can filter it to notes<!-- only:color -->,
  one colour<!-- end --> or bookmarks, and each result names its book and opens that book's
  preview.
- **Screenshots:** the pictures taken with the Screenshot tile. **Newest**
  shows them newest first and **Oldest** reverses the order. You can download
  or delete each one, or download them all as one zip. Opening one shows it
  full-screen, with **Download** and **Delete** buttons and buttons to step
  to the previous and next picture. Long-press the picture to use your
  phone's own menu for it, such as saving it to your photos or sharing it.
- **Dictionaries:** upload StarDict archives or loose files, and remove installed
  dictionaries. Verso rescans its dictionaries when you leave the page on the
  Kindle.
- **Files:** browse `/mnt/us`, with shortcuts to *Books*, *Fonts*, *Dictionaries*,
  *Exports*, *Sleep pictures*, *Screenshots*, *Reports* and *Everything*. You can
  upload, download, rename, move and delete files. System folders are hidden.
  Verso's own app and live data, and common jailbreak tools (KUAL, MRInstaller,
  usbnet and others), are read-only unless developer mode is on, and show a lock.
  Folders that Verso or the Kindle needs in place, such as `documents` and
  `extensions`, show an info icon: you can add files to them, but you can't rename,
  move or delete them. Point at or tap a lock or an info icon to see why. Deleting a
  library folder or a KOReader folder asks you to confirm twice. `settings.json` and
  `catalogs.json` in `/mnt/us/verso/data/` hold your passwords and keys, so they
  can't be downloaded.
- **Settings:** under **Translation**, pick the translation service, and paste
  or remove a DeepL key. The page isn't encrypted, so only do this on a
  network you trust. Under **Sync**, paste the address, username and password
  of your progress sync server. Verso keeps only a hash of the password, and
  the page never shows it again. Turn sync on and choose the server on the
  Kindle, in **Settings → Sync → Phone and other e-readers**. The same network warning applies.

### Books from calibre

Verso works with calibre's wireless device connection, so you can send books
from calibre on your computer without a cable. Your computer and the Kindle
must be on the same Wi-Fi network.

1. In calibre, click **Connect/share**, then **Start wireless device
   connection**. The first time, calibre asks you to confirm its settings;
   the defaults work.
2. On the Kindle, open **Settings → Library → calibre** and tap **Connect to
   calibre**. You can also add a **Calibre** tile to quick settings, which opens
   the page and connects at once.
3. Verso finds calibre on its own and shows **Connected to** with the name of
   your calibre library. Calibre shows the Kindle as a connected device.
4. In calibre, select books and click **Send to device**. Each book shows on
   the Kindle as it arrives, and it joins your library straight away.

The connection stays open while the calibre page is open. It ends when you
tap **Disconnect**, leave the page, or the Kindle sleeps. Verso keeps Wi-Fi
on while it's connected. The Kindle stays awake while calibre sends or asks for
something. When calibre has sent nothing for a while, the Kindle goes to sleep
as usual, which ends the connection.

While connected, calibre can also:

- list the books it sent, and mark them as on the device in its library;
- send a book again after you change its details, which replaces the file and
  keeps your place;
- delete books from the Kindle, from calibre's **Device** view.

Books calibre sent to the Kindle earlier over USB or an MTP app are
recognised too, as long as they're in the folder Verso sends books to. Calibre
then won't send them again as copies.

The same page has these options:

- **Address:** *Automatic* (the default) finds calibre on your
  network. Some routers block this. If Verso can't find calibre, tap **Address**
  and type the address calibre shows in its **Connect/share** menu, such as
  `192.168.1.20:9090`. The address of calibre's content server, which ends in
  `/opds`, goes in [Catalogs](#catalogs) instead. To go back to *Automatic*,
  leave the field empty.
- **Password:** if you set a password in calibre's wireless connection
  settings, type the same one here.
- **Send books to:** the folder that new books go into. By default it's a
  folder called **Calibre** in your first library folder. Every book goes
  straight into this folder, without author folders. When a file of the same
  name is already there, the new book gets a number after its name.

Calibre sends only the kinds of book Verso can open. If a book is too large
for the free space, calibre shows that it wasn't sent. The connection isn't
encrypted, so only use it on a network you trust.

### Catalogs

You can browse an OPDS 1 or OPDS 2 catalog over Wi-Fi and download books
straight to your library. For example, you can use Calibre's content server
on a computer connected to the same network.

Open **Settings → Library → Catalogs** and tap **Add a catalog**. First choose
its **Type**, which fills in all or part of the address. For calibre, enter the
computer's address and the server's port followed by `/opds`, for example
`http://192.168.1.20:8080/opds`. If you leave out `/opds`, Verso adds it.
Keep Calibre's server running while you browse and download. For a
server that isn't in the list, choose **Other** and enter its full OPDS address.

Give the catalog a **Name**, and if the server requires a login, tap **Name and
password**. It asks for the user name first and then for the password. Each one
saves when you finish typing it. If you go back and the catalog has no name, no
address and no login, Verso doesn't keep it. **Test the connection** checks the
address and the login without downloading anything, and shows **Works** or what went
wrong. If you leave out the start of an address, Verso adds `https://`. For a server
without HTTPS, type `http://` yourself. **Remove** asks first. To change a catalog
later, tap it in the list. You can also paste these details into **Catalogs** on the
**Settings** tab of the Wi-Fi transfer web app. Leave the password blank there to
keep the saved password.

Verso stores catalog passwords in plain text on the Kindle. Use HTTPS
when the server offers it. A catalog with a login and without HTTPS says that
others on the network can read your password. Only enter credentials over HTTP or in the
Wi-Fi transfer web app on a network you trust.

### Using a catalog

Open Library's [browse panel](#browse-panel) and tap **Catalogs**. If you have one
catalog, it opens. If you have several, choose one from the list. A catalog without
an address isn't there until you enter one. **Add a catalog** under that list asks
for the type of the new catalog and then opens its page. Back brings you to the list
again.

A row with an arrow opens another list, and the other rows are books. Turn the pages
of a long list with the buttons at the top right or a swipe. Verso shows at most 500
entries of one page from the server. At the end of a book's row you see whether it
is in your library, waiting, downloading or failed.

**Back**, above the bottom bar, goes one step up. From the first list it returns to
your list of catalogs, or to Library if you have only one. Tap **Library** in the
bottom bar to leave the catalog from anywhere. Automatic Wi-Fi keeps the connection
on while the catalog is open.

To search, tap **Search** beside **Back**, type what you're looking for and tap
**Search** on the keyboard. Verso asks the server only then. If a catalog
can't be searched, the button isn't there.

If the catalog doesn't answer, the page says what happened and what to check.
Tap **Try again** when you have checked it.

Tap a book to see its cover, what the catalog says about it, and the files it has.
**Download** gets the best file for reading, which is EPUB if there is one. **Other
files** lists the rest with their sizes. Tap one to download it. If they don't all
fit, turn the list with the arrows below it or by swiping sideways on it. **The
first chapters** is only a sample. It goes into your library like a book. Verso can
download freely available files. It cannot buy or borrow books for you.

Downloads run one at a time, and the others wait. **Stop** ends a download. You
can look around the catalog or read while a book downloads. A stopped or
failed download starts from the beginning when you try again. A text or
Markdown download that turns out to be a web page, such as the server's login
page, is refused. Once the book is in your library, its page has **Open**.

By default, Verso saves downloads in the library folder with the most
books. To change that, tap **Save books to** in **Settings → Library →
Catalogs**. If the chosen folder becomes unavailable, Verso uses the default.
Removing a catalog leaves its downloaded books in your library.

## Sync

### From KOReader

KOReader imports only go one way, from KOReader to Verso. Verso never changes
KOReader's files.

- **When you open a book** (on by default; **Settings → Sync → KOReader**): if
  KOReader has saved a newer place on a different page, Verso offers
  **Go there** or **Stay here**.
- **Whole library** (**Settings → Sync → From KOReader**): Verso reads each
  book's `.sdr` folder and `/mnt/us/koreader/history.lua`. You can stop it while
  it looks. Then it says what it found: how many books have a newer place, how
  many are finished or given up, and how many new highlights, notes and
  bookmarks there are. **Bring over** copies all of it to Verso, and **Not now**
  changes nothing. Once Verso has started copying, you can't stop it. It never
  overwrites a newer place in Verso, and never re-marks a book you unmarked
  yourself. Highlights are placed in each book the next time you open it, and
  any bookmark past the end of the book is skipped.
- **One book:** open it and choose **book menu → Notes**, tap the title
  and then **Import** to preview and import its highlights and bookmarks.

Importing is safe to run more than once: it won't duplicate anything already
imported, or bring back items you removed in Verso.

### With Amazon's reader

A KFX, AZW3 or MOBI book in your library can also be read in the Kindle's own
reader. When you open it in Verso after reading on there, Verso offers **Go
there** or **Stay here** (on by default; **Settings → Sync → Amazon’s reader**).
Go there turns to the page with the same words, or to the same page of a picture
book. When Verso can't find the words, the page comes from the percentage and
may be a few pages off.

Amazon's reader saves its place when you leave the book or the Kindle sleeps, so
leave the book first.

To bring over your place in every such book at once, choose **From Amazon's reader**
in **Settings → Sync**, or **Bring over places** in the first-time setup. Verso
looks for the places, shows how many it found, and changes nothing until you tap
**Bring over** in the panel. The library then shows each book's progress, and the
book opens on that page without asking. A place you reached later in Verso stays. A
book that Amazon's reader left on its last pages (99% or more) is marked finished,
unless you changed its status in Verso since. Highlights and notes aren't imported.

It works the other way too. When you close a book in Verso after turning pages,
Verso puts its place in the file where Amazon's reader keeps its own, and that
reader opens the book on the page with those words. Nothing else in the file
changes: Amazon's furthest page read, notes and highlights stay. This needs the
book to have been opened in Amazon's reader once, and doesn't work for older
MOBI files, or for picture books in KFX. If Amazon's reader has a newer place
that you haven't answered for yet, Verso leaves it alone and asks again the next
time you open the book.

### With a server

Progress sync keeps your place in a book the same on every device that reads against
the same server: Verso on this Kindle, KOReader on another reader, BookOrbit's web
reader in a browser, or the Readest apps. Your places are synced. With *CrossPoint*,
*Readest* or *Another*, Verso can also send your highlights (see [What is
sent](#what-is-sent)). Books, bookmarks and reading statistics never leave the
Kindle.

On a Kindle, **Settings → Sync** also has **Amazon’s reader**, which needs no
server (see [With Amazon's reader](#with-amazons-reader)).

Open **Settings → Sync → Phone and other e-readers** and tap **Server** to choose yours. The page
has everything about it: the address and login, a test, and how it syncs.

**Off**, in the same panel, turns sync off. The rest of the page is then gray,
and keeps your choices for when you turn sync on again.

Each server keeps its own address, name and password. When you change back to a
server, they are there again.

**Sync now**, at the bottom of the page, sends your place in the open book, sends
any other places that haven't been sent yet, and checks the open book. The
words beside it say when that last worked, or what went wrong. If the server's
record for one book can't be read, that book is skipped and tried again next
time, and the others are still sent. The same happens when the server answers
409 for a book, as Komga does when its library holds two copies of it, and when
the server accepts a book's first place but then has no record of it. This
usually means the address or name isn't the account you look at elsewhere. If
the server keeps none of the books Verso sends, automatic sync waits longer
between tries, and the words read *"The server didn’t keep your place"*.

The first rows of the page set up the server:

- **Server:** *BookOrbit* (add `/api/v1/koreader` to its address for you),
  *KOReader* (the public server KOReader's own plugin uses), *CrossPoint*
  (CrossPoint Sync's hosted server, sync.crosspointreader.com), *Readest*
  (your account on readest.com), or *Another* for any server that speaks the same
  protocol. With *KOReader* or *CrossPoint*, you don't type an address. With
  *Readest*, you sign in with a code instead (see [Readest](#readest)).
- **Address**, and **Name and password:** create the account on the server itself
  (in BookOrbit's settings, in KOReader for the public server, or in the
  CrossPoint Sync app or website); Verso never creates one. Tap a row and type
  above the keys. If you leave out the start of the address, Verso adds
  `https://`. For a server without HTTPS, type `http://` yourself. The name comes
  first, and the password after it. To change only the name, leave the password
  empty and tap **Save**. The password is saved only as a hash, never itself.
- **Test the connection** checks the address and login without syncing, and says
  *Works* or what is wrong. A login the server refuses is also marked under
  **Name and password**, and automatic sync then waits until you change it.

Enter the address the server finally answers at. If the server sends Verso
on to another address, for example from `http://` to `https://` or to the
same address with a slash at the end, **Test the connection** and **Sync now**
show *"The server answered 301"* (or another number starting with 3). In
that case, enter the address it sends you to.

You can also paste the address, username and password from a phone or computer
in the **Sync** section of the Wi-Fi transfer web app's **Settings** tab. It
shows the address and the username again later, but never the password.

An `http://` address (one without encryption) works, with a warning in **What to
send**: your login and places can be read on the network. Catalogs accept such an
address too. Everything else in Verso that talks to a server on the internet stays
encrypted.

### BookOrbit and Komga

BookOrbit's sync login is separate from the one you sign in to its website
with. Create it in BookOrbit under **Settings → KOReader**, and enter that
username and password in Verso.

Choose *BookOrbit* for a BookOrbit server, not *Another* with its address.
With *Another*, **Test the connection** says *"The address answered, but not as a
sync server"*, because Verso reaches BookOrbit's website instead of its sync
service.

For Komga, choose *Another* and enter your Komga address with `/koreader` at
the end. The username is an API key from your Komga account, and the password
can be anything. In Komga, the library needs its option to compute hashes for
KOReader turned on.

Things to know:

- Komga remembers only the chapter in an EPUB, not the page. **Go there** takes
  you to the start of the chapter the other device was in. PDFs and comics sync
  to the page.
- Komga doesn't say when a place was saved, so Verso shows no time for it.

### Readest

Choose *Readest* under **Server** and tap **Sign in with Readest**. Verso shows
a QR code, a link and a code. Scan the QR code with a phone that is signed in to
Readest, or open the link on any device and type the code. Once you approve it
there, the Kindle is signed in. The code works for 10 minutes; after that, tap
**Try again** for a new one. Tapping **Cancel** or anywhere outside the panel,
leaving the page or putting the Kindle to sleep cancels the sign-in. Verso never
sees your Readest password.

**Sign out** also removes the Kindle's access on Readest. If Readest can't be
reached, Verso says so and offers **Sign out anyway**. That signs out only on
the Kindle: its access stays valid on Readest, which has no page to remove it.
The same happens if you go back to a Verso version from before Readest was
added, so sign out first. If Readest itself ends the Kindle's access, syncing
stops until you tap **Sign in again**.

Things to know:

- Only EPUB books sync with Readest. PDFs and comics stay on the Kindle.
- The Readest apps move to your place from Verso the next time you open the
  book there, and only forward. If you went back in Verso, Readest stays where
  it was.
- The book has to be in your Readest library. If your copy there is a different
  file, Readest finds it by the title and author, so keep **Title and author**
  on.
- Readest saves the start of its own page, which often holds more text than the
  Kindle's. Verso therefore doesn't offer a place in Readest that is only up to
  three pages behind yours. A place just behind the one Verso sent last counts
  as yours too, so it doesn't stop Verso from sending your place.
- With **Highlights and notes** on, your highlights appear in Readest in yellow.
  Verso doesn't send their notes<!-- only:color --> and colours<!-- end -->, because
  Readest doesn't keep them. Removing a highlight in Verso removes it in Readest
  too, but a change to one that was already sent doesn't reach it.
- Highlights in a book that Readest can't match to one in your library don't
  show there.

### What is sent

Under **Syncing**, **What to send** has two choices:

- **Title and author** is available only for *CrossPoint*, *Readest* and *Another*.
  It defaults to on for *CrossPoint* and *Readest*, and off for *Another*. If you
  set up CrossPoint Sync's hosted server under *Other*, as *Another* was called
  before the *CrossPoint* option existed, Verso moves it to *CrossPoint* once, so
  book details are sent until you turn them off. Verso remembers your choice
  separately for each option. All addresses you enter under *Another* share one
  choice. When this is on, Verso sends the book's title, author, language and file
  name with each place. When it is off or unavailable, Verso sends only the code
  that matches the book, your place in it, how far through it you are, and the
  device's name and random code.
- **Highlights and notes** is available only for *CrossPoint*, *Readest* and
  *Another*, and is off until you turn it on. Verso remembers the choice separately
  for each option, like **Title and author**. When it is on, Verso sends each
  highlight's text, its note and the chapter it is in to the server, so the server
  can show them with the book. Highlights are sent one way only: nothing comes back,
  so highlights from the server never appear in Verso. Bookmarks aren't sent. If the
  server doesn't take highlights, the panel says so. [Sending
  highlights](#sending-highlights) says when they go out and what to expect.
  [Readest](#readest) keeps less of a highlight.

CrossPoint Sync hides books without a title or file name by default. To see
them without sharing book details, turn on **Show books without metadata**
under **Settings → Preferences** in the CrossPoint Sync app on each device.
To add details to an earlier entry, turn on **Title and author** in Verso,
open the book and choose **Sync now**.

### When it syncs

**When** sets what happens without you asking:

- **Get the newer place** looks for a place in the book that another device read
  further to: **Opening a book**, and **Waking up** with a book open. Both are on
  by default. With both off, only **Sync now** checks.
- **Send my place** sends your place **When I close a book or it sleeps** (on by
  default), and while you read.
- **While reading too** sets how often it is sent while you read: *Off*, *Every
  minute*, *Every 5 minutes* (the default) or *Every 15 minutes*. The send happens on the first
  page turn after that time. It is gray while **Send my place** is off.
- **Lowest battery for turning Wi-Fi on to sync** works with Automatic Wi-Fi
  (**Settings → General → Wi-Fi**). Opening, waking and closing a book turn Wi-Fi
  on for the sync when the battery is at the level you pick or charging: *Never*,
  *10%*, *20%* (the default), *30%* or *Always*. Wi-Fi goes off again about 90
  seconds later. **Sync now** always turns Wi-Fi on. Without Automatic Wi-Fi,
  this choice is gray and sync uses Wi-Fi only when it's already on.

While you read and when the Kindle goes to sleep, Verso can only send if Wi-Fi is
already connected. Otherwise, it saves your place and tries again when Wi-Fi
connects or the Kindle wakes. If you're switching devices, use **Sync now** before
putting the Kindle to sleep. It is also a tile in quick settings.

When another device has a newer place, Verso says so, for example *"Phone is
ahead"*, with the page, the percentage and when it was saved. **Go there** takes you
to that page and **Stay here** keeps you on this one. Turning the page is the same
as **Stay here**. An answer that arrives after you've turned the page, or after the
Kindle wakes, shows as a gray tab at the bottom of the page instead, such as `Phone:
page 214 ›`. Tap it to go there. It goes away on the next turn, or when you tap its
`×`. Verso never jumps on its own: **Go there** is the only thing that moves you,
and it leaves a way back.

A newer place can be earlier in the book. If another device has a new
place you haven't seen, Verso keeps it on the server. **Sync now** tells
you when this happens in the open book. Verso remembers the place so it
can offer it the next time you open the book, even with both checks off
or without a network.

The first **Sync now** for an account also sends your place in every book
you've opened before, the most recently opened first. Verso skips books
with a newer place on another device and tells you about it when you
next open them. Later taps send your place in the open book and any other pending
places. After you switch to another server or account, the first
**Sync now** sends all your books again. If another device read further in a
book on the new account, Verso offers that place instead of sending over
it.

### How a server finds a book

**How to recognise the same book** sets how the server tells which book is which:
*By what is in the file* (the default) or *By the file name*. Pick the same as on your other devices. In
KOReader this is the **Document matching method**, and its *Binary* setting is
*By what is in the file*. With *By the file name*, renaming a book's file makes it a
different book on the server: its place goes out under the new name.

With *By what is in the file*, a code made from samples of the file stands for the book, so
only identical copies of the same book sync with each other. Use *By the file name*
when your devices have different copies of a book, such as the ones Calibre converts
for each device. With *By the file name*, copies sync when their file names are the
same, extension included. After you change this setting, the next **Sync now** sends
all your books again under their new names. On a plain kosync server that's all it
takes. BookOrbit syncs only books uploaded to its own library, so upload the book
there too. Verso skips a book BookOrbit doesn't have and goes on with the others.
Only EPUB, PDF, CBZ and CBT books sync.

### Sending highlights

With **Highlights and notes** on, a new, edited or removed highlight goes out at the
same moments as your place: when you close the book, when the Kindle sleeps,
when it wakes, and while you read. Verso sends a book's highlights only after
your place in that book is on the server, because the server needs to know the
book first, and it sends them after the places. Turning the switch on, or
the first **Sync now** after you switch accounts, also sends the highlights in
every book you have highlighted, a few books at a time in the background
(**Sync now** sends them all). Highlights you made while the switch was off go
too.

When the Kindle goes to sleep it turns Wi-Fi off almost at once, so a highlight
you made just before sleep may not get out. It stays queued and goes when the
Kindle wakes. Until then it isn't on the server.

Things to know:

- Changing **How to recognise the same book**, or changing a book's file when matching by file
  contents, makes a new book on the server. The old one keeps its highlights.
- A highlight you remove while signed in to another account isn't removed from
  this one.
- Turning the switch on skips books in folders that are hidden or missing at
  that time.
- CrossPoint Sync passes new highlights on to the services connected there, such as
  Readwise.

## Screen and sleep

### Automatic brightness

**Auto**, the word under the sun in [quick settings](#opening-quick-settings), sets
the brightness from the light around you. It is experimental and off by default. Only
Kindles with a light sensor have it, such as the Paperwhite Signature Edition, the
Colorsoft, the Oasis, the Voyage and the Scribe. Auto uses the Kindle's own
automatic brightness, so the light behaves as it does in Amazon's reader. The
brightness changes when the light around you changes: the light goes down in the
dark, and off in very bright light. The level under **Light** follows within a few
seconds. Warmth stays where you set it.

Auto starts from the Kindle's own level, so the brightness may change when you
turn it on. If it's too bright or too dim, tap `+` or `−`. Auto stays on and
works from the level you chose. When you turn Auto off, the brightness stays
where Auto left it.

Verso's Auto is separate from the automatic brightness in the Kindle's
settings. While Verso is open, only Verso's Auto counts. The Kindle's setting
comes back when you leave Verso.

### Turning the screen

The **Rotate** tile in [quick settings](#opening-quick-settings) has four buttons:
**Portrait**, **Upside down**, **Left up** and **Right up**. With **Left up**, the
left side of the Kindle goes to the top. The same choice is in **Settings → Screen →
Rotation**.

<!-- only:auto-rotate -->
Oasis Kindles and the Kindle Scribe 2 also have **Auto-rotate**, which turns the
screen to follow the way you hold the Kindle. It has four choices:

- **Off** (the default) keeps the screen the way those buttons set it.
- **Portrait** keeps the screen tall and only turns it upside down. Use it
  to read lying on your side without the screen turning sideways.
- **Landscape** keeps the screen wide and only turns it upside down.
- **All** turns the screen to whichever side is up.

Choosing Portrait while the screen is wide, or Landscape while it is tall, turns it
at once. Auto-rotate turns the screen while reading and on Home, Library, Stats and
Settings. It waits while the Kindle lies flat or while a menu, sheet or keyboard is
open. Tapping one of the four sides turns Auto-rotate off. The **Rotate** tile is
black while Auto-rotate is on.
<!-- end -->

### Dark mode

**Settings → Screen → Dark mode** has a switch and these choices. They are gray
while dark mode is off.

- **Flashes in dark mode:** *Fewer*, *Balanced* (default) or *Cleaner*.
  *Cleaner* gives cleaner page updates, with more flicker, on screens that
  support it. Each one sets the three choices below it. If you change one of
  those yourself, none of the three is black.
- **Clear the page after this many pages:** *Same as light mode*, *6*,
  *12*, *24* pages or *Never*.
- **Pictures and covers:** *No flash*, *Only the picture* (default), which flashes
  only the part of the screen with the picture, or *Whole screen*.
- **Flash at the start of a chapter** (off by default).

### Sleep screen

When the Kindle sleeps, it shows the cover of the book you're reading (or read
last), or the book's title. To use your own pictures, put PNG or JPEG files in
`/mnt/us/verso/sleep/`, without subfolders, over USB or through Wi-Fi
transfer's **Files → Sleep pictures**. Then open **Settings → Screen**. The rows
under **When it sleeps** each open a panel:

- **Show:** *Book cover* (default), *Pictures*, or *Cover in a book, else
  pictures*, which shows the cover if the Kindle goes to sleep in a book, and a
  picture otherwise.
- **Cover:** *Whole* (default) shows the whole cover, with bars on two sides, and
  *Fill* enlarges it until it fills the screen. Covers seldom have the screen's
  shape, so *Fill* cuts off a little of the cover's top and bottom, or of its
  sides. *Black sides* (default) and *White sides* set the colour of the bars,
  and of any transparent part of a cover. Right after a change, the next sleep
  may still show the other colour while the new one is prepared.
- **Line under the cover:** how far you are in the book, on a line under the cover. See
  [The line under the cover](#the-line-under-the-cover).
- **Pictures:** how your own pictures show.

The **Cover** and **Line under the cover** rows are gray while no cover can
show. The **Pictures** row is gray with **Show** on *Book cover*, but it still
opens, because it says where to put pictures.

If your Kindle has a passcode, waking it shows the Kindle's own passcode
screen over its own lock screen, the same as without Verso. After you enter
the passcode, Verso comes back to the book or page you were on, usually within
a second.

### The line under the cover

The line under the cover says how long is left in the chapter, with a progress
line of the whole book over it. The line never covers the cover, which stands
right above it. With **Cover** on *Whole*, the cover is a little smaller to make
room. On *Fill* it keeps its full width and is made a little shorter, so the line
cuts nothing more off. The panel shows the lower part of your sleep screen, and
every change shows there at once:

- **Show it** turns the line on or off. It is on by default. Turned off, it
  keeps what you chose.
- **In this chapter** and **In the book** are what the line can say: the time or
  the pages left, the chapter's title, and the percent read. Under each is what
  it says now for the book you read last. Tap one to add it, and tap it again to
  take it away. The line has room for two, the first on the left and the second
  on the right. A third takes the place of the one you chose first.
- **Progress line:** *None*, *Chapter* or *Book* (default), which has a part for
  each chapter.

When Verso doesn't know the time left yet, the line says the pages. In a book
without chapters it tells of the whole book. A finished book says *Finished*, and
a book you haven't started has no line. Two long texts may not fit side by side.
They then leave out *in this chapter* and *in the book*, and a long title ends in
"…". The line never shows on your own pictures.

### Your own pictures

In the **Pictures** panel:

- **Show them:** *Shuffled* (default), which shows every picture once before any
  repeats, or *In order*, by file name.
- **Always the same one** opens a grid of the pictures that are ready, each shown
  small with its file name under it, and a check mark on the chosen one. Tap a
  picture to choose it. The bars and transparent parts show as they will at
  sleep. A picture added a moment ago can show as an empty frame until its small
  version is ready. You can still pick it.
- **Size:** *Fill* (default), which crops a picture to fill the screen, or
  *Whole*, which shows the whole picture.
- **Behind the picture:** what shows through the transparent parts of a PNG, and
  in the bars around a whole picture: *White*, *Black* or *Page* (default), which
  leaves the page you were on visible behind it, in light or dark mode.

If the file of the one picture is deleted, renamed or damaged, the book cover
shows instead. The **Pictures** row keeps naming the missing file, so you can see
what to fix. Verso never shows another picture in its place. A file you just
deleted can still show until Verso next looks through the folder. Going back to
*Shuffled* or *In order* goes on where those left off.

The panel says how many pictures there are, and how many were skipped. With **Show**
on *Book cover* Verso doesn't look in the folder, so it may only say where to put
them. A picture is skipped when it is damaged, in another format, more than 8,192
pixels on a side, or larger than 25 megapixels (16 megapixels on Kindles with 512 MB
of memory). Pictures inside a subfolder aren't used, and the panel says so when the
folder has one.

## Settings and updates

### Opening quick settings

**Quick settings** is a panel at the side of the screen with tiles and the
light. To open it, swipe down anywhere on Home, in Library, in Stats, in a
catalog, in Settings, on a page of a book or in its Contents, Notes and Search.
If a panel is open there, it closes and quick settings takes its place. You can
also tap the battery at the top of the screen: on Home, in Library, in Stats, in
a catalog, in the book menu, and in a book's Contents, Notes and Search. In
Settings a tap on the battery does nothing.

It opens on the right. If **Settings → General → Your hand** is **Left**, it
opens on the left. To open it on the other side, swipe down near that edge of
the screen. To close it, tap beside it or swipe up.

While you select text, look at a zoomed picture or drag something, a swipe down
does what it always does there, and quick settings stays closed. It also stays
closed while the keyboard is open, while Verso asks you a question, and while
Wi-Fi transfer or calibre is connected in Settings. On the page where you choose
the tiles of quick settings, swiping down doesn't open it either.

### Tiles

Quick settings has up to 12 tiles, the same on every screen. Up to 8 stand in two
columns, and more than 8 in three. When the Kindle is turned to landscape, they are
always in three columns. A black tile is on and a white one is off. A tile with a
dashed outline is still switching. A tile with a gray name can't be used now. A dot
on **Settings** means that a Verso update is waiting. A new install has:

- **Wi-Fi**
- **Bluetooth**, on Kindles that have it. Pair devices in Amazon's Settings.
  When you switch Bluetooth off, the tile changes at once, but the Kindle may
  take about 20 seconds to finish.
- **Dark**, which switches dark mode. Covers, pictures and QR codes stay as
  they are, and coloured text is adjusted so it stays readable.
- **Rotate**, which shows four sides in place of the tiles: **Portrait**, **Upside
  down**, **Left up** and **Right up**. The arrow in the bottom corner goes back to
  the tiles. <!-- only:auto-rotate -->You choose **Auto-rotate** here
  too.<!-- end -->
- **Refresh**, a full-screen flash that clears ghosting
- **Transfer**
- **Page taps**, which switches **Settings → Reading → Tapping the page** on or
  off. While it's off, a tap on the page of a book does nothing, and you swipe up
  for the **book menu**.
- **Exit**, back to the Kindle's home screen
- **Settings**

Other tiles you can add:

- **SSH**
- **Sleep**, which works like the power button. It doesn't work during an
  update download or while Keep awake is on.
- **Report**, which saves a [problem report](#problem-reports)
- **Animation**, on Kindles that offer **Page turn animation** in
  **Settings → Reading**. It switches that setting on or off.
<!-- only:page-buttons -->
- **Swap keys**, on Kindles with page buttons. It switches **Settings →
  Reading → Swap page buttons** on or off.
<!-- end -->
- **Slide flash**, on Kindles that offer **Page turn animation**. It switches
  **Settings → Screen → Clear the page → Slide instead of flash**
  (experimental) on or off. It does nothing while the page turn animation is
  off.
- **Deep black**, on devices with a black and white screen. It switches
  **Settings → Screen → Deeper blacks in pictures** on or off,
  and the pictures below quick settings change at once.
- **Sync**, while sync with a server is on. It works like **Sync now** in
  **Settings → Sync → Phone and other e-readers**, and a message shows the result.
- **About**, which opens [About this Kindle](#about-this-kindle) over the
  screen you are on: the device details, memory, storage and processor
  use. Back returns you to that screen.
- **Screenshot**, which saves a picture of the screen five seconds after
  you tap it. See [Screenshots](#screenshots).
- **Calibre**, which connects to calibre on your computer (see [Books from
  calibre](#books-from-calibre)).

The light is under the tiles:

- **Light:** `+` and `−` change the brightness, from 0 to 24.
  Hold one to keep going.
- **Warmth**, on Kindles with warm LEDs. It works the same way.
- **Auto**, the word under the sun, on Kindles with a light sensor. See
  [Automatic brightness](#automatic-brightness).

Hold a tile for about half a second to open its settings instead of switching
it. If Settings is already open, it goes to that page there. These tiles have
settings to open:

| Tile | What it opens |
|---|---|
| Wi-Fi | General → Wi-Fi |
| SSH | General → Advanced |
| Transfer | Library → Wi-Fi transfer |
| Calibre | Library → calibre |
| Dark | Screen → Dark mode |
| Rotate | Screen → Rotation |
| Refresh, Slide flash | Screen → Clear the page |
| Deep black | Screen |
| Sleep | Screen → Show, under *When it sleeps* |
| Page taps | Reading → Tapping the page |
| Animation<!-- only:page-buttons -->, Swap keys<!-- end --> | Reading |
| Sync | Sync |

The settings open over the screen you are on, so **Close** or **Back** returns you
to it. You can lift your finger anywhere, and nothing in Settings changes. The other
tiles do nothing when held.

### Choosing the tiles

Choose and order the tiles in **Settings → General → Quick settings**. The page
shows the tiles where they are in the panel. The tiles that aren't in it are at
the bottom, under **Not in the panel**.

Tap a tile to see what it does. The tile turns black, and a line above the
tiles at the bottom says what it is for. The button beside it, **Put it in** or
**Take it out**, adds the tile after the last one in the panel or takes it out.
Tap the black tile again to let go of it.

Drag a tile to move it. You don't have to hold it first. The tile goes to the
place under your finger, and the other tiles move along. Drag a tile up from the
bottom to add it where you want it, or down to the bottom to take it out. What
you see when you lift your finger stays. If you lift it anywhere else, the tile
goes back to where it was.

The panel has room for 12 tiles. When it is full, take one out before you add
another. **Settings** can move, but it is always in the panel. Every change is
saved when you lift your finger.

An update doesn't change your tiles: a tile it brings waits under **Not in the
panel**. The **Exit** tile is the one exception. If you didn't have it and had
fewer than 12 tiles, it was added once, before **Settings**. If you take it out,
it stays out.

### Screenshots

The **Screenshot** tile isn't in the panel on a new install. [Add
it](#choosing-the-tiles) first. Tapping it closes quick settings and shows
"Screenshot in 5 seconds". Tap that message to cancel. The five seconds give you
time to open what you want in the picture, such as a lookup, a menu or quick
settings itself. The picture shows the screen as it is when the time is up, without
the countdown or other messages. Verso saves it as a PNG named by the date and time,
such as `2026-12-08 14-03-21.png`, in the `verso/data/screenshots` folder. You can
copy it over USB, or from the **Screenshots** tab of Wi-Fi transfer. Sleep cancels
the countdown.

### Automatic Wi-Fi

**Automatic Wi-Fi** keeps Wi-Fi off while you read. Wikipedia, Translate, Wi-Fi
transfer, updates, downloads and a running SSH server turn it on when they need
it. It goes off again 90 seconds after the last of them is done, and whenever
the Kindle sleeps. **Settings → General → Wi-Fi** has one choice of three:

- **Off:** Wi-Fi stays off until you turn it on.
- **On:** Wi-Fi stays on.
- **Automatic** (the default): Wi-Fi turns on only when something needs it. This
  saves battery.

**Off** and **On** turn Automatic Wi-Fi off. **Off** also stops SSH, and turning
Wi-Fi back on doesn't restart it.

The **Wi-Fi** tile is black while Wi-Fi is on. With Automatic Wi-Fi, tap it while
it is white to keep Wi-Fi on until the Kindle sleeps, and tap it while it is black
to turn Wi-Fi off. If something still needs Wi-Fi, it stays on until 90 seconds
after that is done. The choice in Settings stays **Automatic**. Without Automatic
Wi-Fi, the tile does the same as **Off** and **On**.

When you leave Verso, even through a crash, Wi-Fi goes back to how it was
before, unless that would cut off a running SSH server. Bluetooth stays on, but
a remote may disconnect for a moment when Wi-Fi turns off.

### Using Settings

**Settings** (a tile in quick settings) has five pages, with a tab for each at the
bottom of the screen:

- **Reading:** text, layout, page numbers, highlights, dictionaries and turning
  pages.
- **Library:** folders, covers, Home, and the ways to add books.
- **Screen:** dark mode, clearing the page, rotation and the sleep screen.
- **Sync:** keeping your place the same in other readers, and bringing it over
  from them once.
- **General:** your hand, the tiles of quick settings, Wi-Fi, languages, the
  interface font, updates, help, **Advanced** and **Exit**. **Updates** has a dot
  when an update is available.

Swipe left or right to turn the pages of a tab. After its last page, a swipe left
opens the next tab. On its first page, a swipe right goes back to the end of the
tab before it. This works on the five tabs only, not on the pages behind a row.

Tap anywhere on a row to change it. A row with a switch turns on or off at once.
A row with `›` opens a panel with its choices, or a page of its own. A tap in a
panel changes the setting at once, and the panel stays open. Hold `−` or `+` to
keep changing a number. To close a panel, tap outside it.

In landscape a settings page has two columns, so more of it shows at once. A
name too long for its column is cut. A page with one short list, or with a list
you put in order yourself, has one column in the middle.

**Close**, at the bottom right, leaves Settings. If **Your hand** is **Left**, it is
at the bottom left. One level deeper, as in **Advanced** or **Quick settings**, it
is **Back** instead. Settings opens on the tab you last chose or swiped to, until
you leave Verso.

**Help** has this guide, the gestures, problem reports, the first setup and [About
this Kindle](#about-this-kindle). The guide opens on its chapters. Tap one to
read it or to see its parts. Swipe left or right to turn the pages of a long
text. An underlined word opens the part it names, and **Back** returns to where
you were. The guide is in English.

**Gestures**, also in Help, shows the swipes and taps to use while reading, each
with a small picture. It is the last page of the first setup.

**Search** (the magnifying glass at the top right) finds a setting by its name or by
a related word: *night* finds Dark mode. Names from earlier versions of Verso work
too. In another interface language, so do the English names and words. Under each
result you see where it lives. The results are the settings themselves, so you can
change one right there. The ones that open a page or a panel open it, and **Back**
then returns to the results.

### Language and interface font

- **Language** (**Settings → General → Language**) sets the language of Verso's
  menus, buttons and messages: English, Ukrainian, German, Polish, Catalan,
  Brazilian Portuguese, European Portuguese, Bulgarian, Spanish, French or
  Turkish. The change applies at once, with one full refresh. Text that isn't
  translated yet shows in English. Choosing a language also adds its keyboard,
  when Verso has one.
- **Interface font** (**Settings → General → Interface font**) replaces Inter,
  the font of buttons, labels, rows and the keyboard, with any font you can pick
  for reading, including the Kindle's reading fonts. **More fonts** shows the
  next ones. Titles and the dictionary stay in Literata. The whole interface
  redraws at once, with one full refresh, and an open book keeps its page. Verso
  scales the font so its capitals are as tall as Inter's, so nothing moves.
  Letters the font lacks still draw, from Inter. If the font's file is gone, for
  example after you remove a font pack, Verso uses Inter and the row says so. It
  uses your font again when the file comes back. Thin fonts can be hard to read
  at small sizes on e-ink.

### Advanced settings

**Settings → General → Advanced** has **Letter drawing**, **Hanging punctuation** and
**Sharper letters**, which [How letters are drawn](#how-letters-are-drawn)
describes, and these:

- **Prepare books ahead** lets Verso prepare books you’re likely to read next so
  they open faster. Verso starts after five seconds of inactivity on Home or in
  Library. **Automatic** (the default) skips this below 20% battery unless the
  device is charging. **Charging only** stops preparation when charging stops.
  **Off** keeps existing layouts and still lets Verso save layouts as you open
  books.
- **Stop the Kindle Store** (on by default): while Verso runs, it turns off
  several of Amazon's background services to free memory, and brings them back
  when you leave. This switch also turns off the Kindle Store's helper, which
  frees about 10 MB more. If the Store started only a few seconds before Verso,
  its helper is left running for that session. Turn the switch off to keep the
  helper running while you read. The change takes effect the next time you start
  Verso. The Store works again as soon as you exit.
- **SSH** lets you control the Kindle from a computer. It is for people who know
  SSH: Dropbear with `sftp-server`, on port 2222.
  It accepts only key logins, with the keys in
  `/mnt/us/verso/ssh/authorized_keys`, and announces itself as `verso.local`.

**Developer mode:** tap the version line in **Settings → General → Updates** five
times to turn it on or off. It lets you edit Verso's live data in Wi-Fi transfer's
Files tab, and adds a **Developer** page to Advanced with **Keep awake**. Keep awake
stops idle sleep, the power button and the sleep cover from putting the Kindle to
sleep, until the Kindle restarts or you turn Keep awake or developer mode off.

### Updates

Verso gets its updates from this fork's [GitHub
Releases](https://github.com/yurasmetanka/Verso/releases), over HTTPS. It never
offers a release of the original project, and it refuses one that you copy to the
Kindle. It checks when it starts and when the Kindle wakes, at most every 6 hours,
and only over Wi-Fi that is already on. You can turn this off with **Settings →
General → Updates → Check automatically**, and check at any time with **Check now**.
The page says what is wrong when a check fails. While this fork has no release yet,
it says *Up to date*.

<!-- only:web -->
A development build, installed from a computer with `scripts/deploy.sh`, never
checks by itself. **Check now** offers it the newest release, also when both have
the same version number. After that update Verso checks automatically again.
There is no **Go back** to a development build with the release's own number.
<!-- end -->

With Automatic Wi-Fi, Verso also checks whenever Wi-Fi comes on for something
else. And if a day has passed since the last check when Verso starts or the
Kindle wakes, Verso turns Wi-Fi on itself to check. It does this at most once a
day, and not below 20% battery unless the Kindle is charging.

- **Safety checks:** every update is verified against Verso's built-in
  cryptographic signature (**minisign**) and SHA-256 checksums before anything
  is installed. Downloads need at least 20% battery (or a charger) and enough
  free space. They keep the Kindle awake while they run, and pick up where they
  left off if you retry.
- **Installing:** when an update is ready, the launcher replaces only the parts
  that changed. It keeps a journal as it goes, so a crash or power loss midway
  is safe. It keeps the previous version in `/mnt/us/verso/update/previous/`
  and starts the new one on a 2-minute trial. If the new version crashes,
  hangs, or fails to start twice in a row across a power loss, the launcher
  **rolls back automatically**. A row on Home then tells you why.
- **If switching fails:** if the launcher can't finish switching versions at
  all (for example, because storage is full), Verso doesn't start. Instead,
  plain text on the screen says *Verso could not finish switching versions* for
  8 seconds, and a problem report is saved. Free some space or restart the
  Kindle and try again, or install Verso again from its zip or KPM package.
- **When an update is ready**, the top of **Settings → General → Updates** says
  what is new. **All changes** shows its release notes, and **Skip this one**
  stops the news about this version. **Update** asks first, and says how much it
  downloads. **Update** there installs it. If you choose **Later**, or leave the
  page without choosing, the row on Home goes away until Verso next checks for
  updates.
- **While it downloads**, a panel on the same page shows how much has arrived.
  **Stop** ends the download. When everything is here, Verso checks the files
  and restarts by itself. If the download fails, the panel says why, and that
  nothing was changed. **Try again** is there when trying again can help.
- **Release notes:** after an update, a row on Home opens **What’s new**, with
  the notes for up to five versions since the one you had, the newest first.
  Long notes have pages: swipe, or use ‹ and ›. **Settings → General →
  Updates → What’s new** shows the current version's notes again.
- **Go back:** **Settings → General → Updates → Go back to** the version before
  undoes the last update. After you install or remove a download, Go back is hidden
  until the next update.
- **Highlight styles after going back:** if you go back to a version from before
  highlight styles<!-- only:color --> and colours<!-- end -->, its books show
  underlines and strikethroughs<!-- only:color -->, and coloured
  highlights,<!-- end --> as plain highlights. In a book with such a highlight, that
  version can't save new highlights, notes or bookmarks until you update again.

### Updating without Wi-Fi

If your Kindle never goes online, you can update it from a file.<!-- only:web -->
This works from Verso 0.6.0 on. An older Verso doesn't look for files, so update it
once by unpacking the release zip by hand, as for a first install, or update it
online.<!-- end -->

1. Connect the Kindle to your computer and copy `verso-<version>.zip` to the top
   folder of the Kindle drive, or to its `documents` folder. This is the same zip as
   a first install, and it stays packed.<!-- only:kobo --> On a Kobo, copy
   `verso-<version>-kobo.zip` to the top folder of the drive.<!-- end -->
2. Check that you copied the zip itself. Some browsers and computers unpack a zip
   when it downloads (Safari on macOS may), and Verso can't use the unpacked folder.
3. If you installed any [downloads](#downloads), such as fonts or Russian word
   forms, copy their files from the same release beside the zip. They are named like
   `fonts-serif-<version>.tar.gz`<!-- only:kobo -->
   (`kobo-fonts-serif-<version>.tar.gz` on a Kobo)<!-- end -->. A download you
   installed keeps the old version of its files until you do this, so the update
   waits for the file of any installed download that the new release changes. A file
   for a download you haven't installed is installed along with the update.
4. Eject the Kindle and start Verso.

Home and **Settings → General → Updates** now offer the update as coming from a
file, with its release notes. **Update** asks first, and says which downloads it
also installs. If a file is still missing, it names the file. **Update** there
restarts Verso into the new version. It uses the same checks, 2-minute trial,
automatic rollback and **Go back** as an online update, and it never turns Wi-Fi on.
Skipping works as it does for an online update. If you leave the page without
choosing, the offer is hidden on Home until you start Verso again or copy a
different file.

Once the new version has started, Verso deletes the files the next time it starts,
you open **Settings → General → Updates** or you install another update from a file.
If the update is rolled back, it keeps them. Only the files the update used are
deleted: other copies, such as an older zip or a second copy in another folder, stay
until you delete them.

Verso ignores a file it can't use. **Settings → General → Updates** names up to
three of them, each with a reason:

- *is for an older version*: the release is older than the one you have.
- *isn’t a release zip from 0.6.0 or later*: the zip is from an older release,
  or someone unpacked it and zipped it again. Copy the zip from the release page
  without changing it.
- *needs a newer version first*: the release uses a format your Verso can't read
  yet. Update Verso online, or by hand, first.
- *isn’t one of this app’s own releases, so it was ignored*: the file is a release
  of the original project, or it was changed after it was signed. Copy the zip from
  [this fork's releases](https://github.com/yurasmetanka/Verso/releases).
- *is damaged*: the copy is incomplete or broken. Copy it again.

A damaged download file stops the update before anything changes. A message names
the file, and you copy it again.

### Downloads

**Settings → General → Updates → Downloads** lists optional extras that updates
then keep up to date. Dictionaries have their own list, under **Settings →
Reading → Dictionaries → Get more**. The extras are:

- Russian word forms
- serif fonts: Charis, Source Serif 4, EB Garamond and Libron
- Atkinson Hyperlegible Next
- **Scripts** fonts for Thai, Armenian, Georgian, Khmer, Myanmar, Ethiopic,
  Sinhala, Gurmukhi and Odia. Arabic, Hebrew, Indic and CJK text already uses
  the Kindle's own fonts, in the interface, lookups and books.

When Verso is up to date, it also offers these downloads right where they're
needed:

- **More fonts…** at the end of the font list in Text;
- Russian word forms, shown as *Not installed* with their size, in
  **Dictionaries → Word forms**;
- **Download**, when a Russian lookup finds nothing.

**Install** and **Remove** restart Verso to Home, keeping your place in the
book, and use the same safety checks and rollback as an update. Installing a
download requires the latest version of Verso. Removing one doesn't need Wi-Fi;
its files are cleaned up at the next update or download.

To install a download without Wi-Fi, copy its file from the release of the
version you have installed, such as `fonts-serif-<version>.tar.gz`, to the same
place as an update zip: the top folder of the Kindle drive or its `documents`
folder. Downloads then lists it as *From a file on your Kindle*, and **Install**
uses the file instead of downloading. Verso deletes the file once the download
is installed. A file from another release isn't used. This works once the
version you have came from an update made by Verso 0.6.0 or later, or from
unpacking its release zip. It also needs Verso to be up to date with the newest
release it knows of; otherwise, update Verso first.

After fonts change, Verso lays out books again. Books that Verso hasn't
prepared in the background may take longer to open the first time.

## When something goes wrong

### Problem reports

To save a problem report, use **Settings → General → Help → Report a
problem**<!-- only:web -->, or **KUAL → Verso → Create problem report** if Verso
can't start<!-- end -->. It writes `report-<date>-<time>.txt` to
`/mnt/us/verso/reports/`. When Verso exits unexpectedly, it saves a `crash-*.txt`
there too, keeping the newest five.

Verso never sends a report itself. When it is saved from **Help**, a panel shows a
QR code and the address
[github.com/yurasmetanka/Verso/issues/new](https://github.com/yurasmetanka/Verso/issues/new).
Scan the code with your phone, or open the address on a computer, and sign in to
GitHub. Describe what went wrong there and attach the report. To get the file, open
**Wi-Fi transfer → Files → Reports**, or connect the Kindle over USB.

A report includes a summary of recent sessions, the version, the update state,
settings that don't identify you, up to 10,000 lines of log and hardware
diagnostics. Book paths, library folders, API keys and the device's name are
left out or replaced with `<book N>` or `<redacted>`. Local network (LAN) IP
addresses are kept. Dictionary names, the names of connected remotes, and
names inside a faulty book (such as chapter files and fonts) may remain, so
read through the text file before you attach it: anyone can read an issue on
GitHub.

### About this Kindle

**Settings → General → Help → About this Kindle** shows what the Kindle is and what
it is using now, so a problem report can carry real numbers.<!-- only:kobo --> On a
Kobo or a Tolino, the page is called **About this Kobo** or **About this Tolino**.
It shows no firmware version there yet.<!-- end -->

- **At the top** are the model, the firmware version, the Verso version with its
  build, and how long the Kindle has been running since it last restarted (on
  older Kindles that is time awake, as their clock stops while asleep).
  **IP address** is the Kindle's address on your Wi-Fi network, or
  **Not connected** when Wi-Fi is off or hasn't joined a network.
- **Memory and storage:** **Free memory** is what is still available to apps, of
  all the Kindle has. **Used by this app** is how much of it Verso itself holds.
  **Free storage** is the space left for your books and files. The processor
  lines show how busy it is and how much of it Verso is using. Where the kernel is too old to report available memory (the
  Paperwhite 2, Basic 1 and Voyage), Verso works out the free figure itself and
  marks it *(est.)*.
- **Measuring again:** the button at the top right reads everything once more.
  **Keep measuring** reads memory and processor use every 3 seconds. It is off
  every time the page opens, and again if you turn the screen, because measuring
  costs battery and a little screen wear, and the readings then include the cost
  of taking them.

The page shows no serial number and no account information, so you can photograph it
for a [problem report](#problem-reports).

The optional **About** tile in [quick settings](#opening-quick-settings) opens this page
over the screen you are on, such as an open book.

### Known limitations

- **Amazon books:** some firmware versions may not tell Verso when a
  book is closed. You then stay in the Kindle's interface and start Verso
  yourself. If you searched in Library before you opened the book, the search is
  gone when Verso comes back.
- **Text files and KOReader:** KOReader lays a `.txt` out as preformatted text, so
  its reading position can't be matched in Verso. Verso doesn't offer or import
  KOReader progress for text files. FB2 books are matched like EPUBs.
- **PDFs and comics:** PDFs don't support text selection, highlights or
  dictionary lookup.
- **MOBI, AZW3, KFX and progress sync:** progress sync with a server skips MOBI,
  AZW3 and KFX books, and KOReader doesn't open KFX.
- **Amazon's own reader:** it gets Verso's place only in books it has opened
  before, and not in older MOBI files or KFX picture books.
- **Comic panels:** Verso finds panels by the blank gutters between them. When
  art or a speech balloon crosses a gutter, or the gutters are slanted, panels
  can be joined into one larger step, or the page shows whole. A landscape
  page with a gutter down its middle is read as two facing pages, left page
  first (right page first in right-to-left comics). PDFs don't have *Panels*.
  When panels come out wrong, *Grid* zooms the same way on every page.
- **Comic panels and saved places:** KOReader progress, progress sync and bookmarks
  keep only the page, so they open on its first panel. Reading stats count pages,
  not panels.
- **Right-to-left text files:** an Arabic or Hebrew `.txt` book must be saved
  as UTF-8 or UTF-16. Older Arabic and Hebrew encodings aren't recognised in
  text files.
- **Wi-Fi transfer** uses plain HTTP on your local network. By default it is
  protected only by the pairing code, and with **Ask for a code** off it isn't
  protected at all, so use it only on networks you trust.
