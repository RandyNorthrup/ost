#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""An item that tells assistive tech it is on or off (`Accessible.checked`)
must also say it can be (`Accessible.checkable: true`): Qt passes the
checked state on to AT-SPI and UI Automation as it is, but a screen reader
only speaks "pressed" or "not pressed" for an item that is checkable
(TASK-1206). Qt makes a check box, a radio button and a switch checkable by
itself (QQuickAccessibleAttached::setRole); a button, a menu item, a tab or
an item with no role it leaves alone, so the format bar's Bold was never
heard as on.

An object passes when it sets `Accessible.checkable`, when its
`Accessible.role` is CheckBox, RadioButton or Switch, or when it sets a
Qt Quick Controls `checkable:` of its own (the control then says it).

    tools/lint/qml_checkable.py [folder ...]   # default: desktop/qml

prints each such object as file:line (the line of its Accessible.checked)
and exits 1 if there is any.
"""
import glob
import os
import re
import sys

CHECKED = re.compile(r"(?:^|[;{\s])Accessible\.checked\s*:")
# (A literal false says the item can't be on or off: no answer.)
CHECKABLE = re.compile(r"(?:^|[;{\s])(?:Accessible\.)?checkable\s*:(?![ \t]*false[ \t]*(?:$|[;}\n]))")
SELF_CHECKABLE = re.compile(r"(?:^|[;{\s])Accessible\.role\s*:\s*Accessible\.(?:CheckBox|RadioButton|Switch)\b")


def code_of(line):
    """The line without its strings and its // comment, so that a brace or a
    name inside them counts for nothing."""
    out, i, quote = [], 0, None
    while i < len(line):
        c = line[i]
        if quote:
            if c == "\\":
                i += 2
                continue
            if c == quote:
                quote = None
            i += 1
            continue
        if c in "\"'`":
            quote = c
            out.append('""')
        elif line.startswith("//", i):
            break
        else:
            out.append(c)
        i += 1
    return "".join(out)


def findings(text):
    """The line numbers of the Accessible.checked bindings whose object
    doesn't say it can be checked. An object is the innermost brace around
    the binding; its own bindings are those at its depth."""
    stack = [{"checked": [], "ok": False}]
    in_block_comment = False
    bad = []
    for number, raw in enumerate(text.splitlines(), 1):
        line = raw
        if in_block_comment:
            end = line.find("*/")
            if end < 0:
                continue
            line = line[end + 2:]
            in_block_comment = False
        while "/*" in line:
            start = line.find("/*")
            end = line.find("*/", start + 2)
            if end < 0:
                line = line[:start]
                in_block_comment = True
                break
            line = line[:start] + line[end + 2:]
        code = code_of(line)
        # The bindings on this line belong to the object open before its
        # first brace (a one-line object `X { a: 1; b: 2 }` is its own).
        pos = 0
        for i, c in enumerate(code + "\n"):
            if c in "{}\n":
                part = code[pos:i]
                top = stack[-1]
                if CHECKED.search(part):
                    top["checked"].append(number)
                if CHECKABLE.search(part) or SELF_CHECKABLE.search(part):
                    top["ok"] = True
                pos = i + 1
                if c == "{":
                    stack.append({"checked": [], "ok": False})
                elif c == "}" and len(stack) > 1:
                    done = stack.pop()
                    if done["checked"] and not done["ok"]:
                        bad.extend(done["checked"])
    for done in stack:
        if done["checked"] and not done["ok"]:
            bad.extend(done["checked"])
    return sorted(bad)


def main(folders):
    bad = 0
    for folder in folders or ["desktop/qml"]:
        for path in sorted(glob.glob(os.path.join(folder, "**", "*.qml"), recursive=True)):
            with open(path, encoding="utf-8") as f:
                for number in findings(f.read()):
                    print(f"{path}:{number}: Accessible.checked without Accessible.checkable")
                    bad += 1
    if bad:
        print(f"{bad} item(s) say they are on or off but not that they can be (TASK-1206)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
