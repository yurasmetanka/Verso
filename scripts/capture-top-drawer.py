#!/usr/bin/env python3
"""Simulator screenshots of the Top Drawer, the Reader Menu and its panels.

Run cargo build first. Outputs live in gitignored screenshots/top-drawer/.
Touches come from the shared layout helpers in sim.py, for the 1272 x 1696
simulator screen, other Kindles and a 600 x 800, 167 dpi small screen. The
simulator reports an 82% battery; its Wi-Fi starts on (Auto: on until the grace
ends), Bluetooth and SSH off, and its switches finish at once, so a tile that is
switching is covered by unit tests, not here.
"""
import sim

OUT = sim.out_dir('top-drawer')

# Two columns: eight tiles, and seven, whose last one is wide.
EIGHT = ['wifi', 'bluetooth', 'dark_mode', 'orientation', 'refresh', 'transfer', 'tap_turns', 'settings']
SEVEN = [t for t in EIGHT if t != 'tap_turns']
# Three columns: what a new install has, and the most there can be.
NINE = [*EIGHT[:-1], 'exit', 'settings']
TWELVE = ['wifi', 'bluetooth', 'ssh', 'dark_mode', 'orientation', 'refresh', 'transfer', 'sleep', 'exit', 'report',
          'system_info', 'settings']
COUNTS = {1: ['settings'], 7: SEVEN, 8: EIGHT, 9: NINE, 12: TWELVE}

LAND = {'orientation': 'landscape'}
DARK = {'dark_mode': True}
# A login for the Sync tile. Nothing is pending and no book is open, so its
# tap answers Synced without a request.
SYNC = {'progress_sync': {'on': True, 'check': 'manual', 'send': 'manual', 'preset': 'other',
                          'address': 'http://127.0.0.1:9', 'username': 'reader',
                          'key': '5f4dcc3b5aa765d61d8327deb882cf99'}}
# About's readings fixed, as in capture-settings-pages.py, so the page it opens
# looks the same on any machine.
SYSINFO = {'VERSO_SIM_SYSINFO': 'mem_total=254828;mem_available=68920;mem_estimated=1;rss=22052;'
                                'uptime=147657;firmware=5.12.2.2 (379151 038);'
                                'storage_free=1932735283;storage_total=3435973836;'
                                'cpu_system=8;cpu_verso=3;load=0.24 1.04 0.92'}

P, L = sim.Screen(1272, 1696, 300), sim.Screen(1696, 1272, 300)
SMALL, SMALL_WIDE = sim.Screen(600, 800, 167), sim.Screen(800, 600, 167)
SMALL_ENV = {'VERSO_SIM_SIZE': '600x800', 'VERSO_SIM_DPI': '167'}
COLORSOFT = sim.Screen(1264, 1680, 300)


def with_tile(tile):
    """Eight tiles with `tile` instead of Tap turns."""
    return [tile if t == 'tap_turns' else t for t in EIGHT]


def book(screen):
    """A book, one page in."""
    y = screen.h * 0.5
    return [*screen.open_book(), *screen.swipe(screen.w * 0.8, y, screen.w * 0.25, y)]


