#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Hand-made switches and check controls that assign their own bound `checked`
or `on` property (TASK-1265).

In QML, an imperative assignment (`sw.checked = !sw.checked`, `checked = v`,
`on = v`) destroys any property binding on that property. When a switch or
check control assigns its own `checked` (or `on`) while a caller — or its own
declaration — binds it to a stored value, flipping the switch ends the binding:
leaving the page without saving and opening it again leaves the switch showing
the unsaved flip while Save sends the stored value.

This checks the real QML object tree (reusing tools/lint/qml_keyboard.py's
parser) for two patterns on `checked` and `on`:

1. A component (file or inline) that declares or inherits a mutable `checked`
   or `on` property, imperatively assigns to it inside the component, and has
   at least one instance (direct or through a derived component) that binds
   that property to a non-literal expression.
2. Any object whose `checked` or `on` property is bound to a non-literal
   expression (either as an instance binding or a property declaration) and is
   also imperatively assigned (directly, through a lexical child, through
   `parent.<prop>`, or through `<id>.<prop>` in the same component scope).

Not flagged: unbound controls that manage and reset their own state (such as a
dialog checkbox no caller binds), literal defaults (`checked: false`),
`Qt.binding(...)` assignments (which preserve bindings), comparisons, arrow
parameters (`on => ...`), and `const`/`let`/`var` locals.

The count per file may only shrink: tools/lint/qml-checked-assign-baseline.json
holds each file's count (empty when every place is fixed). A file above it
fails; one below it gets a notice (`--update` lowers it).

Usage: tools/lint/qml_checked_assign.py            check against the baseline
       tools/lint/qml_checked_assign.py --report   every finding, and the count by file
       tools/lint/qml_checked_assign.py --update   write the baseline from the tree
"""

import argparse
import json
import os
import re
import sys

try:
    import qml_keyboard as qk
except ImportError:
    from tools.lint import qml_keyboard as qk

ROOT = qk.ROOT
QML = qk.QML
BASELINE = os.path.join(ROOT, "tools", "lint", "qml-checked-assign-baseline.json")

PROPS = ("checked", "on")
ID_RE = re.compile(r"(?:^|[;{\s])id\s*:\s*(\w+)\b")
BOOL_DECL_RE = re.compile(r"(?:^|[;{\n])\s*(readonly\s+)?property\s+bool\s+(checked|on)\b(?:\s*:\s*([^\n;{}]+))?")
ANY_PROP_DECL_RE = re.compile(r"(?:^|[;{\n])\s*(?:readonly\s+)?property\s+[\w.<>]+\s+(checked|on)\b")
LITERAL_BOOL = re.compile(r"^(?:true|false)$")
# Qt types that already have their own `checked` property (so unqualified
# `checked =` inside them targets them, not an enclosing item).
CHECKED_CONTROLS = {
    "AbstractButton",
    "Button",
    "CheckBox",
    "CheckDelegate",
    "DelayButton",
    "ItemDelegate",
    "MenuBarItem",
    "MenuItem",
    "RadioButton",
    "RadioDelegate",
    "RoundButton",
    "Switch",
    "SwitchDelegate",
    "SwipeDelegate",
    "TabButton",
    "ToolButton",
}


def mask_code(src):
    """Return `src` with comments, strings, and regex literals blanked while
    preserving every newline so character offsets map to exact line numbers."""
    out, i, n = [], 0, len(src)
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            if j < 0:
                j = n
            out.append(" " * (j - i))
            i = j
        elif src.startswith("/*", i):
            j = src.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append("".join("\n" if ch == "\n" else " " for ch in src[i:j]))
            i = j
        elif c == "/":
            k = i - 1
            while k >= 0 and src[k] in " \t":
                k -= 1
            if k < 0 or src[k] in "(,=:[!&|?{};\n+-*%<>~^" or src[max(0, k - 5) : k + 1].endswith("return"):
                j, cls = i + 1, False
                while j < n and src[j] != "\n":
                    if src[j] == "\\":
                        j += 2
                        continue
                    if src[j] == "[":
                        cls = True
                    elif src[j] == "]":
                        cls = False
                    elif src[j] == "/" and not cls:
                        break
                    j += 1
                end = min(n, j + 1)
                out.append(" " * (end - i))
                i = end
            else:
                out.append(c)
                i += 1
        elif c in "\"'`":
            j = qk.skip_string(src, i)
            out.append("".join("\n" if ch == "\n" else " " for ch in src[i:j]))
            i = j
        else:
            out.append(c)
            i += 1
    return "".join(out)


def obj_id(o):
    m = ID_RE.search(o["text"])
    return m.group(1) if m else None


def prop_binding(text, prop):
    """Return the non-literal expression bound to `prop` in `text`, or None."""
    mdecl = re.search(
        r"(?:^|[;{\n])\s*(readonly\s+)?property\s+bool\s+" + re.escape(prop) + r"\s*:\s*([^\n;{}]+)",
        text,
    )
    if mdecl:
        if mdecl.group(1):
            return None
        val = mdecl.group(2).strip()
        return None if LITERAL_BOOL.match(val) else val
    b = qk.binding(text, prop)
    if b is not None:
        val = b.strip().split(";")[0].strip()
        return None if LITERAL_BOOL.match(val) else val
    return None


def own_segments(objs, o, masked):
    """[(offset, text)] for `o`'s own body excluding child QML objects."""
    segs = []
    pos = o["start"] + 1
    for ch in o["children"]:
        segs.append((pos, masked[pos : objs[ch]["start"]]))
        pos = objs[ch]["end"] + 1
    segs.append((pos, masked[pos : o["end"]]))
    return segs


