#!/usr/bin/env python3
"""Library captures: covers and list, its browse panel from both sides and
with catalogs, the panels of a held book, folder, group and series, the
question Finished asks, Go to a letter, inside a folder and a group, an
author's series as headings, selecting and moving, and Library with nothing in
it.
The main scenes in landscape, dark and on small and large screens too.

Books are original EPUBs with generated covers. Run `cargo build` first.
Output and disposable state stay under screenshots/library. `--scene NAME`
captures only the scenes whose names contain NAME.
"""
import json
import os
import shutil
import sys
import time

import sim

OUT = sim.out_dir('library')

# Title, author, series, number, how far it is read (None unopened, a
# percentage, 'done' or 'gave up'), newest first.
BOOKS = [
    ('Quiet Harbour', 'Ada Lovelace', None, None, 43),
    ('The Long Way', 'Leo Marsh', None, None, 71),
    ('Notes from the Second Winter', 'Iris Vane', None, None, 'done'),
    ('Paper Lanterns 04', 'Jun Okafor', 'Paper Lanterns', 4, 9),
    ('The Glass Orchard', 'Mara Ellison', 'Orchard Cycle', 1, None),
    ('Seeds of Winter', 'Mara Ellison', 'Orchard Cycle', 2, 88),
    ('The Last Harvest', 'Mara Ellison', 'Orchard Cycle', 3, None),
    ('A Map of Quiet Rivers', 'Tobias Wren', None, None, 'done'),
    ('Lanterns over the Salt Flats', 'Ines Calloway', None, None, 12),
    ('The Cartographer’s Daughter and the Very Long Road Home', 'Ines Calloway', None, None, None),
    ('North of Nowhere', 'Ada Pell', 'Compass', 1, 'gave up'),
    ('South of Somewhere', 'Ada Pell', 'Compass', 2, None),
    ('Paper Boats', 'Jun Okafor', None, None, None),
    ('The Weight of Feathers', 'Lena Marsh', None, None, 55),
    ('Small Hours', 'Oskar Lind', None, None, None),
    ('Tidewater', 'Priya Raman', None, None, 'done'),
    ('Winter Garden 1', 'Mara Ellison', 'Winter Garden', 1, 'done'),
    ('Winter Garden 2', 'Mara Ellison', 'Winter Garden', 2, 'done'),
    ('Letters to the Lighthouse', 'Mara Ellison', None, None, None),
    ('Émile and the Fox', 'Mara Ellison', None, None, None),
]
FOLDERS = {'Short stories': ['Morning Glass', 'Evening Salt'], 'Novellas': ['The Thin Bridge']}
CATALOGS = {'version': 1, 'catalogs': [dict(id='one', name='Catalogue', url='http://127.0.0.1:9/opds', username='',
                                            password='', preset='other')]}
only = sys.argv[sys.argv.index('--scene') + 1] if '--scene' in sys.argv else ''


def library():
    """The books, and a data folder that has scanned them, copied for every scene."""
    root = OUT / 'fixtures/Library'
    now = time.time()
    titles = [(root, *book[:4]) for book in BOOKS]
    titles += [(root / folder, title, 'Verso', None, None) for folder, books in FOLDERS.items() for title in books]
    for i, (folder, title, author, series, number) in enumerate(titles):
        path = sim.epub(folder / f'{title}.epub', title, author, series, number, cover=i)
        os.utime(path, (now - i * 86_400 * 3,) * 2)
    (root / 'Empty shelf').mkdir()
    base = sim.state(OUT / 'state/base', root)
    sim.run(OUT / 'scan.png', [], base, device='pw5')
    (OUT / 'scan.png').unlink()
    (base / 'books').mkdir(exist_ok=True)
    ids = {b['metadata']['title']: b['id'] for b in json.loads((base / 'library.json').read_text())['books']}
    for i, (title, *_, read) in enumerate(BOOKS):
        if read is None:
            continue
        done = read == 'done'
        percent = {'done': 100, 'gave up': 31}.get(read, read)
        head = dict(percent=percent, chapter_head='Part One: The Harbour in Winter', chapter_tail='', left=12,
                    page_total='138 / 320', main_page=138, main_pages=320, chapter_minutes=14, book_minutes=450, marks=[])
        sim.write_json(base / 'books' / f'{ids[title]}.json',
                       dict(position='fixture-anchor', page=3, progress=percent * 100, finished=done,
                            did_not_finish=read == 'gave up', last_opened=1000 - i, reading_info=head))
    (base / 'home.json').unlink(missing_ok=True)
    return root, base


