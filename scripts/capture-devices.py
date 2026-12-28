#!/usr/bin/env python3
"""Simulator screenshots of the main screens on every target screen size.

Run cargo build first. Outputs live in gitignored screenshots/devices/,
one folder per device and orientation, plus a contact sheet per screen
(sheet-<screen>.png, needs ImageMagick's montage). Taps are worked out from
the theme's millimetre sizes, so the same scenes play on every preset.

    python3 scripts/capture-devices.py                   # everything
    python3 scripts/capture-devices.py home menu         # some screens
    DEVICES=basic-167 python3 scripts/capture-devices.py # some devices
"""
import os
import shutil
import subprocess
import sys

import sim

OUT = sim.out_dir('devices')

# Scenes whose Wi-Fi never joins a network (VERSO_SIM_NO_NETWORK).
NO_NETWORK = {'wikipedia-connecting'}

# The Top Drawer's tiles.
DRAWER = ['wifi', 'bluetooth', 'dark_mode', 'orientation', 'refresh', 'transfer', 'tap_turns', 'settings']


def scenes(s):
    """Per screen: (books folder, settings, steps, start screen)."""
    cx, cy = s.w / 2, s.h / 2
    library = sim.tap(sim.library_button_center(s.size, s.dpi))
    search = sim.tap(sim.search_button_center(s.size, s.dpi))
    book = s.open_book()
    page2 = [*book, *s.swipe(s.w * 0.8, cy, s.w * 0.2, cy)]
    menu = [*page2, *s.tap(cx, cy)]
    # The top-right corner bookmarks the page; the menu's Bookmark tile is then black.
    bookmark = [*page2, *s.tap(s.w - s.mm(4), s.mm(4))]
    hello_x = (max(s.mm(7), (s.w - s.mm(107)) / 2) if s.w > s.h else s.mm(7)) + s.mm(8)
    # The lookup: the word's low block, and Wikipedia's tall one.
    article = lambda part: s.lookup(part, tall=True, wide=True)
    panel_swipe = (s.w - s.mm(25), s.h * 0.6, s.w - s.mm(60), s.h * 0.6)
    low_swipe = (s.w - s.mm(30), s.h * 0.7, s.w - s.mm(60), s.h * 0.7)
    beside_first = lambda x: s.tap((s.w - s.mm(69.8) if s.w > s.h else 0) + s.mm(x), s.h - s.mm(19.25))
    offline = [*s.open_drawer(), *s.drawer_tile(DRAWER, 'wifi'), *s.tap(s.w * 0.2, s.h * 0.95)]
    drag = lambda y: ['--hold-drag', f'{round(hello_x)},{s.mm(6)},{round(hello_x) + s.mm(30)},{y}']
    lookup = [*book, *s.long_press(hello_x, s.mm(6))]
    wikipedia = [*lookup, *s.lookup('wikipedia')]
    translate = [*lookup, *s.lookup('translate')]
    # Another word typed in place of the one on the page.
    other = lambda words: [*lookup, *s.lookup('title'), '--edit', 'clear', '--text', words, '--edit', 'submit']
    german = {'footer': False, 'translate_language': 'de'}
    # Translate in the panel for a passage from the first line to the one at y.
    translate_passage = lambda y: s.passage_tile('translate', s.mm(6), y, line=s.mm(6.3))
    short_passage = [*book, *drag(s.mm(6)), *translate_passage(s.mm(6))]
    # In landscape its last line ends before the panel, which so starts a line higher.
    long_passage = [*book, *drag(s.mm(45)), *translate_passage(s.mm(45 - (6.3 if s.w > s.h else 0)))]
    return {
        'home': ('all', {}, []),
        'library': ('all', {}, library),
        'keyboard': ('all', {}, [*library, *search]),
        'reader': ('one', {}, page2),
        'menu': ('one', {}, menu),
        'bookmark': ('one', {}, bookmark),
        'bookmark-menu': ('one', {}, [*bookmark, *s.tap(cx, cy)]),
        # The Notes list with the bookmark: it has to fit 6" screens too.
        'notes': ('one', {}, [*bookmark, *s.tap(cx, cy), *s.menu_tile('notes')]),
        'text': ('one', {}, [*menu, *s.menu_tile('text')]),
        'layout': ('one', {}, [*menu, *s.menu_tile('layout')]),
        'drawer': ('one', {}, [*page2, *s.open_drawer()]),
        # "Hello" starts the first line; landscape pages centre a line of
        # about 107 mm.
        'dictionary': ('one', {'footer': False}, lookup),
        'wikipedia': ('one', {'footer': False}, wikipedia),
        'wikipedia-end': ('one', {'footer': False}, [*wikipedia, *s.swipe(*panel_swipe) * 9]),
        'wikipedia-matches': ('one', {'footer': False}, [*wikipedia, *beside_first(35)]),
        'wikipedia-languages': ('one', {'footer': False}, [*wikipedia, *article('first')]),
        'wikipedia-list': ('one', {'footer': False}, [*other('mercury'), *s.lookup('wikipedia')]),
        'wikipedia-miss': ('one', {'footer': False}, [*other('nothing'), *s.lookup('wikipedia')]),
        # With Automatic Wi-Fi off, the tile turns Wi-Fi off; in Auto, a lookup turns it on.
        'wikipedia-offline': ('one', {'footer': False, 'wifi_auto': False}, [*book, *offline, *wikipedia[len(book):]]),
        'wikipedia-connecting': ('one', {'footer': False}, wikipedia),
        'wikipedia-closed': ('one', {'footer': False}, [*wikipedia, *s.lookup('close')]),
        'lookup-page': ('one', {'footer': False}, book),
        'translate-first': ('one', {'footer': False}, translate),
        'translate-chosen': ('one', {'footer': False}, [*translate, *s.lookup('row')]),
        'translate': ('one', german, translate),
        'dictionary-tall': ('one', {'footer': False, 'lookup_tall': True}, lookup),
        'translate-short': ('one', german, short_passage),
        'translate-passage': ('one', german, long_passage),
        'translate-passage-end': ('one', german, [*long_passage, *s.swipe(*low_swipe) * 9]),
        'translate-sources': ('one', german, [*translate, *s.lookup('first')]),
        'translate-targets': ('one', german, [*translate, *beside_first(42)]),
        'translate-same': ('one', {**german, 'translate_language': 'en'}, translate),
        'translate-error': ('one', german, [*other('busy'), *s.lookup('translate')]),
        'translate-retried': ('one', german, [*other('flaky'), *s.lookup('translate'), *s.lookup('first')]),
        'translate-closed': ('one', german, [*long_passage, *s.lookup('close')]),
        'passage': ('one', {'footer': False}, [*book, *drag(s.mm(6))]),
        'passage-long': ('one', {'footer': False}, [*book, *drag(s.mm(45))]),
        'settings': ('all', {}, [], 'settings'),
        'settings-screen': ('all', {}, [], 'settings/screen'),
    }


