#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Task files name no later task (TASK-0810).

AGENTS.md, "Task Requirements": "**Never** reference future tasks (only tasks
with id < current task id)". A backlog task file
(backlog/tasks/task-NNNN - Title.md) whose added or changed lines name
TASK-M with M greater than NNNN fails the check; a task naming its own id
isn't a future task. Only the lines a change adds are checked, against the
base it's compared with:

    tools/lint/task_refs.py            # against the merge base with origin/main
    tools/lint/task_refs.py --base REV # against REV (CI: the PR's base)
    tools/lint/task_refs.py --all      # report every such mention on HEAD

Known, accepted: Done tasks' history keeps the forward references written
before this check: 528 mentions in 203 task files on main on 2026-12-14
(exact TASK-N ids; a looser count that also took lowercase file paths gave
538), mostly "moved to TASK-N" follow-up notes. They aren't rewritten (the
coordinator's decision) and don't fail the check unless a line holding one
is edited; the still-open tasks were reworded instead. `--all` prints the
current count.
"""
import argparse
import re
import subprocess
import sys

# Task ids are numbers, or dotted for subtasks (task-0001.02): compared as
# number sequences, so 0001 < 0001.02 < 0001.03 < 0002.
TASK_FILE = re.compile(r"^backlog/tasks/task-(\d+(?:\.\d+)*) - .*\.md$")
REF = re.compile(r"\bTASK-(\d+(?:\.\d+)*)\b")


def task_id(text):
    """A task id ("0001.02") as a comparable tuple ((1, 2))."""
    return tuple(int(p) for p in text.split("."))


def show_id(tid):
    return ".".join([f"{tid[0]:04d}"] + [f"{p:02d}" for p in tid[1:]])


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout


def later_refs(own, line):
    """The higher-numbered task ids a line names (in order, once each), for a
    task whose id is `own` (a tuple, or an int for a plain id)."""
    own = own if isinstance(own, tuple) else (own,)
    out = []
    for m in REF.finditer(line):
        n = task_id(m.group(1))
        if n > own and n not in out:
            out.append(n)
    return out


def unquote(name):
    """A path git quoted C-style (octal escapes for UTF-8 bytes)."""
    raw = name.encode("latin-1", "backslashreplace").decode("unicode_escape")
    return raw.encode("latin-1").decode("utf-8", "replace")


def added_lines(diff):
    """(path, line number, text) for each added line of a `git diff -U0`."""
    path, lineno = None, 0
    for raw in diff.splitlines():
        if raw.startswith("+++ "):
            # git ends the path with a tab when it holds a space, and quotes
            # it (C-style) when it holds unusual characters.
            name = raw[4:].rstrip("\t")
            if name.startswith('"') and name.endswith('"'):
                name = unquote(name[1:-1])
            path = name[2:] if name.startswith("b/") else None
        elif raw.startswith("@@"):
            m = re.search(r"\+(\d+)", raw)
            lineno = int(m.group(1)) if m else 0
        elif raw.startswith("+") and path is not None:
            yield path, lineno, raw[1:]
            lineno += 1


def violations(diff):
    found = []
    for path, lineno, text in added_lines(diff):
        m = TASK_FILE.match(path)
        if not m:
            continue
        for n in later_refs(task_id(m.group(1)), text):
            found.append((path, lineno, n))
    return found


def default_base():
    """The PR's base: the first parent of a merge commit (CI checks out the
    PR merged onto its base), else the merge base with origin/main, else the
    parent commit."""
    parents = git("rev-list", "--parents", "-n", "1", "HEAD").split()
    if len(parents) > 2:
        return parents[1]
    try:
        return git("merge-base", "HEAD", "origin/main").strip()
    except subprocess.CalledProcessError:
        return "HEAD^"


def report_all():
    count, files = 0, 0
    for path in git("ls-files", "backlog/tasks").splitlines():
        m = TASK_FILE.match(path)
        if not m:
            continue
        with open(path, encoding="utf-8") as f:
            n = sum(len(later_refs(task_id(m.group(1)), line)) for line in f)
        count += n
        files += bool(n)
    print(f"task_refs: {count} mentions of a later task in {files} task files (history; see the module's docs)")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--base", help="compare against this revision")
    ap.add_argument("--all", action="store_true", help="report every mention on HEAD")
    a = ap.parse_args(argv)
    if a.all:
        report_all()
        return 0
    base = a.base or default_base()
    # Renames are followed, so a renamed task file's unchanged lines aren't
    # "added" (its accepted history stays accepted).
    diff = git("diff", "-U0", "--find-renames", "--no-color", base, "HEAD", "--", "backlog/tasks")
    bad = violations(diff)
    for path, lineno, n in bad:
        print(f"{path}:{lineno}: names TASK-{show_id(n)}, a later task "
              "(AGENTS.md: never reference future tasks, only tasks with id < current task id)")
    if bad:
        return 1
    print(f"task_refs: no added task-file line names a later task (against {base[:12]})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
