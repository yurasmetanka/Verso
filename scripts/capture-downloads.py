#!/usr/bin/env python3
"""Simulator screenshots of Settings → General → Updates with a newer release out
and with none (0.6.7 to go back to), and of its Downloads: the list with one module installed and the
others available, the question before a font pack is installed, and "Update Verso first"
while a newer release is out. Then the hints that lead
to a download, with the packs on offer: the font list's "More fonts…" row
(open the book, Text → Font, back around to the last page), Settings →
Reading → Dictionaries with a Russian set and the "Russian word forms" row offering
its download, and the lookup card under a Russian word no dictionary knows,
with its "Download" button.

Run cargo build first (it builds verso-release too); needs minisign. Each
scene packs a small release with `verso-release`, signs it with a throwaway
key, serves it locally (VERSO_UPDATE_URL, trusted through VERSO_UPDATE_KEY)
and records the app (and, for the Downloads scenes, Russian word forms) as
installed. The hint scenes pretend to run under the launcher
(VERSO_LAUNCHER_PROTOCOL=1), which offers what isn't installed. Outputs
live in gitignored screenshots/downloads/.
"""
import functools
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import shutil
import subprocess
import threading

import sim

OUT = sim.out_dir('downloads', clean=True)
RELEASE = sim.ROOT / 'target/debug/verso-release'
APP_VERSION = re.search(r'^version = "(.+)"', (sim.ROOT / 'Cargo.toml').read_text(), re.M).group(1)
COMPONENTS = [
    {'id': 'app', 'install': 'verso', 'required': True, 'description': 'Verso'},
    {'id': 'wordforms-ru', 'install': 'verso/wordforms', 'required': False,
     'name': 'Russian word forms', 'description': 'Dictionary lookup of inflected words'},
    {'id': 'fonts-serif', 'install': 'verso/fonts/serif', 'required': False,
     'name': 'Serif fonts', 'description': 'Charis, Source Serif 4, EB Garamond and Libron'},
    {'id': 'fonts-sans', 'install': 'verso/fonts/sans', 'required': False,
     'name': 'Sans-serif font', 'description': 'Atkinson Hyperlegible Next'},
]
# Module sizes, in random (incompressible) bytes, for realistic download sizes.
SIZES = {'wordforms-ru': 2_800_000, 'fonts-serif': 4_800_000, 'fonts-sans': 1_500_000}


NOTES = '''## New

- Find a word anywhere in a book
- Folders keep their own order
- Dark mode for pictures

## Fixed

- Long titles no longer run into the page number
'''


def release(folder, version, app_build):
    """A signed release in folder/release; `app_build` changes the app's bytes."""
    stage, out, keys = folder / 'stage', folder / 'release', folder / 'keys'
    for c in COMPONENTS:
        (stage / c['id']).mkdir(parents=True)
    (stage / 'app/verso').write_text(f'app build {app_build}\n')
    rng = __import__('random').Random(7)
    for module, size in SIZES.items():
        (stage / module / 'data.bin').write_bytes(rng.randbytes(size))
    sim.write_json(folder / 'components.json', COMPONENTS)
    (folder / 'notes.txt').write_text(NOTES)
    subprocess.run([RELEASE, 'pack', '--components', folder / 'components.json', '--stage', stage, '--out', out,
                    '--version', version, '--released', '2026-12-01', '--notes', folder / 'notes.txt'],
                   check=True, stdout=subprocess.DEVNULL)
    keys.mkdir()
    subprocess.run(['minisign', '-G', '-W', '-f', '-p', keys / 'test.pub', '-s', keys / 'test.key'],
                   check=True, stdout=subprocess.DEVNULL)
    subprocess.run(['minisign', '-S', '-s', keys / 'test.key', '-m', out / 'latest.json', '-t', f'verso {version}'],
                   check=True, stdout=subprocess.DEVNULL)
    return out, keys / 'test.pub'


def serve(folder):
    class Quiet(SimpleHTTPRequestHandler):
        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Quiet, directory=str(folder)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f'http://127.0.0.1:{server.server_port}/'


def installed(device, manifest, ids):
    """installed.json for this build with `ids` of the device's release (`manifest`)."""
    components = [{'id': c['id'], 'hash': c['hash'], 'install': c['install'], 'files': [f['path'] for f in c['files']]}
                  for c in manifest['components'] if c['id'] in ids]
    path = device / 'verso/installed.json'
    path.parent.mkdir(parents=True, exist_ok=True)
    sim.write_json(path, {'format': 1, 'version': APP_VERSION, 'components': components})


