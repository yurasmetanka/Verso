#!/usr/bin/env python3
"""Simulator screenshots of Get dictionaries on pw5, for a library of English
and Ukrainian books: the page, the panel of a pack to get, two on their way, an
installed one, and a search. Then its other states: the panel with the left
hand and sideways, an update, a large pack, an error, one that needs a newer
Verso, a search that finds nothing, and the saved list offline. Lookup cards on
pw6: Arabic, Japanese and a German compound split into its parts.

A local server offers the packs of dist/dictionaries/packs.toml in a catalog
signed with a throwaway key (VERSO_DICTIONARY_URL, trusted through
VERSO_DICTIONARY_KEY). Each scene first opens the library once so the books
are indexed. Run cargo build first; needs minisign. Outputs live in
gitignored screenshots/get-dictionaries/.
"""
import shutil
from concurrent.futures import ThreadPoolExecutor

import sim

OUT = sim.out_dir('get-dictionaries', clean=True)
JOBS = 4
SCREEN = sim.Screen(*sim.DEVICES['pw5'])
DEVICE = 'pw6'
W, H, DPI = sim.DEVICES[DEVICE]
SIZES = {'en-wiktionary': 150_000_000, 'en-wordnet': 14_000_000, 'en-moby-thesaurus': 10_000_000,
         'uk-en-wiktionary': 12_000_000, 'de-en-wiktionary': 20_000_000, 'de-wiktionary': 64_000_000}
# Rows under the first heading.
WIKTIONARY, WORDNET, UKRAINIAN = 0, 2, 5
TOP, HEADING, ROW = 164, 64, 132
FIND = SCREEN.tap(SCREEN.w - 104, 104)


def mm(v):
    return sim.mm(v, DPI)


