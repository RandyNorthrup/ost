#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Pointer-only buttons in the QML: each must also work by keyboard (TASK-0857).

An Item made into a button with a TapHandler (onTapped / onSingleTapped) or a
MouseArea (onClicked / onPressed / onReleased), instead of a Control, gets
none of what a Control gives for free: Tab doesn't reach it, Enter and Space
do nothing, and a screen reader doesn't know it's a button. For each such
item (the handler's parent, or the MouseArea itself) this checks that it, or
the component it is an instance of, has:

- focus:  `activeFocusOnTab:` (not literally false), or `focusPolicy:`;
- keys:   Enter/Return and Space handled (`Keys.onReturnPressed` or
          `Keys.onEnterPressed`, and `Keys.onSpacePressed`, or a
          `Keys.onPressed` / `Keys.onReleased` handler naming the keys);
- role:   `Accessible.role:`;
- name:   `Accessible.name:` (on the item, its component's root, or on
          every instance of its component).

Not every button is a Tab stop: Teams and Fluent move focus with the arrow
keys inside a group (a toolbar, a menu, a tab list, a list or a grid), with
one Tab stop for the group. An item inside such a group (a RovingRow or a
RovingColumn, or an enclosing object that takes focus and handles the arrow
keys or the keys for its items) has its focus and keys from it, and still
needs its role and name.

Not checked: Controls (Button, ItemDelegate, MenuItem…: they handle the keys
themselves), handlers turned off with a literal `enabled: false`, and
handlers that don't take the left button (a right-click menu). A decorative
or pointer-only item is exempt with a comment on the handler's line, the line
above it, or in the item itself:

    // keyboard: <why it needs no keyboard access>

An exemption without a reason is a finding of its own. (Only a real `//`
comment exempts, not one inside a string.)

A focus ring bound to `visualFocus` or `focusReason` of an object that isn't
a Control (a plain Item or Rectangle) is a finding too: only Controls have
these properties, so the ring never shows. Reading `x.visualFocus` through an
id of the same file, `parent` or no qualifier is checked; through anything
else (a property holding an item) it can't be told.

The count per file may only shrink: tools/lint/qml-keyboard-baseline.json
holds each file's count, and a file above it fails. A file below it only
gets a notice (the baseline can drop; `--update` lowers it): the merge loop
merges PRs whose CI ran against an older baseline, and a PR that removes a
pointer-only button must not turn main's Lint red for the next one. The
fix batches lower the baseline on purpose.

A modal popup must take the keyboard (TASK-1271): `focus: true` on every
Popup, Dialog, Drawer or Menu (or a component made from one) with `modal:`
set. Without it Qt Quick leaves the focus where it was: typing goes into the
page under the open dialog, Tab doesn't reach its buttons and Esc doesn't
close it. One that puts the focus on a field of its own as it opens needs it
too. There is no baseline and no exemption for this.

It must also start at its first place each time it opens (TASK-1271): Qt gives
the focus back to the button used last, and an Enter typed at that moment
presses it. Its background does that: a FluentSurface, or another one with a
PopupStart in it.

A Tab stop that comes and goes must let go of the focus (TASK-1223): Qt won't
set activeFocusOnTab to false on the item that has the focus, warns and keeps
true, so a button bound to its own state and turned off with the focus in it
stays a Tab stop after the focus has left. `activeFocusOnTab: <state> ||
<id>.activeFocus` goes false as the focus leaves. A constant and `enabled` or
`visible` (the item's own or an enclosing one's) need nothing: Qt takes the
focus from a disabled item first, and a hidden one is no stop. There is no
baseline; an item that never keeps the focus, or whose binding never changes
while it lives, says so on the binding's line. (An item of a RovingRow or
RovingColumn has to: made a stop by its own focus, Shift+Tab goes from it to
the row, which hands the focus back to it.)

    activeFocusOnTab: root.paged  // focus-stop: <why it never keeps it>

