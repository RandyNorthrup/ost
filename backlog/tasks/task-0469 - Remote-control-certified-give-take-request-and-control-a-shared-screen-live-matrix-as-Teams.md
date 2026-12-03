---
id: TASK-0469
title: >-
  Remote control certified: give, take, request and control a shared screen,
  live matrix as Teams
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T04:26:00Z'
updated_date: '2026-12-03T04:26:00Z'
labels:
  - calling
  - qa
  - remote-control
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy wants OST's remote control "fully tested and certified": give control, take control, request control and controlling someone else's shared screen, in calls and meetings, working exactly like Teams desktop. PR #167 (TASK-0460) changed the trust boundaries (input only while granted, injector stopped on take back / release / control ended / share stopped, viewer accepts only the sharer, ost/ frames dropped, no key logging, a fresh grant restarts the injector) and none of it has run live.

Built so far: the protocol (src/calling/screen_control.rs), key and mouse mapping (screen_control::keys, remote_input.rs), the RemoteDesktop portal injector (remote_input.rs, desktop/src/presenting.rs), the call window's Take control / Give control / request card (TASK-0210, TASK-0324), and the TASK-0460 security gates. Earlier live runs: OST typed into a Teams-shared Notepad (2026-11-16, 2026-11-26), Teams drove linuxlt's pointer once (2026-11-18); the portal prompt was dismissed in every later run, so OST-as-sharer injection is otherwise unverified.

This task writes the test matrix, runs every row live between test accounts in isolated test desktops (never Randy's linuxlt session), fixes what fails, adds automated coverage, and writes the certification report.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A written test matrix (OST sharer with Teams and OST viewers, sharer offers first and hand-over, Teams sharer with OST controller, multi-screen and scaling, Wayland and X11 portal flow, call types, security rows, room remote) is in this task, each row with its result
- [ ] #2 Every row was run live between test accounts in an isolated test desktop, with pass or fail and evidence (test-window screenshots or GIF plus logs); rows that could not run say why and are not marked passed
- [ ] #3 Every bug found in the protocol, mapping, UI parity, state machine or cleanup is fixed
- [ ] #4 Unit tests cover the key and mouse mapping and the control state machine, and a CI test drives request, give, input and take back through the media control plane against a local fake peer
- [ ] #5 docs/qa/remote-control-certification.md has the matrix and results, environments with versions, evidence links, known limits and automated coverage
<!-- AC:END -->
