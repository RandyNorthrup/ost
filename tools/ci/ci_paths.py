#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Which of CI's heavy jobs a pull request's changed files can affect (TASK-1273).

    git diff -z --no-renames --name-only BASE HEAD | python3 tools/ci/ci_paths.py
    python3 tools/ci/ci_paths.py PATH...

Prints one line per flag, as GITHUB_OUTPUT takes them:

    code       Lint, Format, JavaScript tests, the user-namespace check (and every flag below)
    rust       Clippy
    audit      Dependency audit (Cargo.lock, the notices, the CBOM, the fluid-loader bundle)
    app        Release build refuses test-harness flags, Ubuntu 26.10 package
    buildtest  Build and test

Every path gets the flags of the first rule it matches; the result is their union. A path no
rule knows, an empty list, or anything going wrong is EVERY flag: skipping is only ever what
a rule here says. Changes to .github/ or to this classifier, its test or its fixtures are every
flag too, so a pull request can't change the rules it is judged by; and CI runs the BASE's copy
of this file, never the pull request's (.github/workflows/ci.yml, the changes job).

Files that tests read as text count as code for Build and test (TEST_READS below);
tools/ci/test_ci_paths.py scans the Rust, Node and Python tests for such reads and fails on
one these rules don't cover, checks that every file the packaging (desktop/packaging) reads
gets the packaging jobs' flag, and that every file a heavy job of ci.yml names gets that job's
flag.
"""

import re
import sys

FLAGS = ("code", "rust", "audit", "app", "buildtest")
ALL = frozenset(FLAGS)
NONE = frozenset()
CODE = frozenset({"code"})
QML = frozenset({"code", "app", "buildtest"})
QML_TESTS = frozenset({"code", "buildtest"})
PACKAGED = frozenset({"code", "app"})

# Files outside the code folders that tests read as text (tools/ci/test_ci_paths.py finds them).
TEST_READS = (
    r"CHANGELOG\.md",  # desktop/tests/changelog_summary.test.mjs
)

# (pattern, flags, why); the first match wins.
RULES = (
    # The rules themselves and every workflow: everything (a PR can't talk itself out of its checks).
    (r"\.github/.*", ALL, "workflows"),
    (r"tools/ci/(ci_paths\.py|test_ci_paths\.py|ci_paths_fixtures\.json)", ALL, "this classifier"),
    # Files builds, tests or releases read, although they are documents (as the changes job's
    # docs-only rule has always counted them): the notices, the help, the CBOM, the policy
    # example, the release key, the VEX and its triage, docs/desktop.md, README.md, PROVENANCE.md.
    (
        r"(desktop/assets/NOTICE|desktop/THIRD-PARTY-NOTICES|THIRD-PARTY-NOTICES-teams-cli"
        r"|desktop/vendor/fluid-loader/THIRD-PARTY-LICENSES)\.md",
        ALL,
        "notices",
    ),
    (r"docs/help/.*", ALL, "the help, built in"),
    (r"docs/security/(cbom\.cdx\.json|policy\.example\.json|keys/.*|vex/.*\.json)", ALL, "read by builds and releases"),
    (r"docs/desktop\.md|README\.md|desktop/vendor/fluid-loader/PROVENANCE\.md", ALL, "read by builds and releases"),
    ("|".join(TEST_READS), QML_TESTS, "read by tests"),
    # Folders whose documents may be bundled or checked: everything, before the .md rule.
    (r"(vendor|fuzz|desktop/vendor|desktop/assets|desktop/packaging)/.*", ALL, "bundled or packaged"),
    # Documents.
    (r"(backlog|docs|changelog\.d|\.claude)/.*", NONE, "documents"),
    (r"[^/]+\.md|.*/README\.md", NONE, "documents"),
    # Rust and what it builds with.
    (r".*\.rs|(.*/)?Cargo\.(toml|lock)|(.*/)?build\.rs", ALL, "Rust"),
    (r"clippy\.toml|deny\.toml|about\.toml|about\.hbs|rust-toolchain(\.toml)?|\.cargo/.*", ALL, "Rust's configuration"),
    (r"(src|tests|examples|vfx|desktop/src|desktop/shaders|desktop/i18n)/.*", ALL, "compiled in or read by Rust"),
    (r"desktop/[^/]+", ALL, "desktop's own files (build script, notices generator)"),
    # QML: everything but Clippy and the dependency audit.
    (r"desktop/qml/.*", QML, "QML"),
    (r"desktop/tests/.*", QML_TESTS, "QML and JavaScript tests"),
    # Tools. tools/lint runs in Lint, except what Build and test runs; tools/ci and the
    # harness, coverage, perf and release tools are run by the heavy jobs.
    (r"tools/lint/backend_qmltypes\.py", QML_TESTS, "Build and test runs it"),
    (r"tools/lint/.*", CODE, "Lint"),
    (r"tools/(dev|testinfra)/.*|contrib/.*", CODE, "Lint (shell, Python)"),
    (r"tools/.*", ALL, "run by CI's jobs"),
    # The linters' own configuration, and files no job reads but Lint.
    # The licence the packages install (debian/rules, the spec, the AppImage, the tarball, the
    # AUR and Flatpak recipes; tools/ci/test_ci_paths.py checks every file the packaging reads).
    (r"LICENSE", PACKAGED, "installed by the packages"),
    (
        r"eslint\.config\.mjs|ruff\.toml|\.clang-format|\.gitignore|\.git-blame-ignore-revs|Justfile|shell\.nix",
        CODE,
        "Lint's configuration, or read by no job",
    ),
)
COMPILED = tuple((re.compile(p + r"\Z"), f, why) for p, f, why in RULES)


def rule_for(path):
    """The flags and the reason for one path: (flags, why); unknown: every flag."""
    for pattern, flags, why in COMPILED:
        if pattern.match(path):
            return flags, why
    return ALL, "unknown path"


def classify(paths):
    """The union of the paths' flags; an empty list (nothing to go by) is every flag."""
    paths = [p for p in paths if p]
    if not paths:
        return ALL
    out = set()
    for p in paths:
        flags, _ = rule_for(p)
        out |= flags
        if flags == ALL:
            break
    return frozenset(out)


def main(argv):
    if len(argv) > 1:
        paths = argv[1:]
    else:
        data = sys.stdin.buffer.read().decode("utf-8", "surrogateescape")
        paths = data.split("\0") if "\0" in data else data.split("\n")
    flags = classify(paths)
    for f in FLAGS:
        print(f"{f}={'true' if f in flags else 'false'}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Exception as e:  # noqa: BLE001 - anything wrong: every job runs
        print(f"ci_paths: {e}; every job runs", file=sys.stderr)
        for f in FLAGS:
            print(f"{f}=true")
        sys.exit(0)
