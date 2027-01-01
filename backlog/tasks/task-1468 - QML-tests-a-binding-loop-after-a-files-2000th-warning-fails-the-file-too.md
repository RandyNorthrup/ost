---
id: TASK-1468
title: 'QML tests: a binding loop after a file''s 2000th warning fails the file too'
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2027-01-01T04:11:00Z'
labels:
  - testing
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tools/ci/qml-tests.sh fails a test file when its output has a "Binding loop detected" (TASK-0923). Qt's test runner prints at most 2000 warnings a file, though, and says nothing after that: a loop past the 2000th stays unseen and the file is green. Found on 2027-01-01 with TASK-0857.02: tst_calendar_behind_a_page.qml prints 4027 warnings without the limit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 qml-tests.sh runs every file without the limit of 2000 warnings, on both of its runner calls
- [ ] #2 Shown by a drill: a file with a loop after its 2000th warning is green with the old script and red with the new one, on Qt 6.10 and 6.11
- [ ] #3 The whole suite is green with the new script on Qt 6.10 and 6.11; the files that turned red are fixed, with no list of exceptions
- [ ] #4 The files that print more than 2000 warnings are listed in the notes with their number and their most frequent line
<!-- AC:END -->
