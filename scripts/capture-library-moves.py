#!/usr/bin/env python3
"""Selecting, the page "Move to", a name that is taken, naming a folder and
deleting, in simulator captures of a library of original books.

Run `cargo build` first; `capture-library-moves.py move` takes only the scenes
with "move" in their name. Outputs and disposable state stay under
screenshots/library-moves.
"""
import shutil
import sys
from concurrent.futures import ThreadPoolExecutor

import sim

OUT = sim.out_dir('library-moves')
only = sys.argv[1] if len(sys.argv) > 1 else ''

# Folder, then its books. The first six are loose in `documents`.
DOCUMENTS = {
    '': ['A Map of Quiet Rivers', 'Lanterns over the Salt Flats', 'Low Tide', 'Paper Boats', 'Small Hours',
         'The Glass Orchard'],
    'Coast & harbours': ['Six Harbours', 'The Salt Roads', 'Tidewater'],
    'Comics': ['Paper Moon 3', 'Paper Moon 4'],
    'Mystery': ['North of Nowhere', 'South of Somewhere', 'The Last Harvest', 'The Thin Bridge'],
    'Science fiction': ['Small Worlds', 'Velvet and Iron'],
}
BOOKS = {'Cooking': ['On Bread'], 'School': ['On Walking', 'Letters to the Lighthouse'], '': ['Seeds of Winter']}
PW5 = 'pw5'


def fill(root, folders, first=0):
    """Writes the books of `folders`, each with a cover."""
    for title, folder in [(title, folder) for folder, titles in folders.items() for title in titles]:
        sim.epub(root / folder / f'{title}.epub', title, 'Mara Ellison', cover=first)
        first += 1


def many_folders(root):
    """80 folders, one of them six deep, and some with long names."""
    for i in range(1, 74):
        (root / f'Shelf {i:02}').mkdir(parents=True)
    deep = root / 'Archive'
    for name in ['Letters', 'Family', '1920s', 'From the coast', 'Unsorted']:
        deep = deep / name
    deep.mkdir(parents=True)
    (root / 'Everything that was on the old reader before it broke, kept just in case').mkdir()


def scene(name, steps, folder='', roots=('documents', 'books'), view='tiles', settings=None, wide=False,
          device=PW5, prepare=None):
    """`steps`, given the scene's Screen, run in Library at `folder` of
    `documents`. Returns the folder with the scene's own library."""
    if only not in name:
        return None
    w, h, dpi = sim.DEVICES[device]
    screen = sim.Screen(h, w, dpi) if wide else sim.Screen(w, h, dpi)
    case = OUT / 'state' / name
    library = case / 'library'
    shutil.copytree(OUT / 'fixtures', library)
    if prepare:
        prepare(library)
    saved = {'library_sort': 'title', 'library_view': view, 'orientation': 'landscape' if wide else 'portrait',
             **(settings or {})}
    state = sim.state(case / 'state', [library / root for root in roots], saved,
                      {'library-navigation.json': {'folder': str(library / 'documents' / folder)}})
    # A scan first, so that covers are ready.
    sim.run(case / 'scan.png', [], state, device=device)
    sim.run(OUT / f'{name}.png', [*sim.tap(sim.library_button_center(screen.size, dpi)), *steps(screen)], state,
            device=device)
    return library


def cell(col, row, hold=False):
    return lambda s: (sim.hold if hold else sim.tap)(sim.grid_cell_center(s.size, s.dpi, col, row))


def held(col, row, name, names, left=False):
    """Holds a cover and taps `name` in its panel, on the left for that hand."""
    def steps(s):
        x, y = sim.held_tile(s.size, s.dpi, name, names)
        return [*cell(col, row, True)(s), *sim.tap((x + s.mm(31.8) - s.w if left else x, y))]
    return steps


def act(name, names=sim.SELECT_ACTIONS):
    return lambda s: sim.tap(sim.action_button(s.size, s.dpi, name, names))


def row(i):
    return lambda s: sim.tap(sim.move_row(s.size, s.dpi, i))


def answer(name, several=True):
    return lambda s: sim.tap(sim.same_name_tile(s.size, s.dpi, name, several))


def typed(*words):
    return lambda s: list(words)


def then(*parts):
    return lambda s: [step for part in parts for step in part(s)]


