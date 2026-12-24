---
id: TASK-1113
title: 'Lint: QML strings in the tests'' plain regular expressions too'
status: Done
assignee:
  - '@ci'
created_date: '2026-12-24T16:54:00Z'
updated_date: '2026-12-24T16:55:00Z'
labels:
  - lint
  - ci
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
qml_text_strings.py (TASK-1106) skips JavaScript regular expression literals, so a node test that checks QML with assert.match(qml, /...backend\.personalAccount\n/) went unseen when lint round 3d renamed the line (the node tests caught it late). Read a regular expression that is plain text apart from escapes as the text it matches; count the others in the output so the gap stays visible.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A plain regular expression literal in a test (escapes only) is checked as the text it matches
- [x] #2 Any other regular expression is skipped and the output gives their count
- [x] #3 online_default.test.mjs with the old personalAccount spelling against 3d's MeetingForm is red; the new spelling is clean
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
qml_text_strings.py reads a JavaScript regular expression literal that is plain text apart from escapes (\. \( \n and the like) as the text it matches, and checks it like a string literal. Any other (a class, a quantifier, an alternative, an anchor, the i flag) is skipped, and the output gives their count, so the gap stays in sight.

Why: online_default.test.mjs checks MeetingForm.qml with assert.match(qml, /readonly property bool personalAccount: backend\.personalAccount\n/). Lint round 3d renamed that line, and the check stayed silent; only the node tests caught it.

Tests: test_qml_text_strings.py has 3 new cases (online_default's regexes read, skipped ones counted with their lines, the 3d hit found); they are red against the previous code. Drill on 3d's first section commit: the old spelling is red ("online_default.test.mjs:47 ... gone from MeetingForm.qml"), the fixed one clean; #943's version was silent on it. 147 more literals are checked in the tree today; 250 regular expressions in 39 test files are counted as skipped.
<!-- SECTION:FINAL_SUMMARY:END -->
