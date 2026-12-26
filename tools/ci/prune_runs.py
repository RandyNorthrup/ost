#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Which workflow runs the hourly Prune workflow runs deletes
(.github/workflows/prune-runs.yml): the selection, apart from the API calls.

    prune_runs.py <open-prs.tsv> <merged-heads.txt> < runs.tsv > delete.txt

open-prs.tsv: one line per open pull request, "number<TAB>head repository<TAB>head branch".
merged-heads.txt: the final head commit of every merged pull request, one per line.
runs.tsv (stdin): one line per run, "id, workflow id, head branch, status, conclusion,
created_at, path, head repository, event, pull request numbers (comma-separated), head sha",
tab-separated. The ids to delete go to stdout, one per line; the count to stderr.

What it never deletes: a Release run; a run still going; the newest run of each workflow on
main and on each open pull request; a merged pull request's newest passing run of each
workflow at its final head commit (OpenSSF Scorecard's CI-Tests looks for its check suite,
TASK-0516); an open pull request's earlier passing runs for 48 hours (the merge gate may need
the last full CI run when the newest commit skipped the build jobs); a passing Coverage run for
48 hours whatever started it (the merge gate reads its number); an agent build for 3 hours (its
binary may still be downloading); and a finished run started by hand (workflow_dispatch) for 48
hours, whatever its result but cancelled, the older ones on the same branch too: a run started
by hand is started to be read, and a base run and its drill can share a branch (TASK-1209).
Everything else that is finished goes: cancelled runs, runs a newer run of the same workflow
replaced for the same pull request or branch, and runs of branches that are merged, closed or
gone.
"""

import csv
import datetime
import os
import sys


def stamp(t):
    return t.strftime("%Y-%m-%dT%H:%M:%SZ")


def ctx(r, repo):
    """What a run belongs to: one open PR, main of this repo, or something else.
    The event and head repository decide first: a pull request event's run is that PR's.
    CodeQL's default setup names its runs "PR #n" and reports them as event "dynamic" in
    this repository with the branch refs/pull/n/head; only such a run is taken as PR n by
    its branch name. A branch merely named refs/pull/n/head (a fork's, or one pushed here)
    is that branch, never another PR (Q25, TASK-0572)."""
    _, _, branch, _, _, _, _, head_repo, event, nums = r[:10]
    if event in ("pull_request", "pull_request_target"):
        return ("pr", nums.split(",")[0] if nums else f"{head_repo}:{branch}")
    parts = branch.split("/")
    if (event == "dynamic" and head_repo == repo and len(parts) == 4 and parts[:2] == ["refs", "pull"]
            and parts[2].isdigit() and parts[3] in ("head", "merge")):
        return ("pr", parts[2])
    kind = event if event in ("push", "schedule", "workflow_dispatch", "dynamic") else "other"
    return (kind, f"{head_repo}:{branch}")


def select(rows, prs, merged_heads, now, repo):
    """The ids of the runs to delete, newest first."""
    cutoff = stamp(now - datetime.timedelta(hours=3))
    keep48 = stamp(now - datetime.timedelta(hours=48))
    open_nums = {n for n, _, _ in prs}
    open_heads = {(r, b) for _, r, b in prs}
    rows = sorted(rows, key=lambda r: r[5], reverse=True)

    def live(c):
        kind, key = c
        if kind == "pr":
            return key in open_nums or tuple(key.split(":", 1)) in open_heads
        return key == f"{repo}:main"

    newest = {}
    for r in rows:
        newest.setdefault((r[1], ctx(r, repo)), r[0])   # grouped by workflow id and context
    merged_keep = {}
    for r in rows:
        if r[10] in merged_heads and r[3] == "completed" and r[4] == "success":
            merged_keep.setdefault((r[1], r[10]), r[0])
    merged_keep = set(merged_keep.values())
    out = []
    for r in rows:
        rid, wf, _, status, concl, created, path = r[:7]
        event = r[8]
        workflow = path.split("@", 1)[0]          # (path may carry @ref)
        if status != "completed" or workflow.endswith("/release.yml"):
            continue                              # never a Release run, nor one still going
        if workflow.endswith("/agent-build.yml") and created > cutoff:
            continue                              # an agent build's binary may still be downloading
        c = ctx(r, repo)
        if rid in merged_keep:
            continue                              # a merged PR's passing run at its head (Scorecard CI-Tests)
        if workflow.endswith("/coverage.yml") and concl == "success" and created > keep48:
            continue                              # a passing Coverage run, 48 h whatever started it (merge gate)
        if concl == "cancelled":
            out.append(rid)
        elif event == "workflow_dispatch" and created > keep48:
            continue                              # started by hand to be read: 48 h, superseded or not
        elif newest[(wf, c)] != rid:
            if c[0] == "pr" and live(c) and concl == "success" and created > keep48:
                continue                          # an open PR's earlier passing run, kept for the merge gate
            out.append(rid)                       # a newer run of this workflow exists for the same PR or branch
        elif not live(c):
            out.append(rid)                       # its PR or branch is merged, closed or gone
    return out


def read_tsv(f):
    return list(csv.reader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def main(argv):
    if len(argv) != 3:
        print(__doc__.split("\n\n")[1], file=sys.stderr)
        return 2
    with open(argv[1]) as f:
        prs = read_tsv(f)
    with open(argv[2]) as f:
        merged_heads = {line.strip() for line in f if line.strip()}
    rows = read_tsv(sys.stdin)
    out = select(rows, prs, merged_heads, datetime.datetime.now(datetime.UTC), os.environ["REPO"])
    sys.stdout.write("".join(i + "\n" for i in out))
    print(f"{len(rows)} runs, deleting {len(out)}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
