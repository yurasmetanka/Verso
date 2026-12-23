#!/usr/bin/env python3
"""Original, redistributable KFX fixtures, written byte by byte.

lantern.kfx is one file with the ways a book can hold its text: chapters
listed in the reading order, a story inside a story, a shared piece, text
written straight into an element, Japanese with readings, a table, a list, a
note, two page templates, and one string nothing shows. Its pictures are a
cover, a JPEG, a JPEG XR with a PNG twin, and a JPEG XR without one.
split.kfx keeps its metadata and picture in files of split.sdr, as Kindles
do. The first numbers its own names; the second uses the main file's numbers.
It ends with formulas: as MathML, with a description, and two with neither.
fixed.kfx says its pages are fixed.
Tests make the damaged and protected variants by changing lantern.kfx."""
import importlib.util
import struct
from decimal import Decimal
from pathlib import Path

here = Path(__file__).resolve().parent
out = here.parent / "crates/verso/tests/fixtures"
# The picture writers.
spec = importlib.util.spec_from_file_location("mobi", here / "gen-mobi-fixtures.py")
mobi = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mobi)

# Names in Amazon's shared table, with the numbers they are written as.
NAME, FONT_STYLE, FONT_WEIGHT, FONT_SIZE, ALIGN, LINE_HEIGHT = 4, 12, 13, 16, 34, 42
TEMPLATES, EVENTS, OFFSET, LENGTH, CONTENT, ITEMS = 141, 142, 143, 144, 145, 146
COLUMNS, ROWS, HEADER = 148, 149, 151
ID, LAYOUT, STYLE, STORY, TYPE, FORMAT = 155, 156, 157, 259, 159, 161
RESOURCE, LOCATION, ORDERS, SECTIONS, STYLE_NAME = 164, 165, 169, 170, 173
SECTION_NAME, SOURCE, STORY_NAME, ORDER_NAME, LINK, ANCHOR_NAME = 174, 175, 176, 178, 179, 180
POSITION, URI, TOC, NAV_TYPE, NAV_NAME, LABELLED, LABEL, TARGET, ENTRIES = 183, 186, 212, 235, 239, 241, 244, 246, 247
METADATA, SECTION, ANCHOR, TEXT, BOX, IMAGE, LIST, LIST_ITEM, TABLE, ROW = (
    258, 260, 266, 269, 270, 271, 276, 277, 278, 279)
JPG, PNG, JXR, UNIT, VALUE, EM, REM, INLINE = 285, 284, 548, 306, 307, 308, 505, 283
CENTER, SCALE_FIT, DEFAULT, BOLD, ITALIC = 320, 326, 351, 361, 382
NAVIGATION, NAV_CONTAINER, NAV_CONTAINERS, NAV_UNIT, INDEX = 389, 391, 392, 393, 403
RAW_IMAGE, WIDTH, HEIGHT, BODY, BOOK_METADATA, GROUPS, KEY, CATEGORY = (
    417, 422, 423, 454, 490, 491, 492, 495)
DOCUMENT, ALT, SHARED, CLASS, DISPLAY, NOTE, FOOTNOTE = 538, 584, 608, 615, 616, 617, 281
ANNOTATIONS, NOTE_TYPE, MATH, MATHML = 683, 687, 688, 690
RENDER, VARIANTS, RUBY, RUBY_NAME, RUBY_ID, HEADING = 601, 635, 756, 757, 758, 790
POSITION_START, POSITION_ELEMENT, POSITIONS = 184, 185, 265
SHARED_TABLE = 851


class Sym:
    """A symbol: a number of the shared table, or a name of the file's own."""
    def __init__(self, name):
        self.name = name


class Raw(bytes):
    pass


def varuint(n):
    parts = [n & 0x7F | 0x80]
    while n := n >> 7:
        parts.insert(0, n & 0x7F)
    return bytes(parts)


