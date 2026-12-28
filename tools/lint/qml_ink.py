#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""White icons and texts on a fill that is light in High contrast (TASK-1305).

In High contrast what is under the pointer, open or checked is filled with the
light blue #1AEBFF, and a primary button or a checked box with white, while
icons and texts are white: 1.5 to 1 on the light blue, 1 to 1 on white. So a
button's icon went away just when it was used. `Theme.onFill(<the fill>, <the
usual colour>)` gives black there, and the usual colour everywhere else:

    Rectangle {
        id: box
        color: hover.hovered ? root.th.menuHover : "transparent"
        FluentIcon { name: "dismiss-20"; color: root.th.onFill(box, root.th.textStrong) }
    }

A finding is an icon (FluentIcon), a text (Text, TextInput, TextEdit, Label) or
another file's component that is given a `color`, that lies on such a fill and
whose colour can't turn dark in High contrast. It lies on a fill when it is
inside it, or beside it where the fill covers their parent, all of it or all
but a margin (`width: parent.width - 16`), is a row's ground given in px (at
least 90 x 20, nothing in it, lit only at times) or a Control's `background:`;
another fill between them that is never see-through takes its place. Theme.qml
says which colours are light: its own names, `pick(light, dark, highContrast)`,
`hc(normal, highContrast)` and a colour property of the same file are followed.
A component of the same file on such a fill is one too when an icon or a text
in it asks only the component's own fills (a row's button on the row that is
picked): it needs to know the row, `onFill([button, button.under], …)`, and
each one made from it has to say which (`under: rowFill`). So does a plain icon
that asks only for its own see-through button, `onFill([button, row], …)`.

The opposite is a finding too: one that asks for a fill (`onFill(row, …)`) but
lies on an area of its own inside it that stays dark (a round slot in a row)
turns black there, on black. It keeps its usual colour instead.

Not seen: a fill that is a component of another file, a text handed into a
component, a colour set from JavaScript or inside the text (`<font color=…>`),
and a gradient. A finding that is none (the two are
never shown together, say) is exempt with a comment on the line of its type or
the line above it, or on its component's for all that are made from it:

    // ink: <why it can be read>

The count per file may only shrink: tools/lint/qml-ink-baseline.json holds each
file's count, and a file above it (or a file not in it with any) fails. A file
below it only gets a notice (`--update` lowers the baseline), so a PR that
removes some doesn't turn main's Lint red for the next one.

Usage: tools/lint/qml_ink.py            check against the baseline
       tools/lint/qml_ink.py --report [files...]   every finding, and the count by file
       tools/lint/qml_ink.py --update   write the baseline from the tree
"""

import argparse
import functools
import glob
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from qml_keyboard import line_of, scan, skip_string, strip_comments  # noqa: E402

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
QML = os.path.join(ROOT, "desktop", "qml")
BASELINE = os.path.join(ROOT, "tools", "lint", "qml-ink-baseline.json")

FILLS = {"Rectangle", "FluentSurface", "RoundedCorners"}
INKS = {"FluentIcon", "Text", "TextInput", "TextEdit", "Label"}
# The least width and height of a row's ground given in px.
ROW = (90, 20)
# A file type's picture (assets/icons/ft-*.svg) has no colour to set.
OWN_COLORS = re.compile(r"""["']ft-|\b(?:typeIcon|fileIcon)\(""")
# Windows of their own: they don't lie on what is around them in the file.
APART = {"Popup", "Menu", "MenuPopup", "Dialog", "Drawer", "ToolTip", "PlainTip", "PlainMenu", "Window"}
EXEMPT = re.compile(r"//\s*ink:(.*)$")
# What a colour asks onFill for, and its usual colour.
ASKS = re.compile(r"[\w.]*onFill\((\[[^\]]*\]|[^,]*),(.*)\)", re.S)
# (High contrast's green for what is off: nothing lights that.)
OFF = "#3FF23F"
NAMED = {"white": "#FFFFFF", "black": "#000000", "transparent": "#00000000"}
HEX = re.compile(r"""^["'](#[0-9A-Fa-f]{3,8}|white|black|transparent)["']$""")
# (First in the names already followed: the names are Theme.qml's own now.)
THEME = "Theme.qml"
HC = r"(?:[\w.]+\.)?(?:highContrast|hc)"
COLOR_PROPERTY = re.compile(r"\bproperty\s+color\s+(\w+)\s*:\s*")


def shade(value):
    """ "light", "dark" or "clear" for a literal colour, as onFill splits them."""
    v = NAMED.get(value, value)[1:]
    if len(v) in (3, 4):
        v = "".join(c * 2 for c in v)
    if len(v) == 8:
        if int(v[:2], 16) <= 127:
            return "clear"
        v = v[2:]
    r, g, b = (int(v[i : i + 2], 16) / 255 for i in (0, 2, 4))
    return "light" if 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.5 else "dark"


def split_top(text, seps):
    """`text` cut at the characters `seps` outside brackets and strings."""
    out, depth, start, i = [], 0, 0, 0
    while i < len(text):
        c = text[i]
        if c in "\"'`":
            i += 1
            while i < len(text) and text[i] != c:
                i += 2 if text[i] == "\\" else 1
        elif c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c in seps and depth == 0:
            out.append(text[start:i])
            start = i + 1
        i += 1
    return [*out, text[start:]]


