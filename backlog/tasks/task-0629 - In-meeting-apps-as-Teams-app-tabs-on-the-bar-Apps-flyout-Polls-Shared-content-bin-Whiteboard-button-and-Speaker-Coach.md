---
id: TASK-0629
title: >-
  In-meeting apps as Teams: app tabs on the bar, Apps flyout, Polls, Shared
  content bin, Whiteboard button and Speaker Coach
status: To Do
assignee: []
created_date: '2026-12-09T01:04:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' call bar Apps button (MeetingAppsAddButton, tooltip "Find apps and more"; new controls "Get more apps and agents", docs/spec/new-meeting-controls.md §164) opens a flyout of the meeting's installed/pinned meeting apps plus store entry, and opens them as in-meeting side panes. The bar layout (src/calling/ubar_layout.json) also carries WhiteboardButton, MeetingContentBinButton (Shared content, hoisted WhenActive, E2EE-hidden) and MeetingCoachButton (Speaker Coach, Language and speech ▸, spec call-and-meeting-window.md §1.8 L335). Polls is a meeting side-pane app.
Gap items: docs/parity/gaps-calls-meetings.md §2 (1 item: app tabs on the bar), §18 (3 items: Apps flyout, Speaker Coach, Polls/Shared content/Whiteboard).
Built so far: Apps button and tooltip (desktop/qml/CallWindow.qml:6276), a hard-coded flyout (CallWindow.qml:5217) with Whiteboard/Clipchamp opening the browser; Q&A pane (TASK-0199), Whiteboard sharing (TASK-0214), Copilot (TASK-0188), Facilitator (TASK-0073), Interpreter (TASK-0225), RTT (TASK-0062).

App tabs on the bar (spec call-and-meeting-window.md §1.3 #14, §1.4 L183): with enablePlatformTabSection, the PlatformTabSection shows one button per app tab pinned to the meeting (icon and name), opening that app's meeting side panel; AsFirst, so it overflows into More. Built: PlatformTabSection is in src/calling/ubar_layout.json:324 but Facts::shows returns false for it; meeting chat tabs and Add a tab exist (TASK-0173, TASK-0395).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Apps flyout lists the same apps, order and Get more apps entry as Teams desktop for the same meeting, checked side by side
- [ ] #2 Picking a meeting app (e.g. Polls, Whiteboard) opens it as Teams does (in-meeting side pane or stage), not in the browser
- [ ] #3 Shared content (MeetingContentBinButton) shows and lists the meeting's shared files as Teams when content was shared
- [ ] #4 Whiteboard bar button opens the meeting whiteboard as Teams
- [ ] #5 Speaker Coach appears under Language and speech ▸ exactly when Teams shows it and gives its private feedback as Teams
- [ ] #6 A meeting with app tabs pinned shows one bar button per tab in PlatformTabSection (Teams' order, icon, name); clicking opens the app's meeting side panel; the buttons overflow into More in bar order (unit test in ubar.rs)
- [ ] #7 Live comparison with Teams desktop on testpc in a test meeting
<!-- AC:END -->
