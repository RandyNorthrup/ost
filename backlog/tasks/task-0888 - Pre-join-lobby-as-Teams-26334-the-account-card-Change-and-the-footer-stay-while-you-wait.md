---
id: TASK-0888
title: >-
  Pre-join lobby as Teams 26334: the account card, Change and the footer stay
  while you wait
status: Done
assignee: []
created_date: '2026-12-18T19:41:00Z'
updated_date: '2026-12-19T10:12:00Z'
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
- [x] #1 Teams 26334's lobby, without a theme, is recorded live at 1184 and 1008 wide in Light: the account card, the title and subtitle, the panels' states, Join now and Cancel, and the footer, with their geometry and the exact Teams version
- [x] #2 OST's lobby matches it side by side in Light, Dark and High contrast, in what the lobby itself changes; the pre-join's own Dark and High contrast differences are a separate task
- [x] #3 OST's pre-join outside the lobby is unchanged
- [x] #4 Without a theme, OST's footer link "Need help?" sits where Teams 26334 puts it: its text at the left of a 76.3 px link box centred in the footer, at 688 of 712 in Light and Dark and 686 in High contrast (Teams' ink 554-613 of 1184 and 466-525 of 1008), checked on screen side by side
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

- s40, 2026-12-19 08:05-08:26 UTC, live: Teams 26334.1703.5459.7547 on testpc2 as ost-test2 and OST as ost-test3 (testpc2's WSL, #769's head harness) waited in the same lobby. The meeting was test-only, organised by ost-test5 through OST on winpc's WSL, with this meeting's lobby set to OrganizerOnly. Teams was read without a theme in Light, Dark and High contrast at 1184 and 1008, before and in the lobby. Teams went back to Light after, the meeting was cancelled (calendar-id fallback), and meetx5 was already signed in.
  - Footer DOM: "Need help?" (12/16, 16 tall, padding-right 16) sits in a flex row 32 tall with 8 above and below, centred, and that row closes the screen's column. The link is at 688 of 712 in Light and Dark, before and in the lobby. High contrast draws a 1 px frame round the window (viewport 711, content inset 1), so the row ends at 710 and the link is at 686. The theme's 24 px info button makes the row taller (s37/s38: 686).
  - "Test mic and speaker" in the lobby: no tooltip on hover, only the underline and #444791. A click opens Teams' test dialog (600 x 384). Escape closed it.
  - Dark lobby: Computer audio's header is #1F1F1F (#292929 before the lobby), the other cards stay #292929 with #525252 borders, the unchosen labels and Change are #5C5C5C, and Join now is #141414 with #5C5C5C text and no border.
  - High contrast lobby: Computer audio keeps its #1AEBFF band and border, its ring and dot #3FF23F, its label black. The other cards are filled #3FF23F, border and all, with black labels. Join now is black with #3FF23F text and no border. Change is #3FF23F.
  - Light lobby: as s39. Join now has no border, only Teams' shadow.
  - OST side by side (s40 grabs): Light matched, apart from the items below that are the same before the lobby. The footer x matched (553.85 vs 553.84 at 1184, 465.85 vs 465.84 at 1008).
- Changed after s40 (PreJoin.qml):
  - the test link works in the lobby;
  - the footer rule no longer singles out Dark;
  - Dark's lobby header #1F1F1F;
  - High contrast's lobby options as Teams';
  - no border on the disabled Join now in Dark and High contrast;
  - the lobby title 37 (compact 31) from the heading's top: OST's 16 px heading is 22 tall, Teams' 21.
- Not lobby-only, so filed as a separate pre-join task: Dark's cards #292929, High contrast's missing logo and the block closing up (title 158.36), High contrast's unusable Phone card and chosen-card border, the 1 px frame, the radio labels' x (55.17 vs 48), the test link's hover colour, and the buttons' shadow.

- s41, 2026-12-19 09:50-09:58 UTC, live, OST only (Teams was read in s40). #769's head harness ran 7176cd39f's tree. OST as ost-test3 on testpc1's WSL waited in the lobby of a test-only meeting that ost-test5 organised through OST on winpc's WSL, with this meeting's lobby set to OrganizerOnly. Both profiles were already signed in. The meeting was cancelled after (calendar-id fallback).
  - AC #2, against s40's Teams readout, in Light, Dark and High contrast at 1184 and 1008:
    - the title 37 under the heading's top (226 at 1184; 231 at 1008, Teams 230.78);
    - Dark's lobby header #1F1F1F, Join now without a border;
    - High contrast: the chosen ring and dot #3FF23F on the #1AEBFF band, the other cards filled #3FF23F with black labels, Join now black with #3FF23F text and no border.
    - What still differs is the same before the lobby (the logo and the frame in High contrast, Dark's card fill, the radio labels' x). It is filed as its own pre-join task.
  - AC #4: "Need help?" at 688 in Light and Dark and 686 in High contrast, x 553.85 (Teams 553.84) at 1184 and 465.85 (465.84) at 1008.
  - "Test mic and speaker" in the lobby: a real pointer hover underlines it, and a click opens the test dialog ("Do you hear the test sound?") while the call stays in the lobby. It closed cleanly.
  - AC #3: outside the lobby, only the footer's place (AC #4) and the disabled Join now's border in Dark and High contrast (Teams' disabled button) change. Every other change is gated on the lobby, as the diff shows.

- Codex (#769): in the High contrast lobby with another option chosen, Computer audio's card is now filled #3FF23F like the other unchosen options, because a black label on black was unreadable. The Light and Dark header shading applies only when Computer audio is chosen, as read: the unchosen cards keep their colour. Teams wasn't read with another option chosen in the lobby, so this follows the rule read for the other options.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The pre-join lobby now matches what Teams 26334.1703.5459.7547 draws without a theme, in Light, Dark and High contrast. It was read live in s39 and s40 and confirmed side by side in s41, 2026-12-19.

Changes (PreJoin.qml):
- Account card: it stays in the lobby, with Change disabled, its accessible action included.
- Title: the meeting's title sits under "Hi, <name>. Someone will let you in shortly.", 37 (compact 31) under the heading's top.
- Audio options: disabled as while connecting, without the old fade, the chosen label as it was. Computer audio's header turns #F5F5F5 in Light and #1F1F1F in Dark.
- High contrast: the options are shaded as in Teams.
- Test mic and speaker: it keeps working in the lobby, as Teams' does.
- Join now: the disabled button has no border in Dark and High contrast.
- Footer: it stays in the lobby. "Need help?" sits at 688 of 712 in Light and Dark and at 686 with the theme's info button. High contrast is also at 686, because of Teams' 1 px window frame there.

The pre-join's own Dark and High contrast differences, the same before and in the lobby, are a separate task.

Tests: JS tests 547/547, qmllint_pr_check, changelog lint, SPDX and task_refs, plus the live checks s39-s41.
<!-- SECTION:FINAL_SUMMARY:END -->