def scene(name, version, steps=(), *, screen='settings/downloads', modules=('wordforms-ru',), library=None, settings=None,
          files=None, words=None):
    """`screen` with a release `version` served; the device has this build and
    the `modules` installed. `library` is a books folder, `files` JSON for the
    data folder, `words` a small dictionary's (headword, markup) pairs."""
    folder = OUT / 'state' / name
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    out, key = release(folder, version, 'next' if version != APP_VERSION else 'this')
    # The device runs the served release's sibling built from this build's app.
    mine = out if version == APP_VERSION else release(folder / 'mine', APP_VERSION, 'this')[0]
    data = sim.state(folder / 'data', library, settings, files)
    if words:
        sim.dictionary(data, 'Sample', words)
    device = folder / 'device'
    installed(device, json.loads((mine / 'latest.json').read_text()), ['app', *modules])
    # What the launcher keeps to go back to.
    plan = device / 'verso/update/previous/plan.txt'
    plan.parent.mkdir(parents=True)
    plan.write_text(f'verso-plan\t1\nversion\t{APP_VERSION}\nfrom\t0.6.7\n')
    # Its "Updated to" note was read, or it would take the scene's first tap.
    (device / 'verso/update/seen-version').write_text(APP_VERSION)
    env = {'VERSO_UPDATE_URL': serve(out), 'VERSO_UPDATE_KEY': str(key), 'VERSO_LAUNCHER_PROTOCOL': '1',
           'VERSO_STORAGE_ROOT': str(device)}
    if 'wordforms-ru' not in modules:
        # The simulator reads the built pack from target/; this folder has none.
        env['VERSO_WORDFORMS'] = str(folder / 'wordforms')
    sim.run(OUT / f'{name}.png', steps, data, library, device=DEVICE, screen=screen, env=env)


DEVICE = 'pw5'


def install_button(row):
    """List row `row` of Downloads (portrait, no notice above), its Install or Remove button too."""
    w, h, dpi = sim.DEVICES[DEVICE]
    return sim.tap(sim.settings_row((w, h), dpi, ('note',) * row, noted=True))


def font_list_last_page(s):
    """The reader's Text panel, its font list and the list's last page (where
    More fonts… is): the next arrow does nothing there."""
    return [*s.open_book(), *s.tap(s.w / 2, s.h / 2), *s.menu_tile('text'), *s.text_panel('font'),
            *3 * s.font_list_next()]


def main():
    # The check at start fills the page.
    check = ['--settle']
    scene('updates-ready', '99.0.0', check, screen='settings/updates', modules=('wordforms-ru', 'fonts-serif'))
    scene('updates-none', APP_VERSION, check, screen='settings/updates')
    scene('portrait-list', APP_VERSION)
    scene('portrait-install-sheet', APP_VERSION, ['--settle', *install_button(1), '--settle'])
    scene('portrait-update-first', '99.0.0')
    s = sim.Screen(*sim.DEVICES[DEVICE])
    book = sim.books(OUT / 'book', 'selection.epub')
    # Nothing but the app is installed, so both font packs are on offer.
    scene('portrait-font-list-more', APP_VERSION, font_list_last_page(s), screen='home', modules=(), library=book)
    # A set for Russian, and no Russian word forms installed.
    russian = {'dictionaries.json': {'sets': [
        {'id': 'default', 'name': 'Default', 'languages': [], 'dictionaries': []},
        {'id': 'ru', 'name': 'English and Russian', 'languages': ['en', 'ru'],
         'dictionaries': [{'id': 'Sample/test.ifo', 'disabled': False}]}]},
        'dictionary-folders.json': {'version': 1, 'folders': []}}
    scene('portrait-dictionaries-offer', APP_VERSION, s.tap(s.w / 2, s.mm(24)),
          screen='settings/dictionaries', modules=(), files=russian)
    # Holding "Привет" looks it up: the dictionary has no Russian entries.
    hello = [*s.open_book(), *s.long_press(s.mm(14), s.mm(11))]
    scene('portrait-lookup-russian-miss', APP_VERSION, hello, screen='home', modules=(), library=book,
          settings={'footer': False}, files=russian,
          words=[('hello', '<ar><k>hello</k><def>An original test definition.</def></ar>')])
    print(OUT)


if __name__ == '__main__':
    main()
