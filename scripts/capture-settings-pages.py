#!/usr/bin/env python3
"""Settings captures on pw5: the five pages and every panel over its page
(`--screen settings/<page>`) as the design draws them, with a Kindle's rows
(Amazon's books and reader); a panel of each tab with the left hand; the search,
with what it finds; a page and panels in dark mode, on a colour screen, on the
10" Scribe, whose panels keep their size, and sideways. Quick settings while a
tile is dragged and after it, with a tile picked, with 1 to 12 tiles, for both
hands and sideways.
The sync server's page with each kind of server and off; typing a value on every
page and panel that has one, a long one, one that can't be saved, for both hands
and sideways; a saved report and where to send it; and About this Kindle with
fixed readings. The pages behind Reading and Library have scripts of their own
(`capture-settings-library.py`, `-dictionaries.py`, `capture-transfer.py`,
`capture-calibre.py`).

Run `cargo build` first. Output and disposable state stay under
screenshots/settings-pages.
"""
from concurrent.futures import ThreadPoolExecutor

import sim

OUT = sim.out_dir('settings-pages', clean=True)

TWO_FOLDERS = ['/mnt/us/documents', '/mnt/us/books']
# About's readings, fixed so captures match on any machine: a 256 MB Kindle
# on a kernel with no MemAvailable (hence the `(est.)` suffix), the longest
# firmware shape a Kindle reports, and a 3.2 GB card. The value goes in
# already cleaned, so no capture exercises parse_firmware itself.
ABOUT = {'VERSO_SIM_SYSINFO': 'mem_total=254828;mem_available=68920;mem_estimated=1;rss=22052;'
                              'uptime=147657;firmware=5.12.2.2 (379151 038);'
                              'storage_free=1932735283;storage_total=3435973836;'
                              'cpu_system=8;cpu_verso=3;address=192.168.1.23'}
# Sync on, with a server over plain HTTP and a saved login.
SERVER = {'on': True, 'preset': 'book_orbit', 'address': 'http://192.168.1.20:3000', 'username': 'reader',
          'key': '5f4dcc3b5aa765d61d8327deb882cf99'}
SYNC_HTTP = {'progress_sync': SERVER}
SYNC_CROSSPOINT = {'progress_sync': {**SERVER, 'preset': 'crosspoint', 'address': ''}}
SYNC_READEST = {'progress_sync': {**SERVER, 'preset': 'readest', 'address': ''}}
SYNC_ANOTHER = {'progress_sync': {**SERVER, 'preset': 'other', 'send_highlights': {'other': True}}}
# Settings as the design has them.
DESIGN = {'page_flash': 6, 'screen_flash': 0, 'fast_page_turns': True, 'format_tags': False, 'wifi_auto': True, 'keyboard_layouts': ['en', 'uk'],
          'drawer_tiles': ['wifi', 'bluetooth', 'dark_mode', 'orientation', 'refresh', 'transfer', 'settings'],
          'amazon_books': True, 'amazon_progress': True, 'koreader_progress': False, 'series_badges': True,
          'daily_reading_goal_mins': 30, **SYNC_HTTP}
# Quick settings by its number of tiles; the design has seven.
SEVEN = ['wifi', 'dark_mode', 'tap_turns', 'refresh', 'transfer', 'exit', 'settings']
EIGHT = ['wifi', 'dark_mode', 'tap_turns', 'sleep', 'refresh', 'transfer', 'exit', 'settings']
TILES = {1: ['settings'], 7: SEVEN, 8: EIGHT, 9: ['bluetooth', *EIGHT],
         12: ['bluetooth', 'orientation', 'calibre', 'report', *EIGHT]}
# From Sleep to the place of Refresh, on pw5 with seven tiles.
SLEEP_TO_REFRESH = '468,1390,1131,290'
# A tile to pick in the block on pw5: Sleep with seven tiles, Screenshot with twelve.
IN_BLOCK = (468, 1390)

# The design's screens, by number: what is different from DESIGN.
SCREENS = {
    '01-reading': {}, '02-library': {}, '03-screen': {}, '04-sync': {}, '05-general': {},
    '06-by-tap': {}, '07-page-numbers': {'page_numbers': 'screen'}, '08-highlights': {}, '09-covers': {}, '10-home': {},
    '12-dark-mode': {'dark_mode': False}, '13-clear-the-page': {}, '14-rotation': {},
    '15-hand': {}, '16-hand': {'hand': 'left'}, '17-wifi': {}, '18-language': {}, '19-keyboard-languages': {},
    '20-interface-font': {}, '21-advanced': {}, '22-text-shaping': {},
    '37-server-settings': {}, '38-sync-server': {}, '39-sync-when': {}, '40-sync-send': SYNC_ANOTHER,
    '42-updates': {}, '44-help': {},
}
# Captures at the same time, each its own simulator and state.
JOBS = 4
LEFT = ['covers', 'highlights', 'clear-the-page', 'wifi', 'sleep-line']


