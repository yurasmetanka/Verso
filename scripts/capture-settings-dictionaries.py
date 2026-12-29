#!/usr/bin/env python3
"""Captures of the pages behind Settings, Reading, Dictionaries on pw5: the list
of the Default set, dragging one, one's panel (from Get more, from a folder,
missing), Translate with, Text size (the book's, and one of its own), Sets for languages with one set and its
languages, Word forms and Folders; no dictionary, 20 and one that is missing;
the panels with the left hand and sideways; and the pages with the details of
dictionaries, folders and word forms, and with what couldn't be read.

Run `cargo build` first. Output and disposable state stay under
screenshots/settings-dictionaries.
"""
from concurrent.futures import ThreadPoolExecutor

import sim

OUT = sim.out_dir('settings-dictionaries', clean=True)
JOBS = 4
SCREEN = sim.Screen(*sim.DEVICES['pw5'])
WIDE = sim.Screen(SCREEN.h, SCREEN.w, SCREEN.dpi)
WORDS = [('hello', '<k>hello</k> a greeting')]
NAMES = ['Wiktionary, English', 'Open English WordNet', 'Wiktionary, Ukrainian']
# The one that Get more downloaded.
PACK = 'en-wordnet'
KEY = {'translate_provider': 'deepl', 'deepl_api_key': '12345678-1234-1234-1234-1234567890ab:fx'}
# The top of the page, and its rows: with one line, and with two.
TOP, ROW, TWO = 164, 112, 150


