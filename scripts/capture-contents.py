#!/usr/bin/env python3
"""Contents with folding sections: a long three-level table opened inside a
part (folded to the top level, the current part unfolded and marked), another
part unfolded with its arrow, and the same on a 6" screen; a part left out of
progress (gray) with its panel open, on both sides; the choice for footnotes;
a short and a long footnote over its page, on both sides and in landscape;
a PDF's bar; the way back with its cross after a jump.

Run cargo build first. Outputs go to gitignored screenshots/contents/.

    python3 scripts/capture-contents.py
"""
import shutil
from pathlib import Path
import sim

OUT = sim.out_dir('contents', clean=True)


def book():
    """8 parts of 6 chapters of 3 sections: a 200-entry table and its text."""
    text = '<p>' + 'The lamps along the quay came on one by one as the tide turned. ' * 6 + '</p>'
    html, toc = '', []
    for p in range(1, 9):
        toc.append((1, f'Part {p} · The Harbour Years', f'p{p}'))
        html += f'<h1 id="p{p}">Part {p}</h1>{text}'
        for c in range(1, 7):
            toc.append((2, f'{p}.{c} Notes on the Crossing', f'p{p}c{c}'))
            html += f'<h2 id="p{p}c{c}">{p}.{c}</h2>{text}'
            for s in range(1, 4):
                toc.append((3, f'{p}.{c}.{s} Morning Watch', f'p{p}c{c}s{s}'))
                html += f'<h3 id="p{p}c{c}s{s}">{p}.{c}.{s}</h3>{text * 2}'
    return html, toc


def footnotes():
    """A page that begins with the numbers of a short and of a long note."""
    library = OUT / 'footnote-books'
    text = 'The lamps along the quay came on one by one as the tide turned. '
    page = ''.join(f'<p><a href="text1.xhtml#n{n}"><sup>{n}</sup></a> {text * 5}</p>' for n in (1, 2)) + f'<p>{text * 40}</p>'
    notes = f'<h1>Notes</h1><p id="n1">1. {text}</p><p id="n2">2. {text * 40}</p>'
    sim.epub(library / 'quay.epub', 'The Quay', body=[page, notes])
    s = sim.Screen(*sim.DEVICES['pw5'])
    turned = sim.Screen(s.h, s.w, s.dpi)
    for side, zones in (('right', 'standard'), ('left', 'mirrored')):
        for name, y in (('short', 62), ('long', 502)):
            data = sim.state(OUT / 'state' / f'footnote-{name}-{side}', library, {'tap_zones': zones})
            sim.run(OUT / f'footnote-{name}-{side}.png', [*s.open_book(), *s.tap(85, y)], data, library, device='pw5')
        data = sim.state(OUT / 'state' / f'footnote-landscape-{side}', library,
                         {'tap_zones': zones, 'orientation': 'landscape'})
        sim.run(OUT / f'footnote-landscape-{side}.png', [*turned.tap(200, 250), *turned.tap(85, 62)], data, library,
                device='pw5')


def main():
    footnotes()
    library = OUT / 'books'
    html, toc = book()
    sim.epub(library / 'harbour.epub', 'The Harbour Years', body=html, toc=toc)
    for device in ('pw5', 'pw6', 'basic-167'):
        s = sim.Screen(*sim.DEVICES[device])
        # Into the book a little, then the menu and Contents.
        forward = [step for _ in range(40) for step in s.swipe(s.w * 0.8, s.h / 2, s.w * 0.2, s.h / 2)]
        opened = [*s.open_book(), *forward, *s.tap(s.w / 2, s.h / 2), *s.menu_tile('contents')]
        state = lambda name: sim.state(OUT / 'state' / f'{device}-{name}', library)
        sim.run(OUT / f'{device}-folded.png', opened, state('folded'), library, device=device)
        # Part 1's chapters fill the first page: the second page starts with Part 2's.
        sim.run(OUT / f'{device}-unfold.png', [*opened, *s.contents_arrow(1)], state('unfold'), library,
                device=device)
        # Jump to Part 2: the way back and its cross.
        jumped = [*opened, *s.tap(*s.contents_row(1))]
        sim.run(OUT / f'{device}-way-back.png', jumped, state('way-back'), library, device=device)
        if device == 'pw5':
            # Leave Part 3 out, then hold it again: gray, with Count in
            # progress in its panel. On the other hand's side too.
            held = s.long_press(*s.contents_row(2))
            for side, zones in (('right', 'standard'), ('left', 'mirrored')):
                menu = [*s.open_book(), *forward, *s.tap(s.w / 2, s.h / 2), *s.menu_tile('contents', side=side)]
                left_out = [*menu, *held, *s.contents_panel('progress', side), *held]
                data = sim.state(OUT / 'state' / f'{device}-left-out-{side}', library, {'tap_zones': zones})
                sim.run(OUT / f'{device}-left-out-{side}.png', left_out, data, library, device=device)

    # Book pages on the publisher page-list fixture (portrait).
    fixture_dir = OUT / 'page-list-books'
    fixture_dir.mkdir(parents=True, exist_ok=True)
    fixture = Path(__file__).resolve().parent.parent / 'crates/verso/tests/fixtures/page-list.epub'
    shutil.copyfile(fixture, fixture_dir / fixture.name)
    s = sim.Screen(*sim.DEVICES['pw6'])
    forward = [step for _ in range(4) for step in s.swipe(s.w * 0.8, s.h / 2, s.w * 0.2, s.h / 2)]
    opened = [*s.open_book(), *forward, *s.tap(s.w / 2, s.h / 2), *s.menu_tile('contents')]
    book_state = sim.state(OUT / 'state' / 'pw6-book-pages', fixture_dir, settings={'page_numbers': 'book'})
    sim.run(OUT / 'pw6-book-pages.png', opened, book_state, fixture_dir, device='pw6')

    # The choice for footnotes and endnotes, in a book that marks its notes:
    # a tap on the title, then Leave out.
    notes_dir = OUT / 'notes-books'
    notes_dir.mkdir(parents=True, exist_ok=True)
    notes_fixture = Path(__file__).resolve().parent.parent / 'crates/verso/tests/fixtures/footnotes.epub'
    shutil.copyfile(notes_fixture, notes_dir / notes_fixture.name)
    s = sim.Screen(*sim.DEVICES['pw5'])
    opened_notes = [*s.open_book(), *s.tap(s.w / 2, s.h / 2), *s.menu_tile('contents'), *s.page_title()]
    notes_state = sim.state(OUT / 'state' / 'pw5-notes-choice', notes_dir)
    leave_out = s.panel_tile(42.3, [9.0])
    sim.run(OUT / 'pw5-notes-choice.png', [*opened_notes, *leave_out], notes_state, notes_dir, device='pw5')

    # A PDF: no Search in the bar, and only Open in the panel.
    pdf = sim.books(OUT / 'pdf-books', 'text.pdf')
    held = s.long_press(*s.contents_row(0))
    opened_pdf = [*s.open_book(), *s.tap(s.w / 2, s.h / 2), *s.menu_tile('contents', 'pdf'), *held]
    sim.run(OUT / 'pw5-pdf.png', opened_pdf, sim.state(OUT / 'state' / 'pw5-pdf', pdf), pdf, device='pw5')


if __name__ == '__main__':
    main()
