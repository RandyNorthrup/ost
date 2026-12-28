#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Tests of tools/ci/ci_paths.py (TASK-1273): python3 -m unittest tools/ci/test_ci_paths.py"""

import json
import os
import re
import subprocess
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import ci_paths as cp  # noqa: E402

ALL = set(cp.FLAGS)

# The heavy jobs of ci.yml and the flag each runs on.
JOBS = {
    "audit": "audit",
    "userns-fork": "code",
    "fmt": "code",
    "js-test": "code",
    "lint": "code",
    "clippy": "rust",
    "build-test": "buildtest",
    "release-harness-off": "app",
    "deb-ubuntu-2610": "app",
}

# Strings the read scan below takes for a read of a repository file that aren't one (each
# with why): (the test file, the path the string resolves to).
NOT_READS = {
    ("tools/lint/test_task_refs.py", "backlog"): "a scratch repository's backlog/tasks",
    ("tools/ci/test_changelog.py", "changelog.d"): "a scratch checkout's changelog.d",
    ("tools/ci/test_changelog.py", "README.md"): "a scratch checkout's changelog.d/README.md",
    ("tools/ci/test_changelog.py", "Cargo.toml"): "a scratch checkout's Cargo.toml",
    ("tools/ci/test_changelog.py", "CHANGELOG.md"): "a scratch checkout's CHANGELOG.md",
}


def fixtures():
    with open(os.path.join(HERE, "ci_paths_fixtures.json"), encoding="utf-8") as f:
        return json.load(f)["prs"]


def git_files():
    """The repository's files: spdx_headers.tracked_files(), which falls back to the file
    system (without build output) where there is no Git, as in CI's Lint container."""
    import spdx_headers  # (beside this file)

    here = os.getcwd()
    os.chdir(ROOT)
    try:
        return spdx_headers.tracked_files()
    finally:
        os.chdir(here)


def flags_for(path):
    """A file's flags; a folder's are those of a file in it."""
    if os.path.isdir(os.path.join(ROOT, path)):
        path += "/x"
    return set(cp.classify([path]))


class Rules(unittest.TestCase):
    def test_nothing_to_go_by_runs_everything(self):
        self.assertEqual(set(cp.classify([])), ALL)
        self.assertEqual(set(cp.classify([""])), ALL)

    def test_unknown_paths_run_everything(self):
        for p in ("no-such-folder/file", "odd.txt", ".gitattributes", "tools/new-tool/x.sh"):
            self.assertEqual(set(cp.classify([p])), ALL, p)

    def test_the_rules_and_workflows_run_everything(self):
        for p in (
            ".github/workflows/ci.yml",
            ".github/workflows/codeql.yml",
            ".github/dependabot.yml",
            "tools/ci/ci_paths.py",
            "tools/ci/test_ci_paths.py",
            "tools/ci/ci_paths_fixtures.json",
        ):
            self.assertEqual(set(cp.classify(["backlog/tasks/task-1 - x.md", p])), ALL, p)

    def test_documents_alone_run_nothing_heavy(self):
        self.assertEqual(
            set(
                cp.classify(
                    [
                        "backlog/tasks/task-0043 - Teams-hover-bar-\u00b7\u00b7\u00b7.md",
                        "docs/calls.md",
                        "changelog.d/TASK-1.fixed.md",
                        "AGENTS.md",
                    ]
                )
            ),
            set(),
        )

    def test_documents_builds_and_tests_read_are_code(self):
        for p in (
            "README.md",
            "docs/desktop.md",
            "docs/help/index.md",
            "docs/security/cbom.cdx.json",
            "docs/security/vex/triage.json",
            "desktop/THIRD-PARTY-NOTICES.md",
            "THIRD-PARTY-NOTICES-teams-cli.md",
            "desktop/assets/NOTICE.md",
        ):
            self.assertEqual(set(cp.classify([p])), ALL, p)
        self.assertLessEqual({"code", "buildtest"}, set(cp.classify(["CHANGELOG.md"])))

    def test_qml_keeps_build_and_test_and_the_package(self):
        self.assertEqual(
            set(cp.classify(["desktop/qml/Main.qml", "desktop/tests/tst_x.qml"])), {"code", "app", "buildtest"}
        )

    def test_rust_runs_everything(self):
        for p in (
            "src/lib.rs",
            "desktop/src/main.rs",
            "Cargo.lock",
            "fuzz/Cargo.toml",
            "desktop/build.rs",
            "desktop/src/a11ypress.cpp",
            "deny.toml",
            ".cargo/audit.toml",
        ):
            self.assertEqual(set(cp.classify(["desktop/qml/Main.qml", p])), ALL, p)

    def test_lint_tools_run_lint_only(self):
        self.assertEqual(set(cp.classify(["tools/lint/qml_nested_taps.py", "tools/dev/cloud-setup.sh"])), {"code"})

    def test_command_line_takes_nul_separated_names(self):
        names = "backlog/tasks/task-0067 - Meeting-timer-as-Teams-More-\u25b8-Timer.md\0docs/x.md\0"
        out = subprocess.run(
            [sys.executable, os.path.join(HERE, "ci_paths.py")], input=names.encode(), capture_output=True, check=True
        ).stdout.decode()
        self.assertEqual(out.split(), [f"{f}=false" for f in cp.FLAGS])
        out = subprocess.run(
            [sys.executable, os.path.join(HERE, "ci_paths.py")], input=b"", capture_output=True, check=True
        ).stdout.decode()
        self.assertEqual(out.split(), [f"{f}=true" for f in cp.FLAGS])


