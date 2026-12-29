#!/usr/bin/env python3
"""The library's Search and the keyboard, on a Paperwhite 5: the newest books
with and without earlier searches, as you type, the keyboard away, the panel,
nothing found, a book's menu, Ukrainian keys and the globe's list. Then
landscape and a 6" Basic, every language's keys, a search opened in a folder,
and Search's keyboard on Settings' pages.

Also writes a 10,000-entry cached index for timing on a Kindle (large-state).
Run cargo build first. Outputs and isolated state remain in screenshots/search.
All EPUB contents come from the project's original reader fixture.
"""
import copy
import os
from xml.sax.saxutils import escape
import zipfile

import sim

out = sim.out_dir("search", clean=True)
root = out / "fixtures/Library"
base = sim.FIXTURES / "reader.epub"
for i in range(30):
    folder = root / ("Fiction/Nested" if i < 20 else "Other")
    folder.mkdir(parents=True, exist_ok=True)
    title = f"The Quiet Journey {i:02}" if i < 26 else f"Легенды и мифы {i:02}"
    if i == 25:
        title = "Stille rejse æøå"
    author = "Verso contributors" if i < 26 else "Николай Кун"
    destination = folder / f"Fixture {i:02}.epub"
    with zipfile.ZipFile(base) as source, zipfile.ZipFile(destination, "w") as target:
        for item in source.infolist():
            data = source.read(item.filename)
            if item.filename.endswith(".opf"):
                text = data.decode().replace("Verso reader test", escape(title)).replace("Verso contributors", escape(author))
                text = text.replace("verso-reader-test", f"verso-search-{i}")
                if i == 25:
                    text = text.replace("<dc:language>en", "<dc:language>da-DK")
                if i >= 26:
                    text = text.replace("<dc:language>en", "<dc:language>ru")
                data = text.encode()
            target.writestr(item, data)
    os.utime(destination, (1_700_000_000 + i, 1_700_000_000 + i))

BEFORE = {"library": ["quiet journey", "Николай Кун", "rejse", "verso", "fixture 07"]}
LAYOUTS = ["en", "de", "es", "da", "no", "sv", "ru", "uk", "ar", "he"]
PW5 = sim.Screen(*sim.DEVICES["pw5"])
LAND = sim.Screen(PW5.h, PW5.w, PW5.dpi)
SMALL = sim.Screen(*sim.DEVICES["basic-167"])


def capture(name, steps=(), screen=PW5, folder=None, typed=BEFORE, layouts=("en", "uk"), start=None, device="pw5"):
    """`steps` in Search on `screen`, opened on Home or in `folder`."""
    files = {"library-navigation.json": {"folder": str(folder) if folder else None, "folder_pages": {}}}
    if typed:
        files["typed.json"] = typed
    settings = {"keyboard_layouts": list(layouts), "orientation": "landscape" if screen.w > screen.h else "portrait"}
    state = sim.state(out / "state" / name, root, settings, files)
    if start is None:
        library = sim.tap(sim.library_button_center(screen.size, screen.dpi)) if folder else []
        steps = [*library, *sim.tap(sim.search_button_center(screen.size, screen.dpi)), *steps]
    return sim.run(out / f"{name}.png", steps, state, root, device=device, screen=start, quiet=False)


hide = ["--edit", "submit"]
title = sim.tap(sim.library_title_center(PW5.size, PW5.dpi))
first = sim.list_row_center(PW5.size, PW5.dpi, 0)
find = ["--text", "journey"]

state = capture("searched-before")
capture("none-before", typed=None)
capture("searched-again", PW5.searched_before(1, covers=True))
capture("lately-in-folder", folder=root / "Fiction")
capture("lately-book-menu", sim.hold((PW5.w / 2 + PW5.mm(5), PW5.mm(30))))
capture("before-keyboard-away", hide)
capture("searched-before-held", PW5.searched_before(1, hold=True, covers=True))
capture("as-you-type", find)
capture("keyboard-away", [*find, *hide])
capture("page-2", [*find, *hide, *PW5.swipe(1100, 800, 200, 800)])
capture("panel", [*find, *hide, *title])
capture("panel-in-folder", [*find, *title], folder=root / "Fiction")
capture("in-folder", ["--text", "Кун", *hide], folder=root / "Fiction")
capture("in-folder-all-books", ["--text", "Кун", *title, *PW5.panel_tile(31.8, [9.0], bar=23.4)], folder=root / "Fiction")
capture("nothing-found", ["--text", "no such book"])
capture("book-menu", [*find, *sim.hold(first)])
capture("select", [*find, *hide, *sim.hold(first), *sim.tap(sim.held_tile(PW5.size, PW5.dpi, "Select", sim.BOOK_ACTIONS))])
capture("filename", ["--text", "Fixture 29", *hide])
capture("russian", ["--text", "ЛЕГЕНДЫ"], layouts=("en", "ru"), typed={**BEFORE, "keyboard": "ru"})
capture("globe-tap", PW5.key("globe"))
capture("globe-list", PW5.key("globe", hold=True))
capture("globe-list-one-on", PW5.key("globe"), layouts=("en",))
capture("globe-list-turned-on", [*PW5.key("globe", hold=True), *PW5.language(3)])
capture("symbols", PW5.key("symbols"))
for code in LAYOUTS:
    capture(f"keys-{code}", ["--text", "мавка"] if code == "uk" else [], layouts=LAYOUTS, typed={**BEFORE, "keyboard": code})

for name, screen, device in [("landscape", LAND, "pw5"), ("small", SMALL, "basic-167"),
                             ("small-landscape", sim.Screen(SMALL.h, SMALL.w, SMALL.dpi), "basic-167")]:
    capture(f"{name}-before", screen=screen, device=device)
    capture(f"{name}-none-before", typed=None, screen=screen, device=device)
    capture(f"{name}-before-away", hide, screen=screen, device=device)
    capture(f"{name}-typing", find, screen=screen, device=device)
    capture(f"{name}-away", [*find, *hide], screen=screen, device=device)
    capture(f"{name}-globe-list", [*find, *screen.key("globe", hold=True)], screen=screen, device=device)

capture("settings-search", ["--text", "dark"], start="settings/search")

# Cached-only fixtures: intentionally offline paths, no source EPUB access needed.
OFFLINE = "/mnt/us/verso/phase7-check/offline-fixture"
index = sim.read_json(state / "library.json")
for name, count in [("large-state", 10_000), ("thousand-state", 1000)]:
    fixture = {"version": index["version"], "books": []}
    for i in range(count):
        book = copy.deepcopy(index["books"][i % len(index["books"])])
        book.update(id=f"fixture-{i}", legacy_id=f"fixture-{i}", path=f"{OFFLINE}/Group{i%20}/Book {i:05}.epub",
                    cover={"Unavailable": "fixture"})
        book["metadata"]["title"] += f" {i:05}"
        fixture["books"].append(book)
    sim.state(out / name, OFFLINE, files={"library.json": fixture})
sim.run(out / "thousand-books.png", [*sim.tap(sim.search_button_center(PW5.size, PW5.dpi)), *find],
        out / "thousand-state", device="pw5", quiet=False)
print("captured", sorted(p.name for p in out.glob("*.png")))
