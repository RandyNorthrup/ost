#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""qmllint over desktop/qml, against a baseline (CONTRIBUTING.md "Code style").

Runs Qt's qmllint on every .qml file (one process per file, in parallel, so
a crash in one file is reported, not fatal) and counts its findings per file
and per category. CI fails when a file has more findings of a category than
tools/lint/qmllint-baseline.json allows, so new QML adds no new findings
while the existing ones are worked down; a file with fewer than its baseline
says so, and `--update` lowers the baseline to match.

The baseline holds the existing findings of categories that need a large
rewrite (mostly `unqualified`: a delegate or component reading an outer id or
property without `required property`), and the ones qmllint can't settle
without the build's own types (the `com.ost.desktop` module that Rust
registers: VideoFrame, RichText, backend's properties). Categories that are
bugs whatever the type information (duplicate ids, a property shadowing a
signal, `==` coercion, comma expressions, unused imports) were fixed when
the check was added and have no baseline.

Some categories the baseline may never allow (NEVER): a finding of one
fails with any qmllint version, and --update refuses to write it. One is
`property-override` (Qt 6.11's qmllint on): a QML property or function that
redeclares a property of its Qt base type (an Item's clip, state or
enabled, a Window's active, a MediaPlayer's playing), which hides the base
property from everything that reads it as the base type.

Different Qt versions' qmllint report different findings. The baseline is
made with the qmllint CI uses (Ubuntu 26.04's Qt); with another version the
comparison is only a warning unless --strict is given. With --strict (CI
passes it, tools/lint/lint.sh) a different version fails too, so an update
of CI's Qt can't quietly turn the check into a warning: the baseline is
then remade with --update in CI's container.

Usage: tools/lint/qmllint.py [--update] [--strict] [--jobs N] [files...]
"""

import argparse
import json
import os
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
QML = os.path.join(ROOT, "desktop", "qml")
BASELINE = os.path.join(ROOT, "tools", "lint", "qmllint-baseline.json")
QMLLINT = os.environ.get("QMLLINT", "/usr/lib/qt6/bin/qmllint")
# Categories no baseline may allow (see the module comment).
NEVER = frozenset({"property-override"})


def qmllint_version():
    out = subprocess.run([QMLLINT, "--version"], capture_output=True, text=True, check=False)
    qtpaths = os.path.join(os.path.dirname(QMLLINT), "qtpaths6")
    if not os.path.exists(qtpaths):
        qtpaths = os.path.join(os.path.dirname(QMLLINT), "qtpaths")
    qt = subprocess.run([qtpaths, "--qt-version"], capture_output=True, text=True, check=False).stdout.strip()
    return f"{out.stdout.strip()} (Qt {qt or 'unknown'})"


def lint(path):
    """(file, [(category, line, message)], error or None) for one file."""
    with tempfile.NamedTemporaryFile(suffix=".json") as tmp:
        run = subprocess.run(
            [QMLLINT, "--json", tmp.name, path], capture_output=True, text=True, check=False, timeout=300
        )
        rel = os.path.relpath(path, ROOT)
        if run.returncode < 0:
            return rel, [], f"qmllint crashed (signal {-run.returncode})"
        try:
            with open(tmp.name, encoding="utf-8") as f:
                data = json.load(f)
        except (OSError, ValueError):
            return rel, [], f"qmllint wrote no report (exit {run.returncode}): {run.stderr.strip()[:300]}"
    found = []
    for entry in data.get("files", []):
        for w in entry.get("warnings", []):
            found.append((w.get("id") or w.get("type", "unknown"), w.get("line", 0), w.get("message", "")))
    return rel, found, None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--update", action="store_true", help="rewrite the baseline from this run")
    ap.add_argument(
        "--strict",
        action="store_true",
        help="fail on new findings even with another qmllint version, and on another version itself",
    )
    ap.add_argument("--jobs", type=int, default=os.cpu_count() or 2)
    ap.add_argument("files", nargs="*", help="only these .qml files (default: all of desktop/qml)")
    args = ap.parse_args()

    files = args.files or sorted(os.path.join(QML, f) for f in os.listdir(QML) if f.endswith(".qml"))
    version = qmllint_version()
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        results = list(pool.map(lint, files))

    try:
        with open(BASELINE, encoding="utf-8") as f:
            baseline = json.load(f)
    except FileNotFoundError:
        baseline = {"qmllint": None, "files": {}}
    same_version = baseline.get("qmllint") == version
    strict = args.strict or same_version

    counts = {}
    errors = []
    for rel, found, error in results:
        if error:
            errors.append(f"{rel}: {error}")
        c = Counter(cat for cat, _, _ in found)
        if c:
            counts[rel] = dict(sorted(c.items()))

    never = [(rel, line, cat, msg) for rel, found, _ in results for cat, line, msg in found if cat in NEVER]
    for rel, line, cat, msg in never:
        print(f"::error file={rel},line={line}::qmllint: [{cat}] {msg} (no baseline may allow this category)")

    if args.update:
        if never:
            print("qmllint: baseline not written: fix the findings above first", file=sys.stderr)
            return 1
        files_out = dict(baseline.get("files", {})) if args.files else {}
        for rel, _, _ in results:
            files_out.pop(rel, None)
        files_out.update(counts)
        with open(BASELINE, "w", encoding="utf-8") as f:
            json.dump({"qmllint": version, "files": dict(sorted(files_out.items()))}, f, indent=1)
            f.write("\n")
        print(f"qmllint: baseline written ({sum(sum(c.values()) for c in files_out.values())} findings, {version})")
        for e in errors:
            print(f"qmllint: {e}", file=sys.stderr)
        return 1 if errors else 0

    new, fewer = [], []
    by_file = {rel: found for rel, found, _ in results}
    for rel, c in sorted(counts.items()):
        allowed = baseline["files"].get(rel, {})
        for cat, n in c.items():
            if cat not in NEVER and n > allowed.get(cat, 0):
                new.append((rel, cat, n, allowed.get(cat, 0)))
    for rel, allowed in sorted(baseline["files"].items()):
        if rel not in by_file:
            continue
        for cat, n in allowed.items():
            if counts.get(rel, {}).get(cat, 0) < n:
                fewer.append((rel, cat, counts.get(rel, {}).get(cat, 0), n))

    for rel, cat, n, was in new:
        print(f"::error file={rel}::qmllint: {n} [{cat}] finding(s), the baseline allows {was}:")
        for c, line, msg in by_file[rel]:
            if c == cat:
                print(f"  {rel}:{line}: [{cat}] {msg}")
    for e in errors:
        print(f"::error::qmllint: {e}")
    if fewer:
        print(f"qmllint: {len(fewer)} file/category pair(s) now below the baseline; to lower it, run")
        print("  tools/lint/qmllint.py --update")
        for rel, cat, n, was in fewer[:20]:
            print(f"  {rel}: [{cat}] {n} (baseline {was})")
    total = sum(sum(c.values()) for c in counts.values())
    print(f"qmllint: {len(results)} files, {total} findings, {len(new)} above the baseline ({version})")
    if not same_version:
        if args.strict:
            print(
                f"::error::qmllint: the baseline was made with {baseline.get('qmllint')}; this is {version}. "
                "Remake it with this qmllint (tools/lint/qmllint.py --update, in CI's container) "
                "and check what changed."
            )
            return 1
        print(
            f"qmllint: the baseline was made with {baseline.get('qmllint')}; this is {version}, "
            "so new findings are only reported"
        )
    return 1 if (new and strict) or errors or never else 0


if __name__ == "__main__":
    sys.exit(main())
