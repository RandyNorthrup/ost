---
id: TASK-0888
title: >-
  Pre-join lobby as Teams 26334: the account card, Change and the footer stay
  while you wait
status: In Progress
assignee: []
created_date: '2026-12-18T19:41:00Z'
updated_date: '2026-12-19T04:48:00Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- s39, 2026-12-19 04:20-04:28 UTC, live: Teams 26334.1703.5459.7547 on testpc2 as ost-test2 in Light, waiting in the lobby of a test-only meeting organised by ost-test5 through OST. test5's meetings carry no theme; test1-3 have the test branding policy. The lobby was held by this meeting's AutoAdmittedUsers OrganizerOnly. The meeting was cancelled after (calendar-id fallback), and the meetx5 profile signed in for the run was signed out.
  - AC #1, 1184 wide; 1008 the same, scaled:
    - The account card stays (446.8, 32, 290 x 66), its Change disabled (#BDBDBD).
    - Heading: "Hi, OST. Someone will let you in shortly." (20/600, 16 at 1008, at y 188.86). The meeting's title is under it (14/600 #424242, at 225.86; 230.78 at 1008).
    - The audio options are disabled: radios #BDBDBD, Computer audio's label #424242, the others #BDBDBD. Computer audio's header is #F5F5F5. "Test mic and speaker" keeps #4F52B2.
    - Join now is disabled (#F0F0F0, text #BDBDBD) and Cancel is enabled. The footer link stays.
  - AC #4, footer link without a theme:
    - x matches exactly (ink 554-613 at 1184, 466-525 at 1008).
    - y: Teams' unthemed Light link is at 688 (ink 692-703). It is at 686 with the theme's info button in the row and in High contrast (s37/s38). OST now follows that, leaving unthemed Dark at 686 until it is read.
    - Cause, from Teams' code: the footer adds the InfoButton only for a branded meeting (module 41381: background or logo, and the wide layout), and the row takes the tallest item's height. High contrast's 686 without the button is unexplained; the footer's DOM is to be read next time.
- Changed in OST (PreJoin.qml):
  - the account card stays in the lobby, Change disabled;
  - the meeting's title under the lobby heading, with the date line hidden there;
  - the radios disabled in the lobby as while connecting, without the old 45% fade; Room audio's label #424242 like the others;
  - Computer audio's header #F5F5F5 in the Light lobby;
  - "Test mic and speaker" keeps its link colour, with Teams' "waiting to join" tooltip and no test;
  - the footer stays in the lobby, with the footer link's rule.
- Still to read: OST waiting in an unthemed lobby side by side (AC #2); Teams' unthemed Dark and High contrast lobby (the header's grey there); the footer's DOM; the test link's hover and click in the lobby.
<!-- SECTION:NOTES:END -->
