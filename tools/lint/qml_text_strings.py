#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""Tests that read QML as text, checked against a rename.

About 50 Rust tests (include_str!, .contains) and many node tests
(readFileSync, indexOf, includes) read QML files as text. A rename that
changes no behaviour makes them fail: #929 renamed backend reads to the
Backends registry and two account_files.rs asserts went red; lint round 3c
did the same to four node tests. qmllint and the QML tests don't see it;
only harness-tests or the node tests do, late.

For each .rs, .mjs or .js test that names QML files, this lists every string
literal (8 characters or more) that one of those QML files had at the base
and no longer has. A literal still in another QML file the test names is
only a notice: it may be that file's (backend_identity_mask_tests.rs lists
Main.qml's names next to CallWindow.qml's).

A JavaScript regular expression literal counts as the text it matches when
it is plain text apart from escapes (/backend\\.personalAccount\\n/ in
online_default.test.mjs). Any other (a class, a quantifier, an alternative,
an anchor, the i flag) isn't checked; the output gives their count, so the
gap stays in sight.

    tools/lint/qml_text_strings.py            # against the merge base with origin/main
    tools/lint/qml_text_strings.py --base REV # against REV

Exit 1 when a literal is gone, else 0. Fix such a test by the new spelling,
never by a looser check.
"""
import argparse
import glob
import os
import re
import subprocess
import sys
import warnings

warnings.simplefilter("ignore", DeprecationWarning)  # a \d in a test's regular expression literal

def unescape(raw):
    """A literal's text with its escapes read, or as written if they don't read."""
    if "\\" not in raw:
        return raw
    try:
        return raw.encode().decode("unicode_escape")
    except UnicodeDecodeError:
        return raw


def line_end(src, i):
    """The offset of the newline at or after i, or the end of src."""
    j = src.find("\n", i)
    return len(src) if j < 0 else j


def comment_end(src, i):
    """The offset after the block comment that starts at i."""
    j = src.find("*/", i + 2)
    return len(src) if j < 0 else j + 2


def rust_literals(src):
    """(offset, text) of each Rust string literal; skips comments, char literals and lifetimes,
    and reads raw strings, so a quote in a doc comment cannot shift the pairing."""
    i, n = 0, len(src)
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            i = line_end(src, i)
        elif src.startswith("/*", i):
            i = comment_end(src, i)
        elif c == "r" and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_")) and re.match(r'r#*"', src[i:]):
            hashes = re.match(r'r(#*)"', src[i:]).group(1)
            start = i + 2 + len(hashes)
            end = src.find('"' + hashes, start)
            end = n if end < 0 else end
            yield start, src[start:end]
            i = end + 1 + len(hashes)
        elif c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            # A line continuation (a backslash at a line's end) vanishes in Rust.
            yield i + 1, unescape(re.sub(r"\\\n\s*", "", src[i + 1:j]))
            i = j + 1
        elif c == "'":
            m = re.match(r"'(?:\\.[^']*|[^'\\])'", src[i:])
            i += m.end() if m else 1
        else:
            i += 1


# Where a "/" starts a regular expression literal rather than dividing: after
# one of these, or after a keyword that takes an operand.
REGEX_AFTER = "(,=:[!&|?{};+-*%<>~^"
REGEX_KEYWORD = re.compile(r"(?:return|typeof|case|in|of)\s*$")


def js_quoted(src, i):
    """(text, end) of the quoted string that starts at i."""
    j = i + 1
    while j < len(src) and src[j] != src[i] and src[j] != "\n":
        j += 2 if src[j] == "\\" else 1
    return unescape(src[i + 1:j]), j + 1


def js_template(src, i):
    """([(offset, text)] of the literal parts, end) of the template that starts at i."""
    n, parts = len(src), []
    j = seg = i + 1
    while j < n and src[j] != "`":
        if src[j] == "\\":
            j += 2
        elif src.startswith("${", j):
            parts.append((seg, src[seg:j]))
            depth, j = 1, j + 2
            while j < n and depth:
                depth += {"{": 1, "}": -1}.get(src[j], 0)
                j += 1
            seg = j
        else:
            j += 1
    parts.append((seg, src[seg:j]))
    return parts, j + 1


def js_regex_end(src, i):
    """The offset after the regular expression literal that starts at i."""
    j, in_class = i + 1, False
    while j < len(src) and src[j] != "\n":
        if src[j] == "\\":
            j += 2
            continue
        if src[j] == "[":
            in_class = True
        elif src[j] == "]":
            in_class = False
        elif src[j] == "/" and not in_class:
            break
        j += 1
    return j + 1


REGEX_ESCAPES = {"n": "\n", "t": "\t", "r": "\r"}
REGEX_META = set(".*+?()[]{}|^$")


def regex_text(body, flags):
    """The text a regular expression literal's body matches when it is plain text apart from
    escapes (\\. \\( \\n and the like), else None: a class, a quantifier, an alternative, an
    anchor or the i flag."""
    if "i" in flags:
        return None
    out, j = [], 0
    while j < len(body):
        c = body[j]
        if c == "\\":
            e = body[j + 1] if j + 1 < len(body) else ""
            if e in REGEX_ESCAPES:
                out.append(REGEX_ESCAPES[e])
            elif e and not e.isalnum():
                out.append(e)
            else:
                return None
            j += 2
        elif c in REGEX_META:
            return None
        else:
            out.append(c)
            j += 1
    return "".join(out)


def js_literals(src, skipped=None):
    """(offset, text) of each string literal and template segment in JavaScript, and of each
    regular expression literal (a / where an operand starts) that is plain text apart from
    escapes; skips comments. The offset of every other regular expression goes on `skipped`."""
    i, n, prev = 0, len(src), "("
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            i = line_end(src, i)
        elif src.startswith("/*", i):
            i = comment_end(src, i)
        elif c in "\"'":
            text, end = js_quoted(src, i)
            yield i + 1, text
            i, prev = end, "a"
        elif c == "`":
            parts, i = js_template(src, i)
            yield from parts
            prev = "a"
        elif c == "/" and (prev in REGEX_AFTER or REGEX_KEYWORD.search(src[max(0, i - 8):i])):
            end = k = js_regex_end(src, i)
            while k < n and src[k].isalpha():
                k += 1
            text = regex_text(src[i + 1:end - 1], src[end:k]) if src[end - 1:end] == "/" else None
            if text is not None:
                yield i + 1, text
            elif skipped is not None:
                skipped.append(i)
            i, prev = k, "a"
        else:
            if not c.isspace():
                prev = "a" if (c.isalnum() or c in "_$)]") else c
            i += 1


QML_NAME = re.compile(r"([A-Za-z0-9_]+\.(?:qml|mjs))\b")
TESTS = ("desktop/**/*.rs", "src/**/*.rs", "tools/**/*.rs",
         "desktop/tests/**/*.mjs", "desktop/tests/**/*.js", "tools/**/*.mjs", "tools/**/*.js")


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def default_base():
    """The PR's base: the first parent of a merge commit (CI checks out the
    PR merged onto its base), else the merge base with origin/main, else the
    parent commit (as tools/lint/task_refs.py)."""
    parents = git("rev-list", "--parents", "-n", "1", "HEAD").split()
    if len(parents) > 2:
        return parents[1]
    try:
        return git("merge-base", "HEAD", "origin/main").strip()
    except subprocess.CalledProcessError:
        return "HEAD^"


def lost(test_path, test_src, now, then, skipped=None):
    """([hits], [notices]) for one test file: `now(name)` and `then(name)`
    give a QML file's text in this tree and at the base. The regular
    expressions it doesn't read go on `skipped` as (path, line)."""
    names = sorted(set(QML_NAME.findall(test_src)))
    if not names:
        return [], []
    offsets = []
    literals = rust_literals(test_src) if test_path.endswith(".rs") else js_literals(test_src, offsets)
    hits, notices = [], []
    for offset, text in literals:
        if len(text) < 8:
            continue
        gone = [n for n in names if text in then(n) and text not in now(n)]
        if not gone:
            continue
        kept = [n for n in names if text in now(n)]
        line_no = test_src[:offset].count("\n") + 1
        line = f"{test_path}:{line_no}: {text[:100]!r} (gone from {', '.join(gone)}"
        if kept:
            notices.append(line + f"; still in {', '.join(kept)})")
        else:
            hits.append(line + ")")
    if skipped is not None:
        skipped += [(test_path, test_src[:o].count("\n") + 1) for o in offsets]
    return hits, notices


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--base", help="compare against this revision")
    a = ap.parse_args(argv)
    base = a.base or default_base()
    paths = {os.path.basename(p): p for p in glob.glob("desktop/qml/**/*", recursive=True)
             if p.endswith((".qml", ".mjs"))}
    here, there = {}, {}

    def now(n):
        if n not in here:
            here[n] = open(paths[n], encoding="utf-8", errors="replace").read() if n in paths else ""
        return here[n]

    def then(n):
        if n not in there:
            r = subprocess.run(["git", "show", f"{base}:{paths.get(n, 'desktop/qml/' + n)}"], capture_output=True)
            there[n] = r.stdout.decode(errors="replace") if r.returncode == 0 else ""
        return there[n]

    tests = sorted({p for pattern in TESTS for p in glob.glob(pattern, recursive=True)})
    hits, notices, skipped = [], [], []
    for path in tests:
        with open(path, encoding="utf-8", errors="replace") as f:
            h, n = lost(path, f.read(), now, then, skipped)
        hits += h
        notices += n
    for line in notices:
        print("notice: " + line)
    print(f"qml_text_strings: {len(skipped)} regular expression(s) in {len({p for p, _ in skipped})} test file(s) "
          "aren't plain text and aren't checked")
    if hits:
        print("\n".join(hits))
        print(f"qml_text_strings: {len(hits)} test string(s) a QML file no longer has (against {base[:12]}); "
              "fix the test by the new spelling")
        return 1
    print(f"qml_text_strings: every QML string the tests read is still there (against {base[:12]})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
