#!/usr/bin/env python3
"""Amazon books captures, with a made-up Kindle catalog: the switch in
Settings → Library, the Amazon books folder beside a library folder, its books
in Tiles and List (covers, progress, a finished one, one without a cover), a
book's menu and details, what a tap shows while the launcher is too old, and
Browse by → Series with the catalog's series.

The catalog is written and read by crates/verso/tests/fixtures/fake-sqlite3.py,
so no `sqlite3` is needed. Original names only. Run `cargo build` first. Output
and disposable state stay under screenshots/amazon-books.
"""
import json
import struct
import subprocess
import zlib

import sim

OUT = sim.out_dir('amazon-books', clean=True)
SIZE, DPI = (1236, 1648), 300
SQLITE = sim.FIXTURES / 'fake-sqlite3.py'

# Title, author, series and number, percent read, whether it has a cover.
BOOKS = [
    ('The Glass Orchard', 'Mara Ellison', ('Orchard Cycle', '1'), 100, True),
    ('Seeds of Winter', 'Mara Ellison', ('Orchard Cycle', '2'), 37.4, True),
    ('A Map of Quiet Rivers', 'Tobias Wren', None, 0, True),
    ('Ліхтарі над морем', 'Ines Calloway', None, 4.2, False),
]


def cover(path, seed):
    """An original cover-like picture, big enough not to pass for one of
    Amazon's placeholders."""
    w, h = 300, 450
    rows = b''.join(b'\0' + bytes((x * (seed + 3) ^ y * (seed + 5)) // 4 % 160 + 60 for x in range(w)) for y in range(h))

    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
    path.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 0, 0, 0, 0))
                     + chunk(b'IDAT', zlib.compress(rows)) + chunk(b'IEND', b''))


def catalog(root):
    root.mkdir(parents=True)
    db = root / 'cc.db'

    def sql(text):
        subprocess.run([SQLITE, db, text], check=True)
    sql('CREATE TABLE Entries (p_type, p_cdeType, p_cdeKey, p_location, p_isDRMProtected, p_isArchived, '
        'p_titles_0_nominal, j_credits, p_thumbnail, p_percentFinished);'
        'CREATE TABLE Series (d_seriesId, d_itemCdeKey, d_itemPositionLabel)')
    for i, (title, author, series, percent, art) in enumerate(BOOKS):
        (root / f'{i}.kfx').write_bytes(b'not a book')
        if art:
            cover(root / f'{i}.png', i)
        credits = json.dumps([{'kind': 'Author', 'name': {'display': author}}])
        sql(f"INSERT INTO Entries VALUES ('Entry:Item', 'EBOK', 'KEY{i}', '{root / f'{i}.kfx'}', 1, 0, '{title}', "
            f"'{credits}', '{root / f'{i}.png' if art else ''}', {percent})")
        if series:
            sql(f"INSERT INTO Entries (p_type, p_cdeKey, p_titles_0_nominal) "
                f"SELECT 'Entry:Item:Series', '{series[0]}', '{series[0]}' "
                f"WHERE NOT EXISTS (SELECT 1 FROM Entries WHERE p_cdeKey = '{series[0]}');"
                f"INSERT INTO Series VALUES ('{series[0]}', 'KEY{i}', '{series[1]}')")
    return db


if __name__ == '__main__':
    library = sim.books(OUT / 'Library', 'library2.epub', 'library3.epub')
    env = {'VERSO_AMAZON_CATALOG': str(catalog(OUT / 'catalog')), 'VERSO_SQLITE3': str(SQLITE)}
    folder = {'library-navigation.json': {'folder': '/dev/null/amazon-books'}}
    first = sim.grid_cell_center(SIZE, DPI, 0, 0)
    open_library = sim.tap(sim.library_button_center(SIZE, DPI))

    def capture(name, steps=(), files=None, settings=None, screen=None, **more):
        data = sim.state(OUT / 'state' / name, library, {'amazon_books': True, **(settings or {})}, files)
        # A run to read the catalog and make the covers, then the capture.
        for _ in range(2):
            sim.run(OUT / f'{name}.png', steps, data, size=(SIZE, DPI), screen=screen, env=env, quiet=False, **more)

    capture('settings-off', settings={'amazon_books': False}, screen='settings/library')
    capture('root-off', open_library, settings={'amazon_books': False})
    capture('root', open_library)
    capture('folder', open_library, folder)
    capture('folder-list', open_library, folder, {'library_view': 'list'})
    capture('menu', [*open_library, *sim.hold(first)], folder)
    capture('details', [*open_library, *sim.hold(first), *sim.tap(sim.held_tile(SIZE, DPI, 'Details', ['Details']))], folder)
    capture('tap-old-launcher', [*open_library, *sim.tap(first)], folder)
    capture('series', open_library, {'library-navigation.json': {'browse': 'series'}})