def main():
    books = sim.books(OUT / 'books', 'search.epub')
    states = {}

    def shot(name, tiles, steps, settings=None, env=None, device=None):
        state = sim.state(OUT / 'state' / name, books, {'drawer_tiles': tiles, **(settings or {})})
        states[name] = sim.run(OUT / (name + '.png'), steps, state, books, device=device, env=env)

    def press(name, tile, tiles=EIGHT, before=None, **options):
        """The open drawer after a tap on `tile`."""
        shot(name, tiles, [*(before or []), *P.open_drawer(), *P.drawer_tile(tiles, tile)], **options)

    # Every number of tiles, on both sides, upright and turned.
    for count, tiles in COUNTS.items():
        for side in ('right', 'left'):
            shot(f'portrait-{count}-{side}', tiles, [*book(P), *P.open_drawer(side)])
            shot(f'landscape-{count}-{side}', tiles, [*book(L), *L.open_drawer(side)], LAND)
    shot('portrait-home', EIGHT, P.open_drawer())
    library = sim.tap(sim.library_button_center(P.size, P.dpi))
    shot('portrait-library', EIGHT, [*library, *P.open_drawer()])
    shot('portrait-reader-closed', EIGHT, [*book(P), *P.open_drawer(), *P.tap(P.w * 0.2, P.h * 0.8)])

    # The tiles' states.
    press('wifi-off', 'wifi', settings={'wifi_auto': False})
    press('wifi-held-on', 'wifi')
    press('bluetooth-on', 'bluetooth')
    press('ssh-on', 'ssh', with_tile('ssh'))
    press('dark-switched', 'dark_mode', before=book(P))
    press('tap-turns-off', 'tap_turns', before=book(P))
    press('transfer', 'transfer', before=book(P))
    press('settings', 'settings', before=book(P))
    shot('settings-back', EIGHT,
         [*book(P), *P.open_drawer(), *P.drawer_tile(EIGHT, 'settings'), *P.tap(P.mm(6.8), P.mm(6.5))])
    press('about', 'system_info', with_tile('system_info'), before=book(P), env=SYSINFO)
    press('sync', 'sync', with_tile('sync'), settings=SYNC)
    # The headless run waits out the 3-second countdown (App::busy), so the
    # shot is really taken and saved.
    press('screenshot', 'screenshot', with_tile('screenshot'))
    press('page-animation-on', 'page_animation', with_tile('page_animation'), device='pw6')
    press('swipe-flashes-on', 'swipe_flashes', with_tile('swipe_flashes'), device='pw6')
    press('deep-blacks', 'deep_blacks', with_tile('deep_blacks'), device='pw6')
    oasis = sim.Screen(1264, 1680, 300)
    swap = with_tile('swap_page_buttons')
    shot('swap-buttons-on', swap, [*oasis.open_drawer(), *oasis.drawer_tile(swap, 'swap_page_buttons')],
         device='oasis3')

    # Auto under the sun, on the Colorsoft: it has the light sensor. Turning it
    # on moves nothing.
    auto = [*book(COLORSOFT), *COLORSOFT.open_drawer()]
    shot('auto-off', EIGHT, auto, device='colorsoft')
    shot('auto-on', EIGHT, [*auto, *COLORSOFT.drawer_auto(EIGHT)], device='colorsoft')

    # The rotation panel's arrows turn the screen in place: the book and the
    # Library folder come back.
    turn = [*P.open_drawer(), *P.drawer_tile(EIGHT, 'orientation'), *P.drawer_side(EIGHT, 'left_up')]
    turn_back = [*L.open_drawer(), *L.drawer_tile(EIGHT, 'orientation'), *L.drawer_side(EIGHT, 'portrait')]
    shot('reader-turned', EIGHT, [*book(P), *turn])
    shot('reader-turned-back', EIGHT, [*book(P), *turn, *turn_back])
    shot('library-turned', EIGHT, [*library, *turn])

    # Dark mode.
    shot('dark-portrait', EIGHT, [*book(P), *P.open_drawer()], DARK)
    shot('dark-landscape', EIGHT, [*book(L), *L.open_drawer()], {**DARK, **LAND})

    # A 6" screen: the rows get lower in landscape.
    for count in (8, 12):
        shot(f'small-{count}', COUNTS[count], [*book(SMALL), *SMALL.open_drawer()], env=SMALL_ENV)
        shot(f'small-landscape-{count}', COUNTS[count], [*book(SMALL_WIDE), *SMALL_WIDE.open_drawer()], LAND,
             env=SMALL_ENV)

    # The Reader Menu and its Text and Layout panels.
    for name, screen, settings in (('portrait', P, {}), ('landscape', L, LAND)):
        menu = [*book(screen), *screen.tap(screen.w / 2, screen.h / 2)]
        shot(f'{name}-menu', EIGHT, menu, settings)
        shot(f'{name}-text', EIGHT, [*menu, *screen.menu_tile('text')], settings)
        shot(f'{name}-layout', EIGHT, [*menu, *screen.menu_tile('layout')], settings)
    menu = [*book(P), *P.tap(P.w / 2, P.h / 2)]
    shot('portrait-menu-battery', EIGHT, [*menu, *P.menu_battery()])
    shot('portrait-menu-search', EIGHT, [*menu, *P.menu_tile('search')])
    shot('portrait-text-fonts', EIGHT, [*menu, *P.menu_tile('text'), *P.text_panel('font')])
    # A tap on the page, beside the panel.
    shot('portrait-layout-closed', EIGHT, [*menu, *P.menu_tile('layout'), *P.tap(300, 848)])
    check(states)
    print(OUT)


def check(states):
    """What the drawer saved, beyond what the pictures show."""
    def settings(name):
        return sim.read_json(states[name] / 'settings.json')
    assert settings('reader-turned')['orientation'] == 'landscape'
    assert settings('reader-turned-back').get('orientation', 'portrait') == 'portrait'
    assert settings('library-turned')['orientation'] == 'landscape'
    assert settings('dark-switched')['dark_mode'] is True
    assert settings('page-animation-on')['page_animation'] is True
    assert settings('swap-buttons-on')['swap_page_buttons'] is True
    assert settings('tap-turns-off')['tap_turns'] is False
    assert settings('auto-on')['auto_brightness'] is True
    taken = list((states['screenshot'] / 'screenshots').glob('*.png'))
    assert len(taken) == 1, taken


if __name__ == '__main__':
    main()
