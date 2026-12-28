#!/usr/bin/env python3
"""Every page with the Kindle on its side: Home, Library, Search, the pages of
Settings, Statistics, and what a book opens (its menu, Text, Layout, Contents,
Notes, Search and their panels), on a PW5, with the panels for both hands. Then
some of them on a 6" screen and in dark mode, and turning: a place in the
middle of a list, an open panel, dark mode and a book, each before (`-1`) and
after (`-2`). With the keyboard or a panel of Library open it doesn't turn. What
other captures already show turned (a word looked up, messages, catalogs, Get
dictionaries, setup, statistics) is in their scripts, as `landscape` scenes.

Run cargo build first. Outputs go to gitignored screenshots/landscape/. A name
as the argument takes only the scenes whose names have it.

    python3 scripts/capture-landscape.py [name]
"""
from concurrent.futures import ThreadPoolExecutor
import datetime
import json
import os
import shutil
import sys
import time

import sim

ONLY = sys.argv[1] if len(sys.argv) > 1 else ''
OUT = sim.out_dir('landscape', clean=not ONLY)
W, H, DPI = sim.DEVICES['pw5']
LAND, TALL = sim.Screen(H, W, DPI), sim.Screen(W, H, DPI)
SMALL_LAND = sim.Screen(800, 600, 167)
JOBS = 4
LEFT, DARK, LIST = {'hand': 'left'}, {'dark_mode': True}, {'library_view': 'list'}

# Title, author, folder, percent read (None unopened, 'done'), newest first.
BOOKS = [
    ('The Harbour Years', 'Ada Lovelace', None, 18),
    ('Moby Dick', 'Herman Melville', None, 26),
    ('The Hound of the Baskervilles', 'Arthur Conan Doyle', 'Mystery', 64),
    ('Mrs. Dalloway', 'Virginia Woolf', None, 'done'),
    ('The Wind in the Willows', 'Kenneth Grahame', None, 41),
    ('Paper Moon 3', 'A. Verso', 'Comics', 25),
    ('Dracula', 'Bram Stoker', 'Mystery', 6),
    ('The Great Gatsby', 'F. Scott Fitzgerald', None, 12),
    ('Treasure Island', 'Robert Louis Stevenson', None, 'done'),
    ('The Memoirs of Sherlock Holmes', 'Arthur Conan Doyle', None, None),
    ('Emma', 'Jane Austen', 'Austen & friends', 'done'),
    ('Pride and Prejudice', 'Jane Austen', 'Austen & friends', None),
    ('A Room with a View', 'E. M. Forster', 'Austen & friends', None),
    ('Frankenstein', 'Mary Shelley', 'Science fiction', None),
    ('The War of the Worlds', 'H. G. Wells', 'Science fiction', None),
    ('Dorian Gray', 'Oscar Wilde', None, None),
    ('Mech Station 7', 'A. Verso', 'Comics', None),
    ('The Adventures of Sherlock Holmes and Everything That Was Left Out of Them', 'Arthur Conan Doyle', 'Mystery', None),
    ('Middlemarch', 'George Eliot', None, None),
    ('Bleak House', 'Charles Dickens', None, None),
]
SYNOPSIS = ('A quiet story of a summer by the water, and of the people who come back to it every year. Nothing much '
            'happens there, and that is the point: the boats go out, the lamps come on along the quay, and somebody '
            'always leaves a letter unfinished.')
CHAPTERS = ['A Scandal at the Quay', 'The Red-Headed Ferryman', 'A Case of Identity', 'The Boathouse Mystery',
            'The Five Orange Pips', 'The Man with the Twisted Lip', 'The Blue Lantern', 'The Speckled Sail',
            'The Engineer’s Thumb', 'The Noble Bachelor', 'The Beryl Compass',
            'The Copper Beeches, and What the Harbour Master Wrote about Them Many Years Later', 'The Last Tide']
TEXT = 'The lamps along the quay came on one by one as the tide turned, and nobody spoke of the weather. '
NOTES = [(1, 2, 'highlight', None), (1, 5, 'underline', 'Compare with the letter in chapter 3.'), (2, 1, 'highlight', None),
         (3, 3, 'highlight', 'He says the opposite when they meet again, and nobody at the table seems to notice it.'),
         (3, 6, 'strikethrough', None), (4, 9, 'highlight', None), (5, 4, 'highlight', None), (5, 7, 'underline', None),
         (7, 2, 'highlight', 'The lantern again.'), (8, 1, 'highlight', None), (8, 5, 'highlight', None), (9, 2, 'highlight', None)]
