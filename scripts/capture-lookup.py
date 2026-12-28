#!/usr/bin/env python3
"""Longest-match lookup captures: a long-press on a Chinese character whose
dictionary word is two characters (the highlight shrinks from the run to the
word), and on the first word of an English phrase the dictionary has (the
highlight grows to the phrase). Uses lookup.epub; run `cargo build` first.

    scripts/capture-lookup.py

Then the block on an entry of several pages: low, pulled up, its list of
dictionaries, a word inside it, the field over the keys, a word near the foot of
the page (which moves up), Wikipedia, Translate, a miss, the left hand and
landscape.

Writes screenshots/lookup/*.png: the first three on the PW6, the rest on the
PW5. The presses are at places on the fixtures' pages in the default text
settings: check page.png and lines.png when those change.
"""
import sim

out = sim.out_dir('lookup', clean=True)
library = sim.books(out / 'books', 'lookup.epub')
screen = sim.Screen(*sim.DEVICES['pw6'])
data = sim.state(out / 'state', library)
sim.dictionary(data, 'Chinese sample', sorted([
    ('中', '<k>中</k> zhōng — middle'),
    ('中文', '<k>中文</k> Zhōngwén — Chinese (language)'),
]))
sim.dictionary(data, 'English sample', sorted([
    ('in spite of', '<k>in spite of</k> without being prevented by'),
    ('in', '<k>in</k> inside'),
]))
sim.run(out / 'page.png', screen.open_book(), data, library, device='pw6')
for name, (x, y) in (('chinese', (147, 65)), ('english', (785, 372))):
    sim.run(out / f'{name}.png', [*screen.open_book(), *screen.long_press(x, y), '--settle'], data, library,
            device='pw6')

# The block.
LINE = 'The clerk set the letter down and read it twice, and the rain went on at the windows of the counting house. '
lines = out / 'lines'
sim.epub(lines / 'lines.epub', 'Lines', body=f'<p>{LINE * 14}</p>' * 3)
screen = sim.Screen(*sim.DEVICES['pw5'])
online = {'VERSO_WIKIPEDIA_URL': sim.wikipedia(), 'VERSO_TRANSLATE_URL': sim.translator()}


def store(name, **settings):
    data = sim.state(out / 'states' / name, lines, settings)
    long = ' '.join(['An older sense, now rare, that makes the entry run over several pages of the field.'] * 12)
    for title, words in (
        ('Wiktionary', [('letter', '<k>letter</k> <tr>ˈlɛtə</tr>\n<abr>noun</abr>\n<b>1</b> A sign for a sound.\n' + long),
                        ('field', '<k>field</k> <tr>fiːld</tr>\n<abr>noun</abr>\nAn open piece of land.'),
                        ('house', '<k>house</k> <tr>haʊs</tr>\n<abr>noun</abr>\nA building to live in.')]),
        ('Oxford Dictionary of English', [('letter', '<k>letter</k> ' + long)]),
        ('WordNet', [('field', '<k>field</k> a piece of land cleared of trees')]),
    ):
        sim.dictionary(data, title, sorted(words))
    return data


def scene(name, steps, word=(490, 64), on=screen, **settings):
    pressed = [*on.open_book(), *(on.long_press(*word) if word else []), '--settle']
    sim.run(out / f'{name}.png', [*pressed, *steps, '--settle'], store(name, **settings), lines, device='pw5', env=online)


part = screen.lookup
typed = lambda text: [*part('title'), '--edit', 'clear', '--text', text]
landscape = sim.Screen(screen.h, screen.w, screen.dpi)
scene('lines', [], word=None)
scene('low', [])
scene('tall', part('line'))
scene('names', part('first'))
scene('next', part('next') * 4)
scene('inside', screen.tap(330, 1005))
scene('typing', typed('letters'))
scene('moved', [], word=(480, 1390))
scene('moved-tall', [], word=(480, 1390), lookup_tall=True)
scene('wikipedia', part('wikipedia'))
scene('translate-first', part('translate'))
scene('translate', part('translate'), translate_language='de')
scene('miss', [*typed('zzz'), '--edit', 'submit'])
scene('dark', [], dark_mode=True)
scene('left', [], hand='left')
scene('landscape', [], on=landscape, orientation='landscape')
scene('landscape-left', [], on=landscape, orientation='landscape', hand='left')
