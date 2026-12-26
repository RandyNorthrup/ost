---
id: TASK-0905
title: >-
  Pre-join in Dark and High contrast as Teams 26334: Dark cards, no logo in High
  contrast, disabled options, the window frame
status: Done
assignee:
  - '@meetx-agent'
created_date: '2026-12-19T08:47:00Z'
updated_date: '2026-12-25T22:30:00Z'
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
- [x] #1 Dark: the pre-join's audio option cards are #292929 with #525252 borders, as Teams', and the other pre-join panels are checked the same way
- [x] #2 High contrast: no logo above the title for any meeting, and the block closes up as Teams' does (the title at 158.36 of 712 at 1184, 169.56 at 1008)
- [x] #3 High contrast: an unusable Phone audio card is filled #3FF23F, border and all, with a black label, and the chosen card's border is #1AEBFF
- [x] #4 High contrast: Teams' 1 px window frame is matched, or the reason it isn't is recorded
- [x] #5 The radio labels sit 55.17 from the card's left, as Teams', at 1184 and 1008
- [x] #6 "Test mic and speaker" has Teams' hover colour (#444791 in Light; Dark and High contrast read live), and the buttons' shadow is matched or recorded as not drawn
- [x] #7 Checked side by side live in Light, Dark and High contrast at 1184 and 1008, with the exact Teams version
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. From s40's readout (Teams 26334.1703.5459.7547, no theme, 1184 and 1008), set the pre-join's Dark page and card fills, Cancel's resting fill, the radios' place, and High contrast's logo, unusable options, chosen-card edge and window frame.
2. Read live what s40 didn't capture: the test link's hover colour in Dark and High contrast, Cancel's hover, and the buttons' box-shadow values. Code them from the reading.
3. Confirm side by side live in Light, Dark and High contrast at 1184 and 1008.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- s42, 2026-12-19 18:40-18:59 UTC, live:
  - Setup: Teams 26334.1703.5459.7547 on testpc2 as ost-test2 and OST (#788's head, 64f94cc0) as ost-test3 on testpc2's WSL opened the pre-join of a test-only meeting. ost-test5 organised it through OST on winpc's WSL, didn't join, and cancelled it after (calendar-id fallback). Teams was read in Light, Dark and High contrast at 1184 and 1008, then put back to Light. Both profiles were already signed in.
  - Teams' DOM: page #F5F5F5 / #1F1F1F / #000000, account card #FFFFFF / #292929 with shadow 4, audio cards #FFFFFF / #292929 with #E0E0E0 / #525252 edges. Radio indicators 20 px at the card's left + 23, labels at + 55, the chosen one's edge the brand.
  - Cancel: rest is the page's fill with a #D1D1D1 / #666666 / #FFFFFF edge and shadow 4 (none in High contrast). On hover the fill stays #F5F5F5 in Light, turns #3D3D3D in Dark and #1AEBFF in High contrast, the edge #C7C7C7 / #757575 / #1AEBFF.
  - Join now: shadow 2 (rest #5B5FC7, hover #4F52B2 in Light; Dark #4F52B2 then #5B5FC7).
  - Change in Light is #4F52B2.
  - The test link's hover didn't take in this read (its colour stayed at rest), so its Dark and High contrast hover is still to read. Light's #444791 is from s40.
  - OST side by side (s42 grabs): Dark's page, cards, account card, video panel and Cancel match. The radios' labels are at 685.17 as Teams'. High contrast has no logo and the title at 160.5 (Teams 158.36, with its 1 px inset).
- Changed after s42: Cancel's hover fill, hover edge and shadow 4; Join now's shadow 2; Change's Light colour.

- Codex (#788): the window's covering Rectangle still painted theme.pane (#1A1A1A in Dark), so s42's OST Dark page was #1A1A1A, not #1F1F1F (its page pixel reads 26). The rectangle now takes the pre-join's page fill. Dark's cards, account card, video panel and Cancel matched in s42.

- The links' hover colour, from Teams 26334.1703.5459.7547's own code (its hashed-assets, copied read-only from testpc1 on 2026-12-20; module 368077's themes): colorBrandForegroundLink #4F52B2 / #7F85F5 / #FFFF00, colorBrandForegroundLinkHover #444791 / #9299F7 / #FFFF00. Light's matches s40's live read. OST's links (Change, Test mic and speaker) now use it on hover.

- s43, 2026-12-20 19:08-19:15 UTC, live, OST only (#788's head 74757124f): ost-test5 (winpc's WSL) opened its own unthemed pre-join. A real pointer hover read each theme's link and Cancel colours. The meeting was cancelled after.
  - Links on hover: #444791 / #9299F7 / #FFFF00, underlined.
  - Cancel: rest #F5F5F5 / #1F1F1F / #000000, hover #F5F5F5 / #3D3D3D / #1AEBFF, as Teams' s42.
  - Page, account card, video bar, Cancel and the computer card's header pixels match s42's Teams shots in all three themes.
  - In High contrast OST's title and panels sat 28.5 higher than Light, where Teams' sat 30.5 (s42: title 158.36, Computer audio 247.36, Cancel 586.64).
- Cause of the 2 px, from s42's DOM: High contrast's 1 px frame puts Teams' content 1 in and 3 shorter, half a pixel of the shift. The rest is Teams' block 60 shorter without a theme (the panels 30 up), where with a theme it was 57 (s36/s37), and its heading 1 over the logo gap's end instead of 2 under it. OST now closes up the unthemed block by 60 with the heading at -1, leaving the themed case as it was.

- s46, 2026-12-20 22:32-22:36 UTC, live, OST only (#788's head 7a77250bb): ost-test5 (winpc's WSL) opened its own unthemed pre-join; the meeting was cancelled after, with 0 binding loops in the log.
  - High contrast without a theme: title 159 at 1184 (Teams 158.36) and 170 at 1008 (169.56); Computer audio 248 (247.36) and 261 (260.55); Cancel 588 (586.64) and 576.5 (575.44). This is the same sub-pixel to one-pixel offset Light has against Teams, and High contrast's 1 px frame accounts for the rest of the half pixel.
  - The themed path at 1184 in High contrast (a theme set on the pre-join over RC) is unchanged: title 160.5, Computer audio 249.5 (57 shorter, heading 2 under), as s36/s37 matched Teams.
  - Light and Dark were unchanged (title 189/200, Computer audio 278/291, Cancel 618/606.5).
  - Pixels: High contrast's chosen card edge #1AEBFF and an unusable Phone audio card filled #3FF23F with a black label (OST and Teams). Cancel's shadow 4 under it, close to Teams' (209, 219, 231 against 209, 210, 222), and Join now's shadow 2.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The pre-join now matches Teams 26334.1703.5459.7547 in Dark and High contrast, before and in the lobby. It was read live in s40 and s42 (Teams) and checked side by side in s43 and s46 (OST), at 1184 and 1008, on 2026-12-19 and 2026-12-20.

Changes (PreJoin.qml, PreJoinCancelButton.qml):
- Dark: the page is #1F1F1F, and the cards (account card, video panel, audio options) are #292929, set by the pre-join itself because the app's pane and surface tokens are a step darker.
- Cancel: the page's colour at rest. On hover it stays #F5F5F5 in Light, turns #3D3D3D in Dark and #1AEBFF in High contrast, with the edge NeutralStroke1Hover. It casts Fluent's shadow 4, none in High contrast; Join now casts shadow 2.
- Links (Change, Test mic and speaker): Teams' colorBrandForegroundLink and LinkHover from its theme code (#4F52B2 then #444791, Dark #7F85F5 then #9299F7, High contrast #FFFF00). Change in Light is #4F52B2, not the brand fill.
- Radios: 23.17 in from the card's edge, labels at 55.17.
- High contrast:
  - no logo for any meeting;
  - without a theme the block closes up by 60 with the heading 1 over the logo gap's end, read from Teams' DOM; with a theme it stays at 57;
  - an option you can't choose is filled #3FF23F with a black label, and the chosen card is edged #1AEBFF;
  - a 1 px white frame runs round the window. OST's content isn't inset by it, which costs half a pixel.

Tests: JS 547/547, the Cancel QML test 7/7, qmllint_pr_check, and the live checks above.
<!-- SECTION:FINAL_SUMMARY:END -->
