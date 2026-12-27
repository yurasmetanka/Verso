#!/usr/bin/env python3
"""Simulator screenshots of PDFs and comics in the reader: each view, the
View panel and dark mode, on the PW6 in portrait.

Run cargo build first. Outputs live in gitignored screenshots/pdf/. The view
is picked in the View panel, as a reader would.
"""
import sys

import sim

OUT = sim.out_dir('pdf')
S = sim.Screen(*sim.DEVICES['pw6'])

# The reader menu (a tap in the middle of the page), then its first tile, View.
MENU = S.tap(S.w / 2, S.h / 2)
PAGE_VIEW = S.menu_tile('text', 'pdf')
COMIC_VIEW = S.menu_tile('text', 'comic')


# On the page beside the panel: closes it.
PAGE = S.tap(S.w / 4, S.mm(30.0))


def view(name, comic=False):
    """Open the panel, pick a view and close the panel."""
    return [*MENU, *(COMIC_VIEW if comic else PAGE_VIEW), *S.view_panel(name, comic), *PAGE]


NEXT = ['--key', 'next']
# The menu's Search, a query and its first result (as in capture-top-drawer.py).
SEARCH = [*S.menu_tile('search', 'pdf'), '--text', '7', '--edit', 'submit']
FIRST_RESULT = S.tap(S.w / 2, 520)
# The bookmark corner (top right), then the menu's Notes.
BOOKMARK = S.tap(S.w - S.mm(4.0), S.mm(4.0))
NOTES = [*MENU, *S.menu_tile('notes', 'pdf')]

SCENES = {
    # name: (fixture, settings, steps)
    # A body page of a book with wide margins, cropped and not.
    'text-page': ('text.pdf', {}, [*NEXT, *NEXT]),
    'text-uncropped': ('text.pdf', {}, [*NEXT, *NEXT, *MENU, *PAGE_VIEW, *S.view_panel('crop'), *PAGE]),
    'odd-even-page2': ('odd-even.pdf', {}, NEXT),
    # Untitled: the footer names it by its file.
    'columns-page': ('columns.pdf', {}, []),
    'columns-width': ('columns.pdf', {}, view('width')),
    'columns-width-part2': ('columns.pdf', {}, [*view('width'), *NEXT]),
    'columns-columns': ('columns.pdf', {}, view('columns')),
    'columns-columns-part2': ('columns.pdf', {}, [*view('columns'), *NEXT]),
    'panel': ('columns.pdf', {}, [*MENU, *PAGE_VIEW, *S.view_panel('columns')]),
    'menu': ('text.pdf', {}, MENU),
    'image': ('image.pdf', {}, []),
    'dark-text': ('text.pdf', {'dark_mode': True}, [*NEXT, *NEXT]),
    'dark-image': ('image.pdf', {'dark_mode': True}, []),
    'dark-panel': ('columns.pdf', {'dark_mode': True}, [*MENU, *PAGE_VIEW]),
    # Search in Width: page 7's number sits in its bottom part.
    'search-results': ('text.pdf', {}, [*view('width'), *MENU, *SEARCH]),
    'search-hit': ('text.pdf', {}, [*view('width'), *MENU, *SEARCH, *FIRST_RESULT]),
    # Page bookmarks: words on a text page, none on a scan.
    'bookmarks': ('text.pdf', {}, [*NEXT, *NEXT, *BOOKMARK, *NEXT, *BOOKMARK, *NOTES]),
    'bookmark-scan': ('image.pdf', {}, [*BOOKMARK, *NOTES]),
    # Comics: Whole page, the two-page spread (page 3) in Columns, left then
    # right, dark mode leaving the page as it is, and the menu without
    # search and Contents.
    'comic-page': ('comic.cbz', {}, NEXT),
    'comic-spread-columns': ('comic.cbz', {}, [*NEXT, *NEXT, *view('columns', comic=True)]),
    'comic-spread-columns-right': ('comic.cbz', {}, [*NEXT, *NEXT, *view('columns', comic=True), *NEXT, *NEXT]),
    'comic-dark': ('comic.cbz', {'dark_mode': True}, NEXT),
    'comic-menu': ('comic.cbz', {}, MENU),
    # Panels: a fixture page's first panel, then one stepped in (the second
    # of the 3x3 grid) and View with Panels chosen.
    'comic-panels': ('panels.cbz', {}, view('panels', comic=True)),
    'comic-panel-zoom': ('panels.cbz', {}, [*view('panels', comic=True), *NEXT]),
    'comic-panels-view': ('panels.cbz', {}, [*view('panels', comic=True), *MENU, *COMIC_VIEW]),
    # Grid: page 2's first quarter, the next one across, and View.
    'comic-grid': ('comic.cbz', {}, [*NEXT, *view('grid', comic=True)]),
    'comic-grid-step': ('comic.cbz', {}, [*NEXT, *view('grid', comic=True), *NEXT]),
    'comic-grid-view': ('comic.cbz', {}, [*NEXT, *view('grid', comic=True), *MENU, *COMIC_VIEW]),
    # A long-press on the splash page (no panels) zooms into the pressed
    # quarter, bottom right, and a second one goes back to Page.
    'comic-grid-long-press': ('panels.cbz', {}, [*NEXT, *NEXT, *NEXT, *S.long_press(S.w * 0.8, S.h * 0.8)]),
    'comic-grid-long-press-back': (
        'panels.cbz',
        {},
        [*NEXT, *NEXT, *NEXT, *S.long_press(S.w * 0.8, S.h * 0.8), *S.long_press(S.w / 2, S.h / 2)],
    ),
    # Right to left turned on in View.
    'comic-rtl-view': ('panels.cbz', {}, [*MENU, *COMIC_VIEW, *S.view_panel('rtl', comic=True)]),
}


def main():
    only = sys.argv[1:]  # Optional: capture only names containing one of these.
    for name, (fixture, settings, steps) in SCENES.items():
        if only and not any(o in name for o in only):
            continue
        books = sim.books(OUT / 'books' / name, fixture)
        state = sim.state(OUT / 'state' / name, books, settings)
        sim.run(OUT / (name + '.png'), ['--book', books / fixture, *steps], state, books, device='pw6')
    print(OUT)


if __name__ == '__main__':
    main()
