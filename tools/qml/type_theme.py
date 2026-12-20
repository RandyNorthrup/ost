#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Type the QML theme so its bindings compile to C++ (TASK-0666).

`theme` is the id of the window's Theme (Main.qml, CallWindow.qml, PreJoin.qml),
which the other files reach by context lookup: qmlcachegen can't type that, so
every `theme.<token>` binding in them falls back to the JS engine ("Cannot
access value for name theme"), and so does every read through a holder typed
`var` or `QtObject` ("Cannot load property <token> from QVariant").

For each file it's given (default: every desktop/qml/*.qml), this:
- gives the root a typed alias, `readonly property Theme th: theme` (one context
  lookup for the whole file), or retypes an existing `property var th: theme`;
- turns every unqualified `theme.` into `<root id>.th.`, and `theme` passed on
  as a value (`th: theme` on a child) into `<root id>.th`, as AppRail.qml and
  ChatList.qml have it (TASK-0782): qmlcachegen compiles a read through the
  root's id from any object in the file, but an unqualified `th.` only on the
  root itself (from a nested object it's "Cannot access value for name th");
  a root with no id gets `id: root`;
- retypes holders of the theme declared `var`/`QtObject` (`appTheme`, a nested
  `property QtObject theme: ...`) as `Theme`.
A root that declares `th` for something else uses `thm` instead; a file whose
own `theme` is its Theme (the id) needs nothing.

It leaves a file alone, and says why, where the rewrite could change what a
name means: a property, JS variable or parameter is named `theme`; the root
id is also another object's id (an inline component's too) or property, a JS
variable or a parameter in the file; a root with no id already reads a `root`
from outside; the root's type is a QML type that has a `th` of its own. Type
those by hand.

(Colours still read through QVariant: Theme's properties can be shadowed, and
`final`, which would stop that, is Qt 6.10+ syntax: Qt 6.9 can't parse it.)

    tools/qml/type_theme.py [--check] [files...]

--check (lint.sh qml) changes nothing and fails if a file would change, or
can't be typed, unless tools/qml/theme-untyped.txt lists it: so a bare
`theme.` doesn't creep back into a typed file, and a new file starts typed.
The list only shrinks: a listed file that's typed fails it too, until it's
taken off. After a rebase onto the typed tree, run it without --check to
bring a branch's new `theme.` uses over.
"""

import argparse
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
QML = os.path.join(ROOT, "desktop", "qml")
# the files not typed yet (TASK-0666 step 2 types them and removes the list)
UNTYPED = os.path.join(ROOT, "tools", "qml", "theme-untyped.txt")
BARE = re.compile(r"(?<![\w.$])theme\.")
# `theme` itself as a value (`th: theme`, `f(theme)`), not a key or a binding's name
VALUE = re.compile(r"(?<![\w.$])theme(?=\s*(?:;|\)|,|\}|\]|$))", re.M)
ROOT_OPEN = re.compile(r"^([A-Z][\w.]*)\s*\{\s*$")
HOLDER = re.compile(
    r"^(\s*(?:readonly\s+)?property\s+)(?:var|QtObject)(\s+(?:\w*[tT]heme|th)\s*:\s*(?:\w+\.)*(?:appTheme|theme)\s*)$"
)
COMMENT = "/// The window's theme, typed: read it as {rid}.{name}.<token> (TASK-0666)."


class Skip(Exception):
    """The file can't be typed mechanically; the message says why."""


def code_spans(text):
    """[(start, end)] of the text that's code: not in // or /* */ comments or string literals."""
    spans, i, n, start = [], 0, len(text), 0
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            spans.append((start, i))
            i = text.find("\n", i)
            i = n if i < 0 else i
            start = i
        elif text.startswith("/*", i):
            spans.append((start, i))
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
            start = i
        elif c in "\"'`":
            # (a ' or " string ends at its line's end at the latest)
            spans.append((start, i))
            j = i + 1
            while j < n and text[j] != c and (c == "`" or text[j] != "\n"):
                j += 2 if text[j] == "\\" else 1
            i = j + 1
            start = i
        elif c == "/" and regex_can_start(text, i):
            # a regular expression literal (its quotes aren't strings'): to
            # its closing / outside a [...] class, on the same line
            j, cls = i + 1, False
            while j < n and text[j] != "\n" and (cls or text[j] != "/"):
                if text[j] == "\\":
                    j += 1
                elif text[j] == "[":
                    cls = True
                elif text[j] == "]":
                    cls = False
                j += 1
            if j < n and text[j] == "/":
                spans.append((start, i))
                i = j + 1
                start = i
            else:
                i += 1  # no closing / on the line: a division after all
        else:
            i += 1
    spans.append((start, n))
    return [(a, b) for a, b in spans if b > a]


def regex_can_start(text, i):
    """Whether the / at i starts a regular expression literal, not a division:
    what's before it on the line is an operator, an opening bracket, a comma,
    a `return`, or nothing."""
    k = i - 1
    while k >= 0 and text[k] in " \t":
        k -= 1
    if k < 0 or text[k] == "\n":
        return True
    if text[k] in "(,=:[!&|?{};+-*%<>~^":
        return True
    m = re.search(r"\b(return|typeof|case|in|of|void|delete|throw|new)$", text[max(0, k - 9):k + 1])
    return bool(m)


def code_only(text):
    """The text with comments and strings blanked (same offsets and lines)."""
    out, last = [], 0
    for a, b in code_spans(text):
        out.append(re.sub(r"[^\n]", " ", text[last:a]))
        out.append(text[a:b])
        last = b
    out.append(re.sub(r"[^\n]", " ", text[last:]))
    return "".join(out)


def replace_code(text, pat, repl):
    out, last = [], 0
    for a, b in code_spans(text):
        out.append(text[last:a])
        out.append(pat.sub(repl, text[a:b]))
        last = b
    out.append(text[last:])
    return "".join(out)


def root_of(lines):
    """(index of the root's `Type {` line, its children's indent, its id or None)."""
    start = next((i for i, ln in enumerate(lines) if ROOT_OPEN.match(ln)), None)
    if start is None:
        raise Skip("no root object line ('Type {') found")
    indent = next((re.match(r"\s*", ln).group(0) for ln in lines[start + 1:] if ln.strip()), "    ") or "    "
    rid = None
    for ln in lines[start + 1:]:
        m = re.match(rf"^{indent}id:\s*(\w+)\b", ln)
        if m:
            rid = m.group(1)
            break
    return start, indent, rid


def rebinds(code, name, root_line):
    """Whether `name` means something other than the root's id somewhere in the
    file (code with comments and strings blanked): another object's id or
    property, or a JS variable or parameter."""
    lines = code.split("\n")
    for i, ln in enumerate(lines):
        if i != root_line and re.search(rf"(?<![\w.$])id:\s*{name}\b", ln):
            return f"another object's id is {name}"
        if re.search(rf"(?<![\w.$])property\s+\S+\s+{name}\b", ln):
            return f"a property is named {name}"
    pats = [
        rf"\b(var|let|const)\s+{name}\b",
        rf"function\s*\w*\s*\([^)]*\b{name}\b[^)]*\)",
        rf"\(\s*[^()]*\b{name}\b[^()]*\)\s*=>|\b{name}\s*=>",
    ]
    return f"a JS variable or parameter is named {name}" if any(re.search(p, code) for p in pats) else None


def transform(text, themed_types=frozenset()):
    """The file typed; unchanged if it needs nothing. Raises Skip where the
    rewrite isn't safe to make mechanically. `themed_types`: the QML types
    whose root has a theme alias of its own (a root of one of them inherits it)."""
    lines = text.split("\n")
    # holders typed var / QtObject
    for i, ln in enumerate(lines):
        m = HOLDER.match(ln)
        if m:
            lines[i] = f"{m.group(1)}Theme{m.group(2)}"
    text = "\n".join(lines)
    code = code_only(text)
    if re.search(r"(?<![\w.$])id:\s*theme\b", code):
        return text  # its own Theme (Main.qml, CallWindow.qml, PreJoin.qml): an id, typed already
    if re.search(r"(?m)^\s*(readonly\s+)?(required\s+)?property\s+\S+\s+theme\b", code):
        if not BARE.search(code):
            return text
        raise Skip("a property is named theme, so a `theme.` may read it rather than the window's")
    if not BARE.search(code):
        return text
    start, indent, rid = root_of(lines)
    if ROOT_OPEN.match(lines[start]).group(1) in themed_types:
        raise Skip(f"the root's type, {ROOT_OPEN.match(lines[start]).group(1)}, has a theme alias of its own")
    root_line = None
    if rid is None:
        rid = "root"
        if re.search(r"(?<![\w.$])root\b", code):
            raise Skip("the root has no id, and the file already reads a `root` from outside")
    else:
        root_line = next(i for i in range(start + 1, len(lines)) if re.match(rf"^{indent}id:\s*{rid}\b", lines[i]))
    why = rebinds(code, rid, root_line)
    if why:
        raise Skip(f"{why}, so `{rid}.th` could mean something else there")
    name = None
    for cand in ("th", "thm"):
        if re.search(rf"(?m)^{indent}readonly property Theme {cand}: theme\s*$", text):
            name, alias = cand, True
            break
        if not re.search(rf"(?m)^{indent}(readonly\s+)?(required\s+)?property\s+\S+\s+{cand}\b", text):
            name, alias = cand, False
            break
    if name is None:
        raise Skip("the root declares both th and thm for something else")
    if re.search(r"\b(var|let|const)\s+theme\b|function\s*\w*\s*\([^)]*\btheme\b[^)]*\)|\btheme\s*=>", code):
        raise Skip("a JS variable or parameter is named theme")
    keep = f"{indent}readonly property Theme {name}: theme"
    out = text.replace(keep, "\0ALIAS\0") if alias else text
    out = replace_code(out, BARE, f"{rid}.{name}.")

    def value(m):
        s, k = m.string, m.start() - 1
        while k >= 0 and s[k] in " \t":
            k -= 1
        after = s[m.end():].lstrip(" \t")[:1]
        if k >= 0 and s[k] in "{," and after in ",}":
            return m.group(0)  # (a shorthand object key, `{ a, theme }`)
        return f"{rid}.{name}"

    out = replace_code(out, VALUE, value).replace("\0ALIAS\0", keep)
    lines = out.split("\n")
    add = []
    if root_line is None:
        add.append(f"{indent}id: {rid}")
    if not alias:
        add += [f"{indent}{COMMENT.format(rid=rid, name=name)}", f"{indent}readonly property Theme {name}: theme"]
    # (after the root's id where it has one, else first)
    at = start + 1 if root_line is None else root_line + 1
    lines[at:at] = add
    return "\n".join(lines)


def is_typed(text):
    """Whether the file's root already has the theme alias."""
    try:
        _, indent, _ = root_of(text.split("\n"))
    except Skip:
        return False
    return bool(re.search(rf"(?m)^{indent}readonly property Theme (th|thm): theme\s*$", text))


def load_untyped(path=None):
    """The files still allowed to read the theme untyped (the list only shrinks)."""
    path = path or UNTYPED
    if not os.path.exists(path):
        return set()
    with open(path, encoding="utf-8") as f:
        return {ln.strip() for ln in f if ln.strip() and not ln.startswith("#")}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument(
        "--check", action="store_true", help="change nothing; fail if a file not on the untyped list would change"
    )
    ap.add_argument("files", nargs="*")
    a = ap.parse_args(argv)
    files = a.files or sorted(
        os.path.join(QML, f) for f in os.listdir(QML) if f.endswith(".qml") and f != "Theme.qml"
    )
    themed_types = set()
    for f in os.listdir(QML):
        if f.endswith(".qml"):
            with open(os.path.join(QML, f), encoding="utf-8") as fh:
                if is_typed(fh.read()):
                    themed_types.add(f[:-4])
    allowed = load_untyped() if a.check else set()
    changed, skipped, typed_now = [], [], []
    for path in files:
        with open(path, encoding="utf-8") as f:
            text = f.read()
        rel = os.path.relpath(path, ROOT)
        try:
            new = transform(text, frozenset(themed_types))
        except Skip as e:
            if rel not in allowed:
                skipped.append((rel, str(e)))
            continue
        if new != text and rel not in allowed:
            changed.append(rel)
            if not a.check:
                with open(path, "w", encoding="utf-8") as f:
                    f.write(new)
        elif new == text and rel in allowed:
            typed_now.append(rel)
    # (In GitHub's annotation form, so CI shows each on its file; the merge loop's GitHub check
    # reads "::error" lines as a failed lint.)
    listed = os.path.relpath(UNTYPED, ROOT)
    for rel, why in skipped:
        print(
            f"::error file={rel}::{rel} reads the theme untyped (a bare `theme.`), and tools/qml/type_theme.py "
            f"can't type it ({why}): type it by hand, as the generator would (TASK-0666)"
        )
    if a.check:
        for c in changed:
            print(
                f"::error file={c}::{c} reads the theme untyped (a bare `theme.`): type it with "
                f"`python3 tools/qml/type_theme.py {c}`, which reads it through the root's typed alias "
                f"(`root.th.<token>`), and commit the result (TASK-0666)"
            )
        for c in typed_now:
            print(f"::error file={c}::{c} is typed now: take its line off {listed} (the list only shrinks)")
        return 1 if changed or skipped or typed_now else 0
    print(f"type_theme: {len(changed)} file(s) typed, {len(skipped)} left to type by hand")
    return 1 if skipped and a.files else 0


if __name__ == "__main__":
    sys.exit(main())
