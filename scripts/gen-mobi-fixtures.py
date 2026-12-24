#!/usr/bin/env python3
"""Original, redistributable MOBI fixtures, written byte by byte.

harbour.mobi is what current converters write: PalmDOC-compressed UTF-8, EXTH
metadata, a cover, an NCX contents index, filepos links, a picture, and extra
bytes after each text record (a cut character's rest and an index entry, one
over 127 bytes long). old.prc is an early Mobipocket file: stored
windows-1252 text whose first accented letter comes late, no EXTH, no index
and no pictures. Tests make the damaged, protected, KF8 and HUFF/CDIC
variants from harbour.mobi by changing its header.

manga.mobi and manga-kf8.mobi are picture books: nothing but full-page
pictures, marked as read from right to left. Page n of both is a flat grey of
20 * n. The first is the older format with a contents index, and stores its
pictures in another order than it shows them. The second is KF8, which names
pictures differently, repeats them for its panel zoom, and wraps its first
page in an SVG."""
import struct
import zlib
from pathlib import Path

out = Path(__file__).resolve().parents[1] / "crates/verso/tests/fixtures"
RECORD = 4096
NONE = 0xFFFFFFFF


def png(width, height, pixel):
    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))
    rows = b"".join(b"\0" + b"".join(bytes(pixel(x, y)) for x in range(width)) for y in range(height))
    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(rows, 9))
            + chunk(b"IEND", b""))


def jpeg():
    """A 160x96 mid-grey JPEG, whose first block is Exif's (APP1), not JFIF's."""
    def block(marker, data):
        return b"\xff" + bytes([marker]) + struct.pack(">H", len(data) + 2) + data
    return (b"\xff\xd8"
            + block(0xE1, b"Exif\0\0")
            + block(0xDB, b"\0" + b"\x10" * 64)
            + block(0xC0, struct.pack(">BHHB", 8, 96, 160, 1) + b"\x01\x11\x00")
            # One code each: DC size 0, then AC end of block.
            + block(0xC4, b"\x00" + b"\x01" + b"\0" * 15 + b"\x00")
            + block(0xC4, b"\x10" + b"\x01" + b"\0" * 15 + b"\x00")
            + block(0xDA, b"\x01\x01\x00\x00\x3f\x00")
            # 240 blocks of two 0 bits.
            + b"\0" * 60 + b"\xff\xd9")


def palmdoc(data):
    packed, i = bytearray(), 0
    while i < len(data):
        for length in range(min(10, len(data) - i), 2, -1):
            at = data.rfind(data[i:i + length], max(0, i - 2047), i + length - 1)
            if 0 <= at < i:
                packed += struct.pack(">H", 0x8000 | (i - at) << 3 | (length - 3))
                i += length
                break
        else:
            byte = data[i]
            if byte == 0x20 and i + 1 < len(data) and 0x40 <= data[i + 1] < 0x80:
                packed.append(data[i + 1] | 0x80)
                i += 2
            elif byte == 0 or 9 <= byte < 0x80:
                packed.append(byte)
                i += 1
            else:
                run = data[i:i + 1]
                while len(run) < 8 and i + len(run) < len(data) and data[i + len(run)] >= 0x80:
                    run += data[i + len(run):i + len(run) + 1]
                packed += bytes([len(run)]) + run
                i += len(run)
    return bytes(packed)


def trailing(size):
    """An extra-data entry of `size` bytes, its size written backwards."""
    count = bytes([0x80 | size]) if size < 128 else bytes([0x80 | size >> 7, size & 0x7F])
    return b"\x01" * (size - len(count)) + count


def exth(entries):
    body = b"".join(struct.pack(">II", kind, len(data) + 8) + data for kind, data in entries)
    head = b"EXTH" + struct.pack(">II", len(body) + 12, len(entries)) + body
    return head + b"\0" * (-len(head) % 4)


def record0(*, compression, text, records, encoding, title, locale, version, first_image=NONE, ncx=NONE, flags=0,
            meta=b"", size=248):
    head = bytearray(b"\0" * size)
    struct.pack_into(">HHIHHHH", head, 0, compression, 0, text, records, RECORD, 0, 0)
    head[16:20] = b"MOBI"
    struct.pack_into(">IIIII", head, 20, size - 16, 2, encoding, 0x5645524F, version)
    head[40:80] = b"\xff" * 40
    struct.pack_into(">IIII", head, 80, records + 1, size + len(meta), len(title), locale)
    struct.pack_into(">II", head, 104, version, first_image)
    struct.pack_into(">I", head, 128, 0x40 if meta else 0)
    struct.pack_into(">II", head, 164, NONE, 0)
    struct.pack_into(">HI", head, 242, flags, ncx)
    return bytes(head) + meta + title + b"\0\0"


