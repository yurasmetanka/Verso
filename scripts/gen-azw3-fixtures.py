#!/usr/bin/env python3
"""Original, redistributable KF8 (AZW3) fixtures, written byte by byte.

KF8 cuts each of a book's HTML files into a skeleton and the fragments that
go inside it, then keeps styles and drawings as parts after the text. Links
and the contents list name a fragment and an offset in it.

lamplight.azw3 has a cover drawn by an SVG part, two chapters in several
fragments, links to places with and without an ID of their own, a nested
contents list, two style parts, a scrambled and compressed font record,
pictures and text in five scripts. Its text records end inside characters and
carry trailing bytes.

lamplight-both.mobi holds an older book first and the same KF8 book after it,
whose pictures are in the older part. lamplight-huff.mobi is that file with
HUFF/CDIC compression, with codes of two lengths and a phrase made of other
phrases. Tests make the damaged and protected variants."""
import importlib.util
import struct
import zlib
from pathlib import Path

here = Path(__file__).resolve().parent
out = here.parent / "crates/verso/tests/fixtures"
spec = importlib.util.spec_from_file_location("mobi", here / "gen-mobi-fixtures.py")
mobi = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mobi)

RECORD, NONE = mobi.RECORD, mobi.NONE
HUFF_CDIC = 17480


def base32(n, digits):
    text = ""
    while n or not text:
        text = "0123456789ABCDEFGHIJKLMNOPQRSTUV"[n % 32] + text
        n //= 32
    return text.rjust(digits, "0")


def embed(number, mime):
    return f"kindle:embed:{base32(number, 4)}?mime={mime}"


def number(n):
    parts = [n & 0x7F | 0x80]
    while n := n >> 7:
        parts.insert(0, n & 0x7F)
    return bytes(parts)


def index(tags, entries, titles=()):
    """An index table. `tags` are (tag, numbers per value, bits of the control
    byte); an entry is its label and the numbers of each tag, None for a tag
    it doesn't have. Titles go in a record of their own."""
    def indx(words):
        head = bytearray(b"INDX" + b"\0" * 188)
        for at, value in words.items():
            struct.pack_into(">I", head, at, value)
        return bytes(head)
    tagx = b"".join(bytes([*tag, 0]) for tag in tags) + bytes([0, 0, 0, 1])
    tagx = b"TAGX" + struct.pack(">II", 12 + len(tagx), 1) + tagx
    body, offsets = b"", []
    for label, values in entries:
        control, numbers = 0, b""
        for (_, each, mask), value in zip(tags, values):
            if value is not None:
                control |= len(value) // each * (mask & -mask)
                numbers += b"".join(map(number, value))
        offsets.append(192 + len(body))
        body += bytes([len(label)]) + label.encode() + bytes([control]) + numbers
    idxt = b"IDXT" + b"".join(struct.pack(">H", at) for at in offsets)
    records = [indx({4: 192, 24: 1, 52: len(titles) > 0, 180: 192}) + tagx,
               indx({4: 192, 20: 192 + len(body), 24: len(entries)}) + body + idxt]
    return records + ([b"".join(titles)] if titles else [])


def chapter(title, body, language="en"):
    return (f'<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE html>\n<html xmlns="http://www.w3.org/1999/xhtml" '
            f'lang="{language}"><head><title>{title}</title>'
            '<link href="kindle:flow:0001?mime=text/css" rel="stylesheet" type="text/css"/>'
            f'</head><body class="page" aid="0">{body}</body></html>')


def prose(place, count):
    return mobi.prose(place, count).replace("<p>", '<p class="body" aid="2RHM">')


