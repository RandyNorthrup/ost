#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""A line that starts with "(", "[" or a backtick after a line that ends an
expression belongs to that line: JavaScript adds no semicolon there.

    copilotSent = true
    (copilotHost.item as WebApp).sendFrameMessage(...)

is `copilotSent = true(...)`: no qmllint finding, no syntax error, and the
call never happens (Codex on #929, 2026-12-24: the Copilot pane's prompt and
capabilities were never sent). A cast belongs in a local first:
`const app = copilotHost.item as WebApp`.

    tools/lint/asi_paren.py [folder ...]   # default: desktop/qml

prints each such line as file:line and exits 1 if there is any.
"""
import glob
import os
import re
import sys

# A line ending in one of these goes on into the next one by itself: an
# operator, an opening bracket, a comma, a statement's or a block's end.
CONTINUES = re.compile(r"(?:[;{(\[,:?=&|+\-*/<>!}%^~]|=>|\breturn|\belse)$")
# A control statement's head: the next line is its body.
HEAD = re.compile(r"^(?:\}\s*)?(?:else\s+)?(?:if|for|while|switch|catch|with)\b.*\)$")


def hazards(text):
    """[(line number, previous code, this line's code)] for each line of
    QML or JavaScript `text` that starts with "(", "[" or "`" right after a
    line that ends an expression."""
    found, prev, in_comment = [], "", False
    for n, line in enumerate(text.split("\n"), 1):
        code = line.strip()
        if in_comment:
            if "*/" in code:
                in_comment = False
                code = code.split("*/", 1)[1].strip()
            else:
                continue
        if code.startswith("/*"):
            if "*/" not in code:
                in_comment = True
            continue
        code = re.sub(r"\s+//.*$", "", code)
        if not code or code.startswith("//"):
            continue
        if code[0] in "([`" and prev and not CONTINUES.search(prev) and not HEAD.match(prev):
            found.append((n, prev, code))
        prev = code
    return found


def main(argv):
    folders = argv or ["desktop/qml"]
    hits = []
    for folder in folders:
        for ext in ("qml", "js", "mjs"):
            for path in sorted(glob.glob(os.path.join(folder, "**", "*." + ext), recursive=True)):
                with open(path, encoding="utf-8", errors="replace") as f:
                    for n, prev, code in hazards(f.read()):
                        hits.append(f"{path}:{n}: {code[:70]!r} joins {prev[-50:]!r}")
    if hits:
        print("\n".join(hits))
        print(f"asi_paren: {len(hits)} line(s) that JavaScript joins to the line before; "
              "put the cast or the bracket in a local first (const app = x as T)")
        return 1
    print(f"asi_paren: no line joins the one before it ({', '.join(folders)})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
