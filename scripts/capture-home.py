#!/usr/bin/env python3
"""Reproducible headless Home captures, using only original EPUB fixtures.

Run cargo build first. Output and temporary state stay under screenshots/home.
Home shows what `books/<id>.json` say, so each scene indexes the library once,
writes the records and starts again. `--first` keeps what an older
installation's first start shows too.
"""
import datetime
import json
import os
import shutil
import sys
import time

import sim

OUT = sim.out_dir("home", clean=True)
PW5 = sim.Screen(*sim.DEVICES["pw5"])
SYNOPSIS = ("A quiet story of a summer by the water, and of the people who come back to it every year. Nothing much "
            "happens there, and that is the point: the boats go out, the lamps come on along the quay, and somebody "
            "always leaves a letter unfinished. Then one winter the lighthouse stays dark, and the whole village has "
            "to say what it saw.")
TITLES = {
    1: "Quiet Harbour",
    2: "The Lamps Along the Quay and Other Stories",
    3: "The Lamps Along the Quay, the Letters That Were Never Sent, and Everything the Sea Gave Back",
}


def record(opened, *flags, percent=43, **info):
    """A book opened at `opened`: "finished", "pinned", "unread" (no
    position), or read to `percent` with `info` as its reading details."""
    state = dict(last_opened=opened, finished="finished" in flags, pinned_at=opened if "pinned" in flags else 0)
    if "unread" not in flags:
        state.update(position="fixture-anchor", page=3, progress=percent * 100, reading_info=info or None)
    return state


