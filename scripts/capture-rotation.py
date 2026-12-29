#!/usr/bin/env python3
"""Simulator screenshots of the rotation panel (Top Drawer) and in Settings → Screen.

Run cargo build first. Outputs live in gitignored screenshots/rotation/.
"""
import sim

OUT = sim.out_dir('rotation', clean=True)
SMALL = {'VERSO_SIM_SIZE': '600x800', 'VERSO_SIM_DPI': '167'}
LAND = {'orientation': 'landscape'}
# The Oasis 3 has the motion sensor, so the Auto-rotate modes show.
AUTO = {'auto_rotate': 'all'}
TILES = ['wifi', 'bluetooth', 'dark_mode', 'orientation', 'refresh', 'transfer', 'tap_turns', 'settings']


def main():
    small, small_land = sim.Screen(600, 800, 167), sim.Screen(800, 600, 167)
    oasis = sim.Screen(1264, 1680, 300)

    def settings_panel(screen):
        return [*sim.open_settings(screen.size, screen.dpi, TILES),
                *sim.tap(sim.settings_tab(screen.size, screen.dpi, 'screen')),
                *sim.tap(sim.settings_row(screen.size, screen.dpi, ('row', 'row', 'note')))]

    def panel(screen):
        return [*screen.open_drawer(), *screen.drawer_tile(TILES, 'orientation')]

    scenes = {
        'small-portrait-drawer': ({}, panel(small), SMALL, None),
        'pw6-landscape-drawer': (LAND, panel(sim.Screen(1696, 1272, 300)), {}, None),
        'small-portrait-settings': ({}, settings_panel(small), SMALL, None),
        'small-landscape-settings': (LAND, settings_panel(small_land), SMALL, None),
        'oasis3-auto-drawer': (AUTO, panel(oasis), {}, 'oasis3'),
        'oasis3-auto-settings': (AUTO, settings_panel(oasis), {}, 'oasis3'),
    }
    for name, (settings, steps, env, device) in scenes.items():
        state = sim.state(OUT / 'state' / name, None, {'drawer_tiles': TILES, **settings})
        sim.run(OUT / (name + '.png'), steps, state, env=env, device=device)
    print(OUT)


if __name__ == '__main__':
    main()
