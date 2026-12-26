#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Tests for tools/ci/prune_runs.py (the hourly Prune workflow runs' selection):
which finished runs it deletes and which it keeps.

    python3 -m unittest tools/ci/test_prune_runs.py
"""

import datetime
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prune_runs as pr  # noqa: E402

REPO = "o/ost"
NOW = datetime.datetime(2026, 12, 26, 12, 0, 0, tzinfo=datetime.UTC)
WF = {"repro": ("10", ".github/workflows/reproducible.yml"), "ci": ("11", ".github/workflows/ci.yml"),
      "release": ("12", ".github/workflows/release.yml"), "cov": ("13", ".github/workflows/coverage.yml"),
      "agent": ("14", ".github/workflows/agent-build.yml")}


def run(rid, wf="repro", branch="task-x", event="workflow_dispatch", concl="success", hours=1.0,
        status="completed", prs="", sha="aaa", head_repo=REPO):
    wid, path = WF[wf]
    created = (NOW - datetime.timedelta(hours=hours)).strftime("%Y-%m-%dT%H:%M:%SZ")
    return [str(rid), wid, branch, status, concl, created, path, head_repo, event, prs, sha]


def select(rows, prs=(), merged=()):
    return pr.select(rows, [list(p) for p in prs], set(merged), NOW, REPO)


class DispatchRuns(unittest.TestCase):
    """A run started by hand stays 48 hours, so its result can be read (TASK-1209)."""

    def test_a_finished_dispatch_run_on_a_branch_without_a_pr_stays(self):
        self.assertEqual(select([run(1)]), [])

    def test_whatever_its_result(self):
        self.assertEqual(select([run(1, concl="failure"), run(2, branch="b", concl="timed_out")]), [])

    def test_older_dispatch_runs_on_the_same_branch_stay_too(self):
        # a base run and its drill, or two tries, on one branch
        self.assertEqual(select([run(1, hours=5), run(2, hours=1, sha="bbb")]), [])

    def test_any_workflow(self):
        self.assertEqual(select([run(1, wf="ci"), run(2, wf="cov", concl="failure")]), [])

    def test_a_cancelled_one_goes(self):
        self.assertEqual(select([run(1, concl="cancelled")]), ["1"])

    def test_after_48_hours_it_goes(self):
        self.assertEqual(select([run(1, hours=49), run(2, hours=49.5, branch="b", concl="failure")]), ["1", "2"])

    def test_a_push_run_on_a_gone_branch_still_goes(self):
        self.assertEqual(select([run(1, event="push")]), ["1"])


class Unchanged(unittest.TestCase):
    """What the selection did before TASK-1209 and still does."""

    def test_never_a_release_run_nor_one_still_going(self):
        rows = [run(1, wf="release", event="push", hours=100), run(2, event="push", status="in_progress", hours=100)]
        self.assertEqual(select(rows), [])

    def test_the_newest_run_on_main_stays_an_older_one_goes(self):
        rows = [run(1, wf="ci", branch="main", event="push", hours=1),
                run(2, wf="ci", branch="main", event="push", hours=2)]
        self.assertEqual(select(rows), ["2"])

    def test_an_open_prs_earlier_passing_run_stays_48_hours(self):
        rows = [run(1, wf="ci", event="pull_request", prs="7", hours=1, sha="b"),
                run(2, wf="ci", event="pull_request", prs="7", hours=2),
                run(3, wf="ci", event="pull_request", prs="7", hours=3, concl="failure")]
        self.assertEqual(select(rows, prs=[("7", REPO, "task-x")]), ["3"])

    def test_a_closed_prs_runs_go_but_its_merged_head_keeps_its_passing_run(self):
        rows = [run(1, wf="ci", event="pull_request", prs="8", sha="head"),
                run(2, wf="repro", event="pull_request", prs="8", sha="old", hours=2)]
        self.assertEqual(select(rows, merged=["head"]), ["2"])

    def test_a_passing_coverage_run_stays_48_hours(self):
        rows = [run(1, wf="cov", event="push", hours=2), run(2, wf="cov", event="push", hours=1, concl="failure")]
        self.assertEqual(select(rows), ["2"])

    def test_an_agent_build_stays_3_hours(self):
        rows = [run(1, wf="agent", event="push", hours=1), run(2, wf="agent", event="push", branch="b", hours=4)]
        self.assertEqual(select(rows), ["2"])


class Command(unittest.TestCase):
    def test_stdin_tsv_to_ids(self):
        with tempfile.TemporaryDirectory() as d:
            Path(d, "open-prs.tsv").write_text(f"7\t{REPO}\ttask-x\n")
            Path(d, "merged-heads.txt").write_text("")
            now = datetime.datetime.now(datetime.UTC)
            t = (now - datetime.timedelta(hours=1)).strftime("%Y-%m-%dT%H:%M:%SZ")
            repro, ci = ".github/workflows/reproducible.yml", ".github/workflows/ci.yml"
            rows = [["1", "10", "drill", "completed", "failure", t, repro, REPO, "workflow_dispatch", "", "a"],
                    ["2", "10", "drill", "completed", "cancelled", t, repro, REPO, "workflow_dispatch", "", "a"],
                    ["3", "11", "gone", "completed", "success", t, ci, REPO, "push", "", "a"]]
            p = subprocess.run([sys.executable, str(Path(__file__).resolve().parent / "prune_runs.py"),
                                str(Path(d, "open-prs.tsv")), str(Path(d, "merged-heads.txt"))],
                               input="".join("\t".join(r) + "\n" for r in rows), capture_output=True, text=True,
                               env={**os.environ, "REPO": REPO}, check=True)
            self.assertEqual(p.stdout.split(), ["2", "3"])
            self.assertIn("3 runs, deleting 2", p.stderr)


if __name__ == "__main__":
    unittest.main()
