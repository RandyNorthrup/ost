---
id: TASK-0628
title: >-
  Call end as Teams: close at once on leave, Rejoin after reconnect failure,
  answered elsewhere, short-call prompt, network reconnect
status: To Do
assignee: []
created_date: '2026-12-09T01:04:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §12 L934-L945): a normal leave closes the call window at once. Abnormal ends show the retry screen: reconnect failed ("Rejoin" / "Rejoin meeting" / "Call back" / "Try again"), removed, not admitted, breakout closed; "Call was answered elsewhere". Before reconnect failed Teams tries to reconnect after a network loss (call controller replacement / reconnect). Short calls may prompt "We noticed your call was pretty short…".
Gap items: docs/parity/gaps-calls-meetings.md §16 (4 items).
Built so far: RetryScreen.qml (denied, not admitted, removed, breakout refused; TASK-0106), call quality survey (CallQualitySurvey.qml; TASK-0104, TASK-0360); a 2 s "Call ended" before closing (Main.qml:1633); no reconnect code.

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Leaving a call or meeting normally closes the call window at once, as Teams desktop does, checked side by side
- [ ] #2 After a network loss OST tries to reconnect the call as Teams does, and on failure shows the Rejoin / Call back screen
- [ ] #3 A call answered on another device shows "Call was answered elsewhere"
- [ ] #4 The short-call prompt shows under Teams' rule and routes like the quality survey
- [ ] #5 Unit tests for end-reason mapping; live check with a dropped network on linuxlt
<!-- AC:END -->
