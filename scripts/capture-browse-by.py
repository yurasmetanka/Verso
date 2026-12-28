#!/usr/bin/env python3
"""Browse by captures, portrait, of books without covers: the Authors top level
in Tiles and List, which are both rows, one author with a series and other
books in both, the Series top level in each folder preview, Search opened
inside that author, the Genres and Status top levels and the browse panel; on
a 6" screen, where the header is narrowest, the All books view and the panel
opened from it.

Builds original text-only EPUBs with messy genre tags; no third-party
content. Run `cargo build` first. Output and disposable state stay under
screenshots/browse-by.
"""
import shutil

import sim
from sim import library_button_center

OUT = sim.out_dir('browse-by')
SIZE = (1272, 1696)
DPI = 300

# Title, author, series, number, subjects.
BOOKS = [
    ('The Glass Orchard', 'Mara Ellison', 'Orchard Cycle', 1, ['Fiction / Fantasy / Epic']),
    ('Seeds of Winter', 'Mara Ellison', 'Orchard Cycle', 2, ['Fantasy', 'Retail']),
    ('The Last Harvest', 'Mara Ellison', 'Orchard Cycle', 3, ['fantasy']),
    ('Letters to the Lighthouse', 'Mara Ellison', None, None, ['Fiction - Literary']),
    ('A Map of Quiet Rivers', 'Tobias Wren', None, None, ['Travel', 'FIC019000']),
    ('Lanterns over the Salt Flats', 'Calloway, Ines', None, None, ['Science fiction']),
    ('The Cartographer’s Daughter', 'Ines Calloway', None, None, ['Sci-Fi', 'Epub3']),
    ('North of Nowhere', 'Ada Pell', 'Compass', 1, ['Thrillers']),
    ('South of Somewhere', 'Ada Pell', 'Compass', 2, ['Thriller', 'England--Fiction']),
    ('Paper Boats', 'Jun Okafor', None, None, ['Poetry']),
    ('Low Tide', 'Jun Okafor', None, None, ['poetry']),
    ('The Weight of Feathers', 'Lena Marsh', None, None, ['Horror tales']),
    ('Small Hours', 'Oskar Lind', None, None, ['Horror']),
    ('Tidewater', 'Priya Raman', None, None, ['Literary fiction']),
    ('Velvet and Iron', 'Ruth Abara', 'The Foundry', 1, ['Fiction / Science Fiction / Steampunk']),
    ('Untitled Notes', '', None, None, []),
]


def library(root):
    for title, author, series, index, subjects in BOOKS:
        sim.epub(root / f'{title}.epub', title, author, series, index, subjects)


def capture(name, navigation, steps=(), view='tiles', size=SIZE, dpi=DPI, settings=None):
    root = OUT / 'Library'
    case = sim.state(OUT / 'state' / name, root, {'library_view': view, **(settings or {})},
                     {'library-navigation.json': navigation})
    sim.run(OUT / f'{name}.png', [*sim.tap(library_button_center(size, dpi)), *steps], case, size=(size, dpi),
            quiet=False)


def browse(size, dpi):
    """The title, which opens the browse panel."""
    return sim.tap(sim.library_title_center(size, dpi))


if __name__ == '__main__':
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    library(OUT / 'Library')
    capture('authors', {'browse': 'authors'})
    capture('authors-list', {'browse': 'authors'}, view='list')
    capture('author-series', {'browse': 'authors', 'group': 'mara ellison'})
    capture('author-series-list', {'browse': 'authors', 'group': 'mara ellison'}, view='list')
    capture('author-search', {'browse': 'authors', 'group': 'mara ellison'},
            [*sim.tap(sim.search_button_center(SIZE, DPI)), '--text', 'epub', '--edit', 'submit'])
    capture('genres', {'browse': 'genres'})
    # The books have no covers: the stacks show their title cards.
    for mode in ('stack', 'latest'):
        capture(f'series-{mode}', {'browse': 'series'}, settings={'folder_preview': mode})
    capture('status', {'browse': 'status'})
    capture('browse-panel', {'browse': 'authors'}, browse(SIZE, DPI))
    small, small_dpi = sim.DEVICES['basic-167'][:2], sim.DEVICES['basic-167'][2]
    capture('all-books-6in', {'browse': 'books'}, size=small, dpi=small_dpi)
    capture('browse-panel-6in', {'browse': 'books'}, browse(small, small_dpi),
            size=small, dpi=small_dpi)
    print('captured', sorted(p.name for p in OUT.glob('*.png')))
