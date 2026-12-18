---
id: TASK-0780
title: >-
  Branded meeting pre-join and lobby as Teams 26334 (meeting customization
  policy: logo, image, accent colour)
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-13T19:06:00Z'
updated_date: '2026-12-18T16:47:00Z'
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
- [x] #2 Meetings without a theme are unchanged (the TASK-0716 / TASK-0738 layouts)
- [x] #3 OST's pre-join shows the meeting theme as Teams does for a branded meeting: checked side by side in Light at 1184 and 1008 wide; in Dark with the shades Teams' own code computes (Teams' dark and High contrast readout, and the branded lobby, follow separately)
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

- Side by side, s31 (2026-12-17 08:15-08:19 UTC) and s32 (09:35-09:42 UTC). Teams desktop 26304.1215.5447.8183 (logged) on testpc2 as ost-test2. OST: this branch's harness build (eb4ce4b0c) in testpc2's WSL, as ost-test2 (s31) and ost-test3 (s32). Test meetings only, cancelled after. Both organizers' meetings carry the "OST TEST theme" (accent #167878).
  - OST draws the theme: accent #167878, logo and background fetched (file:// paths). The logo is 44 x 44 at Teams' x (570 at 1184 wide, 482 at 1008), but 3.1-3.2 px lower than Teams' (130 vs 126.86, 141 vs 137.78). Its title and date sat 6 px lower than Teams' at both widths.
  - Logo: Teams centres the 44 x 44 logo on the Teams logo's 40 x 40 slot, so it overhangs by 2 and the title doesn't move. OST now does the same. Teams' logo, title, panels and Join now all sit another 1-2 px higher than OST's, so that part isn't the theme's.
  - Background (s32, `[data-tid=calling-screen-background]` over the whole page): #F5F5F5, with the picture in its `::after` (cover, centred) and a `::before` gradient on top, rgb(240, 240, 240) at 0% to clear at 70%. Pixels agree: #EDEEF0 at y 40 down to the picture's #D6DCF0 at 70%. A #F5F5F5 footer band covers y 676-712 at both widths. OST now draws the same gradient and band; it drew the picture flat to the bottom before. The dark gradient isn't read yet.
  - Shades (s31, Teams' computed styles): the toggle, the chosen radio and the links (Change, Test mic and speaker) are #247A7A. Join now is #1C6463 at rest and #206D6C hovered (lighter). Focused, it keeps #1C6463 with a black 1 px border and a 2 px focus ring. So Teams derives a palette from the accent. A search of the pre-join page's scripts (s32) found nothing: it loads only 4 small scripts, and the main window's code wasn't reached. OST still uses the accent with a darker hover. AC #2 waits on reading that code.
  - Teams' footer shows an info icon after "Need help?" in the branded pre-join; OST doesn't yet. What it does is still to be read.

- s35, 2026-12-18 16:40-16:46 UTC, live. This branch's harness (e63463b30) in testpc2's WSL as ost-test2, on a test-only meeting it scheduled and then cancelled.
  - The pre-join got the theme (accent #167878, logo and background).
  - Its shades from meeting_palette.rs, light (#F5F5F5): fill #1C6463 / hover #206D6C / active #247A7A, foreground #247A7A / hover #206D6C, text on fill #FFFFFF.
  - Dark (#1F1F1F): fill #36B5B5 / hover #33A8A8, foreground #2C9494 / hover #31A2A2, text on fill #000000.
  - What the pre-join drew in light, read from its properties: Join now #1C6463, hovered #206D6C, its text #FFFFFF; the toggle, the chosen radio and the links #247A7A; a hovered link #206D6C. That is exactly what Teams drew for the same theme on 2026-12-17 (s31).
  - Dark: Join now #36B5B5 with black text; the toggle, radio and links #2C9494. That is Teams' own recipe on its dark reference colour; Teams' dark pre-join isn't read yet.
  - Grabs at 1184 and 1008 wide in light and 1184 in dark (meetx scratch shots/s35-ost-prejoin-*.png): the gradient over the picture, the footer band, and the logo on its 40 x 40 slot.
- Still open for AC #2:
  - the branded lobby;
  - Teams' dark and High contrast branded pre-join, read side by side (the dark gradient colour, whether High contrast keeps Teams' colours as OST does);
  - the info icon after "Need help?" in Teams' branded footer.

- 2026-12-18, agreed with the coordinator: AC #2 covers the Light pre-join side by side, and Dark with the shades from Teams' own code. Teams' Dark and High contrast readout, the branded lobby and the footer's info icon go to a follow-up task.
- AC #2 (meetings without a theme), by code: every theme binding falls back to the Theme tokens when meetingTheme is null (brand, brandFill, brandHover, brandForeground1, checkedFill and brandLinkHover take theme.brand, brandFill, brandHover, brandForeground1, checkedFill and brandHover; Join now's text stays white). The picture, gradient and footer band show only with a themed background. The logo stays the 40 x 40 Teams logo in the same slot.
- The Cancel button is a separate fix in this branch (PreJoinCancelButton.qml, its focus ring). It keeps Cancel's look (96 x 32, theme.input / rowHover, theme.stroke, DemiBold label) and only changes its keyboard focus behaviour.
- The follow-up slot (2026-12-18 19:15 UTC) also grabs a Meet now pre-join, which has no theme, to confirm AC #2 on screen.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A meeting with a Teams Premium theme now opens its pre-join as Teams 26304 draws it. Checked live against Teams on 2026-12-17/18 (s31, s32, s35).

- Theme: read from the join answer's brandingInfo (the default theme, turned on, with a #RRGGBB accent). Its logo and background pictures come from the media store and are cached.
- Logo: 44 x 44, centred on the Teams logo's 40 x 40 slot.
- Background: covers the page under Teams' #F0F0F0-to-clear (70%) gradient, above the pane-coloured footer band.
- Colours: Teams' shades of the accent, from FAST's adaptive colour recipes (desktop/src/meeting_palette.rs, ported from microsoft/fast, MIT, in the notices). The palette sits on Teams' reference colours, with the ECS deltas and switches read through OST's ECS fetch.
  - Join now and its hover and text use the accent fill.
  - The toggles, the chosen radio and the links use the accent foreground.
- Live, #167878 gives #1C6463 / #206D6C / #247A7A exactly as Teams does. Unit tests compare the port with Teams' own module on nine accent and reference pairs, plus an ECS override.
- High contrast keeps Teams' own colours. Meetings without a theme are unchanged.
- The theme's pictures merge into the details shown by then and never arrive before them.
- Also: the pre-join's Cancel is now a real button whose Fluent focus ring shows on keyboard focus (tst_prejoin_cancel_focus.qml).
- Follow-up: Teams' Dark and High contrast branded pre-join read side by side, the branded lobby, and the footer's info icon.
<!-- SECTION:FINAL_SUMMARY:END -->
