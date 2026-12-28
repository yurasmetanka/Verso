#!/usr/bin/env python3
"""Messages and questions: a short message in a book, in Library and over an
open panel, one on two lines, one that is under way, one that can be stopped,
Exit (with SSH on too), a computer on the cable, a bookmark with a note,
Restart after Wi-Fi transfer, another device's place, the ways back and on, and
the end of a book. All of it for either hand, then some in landscape, on a 6"
screen, in dark mode, and after sleep.

Run cargo build first. Outputs go to gitignored screenshots/messages/, each
scene with isolated state; a name as the argument takes only the scenes whose
names have it.

    python3 scripts/capture-messages.py [name]
"""
import shutil
import sys
import time
from concurrent.futures import ThreadPoolExecutor

import sim

ONLY = sys.argv[1] if len(sys.argv) > 1 else ''
OUT = sim.out_dir('messages', clean=not ONLY)
TILES = ['ssh', 'refresh', 'screenshot', 'exit', 'settings']
TO_THE_END = ['--key', 'next'] * 60
POOL, RUNS = ThreadPoolExecutor(4), []
PHONE = {'progress': '/body[1]/DocFragment[1]/body[1]/p[5]/text()[1].6200', 'percentage': 0.78,
         'device': 'Phone', 'device_id': 'PHONE', 'age': 7200}


def books():
    folder = OUT / 'books'
    chapter = f'<p>{"The harbour lay as flat as a slate. " * 40}</p>' * 20
    text = f'<h2 id="a">The Harbour</h2>{chapter}<h2 id="b">Old Letters</h2>{chapter}'
    toc = [(1, 'The Harbour', 'a'), (1, 'Old Letters', 'b')]
    for i, title in enumerate(['Moby Dick', 'The Wind in the Willows', 'Treasure Island']):
        sim.epub(folder / f'{i} {title}.epub', title, 'A. Verso', 'Harbour', i + 1, cover=i, body=text, toc=toc)
    # No password opens it.
    (folder / 'Tax return 2025.pdf').write_text(
        '%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n'
        '3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 300 400]>>endobj\n'
        f'4 0 obj<</Filter/Standard/V 1/R 2/O<{"12" * 32}>/U<{"34" * 32}>/P -4>>endobj\n'
        f'trailer<</Root 1 0 R/Encrypt 4 0 R/ID[<{"56" * 16}><{"56" * 16}>]/Size 5>>\n%%EOF\n')
    single = OUT / 'single'
    sim.epub(single / 'Treasure Island.epub', 'Treasure Island', 'A. Verso', cover=2, body=text[:6000] + '</p>')
    # Looking through this one takes long enough to be seen.
    crowded = OUT / 'crowded'
    shutil.rmtree(crowded, ignore_errors=True)
    shutil.copytree(folder, crowded)
    for i in range(8000):
        (crowded / f'{i}.jpg').touch()
    return folder, single, crowded


def passing(png, pick, *args, **kinds):
    """`sim.run` for a message that goes by itself: leaves in `png` the frame
    `pick` chooses from all that were shown, each as (seconds up, image)."""
    frames = []
    with ThreadPoolExecutor(1) as one:
        run = one.submit(sim.run, png, *args, **kinds)
        while not run.done():
            image = png.read_bytes() if png.exists() else b''
            # Whole, and another one.
            if image.endswith(b'IEND\xaeB`\x82') and not (frames and frames[-1][1] == image):
                frames.append((time.monotonic(), image))
            time.sleep(0.002)
        run.result()
    ends = [start for start, _ in frames[1:]] + [time.monotonic()]
    png.write_bytes(pick([(end - start, image) for end, (start, image) in zip(ends, frames)])[1])


def before_last(frames):
    return frames[-2]


def longest(frames):
    return max(frames, key=lambda frame: frame[0])


def scene(name, *args, **kinds):
    if ONLY in name:
        RUNS.append(POOL.submit(capture, name, *args, **kinds))


def capture(name, script, library, hand='right', device='pw5', wide=False, settings=None, env=None, screen=None,
          before=None, pick=None):
    """`script` gets the Screen and the hand's side; `before` the state."""
    w, h, dpi = sim.DEVICES[device]
    s = sim.Screen(h, w, dpi) if wide else sim.Screen(w, h, dpi)
    settings = {'tap_zones': 'mirrored' if hand == 'left' else 'standard', 'drawer_tiles': TILES,
                'orientation': 'landscape' if wide else 'portrait', **(settings or {})}
    state = sim.state(OUT / 'state' / name, library, settings)
    if before:
        before(s, state, library)
    png, run = OUT / f'{name}.png', sim.run
    if pick:
        png.unlink(missing_ok=True)
        run = lambda png, *args, **kinds: passing(png, pick, *args, **kinds)
    run(png, script(s, hand), state, library, device=device, env=env, screen=screen)


def noted_bookmark(s, state, library):
    """A bookmark on the first page, with a note."""
    sim.run(OUT / 'state' / 'bookmark.png', [*s.open_book(), *s.tap(s.w - s.mm(4), s.mm(4)), '--settle'], state, library,
            device='pw5')
    record = next(p for p in (state / 'annotations').glob('*.json') if '"note":null' in p.read_text())
    record.write_text(record.read_text().replace('"note":null', '"note":"Compare with the letters in chapter 3."'))


