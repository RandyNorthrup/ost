---
id: TASK-0619
title: >-
  Call bar leftovers as Teams: More status indicators, elapsed timer, toolbar
  roles, click protection, Settings ▸ Privacy mode and Data, Leave announcements
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T03:38:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md): §1.3 the indicators slot ends with IndicatorOverflowButton "More status indicators" when indicators overflow; §1.9 the call timer counts from callStartTimestamp(teamsCallId) so a late joiner sees the meeting's elapsed time, format MM:SS then HH:MM:SS with every field zero-padded, `--:--` before the start is known, tooltip "Elapsed time", aria "Elapsed time {{elapsedTime}}"; §1.2 L116-117 role="toolbar"/"group" when a slot holds more than one control; §1.5 L263-268 ubarLayoutShiftProtection {enabled:true, onClickSuppressTimeMs:2000}: while the pointer is over the bar, a click within 2000 ms of a resize, child change or overflow change is swallowed; §1.8 L329 More ▸ Settings ▸ "Privacy mode" and group 3 "Data" ("Collect my meeting data").
Gap items: docs/parity/gaps-calls-meetings.md §1 (5 items: toolbar role, click protection, indicator overflow, timer format, timer start), §3 (1 item: Settings ▸ Privacy mode, Data); §6 (1 item: Leave announcements and labels).
Built so far: indicators (Encryption status, Recording, AI, Interpreter, Live) at desktop/qml/CallWindow.qml:2163-2313; the timer at CallWindow.qml:2355 with clock() at :1130 (unpadded hour) counting from the local connect (:1104); Settings ▸ Chat bubbles / Notifications / Accessibility (src/calling/ubar.rs:923).

Also (spec §4 L533-550): Leave announces "Leaving..." then "You have left the call"; Leave reads "Unfollow" when following and "End monitoring" when monitoring. Built: "Leave room" label (desktop/qml/CallWindow.qml:2444).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The timer shows the meeting's elapsed time from Teams' call start timestamp when joining a running meeting, formats HH:MM:SS with a zero-padded hour, and has the "Elapsed time" tooltip and aria label
- [ ] #2 When indicators don't fit, a "More status indicators" button holds the overflowed ones as Teams does
- [ ] #3 The bar exposes toolbar/group accessibility roles where a slot holds more than one control (checked with an accessibility inspector)
- [ ] #4 A click on the bar within 2000 ms of a layout shift under the pointer is swallowed
- [ ] #5 More ▸ Settings ▸ Privacy mode and Data appear where Teams shows them (verify live flags first), or the item is recorded as off in Teams
- [ ] #6 Leaving announces "Leaving..." then "You have left the call" to screen readers, and Leave reads Unfollow / End monitoring in those modes, as Teams
- [ ] #7 Live side-by-side with Teams desktop on a running meeting joined late, and QML tests for timer format and click suppression
- [ ] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: Restart event, moderators treated as organizers for End meeting, and Leave in the menu only for organizers/moderators (CallWindow.qml:455, 4443-4446; no RestartEvent rule in src/calling/ubar.rs); the ▾ in 1:1 calls with only Leave on all my devices (split is meeting-only, CallWindow.qml:2449); the open-panel bar is the button's full width (CallWindow.qml:6535), not 66 % and 5 px below
<!-- AC:END -->
