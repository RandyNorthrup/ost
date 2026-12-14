---
id: TASK-0777
title: >-
  Calendar card in Dark and High contrast: coloured RSVP icons, HC button fill,
  message box not focused
status: In Progress
assignee: []
created_date: '2026-12-13T18:03:00Z'
updated_date: '2026-12-14T03:28:00Z'
labels:
  - calendar
  - card
  - theme
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An invitation's calendar card differs from Teams desktop 26334 in Dark and High contrast (Light matches). (1) RSVP icons: Teams keeps them coloured in both themes, Accept's check green, Decline's X red and Tentative's ? plum (brightest stroke pixels: Dark #53AD53 / #D7787B / #E9A3CE, HC #53AC53 / #DF7B7E / #EBA5D0; the exact values are to be read from Teams' DOM); OST draws them in theme.textStrong in Dark (#C7C7C7) and #FFFFFF in HC (CalendarView's RSVP Row, iconColor theme.pick(c, theme.textStrong, "#FFFFFF")). (2) In HC Teams' card is #000000 with the yellow top line, and its Join, ▾, Chat, Accept, Decline and Tentative buttons are filled #292929 with a 1 px #666666 border (the message box border #666666, #959595 under it); OST's buttons are #000000 with a #FFFFFF border. (3) OST opens the invitation card with the message box focused (caret, #7F85F5 border in Dark, #1AEBFF in HC), as Teams on the web did on 2026-11-29 (CalendarView's details.onOpened). In the Teams 26334 captures the box isn't focused (#575757 in Dark), but those cards were opened with a synthetic click over CDP, so a real click must confirm it before OST changes. Teams: testpc2, ost-test2, 1600 x 852, theme set only through teams_theme.sh, captures t3d_card_open / t3h_card_open, 2026-12-12 10:14-10:20 UTC (02:14-02:20 PT). OST: cal13 (#475 at a9d66be57) in testpc2 WSL as ost-test2, 1600 x 852, the profile's dark and highContrast themes, captures f8d_card3 / f8h_card2, 2026-12-13 17:51-18:01 UTC (09:51-10:01 PT). Test events "OST audit invite open" etc. (deleted afterwards). Screenshots are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An invitation card's Accept, Decline and Tentative icons use Teams' colours in Light, Dark and High contrast (values read from Teams 26334's DOM)
- [x] #2 In High contrast the card's buttons are filled and bordered as Teams' (#292929, 1 px #666666), the message box border as Teams'
- [ ] #3 Where the keyboard focus goes when an invitation card opens is checked with a real click in Teams 26334, and OST puts it there too
- [ ] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334's values, read from its DOM on testpc2 as OST Test 2 (2026-12-14 03:08-03:20 UTC / 2026-12-13 19:08-19:20 PT; Teams' theme through teams_theme.sh, back to Light after; the card opened with a trusted click, CDP Input.dispatchMouseEvent):
- RSVP icons (I.fui-Icon-font), the same in Dark and High contrast: Accept #54B054, Decline #E37D80, Tentative #ECA5D1. Join's and Chat's are white.
- Card buttons in Dark and High contrast: fill #292929, a 1 px #666666 border, the label white. The message box: #292929, #666666 at the top, #ADADAD at the foot.
- Focus after a real click: the card's Tentative button (document.activeElement), with no visible ring. The message box isn't focused.
Built so far (task-0777-card-colours): RSVP icons #54B054 / #E37D80 / #ECA5D1 in Dark and High contrast; High contrast's card buttons #292929 with a #666666 edge; the message box #292929, #666666 edge, #ADADAD foot in Dark and High contrast; no focus in the message box on open (Teams' own focus goes to its Tentative button; OST's stays on the card, so Esc closes it). Left: AC #3's exact focus target and AC #4's side-by-side captures in a test2 window.
<!-- SECTION:NOTES:END -->