def scene(name, base, navigation, steps=(), device='pw5', wide=False, settings=None, files=None):
    """`steps`, given the scene's Screen, run after the bottom bar's Library."""
    if only not in name:
        return
    w, h, dpi = sim.DEVICES[device]
    screen = sim.Screen(h, w, dpi) if wide else sim.Screen(w, h, dpi)
    case = OUT / 'state' / name
    shutil.rmtree(case, ignore_errors=True)
    shutil.copytree(base, case)
    saved = sim.read_json(case / 'settings.json')
    saved.update(orientation='landscape' if wide else 'portrait', **(settings or {}))
    sim.write_json(case / 'settings.json', saved)
    for file, value in {'library-navigation.json': navigation, **(files or {})}.items():
        sim.write_json(case / file, value)
    steps = steps(screen) if callable(steps) else steps
    sim.run(OUT / f'{name}.png', [*sim.tap(sim.library_button_center(screen.size, dpi)), *steps], case, device=device)


def main():
    root, base = library()
    every, folders = {'browse': 'books'}, {'folder': str(root)}
    cell = lambda col, row: lambda s: s.long_press(*sim.grid_cell_center(s.size, s.dpi, col, row))
    browse = lambda s: s.tap(*sim.library_title_center(s.size, s.dpi))

    for suffix, kind in [('', {}), ('-landscape', {'wide': True}), ('-dark', {'settings': {'dark_mode': True}}),
                         ('-basic-167', {'device': 'basic-167'}), ('-basic-300', {'device': 'basic-300'}),
                         ('-scribe', {'device': 'scribe'})]:
        settings = kind.pop('settings', {})
        scene('covers' + suffix, base, every, settings=settings, **kind)
        scene('list' + suffix, base, every, settings={**settings, 'library_view': 'list'}, **kind)
        scene('browse' + suffix, base, every, browse, settings=settings, **kind)
        scene('held' + suffix, base, every, cell(1, 0), settings=settings, **kind)
        scene('folders' + suffix, base, folders, settings=settings, **kind)

    # The browse panel: from the left, with catalogs, and after a choice, which
    # it stays open over.
    up = lambda x: lambda s: s.swipe(s.w * x, s.h * 0.6, s.w * x, s.h * 0.2)
    pick = lambda name: lambda s: [*browse(s), *s.tap(*sim.browse_tile(s.size, s.dpi, name))]
    scene('browse-left', base, every, up(0.1))
    scene('browse-left-handed', base, every, up(0.5), settings={'tap_zones': 'mirrored'})
    scene('browse-catalogs', base, every, browse, files={'catalogs.json': CATALOGS})
    scene('browse-list-chosen', base, every, pick('List'))
    scene('browse-authors-chosen', base, every, pick('Authors'))
    scene('browse-pressed', base, every, lambda s: [
        *browse(s), '--press', ','.join(str(round(v)) for v in sim.browse_tile(s.size, s.dpi, 'By author'))])

    # Inside a folder and a group: Back at the strip's end, or alone.
    unread = OUT / 'state/unread'
    shutil.copytree(base, unread)
    shutil.rmtree(unread / 'books')
    inside = {'folder': str(root / 'Short stories')}
    author = {'browse': 'authors', 'group': 'mara ellison'}
    scene('folders-list', base, folders, settings={'library_view': 'list'})
    scene('inside-folder', base, inside)
    scene('inside-folder-nothing-read', unread, inside)
    scene('inside-group', base, author)
    scene('inside-group-list', base, author, settings={'library_view': 'list'})
    scene('inside-group-page-2', base, author, lambda s: s.tap(*sim.library_page_buttons(s.size, s.dpi)[1]))
    for suffix, kind in [('-landscape', {'wide': True}), ('-basic-167', {'device': 'basic-167'})]:
        scene('inside-group' + suffix, base, author, **kind)
        scene('authors' + suffix, base, {'browse': 'authors'}, **kind)
    for by in ('authors', 'series', 'genres', 'status'):
        scene(by, base, {'browse': by})
    scene('page-2', base, every, lambda s: s.tap(*sim.library_page_buttons(s.size, s.dpi)[1]))
    scene('strip-pressed', base, every, lambda s: ['--press', f'{s.w // 2},{round(sim.library_strip(s.size, s.dpi)[1] + 20)}'])

    # Held: books in different states, a folder, a group, a list row.
    held = lambda i: cell(i % 4, i // 4)
    scene('held-finished', base, every, held(0))
    scene('held-gave-up', base, every, held(4))
    scene('held-right-column', base, every, held(7))
    scene('held-left-handed', base, every, held(0), settings={'tap_zones': 'mirrored'})
    scene('held-folder', base, folders, cell(2, 0))
    scene('held-group', base, {'browse': 'authors'}, lambda s: s.long_press(*sim.list_row_center(s.size, s.dpi, 1)))
    scene('held-list', base, every, lambda s: s.long_press(*sim.list_row_center(s.size, s.dpi, 2)),
          settings={'library_view': 'list'})

    scene('held-folder-left', base, folders, cell(2, 0), settings={'tap_zones': 'mirrored'})
    row = lambda i: lambda s: s.long_press(*sim.list_row_center(s.size, s.dpi, i))
    scene('held-series', base, {'browse': 'series'}, row(1))
    # The first heading: its name is a little under the title row.
    scene('held-heading', base, author, lambda s: s.long_press(s.w * 0.1, s.mm(15.9)))

    # Finished asks first, about a folder and about a series that is all
    # finished; Go to a letter, from both sides.
    finished = lambda names, hold: lambda s: [*hold(s), *s.tap(*sim.held_tile(s.size, s.dpi, 'Finished', names))]
    letters = lambda s: s.tap(*sim.library_page_number(s.size, s.dpi))
    by_title = {'library_sort': 'title'}
    for suffix, kind in [('', {}), ('-landscape', {'wide': True}), ('-basic-167', {'device': 'basic-167'})]:
        folder = 1 if kind.get('wide') else 2
        scene('finish-folder' + suffix, base, folders, finished(sim.FOLDER_ACTIONS, cell(folder, 0)), **kind)
        scene('letters' + suffix, base, every, letters, settings=by_title, **kind)
    scene('unfinish-series', base, {'browse': 'series'}, finished(sim.GROUP_ACTIONS, row(3)))
    scene('letters-left', base, every, letters, settings={**by_title, 'tap_zones': 'mirrored'})
    scene('pages-only', base, every, letters, settings={'library_sort': 'recently_added'})
    # The title of an open folder says where it is.
    scene('browse-in-folder', base, inside, browse)

    # Selecting and moving, in the strip's place.
    choose = lambda col, row, name: lambda s: [
        *cell(col, row)(s), *s.tap(*sim.held_tile(s.size, s.dpi, name, sim.BOOK_ACTIONS))]
    for suffix, kind in [('', {}), ('-basic-167', {'device': 'basic-167'}), ('-landscape', {'wide': True})]:
        # Paper Boats: unopened, so without Gave up.
        col = 1 if kind.get('wide') else 3
        scene('selecting' + suffix, base, folders, choose(col, 1, 'Select'), **kind)
        scene('moving' + suffix, base, folders, choose(col, 1, 'Move'), **kind)

    # Nothing to show.
    scene('empty-folder', base, {'folder': str(root / 'Empty shelf')})
    scene('empty-group', base, {'browse': 'genres'})
    nothing = OUT / 'fixtures/None'
    (nothing / 'Empty').mkdir(parents=True)
    empty = sim.state(OUT / 'state/nothing', nothing)
    for suffix, kind in [('', {}), ('-landscape', {'wide': True}), ('-basic-167', {'device': 'basic-167'})]:
        scene('no-books' + suffix, empty, every, **kind)
    scene('no-books-catalogs', empty, every, files={'catalogs.json': CATALOGS})
    scene('no-books-folders', empty, {})
    scene('missing-folder', sim.state(OUT / 'state/gone', '/mnt/us/Gone'), {})


if __name__ == '__main__':
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    main()
    shutil.rmtree(OUT / 'fixtures')
    print('captured', sorted(p.name for p in OUT.glob('*.png')))
