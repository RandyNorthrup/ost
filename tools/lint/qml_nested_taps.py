#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Nested TapHandlers that both act on one click (TASK-1217).

In Qt 6, a TapHandler with its default gesturePolicy (TapHandler.DragThreshold)
takes only a passive grab, so one click on an inner button runs both the inner
TapHandler and any ancestor TapHandler listening for the same mouse buttons.
Setting gesturePolicy: TapHandler.ReleaseWithinBounds (or WithinBounds /
DragWithinBounds) on the inner handler takes the click exclusively while still
letting a drag scroll an enclosing Flickable.

For each item with a default-policy acting TapHandler (onTapped or
onSingleTapped, non-empty body), or each component instance whose own
TapHandler acts, this walks the real QML object tree (reusing
tools/lint/qml_keyboard.py's parser) up through ancestors:

- Siblings are never ancestors.
- The walk stops at overlays (Popup, Menu, Dialog, Drawer, ToolTip, Window,
  ApplicationWindow, and local components derived from them), at inline
  component declarations, and at unplaced Component templates (Component
  templates used as delegate / sourceComponent are followed to their use sites).
- An outer handler that cannot fire with the inner one is excluded: disjoint
  acceptedButtons (such as a Qt.RightButton menu), permanently false enabled /
  visible, or enabled / visible conditions that exclude each other.

Where an expression is too hard to judge, the pair is kept and reported: only
conditions that plainly exclude each other take one out. This is not a QML
engine, so a pair that can't really be hit may be reported; the exemption
below is for those.

The other way round, a Text (or Label) with one of these policies on its own
TapHandler is a finding too: a Text takes the left press itself and gives it
back, so a Flickable or MouseArea under it gets the press, the handler's grab
is cancelled and the click is lost. The handler belongs on an Item over the
words: `Item { anchors.fill: parent; TapHandler { … } }`. This one has neither
a baseline nor an exemption.

There are no blanket or per-file exemptions. A single accepted inner site may
carry a comment on its line, the comment line immediately above it, or inside
its own body:

    // nested-tap: <why both handlers firing is safe or intentional>

An exemption without a reason is a finding that fails the check.

The count per file may only shrink: tools/lint/qml-nested-taps-baseline.json
holds each file's count. A file above it fails; one below it gets a notice
(`--update` lowers it).

Usage: tools/lint/qml_nested_taps.py            check against the baseline
       tools/lint/qml_nested_taps.py --report   every finding, and the count by file
       tools/lint/qml_nested_taps.py --update   write the baseline from the tree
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
BASELINE = os.path.join(ROOT, "tools", "lint", "qml-nested-taps-baseline.json")

# Types that open their own overlay / window surface, stopping ancestor delivery.
OVERLAYS = {"Popup", "Menu", "Dialog", "Drawer", "ToolTip", "Window", "ApplicationWindow"}

# Policies that grab the click exclusively so an ancestor TapHandler does not fire.
NON_DEFAULT_POLICIES = {"ReleaseWithinBounds", "WithinBounds", "DragWithinBounds"}

# Single-site exemption comment (must carry a reason; never blanket or per-file).
EXEMPT = re.compile(r"//\s*nested-tap:(.*)$", re.M)

# An empty handler body (`{}`, `() => {}`, `ev => { ; }`, `function() {}`) does not act.
EMPTY_BODY = re.compile(r"^(?:(?:\([^)]*\)|\w+)\s*=>|function\s*\([^)]*\))?\s*\{\s*;?\s*\}$")

# (The whole default, not the start of `false || x`, also when that goes on in the next line.)
BOOL_PROP = re.compile(
    r"(?:^|[;{\n])\s*(?:readonly\s+)?property\s+bool\s+(\w+)\s*:\s*(true|false)"
    r"[ \t]*(?=[;}]|//|/\*|\n(?!\s*(?:\|\||&&|[?=!<>]))|\Z)"
)
ANY_PROP = re.compile(r"(?:^|[;{\n])\s*(?:readonly\s+)?property\s+[\w.<>]+\s+(\w+)\b")
ID_DECL = re.compile(r"(?:^|[;{\s])id\s*:\s*(\w+)\b")
LITERAL_RE = re.compile(r"^(?:\"[^\"]*\"|'[^']*'|-?\d+(?:\.\d+)?|true|false|null|undefined)$")
CMP_RE = re.compile(r"^(.+?)\s*(===|!==|==|!=|>=|<=|>|<)\s*(.+)$")
FLIP_OP = {"===": "===", "!==": "!==", "==": "==", "!=": "!=", ">": "<", ">=": "<=", "<": ">", "<=": ">="}


def first_stmt(expr):
    """Return `expr` up to the first top-level semicolon."""
    if expr is None:
        return None
    depth, i, n = 0, 0, len(expr)
    while i < n:
        c = expr[i]
        if c in "\"'`":
            i = qk.skip_string(expr, i)
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth = max(0, depth - 1)
        elif c == ";" and depth == 0:
            return expr[:i].strip()
        i += 1
    return expr.strip()


def read_binding(text, name):
    """Read `name: <expr>` from `text`, joining line-continued |, &&, ||, and ternary lines."""
    b = qk.binding(text, name)
    if b is None:
        return None
    val = first_stmt(b)
    if val is None:
        return None
    # (Where this binding is, not where its text first occurs.)
    m = re.search(r"(?:^|[;{\s])" + re.escape(name) + r"\s*:", text)
    pos = text.find(b, m.end()) if m else -1
    if pos >= 0:
        rest = text[pos + len(b) :]
        while True:
            m = re.match(r"([ \t]*\n[ \t]*(?:\|\||&&|\|(?!=)|[?:][ \t])[^\n]*)", rest)
            if m:
                val = val + " " + first_stmt(m.group(1).strip())
                rest = rest[m.end() :]
                continue
            if val.endswith(("||", "&&", "|", "?", ":")):
                m2 = re.match(r"([ \t]*\n[^\n]*)", rest)
                if m2:
                    val = val + " " + first_stmt(m2.group(1).strip())
                    rest = rest[m2.end() :]
                    continue
            break
    return val.strip()


def is_acting_tap(text):
    """Whether a TapHandler's text has a non-empty onTapped or onSingleTapped handler."""
    for h in ("onTapped", "onSingleTapped"):
        b = qk.binding(text, h)
        if b is not None:
            raw = b.strip()
            body = raw if raw.startswith("{") else first_stmt(raw)
            if body and not EMPTY_BODY.match(body):
                return True
    return False


def parse_buttons(text):
    """Accepted button set for a TapHandler: frozenset of Qt button names,
    empty frozenset for Qt.NoButton, or None for AllButtons / dynamic masks."""
    b = read_binding(text, "acceptedButtons")
    if b is None:
        return frozenset({"LeftButton"})
    if re.fullmatch(r"Qt\.\w+Button(?:\s*\|\s*Qt\.\w+Button)*", b):
        btns = set(re.findall(r"Qt\.(\w+Button)", b))
        if "AllButtons" in btns or "MouseButtonMask" in btns:
            return None
        btns.discard("NoButton")
        return frozenset(btns)
    return None


def buttons_overlap(b1, b2):
    """Whether two parsed acceptedButtons sets share at least one button."""
    if b1 == frozenset() or b2 == frozenset():
        return False
    if b1 is None or b2 is None:
        return True
    return bool(b1 & b2)


def is_default_policy(text):
    """Whether a TapHandler keeps (or may keep) the default DragThreshold policy."""
    gp = read_binding(text, "gesturePolicy")
    if gp is None:
        return True
    m = re.fullmatch(r"(?:[A-Z]\w*\.)*TapHandler\.(\w+)|(\w+)", gp)
    if m:
        name = m.group(1) or m.group(2)
        if name in NON_DEFAULT_POLICIES:
            return False
    return True


def strip_outer_parens(s):
    """Strip balanced outer parentheses around the entire expression `s`."""
    s = s.strip()
    while s.startswith("(") and s.endswith(")"):
        depth, ok, i, n = 0, True, 0, len(s)
        while i < n:
            c = s[i]
            if c in "\"'`":
                i = qk.skip_string(s, i)
                continue
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
                if depth == 0 and i < n - 1:
                    ok = False
                    break
            i += 1
        if ok and depth == 0:
            s = s[1:-1].strip()
        else:
            break
    return s


def split_top(s, op):
    """Split `s` on top-level occurrences of `op` outside parens/brackets/strings."""
    if op not in s:
        return [s]
    parts, start, depth, i, n = [], 0, 0, 0, len(s)
    olen = len(op)
    while i < n:
        c = s[i]
        if c in "\"'`":
            i = qk.skip_string(s, i)
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth = max(0, depth - 1)
        elif depth == 0 and s.startswith(op, i):
            parts.append(s[start:i].strip())
            i += olen
            start = i
            continue
        i += 1
    parts.append(s[start:].strip())
    return parts


def is_conditional(s):
    """Whether `s` is a top-level `a ? b : c`: it binds weaker than && and ||, so
    neither may split it. (`?.` and `??` are no conditional.)"""
    return len(split_top(re.sub(r"\?\?|\?\.(?!\d)", "  ", s), "?")) > 1


def simplify_bool(expr):
    """Fold literal true/false through !, &&, and || while preserving precedence."""
    s = strip_outer_parens(expr)
    if not s or s in ("true", "false"):
        return s
    if is_conditional(s):
        return f"({s})"  # (one operand, whatever it's joined with)
    if "||" in s:
        ors = split_top(s, "||")
        if len(ors) > 1:
            kept = []
            for p in ors:
                sp = simplify_bool(p)
                if sp == "true":
                    return "true"
                if sp != "false":
                    kept.append(sp)
            if not kept:
                return "false"
            return kept[0] if len(kept) == 1 else " || ".join(kept)
    if "&&" in s:
        ands = split_top(s, "&&")
        if len(ands) > 1:
            kept = []
            for p in ands:
                sp = simplify_bool(p)
                if sp == "false":
                    return "false"
                if sp != "true":
                    if "||" in sp and len(split_top(sp, "||")) > 1:
                        sp = f"({sp})"
                    kept.append(sp)
            if not kept:
                return "true"
            return kept[0] if len(kept) == 1 else " && ".join(kept)
    if s.startswith("!") and not s.startswith("!="):
        inner = simplify_bool(s[1:])
        if inner == "true":
            return "false"
        if inner == "false":
            return "true"
        if ("||" in inner and len(split_top(inner, "||")) > 1) or (
            "&&" in inner and len(split_top(inner, "&&")) > 1
        ) or " " in inner:
            return f"!({inner})"
        return "!" + inner
    return s


def norm_atom(s):
    s = strip_outer_parens(s)
    s = re.sub(r"\s*\.\s*", ".", s)
    return re.sub(r"\s+", " ", s)


def literal_value(s):
    """A literal by its value, not its spelling: 'a' is "a", 1.0 is 1."""
    if s[0] in "\"'":
        return '"' + s[1:-1] + '"'
    try:
        return repr(float(s))
    except ValueError:
        return s


def extract_facts(exprs):
    """Extract atomic truthiness / equality / numeric facts from required-true
    expressions. Returns None on direct contradiction (constant false)."""
    facts, queue = [], []
    for e in exprs:
        if e is None:
            continue
        se = simplify_bool(e)
        if se == "false":
            return None
        if se != "true":
            queue.append(se)
    while queue:
        cur = strip_outer_parens(queue.pop())
        if not cur or cur == "true":
            continue
        if cur == "false":
            return None
        # `a || b && c` and `a ? b : c` hold without `c`: neither says anything for sure.
        if len(split_top(cur, "||")) > 1 or is_conditional(cur):
            continue
        ands = split_top(cur, "&&")
        if len(ands) > 1:
            queue.extend(ands)
            continue
        # De Morgan: !(a || b) => !a && !b
        if cur.startswith("!") and not cur.startswith("!="):
            inner = cur[1:].strip()
            if inner.startswith("(") and inner.endswith(")") and strip_outer_parens(inner) != inner:
                ors = split_top(strip_outer_parens(inner), "||")
                if len(ors) > 1:
                    for p in ors:
                        queue.append(f"!({p})")
                    continue
        if cur.startswith("!!") and not cur.startswith("!!="):
            atom = norm_atom(cur[2:])
            if atom == "false":
                return None
            if atom != "true":
                facts.append(("truthy", atom))
            continue
        if cur.startswith("!") and not cur.startswith("!="):
            atom = norm_atom(cur[1:])
            if atom == "true":
                return None
            if atom != "false":
                facts.append(("falsy", atom))
            continue
        m = CMP_RE.match(cur)
        if m:
            lhs, op, rhs = norm_atom(m.group(1)), m.group(2), norm_atom(m.group(3))
            if LITERAL_RE.match(lhs) and not LITERAL_RE.match(rhs):
                lhs, op, rhs = rhs, FLIP_OP[op], lhs
            if LITERAL_RE.match(rhs):
                if op in ("===", "=="):
                    # (A loose == holds for values of other types too: it says less.)
                    if op == "===" or rhs[0] in "\"'":
                        facts.append(("eq", lhs, literal_value(rhs)))
                    if rhs == "true":
                        facts.append(("truthy", lhs))
                    elif rhs in ("null", "undefined") or (op == "===" and rhs in ("false", '""', "''", "0")):
                        facts.append(("falsy", lhs))
                elif op in ("!==", "!="):
                    # (Not truthy: `x !== false` holds for null and 0 too.)
                    facts.append(("neq", lhs, literal_value(rhs)))
                else:
                    try:
                        num = float(rhs)
                    except ValueError:
                        continue
                    facts.append(("cmp", lhs, op, num))
                    if op == ">" and num >= 0:
                        facts.append(("truthy", lhs))
                continue
        facts.append(("truthy", norm_atom(cur)))
    return facts


def conditions_exclude(outer_exprs, inner_exprs):
    """Whether `outer_exprs` and `inner_exprs` cannot both be true at once."""
    facts = extract_facts([e for e in outer_exprs + inner_exprs if e is not None])
    if facts is None:
        return True
    truthy, falsy, eqs, neqs, cmps = set(), set(), {}, {}, {}
    for f in facts:
        kind = f[0]
        if kind == "truthy":
            truthy.add(f[1])
        elif kind == "falsy":
            falsy.add(f[1])
        elif kind == "eq":
            eqs.setdefault(f[1], set()).add(f[2])
        elif kind == "neq":
            neqs.setdefault(f[1], set()).add(f[2])
        elif kind == "cmp":
            cmps.setdefault(f[1], []).append((f[2], f[3]))
    if truthy & falsy:
        return True
    for k, vals in eqs.items():
        if len(vals) > 1 or (vals & neqs.get(k, set())):
            return True
    for k, bounds in cmps.items():
        for v in eqs.get(k, set()):
            try:
                fv = float(v)
            except ValueError:
                continue
            for op, b in bounds:
                if (
                    (op == ">" and not (fv > b))
                    or (op == ">=" and not (fv >= b))
                    or (op == "<" and not (fv < b))
                    or (op == "<=" and not (fv <= b))
                ):
                    return True
        lo, lo_inc = float("-inf"), False
        hi, hi_inc = float("inf"), False
        for op, b in bounds:
            if op == ">":
                if b > lo or (b == lo and lo_inc):
                    lo, lo_inc = b, False
            elif op == ">=":
                if b > lo:
                    lo, lo_inc = b, True
            elif op == "<":
                if b < hi or (b == hi and hi_inc):
                    hi, hi_inc = b, False
            elif op == "<=":
                if b < hi:
                    hi, hi_inc = b, True
        if lo > hi or (lo == hi and not (lo_inc and hi_inc)):
            return True
    return False


def obj_id(o):
    m = ID_DECL.search(o["text"])
    return m.group(1) if m else None


def canonical_id(objs, idx):
    oid = obj_id(objs[idx])
    return oid if oid else f"@obj{idx}"


def qualify_refs(expr, parent_id, scoped_props=None):
    """Rewrite `parent.<x>` and unqualified declared properties in lexical scope."""
    if not expr:
        return expr
    out = expr
    if parent_id and "parent." in out:
        out = re.sub(r"(?<![.\w])parent\.", f"{parent_id}.", out)
    if scoped_props:
        for prop, owner_id in scoped_props.items():
            if prop in out:
                out = re.sub(
                    r"(?<![.\w\"'`])" + re.escape(prop) + r"\b(?!\s*[:'\"`])",
                    f"{owner_id}.{prop}",
                    out,
                )
    return out


def subst_bools(expr, rid, known_bools):
    """Substitute known constant boolean properties of a component root in `expr`."""
    if not expr or not known_bools:
        return expr
    out = expr
    for name, val in known_bools.items():
        if val is None or name not in out:
            continue
        lit = "true" if val else "false"
        if rid and f"{rid}.{name}" in out:
            out = re.sub(r"(?<![.\w@])" + re.escape(rid) + r"\." + re.escape(name) + r"\b(?!\s*\.)", lit, out)
        if name in out:
            out = re.sub(r"(?<![.\w\"'`])" + re.escape(name) + r"\b(?!\s*[.:'\"`])", lit, out)
    return out


def site_exemption(src, o):
    """Single-site `// nested-tap: <why>` on `o`'s own line, the comment-only
    line immediately above it, or among the comments of its own body. Returns None if absent,
    '' if missing a reason, or the reason text."""
    line_start = src.rfind("\n", 0, o["start"]) + 1
    line_end = src.find("\n", o["start"])
    near = src[line_start : line_end if line_end >= 0 else len(src)]
    prev_start = src.rfind("\n", 0, max(0, line_start - 1)) + 1
    prev = src[prev_start : max(prev_start, line_start - 1)]
    if prev.strip().startswith("//"):
        near = prev + "\n" + near
    m = EXEMPT.search(near) or EXEMPT.search(o["comments"])
    if not m:
        return None
    reason = m.group(1).strip()
    return reason if len(reason) >= 3 else ""


class Analyzer:
    """Tree-based nested TapHandler analyzer over a qml_keyboard.Tree."""

    def __init__(self, tree):
        self.tree = tree
        self.idx_map = {p: {id(o): i for i, o in enumerate(objs)} for p, (_src, objs) in tree.files.items()}
        self._overlay = {}
        self._direct = {}
        self._bool_defs = {}
        self._comp_taps = {}
        self._comp_root_taps = {}
        self._outer_taps = {}
        self._mutated = {}
        self._item_conds = {}
        self._scope_props = {}
        self._comp_by_id = {}
        self._file_loaders = {}
        self._ids = {}

    def scope_props(self, path, objs, idx):
        """Declared property names visible in objs[idx]'s lexical chain -> owner canonical_id."""
        k = (path, idx)
        if k in self._scope_props:
            return self._scope_props[k]
        o = objs[idx]
        parent = o["parent"]
        props = dict(self.scope_props(path, objs, parent)) if parent is not None else {}
        if "property" in o["text"]:
            cid = canonical_id(objs, idx)
            for name in ANY_PROP.findall(o["text"]):
                props[name] = cid
        self._scope_props[k] = props
        return props

    def comp_by_id(self, path):
        if path not in self._comp_by_id:
            _, objs = self.tree.files[path]
            by_id = {}
            for i, o in enumerate(objs):
                if o["type"] == "Component":
                    cid = obj_id(o)
                    if cid:
                        by_id[cid] = i
            self._comp_by_id[path] = by_id
        return self._comp_by_id[path]

    def component_loaders(self, path, comp_idx):
        """Objects in `path` that instantiate Component `comp_idx` via
        `delegate:` or `sourceComponent:` (including ternaries), excluding
        uses inside the Component itself and any Component used with
        createObject."""
        if path not in self._file_loaders:
            _, objs = self.tree.files[path]
            by_id = self.comp_by_id(path)
            loaders_by_comp = {}
            if by_id:
                for idx, u in enumerate(objs):
                    text = u["text"]
                    if "delegate" not in text and "sourceComponent" not in text:
                        continue
                    refs = set()
                    for prop in ("delegate", "sourceComponent"):
                        v = read_binding(text, prop)
                        if v is not None:
                            for cname in re.findall(r"\b\w+\b", v):
                                if cname in by_id:
                                    refs.add(by_id[cname])
                    for cidx in refs:
                        cur = u["parent"]
                        while cur is not None and cur != cidx:
                            cur = objs[cur]["parent"]
                        if cur is None:
                            loaders_by_comp.setdefault(cidx, []).append(idx)
                code = self.tree.code(path) if loaders_by_comp else ""
                for cidx in list(loaders_by_comp):
                    name = obj_id(objs[cidx])
                    if re.search(r"\b" + re.escape(name) + r"\s*\.\s*createObject\b", code):
                        del loaders_by_comp[cidx]
            self._file_loaders[path] = loaders_by_comp
        return self._file_loaders[path].get(comp_idx)

    def is_overlay(self, path, o):
        k = (path, id(o))
        if k not in self._overlay:
            base, _ = self.tree.base(path, o)
            self._overlay[k] = base.rsplit(".", 1)[-1] in OVERLAYS
        return self._overlay[k]

    def is_mutated(self, path, oid, prop):
        if not oid:
            return False
        k = (path, oid, prop)
        if k not in self._mutated:
            src = self.tree.files[path][0]
            if f"{oid}.{prop}" not in src:
                self._mutated[k] = False
            else:
                code = self.tree.code(path)
                self._mutated[k] = bool(
                    re.search(r"\b" + re.escape(oid) + r"\." + re.escape(prop) + r"\s*=(?!=)", code)
                )
        return self._mutated[k]

    def item_conds(self, path, objs, idx):
        """Return (conds, permanently_off) for an item's own visible/enabled."""
        k = (path, idx)
        if k in self._item_conds:
            return self._item_conds[k]
        o = objs[idx]
        if o["type"] == "Repeater" or ("visible" not in o["text"] and "enabled" not in o["text"]):
            self._item_conds[k] = ([], False)
            return [], False
        oid = obj_id(o)
        pid = canonical_id(objs, o["parent"]) if o["parent"] is not None else None
        sprops = None
        conds = []
        for prop in ("visible", "enabled"):
            v = read_binding(o["text"], prop)
            if v is None:
                continue
            if sprops is None:
                sprops = self.scope_props(path, objs, idx)
            if self.is_mutated(path, oid, prop):
                continue
            v = qualify_refs(v, pid, sprops)
            sv = simplify_bool(v)
            if sv == "false":
                self._item_conds[k] = ([], True)
                return [], True
            if sv != "true":
                conds.append(sv)
        self._item_conds[k] = (conds, False)
        return conds, False

    def direct_taps(self, path, objs, obj_idx):
        """Acting TapHandler children attached directly to objs[obj_idx]."""
        k = (path, obj_idx)
        if k in self._direct:
            return self._direct[k]
        parent_obj = objs[obj_idx]
        out = []
        cid = None
        for ch in parent_obj["children"]:
            h = objs[ch]
            if h["inline"]:
                continue
            base, text = self.tree.base(path, h)
            if base != "TapHandler" or not is_acting_tap(text):
                continue
            en = read_binding(text, "enabled")
            if en is not None and self.is_mutated(path, obj_id(h), "enabled"):
                en = None
            if en is not None:
                if cid is None:
                    cid = canonical_id(objs, obj_idx)
                en = qualify_refs(en, cid, self.scope_props(path, objs, ch))
                sen = simplify_bool(en)
                if sen == "false":
                    continue
                en = None if sen == "true" else sen
            out.append((ch, h, is_default_policy(text), parse_buttons(text), en))
        self._direct[k] = out
        return out

    def for_instance(self, path, objs, idx, dpath, droot, conds):
        """`conds` of the component `droot` (in `dpath`) as conditions of its
        instance objs[idx] in `path`: the component's root is the instance,
        and its other objects are the instance's own, so an id both files use
        (`root`) isn't taken for the same object."""
        if not conds:
            return []
        _, dobjs = self.tree.files[dpath]
        rid = canonical_id(dobjs, self.idx_map[dpath][id(droot)])
        cid = canonical_id(objs, idx)
        if dpath not in self._ids:
            self._ids[dpath] = {obj_id(o) for o in dobjs} - {None}
        ids = self._ids[dpath]

        def rename(m):
            t = m.group(1)
            if t == rid:
                return cid
            return f"@{cid.lstrip('@')}_{t.lstrip('@')}" if t.startswith("@") or t in ids else t

        return [re.sub(r"(?<![.\w@])(@?\w+)(?=\.)", rename, c) for c in conds]

    def comp_bool_defaults(self, cpath, root_obj):
        """Unmutated literal `property bool name: true|false` defaults on `root_obj`."""
        k = (cpath, id(root_obj))
        if k in self._bool_defs:
            return self._bool_defs[k]
        matches = list(BOOL_PROP.finditer(root_obj["text"]))
        if not matches:
            self._bool_defs[k] = {}
            return {}
        src = self.tree.files[cpath][0]
        body = qk.strip_comments(src[root_obj["start"] : root_obj["end"] + 1], strings=False)
        defaults = {}
        for m in matches:
            name, val = m.group(1), m.group(2) == "true"
            if re.search(r"(?<![.\w])(?:\w+\.)?" + re.escape(name) + r"\s*(?:=(?!=)|\+=|-=)", body):
                continue
            defaults[name] = val
        self._bool_defs[k] = defaults
        return defaults

    def inst_bool_overrides(self, insts, prop_names):
        """What `insts` (the component's instance; for a base component, the
        derived roots and then the instance) set the properties to: the
        outermost wins; None when it isn't a constant."""
        res = {}
        for inst in insts:
            for name in prop_names:
                v = read_binding(inst["text"], name)
                if v is not None:
                    res[name] = {"true": True, "false": False}.get(simplify_bool(v))
        return res

    def comp_root_taps(self, cpath, root_obj, insts, seen=frozenset()):
        """Acting TapHandlers directly on `root_obj` (or its base component's root),
        with `insts`' literal boolean property overrides applied."""
        if self.is_overlay(cpath, root_obj):
            return []
        key = (cpath, id(root_obj))
        if key in seen:
            return []
        _, objs = self.tree.files[cpath]
        ridx = self.idx_map[cpath][id(root_obj)]
        direct = self.direct_taps(cpath, objs, ridx)
        d = self.tree.definition(cpath, root_obj["type"])
        has_base = bool(d and d[1] is not root_obj and not self.is_overlay(d[0], d[1]))
        if not direct and not has_base:
            return []
        need_bools = any(en is not None for _ch, _h, _def, _btns, en in direct) or has_base
        defaults = self.comp_bool_defaults(cpath, root_obj) if need_bools else {}
        overrides = self.inst_bool_overrides(insts, defaults.keys())
        ckey = (cpath, id(root_obj), tuple(map(id, insts)) if has_base else tuple(sorted(overrides.items())))
        if ckey in self._comp_root_taps:
            return self._comp_root_taps[ckey]
        seen = seen | {key}
        known = dict(defaults)
        known.update(overrides)
        rcid = canonical_id(objs, ridx)
        results = []
        for _ch, h, is_def, btns, en in direct:
            hconds = []
            if en is not None:
                sen = simplify_bool(subst_bools(en, rcid, known))
                if sen == "false":
                    continue
                if sen != "true":
                    hconds.append(sen)
            results.append((cpath, h, is_def, btns, hconds))
        if has_base:
            for tp, th, tdef, tbtns, tconds in self.comp_root_taps(d[0], d[1], (root_obj, *insts), seen):
                sub_t = []
                dead = False
                for c in self.for_instance(cpath, objs, ridx, d[0], d[1], tconds):
                    sc = simplify_bool(subst_bools(c, rcid, known))
                    if sc == "false":
                        dead = True
                        break
                    if sc != "true":
                        sub_t.append(sc)
                if not dead:
                    results.append((tp, th, tdef, tbtns, sub_t))
        self._comp_root_taps[ckey] = results
        return results

    def comp_taps(self, cpath, root_obj, insts, seen=frozenset()):
        """Acting TapHandlers inside component `root_obj` (root and non-overlay
        descendants), with `insts`' literal boolean property overrides applied.
        Returns [(tap_path, tap_obj, is_default, btns, conds, is_root_tap)]."""
        if self.is_overlay(cpath, root_obj):
            return []
        key = (cpath, id(root_obj))
        if key in seen:
            return []
        defaults = self.comp_bool_defaults(cpath, root_obj)
        overrides = self.inst_bool_overrides(insts, defaults.keys())
        d = self.tree.definition(cpath, root_obj["type"])
        has_base = bool(d and d[1] is not root_obj and not self.is_overlay(d[0], d[1]))
        ckey = (cpath, id(root_obj), tuple(map(id, insts)) if has_base else tuple(sorted(overrides.items())))
        if ckey in self._comp_taps:
            return self._comp_taps[ckey]
        seen = seen | {key}
        _, objs = self.tree.files[cpath]
        ridx = self.idx_map[cpath][id(root_obj)]
        known = dict(defaults)
        known.update(overrides)
        rcid = canonical_id(objs, ridx)
        by_id = self.comp_by_id(cpath)
        results = []

        def walk(idx, depth, conds, comps=frozenset()):
            o = objs[idx]
            if depth > 0:
                if o["inline"] or self.is_overlay(cpath, o) or o["type"] == "Component":
                    return
                oconds, off = self.item_conds(cpath, objs, idx)
                if off:
                    return
                sub_conds = []
                for c in oconds:
                    sc = simplify_bool(subst_bools(c, rcid, known))
                    if sc == "false":
                        return
                    if sc != "true":
                        sub_conds.append(sc)
                conds = conds + sub_conds
            for _ch, h, is_def, btns, en in self.direct_taps(cpath, objs, idx):
                hconds = list(conds)
                if en is not None:
                    sen = simplify_bool(subst_bools(en, rcid, known))
                    if sen == "false":
                        continue
                    if sen != "true":
                        hconds.append(sen)
                results.append((cpath, h, is_def, btns, hconds, depth == 0))
            # Follow delegate / sourceComponent bindings pointing to a Component in this file.
            for prop in ("delegate", "sourceComponent"):
                v = read_binding(o["text"], prop)
                if v is not None:
                    for cname in re.findall(r"\b\w+\b", v):
                        cidx = by_id.get(cname)
                        if cidx is not None and cidx not in comps:
                            comp_obj = objs[cidx]
                            if root_obj["start"] < comp_obj["start"] and comp_obj["end"] < root_obj["end"]:
                                for cch in comp_obj["children"]:
                                    walk(cch, depth + 1, conds, comps | {cidx})
            if depth > 0:
                d = self.tree.definition(cpath, o["type"])
                if d and d[1] is not o and not self.is_overlay(d[0], d[1]):
                    for tp, th, tdef, tbtns, tconds, _ in self.comp_taps(d[0], d[1], (o,), seen):
                        sub_t = []
                        dead = False
                        for c in self.for_instance(cpath, objs, idx, d[0], d[1], tconds):
                            sc = simplify_bool(subst_bools(c, rcid, known))
                            if sc == "false":
                                dead = True
                                break
                            if sc != "true":
                                sub_t.append(sc)
                        if not dead:
                            results.append((tp, th, tdef, tbtns, conds + sub_t, False))
            for ch in o["children"]:
                cbase, _ = self.tree.base(cpath, objs[ch])
                if cbase != "TapHandler":
                    walk(ch, depth + 1, conds, comps)

        walk(ridx, 0, [])
        if has_base:
            for tp, th, tdef, tbtns, tconds, is_r in self.comp_taps(d[0], d[1], (root_obj, *insts), seen):
                results.append((tp, th, tdef, tbtns, self.for_instance(cpath, objs, ridx, d[0], d[1], tconds), is_r))
        self._comp_taps[ckey] = results
        return results

    def outer_taps_of(self, path, objs, idx):
        """Acting TapHandlers directly on objs[idx] or its component root."""
        k = (path, idx)
        if k in self._outer_taps:
            return self._outer_taps[k]
        o = objs[idx]
        if self.is_overlay(path, o):
            self._outer_taps[k] = []
            return []
        res = []
        for _ch, h, _def, btns, en in self.direct_taps(path, objs, idx):
            res.append((path, h, btns, [en] if en is not None else []))
        d = self.tree.definition(path, o["type"])
        if d and d[1] is not o and not self.is_overlay(d[0], d[1]):
            for tp, th, _tdef, tbtns, tconds in self.comp_root_taps(d[0], d[1], (o,)):
                res.append((tp, th, tbtns, self.for_instance(path, objs, idx, d[0], d[1], tconds)))
        self._outer_taps[k] = res
        return res

    def ancestor_outers(self, path, objs, start_idx):
        """Visual ancestors of objs[start_idx] that carry at least one acting
        TapHandler, nearest first: [(anc_idx, outer_taps, path_conds_below_anc)].
        None of those inside an item that is never shown or enabled."""
        if objs[start_idx]["inline"]:
            return []

        def walk_up(anc, conds, seen):
            """The outers from `anc` up; None when no click gets there."""
            found = []
            while anc is not None:
                a = objs[anc]
                if self.is_overlay(path, a):
                    return found
                if a["type"] == "Component":
                    uses = self.component_loaders(path, anc) if (path, anc) not in seen else None
                    if not uses:
                        return found
                    ups = [walk_up(u, list(conds), (*seen, (path, anc))) for u in uses]
                    live = [u for u in ups if u is not None]
                    return found + [x for u in live for x in u] if live else None
                otaps = self.outer_taps_of(path, objs, anc)
                if otaps:
                    found.append((anc, otaps, list(conds)))
                if a["inline"]:
                    return found
                aconds, off = self.item_conds(path, objs, anc)
                if off:
                    return None
                conds = conds + aconds
                anc = a["parent"]
            return found

        return walk_up(objs[start_idx]["parent"], [], ()) or []

    def inner_default_taps_of(self, path, objs, idx):
        """Default-policy acting TapHandlers on objs[idx] (direct or from its component)."""
        o = objs[idx]
        if self.is_overlay(path, o):
            return []
        oconds, off = self.item_conds(path, objs, idx)
        if off:
            return []
        res = []
        for _ch, h, is_def, btns, en in self.direct_taps(path, objs, idx):
            if is_def:
                res.append(("direct", path, h, btns, oconds + ([en] if en is not None else [])))
        d = self.tree.definition(path, o["type"])
        if d and d[1] is not o and not self.is_overlay(d[0], d[1]):
            for tp, th, is_def, tbtns, tconds, _is_r in self.comp_taps(d[0], d[1], (o,)):
                if is_def:
                    res.append(("comp", tp, th, tbtns, oconds + self.for_instance(path, objs, idx, d[0], d[1], tconds)))
        return res

    def run(self):
        out = []
        for p, (src, objs) in sorted(self.tree.files.items()):
            if not any(self.outer_taps_of(p, objs, i) for i in range(len(objs))):
                continue
            reported_comp = set()
            for idx, o in enumerate(objs):
                base, _ = self.tree.base(p, o)
                if base == "TapHandler" or o["inline"] or self.is_overlay(p, o):
                    continue
                ancestors = self.ancestor_outers(p, objs, idx)
                if not ancestors:
                    continue
                inners = self.inner_default_taps_of(p, objs, idx)
                if not inners:
                    continue
                for kind, ip, ih, ibtns, iconds in inners:
                    matched = None
                    for anc, otaps, below_conds in ancestors:
                        all_inner = iconds + below_conds
                        for op, oh, obtns, oconds in otaps:
                            if not buttons_overlap(obtns, ibtns):
                                continue
                            if conditions_exclude(oconds, all_inner):
                                continue
                            matched = (anc, op, oh)
                            break
                        if matched:
                            break
                    if not matched:
                        continue
                    anc, op, oh = matched
                    if kind == "comp":
                        if (anc, idx) in reported_comp:
                            continue
                        reported_comp.add((anc, idx))
                        site_obj = o
                    else:
                        site_obj = ih
                    iline = qk.line_of(src, site_obj["start"])
                    exempt = site_exemption(src, site_obj)
                    if exempt is not None:
                        if exempt == "":
                            out.append((p, iline, "exemption", "a `// nested-tap:` exemption without a reason"))
                        continue
                    a = objs[anc]
                    aline = qk.line_of(src, a["start"])
                    oh_loc = (
                        f"line {qk.line_of(src, oh['start'])}"
                        if op == p
                        else f"{os.path.basename(op)}:{qk.line_of(self.tree.files[op][0], oh['start'])}"
                    )
                    if kind == "direct":
                        detail = (
                            f"{o['type']}'s {ih['type']} (default gesturePolicy) inside {a['type']} "
                            f"(line {aline}, TapHandler at {oh_loc})"
                        )
                    else:
                        ih_loc = f"{os.path.basename(ip)}:{qk.line_of(self.tree.files[ip][0], ih['start'])}"
                        detail = (
                            f"{o['type']} (TapHandler at {ih_loc}, default gesturePolicy) inside {a['type']} "
                            f"(line {aline}, TapHandler at {oh_loc})"
                        )
                    out.append((p, iline, "nested-tap", detail))
        return sorted(out)


def findings(tree):
    """[(path, line, kind, detail)]: one per nested default-policy TapHandler
    (or component instance) that can fire with an ancestor TapHandler."""
    return Analyzer(tree).run()


def lost_taps(tree):
    """[(path, line, detail)]: the acting left-click TapHandlers with an
    exclusive policy that sit on a Text itself."""
    out = []
    for path, (src, objs) in tree.files.items():
        for o in objs:
            if o["parent"] is None:
                continue
            base, text = tree.base(path, o)
            if base != "TapHandler" or is_default_policy(text) or not is_acting_tap(text):
                continue
            if not buttons_overlap(parse_buttons(text), frozenset({"LeftButton"})):
                continue
            on = objs[o["parent"]]
            if tree.base(path, on)[0].rsplit(".", 1)[-1] in ("Text", "Label"):
                out.append((path, qk.line_of(src, o["start"]), f"{on['type']}'s own {o['type']} loses its click"))
    return sorted(out)


def compare(current, baseline):
    """(failures, notices): a line per file above its baseline count (those
    fail), and one per file below it (the baseline can drop; those pass)."""
    over, under = [], []
    for path in sorted(set(current) | set(baseline)):
        now, was = current.get(path, 0), baseline.get(path, 0)
        if now > was:
            over.append(f"{path}: {now} nested TapHandlers, the baseline allows {was}")
        elif now < was:
            under.append(f"{path}: {now} nested TapHandlers, the baseline can drop to {now} (it has {was})")
    return "\n".join(over), "\n".join(under)


def main(argv=None, tree=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--report", action="store_true", help="list every finding and the count by file")
    ap.add_argument("--update", action="store_true", help="write the baseline from the tree")
    args = ap.parse_args(argv)
    tree = qk.load_tree() if tree is None else tree
    found, lost = findings(tree), lost_taps(tree)
    bad_exempt = [f for f in found if f[2] == "exemption"]
    nested = [f for f in found if f[2] != "exemption"]
    current = qk.counts(nested)
    if args.report:
        for path, line, _kind, detail in found:
            print(f"{path}:{line}: {detail}")
        for path, line, detail in lost:
            print(f"{path}:{line}: {detail}")
        for path, n in sorted(current.items(), key=lambda x: -x[1]):
            print(f"{n:5d} {path}")
        print(f"{len(found)} in {len(current)} files")
        return 0
    if args.update:
        if bad_exempt:
            for path, line, _kind, detail in bad_exempt:
                print(f"{path}:{line}: {detail}")
            return 1
        with open(BASELINE, "w", encoding="utf-8") as f:
            json.dump(current, f, indent=1)
            f.write("\n")
        print(f"qml_nested_taps: baseline written, {len(nested)} in {len(current)} files")
        return 0
    with open(BASELINE, encoding="utf-8") as f:
        baseline = json.load(f)
    over, under = compare(current, baseline)
    if under:
        print(under)
        print(
            "qml_nested_taps: notice: the baseline can drop for these files "
            "(tools/lint/qml_nested_taps.py --update)"
        )
    if bad_exempt:
        for path, line, _kind, detail in bad_exempt:
            print(f"{path}:{line}: {detail}")
    if over:
        print(over)
        print(
            "qml_nested_taps: nested TapHandlers act twice on one click; set "
            "gesturePolicy: TapHandler.ReleaseWithinBounds on the inner handler, "
            "or mark an intentional place `// nested-tap: <why>` (TASK-1217)"
        )
    for path, line, detail in lost:
        print(f"{path}:{line}: {detail}")
    if lost:
        print(
            "qml_nested_taps: over a list or a MouseArea these never fire; put the "
            "TapHandler on an Item over the words: Item { anchors.fill: parent; TapHandler { … } }"
        )
    if over or bad_exempt or lost:
        return 1
    print(f"qml_nested_taps: {len(nested)} nested TapHandlers, none above the baseline")
    return 0


if __name__ == "__main__":
    sys.exit(main())