def scenes():
    book, folder = sim.BOOK_ACTIONS, sim.FOLDER_ACTIONS
    here, new = act('Move here', sim.MOVE_ACTIONS), act('New folder', sim.MOVE_ACTIONS)
    # In documents: the four folders, then its six books.
    comics, mystery = (1, 0), (2, 0)
    one = held(1, 1, 'Select', book)
    three = then(one, cell(*comics), cell(0, 2))
    rows = {'documents': 3, 'Coast': 4, 'Comics': 5, 'Mystery': 6}

    def taken(library):
        for title in ['Lanterns over the Salt Flats', 'Small Hours']:
            name = f'{title}.epub'
            shutil.copyfile(library / 'documents' / name, library / 'documents/Mystery' / name)
        (library / 'documents/Mystery/Comics').mkdir()

    yield 'select', three, {}
    yield 'select-list', then(lambda s: sim.hold(sim.list_row_center(s.size, s.dpi, 5)),
                              lambda s: sim.tap(sim.held_tile(s.size, s.dpi, 'Select', book)),
                              lambda s: sim.tap(sim.list_row_center(s.size, s.dpi, 1))), {'view': 'list'}
    left = {'settings': {'tap_zones': 'mirrored'}}
    yield 'select-left', then(held(1, 1, 'Select', book, left=True), cell(*comics)), left
    yield 'delete-folder-left', held(*comics, 'Delete', folder, left=True), left
    yield 'select-search', then(
        lambda s: sim.tap(sim.search_button_center(s.size, s.dpi)), typed('--text', 'epub', '--edit', 'submit'),
        lambda s: sim.hold(sim.list_row_center(s.size, s.dpi, 1)),
        lambda s: sim.tap(sim.held_tile(s.size, s.dpi, 'Select', book)), act('All')), {}
    yield 'select-none', then(one, cell(1, 1)), {}
    yield 'finish-several', then(three, act('Finished')), {}
    yield 'delete-several', then(three, act('Delete')), {}
    yield 'delete-folder', held(*comics, 'Delete', folder), {}
    yield 'delete-book', held(1, 1, 'Delete', book), {}

    yield 'move', then(three, act('Move')), {}
    yield 'move-chosen', then(three, act('Move'), row(rows['Mystery'])), {}
    yield 'move-one', then(held(1, 1, 'Move', book), row(rows['Mystery'])), {}
    yield 'move-many-folders', held(1, 1, 'Move', book), {
        'prepare': lambda library: many_folders(library / 'more'), 'roots': ('documents', 'books', 'more')}
    yield 'move-nowhere-else', then(cell(0, 0, True), lambda s: sim.tap(
        sim.held_tile(s.size, s.dpi, 'Move', book))), {'roots': ('documents',), 'prepare': lambda library: [
            shutil.rmtree(library / 'documents' / name) for name in DOCUMENTS if name]}
    yield 'move-new-folder', then(three, act('Move'), row(rows['Mystery']), new, typed('--text', 'Poirot')), {}
    yield 'move-new-folder-made', then(three, act('Move'), row(rows['Mystery']), new,
                                       typed('--text', 'Poirot', '--edit', 'submit')), {}
    moved = then(three, act('Move'), row(rows['Mystery']), here)
    yield 'same-name', moved, {'prepare': taken}
    yield 'same-name-others', then(moved, answer('Skip it'), answer('The same for the others')), {'prepare': taken}
    yield 'same-name-one', then(held(1, 1, 'Move', book), row(rows['Mystery']), here), {'prepare': taken}
    yield 'moved', then(moved, answer('The same for the others'), answer('Keep both')), {'prepare': taken}

    yield 'new-folder', then(lambda s: sim.tap(sim.library_title_center(s.size, s.dpi)),
                             lambda s: sim.tap(sim.browse_tile(s.size, s.dpi, 'New folder')),
                             typed('--text', 'Nautical')), {}
    yield 'rename', held(*mystery, 'Rename', folder), {}
    yield 'rename-taken', then(held(*mystery, 'Rename', folder),
                               typed('--edit', 'clear', '--text', 'Comics', '--edit', 'submit')), {}

    for suffix, kind in [('-landscape', {'wide': True}), ('-basic-167', {'device': 'basic-167'})]:
        first = held(0, 0, 'Select', folder)
        yield 'select' + suffix, first, kind
        yield 'move' + suffix, then(first, act('Move'), row(1)), kind


def main():
    fill(OUT / 'fixtures/documents', DOCUMENTS)
    fill(OUT / 'fixtures/books', BOOKS, first=20)
    with ThreadPoolExecutor(4) as pool:
        jobs = {name: pool.submit(scene, name, steps, **kind)
                for name, steps, kind in scenes()}
        made = {name: job.result() for name, job in jobs.items()}
    if made['moved']:
        mystery = made['moved'] / 'documents/Mystery'
        assert (mystery / 'Small Hours (2).epub').exists() and (mystery / 'Comics (2)/Paper Moon 3.epub').exists()
        assert not (made['moved'] / 'documents/Comics').exists()


if __name__ == '__main__':
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    main()
    print('captured', sorted(p.name for p in OUT.glob('*.png')))
