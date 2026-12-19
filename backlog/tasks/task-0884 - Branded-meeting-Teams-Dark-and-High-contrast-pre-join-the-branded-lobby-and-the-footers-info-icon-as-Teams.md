---
id: TASK-0884
title: >-
  Branded meeting: Teams' Dark and High contrast pre-join, the branded lobby and
  the footer's info icon, as Teams
status: Done
assignee: []
created_date: '2026-12-18T16:48:00Z'
updated_date: '2026-12-19T02:09:00Z'
labels:
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0780 made OST's pre-join draw a meeting's Teams Premium theme, checked live against Teams in Light, with the Dark shades computed by Teams' own recipe. Still unread from Teams:
- its Dark branded pre-join (the background gradient's colour over the dark picture: the light one is rgb(240, 240, 240) to clear at 70%, and OST draws none in Dark yet), and whether its Dark colours are the shades OST computes;
- its High contrast branded pre-join (OST keeps Teams' own colours and no picture there);
- the branded lobby ("Hi, <name>. Someone will let you in shortly." over the theme);
- the info icon after "Need help?" in the branded pre-join's footer, which OST doesn't draw.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams 26304's branded pre-join in Dark and High contrast and its branded lobby are recorded live: background layers, colours, logo, and the footer's info icon and what it opens
- [x] #2 OST's branded pre-join in Dark and High contrast and its branded lobby match Teams side by side at 1184 and 1008 wide
- [x] #3 A meeting without a theme still shows OST's unthemed pre-join and lobby as before
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- s36, 2026-12-18 19:15-19:32 UTC, Teams 26334.1703.5459.7547 on testpc2 as ost-test2. The meeting was ost-test3's test-only one (the OST TEST theme), with this meeting's lobby set to OrganizerOnly by OST (test3, organizer). Read in Light, Dark and High contrast (teams_theme.sh), each with the pre-join and the lobby after Join now.
  - Dark: [data-tid=calling-screen-background] is #1F1F1F. ::after holds the dark picture (cover, centred) and ::before lays linear-gradient(rgb(20, 20, 20) 0%, transparent 70%) over it. The footer band is #1F1F1F from y 676. Logo 570, 126.86, 44 x 44.
  - Dark shades exactly as OST computes them from Teams' recipe: Join now #36B5B5 (hovered #33A8A8) with black text; the toggle, the chosen radio and the links #2C9494.
  - High contrast: no theme at all, so no picture and no logo (neither the theme's nor Teams' own). The centred block closes up: the title 165-184 against 194-213 in Light, and panels and Join now 28-29 px higher. Teams' High contrast colours throughout: Join now white (hovered #1AEBFF), the toggle #1AEBFF, Change and the links yellow (#FFFF00).
  - Footer, Light and Dark only: an InfoButton labelled "information", 24 x 24 at 610.14, 682 (1184 wide), right after "Need help?" (534, 686, 76 x 16). Its icon is rgb(66, 66, 66) / rgb(214, 214, 214). Clicked, it showed a note: "Custom images aren't reviewed by Microsoft. Learn more".
  - Teams' code (calling-app's pre-join footer, read from its public bundle): the button shows for a branded meeting (isMeetingBranded). Its strings are calling_prejoin_screen_footer_branding_notice_tooltip_text_desktop(_learn_more), and the link is ECS calling.brandingDisclaimerLearnMoreLink, by default https://support.microsoft.com/office/use-meeting-themes-for-teams-meetings-fbfd826d-1112-4790-918a-5a82cac8250e (target _blank).
  - The branded lobby keeps the same layers, logo and footer in Light and Dark, and none in High contrast. Its account card and footer staying while you wait is a 26334 lobby change, tracked separately.
- Changed in OST:
  - the Dark gradient;
  - the footer band in the background's own colours (#F5F5F5 / #1F1F1F);
  - no logo with a theme in High contrast, the block closing up by the logo and its gaps (59 px less block height, so 29.5 higher, centred);
  - the High contrast Change link yellow (theme.hcLink);
  - the InfoButton and its note. "Learn more" opens through backend.openExternal (the system browser); the markup holds only an internal href.
- The note's surface (size, type, arrow) follows Fluent's InfoButton defaults; it is to be checked live with the side by side.

- s37, 2026-12-19 00:25-00:42 UTC, Teams 26334.1703.5459.7547 on testpc2 as ost-test2 against this branch's harness (f111b1ff7) as ost-test3. Same test-only meeting set-up, cancelled after (calendar-id fallback). Light, Dark and High contrast at 1184 and 1008.
  - Shades and layers as s36.
  - The note (Teams' InfoButton popover, Light and Dark): 264 x 58 at 609, 618 (button at 610.14, 682), 12 px padding, a 1 px clear border, radius 4, a shadow-16 glow and #FFFFFF / rgb(41, 41, 41). Its text is 12/16 px in #242424 / #FFFFFF. "Learn more" is underlined in #247A7A / #2C9494, href the ECS link, target _blank. The arrow is 8.5 px, centred on the button at the surface's bottom edge.
  - OST before the fit: 264 x 64 (14/20 text), 8 above the button. Now 12/16 text, padding 13 (12 + the border), 6 above, x -1.14, the arrow at the button's centre.
  - Footer: Teams' "Need help?" box sits at 686 (ink 690-701), with or without a theme; OST's was 2 px lower (ink 692-703). It moves up 2, and the info button with it to Teams' 682.
  - High contrast: Teams' title and panels went up 28.2-28.5 (1184: Computer audio 275.86 to 247.36; 1008: title 197.78 to 169.56). OST's went up 29.5. OST now cuts 57 from the block and keeps the heading 2 under its top, so 28.5.

- s38 confirm look, 2026-12-19 02:00-02:07 UTC, Light, Teams 26334.1703.5459.7547 on testpc2 against this branch's harness (4c8752d11).
  - Exactly as Teams': the note (264 x 58 at 609, 618; 12/16 px text #242424; "Learn more" #247A7A) and the info button (610.14, 682 at 1184; 522.14, 682 at 1008). The footer text's rows are the same (ink 690-701 in both).
  - One difference: "Need help?" sat 8 px right of Teams' (ink 542-601 against 534-593). Teams draws it at the left of a 76.3 px box (the text, then 16.3 to spare) that is centred, or 20 left of centre beside the info button. The same 8 px shows without a theme (s37 High contrast: Teams 554-613, OST 562-621, and at 1008 466-525 against 474-533). OST now places the text at that box's left in the wide layout.

- Closed 2026-12-19, agreed with the coordinator. Every theme item was confirmed live against Teams 26334.1703.5459.7547 (s36-s38): the Dark layers and shades, High contrast with no theme and no logo and the block closing up, the info button and its note, and the branded lobby's layers. AC #1 says 26304; testpc2's Teams had updated itself to 26334 by then, and the brief now takes whatever version Teams installs, recorded with each comparison.
- The branded lobby's theme matches (OST's lobby is the same window with the same theme layers). Teams 26334 also keeps the account card and footer while waiting, which is a lobby change, not a theme one; it is tracked separately with an unthemed 26334 readout.
- AC #3: without a theme nothing changes except the footer link. "Need help?" moved 2 px up and 8 px left, to Teams 26334's place, which is the same with or without a theme. Its on-screen check without a theme is part of that unthemed readout.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A themed meeting's pre-join now matches Teams 26334 in Dark and High contrast, and shows Teams' branding disclaimer. Checked live side by side on 2026-12-18/19 (s36, s37, s38; Teams 26334.1703.5459.7547).

- Dark: the theme's dark picture under Teams' rgb(20, 20, 20)-to-clear (70%) gradient. The footer band takes the background's colour (#F5F5F5 / #1F1F1F).
- High contrast with a theme: no picture and no logo at all. The centred block closes up by 57 px (title and panels 28.5 higher), with Teams' High contrast colours. "Change" uses the system link yellow.
- Branding disclaimer: Fluent's InfoButton after "Need help?" (24 x 24, "information"). It opens Teams' note "Custom images aren't reviewed by Microsoft. Learn more": 264 x 58, 12/16 px, the link in the accent foreground. "Learn more" opens ECS brandingDisclaimerLearnMoreLink (Teams' default otherwise) in the system browser through openExternal. Escape closes only the note.
- Footer link: "Need help?" at the left of Teams' 76.3 px link box, 2 px higher, as Teams 26334 places it with or without a theme.
- Tests: JS 519/519, qmllint clean. Live: the note, the info button, the layers and the shades match Teams' measurements exactly.
<!-- SECTION:FINAL_SUMMARY:END -->