def choice(expr):
    """(condition, yes, no) of a `a ? b : c`, or None. (`a?.b` and `a ?? b`
    are no choice.)"""
    masked = re.sub(r"\?\.|\?\?", lambda m: "\0" * len(m.group()), expr)
    cut = split_top(masked, "?")
    if len(cut) < 2:
        return None
    at = len(cut[0])
    # The ":" of this "?": the first one no inner "?" takes.
    depth, pos = 0, at + 1
    for piece in split_top(masked[at + 1 :], "?:"):
        pos += len(piece)
        if pos >= len(masked):
            return None
        if masked[pos] == "?":
            depth += 1
        elif depth == 0:
            return expr[:at], expr[at + 1 : pos], expr[pos + 1 :]
        else:
            depth -= 1
        pos += 1
    return None


def expression(text, at=0):
    """The expression that starts at text[at]: up to its `;`, its closing brace
    or its line's end, unless the next line goes on with it (`? a : b`)."""
    depth, i, n = 0, at, len(text)
    while i < n:
        c = text[i]
        if c in "\"'`":
            i = skip_string(text, i)
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            if depth == 0:
                break
            depth -= 1
        elif depth == 0 and c == ";":
            break
        elif depth == 0 and c == "\n" and text[at:i].strip():
            goes_on = re.search(r"(?:[?:+,]|&&|\|\|)[ \t]*$", text[at:i]) or re.match(
                r"\s*(?:[?:+]|&&|\|\|)", text[i : i + 200]
            )
            if not goes_on:
                break
        i += 1
    return " ".join(text[at:i].split())


def value_of(text, name):
    """The expression of `name: …` in an object's own text, or None."""
    m = re.search(r"(?:^|[;{\s])" + re.escape(name) + r"\s*:", text)
    return None if m is None else expression(text, m.end())


def grouped(text):
    """What is in an object's `anchors { … }`."""
    m = re.search(r"\banchors\s*\{([^}]*)\}", text)
    return m.group(1) if m else ""


def whole_of(expr, whole, size):
    """A size worked out from the parent's (`parent.width - 2 * pad`)."""
    return re.match(whole + rf"\.{size}\s*-", expr) is not None


def split_and(cond):
    """The parts of `a && b && c`; the whole where `||` joins any."""
    return [cond] if "||" in cond else cond.split("&&")


