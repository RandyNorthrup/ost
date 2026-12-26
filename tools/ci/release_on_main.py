#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""After a merge-back: is everything a release fixed and tested still on main?

    release_on_main.py <release> <result> <range> [--list FILE]

release: the release's ref (v0.6.8). result: the merge-back's result (the merge commit,
or main when nothing is merged yet). range: the release's own commits, from the last
release merged into main (v0.6.7..v0.6.8).

A merge-back resolved for main's side can drop a release's fix and its test with nothing
failing: merge 6c23abc61 (0.6.4 into main) kept main's older chat_names_left over TASK-1031's.
Two checks make such a loss visible:

1. Every test name of the release (Rust #[test] and #[tokio::test] functions, QML test_
   functions, node test() titles) is in the result, or the list names it with the commit
   on main that replaced it. That commit must be in the result's history and not the
   release's own (after a merge-back, the release's commits are in the result's history too).
2. Per release commit in the range: the app-code lines it added that the release still
   has outside block comments, but that are nowhere in the result's app code, are counted.
   A merge in the range counts what it added in resolving (its --remerge-diff). From 5 up,
   the commit needs a line in the list: what replaced it, or that it is lost. Block comments
   are found by their marks alone: a "/*" inside a string (a glob) hides the lines up to the
   next "*/" on both sides.

The list (tools/ci/release_on_main.tsv), tab-separated, # starts a comment:
    commit  <sha>   replaced|lost   <what replaced it, or where it comes back>
    test    <name>  <commit on main>        <why: renamed, rewritten, removed>

