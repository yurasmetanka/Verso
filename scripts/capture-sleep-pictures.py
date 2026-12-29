#!/usr/bin/env python3
"""Sleep pictures captures (portrait): the Screen tab's rows under "When it
sleeps" and their panels (Show, Cover, Pictures) with one picture ready, and
the sleep screen showing that picture, filled and whole (Home shows through
the bars), a transparent picture over Home and on white (its own folder,
state/clear), an open book's cover, whole and filling the screen. Then one
picture chosen (its own folder, state/picker, with distinctly patterned
pictures so the cells read: a book cover, a disc, stripes and a cross): the
rows, the Pictures panel with its tile black, and the grid with the cover
checked. The Pictures panel with no pictures, with the only one in a
subfolder, and with 200.

Then the line under the cover (`line-*`): what it can say, in each colour and
framing, for books with more and less known of them, from Home, Library and a
book; and its panel, for either hand. `--line` captures only these, and
`--cover FILE` gives their book another cover.

Run `cargo build` first. Output and disposable state stay under
screenshots/sleep-pictures; the sleep folder is state/sleep, beside each
scene's data folder.
"""
import json
import shutil
import struct
import sys
import zlib
from concurrent.futures import ThreadPoolExecutor

import sim

OUT = sim.out_dir('sleep-pictures', clean=True)
# Captures of the line at the same time, each its own simulator and state.
JOBS = 4
DEVICE = 'pw5'
# The rows above Show on Settings → Screen: dark mode, clearing the page,
# deeper blacks, rotation, and the heading.
ABOVE_SHOW = ('row', 'row', 'note', 'row', 'heading')
# The Pictures panel's wide tile, for the right hand.
ALWAYS_ONE = (960, 949)


def png_gray(path, w, h, pixel):
    """A grayscale PNG whose pixel (x, y) is `pixel(x, y)`."""
    rows = []
    for y in range(h):
        row = bytearray([0])
        for x in range(w):
            row += bytes([pixel(x, y), 255])
        rows.append(bytes(row))

    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))

    header = struct.pack('>IIBBBBB', w, h, 8, 4, 0, 0, 0)
    path.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', header) + chunk(b'IDAT', zlib.compress(b''.join(rows))) + chunk(b'IEND', b''))


def transparent_png(path, w=600, h=800):
    """A dark disc with a light ring on a see-through square."""
    def pixel(x, y):
        d = ((x - w / 2) ** 2 + (y - h / 2) ** 2) ** 0.5
        return (40, 255) if d < 200 else (230, 255) if d < 240 else (0, 0)

    # Gray+alpha rows, like png_gray but with the disc's alpha.
    rows = []
    for y in range(h):
        row = bytearray([0])
        for x in range(w):
            row += bytes(pixel(x, y))
        rows.append(bytes(row))

    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))

    header = struct.pack('>IIBBBBB', w, h, 8, 4, 0, 0, 0)
    path.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', header) + chunk(b'IDAT', zlib.compress(b''.join(rows))) + chunk(b'IEND', b''))


def capture(name, steps, settings, state=OUT / 'state', library=OUT / 'books'):
    data = sim.state(state / name, library, {'page_flash': 6, 'screen_flash': 0, **settings})
    sim.run(OUT / f'{name}.png', steps, data, library, device=DEVICE, quiet=False)


# Twelve chapters, as long as they are in the design.
STARTS = (0, 890, 1670, 2150, 2970, 3670, 4540, 5310, 6160, 6930, 7720, 8570)
KNOWN = dict(percent=18, chapter_head='A Case of Identity', left=12, chapter_page='21 / 33', page_total='100 / 558',
             main_page=100, main_pages=558, chapter_minutes=31, book_minutes=450, marks=[[at, 1] for at in STARTS])
NO_CHAPTERS = {k: v for k, v in KNOWN.items() if k not in ('chapter_head', 'marks', 'chapter_minutes', 'chapter_page')}
LONG = 'The Strange Adventure of the Gentleman Who Was Never at Home on a Wednesday'
LEFT_TWO = {'sleep_line_texts': ['chapter_time', 'book_percent']}


def line_scene(name, settings=None, info=KNOWN, book=None, cover=1, steps=('--sleep',), progress=1890, **state):
    """`steps` from Home with one book, read to where `info` says. `book` is a
    file for it, or an EPUB is made with `cover`. The first start indexes the
    book, the second has its record and prepares its cover."""
    folder = OUT / 'line' / name
    folder.mkdir(parents=True, exist_ok=True)
    if book:
        shutil.copyfile(book, folder / book.name)
    else:
        sim.epub(folder / 'book.epub', 'The Adventures of Sherlock Holmes', author='Arthur Conan Doyle', cover=cover)
    data = sim.state(OUT / 'state' / f'line-{name}', folder, {'page_flash': 6, 'screen_flash': 0, **(settings or {})})
    scratch = OUT / f'line-{name}-first.png'
    sim.run(scratch, [], data, folder, device=DEVICE)
    record = {'last_opened': 9, 'finished': False, **state}
    if info is not None:
        record.update(position='fixture-anchor', page=3, progress=progress, reading_info=info or None)
    found = json.loads((data / 'library.json').read_text())['books'][0]
    (data / 'books').mkdir(exist_ok=True)
    sim.write_json(data / 'books' / f"{found['id']}.json", record)
    (data / 'home.json').unlink(missing_ok=True)
    sim.run(scratch, ['--settle'], data, folder, device=DEVICE)
    scratch.unlink()
    sim.run(OUT / f'line-{name}.png', ['--settle', *steps], data, folder, device=DEVICE)


