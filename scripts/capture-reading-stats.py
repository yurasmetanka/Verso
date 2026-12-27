#!/usr/bin/env python3
"""Reading statistics: the Finished sheet's reading-time line and Book
Details' Reading stats block, then the Reading Stats pages over a history of
almost two years: Week, Month, Year, All time and Books with their panels, on
a PW5 upright; what each looks like with little or much to show; and the
pages again on a PW5 turned and on a 6" screen.

The books have drawn covers. To use pictures instead, set STATS_COVERS to a
folder with <slug>.jpg for the books of BOOKS below.

    cargo build && python3 scripts/capture-reading-stats.py
"""
import datetime
import os
from pathlib import Path
import struct
import zlib

import sim

OUT = sim.out_dir('reading-stats')
# More than the book's pages on any screen, then one past the end.
TO_THE_END = ['--key', 'next'] * 40
# 6 h 12 min over 8 days, 242 words/min.
STATS = {'read_secs': 6 * 3600 + 12 * 60, 'read_pages': 248, 'read_chars': 72_600, 'timed_secs': 3600,
         'sessions': 11, 'first_read': 1_795_000_000, 'days_read': 8, 'last_read_day': '2026-11-29'}

# slug: title, author, percent read, finished how many days ago.
BOOKS = {
    'moby-dick': ('Moby Dick', 'Herman Melville', 26, None),
    'hound-of-the-baskervilles': ('The Hound of the Baskervilles', 'Arthur Conan Doyle', 64, None),
    'wind-in-the-willows': ('The Wind in the Willows', 'Kenneth Grahame', 41, None),
    'mrs-dalloway': ('Mrs. Dalloway', 'Virginia Woolf', 100, 15),
    'treasure-island': ('Treasure Island', 'Robert Louis Stevenson', 100, 60),
    'sherlock-holmes': ('The Adventures of Sherlock Holmes', 'Arthur Conan Doyle', 18, None),
    'paper-moon-3': ('Paper Moon 3', 'A. Verso', 25, None),
    'emma': ('Emma', 'Jane Austen', 100, 120),
    'great-gatsby': ('The Great Gatsby', 'F. Scott Fitzgerald', 100, 170),
    'war-of-the-worlds': ('The War of the Worlds', 'H. G. Wells', 100, 220),
}
# The last 24 days up to today: (book, minutes, start hour) for each sitting.
RECENT = [
    [('moby-dick', 22, 21)], [('moby-dick', 55, 21)], [('moby-dick', 70, 20)],
    [('moby-dick', 40, 21), ('paper-moon-3', 32, 8)], [('mrs-dalloway', 64, 20)], [],
    [('mrs-dalloway', 58, 21)], [('mrs-dalloway', 71, 21)], [('mrs-dalloway', 36, 21)], [('paper-moon-3', 14, 22)],
    [], [('wind-in-the-willows', 66, 14)], [('wind-in-the-willows', 80, 10)], [('hound-of-the-baskervilles', 48, 21)],
    [('paper-moon-3', 12, 12)], [('hound-of-the-baskervilles', 44, 21)], [('hound-of-the-baskervilles', 62, 21)],
    [('sherlock-holmes', 35, 21), ('hound-of-the-baskervilles', 22, 9)],
    [('hound-of-the-baskervilles', 42, 20), ('paper-moon-3', 20, 9)], [('wind-in-the-willows', 58, 11)],
    [('paper-moon-3', 20, 8), ('wind-in-the-willows', 15, 21)], [('sherlock-holmes', 45, 21)],
    [('sherlock-holmes', 52, 21), ('hound-of-the-baskervilles', 18, 12)], [('sherlock-holmes', 24, 20)],
]


def drawn_cover(path, seed, w=300, h=450):
    """A cover of hills under a sun, in grays picked by `seed`."""
    sky, far, near = 235 - seed * 23 % 90, 150 - seed * 31 % 80, 70 - seed * 13 % 50
    sun = (60 + seed * 53 % 180, 90 + seed * 29 % 90, 34)
    rows = bytearray()
    for y in range(h):
        rows.append(0)
        for x in range(w):
            hill = 260 + (x * (seed % 5 + 2) // 7) % 60
            front = 340 - (x * (seed % 3 + 1) // 5) % 70
            inside = (x - sun[0]) ** 2 + (y - sun[1]) ** 2 < sun[2] ** 2
            rows.append(near if y > front else far if y > hill else 252 if inside else sky)

    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))

    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 0, 0, 0, 0))
                     + chunk(b'IDAT', zlib.compress(bytes(rows))) + chunk(b'IEND', b''))
    return path


