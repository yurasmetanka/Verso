#!/usr/bin/env python3
"""Simulator screenshots of Settings → Library → Wi-Fi transfer in every state,
in both orientations and with the left hand, and of the way in from a Home
without books.

Run cargo build first. Outputs live in gitignored screenshots/transfer/.
VERSO_SIM_TRANSFER sets each state up (see transfer/device.rs): `kindle`
shows a Kindle's address, `code=` fixes the code (`code=none`
turns the switch off), `activity`
fills the list and `phase=` shows a state without starting anything. The
ready states really serve on 127.0.0.1 (VERSO_TRANSFER_PORT, default 8080).
"""
import sim

OUT = sim.out_dir('transfer')

TRANSFER = {
    'ready': 'kindle,code=4827,activity',
    'ready-empty': 'kindle,code=4827',
    'ready-no-code': 'kindle,code=none',
    'ready-simulator': 'code=4827',
    'starting': 'phase=starting',
    'waiting': 'phase=waiting',
    'no-network': 'phase=no-network',
    'stopped-idle': 'phase=idle',
    'stopped-slept': 'phase=slept',
    'failed-wifi': 'phase=no-wifi',
    'failed-port': 'phase=port',
}

PAGE = ['--screen', 'settings/transfer', '--settle']


def main():
    books = sim.books(OUT / 'books', 'search.epub')
    empty = OUT / 'empty'
    empty.mkdir(exist_ok=True)
    scenes = [(f'portrait-{name}', 'portrait', options) for name, options in TRANSFER.items()]
    scenes += [(f'landscape-{name}', 'landscape', TRANSFER[name]) for name in ('ready', 'no-network', 'failed-port')]
    # Two at a time serve on the same port, so one after another.
    for name, orientation, options in scenes:
        capture(name, orientation, options, PAGE, books)
    capture('left-ready', 'portrait', TRANSFER['ready'], PAGE, books, {'hand': 'left'})
    capture('entry-home', 'portrait', '', ['--screen', 'books'], empty)
    print(OUT)


def capture(name, orientation, options, steps, books, settings=None):
    state = sim.state(OUT / 'state' / name, books, {'orientation': orientation, **(settings or {})})
    sim.run(OUT / (name + '.png'), steps, state, books, device='pw5', env={'VERSO_SIM_TRANSFER': options})


if __name__ == '__main__':
    main()
