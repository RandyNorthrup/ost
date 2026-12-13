---
id: TASK-0784
title: 'Chat list: community and quick view names stop before the hovered ···'
status: To Do
assignee: []
created_date: '2026-12-13T20:35:00Z'
updated_date: '2026-12-13T20:57:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking for overlaps, 2026-12-13 (OST main). On hover a row's ··· (24 x 24 at the row's end, 24 from the list's edge) is drawn over the end of a long name:
- community rows: the name runs to 40 from the list's edge, 16 px under the ··· (Teams' name area for chats and communities ends 58 from the edge, measured 2026-11-29);
- quick view and Copilot link rows: the label is bounded by its badge or the row's end, never by the ···, and the 14-day New badge after it has no right bound;
- team and channel rows: the name runs to 24 from the edge whether or not the ··· shows.
Chat rows already stop the name 10 before the ··· on hover.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A long community name and a long quick view label elide before the hovered ··· (and its badge) in Light, Dark and High contrast, at the narrowest list width
- [ ] #2 A quick view's New badge never runs under the ··· or the count badge
- [ ] #3 Team and channel names elide before the hovered ··· as well
- [ ] #4 With message previews on, a long preview line ends before the hovered ··· (found in the same review, item 3)
- [ ] #5 Every gap before the ··· is Teams 26334's, measured exactly (CDP geometry), for chat, community, team, channel, Copilot and quick view rows and the New badge
- [ ] #6 --chat-overlap-check passes on this branch and fails on main's ChatList.qml
<!-- AC:END -->