def uint(n):
    return n.to_bytes((n.bit_length() + 7) // 8, "big")


class Container:
    """One KFX file. Names get numbers as they are first written. One that
    `borrows` names uses another file's numbers and has no table."""
    def __init__(self, borrows=None):
        self.names, self.pieces, self.own = borrows.names if borrows else [], [], not borrows

    def number(self, name):
        if isinstance(name, int):
            return name
        if name not in self.names:
            self.names.append(name)
        return SHARED_TABLE + 1 + self.names.index(name)

    def ion(self, value):
        def tagged(kind, body):
            if len(body) < 14:
                return bytes([kind << 4 | len(body)]) + body
            return bytes([kind << 4 | 14]) + varuint(len(body)) + body
        if isinstance(value, Sym):
            return tagged(7, uint(self.number(value.name)))
        if isinstance(value, bool):
            return b"\x11" if value else b"\x10"
        if isinstance(value, int):
            return tagged(2, uint(value))
        if isinstance(value, Decimal):
            _, digits, exponent = value.as_tuple()
            digits = uint(int("".join(map(str, digits))))
            if digits and digits[0] & 0x80:
                digits = b"\0" + digits
            return tagged(5, bytes([0x80 | (0x40 if exponent < 0 else 0) | abs(exponent)]) + digits)
        if isinstance(value, str):
            return tagged(8, value.encode())
        if isinstance(value, list):
            return tagged(11, b"".join(map(self.ion, value)))
        if isinstance(value, tuple):
            # A value with an annotation.
            note = varuint(self.number(value[0]))
            return tagged(14, varuint(len(note)) + note + self.ion(value[1]))
        return tagged(13, b"".join(varuint(self.number(key)) + self.ion(v) for key, v in value.items()))

    def add(self, kind, name, value):
        """A piece of the book. One with no name of its own has its kind's."""
        self.pieces.append((kind, self.number(name or kind), value))

    def file(self):
        start = b"\xe0\x01\x00\xea"
        entity_head = start + self.ion({410: 0, 411: 0})
        entities, index = b"", b""
        for kind, name, value in self.pieces:
            data = value if isinstance(value, Raw) else start + self.ion(value)
            entity = b"ENTY" + struct.pack("<HI", 1, 10 + len(entity_head)) + entity_head + data
            index += struct.pack("<IIQQ", name, kind, len(entities), len(entity))
            entities += entity
        imported = {4: "YJ_symbols", 5: 10, 8: SHARED_TABLE}
        symbols = start + self.ion((3, {6: [imported], 7: list(self.names)})) if self.own else b""
        at = 18
        info = start + self.ion({409: "CR!VERSOFIXTURE", 410: 0, 411: 0, 412: 4096, 413: at, 414: len(index),
                                 415: at + len(index), 416: len(symbols)})
        # What made the file, as text after everything else.
        maker = b'[{key:"kfxgen_package_version",value:"verso-fixtures"}]'
        head = index + symbols + info + maker
        return (b"CONT" + struct.pack("<HIII", 2, at + len(head), at + len(index) + len(symbols), len(info))
                + head + entities)


class Book:
    def __init__(self, main=None):
        self.main = main or Container()
        self.texts, self.toc, self.sections, self.eid = [], [], [], 1000
        self.lengths = {}

    def id(self):
        self.eid += 1
        return self.eid

    def string(self, text):
        self.texts.append(text)
        return {NAME: Sym("content_1"), INDEX: len(self.texts) - 1}

    def text(self, text, **more):
        fields = {ID: self.id(), TYPE: Sym(TEXT), CONTENT: self.string(text)}
        self.lengths[fields[ID]] = len(text)
        for key, value in more.items():
            fields[globals()[key]] = value
        return fields

    def heading(self, text, level):
        item = self.text(text, STYLE=Sym("s-heading"), HEADING=level)
        self.toc.append((text, item[ID], level))
        return item

    def image(self, resource, **more):
        return {ID: self.id(), TYPE: Sym(IMAGE), SOURCE: Sym(resource),
                **{globals()[key]: value for key, value in more.items()}}

    def formula(self, *notes):
        """A formula, whose notes are its source and its description."""
        notes = [{NOTE_TYPE: Sym(kind), CONTENT: self.string(text)} for kind, text in notes]
        return {ID: self.id(), TYPE: Sym(BOX), CLASS: Sym(MATH), **({ANNOTATIONS: notes} if notes else {})}

    def story(self, name, items):
        self.main.add(STORY, name, {STORY_NAME: Sym(name), ITEMS: items})

    def section(self, name, *templates):
        self.sections.append(name)
        self.main.add(SECTION, name, {SECTION_NAME: Sym(name), TEMPLATES: list(templates)})

    def page(self, story):
        return {ID: self.id(), STORY_NAME: Sym(story), TYPE: Sym(TEXT)}

    def anchor(self, name, value):
        self.main.add(ANCHOR, name, {ANCHOR_NAME: Sym(name), **value})

    def style(self, name, fields):
        self.main.add(STYLE, name, {STYLE_NAME: Sym(name), **fields})

    def picture(self, name, kind, size, data, into=None, **more):
        """A picture and its description, which names it by a string."""
        into = into or self.main
        into.add(RESOURCE, name, {SOURCE: Sym(name), FORMAT: Sym(kind), LOCATION: f"resource/{name}",
                                  WIDTH: size[0], HEIGHT: size[1],
                                  **{globals()[key]: value for key, value in more.items()}})
        into.add(RAW_IMAGE, f"resource/{name}", Raw(data))

    def positions(self):
        """The table of where each element starts, in characters of the book:
        here in the order of their numbers, with one for all that isn't text.
        Long texts have a second entry, for the part from the tenth character."""
        table, start = [], 0
        for eid in range(1001, self.eid + 1):
            length = self.lengths.get(eid, 1)
            table.append({POSITION_START: start, POSITION_ELEMENT: eid})
            if length > 100:
                table.append({POSITION_START: start + 10, POSITION_ELEMENT: eid, OFFSET: 10})
            start += length
        self.main.add(POSITIONS, None, table)

    def finish(self, metadata, into=None, fixed=False):
        order = [{ORDER_NAME: Sym(DEFAULT), SECTIONS: [Sym(name) for name in self.sections]}]
        self.main.add(CONTENT, "content_1", {NAME: Sym("content_1"), ITEMS: self.texts})
        self.main.add(DOCUMENT, None, {ORDERS: order})
        units, levels = [], []
        for title, eid, level in self.toc:
            unit = {LABELLED: {LABEL: title}, TARGET: {ID: eid, OFFSET: 0}, ENTRIES: []}
            while levels and levels[-1][0] >= level:
                levels.pop()
            (levels[-1][1][ENTRIES] if levels else units).append((NAV_UNIT, unit))
            levels.append((level, unit))
        # Amazon's tools add a list of headings like this one before it.
        headings = [(NAV_UNIT, {LABELLED: {LABEL: "heading-nav-unit"}, TARGET: {ID: self.toc[0][1], OFFSET: 0}})]
        self.main.add(NAVIGATION, None, [{ORDER_NAME: Sym(DEFAULT), NAV_CONTAINERS: [
            (NAV_CONTAINER, {NAV_TYPE: Sym(798), NAV_NAME: Sym("nav-headings"), ENTRIES: headings}),
            (NAV_CONTAINER, {NAV_TYPE: Sym(TOC), NAV_NAME: Sym("nav-toc"), ENTRIES: units})]}])
        into = into or self.main
        groups = {"kindle_title_metadata": metadata}
        if fixed:
            groups["kindle_capability_metadata"] = [("yj_fixed_layout", 1)]
        into.add(BOOK_METADATA, None, {GROUPS: [
            {CATEGORY: name, METADATA: [{KEY: key, VALUE: value} for key, value in items]}
            for name, items in groups.items()]})


def prose(place, count):
    return [f"{n}. The keeper climbed to {place} before the café opened — quietly, as every evening — and wrote "
            f"the colour of the sea in a small green notebook. Then he lit the lamp and waved to the ferry."
            for n in range(1, count + 1)]


def cover():
    return mobi.png(60, 90, lambda x, y: (250, 220, 120) if abs(x - 30) < y // 6 else (30, 40, 90))


# The start of a JPEG XR file. Nothing in Verso can show one, so the rest is
# left out.
JPEG_XR = b"II\xbc\x01" + b"\0" * 28


def lantern():
    book = Book()
    book.picture("cover", PNG, (60, 90), cover())
    book.picture("lamp", JPG, (160, 96), mobi.jpeg())
    book.picture("chart", JXR, (80, 40), JPEG_XR, VARIANTS=[Sym("chart-png")])
    book.picture("chart-png", PNG, (80, 40), mobi.png(80, 40, lambda x, y: (x * 3, x * 3, x * 3)))
    book.picture("map", JXR, (80, 40), JPEG_XR)
    book.style("s-heading", {FONT_WEIGHT: Sym(BOLD), FONT_SIZE: {VALUE: Decimal("1.5"), UNIT: Sym(REM)},
                             ALIGN: Sym(CENTER)})
    book.style("s-italic", {FONT_STYLE: Sym(ITALIC)})
    book.style("s-line", {LINE_HEIGHT: {VALUE: Decimal("1.2"), UNIT: Sym(EM)}})
    book.style("s-wide", {COLUMNS: 2})
    book.style("s-tall", {ROWS: 2})
    line = Sym("s-line")

    # A cover is a page that holds only a picture, fitted to it.
    book.story("story-cover", [book.image("cover")])
    book.section("section-cover", {**book.page("story-cover"), TYPE: Sym(BOX), LAYOUT: Sym(SCALE_FIT)})

    note = book.text("1. The lamp was called zephyrine.", CLASS=Sym(FOOTNOTE))
    ending = book.text("It ends here.")
    book.anchor("to-note", {POSITION: {ID: note[ID], OFFSET: 0}})
    book.anchor("to-ending", {POSITION: {ID: ending[ID]}})
    book.anchor("to-web", {URI: "https://example.com/?a=1&b=2"})

    # Chapter one. Offsets count characters, not bytes.
    linked = "Déjà vu: the lamp1 burned until the ending, says the web."
    at = linked.index
    book.main.add(SHARED, "shared-line", book.text("A shared line, kept apart from the story.", STYLE=line))
    book.main.add(RUBY, "readings", {RUBY_NAME: Sym("readings"), ITEMS: [
        {RUBY_ID: 1, TYPE: Sym(TEXT), CONTENT: book.string("とうだい")}]})
    book.story("story-inner", [book.text("A story inside the story.")])
    book.story("story-one", [
        book.heading("The First Evening", 1),
        book.text(linked, STYLE=line, EVENTS=[
            {OFFSET: at("lamp"), LENGTH: 4, STYLE: Sym("s-italic")},
            {OFFSET: at("lamp") + 4, LENGTH: 1, LINK: Sym("to-note"), DISPLAY: Sym(NOTE)},
            {OFFSET: at("ending"), LENGTH: 6, LINK: Sym("to-ending")},
            {OFFSET: at("web"), LENGTH: 3, LINK: Sym("to-web")}]),
        Sym("shared-line"),
        {ID: book.id(), TYPE: Sym(BOX), STORY_NAME: Sym("story-inner")},
        {ID: book.id(), TYPE: Sym(TEXT), ITEMS: ["Written straight ", {
            ID: book.id(), TYPE: Sym(TEXT), CONTENT: book.string("into"), RENDER: Sym(INLINE)}, " the element."]},
        book.text("The 灯台 stood <alone> & lit.", EVENTS=[
            {OFFSET: 4, LENGTH: 2, RUBY_NAME: Sym("readings"), RUBY_ID: 1}]),
        *[book.text(text, STYLE=line) for text in prose("the gallery", 70)],
        note])
    book.section("section-one", book.page("story-one"))

    # Chapter two, with a second page template.
    def cell(text, **more):
        return book.text(text, **more)

    def row(*cells):
        return {ID: book.id(), TYPE: Sym(ROW), ITEMS: list(cells)}
    book.story("story-two", [
        book.heading("The Lamp Room", 1),
        book.image("lamp"),
        book.image("chart"),
        book.image("map", ALT="A map of the bay"),
        {ID: book.id(), TYPE: Sym(TABLE), ITEMS: [
            {ID: book.id(), TYPE: Sym(HEADER), ITEMS: [row(cell("Night"), cell("Ships", STYLE=Sym("s-wide")))]},
            {ID: book.id(), TYPE: Sym(BODY), ITEMS: [
                row(cell("Monday", STYLE=Sym("s-tall")), cell("four"), cell("north")),
                row(cell("nine"), cell("south"))]}]},
        {ID: book.id(), TYPE: Sym(LIST), ITEMS: [
            {ID: book.id(), TYPE: Sym(LIST_ITEM), CONTENT: book.string(text)} for text in ("oil", "wicks")]},
        *[book.text(text, STYLE=line) for text in prose("the lamp room", 60)],
        book.heading("A Letter", 2),
        *[book.text(text, STYLE=line) for text in prose("the letter box", 20)]])
    book.story("story-side", [ending])
    book.section("section-two", book.page("story-side"), book.page("story-two"))

    book.string("This string has no place in any story.")
    book.positions()
    book.finish([("title", "The Lantern Keeper & Other Lights"), ("author", "Mara Lindqvist"),
                 ("author", "Zoë Márquez"), ("language", "en-GB"), ("ASIN", "B00VERSO01"),
                 ("description", "<p>A lamp, a ferry and a green notebook.</p>"), ("cover_image", "cover")])
    return book.main.file()


def split():
    book, metadata = Book(), Container()
    pictures = Container(borrows=book.main)
    # Shifts this file's numbers, so mixing them up can't go unnoticed.
    metadata.number("only-in-metadata")
    book.picture("cover", PNG, (60, 90), cover(), into=pictures)
    book.story("story-one", [book.heading("The Split Chapter", 1), book.image("cover"),
                             book.text("Its picture comes from another file."),
                             book.formula((MATHML, "<math><mi>e</mi><mo>=</mo><mn>7</mn></math>")),
                             book.formula((MATHML, "not MathML"), (ALT, "the square root of two")),
                             book.formula((MATHML, "not MathML either"), (ALT, "no accessible name found.")),
                             book.formula()])
    book.section("section-one", book.page("story-one"))
    book.finish([("title", "A Book in Three Files"), ("author", "Mara Lindqvist"), ("language", "en"),
                 ("cover_image", "cover")], into=metadata)
    # The main file last: it has the names the others added.
    metadata, pictures = metadata.file(), pictures.file()
    return book.main.file(), metadata, pictures


def fixed():
    book = Book()
    book.story("story-one", [book.heading("Page", 1)])
    book.section("section-one", book.page("story-one"))
    book.finish([("title", "Fixed Pages"), ("author", "Mara Lindqvist"), ("language", "en")], fixed=True)
    return book.main.file()


(out / "lantern.kfx").write_bytes(lantern())
(out / "fixed.kfx").write_bytes(fixed())
side = out / "split.sdr/assets"
(side / "attachables").mkdir(parents=True, exist_ok=True)
for path, data in zip([out / "split.kfx", side / "metadata.kfx", side / "attachables/pictures.azw9.res"], split()):
    path.write_bytes(data)
