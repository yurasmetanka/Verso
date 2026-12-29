#!/usr/bin/env python3
"""What Verso tells by itself, as rows on Home and what a tap on them opens,
and the panel for work that takes a while: bringing over from KOReader, an
update that downloads, stops, or can't, and a move that stopped halfway.
Upright for the right hand; some for the left hand, in landscape, on a 6"
screen and in dark mode.

Run cargo build first; needs minisign. Outputs go to gitignored
screenshots/news/, each scene with isolated state; a name as the argument takes
only the scenes whose names have it.

    python3 scripts/capture-news.py [name]
"""
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time

import sim

ONLY = sys.argv[1] if len(sys.argv) > 1 else ''
OUT = sim.out_dir('news', clean=not ONLY)
RELEASE = sim.ROOT / 'target/debug/verso-release'
APP_VERSION = re.search(r'^version = "(.+)"', (sim.ROOT / 'Cargo.toml').read_text(), re.M).group(1)
NEW = '{}.{}.{}'.format(*(lambda a, b, c: (a, b, c + 1))(*map(int, APP_VERSION.split('.'))))
TITLES = ['Moby Dick', 'The Wind in the Willows', 'Treasure Island', 'Emma', 'Dracula', 'Middlemarch']
NOTES = '- Panels instead of pages for text and layout\n- A top drawer you can fill yourself\n- Faster page turns\n'
POOL, RUNS = ThreadPoolExecutor(3), []


def books(folder, titles=TITLES):
    for i, title in enumerate(titles):
        sim.epub(folder / f'{i} {title}.epub', title, 'A. Verso', cover=i)
    return folder


def koreader(folder):
    """Four books with a newer place, one of them finished, and two highlights
    and two notes in another."""
    marks = ''.join(
        f'[{i}] = {{ ["drawer"] = "lighten", ["pos0"] = "/body/DocFragment[1]/body/p[1]/text().{i}",'
        f' ["pos1"] = "/body/DocFragment[1]/body/p[1]/text().{i + 9}", ["text"] = "A line {i}"'
        f'{", " + chr(91) + chr(34) + "note" + chr(34) + chr(93) + " = " + chr(34) + "Again" + chr(34) if i > 2 else ""} }},'
        for i in range(1, 5))
    for i, book in enumerate(sorted(folder.glob('*.epub'))[:4]):
        path = book.with_suffix('.sdr') / 'metadata.epub.lua'
        path.parent.mkdir()
        path.write_text('return {\n["last_xpointer"] = "/body/DocFragment[1]/body/p[1]/text().0",\n'
                        f'["percent_finished"] = {1.0 if i == 1 else 0.4},\n'
                        f'["summary"] = {{ ["status"] = "{"complete" if i == 1 else "reading"}" }},\n'
                        f'{"[" + chr(34) + "annotations" + chr(34) + "] = {" + marks + "}," if i == 0 else ""}\n}}\n')


def crashed(device):
    path = device / 'verso/reports/crash-20261222-214700.txt'
    path.parent.mkdir(parents=True)
    path.write_text('Verso crashed\n')


def went_back(device):
    log = ['[2026-12-22T21:47:00.000Z INFO verso] screen: PaperWhite 5 1236x1648 @ 300 dpi, Portrait',
           "thread 'main' (812) panicked at crates/verso/src/store.rs:1021:9:", 'settings.json: expected a number']
    sim.write_json(device / 'verso/update/rollback.json', {
        'format': 1, 'from': NEW, 'to': APP_VERSION, 'reason': 'exit', 'status': 101, 'log': log})


def updated(device):
    (device / 'verso/update/seen-version').write_text('0.6.6\n')


def ready(device):
    sim.write_json(device / 'verso/update/state.json', {'releases_of': 'yurasmetanka/Verso', 'available': {
        'version': NEW, 'released': '2026-12-20', 'notes': NOTES, 'components': ['app'], 'download': 8_400_000,
        'unpacked': 12_000_000}})


def everything(device):
    for news in (crashed, went_back, updated, ready):
        news(device)


def passing(png, *args, **kinds):
    """`sim.run` for work that doesn't wait: leaves in `png` the frame that
    `pick` takes from all that were shown."""
    pick = kinds.pop('pick')
    frames = []
    with ThreadPoolExecutor(1) as one:
        run = one.submit(sim.run, png, *args, **kinds)
        while not run.done():
            image = png.read_bytes() if png.exists() else b''
            # Whole, and another one.
            if image.endswith(b'IEND\xaeB`\x82') and not (frames and frames[-1] == image):
                frames.append(image)
            time.sleep(0.002)
        run.result()
    png.write_bytes(pick(frames))