class Fixtures(unittest.TestCase):
    """The last 80 merged pull requests: the flags they get, and rules that hold whatever the
    classifier says (a classifier that answers "documents only" for everything fails here)."""

    def test_each_gets_its_flags(self):
        for pr in fixtures():
            self.assertEqual(sorted(cp.classify(pr["files"])), pr["expect"], f"#{pr['pr']}")

    def test_what_must_hold(self):
        prs = fixtures()
        self.assertEqual(len(prs), 80)
        for pr in prs:
            got, files, name = set(cp.classify(pr["files"])), pr["files"], f"#{pr['pr']}"
            if any(re.search(r"\.rs$|(^|/)Cargo\.(toml|lock)$", p) for p in files):
                self.assertEqual(got, ALL, name)
            if any(p.startswith((".github/", "tools/ci/", "src/", "desktop/src/")) for p in files):
                self.assertEqual(got, ALL, name)
            if any(p.startswith("desktop/qml/") for p in files):
                self.assertLessEqual({"code", "app", "buildtest"}, got, name)
            if any(p.startswith("desktop/tests/") for p in files):
                self.assertLessEqual({"code", "buildtest"}, got, name)
            if any(
                not p.startswith(("backlog/", "docs/", "changelog.d/")) and not re.fullmatch(r"[A-Z_]+\.md", p)
                for p in files
            ):
                self.assertIn("code", got, name)
        # Some of each kind, so the fixtures keep testing every kind.
        kinds = [frozenset(pr["expect"]) for pr in prs]
        self.assertGreater(kinds.count(frozenset()), 5)
        self.assertGreater(kinds.count(frozenset({"code", "app", "buildtest"})), 5)
        self.assertGreater(kinds.count(frozenset(ALL)), 5)


class Workflow(unittest.TestCase):
    """Every heavy job of ci.yml runs on its flag, and every file it names gets that flag."""

    def jobs(self):
        with open(os.path.join(ROOT, ".github", "workflows", "ci.yml"), encoding="utf-8") as f:
            text = f.read()
        body = text.split("\njobs:\n", 1)[1]
        out, name = {}, None
        for line in body.split("\n"):
            m = re.match(r"  ([a-z0-9-]+):$", line)
            if m:
                name = m.group(1)
                out[name] = []
            elif name:
                out[name].append(line)
        return out

    def test_each_heavy_job_runs_on_its_flag(self):
        jobs = self.jobs()
        for job, flag in JOBS.items():
            ifs = [line.strip() for line in jobs[job] if re.match(r"    if: ", line)]
            self.assertEqual(ifs, [f"if: needs.changes.outputs.{flag} == 'true'"], job)

    def test_documents_keep_their_own_checks(self):
        # code=false skips Lint, so "Changed files" runs the checks the documents have
        # there: task references and changelog fragments always, SPDX headers then.
        steps = "\n".join(self.jobs()["changes"])
        self.assertIn("run: sh tools/lint/lint.sh tasks\n", steps)
        self.assertIn("run: sh tools/lint/lint.sh changelog\n", steps)
        self.assertRegex(
            steps,
            r"\n        if: steps\.diff\.outputs\.code == 'false'\n        run: sh tools/lint/lint\.sh spdx\n",
        )

    def test_the_files_each_job_names_get_its_flag(self):
        jobs = self.jobs()
        path = re.compile(
            r"(?<![\w$/.-])((?:tools|desktop|docs|src|tests|fuzz|contrib|vendor|vfx|examples)"
            r"/[\w./+-]*[\w+-])"
        )
        checked = 0
        for job, flag in JOBS.items():
            for line in jobs[job]:
                for p in path.findall(line.split(" #", 1)[0]):
                    if os.path.exists(os.path.join(ROOT, p)):
                        checked += 1
                        self.assertIn(flag, flags_for(p), f"{job} names {p}")
        self.assertGreater(checked, 30)


# Reads in tests: a string on a line that reads a file, resolved against the test's own
# folder, its crate's folder and the repository root.
READ_LINE = {
    "rust": re.compile(
        r"include_(str|bytes)!|read_to_string|fs::read|File::open|Path::new|PathBuf::from|"
        r"\.join\(|CARGO_MANIFEST_DIR|read_dir"
    ),
    "node": re.compile(r"readFileSync|readFile|readdirSync|new URL\(|path\.(join|resolve)|existsSync"),
    "python": re.compile(r"open\(|read_text|read_bytes|Path\(|os\.path\.join|/ ?\"|glob"),
}
STRING = re.compile(r'"((?:[^"\\]|\\.)*)"|\'((?:[^\'\\]|\\.)*)\'')