CATALOG = {'id': 'home', 'name': 'Home server', 'url': 'http://192.168.1.20:8083/opds', 'username': 'reader',
           'password': 'secret', 'preset': 'calibre'}
# What opens each field on pw5: its page, and a tap upright and sideways, with
# the right hand.
FIELDS = {
    'deepl-key': ('translate', (986, 1124), (1397, 710)),
    'calibre-address': ('calibre', (200, 370), (353, 405)),
    'calibre-password': ('calibre', (200, 482), (353, 517)),
    'new-set': ('dictionary-sets', (200, 220), (353, 220)),
    'catalog-name': ('catalog', (200, 333), (353, 333)),
    'catalog-address': ('catalog', (200, 445), (353, 445)),
    'catalog-login': ('catalog', (200, 557), (353, 557)),
}
LONG = 'https://library.a-rather-long-name.example.org:8443/opds/catalogs/fiction'


def capture(name, page, device='pw6', orientation='portrait', settings=None, steps=(), env=None):
    """`page` with `settings`, then `steps`."""
    data = sim.state(OUT / 'state' / name, TWO_FOLDERS,
                     {'orientation': orientation, 'developer': True, **(settings or {})},
                     {'catalogs.json': {'version': 1, 'catalogs': [CATALOG]}})
    sim.run(OUT / f'{name}.png', steps, data, device=device, screen=f'settings/{page}', env=env)


def framed(name, page, settings=None, device='pw5', orientation='portrait', steps=(), env=None):
    """A page or panel of the frame on a Kindle."""
    capture(name, page, device, orientation, {**DESIGN, **(settings or {})}, steps,
            {'VERSO_AMAZON_CATALOG': '/none', **(env or {})})


def typing(name, field, steps=(), hand='right', orientation='portrait'):
    """`field` open over its page, then `steps`."""
    page, upright, sideways = FIELDS[field]
    x, y = upright if orientation == 'portrait' else sideways
    if hand == 'left' and page == 'translate':
        x = (1236 if orientation == 'portrait' else 1648) - x
    framed(f'typing-{name}', page, {'hand': hand, 'translate_provider': 'deepl'}, orientation=orientation,
           steps=['--settle', *sim.tap((x, y)), *steps])


