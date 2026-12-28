"""Shared helpers for the simulator capture scripts (`scripts/capture-*.py`).

Each scene runs the debug simulator headless (`--screenshot`) with its own
data folder, so captures never touch real state:

    import sim
    out = sim.out_dir('home')
    data = sim.state(out / 'state/home', books, {'orientation': 'landscape'})
    sim.run(out / 'home.png', sim.tap(sim.library_button_center((1696, 1272), 300)), data, books)

Taps are worked out from the theme's millimetre sizes (`ui/theme.rs`), so a
scene plays on every screen. When a layout changes, fix the position here
once. Run `cargo build` first.

Two environment variables, read at import (set them before running a
capture script), keep runs apart and in one language:

- SIM_OUT_ROOT: the output root out_dir writes under. A relative path
  goes under screenshots/ (SIM_OUT_ROOT=before-1 writes to
  screenshots/before-1/) unless it already starts with screenshots/,
  which is taken from the repository root; an absolute path is used
  as-is. Unset, the root is screenshots/. compare(a, b) (or
  python3 scripts/sim.py a b) lists the PNGs that differ between two
  roots, resolved the same way.
- SIM_LANGUAGE: the interface language for every scene, e.g.
  SIM_LANGUAGE=en-XA for the pseudo-language (developer mode is set
  with it). run() writes it into each data folder's settings.json
  before launching, so a script that rewrites that file between runs
  still captures in the language; run(..., language=None) forces no
  saved language for that scene.
"""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import threading
import zlib
from urllib.parse import parse_qs, urlsplit

ROOT = Path(__file__).resolve().parents[1]
VERSO = Path(os.environ.get('SIM_VERSO') or ROOT / 'target/debug/verso')
FIXTURES = ROOT / 'crates/verso/tests/fixtures'

# The simulator's `--device` presets: portrait width, height and dpi.
DEVICES = {
    'basic-167': (600, 800, 167),
    'basic-300': (1072, 1448, 300),
    'pw5': (1236, 1648, 300),
    'pw6': (1272, 1696, 300),
    'colorsoft': (1264, 1680, 300),
    'scribe': (1860, 2480, 300),
}


def mm(v, dpi):
    return round(v * dpi / 25.4)


