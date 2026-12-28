#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""No QML or JavaScript that Qt before 6.12 can crash in (QTBUG-151325,
TASK-1372). Goes once OST needs Qt 6.12.

A named property set (`root.marks = ({})`) leaves a raw bool in the compiled
code's accumulator. When the next thing is a block with a variable of its own
that a closure uses, that block saves the accumulator, and a garbage
collection that starts there takes the bool for a value and crashes:

    root.marks = ({})
    for (const id of ids) show(root.posts.find(p => p.id === id))

The same where a `for (let i ...)` round ends with the set and a closure uses
i. The way out is a function of its own for the closure (`postOf(id)`).

The order only shows in the bytecode, so this reads what qmlcachegen prints
of every function, and follows its jumps.

    tools/lint/qml_accumulator.py [file or folder ...]   # default: the app's and the tests'

prints each place as file:line and exits 1 if there is any, or if a file's
bytecode can't be read. QMLCACHEGEN names another qmlcachegen.
"""
import glob
import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor

# Instructions that leave the accumulator as it is, and those that save it
# without having set it (Qt 6.10's and 6.11's qv4baselinejit.cpp).
KEEP = set("""StoreReg MoveReg MoveConst MoveRegExp StoreLocal StoreScopedLocal SetUnwindHandler PopContext
    UnwindDispatch UnwindToLabel Jump JumpTrue JumpFalse JumpNoException JumpNotUndefined CheckException Debug
    DeadTemporalZoneCheck InitializeBlockDeadTemporalZone PushCatchContext""".split())
SAVE = {"PushBlockContext", "CloneBlockContext", "PushWithContext", "PushScriptContext", "DeclareVar"}
LINE = re.compile(r"\s*(?:(\d+)\s+)?(\d+):\s(?:[0-9a-f]{2} )+\s*([A-Z]\w+)\s*(.*)$")
FUNCTION = re.compile(r"^\s*(?:export )?function \w+\(", re.M)


def tool():
    for path in (os.environ.get("QMLCACHEGEN"), "/usr/lib/qt6/libexec/qmlcachegen", "/usr/lib/qt6/qmlcachegen"):
        if path and os.access(path, os.X_OK):
            return path
    sys.exit("qml_accumulator: no qmlcachegen (Ubuntu: qt6-declarative-dev-tools); QMLCACHEGEN names one")


def places(body):
    """[(line of the set, line of the block)] in one function's dump, or None if it can't be read."""
    code, line = [], 0
    for text in body.split("\n===")[0].split("\n")[1:]:
        m = LINE.match(text)
        if m:
            line = int(m[1] or line)
            code.append((int(m[2]), m[3], m[4], line))
    if not code or code[0][0] != 0:
        return None
    at, seen, hits = {c[0]: i for i, c in enumerate(code)}, set(), set()
    todo = [(i + 1, c[3]) for i, c in enumerate(code) if c[1] == "SetLookup"]
    while todo:
        i, was = todo.pop()
        if i >= len(code) or (i, was) in seen:
            continue
        seen.add((i, was))
        _, name, args, line = code[i]
        if name in SAVE:
            hits.add((was, line))
        if name not in KEEP:
            continue
        if name.startswith("Jump"):
            todo.append((at[int(args.split()[-1])], was))
        if name != "Jump":
            todo.append((i + 1, was))
    return sorted(hits)


def check(path):
    """(functions read, [message]) for one file."""
    with tempfile.TemporaryDirectory() as out:
        env = dict(os.environ, QV4_SHOW_BYTECODE="1", QT_FORCE_STDERR_LOGGING="1",
                   QT_LOGGING_RULES="default.debug=true")
        run = subprocess.run([tool(), "--only-bytecode", "-o", os.path.join(out, "c"), path], env=env, check=False,
                             capture_output=True, encoding="utf-8", errors="replace")
    if run.returncode:
        return 0, [f"{path}: qmlcachegen failed: {run.stderr.strip()[:300]}"]
    bodies = run.stderr.split("=== Bytecode for ")[1:]
    with open(path, encoding="utf-8") as f:
        least = len(FUNCTION.findall(f.read()))
    if len(bodies) < least:
        return 0, [f"{path}: {len(bodies)} functions in qmlcachegen's bytecode, at least {least} in the file:"
                   " does it print another form now?"]
    out = []
    for body in bodies:
        found = places(body)
        if found is None:
            return 0, [f"{path}: can't read qmlcachegen's bytecode: {body[:200]!r}"]
        out += [f"{path}:{was}: Qt before 6.12 can crash here (QTBUG-151325): a property set, then the block at"
                f" line {line}, whose variable a closure uses; move the closure into a function of its own"
                for was, line in found]
    return len(bodies), out


def main(argv):
    paths = []
    for name in argv or ["desktop/qml", "desktop/tests"]:
        kinds = ("qml",) if name == "desktop/tests" else ("qml", "js", "mjs")  # (the tests' .mjs run in Node)
        paths += [name] if os.path.isfile(name) else sorted(
            p for kind in kinds for p in glob.glob(os.path.join(name, "**", "*." + kind), recursive=True))
    tool()
    with ProcessPoolExecutor(os.cpu_count() or 2) as pool:
        done = list(pool.map(check, paths, chunksize=4))
    hits, count = [m for _, found in done for m in found], sum(n for n, _ in done)
    if hits or not count:
        print("\n".join(hits))
        print(f"qml_accumulator: {len(hits)} finding(s) in {len(paths)} files, {count} functions read")
        return 1
    print(f"qml_accumulator: none ({len(paths)} files, {count} functions)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
