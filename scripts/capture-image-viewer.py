#!/usr/bin/env python3
"""Pictures close up. The image viewer on a map with wide blank margins, a
wide one, a tall one and a small drawing: opened, each button, moved, the bar
hidden and closed. Then a comic one panel at a time, a page without panels in
quarters, and back to the whole page. On the PW5 for both hands, some of it in
dark mode, in landscape and on a 6" screen, where the bar is tightest.

Run cargo build first. Outputs go to gitignored screenshots/image-viewer/,
each scene with isolated state. Taps come from scripts/sim.py.

    python3 scripts/capture-image-viewer.py [part of a name ...]
"""
import math
import struct
import sys
import zlib
from concurrent.futures import ThreadPoolExecutor
from zipfile import ZipFile

import sim

OUT = sim.out_dir('image-viewer')
NEXT = ['--key', 'next']
# The page of each picture in the book: (width, height, blank margin).
PICTURES = {'map': (1000, 1200, 0), 'edges': (1000, 1200, 180), 'wide': (1600, 500, 0), 'tall': (400, 1500, 0),
            'drawing': (160, 120, 0)}


def picture(w, h, margin):
    """A PNG of a framed island: rings around two hills, and a black cross."""
    rows = []
    iw, ih = w - 2 * margin, h - 2 * margin
    line = max(2, min(iw, ih) // 200)
    for y in range(h):
        row = bytearray([255]) * w
        v = y - margin
        if 0 <= v < ih:
            for x in range(margin, margin + iw):
                u = x - margin
                if min(u, v, iw - 1 - u, ih - 1 - v) < line:
                    row[x] = 0
                    continue
                dx, dy = (u - iw / 2) / iw, (v - ih / 2) / ih
                shore = math.hypot(dx, dy) + 0.02 * math.sin(5 * math.atan2(dy, dx))
                hill = min(math.hypot(dx - 0.08, dy - 0.05), math.hypot(dx + 0.05, dy + 0.2) + 0.04)
                if shore < 0.4:
                    row[x] = 0 if shore > 0.39 else 110 if hill < 0.16 and hill % 0.04 < 0.004 else 238
                if abs(abs(dx - 0.2) * iw - abs(dy - 0.2) * ih) < 3 * line and abs(dx - 0.2) * iw < 12 * line:
                    row[x] = 0
        rows.append(b'\0' + bytes(row))
    chunk = lambda kind, data: struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 0, 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(b''.join(rows), 6)) + chunk(b'IEND', b''))


def book(path):
    """An EPUB with one picture to a page."""
    items, spine = '', ''
    with ZipFile(path, 'w') as epub:
        epub.writestr('mimetype', 'application/epub+zip')
        epub.writestr('META-INF/container.xml', '<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:'
                      'xmlns:container"><rootfiles><rootfile full-path="book.opf" '
                      'media-type="application/oebps-package+xml"/></rootfiles></container>')
        for name, size in PICTURES.items():
            epub.writestr(f'{name}.png', picture(*size))
            style = 'width: 50%' if name == 'drawing' else 'max-width: 100%; max-height: 80%'
            epub.writestr(f'{name}.xhtml', '<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Maps</title></head>'
                          f'<body><div style="text-align: center"><img src="{name}.png" alt="" style="{style}"/></div>'
                          '</body></html>')
            items += (f'<item id="{name}" href="{name}.xhtml" media-type="application/xhtml+xml"/>'
                      f'<item id="{name}-png" href="{name}.png" media-type="image/png"/>')
            spine += f'<itemref idref="{name}"/>'
        epub.writestr('book.opf', '<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id">'
                      '<metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">maps</dc:identifier>'
                      '<dc:title>Maps</dc:title><dc:language>en</dc:language></metadata>'
                      f'<manifest>{items}</manifest><spine>{spine}</spine></package>')


def viewer(s, side='right'):
    """Scenes in the book of maps, by name."""
    def held(name):
        turns = list(PICTURES).index(name)
        # High on the page, where the smallest picture is too.
        return [*NEXT * turns, *s.long_press(s.w / 2, s.h * 0.1)]
    plain, trims = s.image_viewer_bar(side, trim=False), s.image_viewer_bar(side)
    closer = [*plain['bigger'], *plain['bigger']]
    move = s.swipe(s.w * 0.6, s.h * 0.6, s.w * 0.45, s.h * 0.35)
    scenes = {
        '21-picture': held('map'),
        '22-closer': [*held('map'), *closer, *move],
        '22-closest': [*held('map'), *plain['bigger'] * 4],
        '23-turned': [*held('map'), *plain['turn']],
        '23-turned-closer': [*held('map'), *closer, *plain['turn']],
        '24-edges': held('edges'),
        '24-edges-back': [*held('edges'), *trims['trim']],
        'fit-again': [*held('map'), *closer, *plain['fit']],
        'hidden': [*held('map'), *closer, *s.tap(s.w / 2, s.h / 2)],
        'closed': [*held('map'), *plain['close']],
    }
    for name in ('wide', 'tall', 'drawing'):
        scenes |= {name: held(name), f'{name}-closer': [*held(name), *closer]}
    return scenes


def comic(s, side='right'):
    """Scenes in the comic whose fourth page has no panels."""
    panel = [*s.long_press(s.w / 2, s.h * 0.2)]
    quarter = [*NEXT * 3, *s.long_press(s.w * 0.8, s.h * 0.7)]
    x = s.mm(14.0)
    whole = s.tap(x if side == 'left' else s.w - x, s.h - s.mm(5.4))
    return {
        '25-panel': panel,
        '25-panel-next': [*panel, *NEXT],
        '25-panel-out': [*panel, *whole],
        '25-quarter': quarter,
        '25-quarter-out': [*quarter, *whole],
    }


def main():
    only = sys.argv[1:]
    maps = OUT / 'books/maps'
    maps.mkdir(parents=True, exist_ok=True)
    book(maps / 'maps.epub')
    comics = sim.books(OUT / 'books/comic', 'panels.cbz')
    # name: device, hand, settings, landscape
    kinds = {'right': ('pw5', 'right', {}, False), 'left': ('pw5', 'left', {'tap_zones': 'mirrored'}, False),
             'dark': ('pw5', 'right', {'dark_mode': True}, False),
             'wide': ('pw5', 'right', {'orientation': 'landscape'}, True), 'small': ('basic-167', 'right', {}, False)}
    jobs = []
    for kind, (device, side, settings, landscape) in kinds.items():
        w, h, dpi = sim.DEVICES[device]
        s = sim.Screen(h, w, dpi) if landscape else sim.Screen(w, h, dpi)
        for library, file, scenes in ((maps, 'maps.epub', viewer(s, side)), (comics, 'panels.cbz', comic(s, side))):
            for name, steps in scenes.items():
                name = f'{kind}-{name}'
                if not only or any(part in name for part in only):
                    jobs.append((name, library, ['--book', library / file, *steps], settings, device))

    def shoot(job):
        name, library, steps, settings, device = job
        sim.run(OUT / f'{name}.png', steps, sim.state(OUT / 'state' / name, library, settings), library, device=device)

    with ThreadPoolExecutor(4) as pool:
        list(pool.map(shoot, jobs))
    print(OUT)


if __name__ == '__main__':
    main()
