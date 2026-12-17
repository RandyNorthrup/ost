---
id: TASK-0780
title: >-
  Branded meeting pre-join and lobby as Teams 26334 (meeting customization
  policy: logo, image, accent colour)
status: In Progress
assignee:
  - '@claude-meetx'
created_date: '2026-12-13T19:06:00Z'
updated_date: '2026-12-17T01:45:00Z'
labels:
  - calls
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With Teams Premium, a meeting organized by a user under a Teams meeting customization (branding) policy shows its meeting theme: the organization's logo, a brand image and an accent colour, on the pre-join screen and the lobby (waiting) screen. The coordinator is applying a custom policy, 'OST test branding' (neutral OST TEST logo and backgrounds), to test1/test2/test3 only; it can take hours to apply. OST's pre-join (desktop/qml/PreJoin.qml, TASK-0716 / TASK-0738 layout) draws no meeting theme. Once the policy shows in Teams desktop, read Teams 26334's pre-join and lobby for a branded meeting over CDP on testpc2 (organizer and invitee, Light / Dark / High contrast, 1184 and 1008 wide): where the logo, image and colour go, their sizes, the theme toggle if any, and where Teams gets them (teamsMeetingBrandingPolicy in effectivePolicies, the meetingThemes entry, AMS image URLs; src/api/meeting_branding.rs already reads the policy for TASK-0641's backgrounds). Match OST.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams 26334's branded pre-join and lobby are recorded live: logo, image, accent colour, their geometry, and the policy fields they come from
- [ ] #2 OST's pre-join and lobby show the meeting theme as Teams does for a branded meeting, checked side by side at 1184 and 1008 wide, in Light, Dark and High contrast
- [ ] #3 Meetings without a theme are unchanged (the TASK-0716 / TASK-0738 layouts)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304.1215.5447.8183, live 2026-12-15 22:41 UTC (testpc2's client was rolled back to this build at 04:39 UTC; read from its package) (testpc2, ost-test2 as organizer). The meeting "OST watermark check (test accounts only)" was scheduled from OST, about 10.5 h after the "OST test branding" policy was granted (2026-12-15 04:11 UTC, test1-3; theme "OST TEST theme", accent #167878, logos 800x800, theme images 1440x810). The pre-join was opened from the meeting's link. Screenshots: meetx scratch shots/s26-teams-prejoin-1184.png and -1008.png.
  - Logo: the OST TEST logo replaces the Teams logo above the title, as a 44x44 image (a blob: URL). It sits at 570,126.86 at 1184x712 and at 482,137.78 at 1008x712. The account card, title and date are unchanged otherwise.
  - Accent: Teams draws the theme colour on the camera toggle and the selected radio (#247A7A in the capture, anti-aliased from #167878), on Join now (#1C6463 while focused), and on the "Change" and "Test mic and speaker" links.
  - Background: a light blue-grey gradient (#DBE0F0 mid-left, #E6E8F0 under the logo, fading to #F5F5F5 at the bottom) where an unbranded pre-join is plain #F5F5F5. The theme image itself isn't visible as such.
  - DOM: meeting-branding-v9-provider, meeting-branding-v0-provider and calling-screen-background are present. No background-image style holds the theme image.
- Next: OST reads the meeting's brandingInfo (Teams' meetingDetails carries it; OST's call log lists the key) and draws the logo, accent and background. Then the lobby screen, and Dark and High contrast.

- brandingInfo, captured from OST's own call log (test3's Meet now, 2026-12-17 01:30 UTC, under "OST test branding"):
  - defaultTheme names the theme by identity.
  - meetingBrandingThemes[] = {identity, displayName, enabled, brandAccentColor "#167878", logoImageLightUri / logoImageDarkUri, backgroundImageLightUri / backgroundImageDarkUri}, as media store (asyncgw) objects .../views/imgpsh_fullsize.
  - enableMeetingBackgroundImages is true, with meetingBackgroundImages[] (the organization backgrounds), and enableLobbyLogoBranding / enableLobbyBackgroundBranding are false.
- Built:
  - api::meeting_branding::branding_info (meetingDetails wherever the answer has it) and meeting_theme (the enabled default theme, #RRGGBB, media store pictures only), with unit tests.
  - The pre-join's preheat puts the theme in prejoin_info_json, fetches its pictures (video_effects::theme_image: Skype token, cached by object id), then sends the details again with file:// pictures if the pre-join still shows that meeting.
  - PreJoin.qml swaps in the theme's logo (44 x 44), draws its background picture behind the page, and colours the pre-join's brand spots (Join now, toggles, chosen radio, links) with the accent. Hover is a darker accent until Teams' ramp is read. Not in High contrast. Unthemed meetings are unchanged.
- To do: the live side-by-side check (light and dark, 1184 and 1008), Teams' hover and focus shades, and the lobby screen.
<!-- SECTION:NOTES:END -->
