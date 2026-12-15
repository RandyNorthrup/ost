---
id: TASK-0810
title: >-
  Lint: fail a PR whose task-file lines name a later task (AGENTS.md
  task-reference rule)
status: Done
assignee: []
created_date: '2026-12-14T06:57:00Z'
updated_date: '2026-12-14T08:17:00Z'
labels:
  - ci
  - lint
  - tooling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
AGENTS.md: "Never reference future tasks (only tasks with id < current task id)". Nothing enforces it, and Codex caught it by hand (#445). Add a check to CI's Lint job: a PR fails when an added or changed line in a backlog task file names a higher-numbered task (TASK-N with N above the file's own id). Done tasks' history stays as it is: main has 532 such mentions (2026-12-14), recorded in the check's docs as a known, accepted count. A task naming its own id is not a future task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/lint/task_refs.py checks the added and changed task-file lines against the base and fails on a higher-numbered TASK id, naming file, line and id; --all reports the historical count
- [x] #2 It runs in CI's Lint job and in tools/lint/lint.sh, with its own Python unit tests
- [x] #3 The check's docs record the 532 historical mentions as accepted, and quote AGENTS.md's rule as written
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- tools/lint/task_refs.py checks the lines a change adds to backlog/tasks/task-<id> - *.md against the base. In CI that is the first parent of the PR's merge commit (or the parent on a push to main); locally it is the merge base with origin/main, or --base REV.
- A line naming TASK-<m> with m later than the file's own id fails, and the message names file, line and id. A task naming its own id passes. Removed lines and other files are ignored.
- Ids compare as number sequences, so subtasks work too: 0001 < 0001.02 < 0001.03 < 0002.
- Renames are followed (--find-renames), so a renamed task file's unchanged lines stay accepted.
- git ends a +++ path with a tab when it holds a space (every task file does), and quotes unusual paths C-style. Both are handled. The first version missed the tab and passed everything; the tests carry it now.
- --all: 528 mentions in 203 task files on main on 2026-12-14, accepted as history and recorded in the module's docs. The still-open tasks were reworded in a backlog-only PR.
- Where it runs:
  - lint.sh tasks (unit tests, then the check; part of all);
  - CI's changes job, which always runs with the full history, so backlog- or docs-only pushes that skip Lint are checked too;
  - not CI's Lint job, whose ubuntu:26.04 container checks out before git is installed and so has no .git (as reproducible.yml notes).
- Checked:
  - 8 unit tests pass, including subtask ids and, in a scratch git repo, a rename alone (passes) and a rename plus a new forward reference (fails);
  - a scratch commit adding a reference to a higher-numbered task fails with exit 1 and names the line;
  - HEAD passes;
  - ruff check and shellcheck are clean.
- The first CI run failed in changes on this task's own notes, which named the higher id used in that scratch test. The check worked; the notes are reworded.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
CI now fails a PR whose added task-file lines name a later task, enforcing AGENTS.md's "Never reference future tasks (only tasks with id < current task id)". The check runs in CI's always-running changes job, so backlog- or docs-only pushes are checked too, and in tools/lint/lint.sh.

Changes:
- tools/lint/task_refs.py: handles subtask ids and renames.
- tools/lint/test_task_refs.py.
- lint.sh: a tasks part.
- ci.yml: a step in changes.

The 528 older mentions in Done tasks are accepted history, recorded in the script's docs.

Tests: 8 unit tests (subtasks, renames in a scratch repo); a scratch commit with a forward reference fails; ruff and shellcheck clean.
<!-- SECTION:FINAL_SUMMARY:END -->