class Colors:
    """What a colour expression can be in High contrast: a set of "light",
    "dark", "clear" and "?" (not known)."""

    def __init__(self, theme, objs=()):
        self.theme = theme_colors(theme)
        self.own, self.by_id, self.themes = {}, {}, {"theme"}
        for o in objs:
            mine = self.properties(o["text"])
            self.themes.update(re.findall(r"\bproperty\s+Theme\s+(\w+)", o["text"]))
            for name, values in mine.items():
                self.own.setdefault(name, []).extend(values)
            m = re.search(r"(?:^|[;{\s])id\s*:\s*(\w+)", o["text"])
            if m and mine:
                self.by_id[m.group(1)] = mine

    @staticmethod
    def properties(text):
        out = {}
        for m in COLOR_PROPERTY.finditer(text):
            out.setdefault(m.group(1), []).append(expression(text, m.end()))
        return out

    @classmethod
    def branches(cls, expr):
        """What `expr` can be in High contrast, its conditions taken apart."""
        e = expr.strip()
        while e.startswith("(") and e.endswith(")") and len(split_top(e[1:-1], ")")) == 1:
            e = e[1:-1].strip()
        three = choice(e)
        if not three:
            return [e]
        cond, yes, no = (x.strip() for x in three)
        if re.fullmatch(HC, cond):
            return cls.branches(yes)
        # (Never in High contrast: not it, or Teams' classic title bar.)
        if any(re.fullmatch(r"!\s*" + HC + r"|classic", c.strip()) for c in split_and(cond)):
            return cls.branches(no)
        return cls.branches(yes) + cls.branches(no)

    def of(self, expr, seen=("",)):
        """{"light", "dark", "clear", "off", "?"}: which of them `expr` can
        be ("off" comes with "light")."""
        return set().union(*(self.of_one(e, seen) for e in self.branches(expr)))

    def of_one(self, e, seen):
        m = HEX.match(e)
        if m:
            return {shade(m.group(1))} | ({"off"} if m.group(1).upper() == OFF else set())
        m = re.fullmatch(r"(?:[\w.]+\.)?(\w+)\((.*)\)", e, re.S)
        if m:
            return self.call(m.group(1), [a.strip() for a in split_top(m.group(2), ",")], seen)
        m = re.fullmatch(r"(?:([\w.]+)\.)?(\w+)", e)
        if m and e not in seen[1:]:
            return self.name(m.group(1), m.group(2), (*seen, e))
        return {"?"}

    def call(self, name, args, seen):
        if name == "pick" and len(args) == 3:
            return self.of(args[2], seen)
        if name == "pick" and len(args) == 2 and HEX.match(args[0]):
            # (Theme.hcFor: a light background is black, all else white.)
            was = shade(HEX.match(args[0]).group(1))
            return {{"light": "dark", "dark": "light"}.get(was, was)}
        if name == "hc" and len(args) == 2:
            return self.of(args[1], seen)
        if name in ("onFill", "ink"):
            return {"dark"} | self.of(args[-1], seen)
        return {"?"}

    def name(self, holder, name, seen):
        # A theme's colour is read through a `property Theme th` (or `theme`),
        # the file's own through an id or by its name alone.
        last = (holder or "").split(".")[-1]
        if last in self.themes or last == "th" or (seen[0] == THEME and not last):
            values, seen = self.theme.get(name), (THEME, *seen)
        else:
            values = self.by_id.get(last, {}).get(name) or self.own.get(name)
        if not values:
            return {"?"}
        out = set()
        for v in values:
            out |= self.of(v, seen)
        return out


@functools.cache
def theme_colors(theme):
    """Theme.qml's own colour properties (read once for all files)."""
    return Colors.properties(strip_comments(theme))


def reason(lines, line):
    """The exemption's reason for an object on line `line` (1-based), "" for
    one without a reason, None for none."""
    here = EXEMPT.search(lines[line - 1])
    above = lines[line - 2].strip() if line > 1 else ""
    m = here or (EXEMPT.search(above) if above.startswith("//") else None)
    return m.group(1).strip() if m else None


def kind(o):
    return o["type"].split(".")[-1]


