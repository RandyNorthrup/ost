---
id: TASK-0857
title: >-
  Every pointer-only button in the QML is reachable and usable by keyboard: a
  lint rule, a shrinking baseline, fixes in batches
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-17T02:42:00Z'
updated_date: '2026-12-19T01:34:00Z'
labels:
  - qml
  - lint
  - accessibility
  - keyboard
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's chat header call button (Conversation.qml's HeaderAction, a Rectangle plus a TapHandler) takes no keyboard focus: Tab never reaches it and Enter or Space does nothing, while Teams' equivalents are reachable by keyboard (found by the calls agent; TASK-0856 fixes the header itself). The pattern is likely widespread: any Item made into a button with a TapHandler or a MouseArea, instead of a Control. A static check finds them all, a baseline keeps the count from growing, and the fixes land in batches, shared components first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/lint has a check, with unit tests, that flags any QML object acting as a button (a TapHandler with a tap handler, or a MouseArea with onClicked/onPressed/onReleased) that is not a Control and lacks any of: activeFocusOnTab (or a FocusScope owner that forwards focus), Keys handling for Enter/Return/Space, Accessible.role (Button, MenuItem and the like) and Accessible.name
- [x] #2 A decorative or pointer-only object is exempt with a short justification comment the check reads; the exemption without a reason is itself a finding
- [x] #3 CI runs the check (tools/lint/lint.sh) against a per-file baseline that may only shrink, as qmllint's does
- [ ] #4 HeaderAction (Conversation.qml) is fixed here: TASK-0856 dropped its keyboard part; its hover tooltip stays TASK-0856's, coordinated with the calls agent (whoever lands second rebases)
- [ ] #5 Teams' keyboard model is measured first on a test PC (Tab stop order in the main window, chat header, hover bar, compose toolbar, chat list and calendar; which groups use the arrow keys, F6, Home/End) and written in the task
- [ ] #6 A shared RovingGroup gives a group one Tab stop with Teams' arrow-key behaviour; the check accepts items inside it (or inside an enclosing object with roving focus) without a Tab stop of their own, still requiring their role and name
- [ ] #7 The count by file is reported, and the findings are fixed in batches, shared components first, each with a QML test asserting Teams' model for its region (the number of Tab stops through it, arrows within its groups, Enter and Space activating); the look and the mouse behaviour don't change
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams' keyboard model: the walk (UI Automation, focus keys only: Tab, Shift+Tab, F6, arrows, Home, End, Esc; no Enter, Space or typing) is booked on testpc1 (teams-testpc1 + acct-ost-test1) 2026-12-17 06:55-07:25 UTC (22:55 Pacific). testpc1's Teams auto-updated to 26334.1703 tonight, so this walk measures 26334, not the 26304 reference; the log records the version it read.

Walk 1 (testpc1, 2026-12-17 06:55-06:58 UTC, Teams 26334.1703.5459.7547, focus keys only). Chat view: Tab cycles 19 stops: app bar (one stop) > chat list header toolbar > filter toolbar > More filters > chat list tree (one stop) > the item's More chat options > Teams and channels (Jump to) > chat participants > tab list > chat header actions toolbar (one stop) > message list > compose box > formatting toolbar (one stop) > send toolbar > title bar: Collapse app bar, Back, Search, Settings and more, Profile; Shift+Tab reverses. F6 cycles chat list header > chat header > compose > search > app bar; Shift+F6 reverses. Chat list tree: Down/Up move and open, Home first item, End last, Right into the item's ··· button, Left back. Not measured yet (walk 2, 12:05 UTC): app bar arrows, message hover bar, compose toolbar arrows, calendar grid.

Stray, per the stray-message rule: testpc1's Teams was signed in as OST Test 3, not test1, while walk 1 held acct-ost-test1. Two Down presses in its chat list selected and so opened two of test3's unread group chats ('OST meet now check 3', 'OST group test'), which are probably marked read now. Nothing was sent or changed otherwise. Walk 2 holds acct-ost-test3.

Walk 2 (testpc1, 2026-12-17 12:05-12:06 UTC, Teams 26334.1703, acct-ost-test3 held) measured nothing: Teams wasn't the foreground window, so the keys never reached it. Stray, per the stray-message rule: about 40 Tab/arrow/Home/End presses, one Ctrl+3 and a few Esc went to whatever window had testpc1's console foreground then (no Enter, Space or typing). The walk now sends a key only while Teams is the foreground window (Alt-press unlock, GetForegroundWindow checked before every key) and stops otherwise.

Built so far (#693): tools/lint/qml_keyboard.py, a check (with 55 unit tests) that finds every QML item made into a button with a TapHandler or a MouseArea, rather than a Control, and names what it lacks for the keyboard: Tab focus, Enter and Space, an accessible role and name. Items inside a keyboard group (a roving group, an object that takes focus and moves it with the arrows, or one marked `// keyboard-group:`) need only their role and name; `// keyboard: <why>` exempts a decorative or pointer-only one, and an exemption without a reason is a finding. It runs in tools/lint/lint.sh's qml part against a per-file baseline (tools/lint/qml-keyboard-baseline.json, 1873 in 291 files with main's counts) that fails above and gives a notice below, and in the merge loop's PR check on the merged tree; CONTRIBUTING.md documents it. Teams' keyboard model, walked on testpc1 (Teams 26334.1703, walks 1, 3 and 4 above), is written here for the batches. Still to do: the fix batches (AC #4, #6, #7: batch 1 RovingRow / RovingColumn with the message box's toolbars, batch 2 the app bar, then the chat list, the chat header's HeaderAction and the hover bar, whose model is still to be measured, AC #5).
<!-- SECTION:NOTES:END -->