TILES = ['wifi', 'bluetooth', 'dark_mode', 'orientation', 'refresh', 'transfer', 'settings']
TWELVE = ['wifi', 'bluetooth', 'dark_mode', 'orientation', 'refresh', 'transfer', 'calibre', 'report', 'tap_turns', 'sleep',
          'exit', 'settings']
SETTINGS = ['reading', 'library', 'screen', 'sync', 'general', 'by-tap', 'page-numbers', 'highlights', 'covers', 'home',
            'text-files', 'dark-mode', 'clear-the-page', 'rotation', 'hand', 'wifi', 'language', 'keyboard-languages',
            'interface-font', 'advanced', 'text-shaping', 'top-drawer', 'server-settings', 'sync-server', 'sync-when',
            'sync-send', 'sync-match', 'updates', 'help', 'gestures', 'about', 'dictionaries', 'library-folders', 'dictionary-sets',
            'dictionary-folders', 'word-forms', 'translate', 'prepare-books', 'text', 'page-layout', 'sleep-show',
            'sleep-cover', 'sleep-line', 'sleep-pictures', 'transfer', 'calibre', 'catalogs', 'downloads']


def library():
    """The books, and a data folder in which they are read, with highlights
    in the first."""
    root = OUT / 'fixtures/Library'
    shutil.rmtree(root, ignore_errors=True)
    now = time.time()
    chapters = [f'<h2 id="c{n}">{title}</h2>' + ''.join(f'<p>{TEXT * (2 + i % 4)}</p>' for i in range(24))
                for n, title in enumerate(CHAPTERS)]
    toc = [(1, title, f'text{n or ""}.xhtml#c{n}') for n, title in enumerate(CHAPTERS)]
    for i, (title, author, folder, _) in enumerate(BOOKS):
        body = dict(body=chapters, toc=toc) if i == 0 else {}
        path = sim.epub(root / (folder or '') / f'{title}.epub', title, author, cover=i, **body)
        os.utime(path, (now - i * 86_400 * 3,) * 2)
    base = sim.state(OUT / 'state/base', root, {'daily_reading_goal_mins': 30})
    sim.run(OUT / 'state/scan.png', [], base, device='pw5')
    index = json.loads((base / 'library.json').read_text())
    books = {b['metadata']['title']: b for b in index['books']}
    (base / 'books').mkdir(exist_ok=True)
    for i, (title, _, _, read) in enumerate(BOOKS):
        if read is None:
            continue
        percent = 100 if read == 'done' else read
        head = dict(percent=percent, chapter_head=CHAPTERS[i % 13], chapter_tail='', left=12, page_total='107 / 588',
                    main_page=107, main_pages=588, chapter_minutes=14, book_minutes=450, marks=[])
        sim.write_json(base / 'books' / f'{books[title]["id"]}.json',
                       dict(page=3, progress=percent * 100, finished=read == 'done', last_opened=1000 - i,
                            reading_info=head, position='/body/DocFragment[4]/body/p[2]/text()[1].0'))
    records = []
    for i, (chapter, p, style, note) in enumerate(NOTES):
        at = f'/body/DocFragment[{chapter}]/body/p[{p}]/text()[1].'
        records.append(dict(range={'start': at + '0', 'end': at + str(len(TEXT) * (1 + i % 2))}, note=note, style=style,
                            quotation=(TEXT * (1 + i % 2)).strip(), chapter=CHAPTERS[chapter - 1]))
    sim.highlights(base, books[BOOKS[0][0]]['annotation_id'], records)
    today = datetime.date.today()
    monday = today - datetime.timedelta(days=today.weekday())
    (base / 'stats').mkdir(exist_ok=True)
    sim.write_json(base / 'stats/summary.json', dict(version=1, date=str(today), today_secs=24 * 60, today_pages=20,
                                                     week_start=str(monday), week_secs=24 * 60, week_pages=20))
    (base / 'home.json').unlink(missing_ok=True)
    sim.run(OUT / 'state/scan.png', [], base, device='pw5')
    return root, base, books[BOOKS[0][0]]