# Links hold a place's fragment and offset at a fixed length, so filling them
# in doesn't move anything. `@name@` is a link to where `{name}` was.
FILES = [
    chapter("Cover", '<div class="cover"><img src="kindle:flow:0003?mime=image/svg+xml" alt="cover"/></div>'),
    chapter("One", '<h1 aid="A1">The First Evening</h1><p class="lamp">Set in a font of its own.</p>'
            '<p>See the <a href="@lamp@">lamp</a>, the <a href="@letter@">letter</a>, a <a href="@word@">word</a>, '
            '<a href="@cover@">cover</a> or the <a href="https://example.com/?a=1&amp;b=2">web</a>.</p>'
            '<p>kindle:embed:0001 is plain text here, and 2 &lt; 3.</p>' + prose("the first pier", 40)
            + '{pier}<h2 aid="A2">The Pier</h2>' + prose("the pier", 20)),
    chapter("Two", '<h1 aid="B1">The Lamp Room</h1>'
            f'<p><img class="wide" src="{embed(2, "image/png")}" alt="a chart"/><img src="{embed(3, "image/jpeg")}"/></p>'
            '<p>Up the stairs {lamp}<span class="x" id="lamp-1" aid="B3">zephyrine</span> burned.</p>'
            '<p style="color:black" data-AmznRemoved-M8="true">A plain line. {word}The word is halcyon.</p>'
            '<p dir="rtl" lang="he">ספינה קטנה יצאה מן הנמל</p><p dir="rtl" lang="ar">خرج القارب الصغير من الميناء</p>'
            '<p lang="ja">小さな船は夜明け前に港を出た</p><p lang="uk">Маленький човен вийшов з гавані</p>'
            '<table><tr><td>Ships</td><td>Lamps</td></tr></table>{letter}<h2 aid="B4">A Letter</h2>'
            + prose("the post office", 40) + '<p>It ends here.</p>'),
]
STYLES = ('@import url(kindle:flow:0002?mime=text/css);\n'
          f'@font-face {{ font-family: "Lamp"; src: url({embed(1, "font/ttf")}) }}\n.lamp {{ font-family: "Lamp" }}\n'
          '.cover { text-align: center }\n')
DRAWING = ('<?xml version="1.0" encoding="UTF-8"?>\n<svg xmlns="http://www.w3.org/2000/svg" '
           'xmlns:xlink="http://www.w3.org/1999/xlink" width="100%" height="100%" viewBox="0 0 60 90">'
           f'<image width="60" height="90" xlink:href="{embed(4, "image/png")}"/></svg>')
CONTENTS = [("The First Evening", 1, "The First Evening", None), ("The Lamp Room", 2, "The Lamp Room", None),
            ("The Pier", 1, "The Pier", 0), ("A Letter", 2, "A Letter", 1)]


def font():
    """A stand-in for a font: only its first bytes look like one."""
    return b"\x00\x01\x00\x00" + bytes(i * 7 % 251 for i in range(3000))


def font_record():
    packed, key = zlib.compress(font(), 9), bytes(range(5, 25))
    scrambled = bytes(b ^ key[i % len(key)] for i, b in enumerate(packed[:1040])) + packed[1040:]
    return b"FONT" + struct.pack(">IIIII", len(font()), 3, 24 + len(key), len(key), 24) + key + scrambled


