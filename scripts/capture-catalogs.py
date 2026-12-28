#!/usr/bin/env python3
"""Catalogs on pw5, for both hands: the list of them, one catalog, a list of
its books with a download under way, its search and what that finds, a book
with its other files, loading, in the library and failed, and a catalog that
doesn't answer or refuses the login. Then what a catalog may lack: a search, a
cover, a total; and long titles, a dark page, a 6" Basic, and a book on a
turned screen.

Run `cargo build` first. A small server here gives the catalogs; its words are
original. Output and disposable state stay under screenshots/catalogs.
"""
from concurrent.futures import ThreadPoolExecutor
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import threading
import time
from urllib.parse import unquote, urlsplit
from xml.sax.saxutils import escape

import sim

OUT = sim.out_dir('catalogs', clean=True)
PW5 = sim.DEVICES['pw5']
XML = 'application/atom+xml'
EPUB = 'application/epub+zip'
WORDS = [
    'A yellow stone, taken from a temple long ago, is left to a young woman in a will. By the next '
    'morning nobody can find it, and everyone who slept in the house has something to say about the night.',
    'Each of them tells the part of the story they saw. A servant who trusts one old novel for advice, '
    'a policeman who would rather grow roses, and a doctor with a theory are only three of them.',
]
SHELF = [
    ('hound', 'The Hound of the Baskervilles', 'Arthur Conan Doyle'),
    ('white', 'The Woman in White', 'Wilkie Collins'),
    ('stone', 'The Moonstone', 'Wilkie Collins'),
    ('steps', 'The Thirty-Nine Steps', 'John Buchan'),
    ('styles', 'The Mysterious Affair at Styles', 'Agatha Christie'),
    ('body', 'Whose Body?', 'Dorothy L. Sayers'),
    ('brown', 'The Innocence of Father Brown', 'G. K. Chesterton'),
    ('long', 'The Life and Strange Surprising Adventures of Robinson Crusoe, of York, Mariner, Who Lived Eight '
             'and Twenty Years All Alone', 'Daniel Defoe and a great many people who wrote it all down again'),
]
SIZE = 1_100_000


def link(rel, kind, href, more=''):
    return f'<link rel="{rel}" type="{kind}" href="{href}" {more}/>'


def entry(name, title, inside, author=''):
    who = f'<author><name>{escape(author)}</name></author>' if author else ''
    return (f'<entry><title>{escape(title)}</title><id>{name}</id><updated>2026-01-01T00:00:00Z</updated>'
            f'{who}{inside}</entry>')


def folder(title, line, href):
    return entry(href, title, f'<content type="text">{escape(line)}</content>' + link('subsection', XML, href))


def book(name, title, author):
    """`hound` arrives at once, `stone` stops at 42%, `white` isn't there.
    `brown` has one file, and neither a cover nor a text."""
    get = 'http://opds-spec.org/acquisition'
    inside = link(get, EPUB, f'/{name}.epub', f'length="{SIZE}"')
    if name != 'brown':
        words = (WORDS * 5 if name == 'long' else WORDS)
        text = escape(''.join(f'<p>{line}</p>' for line in words))
        inside = ('<language>en</language><category term="Mystery"/>' + f'<summary type="html">{text}</summary>'
                  + inside + link(get, 'application/x-mobi8-ebook', f'/{name}.azw3', 'length="1600000"')
                  + link(get + '/sample', EPUB, f'/{name}-sample.epub')
                  + link('http://opds-spec.org/image', 'image/png', '/cover.png'))
    return entry(name, title, inside, author)


def feed(title, *inside):
    return (f'<feed xmlns="http://www.w3.org/2005/Atom" xmlns:o="http://a9.com/-/spec/opensearch/1.1/">'
            f'<title>{escape(title)}</title><id>urn:capture</id><updated>2026-01-01T00:00:00Z</updated>'
            f'{"".join(inside)}</feed>').encode()


