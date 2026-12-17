# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""Tests for tools/lint/task_refs.py (TASK-0810)."""
import contextlib
import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(__file__))
import task_refs  # noqa: E402

DIFF = """diff --git a/backlog/tasks/task-0500 - A.md b/backlog/tasks/task-0500 - A.md
--- a/backlog/tasks/task-0500 - A.md
+++ b/backlog/tasks/task-0500 - A.md\t
@@ -10,0 +11,3 @@
+- Moved to TASK-0600 (#123).
+- Builds on TASK-0400 and itself, TASK-0500.
+- Also TASK-0501, TASK-0501 and task-0700 (a path, not an id).
@@ -20 +23 @@
-- Old line naming TASK-0900.
+- Rewritten, naming TASK-0499.
diff --git a/docs/notes.md b/docs/notes.md
--- a/docs/notes.md
+++ b/docs/notes.md
@@ -1,0 +2 @@
+TASK-9999 in a doc is not a task file.
diff --git a/backlog/tasks/task-0042 - B.md b/backlog/tasks/task-0042 - B.md
--- a/backlog/tasks/task-0042 - B.md
+++ /dev/null
"""


class TaskRefs(unittest.TestCase):
    def test_later_refs(self):
        self.assertEqual(task_refs.later_refs(500, "TASK-0600, TASK-0400, TASK-0500, TASK-0600"), [(600,)])
        self.assertEqual(task_refs.later_refs(500, "TASK-499 and TASK-0600x"), [])
        self.assertEqual(task_refs.later_refs(7, "TASK-0010."), [(10,)])

    def test_subtask_ids_compare_as_number_sequences(self):
        own = task_refs.task_id("0001.02")
        self.assertEqual(own, (1, 2))
        self.assertEqual(task_refs.later_refs(own, "TASK-0001, TASK-0001.01, TASK-0001.02"), [])
        self.assertEqual(task_refs.later_refs(own, "TASK-0001.03 and TASK-0002"), [(1, 3), (2,)])
        self.assertEqual(task_refs.show_id((1, 3)), "0001.03")
        d = "+++ b/backlog/tasks/task-0001.02 - Sub.md\t\n@@ -1,0 +2 @@\n+See TASK-0810.\n"
        self.assertEqual([m for _, _, m in task_refs.violations(d)], [(810,)])

    def test_added_lines_carry_their_new_line_numbers(self):
        lines = list(task_refs.added_lines(DIFF))
        self.assertEqual([n for _, n, _ in lines][:4], [11, 12, 13, 23])
        self.assertTrue(all(p != "/dev/null" for p, _, _ in lines))

    def test_only_added_task_file_lines_with_a_later_id_fail(self):
        bad = task_refs.violations(DIFF)
        self.assertEqual([(n, m) for _, n, m in bad], [(11, (600,)), (13, (501,))])
        self.assertTrue(all(p.startswith("backlog/tasks/task-0500") for p, _, _ in bad))

    def test_quoted_paths_are_read(self):
        d = '--- a/x\n+++ "b/backlog/tasks/task-0003 - Caf\\303\\251.md"\n@@ -0,0 +1 @@\n+TASK-0004\n'
        got = [(p, m) for p, _, m in task_refs.violations(d)]
        self.assertEqual(got, [("backlog/tasks/task-0003 - Caf\u00e9.md", (4,))])

    def test_removed_lines_and_other_files_pass(self):
        removed = ("--- a/backlog/tasks/task-0001 - X.md\n+++ b/backlog/tasks/task-0001 - X.md\n"
                   "@@ -1 +0,0 @@\n-TASK-0999\n")
        self.assertEqual(task_refs.violations(removed), [])


class Renames(unittest.TestCase):
    """A renamed task file keeps its accepted history (git, in a scratch repo)."""

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.dir, check=True, capture_output=True)

    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.git("init", "-q")
        self.git("config", "user.email", "t@example.com")
        self.git("config", "user.name", "t")
        os.makedirs(os.path.join(self.dir, "backlog", "tasks"))
        self.old = os.path.join(self.dir, "backlog", "tasks", "task-0500 - Old-title.md")
        with open(self.old, "w") as f:
            f.write("# A task\n\n- Moved to TASK-0600 long ago.\n- Another line.\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "base")
        self.cwd = os.getcwd()
        os.chdir(self.dir)

    def tearDown(self):
        os.chdir(self.cwd)
        shutil.rmtree(self.dir)

    def run_check(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = task_refs.main(["--base", "HEAD^"])
        return code, out.getvalue()

    def test_a_rename_alone_passes(self):
        self.git("mv", self.old, self.old.replace("Old-title", "New-title"))
        self.git("commit", "-q", "-m", "rename")
        self.assertEqual(self.run_check()[0], 0)

    def test_a_new_forward_reference_after_a_rename_fails(self):
        new = self.old.replace("Old-title", "New-title")
        self.git("mv", self.old, new)
        with open(new, "a") as f:
            f.write("- Now naming TASK-0700.\n")
        self.git("commit", "-q", "-am", "rename and add")
        code, out = self.run_check()
        self.assertEqual(code, 1)
        self.assertIn("TASK-0700", out)
        self.assertNotIn("TASK-0600", out)


if __name__ == "__main__":
    unittest.main()