def assemble():
    """The text as stored, where its parts are, and its three index tables."""
    places, files, start = {}, [], 0
    for source in FILES:
        text = b""
        while "{" in source:
            before, _, rest = source.partition("{")
            name, _, source = rest.partition("}")
            text += before.encode()
            places[name] = start + text_length(text)
        files.append(text + source.encode())
        start += text_length(files[-1])
    places["cover"] = files[0].index(b'<div class="cover"')
    # Where each file's fragments start: after `<body …>`, then every 3 KB.
    starts, fragments = [], []
    start = 0
    for file, text in enumerate(files):
        text = filled(text, {})
        first, last = text.index(b"<body"), text.index(b"</body>")
        first = text.index(b">", first) + 1
        cuts = [*range(first, last, 3000), last]
        # A fragment never ends inside a tag or a character.
        cuts = [first] + [text.index(b"<p", at) for at in cuts[1:-1] if b"<p" in text[at:last]] + [last]
        cuts = sorted(set(cuts))
        starts.append((start, len(text) - (last - first), len(cuts) - 1))
        fragments += [(start + a, file, a - first, b - a) for a, b in zip(cuts, cuts[1:])]
        start += len(text)

    def link(position):
        fragment = max(i for i, f in enumerate(fragments) if f[0] <= position)
        return fragment, position - fragments[fragment][0]
    links = {name: "kindle:pos:fid:%s:off:%s" % (base32(link(p)[0], 4), base32(link(p)[1], 10))
             for name, p in places.items()}
    whole = b"".join(filled(text, links) for text in files)
    raw = b""
    for (start, skeleton, count), end in zip(starts, [*(s[0] for s in starts[1:]), len(whole)]):
        text = whole[start:end]
        inside = [f for f in fragments if start <= f[0] < end]
        first, last = inside[0][0] - start, inside[-1][0] + inside[-1][3] - start
        raw += text[:first] + text[last:] + text[first:last]
    assert len(raw) == len(whole)

    skeletons = index([(1, 1, 3), (6, 2, 12)],
                      [("SKEL%010d" % i, [[n, n], [at, size, at, size]]) for i, (at, size, n) in enumerate(starts)])
    selector = b"P-//*[@aid='0']"
    selector = number(len(selector)) + selector
    pieces = index([(2, 1, 1), (3, 1, 2), (4, 1, 4), (6, 2, 8)],
                   [("%010d" % at, [[0], [file], [i], [offset, size]])
                    for i, (at, file, offset, size) in enumerate(fragments)], [selector])
    titles, entries = [], []
    for i, (title, file, heading, parent) in enumerate(CONTENTS):
        at = whole.index(b">" + heading.encode() + b"</h", starts[file][0])
        at = whole.rindex(b"<", 0, at)
        children = [n for n, entry in enumerate(CONTENTS) if entry[3] == i]
        entries.append(("%03d" % i, [[at], [100], [sum(map(len, titles))], [int(parent is not None)],
                                     None if parent is None else [parent], children[:1] or None,
                                     children[-1:] or None, list(link(at))]))
        titles.append(number(len(title)) + title.encode())
    contents = index([(1, 1, 1), (2, 1, 2), (3, 1, 4), (4, 1, 8), (21, 1, 16), (22, 1, 32), (23, 1, 64), (6, 2, 128)],
                     entries, titles)
    return raw, pieces, skeletons, contents


LINK_LENGTH = len("kindle:pos:fid:0000:off:0000000000")


def filled(text, links):
    for name in ("lamp", "letter", "word", "cover", "pier"):
        text = text.replace(b"@%s@" % name.encode(), links.get(name, "x" * LINK_LENGTH).encode())
    return text


def text_length(text):
    return len(filled(text, {}))


class Huff:
    """HUFF/CDIC: 8 phrases with 4-bit codes, the rest with 10-bit ones."""

    def __init__(self, text):
        frequent = [b" the ", b"e", b" ", b"a", b"t", b"o", b"n", b"</p>"]
        phrases = [b"The harbour master walked down to", b"and waved to the baker across", b" class=\"body\" aid=\"2RHM\">"]
        self.phrases = frequent + phrases
        self.phrases += [bytes([b]) for b in sorted(set(text + b"".join(phrases))) if bytes([b]) not in self.phrases]
        assert len(self.phrases) <= 248
        self.codes = {}
        for i, phrase in enumerate(self.phrases):
            self.codes[phrase] = format(15 - i, "04b") if i < 8 else format(511 - (i - 8), "010b")

    def pack(self, text, whole=None):
        bits, at = "", 0
        while at < len(text):
            phrase = max((p for p in self.phrases if text.startswith(p, at) and p != whole), key=len)
            bits += self.codes[phrase]
            at += len(phrase)
        bits += "0" * (-len(bits) % 8)
        return bytes(int(bits[i:i + 8], 2) for i in range(0, len(bits), 8))

    def records(self):
        # By a code's first byte: its length, whether that's sure, its base.
        first = [4 | 0x80 | 15 << 8 if b & 0x80 else 10 for b in range(256)]
        bases = {4: (8, 15), 10: (511 - (len(self.phrases) - 9), 511 + 8)}
        table = b"".join(struct.pack(">II", *bases.get(length, (0, 0))) for length in range(1, 33))
        huff = b"HUFF" + struct.pack(">III", 24, 24, 24 + 1024) + b"\0" * 8 + struct.pack(">256I", *first) + table
        cdics = []
        for start in range(0, len(self.phrases), 64):
            offsets, data = [], b""
            some = self.phrases[start:start + 64]
            for i, phrase in enumerate(some):
                offsets.append(2 * len(some) + len(data))
                # The first long phrase is kept as codes of others.
                nested = start + i == 8
                body = self.pack(phrase, phrase) if nested else phrase
                data += struct.pack(">H", len(body) | (0 if nested else 0x8000)) + body
            cdics.append(b"CDIC" + struct.pack(">III", 16, len(self.phrases), 6)
                         + b"".join(struct.pack(">H", at) for at in offsets) + data)
        return [huff, *cdics]


