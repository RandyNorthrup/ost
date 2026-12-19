#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""The test harness's modes, one file each (TASK-0866).

The --*-test runs' timers, connections and loaders used to share one file,
desktop/qml/HarnessTimers.qml (22,973 lines, 521 blocks, about 97 commits a
week), and every new mode added its block at the same spot: after
CHANGELOG.md it was the biggest source of merge conflicts. Now each mode's
blocks live in desktop/qml/HarnessMode_<flag>.qml (--edit-test:
HarnessMode_edit_test.qml), which says on its third line which launch flags
it runs for:

    // harness-flags: --edit-test --edit-test-again
    // harness-flags: always          (made in every harness run)

HarnessTimers.qml keeps the harness's shared state and helpers, and the
blocks the modes share (one whose id another block or the helpers use, or
one with no flag of its own). It makes a mode file, in its own context, when
the run has one of its flags; HarnessModes.qml lists them (generated).

Usage:
  tools/harness/harness_modes.py split    move every block HarnessTimers.qml
      doesn't need to keep into its mode's file (a new file, or the end of
      the mode's existing one), then write HarnessModes.qml. Run it after
      rebasing a change that added a block to HarnessTimers.qml.
  tools/harness/harness_modes.py write    write HarnessModes.qml from the
      mode files' harness-flags lines
  tools/harness/harness_modes.py resolve  in a rebase or merge that stops on
      a conflict in HarnessTimers.qml between a change made before the split
      and the split one: brings that change's blocks over (new ones into
      their mode files, changed or removed ones where they live now) and
      merges its other lines with git merge-file, leaving markers only for a
      real clash; then `git add desktop/qml` and carry on
  tools/harness/harness_modes.py port BASE MINE    the same, from two files:
      HarnessTimers.qml before and after a change made before the split
  tools/harness/harness_modes.py check    (CI, lint.sh qml) fail if
      HarnessTimers.qml holds a block that belongs in a mode file, a mode
      file's harness-flags line is missing or names no flag its blocks run
      for, or HarnessModes.qml isn't what `write` makes

A block runs for a flag ("is gated") when its `running:` starts with a test
for it: Qt.application.arguments.indexOf("--flag") >= 0, or
.some(a => a.startsWith("--flag")) (or `a === "--flag"`), or a property of
its own read from that flag with .find(a => a.startsWith("--flag")),
tested with .length > 0 or !== "", and it has no other handler that could
run without it (Component.onCompleted, on...Changed). Anything else runs in
every harness run, as before the split: its file is "always".
"""

import argparse
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
QML = os.path.join(ROOT, "desktop", "qml")
TIMERS = "HarnessTimers.qml"
MODES = "HarnessModes.qml"
PREFIX = "HarnessMode_"
LIST_START = "    property list<QtObject> timers: ["
LIST_END = "    ]"
FLAG = re.compile(r'"(--[a-z0-9][a-z0-9-]*)')
# Flags that pick a variant of many modes, not a mode of their own.
MODIFIERS = {"--shots", "--open-chat"}
FLAGS_LINE = re.compile(r"^// harness-flags: (.*)$")
# The JavaScript modules HarnessTimers.qml imported before the split, by the
# name blocks use them by: a block from a change made before the split can
# still need one that no harness file imports any more (the split dropped the
# ones HarnessTimers.qml itself stopped using).
KNOWN_JS_MODULES = {
    "CalPlace": 'import "calendar_place.mjs" as CalPlace',
    "SignInNav": 'import "sign_in_nav.mjs" as SignInNav',
    "SignInSso": 'import "sign_in_sso.mjs" as SignInSso',
    "OverlapCheck": 'import "overlap_check.mjs" as OverlapCheck',
    "WebAuth": 'import "web_auth.mjs" as WebAuth',
}
# The C++ types com.ost.desktop registers (tools/lint/backend_qmltypes.py).
OST_TYPES = {
    "AppHostBackend", "Backend", "Backends", "CalendarBackend", "CallBackend", "CameraFeed", "ChatBackend",
    "ClipFrames", "ClipMask", "FilesBackend", "KeyTyper", "RichText", "SettingsBackend", "VideoFrame", "WebSso",
    "WindowTool",
}  # fmt: skip
# Under "// harness-flags: always", why the file must be made in every
# harness run (TASK-0889): "// always: <why>", continued on "//   " lines.
ALWAYS_WHY = re.compile(r"(?m)^// always: .*\n(?://   .*\n)*")

MODE_HEAD = """// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: {flags}
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