def drawer(name, book=False, tiles=TILES):
    return lambda s, hand: [*(s.open_book() if book else []), *s.open_drawer(hand),
                            *s.drawer_tile(tiles, name, hand)]


def main():
    library, single, crowded = books()
    asks = {'confirm_exit': True}
    corner = lambda s: s.tap(s.w - s.mm(4), s.mm(4))
    menu = lambda s: s.tap(s.w / 2, s.h / 2)
    turn = lambda s: ['--key', 'next']
    pages = lambda s, n: turn(s) * n
    jump = lambda s, hand: [*s.open_book(), *pages(s, 5), *menu(s), *s.menu_tile('contents', side=hand),
                            *s.tap(*s.contents_row(1))]
    to_library = lambda s: s.tap(*sim.library_button_center(s.size, s.dpi))
    cell = lambda s, col: sim.grid_cell_center(s.size, s.dpi, col, 0)
    # Both are for a panel on the right, so wide in mm.
    at = lambda s, hand, xy, wide: s.tap(xy[0] - (s.w - s.mm(wide) if hand == 'left' else 0), xy[1])
    held = lambda s, hand, name: at(s, hand, sim.held_tile(s.size, s.dpi, name, sim.BOOK_ACTIONS), 31.8)
    # No book is being read, so the bar has no strip and the panel is lower.
    tile = lambda s, name: (lambda x, y: (x, y + s.mm(9.5)))(*sim.browse_tile(s.size, s.dpi, name))
    browse = lambda s, hand, name: [*s.tap(*sim.library_title_center(s.size, s.dpi)),
                                    *at(s, hand, tile(s, name), 42.3)]
    phone = lambda delay=0.0: {'koreader_progress': False, 'progress_sync': sim.kosync(PHONE, delay=delay)}
    transfer = {'VERSO_SIM_TRANSFER': 'kindle,code=4827,edited', 'VERSO_LAUNCHER_PROTOCOL': '2'}
    done = lambda s, hand: s.tap(s.w / 2, s.h - s.mm(11))

    for hand in ('right', 'left'):
        on = lambda name: f'{name}-{hand}'
        # Its tile is there only with an account.
        signed_in = {'progress_sync': sim.kosync({}, delay=4.0), 'drawer_tiles': ['sync', *TILES]}
        scene(on('01-in-a-book'), drawer('sync', book=True, tiles=['sync', *TILES]), library, hand,
              settings=signed_in)
        scene(on('02-in-library'), lambda s, hand: [
            *to_library(s), *s.long_press(*cell(s, 1)), *held(s, hand, 'Pin')], library, hand)
        scene(on('03-did-not-work'), lambda s, hand: [*to_library(s), *s.tap(*cell(s, 1)), '--settle'], library, hand)
        scene(on('04-under-way'), lambda s, hand: [*to_library(s), *browse(s, hand, 'Rescan')], crowded, hand,
              pick=before_last)
        scene(on('05-can-be-stopped'), drawer('screenshot', book=True), library, hand, pick=longest)
        scene(on('06-exit'), drawer('exit'), library, hand, settings=asks)
        scene(on('07-exit-with-ssh'), lambda s, hand: [
            *drawer('ssh')(s, hand), '--settle', *s.tap(s.w / 2, s.h * 0.95), *drawer('exit')(s, hand)],
              library, hand, settings=asks)
        scene(on('08-computer'), lambda s, hand: [*s.open_book(), '--usb'], library, hand)
        scene(on('09-bookmark'), lambda s, hand: [*s.open_book(), *corner(s)], library, hand, before=noted_bookmark)
        scene(on('10-restart'), done, library, hand, screen='transfer', env=transfer)
        scene(on('11-another-device'), lambda s, hand: [*s.open_book(), '--settle', '--settle'], library, hand,
              settings=phone())
        scene(on('12-way-back'), jump, library, hand)
        scene(on('13-way-back-and-on'), lambda s, hand: [*jump(s, hand), *['--settle'] * 4], library, hand,
              settings=phone(delay=3.0))
        scene(on('14-the-end'), lambda s, hand: [*s.open_book(), *TO_THE_END], library, hand)
        scene(on('15-the-end-alone'), lambda s, hand: [*s.open_book(), *TO_THE_END], single, hand)

    kinds = [('landscape', {'wide': True}), ('basic-167', {'device': 'basic-167'}),
             ('dark', {'settings': {'dark_mode': True}})]
    for name, kind in kinds:
        more = kind.pop('settings', {})
        scene(f'way-back-{name}', jump, library, settings=more, **kind)
        scene(f'the-end-{name}', lambda s, hand: [*s.open_book(), *TO_THE_END], library, settings=more, **kind)
        scene(f'another-device-{name}', lambda s, hand: [*s.open_book(), '--settle', '--settle'], library,
              settings={**phone(), **more}, **kind)
        scene(f'exit-{name}', lambda s, hand: [
            *drawer('ssh')(s, hand), '--settle', *s.tap(s.w * 0.1, s.h * 0.95), *drawer('exit')(s, hand)], library,
              settings={**asks, **more}, **kind)
        scene(f'computer-{name}', lambda s, hand: [*s.open_book(), '--usb'], library, settings=more, **kind)
    # A cable while a panel is open covers it, whichever side it is on.
    scene('computer-over-a-panel', lambda s, hand: [*s.open_book(), *s.open_drawer('left'), '--usb'], library)
    for run in RUNS:
        run.result()
    print(OUT)


if __name__ == '__main__':
    main()
