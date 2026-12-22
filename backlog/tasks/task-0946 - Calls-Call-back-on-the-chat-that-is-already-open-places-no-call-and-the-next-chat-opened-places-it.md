---
id: TASK-0946
title: >-
  Calls: Call back on the chat that is already open places no call, and the next
  chat opened places it
status: To Do
assignee: []
created_date: '2026-12-22T00:12:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in #833's check E (2026-12-21, leg E5): OST was on its 1:1 chat with OST Test 2 (left open by the earlier legs), a test call had just ended, and a call to OST Test 2 (the harness's rc call, the same path as Call back) opened the chat but placed no call: no signaling at all in the log, so the recording-start smoke after it never had a call.

Cause (main, desktop/qml/Main.qml): every "open the chat, then call" path sets window.callAfterOpen and calls chatBackend.openChatWith; the call is placed in onCurrentChatIdChanged. When that chat is already the current one, currentChatId doesn't change, so no call is placed, and callAfterOpen stays true: the next chat the user opens, whoever it is with, gets a call placed at once. The paths: Call back from a missed call (openChatRequested callback:), Call on a person (onCallPerson), Activity's Call back (onCallBack), and the harness's rc call.

Teams 26334 places the call whatever chat is open.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Call back, Call on a person, Activity's Call back and the harness's rc call place the call when that 1:1 chat is already the open one
- [ ] #2 A pending call-after-open never places a call on a later, unrelated chat switch: it is for the chat it was asked for, and dropped when that chat can't be opened
- [ ] #3 Tests that fail without the fix (a QML test of the open-then-call flow, with the chat already open and with a different chat opened afterwards), red drill
- [ ] #4 Live, with the call bar agent's check: right after a test call, OST calls Teams desktop from the chat already open, the call connects, and a recording started and stopped in it (callWindow.recorderCommand) shows its compliance recording lines; on the v4/c Trouter socket (after TASK-0823)
<!-- AC:END -->