def row(k):
    return SCREEN.tap(400, TOP + HEADING + ROW * k + ROW // 2)


def tile(heights=(10.5,), side='right'):
    """The first tile of a pack's panel, over those of the other `heights`."""
    return SCREEN.panel_tile(49.1, heights, side=side)


def scene(name, steps=(), installed=(), old=(), newer=(), settings=None, part=0.62, offline=False, stall='en-wordnet'):
    """Get dictionaries with the packs `installed`, those in `old` in an older
    version; `newer` need a newer Verso. The download of `stall` stops at
    `part` of it. `offline`: only the saved list is there."""
    folder = OUT / 'state' / name
    shutil.rmtree(folder, ignore_errors=True)
    catalog, key = sim.dictionary_catalog(folder / 'server', SIZES, newer=newer)
    library = folder / 'books'
    for language, count in (('en', 2), ('uk', 1)):
        for n in range(count):
            sim.epub(library / f'{language}-{n}.epub', f'A {language} book {n + 1}', language=language)
    data = sim.state(folder / 'data', library, settings,
                     {'dictionary-folders.json': {'version': 1, 'folders': []}})
    downloads = data.parent / 'dictionaries'
    downloads.mkdir()
    packs = {p['id']: p for p in catalog['packs']}
    records, order = [], []
    for pack_id in installed:
        pack = dict(packs[pack_id], **({'version': 'older'} if pack_id in old else {}))
        records.append(pack)
        sim.dictionary(data, pack_id, [('hello', '<k>hello</k> a greeting')])
        (data / 'dictionaries' / pack_id).rename(downloads / pack_id)
        order.append({'id': str(downloads / pack_id / 'test.ifo'), 'disabled': False})
        sim.write_json(downloads / pack_id / 'pack.json', {'id': pack_id, 'version': pack['version']})
    sim.write_json(downloads / 'installed.json', {'format': 1, 'packs': records})
    sim.write_json(data / 'dictionaries.json', {'sets': [
        {'id': 'default', 'name': 'Default', 'languages': [], 'dictionaries': order}]})
    url = sim.serve_dictionaries(folder / 'server', catalog, stall, part)
    env = {'VERSO_DICTIONARY_URL': url, 'VERSO_DICTIONARY_KEY': str(key)}
    sim.run(OUT / f'{name}-library.png', ['--settle'], data, library, device='pw5', screen='library', env=env)
    if offline:
        for file in ('catalog.json', 'catalog.json.minisig'):
            shutil.copy(folder / 'server' / file, downloads / file)
        env['VERSO_DICTIONARY_URL'] = 'http://127.0.0.1:9/catalog.json'
    sim.run(OUT / f'{name}.png', [*steps, '--settle'], data, library, device='pw5', screen='settings/get-more', env=env)


def lookup_scene(name, language, title, body, dict_name, words, press):
    """Opens a one-book library, long-presses a word, and captures the lookup card."""
    folder = OUT / 'state' / name
    shutil.rmtree(folder, ignore_errors=True)
    library = folder / 'books'
    sim.epub(library / f'{name}.epub', title, language=language, body=body)
    files = {
        'dictionaries.json': {'sets': [
            {'id': 'default', 'name': 'Default', 'languages': [],
             'dictionaries': [{'id': f'{dict_name}/test.ifo', 'disabled': False}]}]},
        'dictionary-folders.json': {'version': 1, 'folders': []},
    }
    data = sim.state(folder / 'data', library, {'footer': False}, files)
    sim.dictionary(data, dict_name, words)
    s = sim.Screen(*sim.DEVICES[DEVICE])
    steps = [*s.open_book(), *s.long_press(*press), '--settle']
    sim.run(OUT / f'{name}.png', steps, data, library, device=DEVICE, screen='home')


def mixed_library_scene():
    """Library in List view with titles across Latin, Arabic, CJK, Hebrew, Indic and Scripts pack."""
    folder = OUT / 'state' / 'mixed-library'
    shutil.rmtree(folder, ignore_errors=True)
    library = folder / 'books'
    titles = [
        ('en', 'A Map of Quiet Rivers', 'Tobias Wren'),
        ('ar', 'كتاب القراءة واللغة', 'كاتب عربي'),
        ('ja', '日本語の読書と文学', '夏目漱石'),
        ('ko', '한국어 문학과 독서', '윤동주'),
        ('zh', '中文小说与阅读', '鲁迅'),
        ('he', 'ספר קריאה ושפה', 'סופר עברי'),
        ('hi', 'हिन्दी साहित्य और भाषा', 'लेखक'),
        ('th', 'หนังสือภาษาไทย', 'นักเขียน'),
        ('hy', 'Հայերեն գրականություն', 'Հեղինակ'),
        ('ka', 'ქართული ლიტერატურა', 'ავტორი'),
    ]
    for i, (lang, title, author) in enumerate(titles):
        sim.epub(library / f'{i:02d}-{lang}.epub', title, author, language=lang)
    data = sim.state(folder / 'data', library, {'library_view': 'list'})
    steps = [*sim.tap(sim.library_button_center((W, H), DPI)), '--settle']
    sim.run(OUT / 'portrait-library-mixed-scripts.png', steps, data, library, device=DEVICE, screen='home')


def main():
    mine = ['en-wiktionary']
    both = [*mine, 'en-wordnet']
    get_two = [*row(WORDNET), *tile(), '--settle', '--settle', *row(UKRAINIAN), *tile(), '--settle']
    left = {'hand': 'left'}
    scenes = [
        ('35-get-dictionaries', dict(installed=mine)),
        ('36-one-dictionary', dict(installed=mine, steps=row(WORDNET))),
        ('37-getting-two', dict(installed=mine, steps=get_two)),
        ('38-already-installed', dict(installed=both, steps=row(WORDNET))),
        ('39-find-a-language', dict(installed=mine, steps=[*FIND, '--text', 'germ'])),
        ('left-one-dictionary', dict(installed=mine, steps=row(WORDNET), settings=left)),
        ('left-already-installed', dict(installed=both, steps=row(WORDNET), settings=left)),
        ('update', dict(installed=both, old=['en-wordnet'], steps=row(WORDNET))),
        ('large', dict(steps=row(WIKTIONARY))),
        ('stop', dict(installed=mine, steps=[*get_two, *row(WORDNET)])),
        # The archive isn't what the catalog says.
        ('failed', dict(installed=mine, stall=None, steps=[*row(WORDNET), *tile(), *['--settle'] * 4, *row(WORDNET)])),
        ('needs-newer', dict(newer=['en-wordnet'], steps=row(WORDNET))),
        ('search-put-away', dict(installed=mine, steps=[*FIND, '--text', 'english', '--edit', 'submit'])),
        ('search-nothing', dict(steps=[*FIND, '--text', 'klingon'])),
        ('offline', dict(installed=mine, offline=True)),
        ('landscape-one-dictionary', dict(installed=mine, settings={'orientation': 'landscape'}, steps=row(WORDNET))),
    ]
    with ThreadPoolExecutor(JOBS) as pool:
        jobs = [pool.submit(scene, name, **options) for name, options in scenes]
    for job in jobs:
        job.result()
    lookup_scene(
        'portrait-lookup-arabic',
        'ar',
        'كتاب القراءة',
        '<p>كتاب القراءة واللغة العربية في المكتبة.</p>',
        'Arabic-English',
        [('كتاب', '<ar><k>كتاب</k><def><i>noun</i> — كِتَاب (kitāb)\n1. book; written work, volume.\n2. letter, document.\n<ex>قرأتُ كتاباً جميلاً في المساء.</ex></def></ar>')],
        (mm(11), mm(6)),
    )
    lookup_scene(
        'portrait-lookup-japanese',
        'ja',
        '日本語の読書',
        '<p>辞書 読書 日本語 文学</p>',
        'Japanese-English',
        [('辞書', '<ar><k>辞書</k><def><i>noun</i> — じしょ (jisho)\n1. dictionary; lexicon.\n2. reference book listing words and their meanings.\n<ex>日本語の辞書で言葉の意味を調べる。</ex></def></ar>')],
        (mm(11), mm(6)),
    )
    lookup_scene(
        'portrait-lookup-german-compound',
        'de',
        'Ein deutsches Buch',
        '<p>Lebensversicherung ist teuer.</p>',
        'German-English',
        [('Leben', '<ar><k>Leben</k><def><i>noun, neuter</i>\n1. life.\n2. living, existence.</def></ar>'),
         ('Versicherung', '<ar><k>Versicherung</k><def><i>noun, feminine</i> (plural Versicherungen)\n'
          '1. insurance.\n2. assurance, affirmation.</def></ar>')],
        (mm(11), mm(6)),
    )
    mixed_library_scene()
    for extra in OUT.glob('*-library.png'):
        extra.unlink()
    print(OUT)


if __name__ == '__main__':
    main()
