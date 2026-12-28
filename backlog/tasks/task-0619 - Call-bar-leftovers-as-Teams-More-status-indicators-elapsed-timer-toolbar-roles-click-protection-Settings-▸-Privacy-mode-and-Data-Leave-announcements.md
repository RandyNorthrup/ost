---
id: TASK-0619
title: >-
  Call bar leftovers as Teams: More status indicators, elapsed timer, toolbar
  roles, click protection, Settings ▸ Privacy mode and Data, Leave announcements
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-27T00:24:00Z'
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
- [x] #1 The timer shows the meeting's elapsed time from Teams' call start timestamp when joining a running meeting, formats HH:MM:SS with a zero-padded hour, and has the "Elapsed time" tooltip and aria label
- [x] #2 When indicators don't fit, a "More status indicators" button holds the overflowed ones as Teams does
- [x] #3 The bar exposes toolbar/group accessibility roles where a slot holds more than one control (checked with an accessibility inspector)
- [x] #4 A click on the bar within 2000 ms of a layout shift under the pointer is swallowed
- [x] #5 More ▸ Settings ▸ Privacy mode and Data appear where Teams shows them (verify live flags first), or the item is recorded as off in Teams
- [x] #6 Live side-by-side with Teams desktop on a running meeting joined late, and QML tests for timer format and click suppression
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' timer start, toolbar roles, click protection, Leave menu rules.
2. Build them; node tests for the clock and click protection.
3. Live: Teams desktop timer and tooltip on testpc1; OST harness.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Timer from conversationStartTime (Teams' callStartTimestamp → whenCallStartDateRetrieved), HH:MM:SS padded, tooltip/aria "Elapsed time 03:34" (measured on testpc1).
- Toolbar roles as Teams (UIA on testpc1): the indicators slot "Calling indicators" and the controls slot "Meeting controls" are toolbars when they hold more than one control, else groups.
- Click protection (ubarLayoutShiftProtection 2000 ms, live ECS) and Leave announcements built; node tests desktop/tests/call_bar.test.mjs.
- Off live: More status indicators (enableIndicatorOverflowInUbar false), Privacy mode (enablePrivacyModeForMeeting false), Data (enableMeetingDataDonation false). Unfollow / End monitoring: OST has no follow or agent-monitoring calls.
- Leave ▾ as Teams: Leave and End meeting for the organizer only, Leave on all my devices with more than one device (a 1:1 call's ▾ then holds only that); the open-panel bar is 66 % of the button, 5 px under it. Restart event and moderators: not yet (Restart's rule to be read from Teams' bundles; OST has no moderator role).

- AC8 (partial): Leave ▾ rules done (Leave/End meeting for the organizer only, Leave on all my devices alone in a 1:1 call, the open-panel bar). Not done: Restart event (Teams shows it with enableUbarRestartEventLeaveMenuButton, live on, in a town hall or staged meeting before it ends; restarting needs the event-restart protocol captured from a live town hall) and moderators (OST has no moderated-meeting role).

Built so far (2026-12-10, #330): the timer from conversationStartTime, padded MM:SS / HH:MM:SS with "Elapsed time 03:34" tooltip and name (measured in Teams), toolbar names "Calling indicators" / "Meeting controls", the 2000 ms click protection, Privacy mode / Data and the indicator overflow recorded as off in Teams' live flags (so not shown, as in Teams), Leave announcements and Teams' Leave menu items; QML tests in desktop/tests/call_bar.test.mjs. Checked against Teams desktop on testpc1 joining a running meeting. Left: Unfollow / End monitoring labels (AC6) and Restart event plus moderators for End meeting (AC8; needs the restart protocol).

- AC6 (2026-12-10): not producible in the test tenant. Teams labels Leave "Unfollow" only in meeting follow mode (enableMeetingFollowMode, absent from the tenant's ECS, so off) and "End monitoring" only for a call-queue supervisor's Monitor/Whisper/Barge (MWBT; needs a call queue with supervisors and Teams Phone, which the tenant lacks).
- AC8 (2026-12-10): Restart event built: Leave ▾ ▸ Restart event when Teams' Mt holds (enableUbarRestartEventLeaveMenuButton and a town hall, or enableUbarRestartNonTownhallMeetings and a green room) for the organizer; Teams' confirmation ("Are you sure you want to restart the event?" / "All attendees will automatically rejoin as if joining the event for the first time." / Restart); then updateMeetingLiveState phase "restarting", as Teams' meetingRestartCall resolver (producer role, not an attendee endpoint; code 61 counts as done). Moderators for End meeting stay unproducible (no moderated meetings in the tenant).

- AC8 live (2026-12-10, testpc1, a town hall organized by ost-test1): OST as the organizer joined the green room, started it, and Leave ▾ read Leave, End meeting, Restart event; Teams desktop as the same organizer showed the same three items in the same order. Restart sent updateMeetingLiveState phase "restarting"; the service ended everyone's call, and rejoining found the event back in its green room (Teams' Start meeting), as Teams' restart does. The town hall was cancelled afterwards.

State check 2026-12-26 (main 169e81628): still open, both for want of a tenant that has them (the notes above): #6's Unfollow and End monitoring labels (meeting follow mode, a call queue with supervisors) and #8's moderators (a moderated meeting). The rest of #8 is built; Restart event and the organizer's Leave menu were seen live beside Teams on 2026-12-10. No slot can close them here; the coordinator decides.

State check 2026-12-27 (main 56b5ee54d): #6 and #8 left this task for one of its own, "Calls: Leave's words and menu in follow mode, monitored calls and moderated meetings" (the coordinator's decision): Unfollow, End monitoring and moderators need a tenant that has them. What was #7 is #6 now.
What was built for the two and seen: Restart event and the organizer's Leave menu, live beside Teams on 2026-12-10; the open-panel bar, measured on testpc1 on 2026-12-12. Built without a recorded check, so it went along to the new task: the announcements "Leaving..." and "You have left the call", and "Leave on all my devices" alone in a 1:1 call's menu.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The call bar's leftovers are as in Teams (#330 and after):
- The timer counts from the meeting's start, zero-padded, with "Elapsed time" as tooltip and name; measured in Teams on testpc1, joining a running meeting.
- The bar's slots are toolbars or groups for screen readers ("Calling indicators", "Meeting controls"), and a click within 2000 ms of a layout shift under the pointer is swallowed (desktop/tests/call_bar.test.mjs).
- "More status indicators", Privacy mode and Data are off in Teams' live settings, so OST doesn't show them either.
- Leave's menu holds what Teams' does, Restart event included.
The cases our test tenant can't produce (follow mode, monitored calls, moderated meetings) have a task of their own.
<!-- SECTION:FINAL_SUMMARY:END -->
