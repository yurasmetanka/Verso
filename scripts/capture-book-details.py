#!/usr/bin/env python3
"""Details and Synopsis of a book, opened from its panel in Library: upright
and on its side, for both hands, in dark mode and on a 6" screen; a book with
reading stats, one never opened, and one with a long name, a long path and a
synopsis of several pages.

Run cargo build first. Outputs go to gitignored screenshots/book-details/. A
name as the argument takes only the scenes whose names have it.

    python3 scripts/capture-book-details.py [name]
"""
from concurrent.futures import ThreadPoolExecutor
import shutil
import sys
import time

import sim

ONLY = sys.argv[1] if len(sys.argv) > 1 else ''
OUT = sim.out_dir('book-details', clean=not ONLY)
SYNOPSIS = ('<p>A young keeper takes over the lamp on an island nobody visits, and finds that the one before her wrote '
            'everything down: the ships, the weather, and what he saw on the <i>nineteenth of October</i>.</p>'
            '<p>She reads one page every night. By the time the storms come she knows how it ends, and that somebody '
            'on the shore would rather she did not.</p>')
LONG_TITLE = 'The Adventures of the Harbour Master and Everything That Was Left Out of Them the First Time They Were Told'
STATS = dict(read_secs=22_320, read_pages=248, read_chars=75_000, timed_secs=3600, days_read=8, sessions=14,
             first_read=1_795_000_000, first_read_day='2026-11-17')
JOBS = 4
LEFT, DARK = {'hand': 'left'}, {'dark_mode': True}


def books():
    """The three books, by their place in Library's grid, and a data folder
    that knows them."""
    root = OUT / 'fixtures/Library'
    shutil.rmtree(root, ignore_errors=True)
    long = root / 'A folder with a long name of its own/Another one inside it, just as long as the first'
    for path, options in [
        (root / 'a.epub', dict(title='The Lamp on Skerry Island', author='Ada Winter', cover=1, chars=6000,
                               series='The Skerry Books', index=2, synopsis=SYNOPSIS)),
        (root / 'b.epub', dict(title='Emma', author='Jane Austen', cover=2)),
        (long / f'{LONG_TITLE}.epub', dict(title=LONG_TITLE, author='Ada Winter, Berta Summer, Carla Spring and Dora '
                                           'Autumn, with a foreword by somebody else entirely', cover=3,
                                           series='A Series That Has a Rather Long Name Too', index=12,
                                           synopsis=SYNOPSIS * 9)),
    ]:
        sim.epub(path, **options)
    base = sim.state(OUT / 'state/base', root, {'daily_reading_goal_mins': 30})
    sim.write_json(base / 'library-navigation.json', {'browse': 'books'})
    sim.run(OUT / 'state/scan.png', [], base, root, device='pw5')
    index = sim.read_json(base / 'library.json')['books']
    ids = [next(b['id'] for b in index if b['metadata']['title'].startswith(name)) for name in ('The Lamp', 'The Adv')]
    (base / 'books').mkdir(exist_ok=True)
    for book_id in ids:
        sim.write_json(base / f'books/{book_id}.json',
                       dict(progress=6400, last_opened=int(time.time()), stats=STATS,
                            position='/body/DocFragment[1]/body/p[2]/text()[1].0'))
    (base / 'home.json').unlink(missing_ok=True)
    return root, base


def main():
    root, base = books()
    pool, jobs = ThreadPoolExecutor(JOBS), []

    def scene(name, book, tile, steps=(), settings=None, device='pw5', land=False):
        """`tile` of the panel of the book in place `book`, then `steps`."""
        w, h, dpi = sim.DEVICES[device]
        size = (h, w) if land else (w, h)
        side = (settings or {}).get('hand') == 'left'

        def run():
            case = OUT / 'state' / name
            shutil.rmtree(case, ignore_errors=True)
            shutil.copytree(base, case)
            saved = sim.read_json(case / 'settings.json')
            saved.update({'orientation': 'landscape' if land else 'portrait', 'library_sort': 'title', **(settings or {})})
            sim.write_json(case / 'settings.json', saved)
            names = sim.BOOK_ACTIONS
            if book != 0:
                names = ('Details', 'Synopsis', 'Finished', 'Gave up', *sim.BOOK_ACTIONS[2:])
            x, y = sim.held_tile(size, dpi, tile, names)
            if side:
                # The panel is at the left, its columns in the same order.
                x -= size[0] - 2 * sim.mm(2.2, dpi) - 2 * sim.mm(13.2, dpi) - sim.mm(1.0, dpi)
            opened = [*sim.tap(sim.library_button_center(size, dpi)), *sim.hold(sim.grid_cell_center(size, dpi, book, 0)),
                      *sim.tap((x, y))]
            sim.run(OUT / f'{name}.png', [*opened, *steps], case, root, device=device)

        if ONLY in name:
            jobs.append(pool.submit(run))

    # By title: Emma, The Adventures…, The Lamp….
    new, long, read = range(3)
    for suffix, kind in [('', {}), ('-landscape', dict(land=True)), ('-left', dict(settings=LEFT)),
                         ('-landscape-left', dict(settings=LEFT, land=True)), ('-dark', dict(settings=DARK)),
                         ('-basic-167', dict(device='basic-167')),
                         ('-basic-167-landscape', dict(device='basic-167', land=True))]:
        scene('details' + suffix, read, 'Details', **kind)
        scene('synopsis' + suffix, read, 'Synopsis', **kind)
        scene('details-long' + suffix, long, 'Details', **kind)
        scene('synopsis-long' + suffix, long, 'Synopsis', **kind)
    scene('details-new', new, 'Details')
    scene('details-new-landscape', new, 'Details', land=True)
    w, h, dpi = sim.DEVICES['pw5']
    scene('details-reset', read, 'Details', sim.tap((w * 2 // 5, h - sim.mm(17.3, dpi))))
    scene('synopsis-long-2', long, 'Synopsis', ['--key', 'next'])
    for job in jobs:
        job.result()
    print(OUT)


if __name__ == '__main__':
    main()
