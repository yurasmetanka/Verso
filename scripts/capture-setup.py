#!/usr/bin/env python3
"""Captures first-time setup on a Paperwhite 5: its five pages, in portrait
and on its side, with books found in a made-up Kindle storage and places in
KOReader and in Amazon's reader; then the pages as the left hand has them, a
tap tried on the page of Turning pages, the panel of an import, and a first
start without books, without a light and on an untested Kindle. Then Welcome
and From your other readers on a 167 dpi screen, and Gestures in Settings.
Writes screenshots/setup/."""
import struct
import time

import sim

PAGES = ('welcome', 'turning', 'books', 'readers', 'ready')
# What Amazon's files of places start with.
SIGNATURE = b'\0\0\0\0\0\x1a\xb1\x26'


def storage(root):
    """A Kindle storage with books in documents, My Library (KOReader's
    home folder) and a folder of the reader's own, plus an app folder."""
    sim.books(root / 'documents', 'reader.epub')
    sim.books(root / 'My Library', 'library2.epub', 'library3.epub')
    sim.books(root / 'Books/Novels', 'search.epub', 'footnotes.epub', 'selection.epub')
    sim.books(root / 'koreader', 'dictionary-words.epub')
    (root / 'koreader/settings.reader.lua').write_text(
        f'-- KOReader settings\nreturn {{\n    ["home_dir"] = "{root / "My Library"}",\n}}\n')
    return root


def koreader_books(folder):
    """Two books with KOReader progress (one with a highlight and a note)
    and one without."""
    folder.mkdir(parents=True, exist_ok=True)
    fixture = (sim.FIXTURES / 'selection.epub').read_bytes()
    marks = ('    annotations = {\n'
             '        { drawer = "lighten", pos0 = "/body/DocFragment[1]/body/p[2]/text().0", pos1 = "/body/DocFragment[1]/body/p[2]'
             '/text().20", text = "A highlighted line" },\n'
             '        { drawer = "lighten", pos0 = "/body/DocFragment[1]/body/p[3]/text().0", pos1 = "/body/DocFragment[1]/body/p[3]'
             '/text().20", text = "A noted line", note = "Worth rereading" },\n    },\n')
    for n, (name, extra) in enumerate((('Current', marks), ('Started', ''), ('Plain', None))):
        # Distinct sizes give distinct ids.
        (folder / f'{name}.epub').write_bytes(fixture + b'\0' * n)
        if extra is not None:
            (folder / f'{name}.sdr').mkdir(exist_ok=True)
            (folder / f'{name}.sdr/metadata.epub.lua').write_text(
                f'return {{\n{extra}    last_xpointer = "/body/DocFragment[1]/body/p[5]/text().0",\n'
                '    percent_finished = 0.4,\n    summary = { status = "reading" },\n}\n')
    return folder


def amazon_books(folder):
    """Three books with a place where Amazon's reader stopped in them."""
    folder.mkdir(parents=True, exist_ok=True)
    text = lambda s: b'\0' + struct.pack('>H', len(s)) + s
    number = lambda n: b'\2' + struct.pack('>q', n)
    thing = lambda name, *values: b'\xfe' + text(name) + b''.join(values) + b'\xff'
    fixture = (sim.FIXTURES / 'lamplight.azw3').read_bytes()
    for n in range(3):
        (folder / f'Amazon {n}.azw3').write_bytes(fixture + b'\0' * n)
        (folder / f'Amazon {n}.sdr').mkdir(exist_ok=True)
        place = thing(b'lpr', b'\7\2', b'\3' + text(b'60'), number(int(time.time()) * 1000))
        (folder / f'Amazon {n}.sdr/Book.azw3f').write_bytes(SIGNATURE + number(1) + b'\1\0\0\0\1' + place)


def main():
    out = sim.out_dir('setup', clean=True)
    root = storage(out / 'state/storage')
    koreader_books(root / 'My Library')
    amazon_books(root / 'documents')
    empty = out / 'state/empty'
    empty.mkdir()
    both = {'VERSO_STORAGE': str(root), 'VERSO_KOREADER': str(root / 'koreader'),
            'VERSO_AMAZON_CATALOG': str(out / 'state/none.db'), 'VERSO_SIM_LIGHT': 'warm'}

    def capture(name, page, then=(), device='pw5', env=both, **settings):
        """Setup on `page` of PAGES, with the steps `then` done there."""
        w, h, dpi = sim.DEVICES[device]
        size = (h, w) if settings.get('orientation') == 'landscape' else (w, h)
        # Next is under the thumb.
        following = sim.tap(sim.nav_button_center(size, dpi, 0 if settings.get('hand') == 'left' else 3))
        data = sim.state(out / f'state/{device}-{name}', settings={'setup_done': False, **settings})
        steps = [*following * page, *then]
        sim.run(out / f'{device}-{name}.png', steps, data, device=device, env=env)

    w, h, dpi = sim.DEVICES['pw5']
    at = lambda x, y: sim.tap((x * w, y * h))
    for page, name in enumerate(PAGES):
        capture(name, page)
        capture(f'{name}-landscape', page, orientation='landscape')
        capture(f'{name}-left', page, hand='left', tap_zones='mirrored')
    capture('language', 0, at(0.5, 0.24))
    capture('turning-tried', 1, at(0.15, 0.6))
    capture('turning-menu', 1, at(0.5, 0.6))
    capture('turning-corner', 1, at(0.94, 0.46))
    capture('turning-swipes', 1, [*at(0.8, 0.2), *at(0.15, 0.6)])
    capture('readers-panel', 3, at(0.12, 0.232))
    capture('books-none', 2, env={**both, 'VERSO_STORAGE': str(empty), 'VERSO_KOREADER': str(empty / 'none')})
    capture('welcome-untested', 0, env={**both, 'VERSO_SIM_UNTESTED': '1'})
    capture('ready-no-light', 4, env={**both, 'VERSO_SIM_LIGHT': 'none'})
    for page in (0, 3):
        for turned in ('portrait', 'landscape'):
            capture(f'{PAGES[page]}-{turned}', page, device='basic-167', orientation=turned)
    data = sim.state(out / 'state/gestures')
    sim.run(out / 'pw5-gestures.png', [], data, device='pw5', screen='settings/gestures', env={'VERSO_SIM_LIGHT': 'warm'})
    print(out)


if __name__ == '__main__':
    main()
