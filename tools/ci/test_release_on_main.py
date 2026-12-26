# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""tools/ci/release_on_main.py over a small repository made here: a release branch
with a fix and its tests, and a main that took the fix's place in its own way."""
import io
import os
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import release_on_main  # noqa: E402

ENV = {
    "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
    "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid",
    "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
}
FIX = "\n".join(f"    let step_{i} = compute_the_thing({i});" for i in range(6))


class ReleaseOnMain(unittest.TestCase):
    def git(self, *args):
        env = dict(os.environ, **ENV)
        return subprocess.run(["git", "-C", self.repo, *args], env=env, check=True,
                              capture_output=True, text=True).stdout.strip()

    def write(self, path, text):
        full = os.path.join(self.repo, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8") as f:
            f.write(text)

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg)
        return self.git("rev-parse", "HEAD")

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = self.tmp.name
        self.git("init", "-q", "-b", "main")
        self.write("src/app.rs", "fn app() {\n    old_line_of_the_app();\n}\n")
        self.write("desktop/tests/tst_box.qml", "function test_box_opens() {}\n")
        self.write("desktop/tests/box.test.mjs", "test('the box opens', () => {})\n")
        self.commit("base")
        self.git("tag", "v1.0.0")
        # The release: a fix of six lines and a test for each kind.
        self.git("checkout", "-q", "-b", "release")
        self.write("src/app.rs", "fn app() {\n    old_line_of_the_app();\n" + FIX + "\n}\n")
        self.write("src/app_tests.rs",
                   "#[test]\nfn the_fix_holds() {}\n\n#[tokio::test]\nasync fn the_fix_holds_async() {}\n")
        self.write("desktop/tests/tst_box.qml", "function test_box_opens() {}\nfunction test_box_keeps_its_time() {}\n")
        self.write("desktop/tests/box.test.mjs",
                   "test('the box opens', () => {})\ntest(\"the box keeps its time\", () => {})\n")
        self.fix = self.commit("the fix")
        self.git("tag", "v1.0.1")
        # Main: the same fix in its own words, under other test names.
        self.git("checkout", "-q", "main")
        self.write("src/app.rs", "fn app() {\n    old_line_of_the_app();\n    main_does_it_its_way();\n}\n")
        self.write("src/app_tests.rs", "#[test]\nfn main_does_it() {}\n")
        self.main_fix = self.commit("main's fix")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        self.list = os.path.join(self.repo, "list.tsv")
        self.write("list.tsv", "")
        os.environ["RELEASE_ON_MAIN_REPO"] = self.repo

    def tearDown(self):
        os.environ.pop("RELEASE_ON_MAIN_REPO", None)
        self.tmp.cleanup()

    def run_check(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = release_on_main.main(["v1.0.1", self.result, "v1.0.0..v1.0.1", "--list", self.list])
        return code, out.getvalue()

    def test_a_dropped_fix_and_its_tests_fail_by_name(self):
        code, out = self.run_check()
        self.assertEqual(code, 1, out)
        for name in ("the_fix_holds", "the_fix_holds_async", "test_box_keeps_its_time", "the box keeps its time"):
            self.assertIn(f"test {name} ", out)
        self.assertNotIn("test_box_opens", out)
        self.assertIn(f"{self.fix[:9]}    6  MISSING: not in the list", out)

    def test_each_listed_with_a_commit_on_main_passes(self):
        lines = [f"commit\t{self.fix[:9]}\treplaced\tmain_does_it_its_way"]
        for name in ("the_fix_holds", "the_fix_holds_async", "test_box_keeps_its_time", "the box keeps its time"):
            lines.append(f"test\t{name}\t{self.main_fix[:9]}\trenamed: main_does_it")
        self.write("list.tsv", "# comment\n" + "\n".join(lines) + "\n")
        code, out = self.run_check()
        self.assertEqual(code, 0, out)
        self.assertIn("all accounted for", out)

    def test_a_listed_test_needs_its_commit_on_main(self):
        lines = [f"commit\t{self.fix[:9]}\tlost\tcomes back later"]
        for name in ("the_fix_holds", "the_fix_holds_async", "test_box_keeps_its_time", "the box keeps its time"):
            lines.append(f"test\t{name}\t{self.fix[:9]}\tnamed by the release's own commit")
        self.write("list.tsv", "\n".join(lines) + "\n")
        code, out = self.run_check()
        self.assertEqual(code, 1, out)
        self.assertEqual(out.count("which isn't main's own commit"), 4, out)

    def test_fewer_than_five_lines_need_no_entry(self):
        self.git("checkout", "-q", "release")
        self.git("reset", "-q", "--hard", "v1.0.0")
        self.write("src/app.rs", "fn app() {\n    old_line_of_the_app();\n    let one_more_line = 1;\n}\n")
        self.commit("a small fix")
        self.git("tag", "-f", "v1.0.1")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        code, out = self.run_check()
        self.assertEqual(code, 0, out)
        self.assertIn("   1  ok", out)

    def test_app_code_is_named_by_what_isnt_a_test(self):
        app = ("desktop/qml/TestCallReport.qml", "desktop/qml/AudioTestDialog.qml", "src/calling/test_tone.rs",
               "desktop/src/backend_chat.rs", "desktop/qml/roving.mjs")
        not_app = ("desktop/qml/KeysTest.qml", "desktop/qml/HarnessMode_box_options_test.qml",
                   "desktop/qml/HarnessTimers.qml", "desktop/src/harness_config.rs", "desktop/src/glue_test.qml",
                   "desktop/src/backend_chat_tests.rs", "src/calling/rtcp_tests.rs", "src/test_support.rs",
                   "desktop/tests/tst_box.qml", "desktop/tests/box.test.mjs", "src/calling/testdata/x.rs",
                   "docs/app.rs", "src/README.md")
        for path in app:
            self.assertTrue(release_on_main.is_app(path), path)
        for path in not_app:
            self.assertFalse(release_on_main.is_app(path), path)

    def test_lost_entries_are_named_at_the_end(self):
        lines = [f"commit\t{self.fix[:9]}\tlost\tcomes back later"]
        for name in ("the_fix_holds", "the_fix_holds_async", "test_box_keeps_its_time", "the box keeps its time"):
            lines.append(f"test\t{name}\t{self.main_fix[:9]}\trenamed: main_does_it")
        self.write("list.tsv", "\n".join(lines) + "\n")
        code, out = self.run_check()
        self.assertEqual(code, 0, out)
        self.assertIn(f"all accounted for; 1 listed as lost: {self.fix[:9]}", out.splitlines()[-1])

    def test_a_name_in_two_files_needs_both(self):
        """Codex on #1073: two tests of one name are two tests; a test moved to another file counts as there."""
        self.git("checkout", "-q", "release")
        self.write("src/other_tests.rs", "#[test]\nfn the_fix_holds() {}\n")
        self.commit("the same name elsewhere")
        self.git("tag", "-f", "v1.0.1")
        self.git("checkout", "-q", "main")
        self.write("src/moved_tests.rs", "#[test]\nfn the_fix_holds() {}\n")
        self.commit("main has one of them")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        code, out = self.run_check()
        self.assertEqual(code, 1, out)
        self.assertIn("test the_fix_holds (src/app_tests.rs, src/other_tests.rs; 2 in the release, 1 in the result)"
                      ": fewer in", out)
        self.assertEqual(sum(1 for line in out.splitlines() if line.startswith("  MISSING") and " test " in line), 4)

    def test_a_test_moved_to_another_file_is_there(self):
        self.git("checkout", "-q", "main")
        self.write("src/moved_tests.rs",
                   "#[test]\nfn the_fix_holds() {}\n\n#[tokio::test]\nasync fn the_fix_holds_async() {}\n")
        self.write("desktop/qml/tst_moved.qml", "function test_box_keeps_its_time() {}\n")
        self.write("desktop/tests/moved.test.mjs", "test('the box keeps its time', () => {})\n")
        self.commit("main has the release's tests in other files")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        self.write("list.tsv", f"commit\t{self.fix[:9]}\treplaced\tmain_does_it_its_way\n")
        code, out = self.run_check()
        self.assertEqual(code, 0, out)
        self.assertIn("0 names fewer", out)

    def test_rust_tests_after_a_comment_and_cpp_fixes_count(self):
        """Codex on #1073: a comment between #[test] and its fn, and the app's C++."""
        self.git("checkout", "-q", "release")
        self.write("src/more_tests.rs", "#[test]\n// why\n/* and how */\n#[ignore]\nfn after_a_comment() {}\n")
        self.write("desktop/src/fix.cpp", "\n".join(f"int step_{i} = compute_the_thing({i});" for i in range(6)) + "\n")
        cpp = self.commit("a C++ fix and a test after a comment")
        self.git("tag", "-f", "v1.0.1")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        code, out = self.run_check()
        self.assertEqual(code, 1, out)
        self.assertIn("test after_a_comment ", out)
        self.assertIn(f"{cpp[:9]}    6  MISSING: not in the list", out)

    def test_the_rust_pattern_reads_comments_in_linear_time(self):
        """CodeQL py/redos on #1073: '/*' and '*//*' many times took 4 times as long for every 2 more."""
        import time
        text = "#[test]/*" + "*//*" * 5000
        start = time.monotonic()
        self.assertIsNone(release_on_main.RUST.search(text))
        self.assertLess(time.monotonic() - start, 1.0)
        for comments in ("// why\n", "/* and * how */", "/** x **/", "/* a\n * b */\n#[ignore]\n"):
            m = release_on_main.RUST.search(f"#[test]\n{comments}\nfn after_it() {{}}\n")
            self.assertEqual(m.group(1) if m else None, "after_it", comments)

    def test_lines_starting_with_a_star_are_code_outside_a_comment(self):
        """Codex on #1073: *slot = ...; is code in Rust and C++; a block comment's lines aren't."""
        self.git("checkout", "-q", "release")
        self.git("reset", "-q", "--hard", "v1.0.0")
        stars = "\n".join(f"    *slot_{i} = compute_the_thing({i});" for i in range(6))
        comment = "    /*\n     * a comment of six lines\n     * that says what the fix does\n" \
                  "     * and why it does it\n     * in some detail\n     */"
        self.write("src/app.rs", f"fn app() {{\n    old_line_of_the_app();\n{comment}\n{stars}\n}}\n")
        fix = self.commit("a fix through pointers")
        self.git("tag", "-f", "v1.0.1")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        code, out = self.run_check()
        self.assertEqual(code, 1, out)
        self.assertIn(f"{fix[:9]}    6  MISSING: not in the list", out)
        self.assertNotIn("a comment of six lines", out)

    def test_a_fix_main_has_only_in_a_comment_is_missing(self):
        """Codex on #1073: the result's block comments don't hold a fix either."""
        self.git("checkout", "-q", "main")
        self.write("src/app.rs", "fn app() {\n    old_line_of_the_app();\n    /*\n" + FIX + "\n    */\n}\n")
        self.commit("main keeps the fix in a comment")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        code, out = self.run_check()
        self.assertEqual(code, 1, out)
        self.assertIn(f"{self.fix[:9]}    6  MISSING: not in the list", out)

    def test_tests_commented_out_on_main_are_missing(self):
        """Codex on #1073: a test in a comment isn't a test, with /* */ or with //."""
        self.git("checkout", "-q", "main")
        self.write("src/app_tests.rs", "/*\n#[test]\nfn the_fix_holds() {}\n*/\n"
                   "// #[tokio::test]\n// async fn the_fix_holds_async() {}\n")
        self.write("desktop/tests/tst_box.qml",
                   "function test_box_opens() {}\n// function test_box_keeps_its_time() {}\n")
        self.commit("main has the tests commented out")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        lines = [f"commit\t{self.fix[:9]}\treplaced\tmain_does_it_its_way",
                 f"test\tthe box keeps its time\t{self.main_fix[:9]}\trenamed: main_does_it"]
        self.write("list.tsv", "\n".join(lines) + "\n")
        code, out = self.run_check()
        self.assertEqual(code, 1, out)
        self.assertIn("MISSING rust test the_fix_holds ", out)
        self.assertIn("MISSING rust test the_fix_holds_async ", out)
        self.assertIn("MISSING qml test test_box_keeps_its_time ", out)

    def test_code_only_reads_both_comment_kinds_in_one_pass(self):
        text = ("// `node --test desktop/tests/*.test.mjs`\ntest('kept', () => {})\n"
                "/* a // in a block */ let a = 1; // gone\nlet u = \"file://\" + f; /* x\n y */ z\n")
        self.assertEqual(release_on_main.code_only(text),
                         "\ntest('kept', () => {})\n let a = 1; \nlet u = \"file://\" + f; \n z\n")

    def inline_comment_fix(self, main_has_it):
        self.git("checkout", "-q", "release")
        self.git("reset", "-q", "--hard", "v1.0.0")
        lines = "\n".join(f"    let step_{i} = compute_the_thing({i}); /* step {i} */" for i in range(6))
        self.write("src/app.rs", f"fn app() {{\n    old_line_of_the_app();\n{lines}\n}}\n")
        fix = self.commit("a fix with inline comments")
        self.git("tag", "-f", "v1.0.1")
        self.git("checkout", "-q", "main")
        if main_has_it:
            self.write("src/app.rs", "fn app() {\n    old_line_of_the_app();\n" + FIX + "\n}\n")
            self.commit("main has the same lines without the comments")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        return fix

    def test_lines_with_inline_comments_dropped_are_missing(self):
        """Codex on #1073: an added line's inline /* */ is read as the files are."""
        fix = self.inline_comment_fix(main_has_it=False)
        code, out = self.run_check()
        self.assertEqual(code, 1, out)
        self.assertIn(f"{fix[:9]}    6  MISSING: not in the list", out)

    def test_lines_with_inline_comments_kept_are_there(self):
        fix = self.inline_comment_fix(main_has_it=True)
        code, out = self.run_check()
        self.assertEqual(code, 0, out)
        self.assertIn(f"{fix[:9]}    0  ok", out)

    def test_a_release_merge_counts_what_its_resolution_added(self):
        """Codex on #1073: lines a release-side merge wrote while resolving belong to no parent."""
        self.git("checkout", "-q", "-b", "side", "v1.0.0")
        self.write("src/app.rs", "fn app() {\n    side_line_of_the_app();\n}\n")
        self.commit("a side change")
        self.git("checkout", "-q", "release")
        env = dict(os.environ, **ENV)
        subprocess.run(["git", "-C", self.repo, "merge", "-q", "side"], env=env, capture_output=True)
        resolved = "\n".join(f"    let resolved_{i} = both_ways({i});" for i in range(6))
        self.write("src/app.rs", f"fn app() {{\n{resolved}\n}}\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "Merge side into release, resolved")
        merge = self.git("rev-parse", "HEAD")
        self.git("tag", "-f", "v1.0.1")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "-s", "ours", "v1.0.1", "-m", "Merge v1.0.1 into main")
        self.result = self.git("rev-parse", "HEAD")
        code, out = self.run_check()
        self.assertEqual(code, 1, out)
        self.assertIn(f"{merge[:9]}    6  MISSING: not in the list", out)

    def test_the_list_refuses_a_line_it_cant_read(self):
        self.write("list.tsv", "commit\tabc\tmaybe\twhy\n")
        with self.assertRaises(SystemExit):
            self.run_check()


if __name__ == "__main__":
    unittest.main()
