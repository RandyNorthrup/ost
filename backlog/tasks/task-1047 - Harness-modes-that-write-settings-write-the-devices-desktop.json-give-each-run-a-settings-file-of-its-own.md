---
id: TASK-1047
title: >-
  Harness modes that write settings write the device's desktop.json: give each
  run a settings file of its own
status: To Do
assignee: []
created_date: '2026-12-24T02:31:00Z'
labels:
  - testing
  - harness
dependencies:
  - TASK-0778
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0778 on 2026-12-24: OST's settings file (desktop.json, backend.rs settings_path) belongs to the device, not to the profile; every OST_PROFILE on a PC shares it. A harness mode that writes a setting (theme, background, camera, devices, layout and the like) changes it for every profile on that PC and for whoever runs OST there next. Putting the value back at the end doesn't cover a crash, a kill or two runs at once.

Built so far: TASK-0778 added OST_HARNESS_SETTINGS (read by test-harness builds only: a settings file of the run's own), and its two Style my room modes refuse to run without it or in the default profile (main.rs style_my_room_test_error, with a test and a drill). A first grep finds 28 HarnessMode_*.qml files calling setSetting, setBackground, setCameraDevice or setTheme; some may only read or only write in memory, so the list must come from the code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every harness mode that writes a setting is listed with the settings it writes, read from the code
- [ ] #2 Each of them refuses to run without OST_HARNESS_SETTINGS (or no longer writes settings), with a test of the refusal and a drill that goes red without it
- [ ] #3 The harness runners and slot scripts that start those modes give them a settings file of their own, and the parity brief's harness section says so
<!-- AC:END -->
