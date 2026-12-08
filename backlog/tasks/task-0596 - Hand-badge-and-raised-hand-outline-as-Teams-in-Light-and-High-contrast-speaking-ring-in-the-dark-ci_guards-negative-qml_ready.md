---
id: TASK-0596
title: >-
  Hand badge and raised-hand outline as Teams in Light and High contrast;
  speaking ring in the dark; ci_guard's negative qml_ready
status: In Progress
assignee:
  - '@claude-badge-parity'
created_date: '2026-12-08T19:21:00Z'
updated_date: '2026-12-08T19:21:00Z'
labels:
  - meetings
  - theme
  - ci
  - perf
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0592 (PR #312), which matched dark meeting tiles to Teams and measured that Light and High contrast still differ: Teams' Light hand badge is #FAFAFA with a 1 px #D1D1D1 border, radius 20, count #252423, and its raised-hand outline 4 px #EAA300; in High contrast the badge is black with a white border and count, and the outline 4 px white. OST keeps main's earlier values (white badge with #EBEBEB, 3 px #EAA300 in both). The speaking outline's thin inner ring is #F5F5F5 outside High contrast and Teams' dark value was not measured. Separately, CI's startup guard (tools/perf/ci_guard.sh) failed once with 'PERF qml_ready -69' (run 48119993562 attempt 1), which the guard read as no qml_ready. Built so far: Theme.qml's handBadge, handBadgeBorder, handRaised and handRaisedWidth (TASK-0592) with dark values; the HC badge (#000000, #FFFFFF border, white count) already matches Teams.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' Light and High contrast hand badge and raised-hand outline re-measured on a Windows 11 test PC (read-only WebView2 debugging, debugging port removed and Teams' settings restored afterwards)
- [ ] #2 Light and High contrast use Teams' values through Theme.qml's handBadge, handBadgeBorder, handRaised and handRaisedWidth (and the badge count colour); Dark unchanged from TASK-0592
- [ ] #3 The speaking outline's inner ring measured in a dark Teams meeting with a test account talking (virtual mic), and OST fixed if it differs
- [ ] #4 Live check in Light, High contrast and Dark with screenshots against Teams
- [ ] #5 ci_guard: the cause of the negative qml_ready found and fixed, a negative time fails as a wrong origin rather than passing or reading as missing, a real slow startup still fails; tests in desktop/tests/ci_guard.test.mjs
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. ci_guard: find why qml_ready went negative (CI log of run 48119993562 attempt 1), fix the time origin, make a negative time fail as a wrong origin, tests with a uutils-like fake date (red drill against main's guard).
2. Measure Teams desktop on testpc2 (OST Test 2) over read-only WebView2 debugging in Light, High contrast and Dark: hand badge, raised-hand outline, and the speaking outline with a test account speaking via a virtual-mic tone.
3. Theme.qml: Light/HC values in handBadge, handBadgeBorder, handRaised, handRaisedWidth (+ a count colour entry); speaking inner ring if it differs.
4. Live check on linuxlt or testpc1 (OST_QML_DIR with a main harness build), Light/HC/Dark, screenshots against Teams; restore Teams' theme and remove the debugging port.
<!-- SECTION:PLAN:END -->
