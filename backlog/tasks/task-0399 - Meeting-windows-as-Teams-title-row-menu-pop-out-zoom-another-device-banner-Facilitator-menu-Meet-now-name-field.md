---
id: TASK-0399
title: >-
  Meeting windows as Teams: title row menu, pop-out zoom, another-device banner,
  Facilitator menu, Meet now name field
status: To Do
assignee: []
created_date: '2026-11-30T05:43:00Z'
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
- [ ] #1 D-04: The pre-join and meeting windows draw Teams' child-window title row with Settings and more (Pin window on top Ctrl+Shift+T, Zoom out, Zoom in, Reset zoom, Report a problem), as Teams desktop does it, checked side by side
- [ ] #2 D-05: Pop-out windows' Settings and more has Zoom out, Zoom in and Reset zoom between Pin window on top and Report a problem, as Teams desktop does it, checked side by side
- [ ] #3 D-06: While the account is in a meeting on another device, every OST window shows "You're in <meeting> on another device. Want to join on this one?" with Join call and a close button, as Teams desktop does it, checked side by side
- [ ] #4 D-07: More ▸ Facilitator's chevron menu holds only Enable voice (the tile turns Facilitator on), as Teams desktop does it, checked side by side
- [ ] #5 D-08: The Meet now pre-join's meeting name field is Teams' white bordered text box (about 300 px), as Teams desktop does it, checked side by side
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: ChildWindowTitleBar.qml (title, Settings and more with Pin window on top and Report a problem) is used by the Help, captions, core-app, chat and channel pop-outs, but not by PreJoin.qml or CallWindow.qml (plain Windows with the system frame); the main window has zoom (Main.qml zoomIn/zoomOut/zoomReset, Ctrl+= / Ctrl+- / Ctrl+0) that the child windows do not offer. The chat list marks a meeting in progress, but nothing tells you the same account is in a meeting elsewhere. CallWindow.qml facilitatorItems builds Turn on/off Facilitator plus Enable/Disable voice. PreJoin.qml titleField is a 270 px TextInput with an underline.
<!-- SECTION:NOTES:END -->
