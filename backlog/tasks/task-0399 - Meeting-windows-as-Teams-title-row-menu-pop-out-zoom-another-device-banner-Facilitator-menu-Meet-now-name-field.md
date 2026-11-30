---
id: TASK-0399
title: >-
  Meeting windows as Teams: title row menu, pop-out zoom, another-device banner,
  Facilitator menu, Meet now name field
status: Done
assignee:
  - '@t399'
created_date: '2026-11-30T05:43:00Z'
updated_date: '2026-11-30T07:31:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope D), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditD.md, under its D-number, with screenshots and text dumps in audit/shots-D/ (t-* Teams, o-* OST).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 D-04: The pre-join and meeting windows draw Teams' child-window title row with Settings and more (Pin window on top Ctrl+Shift+T, Zoom out, Zoom in, Reset zoom, Report a problem), as Teams desktop does it, checked side by side
- [x] #2 D-05: Pop-out windows' Settings and more has Zoom out, Zoom in and Reset zoom between Pin window on top and Report a problem, as Teams desktop does it, checked side by side
- [x] #3 D-06: While the account is in a meeting on another device, every OST window shows "You're in <meeting> on another device. Want to join on this one?" with Join call and a close button, as Teams desktop does it, checked side by side
- [x] #4 D-07: More ▸ Facilitator's chevron menu holds only Enable voice (the tile turns Facilitator on), as Teams desktop does it, checked side by side
- [x] #5 D-08: The Meet now pre-join's meeting name field is Teams' white bordered text box (about 300 px), as Teams desktop does it, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 on winpc (CDP, bundles): pop-out and meeting-window title rows and menus, zoom scope, the other-device banner (DOM, strings, call store), Facilitator split control, Meet now name field.
2. ChildWindowTitleBar: Zoom row (MenuPopup zoom row), app-wide zoom applied per window, Ctrl+= / - / 0, inactive title grey, banner slot.
3. PreJoin and CallWindow get the title row (pin, zoom; none in full screen), layout offset by it.
4. Banner: api::active_calls (user call store), backend other_device_call_json with triggers, OtherDeviceBanner in every window.
5. Facilitator: item toggles, chevron menu only voice, below-end placement.
6. Name field as Teams' Fluent Input.
7. Unit tests, harness (--meeting-window-test, --other-device-test), spec; live side by side with Teams on winpc.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: ChildWindowTitleBar.qml (title, Settings and more with Pin window on top and Report a problem) is used by the Help, captions, core-app, chat and channel pop-outs, but not by PreJoin.qml or CallWindow.qml (plain Windows with the system frame); the main window has zoom (Main.qml zoomIn/zoomOut/zoomReset, Ctrl+= / Ctrl+- / Ctrl+0) that the child windows do not offer. The chat list marks a meeting in progress, but nothing tells you the same account is in a meeting elsewhere. CallWindow.qml facilitatorItems builds Turn on/off Facilitator plus Enable/Disable voice. PreJoin.qml titleField is a 270 px TextInput with an underline.

Research (winpc Teams 26304, 2026-11-29):
- Pop-out / pre-join / meeting Settings and more: Pin window on top | Zoom row | Report a problem; a pop-out's Zoom in zoomed every window (DPR 1.5 -> 1.575 everywhere): one app level.
- Meeting title row hidden in full screen; title greys (#BDBDBD) while inactive.
- Banner: Fluent MessageBar 36 tall #E8EBFA, text #4F52B2, Join call + Close; one call at a time (Close shows the next); Join call opens the meeting's pre-join on "How would you like to join on this device?" (follow-up TASK-0408).
- Teams reads calls from the user call store (api.userstore.skype.com via flightproxy, X-Skypetoken works from OST's token) plus SlimCore push 115/116, which OST's Trouter does not get; OST gets chat Event/Call pushes when a meeting starts or ends.
- Facilitator: enableUbarMultiModalAiSplitControls is on live: tile toggles, chevron = Enable voice only, menu below-end of the chevron.
- Meet now field: white Fluent Input 301.33 x 33.33, 0.67 #D1D1D1, radius 4, 2 px brand line when focused; panels at 226.76.

Live (linuxlt, throwaway ost-test1 profile, ost_t399_mic, v2 build, against Teams 26304 on winpc):
- --meeting-window-test: pre-join title row "Meeting join | OST TEST 399 meeting window", menu Pin | Zoom(100) | Report a problem; Zoom in from it -> 105, pre-join and main window both scale 1.05, menu stays open; pin sets WindowStaysOnTop; name box 301.33 x 33.33 white, 0.67 #D1D1D1, radius 4 at 176.76 (+36 under the banner); meeting window title row, menu, pin; Facilitator item toggles (menuOnly false), chevron menu = ["Enable voice"] (disabled), surface end-aligned under the chevron. Left the call cleanly (MEETINGWINDOW left, call store empty of it).
- --other-device-test with Teams in "OST TEST 399 other device": banner "You're in OST TEST 399 other device on another device. Want to join on this one?" in the main window, the Calls pop-out (title row 68), the pre-join and meeting window; pop-out menu as Teams'; Close hides it. Teams showed the same banner for OST's calls (t-banner-main/calls).
- Not built: Teams' "How would you like to join on this device?" after Join call: TASK-0408.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Meeting windows now match Teams desktop 26304 for D-04 to D-08.

- Pre-join and meeting windows draw Teams' child-window title row (Settings and more: Pin window on top Ctrl+Shift+T, Zoom row, Report a problem; none in full screen; title greys while inactive).
- Every pop-out's menu has the Zoom row; zoom is one app-wide level applied to every window, with Ctrl+= / Ctrl+- / Ctrl+0 there too (MenuPopup gained a `zoom` row).
- "You're in <title> on another device. Want to join on this one?" banner (Join call, Close) in the main window, pop-outs, pre-join and meeting window, from Teams' user call store (api::active_calls, other_device.rs, OtherDeviceBanner.qml); one call at a time, dismissed per session. The two-choice join screen is TASK-0408.
- Facilitator: the item toggles, the chevron holds only Enable / Disable voice, menus open under the chevron end-aligned; pinned it is a split button.
- Meet now name field is Teams' white bordered Fluent Input at Teams' places.

Tests: unit tests for active_calls and event_hub::call_activity; harnesses --meeting-window-test and --other-device-test run live side by side with Teams on winpc. Spec: call-and-meeting-window.md §12b, settings-and-more.md, new-meeting-controls.md.
<!-- SECTION:FINAL_SUMMARY:END -->