def packed_text(text, pack):
    records = []
    for i in range(0, len(text), RECORD):
        rest = 0
        while i + RECORD + rest < len(text) and text[i + RECORD + rest] & 0xC0 == 0x80:
            rest += 1
        records.append(pack(text[i:i + RECORD]) + text[i + RECORD:i + RECORD + rest] + bytes([rest]) + mobi.trailing(3))
    return records


def details(*extra):
    return [(100, b"Mara Lindqvist"), (103, b"<p>A lamp and two boats.</p>"), (104, b"9780000000019"),
            (105, b"Travel"), (201, struct.pack(">I", 3)), (503, b"Lamplight &amp; Other Evenings"), (524, b"en"), *extra]


def kf8(first_image_after=(), huff=False):
    """The records of the KF8 book, with pictures after its own when given."""
    html, pieces, skeletons, contents = assemble()
    parts, at, bounds = [html, STYLES.encode(), b".body { text-indent: 1em }\n", DRAWING.encode()], 0, b""
    for part in parts:
        bounds += struct.pack(">II", at, at + len(part))
        at += len(part)
    text = b"".join(parts)
    coder = Huff(text) if huff else None
    packed = packed_text(text, coder.pack if huff else mobi.palmdoc)
    tables = coder.records() if huff else []
    records = [*packed, *pieces, *skeletons, *contents, *tables]
    at_pieces = 1 + len(packed)
    at_skeletons = at_pieces + len(pieces)
    at_contents = at_skeletons + len(skeletons)
    at_tables = at_contents + len(contents)
    pictures = 1 + len(records)
    records += [*first_image_after, b"FDST" + struct.pack(">II", 12, len(parts)) + bounds, b"\xe9\x8e\r\n"]
    head = bytearray(mobi.record0(compression=HUFF_CDIC if huff else 2, text=len(text), records=len(packed),
                                  encoding=65001, title=b"Lamplight", locale=9, version=8, first_image=pictures,
                                  ncx=at_contents, flags=3, meta=mobi.exth(details()), size=280))
    if huff:
        struct.pack_into(">II", head, 112, at_tables, len(tables))
    struct.pack_into(">II", head, 192, pictures + len(first_image_after), len(parts))
    # No other index: not the notes' nor the guide's.
    struct.pack_into(">IIIII", head, 248, at_pieces, at_skeletons, NONE, NONE, NONE)
    return [bytes(head), *records]


def pictures():
    chart = mobi.png(80, 40, lambda x, y: (x * 3,) * 3)
    cover = mobi.png(60, 90, lambda x, y: (250, 220, 120) if abs(x - 30) < y // 6 else (30, 40, 90))
    return [font_record(), chart, mobi.jpeg(), cover]


def both(huff):
    text = b"<html><head></head><body><h1>Lamplight</h1>" + b"<p>The older edition of this book.</p>" * 300 + b"</body></html>"
    coder = Huff(text) if huff else None
    packed = [coder.pack(text[i:i + RECORD]) if huff else mobi.palmdoc(text[i:i + RECORD])
              for i in range(0, len(text), RECORD)]
    tables = coder.records() if huff else []
    first_image = 1 + len(packed) + len(tables)
    start = first_image + len(pictures()) + 1
    meta = mobi.exth(details((121, struct.pack(">I", start))))
    head = bytearray(mobi.record0(compression=HUFF_CDIC if huff else 2, text=len(text), records=len(packed),
                                  encoding=65001, title=b"Lamplight", locale=9, version=6, first_image=first_image, meta=meta))
    if huff:
        struct.pack_into(">II", head, 112, 1 + len(packed), len(tables))
    return mobi.database("Lamplight", [bytes(head), *packed, *tables, *pictures(), b"BOUNDARY", *kf8(huff=huff)])


if __name__ == "__main__":
    # An empty record, so the file reaches the 30 KB from which crengine
    # caches a book.
    (out / "lamplight.azw3").write_bytes(mobi.database("Lamplight", kf8([*pictures(), bytes(20_000)])))
    (out / "lamplight-both.mobi").write_bytes(both(False))
    (out / "lamplight-huff.mobi").write_bytes(both(True))