def main():
    root, base, first = library()
    pool, jobs = ThreadPoolExecutor(JOBS), []

    def scene(name, steps=(), settings=None, at=LAND, device='pw5', files=None, screen=None, book=False, change=None):
        """`steps` on a copy of the data; with `book` in the first book."""
        def run():
            case = OUT / 'state' / name
            shutil.rmtree(case, ignore_errors=True)
            shutil.copytree(base, case)
            saved = sim.read_json(case / 'settings.json')
            saved.update({'orientation': 'landscape' if at.w > at.h else 'portrait', 'drawer_tiles': TILES,
                          'developer': True, **(settings or {})})
            sim.write_json(case / 'settings.json', saved)
            for file, value in (files or {}).items():
                sim.write_json(case / file, value)
            if change:
                change(case)
            opened = ['--book', str(root / f'{BOOKS[0][0]}.epub')] if book else []
            sim.run(OUT / f'{name}.png', [*opened, *steps], case, device=device, screen=screen,
                    env={'VERSO_AMAZON_CATALOG': '/none'})

        if ONLY in name:
            jobs.append(pool.submit(run))

    def synopsis(case):
        index = sim.read_json(case / 'library.json')
        book = next(b for b in index['books'] if b['id'] == first['id'])
        book['metadata']['synopsis'] = True
        sim.write_json(case / 'library.json', index)
        sim.write_json(case / 'home-synopsis.json', dict(id=book['id'], text=SYNOPSIS, stamp=book['stamp']))
        (case / 'home.json').unlink(missing_ok=True)

    every = {'library-navigation.json': {'browse': 'books'}}
    folders = {'library-navigation.json': {'folder': str(root)}}
    to_library = lambda s: sim.tap(sim.library_button_center(s.size, s.dpi))
    to_search = lambda s: sim.tap(sim.search_button_center(s.size, s.dpi))
    title = lambda s: s.tap(*sim.library_title_center(s.size, s.dpi))
    held = lambda s, col=1: s.long_press(*sim.grid_cell_center(s.size, s.dpi, col, 0))
    for suffix, at, device, settings in [('', LAND, 'pw5', {}), ('-dark', LAND, 'pw5', DARK),
                                         ('-basic-167', SMALL_LAND, 'basic-167', {})]:
        kind = dict(at=at, device=device)
        scene('home' + suffix, settings=settings, **kind)
        scene('home-synopsis' + suffix, settings=settings, change=synopsis, **kind)
        scene('library-covers' + suffix, to_library(at), settings, files=folders, **kind)
        scene('library-list' + suffix, to_library(at), {**settings, **LIST}, files=every, **kind)
        scene('search' + suffix, [*to_search(at), '--text', 'the'], settings, **kind)
    scene('library-all', to_library(LAND), files=every)
    scene('library-list-2', [*to_library(LAND), *LAND.tap(*sim.library_page_buttons(LAND.size, DPI)[1])], LIST, files=every)
    scene('library-authors', to_library(LAND), files={'library-navigation.json': {'browse': 'authors'}})
    scene('library-letters', [*to_library(LAND), *LAND.tap(*sim.library_page_number(LAND.size, DPI))],
          {'library_sort': 'title'}, files=every)
    select = sim.held_tile(LAND.size, DPI, 'Select', sim.BOOK_ACTIONS)
    scene('library-select', [*to_library(LAND), *held(LAND), *sim.tap(select)], files=every)
    move = sim.held_tile(LAND.size, DPI, 'Move', sim.BOOK_ACTIONS)
    scene('library-move', [*to_library(LAND), *held(LAND), *sim.tap(move)], files=every)
    details = sim.held_tile(LAND.size, DPI, 'Details', sim.BOOK_ACTIONS)
    scene('library-details', [*to_library(LAND), *held(LAND), *sim.tap(details)], files=every)
    scene('search-few', [*to_search(LAND), '--text', 'holm'])
    scene('search-away', [*to_search(LAND), '--text', 'the', '--edit', 'submit'])
    scene('search-before', to_search(LAND), files={'typed.json': {'library': ['holmes', 'austen', 'the war', 'verso']}})
    scene('search-globe', [*to_search(LAND), *LAND.key('globe', hold=True)])
    scene('stats', sim.tap(sim.stats_button_center(LAND.size, DPI)))
    for page in SETTINGS:
        scene(f'settings-{page}', ['--settle'], screen=f'settings/{page}')
    scene('settings-search', ['--text', 'page'], screen='settings/search')
    scene('settings-reading-dark', settings=DARK, screen='settings/reading')
    scene('settings-reading-basic-167', at=SMALL_LAND, device='basic-167', screen='settings/reading')

    menu = lambda s: s.tap(s.w / 2, s.h / 2)
    page = lambda s, name, side='right': [*menu(s), *s.menu_tile(name, side=side)]
    scene('book', book=True)
    scene('book-two-pages', settings={'page_layout': {'two_pages': True}}, book=True)
    for side, hand in (('right', {}), ('left', LEFT)):
        on = lambda name: name if side == 'right' else f'{name}-left'
        scene(on('library-browse'), [*to_library(LAND), *title(LAND)], hand, files=every)
        scene(on('library-held'), [*to_library(LAND), *held(LAND)], hand, files=every)
        scene(on('quick-settings'), LAND.open_drawer(side), hand)
        scene(on('quick-settings-12'), LAND.open_drawer(side), {**hand, 'drawer_tiles': TWELVE})
        scene(on('settings-covers'), screen='settings/covers', settings=hand)
        scene(on('menu'), menu(LAND), hand, book=True)
        scene(on('contents'), page(LAND, 'contents', side), hand, book=True)
        scene(on('contents-held'), [*page(LAND, 'contents', side), *LAND.long_press(*LAND.contents_row(2))], hand, book=True)
        scene(on('notes'), page(LAND, 'notes', side), hand, book=True)
        scene(on('notes-panel'), [*page(LAND, 'notes', side), *LAND.page_title()], hand, book=True)
        scene(on('notes-entry'), [*page(LAND, 'notes', side), *LAND.notes_first()], hand, book=True)
        scene(on('text'), page(LAND, 'text', side), hand, book=True)
        scene(on('text-size'), [*page(LAND, 'text', side), *LAND.text_panel('size', side)], hand, book=True)
        scene(on('text-font'), [*page(LAND, 'text', side), *LAND.text_panel('font', side), '--settle'], hand, book=True)
        scene(on('layout'), page(LAND, 'layout', side), hand, book=True)
        scene(on('layout-part'), [*page(LAND, 'layout', side), *LAND.layout_part('bottom', 1)], hand, book=True)
        find = [*page(LAND, 'search', side), '--text', 'quay']
        scene(on('book-search-typing'), find, hand, book=True)
        scene(on('book-search'), [*find, '--edit', 'submit'], hand, book=True)
        scene(on('passage'), ['--hold-drag', '200,250,600,250'], hand, book=True)
    scene('notes-2', [*page(LAND, 'notes'), '--key', 'next'], book=True)
    # A note written for the last entry of either column: the list moves up by
    # whole entries, and none of the other column is cut.
    for column, x, y in (('left', LAND.w / 4, 0.8), ('right', LAND.w * 3 / 4, 0.52)):
        write = [*page(LAND, 'notes'), *LAND.tap(x, LAND.h * y), *LAND.entry_panel('note')]
        scene(f'notes-writing-{column}', write, book=True)
    for name in ('menu', 'contents', 'notes'):
        steps = lambda s: menu(s) if name == 'menu' else page(s, name)
        scene(f'{name}-dark', steps(LAND), DARK, book=True)
        scene(f'{name}-basic-167', steps(SMALL_LAND), at=SMALL_LAND, device='basic-167', book=True)

    # Upright, then turned with the arrow of Quick settings.
    turned = [*TALL.open_drawer(), *TALL.drawer_tile(TILES, 'orientation'), *TALL.drawer_arrow(TILES, 'right'), '--settle']
    next_page = TALL.tap(*sim.library_page_buttons(TALL.size, DPI)[1])
    for name, steps, kind in [
        ('home', [], {}),
        ('list', [*to_library(TALL), *next_page], dict(settings=LIST, files=every)),
        ('list-dark', [*to_library(TALL), *next_page], dict(settings={**LIST, **DARK}, files=every)),
        ('search', [*to_search(TALL), '--text', 'the', '--edit', 'submit'], {}),
        ('stats', sim.tap(sim.stats_button_center(TALL.size, DPI)), {}),
        ('settings', ['--settle'], dict(screen='settings/reading')),
        ('settings-panel', ['--settle'], dict(screen='settings/dark-mode')),
        ('book', [], dict(book=True)),
        ('contents', page(TALL, 'contents'), dict(book=True)),
        ('notes', page(TALL, 'notes'), dict(book=True)),
    ]:
        scene(f'turning-{name}-1', steps, at=TALL, **kind)
        scene(f'turning-{name}-2', [*steps, *turned], at=TALL, **kind)
    for job in jobs:
        job.result()
    print(OUT)


if __name__ == '__main__':
    main()
