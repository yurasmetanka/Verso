#!/usr/bin/env python3
"""Captures of the pages behind Settings, Reading and Library, on pw5: Text and
Layout over the book read last (every part of the Text panel, a part of a bar,
the left hand, sideways, in dark mode, and with sample text before any book was
read) and over an open book; Folders with three, twelve and none, two of the same
name and one that is gone; Catalogs with three and none, one of them with its
test, and one over plain HTTP; and adding a catalog. Wi-Fi transfer and calibre
have scripts of their own.

Run `cargo build` first. Output and disposable state stay under
screenshots/settings-library.
"""
from concurrent.futures import ThreadPoolExecutor
import shutil

import sim

OUT = sim.out_dir('settings-library', clean=True)
JOBS = 4
SIZE = sim.DEVICES['pw5']
SCREEN = sim.Screen(*SIZE)
SIDEWAYS = sim.Screen(SIZE[1], SIZE[0], SIZE[2])
PARAGRAPHS = [
    'The lamps along the quay came on one by one as the tide turned, and the keeper counted them from his window, '
    'as he had every evening for eleven years.',
    '“You are late,” he said to the boat, though it could not hear him, and went down to light the last one himself.',
    'By the time the boat had passed the harbour wall, the wind had dropped, and the water lay as flat as a table. '
    'Nobody spoke. The keeper lifted his lantern twice, and somewhere out in the dark a second light answered.',
]
STORY = [f'<h1>Chapter {n}</h1>' + ''.join(f'<p>{p}</p>' for p in PARAGRAPHS * 14) for n in range(1, 6)]
CATALOGS = [
    {'id': 'se', 'name': 'Standard Ebooks', 'url': 'https://standardebooks.org/feeds/opds', 'preset': 'standard-ebooks'},
    {'id': 'pg', 'name': 'Project Gutenberg', 'url': 'https://www.gutenberg.org/ebooks.opds/', 'preset': 'gutenberg'},
    {'id': 'home', 'name': 'Home server', 'url': 'http://192.168.1.20:8083/opds', 'username': 'reader',
     'password': 'secret', 'preset': 'calibre'},
]
ROW = 'row'
NOTE = 'note'


def settings_row(above, noted=False, screen=SCREEN):
    return sim.tap(sim.settings_row(screen.size, screen.dpi, above, noted))


def scene(name, page, steps=(), folders=('documents', 'books', 'comics'), chosen=None, read=False, over=False,
          catalogs=None, orientation='portrait', settings=None, books=2):
    """`page` with `folders` of the storage holding `books` each, those in
    `chosen` in the library (all without it). `read`: the book was opened
    before; `over`: it is open, and Settings opens over it."""
    root = OUT / 'state' / name
    storage = root / 'storage'
    for i, folder in enumerate(folders):
        for n in range(books + i):
            sim.epub(storage / folder / f'{n}.epub', f'Book {i}{n}')
    first = storage / 'documents' / 'story.epub'
    if read or over:
        shutil.rmtree(storage)
        sim.epub(first, 'The Harbour Lamps', 'Verso', body=STORY)
        folders = chosen = ['documents']
    storage.mkdir(parents=True, exist_ok=True)
    chosen = [storage / folder for folder in (folders if chosen is None else chosen)]
    files = {'catalogs.json': {'version': 1, 'catalogs': catalogs}} if catalogs else {}
    data = sim.state(root / 'data', chosen, {'orientation': orientation, 'developer': True, **(settings or {})}, files)
    env = {'VERSO_STORAGE': str(storage), 'VERSO_AMAZON_CATALOG': '/none'}
    screen = SCREEN if orientation == 'portrait' else SIDEWAYS
    if read:
        sim.run(root / 'read.png', [*screen.open_book(), '--settle'], data, device='pw5', screen='library', env=env)
    if over:
        # The Top Drawer's Settings, over the page, then the row of Reading.
        tiles = ['wifi', 'bluetooth', 'dark_mode', 'orientation', 'refresh', 'transfer', 'settings']
        sim.write_json(data / 'settings.json', {**sim.read_json(data / 'settings.json'), 'drawer_tiles': tiles})
        steps = [*screen.open_book(), '--settle', *screen.open_drawer(), *screen.drawer_tile(tiles, 'settings'),
                 '--settle', *settings_row([ROW] if page == 'page-layout' else []), '--settle', *steps]
    sim.run(OUT / f'{name}.png', [*steps, '--settle'], data, device='pw5', screen='library' if over else f'settings/{page}',
            env=env)