def row(index, x=400):
    """Dictionary `index`, under Get more."""
    return SCREEN.tap(x, TOP + ROW + TWO * index + TWO // 2)


def details(index, tiles=2, screen=SCREEN, side='right', above=TWO):
    """Details in the panel of row `index` of a list whose rows have two lines,
    under the row that adds one (`above` high), over the panel's `tiles` - 1
    last ones."""
    return [*screen.tap(400, TOP + above + TWO * index + TWO // 2),
            *screen.panel_tile(42.3, [10.5] * tiles, side=side)]


def dictionaries(data, names, off=(), sets=(), missing=(), broken=()):
    """Installs `names` (the second one from Get more) and saves their order.
    Those in `broken` can't be read."""
    ids = []
    for name in names:
        if name != NAMES[1]:
            sim.dictionary(data, name, WORDS)
            ids.append(f'{name}/test.ifo')
            if name in broken:
                index = data / 'dictionaries' / name / 'test.idx'
                index.unlink()
                index.mkdir()
            continue
        sim.dictionary(data, PACK, WORDS)
        folder = data.parent / 'dictionaries' / PACK
        folder.parent.mkdir(exist_ok=True)
        (data / 'dictionaries' / PACK).rename(folder)
        ifo = folder / 'test.ifo'
        ifo.write_text(ifo.read_text().replace(f'bookname={PACK}', f'bookname={name}'))
        sim.write_json(folder / 'pack.json', {'id': PACK, 'version': 'a'})
        sim.write_json(folder.parent / 'installed.json', {'format': 1, 'packs': [{
            'id': PACK, 'version': 'a', 'name': name, 'description': '', 'kind': 'dictionary',
            'languages': {'from': 'en', 'to': 'en'}, 'variant': 'full', 'download': 1, 'unpacked': 1,
            'sha256': '', 'archive': f'{PACK}.tar.gz', 'index_format': 1, 'licence': 'CC BY 4.0',
            'attribution': 'From Open English WordNet 2025 by John P. McCrae and the Open English WordNet contributors, '
                           'based on Princeton WordNet 3.0 (© 2006 Princeton University).',
            'source_url': 'https://en-word.net/', 'min_app': '0.1.0'}]})
    order = [{'id': i, 'disabled': False} for i in [*ids, *missing]]
    if ids:
        sim.write_json(data / 'dictionaries.json', {'sets': [
            {'id': 'default', 'name': 'Default', 'languages': [], 'dictionaries': order}, *sets]})


def capture(name, page='dictionaries', steps=(), names=NAMES, settings=None, orientation='portrait', folders=(), **saved):
    storage = OUT / 'state' / name
    data = sim.state(storage / 'verso/data', storage / 'books',
                     {'orientation': orientation, 'developer': True, **(settings or {})},
                     {'dictionary-folders.json': {'version': 1, 'folders': list(folders)}})
    dictionaries(data, names, **saved)
    sim.run(OUT / f'{name}.png', [*steps, '--settle'], data, device='pw5', screen=f'settings/{page}',
            env={'VERSO_AMAZON_CATALOG': '/none', 'VERSO_STORAGE': str(storage)})


def main():
    ukrainian = {'id': 'uk', 'name': 'Ukrainian books', 'languages': ['uk'],
                 'dictionaries': [{'id': f'{NAMES[2]}/test.ifo', 'disabled': False}]}
    many = [f'Dictionary {n:02}' for n in range(1, 21)]
    in_set = {'sets': [ukrainian]}
    # The first one below the third, by its three lines.
    drag = SCREEN.swipe(70, TOP + ROW + TWO // 2, 70, TOP + ROW + 3 * TWO - 20)
    scenes = [
        ('25-dictionaries', dict(in_set)),
        ('26-dictionary', dict(steps=row(1), **in_set)),
        ('dictionary-own', dict(steps=row(0))),
        ('dictionary-missing', dict(steps=row(2), missing=['Longman/longman.ifo'])),
        ('27-translate', dict(page='translate', settings={'translate_provider': 'deepl'})),
        ('translate-google', dict(page='translate')),
        ('translate-key', dict(page='translate', settings=KEY)),
        ('28-text-size', dict(page='lookup-size')),
        ('text-size-own', dict(page='lookup-size', settings={'dictionary_size_pt': 14})),
        ('29-sets', dict(page='dictionary-sets', **in_set)),
        ('set', dict(page='dictionary-sets', steps=SCREEN.tap(400, TOP + ROW + TWO + TWO // 2), **in_set)),
        ('set-languages', dict(page='dictionary-sets',
                               steps=[*SCREEN.tap(400, TOP + ROW + TWO + TWO // 2), *SCREEN.tap(400, TOP + 3 * 150 + 84 + 112 + 56)], **in_set)),
        ('word-forms', dict(page='word-forms')),
        ('folders', dict(page='dictionary-folders', folders=['/mnt/us/dictionaries'])),
        ('get-more', dict(page='get-more')),
        ('none', dict(names=[])),
        ('twenty', dict(names=many)),
        ('dragged', dict(steps=drag)),
        ('left-dictionary', dict(steps=row(1), settings={'hand': 'left'})),
        ('landscape-dictionaries', dict(orientation='landscape')),
        ('landscape-dictionary', dict(orientation='landscape', steps=row(1))),
        ('details', dict(steps=details(1))),
        ('details-get-more', dict(steps=details(2))),
        ('details-missing', dict(steps=details(2), missing=['Longman/longman.ifo'])),
        ('details-unread', dict(steps=details(1), broken=NAMES[2:])),
        ('details-left', dict(steps=details(2, side='left'), settings={'hand': 'left'})),
        ('details-landscape', dict(orientation='landscape', steps=details(2, screen=WIDE))),
        ('details-folder', dict(page='dictionary-folders', steps=details(0, tiles=1, above=ROW))),
        ('details-folder-many', dict(page='dictionary-folders', steps=details(0, tiles=1, above=ROW), names=many)),
        ('details-word-forms', dict(page='word-forms', steps=SCREEN.tap(400, TOP + 75))),
        ('details-problems', dict(page='dictionary-folders', steps=SCREEN.tap(400, TOP + 75),
                                  folders=['/mnt/us/dictionaries', '/mnt/us/koreader/dict'])),
    ]
    with ThreadPoolExecutor(JOBS) as pool:
        jobs = [pool.submit(capture, name, **options) for name, options in scenes]
    for job in jobs:
        job.result()
    print('captured', len(scenes), 'in', OUT)


if __name__ == '__main__':
    main()