def is_param_shadowed(seg, pos, prop):
    """Whether `pos` inside `seg` lies inside an arrow or function whose
    parameter list declares `prop`."""
    prefix = seg[:pos]
    # Check enclosing `{ ... }` blocks and single-expression arrow handlers.
    # Walk backwards to find unmatched `{` openings or a single-line `=>` before `pos`.
    line_start = prefix.rfind("\n") + 1
    line_pre = prefix[line_start:]
    # Single-expression arrow on same line: `on => on = ...` or `(on) => on = ...`
    for m in re.finditer(r"(?:\b(\w+)|\(([^)]*)\))\s*=>", line_pre):
        params = [m.group(1)] if m.group(1) else [p.strip().split("=")[0].strip() for p in m.group(2).split(",")]
        if prop in params and "{" not in line_pre[m.end() :]:
            return True
    # Enclosing `{` blocks: find every unmatched `{` before `pos` and inspect its header.
    depth = 0
    for i in range(len(prefix) - 1, -1, -1):
        c = prefix[i]
        if c == "}":
            depth += 1
        elif c == "{":
            if depth > 0:
                depth -= 1
            else:
                head = prefix[max(0, i - 120) : i].rstrip()
                m = re.search(r"(?:function(?:\s+\w+)?\s*\(([^)]*)\)|(?:\b(\w+)|\(([^)]*)\))\s*=>)\s*$", head)
                if m:
                    raw = m.group(1) if m.group(1) is not None else (m.group(2) or m.group(3) or "")
                    params = [p.strip().split("=")[0].strip() for p in raw.split(",") if p.strip()]
                    if prop in params:
                        return True
    return False


def is_imperative_assign(masked, abs_start, abs_end):
    """Whether the `=` match at [abs_start, abs_end) is an imperative property
    assignment (not `const`/`let`/`var` declaration, not `Qt.binding(...)`)."""
    line_start = masked.rfind("\n", 0, abs_start) + 1
    before = masked[line_start:abs_start]
    if re.search(r"\b(?:const|let|var)\s+$", before):
        return False
    after = masked[abs_end:].lstrip(" \t")
    if after.startswith("Qt.binding("):
        return False
    return True


def is_scope_root(o):
    """Whether `o` starts a new QML id scope (file root, inline component, or
    Component template)."""
    return o["parent"] is None or o["inline"] is not None or o["type"] == "Component"


def enclosing_scope(objs, idx):
    """Index of the QML id-scope root that encloses `objs[idx]`."""
    cur = idx
    while objs[cur]["parent"] is not None and not is_scope_root(objs[cur]):
        cur = objs[cur]["parent"]
    return cur


