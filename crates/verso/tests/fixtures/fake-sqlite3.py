#!/usr/bin/env python3
"""The Kindle's `sqlite3` program as far as Verso uses it, for tests and
simulator captures: `fake-sqlite3.py [-readonly] [-separator S] DB SQL`.

A `DB.busy` file with a number in it makes that many runs fail as if Amazon's
software were writing to the catalog.
"""

import pathlib
import sqlite3
import sys

args = sys.argv[1:]
readonly = "-readonly" in args
if readonly:
    args.remove("-readonly")
separator = "|"
if "-separator" in args:
    at = args.index("-separator")
    separator = args[at + 1]
    del args[at : at + 2]
db, sql = args
if not readonly and sql.lstrip().upper().startswith("SELECT"):
    # Tests write their catalog with this; Verso only ever reads one.
    sys.exit("fake-sqlite3.py: Verso must open the catalog with -readonly")

busy = pathlib.Path(db + ".busy")
if busy.exists() and int(busy.read_text()) > 0:
    # Whole at any moment: a test may be reading it.
    left = busy.with_suffix(".left")
    left.write_text(str(int(busy.read_text()) - 1))
    left.replace(busy)
    sys.exit("Error: in prepare, database is locked (5)")

try:
    uri = pathlib.Path(db).absolute().as_uri() + ("?mode=ro" if readonly else "")
    connection = sqlite3.connect(uri, uri=True, timeout=0, isolation_level=None)
    for statement in filter(str.strip, sql.split(";")):
        for row in connection.execute(statement):
            print(separator.join("" if cell is None else str(cell) for cell in row))
except sqlite3.Error as error:
    sys.exit(f"Error: {error}")