class Screen:
    """Sizes for one device and orientation, in pixels, and its gestures."""

    def __init__(self, w, h, dpi):
        self.w, self.h, self.dpi = w, h, dpi
        self.size = (w, h)

    def mm(self, v):
        return mm(v, self.dpi)

    def tap(self, x, y):
        return ['--tap', f'{round(x)},{round(y)}']

    def double_tap(self, x, y):
        return ['--double-tap', f'{round(x)},{round(y)}']

    def long_press(self, x, y):
        return ['--long-press', f'{round(x)},{round(y)}']

    def swipe(self, x1, y1, x2, y2):
        return ['--swipe', f'{round(x1)},{round(y1)},{round(x2)},{round(y2)}']

    def image_viewer_bar(self):
        """The image viewer's bar buttons ('out', 'in', 'rotate', 'trim',
        'close'), as taps. Trim is shown only for pictures with blank
        margins; without it, Rotate takes its place."""
        y = self.h - self.mm(14) / 2
        size, gap, margin = self.mm(10), self.mm(2), self.mm(5)
        close = self.w - margin - size / 2
        trim = close - gap - size
        return {'out': self.tap(margin + size / 2, y), 'in': self.tap(margin + size + self.mm(14) + size / 2, y),
                'rotate': self.tap(trim - gap - size, y), 'trim': self.tap(trim, y), 'close': self.tap(close, y)}

    def open_book(self):
        """The bottom bar's Library, then the first book in the grid."""
        return [*tap(library_button_center(self.size, self.dpi)),
                *tap(grid_cell_center(self.size, self.dpi, 0, 0))]

    def menu_tile(self, name, kind='text', side='right'):
        """A tile of the Reader Menu's panel: 'text' (View in a PDF or a
        comic), 'layout', 'contents', 'notes', 'search', 'bookmark' or
        'library', for a book of `kind` 'text', 'pdf' or 'comic'. The panel
        has the light under its first row, as on every simulated device."""
        names = ['text', 'layout', 'contents', 'notes', 'search', 'bookmark', 'library']
        if kind == 'comic':
            names = [n for n in names if n not in ('contents', 'search')]
        gap, pad, below = self.mm(1.0), self.mm(2.2), self.mm(1.85)
        room = self.h - self.mm(4.0) - self.mm(23.4)
        grids = []
        for columns in range(3 if self.w > self.h and len(names) > 5 else 2, 5):
            counts = [min(columns, len(names) - 1 - i) for i in range(0, len(names) - 1, columns)]
            if columns == 4 and counts[-1] < columns:
                counts[-1] += 1
            else:
                counts.append(1)
            heights = [self.mm(10.5 if n == 1 else 12.2) for n in counts]
            heights.insert(1, 3 * self.mm(10.5))
            height = pad + sum(heights) + (len(heights) - 1) * self.mm(1.3) + below
            grids.append((height, columns, counts, heights))
        height, columns, counts, heights = next((g for g in grids if g[0] <= room), min(grids))
        height = min(height, room)
        gaps = len(heights) - 1
        inner = height - pad - below
        scale = min(1.0, (inner - gaps * gap) / sum(heights))
        heights = [h * scale for h in heights]
        between = (inner - sum(heights)) / gaps
        index, row = names.index(name), 0
        while index >= counts[row]:
            index, row = index - counts[row], row + 1
        line = row + (row > 0)  # past the light
        y = self.h - self.mm(23.4) - height + pad + sum(heights[:line]) + line * between + heights[line] / 2
        width = columns * self.mm(13.2) + (columns - 1) * gap
        left = pad if side == 'left' else self.w - pad - width
        return self.tap(left + (index + 0.5) * width / counts[row], y)

    def open_drawer(self, side='right'):
        """The swipe down that opens the Top Drawer on `side`, from that
        side's outer third (so whichever hand is set). It takes no touches
        for a moment after that."""
        x = self.w * (0.15 if side == 'left' else 0.85)
        return [*self.swipe(x, self.h * 0.2, x, self.h * 0.7), '--settle']

    def _drawer_rows(self, heights, width, side):
        """The Top Drawer's rows of the given heights: their left edge, and
        the top and height of each."""
        gap, pad, status = self.mm(1.0), self.mm(2.2), self.mm(4.0)
        gaps = len(heights) - 1
        between = self.mm((1.4 if self.w > self.h else 1.3) * gaps)
        inner = min(sum(heights) + between, self.h - status - 2 * pad)
        scale = min(1.0, (inner - gaps * gap) / sum(heights))
        heights = [h * scale for h in heights]
        free = inner - sum(heights)
        left = pad if side == 'left' else self.w - width + pad
        return left, [(status + pad + sum(heights[:i]) + free * i / max(gaps, 1), h) for i, h in enumerate(heights)]

    def _drawer_width(self, tiles):
        """The Top Drawer's width and how many tiles are in a row."""
        columns = 3 if self.w > self.h or len(tiles) > 8 else 2
        if self.w > self.h:
            return self.mm(50.8), columns
        return 2 * self.mm(2.2) + columns * self.mm(13.2) + (columns - 1) * self.mm(1.0), columns

    def _drawer_heights(self, tiles, light):
        _, columns = self._drawer_width(tiles)
        counts = [min(columns, len(tiles) - i) for i in range(0, len(tiles), columns)]
        return counts, [self.mm(10.5 if n == 1 else 11.5) for n in counts] + [3 * self.mm(10.5)] * light

    def drawer_tile(self, tiles, name, side='right', light=True, hold=False):
        """A tile of the open Top Drawer, which shows `tiles` (the saved ones
        this device has) over the light. `hold` long-presses it."""
        width, _ = self._drawer_width(tiles)
        counts, heights = self._drawer_heights(tiles, light)
        left, rows = self._drawer_rows(heights, width, side)
        index, row = tiles.index(name), 0
        while index >= counts[row]:
            index, row = index - counts[row], row + 1
        top, height = rows[row]
        cell = (width - 2 * self.mm(2.2)) / counts[row]
        return (self.long_press if hold else self.tap)(left + (index + 0.5) * cell, top + height / 2)

    def drawer_auto(self, tiles, side='right'):
        """The word Auto under the open Top Drawer's sun."""
        width, _ = self._drawer_width(tiles)
        left, rows = self._drawer_rows(self._drawer_heights(tiles, True)[1], width, side)
        top, height = rows[-1]
        return self.tap(left + (width - 2 * self.mm(2.2)) / 4, top + height / 2)

    def drawer_arrow(self, tiles, edge, side='right'):
        """An arrow ('top', 'right', 'bottom' or 'left') of the rotation panel
        in the open Top Drawer, on a device without a motion sensor whose
        screen has room for the light under it."""
        width, _ = self._drawer_width(tiles)
        _, before = self._drawer_heights(tiles, True)
        gap, target, line = self.mm(1.0), self.mm(9.0), math.ceil(self.dpi * 7.5 / 72 * 1.28)
        picker = 2 * target + target // 2
        card = 3 * gap + 3 * line + picker
        between = lambda rows: sum(rows) + self.mm((1.4 if self.w > self.h else 1.3) * (len(rows) - 1))
        card += max(0, between(before[:-1]) - between([self.mm(10.5), card]))
        left, rows = self._drawer_rows([self.mm(10.5), card, before[-1]], width, side)
        middle = left + (width - 2 * self.mm(2.2)) / 2
        top = rows[1][0] + (rows[1][1] - 3 * line - gap - picker) / 2 + 3 * line + gap
        dx, dy = {'top': (0, target / 2), 'right': (target, picker / 2), 'bottom': (0, picker - target / 2),
                  'left': (-target, picker / 2)}[edge]
        return self.tap(middle + dx, top + dy)

    def key(self, name, hold=False):
        """A key of the keyboard's bottom row: 'symbols', 'globe', 'space',
        'left', 'right' or 'submit'. They are there in every language."""
        start, end = {'symbols': (0, 8), 'globe': (8, 14), 'space': (14, 38),
                      'left': (38, 44), 'right': (44, 50), 'submit': (50, 60)}[name]
        pad, gap = self.mm(2.2), self.mm(1.0)
        x = pad + (self.w - 2 * pad + gap) * (start + end) / 120 - gap / 2
        return (self.long_press if hold else self.tap)(x, self.h - self.mm(1.85) - self.mm(9.0) / 2)

    def language(self, index):
        """Tile `index` of the globe's list, on a screen where its ten
        languages stand in two columns over Search's field and the keys."""
        gap, tile = self.mm(1.0), self.mm(9.0)
        block = self.mm(1.2) + 4 * tile + 3 * gap + self.mm(1.85) + self.mm(1.2) + self.mm(9.5)
        x = self.mm(2.2) + (index % 2 + 0.5) * self.mm(23.54) + index % 2 * gap
        return self.tap(x, self.h - block - self.mm(2.2) - tile / 2 - (4 - index // 2) * (tile + gap))

    def search_field(self, end=False):
        """Search's field above the bottom buttons, with the keyboard away:
        its words, or the × at its `end`."""
        x = self.w - self.mm(6.0) if end else self.w / 2
        return self.tap(x, self.h - self.mm(23.4) + self.mm(1.2) + self.mm(9.5) / 2)

    def searched_before(self, row, hold=False):
        """An earlier search, on Search's empty page: the library's or a
        book's."""
        y = self.mm(18.8) + (row + 0.5) * self.mm(9.5)
        return (self.long_press if hold else self.tap)(self.w / 3, y)

    def menu_battery(self):
        """The battery in the Reader Menu's status bar."""
        return self.tap(self.w - self.mm(8.0), self.mm(4.0) / 2)

    def passage_highlight(self, top, bottom, hold=False):
        """The passage bar's Highlight cell for a selection spanning `top` to
        `bottom`: the bar sits below it, or above when it doesn't fit.
        `hold` long-presses it, which opens the style picker."""
        h, clearance = self.mm(11.5), self.mm(4.5)
        y = bottom + clearance if bottom + clearance + h <= self.h - self.mm(5) else top - clearance - h
        width = min(self.w - 2 * self.mm(5), self.mm(115))
        return (self.long_press if hold else self.tap)(self.mm(5) + width / 14, y + h / 2)

    def book_bar(self, index, count=4):
        """Button `index` of the bottom bar on Contents, Notes and Search:
        Contents, Notes, Search and the way back, without the ones the book
        hasn't got. For the left hand the way back is first."""
        pad, gap = self.mm(2.2), self.mm(1.0)
        width = (self.w - 2 * pad - (count - 1) * gap) / count
        return self.tap(pad + index * (width + gap) + width / 2, self.h - self.mm(13.9) / 2)

    def search_bar(self, name):
        """A part of the bar over the page of a search result: 'page',
        'results', 'stay', 'previous', 'next', or the 'line' that makes it
        small. On a screen where its buttons have their full width."""
        pad, gap, button, arrow = self.mm(2.2), self.mm(1.0), self.mm(16.6), self.mm(11.85)
        y = self.h - self.mm(1.7) - self.mm(10.5) / 2
        if name == 'line':
            return self.tap(self.w / 2, self.h - self.mm(15.75) + self.mm(1.6))
        if name in ('previous', 'next'):
            return self.tap(self.w - pad - arrow / 2 - (arrow + gap) * (name == 'previous'), y)
        return self.tap(pad + button / 2 + ['page', 'results', 'stay'].index(name) * (button + gap), y)

    def small_search_bar(self, name):
        """The same bar when it is small: 'previous', the 'middle' that makes
        it large again, or 'next'."""
        return self.tap(self.w * {'previous': 0.05, 'middle': 0.5, 'next': 0.95}[name], self.h - self.mm(3))

    def page_title(self):
        """The title of Contents or Notes, which opens the page's panel."""
        return self.tap(self.mm(10), self.mm(8.8))

    def contents_row(self, row):
        """The middle of row `row` on a page of Contents, as a point."""
        return self.w / 2, self.mm(13.9) + (row + 0.5) * self.mm(10.15)

    def contents_arrow(self, row):
        """The arrow of a part in row `row` of Contents."""
        return self.tap(self.mm(6), self.contents_row(row)[1])

    def notes_first(self):
        """The first entry of a page of Notes, under its chapter's name."""
        return self.tap(self.w / 3, self.mm(13.9) + self.mm(9.0))

    def panel_tile(self, width, heights, index=0, count=1, side='right', bar=13.9, below=1.85):
        """Tile `index` of the `count` in a row of a panel that is `width` mm
        wide and stands on the bottom bar, `bar` mm high. `heights` are the
        rows' from that row down, in mm, over `below` mm of padding."""
        gap, pad = self.mm(1.0), self.mm(2.2)
        y = self.h - self.mm(bar) - self.mm(below)
        y -= sum(map(self.mm, heights)) + (len(heights) - 1) * gap - self.mm(heights[0]) / 2
        left = 0 if side == 'left' else self.w - self.mm(width)
        tile = (self.mm(width) - 2 * pad - (count - 1) * gap) / count
        return self.tap(left + pad + index * (tile + gap) + tile / 2, y)

    def question_answer(self, index, count=2, width=42.3, side='right', bar=0):
        """Answer `index` of the `count` of a question `width` mm wide: the
        way out is last. `bar` is what it stands on, 0 in a book."""
        return self.panel_tile(width, [10.5] * (count - index), side=side, bar=bar)

    def end_panel(self, name, side='right'):
        """The panel at the end of a book: 'next' (when there is one), 'home'
        or 'undo'."""
        if name == 'next':
            return self.panel_tile(55.9, [14.9, 10.5], side=side, bar=0)
        return self.panel_tile(55.9, [10.5], ['home', 'undo'].index(name), 2, side=side, bar=0)

    def way_tab(self, close=False, up=0, side='right'):
        """A row of the tab with the ways back and on, `up` from the lowest:
        its tile, or the `close` at the screen's edge."""
        edge, target, gap = self.mm(0.93), self.mm(9.0), self.mm(1.0)
        x = edge + target / 2 if close else edge + target + gap + self.mm(8.0)
        y = self.h - edge - target / 2 - up * (target + gap)
        return self.tap(x if side == 'left' else self.w - x, y)

    def contents_panel(self, name, side='right'):
        """A held chapter's panel: 'progress' (leave out or count in) or
        'open'."""
        return self.panel_tile(49.1, [10.5, 10.5] if name == 'progress' else [10.5], side=side)

    def entry_panel(self, name, kind='highlight', colors=False, side='right'):
        """The panel of an entry of Notes: 'remove', 'adjust', 'note',
        'highlight', 'underline', 'strikethrough' or 'open'; a `kind`
        'bookmark' has no 'adjust' and no styles."""
        if name == 'open':
            return self.panel_tile(49.1, [10.5], side=side)
        styles = ['highlight', 'underline', 'strikethrough']
        if name in styles:
            return self.panel_tile(49.1, [11.5, 10.5], styles.index(name), 3, side)
        actions = ['remove', 'adjust', 'note'] if kind == 'highlight' else ['remove', 'note']
        below = [*([9.0] if colors else []), 11.5] if kind == 'highlight' else []
        return self.panel_tile(49.1, [11.5, *below, 10.5], actions.index(name), len(actions), side)

    def notes_panel(self, name, colors=False, side='right'):
        """The panel of Notes itself: 'import', 'export', 'bookmarks',
        'highlights', 'all', or a colour (0 to 4) on colour screens."""
        swatches = [9.0, 9.0] if colors else []
        if isinstance(name, int):
            row, index = divmod(name, 3)
            return self.panel_tile(31.8, swatches[row:], index, 2 if row else 3, side)
        rows = ['import', 'export', 'label', 'bookmarks', 'highlights', 'all']
        heights = [10.5, 10.5, 8.2 * 25.4 / 72, 9.0, 9.0, 9.0, *swatches]
        return self.panel_tile(31.8, heights[rows.index(name):], side=side)

    def with_back(self, row, side):
        """A panel's lowest row: Back is at the edge of the screen."""
        return ['back', *row] if side == 'left' else [*row, 'back']

    def text_panel(self, name, side='right'):
        """A tile of the Text panel over the reading bar: a part ('font',
        'size' or 'lines'), 'back', or, with Size open, a number's step
        ('weight+', 'contrast-', 'spacing+', 'size-')."""
        row = self.with_back(['font', 'size', 'lines'], side)
        if name in row:
            return self.panel_tile(52.5, [9.0], row.index(name), 4, side, 23.4)
        index = ['weight', 'contrast', 'spacing', 'size'].index(name[:-1])
        # Three gaps over the lowest row, two of them more than between rows.
        x, y = map(int, self.panel_tile(52.5, [*[9.3] * (4 - index), 9.0], 0, 1, side, 23.4)[1].split(','))
        away = (self.mm(52.5) - 2 * self.mm(2.2) - self.mm(12.7)) / 2
        return self.tap(x + away * (1 if name[-1] == '+' else -1), y - 2 * self.mm(1.0))

    def font_list_next(self):
        """The font list's next page: the arrow over the row of parts."""
        x, y = map(int, self.panel_tile(52.5, [9.0, 9.0], 0, 1, bar=23.4)[1].split(','))
        away = (self.mm(52.5) - 2 * self.mm(2.2) - self.mm(13.2)) / 2
        return self.tap(x + away, y - 2 * self.mm(1.0))

    def layout_panel(self, name, side='right'):
        """'back' or 'reset' of the Layout panel, or with a part's list open
        its 'list-back'."""
        if name == 'list-back':
            return self.panel_tile(52.5, [9.0], self.with_back([0, 1, 2], side).index('back'), 4, side, 15.9, 2.2)
        return self.panel_tile(46.1, [9.0], self.with_back(['reset', ''], side).index(name), 3, side, 13.2, 2.2)

    def layout_part(self, edge, slot):
        """A part of the 'top' or 'bottom' bar while the Layout panel is open:
        `slot` 0 to 2."""
        y = self.mm(2.0) + self.mm(6.95) / 2
        return self.tap(self.w * (2 * slot + 1) / 6, y if edge == 'top' else self.h - y)

    def view_panel(self, name, comic=False, side='right'):
        """A tile of the View panel: 'page', 'back', 'width', 'columns', 'crop',
        and for a comic 'grid', 'panels' and 'rtl'."""
        caption = 2.9
        rows = [self.with_back(['page'], side), ['columns', 'width'], *([['grid', 'panels']] if comic else []), ['caption'],
                ['contrast'], ['crop'], ['rtl']]
        row = next(i for i, names in enumerate(rows) if name in names)
        heights = [caption if names == ['caption'] else 9.0 for names in rows[row::-1]]
        return self.panel_tile(31.8, heights, rows[row].index(name), len(rows[row]), side, 23.4)


def device_screens(devices=('pw6', 'basic-167')):
    """(device, orientation, Screen) for each device in both orientations."""
    for device in devices:
        w, h, dpi = DEVICES[device]
        yield device, 'portrait', Screen(w, h, dpi)
        yield device, 'landscape', Screen(h, w, dpi)


def tap(point):
    return ['--tap', f'{round(point[0])},{round(point[1])}']


def hold(point):
    return ['--long-press', f'{round(point[0])},{round(point[1])}']


# Positions on Home and in Library, by screen size (w, h) and dpi.

NAV_BAR_MM = 13.9

def nav_button_center(size, dpi, index, count=4):
    """A button of the bottom bar on Home, Library and Stats, by `NAV`, or of
    another bar of `count`."""
    w, h = size
    side, gap = mm(2.2, dpi), mm(1.0, dpi)
    button_w = (w - 2 * side - (count - 1) * gap) / count
    return side + index * (button_w + gap) + button_w / 2, h - mm(NAV_BAR_MM, dpi) / 2


def library_button_center(size, dpi):
    return nav_button_center(size, dpi, 1)


def search_button_center(size, dpi):
    return nav_button_center(size, dpi, 2)


def stats_button_center(size, dpi):
    return nav_button_center(size, dpi, 3)


def home_row_center(size, dpi, index):
    """A row under Home's large book, upright."""
    top = mm(4.0, dpi) + mm(3.45, dpi) + mm(38.6, dpi) + mm(4.05, dpi)
    return size[0] / 2, top + index * mm(17.95, dpi) + mm(17.95, dpi) / 2


def grid_cell_center(size, dpi, col, row):
    """A cell of covers in Library."""
    w, h = size
    pt = lambda v: round(v * dpi / 72)
    labels, gap_y = mm(0.68, dpi) + max(1, mm(0.7, dpi)) + pt(9.6), mm(1.02, dpi)
    least, cover = mm(3.05, dpi), mm(18.8, dpi)

    def rows_of(area_h):
        rows = max((area_h + gap_y) // (cover * 3 // 2 + labels + gap_y), 2 if w > h else 3)
        return rows, min(cover, ((area_h - (rows - 1) * gap_y) // rows - labels) * 2 // 3)

    margin, top = mm(4.1, dpi), mm(13.9, dpi)
    area_w, area_h = w - 2 * margin, h - mm(23.4, dpi) - top
    cols = max(2, (area_w + least) // (rows_of(area_h)[1] + least))
    cell_w = min(rows_of(area_h)[1], (area_w - (cols - 1) * least) // cols)
    gap_x = (area_w - cols * cell_w) // (cols - 1)
    cover_h = cell_w * 3 // 2
    return (margin + col * (cell_w + gap_x) + cell_w // 2,
            top + row * (cover_h + labels + gap_y) + cover_h // 2)


def list_row_center(size, dpi, row):
    """A row of List in Library, or of the books Search found, upright."""
    top, row_h = mm(13.9, dpi), mm(12.7, dpi)
    return size[0] // 2, top + row * row_h + row_h // 2


def library_page_buttons(size, dpi):
    """‹ and › in Library's title row."""
    y, right = library_title_center(size, dpi)[1], size[0] - mm(4.1, dpi) - mm(9.0, dpi) / 2
    return (right - mm(9.0, dpi) - mm(10.5, dpi), y), (right, y)


def library_page_number(size, dpi):
    """"1 of 2" between ‹ and ›, which opens Go to a letter."""
    (x1, y), (x2, _) = library_page_buttons(size, dpi)
    return (x1 + x2) / 2, y


def library_title_center(size, dpi):
    """The start of Library's or Search's title, which opens its panel."""
    return mm(4.1, dpi) + mm(4.0, dpi), mm(4.25, dpi) + mm(9.0, dpi) // 2


# The Top Drawer's tiles for a settings file without the key.
OLD_TILES = ('wifi', 'bluetooth', 'ssh', 'dark_mode', 'orientation', 'refresh', 'transfer', 'settings')


def open_settings(size, dpi, tiles=OLD_TILES):
    """From Home: the Top Drawer, which shows `tiles`, then its Settings."""
    screen = Screen(*size, dpi)
    return [*screen.open_drawer(), *screen.drawer_tile(tiles, 'settings')]


SETTINGS_TABS = ('reading', 'library', 'screen', 'sync', 'general', 'close')


def settings_tab(size, dpi, name):
    """A tab of Settings' bottom bar, or Close, for the right hand (Close comes
    first for the left one)."""
    w, h = size
    side, gap = mm(2.2, dpi), mm(1.1, dpi)
    button_w = (w - 2 * side - 5 * gap) / 6
    return side + SETTINGS_TABS.index(name) * (button_w + gap) + button_w / 2, h - mm(NAV_BAR_MM, dpi) / 2


def settings_row(size, dpi, above, noted=False):
    """The row of a page of Settings under those in `above`: each 'row',
    'note' (a row with an explanation) or 'heading'. `noted` has one too."""
    heights = {'row': 9.5, 'note': 12.7, 'heading': 7.1}
    y = mm(13.9, dpi) + sum(mm(heights[kind], dpi) for kind in above)
    if above[:1] == ('heading',):
        y -= mm(1.7, dpi)
    return size[0] / 2, y + mm(heights['note' if noted else 'row'], dpi) / 2


# What a held book's and folder's panels hold in Library, in order. A book
# with a synopsis has Synopsis after Details, one opened before Gave up after
# Finished.
BOOK_ACTIONS = ('Details', 'Finished', 'Pin', 'Select', 'Move', 'Delete')
FOLDER_ACTIONS = ('Search', 'Select', 'Finished', 'Rename', 'Move', 'Delete')
GROUP_ACTIONS = ('Search', 'Finished')


def held_tile(size, dpi, name, names, strip=True):
    """Tile `name` of the panel of a held book, folder or group with `names`.
    `strip` is False at the top of a view when no book is being read, where
    the bottom bar has no strip."""
    w, h = size
    pad, gap, inner = mm(2.2, dpi), mm(1.2, dpi), mm(1.0, dpi)
    if names in (FOLDER_ACTIONS, GROUP_ACTIONS):
        # These stand on the bottom bar.
        row, column = divmod(names.index(name), 2)
        x = w - pad - mm(13.2, dpi) / 2 - (1 - column) * (mm(13.2, dpi) + inner)
        up = (len(names) + 1) // 2 - row
        bar = mm(23.4 if strip else 13.9, dpi)
        return round(x), round(h - bar - mm(1.85, dpi) - up * (mm(11.5, dpi) + inner) + inner + mm(11.5, dpi) / 2)
    top, bottom = mm(4.0, dpi), h - mm(23.4, dpi)
    rows = (len(names) + 1) // 2
    fixed = 2 * pad + 2 * round(10.1 * dpi / 72) + rows * gap
    tile_h = min(mm(12.2, dpi), (bottom - top - fixed) // rows)
    y = max(top, top + (bottom - top - fixed - rows * tile_h) // 2 - mm(1.1, dpi)) + fixed - pad - rows * gap
    row, column = divmod(names.index(name), 2)
    x = w - pad - mm(13.2, dpi) / 2 - (1 - column) * (mm(13.2, dpi) + inner)
    return round(x), round(y + row * (tile_h + gap) + gap + tile_h / 2)


def browse_tile(size, dpi, name, catalogs=False):
    """Tile `name` of Library's browse panel, open on the right. The sorts are
    'By title' and so on here, as the panel has two tiles called Series."""
    w, h = size
    pad, gap, below, heading = mm(2.2, dpi), mm(1.0, dpi), mm(1.02, dpi), round(8.2 * dpi / 72)
    sections = [('All books', 'Folders', 'Authors', 'Series', 'Genres', 'Status'),
                ('By title', 'By author', 'By series', 'Recently read', 'Recently added'),
                ('Covers', 'List'), ('New folder', 'Rescan', *(['Catalogs'] if catalogs else []))]
    bottom, room = h - mm(23.4, dpi), h - mm(23.4, dpi) - mm(4.0, dpi)
    for columns in (2, 3):
        lines = [section[i:i + columns] for section in sections for i in range(0, len(section), columns)]
        gaps = len(lines) + 3
        fixed = pad + below + 4 * heading
        tile_h = min(mm(9.0, dpi), (room - fixed - gaps * gap) // len(lines))
        if tile_h * 100 >= mm(9.0, dpi) * 85:
            break
    height = min(room, fixed + len(lines) * tile_h + gaps * mm(1.54, dpi))
    between = (height - fixed - len(lines) * tile_h) / gaps
    tile_w = (mm(42.3, dpi) - 2 * pad - gap) // 2
    width = columns * tile_w + (columns - 1) * gap
    y = bottom - height + pad
    for section in sections:
        y += heading + between
        for i in range(0, len(section), columns):
            line = section[i:i + columns]
            if name in line:
                return w - pad - width + (line.index(name) + 0.5) * width / len(line), y + tile_h / 2
            y += tile_h + between
    raise ValueError(name)


def library_strip(size, dpi):
    """Library's strip in the bottom bar: x, y, width and height."""
    w, h = size
    x = mm(2.2, dpi)
    return x, h - mm(23.4, dpi) + mm(1.2, dpi), w - 2 * x, mm(9.5, dpi)


def library_back(size, dpi):
    """Back, at the strip's right end inside a folder or group."""
    x, y, w, h = library_strip(size, dpi)
    return x + w - mm(8.0, dpi), y + h / 2


# The bottom bar's actions while selecting, and on the page "Move to".
SELECT_ACTIONS = ('All', 'Finished', 'Move', 'Delete', 'Cancel')
MOVE_ACTIONS = ('New folder', 'Move here', 'Cancel')


def action_button(size, dpi, name, names=SELECT_ACTIONS):
    """An action of the bottom bar while selecting or moving, for the right
    hand."""
    return nav_button_center(size, dpi, names.index(name), len(names))


def move_row(size, dpi, row):
    """A folder's row on the page "Move to"."""
    row_h = mm(9.5, dpi)
    return size[0] // 2, mm(13.9, dpi) + row * row_h + row_h // 2


def same_name_tile(size, dpi, name, several=True):
    """An answer about a name that is taken, in its panel on the right."""
    w, h = size
    pad, gap, tile = mm(1.85, dpi), mm(1.0, dpi), mm(9.0, dpi)
    rows = [('Skip it', 'Keep both'), *([('The same for the others',)] if several else []), ('Stop here',)]
    row = next(i for i, names in enumerate(rows) if name in names)
    width = mm(55.88, dpi) - 2 * pad
    x = w - pad - width + (rows[row].index(name) + 0.5) * width / len(rows[row])
    return x, h - mm(23.4, dpi) - pad - (len(rows) - 1 - row) * (tile + gap) - tile / 2


# Folders, state and running.

# language=_UNSET on the helpers below means "the capture language"
# (SIM_LANGUAGE); an explicit code overrides it, and None forces no
# saved language.
_UNSET = object()
LANGUAGE = (os.environ.get('SIM_LANGUAGE') or '').strip() or None


def _capture_root(value):
    """An output root: a relative path under screenshots/ (unless it
    already starts with screenshots/, taken from the repository root),
    or an absolute path; no value is screenshots/ itself."""
    if value is None or not str(value).strip():
        return ROOT / 'screenshots'
    root = Path(str(value).strip()).expanduser()
    if root.is_absolute():
        return root
    if root.parts[:1] == ('screenshots',):
        return ROOT / root
    return ROOT / 'screenshots' / root


OUT_ROOT = _capture_root(os.environ.get('SIM_OUT_ROOT'))


def with_language(settings=None, language=_UNSET):
    """A copy of the settings dict with the capture language applied:
    'language' in settings.json, plus developer mode for the
    pseudo-language 'en-XA', which needs it (the app matches that code
    exactly, so any casing of it is canonicalised to 'en-XA'). With no
    capture language and no explicit argument, a language the settings
    themselves carry is kept; an explicit language=None drops it."""
    result = dict(settings or {})
    code = LANGUAGE if language is _UNSET else language
    if code is None and language is _UNSET:
        code = result.get('language')
    code = str(code).strip() if code else None
    if code and code.lower() == 'en-xa':
        code = 'en-XA'
    if code:
        result['language'] = code
        if code == 'en-XA':
            result['developer'] = True
    elif language is not _UNSET:
        result.pop('language', None)
    return result


def apply_language(data, language=_UNSET):
    """Write the capture language into data/settings.json (a fresh file
    if none is there) and return data. Leaves the file alone when no
    language applies, so a scene keeps the settings it was given."""
    if language is _UNSET and LANGUAGE is None:
        return data
    path = Path(data) / 'settings.json'
    settings = read_json(path) if path.is_file() else {}
    path.parent.mkdir(parents=True, exist_ok=True)
    write_json(path, with_language(settings, language))
    return data


def out_dir(name, clean=False):
    """The output root's <name>/ (gitignored by default), emptied first
    if 'clean'."""
    out = OUT_ROOT / name
    if clean:
        shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True, exist_ok=True)
    return out


def compare(left, right):
    """The capture PNGs that differ between output roots left and right
    (resolved like SIM_OUT_ROOT), as sorted paths relative to the roots.
    A PNG missing on one side counts as differing; the list is empty
    when the roots hold identical captures. PNGs inside a capture's
    state (state, state-*, *-state, cache) are skipped: generated covers
    and caches there are keyed by the root's absolute path, so they
    differ between any two roots even when every capture is identical."""
    def pngs(root):
        root = _capture_root(root)
        if not root.is_dir():
            return {}
        found = {}
        for p in root.rglob('*.[pP][nN][gG]'):
            parts = p.relative_to(root).parts
            if any(part in ('state', 'cache') or part.startswith('state-') or part.endswith('-state')
                   for part in parts[:-1]):
                continue
            found[p.relative_to(root).as_posix()] = p
        return found

    a, b = pngs(left), pngs(right)
    return [name for name in sorted(set(a) | set(b))
            if name not in a or name not in b or a[name].read_bytes() != b[name].read_bytes()]


def books(folder, *fixtures):
    """A folder holding copies of the named fixture EPUBs."""
    folder.mkdir(parents=True, exist_ok=True)
    for name in fixtures:
        shutil.copyfile(FIXTURES / name, folder / name)
    return folder


def epub(path, title, author='Verso', series=None, index=None, subjects=(), chars=0, language='en', body=None,
         toc=None, cover=None):
    """A small original EPUB with the given metadata (Calibre's
    series fields when `series` is set, a dc:subject for each of `subjects`),
    padded to about `chars` characters of text for its length. `toc` is a
    list of (level, title, id) for a nested NCX pointing at ids in `body`.
    A list `body` makes one spine section per entry (text.xhtml, text1.xhtml,
    …; a toc id may name its file as 'text1.xhtml#id'), each padded to
    `chars` and stored uncompressed: crengine caches, and so lays out in
    part, only multi-section files of 30 KB or more. `cover` is a JPEG or PNG
    file, or the number of one of `cover_png`'s."""
    from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
    from xml.sax.saxutils import escape
    path.parent.mkdir(parents=True, exist_ok=True)
    meta = (f'<dc:title>{escape(title)}</dc:title><dc:creator>{escape(author)}</dc:creator>'
            f'<dc:language>{language}</dc:language><dc:identifier id="id">verso-{abs(hash((title, author)))}</dc:identifier>')
    meta += ''.join(f'<dc:subject>{escape(s)}</dc:subject>' for s in subjects)
    if series:
        meta += f'<meta name="calibre:series" content="{escape(series)}"/>'
        if index is not None:
            meta += f'<meta name="calibre:series_index" content="{index}"/>'
    if cover is not None:
        meta += '<meta name="cover" content="cover"/>'
        art, ext = (cover_png(cover), '.png') if isinstance(cover, int) else (Path(cover).read_bytes(), Path(cover).suffix)
    content = body if body is not None else f'<h1>{escape(title)}</h1><p>An original little book for captures.</p>'
    sections = content if isinstance(content, list) else [content]
    files = ['text.xhtml', *(f'text{i}.xhtml' for i in range(1, len(sections)))]
    spine_toc = ' toc="ncx"' if toc else ''
    entries = {
        'mimetype': b'application/epub+zip',
        'META-INF/container.xml': b'<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles>'
                                  b'<rootfile full-path="OPS/book.opf" media-type="application/oebps-package+xml"/>'
                                  b'</rootfiles></container>',
        'OPS/book.opf': (f'<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id">'
                         f'<metadata xmlns:dc="http://purl.org/dc/elements/1.1/" '
                         f'xmlns:opf="http://www.idpf.org/2007/opf">{meta}</metadata>'
                         f'<manifest>'
                         + ''.join(f'<item id="s{i}" href="{f}" media-type="application/xhtml+xml"/>'
                                   for i, f in enumerate(files))
                         + (f'<item id="cover" href="cover{ext}" media-type="image/{"png" if ext == ".png" else "jpeg"}"/>'
                            if cover is not None else '')
                         + ('<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>' if toc else '')
                         + f'</manifest><spine{spine_toc}>'
                         + ''.join(f'<itemref idref="s{i}"/>' for i in range(len(files)))
                         + '</spine></package>')
        .encode(),
    }
    for f, section in zip(files, sections):
        entries[f'OPS/{f}'] = (f'<html xmlns="http://www.w3.org/1999/xhtml"><head><title>{escape(title)}</title></head>'
                               f'<body>{section}{_padding(chars)}</body></html>').encode()
    if cover is not None:
        entries[f'OPS/cover{ext}'] = art
    if toc:
        points, depth = '', 0
        for n, (level, label, anchor) in enumerate(toc):
            points += '</navPoint>' * (depth - level + 1)
            points += (f'<navPoint id="p{n}" playOrder="{n + 1}"><navLabel><text>{escape(label)}</text></navLabel>'
                       f'<content src="{anchor if "#" in anchor else "text.xhtml#" + anchor}"/>')
            depth = level
        points += '</navPoint>' * depth
        entries['OPS/toc.ncx'] = ('<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head/>'
                                  f'<docTitle><text>{escape(title)}</text></docTitle><navMap>{points}</navMap></ncx>').encode()
    with ZipFile(path, 'w') as archive:
        for name, data in entries.items():
            info = ZipInfo(name, (2026, 1, 1, 0, 0, 0))
            info.compress_type = 0 if name == 'mimetype' or len(files) > 1 else ZIP_DEFLATED
            archive.writestr(info, data)
    return path


def cover_png(n, w=200, h=300):
    """A plain grayscale cover: a tone, a band and a block that vary with n."""
    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))

    background = 0xee - (n * 37) % 0x88
    band = (n * 53) % h
    block = (20 + (n * 29) % (w - 80), 40 + (n * 71) % (h - 120))
    rows = []
    for y in range(h):
        row = bytearray([background]) * w
        if band <= y < band + 24:
            row = bytearray([0x33]) * w
        if block[1] <= y < block[1] + 60:
            row[block[0]:block[0] + 60] = bytes([0x00 if n % 2 else 0xff]) * 60
        rows.append(b'\0' + bytes(row))
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 0, 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(b''.join(rows))) + chunk(b'IEND', b''))


def _padding(chars):
    """About `chars` characters of original filler text, in paragraphs."""
    paragraph = '<p>' + 'The lamps along the quay came on one by one as the tide turned. ' * 16 + '</p>'
    return paragraph * (chars // (len(paragraph) - 7))


def state(path, library=None, settings=None, files=None):
    """A fresh data folder. `library` (a folder or a list) goes into
    settings.json's library_folders; `files` maps file names to JSON.
    First-time setup counts as done unless `settings` says otherwise, and
    the Top Drawer shows the tiles it is given, without the Exit tile an old
    file gets.
    The capture language (SIM_LANGUAGE) is applied on top of it;
    `run()` applies it again at launch."""
    shutil.rmtree(path, ignore_errors=True)
    path.mkdir(parents=True)
    folders = [str(f) for f in (library if isinstance(library, (list, tuple)) else [library]) if f]
    write_json(path / 'settings.json', {'setup_done': True, 'exit_tile_offered': True,
                                        **({'library_folders': folders} if library is not None else {}),
                                        **with_language(settings)})
    for name, value in (files or {}).items():
        write_json(path / name, value)
    return path


def run(png, steps=(), data=None, library=None, *, size=None, device=None, screen=None, env=None,
        timeout=120, quiet=True, codes=(0,), language=_UNSET):
    """One headless simulator run: `steps` then a screenshot to `png`.
    `size` is ((w, h), dpi); `device` a DEVICES preset; `library` sets
    VERSO_BOOKS (a folder or a list). `language` defaults to the capture
    language (SIM_LANGUAGE) and is written into `data`'s settings.json
    before launching, `language=None` forcing no saved language; it
    needs a data folder. Returns `data`."""
    if language is not _UNSET or LANGUAGE is not None:
        if not data:
            raise ValueError('sim.run: a language needs a data folder to write it into (pass data=...)')
        apply_language(data, language)
    full = {k: v for k, v in os.environ.items() if not k.startswith('VERSO_')}
    full.update(VERSO_SIM_BATTERY='82', RUST_LOG='error')
    if data:
        full['VERSO_DATA'] = str(data)
    if library:
        full['VERSO_BOOKS'] = os.pathsep.join(map(str, library if isinstance(library, (list, tuple)) else [library]))
    if size:
        (w, h), dpi = size
        full.update(VERSO_SIM_SIZE=f'{w}x{h}', VERSO_SIM_DPI=str(dpi))
    full.update(env or {})
    args = [str(VERSO), *(['--device', device] if device else []), '--screenshot', str(png), *map(str, steps),
            *(['--screen', screen] if screen else [])]
    code = subprocess.run(args, env=full, cwd=ROOT, timeout=timeout,
                          stderr=subprocess.DEVNULL if quiet else None).returncode
    assert code in codes, f'{Path(png).name}: exit code {code}'
    return data


def wikipedia():
    """A local Wikipedia with original text: "mercury" has 10 matches,
    "nothing" none, and any other word redirects to an article. Returns the
    value for VERSO_WIKIPEDIA_URL."""
    text = 'This is original sample text for the captures, with sentences long enough to wrap on every screen. ' * 5

    def answer(language, query):
        words = query.get('srsearch')
        if words:
            titles = ['Greeting', f'{words} (song)', 'Salutation', 'Good morning']
            if words == 'mercury':
                titles = [f'Mercury ({kind})' for kind in (
                    'planet', 'element', 'mythology', 'band', 'album', 'car', 'newspaper', 'river', 'surname', 'film')]
            hits = [{'title': t, 'snippet': f'A line of the article about {t}, which is cut short'} for t in titles]
            if words != 'mercury':
                hits[0]['redirecttitle'] = words
            return {'search': [] if words == 'nothing' else hits}
        title = query['titles']
        extract = f'{title} is an article. {text}\n{text}\n\n\n== History ==\n=== Origins ===\n{text}\n== Uses ==\n{text}'
        return {'pages': [{'title': title, 'extract': extract,
                           'canonicalurl': f'https://{language}.wikipedia.org/wiki/{title.replace(" ", "_")}'}]}

    return _serve(lambda language, query: {'query': answer(language, query)}) + '/{lang}'


def translator():
    """A local Google Translate with original text, which finds everything to
    be English: "busy" is refused, "flaky" (which is Portuguese) every other
    time, and passages get several pages. Returns the value for VERSO_TRANSLATE_URL."""
    text = 'Dies ist ein eigener Beispieltext für die Aufnahmen, mit Sätzen, die auf jedem Bildschirm umbrechen. '
    asked = []

    def answer(_, query):
        words = query['q']
        asked.append(words)
        if words == 'busy' or words == 'flaky' and asked.count(words) % 2:
            return None
        answer = '\n'.join([text * 4] * 5) if len(words) > 60 else 'Übersetzung'
        return [[[answer, words]], None, 'pt' if words == 'flaky' else 'en']

    return _serve(answer) + '/translate'


def _serve(answer):
    """Serves `answer(path, parameters)` as JSON, or error 429 for None, and
    returns the server's address."""
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self, form=''):
            url = urlsplit(self.path)
            query = {k: v[0] for k, v in parse_qs(url.query + '&' + form).items()}
            reply = answer(url.path.strip('/'), query)
            body = json.dumps(reply).encode()
            self.send_response(429 if reply is None else 200)
            self.send_header('Content-Length', str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            self.do_GET(self.rfile.read(int(self.headers['Content-Length'])).decode())

        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f'http://127.0.0.1:{server.server_port}'


def opds_catalogs():
    """Serve the OPDS fixtures (`crates/verso/tests/fixtures/opds/`) on
    localhost, and return a catalogue saved in a capture's `catalogs.json`
    whose address is the first catalog's root. The fixtures are written for
    their own servers' addresses (Calibre's `192.168.1.20:8080`, Gutenberg's
    `www.gutenberg.org`), so each is served with its links rewritten onto
    this server: a named fixture is its own root (`/calibre.opds.xml` for
    calibre, likewise the others), and a link naming another fixture's root
    points at that fixture, so paging and sections walk between them. Search
    templates resolve the same way, and a query is answered with the
    Gutenberg search fixture. Returns the dict for `state(..., files=...)`'s
    `catalogs.json`."""
    import re
    from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

    FIXTURES_OPDS = FIXTURES / 'opds'
    # The fixture servers' own addresses, as their links spell them.
    ORIGINS = [
        'http://192.168.1.20:8080',
        'http://192.168.1.30:8083',
        'https://www.gutenberg.org',
        'https://standardebooks.org',
    ]
    # A fixture's own root path, as other fixtures link to it.
    ROOTS = {
        'calibre.opds.xml': '/opds',
        'calibre-web.opds.xml': '/opds',
        'cops.opds.xml': '/feed.php',
        'kavita.opds.xml': '/api/opds/example-key',
        'gutenberg-book.opds.xml': '/ebooks/84.opds',
        'gutenberg-search.opds.xml': '/ebooks/search.opds/',
        'standard-ebooks.opds.xml': '/feeds/opds',
    }

    def rewritten(name, base):
        text = (FIXTURES_OPDS / name).read_bytes().decode('utf-8', 'replace')
        for origin in ORIGINS:
            text = text.replace(origin, base)
        for fixture, root in ROOTS.items():
            if fixture != name:
                text = text.replace(root, '/' + fixture)
        # A remaining bare root (this fixture's own, or an unknown one):
        # its own root serves itself.
        text = text.replace('"/opds"', '"/' + name + '"').replace("'/opds'", "'/" + name + "'")
        text = text.replace('href="/opds"', 'href="/' + name + '"').replace('href="/opds/', 'href="/' + name + '/')
        return text.encode()

    def capture_feed(base):
        """A one-book feed for the book-sheet capture: a real cover link
        and EPUB/PDF acquisitions on this server."""
        return (
            '<feed xmlns="http://www.w3.org/2005/Atom">'
            '<title>Capture catalogue</title><id>urn:capture</id>'
            '<updated>2026-01-01T00:00:00Z</updated>'
            '<entry><title>The Capture Book</title><id>capture-book-1</id>'
            '<author><name>Capture Author</name></author>'
            '<summary type="text">A short original summary for the capture.</summary>'
            f'<link rel="http://opds-spec.org/acquisition" type="application/epub+zip" length="1048576" href="{base}/book.epub"/>'
            f'<link rel="http://opds-spec.org/acquisition" type="application/pdf" length="2097152" href="{base}/book.pdf"/>'
            f'<link rel="http://opds-spec.org/image/thumbnail" type="image/png" href="{base}/cover.png"/>'
            f'<link rel="http://opds-spec.org/image" type="image/png" href="{base}/cover.png"/>'
            '</entry></feed>'
        ).encode()

    def cover_png():
        """A small original 288x432 PNG cover (a dark banded pattern)."""
        import zlib
        w, h = 288, 432
        raw = bytearray()
        for y in range(h):
            raw.append(0)
            for x in range(w):
                if y < h // 3:
                    raw += bytes((230, 40, 40))
                elif y < 2 * h // 3:
                    raw += bytes((40, 230, 40))
                else:
                    raw += bytes((40, 40, 230))
        def chunk(tag, data):
            c = struct.pack('>I', len(data)) + tag + data
            return c + struct.pack('>I', zlib.crc32(tag + data) & 0xffffffff)
        return (b'\x89PNG\r\n\x1a\n'
                + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0))
                + chunk(b'IDAT', zlib.compress(bytes(raw)))
                + chunk(b'IEND', b''))

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            base = f'http://127.0.0.1:{self.server.server_port}'
            path = urlsplit(self.path).path
            if path == '/capture-sheet.xml':
                body = capture_feed(base)
                self.send_response(200)
                self.send_header('Content-Type', 'application/atom+xml;profile=opds-catalog')
                self.send_header('Content-Length', str(len(body)))
                self.end_headers()
                self.wfile.write(body)
                return
            if path == '/cover.png':
                body = cover_png()
                self.send_response(200)
                self.send_header('Content-Type', 'image/png')
                self.send_header('Content-Length', str(len(body)))
                self.end_headers()
                self.wfile.write(body)
                return
            if path in ('/book.epub', '/book.pdf'):
                # Half the book, then a stall, so a capture taken after
                # --settle shows the download in progress.
                total = 1048576 if path.endswith('epub') else 2097152
                self.send_response(200)
                self.send_header('Content-Type', 'application/epub+zip' if path.endswith('epub') else 'application/pdf')
                self.send_header('Content-Length', str(total))
                self.end_headers()
                try:
                    self.wfile.write(b'\x00' * (total // 2))
                    self.wfile.flush()
                    import time
                    time.sleep(120)
                except (BrokenPipeError, ConnectionResetError):
                    pass
                return
            name = path.strip('/').split('/')[0]
            if name not in ROOTS:
                name = 'gutenberg-search.opds.xml' if 'search' in path else 'calibre.opds.xml'
            body = rewritten(name, base)
            self.send_response(200)
            self.send_header('Content-Type', 'application/atom+xml;profile=opds-catalog')
            self.send_header('Content-Length', str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    root = f'http://127.0.0.1:{server.server_port}/calibre.opds.xml'
    return {'version': 1, 'catalogs': [{
        'id': 'sim-calibre', 'name': 'Sim catalogue', 'url': root,
        'username': '', 'password': '', 'preset': 'calibre',
    }]}


def kosync(record, delay=0.0):
    """A local kosync server whose every book has `record` (progress,
    percentage, device, device_id; `age` seconds old), answered after
    `delay` seconds; pushes are accepted. Returns the progress_sync settings
    that point at it, with sync On and both directions Automatic."""
    import hashlib
    import time

    class Handler(BaseHTTPRequestHandler):
        def reply(self, value):
            body = json.dumps(value).encode()
            self.send_response(200)
            self.send_header('Content-Length', str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            time.sleep(delay)
            if self.path.endswith('/users/auth'):
                return self.reply({'authorized': 'OK'})
            fields = {k: v for k, v in record.items() if k != 'age'}
            self.reply({**fields, 'document': self.path.rsplit('/', 1)[1],
                        'timestamp': int(time.time()) - record.get('age', 0)})

        def do_PUT(self):
            self.rfile.read(int(self.headers['Content-Length']))
            self.reply({'document': 'any', 'timestamp': int(time.time())})

        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return {'on': True, 'check': 'automatic', 'send': 'automatic', 'preset': 'other', 'address': f'http://127.0.0.1:{server.server_port}',
            'username': 'reader', 'key': hashlib.md5(b'password').hexdigest()}


def read_json(path):
    return json.loads(Path(path).read_text())


def write_json(path, value):
    Path(path).write_text(json.dumps(value, ensure_ascii=False))


def dictionary(root, name, words):
    """An original StarDict (XDXF) dictionary in root/dictionaries/<name>;
    `words` is a list of (headword, definition markup)."""
    folder = root / 'dictionaries' / name
    folder.mkdir(parents=True, exist_ok=True)
    data, index = b'', b''
    for word, text in words:
        value = text.encode()
        index += word.encode() + b'\0' + struct.pack('>II', len(data), len(value))
        data += value
    (folder / 'test.ifo').write_text("StarDict's dict ifo file\nversion=3.0.0\n" +
                                     f'bookname={name}\nwordcount={len(words)}\nidxfilesize={len(index)}\n'
                                     'idxoffsetbits=32\nsametypesequence=x\n')
    (folder / 'test.idx').write_bytes(index)
    (folder / 'test.dict').write_bytes(data)


def dictionary_catalog(folder, sizes=None, generated='2026-12-01'):
    """The packs of dist/dictionaries/packs.toml as a dictionary catalog in
    `folder`, signed with a throwaway key (needs minisign). `sizes` maps
    pack ids to download sizes; others get a few MB. Archives are named but
    not made. Returns the catalog and the key's path, for
    VERSO_DICTIONARY_KEY; serve it with `serve_dictionaries`."""
    import hashlib
    import tomllib
    spec = tomllib.loads((ROOT / 'dist/dictionaries/packs.toml').read_text())
    packs = []
    for p in spec['packs']:
        source = spec['sources'][p['source']]
        download = (sizes or {}).get(p['id'], 3_000_000 + len(p['id']) * 611_000)
        sha = hashlib.sha256(p['id'].encode()).hexdigest()
        packs.append({'id': p['id'], 'version': sha[:16], 'name': p['name'], 'description': p['description'],
                      'kind': p.get('kind', 'dictionary'), 'languages': {'from': p['from'], 'to': p['to']},
                      'variant': p.get('variant', 'full'), 'download': download, 'unpacked': download * 3,
                      'sha256': sha, 'archive': f"{p['id']}-{sha[:16]}.tar.gz", 'index_format': 2,
                      'licence': spec['licences'][source['licence']]['name'], 'attribution': source['attribution'],
                      'source_url': source['home'], 'min_app': '0.0.1'})
    catalog = {'format': 1, 'generated': generated, 'packs': sorted(packs, key=lambda p: p['id'])}
    folder.mkdir(parents=True, exist_ok=True)
    write_json(folder / 'catalog.json', catalog)
    key, secret = folder / 'catalog.pub', folder / 'catalog.key'
    subprocess.run(['minisign', '-G', '-W', '-f', '-p', key, '-s', secret], check=True, stdout=subprocess.DEVNULL)
    subprocess.run(['minisign', '-S', '-s', secret, '-m', folder / 'catalog.json', '-t',
                    f'verso-dictionaries {generated}'], check=True, stdout=subprocess.DEVNULL)
    return catalog, key


def serve_dictionaries(folder, catalog, stall=None, part=0.4):
    """Serves `folder`'s catalog.json and signature, and archives of
    `catalog`'s packs (zeros, so they fail the hash check); pack `stall`'s
    archive stops after `part` of it, so its row stays downloading. Returns
    the value for VERSO_DICTIONARY_URL."""
    import time
    sizes = {p['archive']: (p['id'], p['download']) for p in catalog['packs']}

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            name = urlsplit(self.path).path.strip('/')
            if name in ('catalog.json', 'catalog.json.minisig'):
                body = (Path(folder) / name).read_bytes()
                self.send_response(200)
                self.send_header('Content-Length', str(len(body)))
                self.end_headers()
                self.wfile.write(body)
                return
            if name not in sizes:
                self.send_response(404)
                self.end_headers()
                return
            pack, size = sizes[name]
            self.send_response(200)
            self.send_header('Content-Length', str(size))
            self.end_headers()
            sent = int(size * part) if pack == stall else size
            for start in range(0, sent, 1 << 20):
                self.wfile.write(bytes(min(1 << 20, sent - start)))
            self.wfile.flush()
            if sent < size:
                time.sleep(120)

        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f'http://127.0.0.1:{server.server_port}/catalog.json'


# ---- The Wi-Fi transfer page in a browser ----

class WebApp:
    """The Wi-Fi transfer page, served by a headless simulator held open
    (`--hold`) on the Wi-Fi transfer screen, for browser captures:

        data = sim.state(out / 'state/web', books)
        sim.screenshots(data, ['Screenshot 2026-12-09 14.32.10.png'])
        with sim.WebApp(data, books) as app, sim.Chrome() as page:
            ann = app.books()[0]['annotation_id']
            sim.highlights(data, ann, [{'quotation': 'A line worth keeping'}])
            page.goto(app.url, 390)
            page.shot(out / 'books-390.png')

    `transfer` is VERSO_SIM_TRANSFER (`code=none`: no sign-in). The
    annotation identity comes from the library the simulator scanned."""

    def __init__(self, data, library, port=18080, transfer='code=none'):
        self.data, self.library, self.port, self.transfer = Path(data), library, port, transfer
        self.url = f'http://127.0.0.1:{port}/'
        self.proc = None

    def __enter__(self):
        import time
        import urllib.request
        if LANGUAGE is not None:
            apply_language(self.data)
        env = {k: v for k, v in os.environ.items() if not k.startswith('VERSO_')}
        env.update(VERSO_SIM_BATTERY='82', RUST_LOG='error', VERSO_DATA=str(self.data),
                   VERSO_SIM_TRANSFER=self.transfer, VERSO_TRANSFER_PORT=str(self.port))
        if self.library:
            lib = self.library
            env['VERSO_BOOKS'] = os.pathsep.join(map(str, lib if isinstance(lib, (list, tuple)) else [lib]))
        self.proc = subprocess.Popen([str(VERSO), '--screenshot', str(self.data / 'kindle.png'), '--screen',
                                      'transfer', '--hold'], env=env, cwd=ROOT, stderr=subprocess.DEVNULL)
        deadline = time.monotonic() + 60
        while True:
            assert self.proc.poll() is None, f'simulator exited with {self.proc.returncode}'
            try:
                urllib.request.urlopen(self.url, timeout=1).read()
                break
            except OSError:
                assert time.monotonic() < deadline, 'the transfer page never answered'
                time.sleep(0.2)
        # The first listing waits for the library scan.
        while not self.books() and self.library and time.monotonic() < deadline:
            time.sleep(0.2)
        return self

    def __exit__(self, *exc):
        self.proc.terminate()
        self.proc.wait(timeout=20)

    def api(self, path):
        import urllib.request
        request = urllib.request.Request(self.url + path.lstrip('/'), headers={'X-Verso-Request': '1'})
        with urllib.request.urlopen(request, timeout=10) as response:
            return json.loads(response.read())

    def books(self):
        """The library's books from library.json (with `annotation_id`)."""
        path = self.data / 'library.json'
        return read_json(path)['books'] if path.exists() else []


def screenshots(data, names, source=FIXTURES / 'markdown-cover.png'):
    """Puts a copy of `source` in the Screenshots folder under each name."""
    folder = Path(data) / 'screenshots'
    folder.mkdir(parents=True, exist_ok=True)
    for name in names:
        shutil.copyfile(source, folder / name)


def highlights(data, book, records):
    """Writes annotation records and their manifest for the book whose
    annotation identity is `book`, replacing any before. Each record is a
    dict of the fields that differ from a plain yellow highlight:
    `quotation`, `note`, `chapter`, `created`, `style`, `color`, `kind`."""
    folder = Path(data) / 'annotations'
    folder.mkdir(parents=True, exist_ok=True)
    ids = []
    for i, fields in enumerate(records):
        rid = f'{book}-{i}'
        record = {'version': 1, 'id': rid, 'book': book, 'fingerprint': '',
                  'range': {'start': f'/body/p[{i + 1}]', 'end': f'/body/p[{i + 1}].10'},
                  'quotation': '', 'created': '2026-12-01 09:00:00', 'chapter': '', 'note': None,
                  'provenance': None, **fields}
        write_json(folder / f'{rid}.json', record)
        ids.append(rid)
    write_json(folder / f'book-{book}.json', {'version': 1, 'records': ids, 'sources': []})


CHROME = next((c for c in ('google-chrome', 'google-chrome-stable', 'chromium', 'chromium-browser')
               if shutil.which(c)), None)


class Chrome:
    """Headless Chrome driven over the DevTools protocol on a pipe
    (`--remote-debugging-pipe`: no WebSocket library needed), one tab.
    `goto(url, width)` loads a page at a CSS width (a phone below 600 px),
    `js(expr)` evaluates (awaiting promises), `click(selector)`,
    `wait(expr)` polls until truthy, and `shot(png)` saves the viewport
    (`full=True`: the whole page)."""

    def __init__(self):
        import tempfile
        assert CHROME, 'no Chrome or Chromium on PATH'
        self.profile = tempfile.TemporaryDirectory(prefix='verso-chrome-')
        to_chrome, self._out = os.pipe()
        self._in, from_chrome = os.pipe()
        # Chrome reads commands on fd 3 and writes replies on fd 4.
        self.proc = subprocess.Popen(
            ['sh', '-c', f'exec "$@" 3<&{to_chrome} 4>&{from_chrome}', 'chrome', CHROME, '--headless=new',
             '--remote-debugging-pipe', '--no-first-run', '--no-default-browser-check', '--hide-scrollbars',
             '--disable-gpu', f'--user-data-dir={self.profile.name}', 'about:blank'],
            pass_fds=(to_chrome, from_chrome), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        os.close(to_chrome)
        os.close(from_chrome)
        self._buf, self._next, self.session = b'', 0, None
        self.width, self.height = 1100, 800

    def __enter__(self):
        target = self.send('Target.createTarget', url='about:blank')['targetId']
        self.session = self.send('Target.attachToTarget', targetId=target, flatten=True)['sessionId']
        self.send('Page.enable')
        return self

    def __exit__(self, *exc):
        try:
            self.send('Browser.close', session=False)
        except Exception:
            pass
        try:
            self.proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.proc.kill()
        os.close(self._in)
        os.close(self._out)
        self.profile.cleanup()

    def _read(self):
        while b'\0' not in self._buf:
            chunk = os.read(self._in, 1 << 16)
            assert chunk, 'Chrome closed the pipe'
            self._buf += chunk
        message, self._buf = self._buf.split(b'\0', 1)
        return json.loads(message)

    def send(self, method, session=True, **params):
        self._next += 1
        message = {'id': self._next, 'method': method, 'params': params}
        if session and self.session:
            message['sessionId'] = self.session
        os.write(self._out, json.dumps(message).encode() + b'\0')
        while True:
            reply = self._read()
            if reply.get('id') == self._next:
                assert 'error' not in reply, f'{method}: {reply["error"]}'
                return reply.get('result', {})

    def size(self, width, height=None):
        """The viewport in CSS pixels; a phone (2x, touch) below 600 px."""
        phone = width < 600
        self.width, self.height = width, height or (844 if phone else 800)
        self.send('Emulation.setDeviceMetricsOverride', width=self.width, height=self.height,
                  deviceScaleFactor=2 if phone else 1, mobile=phone)
        self.send('Emulation.setTouchEmulationEnabled', enabled=phone)
        # A phone reports a coarse pointer, so (pointer: coarse) CSS applies.
        self.send('Emulation.setEmulatedMedia',
                  features=[{'name': 'pointer', 'value': 'coarse'}] if phone else [])

    def goto(self, url, width=None):
        if width:
            self.size(width)
        self.send('Page.navigate', url=url)
        self.wait('document.readyState === "complete"')

    def js(self, expression):
        result = self.send('Runtime.evaluate', expression=expression, awaitPromise=True, returnByValue=True)
        assert 'exceptionDetails' not in result, f'{expression}: {result["exceptionDetails"]}'
        return result['result'].get('value')

    def wait(self, expression, timeout=10):
        import time
        deadline = time.monotonic() + timeout
        while not self.js(f'!!({expression})'):
            assert time.monotonic() < deadline, f'timed out waiting for {expression}'
            time.sleep(0.1)
        time.sleep(0.15)  # A frame for layout and images.

    def click(self, selector):
        self.wait(f'document.querySelector({json.dumps(selector)})')
        self.js(f'document.querySelector({json.dumps(selector)}).click()')

    def shot(self, png, full=False):
        params = {'format': 'png'}
        if full:
            height = self.js('document.documentElement.scrollHeight')
            params.update(captureBeyondViewport=True,
                          clip={'x': 0, 'y': 0, 'width': self.width, 'height': height, 'scale': 1})
        import base64
        Path(png).parent.mkdir(parents=True, exist_ok=True)
        Path(png).write_bytes(base64.b64decode(self.send('Page.captureScreenshot', **params)['data']))


if __name__ == '__main__':
    if len(sys.argv) != 3:
        print('usage: python3 scripts/sim.py <root-a> <root-b>  # list PNGs that differ', file=sys.stderr)
        sys.exit(2)
    for value in sys.argv[1:]:
        if not _capture_root(value).is_dir():
            print(f'sim.py: no such capture root: {value} (resolved {_capture_root(value)})', file=sys.stderr)
            sys.exit(2)
    differing = compare(sys.argv[1], sys.argv[2])
    for name in differing:
        print(name)
    sys.exit(1 if differing else 0)