def main():
    only = set(sys.argv[1:])
    devices = os.environ.get('DEVICES', ','.join(sim.DEVICES)).split(',')
    books = {'all': sim.books(OUT / 'books', *(p.name for p in sim.FIXTURES.glob('*.epub'))),
             'one': sim.books(OUT / 'book', 'selection.epub')}
    dictionaries = OUT / 'dictionaries'
    shutil.rmtree(dictionaries, ignore_errors=True)
    # A small original dictionary with the selection fixture's words.
    sim.dictionary(dictionaries, 'Device fixture', [
        (w, f'<ar><k>{w}</k><def>An original test definition of <kref>{w}</kref>, long enough to wrap onto '
            'a second line on every screen size.</def><def>A second meaning, for the card height.</def></ar>')
        for w in ['Hello', 'selection', 'foundation', 'typography', 'book', 'text']])
    made = {}
    online = {'VERSO_WIKIPEDIA_URL': sim.wikipedia(), 'VERSO_TRANSLATE_URL': sim.translator()}
    for device, orientation, s in sim.device_screens(devices):
        for name, (folder, settings, steps, *screen) in scenes(s).items():
            if only and name not in only:
                continue
            out = OUT / f'{device}-{orientation}' / f'{name}.png'
            out.parent.mkdir(parents=True, exist_ok=True)
            data = sim.state(OUT / 'state' / out.parent.name / out.stem, books[folder],
                             {'orientation': orientation, 'drawer_tiles': DRAWER, **settings},
                             {'dictionary-folders.json': {'version': 1, 'folders': []}})
            shutil.copytree(dictionaries / 'dictionaries', data / 'dictionaries')
            env = {**online, **({'VERSO_SIM_NO_NETWORK': '1'} if name in NO_NETWORK else {})}
            sim.run(out, steps, data, books[folder], device=device, screen=screen[0] if screen else None, env=env)
            made.setdefault(name, []).append(out)
    # Closing the card puts back the page exactly.
    for name in ['wikipedia-closed', 'translate-closed']:
        for closed, page in zip(made.get(name, []), made.get('lookup-page', [])):
            assert closed.read_bytes() == page.read_bytes(), f'{closed} differs from {page}'
    if shutil.which('montage'):
        for name, files in made.items():
            subprocess.run(['montage', *map(str, files), '-geometry', '+8+8', '-tile', 'x2', '-resize', 'x700',
                            '-background', '#777', str(OUT / f'sheet-{name}.png')], check=True)
    print(OUT)


if __name__ == '__main__':
    main()
