#!/usr/bin/env python3
"""Settings captures on pw5: the five pages and every panel over its page
(`--screen settings/<page>`) as the design draws them, with a Kindle's rows
(Amazon's books and reader); a panel of each tab with the left hand; the search,
with what it finds; a page and panels in dark mode, on a colour screen, on the
10" Scribe, whose panels keep their size, and sideways. Quick settings while a
tile is dragged and after it, with 1 to 12 tiles, for both hands and sideways.
Then the pages that are screens of their own, on pw6: Translate with DeepL without and with a key and typing
one, a server with a plain HTTP address, Sync options, and About this Kindle
with fixed readings.

Run `cargo build` first. Output and disposable state stay under
screenshots/settings-pages.
"""
from concurrent.futures import ThreadPoolExecutor

import sim

OUT = sim.out_dir('settings-pages', clean=True)

TWO_FOLDERS = ['/mnt/us/documents', '/mnt/us/books']
FOLDERS = [*TWO_FOLDERS, '/mnt/us/comics', '/mnt/us/documents/Calibre', '/mnt/us/papers']
# About's readings, fixed so captures match on any machine: a 256 MB Kindle
# on a kernel with no MemAvailable (hence the `(est.)` suffix), the longest
# firmware shape a Kindle reports, and a 3.2 GB card. The value goes in
# already cleaned, so no capture exercises parse_firmware itself.
ABOUT = {'VERSO_SIM_SYSINFO': 'mem_total=254828;mem_available=68920;mem_estimated=1;rss=22052;'
                              'uptime=147657;firmware=5.12.2.2 (379151 038);'
                              'storage_free=1932735283;storage_total=3435973836;'
                              'cpu_system=8;cpu_verso=3;load=0.24 1.04 0.92;address=192.168.1.23'}
# Sync on, checking by hand and sending by itself, with a BookOrbit server over
# plain HTTP and a saved login.
SERVER = {'on': True, 'check': 'manual', 'send': 'automatic', 'preset': 'book_orbit',
          'address': 'http://192.168.1.20:3000', 'username': 'reader', 'key': '5f4dcc3b5aa765d61d8327deb882cf99'}
SYNC_HTTP = {'progress_sync': SERVER}
SYNC_CROSSPOINT = {'progress_sync': {**SERVER, 'preset': 'crosspoint', 'address': ''}}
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
# From Sleep to the gap between Tap turns and Refresh, on pw5: the design's drag.
SLEEP_TO_TURNS = '468,1390,1050,337'
DEEPL = {'translate_provider': 'deepl'}
KEY = {**DEEPL, 'deepl_api_key': '12345678-1234-1234-1234-1234567890ab:fx'}
# Translate's key field with DeepL and no key, on pw6 in portrait.
KEY_FIELD = (636, 645)

# The design's screens, by number: what is different from DESIGN.
SCREENS = {
    '01-reading': {}, '02-library': {}, '03-screen': {}, '04-sync': {}, '05-general': {},
    '06-by-tap': {}, '07-page-numbers': {'page_numbers': 'screen'}, '08-highlights': {}, '09-covers': {}, '10-home': {},
    '11-text-files': {}, '12-dark-mode': {'dark_mode': False}, '13-clear-the-page': {}, '14-rotation': {},
    '15-hand': {}, '16-hand': {'hand': 'left'}, '17-wifi': {}, '18-language': {}, '19-keyboard-languages': {},
    '20-interface-font': {}, '21-advanced': {}, '22-text-shaping': {},
}
# Captures at the same time, each its own simulator and state.
JOBS = 4
LEFT = ['covers', 'highlights', 'clear-the-page', 'wifi']


def capture(name, page, device='pw6', orientation='portrait', settings=None, steps=(), env=None):
    """`page` with `settings`, then `steps`."""
    folders = FOLDERS if page == 'library-folders' else TWO_FOLDERS
    data = sim.state(OUT / 'state' / name, folders,
                     {'orientation': orientation, 'developer': True, **(settings or {})})
    sim.run(OUT / f'{name}.png', steps, data, device=device, screen=f'settings/{page}', env=env)


def framed(name, page, settings=None, device='pw5', orientation='portrait', steps=()):
    """A page or panel of the frame on a Kindle."""
    capture(name, page, device, orientation, {**DESIGN, **(settings or {})}, steps, {'VERSO_AMAZON_CATALOG': '/none'})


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

        shoot(framed, '46-drag-a-tile', 'top-drawer', tiles(7), steps=['--hold-move', SLEEP_TO_TURNS])
        shoot(framed, '47-let-go', 'top-drawer', tiles(7), steps=['--hold-drag', SLEEP_TO_TURNS])
        for n in TILES:
            shoot(framed, f'quick-settings-{n}', 'top-drawer', tiles(n))
            shoot(framed, f'left-quick-settings-{n}', 'top-drawer', tiles(n, hand='left'))
        for n in (1, 7, 12):
            shoot(framed, f'landscape-quick-settings-{n}', 'top-drawer', tiles(n), orientation='landscape')
            shoot(framed, f'basic-167-landscape-quick-settings-{n}', 'top-drawer', tiles(n), 'basic-167', 'landscape')
        shoot(framed, 'basic-167-quick-settings-1', 'top-drawer', tiles(1), 'basic-167')
        shoot(framed, 'landscape-left-quick-settings-9', 'top-drawer', tiles(9, hand='left'), orientation='landscape')

        for page in ('dictionaries', 'transfer', 'library-folders', 'catalogs', 'calibre', 'sleep-screen', 'updates', 'help'):
            shoot(capture, page, page)
        shoot(capture, 'about', 'about', env=ABOUT)
        shoot(capture, 'about-basic-167-landscape', 'about', 'basic-167', 'landscape', env=ABOUT)
        shoot(capture, 'translate-deepl', 'translate', settings=DEEPL)
        shoot(capture, 'translate-key', 'translate', settings=KEY)
        shoot(capture, 'translate-typing', 'translate', settings=DEEPL, steps=[*sim.tap(KEY_FIELD), '--text', 'abc-123'])
        shoot(capture, 'server-settings', 'server-settings', settings=SYNC_HTTP)
        shoot(capture, 'server-settings-off', 'server-settings')
        shoot(capture, 'sync-server-http', 'sync-server', settings=SYNC_HTTP)
        shoot(capture, 'sync-server-crosspoint', 'sync-server', settings=SYNC_CROSSPOINT)
        shoot(capture, 'sync-server-crosspoint-basic-167-landscape', 'sync-server', 'basic-167', 'landscape', SYNC_CROSSPOINT)
        shoot(capture, 'sync-options', 'sync-options', settings=SYNC_HTTP)
    for job in jobs:
        job.result()
    print('captured', sorted(p.name for p in OUT.glob('*.png')))