def make_books(folder):
    pictures = os.environ.get('STATS_COVERS')
    for i, (slug, (title, author, _, _)) in enumerate(BOOKS.items()):
        given = Path(pictures) / f'{slug}.jpg' if pictures else None
        cover = given if given and given.exists() else drawn_cover(OUT / 'covers' / f'{slug}.png', i * 7 + 3)
        sim.epub(folder / f'{slug}.epub', title, author, cover=cover)


class History:
    """Sittings to write as the statistics files of a data folder."""

    def __init__(self, today=None):
        self.today = today or datetime.date.today()
        self.sessions = []

    def read(self, back, book, mins, hour=21, minute=18):
        """`mins` of `book`, `back` days ago."""
        day = self.today - datetime.timedelta(days=back)
        start = datetime.datetime(day.year, day.month, day.day, hour, minute, tzinfo=datetime.timezone.utc)
        self.sessions.append((day, int(start.timestamp()), book, mins))

    def write(self, state, ids, records):
        """`ids` are the library's ids by slug; `records` the books.json."""
        years = {}
        for day, start, book, mins in sorted(self.sessions):
            year = years.setdefault(day.year, [])
            year.append({'id': len(year) + 1, 'book_id': ids.get(book, book), 'date': day.isoformat(), 'start': start,
                         'end': start + mins * 60, 'tz_offset_mins': 0, 'secs': mins * 60, 'pages': mins * 2 // 3,
                         'chars': mins * 1250, 'timed_secs': mins * 60})
        for year, sessions in years.items():
            sim.write_json(state / 'stats' / f'{year}.json', {'version': 1, 'sessions': sessions})
        sim.write_json(state / 'stats' / 'books.json', {'version': 1, 'seeded': True, 'books': records})
        monday = self.today - datetime.timedelta(days=self.today.weekday())
        today = sum(m for d, _, _, m in self.sessions if d == self.today)
        week = sum(m for d, _, _, m in self.sessions if d >= monday)
        sim.write_json(state / 'stats' / 'summary.json', {
            'version': 1, 'date': self.today.isoformat(), 'today_secs': today * 60, 'today_pages': today * 2 // 3,
            'week_start': monday.isoformat(), 'week_secs': week * 60, 'week_pages': week * 2 // 3})


def almost_two_years(days=660):
    """RECENT, and before it most days, evenings above all."""
    history, long_ago = History(), list(BOOKS)
    for back, sittings in enumerate(reversed(RECENT)):
        for book, mins, hour in sittings:
            history.read(back, book, mins, hour)
    for back in range(len(RECENT), days):
        if back * 7 % 11 == 3 or back * 5 % 23 == 2:
            continue
        weekend = (history.today - datetime.timedelta(days=back)).weekday() >= 5
        book = 'moby-dick' if back % 5 < 3 or back > 400 else long_ago[1 + back // 9 % 9]
        history.read(back, book, 8 + back * 37 % 58 + (25 if weekend else 0), 21 if back % 4 else 14 + back % 3)
        if weekend and back % 2:
            history.read(back, 'hound-of-the-baskervilles', 20 + back % 30, 9)
        if back % 17 == 0:
            history.read(back, 'moby-dick', 12, 23)
    return history


def records(ids, today, extra=None):
    """books.json: every book's name and when it was finished."""
    out = {}
    for slug, (title, author, _, finished) in BOOKS.items():
        dates = [] if finished is None else [(today - datetime.timedelta(days=finished)).isoformat()]
        out[ids[slug]] = {'title': title, 'authors': author, 'finished': bool(dates), 'finished_dates': dates}
    return {**out, **(extra or {})}


class Stats:
    """A data folder with BOOKS scanned in and a history, on one screen."""

    def __init__(self, name, books, device='pw5', turned=False):
        w, h, dpi = sim.DEVICES[device]
        self.s = sim.Screen(h, w, dpi) if turned else sim.Screen(w, h, dpi)
        # The simulator turns its upright screen itself.
        self.size = ((w, h), dpi)
        self.name, self.books, self.turned = name, books, turned
        self.state = sim.state(OUT / 'state' / name, books, {'orientation': 'landscape'} if turned else None)
        self.shot('library', sim.tap(sim.library_button_center(self.s.size, dpi)), keep=False)
        library = sim.read_json(self.state / 'library.json')['books']
        slugs = {title: slug for slug, (title, *_) in BOOKS.items()}
        self.ids = {slugs[b['metadata']['title'] if 'metadata' in b else b['title']]: b['id'] for b in library}
        for slug, (_, _, percent, finished) in BOOKS.items():
            self.mark(self.ids[slug], percent, finished is not None)

    def mark(self, book_id, percent, finished=False):
        path = self.state / 'books' / f'{book_id}.json'
        path.parent.mkdir(exist_ok=True)
        saved = sim.read_json(path) if path.exists() else {}
        sim.write_json(path, {**saved, 'progress': percent * 100, 'finished': finished})

    def seed(self, history, extra=None, **settings):
        for old in (self.state / 'stats').glob('*.json'):
            old.unlink()
        history.write(self.state, self.ids, records(self.ids, history.today, extra))
        saved = sim.read_json(self.state / 'settings.json')
        goal = {'daily_goal_kind': 'time', 'daily_reading_goal_mins': 30, **settings}
        sim.write_json(self.state / 'settings.json', sim.with_language({**saved, **goal}))

    def shot(self, scene, steps=(), keep=True):
        png = OUT / f'{self.name}-{scene}.png'
        sim.run(png, steps, self.state, self.books, size=self.size)
        if not keep:
            png.unlink()

    def page(self, scene, *steps):
        """Reading Stats after `steps`."""
        opened = sim.tap(sim.stats_button_center(self.s.size, self.s.dpi))
        self.shot(scene, [*opened, *(arg for step in steps for arg in step)])

    # Where things are.

    def tab(self, index):
        """Week, Month, Year, All time or Books."""
        s, margin = self.s, self.s.mm(4.05)
        y = s.h - s.mm(sim.NAV_BAR_MM) - s.mm(9.0) / 2
        return s.tap(margin + (s.w - 2 * margin) * (2 * index + 1) / 10, y)

    def earlier(self):
        s = self.s
        return s.tap(s.w - s.mm(4.05) - s.mm(9.0) * 1.5 - s.mm(16.6), s.mm(4.25) + s.mm(4.5))

    def title(self):
        return self.s.tap(self.s.mm(12), self.s.mm(4.25) + self.s.mm(4.5))

    def bar(self, weekday):
        """A day of Week, by its name under the bar."""
        s, margin = self.s, self.s.mm(4.05)
        y = s.h - s.mm(sim.NAV_BAR_MM) - s.mm(9.0) - s.mm(8.5)
        return s.tap(margin + (s.w - 2 * margin) * (2 * weekday + 1) / 14, y)

    def goal(self):
        s = self.s
        return s.swipe(s.w / 2, s.h * 0.6, s.w / 2, s.h * 0.3)

    def day(self, day):
        """A day of Month, upright on a PW5."""
        lead = day.replace(day=1).weekday()
        i = lead + day.day - 1
        rows = (lead + (day.replace(day=28) + datetime.timedelta(days=4)).replace(day=1).toordinal()
                - day.replace(day=1).toordinal() + 6) // 7
        step = min(212, 1062 // rows)
        return self.s.tap(124 + i % 7 * 164.7, 296 + i // 7 * step + step / 2)

    def book(self, row):
        """A row of Books."""
        s = self.s
        return s.tap(s.mm(25), s.mm(13.25) + s.mm(1.35) + (row + 0.5) * s.mm(14.2))


def pages(stats):
    """The five pages and their panels."""
    today = datetime.date.today()
    read = [day for day in range(today.weekday() + 1) if RECENT[-1 - today.weekday() + day]]
    longest = max(read, key=lambda day: sum(m for _, m, _ in RECENT[-1 - today.weekday() + day]))
    stats.page('week')
    stats.page('week-day', stats.bar(longest))
    stats.page('week-goal', stats.goal())
    stats.page('month', stats.tab(1))
    if not stats.turned and stats.s.dpi == 300:
        two = next(b for b in range(1, 24) if len(RECENT[-1 - b]) == 2 or b == 23)
        stats.page('month-day', stats.tab(1), stats.day(today - datetime.timedelta(days=two)))
    stats.page('year', stats.tab(2))
    stats.page('all-time', stats.tab(3))
    stats.page('books', stats.tab(4))
    stats.page('books-book', stats.tab(4), stats.book(1))
    stats.page('books-filter', stats.tab(4), stats.title())


def edges(stats):
    """Little to show, or much of it."""
    today = datetime.date.today()
    # Nothing read this week, and no goal.
    history = History()
    for back in range(today.weekday() + 1, 40):
        history.read(back, 'emma', 15 + back % 40)
    stats.seed(history, daily_reading_goal_mins=0)
    stats.page('edge-empty-week')
    stats.page('edge-last-week', stats.earlier())
    stats.page('edge-no-goal-month', stats.tab(1), stats.earlier())
    stats.page('edge-one-year', stats.tab(3))
    # One book all week, with a very long title, deleted since.
    history = History()
    for back in range(0, 12):
        history.read(back, 'gone', 25 + back * 13 % 50, 21)
    long = {'gone': {'title': 'The Strange and Surprising Adventures of Robinson Crusoe, of York, Mariner',
                     'authors': 'Daniel Defoe', 'finished': False, 'finished_dates': []}}
    stats.seed(history, long, daily_goal_kind='pages', daily_reading_goal_pages=30)
    stats.page('edge-long-title')
    stats.page('edge-long-title-goal', stats.goal())
    stats.page('edge-removed-book', stats.tab(4), stats.book(0))
    # Six books on one day, the first months, and four years.
    history = almost_two_years(1300)
    for i, book in enumerate(['emma', 'great-gatsby', 'war-of-the-worlds', 'treasure-island', 'moby-dick']):
        history.read(0, book, 9 + 7 * i, 9 + i)
    stats.seed(history, long)
    stats.page('edge-many-books', stats.bar(today.weekday()))
    stats.page('edge-four-years', stats.tab(3))
    # February 2027 has four weeks, August 2026 six.
    for weeks, month in ((6, (2026, 8)), (4, (2027, 2))):
        back = (today.year - month[0]) * 12 + today.month - month[1]
        if 0 < back < 42:
            stats.page(f'edge-{weeks}-weeks', stats.tab(1), *[stats.earlier()] * back)
    for old in (stats.state / 'stats').glob('*.json'):
        old.unlink()
    for book_id in stats.ids.values():
        stats.mark(book_id, 0)
    stats.page('edge-no-history')


def finished_and_details(books):
    """The Finished sheet and Book Details of a book with statistics. The
    sheet comes first, so Book Details shows the book finished."""
    for device in ('pw6', 'basic-167'):
        s = sim.Screen(*sim.DEVICES[device])
        state = sim.run(OUT / f'{device}-opened.png', s.open_book(), sim.state(OUT / 'state' / device, books), books,
                        device=device)
        book_id = sim.read_json(state / 'library.json')['books'][0]['id']
        path = state / 'books' / f'{book_id}.json'
        saved = sim.read_json(path) if path.exists() else {}
        sim.write_json(path, {**saved, 'stats': STATS})
        sim.run(OUT / f'finished-{device}.png', [*s.open_book(), *TO_THE_END], state, books, device=device)
        library = sim.tap(sim.library_button_center(s.size, s.dpi))
        cell = sim.grid_cell_center(s.size, s.dpi, 0, 0)
        # Open, Details, Mark unfinished, Select, Move, Delete.
        details = sim.menu_point(s.size, s.dpi, cell, 6, 1)
        sim.run(OUT / f'details-{device}.png', [*library, *sim.hold(cell), *sim.tap(details)], state, books,
                device=device)


def main():
    one = OUT / 'books-one'
    sim.epub(one / 'harbour.epub', 'The Quiet Harbour', 'A. Verso', chars=6000)
    finished_and_details(one)
    books = OUT / 'books'
    make_books(books)
    for name, device, turned in (('pw5', 'pw5', False), ('pw5-turned', 'pw5', True), ('6in', 'basic-167', False)):
        stats = Stats(name, books, device, turned)
        stats.seed(almost_two_years())
        pages(stats)
        if name == 'pw5':
            edges(stats)
    print(OUT)


if __name__ == '__main__':
    main()