A text field must be a Tab stop (TASK-1419): Qt makes a TextField and a
TextArea one, but not a TextInput or a TextEdit, which only take the keys once
they have the focus. Without `activeFocusOnTab: true` Tab passes them over,
and a form can't be filled in by keyboard. One with a literal `readOnly: true`
(a text to select) or `enabled: false` is no field to type in. One the
keyboard reaches another way says how, on its line or in it:

    TextEdit {  // field-stop: <how the keyboard gets there>

tools/lint/qml-field-baseline.json holds the count per file of those not
fixed yet, which may only shrink, as for the buttons.

And a press in any popup, modal or not, must be the popup's alone (TASK-1288):
Qt hands it to the pointer handlers of what lies beneath as well. The
background sees to that too: a FluentSurface, or another one with a PopupStart
or a PopupShield in it. The page's drags do their part: each is an AppDrag, no
bare DragHandler. No baseline and no exemption for either.

Usage: tools/lint/qml_keyboard.py            check against the baselines
       tools/lint/qml_keyboard.py --report   every finding, and the count by file
       tools/lint/qml_keyboard.py --update   write the baselines from the tree
"""

import argparse
import collections
import functools
import json
import os
import re
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
QML = os.path.join(ROOT, "desktop", "qml")
BASELINE = os.path.join(ROOT, "tools", "lint", "qml-keyboard-baseline.json")
FIELD_BASELINE = os.path.join(ROOT, "tools", "lint", "qml-field-baseline.json")

# Qt Quick Controls that handle focus and keys themselves (or aren't buttons).
CONTROLS = {
    "AbstractButton",
    "Button",
    "CheckBox",
    "CheckDelegate",
    "ComboBox",
    "DelayButton",
    "ItemDelegate",
    "MenuBarItem",
    "MenuItem",
    "RadioButton",
    "RadioDelegate",
    "RoundButton",
    "Slider",
    "SpinBox",
    "Switch",
    "SwitchDelegate",
    "SwipeDelegate",
    "TabButton",
    "TextArea",
    "TextEdit",
    "TextField",
    "TextInput",
    "ToolButton",
}

# Controls that aren't buttons: with those above they have visualFocus and focusReason.
OTHER_CONTROLS = {
    "BusyIndicator",
    "Container",
    "Control",
    "DayOfWeekRow",
    "Dial",
    "DialogButtonBox",
    "DoubleSpinBox",
    "Frame",
    "GroupBox",
    "HeaderViewDelegate",
    "MenuBar",
    "MenuSeparator",
    "MonthGrid",
    "Page",
    "PageIndicator",
    "Pane",
    "ProgressBar",
    "RangeSlider",
    "ScrollBar",
    "ScrollIndicator",
    "ScrollView",
    "SearchField",
    "SelectionRectangle",
    "SplitView",
    "StackView",
    "SwipeView",
    "TabBar",
    "TableViewDelegate",
    "ToolBar",
    "ToolSeparator",
    "TreeViewDelegate",
    "Tumbler",
    "WeekNumberColumn",
}
# (Text fields derive from TextInput / TextEdit, not Control: Qt gives
# TextField and TextArea a focusReason of their own, but no visualFocus.)
FIELDS = {"TextArea", "TextEdit", "TextField", "TextInput"}
FOCUS_PROPERTIES = {
    "visualFocus": (CONTROLS | OTHER_CONTROLS) - FIELDS,
    "focusReason": (CONTROLS | OTHER_CONTROLS) - {"TextEdit", "TextInput"},
}
# What makes objects without being their visual parent: `parent` in them is some other item.
NOT_A_PARENT = {"Component", "Repeater", "Loader", "Instantiator"}

EXEMPT = re.compile(r"//\s*keyboard:(.*)$", re.M)

# Attached properties that can be written as a group (`Keys { onPressed: … }`).
GROUPED = {"Accessible", "Keys", "KeyNavigation"}

# KeyNavigation's properties that lead the focus somewhere (not `priority`).
KEYNAV = r"(?:^|[;{\s])KeyNavigation\.(?:left|right|up|down|tab|backtab)\s*:"


# Where a literal or comment may start, and with the brackets.
QUOTES = re.compile(r"[\"'`/]")
BRACKETS = re.compile(r"[{}()\[\]]")
MARKS = re.compile(r"[\"'`/{}()\[\]]")


def pieces(text):
    """`text` in order as (kind, piece): each literal() with its kind, and
    what stands between them with ""."""
    i, at = 0, 0
    while m := QUOTES.search(text, i):
        lit = literal(text, m.start())
        i = lit[1] if lit else m.end()
        if lit:
            if at < m.start():
                yield "", text[at : m.start()]
            yield lit[0], text[m.start() : i]
            at = i
    if at < len(text):
        yield "", text[at:]


def literal(text, i):
    """(kind, end) of the comment ("//" or "/*"), string (`"`) or regular
    expression ("/") that starts at text[i], or None when none does."""
    n, c = len(text), text[i]
    if c in "\"'`":
        return '"', skip_string(text, i)
    if c != "/":
        return None
    if text.startswith("//", i):
        j = text.find("\n", i)
        return "//", n if j < 0 else j
    if text.startswith("/*", i):
        j = text.find("*/", i + 2)
        return "/*", n if j < 0 else j + 2
    k = i - 1
    while k >= 0 and text[k] in " \t":
        k -= 1
    if k >= 0 and text[k] not in "(,=:[!&|?{};\n+-*%<>~^" and not text[max(0, k - 5) : k + 1].endswith("return"):
        return None  # (a division)
    j, cls = i + 1, False
    while j < n and text[j] != "\n":
        if text[j] == "\\":
            j += 2
            continue
        if text[j] == "[":
            cls = True
        elif text[j] == "]":
            cls = False
        elif text[j] == "/" and not cls:
            break
        j += 1
    return "/", min(j + 1, n)


def scan(src):
    """The QML objects in `src`: [{type, start, end, parent, children, inline}]
    in source order. An object is `Type {` (a capitalised, possibly dotted name
    before the brace); `component Name: Type {` records Name in `inline`.
    Strings, template literals, comments and regular expressions are skipped,
    and JavaScript braces are not objects."""
    i, stack, objs = 0, [], []
    while mark := MARKS.search(src, i):
        i = mark.start()
        c = src[i]
        lit = literal(src, i)
        if lit:
            i = lit[1]
            continue
        if c == "{":
            # (A comment between the type and its brace is whitespace.)
            pre = strip_comments(src[max(0, i - 400) : i])
            m = re.search(r"(?:^|[\s;:{(,\[])([A-Z]\w*(?:\.[A-Z]\w*)*)\s*$", pre)
            obj = bool(m) and not re.search(r"(=>|\)|=)\s*$", pre)
            inline = None
            if obj:
                ic = re.search(r"\bcomponent\s+(\w+)\s*:\s*" + re.escape(m.group(1)) + r"\s*$", pre)
                inline = ic.group(1) if ic else None
            # (`background: Rectangle {`: made as the value of a property.)
            value = obj and pre[: m.start(1)].rstrip().endswith(":")
            stack.append((i, obj, m.group(1) if obj else None, inline, value))
        elif c == "}" and stack:
            start, obj, typ, inline, value = stack.pop()
            if obj:
                objs.append({"type": typ, "start": start, "end": i, "inline": inline, "value": value})
        i += 1
    objs.sort(key=lambda o: o["start"])
    for k, o in enumerate(objs):
        o["parent"] = None
        o["children"] = []
        for j in range(k - 1, -1, -1):
            if objs[j]["start"] < o["start"] and o["end"] < objs[j]["end"]:
                o["parent"] = j
                objs[j]["children"].append(k)
                break
    comments = only_comments(src)
    for o in objs:
        own, said, pos = [], [], o["start"] + 1
        for ch in o["children"]:
            own.append(src[pos : objs[ch]["start"]])
            said.append(comments[pos : objs[ch]["start"]])
            pos = objs[ch]["end"] + 1
        # (A child's end ends a statement: `Item {} width: 3`.)
        o["text"] = strip_comments(";".join([*own, src[pos : o["end"]]]))
        o["comments"] = "".join([*said, comments[pos : o["end"]]])
    for o in objs:
        # A grouped attached property (`Accessible { role: …; name: … }`) is the
        # parent's own `Accessible.role: …; Accessible.name: …`.
        if o["type"] in GROUPED and o["parent"] is not None:
            flat = re.sub(r"(^|[;{\n])(\s*)(\w+)(\s*:)", r"\1\2" + o["type"] + r".\3\4", o["text"])
            objs[o["parent"]]["text"] += "\n" + flat
    return objs


def skip_string(text, i):
    """The index just past the string literal that starts at text[i]."""
    q, i = text[i], i + 1
    while i < len(text) and text[i] != q:
        i += 2 if text[i] == "\\" else 1
    return i + 1


def blank(text):
    """`text` with everything but its line breaks made spaces."""
    return "\n".join(" " * len(line) for line in text.split("\n"))


def only_comments(text):
    """`text` with everything but its // comments blanked, each where it was:
    what looks like a comment inside a string isn't one."""
    return "".join(piece if kind == "//" else blank(piece) for kind, piece in pieces(text))


def no_literals(text):
    """`text` with its comments, strings and regular expressions blanked, the
    rest where it was."""
    return "".join(blank(piece) if kind else piece for kind, piece in pieces(text))


def strip_comments(text, strings=True):
    """`text` without // and /* */ comments; strings (with a "//" in a URL,
    say) and regular expressions are kept as they are, or with `strings` False
    left out too."""
    keep = {"": True, '"': strings, "/": strings}
    return "".join(piece if keep[kind] else '""' for kind, piece in pieces(text) if kind in keep)


def braced(rest):
    """`rest` up to the brace that closes its first `{`, skipping braces in
    strings."""
    depth, i = 0, 0
    while mark := MARKS.search(rest, i):
        i = mark.start()
        c = rest[i]
        lit = literal(rest, i)
        if lit:
            i = lit[1]
            continue
        depth += c == "{"
        depth -= c == "}"
        i += 1
        if c == "}" and depth == 0:
            return rest[:i]
    return rest


@functools.cache
def declarations(text):
    """An object's own text with all but its own declarations blanked, each
    where it was: what stands in braces, parentheses or brackets (a function's
    body, an object literal) or in a string is JavaScript, not a binding of
    the object's."""
    code = no_literals(text)
    out, at, depth = [], 0, 0
    for m in BRACKETS.finditer(code):
        if m.group(0) in "{[(":
            if depth == 0:
                out.append(code[at : m.end()])
                at = m.end()
            depth += 1
        elif depth:
            depth -= 1
            if depth == 0:
                out.append(blank(code[at : m.start()]))
                at = m.start()
    return "".join(out) + (blank(code[at:]) if depth else code[at:])


# (Asked of the same objects again and again as the walks go up to their
# groups: kept, the check of the tree takes a fifth of the time.)
@functools.cache
def binding(text, name):
    """The text of the object's own declaration `name: …` (to the end of the
    line, or of the braced block it opens), or None. The same name in a
    JavaScript body isn't one."""
    own = declarations(text)
    for m in re.finditer(r"(?:^|[;}\s])" + re.escape(name) + r"\s*:", own):
        # (`on ? enabled : other` reads the name, in a statement begun before.)
        before = own[: m.start() + 1].rstrip(" \t")
        if "?" not in re.split(r"[;\n]", before)[-1] and not before.rstrip().endswith("?"):
            break
    else:
        return None
    rest = text[m.end() :].lstrip(" \t")
    if rest.startswith("\n"):
        # (The expression starts on the next line.)
        rest = rest.lstrip()
    line, _, after = rest.partition("\n")
    if "{" in line:
        return braced(rest)
    nxt = after.lstrip()
    if line.rstrip().endswith(("=>", ")")) and nxt.startswith("{"):
        # (`e =>` or `function (e)` with its body's brace on the next line.)
        return line + "\n" + braced(nxt)
    return line


def keys_setting(text):
    """True / False for an explicit `Keys.enabled: true|false`, else None."""
    v = binding(text, "Keys.enabled")
    v = v.strip().split(";")[0].strip() if v is not None else None
    return {"true": True, "false": False}.get(v)


def parts(text, keys_on=None):
    """Which of focus, keys, role and name an object's own text provides.
    `keys_on` is Keys.enabled as decided further out (an instance's own
    setting wins over its component's); None: the text's own."""
    got = set()
    focus = binding(text, "activeFocusOnTab")
    policy = binding(text, "focusPolicy")
    if (
        (focus is not None and focus.strip().split(";")[0].strip() != "false")
        # (A focus policy counts when it lets Tab in: not NoFocus, ClickFocus or WheelFocus.)
        or (policy is not None and re.search(r"\bQt\.(TabFocus|StrongFocus)\b", policy))
        or re.search(KEYNAV, declarations(text))
    ):
        got.add("focus")
    handlers = " ".join(filter(None, (binding(text, "Keys.onPressed"), binding(text, "Keys.onReleased"))))
    enter = (
        binding(text, "Keys.onReturnPressed") is not None
        or binding(text, "Keys.onEnterPressed") is not None
        or re.search(r"Key_(Return|Enter)\b", handlers)
    )
    space = binding(text, "Keys.onSpacePressed") is not None or re.search(r"Key_Space\b", handlers)
    if keys_on if keys_on is not None else not keys_off(text):
        # (Enter and Space may come from a component and its instance apart.)
        got |= {"enter"} if enter else set()
        got |= {"space"} if space else set()
        if enter and space:
            got.add("keys")
    if binding(text, "Accessible.role") is not None:
        got.add("role")
    if binding(text, "Accessible.name") is not None:
        got.add("name")
    return got


def keys_off(text):
    """Whether an object turns its key handlers off (`Keys.enabled: false`)."""
    v = binding(text, "Keys.enabled")
    return v is not None and v.strip().split(";")[0].strip() == "false"


def focus_off(text):
    """Whether an object turns Tab focus off itself (`activeFocusOnTab: false`, or
    `focusPolicy: Qt.NoFocus`) without another way in (KeyNavigation)."""
    focus = binding(text, "activeFocusOnTab")
    policy = binding(text, "focusPolicy")
    # (A policy that doesn't let Tab in, NoFocus, ClickFocus or WheelFocus, turns it off.)
    off = (focus is not None and focus.strip().split(";")[0].strip() == "false") or (
        policy is not None and not re.search(r"\bQt\.(TabFocus|StrongFocus)\b", policy)
    )
    return off and not re.search(KEYNAV, declarations(text))


ACTIONS = {"TapHandler": ("onTapped", "onSingleTapped"), "MouseArea": ("onClicked", "onPressed", "onReleased")}


def is_button_handler(o, base=None, text=None):
    """A TapHandler or MouseArea (or a local component made from one: `base`)
    that acts on a left click. The action must be the object's own binding;
    `text` (its own and its components' bindings, its own first) decides
    `enabled` and `acceptedButtons`."""
    base = base or o["type"]
    if base not in ACTIONS or not any(binding(o["text"], h) is not None for h in ACTIONS[base]):
        return False
    t = o["text"] if text is None else text
    enabled = binding(t, "enabled")
    if enabled is not None and enabled.strip().split(";")[0].strip() == "false":
        return False
    buttons = binding(t, "acceptedButtons")
    if buttons is not None:
        mask = buttons.split(";")[0].strip()
        # (A mask continued on the next line, `| Qt.LeftButton`, isn't read whole: no exemption.)
        rest = t[t.find(buttons) + len(buttons) :] if buttons else ""
        continued = re.match(r"\s*\n\s*\|", rest) is not None
        literal = not continued and re.fullmatch(r"Qt\.\w+Button(\s*\|\s*Qt\.\w+Button)*", mask)
        # (Only a mask of Qt's button constants that leaves the left button
        # out exempts it; a binding to a property might hold the left button.)
        if literal and "LeftButton" not in mask and "AllButtons" not in mask:
            return False
    return True


# Groups with roving focus: one Tab stop for the group, arrow keys within it
# (Fluent's toolbars, menus, tab lists, lists and grids, as Teams does).
ROVING = {"RovingRow", "RovingColumn"}
ARROW_KEYS = re.compile(r"Key_(Left|Right|Up|Down)\b")
# An object that keeps the keyboard for its items in a way the check can't
# read (a key handler that calls a function, as MenuPopup's does) says so:
GROUP_MARKER = re.compile(r"//\s*keyboard-group:\s*\S")


# Where a Component made once (`Component { id: toolDelegate … }`) is used:
# a view's delegate, a Loader's sourceComponent.
COMPONENT_USES = ("delegate", "sourceComponent")


def id_of(o):
    """The object's id, or None."""
    m = re.match(r"\w+", binding(o["text"], "id") or "")
    return m.group(0) if m else None


def component_uses(objs, comp, code):
    """The objects that make the Component `comp` by its id (`delegate: X`,
    `sourceComponent: X`), its own objects' uses left out (a tree's row
    delegate repeating itself for the row's children); None when it has no
    id, isn't used so, or its id is used any other way as well (createObject,
    a property), when where its objects live can't be told."""
    name, at = id_of(comp), objs.index(comp)
    if not name:
        return None
    uses = 0
    outside = []
    for u in objs:
        for b in COMPONENT_USES:
            v = binding(u["text"], b)
            if v is not None and v.strip().split(";")[0].strip() == name:
                uses += 1
                i = u["parent"]
                while i is not None and i != at:
                    i = objs[i]["parent"]
                if i is None:
                    outside.append(u)
    # (The id's own declaration is one of the references.)
    refs = len(re.findall(r"\b" + re.escape(name) + r"\b", code))
    return outside if outside and refs == uses + 1 else None


def owner(objs, o, tree=None, path=None, seen=()):
    """An enclosing object (same file) that keeps the keyboard for its
    items, so they need no Tab stop of their own: a RovingRow or a
    RovingColumn; an object that takes focus (activeFocusOnTab,
    `focus: true`, or a FocusScope) and moves it with the arrow keys
    (Keys.on<Arrow>Pressed, or a Keys.onPressed / onReleased handler naming
    them); or one marked `// keyboard-group: <how>` whose handler the check
    can't read (MenuPopup: the arrows move, Enter and Space activate the
    row). Any other key handler (a shortcut, Escape) isn't enough. The walk
    stops at an inline component's root: what encloses its declaration isn't
    where its instances live (their own groups count, see
    Tree.instances_all_give). So it does at a Component made once and used
    by its id as views' delegates (or Loaders' sourceComponent): its objects
    live where it is used, so they are in a group when every use is."""
    if o["inline"]:
        return None
    i = o["parent"]
    while i is not None:
        a = objs[i]
        if a["type"] == "Component" and tree is not None and path in tree.files:
            key = (path, i)
            if key in seen:
                return None  # (Two Components making each other's objects.)
            if key not in tree.uses:
                tree.uses[key] = component_uses(objs, a, tree.code(path))
            uses = tree.uses[key]
            if uses is not None:
                groups = [owner(objs, u, tree, path, (*seen, key)) for u in uses]
                return groups[0] if all(g is not None for g in groups) else None
        # (A group made into a component, `Toolbar {}`, is a group through its definition.)
        base, t, said = (a["type"], a["text"], a["comments"]) if tree is None else tree.group_view(path, a)
        if a["type"] in ROVING or base in ROVING:
            return a
        if GROUP_MARKER.search(said):
            return a
        handlers = " ".join(filter(None, (binding(t, "Keys.onPressed"), binding(t, "Keys.onReleased"))))
        arrows = ARROW_KEYS.search(handlers) or any(
            binding(t, f"Keys.on{k}Pressed") is not None for k in ("Left", "Right", "Up", "Down")
        )
        focus = (
            "FocusScope" in (a["type"], base)
            or "focus" in parts(t)
            or (binding(t, "focus") or "").strip().startswith("true")
        )
        if arrows and focus and not keys_off(t):
            return a
        if a["inline"]:
            break
        i = a["parent"]
    return None


def line_of(src, pos):
    return src.count("\n", 0, pos) + 1


class Tree:
    """Every QML file's objects, and its components' roots (a file's root is
    component <file name>; `component X: …` is X in that file)."""

    def __init__(self, files):
        self.files = {}
        self.components = {}  # name -> (path, object) for file components
        self.inline = {}  # (path, name) -> object
        self.uses = {}  # (path, Component's index) -> component_uses(), as found
        self.by_root = None  # id(component root) -> its instances (Tree.instances)
        self.stripped = {}  # path -> its code (Tree.code)
        for path, src in files.items():
            objs = scan(src)
            self.files[path] = (src, objs)
            roots = [o for o in objs if o["parent"] is None]
            if roots:
                self.components[os.path.splitext(os.path.basename(path))[0]] = (path, roots[0])
            for o in objs:
                if o["inline"]:
                    self.inline[(path, o["inline"])] = o

    def definition(self, path, typ):
        """The root object of the component `typ` names in `path` (inline
        first, then a file of the same folder), or None."""
        if (path, typ) in self.inline:
            return path, self.inline[(path, typ)]
        if "." in typ:
            # `SettingsParts.Button`: an inline component of another file.
            qual, name = typ.rsplit(".", 1)
            owner = self.components.get(qual.rsplit(".", 1)[-1])
            if owner and (owner[0], name) in self.inline:
                return owner[0], self.inline[(owner[0], name)]
            return None
        return self.components.get(typ)

    def base(self, path, o):
        """(the Qt type a local component comes down to, the bindings of the
        object and of the components it is made from, the object's first)."""
        typ, texts, p, seen = o["type"], [o["text"]], path, set()
        d = self.definition(p, typ)
        while d and id(d[1]) not in seen and d[1] is not o:
            seen.add(id(d[1]))
            texts.append(d[1]["text"])
            p, typ = d[0], d[1]["type"]
            d = self.definition(p, typ)
        if "." in typ and typ.rsplit(".", 1)[-1] in ACTIONS:
            typ = typ.rsplit(".", 1)[-1]  # (`QQ.TapHandler` through `import QtQuick as QQ`)
        return typ, "\n".join(texts)

    def group_view(self, path, o):
        """(base type, bindings, comments) of an object and the components it
        is made from, the object's first."""
        base, text = self.base(path, o)
        said, p, typ, seen = [o["comments"]], path, o["type"], set()
        d = self.definition(p, typ)
        while d and id(d[1]) not in seen and d[1] is not o:
            seen.add(id(d[1]))
            said.append(d[1]["comments"])
            p, typ = d[0], d[1]["type"]
            d = self.definition(p, typ)
        return base, text, "\n".join(said)

    def acts(self, path, o):
        """Whether `o` acts on a left click with the bindings of its whole
        component chain: an action any of them declares, the nearest `enabled`
        and `acceptedButtons` (a use site can turn it off or right-click only)."""
        base, text = self.base(path, o)
        actions = "\n".join(f"{h}: x" for h in ACTIONS.get(base, ()) if binding(text, h) is not None)
        return is_button_handler(dict(o, text=o["text"] + "\n" + actions), base, text)

    def tap_component(self, path, o):
        """Whether `o` is an instance of a reusable TapHandler (a component
        that comes down to a TapHandler that acts, through others or not): its
        button is the item the instance sits in, so it is checked there, not at
        the definition."""
        return self.base(path, o)[0] == "TapHandler" and self.acts(path, o)

    def enables_inherited(self, path, o, base):
        """Whether `o` is an instance whose own `enabled` / `acceptedButtons`
        turns on the left-click action its component declares but leaves off
        (`enabled: false` there): then it is a button of its own."""
        if base not in ACTIONS or o["type"] == base:
            return False
        if binding(o["text"], "enabled") is None and binding(o["text"], "acceptedButtons") is None:
            return False
        d = self.definition(path, o["type"])
        # (A component that is a button already is reported there.)
        return bool(d) and not self.acts(*d) and self.acts(path, o)

    def provided(self, path, o, seen=None, keys_on=None):
        """What an object, with the components it is an instance of, provides;
        and whether it is (or derives from) a Control. `keys_on`: Keys.enabled
        as set further out (the nearest explicit setting wins)."""
        seen = seen or set()
        own = keys_setting(o["text"])
        keys_on = keys_on if keys_on is not None else own
        d = self.definition(path, o["type"])
        # A local component (`component Button: Rectangle`) shadows the Control
        # of the same name; then its own base decides.
        # (`QQC2.Button` through an import's qualifier is the Control too.)
        got, control = parts(o["text"], keys_on), o["type"].rsplit(".", 1)[-1] in CONTROLS and not d
        if d and id(d[1]) not in seen and d[1] is not o:
            seen.add(id(d[1]))
            more, ctl = self.provided(d[0], d[1], seen, keys_on)
            # The instance's own bindings win: one that turns Tab focus off
            # keeps it off whatever its component sets. (Key handlers add up:
            # QML runs both the component's and the instance's.)
            if focus_off(o["text"]):
                more = more - {"focus"}
            if keys_on is False:
                more = more - {"keys", "enter", "space"}
            got |= more
            if {"enter", "space"} <= got:
                got.add("keys")
            control = control or ctl
        return got, control

    def instances_all_give(self, path, root, part):
        """Whether `root` is a component root whose every instance (at least
        one) provides `part` itself (an Accessible.name per instance, say).
        Instances are found by what their type resolves to, so `Parts.Chip`
        in another file counts as well as `Chip` in its own; one inside a
        keyboard group gives the focus and keys through its group."""
        found = 0
        for p, objs, o in self.instances(root):
            # (An instance inside a keyboard group has its focus and keys from it.)
            grouped = part in ("focus", "keys") and owner(objs, o, self, p) is not None
            if part not in parts(o["text"]) and not grouped:
                return False
            found += 1
        return found > 0

    def instances(self, root):
        """[(path, objects, instance)] for each object whose type resolves to
        the component root `root` (found once for the whole tree)."""
        if self.by_root is None:
            self.by_root = {}
            for p, (_src, objs) in self.files.items():
                for o in objs:
                    d = self.definition(p, o["type"])
                    if d and d[1] is not o:
                        self.by_root.setdefault(id(d[1]), []).append((p, objs, o))
        return self.by_root.get(id(root), [])

    def code(self, path):
        """`path`'s source without its comments and strings."""
        if path not in self.stripped:
            self.stripped[path] = strip_comments(self.files[path][0], strings=False)
        return self.stripped[path]


def findings(tree):
    """[(path, line, kind, detail)]: one per item acting as a button."""
    out, buttons = [], []
    for path, (src, objs) in sorted(tree.files.items()):
        done = set()
        comments = only_comments(src)
        for h in objs:
            base, text = tree.base(path, h)
            if h["inline"] and base == "TapHandler":
                # (An inline TapHandler's definition makes no handler where it is
                # declared; its instances are checked in their items. An inline
                # MouseArea is itself the item, so it is checked as defined.)
                continue
            if (
                not is_button_handler(h, base, text)
                and not tree.enables_inherited(path, h, base)
                and not tree.tap_component(path, h)
            ):
                continue
            item_index = h["parent"] if base == "TapHandler" else objs.index(h)
            if item_index is None:
                continue
            item = objs[item_index]
            parent = objs[h["parent"]] if h["parent"] is not None else None
            hline = line_of(src, h["start"])
            line_start = src.rfind("\n", 0, h["start"]) + 1
            line_end = src.find("\n", h["start"])
            near = comments[line_start : line_end if line_end >= 0 else len(src)]
            # (The line above counts only as a comment of its own, not one
            # trailing another button.)
            prev_start = src.rfind("\n", 0, max(0, line_start - 1)) + 1
            prev = slice(prev_start, max(prev_start, line_start - 1))
            if src[prev].strip().startswith("//"):
                near = comments[prev] + "\n" + near
            exempt = EXEMPT.search(near) or EXEMPT.search(item["comments"]) or EXEMPT.search(h["comments"])
            key = item_index
            if key in done:
                continue
            if exempt:
                done.add(key)
                if len(exempt.group(1).strip()) < 3:
                    out.append((path, hline, "exemption", "a `// keyboard:` exemption without a reason"))
                continue
            got, control = tree.provided(path, item)
            if control:
                done.add(key)
                continue
            if base == "MouseArea" and parent is not None and item is h:
                pgot, pctl = tree.provided(path, parent)
                if pctl:
                    done.add(key)
                    continue
                # Keys reach the focused item and then its ancestors, not its
                # children: the MouseArea's own key handlers count only when
                # it takes the focus itself; the parent's count either way.
                # (Or the parent forwards its keys to it: `Keys.forwardTo: [hit]`.)
                mid = id_of(item)
                fwd = binding(parent["text"], "Keys.forwardTo") or ""
                forwarded = bool(mid) and re.search(r"\b" + re.escape(mid) + r"\b", fwd) is not None
                keys = "keys" in pgot or ("keys" in got and ("focus" in got or forwarded))
                got = (got | pgot) - {"keys"} | ({"keys"} if keys else set())
            if item["parent"] is None or item["inline"]:
                for part in ("focus", "keys", "role", "name"):
                    if part not in got and tree.instances_all_give(path, item, part):
                        got.add(part)
            if not {"focus", "keys"} <= got and owner(objs, item, tree, path):
                got |= {"focus", "keys"}
            missing = [p for p in ("focus", "keys", "role", "name") if p not in got]
            if item["parent"] is None or item["inline"]:
                buttons.append((path, item, set(got) & {"focus", "keys"}, h["type"]))
            done.add(key)
            if missing:
                what = f"{item['type']}{' (component ' + item['inline'] + ')' if item['inline'] else ''}"
                out.append(
                    (path, line_of(src, item["start"]), "button", f"{what} with a {h['type']}: no {', '.join(missing)}")
                )
    # A button component's instance that turns off what the component gives it
    # (`activeFocusOnTab: false`, `Keys.enabled: false`) without a group around it.
    for _path, root, gave, handler in buttons:
        for p, objs, o in tree.instances(root):
            if owner(objs, o, tree, p):
                continue
            lost = [x for x in ("focus", "keys") if x in gave and (focus_off if x == "focus" else keys_off)(o["text"])]
            if lost:
                src = tree.files[p][0]
                out.append(
                    (p, line_of(src, o["start"]), "button", f"{o['type']} (its {handler}): no {', '.join(lost)}")
                )
    return sorted(out + focus_rings(tree))


def has_focus_property(tree, path, o, prop):
    """Whether an object has `prop` (visualFocus, focusReason): from the
    Control it comes down to, or declared by it or a component it is made from."""
    base, text = tree.base(path, o)
    return (
        base.rsplit(".", 1)[-1] in FOCUS_PROPERTIES[prop]
        or re.search(r"\bproperty\s+[\w.<>]+\s+" + prop + r"\b", declarations(text)) is not None
    )


def focus_rings(tree):
    """[(path, line, "focus-ring", detail)]: each read of visualFocus or
    focusReason from an object that has none (the ring bound to it never
    shows). Only where the object read is known: by an id of the file (each
    object with that id lacks it), `parent`, or no qualifier."""
    out = []
    read = re.compile(r"(?<![\w.])((?:[\w.\[\]()?]*?)\??\.\s*)?\b(" + "|".join(FOCUS_PROPERTIES) + r")\b")
    for path, (src, objs) in sorted(tree.files.items()):
        if not any(prop in src for prop in FOCUS_PROPERTIES):
            continue
        code = no_literals(src)
        ids = {}
        for o in objs:
            ids.setdefault(id_of(o), []).append(o)
        seen = set()
        for m in read.finditer(code):
            prop, whole = m.group(2), re.sub(r"[\s?]", "", m.group(1) or "")[:-1]
            around = [o for o in objs if o["start"] < m.start() < o["end"]]
            if not around or declares(code, m.start(2), m.end(2)):
                continue
            o, up = around[-1], around[-2] if len(around) > 1 else None
            if whole in ("", "this"):
                if not whole and is_local(code[o["start"] : o["end"]], prop):
                    continue
                read_from = scope(objs, o) if not whole else [o]
                what = o
            elif whole == "parent":
                if up is None or o["inline"] or up["type"] in NOT_A_PARENT:
                    continue
                read_from, what = [up], up
            elif whole in ids:
                read_from, what = ids[whole], ids[whole][0]
            else:
                continue
            if any(has_focus_property(tree, path, x, prop) for x in read_from):
                continue
            name = f"{whole}.{prop}" if whole else prop
            key = (o["start"], name)
            if key not in seen:
                seen.add(key)
                detail = f"{o['type']} bound to {name}: {what['type']} has none, only a Control does"
                out.append((path, line_of(src, m.start(2)), "focus-ring", detail))
    return out


def declares(code, start, end):
    """Whether the name at code[start:end] is declared or set there (`property
    bool x`, `x: true`, `const x`), not read."""
    before = code[:start].rstrip()
    if re.search(r"\b(?:property\s+[\w.<>]+|var|let|const)$", before):
        return True
    line = code[code.rfind("\n", 0, start) + 1 : start].rstrip()
    return re.match(r"\s*:", code[end:]) is not None and not before.endswith("?") and (not line or line[-1] in ";{,}")


def is_local(code, name):
    """Whether JavaScript in `code` has a variable or parameter `name`."""
    params = r"\([^()]*\b" + name + r"\b[^()]*\)"
    return (
        re.search(rf"\b(?:var|let|const)\s+{name}\b|\bfunction\b\s*\w*\s*{params}|{params}\s*=>|\b{name}\s*=>", code)
        is not None
    )


def scope(objs, o):
    """The objects an unqualified name in `o` may come from: itself and the
    roots of the components around it (the file's, an inline component's, a
    Component's, or a property's value: a delegate is one)."""
    out, a = [o], o
    while not a["inline"] and a["parent"] is not None:
        a = objs[a["parent"]]
        if a["parent"] is None or a["inline"] or a["value"] or objs[a["parent"]]["type"] == "Component":
            out.append(a)
    return out


POPUPS = {"Popup", "Dialog", "Drawer", "Menu"}
# (Never modal; a ComboBox's `background` is its button's, its popup has one.)
SMALL_POPUPS = {"ToolTip"}

# One popup: where it is written, its object, the Controls type it comes to, its
# text with its components' (Tree.base), and the types its background and the
# background's own children have ([] without one).
Popup_ = collections.namedtuple("Popup_", "path line obj kind text background")


def is_set(text, name):
    """Whether the first `name:` in `text` is anything but a literal false."""
    value = binding(text, name)
    return value is not None and value.split(";")[0].strip() != "false"


def modals_without_focus(tree):
    """[(path, line, type)]: each modal popup that doesn't take the keyboard,
    where its `modal:` is written (or where a use turns its component's focus
    off). A component's is fine when every use of it says `focus: true`."""
    out = []
    for path, (src, objs) in sorted(tree.files.items()):
        for o in objs:
            base, text = tree.base(path, o)
            if base.rsplit(".", 1)[-1] not in POPUPS or not is_set(text, "modal") or is_set(text, "focus"):
                continue
            if binding(o["text"], "modal") is None and binding(o["text"], "focus") is None:
                continue  # (its component's finding)
            uses = tree.instances(o) if o["parent"] is None or o["inline"] else []
            if uses and all(is_set(tree.base(p, u)[1], "focus") for p, _objs, u in uses):
                continue
            out.append((path, line_of(src, o["start"]), o["type"]))
    return out


def background(tree, path, o):
    """(path, object) of a popup's `background: Type {`, its own or the one of
    the component it is made from, or None."""
    seen = set()
    while id(o) not in seen:
        seen.add(id(o))
        src, objs = tree.files[path]
        for k in o["children"]:
            before = src[max(0, objs[k]["start"] - 200) : objs[k]["start"]]
            if re.search(r"(?:^|[;{\s])background\s*:\s*[\w.]+\s*$", before):
                return path, objs[k]
        d = tree.definition(path, o["type"])
        if not d:
            break
        path, o = d
    return None


def popups(tree):
    """[Popup_]: every popup in the tree, a component's use as well as the
    component, with what its background is made of. The checks below go by
    this list, each with its own say on which of a component and its uses it
    names."""
    out = []
    for path, (src, objs) in sorted(tree.files.items()):
        for o in objs:
            base, text = tree.base(path, o)
            kind = base.rsplit(".", 1)[-1]
            if kind not in POPUPS and kind not in SMALL_POPUPS:
                continue
            found, parts_ = background(tree, path, o), []
            if found:
                bg, others = found[1], tree.files[found[0]][1]
                parts_ = [bg["type"], *(others[k]["type"] for k in bg["children"])]
                parts_ = [k.rsplit(".", 1)[-1] for k in parts_]
            out.append(Popup_(path, line_of(src, o["start"]), o, kind, text, parts_))
    return out


def modals_that_keep_their_place(tree):
    """[(path, line, type)]: each modal popup that opens where the keyboard was
    when it closed, where its `modal:` or its `background:` is written."""
    out = []
    for p in popups(tree):
        if p.kind not in POPUPS or not is_set(p.text, "modal"):
            continue
        if binding(p.obj["text"], "modal") is None and binding(p.obj["text"], "background") is None:
            continue  # (its component's finding)
        if p.background[:1] == ["FluentSurface"] or "PopupStart" in p.background[1:]:
            continue
        out.append((p.path, p.line, p.obj["type"]))
    return out


def popups_that_let_presses_through(tree):
    """[(path, line, type)]: each popup without a PopupShield in its background,
    where its `background:` is written, or where the popup is when it has none
    (a component's is fine when each use of it brings its own). And one that is
    made open, `visible: true`: FluentSurface makes its shield as it opens. (A
    tooltip with a `delay` does open later.)"""
    out = []
    for p in popups(tree):
        o = p.obj
        shown = (binding(o["text"], "visible") or "").split(";")[0].split("\n")[0].strip()
        if shown == "true" and binding(o["text"], "delay") is None:
            out.append((p.path, p.line, o["type"]))
            continue
        if p.background[:1] == ["FluentSurface"] or {"PopupStart", "PopupShield"} & set(p.background[1:]):
            continue
        if binding(o["text"], "background") is None:
            if p.background:
                continue  # (its component's finding)
            if (o["parent"] is None or o["inline"]) and tree.instances(o):
                continue  # (its uses' finding)
        out.append((p.path, p.line, o["type"]))
    return out


def drags_that_take_a_popups_press(tree):
    """[(path, line)]: each DragHandler that isn't an AppDrag."""
    return [
        (path, line_of(src, o["start"]))
        for path, (src, objs) in sorted(tree.files.items())
        for o in objs
        if o["type"].rsplit(".", 1)[-1] == "DragHandler"
        and os.path.basename(path) not in ("AppDrag.qml", "PopupShield.qml")
    ]


FOCUS_STOP = re.compile(r"//\s*focus-stop:\s*(\S.{2,})")
STOP = re.compile(r"(?:^|[;{\s])activeFocusOnTab\s*:")
# (A line that goes on: it ends with an operator, or the next one starts with one.)
GOES_ON = re.compile(r"(?:\|\||&&|[?:(!,])\s*$")
GOES_ON_NEXT = re.compile(r"\s*(?:\|\||&&|[?:)])")


def stop_expression(text):
    """What an object's own `activeFocusOnTab:` is bound to, on one line, or
    None. (`binding` gives its first line only.)"""
    m = STOP.search(text)
    if not m:
        return None
    lines = text[m.end() :].lstrip().split("\n")
    expr = lines[0].split(";")[0]
    for i, nxt in enumerate(lines[1:]):
        if ";" in lines[i] or not (GOES_ON.search(expr) or GOES_ON_NEXT.match(nxt)):
            break
        expr += " " + nxt.split(";")[0]
    return " ".join(expr.split())


def stop_line(src, objs, o):
    """The line of an object's own `activeFocusOnTab:`, past those of the
    items in it and of comments."""
    code = "".join(re.sub(r"[^\n]", " ", piece) if kind in ("//", "/*") else piece for kind, piece in pieces(src))
    pos = o["start"]
    for end in [*(objs[ch]["start"] for ch in o["children"]), o["end"]]:
        if m := STOP.search(code, pos, end):
            return line_of(src, m.end())
        pos = next((objs[ch]["end"] + 1 for ch in o["children"] if objs[ch]["start"] == end), end)
    return line_of(src, o["start"])


def stops_that_stick(tree):
    """[(path, line, expression)]: each `activeFocusOnTab:` bound to a state
    that can turn false while its item has the focus, without the item's own
    `activeFocus` in it."""
    out = []
    for path, (src, objs) in sorted(tree.files.items()):
        for o in objs:
            expr = stop_expression(o["text"])
            if expr is None:
                continue
            # The item's own id, and those of the objects around it (theirs
            # turned off turns it off too, the focus first).
            around, i = [id_of(o)], o["parent"]
            while i is not None:
                around.append(id_of(objs[i]))
                i = objs[i]["parent"]
            ids = "|".join(re.escape(x) for x in around if x) or r"(?!)"
            if all(
                re.fullmatch(rf"true|false|(?:(?:{ids})\.)?(?:enabled|visible)", term.strip())
                for term in expr.split("&&")
            ):
                continue
            mine = rf"(?:{re.escape(around[0])}\.)?" if around[0] else ""
            if re.search(rf"(?:^|[^.\w]){mine}activeFocus\b", expr) or FOCUS_STOP.search(o["comments"]):
                continue
            out.append((path, stop_line(src, objs, o), expr))
    return out


PLAIN_FIELDS = {"TextInput", "TextEdit"}
FIELD_STOP = re.compile(r"//\s*field-stop:\s*(\S.{2,})")


def fields_without_stop(tree):
    """[(path, line, type)]: each text field a person can type in that Tab
    passes over. A component's is named once, at the component, unless every
    use of it is a Tab stop itself."""

    def said(src, o):
        first = src[src.rfind("\n", 0, o["start"]) + 1 :].split("\n", 1)[0]
        return FIELD_STOP.search(o["comments"]) or FIELD_STOP.search(first)

    def value(text, name):
        return (binding(text, name) or "").split(";")[0].strip()

    out = []
    for path, (src, objs) in sorted(tree.files.items()):
        for o in objs:
            base, text = tree.base(path, o)
            if base.rsplit(".", 1)[-1] not in PLAIN_FIELDS or is_set(text, "activeFocusOnTab") or said(src, o):
                continue
            if value(text, "readOnly") == "true" or "false" in (value(text, "enabled"), value(text, "visible")):
                continue  # (A hidden one, which only copies a text, is never typed in.)
            made_here = tree.definition(path, o["type"])
            if (
                made_here
                and made_here[1] is not o
                and not any(binding(o["text"], name) for name in ("activeFocusOnTab", "readOnly", "enabled"))
            ):
                continue  # (its component's finding)
            uses = tree.instances(o) if o["parent"] is None or o["inline"] else []
            if uses and all(is_set(tree.base(p, u)[1], "activeFocusOnTab") for p, _objs, u in uses):
                continue
            out.append((path, line_of(src, o["start"]), o["type"]))
    return out


def load_tree(folder=QML):
    files = {}
    for dirpath, _dirs, names in os.walk(folder):
        for name in names:
            if name.endswith(".qml"):
                p = os.path.join(dirpath, name)
                with open(p, encoding="utf-8") as f:
                    files[os.path.relpath(p, ROOT)] = f.read()
    return Tree(files)


def counts(found):
    c = {}
    for path, *_ in found:
        c[path] = c.get(path, 0) + 1
    return dict(sorted(c.items()))


def compare(current, baseline, what="pointer-only buttons"):
    """(failures, notices): a line per file above its baseline count (those
    fail), and one per file below it (the baseline can drop; those pass)."""
    over, under = [], []
    for path in sorted(set(current) | set(baseline)):
        now, was = current.get(path, 0), baseline.get(path, 0)
        if now > was:
            over.append(f"{path}: {now} {what}, the baseline allows {was}")
        elif now < was:
            under.append(f"{path}: {now} {what}, the baseline can drop to {now} (it has {was})")
    return "\n".join(over), "\n".join(under)


FIELDS_SAID = "text fields that Tab passes over"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--report", action="store_true", help="list every finding and the count by file")
    ap.add_argument("--update", action="store_true", help="write the baseline from the tree")
    args = ap.parse_args(argv)
    tree = load_tree()
    found = findings(tree)
    current = counts(found)
    fields = fields_without_stop(tree)
    kinds = ((BASELINE, found, current, "pointer-only buttons"), (FIELD_BASELINE, fields, counts(fields), FIELDS_SAID))
    if args.report:
        for path, line, _kind, detail in found:
            print(f"{path}:{line}: {detail}")
        for path, line, typ in fields:
            print(f"{path}:{line}: a {typ} that Tab passes over")
        for _file, all_, by_file, what in kinds:
            print(f"{what}:")
            for path, n in sorted(by_file.items(), key=lambda x: -x[1]):
                print(f"{n:5d} {path}")
            print(f"{len(all_)} in {len(by_file)} files")
        return 0
    if args.update:
        for file, all_, by_file, what in kinds:
            with open(file, "w", encoding="utf-8") as f:
                json.dump(by_file, f, indent=1)
                f.write("\n")
            print(f"qml_keyboard: {os.path.basename(file)} written, {len(all_)} {what} in {len(by_file)} files")
        return 0
    unfocused = modals_without_focus(tree)
    for path, line, typ in unfocused:
        print(f"{path}:{line}: a modal {typ} without `focus: true`: the keyboard stays in the page under it")
    kept = modals_that_keep_their_place(tree)
    for path, line, typ in kept:
        print(f"{path}:{line}: a modal {typ} that opens on the button used last: PopupStart {{}} in its background")
    stuck = stops_that_stick(tree)
    for path, line, expr in stuck:
        print(f"{path}:{line}: `activeFocusOnTab: {expr}` stays on when it goes false with the focus in it:")
        print("    `|| <id>.activeFocus` lets it go (TASK-1223);")
        print("    in a RovingRow or RovingColumn say `// focus-stop: <why>` instead")
    through = popups_that_let_presses_through(tree)
    for path, line, typ in through:
        print(
            f"{path}:{line}: a click in this {typ} also clicks what lies beneath: "
            "PopupShield {} in its background, and open() instead of `visible: true`"
        )
    bare = drags_that_take_a_popups_press(tree)
    for path, line in bare:
        print(f"{path}:{line}: a bare DragHandler takes drags out of a popup above it: AppDrag")
    with open(BASELINE, encoding="utf-8") as f:
        over, under = compare(current, json.load(f))
    with open(FIELD_BASELINE, encoding="utf-8") as f:
        fields_over, fields_under = compare(counts(fields), json.load(f), FIELDS_SAID)
    under = "\n".join(x for x in (under, fields_under) if x)
    if under:
        print(under)
        print("qml_keyboard: notice: the baseline can drop for these files (tools/lint/qml_keyboard.py --update)")
    if over:
        print(over)
        print("qml_keyboard: pointer-only buttons need focus, Enter/Space and an accessible role and name (TASK-0857);")
        print("  a focus ring bound to visualFocus or focusReason needs a Control (TASK-0870). --report lists each")
    if fields_over:
        print(fields_over)
        print("qml_keyboard: a TextInput or TextEdit is no Tab stop by itself: `activeFocusOnTab: true`, or")
        print("  `// field-stop: <how the keyboard gets there>` (TASK-1419). --report lists each")
    if over or fields_over or unfocused or kept or stuck or through or bare:
        return 1
    print(f"qml_keyboard: {len(found)} pointer-only buttons, {len(fields)} {FIELDS_SAID}, none above the baselines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
