---
id: TASK-0962
title: 'Teams: a pending team jump ends after its tries and matches by id'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-22T01:12:00Z'
updated_date: '2026-12-26T22:58:00Z'
labels:
  - teams
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. Main.qml pendingTeam isn't cleared after its 6 tries and can match by name only, so a later teams reload can jump to that team (or another with the same name) and open its Add members dialog.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 pendingTeam is cleared after its tries and matches by team id
- [x] #2 Test
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The wait out of Main.qml into a component of its own, as it is, with a test that shows the bug
2. The wait owns its reloads and ends by itself; an answer without ids matches nothing
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: the wait is desktop/qml/NewTeamJump.qml now. It matches by the new team's own ids (group or thread), reloads the teams itself up to 6 times, 3 s apart, and then ends; signing out ends it too. Before, only a changed list was counted as a try: a reload that brings the same list signals nothing, so the wait never ended. An answer without ids no longer waits for a team with the same name (Teams 26334 counts such an answer as failed for a team from a template and for a new group; what its Clone team does wasn't found).

AC #2: desktop/tests/tst_new_team_jump.qml, 9 tests. With main's logic in the component 5 of them fail, each at its own check: a team that comes after the tries opened (`[Sales,19:new@thread.tacv2,true]` for `[]`), another team with the same name opened, 2 reloads for 6. With the fix all pass, here and on GitHub's Qt 6.10 (run 52019161998). Rust tests: 6094 passed (run 52018633513).

Not checked live: no team was created.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The jump to a team you just made ends after its 6 tries and matches by the team's ids only. A later teams reload no longer opens that team, or another with the same name, with its Add members.
<!-- SECTION:FINAL_SUMMARY:END -->
