#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Every source file of OST's own starts with its copyright and licence.

The two lines (REUSE/SPDX style, in the file's comment syntax):

    SPDX-FileCopyrightText: Copyright the OST contributors
    SPDX-License-Identifier: MIT

go at the top of the file, after a shebang line if there is one. Third-party
code kept in the tree (vendor/, desktop/vendor/) keeps its own notices and
isn't checked.

Usage:
    tools/ci/spdx_headers.py           check; list each file missing them
    tools/ci/spdx_headers.py --fix     add them where they're missing
    tools/ci/spdx_headers.py --fix FILE...   only those files
"""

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


def comment_prefix(path):
    p = Path(path)
    if p.suffix in SLASH:
        return "//"
    if p.suffix in HASH or p.name in HASH_NAMES:
        return "#"
    if path.startswith(".github/workflows/") and p.suffix in {".yml", ".yaml"}:
        return "#"
    return None


def source_files():
    out = subprocess.run(["git", "-c", "safe.directory=*", "ls-files", "-z"], capture_output=True, check=True).stdout
    for path in out.decode().split("\0"):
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
    header = f"{prefix} {COPYRIGHT}\n{prefix} {LICENSE}\n"
    lines = text.splitlines(keepends=True)
    if lines and is_shebang(lines[0], path):
        return lines[0] + header + "".join(lines[1:])
    # A blank line between the header and the file's own first comment or code.
    return header + ("\n" if lines and lines[0].strip() else "") + text


def main(argv):
    fix = "--fix" in argv
    only = {a for a in argv if not a.startswith("--")}
    missing = []
    for path, prefix in source_files():
        if only and path not in only:
            continue
        text = Path(path).read_text(encoding="utf-8")
        if has_header(text):
            continue
        if fix:
            Path(path).write_text(with_header(text, path, prefix), encoding="utf-8")
            print(f"added: {path}")
        else:
            missing.append(path)
    if missing:
        for path in missing:
            print(f"::error file={path},line=1::missing its copyright and licence header")
        print(
            f"\n{len(missing)} source file(s) lack OST's copyright and licence header.\n"
            "Put these two lines at the top of each (after a #! line, if any),\n"
            "in the file's comment syntax:\n\n"
            f"    // {COPYRIGHT}\n    // {LICENSE}\n\n"
            f"(with # instead of // in Python, shell, YAML and the like), or run\n\n"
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