def part(index):
    """A part of the Text panel over the bar of Settings, whose own Back is."""
    return SCREEN.panel_tile(52.5, [9.0], index, 3)


def main():
    twelve = [f'shelf-{n:02}' for n in range(1, 13)]
    scenes = [
        ('24-text', dict(page='text', read=True)),
        ('text-font', dict(page='text', read=True, steps=part(0))),
        ('text-lines', dict(page='text', read=True, steps=part(2))),
        ('text-left', dict(page='text', read=True, settings={'hand': 'left'})),
        ('text-dark', dict(page='text', read=True, settings={'dark_mode': True})),
        ('text-landscape', dict(page='text', read=True, orientation='landscape')),
        ('text-sample', dict(page='text')),
        ('text-over-a-book', dict(page='text', over=True)),
        ('text-back-in-the-book', dict(page='text', over=True,
                                       steps=[*SCREEN.tap(100, 700), '--settle', *sim.tap(sim.settings_tab(SCREEN.size, SCREEN.dpi, 'close'))])),
        ('layout', dict(page='page-layout', read=True)),
        ('layout-part', dict(page='page-layout', read=True, steps=SCREEN.tap(SCREEN.w / 2, SCREEN.h - SCREEN.mm(13.9 + 5.4)))),
        ('layout-left', dict(page='page-layout', read=True, settings={'hand': 'left'})),
        ('layout-landscape', dict(page='page-layout', read=True, orientation='landscape')),
        ('layout-sample', dict(page='page-layout')),
        ('layout-over-a-book', dict(page='page-layout', over=True)),
        ('30-folders', dict(page='library-folders', chosen=['documents', 'books'])),
        ('folders-same-name', dict(page='library-folders', folders=['documents', 'books', 'backup/books'])),
        ('folders-missing', dict(page='library-folders', chosen=['documents', 'books', 'comics', 'gone'])),
        ('folders-twelve', dict(page='library-folders', folders=twelve)),
        ('folders-twelve-second', dict(page='library-folders', folders=twelve, steps=SCREEN.swipe(900, 800, 300, 800))),
        ('folders-none', dict(page='library-folders', folders=[])),
        ('folders-landscape', dict(page='library-folders', orientation='landscape')),
        ('33-catalogs', dict(page='catalogs', catalogs=CATALOGS)),
        ('catalogs-none', dict(page='catalogs')),
        ('catalogs-add', dict(page='catalogs', steps=SCREEN.tap(200, 235))),
        ('34-catalog', dict(page='catalogs', catalogs=CATALOGS, steps=settings_row([ROW, NOTE, NOTE], True))),
        ('catalog-kind', dict(page='catalogs', catalogs=CATALOGS,
                              steps=[*settings_row([ROW, NOTE, NOTE], True), *settings_row([])])),
        ('catalog-remove', dict(page='catalogs', catalogs=CATALOGS,
                                steps=[*settings_row([ROW, NOTE, NOTE], True), *settings_row([ROW] * 5)])),
        ('catalog-landscape', dict(page='catalogs', catalogs=CATALOGS, orientation='landscape',
                                   steps=settings_row([ROW, NOTE, NOTE], True, SIDEWAYS))),
    ]
    with ThreadPoolExecutor(JOBS) as pool:
        jobs = [pool.submit(scene, name, **options) for name, options in scenes]
    for job in jobs:
        job.result()
    print('captured', len(scenes), 'in', OUT)


if __name__ == '__main__':
    main()