if __name__ == '__main__':
    with ThreadPoolExecutor(JOBS) as pool:
        jobs = []

        def shoot(scene, *args, **options):
            jobs.append(pool.submit(scene, *args, **options))

        for name, settings in SCREENS.items():
            # The fonts register after their panel opens.
            shoot(framed, name, name[3:], settings, steps=['--settle'] if 'interface-font' in name else ())
        shoot(framed, '23-search', 'search', steps=['--text', 'flash'])
        for page in LEFT:
            shoot(framed, f'left-{page}', page, {'hand': 'left'})
        shoot(framed, 'left-sync', 'sync', {'hand': 'left'})
        for page in ('screen', 'dark-mode', 'by-tap'):
            shoot(framed, f'dark-{page}', page, {'dark_mode': True})
        shoot(framed, 'colour-highlights', 'highlights', device='colorsoft')
        for page in ('reading', 'covers', 'dark-mode'):
            shoot(framed, f'scribe-{page}', page, device='scribe')
            shoot(framed, f'landscape-{page}', page, orientation='landscape')
        shoot(framed, 'landscape-search', 'search', orientation='landscape', steps=['--text', 'flash'])
        shoot(framed, 'basic-167-dark-mode', 'dark-mode', device='basic-167')
        shoot(framed, 'basic-167-general', 'general', device='basic-167')

        def tiles(n, **more):
            return {'drawer_tiles': TILES[n], **more}

        shoot(framed, '46-drag-a-tile', 'top-drawer', tiles(7), steps=['--hold-move', SLEEP_TO_REFRESH])
        shoot(framed, '47-let-go', 'top-drawer', tiles(7), steps=['--hold-drag', SLEEP_TO_REFRESH])
        for name, settings in (('picked', tiles(7)), ('picked-left', tiles(7, hand='left')), ('full', tiles(12))):
            shoot(framed, f'quick-settings-{name}', 'top-drawer', settings, steps=sim.tap(IN_BLOCK))
        shoot(framed, 'landscape-quick-settings-picked', 'top-drawer', tiles(7), orientation='landscape',
              steps=sim.tap((1500, 300)))
        shoot(framed, 'basic-167-landscape-quick-settings-picked', 'top-drawer', tiles(12), 'basic-167', 'landscape',
              steps=sim.tap((737, 160)))
        for n in TILES:
            shoot(framed, f'quick-settings-{n}', 'top-drawer', tiles(n))
            shoot(framed, f'left-quick-settings-{n}', 'top-drawer', tiles(n, hand='left'))
        for n in (1, 7, 12):
            shoot(framed, f'landscape-quick-settings-{n}', 'top-drawer', tiles(n), orientation='landscape')
            shoot(framed, f'basic-167-landscape-quick-settings-{n}', 'top-drawer', tiles(n), 'basic-167', 'landscape')
        shoot(framed, 'basic-167-quick-settings-1', 'top-drawer', tiles(1), 'basic-167')
        shoot(framed, 'landscape-left-quick-settings-9', 'top-drawer', tiles(9, hand='left'), orientation='landscape')

        # Without a book: with one it is in capture-sleep-pictures.py.
        shoot(framed, 'sleep-line', 'sleep-line')
        shoot(framed, 'landscape-sleep-line', 'sleep-line', orientation='landscape')

        shoot(framed, '45-about', 'about', env=ABOUT)
        shoot(framed, 'about-basic-167-landscape', 'about', device='basic-167', orientation='landscape', env=ABOUT)
        pw5 = sim.DEVICES['pw5']
        address, login = (sim.tap(sim.settings_row(pw5[:2], pw5[2], ('row',) * above)) for above in (1, 2))
        shoot(framed, '41-typing', 'server-settings', steps=address)
        # The name is saved, and the password's field takes its place.
        shoot(framed, 'typing-password', 'server-settings', steps=[*login, '--edit', 'submit', '--text', 'secret'])
        # Its third row, for both hands, in dark mode and beside the QR code.
        for name, settings, device, orientation in (
                ('report', {}, 'pw5', 'portrait'), ('report-left', {'hand': 'left'}, 'pw5', 'portrait'),
                ('report-dark', {'dark_mode': True}, 'pw5', 'portrait'), ('report-landscape', {}, 'pw5', 'landscape'),
                ('report-basic-167-landscape', {}, 'basic-167', 'landscape')):
            w, h, dpi = sim.DEVICES[device]
            size = (w, h) if orientation == 'portrait' else (h, w)
            shoot(framed, name, 'help', settings, device, orientation,
                  [*sim.tap(sim.settings_row(size, dpi, ('row', 'note'), noted=True)), '--settle'])
        for field in FIELDS:
            shoot(typing, field, field)
            shoot(typing, f'{field}-landscape', field, orientation='landscape')
            shoot(typing, f'{field}-left', field, hand='left')
        again = ['--edit', 'clear', '--text']
        shoot(typing, 'long', 'catalog-address', [*again, LONG])
        shoot(typing, 'long-landscape', 'catalog-address', [*again, LONG], orientation='landscape')
        for hand in ('right', 'left'):
            for field, wrong in (('catalog-address', 'ftp://home.lan'), ('calibre-address', 'home/opds'),
                                 ('deepl-key', 'not a key'), ('new-set', '')):
                shoot(typing, f'{field}-wrong-{hand}', field, [*again, wrong, '--edit', 'submit'], hand)
        shoot(typing, 'wrong-landscape', 'catalog-address', [*again, 'ftp://home.lan', '--edit', 'submit'], orientation='landscape')
        shoot(typing, 'catalog-password', 'catalog-login', ['--edit', 'submit'])
        shoot(framed, 'server-settings-off', 'server-settings', {'progress_sync': {**SERVER, 'on': False}})
        shoot(framed, 'server-settings-new', 'server-settings', {'progress_sync': {}})
        shoot(framed, 'server-settings-crosspoint', 'server-settings', SYNC_CROSSPOINT)
        shoot(framed, 'server-settings-readest', 'server-settings', SYNC_READEST)
        shoot(framed, 'server-settings-basic-167-landscape', 'server-settings', device='basic-167', orientation='landscape')
        shoot(framed, 'sync-send-bookorbit', 'sync-send')
        shoot(framed, 'sync-server-off', 'sync-server', {'progress_sync': {}})
        shoot(framed, 'sync-match', 'sync-match')
    for job in jobs:
        job.result()
    print('captured', sorted(p.name for p in OUT.glob('*.png')))