def database(name, records):
    offset = 78 + 8 * len(records) + 2
    table = b""
    for i, record in enumerate(records):
        table += struct.pack(">II", offset, 2 * i)
        offset += len(record)
    head = name.encode().ljust(32, b"\0") + b"\0" * 28 + b"BOOKMOBI" + struct.pack(">IIH", 2 * len(records), 0, len(records))
    return head + table + b"\0\0" + b"".join(records)


def ncx(entries):
    """The contents index of (offset, title, level): an INDX header with its
    TAGX, one INDX record of entries, and one of titles."""
    def vwi(n):
        parts = [n & 0x7F | 0x80]
        while n := n >> 7:
            parts.insert(0, n & 0x7F)
        return bytes(parts)
    def indx(words):
        head = bytearray(b"INDX" + b"\0" * 188)
        for word, value in words.items():
            struct.pack_into(">I", head, 4 + 4 * word, value)
        return bytes(head)
    # Tags: 1 offset, 3 title, 4 level, all present in every entry.
    tagx = b"TAGX" + struct.pack(">II", 28, 1) + bytes([1, 1, 1, 0, 3, 1, 2, 0, 4, 1, 4, 0, 0, 0, 0, 1])
    titles, body, offsets = b"", b"", []
    for i, (offset, title, level) in enumerate(entries):
        offsets.append(192 + len(body))
        body += b"\x03%03d" % i + b"\x07" + vwi(offset) + vwi(len(titles)) + vwi(level)
        titles += vwi(len(title.encode())) + title.encode()
    idxt = b"IDXT" + b"".join(struct.pack(">H", o) for o in offsets)
    return [indx({0: 192, 5: 1, 12: 1, 44: 192}) + tagx,
            indx({0: 192, 4: 192 + len(body), 5: len(entries)}) + body + idxt,
            titles]


def prose(place, count):
    return "".join(
        f"<p>{n}. The harbour master walked down to {place} before the café opened — quietly, as he did every "
        f"morning — and counted the boats that had come home in the night. He wrote each name in a blue notebook "
        f"and waved to the baker across the water.</p>"
        for n in range(1, count + 1))


