#!/usr/bin/env python3
"""Folder preview captures: every mode in
portrait and landscape, plus selection, a pressed tile, missing art and an
empty folder.

Builds original EPUBs with generated covers; no third-party content. Run
`cargo build` first. Output and disposable state stay under
screenshots/folder-previews.
"""
import shutil

import sim
from sim import grid_cell_center, library_button_center

OUT = sim.out_dir('folder-previews')
SIZE = (1272, 1696)
DPI = 300


def library(root):
    n = iter(range(100))

    def epub(path, title, n, art=True):
        sim.epub(path, title, cover=n if art else None)

    for i, title in enumerate(['Amber', 'Birch', 'Cedar', 'Dune', 'Elm', 'Fern']):
        epub(root / 'Novels' / f'{title}.epub', title, next(n))
    for title in ['Gale', 'Heron']:
        epub(root / 'Poetry' / f'{title}.epub', title, next(n))
    epub(root / 'Essays/Iris.epub', 'Iris', next(n))
    epub(root / 'Mixed/Juniper.epub', 'Juniper', next(n))
    epub(root / 'Mixed/Kestrel.epub', 'Kestrel', next(n))
    epub(root / 'Mixed/Aardvark.epub', 'Aardvark', next(n), art=False)
    epub(root / 'Plain/Lark.epub', 'Lark', next(n), art=False)
    epub(root / 'Plain/Moss.epub', 'Moss', next(n), art=False)
    (root / 'Empty').mkdir(parents=True)
    for title in ['Nettle', 'Oak', 'Pine']:
        epub(root / 'Series/Part 1' / f'{title}.epub', title, next(n))
    for title in ['Quince', 'Rowan']:
        epub(root / 'Series/Part 2' / f'{title}.epub', title, next(n))
    epub(root / 'Loose.epub', 'Loose', next(n))


def capture(name, mode, orientation, steps=(), size=SIZE, dpi=DPI, open_library=True):
    root = OUT / 'Library'
    case = sim.state(OUT / 'state' / name, root, {'orientation': orientation, 'folder_preview': mode},
                     {'library-navigation.json': {'folder': str(root)}})
    eff = (size[1], size[0]) if orientation == 'landscape' else size
    prefix = sim.tap(library_button_center(eff, dpi)) if open_library else []
    sim.run(OUT / f'{name}.png', [*prefix, *steps], case, size=(size, dpi), quiet=False)


if __name__ == '__main__':
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    library(OUT / 'Library')
    for orientation, eff in [('portrait', SIZE), ('landscape', (SIZE[1], SIZE[0]))]:
        # Novels is the fourth folder (col 3, row 0).
        tile = grid_cell_center(eff, DPI, 3, 0)
        sel = sim.held_tile(eff, DPI, 'Select', sim.FOLDER_ACTIONS, strip=False)
        for mode in ['stack', 'latest', 'icon']:
            capture(f'{orientation}-{mode}', mode, orientation)
        capture(f'{orientation}-stack-pressed', 'stack', orientation, ['--press', f'{tile[0]},{tile[1]}'])
        capture(f'{orientation}-stack-selected', 'stack', orientation,
                ['--long-press', f'{tile[0]},{tile[1]}', '--tap', f'{sel[0]},{sel[1]}'])
    # Settings → Library → Covers, where the choice lives.
    def covers_panel(size, dpi):
        return [*sim.open_settings(size, dpi), *sim.tap(sim.settings_tab(size, dpi, 'library')),
                *sim.tap(sim.settings_row(size, dpi, ('row',)))]

    capture('portrait-settings', 'stack', 'portrait', covers_panel(SIZE, DPI), open_library=False)
    capture('landscape-settings', 'stack', 'landscape', covers_panel((SIZE[1], SIZE[0]), DPI), open_library=False)
    capture('small-settings', 'latest', 'portrait', covers_panel((600, 800), 167),
            size=(600, 800), dpi=167, open_library=False)
    capture('small-stack', 'stack', 'portrait', size=(600, 800), dpi=167)
    print('captured', sorted(p.name for p in OUT.glob('*.png')))
