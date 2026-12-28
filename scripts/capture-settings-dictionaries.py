#!/usr/bin/env python3
"""Captures of the pages behind Settings, Reading, Dictionaries on pw5: the list
of the Default set, dragging one, one's panel (from Get more, from a folder,
missing), Translate with, Text size (the book's, and one of its own), Sets for languages with one set and its
languages, Word forms and Folders; no dictionary, 20 and one that is missing;
and the panels with the left hand and sideways.

Run `cargo build` first. Output and disposable state stay under
screenshots/settings-dictionaries.
"""
from concurrent.futures import ThreadPoolExecutor

import sim

OUT = sim.out_dir('settings-dictionaries', clean=True)
JOBS = 4
SCREEN = sim.Screen(*sim.DEVICES['pw5'])
WORDS = [('hello', '<k>hello</k> a greeting')]
NAMES = ['Wiktionary, English', 'Open English WordNet', 'Wiktionary, Ukrainian']
# The one that Get more downloaded.
PACK = 'en-wordnet'
KEY = {'translate_provider': 'deepl', 'deepl_api_key': '12345678-1234-1234-1234-1234567890ab:fx'}
# Rows without a second line, from the top of the page.
TOP, ROW = 164, 112


def row(index, x=400):
    """Row `index` of a list whose rows have one line."""
    return SCREEN.tap(x, TOP + ROW * index + ROW // 2)


def dictionaries(data, names, off=(), sets=(), missing=()):
    """Installs `names` (the second one from Get more) and saves their order."""
    ids = []
    for name in names:
        if name != NAMES[1]:
            sim.dictionary(data, name, WORDS)
            ids.append(f'{name}/test.ifo')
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
            'languages': {'from': ['en'], 'to': ['en']}, 'variant': 'full', 'download': 1, 'unpacked': 1,
            'sha256': '', 'archive': f'{PACK}.tar.gz', 'index_format': 1, 'licence': '', 'attribution': '',
            'source_url': '', 'min_app': '0.1.0'}]})
    order = [{'id': i, 'disabled': False} for i in [*ids, *missing]]
    if ids:
        sim.write_json(data / 'dictionaries.json', {'sets': [
            {'id': 'default', 'name': 'Default', 'languages': [], 'dictionaries': order}, *sets]})


def capture(name, page='dictionaries', steps=(), names=NAMES, settings=None, orientation='portrait', folders=(), **saved):
    data = sim.state(OUT / 'state' / name / 'data', OUT / 'state' / name / 'books',
                     {'orientation': orientation, 'developer': True, **(settings or {})},
                     {'dictionary-folders.json': {'version': 1, 'folders': list(folders)}})
    dictionaries(data, names, **saved)
    sim.run(OUT / f'{name}.png', [*steps, '--settle'], data, device='pw5', screen=f'settings/{page}',
            env={'VERSO_AMAZON_CATALOG': '/none'})


def main():
    ukrainian = {'id': 'uk', 'name': 'Ukrainian books', 'languages': ['uk'],
                 'dictionaries': [{'id': f'{NAMES[2]}/test.ifo', 'disabled': False}]}
    many = [f'Dictionary {n:02}' for n in range(1, 21)]
    in_set = {'sets': [ukrainian]}
    # The first one below the third, by its three lines.
    drag = SCREEN.swipe(70, TOP + ROW // 2, 70, TOP + 3 * ROW - 20)
    scenes = [
        ('25-dictionaries', dict(in_set)),
        ('26-dictionary', dict(steps=row(1), **in_set)),
        ('dictionary-own', dict(steps=row(0))),
        ('dictionary-missing', dict(steps=SCREEN.tap(400, TOP + 2 * 150 + 75), missing=['Longman/longman.ifo'])),
        ('27-translate', dict(page='translate', settings={'translate_provider': 'deepl'})),
        ('translate-google', dict(page='translate')),
        ('translate-key', dict(page='translate', settings=KEY)),
        ('28-text-size', dict(page='lookup-size')),
        ('text-size-own', dict(page='lookup-size', settings={'dictionary_size_pt': 14})),
        ('29-sets', dict(page='dictionary-sets', **in_set)),
        ('set', dict(page='dictionary-sets', steps=SCREEN.tap(400, TOP + 150 + 75), **in_set)),
        ('set-languages', dict(page='dictionary-sets',
                               steps=[*SCREEN.tap(400, TOP + 150 + 75), *SCREEN.tap(400, TOP + 3 * 150 + 84 + 112 + 56)], **in_set)),
        ('word-forms', dict(page='word-forms')),
        ('folders', dict(page='dictionary-folders', folders=['/mnt/us/dictionaries'])),
        ('get-more', dict(page='get-more')),
        ('none', dict(names=[])),
        ('twenty', dict(names=many)),
        ('dragged', dict(steps=drag)),
        ('left-dictionary', dict(steps=row(1), settings={'hand': 'left'})),
        ('landscape-dictionaries', dict(orientation='landscape')),
        ('landscape-dictionary', dict(orientation='landscape', steps=row(1))),
    ]
    with ThreadPoolExecutor(JOBS) as pool:
        jobs = [pool.submit(capture, name, **options) for name, options in scenes]
    for job in jobs:
        job.result()
    print('captured', len(scenes), 'in', OUT)


if __name__ == '__main__':
    main()
