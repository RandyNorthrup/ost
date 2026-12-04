---
id: TASK-0528
title: >-
  OpenSSF silver: input validation for every external input, close the open
  risk-register items
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:45:00Z'
updated_date: '2026-12-04T05:46:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OpenSSF Best Practices silver `input_validation` (MUST) is Partly: the threat model's residual risk register still lists inputs that are not checked. TASK-0459 and TASK-0460 (and 0454, 0456, 0458, 0462, 0464, 0466, 0483) are Done; the register still shows them as being fixed. Open: H-04/C-03 Rust side and M-06 lang (raw HTML in cards, calendar and event bodies, body_for_display blocklist), M-01 (card image caps, SVG, data: URLs, thumbnail_allowed unused), M-05/H-11/clipedit (native media code), M-08.1/.3 (live-event upstream address and body cap), the Trouter socketio host, and the meeting-attachment Preview file type.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each open input-validation item in the risk register is fixed with tests, or documented as accepted with the reason
- [ ] #2 Every external input (Graph/Skype JSON, Trouter frames, SDP, deep links, files, clipboard, drag and drop, card JSON, URLs) has its validation documented with code references
- [ ] #3 The threat model's residual risk register shows the current status of every item, including the Done fix tasks
- [ ] #4 Work needed in files owned by other agents (calling outgoing/incoming, CallWindow.qml, zbus/keyring/tray) is recorded in the notes instead of edited
- [ ] #5 docs/security/openssf-best-practices.md input_validation row updated with the evidence
<!-- AC:END -->
