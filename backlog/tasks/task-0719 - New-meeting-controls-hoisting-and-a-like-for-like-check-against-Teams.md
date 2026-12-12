---
id: TASK-0719
title: 'New meeting controls: hoisting and a like-for-like check against Teams'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T01:27:00Z'
updated_date: '2026-12-12T05:15:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In Teams with New meeting controls on (Teams Labs NewMeetingControls, per-device opt-in), More's controls with hoistingBehaviour come onto the bar for the rest of the call once used: Captions, Rooms, RTT, Facilitator and the app sections when active, Timer and Whiteboard when clicked, Notes when clicked or badged (callingControlsSessionSettings, hoistControl + positionAsLastInGroup: last in the group More's grid names as its placeholder, "secondary", so just before More with no divider). OST never hoisted. Also compare the whole new-controls bar with Teams desktop (testpc1 26304, lab on; testpc2 26334): order and grouping, More's 3x3 grid and the list under it, sizes, icons.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Captions, Rooms, RTT and Facilitator come onto the bar just before More once on, Timer and Notes once clicked, and stay for the call, as Teams
- [ ] #2 A pinned or unpinned control is not hoisted again; a new call starts with nothing hoisted
- [ ] #3 The new-controls bar, More grid and list match Teams desktop side by side (order, grouping, sizes, icons), differences fixed or recorded
- [ ] #4 Unit tests cover the hoisting order and which controls hoist
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' hoisting (hoistingBehaviour in the layout config, callingControlsSessionSettings, hoistControl + positionAsLastInGroup) and measure it on testpc1 (Teams 26304, lab on).
2. ubar: hoisting() from the config; Customization.hoisted placed last in the grid's placeholder group (secondary), out of the grid; pinned/unpinned excluded.
3. CallWindow: each trigger from hoisting(): WhenActive on Captions/RTT/Rooms/Facilitator on, WhenClicked/WhenNotified on click; reset per call.
4. Side by side with Teams (OST spatest as ost-test1, toggle on, --call-bar-test=newcontrols): bar, More grid and list, sizes, icons, checked states; fix what differs.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on testpc1 (ost-test1, New meeting controls lab on, Light, confirmed with teams_theme.sh --verify-only), Meet now, 2026-12-12 03:51-05:10 UTC under acct-ost-test1 + teams-testpc1; OST harness build (main + this branch + TASK-0713) in testpc1 WSL as ost-test1 joining the same meeting, --call-bar-test=newcontrols (toggle on), More captured on screen (wslshot) while held open.
- Bar: Mic▾ Camera▾ Share | React Chat People Copilot Controls More, Leave▾; same order, grouping and 56 px pitch in OST. Hoisting: Captions on -> `… Controls Captions More`, no divider; Captions stays after captions off; Notes clicked -> `… Captions Notes More`; both leave the grid (Teams' grid with Captions hoisted: Record Transcribe Facilitator / Interpreter Timer Notes / Rooms RTT). OST logs the same bar, hoisted list and grid.
- More: grid cells 70 x 53 at Teams' x/y (Record at 519,102 in a 1024 window), Get more apps and agents 284 x 33, the list rows View›, Join info›, Settings›, Report a concern, Help at a 34 px pitch: OST's popup lines up with Teams' to a pixel or two.
- Whiteboard: not in Teams' grid live (enableWhiteboardButtonInUbar off), not in OST's: never hoisted (unit test).
- Fixed from the comparison: (1) Facilitator showed a chevron; Teams lists Enable voice only with ECS enableMultiModalAi (off for the test accounts), so with an empty menu there is no chevron (grid, More row, pinned). (2) A checked control's glyph is the filled one in Teams (Captions on, Notes open, More open); OST drew the regular glyph in brand. (3) The open-panel underline sits 1 px under the button (rows 88-89, bar edge 91); OST's was 4 px lower, hidden under the More popup. (4) With no microphone Teams is muted (muted Mic glyph); OST drew the level glyph. (5) OST's glyphs sat at half pixels and came out blurred; now on whole pixels. (6) Controls was disabled after a short-link join when the chat's properties read was throttled (HTTP 429): the organizer and full link now come from the join's answer first (meetingChatProperties / meetingDetails.joinUrl), as Teams takes them from the meeting's details; the title too ("Meeting with OST Test 1", was "Meeting").
- Teams 26334 (testpc2, ost-test2) also runs the centred layout (Mic▾ Camera▾ Share | React Chat People Controls More; no Copilot for that account).
<!-- SECTION:NOTES:END -->
