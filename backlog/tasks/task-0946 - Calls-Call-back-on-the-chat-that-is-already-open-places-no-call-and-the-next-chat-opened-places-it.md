---
id: TASK-0946
title: >-
  Calls: Call back on the chat that is already open places no call, and the next
  chat opened places it
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-22T00:12:00Z'
updated_date: '2026-12-25T19:59:00Z'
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
- [x] #1 Call back, Call on a person, Activity's Call back and the harness's rc call place the call when that 1:1 chat is already the open one
- [x] #2 A pending call-after-open never places a call on a later, unrelated chat switch: it is for the chat it was asked for, and dropped when that chat can't be opened
- [x] #3 Tests that fail without the fix (a QML test of the open-then-call flow, with the chat already open and with a different chat opened afterwards), red drill
- [ ] #4 Live, with the call bar agent's check: right after a test call, OST calls Teams desktop from the chat already open, the call connects, and a recording started and stopped in it (callWindow.recorderCommand) shows its compliance recording lines; on the v4/c Trouter socket (after TASK-0823)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Restored at the 2026-12-25 backlog collection: this file was taken off main on 2026-12-21 to travel with its fix's PR, which didn't carry it. Shipped in #848 (8c29692e2, release/0.6.1; v0.6.1). #1: CallInOneOnOne binds the call to its chat and places it at once when that chat is open; Call back (toasts, missed calls, Activity), Call on a person and the harness's call command (HarnessTimers.qml callInOneOnOne) all go through it. #2: the call is never placed on a later switch, and one that can't be placed says so. #3: call_after_open.test.mjs (6), tst_call_in_one_on_one.qml (14), backend_chat_new_chat_tests.rs; red drill: the old flags fail 9 of 14 (test1 rung for test2). Actions runs 50943160613 and 50943160209. #4 stays open: #848 says a live check would follow on the 0.6.1 build, and no record of it was found. Owner: calls.
<!-- SECTION:NOTES:END -->