def answer(path):
    """The feed at `path`: a catalog, one without a search, and their lists."""
    search = '' if path.startswith('/plain') else link('search', XML, '/search/{searchTerms}')
    if path.startswith('/search/'):
        return feed('Results', search, *(book(*b) for b in SHELF if unquote(path[8:]).lower() in b[1].lower()))
    if path in ('/mystery', '/plain/books'):
        # Without a total for the second.
        total = ('<o:totalResults>72</o:totalResults><o:itemsPerPage>8</o:itemsPerPage><o:startIndex>1</o:startIndex>'
                 if path == '/mystery' else '')
        return feed('Mystery', search, total, link('next', XML, path), *(book(*b) for b in SHELF))
    return feed('A server', search, folder('New ebooks', 'The 30 latest', '/new'),
                folder('Subjects', 'Adventure, Comedy, Fantasy, Mystery and 14 more',
                       '/plain/books' if path.startswith('/plain') else '/mystery'),
                folder('Collections', 'Lists of the best books, prizes and more', '/collections'),
                folder('Authors', 'From Louisa May Alcott to Émile Zola', '/authors'),
                folder('All ebooks', 'Everything, sorted by author', '/all'))


def serve(folder):
    sim.epub(folder / 'hound.epub', SHELF[0][1], SHELF[0][2])
    whole = (folder / 'hound.epub').read_bytes()
    done = threading.Event()

    class Handler(BaseHTTPRequestHandler):
        def reply(self, kind, body, length=None, status=200):
            self.send_response(status)
            self.send_header('Content-Type', kind)
            self.send_header('Content-Length', str(length or len(body)))
            if status == 401:
                self.send_header('WWW-Authenticate', 'Basic realm="books"')
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            path = urlsplit(self.path).path
            try:
                if path.startswith('/login'):
                    self.reply('text/plain', b'no', status=401)
                elif path == '/hound.epub':
                    self.reply(EPUB, whole)
                elif path == '/stone.epub':
                    self.reply(EPUB, bytes(1000), SIZE)
                    for _ in range(6):
                        # In parts: the page shows only now and then how far it is.
                        time.sleep(0.4)
                        self.wfile.write(bytes(SIZE * 7 // 100))
                    done.wait(120)
                elif path.endswith(('.epub', '.azw3')):
                    self.reply('text/plain', b'no', status=404)
                elif path == '/cover.png':
                    self.reply('image/png', sim.cover_png(3))
                else:
                    self.reply(XML + ';profile=opds-catalog', answer(path))
            except (BrokenPipeError, ConnectionResetError):
                pass

        def log_message(self, *args):
            pass

    server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    server.daemon_threads = True
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f'http://127.0.0.1:{server.server_port}'


def saved(*catalogs):
    return {'version': 1, 'catalogs': [
        {'id': f'c{i}', 'name': name, 'url': url, 'username': 'reader', 'password': '', 'preset': 'other'}
        for i, (name, url) in enumerate(catalogs)]}


class Places:
    """What a scene taps, on a screen of `size` and for one hand."""

    def __init__(self, device, hand, turned=False):
        w, h, self.dpi = sim.DEVICES[device]
        self.size, self.hand = (h, w) if turned else (w, h), hand

    def tap(self, point):
        return [*sim.tap(point), '--settle']

    def row(self, i):
        """A row of a list, whose columns end above the strip of buttons."""
        top, row_h = sim.mm(13.9, self.dpi), sim.mm(12.7, self.dpi)
        rows = int((sim.library_strip(self.size, self.dpi)[1] - top) // row_h)
        return self.tap(sim.list_cell_center(self.size, self.dpi, i, top, row_h, rows))

    def strip(self, mm):
        """A button above the bottom bar, `mm` from the edge where Back is."""
        x, y, w, h = sim.library_strip(self.size, self.dpi)
        away = sim.mm(mm, self.dpi)
        return self.tap((x + w - away if self.hand == 'right' else x + away, y + h / 2))

    def back(self):
        return self.strip(8)

    def others(self):
        return self.strip(32)

    def wide(self):
        """Search, Download, Stop or Open."""
        return self.strip(80)


def main():
    base = serve(OUT)
    home = saved(('Standard Ebooks', f'{base}/feed'))
    three = saved(('Standard Ebooks', 'https://standardebooks.org/feeds/opds'),
                  ('Project Gutenberg', 'https://www.gutenberg.org/ebooks.opds/'),
                  ('Home server', 'http://192.168.1.20:8083/opds'))
    jobs = []

    def scene(name, steps, catalogs=home, device='pw5', hands=('right', 'left'), settings=None, env=None):
        for hand in hands:
            turned = (settings or {}).get('orientation') == 'landscape'
            jobs.append((f'{name}-{hand}', steps(Places(device, hand, turned)), catalogs, device,
                         {'hand': hand, 'wifi_auto': True, **(settings or {})}, env))

    def shoot(job):
        name, steps, catalogs, device, settings, env = job
        library = OUT / 'books' / name
        library.mkdir(parents=True)
        data = sim.state(OUT / 'state' / name, library, settings, {'catalogs.json': catalogs})
        sim.run(OUT / f'{name}.png', ['--settle', *steps], data, library, device=device, screen='catalogs', env=env)

    def mystery(p):
        return p.row(1)

    def loading(p):
        """`hound` is there, `stone` loads and `steps` waits."""
        steps = mystery(p)
        for row in (0, 2, 3):
            steps += [*p.row(row), *p.wide(), *p.back()]
        return steps

    scene('26-list', lambda p: [], three)
    scene('27-catalog', lambda p: [])
    scene('28-books', loading)
    scene('29-search', lambda p: [*p.wide(), '--text', 'moonst'])
    scene('29-results', lambda p: [*p.wide(), '--text', 'moonst', '--edit', 'submit', '--settle'])
    scene('30-book', lambda p: [*mystery(p), *p.row(2)])
    scene('31-files', lambda p: [*mystery(p), *p.row(2), *p.others()])
    scene('32-loading', lambda p: [*mystery(p), *p.row(2), *p.wide(), '--settle', '--settle'])
    scene('33-there', lambda p: [*mystery(p), *p.row(0), *p.wide()])
    scene('33-failed', lambda p: [*mystery(p), *p.row(1), *p.wide()])
    scene('34-no-answer', lambda p: [], saved(('Home server', 'http://127.0.0.1:9/opds')))
    # Once: what a catalog may lack.
    once = {'hands': ('right',)}
    scene('login', lambda p: [], saved(('Home server', f'{base}/login')), **once)
    scene('no-search', lambda p: [], saved(('Home server', f'{base}/plain')), **once)
    scene('no-total', mystery, saved(('Home server', f'{base}/plain')), **once)
    scene('nothing-found', lambda p: [*p.wide(), '--text', 'xyzzy', '--edit', 'submit', '--settle'], **once)
    scene('no-cover', lambda p: [*mystery(p), *p.row(6)], **once)
    scene('long', lambda p: [*mystery(p), *p.row(7)], **once)
    scene('dark', lambda p: [*mystery(p), *p.row(2), *p.others()], settings={'dark_mode': True}, **once)
    scene('basic', lambda p: [*mystery(p), *p.row(2), *p.others()], device='basic-167', **once)
    turned = {'settings': {'orientation': 'landscape'}}
    for device in ('pw5', 'basic-167'):
        scene(f'turned-{device}', lambda p: [*mystery(p), *p.row(2)], device=device, **turned, **once)
    scene('turned-list', lambda p: [], three, **turned, **once)
    scene('turned-books', loading, **turned, **once)
    scene('turned-search', lambda p: [*p.wide(), '--text', 'moonst'], **turned, **once)
    scene('turned-files', lambda p: [*mystery(p), *p.row(2), *p.others()], **turned)
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(shoot, jobs))
    print(OUT)


if __name__ == '__main__':
    main()
