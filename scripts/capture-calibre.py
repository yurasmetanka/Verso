#!/usr/bin/env python3
"""Simulator screenshots of Settings → Library → calibre: before it connects,
in each state while it does, and the folder books go to.

Run cargo build first. Outputs live in gitignored screenshots/calibre/.
VERSO_SIM_CALIBRE shows a state without connecting (see screens/settings/calibre.rs):
`phase=` picks it, and `activity` fills the list with what calibre sent.
"""
from concurrent.futures import ThreadPoolExecutor

import sim

OUT = sim.out_dir('calibre')
JOBS = 4

CALIBRE = {
    'searching': 'phase=searching',
    'connecting': 'phase=connecting',
    'connected': 'phase=connected',
    'connected-activity': 'phase=connected,activity',
    'not-found': 'phase=not-found',
    'failed-wifi': 'phase=no-wifi',
    'failed-address': 'phase=address',
    'failed-connect': 'phase=connect',
    'failed-library': 'phase=library',
    'lost-activity': 'phase=lost,activity',
    'ended': 'phase=ended,activity',
    'wrong-password': 'phase=password',
    'busy': 'phase=busy',
}

PAGE = 'settings/calibre'


def main():
    books = sim.books(OUT / 'books', 'search.epub')
    scenes = [('portrait', 'portrait', '', PAGE), ('landscape', 'landscape', '', PAGE),
              ('folder', 'portrait', '', 'settings/calibre-folder')]
    scenes += [(f'portrait-{name}', 'portrait', options, PAGE) for name, options in CALIBRE.items()]
    scenes += [(f'landscape-{name}', 'landscape', CALIBRE[name], PAGE) for name in ('connected-activity', 'not-found')]
    with ThreadPoolExecutor(JOBS) as pool:
        jobs = [pool.submit(capture, *scene, books) for scene in scenes]
    for job in jobs:
        job.result()
    print(OUT)


def capture(name, orientation, options, screen, books):
    state = sim.state(OUT / 'state' / name, books, {'orientation': orientation})
    sim.run(OUT / (name + '.png'), (), state, books, device='pw5', screen=screen, env={'VERSO_SIM_CALIBRE': options})


if __name__ == '__main__':
    main()
