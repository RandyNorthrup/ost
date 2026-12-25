#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""No Qt.formatDate( or Date.fromLocaleDateString( in the app's QML and
JavaScript (TASK-1160).

Qt.formatDate turns its JavaScript Date into a QDate first, and a Date at
exactly 00:00:00 UTC becomes the UTC day, any other time the local one
(measured with Qt 6.11.2, TZ=America/Los_Angeles, 2027-01-03T00:00:00Z:
Qt.formatDate gives the 3rd; Qt.formatDateTime, toLocaleDateString and
getDate the 2nd; a second later all agree). West of UTC a meeting at
4:00 PM Pacific in winter got the next day's name in the channel Meetings
pane. Use theme.fmtDate (typed: th.fmtDate), which formats the local day:
LocalDate.parse(d).toLocaleDateString(Qt.locale(), format).

Date.fromLocaleDateString is the same trap the other way: its QDate comes
back as that day's UTC midnight ("2027-01-03" read as Sat Jan 2 16:00 in
Pacific time), so its getDate() is the day before west of UTC. Use
LocalDate.parse("yyyy-MM-dd"), that day's local midnight.

    tools/lint/qml_format_date.py [folder ...]   # default: desktop/qml

prints each use as file:line with the reason and exits 1 if there is any.
"""
import glob
import os
import re
import sys

# Each refused call and why, with what to use instead.
CALLS = [
    (re.compile(r"\bQt\s*\.\s*formatDate\s*\("),
     "Qt.formatDate gives the UTC day for a time at exactly 00:00:00 UTC (the local day otherwise); "
     "use theme.fmtDate(d, format) (th.fmtDate where the theme is typed), which formats the local day"),
    (re.compile(r"\bDate\s*\.\s*fromLocaleDateString\s*\("),
     "Date.fromLocaleDateString gives the day's UTC midnight, the day before west of UTC; "
     "use LocalDate.parse(\"yyyy-MM-dd\") (local_date.mjs), the day's local midnight"),
]


def code_of(text):
    """Each line's code with comments (// to the line's end, /* */) and the
    insides of strings left out: either may name Qt.formatDate."""
    out, in_comment = [], False
    for line in text.split("\n"):
        code, i, n, quote = [], 0, len(line), None
        while i < n:
            c = line[i]
            if in_comment:
                if line.startswith("*/", i):
                    in_comment = False
                    i += 2
                else:
                    i += 1
                continue
            if quote:
                if c == "\\":
                    i += 2
                    continue
                if c == quote:
                    code.append(c)
                    quote = None
                i += 1
                continue
            if c in "\"'`":
                quote = c
            elif line.startswith("//", i):
                break
            elif line.startswith("/*", i):
                in_comment = True
                i += 2
                continue
            code.append(c)
            i += 1
        out.append("".join(code))
    return out


def uses(text):
    """[(line number, line, reason)] for each refused call in `text`."""
    lines = text.split("\n")
    return [(n, lines[n - 1].strip(), why) for n, code in enumerate(code_of(text), 1)
            for call, why in CALLS if call.search(code)]


def main(argv):
    folders = argv or ["desktop/qml"]
    hits = []
    for folder in folders:
        for ext in ("qml", "js", "mjs"):
            for path in sorted(glob.glob(os.path.join(folder, "**", "*." + ext), recursive=True)):
                with open(path, encoding="utf-8", errors="replace") as f:
                    for n, line, why in uses(f.read()):
                        hits.append(f"{path}:{n}: {line[:100]}\n    {why}")
    if hits:
        print("\n".join(hits))
        print(f"qml_format_date: {len(hits)} call(s) that take the UTC day for the local one")
        return 1
    print(f"qml_format_date: no Qt.formatDate or Date.fromLocaleDateString ({', '.join(folders)})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
