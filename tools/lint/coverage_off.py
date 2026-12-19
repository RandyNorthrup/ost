#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Check that OST's Rust test code stays out of the coverage figures.

The Coverage workflow measures app code only (docs/testing/coverage.md,
"Test code isn't measured"). Test code is left out in two ways:

- an item compiled only for tests (`#[cfg(test)]`, `#[cfg(all(test, ...))]`
  or the test server's `#[cfg(any(test, feature = "test-support"))]`) that
  is a module with a body, a function or an `impl` carries
  `#[cfg_attr(ost_coverage, coverage(off))]` in its attributes;
- a test-only module kept in a file of its own (`#[cfg(test)] mod x;`)
  lives in a file the workflow's COVERAGE_TEST_CODE pattern leaves out by
  name (`*_tests.rs`, among others).

An item that misses both would quietly count as app code. This script
lists every such item and fails; with --fix it adds the attribute line
(the out-of-line modules it can't fix: rename the file or add it to
COVERAGE_TEST_CODE). `tools/lint/lint.sh cov` runs it, and CI's Lint job.

A program built only with a test-only feature (a Cargo `[[bin]]` whose
`required-features` are all TEST_ONLY_FEATURES, such as
tools/mock-services) is test code as a whole: COVERAGE_TEST_CODE leaves
its folder out by name. The other way round is checked too: a Rust file
outside the measured crates' sources that the pattern leaves out must be
such a program's.
"""

import argparse
import os
import re
import sys
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# The crates the Coverage workflow measures.
SOURCE_DIRS = ("src", "desktop/src", "vfx/src")
# Their manifests, whose [[bin]] targets may live elsewhere (tools/).
MANIFESTS = ("Cargo.toml", "desktop/Cargo.toml", "vfx/Cargo.toml")
WORKFLOW = ".github/workflows/coverage.yml"
ATTR = "#[cfg_attr(ost_coverage, coverage(off))]"

# An item's cfg attribute on a line of its own.
CFG = re.compile(r"^(\s*)#\[cfg\((.*)\)\]\s*$")
# Features no release build ever enables (release.yml, desktop/packaging:
# build-deb.sh's debian/rules, the rpm spec, the AppImage and tarball from the
# .deb build, the Flatpak manifest and the AUR PKGBUILD build ost-desktop
# with its default features and teams-cli with `audio`): code compiled only
# with them is test code, as `test` is.
TEST_ONLY_FEATURES = ("test-support", "test-harness", "dev-hooks", "fuzzing")
# Lines that may sit between an item's cfg and the item itself.
ATTRIBUTE = re.compile(r"^\s*(#\[|///|//!)")
VIS = r"(pub(\([^)]*\))?\s+)?"
# An item `coverage(off)` applies to: a function, an impl, a module with a
# body.
COVERABLE = re.compile(r"^\s*" + VIS + r"((async|const|unsafe)\s+)*(fn\s|impl\b|mod\s+\w+\s*\{)")
# A module in a file of its own.
OUT_OF_LINE = re.compile(r"^\s*" + VIS + r"mod\s+(\w+)\s*;")
PATH_ATTR = re.compile(r'^\s*#\[path\s*=\s*"([^"]+)"\]')


def top_level_args(s):
    """The comma-separated arguments of a cfg predicate's list, nested
    lists and strings kept whole."""
    args, depth, quoted, cur = [], 0, False, ""
    for c in s:
        if c == '"':
            quoted = not quoted
        elif not quoted and c == "(":
            depth += 1
        elif not quoted and c == ")":
            depth -= 1
        if c == "," and depth == 0 and not quoted:
            args.append(cur.strip())
            cur = ""
        else:
            cur += c
    if cur.strip():
        args.append(cur.strip())
    return args


def tests_only(predicate):
    """Whether a cfg predicate compiles its item for tests only: `test`, a
    feature no release enables (TEST_ONLY_FEATURES), `all(...)` with one of
    those, or `any(...)` of only those. (`any(test, <a real build>)` is app
    code in that build.)"""
    p = predicate.strip()
    if p == "test" or re.fullmatch(r'feature\s*=\s*"([^"]+)"', p) and p.split('"')[1] in TEST_ONLY_FEATURES:
        return True
    if p.startswith("all(") and p.endswith(")"):
        return any(tests_only(a) for a in top_level_args(p[4:-1]))
    if p.startswith("any(") and p.endswith(")"):
        args = top_level_args(p[4:-1])
        return bool(args) and all(tests_only(a) for a in args)
    return False


def test_cfg(line):
    """The indent of a test-only cfg line, or None."""
    m = CFG.match(line)
    return m.group(1) if m and tests_only(m.group(2)) else None


def test_code_pattern(workflow_text):
    """COVERAGE_TEST_CODE's pattern, read from the workflow."""
    m = re.search(r"^\s*COVERAGE_TEST_CODE:\s*'([^']+)'", workflow_text, re.M)
    if not m:
        raise SystemExit(f"coverage_off: no COVERAGE_TEST_CODE in {WORKFLOW}")
    return re.compile(m.group(1))


def module_file(rel_path, name, path_attr):
    """The file of `mod name;` declared in `rel_path` (Rust's rules for a
    crate root, a mod.rs, or any other file; #[path] relative to the
    declaring file's directory)."""
    here = os.path.dirname(rel_path)
    if path_attr:
        return os.path.normpath(os.path.join(here, path_attr))
    base = os.path.basename(rel_path)
    if base in ("lib.rs", "main.rs", "mod.rs"):
        return os.path.join(here, name + ".rs")
    return os.path.join(here, base[: -len(".rs")], name + ".rs")


def check_text(rel_path, text, test_code):
    """Findings in one file: (line number, message) for each test-only item
    that would be measured. `test_code` is COVERAGE_TEST_CODE's pattern."""
    lines = text.split("\n")
    findings = []
    for i, line in enumerate(lines):
        if test_cfg(line) is None:
            continue
        # The item's whole attribute block: the attributes and doc comments
        # just above the cfg and those between it and the item.
        start = i
        while start > 0 and ATTRIBUTE.match(lines[start - 1]):
            start -= 1
        j = i + 1
        while j < len(lines) and ATTRIBUTE.match(lines[j]):
            j += 1
        if j >= len(lines):
            continue
        block = lines[start:j]
        item = lines[j]
        if COVERABLE.match(item):
            if not any("coverage(off)" in b for b in block):
                findings.append(
                    (
                        i + 1,
                        f"test-only `{item.strip()[:60]}` would count as app code: "
                        f"add `{ATTR}` on the line after `{line.strip()}`",
                    )
                )
            continue
        m = OUT_OF_LINE.match(item)
        if m:
            path_attr = next((p.group(1) for p in map(PATH_ATTR.match, block) if p), None)
            target = module_file(rel_path, m.group(3), path_attr)
            # (llvm-cov matches the pattern against absolute paths.)
            if not test_code.search("/" + target.replace(os.sep, "/")):
                findings.append(
                    (
                        i + 1,
                        f"test-only module file {target} would count as app code: name it *_tests.rs "
                        f"or add it to COVERAGE_TEST_CODE in {WORKFLOW}",
                    )
                )
    return findings


def fix_text(text):
    """`text` with the attribute added after each test cfg whose coverable
    item lacks it."""
    lines = text.split("\n")
    out = []
    for i, line in enumerate(lines):
        out.append(line)
        indent = test_cfg(line)
        if indent is None:
            continue
        start = i
        while start > 0 and ATTRIBUTE.match(lines[start - 1]):
            start -= 1
        j = i + 1
        while j < len(lines) and ATTRIBUTE.match(lines[j]):
            j += 1
        if j < len(lines) and COVERABLE.match(lines[j]):
            if not any("coverage(off)" in b for b in lines[start:j]):
                out.append(indent + ATTR)
    return "\n".join(out)


def test_only_bins(root):
    """Each [[bin]] target's folder (relative to `root`) with whether the
    program is test code: built only with features no release enables."""
    bins = []
    for manifest in MANIFESTS:
        path = os.path.join(root, manifest)
        if not os.path.exists(path):
            continue
        with open(path, "rb") as f:
            data = tomllib.load(f)
        for b in data.get("bin", []):
            if "path" not in b:
                continue
            folder = os.path.normpath(os.path.join(os.path.dirname(manifest), os.path.dirname(b["path"])))
            needs = b.get("required-features", [])
            test_only = bool(needs) and all(n.split("/")[-1] in TEST_ONLY_FEATURES for n in needs)
            bins.append((folder, test_only))
    return bins


def check_left_out_programs(root, test_code):
    """Findings for the Rust files outside SOURCE_DIRS that COVERAGE_TEST_CODE
    leaves out: each must belong to a test-only program (test_only_bins), or
    the pattern hides app code."""
    test_folders = {f for f, test_only in test_only_bins(root) if test_only}
    findings = []
    for top in ("tools",):
        for dirpath, _, files in os.walk(os.path.join(root, top)):
            for name in sorted(files):
                rel = os.path.relpath(os.path.join(dirpath, name), root)
                if not name.endswith(".rs") or not test_code.search("/" + rel.replace(os.sep, "/")):
                    continue
                folder = os.path.dirname(rel)
                if not any(folder == f or folder.startswith(f + os.sep) for f in test_folders):
                    findings.append(
                        f"{rel}: COVERAGE_TEST_CODE leaves it out, but no [[bin]] built only with "
                        f"test-only features ({', '.join(TEST_ONLY_FEATURES)}) lives there"
                    )
    return findings


def rust_files(root):
    for d in SOURCE_DIRS:
        for dirpath, _, files in os.walk(os.path.join(root, d)):
            for f in sorted(files):
                # Files of tests are left out by name as a whole.
                if f.endswith(".rs") and not f.endswith("_tests.rs"):
                    yield os.path.relpath(os.path.join(dirpath, f), root)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--fix", action="store_true", help="add the missing attribute lines")
    parser.add_argument("--root", default=ROOT, help="the repository (default: this one)")
    args = parser.parse_args(argv)
    with open(os.path.join(args.root, WORKFLOW)) as f:
        test_code = test_code_pattern(f.read())
    total = 0
    for rel in sorted(rust_files(args.root)):
        path = os.path.join(args.root, rel)
        with open(path) as f:
            text = f.read()
        if args.fix:
            fixed = fix_text(text)
            if fixed != text:
                with open(path, "w") as f:
                    f.write(fixed)
                text = fixed
        for line_no, message in check_text(rel, text, test_code):
            print(f"{rel}:{line_no}: {message}")
            total += 1
    for message in check_left_out_programs(args.root, test_code):
        print(message)
        total += 1
    if total:
        print(
            f"::error::{total} test-only item(s) would be measured as app code "
            '(docs/testing/coverage.md, "Test code isn\'t measured"); '
            "tools/lint/coverage_off.py --fix adds the attribute"
        )
        return 1
    print("coverage_off: every test-only item is left out of coverage")
    return 0


if __name__ == "__main__":
    sys.exit(main())
