#!/usr/bin/env python3
"""Cut-and-paste move simulator captures with disposable fixture books.

Run cargo build first. Outputs go to gitignored screenshots/library-moves/.
"""
import shutil

import sim
from sim import grid_cell_center, held_tile, hold, library_button_center, search_button_center, tap

OUT = sim.out_dir('library-moves')


def moving_new_folder(size, dpi):
    """New folder in the browse panel while moving, where it is the last row."""
    return size[0] - sim.mm(20.0, dpi), size[1] - sim.mm(23.4, dpi) - sim.mm(5.5, dpi)


def capture(name, steps=(), size=(1272, 1696), dpi=300, clashes=False, multi_root=False):
    case = OUT / name
    if case.exists():
        shutil.rmtree(case)
    library, state = case / 'Library', case / 'state'
    dest = library / 'Destination'
    dest.mkdir(parents=True)
    (library / 'Tree/Child').mkdir(parents=True)
    for title in ['A', 'B', 'C']:
        shutil.copyfile(sim.FIXTURES / 'library3.epub', library / f'{title}.epub')
        if clashes:
            shutil.copyfile(library / f'{title}.epub', dest / f'{title}.epub')
    (library / 'A.sdr').mkdir()
    (library / 'A.sdr/metadata.epub.lua').write_text('return { ["percent_finished"] = 0.37 }')
    roots = [str(library)]
    if multi_root:
        other = case / 'Other'
        other.mkdir()
        shutil.copyfile(sim.FIXTURES / 'library2.epub', other / 'Extra.epub')
        roots.append(str(other))
    sim.state(state, roots, files={'library-navigation.json': {'folder': str(library)}})
    sim.run(OUT / f'{case.name}.png', [*tap(library_button_center(size, dpi)), *steps], state,
            size=(size, dpi), quiet=False)
    return library


def main():
    size, dpi = (1272, 1696), 300
    picking = sim.selection_buttons(size, dpi)
    carrying = sim.selection_buttons(size, dpi, carrying=True)
    back = tap(sim.library_back(size, dpi))
    new_folder = [*tap(sim.library_title_center(size, dpi)), *tap(moving_new_folder(size, dpi))]
    # In Library: col 0 = Destination, col 1 = Tree, col 2 = A, col 3 = B, row 1 col 0 = C.
    dest_tile = grid_cell_center(size, dpi, 0, 0)
    tree_tile = grid_cell_center(size, dpi, 1, 0)
    book_a = grid_cell_center(size, dpi, 2, 0)
    book_b = grid_cell_center(size, dpi, 3, 0)
    book_c = grid_cell_center(size, dpi, 0, 1)
    book_menu = lambda name: tap(held_tile(size, dpi, name, sim.BOOK_ACTIONS))
    folder_menu = lambda name: tap(held_tile(size, dpi, name, sim.FOLDER_ACTIONS, strip=False))

    book_move = [*hold(book_a), *book_menu('Move')]
    selected = [*hold(tree_tile), *folder_menu('Select')]
    all_moving = [*hold(book_a), *book_menu('Select'), *tap(book_b), *tap(book_c), *tap(picking['move'])]

    capture('folder-menu', hold(tree_tile))
    capture('book-menu', hold(book_a))
    capture('selection-bar', selected)
    capture('carrying-source', book_move)
    capture('carrying-all', all_moving)
    capture('top-level-disabled', [*book_move, *back], multi_root=True)
    capture('new-folder-while-carrying', [*book_move, *new_folder])
    folder_move = [*hold(tree_tile), *folder_menu('Move'), *tap(tree_tile)]
    capture('inside-carried-folder-disabled', folder_move)
    capture('inside-carried-subfolder-disabled', [*folder_move, *tap(dest_tile)])

    paste = [*all_moving, *tap(dest_tile), *tap(carrying['paste'])]
    capture('clash', paste, clashes=True)
    capture('skip-all-result', [*paste, *tap((1160, 1360)), *tap((340, 1520))], clashes=True)
    capture('skip-then-keep-clash', [*paste, *tap((340, 1520)), *tap((950, 1520))], clashes=True)
    keep_all = [*paste, *tap((1160, 1360)), *tap((950, 1520))]
    root = capture('keep-both-all-result', keep_all, clashes=True)
    assert (root / 'Destination/A (2).epub').exists()
    assert (root / 'Destination/A (2).sdr/metadata.epub.lua').exists()
    root = capture('paste-result', [*book_move, *tap(dest_tile), *tap(carrying['paste'])])
    assert (root / 'Destination/A.epub').exists() and not (root / 'A.epub').exists()

    search_tile = grid_cell_center(size, dpi, 0, 0, search=True)
    capture('move-from-search', [
        *tap(search_button_center(size, dpi)), '--edit', 'dismiss',
        *hold(search_tile), *tap(held_tile(size, dpi, 'Move', sim.BOOK_ACTIONS, search=True)),
    ])

    for name, sz, d in [('small', (600, 800), 167),
                        ('small-landscape', (800, 600), 167),
                        ('landscape', (1696, 1272), 300)]:
        anchor = grid_cell_center(sz, d, 1, 0)
        capture(name + '-folder-menu', hold(anchor), sz, d)
        capture(name + '-selection', [*hold(anchor), *tap(held_tile(sz, d, 'Select', sim.FOLDER_ACTIONS, strip=False))], sz, d)
        capture(name + '-carrying', [*hold(anchor), *tap(held_tile(sz, d, 'Move', sim.FOLDER_ACTIONS, strip=False))], sz, d)

    print(OUT)


if __name__ == '__main__':
    main()