def novel(head, percent, minutes, page, pages=320, tail=""):
    marks = [[n * 10_000 // 14, 1 if n in (4, 9) else 2] for n in range(1, 14)]
    return dict(percent=percent, chapter_head=head, chapter_tail=tail, left=12, page_total=f"{page} / {pages}",
                main_page=page, main_pages=pages, chapter_minutes=14, book_minutes=minutes, marks=marks)


def pages(page, count):
    """What a comic has: pages, no chapters and no reading speed."""
    return dict(percent=page * 100 // count, page_total=f"{page} / {count}", main_page=page, main_pages=count)


def library(name, titles, series=None):
    """One small book for each title, the first the newest. `series` numbers
    the first one, which then has no author, as many comics do."""
    folder = OUT / "fixtures" / name
    now = time.time()
    for i, title in enumerate(titles):
        author = ("Ada Lovelace", "Leo Marsh", "Iris Vane")[i % 3]
        path = sim.epub(folder / f"{i}.epub", title, author=author, series=series if i == 0 else None, index=4)
        os.utime(path, (now - i * 86_400 * 3,) * 2)
    return folder


def scene(name, books, records=(), synopsis=None, settings=None, device="pw5", orientation="portrait", steps=(),
          no_author=False):
    """`records` go to the books in their order. `synopsis` is the first
    book's, saved as the reading thread would."""
    state = sim.state(OUT / "state" / name, books, {"orientation": orientation, "daily_reading_goal_mins": 30,
                                                      **(settings or {})})
    first = OUT / f"{name}-first.png"
    sim.run(first, [], state, books, device=device)
    if "--first" not in sys.argv:
        first.unlink()
    index = json.loads((state / "library.json").read_text())
    by_name = {b["path"].rsplit("/", 1)[1]: b for b in index["books"]}
    for i, saved in enumerate(records):
        path = state / "books" / f"{by_name[f'{i}.epub']['id']}.json"
        path.parent.mkdir(exist_ok=True)
        sim.write_json(path, saved)
    # 24 of a goal of 30 minutes read today, for the Stats button.
    today = datetime.date.today()
    monday = today - datetime.timedelta(days=today.weekday())
    (state / "stats").mkdir(exist_ok=True)
    sim.write_json(state / "stats/summary.json", dict(version=1, date=str(today), today_secs=24 * 60, today_pages=20,
                                                      week_start=str(monday), week_secs=24 * 60, week_pages=20))
    if no_author:
        by_name["0.epub"]["metadata"].update(authors="", creators=[])
    if synopsis:
        book = by_name["0.epub"]
        book["metadata"]["synopsis"] = True
        sim.write_json(state / "home-synopsis.json", dict(id=book["id"], text=synopsis, stamp=book["stamp"]))
    sim.write_json(state / "library.json", index)
    (state / "home.json").unlink(missing_ok=True)
    sim.run(OUT / "warm.png", [], state, books, device=device)  # Builds the summary.
    (OUT / "warm.png").unlink()
    sim.run(OUT / f"{name}.png", steps, state, books, device=device)
    return state


OTHERS = ["The Long Way", "Notes from the Second Winter", "Field Guide", "Letters"]
READING = [record(9, **novel("Part One: The Harbour in Winter", 43, 450, 138, tail=" · IV")),
           record(8, **novel("The Crossing", 71, 95, 201)),
           record(7, "finished", "pinned"),
           record(6, "unread"),
           record(5, **pages(18, 190))]


def populated():
    books = library("novel", [TITLES[1], *OTHERS])
    scene("novel", books, READING, SYNOPSIS)
    for kind in ({"orientation": "landscape"}, {"device": "basic-167"},
                 {"device": "basic-167", "orientation": "landscape"}, {"device": "scribe"}):
        scene("-".join(["novel", *kind.values()]), books, READING, SYNOPSIS, **kind)
    scene("novel-dark", books, READING, SYNOPSIS, settings={"dark_mode": True})
    scene("novel-pressed", books, READING, SYNOPSIS,
          steps=["--press", ",".join(str(round(v)) for v in sim.home_row_center(PW5.size, PW5.dpi, 0))])
    comic = library("manga", ["Paper Lanterns 04", *OTHERS], series="Paper Lanterns")
    scene("manga", comic, [record(9, **pages(18, 190)), *READING[1:]], no_author=True)
    # The settings: the current book alone, and no reading on the Stats button.
    scene("current-only", books, READING, SYNOPSIS, settings={"home_recent_books": False, "home_reading_stats": False})
    # A pinned book is first, large when nothing is in progress.
    scene("none-in-progress", books, [record(9, "finished"), *READING[2:4]])


def titles():
    """Titles of one to three lines, with a synopsis and without one, over
    fewer and fewer rows."""
    for lines, title in TITLES.items():
        rows = 3 - lines
        books = library(f"title-{lines}", [title, *OTHERS[:rows]])
        scene(f"title-{lines}-synopsis", books, READING[:rows + 1], SYNOPSIS)
        scene(f"title-{lines}-landscape", books, READING[:rows + 1], SYNOPSIS, orientation="landscape")
        scene(f"title-{lines}-none", books, READING[:rows + 1])
    books = library("three-rows", [TITLES[3], *OTHERS[:3]])
    scene("three-rows", books, READING[:4], "A short one.")


def without_books():
    started = library("nothing-started", [TITLES[1], *OTHERS])
    scene("nothing-started", started, synopsis=SYNOPSIS)
    scene("nothing-started-landscape", started, orientation="landscape")
    empty = OUT / "fixtures/None/Empty"
    empty.mkdir(parents=True)
    for kind in ({}, {"orientation": "landscape"}, {"device": "basic-167"}):
        name = "-".join(["no-books", *kind.values()])
        device = kind.pop("device", "pw5")
        state = sim.state(OUT / "state" / name, empty.parent, kind)
        sim.run(OUT / f"{name}.png", [], state, device=device)
    # Its rows: Wi-Fi transfer, and Settings on the library folders.
    folders = sim.tap(sim.home_row_center(PW5.size, PW5.dpi, 1))
    sim.run(OUT / "no-books-folders.png", folders, OUT / "state/no-books", device="pw5")
    catalog = [dict(id="one", name="Catalogue", url="http://127.0.0.1:9/opds", username="", password="",
                    preset="other")]
    state = sim.state(OUT / "state/no-books-catalog", empty.parent, files={"catalogs.json": {"version": 1, "catalogs": catalog}})
    sim.run(OUT / "no-books-catalog.png", [], state, device="pw5")
    missing = sim.state(OUT / "state/missing", "/mnt/us/Gone")
    sim.run(OUT / "missing-folder.png", [], missing, device="pw5")


def bar():
    """The bottom bar's other places."""
    state = OUT / "state/novel"
    for name, center in [("library", sim.library_button_center), ("search", sim.search_button_center),
                         ("stats", sim.stats_button_center)]:
        sim.run(OUT / f"bar-{name}.png", sim.tap(center(PW5.size, PW5.dpi)), state, device="pw5")


if __name__ == "__main__":
    populated()
    titles()
    without_books()
    bar()
    shutil.rmtree(OUT / "fixtures")
    print("captured", sorted(p.name for p in OUT.glob("*.png")))
