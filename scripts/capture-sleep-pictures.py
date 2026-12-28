#!/usr/bin/env python3
"""Sleep pictures captures (portrait): the Screen tab's rows under "When it
sleeps" and their panels (Show, Cover, Pictures) with one picture ready, and
the sleep screen showing that picture, filled and whole (Home shows through
the bars), a transparent picture over Home and on white (its own folder,
state/clear), an open book's cover, whole and filling the screen. Then one
picture chosen (its own folder, state/picker, with distinctly patterned
pictures so the cells read: a book cover, a disc, stripes and a cross): the
rows, the Pictures panel with its tile black, and the grid with the cover
checked. Last the Pictures panel with no pictures, with the only one in a
subfolder, and with 200.

Run `cargo build` first. Output and disposable state stay under
screenshots/sleep-pictures; the sleep folder is state/sleep, beside each
scene's data folder.
"""
import shutil
import struct
import zlib

import sim

OUT = sim.out_dir('sleep-pictures', clean=True)
DEVICE = 'pw5'
# The rows above Show on Settings → Screen: dark mode, clearing the page,
# deeper blacks, rotation, and the heading.
ABOVE_SHOW = (*('row',) * 4, 'heading')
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


if __name__ == '__main__':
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
        above = (*ABOVE_SHOW, *('row',) * ('show', 'cover', 'pictures').index(row))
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
