#!/usr/bin/env python3
"""Finished books: the panel after a tap past the last page, in portrait,
landscape and on a 6" screen, with and without a next book in the folder; Not
finished, the next book and Home, checking the saved states.

Run cargo build first. Outputs go to gitignored screenshots/finished-books/,
each scene with isolated state. The page buttons reach the end: over the
panel they do nothing, so extra presses are harmless.

    python3 scripts/capture-finished-books.py
"""
import json
import shutil

import sim

OUT = sim.out_dir('finished-books')
FIXTURE = sim.FIXTURES / 'selection.epub'
# More than the fixture's pages on any screen, then one past the end.
TO_THE_END = ['--key', 'next'] * 40


def first_book(s):
    """The bottom bar's Library, then the first book."""
    return s.open_book()


def run(name, device, settings, script, books):
    state = sim.state(OUT / 'state' / name, books, settings)
    return sim.run(OUT / f'{name}.png', script, state, books, device=device)


def states(state):
    """Saved reading states by file name."""
    ids = {b['path'].rsplit('/', 1)[1]: b['id'] for b in json.loads((state / 'library.json').read_text())['books']}
    out = {}
    for name, id_ in ids.items():
        path = state / 'books' / f'{id_}.json'
        out[name] = json.loads(path.read_text()) if path.exists() else None
    return out


def folder(name, files):
    path = OUT / name
    shutil.rmtree(path, ignore_errors=True)
    path.mkdir(parents=True)
    fixture = FIXTURE.read_bytes()
    for n, file in enumerate(files):
        # Distinct sizes give distinct ids.
        (path / file).write_bytes(fixture + b'\0' * n)
    return path


def screens():
    for device in ('pw6', 'basic-167'):
        w, h, dpi = sim.DEVICES[device]
        yield device, {}, '', sim.Screen(w, h, dpi)
        yield device, {'orientation': 'landscape'}, '-landscape', sim.Screen(h, w, dpi)


def main():
    series = folder('series', ['Book 1.epub', 'Book 2.epub', 'Book 10.epub'])
    single = folder('single', ['Only.epub'])

    for device, settings, suffix, s in screens():
        tag = f'{suffix}-{device}'
        state = run(f'sheet{tag}', device, settings, [*first_book(s), *TO_THE_END], series)
        saved = states(state)['Book 1.epub']
        assert saved['finished'] and saved['status_at'] > 0 and not saved.get('rereading'), saved
        run(f'sheet-last{tag}', device, settings, [*first_book(s), *TO_THE_END], single)

    s = sim.Screen(*sim.DEVICES['pw6'])
    undo, home, nxt = (s.end_panel(name) for name in ('undo', 'home', 'next'))
    # Not finished: unmarked, the panel gone, the last page left.
    state = run('undo', 'pw6', {}, [*first_book(s), *TO_THE_END, *undo], series)
    saved = states(state)['Book 1.epub']
    assert not saved['finished'] and saved['status_at'] > 0, saved
    # The next one: Book 2 in natural order (not Book 10) opens, Book 1 stays finished.
    state = run('next', 'pw6', {}, [*first_book(s), *TO_THE_END, *nxt], series)
    saved = states(state)
    assert saved['Book 1.epub']['finished'], saved
    assert saved['Book 2.epub'] and saved['Book 2.epub']['page'] == 0, saved
    assert saved['Book 10.epub'] is None, saved
    # Home, from the last book in its folder.
    state = run('home', 'pw6', {}, [*first_book(s), *TO_THE_END, *home], single)
    saved = states(state)['Only.epub']
    assert saved['finished'], saved
    print(OUT)


if __name__ == '__main__':
    main()