Exit 0: all accounted for; 1: something is missing and not in the list (listed); 2: usage.
"""
import os
import re
import subprocess
import sys

APP_DIRS = ("src/", "desktop/src/", "desktop/qml/")
APP_EXT = (".rs", ".qml", ".mjs", ".js", ".cpp", ".h")
LIMIT = 5
RUST = re.compile(
    # Between the attribute and the fn: other attributes and comments. A block comment is read one way
    # only, so a run of "*//*" can't be split many ways (CodeQL py/redos on #1073).
    r"#\[(?:tokio::)?test(?:\([^)]*\))?\](?:\s|#\[[^\]]*\]|//[^\n]*\n|/\*(?:[^*]|\*(?!/))*\*/)*(?:pub(?:\([^)]*\))?\s+)?"
    r"(?:async\s+)?fn\s+(\w+)"
)
QML = re.compile(r"function\s+(test_\w+)\s*\(")
NODE = re.compile(r"""\btest\(\s*(['"`])(.+?)\1""")


class Git:
    def __init__(self, repo):
        self.repo = repo

    def run(self, *args, ok=(0,)):
        p = subprocess.run(["git", "-C", self.repo, *args], capture_output=True, text=True)
        if p.returncode not in ok:
            raise SystemExit(f"release_on_main: git {' '.join(args)}: {p.stderr.strip()}")
        return p

    def out(self, *args):
        return self.run(*args).stdout

    def files(self, ref):
        return self.out("ls-tree", "-r", "--name-only", ref).splitlines()

    def blobs(self, ref, paths):
        """The text of each path at ref, read in one git cat-file --batch."""
        if not paths:
            return {}
        query = "".join(f"{ref}:{p}\n" for p in paths)
        p = subprocess.run(
            ["git", "-C", self.repo, "cat-file", "--batch"], input=query.encode(), capture_output=True, check=True
        )
        data, at, out = p.stdout, 0, {}
        for path in paths:
            nl = data.index(b"\n", at)
            head = data[at:nl].split()
            at = nl + 1
            if len(head) < 3 or head[1] != b"blob":
                continue
            size = int(head[2])
            out[path] = data[at : at + size].decode("utf-8", "replace")
            at += size + 1
        return out

    def on(self, commit, ref):
        return self.run("merge-base", "--is-ancestor", commit, ref, ok=(0, 1, 128)).returncode == 0


# What is a test or the live-test harness, by name; the rest of APP_DIRS is the app, also
# where "test" is part of a name (AudioTestDialog.qml, TestCallReport.qml, test_tone.rs).
NOT_APP = re.compile(
    r"(^|/)(tests?|testdata)/"  # test folders
    r"|_tests?\.rs$|\.test\.mjs$|Test\.qml$|_test\.qml$"  # test files
    r"|(^|/)test_support\.rs$"
    r"|(^|/)HarnessMode_|(^|/)Harness[A-Z]\w*\.qml$|(^|/)harness_\w+\.(rs|js)$"  # the harness
)


def is_app(path):
    return path.startswith(APP_DIRS) and path.endswith(APP_EXT) and not NOT_APP.search(path)


def test_names(git, ref):
    kinds = {".rs": ("rust", RUST), ".qml": ("qml", QML), ".mjs": ("node", NODE), ".js": ("node", NODE)}
    paths = [f for f in git.files(ref) if os.path.splitext(f)[1] in kinds and not f.startswith("backlog/")]
    names = {}  # (kind, name) -> [path], one per test: tests in different files can share a name
    for path, text in git.blobs(ref, paths).items():
        kind, rx = kinds[os.path.splitext(path)[1]]
        for m in rx.finditer(code_only(text)):  # (a test commented out isn't one)
            names.setdefault((kind, m.group(2) if kind == "node" else m.group(1)), []).append(path)
    return names


# A block comment, read one way only (as in RUST). Its lines aren't app code; a line starting with
# "*" outside one is (*slot = None; in Rust or C++).
BLOCK_COMMENT = re.compile(r"/\*(?:[^*]|\*(?!/))*\*/")
# Comments in one left-to-right pass, whichever starts first: a "/*" inside a // comment
# (`desktop/tests/*.test.mjs`) is that comment's, a "//" inside a block comment the block's.
# A "//" right after ":" is an address ("file://"), not a comment.
COMMENT = re.compile(BLOCK_COMMENT.pattern + r"|(?<!:)//[^\n]*")


def trivial(line):
    return len(line) < 8 or line.startswith("//") or re.fullmatch(r"[\s{}()\[\];,]*", line)


def code_only(text):
    """text without its comments, as many lines as before: block comments and // comments taken
    out (a block comment's lines left empty). Every reader of a file's text (the test patterns
    and the line inventories, on both sides) reads this, never the raw text."""
    return COMMENT.sub(lambda m: "\n" * m.group(0).count("\n"), text)


def code_lines(text):
    """The stripped lines of code_only(text)."""
    return {x.strip() for x in code_only(text).splitlines()}


def lines_nowhere(git, release, result, commit, result_lines, release_text, merge=False):
    """The app-code lines commit added that release still has, outside its block comments, and result
    has nowhere. A merge's lines are those it added in resolving (its --remerge-diff)."""
    found, path = [], None
    how = ["--remerge-diff"] if merge else []
    for line in git.out("show", "--format=", "-U0", "--no-renames", *how, commit).splitlines():
        if line.startswith("+++ "):
            path = line[6:] if line.startswith("+++ b/") else None
            continue
        if not (path and is_app(path) and line.startswith("+")):
            continue
        s = COMMENT.sub("", line[1:]).strip()  # (an added line read as the files are)
        if trivial(s) or s in result_lines:
            continue
        if path not in release_text:
            release_text[path] = code_lines(git.blobs(release, [path]).get(path, ""))
        if s in release_text[path]:
            found.append((path, s))
    return found


def read_list(path):
    commits, tests = {}, {}
    if not os.path.exists(path):
        return commits, tests
    with open(path, encoding="utf-8") as f:
        for n, raw in enumerate(f, 1):
            line = raw.rstrip("\n")
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            cols = line.split("\t")
            if cols[0] == "commit" and len(cols) >= 4 and cols[2] in ("replaced", "lost"):
                commits[cols[1]] = cols[2:]
            elif cols[0] == "test" and len(cols) >= 4:
                tests[cols[1]] = cols[2:]
            else:
                raise SystemExit(f"release_on_main: {path}:{n}: not 'commit<TAB>sha<TAB>replaced|lost<TAB>why' "
                                 "or 'test<TAB>name<TAB>commit<TAB>why'")
    return commits, tests


def listed(commits, sha):
    return next((v for k, v in commits.items() if sha.startswith(k) or k.startswith(sha)), None)


def main(argv):
    args, list_path = [], os.path.join(os.path.dirname(os.path.abspath(__file__)), "release_on_main.tsv")
    it = iter(argv)
    for a in it:
        if a == "--list":
            list_path = next(it, None)
        else:
            args.append(a)
    if len(args) != 3 or list_path is None or ".." not in args[2]:
        print(__doc__.strip().split("\n\n")[1], file=sys.stderr)
        return 2
    release, result, rng = args
    git = Git(os.environ.get("RELEASE_ON_MAIN_REPO", "."))
    commits, tests = read_list(list_path)
    bad = 0

    have, want = test_names(git, result), test_names(git, release)
    # By number, not by file: a (kind, name) the result has fewer times than the release is
    # missing; a test moved to another file (files get split) still counts.
    missing = sorted(k for k in want if len(have.get(k, [])) < len(want[k]))
    count = lambda names: sum(map(len, names.values()))  # noqa: E731
    print(f"tests: {count(want)} in {release}, {count(have)} in {result}, {len(missing)} names fewer in {result}")
    for kind, name in missing:
        n_rel, n_res = len(want[(kind, name)]), len(have.get((kind, name), []))
        where = ", ".join(sorted(set(want[(kind, name)])))
        path = f"{where}; {n_rel} in the release, {n_res} in the result" if n_rel > 1 or n_res else where
        entry = tests.get(name)
        if entry is None:
            gone = "fewer in" if n_res else "not in"
            print(f"  MISSING {kind} test {name} ({path}): {gone} {result} and not in the list")
            bad += 1
        elif not git.on(entry[0], result) or git.on(entry[0], release):
            print(f"  MISSING {kind} test {name}: the list names {entry[0]}, which isn't main's own commit "
                  f"in {result}'s history")
            bad += 1
        else:
            print(f"  listed  {name}: {entry[0]} {entry[1]}")

    result_lines = set()
    for text in git.blobs(result, [f for f in git.files(result) if is_app(f)]).values():
        result_lines.update(code_lines(text))  # (as the release's: a line only in a comment isn't there)
    release_text = {}
    print(f"app code: per commit in {rng}, lines it added that {release} has and {result} has nowhere")
    merges = set(git.out("rev-list", "--merges", rng).split())
    for sha in git.out("rev-list", "--reverse", rng).split():
        lost = lines_nowhere(git, release, result, sha, result_lines, release_text, sha in merges)
        if sha in merges and not lost:
            continue  # (a merge counts only for what its resolution added: its remerge-diff)
        entry = listed(commits, sha)
        subject = git.out("log", "-1", "--format=%s", sha).strip()[:72]
        if len(lost) < LIMIT:
            state = "ok"
        elif entry:
            state = f"listed {entry[0]}: {entry[1]}"
        else:
            state = "MISSING: not in the list"
            bad += 1
        print(f"  {sha[:9]} {len(lost):4d}  {state}  ({subject})")
        if len(lost) >= LIMIT and not entry:
            for path, s in lost[:12]:
                print(f"      {path}: {s[:120]}")
    lost = [k for k, v in commits.items() if v[0] == "lost"]
    tail = f"; {len(lost)} listed as lost: {', '.join(lost)}" if lost else ""
    print(f"release_on_main: {'all accounted for' if not bad else f'{bad} not accounted for'}{tail}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