def harbour(padding=0):
    # Links hold a byte offset of the text, always ten digits, so filling
    # them in doesn't move anything.
    html = ('<html><head><guide></guide></head><body>'
            '<h1>A Harbour Tale</h1><p>A made-up story for testing.</p>'
            '<p><a filepos=@second@>Go to the second chapter</a></p>'
            '<mbp:pagebreak/><a id="one"></a><h2>The First Boat</h2>' + prose("the first pier", 60)
            + '<mbp:pagebreak/><h2>The Lantern Room</h2><p><img recindex="00002"/></p>'
            + '<p>A lamp called zephyrine hung over the stairs.</p>' + prose("the lantern room", 40)
            + '<h3>A Letter</h3>' + prose("the post office", 20)
            + '<p>It ends here.</p></body></html>')
    html = html.replace("for testing.", "for testing." + "." * padding)
    second = '<h2>The Lantern Room'
    html = html.replace("@second@", "%010d" % html.replace("@second@", "0" * 10).encode().index(second.encode()))
    text = html.encode()
    contents = [(text.index(f"<h{size}>{title}".encode()), title, level)
                for title, size, level in [("The First Boat", 2, 0), ("The Lantern Room", 2, 0), ("A Letter", 3, 1)]]
    # At least one record must end inside a character: shift the text until so.
    packed, cut = [], 0
    for i in range(0, len(text), RECORD):
        rest = 0
        while i + RECORD + rest < len(text) and text[i + RECORD + rest] & 0xC0 == 0x80:
            rest += 1
        cut += rest > 0
        overlap = text[i + RECORD:i + RECORD + rest]
        packed.append(palmdoc(text[i:i + RECORD]) + overlap + bytes([rest]) + trailing(200 if i == RECORD else 3))
    if not cut:
        return harbour(padding + 1)
    index = len(packed) + 1
    cover = png(60, 90, lambda x, y: (40, 90, 160) if y > 45 + x // 6 else (230, 200, 150))
    meta = exth([(100, "Mara Lindqvist".encode()), (100, "Zoë Márquez".encode()),
                 (103, b"<p>A harbour, a lamp and a blue notebook.</p>"),
                 (104, b"9780000000002"), (105, b"Travel"), (105, b"Short stories"),
                 (201, struct.pack(">I", 0)), (503, b"A Harbour Tale &amp; Other Boats"), (524, b"en-gb")])
    head = record0(compression=2, text=len(text), records=len(packed), encoding=65001, title=b"Harbour",
                   locale=9, version=6, first_image=index + 3, ncx=index, flags=3, meta=meta)
    # KindleGen keeps the book's source in a record like this. Zeros here, to
    # reach the 30 KB from which crengine caches a book.
    source = b"SRCS" + b"\0" * 24 * 1024
    return database("Harbour", [head, *packed, *ncx(contents), cover, jpeg(), source,
                                b"\xe9\x8e\r\n"])


def old():
    plain = "".join(f"<p>{n}. Le vieux port dormait encore quand la barque rouge quitta le quai sans bruit, "
                    f"et le gardien la regarda partir vers le large.</p>" for n in range(1, 161))
    html = ("<html><head></head><body><h1>Le Port</h1>" + plain
            + "<h1>La Mar\xe9e</h1><p>La mar\xe9e monta jusqu\x92\xe0 la jet\xe9e \x97 et l\x92\x9cuvre fut finie.</p></body></html>")
    text = html.encode("latin-1")
    records = [text[i:i + RECORD] for i in range(0, len(text), RECORD)]
    head = record0(compression=1, text=len(text), records=len(records), encoding=1252, title=b"Le Port endormi \xe0 l\x92aube",
                   locale=1036, version=4)
    return database("Le_Port", [head, *records])


PAGES = 10


def page(n):
    return png(60, 90, lambda x, y: (20 * n,) * 3)


def manga():
    # Page n is picture 11 - n: the text's order counts, not the file's.
    html = '<html><head><guide></guide></head><body>'
    starts = {}
    for n in range(1, PAGES + 1):
        starts[n] = len(html)
        html += f'<p height="0pt" width="0pt" align="center"><img recindex="{PAGES + 1 - n:05}" align="baseline"/></p><mbp:pagebreak/>'
    text = (html + "</body></html>").encode()
    packed = [palmdoc(text[i:i + RECORD]) for i in range(0, len(text), RECORD)]
    index = len(packed) + 1
    meta = exth([(100, b"Mara Lindqvist"), (201, struct.pack(">I", PAGES - 1)), (503, b"The Paper Boat 1"), (524, b"en"),
                 (525, b"horizontal-rl"), (527, b"rtl")])
    head = record0(compression=2, text=len(text), records=len(packed), encoding=65001, title=b"Boat", locale=9,
                   version=6, first_image=index + 3, ncx=index, meta=meta)
    return database("Boat", [head, *packed, *ncx([(starts[1], "Low Tide", 0), (starts[6], "High Tide", 0)]),
                             *(page(n) for n in range(PAGES, 0, -1)), b"\xe9\x8e\r\n"])


def manga_kf8():
    def base32(n):
        digits = "0123456789ABCDEFGHIJKLMNOPQRSTUV"
        return "".join(digits[n >> shift & 31] for shift in (15, 10, 5, 0))
    def embed(n):
        return f"kindle:embed:{base32(n)}?mime=image/png"
    body = ""
    for n in range(1, PAGES + 1):
        picture = '<img src="kindle:flow:0002?mime=image/svg+xml"/>' if n == 1 else f'<img src="{embed(n)}"/>'
        body += ('<html><head><title>Page</title><link href="kindle:flow:0001?mime=text/css"/></head><body></body></html>'
                 f'<div>{picture}</div><div class="zoom"><img src="{embed(n)}"/></div>')
    flows = [body, ".zoom{display:none}" + "/* not text */" * 400,
             f'<svg xmlns:xlink="http://www.w3.org/1999/xlink"><image xlink:href="{embed(1)}"/></svg>']
    text = "".join(flows).encode()
    packed = [palmdoc(text[i:i + RECORD]) for i in range(0, len(text), RECORD)]
    bounds, at = b"", 0
    for flow in flows:
        bounds += struct.pack(">II", at, at + len(flow))
        at += len(flow)
    fdst = b"FDST" + struct.pack(">II", 12, len(flows)) + bounds
    meta = exth([(100, b"Mara Lindqvist"), (122, b"true"), (201, struct.pack(">I", 0)), (503, b"The Paper Boat 2"), (524, b"en"),
                 (525, b"horizontal-rl")])
    head = bytearray(record0(compression=2, text=len(text), records=len(packed), encoding=65001, title=b"Boat",
                             locale=9, version=8, first_image=len(packed) + 1, meta=meta))
    struct.pack_into(">II", head, 192, len(packed) + 1 + PAGES, len(flows))
    return database("Boat", [bytes(head), *packed, *(page(n) for n in range(1, PAGES + 1)), fdst, b"\xe9\x8e\r\n"])


if __name__ == "__main__":
    (out / "harbour.mobi").write_bytes(harbour())
    (out / "manga.mobi").write_bytes(manga())
    (out / "manga-kf8.mobi").write_bytes(manga_kf8())
    (out / "old.prc").write_bytes(old())
