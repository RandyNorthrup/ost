---
id: TASK-0905
title: >-
  Pre-join in Dark and High contrast as Teams 26334: Dark cards, no logo in High
  contrast, disabled options, the window frame
status: In Progress
assignee:
  - '@meetx'
created_date: '2026-12-19T08:47:00Z'
updated_date: '2026-12-19T15:42:00Z'
labels:
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334.1703.5459.7547 (testpc2, 2026-12-19, s40, read without a theme at 1184 and 1008 for TASK-0888) draws parts of the pre-join differently from OST in Dark and High contrast. They are the same before and in the lobby, so they sit outside TASK-0888, which keeps the pre-join outside the lobby as it was. Read live: in Dark, Teams fills the audio option cards #292929 with #525252 borders, where OST uses #1F1F1F. In High contrast, Teams shows no logo above the title for any meeting, not only a themed one, and the block closes up: the title is at 158.36 at 1184 (Light 188.86). It fills an unusable Phone audio card #3FF23F, border and all, with a black label, and the chosen card has a #1AEBFF border. It also draws a 1 px frame round the window, so its content is inset by 1 and the viewport is 711 tall. In every theme, Teams sets the radio labels 55.17 from the card's left, where OST uses 48. "Test mic and speaker" turns #444791 on hover in Light. Teams' Cancel and Join now cast a soft shadow.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dark: the pre-join's audio option cards are #292929 with #525252 borders, as Teams', and the other pre-join panels are checked the same way
- [ ] #2 High contrast: no logo above the title for any meeting, and the block closes up as Teams' does (the title at 158.36 of 712 at 1184, 169.56 at 1008)
- [ ] #3 High contrast: an unusable Phone audio card is filled #3FF23F, border and all, with a black label, and the chosen card's border is #1AEBFF
- [ ] #4 High contrast: Teams' 1 px window frame is matched, or the reason it isn't is recorded
- [ ] #5 The radio labels sit 55.17 from the card's left, as Teams', at 1184 and 1008
- [ ] #6 "Test mic and speaker" has Teams' hover colour (#444791 in Light; Dark and High contrast read live), and the buttons' shadow is matched or recorded as not drawn
- [ ] #7 Checked side by side live in Light, Dark and High contrast at 1184 and 1008, with the exact Teams version
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. From s40's readout (Teams 26334.1703.5459.7547, no theme, 1184 and 1008), set the pre-join's Dark page and card fills, Cancel's resting fill, the radios' place, and High contrast's logo, unusable options, chosen-card edge and window frame.
2. Read live what s40 didn't capture: the test link's hover colour in Dark and High contrast, Cancel's hover, and the buttons' box-shadow values. Code them from the reading.
3. Confirm side by side live in Light, Dark and High contrast at 1184 and 1008.
<!-- SECTION:PLAN:END -->
