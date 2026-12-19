# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Tests for tools/ci/spdx_headers.py: where the header goes, and how --fix
moves the living documents' line citations with the files it changes.

    python3 -m unittest tools/ci/test_spdx_headers.py
"""

import os
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import spdx_headers as s  # noqa: E402

C = s.COPYRIGHT
L = s.LICENSE


class Header(unittest.TestCase):
    def test_top_of_file_with_a_blank_line(self):
        new, shift = s.with_header("use std::io;\n", "a.rs", "//")
        self.assertEqual(new, f"// {C}\n// {L}\n\nuse std::io;\n")
        self.assertEqual(shift, (1, 3))

    def test_after_a_shebang(self):
        new, shift = s.with_header("#!/bin/sh\nset -eu\n", "x.sh", "#")
        self.assertEqual(new, f"#!/bin/sh\n# {C}\n# {L}\nset -eu\n")
        self.assertEqual(shift, (2, 2))

    def test_a_rust_inner_attribute_is_not_a_shebang(self):
        new, shift = s.with_header("#![no_main]\n", "f.rs", "//")
        self.assertTrue(new.startswith(f"// {C}\n// {L}\n\n#![no_main]"))
        self.assertEqual(shift, (1, 3))

    def test_no_extra_blank_line_before_a_blank_first_line(self):
        new, shift = s.with_header("\nimport QtQuick\n", "A.qml", "//")
        self.assertEqual(new, f"// {C}\n// {L}\n\nimport QtQuick\n")
        self.assertEqual(shift, (1, 2))

    def test_found_near_the_top_only(self):
        self.assertTrue(s.has_header(s.with_header("x\n", "a.js", "//")[0]))
        self.assertFalse(s.has_header("\n" * s.LOOK + f"// {C}\n// {L}\n"))

    def test_comment_syntax_by_file(self):
        self.assertEqual(s.comment_prefix("desktop/qml/Main.qml"), "//")
        self.assertEqual(s.comment_prefix("tools/x.py"), "#")
        self.assertEqual(s.comment_prefix("contrib/aur/ost-bin/PKGBUILD"), "#")
        self.assertEqual(s.comment_prefix(".github/workflows/ci.yml"), "#")
        self.assertIsNone(s.comment_prefix("docs/x.yml"))
        self.assertIsNone(s.comment_prefix("README.md"))


class Citations(unittest.TestCase):
    moved = {"src/a.rs": (1, 3), "desktop/src/backend.rs": (1, 3), "tools/run.sh": (2, 2), "src/x/mod.rs": (1, 3)}
    names = {
        "a.rs": ["src/a.rs"],
        "backend.rs": ["desktop/src/backend.rs"],
        "run.sh": ["tools/run.sh"],
        "mod.rs": ["src/x/mod.rs", "src/y/mod.rs"],
        "b.rs": ["src/b.rs"],
    }

    def shift(self, text):
        return s.shift_citations(text, self.moved, self.names)

    def test_a_line_and_a_range(self):
        self.assertEqual(self.shift("(`src/a.rs:110-144`), src/a.rs:7")[0], "(`src/a.rs:113-147`), src/a.rs:10")

    def test_lists_also_across_a_line_break(self):
        text = "(desktop/src/backend.rs:74, 1214,\n  1752) and src/a.rs:43-47,148-150"
        self.assertEqual(self.shift(text)[0], "(desktop/src/backend.rs:77, 1217,\n  1755) and src/a.rs:46-50,151-153")

    def test_a_bare_file_name(self):
        self.assertEqual(self.shift('"x"\t\tbackend.rs:26041 a.rs:5\t')[0], '"x"\t\tbackend.rs:26044 a.rs:8\t')

    def test_a_shebang_line_stays_put(self):
        self.assertEqual(self.shift("tools/run.sh:1, 2, 30")[0], "tools/run.sh:1, 4, 32")

    def test_files_left_as_they_were_and_other_names_stay(self):
        text = "src/b.rs:12 b.rs:3 Cargo.toml:4 teams.js:99 version 1.2:3"
        self.assertEqual(self.shift(text), (text, []))

    def test_a_shared_name_with_different_shifts_is_left_for_a_look(self):
        new, unsure = self.shift("mod.rs:12 and src/x/mod.rs:12")
        self.assertEqual(new, "mod.rs:12 and src/x/mod.rs:15")
        self.assertEqual(unsure, ["mod.rs"])

    def test_snapshots_are_not_living_documents(self):
        with tempfile.TemporaryDirectory() as d, chdir(d):
            files = [
                "docs/security/threat-model.md",
                "docs/security/audit-2026-12-05.md",
                "backlog/tasks/t.md",
                "docs/parity/x.md",
                "CHANGELOG.md",
                "desktop/i18n/untranslated.txt",
                "vendor/x/README.md",
            ]
            for f in files:
                Path(f).parent.mkdir(parents=True, exist_ok=True)
                Path(f).write_text("x\n")
            self.assertEqual(
                sorted(s.living_documents(files)), ["desktop/i18n/untranslated.txt", "docs/security/threat-model.md"]
            )


class Fix(unittest.TestCase):
    def test_fix_then_check_and_a_second_fix_changes_nothing(self):
        with tempfile.TemporaryDirectory() as d, chdir(d):
            subprocess.run(["git", "init", "-q"], check=True)
            write("src/a.rs", "fn a() {}\n// line 2\n")
            write("tools/t.sh", "#!/bin/sh\necho hi\n")
            write("vendor/v/lib.rs", "// upstream\n")
            write("docs/spec/x.md", "See src/a.rs:2 and tools/t.sh:2.\n")
            write("backlog/tasks/t.md", "Was src/a.rs:2.\n")
            self.assertEqual(quiet([]), 1)
            self.assertEqual(quiet(["--fix"]), 0)
            self.assertEqual(Path("docs/spec/x.md").read_text(), "See src/a.rs:5 and tools/t.sh:4.\n")
            self.assertEqual(Path("src/a.rs").read_text().splitlines()[4], "// line 2")
            self.assertEqual(Path("tools/t.sh").read_text().splitlines()[3], "echo hi")
            self.assertEqual(Path("backlog/tasks/t.md").read_text(), "Was src/a.rs:2.\n")
            self.assertEqual(Path("vendor/v/lib.rs").read_text(), "// upstream\n")
            self.assertEqual(quiet([]), 0)
            before = {p: Path(p).read_text() for p in ("src/a.rs", "tools/t.sh", "docs/spec/x.md")}
            self.assertEqual(quiet(["--fix"]), 0)
            self.assertEqual({p: Path(p).read_text() for p in before}, before)


class chdir:
    def __init__(self, path):
        self.path, self.old = path, os.getcwd()

    def __enter__(self):
        os.chdir(self.path)

    def __exit__(self, *exc):
        os.chdir(self.old)


def write(path, text):
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Path(path).write_text(text)


def quiet(argv):
    with redirect_stdout(StringIO()), redirect_stderr(StringIO()):
        return s.main(argv)


if __name__ == "__main__":
    unittest.main()