def release(folder):
    """A signed release of `NEW`: its folder, and the key it is trusted by."""
    shutil.rmtree(folder, ignore_errors=True)
    app, out, keys = folder / 'stage/app', folder / 'release', folder / 'keys'
    app.mkdir(parents=True), keys.mkdir()
    (app / 'verso').write_bytes(__import__('random').Random(7).randbytes(8_390_000))
    sim.write_json(folder / 'components.json', [
        {'id': 'app', 'install': 'verso', 'required': True, 'description': 'Verso'}])
    (folder / 'notes.txt').write_text(NOTES)
    quiet = {'check': True, 'stdout': subprocess.DEVNULL}
    subprocess.run([RELEASE, 'pack', '--components', folder / 'components.json', '--stage', folder / 'stage',
                    '--out', out, '--version', NEW, '--released', '2026-12-20', '--notes', folder / 'notes.txt'], **quiet)
    subprocess.run(['minisign', '-G', '-W', '-f', '-p', keys / 'k.pub', '-s', keys / 'k.key'], **quiet)
    subprocess.run(['minisign', '-S', '-s', keys / 'k.key', '-m', out / 'latest.json', '-t', f'verso {NEW}'], **quiet)
    return out, keys / 'k.pub'


def serve(folder, cut=None, slow=0.0):
    """Serves `folder`; an archive slowly, or only the first `cut` of it."""
    class Handler(SimpleHTTPRequestHandler):
        def copyfile(self, source, outputfile):
            data = source.read()
            if not self.path.endswith('.tar.gz'):
                return outputfile.write(data)
            for at in range(0, int(len(data) * (cut or 1)), 200_000):
                outputfile.write(data[at:min(at + 200_000, int(len(data) * (cut or 1)))])
                time.sleep(slow)

        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(('127.0.0.1', 0), partial(Handler, directory=str(folder)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f'http://127.0.0.1:{server.server_port}/'


def scene(name, *args, **kinds):
    if ONLY in name:
        RUNS.append(POOL.submit(capture, name, *args, **kinds))


def capture(name, script, news=None, titles=TITLES, hand='right', device='pw5', wide=False, settings=None, env=None,
            screen='home', run=sim.run, before=None, prepare=None, files=None, codes=(0,)):
    """`script` gets the Screen and the hand. `news` fills the storage of the
    device; `prepare` the books' folder, and `before` it once it is scanned."""
    w, h, dpi = sim.DEVICES[device]
    s = sim.Screen(h, w, dpi) if wide else sim.Screen(w, h, dpi)
    folder = OUT / 'state' / name
    shutil.rmtree(folder, ignore_errors=True)
    # Not every shared folder of a container keeps to `chmod`.
    library = Path(tempfile.mkdtemp()) if before else folder / 'library'
    library.mkdir(parents=True, exist_ok=True)
    books(library, titles)
    if prepare:
        prepare(library)
    data = sim.state(folder / 'data', library, {
        'tap_zones': 'mirrored' if hand == 'left' else 'standard', 'orientation': 'landscape' if wide else 'portrait',
        **(settings or {})}, files)
    root = folder / 'device'
    (root / 'verso/update').mkdir(parents=True)
    sim.write_json(root / 'verso/installed.json', {'format': 1, 'version': APP_VERSION, 'components': []})
    (root / 'verso/update/seen-version').write_text(APP_VERSION)
    env = {'VERSO_STORAGE_ROOT': str(root), 'VERSO_LAUNCHER_PROTOCOL': '1', 'VERSO_UPDATE_URL': 'http://127.0.0.1:9/',
           **(env or {})}
    if titles or prepare:
        sim.run(folder / 'scan.png', [], data, library, device=device, env=env)
        by_name = {b['path'].rsplit('/', 1)[1]: b['id'] for b in sim.read_json(data / 'library.json')['books']}
        for i, book in enumerate(sorted(by_name)[:5]):
            (data / 'books').mkdir(exist_ok=True)
            sim.write_json(data / 'books' / f'{by_name[book]}.json', {
                'last_opened': 100 - i, 'position': 'fixture-anchor', 'progress': [3400, 7100, 1200, 5600, 900][i]})
        (data / 'home.json').unlink(missing_ok=True)
        sim.run(folder / 'warm.png', [], data, library, device=device, env=env)
    if news:
        news(root)
    if before:
        before(library)
    try:
        run(OUT / f'{name}.png', script(s, hand), data, library, device=device, env=env, screen=screen, codes=codes)
    finally:
        if before:
            subprocess.run(['chmod', '-R', 'u+w', library], check=True)
            shutil.rmtree(library)


def row(s, at=3):
    """Home's row of news, after the books."""
    return s.tap(*sim.home_row_center(s.size, s.dpi, at))


def bring(s):
    """From KOReader, on the Sync page. Its group is the second column's."""
    wide = len(sim.list_columns(s.size, s.dpi)) > 1
    above = ('heading',) if wide else ('heading', 'row', 'note', 'heading')
    return s.tap(*sim.settings_row(s.size, s.dpi, above, noted=True, column=int(wide)))


def main():
    nothing = lambda s, hand: []
    tap_row = lambda s, hand: row(s)
    scene('16-update-ready', nothing, ready)
    scene('17-after-an-update', nothing, updated)
    scene('18-whats-new', tap_row, updated)
    scene('19-after-a-crash', nothing, crashed)
    scene('20-after-a-crash-tapped', tap_row, crashed)
    scene('21-back-to-the-older-version', tap_row, went_back)
    scene('21-details', lambda s, hand: [*row(s), *s.question_answer(0, width=46.1, bar=sim.NAV_BAR_MM)], went_back)
    untested = {'VERSO_SIM_UNTESTED': '1'}
    scene('untested', tap_row, env=untested)
    scene('updates-page', tap_row, ready)
    ask = lambda s, hand: ['--settle', *s.tap(*sim.update_button(s.size, s.dpi, 3)), '--settle']
    for name, kinds in [('', {}), ('-left', {'hand': 'left'}), ('-landscape', {'wide': True})]:
        scene(f'update-question{name}', ask, ready, screen='settings/updates', **kinds)
    scene('no-books', nothing, everything, titles=[])
    scene('one-book', nothing, everything, titles=TITLES[:1])

    found = lambda s, hand: [*bring(s), '--settle']
    write = lambda s, hand: [*found(s, hand), *s.question_answer(0, width=55.9, side=hand, bar=sim.NAV_BAR_MM)]
    many = [f'Book {i:03}' for i in range(4)]
    scene('22-bring-over', found, screen='settings/sync', prepare=koreader)
    scene('23-while-it-works', write, screen='settings/sync', prepare=koreader, titles=many,
          run=partial(passing, pick=lambda frames: frames[-3]))
    scene('nothing-found', found, screen='settings/sync')

    if ONLY in '24-getting-an-update 25-the-download-stopped':
        out, key = release(OUT / 'state/release')
        # Update on the page, then Update in the question.
        update = lambda s, hand: ['--settle', *s.tap(*sim.update_button(s.size, s.dpi, 3)), '--settle',
                                  *s.question_answer(0, side=hand, bar=sim.NAV_BAR_MM)]
        to = lambda **kinds: {'VERSO_UPDATE_URL': serve(out, **kinds), 'VERSO_UPDATE_KEY': str(key)}
        scene('24-getting-an-update', update, screen='settings/updates', env=to(slow=0.1), codes=(85,),
              run=partial(passing, pick=lambda frames: frames[len(frames) * 3 // 5]))
        scene('25-the-download-stopped', lambda s, hand: [*update(s, hand), '--settle'], screen='settings/updates',
              env=to(cut=0.5))

    # Three books, each in its folder. The second one's lets nothing out.
    def shut(library):
        for i, title in enumerate(['A Modest Proposal', 'Moby Dick', 'Treasure Island']):
            sim.epub(library / f'{i} shelf' / f'{title}.epub', title, 'A. Verso', cover=i)
        (library / 'Sea').mkdir()

    def halfway(s, hand):
        cell = lambda col: sim.grid_cell_center(s.size, s.dpi, col, 0)
        opened = ('Details', 'Finished', 'Gave up', *sim.BOOK_ACTIONS[2:])
        act = lambda name, names: s.tap(*sim.action_button(s.size, s.dpi, name, names))
        return [*s.tap(*sim.library_button_center(s.size, s.dpi)), *s.long_press(*cell(0)),
                *s.tap(*sim.held_tile(s.size, s.dpi, 'Select', opened)), *s.tap(*cell(1)), *s.tap(*cell(2)),
                *act('Move', sim.SELECT_ACTIONS), *s.tap(*sim.move_row(s.size, s.dpi, 4)),
                *act('Move here', sim.MOVE_ACTIONS), '--settle']

    scene('26-stopped-halfway', halfway, titles=[], prepare=shut,
          files={'library-navigation.json': {'browse': 'books'}}, settings={'library_sort': 'title'},
          before=lambda library: (library / '1 shelf').chmod(0o555))

    for kind, kinds in [('left', {'hand': 'left'}), ('landscape', {'wide': True}), ('basic-167', {'device': 'basic-167'}),
                        ('dark', {'settings': {'dark_mode': True}})]:
        # The last row: the third beside the large book on a wide screen.
        at = {'basic-167': 2, 'landscape': 4}.get(kind, 3)
        for name, news in [('crash', crashed), ('back', went_back)]:
            scene(f'{name}-{kind}-row', nothing, news, **kinds)
            scene(f'{name}-{kind}', lambda s, hand, at=at: row(s, at), news, **kinds)
        scene(f'whats-new-{kind}', lambda s, hand, at=at: row(s, at), updated, **kinds)
        scene(f'bring-over-{kind}', found, screen='settings/sync', prepare=koreader, **kinds)
    for run in RUNS:
        run.result()
    print(OUT)


if __name__ == '__main__':
    main()
