---
id: TASK-0888
title: >-
  Pre-join lobby as Teams 26334: the account card, Change and the footer stay
  while you wait
status: To Do
assignee: []
created_date: '2026-12-18T19:41:00Z'
updated_date: '2026-12-19T02:09:00Z'
labels:
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In Teams 26334.1703.5459.7547 (testpc2, read 2026-12-18 in a branded meeting, s36), the lobby keeps the pre-join's account card with Change and its footer ("Need help?") while "Hi, <name>. Someone will let you in shortly." waits for the organizer. Join now is disabled and the audio options are greyed. OST's lobby view hides the account card and the footer (PreJoin.qml: accountCard and helpLink are hidden while win.lobby), as measured on 26304 (TASK-0716 / TASK-0738). The branded lobby showed this, so it looks like a 26334 lobby change rather than a theme one. It needs an unthemed 26334 lobby readout before OST changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's lobby, without a theme, is recorded live at 1184 and 1008 wide in Light: the account card, the title and subtitle, the panels' states, Join now and Cancel, and the footer, with their geometry and the exact Teams version
- [ ] #2 OST's lobby matches it side by side, in Light, Dark and High contrast
- [ ] #3 OST's pre-join outside the lobby is unchanged
- [ ] #4 Without a theme, OST's footer link "Need help?" sits where Teams 26334 puts it: its text at the left of a 76.3 px link box centred in the footer at 686 of 712 (Teams' ink 554-613 of 1184 and 466-525 of 1008), checked on screen side by side
<!-- AC:END -->