def pairs(src, theme):
    """The objects of `src`, and {ink: (its colour, [the light fills it lies
    on], the first one's colour)} for the inks that stay light there; ink and
    fills as places in the list."""
    objs = scan(src)
    colors = Colors(theme, objs)
    out = {}
    components = {o["inline"]: o for o in objs if o["inline"]}

    def fill(o):
        """A fill's colour; one made from the file's own component has the
        component's unless it sets another."""
        own = components.get(o["type"])
        if kind(o) not in FILLS and (own is None or kind(own) not in FILLS):
            return None
        return value_of(o["text"], "color") or (value_of(own["text"], "color") if own else None)

    def covers(o):
        """A fill's colour takes the place of the one under it: it is never
        see-through."""
        c = fill(o)
        return c is not None and not colors.of(c) & {"clear", "?"}

    def given_to(o, name=r"[\w.]+"):
        """Whether an object is a property's value (`background: Rectangle {`)."""
        before = src[max(0, o["start"] - 200) : o["start"]].rsplit(o["type"], 1)[0]
        return re.search(r"(?:^|[\s;{])" + name + r"\s*:\s*$", before) is not None

    def fills_parent(o):
        """Whether it lies under what stands beside it: it covers its parent,
        or all of it but a margin, or it is a row's ground: big, with
        nothing in it, and lit only at times (a picture's white plate is not
        what the texts beside it lie on)."""
        own = components.get(o["type"])
        texts = [o["text"], own["text"] if own else ""]
        if given_to(o, "background"):
            return True
        if any((value_of(t, "anchors.fill") or value_of(grouped(t), "fill")) == "parent" for t in texts):
            return True
        name = value_of(objs[o["parent"]]["text"], "id")
        whole = "parent" if name is None else f"(?:parent|{name})"
        empty = own is None and not draws(o) and bool(colors.of(fill(o) or "") & {"clear", "dark"})

        def along(size, least, *ends):
            """Its `size` is the parent's (less a margin), or its two ends are
            the parent's; an empty one's is `least` px, or worked out."""
            for t in texts:
                is_ = value_of(t, size) or ""
                if re.fullmatch(whole + rf"\.{size}(?:\s*-\s*[\d.]+)?", is_):
                    return True
                if empty and (float(is_) >= least if re.fullmatch(r"[\d.]+", is_) else whole_of(is_, whole, size)):
                    return True
                sides = [value_of(t, "anchors." + e) or value_of(grouped(t), e) for e in ends]
                if all(re.fullmatch(whole + rf"\.{e}", s or "") for e, s in zip(ends, sides, strict=True)):
                    return True
            return False

        return along("width", ROW[0], "left", "right") and along("height", ROW[1], "top", "bottom")

    def draws(o):
        """Whether an icon or a text is in it."""
        return any(kind(objs[c]) in INKS or objs[c]["type"] in components or draws(objs[c]) for c in o["children"])

    def elsewhere(o):
        """Whether it is made from another file's component, which draws in
        the colour it is given (`EmojiPanel.CategoryIcon { color: … }`)."""
        name = o["type"].split(".")
        return (
            kind(o) not in FILLS and o["type"] not in components and os.path.exists(os.path.join(QML, name[0] + ".qml"))
        )

    def ink_of(o):
        """The colour an icon or a text asks for, or None for one without."""
        ink = value_of(o["text"], "color")
        if kind(o) not in INKS:
            return ink if elsewhere(o) else None
        if ink is None and kind(o) == "FluentIcon" and not OWN_COLORS.search(value_of(o["text"], "name") or ""):
            return "th.icon"
        return ink

    def stays_light(ink):
        """It has no dark colour at all, or asks onFill in one of its cases and
        is light in another (`open ? th.brand : th.onFill(box, …)`)."""
        parts = colors.branches(ink) if ink is not None else []
        cases = [colors.of(b) for b in parts]
        if any(ASKS.match(b) for b in parts) and any("light" in c and not c & {"dark", "off"} for c in cases):
            return True
        can = set().union(*cases)
        return "dark" not in can and "light" in can

    @functools.cache
    def component_ink(name):
        """The colour in the file's component `name` that doesn't ask what the
        component lies on: one that stays light, or that asks only for fills
        of the component (`onFill(box, …)`; a mark in plain white is meant for
        its own box)."""
        root = components[name]
        inside = [o for o in objs if root["start"] <= o["start"] <= root["end"]]
        ids = {value_of(o["text"], "id") for o in inside}

        def look(o):
            ink = ink_of(o)
            if ink is not None:
                asks = ASKS.fullmatch(ink)
                own = asks and all(x.strip() in ids for x in asks.group(1).strip("[]").split(","))
                if stays_light(asks.group(2) if own else ink) and not (own and HEX.match(asks.group(2).strip())):
                    return ink
            if o is not root and (covers(o) or kind(o) in APART):
                return None
            return next(filter(None, (look(objs[c]) for c in o["children"])), None)

        return None if kind(root) in APART or covers(root) else look(root)

    @functools.cache
    def component_row(name):
        """The colour in the component `name` that asks for the row it lies on
        (`onFill([button, button.under], …)`), and the property that is to
        give it that row."""
        root = components[name]
        rows = set(re.findall(r"\bproperty\s+(?:Rectangle|Item|var)\s+(\w+)", root["text"]))
        for o in objs:
            if root["start"] <= o["start"] <= root["end"]:
                ink = ink_of(o)
                asks = ASKS.match(ink or "")
                for x in asks.group(1).strip("[]").split(",") if asks else []:
                    if "." in x and x.strip().split(".")[-1] in rows and stays_light(asks.group(2)):
                        return ink, x.strip().split(".")[-1]
        return None, None

    def ink_in(o):
        """The colour of the component `o` is made from that can't turn dark
        on what lies under it."""
        if value_of(o["text"], "color") is not None:
            return None
        ink, row = component_row(o["type"])
        return ink if row and value_of(o["text"], row) is None else component_ink(o["type"])

    ids = {value_of(o["text"], "id"): k for k, o in enumerate(objs)}

    def asked(k, ink):
        """The fills of this file that a colour asks onFill for: their places,
        None for one it can't tell (`button.under`); empty for no onFill."""
        asks = ASKS.match(ink or "")
        names = [x.strip() for x in asks.group(1).strip("[]").split(",")] if asks else []
        return {objs[k]["parent"] if x == "parent" else ids.get(x) for x in names}

    def asks_past(k, ink, under):
        """Asks only for see-through fills between it and the one it lies on:
        a button's own, on a row that is lit."""
        fills = asked(k, ink)
        if not fills or None in fills or under in fills or not stays_light(ASKS.match(ink).group(2)):
            return False
        return all("clear" in colors.of(fill(objs[f]) or "") for f in fills)

    def inks(k, under, skip):
        for c in objs[k]["children"]:
            o = objs[c]
            if c == skip or kind(o) in APART or o["inline"]:
                continue
            if o["type"] == "Component" and not given_to(o):
                # (Kept to be drawn elsewhere.)
                continue
            if o["type"] in components:
                ink = ink_in(o)
            else:
                ink = ink_of(o)
                ink = ink if stays_light(ink) or asks_past(c, ink, under) else None
            if ink:
                fills = out.setdefault(c, (ink, [], fill(objs[under])))[1]
                if under not in fills:
                    fills.append(under)
            if not covers(o):
                inks(c, under, skip)

    for k, o in enumerate(objs):
        c = fill(o)
        if c is None or "light" not in colors.of(c):
            continue
        inks(k, k, k)
        if o["parent"] is not None and not o["inline"] and fills_parent(o):
            inks(o["parent"], k, k)

    # Black on a dark area of its own: asks for a fill behind that area.
    for k, o in enumerate(objs):
        fills = asked(k, ink_of(o)) or {None}
        p, area = o["parent"], None
        while None not in fills and p is not None and p not in fills and not fills & set(objs[p]["children"]):
            c = fill(objs[p])
            if area is None and c is not None and colors.of(c) == {"dark"}:
                area = c
            p = objs[p]["parent"]
        if area is not None and p is not None:
            out[k] = (ink_of(o), [], area)
    return objs, out


