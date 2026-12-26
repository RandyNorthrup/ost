---
id: TASK-1113
title: 'Lint: QML strings in the tests'' plain regular expressions too'
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-24T16:54:00Z'
updated_date: '2026-12-25T22:31:00Z'
labels:
  - lint
  - ci
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
qml_text_strings.py (TASK-1106) skips JavaScript regular expression literals, so a node test that checks QML with assert.match(qml, /...backend\.personalAccount\n/) went unseen when lint round 3d renamed the line (the node tests caught it late). Read a regular expression that is plain text apart from escapes as the text it matches; count the others in the output so the gap stays visible.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A plain regular expression literal in a test (escapes only) is checked as the text it matches
- [ ] #2 Any other regular expression is skipped and the output gives their count
- [ ] #3 online_default.test.mjs with the old personalAccount spelling against 3d's MeetingForm is red; the new spelling is clean
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: branch lint-qml-regex (5b940e19d, local, never pushed or merged). On that branch: qml_text_strings.py reads a regular expression literal that is plain text apart from escapes as the text it matches; any other is skipped and counted; test_qml_text_strings.py has 3 new cases, red against the old code, and the drill on lint round 3d's commit is red with the old spelling. The criteria were ticked there; they are unticked here because main doesn't have the code (collection 2026-12-25). Owner: ci.
<!-- SECTION:NOTES:END -->