{imports}
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {{
    property list<QtObject> timers: [
"""
MODE_TAIL = """    ]
}
"""


class Problem(Exception):
    pass


def strip_code(text):
    """text without comments and string contents (for finding names used),
    but with a template literal's ${...} expressions kept: they're code."""
    out, i, n = [], 0, len(text)
    # One entry per ${...} we're inside: its own { } depth. A template's
    # literal text is skipped where it's read (`tpl`).
    interp = []

    def tpl(i):
        """From inside a template literal's text to just past its closing
        backtick, or to its next ${ (entering it). Returns (i, entered)."""
        while i < n:
            c = text[i]
            if c == "\\":
                i += 2
            elif c == "`":
                return i + 1, False
            elif text.startswith("${", i):
                return i + 2, True
            else:
                i += 1
        return n, False

    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
        elif c in "\"'":
            j = i + 1
            while j < n and text[j] != c:
                j += 2 if text[j] == "\\" else 1
            out.append(c + c)
            i = j + 1
        elif c == "`":
            out.append("`")
            i, entered = tpl(i + 1)
            if entered:
                out.append(" ")
                interp.append(0)
            else:
                out.append("`")
        elif c == "{" and interp:
            interp[-1] += 1
            out.append(c)
            i += 1
        elif c == "}" and interp:
            if interp[-1] == 0:
                # the end of a ${...}: back into its template's text
                interp.pop()
                out.append(" ")
                i, entered = tpl(i + 1)
                if entered:
                    out.append(" ")
                    interp.append(0)
                else:
                    out.append("`")
            else:
                interp[-1] -= 1
                out.append(c)
                i += 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def blocks(lines):
    """(list start, list end, [(first line, element line, end line)]) of the
    `timers` list: each element with the comment lines just above it."""
    try:
        start = lines.index(LIST_START)
    except ValueError:
        raise Problem(f"no '{LIST_START.strip()}' list") from None
    end = max(i for i, line in enumerate(lines) if line == LIST_END)
    starts = [i for i in range(start + 1, end) if re.match(r"^    [A-Z][A-Za-z]*( |$)", lines[i])]
    out = []
    for k, s in enumerate(starts):
        c = s
        while c - 1 > start and lines[c - 1].startswith("    //"):
            c -= 1
        n = starts[k + 1] if k + 1 < len(starts) else end
        while n - 1 > s and lines[n - 1].startswith("    //"):
            n -= 1
        e = n
        while e - 1 > s and not lines[e - 1].strip():
            e -= 1
        out.append((c, s, e))
    return start, end, out


# --- Which flags a running: condition needs (TASK-0889) ---------------------
ARGS = "Qt.application.arguments"
LIT = r'"(--[a-z0-9][a-z0-9-]*)[^"\\]*"'  # a string literal that starts with a flag


def split_top(expr, op):
    """`expr` split on `op` ("&&", "||") outside brackets and string or regex literals."""
    parts, cur, depth, quote, i = [], "", 0, None, 0
    while i < len(expr):
        ch = expr[i]
        if quote:
            cur += ch
            if ch == "\\" and i + 1 < len(expr):
                cur += expr[i + 1]
                i += 2
                continue
            if ch == quote:
                quote = None
        elif ch in "\"'`":
            quote = ch
            cur += ch
        elif ch == "/" and depth >= 0 and re.match(r"/\^", expr[i:]):
            quote = "/"
            cur += ch
        elif ch in "([{":
            depth += 1
            cur += ch
        elif ch in ")]}":
            depth -= 1
            cur += ch
        elif depth == 0 and expr.startswith(op, i):
            parts.append(cur.strip())
            cur = ""
            i += len(op)
            continue
        else:
            cur += ch
        i += 1
    parts.append(cur.strip())
    return parts


def strip_parens(expr):
    """`expr` without brackets around all of it."""
    expr = expr.strip()
    while expr.startswith("(") and expr.endswith(")") and len(split_top(expr[1:-1], "\0")) == 1:
        inner = expr[1:-1]
        depth = 0
        ok = True
        for ch in inner:  # "(a) || (b)" isn't wrapped in one pair
            depth += ch == "("
            depth -= ch == ")"
            if depth < 0:
                ok = False
                break
        if not ok:
            break
        expr = inner.strip()
    return expr


def call_of(expr, head):
    """For `head(<arg>)<rest>`: (arg, rest), the argument's brackets balanced; else None."""
    if not expr.startswith(head + "("):
        return None
    depth, quote = 0, None
    for i in range(len(head), len(expr)):
        ch = expr[i]
        if quote:
            if ch == quote and expr[i - 1] != "\\":
                quote = None
            continue
        if ch in "\"'`":
            quote = ch
        elif ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
            if depth == 0:
                return expr[len(head) + 1 : i], expr[i + 1 :]
    return None


def pred_flags(arrow):
    """The flags `v => <test of v>` can be true for, if it only tests v's start."""
    m = re.match(r"^\(?(\w+)\)? => (.*)$", arrow.strip(), re.S)
    if not m:
        return None
    v, body = m.group(1), strip_parens(m.group(2))
    flags = set()
    for alt in split_top(body, "||"):
        alt = strip_parens(alt)
        m = (
            re.match(rf"^{v}\.startsWith\({LIT}\)$", alt)
            or re.match(rf"^{v}\.indexOf\({LIT}\) === 0$", alt)
            or re.match(rf"^{v} ===? {LIT}$", alt)
            or re.match(rf"^{LIT} ===? {v}$", alt)
        )
        if m:
            flags.add(m.group(1))
            continue
        m = re.match(rf"^/\^(--[a-z0-9][a-z0-9-]*)([^/]*)/[a-z]*\.test\({v}\)$", alt)
        if m and "|" not in re.sub(r"\([^()]*\)", "", m.group(2)):  # (no top-level alternative)
            flags.add(m.group(1).rstrip("-") if m.group(1).endswith("-") and len(m.group(1)) > 3 else m.group(1))
            continue
        conj = split_top(alt, "&&")  # (true only when one of its parts is)
        got = next((f for f in (pred_flags(f"{v} => {c}") for c in conj) if f), None) if len(conj) > 1 else None
        if got:
            flags |= got
            continue
        return None
    return flags or None


def args_call(expr, aliases, method):
    """The argument of `<arguments>.<method>(...)` and what follows it, else None."""
    for a in [ARGS, *sorted(aliases)]:
        got = call_of(expr, f"{a}.{method}")
        if got:
            return got
    return None


def bool_flags(expr, aliases):
    """The flags a yes/no test of the run's arguments needs, if it is one."""
    expr = strip_parens(expr)
    got = args_call(expr, aliases, "indexOf")
    if got and re.match(rf"^{LIT}$", got[0].strip()) and re.match(r"^ (>= 0|!== -1|!= -1|> -1)$", got[1]):
        return {re.match(LIT, got[0].strip()).group(1)}
    got = args_call(expr, aliases, "includes")
    if got and re.match(rf"^{LIT}$", got[0].strip()) and got[1] == "":
        return {re.match(LIT, got[0].strip()).group(1)}
    got = args_call(expr, aliases, "some")
    if got and got[1] == "":
        return pred_flags(got[0])
    got = args_call(expr, aliases, "findIndex")
    if got and re.match(r"^ (>= 0|!== -1|> -1)$", got[1]):
        return pred_flags(got[0])
    return None


# What may follow `(<arguments>.find(...) || "")` and still leave "" when
# the flag isn't there; then what may end it: a list, empty (.filter) or
# [""] (a bare .split).
KEEPS_EMPTY = [
    r"\.slice\(\d+\)",
    r'\.slice\("[^"]*"\.length\)',
    r"\.substring\(\d+\)",
    r"\.trim\(\)",
    r"\.toLowerCase\(\)",
    r'\.replace\(/(?:\\.|[^/*?{}\\])+/g?, (?:"[^"]*"|\'[^\']*\')\)',
    r'\.replace\("[^"]+", "[^"]*"\)',
]
SPLIT = r'\.split\("[^"]*"\)'
FILTER = r"\.filter\((\w+) => (?:!!)?\1(?:\.length)?\)"


def value_flags(expr, aliases):
    """For a property read from the run's arguments: (the flags it needs to
    be other than empty, its kind: "text", "list" (empty without them) or
    "list0" ([""] without them)), else None."""
    expr = strip_parens(expr)
    rest = ""
    if expr.startswith("("):
        got = call_of(expr, "")
        if not got:
            return None
        expr, rest = strip_parens(got[0]), got[1]
    alts = split_top(expr, "||")
    if len(alts) == 2 and alts[1] in ('""', "''"):
        got = args_call(alts[0], aliases, "find")
        if not got or got[1] != "":
            return None
        flags = pred_flags(got[0])
    else:  # ((<arguments>.find(...) || "").slice(n)).split(...)
        inner = value_flags(expr, aliases) if rest else None
        flags = inner[0] if inner and inner[1] == "text" else None
    if not flags:
        return None
    while True:
        m = next((re.match(k, rest) for k in KEEPS_EMPTY if re.match(k, rest)), None)
        if not m:
            break
        rest = rest[m.end() :]
    if rest == "":
        return flags, "text"
    if re.fullmatch(SPLIT + FILTER, rest):
        return flags, "list"
    if re.fullmatch(SPLIT, rest):
        return flags, "list0"
    if re.fullmatch(r'\.split\("[^"]+"\)\[[1-9]\] \|\| ""', rest):
        return flags, "text"
    return None


def prop_flags(expr, props, aliases, depth):
    """The flags a test of one of the block's (or HarnessTimers.qml's)
    read-only properties needs, if its value comes from the arguments."""
    m = re.match(r"^(!!)?(harness\.\w+|\w+)( === true)?$", expr)
    if m and m.group(2) in props:
        d = props[m.group(2)]
        f = test_flags(d, props, aliases, depth + 1)  # (a yes/no property)
        if f is not None:
            return f
        v = value_flags(d, aliases)
        return v[0] if v and v[1] == "text" else None
    m = re.match(r"^(harness\.\w+|\w+)(\[0\])?(.*)$", expr)
    if not m or m.group(1) not in props:
        return None
    v = value_flags(props[m.group(1)], aliases)
    if not v:
        return None
    flags, kind = v
    first, test = bool(m.group(2)), m.group(3).strip()
    nonempty = r'(!==? ""|!==? \'\'|\.length > 0|\.length >= [1-9]\d*|\.length === [1-9]\d*|\.length > [1-9]\d*)'
    nonblank = r'(\.indexOf\("[^"]+"\) === 0|\.startsWith\("[^"]+"\))'
    if kind == "text" and not first and (re.fullmatch(nonempty, test) or re.fullmatch(nonblank, test)):
        return flags
    if kind == "list" and not first and re.fullmatch(r"\.length (> 0|>= [1-9]\d*|=== [1-9]\d*|> \d+)", test):
        return flags
    if kind == "list0" and first and re.fullmatch(nonempty, test):
        return flags
    if kind == "list0" and not first and re.fullmatch(r"\.length (>= [2-9]\d*|=== [2-9]\d*|> [1-9]\d*)", test):
        return flags
    return None


def test_flags(expr, props, aliases, depth=0):
    """The flags `expr` is false without (any one of them may turn it on), or None."""
    expr = strip_parens(expr)
    if depth > 4 or not expr:
        return None
    alts = split_top(expr, "||")
    if len(alts) > 1:
        out = set()
        for a in alts:
            f = test_flags(a, props, aliases, depth + 1)
            if f is None:
                return None
            out |= f
        return out
    conj = split_top(expr, "&&")
    if len(conj) > 1:
        for c in conj:  # (false when any one of them is)
            f = test_flags(c, props, aliases, depth + 1)
            if f is not None:
                return f
        return None
    f = bool_flags(expr, aliases)
    if f is not None:
        return f
    if isinstance(props.get(expr), frozenset):  # (an enclosing block's `<id>.running`)
        return set(props[expr])
    return prop_flags(expr, props, aliases, depth)


# What turns each kind of object on, and its own handlers that run even
# when it is off (so it does something in every run). (A Timer's
# onRunningChanged only runs once running: has turned it on.)
SWITCH = {"Timer": "running", "Connections": "enabled", "Loader": "active"}
SELF = {
    "Timer": r"Component\.onCompleted|on(?!Running)[A-Z]\w*Changed",
    "Connections": r"Component\.onCompleted|on(Enabled|Target)Changed",
    "Loader": r"Component\.onCompleted|on(Active|Source|SourceComponent)Changed",
}
# An object a block holds (`property var conn: Connections {`, a child
# `Timer {`), with the object's own `{` ending the line or the object on it.
NESTED = re.compile(r"^        (?:(?:readonly )?property \S+ \w+: |(\w+): )?([A-Z][A-Za-z.]*) \{(.*)$")


def object_gate(kind, lines, defs, outer=None):
    """The flags a block (`lines`: "    <kind> {" and its members, 8 spaces
    in) does anything only with, [] when it may do something without them:
    its running: (a Connections' enabled:, or a target: that is null without
    them; a Loader's active:) is false unless the run has one of them; each
    of its own handlers that runs without that starts with
    `if (<a test of them>)`; and each object it holds is inert (a Component,
    a Loader's sourceComponent, a Timer it never starts, an object with no
    handlers) or gated in the same way, by flags or by `<its id>.running`
    (Codex on #753: --cal-watch's Connections in the calendar mode)."""
    key = SWITCH.get(kind)
    if not key:
        return []
    # The block's own members, each with the lines it continues on.
    members = []
    for ln in lines[1:]:
        if re.match(r"^        \S", ln):
            members.append(ln.strip())
        elif members and re.match(r"^         +\S", ln):
            members[-1] += " " + ln.strip()
    # Its own properties (writable ones too when it has no id: then only
    # its own handlers set them), the enclosing block's (`outer`), then
    # HarnessTimers.qml's read-only ones (`defs`: harness.<name> or the bare
    # name).
    props = {}
    for n, d in (defs or {}).items():
        props[n] = props["harness." + n] = d
    props.update(outer or {})
    has_id = any(re.match(r"^id:", m) for m in members)
    for m in members:
        m = re.match(rf"^{'readonly ' if has_id else '(?:readonly )?'}property \w+(?:<\w+>)? (\w+): (.*)$", m)
        if m and not NESTED.match("        " + m.group(0)):
            props[m.group(1)] = m.group(2).strip()
    aliases = {n for n, d in props.items() if d == ARGS}

    def flags_of(expr):
        return test_flags(re.sub(r";\s*\w+\s*:.*$", "", expr).strip(), props, aliases)  # (running: x; interval: 5)

    cond = next((m.split(":", 1)[1] for m in members if re.match(rf"^{key}:", m)), None)
    flags = flags_of(cond) if cond is not None else None
    if flags is None and kind == "Connections" and cond is None:
        target = next((m.split(":", 1)[1].strip() for m in members if re.match(r"^target:", m)), "")
        parts = re.match(r"^(.*) \? .* : null$", target)
        flags = flags_of(parts.group(1)) if parts and len(split_top(target, "?")) == 2 else None
    if not flags:
        return []
    for m in members:
        h = re.match(rf"^({SELF[kind]}): (.*)$", m)
        if not h:
            continue
        guard = call_of(m.split(":", 1)[1].strip(), "if ")
        own = test_flags(guard[0], props, aliases) if guard else None
        if own is None:
            return []
        flags |= own
    # The objects it holds, made with it whether it runs or not.
    ids = [re.match(r"^id:\s*(\w+)", m).group(1) for m in members if re.match(r"^id:\s*\w+", m)]
    known = {f"{i}.running": frozenset(flags) for i in ids} if kind == "Timer" else {}
    i = 1
    while i < len(lines):
        m = NESTED.match(lines[i])
        if not m:
            i += 1
            continue
        # To the line that closes it at the same depth, or this one when it closes here.
        j = i
        if m.group(3).count("}") <= m.group(3).count("{"):
            while j + 1 < len(lines) and not re.match(r"^        \}", lines[j + 1]):
                j += 1
            j += 1
        held = [ln[4:] for ln in lines[i : j + 1]]
        held[0] = "    " + m.group(2) + " {" + m.group(3)
        i = j + 1
        if m.group(1) == "sourceComponent" or m.group(2) == "Component":
            continue  # (made only when loaded)
        inner = [ln for ln in held[1:] if re.match(r"^        \S", ln)]
        if m.group(2) == "Timer" and not any(re.match(r"^        running:", ln) for ln in inner):
            continue  # (a Timer nothing in it starts: started from a gated handler, if at all)
        if m.group(2) in SWITCH:
            got = object_gate(m.group(2), held, defs, {**(outer or {}), **known})
            if not got:
                return []
            flags |= set(got)
        elif any(re.match(r"^        (on[A-Z]\w*|Component\.on\w+)\s*:|^        function on[A-Z]", ln) for ln in inner):
            return []
    return sorted(flags)


class Block:
    def __init__(self, lines, c, s, e, defs):
        self.text = lines[c:e]  # comments and element, as in the file
        self.code = "\n".join(lines[s:e])
        self.bare = strip_code(self.code)
        self.flags = sorted(set(FLAG.findall(self.code)))
        self.ids = set(re.findall(r"(?m)^\s*id:\s*([A-Za-z_]\w*)", self.code))
        self.type = re.match(r"^    ([A-Z][A-Za-z]*)", lines[s]).group(1)
        run = next((ln for ln in lines[s:e] if re.match(r"^        running:", ln)), "")
        self.gate = self.gating(lines[s:e], defs)
        own = [f for f in FLAG.findall(run) if f not in MODIFIERS]
        self.primary = (own or [f for f in FLAG.findall(self.code) if f not in MODIFIERS] or self.flags or [""])[0]

    def gating(self, lines, defs):
        """The flags this block runs only with ([] when it may run without):
        see object_gate (TASK-0889)."""
        return object_gate(self.type, lines, defs)


def mode_file_name(flag):
    return PREFIX + flag[2:].replace("-", "_") + ".qml"


def imports_for(bare, js_modules):
    """The imports a mode file's blocks need: QtQuick (Timer, QtObject and
    the items), QtWebEngine and com.ost.desktop when they use their types,
    and HarnessTimers.qml's JavaScript modules they use."""
    out = ["import QtQuick"]
    if re.search(r"\bWebEngine[A-Z]\w*", bare):
        out.append("import QtWebEngine")
    if any(re.search(rf"\b{t}\b", bare) for t in OST_TYPES):
        out.append("import com.ost.desktop")
    for name, line in js_modules.items():
        if re.search(rf"\b{name}\.", bare):
            out.append(line)
    return "\n".join(out)


def js_modules_of(lines):
    """{alias: import line} of a file's JavaScript module imports."""
    out = {}
    for line in lines:
        m = re.match(r'^import "[\w.]+\.m?js" as (\w+)$', line)
        if m:
            out[m.group(1)] = line
    return out


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def write_if_changed(path, text):
    if os.path.exists(path) and read(path) == text:
        return False
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    return True


def without_comma(line):
    """An element's last line without the list's comma after it."""
    m = re.match(r"^(    \}),(\s*(//.*)?)$", line) or re.match(r"^(    [A-Z].*\}),(\s*(//.*)?)$", line)
    return m.group(1) + m.group(2) if m else line


def with_comma(line):
    if re.match(r"^    \}\s*(//.*)?$", line) or re.match(r"^    [A-Z].*\}\s*(//.*)?$", line):
        code, _, comment = line.partition(" //") if " //" in line else (line, "", "")
        return code.rstrip() + "," + ((" //" + comment) if comment else "")
    return line


def header_defs(head):
    """HarnessTimers.qml's read-only properties before its list (each with
    the lines it continues on): {name: definition}, for the modes' gating."""
    members = []
    for ln in head:
        if re.match(r"^    \S", ln):
            members.append(ln.strip())
        elif members and re.match(r"^     +\S", ln):
            members[-1] += " " + ln.strip()
    defs = {}
    for m in members:
        m = re.match(r"^readonly property \w+(?:<\w+>)? (\w+): (.*)$", m)
        if m:
            defs[m.group(1)] = m.group(2).strip()
    return defs


def timers_defs(qml):
    """header_defs of `qml`'s HarnessTimers.qml ({} when there is none)."""
    path = os.path.join(qml, TIMERS)
    if not os.path.exists(path):
        return {}
    lines = read(path).split("\n")
    try:
        start, _, _ = blocks(lines)
    except Problem:
        return {}
    return header_defs(lines[:start])


def analyse(qml):
    """(HarnessTimers.qml's lines, its blocks, the header's text, every
    mode file's (name, lines, blocks))."""
    lines = read(os.path.join(qml, TIMERS)).split("\n")
    start, end, spans = blocks(lines)
    defs = header_defs(lines[:start])
    tb = [Block(lines, c, s, e, defs) for c, s, e in spans]
    header = strip_code("\n".join(lines[:start] + lines[end:]))
    modes = []
    for name in sorted(os.listdir(qml)):
        if name.startswith(PREFIX) and name.endswith(".qml"):
            ml = read(os.path.join(qml, name)).split("\n")
            _, _, ms = blocks(ml)
            modes.append((name, ml, [Block(ml, c, s, e, defs) for c, s, e in ms]))
    return lines, start, end, spans, tb, header, modes


def shared(tb, header, modes):
    """The indexes of HarnessTimers.qml's blocks it keeps: an id another
    block or the helpers use, or no flag of its own."""
    others = [b.bare for b in tb] + [b.bare for _, _, bs in modes for b in bs]
    keep = set()
    for k, b in enumerate(tb):
        if not b.flags:
            keep.add(k)
            continue
        for i in b.ids:
            pat = re.compile(rf"\b{re.escape(i)}\b")
            if pat.search(header) or any(pat.search(t) for j, t in enumerate(others) if j != k):
                keep.add(k)
                break
    return keep


def flags_line(bs):
    gates = [b.gate for b in bs]
    if not all(gates):
        return "always"
    return " ".join(sorted({f for g in gates for f in g}))


def manifest(qml):
    """HarnessModes.qml's text from the mode files' harness-flags lines."""
    rows = []
    for name in sorted(os.listdir(qml)):
        if not (name.startswith(PREFIX) and name.endswith(".qml")):
            continue
        head = read(os.path.join(qml, name)).split("\n")[:5]
        m = next((FLAGS_LINE.match(h) for h in head if FLAGS_LINE.match(h)), None)
        if not m:
            raise Problem(f"desktop/qml/{name} has no '// harness-flags: ...' line at its top")
        flags = m.group(1).split()
        if flags == ["always"]:
            flags = []
        elif not flags or not all(re.fullmatch(r"--[a-z0-9][a-z0-9-]*", f) for f in flags):
            raise Problem(f"desktop/qml/{name}: harness-flags must be 'always' or --flags: {m.group(1)!r}")
        rows.append(f'        ["{name}", [{", ".join(f'"{f}"' for f in flags)}]],')
    return (
        "// SPDX-FileCopyrightText: Copyright the OST contributors\n"
        "// SPDX-License-Identifier: MIT\n"
        "// Generated by tools/harness/harness_modes.py from each HarnessMode_*.qml's\n"
        "// harness-flags line: don't edit it by hand. The harness's modes and the flags\n"
        "// each runs for ([]: every harness run); HarnessTimers.qml makes them.\n"
        "import QtQml\n"
        "QtObject {\n"
        "    readonly property var modes: [\n" + "\n".join(rows) + "\n    ]\n}\n"
    )


def all_js_modules(qml):
    """{alias: import line} of every JavaScript module any harness file
    imports, or HarnessTimers.qml imported before the split."""
    out = dict(KNOWN_JS_MODULES)
    for n in [TIMERS] + sorted(f for f in os.listdir(qml) if f.startswith(PREFIX) and f.endswith(".qml")):
        out.update(js_modules_of(read(os.path.join(qml, n)).split("\n")))
    return out


def with_imports(text, needed):
    """text with each of the `needed` import lines it lacks, after its last import."""
    lines = text.split("\n")
    missing = [i for i in needed.split("\n") if i and i not in lines]
    if not missing:
        return text
    last = max(k for k, ln in enumerate(lines) if ln.startswith("import "))
    return "\n".join(lines[: last + 1] + missing + lines[last + 1 :])


def with_flags(text, defs=None):
    """A mode file's text with its harness-flags line worked out from its
    blocks (`defs`: HarnessTimers.qml's, from timers_defs); a file that
    loads by flag now loses the "// always: <why>" lines under it."""
    lines = text.split("\n")
    _, _, spans = blocks(lines)
    bs = [Block(lines, c, s, e, defs or {}) for c, s, e in spans]
    flags = flags_line(bs)
    text = re.sub(r"(?m)^// harness-flags: .*$", "// harness-flags: " + flags, text, count=1)
    if flags != "always":
        text = ALWAYS_WHY.sub("", text, count=1)
    return text


def needed_imports(bare, js):
    return imports_for(bare, js)


def cross_file_ids(qml):
    """[(mode file, block index, id, where)]: a mode file's block whose id
    another file uses (mode files can't see each other's ids)."""
    lines, start, end, spans, tb, header, modes = analyse(qml)
    texts = [(TIMERS, b.bare) for b in tb] + [(name, b.bare) for name, _, bs in modes for b in bs]
    out = []
    for name, _, bs in modes:
        for k, b in enumerate(bs):
            for i in sorted(b.ids):
                pat = re.compile(rf"\b{re.escape(i)}\b")
                users = ([TIMERS] if pat.search(header) else []) + [f for f, t in texts if f != name and pat.search(t)]
                if users:
                    out.append((name, k, i, users[0]))
                    break
    return out


def promote(qml):
    """Moves each mode file block whose id another file uses back into
    HarnessTimers.qml (and that file's imports with it). Returns how many."""
    n = 0
    while True:
        hits = cross_file_ids(qml)
        if not hits:
            return n
        name, k, _, _ = hits[0]
        path = os.path.join(qml, name)
        mh, mb, mt = list_parts(read(path))
        block = mb.pop(k)
        if mb:
            write_if_changed(path, with_flags(rebuild(mh, mb, mt), timers_defs(qml)))
        else:
            os.remove(path)
        tpath = os.path.join(qml, TIMERS)
        js = all_js_modules(qml) | js_modules_of(mh)
        th, tbl, tt = list_parts(read(tpath))
        text = rebuild(th, tbl + [block], tt)
        write_if_changed(tpath, with_imports(text, needed_imports(strip_code(block), js)))
        n += 1


def split(qml, more_js=None):
    """`more_js`: {alias: import line} a change's own HarnessTimers.qml had."""
    promote(qml)
    lines, start, end, spans, tb, header, modes = analyse(qml)
    js = all_js_modules(qml) | (more_js or {})
    keep = shared(tb, header, modes)
    moved = [k for k in range(len(tb)) if k not in keep]
    groups = {}
    for k in moved:
        groups.setdefault(tb[k].primary, []).append(k)
    existing = {name: (ml, bs) for name, ml, bs in modes}
    for flag, ks in groups.items():
        name = mode_file_name(flag)
        new = [tb[k] for k in ks]
        bare = "\n".join(b.bare for b in new)
        if name in existing:
            ml, bs = existing[name]
            mh, mb, mt = list_parts("\n".join(ml))
            text = rebuild(mh, mb + [norm(b.text) for b in new], mt)
            text = with_flags(with_imports(text, needed_imports(bare, js)), header_defs(lines[:start]))
        else:
            body = []
            for b in new:
                body += [""] + b.text
            body = body[1:]
            body[-1] = without_comma(body[-1])
            text = MODE_HEAD.format(flags=flags_line(new), imports=needed_imports(bare, js))
            text += "\n" + "\n".join(body) + "\n" + MODE_TAIL
        write_if_changed(os.path.join(qml, name), text)
    if moved:
        # every kept element but the last keeps its comma, the last loses it
        out = lines[: start + 1]
        ks = sorted(keep)
        for n, k in enumerate(ks):
            c, s, e = spans[k]
            part = lines[c:e]
            part[-1] = with_comma(part[-1]) if n < len(ks) - 1 else without_comma(part[-1])
            out += [""] + part
        out += lines[end:]
        write_if_changed(os.path.join(qml, TIMERS), "\n".join(out))
    # Every mode file has the imports its blocks need, and the flags they run for.
    defs = timers_defs(qml)
    for name in sorted(f for f in os.listdir(qml) if f.startswith(PREFIX) and f.endswith(".qml")):
        path = os.path.join(qml, name)
        text = read(path)
        _, mb, _ = list_parts(text)
        write_if_changed(path, with_flags(with_imports(text, needed_imports(strip_code("\n".join(mb)), js)), defs))
    write_if_changed(os.path.join(qml, MODES), manifest(qml))
    return len(moved), len(groups)


def norm(text_lines):
    """A block's text without the list's comma after it."""
    return "\n".join(text_lines[:-1] + [without_comma(text_lines[-1])])


def list_parts(text):
    """(lines before the list, [block texts], lines after the list)."""
    lines = text.split("\n")
    start, end, spans = blocks(lines)
    return lines[: start + 1], [norm(lines[c:e]) for c, s, e in spans], lines[end:]


def rebuild(head, items, tail):
    """A file from the lines up to its list, its blocks and the rest."""
    out = list(head)
    for k, b in enumerate(items):
        part = b.split("\n")
        part[-1] = with_comma(part[-1]) if k < len(items) - 1 else without_comma(part[-1])
        out += [""] + part
    return "\n".join(out + list(tail))


def port(qml, base_text, mine_text):
    """Brings a change made to HarnessTimers.qml before the split (BASE to
    MINE) over to the split tree in `qml`. Returns the lines left to look at."""
    import difflib
    import subprocess
    import tempfile

    bh, bb, bt = list_parts(base_text)
    mh, mb, mt = list_parts(mine_text)
    notes = []
    # Each file's blocks, to find where a block lives now.
    files = [TIMERS] + sorted(n for n in os.listdir(qml) if n.startswith(PREFIX) and n.endswith(".qml"))
    parts = {n: list_parts(read(os.path.join(qml, n))) for n in files}
    changed = set()

    def where(block):
        for n in files:
            if block in parts[n][1]:
                return n, parts[n][1].index(block)
        return None, None

    # A block this change edited or removed that the tree no longer has as it
    # was: main edited it too since. Its current version is the block main
    # changed or added since BASE (one BASE doesn't have as is) that is most
    # like it, at least 60% the same, runs for the same flag (none: none), and
    # is more like it than like any other of BASE's blocks: a block main
    # removed must not land on a similar one main kept (Codex on #736). The
    # two edits are then merged line by line; with no such block, a note.
    base_blocks = set(bb)

    def flags_of(text):
        return set(FLAG.findall(text)) - MODIFIERS

    def likeness(a, b, at_least):
        m = difflib.SequenceMatcher(a=a.split("\n"), b=b.split("\n"), autojunk=False)
        return m.ratio() if m.real_quick_ratio() >= at_least and m.quick_ratio() >= at_least else 0.0

    def main_version(block):
        own = flags_of(block)
        best, best_ratio = (None, None), 0.6
        for n in files:
            for i, cur in enumerate(parts[n][1]):
                if cur in base_blocks:
                    continue
                theirs = flags_of(cur)
                if (own & theirs) if own else not theirs:
                    r = likeness(block, cur, best_ratio)
                    if r >= best_ratio:
                        best, best_ratio = (n, i), r
        if best[0] is None:
            return None, None
        cur = parts[best[0]][1][best[1]]
        if any(likeness(b, cur, best_ratio) >= best_ratio for b in base_blocks if b != block):
            return None, None
        return best

    def merge3(cur, old, new, tmp):
        paths = []
        for x, text in (("cur", cur), ("base", old), ("mine", new)):
            paths.append(os.path.join(tmp, f"block.{x}"))
            with open(paths[-1], "w", encoding="utf-8") as f:
                f.write(text + "\n")
        run = subprocess.run(
            ["git", "merge-file", "-p", "-L", "main (split)", "-L", "before", "-L", "this change", *paths],
            capture_output=True,
            text=True,
            check=False,
        )
        if run.returncode < 0 or run.returncode > 127:
            raise Problem(f"git merge-file failed: {run.stderr.strip()}")
        return run.stdout[:-1] if run.stdout.endswith("\n") else run.stdout, run.returncode

    def same_mode(a, b):
        fa, fb = flags_of(a), flags_of(b)
        return bool(fa & fb) if fa else not fb

    def pair_up(old, new):
        """A run of BASE's blocks the change replaced with a run of its own, as
        (before, after) pairs: (block, None) removed, (None, block) added. As
        many on each side, each pair of one mode: in order. Otherwise an old
        block goes with a new one only when they run for the same flag, are
        at least half the same, and are each other's best match (Codex on
        #736: never another mode's block); the rest count as removed and
        added, which keeps an unclear case to the notes."""
        if len(old) == len(new) and all(same_mode(o, n) for o, n in zip(old, new, strict=True)):
            return list(zip(old, new, strict=True))
        score = {}
        for i, o in enumerate(old):
            for j, n in enumerate(new):
                if same_mode(o, n):
                    r = likeness(o, n, 0.5)
                    if r >= 0.5:
                        score[i, j] = r

        def only_best(key, r):
            i, j = key
            rivals = [v for (a, b), v in score.items() if (a == i) != (b == j) and (a == i or b == j)]
            return all(v < r for v in rivals)

        paired = {i: j for (i, j), r in score.items() if only_best((i, j), r)}
        used = set(paired.values())
        pairs = [(o, new[paired[i]] if i in paired else None) for i, o in enumerate(old)]
        return pairs + [(None, n) for j, n in enumerate(new) if j not in used]

    added = []
    for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(a=bb, b=mb, autojunk=False).get_opcodes():
        if tag == "equal":
            continue
        for o, n in pair_up(bb[i1:i2], mb[j1:j2]):
            if o is None:
                added.append(n)
                continue
            f, i = where(o)
            first = next((ln.strip() for ln in o.split("\n") if ln.strip()), "")
            if f is None:
                f, i = main_version(o)
                if f is not None and n is not None:
                    with tempfile.TemporaryDirectory() as tmp:
                        parts[f][1][i], conflicts = merge3(parts[f][1][i], o, n, tmp)
                    changed.add(f)
                    if conflicts:
                        notes.append(
                            f"{conflicts} conflict(s) in a block this change and main both edited ({first[:70]!r}, "
                            f"now in {f}; marked <<<<<<<): resolve them"
                        )
                    continue
                if f is not None:
                    notes.append(
                        f"a block this change removed was edited on main since ({first[:70]!r}, now in {f}): "
                        "it stays; remove it by hand if it should go"
                    )
                    continue
                notes.append(
                    f"a block this change {'edited' if n is not None else 'removed'} isn't in the tree any more "
                    f"({first[:70]!r}): bring it over by hand"
                )
                if n is not None:
                    added.append(n)
                continue
            if n is None:
                del parts[f][1][i]
            else:
                parts[f][1][i] = n
            changed.add(f)
    for n in changed - {TIMERS}:
        if parts[n][1]:
            write_if_changed(os.path.join(qml, n), with_flags(rebuild(*parts[n]), timers_defs(qml)))
        else:
            os.remove(os.path.join(qml, n))  # (its last block removed: no mode left)
    # The lines outside the list: a three-way merge of the split file's own
    # with the change's.
    ch, cb, ct = parts[TIMERS]
    merged = []
    with tempfile.TemporaryDirectory() as tmp:
        for name, (c, b, m) in (("header", (ch, bh, mh)), ("end", (ct, bt, mt))):
            paths = []
            for x, part in (("cur", c), ("base", b), ("mine", m)):
                paths.append(os.path.join(tmp, f"{name}.{x}"))
                with open(paths[-1], "w", encoding="utf-8") as f:
                    f.write("\n".join(part) + "\n")
            run = subprocess.run(
                ["git", "merge-file", "-p", "-L", "main (split)", "-L", "before", "-L", "this change", *paths],
                capture_output=True,
                text=True,
                check=False,
            )
            if run.returncode < 0 or run.returncode > 127:
                raise Problem(f"git merge-file failed: {run.stderr.strip()}")
            if run.returncode:
                notes.append(
                    f"{run.returncode} conflict(s) in HarnessTimers.qml's {name} (marked <<<<<<<): resolve them"
                )
            merged.append(run.stdout[:-1].split("\n") if run.stdout.endswith("\n") else run.stdout.split("\n"))
    # HarnessTimers.qml: the merged header, its blocks plus the change's new
    # ones (split then moves those to their mode files), the merged end.
    write_if_changed(os.path.join(qml, TIMERS), rebuild(merged[0], cb + added, merged[1]))
    # (The change's own imports too: one the split dropped may be what its
    # new blocks need.)
    split(qml, js_modules_of(base_text.split("\n")) | js_modules_of(mine_text.split("\n")))
    return notes


def resolve(qml):
    """`port` from the index's conflict stages of HarnessTimers.qml."""
    import subprocess

    root = os.path.dirname(os.path.dirname(os.path.abspath(qml)))  # (desktop/qml's checkout)
    rel = os.path.relpath(os.path.join(qml, TIMERS), root)

    def stage(n):
        run = subprocess.run(["git", "-C", root, "show", f":{n}:{rel}"], capture_output=True, text=True, check=False)
        return run.stdout if run.returncode == 0 else None

    base, two, three = stage(1), stage(2), stage(3)
    if base is None or two is None or three is None:
        raise Problem(f"{rel} isn't in conflict (no stages 1, 2 and 3 in the index): nothing to resolve")
    split_side = [t for t in (two, three) if "property HarnessModes modeList" in t]
    old_side = [t for t in (two, three) if "property HarnessModes modeList" not in t]
    if len(split_side) != 1 or len(old_side) != 1:
        raise Problem(
            "one side of the conflict must be the split HarnessTimers.qml and the other a change made before it"
        )
    write_if_changed(os.path.join(qml, TIMERS), split_side[0])
    return port(qml, base, old_side[0])


def check(qml):
    problems = []
    lines, start, end, spans, tb, header, modes = analyse(qml)
    keep = shared(tb, header, modes)
    for k, b in enumerate(tb):
        if k not in keep:
            problems.append(
                f"desktop/qml/{TIMERS}:{spans[k][1] + 1}: a {b.type} for {b.primary} belongs in its mode's own "
                f"file, {mode_file_name(b.primary)}: run tools/harness/harness_modes.py split (TASK-0866)"
            )
    for name, ml, bs in modes:
        head = ml[:5]
        m = next((FLAGS_LINE.match(h) for h in head if FLAGS_LINE.match(h)), None)
        if not m:
            problems.append(f"desktop/qml/{name}: no '// harness-flags: ...' line at its top")
            continue
        if not bs:
            problems.append(f"desktop/qml/{name}: no blocks in its timers list")
            continue
        declared = m.group(1).split()
        if declared == ["always"]:
            now = flags_line(bs)
            if now != "always":
                problems.append(
                    f"desktop/qml/{name}: says always, but its blocks run only with {now}: "
                    "run tools/harness/harness_modes.py split (TASK-0889)"
                )
            elif not ALWAYS_WHY.search("\n".join(ml[:12]) + "\n"):
                problems.append(
                    f"desktop/qml/{name}: made in every harness run, with no '// always: <why>' line under its "
                    "harness-flags: start each block's running: (enabled:, active:) with its flag's test, or say "
                    "why it must run without one (TASK-0889)"
                )
            continue
        for b in bs:
            if not b.gate:
                problems.append(
                    f"desktop/qml/{name}: a {b.type} here may run without its flags ({b.primary or 'none'}): "
                    "make its running: start with its flag's test, or set the file's harness-flags to always"
                )
            elif not set(b.gate) <= set(declared):
                problems.append(
                    f"desktop/qml/{name}: a {b.type} here runs for {' '.join(sorted(set(b.gate) - set(declared)))}, "
                    f"which its harness-flags line ({' '.join(declared)}) doesn't name"
                )
    for name, _k, i, user in cross_file_ids(qml):
        problems.append(
            f"desktop/qml/{name}: its id {i} is used in {user}, and mode files can't see each other's ids: "
            "run tools/harness/harness_modes.py split (it moves the block back to HarnessTimers.qml)"
        )
    js = all_js_modules(qml)
    for name, ml, bs in modes:
        need = needed_imports("\n".join(b.bare for b in bs), js).split("\n")
        missing = [i for i in need if i not in ml]
        if missing:
            problems.append(f"desktop/qml/{name} lacks {'; '.join(missing)}: run tools/harness/harness_modes.py split")
    try:
        want = manifest(qml)
        have = read(os.path.join(qml, MODES)) if os.path.exists(os.path.join(qml, MODES)) else ""
        if have != want:
            problems.append(f"desktop/qml/{MODES} isn't up to date: run tools/harness/harness_modes.py write")
    except Problem as e:
        problems.append(str(e))
    return problems


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("command", choices=["split", "write", "check", "resolve", "port"])
    ap.add_argument("files", nargs="*", help="port: BASE MINE")
    ap.add_argument("--qml", default=QML, help=argparse.SUPPRESS)
    args = ap.parse_args(argv)
    try:
        if args.command in ("resolve", "port"):
            if args.command == "port":
                if len(args.files) != 2:
                    raise Problem("port takes BASE and MINE")
                notes = port(args.qml, read(args.files[0]), read(args.files[1]))
            else:
                notes = resolve(args.qml)
            for n in notes:
                print(f"harness_modes: {n}")
            print("harness_modes: done; check `git diff`, then `git add desktop/qml` and continue the rebase or merge")
            return 1 if notes else 0
        if args.command == "split":
            n, files = split(args.qml)
            print(f"harness_modes: moved {n} block(s) into {files} mode file(s); wrote {MODES}")
        elif args.command == "write":
            changed = write_if_changed(os.path.join(args.qml, MODES), manifest(args.qml))
            print(f"harness_modes: {MODES} {'written' if changed else 'already up to date'}")
        else:
            problems = check(args.qml)
            for p in problems:
                print(f"::error::{p}" if os.environ.get("GITHUB_ACTIONS") == "true" else p)
            if problems:
                return 1
            n = sum(1 for f in os.listdir(args.qml) if f.startswith(PREFIX))
            print(f"harness_modes: {n} mode files; {TIMERS} holds only shared blocks; {MODES} up to date")
    except Problem as e:
        print(f"harness_modes: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