class Analyzer:
    """Finds bound switches/check controls that imperatively assign `checked`/`on`."""

    def __init__(self, tree):
        self.tree = tree
        self.masked = {p: mask_code(src) for p, (src, _objs) in tree.files.items()}
        self._own_props = {}
        self._subcomponents = None

    def object_has_prop(self, path, o, prop, seen=frozenset()):
        """Whether `o` (or its component base / Qt Control type) declares `prop`."""
        k = (path, id(o), prop)
        if k in self._own_props:
            return self._own_props[k]
        if prop in ANY_PROP_DECL_RE.findall(o["text"]):
            self._own_props[k] = True
            return True
        if prop == "checked" and o["type"].rsplit(".", 1)[-1] in CHECKED_CONTROLS:
            d = self.tree.definition(path, o["type"])
            if not d:
                self._own_props[k] = True
                return True
        d = self.tree.definition(path, o["type"])
        res = False
        if d and id(d[1]) not in seen and d[1] is not o:
            res = self.object_has_prop(d[0], d[1], prop, seen | {id(d[1])})
        self._own_props[k] = res
        return res

    def component_mutable_props(self, path, comp, seen=frozenset()):
        """Mutable `checked`/`on` properties declared on `comp` or inherited from a
        local component base."""
        props = set()
        readonly = set()
        for m in BOOL_DECL_RE.finditer(comp["text"]):
            if m.group(1):
                readonly.add(m.group(2))
            else:
                props.add(m.group(2))
        d = self.tree.definition(path, comp["type"])
        if d and id(d[1]) not in seen and d[1] is not comp:
            inherited = self.component_mutable_props(d[0], d[1], seen | {id(d[1])})
            props |= inherited - readonly
        return props

    def derived_components(self, root):
        """All component roots that directly or transitively inherit from `root`
        (including `root` itself)."""
        if self._subcomponents is None:
            children = {}
            for p, (_src, objs) in self.tree.files.items():
                for o in objs:
                    if o["parent"] is None or o["inline"] is not None:
                        d = self.tree.definition(p, o["type"])
                        if d and d[1] is not o:
                            children.setdefault(id(d[1]), []).append((p, o))
            self._subcomponents = children
        out = [root]
        queue = [root]
        seen = {id(root)}
        while queue:
            cur = queue.pop()
            for _p, sub in self._subcomponents.get(id(cur), ()):
                if id(sub) not in seen:
                    seen.add(id(sub))
                    out.append(sub)
                    queue.append(sub)
        return out

    def bound_instances(self, comp, prop):
        """[(path, line)] for instances of `comp` (or a derived component that
        doesn't shadow `prop` as readonly) that bind `prop` to a non-literal."""
        out = []
        for target in self.derived_components(comp):
            if target is not comp and any(
                m.group(1) and m.group(2) == prop for m in BOOL_DECL_RE.finditer(target["text"])
            ):
                continue
            for ip, _iobjs, io in self.tree.instances(target):
                if prop_binding(io["text"], prop) is not None:
                    out.append((ip, qk.line_of(self.tree.files[ip][0], io["start"])))
        return sorted(set(out))

    def id_assigns_in_scope(self, path, objs, scope_idx, target_idx, oid, prop):
        """Line numbers of `<oid>.<prop> = ...` inside `objs[scope_idx]`,
        skipping nested scopes that shadow `oid` or are unrelated inline components."""
        src = self.tree.files[path][0]
        masked = self.masked[path]
        pat = re.compile(r"(?<![.\w])" + re.escape(oid) + r"\." + re.escape(prop) + r"\s*=(?![=>])")
        lines = set()

        def walk(idx, is_root):
            o = objs[idx]
            if not is_root and o["inline"] is not None:
                return
            if not is_root and o["type"] == "Component":
                # A nested Component template can still see outer ids unless an
                # object inside it shadows `oid`.
                if any(ch != target_idx and obj_id(objs[ch]) == oid for ch in o["children"]):
                    return
            if not is_root and idx != target_idx and obj_id(o) == oid:
                return
            for base, seg in own_segments(objs, o, masked):
                for m in pat.finditer(seg):
                    if is_imperative_assign(masked, base + m.start(), base + m.end()):
                        lines.add(qk.line_of(src, base + m.start()))
            for ch in o["children"]:
                walk(ch, False)

        walk(scope_idx, True)
        return lines

    def find_assigns(self, path, objs, idx, prop, whole_scope):
        """Sorted line numbers where `objs[idx]`'s `<prop>` is imperatively assigned."""
        src = self.tree.files[path][0]
        masked = self.masked[path]
        o = objs[idx]
        oid = obj_id(o)
        lines = set()
        pat_unq = re.compile(r"(?<![.\w])" + re.escape(prop) + r"\s*=(?![=>])")
        pat_par = re.compile(r"(?<![.\w])parent\." + re.escape(prop) + r"\s*=(?![=>])")

        # 1. Unqualified `<prop> = ...` on `o` and lexical descendants that do
        #    not declare or inherit their own `<prop>`.
        def walk_unqualified(cur_idx, is_self):
            co = objs[cur_idx]
            if not is_self:
                if co["inline"] is not None or co["type"] == "Component":
                    return
                if self.object_has_prop(path, co, prop):
                    return
            for base, seg in own_segments(objs, co, masked):
                for m in pat_unq.finditer(seg):
                    if is_imperative_assign(masked, base + m.start(), base + m.end()) and not is_param_shadowed(
                        seg, m.start(), prop
                    ):
                        lines.add(qk.line_of(src, base + m.start()))
            for ch in co["children"]:
                walk_unqualified(ch, False)

        walk_unqualified(idx, True)

        # 2. `parent.<prop> = ...` in direct children of `o`.
        for ch in o["children"]:
            co = objs[ch]
            if co["inline"] is not None or co["type"] == "Component":
                continue
            for base, seg in own_segments(objs, co, masked):
                for m in pat_par.finditer(seg):
                    if is_imperative_assign(masked, base + m.start(), base + m.end()):
                        lines.add(qk.line_of(src, base + m.start()))

        # 3. `<oid>.<prop> = ...` in `o`'s subtree (component rule) or enclosing
        #    component scope (bound-instance rule).
        if oid:
            scope_idx = enclosing_scope(objs, idx) if whole_scope else idx
            lines |= self.id_assigns_in_scope(path, objs, scope_idx, idx, oid, prop)

        return sorted(lines)

    def run(self):
        out = {}
        for path, (src, objs) in sorted(self.tree.files.items()):
            for idx, o in enumerate(objs):
                is_comp = o["parent"] is None or o["inline"] is not None
                if is_comp:
                    cname = o["inline"] or os.path.splitext(os.path.basename(path))[0]
                    for prop in sorted(self.component_mutable_props(path, o)):
                        assigns = self.find_assigns(path, objs, idx, prop, whole_scope=False)
                        if not assigns:
                            continue
                        bound = self.bound_instances(o, prop)
                        if bound:
                            first = f"{bound[0][0]}:{bound[0][1]}"
                            detail = (
                                f"{cname} assigns its own `{prop}` while bound by a caller "
                                f"({first}, {len(bound)} site(s))"
                            )
                            for ln in assigns:
                                out[(path, ln, prop)] = (path, ln, "component", detail)
                for prop in PROPS:
                    if prop_binding(o["text"], prop) is None:
                        continue
                    assigns = self.find_assigns(path, objs, idx, prop, whole_scope=True)
                    if assigns:
                        oline = qk.line_of(src, o["start"])
                        detail = f"{o['type']} (line {oline}) binds `{prop}` and imperatively assigns it"
                        for ln in assigns:
                            out.setdefault((path, ln, prop), (path, ln, "bound-instance", detail))
        return sorted(out.values())


