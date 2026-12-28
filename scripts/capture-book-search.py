#!/usr/bin/env python3
"""Search in a book, on a Paperwhite 5: the earlier searches, the results by
chapter, and the bar on the page, large and small. Then one result, more than
the 500 the engine gives, none, a long word, a right-to-left book, pages without
a bottom bar and with very large text, a change of text size while the results
are open, a PDF, landscape and a 6" Basic.

Run cargo build first. Outputs and isolated state remain in
screenshots/book-search. The books are the project's own fixtures and text.
"""
from concurrent.futures import ThreadPoolExecutor

import sim

OUT = sim.out_dir('book-search', clean=True)
BOOKS = OUT / 'books'
PW5 = sim.Screen(*sim.DEVICES['pw5'])
LAND = sim.Screen(PW5.h, PW5.w, PW5.dpi)
SMALL = sim.Screen(*sim.DEVICES['basic-167'])
SMALL_LAND = sim.Screen(SMALL.h, SMALL.w, SMALL.dpi)
SIMULATORS = 4

CHAPTERS = ['I. The Ferry at Low Water', 'II. A Light in the Boathouse', 'III. What Marlowe Left Behind',
            'IV. The Harbour Master’s Second Ledger, and What Was Written in It by Another Hand', 'V. The Tide Table']
PASSAGES = [
    '“Well, father was going off to the islands again within the week, and Marlowe wrote and said that it would be '
    'safer and better not to meet until he had gone.”',
    'The table was laid for two. Marlowe never came.',
    'She had kept every letter, tied with green ribbon, and none of them said where Marlowe lived, or what kind of work '
    'kept him so late at the quay.',
    '“And did Mr. Marlowe never tell you his address?” asked the harbour master, turning a page.',
]
FILLER = ('The lamps along the quay came on one by one as the tide turned, and the last boats were drawn up over the '
          'shingle for the night. Nobody spoke of the weather. ')
LONG_WORD = 'Donaudampfschifffahrtselektrizitätenhauptbetriebswerkbauunterbeamtengesellschaft'


def novel():
    """Five chapters with a name in most of them, once in a chapter's title."""
    body, count = [], 0
    for n, title in enumerate(CHAPTERS):
        text = f'<h2 id="c{n}">{title}</h2>'
        for i in range(12):
            text += f'<p>{FILLER * (2 + i % 3)}</p>'
            if i % 2 and count < 23 and n != 4:
                text += f'<p>{PASSAGES[count % len(PASSAGES)]}</p>'
                count += 1
        body.append(text)
    body[4] += f'<p>On the last page stood one word: {LONG_WORD}, and nothing more.</p><p>Then a gull cried.</p>'
    toc = [(1, title, f'text{n or ""}.xhtml#c{n}') for n, title in enumerate(CHAPTERS)]
    return sim.epub(BOOKS / 'The Tide Table.epub', 'The Tide Table', toc=toc, body=body)


def thousands():
    """A book with 2,000 results and more."""
    chapters = [f'<h2 id="c{n}">Chapter {n + 1}</h2>' + '<p>The tide and the tide after it.</p>' * 100 for n in range(12)]
    toc = [(1, f'Chapter {n + 1}', f'text{n or ""}.xhtml#c{n}') for n in range(12)]
    return sim.epub(BOOKS / 'Tides.epub', 'Tides', toc=toc, body=chapters)


NOVEL, TIDES = novel(), thousands()
sim.books(BOOKS, 'rtl.epub', 'search.epub', 'text.pdf')
LEFT = {'tap_zones': 'mirrored'}
BARS_OFF = {'page_layout': {'bottom': {'on': False}, 'progress': 'off'}}


def scene(name, steps, book=NOVEL, screen=PW5, device='pw5', settings=None):
    settings = {'orientation': 'landscape' if screen.w > screen.h else 'portrait', **(settings or {})}
    state = sim.state(OUT / 'state' / name, BOOKS, settings)
    sim.run(OUT / f'{name}.png', ['--book', book, *steps], state, BOOKS, device=device, quiet=False)


def find(words, screen=PW5, kind='text', at=2, side='right'):
    """Turns to page `at` + 1 and searches there."""
    menu = [*screen.tap(screen.w / 2, screen.h / 2), *screen.menu_tile('search', kind, side)]
    return [*['--key', 'next'] * at, *menu, '--text', words, '--edit', 'submit']


def first(screen=PW5):
    """The first result on a page of them."""
    return screen.tap(screen.w / 3, screen.mm(13.9) + screen.mm(8.0))


results = find('marlowe')
opened = [*results, *first()]
left = find('marlowe', side='left')
left_opened = [*left, *first()]
small = [*opened, *PW5.search_bar('line')]
empty = PW5.search_field(end=True)


def next_search(words):
    return [*empty, *PW5.search_field(), '--text', words, '--edit', 'submit']


three_searches = [*find('boathouse'), *next_search('green ribbon'), *next_search('marlowe'), *empty]
turn = PW5.swipe(1100, 800, 200, 800)
# Text's size, two steps up, from the menu over the page of a result.
bigger = [*opened, *PW5.tap(620, 500), *PW5.menu_tile('text'), *PW5.text_panel('size+') * 2, *PW5.tap(300, 300)]
# Search on the bar of a selected passage: the third of seven.
select = [*['--key', 'next'] * 2, '--hold-drag', '150,365,420,365']
passage = [*select, *PW5.tap(PW5.mm(5) + (PW5.w - 2 * PW5.mm(5)) * 2.5 / 7, 385 + PW5.mm(10.25))]