def kind_of(path):
    if path.endswith(".rs"):
        return "rust"
    if re.search(r"\.test\.m?js$", path):
        return "node"
    if re.search(r"(^|/)test_[^/]*\.py$", path):
        return "python"
    return None


def crate_dir(path):
    d = os.path.dirname(path)
    while d and not os.path.exists(os.path.join(ROOT, d, "Cargo.toml")):
        d = os.path.dirname(d)
    return d


def test_reads():
    """{(test file, repository path it reads outside its own folder): kind}."""
    found = {}
    for f in git_files():
        kind = kind_of(f)
        if not kind or f == "tools/ci/test_ci_paths.py":  # (its paths are examples)
            continue
        with open(os.path.join(ROOT, f), encoding="utf-8", errors="replace") as fh:
            lines = fh.read().split("\n")
        own, crate = os.path.dirname(f), crate_dir(f)
        for line in lines:
            if not READ_LINE[kind].search(line):
                continue
            for m in STRING.finditer(line):
                s = m.group(1) if m.group(1) is not None else m.group(2)
                if not s or len(s) > 200 or "{" in s or "\\" in s:
                    continue
                for base in (own, crate, ""):
                    p = os.path.normpath(os.path.join(base, s.lstrip("/")))
                    if p.startswith("..") or p in (".", ""):
                        continue
                    if os.path.exists(os.path.join(ROOT, p)):
                        if own and (p + "/").startswith(own + "/"):
                            break
                        found[(f, p)] = kind
                        break
    return found


# What the packaging reads: a repository path on a line of a file under desktop/packaging (not in
# a comment, not in a URL); each must get "app", the flag of the jobs that build the packages.
PACKAGING_NOT_READS = {
    ("desktop/packaging/vex-release.mjs", "docs/security/vex/README.md"): "named in a warning's text",
}
TOKEN = re.compile(r"[\w$][\w$./+-]*")


def code_part(line, path):
    line = re.sub(r"[a-z]+://\S*", "", line)
    if path.endswith((".mjs", ".js")):
        return "" if line.lstrip().startswith("//") else re.split(r"\s//", line, maxsplit=1)[0]
    return "" if line.lstrip().startswith("#") else re.split(r"\s#", line, maxsplit=1)[0]


def packaging_reads():
    """{repository file: the packaging files that name it}."""
    found = {}
    for f in git_files():
        if not f.startswith("desktop/packaging/"):
            continue
        try:
            with open(os.path.join(ROOT, f), encoding="utf-8") as fh:
                lines = fh.read().split("\n")
        except (UnicodeDecodeError, OSError):
            continue
        for line in lines:
            for m in TOKEN.finditer(code_part(line, f)):
                parts = m.group(0).rstrip("./").split("/")
                for i in range(len(parts)):  # "$SRC/LICENSE" names LICENSE
                    p = "/".join(parts[i:])
                    if not p or "$" in p or p.startswith("."):
                        continue
                    if os.path.isfile(os.path.join(ROOT, p)):
                        found.setdefault(p, set()).add(f)
                        break
    return found


class PackagingReads(unittest.TestCase):
    """A file the packages are built from is code for the packaging jobs, wherever it lies."""

    def test_every_packaging_read_gets_app(self):
        reads = packaging_reads()
        self.assertGreater(len(reads), 20)
        self.assertIn("LICENSE", reads)
        for p, by in sorted(reads.items()):
            if all((f, p) in PACKAGING_NOT_READS for f in by):
                continue
            self.assertIn("app", flags_for(p), f"{p} (read by {', '.join(sorted(by))})")

    def test_the_exceptions_are_still_there(self):
        reads = packaging_reads()
        for f, p in PACKAGING_NOT_READS:
            self.assertIn(f, reads.get(p, ()), f"{(f, p)} is no longer found: take it out")


class TestReads(unittest.TestCase):
    """What a test reads outside its own folder is code for Build and test (and so for Lint,
    which runs the QML and Python tests)."""

    def test_every_read_is_covered(self):
        reads = test_reads()
        self.assertGreater(len(reads), 50)
        for (f, p), kind in sorted(reads.items()):
            if (f, p) in NOT_READS:
                continue
            self.assertLessEqual(
                {"code", "buildtest"}, flags_for(p), f"{f} ({kind}) reads {p}: add it to ci_paths.TEST_READS"
            )

    def test_the_exceptions_are_still_there(self):
        reads = test_reads()
        for key in NOT_READS:
            self.assertIn(key, reads, f"{key} is no longer found: take it out of NOT_READS")


if __name__ == "__main__":
    unittest.main()