def findings(tree):
    """[(path, line, kind, detail)]: each imperative assignment to a bound
    `checked` or `on` property."""
    return Analyzer(tree).run()


def compare(current, baseline):
    """(failures, notices): a line per file above its baseline count (those
    fail), and one per file below it (the baseline can drop; those pass)."""
    over, under = [], []
    for path in sorted(set(current) | set(baseline)):
        now, was = current.get(path, 0), baseline.get(path, 0)
        if now > was:
            over.append(f"{path}: {now} bound checked/on assignments, the baseline allows {was}")
        elif now < was:
            under.append(f"{path}: {now} bound checked/on assignments, the baseline can drop to {now} (it has {was})")
    return "\n".join(over), "\n".join(under)


def main(argv=None, tree=None, baseline_path=BASELINE):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--report", action="store_true", help="list every finding and the count by file")
    ap.add_argument("--update", action="store_true", help="write the baseline from the tree")
    args = ap.parse_args(argv)
    found = findings(qk.load_tree() if tree is None else tree)
    current = qk.counts(found)
    if args.report:
        for path, line, _kind, detail in found:
            print(f"{path}:{line}: {detail}")
        for path, n in sorted(current.items(), key=lambda x: -x[1]):
            print(f"{n:5d} {path}")
        print(f"{len(found)} in {len(current)} files")
        return 0
    if args.update:
        with open(baseline_path, "w", encoding="utf-8") as f:
            json.dump(current, f, indent=1)
            f.write("\n")
        print(f"qml_checked_assign: baseline written, {len(found)} in {len(current)} files")
        return 0
    with open(baseline_path, encoding="utf-8") as f:
        baseline = json.load(f)
    over, under = compare(current, baseline)
    if under:
        print(under)
        print(
            "qml_checked_assign: notice: the baseline can drop for these files "
            "(tools/lint/qml_checked_assign.py --update)"
        )
    if over:
        for path, line, _kind, detail in found:
            if current.get(path, 0) > baseline.get(path, 0):
                print(f"{path}:{line}: {detail}")
        print(over)
        print(
            "qml_checked_assign: a bound switch or check control must emit toggled() "
            "and let its caller update the bound value instead of assigning checked/on (TASK-1265)"
        )
        return 1
    print(f"qml_checked_assign: {len(found)} bound checked/on assignments, none above the baseline")
    return 0


if __name__ == "__main__":
    sys.exit(main())