SCENES = {
    # The four pictures of the design.
    'searched-before': dict(steps=[*three_searches, *PW5.search_field()]),
    'results': dict(steps=results),
    'bar': dict(steps=opened),
    'bar-small': dict(steps=small),
    # Around them.
    'searched-before-held': dict(steps=[*three_searches, *PW5.searched_before(1, hold=True)]),
    'searched-again': dict(steps=[*three_searches, *PW5.searched_before(1)]),
    'typing-over-results': dict(steps=[*results, *PW5.search_field(), '--text', ' left']),
    'results-page-2': dict(steps=[*results, *turn]),
    'bar-next': dict(steps=[*opened, *PW5.search_bar('next')]),
    'bar-swiped-small': dict(steps=[*opened, *PW5.swipe(620, 1560, 620, 1640)]),
    'bar-large-again': dict(steps=[*small, *PW5.small_search_bar('middle')]),
    'bar-small-next': dict(steps=[*small, *PW5.small_search_bar('next')]),
    'results-again': dict(steps=[*opened, *PW5.search_bar('next') * 8, *PW5.search_bar('results')]),
    'returned': dict(steps=[*opened, *PW5.search_bar('page')]),
    'stayed': dict(steps=[*opened, *PW5.search_bar('stay')]),
    'bigger-text': dict(steps=bigger),
    'bigger-text-next': dict(steps=[*bigger, *PW5.search_bar('next')]),
    'bigger-text-results': dict(steps=[*bigger, *PW5.search_bar('results')]),
    'passage': dict(steps=select),
    'passage-search': dict(steps=passage),
    # For the left hand, and Contents and Notes, which have the same bar.
    'left-results': dict(steps=left, settings=LEFT),
    'left-bar': dict(steps=left_opened, settings=LEFT),
    'left-bar-small': dict(steps=[*left_opened, *PW5.search_bar('line')], settings=LEFT),
    'contents': dict(steps=[*results, *PW5.book_bar(0)]),
    'notes': dict(steps=[*results, *PW5.book_bar(1)]),
    'left-contents': dict(steps=[*left, *PW5.book_bar(1)], settings=LEFT),
    'left-notes': dict(steps=[*left, *PW5.book_bar(2)], settings=LEFT),
    'returned-from-results': dict(steps=[*opened, *PW5.search_bar('results'), *PW5.book_bar(3)]),
    # One, too many, none, a long word.
    'one-result': dict(steps=find('gull')),
    'one-result-bar': dict(steps=[*find('gull'), *first()]),
    'thousands': dict(steps=find('tide'), book=TIDES),
    'thousands-last': dict(steps=[*find('tide'), *['--key', 'next'] * 41], book=TIDES),
    'nothing-found': dict(steps=find('Marlowwe')),
    'long-word': dict(steps=find(LONG_WORD.lower())),
    'long-word-bar': dict(steps=[*find(LONG_WORD.lower()), *first(), *PW5.search_bar('line')]),
    'variants': dict(steps=find('new york', at=0), book=BOOKS / 'search.epub'),
    # A right-to-left book.
    'rtl-results': dict(steps=find('النص', at=0), book=BOOKS / 'rtl.epub'),
    'rtl-bar': dict(steps=[*find('النص', at=0), *first()], book=BOOKS / 'rtl.epub'),
    'rtl-bar-small': dict(steps=[*find('النص', at=0), *first(), *PW5.search_bar('line')], book=BOOKS / 'rtl.epub'),
    # No bottom bar on the page: only the line is left.
    'no-bottom-bar': dict(steps=small, settings=BARS_OFF),
    'no-bottom-bar-large': dict(steps=opened, settings=BARS_OFF),
    'very-large-text': dict(steps=opened, settings={'typography': {'size_pt': 24.0}}),
    'very-large-text-small': dict(steps=small, settings={'typography': {'size_pt': 24.0}}),
    'pdf-results': dict(steps=find('page', kind='pdf', at=0), book=BOOKS / 'text.pdf'),
}
for name, screen, device in [('landscape', LAND, 'pw5'), ('basic', SMALL, 'basic-167'),
                             ('basic-landscape', SMALL_LAND, 'basic-167')]:
    hits = find('marlowe', screen)
    place = dict(screen=screen, device=device)
    SCENES |= {
        f'{name}-before': dict(steps=[*hits, *screen.search_field(end=True), *screen.search_field()], **place),
        f'{name}-results': dict(steps=hits, **place),
        # In landscape the word is behind the bar, which so opens small.
        f'{name}-bar': dict(steps=[*hits, *first(screen), *screen.small_search_bar('middle') * (screen == LAND)], **place),
        f'{name}-bar-small': dict(steps=[*hits, *first(screen), *screen.search_bar('line') * (screen != LAND)], **place),
    }

with ThreadPoolExecutor(SIMULATORS) as pool:
    list(pool.map(lambda item: scene(item[0], **item[1]), SCENES.items()))
print(OUT)
