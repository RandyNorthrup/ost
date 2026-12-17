#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Every source file of OST's own starts with its copyright and licence.

The two lines (REUSE/SPDX style, in the file's comment syntax):

    SPDX-FileCopyrightText: Copyright the OST contributors
    SPDX-License-Identifier: MIT

go at the top of the file, after a shebang line if there is one, with a blank
line before the file's own first line. Third-party code kept in the tree
(vendor/, desktop/vendor/) keeps its own notices and isn't checked.

--fix adds them, and moves the line citations of the files it changed
("src/config/mod.rs:110-144", "backend.rs:74, 1214", "FileActions.qml:2219")
in the living documents along with them: every tracked Markdown and text
file except the snapshots, which keep the lines of the commit they describe
(the backlog, docs/parity, docs/research, docs/perf, docs/qa, the dated
audits, the changelog and its fragments). It prints each document it
changed, and the citations it couldn't place (a file name that several
files share with different shifts) for a look by hand. Running it again
changes nothing.

Usage:
    tools/ci/spdx_headers.py               check; list each file missing them
    tools/ci/spdx_headers.py --fix         add them where they're missing
    tools/ci/spdx_headers.py --fix FILE... only those files
"""

import os
import re
import subprocess
import sys
from pathlib import Path

COPYRIGHT = "SPDX-FileCopyrightText: Copyright the OST contributors"
LICENSE = "SPDX-License-Identifier: MIT"

# Comment prefix by file suffix, or by file name for files without one.
SLASH = {".rs", ".qml", ".js", ".mjs", ".cjs", ".cpp", ".cc", ".h", ".hpp", ".frag", ".vert"}
HASH = {".py", ".sh", ".ps1", ".spec"}
HASH_NAMES = {"Justfile", "PKGBUILD", "rules"}
# Code that isn't OST's own: it keeps its upstream notices.
EXCLUDED = ("vendor/", "desktop/vendor/")
# How far down the header may sit (after a shebang, a blank line).
LOOK = 5
# Documents that describe one commit and keep its line numbers.
SNAPSHOTS = ("backlog/", "docs/parity/", "docs/research/", "docs/perf/", "docs/qa/", "CHANGELOG.md", "changelog.d/")
SNAPSHOT_NAMES = re.compile(r"(^|/)audit-\d{4}-\d{2}-\d{2}[^/]*\.md$")
# A line citation: a source file's path or name, then its lines ("12", "12-20",
# "12,40-44", "74, 1214, 1752", also across a line break).
CITATION = re.compile(
    r"(?<![\w./-])(?P<path>(?:[\w.-]+/)*[\w.-]+\.(?:rs|qml|mjs|cjs|js|cpp|cc|hpp|h|py|sh|frag|vert|ps1|spec))"
    r":(?P<lines>\d+(?:[-–]\d+)?(?:,\s*\d+(?:[-–]\d+)?)*)"
)
NUMBER = re.compile(r"\d+")


def comment_prefix(path):
    p = Path(path)
    if p.suffix in SLASH:
        return "//"
    if p.suffix in HASH or p.name in HASH_NAMES:
        return "#"
    if path.startswith(".github/workflows/") and p.suffix in {".yml", ".yaml"}:
        return "#"
    return None


# Build output and installed tools, skipped when there is no Git checkout.
PRUNE = {".git", "target", "node_modules", ".venv", "__pycache__"}


def tracked_files():
    """The files Git tracks; every file but build output where there's no
    Git (CI's containers check out without it)."""
    try:
        # Tracked files and new ones not yet added (but not ignored ones).
        run = subprocess.run(
            ["git", "-c", "safe.directory=*", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
            capture_output=True,
            check=False,
        )
    except OSError:  # no git installed
        run = None
    if run is not None and run.returncode == 0:
        return sorted({p for p in run.stdout.decode().split("\0") if p})
    found = []
    for root, dirs, names in os.walk("."):
        dirs[:] = sorted(d for d in dirs if d not in PRUNE and not (root == "./fuzz" and d in {"artifacts", "corpus"}))
        found += [os.path.relpath(os.path.join(root, n), ".") for n in names]
    return sorted(found)


def source_files(files):
    for path in files:
        if not path or path.startswith(EXCLUDED):
            continue
        prefix = comment_prefix(path)
        if prefix and Path(path).is_file():
            yield path, prefix


def has_header(text):
    head = text.splitlines()[:LOOK]
    return any(COPYRIGHT in line for line in head) and any(LICENSE in line for line in head)


def is_shebang(line, path):
    # Rust's #![attribute] isn't a shebang.
    return line.startswith("#!") and not (path.endswith(".rs") and line.startswith("#!["))


def with_header(text, path, prefix):
    """The text with the header, and how its old lines move: (from line, by)."""
    header = f"{prefix} {COPYRIGHT}\n{prefix} {LICENSE}\n"
    lines = text.splitlines(keepends=True)
    if lines and is_shebang(lines[0], path):
        return lines[0] + header + "".join(lines[1:]), (2, 2)
    # A blank line between the header and the file's own first comment or code.
    blank = "\n" if lines and lines[0].strip() else ""
    return header + blank + text, (1, 2 + len(blank))


def shift_citations(text, moved, by_name):
    """`text` with the cited lines of the moved files moved along; and the
    citations it couldn't place. A citation names a file by its path or by
    the end of it ("backend.rs" in untranslated.txt); `by_name` lists every
    source file by its name, so one that matches only files left as they
    were stays as it is."""
    unsure = []

    def place(path):
        if path in moved:
            return moved[path]
        shifts = {moved.get(p) for p in by_name.get(os.path.basename(path), ()) if p == path or p.endswith("/" + path)}
        if len(shifts) == 1:
            return shifts.pop()
        if len(shifts) > 1:
            unsure.append(path)
        return None

    def one(m):
        shift = place(m.group("path"))
        if shift is None:
            return m.group(0)
        start, by = shift
        lines = NUMBER.sub(lambda n: str(int(n.group(0)) + (by if int(n.group(0)) >= start else 0)), m.group("lines"))
        return f"{m.group('path')}:{lines}"

    return CITATION.sub(one, text), unsure


def living_documents(files):
    for path in files:
        if not path.endswith((".md", ".txt")) or path.startswith(EXCLUDED + SNAPSHOTS):
            continue
        if SNAPSHOT_NAMES.search(path) or not Path(path).is_file():
            continue
        yield path


def main(argv):
    fix = "--fix" in argv
    only = {os.path.normpath(a) for a in argv if not a.startswith("--")}
    files = tracked_files()
    missing = []
    moved = {}
    sources = list(source_files(files))
    for path, prefix in sources:
        if only and path not in only:
            continue
        text = Path(path).read_text(encoding="utf-8")
        if has_header(text):
            continue
        if fix:
            new, moved[path] = with_header(text, path, prefix)
            Path(path).write_text(new, encoding="utf-8")
            print(f"added: {path}")
        else:
            missing.append(path)
    if moved:
        by_name = {}
        for path, _ in sources:
            by_name.setdefault(os.path.basename(path), []).append(path)
        unsure = []
        for doc in living_documents(files):
            text = Path(doc).read_text(encoding="utf-8")
            new, doubtful = shift_citations(text, moved, by_name)
            unsure += [f"{doc}: {p}" for p in doubtful]
            if new != text:
                Path(doc).write_text(new, encoding="utf-8")
                print(f"citations moved: {doc}")
        for u in sorted(set(unsure)):
            print(f"::warning::{u}: several files have this name with different shifts; check its citations by hand")
    if missing:
        for path in missing:
            print(f"::error file={path},line=1::missing its copyright and licence header")
        print(
            f"\n{len(missing)} source file(s) lack OST's copyright and licence header.\n"
            "Put these two lines at the top of each (after a #! line, if any),\n"
            "in the file's comment syntax:\n\n"
            f"    // {COPYRIGHT}\n    // {LICENSE}\n\n"
            "(with # instead of // in Python, shell, YAML and the like), or run\n\n"
            "    python3 tools/ci/spdx_headers.py --fix\n\n"
            "which adds them. Files under vendor/ and desktop/vendor/ are exempt.",
            file=sys.stderr,
        )
        return 1
    if not fix:
        print("SPDX headers: every source file has its copyright and licence lines.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