def capture_line(cover):
    """`cover` is the book's: a file, or one of `sim.cover_png`'s."""
    s = sim.Screen(*sim.DEVICES[DEVICE])
    wide, narrow = OUT / 'wide.png', OUT / 'narrow.png'
    png_gray(wide, 600, 400, lambda x, y: 60 + x // 5)
    png_gray(narrow, 200, 800, lambda x, y: 60 + y // 8)
    many = {**KNOWN, 'marks': [[n * 10_000 // 130, 1 if n % 10 == 0 else 2] for n in range(130)]}
    comic = dict(percent=9, page_total='18 / 190', main_page=18, main_pages=190)
    settings = [*sim.open_settings(s.size, s.dpi), *sim.tap(sim.settings_tab(s.size, s.dpi, 'screen')), '--settle']
    line_row = sim.settings_row(s.size, s.dpi, (*ABOVE_SHOW, 'row', 'row'))
    # Its tiles are three to a row; "Show it" is the wide one over them.
    show_it = (906, 913)
    with ThreadPoolExecutor(JOBS) as pool:
        jobs = []

        def shoot(name, *args, **options):
            jobs.append(pool.submit(line_scene, name, *args, **{'cover': cover, **options}))

        # By the design's numbers.
        shoot('01-one-thing', {'sleep_line_progress': 'none'})
        shoot('02-progress-of-the-book')
        shoot('03-progress-of-the-chapter', {'sleep_line_progress': 'chapter'})
        shoot('04-two-things', LEFT_TWO)
        shoot('05-white-sides', {**LEFT_TWO, 'sleep_cover_background': 'white'})
        shoot('06-settings-screen', steps=settings)
        panel = [*settings, *sim.tap(line_row), '--settle']
        shoot('07-panel', steps=panel)
        shoot('08-other-choices', {'sleep_line_texts': ['chapter_pages', 'book_percent'], 'sleep_line_progress': 'chapter'},
              steps=panel)
        shoot('09-off', steps=[*panel, *s.tap(*show_it), '--settle'])
        left_settings = [*settings[:-3], *sim.tap((s.w - sim.settings_tab(s.size, s.dpi, 'screen')[0],
                                                   sim.settings_tab(s.size, s.dpi, 'screen')[1])), '--settle']
        shoot('left-panel', {'hand': 'left'}, steps=[*left_settings, *sim.tap(line_row), '--settle'])
        # What is known of the book.
        shoot('new', info=None)
        shoot('finished', LEFT_TWO, finished=True)
        shoot('no-chapters', LEFT_TWO, NO_CHAPTERS)
        shoot('no-time', LEFT_TWO, {**KNOWN, 'chapter_minutes': None, 'book_minutes': None})
        shoot('estimated', {'sleep_line_texts': ['chapter_time', 'book_time']}, {**KNOWN, 'estimated': True})
        shoot('130-chapters', LEFT_TWO, many)
        shoot('title', {'sleep_line_texts': ['chapter_title', 'book_pages']})
        shoot('long-title', {'sleep_line_texts': ['chapter_title', 'book_time']}, {**KNOWN, 'chapter_head': LONG})
        shoot('comic', LEFT_TWO, comic, sim.FIXTURES / 'comic.cbz', progress=900)
        shoot('pdf', LEFT_TWO, NO_CHAPTERS, sim.FIXTURES / 'text.pdf')
        # The covers.
        shoot('no-cover', LEFT_TWO, cover=None)
        shoot('wide', LEFT_TWO, cover=wide)
        shoot('narrow', LEFT_TWO, cover=narrow)
        shoot('fill', {**LEFT_TWO, 'sleep_cover_fit': 'fill'})
        shoot('fill-white', {**LEFT_TWO, 'sleep_cover_fit': 'fill', 'sleep_cover_background': 'white'})
        shoot('only-progress', {'sleep_line_texts': []})
        shoot('off', {'sleep_line': False})
        shoot('landscape-dark', {**LEFT_TWO, 'orientation': 'landscape', 'dark_mode': True})
        # From Library, and in a book.
        shoot('library', LEFT_TWO, steps=[*sim.tap(sim.library_button_center(s.size, s.dpi)), '--settle', '--sleep'])
        shoot('in-a-book', LEFT_TWO, book=sim.FIXTURES / 'library2.epub', steps=[*s.tap(188, 470), '--settle', '--sleep'])
        for job in jobs:
            job.result()


if __name__ == '__main__':
    args = sys.argv[1:]
    capture_line(args[args.index('--cover') + 1] if '--cover' in args else 1)
    if '--line' in args:
        sys.exit()
    w, h, dpi = sim.DEVICES[DEVICE]
    s = sim.Screen(w, h, dpi)
    books = OUT / 'books'
    books.mkdir(exist_ok=True)
    shutil.copyfile(sim.FIXTURES / 'library2.epub', books / 'library2.epub')
    folder = OUT / 'state' / 'sleep'
    folder.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(sim.FIXTURES / 'markdown-cover.png', folder / 'cover.png')
    pictures = {'sleep_show': 'pictures'}
    # From Home, whose library worker prepares the pictures.
    # Settled, so the rows and the note know of the pictures.
    display = [*sim.open_settings(s.size, dpi), *sim.tap(sim.settings_tab(s.size, dpi, 'screen')), '--settle']

    def panel(row):
        above = (*ABOVE_SHOW, *('row',) * ('show', 'cover', 'line', 'pictures').index(row))
        return [*display, *sim.tap(sim.settings_row(s.size, dpi, above)), '--settle']

    capture('06-rows', display, {})
    capture('rows-pictures', display, pictures)
    capture('10-show', panel('show'), {})
    capture('11-cover', panel('cover'), {})
    capture('12-pictures', panel('pictures'), pictures)
    capture('pictures-gray', panel('pictures'), {})
    capture('sleep-fill', ['--sleep'], pictures)
    capture('sleep-fit', ['--sleep'], {**pictures, 'sleep_fit': 'fit'})
    # Its own state folder, so its sleep folder holds only the transparent picture.
    clear = OUT / 'state' / 'clear'
    (clear / 'sleep').mkdir(parents=True, exist_ok=True)
    transparent_png(clear / 'sleep' / 'disc.png')
    capture('sleep-transparent', ['--sleep'], pictures, clear)
    capture('sleep-white', ['--sleep'], {**pictures, 'sleep_background': 'white'}, clear)
    # Opened from Home, so the sleep screen shows its cover.
    book = ['--settle', *s.tap(188, 470), '--settle', '--sleep']
    capture('cover-fit', book, {})
    capture('cover-fill', book, {'sleep_cover_fit': 'fill'})
    # One picture chosen: the grid opens from the black tile. Its own folder
    # holds distinct pictures, so the cells and the check on the cover read at
    # a glance.
    picker_folder = OUT / 'state' / 'picker'
    (picker_folder / 'sleep').mkdir(parents=True, exist_ok=True)
    shutil.copyfile(sim.FIXTURES / 'markdown-cover.png', picker_folder / 'sleep' / 'cover.png')
    png_gray(picker_folder / 'sleep' / 'disc.png', 300, 400,
             lambda x, y: 40 if (x - 150) ** 2 + (y - 200) ** 2 < 110 ** 2 else 230 if (x - 150) ** 2 + (y - 200) ** 2 < 140 ** 2 else 255)
    png_gray(picker_folder / 'sleep' / 'stripes.png', 300, 400,
             lambda x, y: 30 if y % 100 < 50 else 220)
    png_gray(picker_folder / 'sleep' / 'cross.png', 300, 400,
             lambda x, y: 60 if 130 < x < 170 or 180 < y < 220 else 240)
    selected = {**pictures, 'sleep_order': 'selected', 'sleep_picture': 'cover.png'}
    capture('rows-one', display, selected, picker_folder)
    capture('pictures-one', panel('pictures'), selected, picker_folder)
    capture('picker', [*panel('pictures'), *s.tap(*ALWAYS_ONE), '--settle'], selected, picker_folder)
    empty = OUT / 'state' / 'empty'
    capture('rows-none', display, pictures, empty)
    capture('pictures-none', panel('pictures'), pictures, empty)
    # The only picture in a subfolder: none ready, and the note says why.
    nested = OUT / 'state' / 'nested'
    (nested / 'sleep' / 'Holiday').mkdir(parents=True, exist_ok=True)
    shutil.copyfile(sim.FIXTURES / 'markdown-cover.png', nested / 'sleep' / 'Holiday' / 'cover.png')
    capture('pictures-subfolder', panel('pictures'), pictures, nested)
    many = OUT / 'state' / 'many'
    (many / 'sleep').mkdir(parents=True, exist_ok=True)
    for i in range(200):
        shutil.copyfile(picker_folder / 'sleep' / 'disc.png', many / 'sleep' / f'picture-{i:03}.png')
    capture('pictures-200', panel('pictures'), pictures, many)
    capture('picker-200', [*panel('pictures'), *s.tap(*ALWAYS_ONE), '--settle'], pictures, many)
    print('captured', sorted(p.name for p in OUT.glob('*.png')))