def findings(src, theme):
    """[(line, type, its colour, the fill's colour, exemption or None)]"""
    objs, on = pairs(src, theme)
    lines = src.split("\n")
    roots = {o["inline"]: o["start"] for o in objs if o["inline"]}
    out = []
    for k in sorted(on):
        ink = on[k][0]
        at = line_of(src, objs[k]["start"])
        why, own = reason(lines, at), roots.get(objs[k]["type"])
        if why is None and own is not None:
            why = reason(lines, line_of(src, own))
        out.append((at, kind(objs[k]), ink, on[k][2], why))
    return out


def qml_files():
    return sorted(glob.glob(os.path.join(QML, "**", "*.qml"), recursive=True))


def rel(path):
    return os.path.relpath(path, ROOT).replace(os.sep, "/")


def all_findings(files):
    theme = open(os.path.join(QML, "Theme.qml"), encoding="utf-8").read()
    return {rel(f): findings(open(f, encoding="utf-8").read(), theme) for f in files}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    g = ap.add_mutually_exclusive_group()
    g.add_argument("--report", action="store_true")
    g.add_argument("--update", action="store_true")
    ap.add_argument("files", nargs="*")
    a = ap.parse_args(argv)
    if a.files and not a.report:
        ap.error("files are for --report: the check and the baseline are the whole tree's")
    found = all_findings([os.path.abspath(f) for f in a.files] or qml_files())
    c = {f: n for f, n in ((f, sum(x[4] is None for x in xs)) for f, xs in found.items()) if n}
    if a.update:
        with open(BASELINE, "w", encoding="utf-8") as f:
            json.dump(c, f, indent=1, sort_keys=True)
            f.write("\n")
        print(f"qml_ink: baseline written, {sum(c.values())} in {len(c)} files")
        return 0
    if a.report:
        for f, xs in found.items():
            for line, kind, ink, under, why in xs:
                if why is None:
                    print(f"{f}:{line}: {kind} {ink} on {' '.join(under.split())}")
        for f, n in sorted(c.items(), key=lambda x: -x[1]):
            print(f"{n:4} {f}")
        print(f"qml_ink: {sum(c.values())} in {len(c)} files")
        return 0
    base = json.load(open(BASELINE, encoding="utf-8")) if os.path.exists(BASELINE) else {}
    fails = [
        f"{f}:{x[0]}: an `// ink:` exemption needs its reason" for f, xs in found.items() for x in xs if x[4] == ""
    ]
    for f, n in sorted(c.items()):
        if n > base.get(f, 0):
            fails.append(
                f"{f}: {n} icons or texts stay white on a fill that is light in High contrast, or turn black "
                f"on a dark one (baseline {base.get(f, 0)}): color: Theme.onFill(<the fill it lies on>, <its colour>); "
                f"tools/lint/qml_ink.py --report {f} lists them"
            )
    lower = [f"{f}: {c.get(f, 0)} (baseline {n})" for f, n in sorted(base.items()) if c.get(f, 0) < n]
    if lower:
        more = f"; and {len(lower) - 10} more" if len(lower) > 10 else ""
        print(
            "qml_ink: notice: fewer than the baseline (tools/lint/qml_ink.py --update lowers it): "
            + "; ".join(lower[:10])
            + more
        )
    for x in fails:
        print(f"qml_ink: {x}")
    if fails:
        return 1
    print(f"qml_ink: {sum(c.values())} in {len(c)} files, none above the baseline")
    return 0


if __name__ == "__main__":
    sys.exit(main())
