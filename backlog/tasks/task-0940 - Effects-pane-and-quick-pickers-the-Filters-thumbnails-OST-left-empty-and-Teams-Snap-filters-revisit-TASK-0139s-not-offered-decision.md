---
id: TASK-0940
title: >-
  Effects pane and quick pickers: the Filters thumbnails OST left empty, and
  Teams' Snap filters (revisit TASK-0139's not-offered decision)
status: To Do
assignee: []
created_date: '2026-12-21T09:54:00Z'
labels:
  - calls
  - video-effects
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen side by side on 2026-12-21 (TASK-0721 s52, Teams 26334.1703.5459.7547, ost-test2, testpc2):
- **Pane:** Teams' Filters accordion showed None, the chips Frames, Styles, Snapchat and Maybelline, and a grid of Frames thumbnails (Animated golden spark, Animated purple gradient, ...). OST's pane, in testpc2's WSL with no camera, showed None, the chips Frames and Styles, and no thumbnails, although its quick filters had loaded (3).
- **Pre-join quick picker:** Teams showed Cat on Head by Snap, Basic by Snap and Sweet. OST's quick filters are Sweet, Animated purple gradient and Blue waves.
TASK-0139 decided not to offer Snapchat and Maybelline (third-party video apps). Teams 26334 now puts Snap filters first in the quick picker, so that decision needs checking against Teams' current quickPickerFilters and the apps' availability for a work account. Built so far: the Custom Filters app, the Frames and Styles chips and the quick filters (TASK-0139).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Find why OST's pane showed no Frames thumbnails in s52, fix it, and add a test
- [ ] #2 Read Teams 26334's quick picker filter list and the Snapchat and Maybelline apps' gates. Either offer them as Teams does, or record why OST can't, in the spec
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->
