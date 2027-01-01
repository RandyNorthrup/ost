---
id: TASK-0820
title: >-
  Call window: the 1:1 stage and your own tile in Dark as Teams, not the light
  gradient
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-15T05:39:00Z'
updated_date: '2027-01-01T02:12:00Z'
labels:
  - calls
  - theme
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In OST's 1:1 call window in Dark (new meeting controls; the TASK-0622 hold run of 2026-12-15 05:20 UTC, OST Test 1 calling Teams 26334 as OST Test 2), the stage keeps Teams' light 1:1 gradient (#F2F1F8 to #EEF6F6, CallWindow.qml's oneToOne Gradient) and your own tile its light one (#F6EEF2 to #EEF0F8, in CallWindow.qml and CompactCallWindow.qml): theme.hc() swaps them only for High contrast. The stage text that follows the theme ("On hold 00:02", white in Dark) is then nearly unreadable. Measure Teams 26334's 1:1 stage and self tile in Dark and match them, keeping Light and High contrast as they are.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams 26334's 1:1 stage and self-tile backgrounds in Dark are measured on testpc2 in a coordinator slot and recorded in docs/spec/call-and-meeting-window.md
- [x] #2 OST's 1:1 stage and self tile (CallWindow and CompactCallWindow) match them in Dark; Light and High contrast are unchanged
- [ ] #3 The held call's "On hold" and the stage's other text read on the Dark stage, checked live in all three themes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. On main (#1015, merged 2026-12-26 05:28 UTC): #1 Teams 26334's Dark 1:1 stage and self tile measured (cb1226r leg C) and written in the spec §8.2c; #2 OST's Dark stage and self tile match (tst_call_stage_dark.qml).
2. Open: #3, a held 1:1 (OST Test 1 and OST Test 2) read live in Dark, Light and High contrast: "On hold" and the stage's other text must read on the stage; also Light's second reading (testpc2 in Light; Teams was flat #F5F5F5 with glows at .08 on the first), before Light changes in a change of its own.
3. Where: testpc2 and winpc, in a coordinator slot not booked yet (W1 of 2026-12-27 fell out; testpc1 is no longer a test machine). testpc2 is the one to read colours on; winpc is the other end of the call.
4. Done when #3 is checked with its pictures or reads in the notes for all three themes, any fault it shows fixed on main, and Light's second reading noted.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Closing pass 2026-12-25 (origin/main 7aa3952a1, read only): #1 open (live): the spec has no 1:1 Dark stage or self-tile colours; testpc2 (Teams 26334, Dark), a 1:1 between OST Test 1 and OST Test 2, colours read over CDP, about 30 min. #2 not built: CallWindow.qml:4047-4048 and 5206-5207 and CompactCallWindow.qml:288-289 still use theme.hc(light, "#000000"), with no Dark value. #3 open (live, after #2): a held 1:1 in all three themes, same accounts, about 20 min.

On main (#1015, merged 2026-12-26 05:28 UTC, 582fbac1b):
- #1: Teams 26334 measured in a coordinator slot (cb1226r leg C, 2026-12-26 02:29 UTC, testpc2 in Dark, C-stage2.json) and written in docs/spec/call-and-meeting-window.md §8.2c: calling-screen-background flat #1F1F1F, title bar rgb(10,10,10), bar rgb(41,41,41), remote tile inset 5 px with glows at .1, your tile 241 x 133 #1F1F1F with three glows at .1.
- #2: in Dark (not High contrast) the 1:1 stage is callBackground #1F1F1F with no gradient and the remote tile's glows (TileGlow.qml, MeetingTile's canvas now shared, dark palette); your tile in CallWindow and in CompactCallWindow is #1F1F1F with its glows. Light keeps its gradient, High contrast its black stops. Test desktop/tests/tst_call_stage_dark.qml, 6 passed on the laptop (Qt 6.11, offscreen); red drill: the Light gradient back in Dark fails test_dark_is_flat_1f1f1f_with_glows ("QGradient" read in Dark). tst_meeting_tile.qml passes with the shared canvas.
- Light: Teams was flat #F5F5F5 with glows at .08 on testpc1 at the same time (C-stage1.json), not OST's linear gradient; a second reading comes first (testpc1 in Light), then Light changes in its own change.
- #3 (the held call's On hold and the stage's text, live in all three themes) is not done.

Review round (coordinator): the stage's glow is hidden while their video or their shared screen is on the stage (test_dark_no_glow_under_their_video_or_share, video and share, red without the binding); changelog.d/TASK-0820.fixed.md added. tst_call_stage_dark.qml: 8 passed.

Light's second reading is there (slot w1229, leg T, 2026-12-29 03:49-03:50 UTC): Teams 26334 on two PCs, a held 1:1 (Test 1 on winpc held it, Test 5 on testpc2), the theme set in Teams' own settings to Light, Dark and High contrast, computed styles and a picture of each. Both PCs agree:
- Light: calling-screen-background and your own tile flat #F5F5F5, glows at .08 on both; title bar #EBEBEB, bar #FFFFFF. "On hold" #242424 under the picture, the name on its label white.
- Dark: #1F1F1F, glows at .1; title bar #0A0A0A, bar #292929; "On hold" white.
- High contrast: black everywhere, "On hold" white, no glow visible (their stops end at 0 %).
- The side that holds shows "On hold 00:27" with the time; the side that is held shows "On hold" without one.
Same as the first reading of 2026-12-26 (testpc1). So OST's Light can change now: flat #F5F5F5 with the glows instead of its linear gradient, on the stage and your own tile, in a change of its own under this task.
#3 stays open: these are Teams' values; OST's held call isn't read live in the three themes yet.

Built so far (#1684): in Light the 1:1 stage and your own tile are flat #F5F5F5 with Teams' camera-off glows at .08, in CallWindow and in CompactCallWindow, instead of OST's own two linear gradients. Dark as before; High contrast black as before, without a gradient object behind it. Each theme's glows are kept for the call, so a theme changed and changed back shows the same ones.
- tst_call_stage_dark.qml: colour, glows and alpha in all three themes, and a theme changed during a call. Red with the glow hidden in Light and with one set of glows for both themes. The 8 QML tests that load these windows are green on Qt 6.10 and 6.11.
- docs/spec/call-and-meeting-window.md has both readings of Teams in Light.
- #3 stays open: OST's own held call read live in Light, Dark and High contrast. It needs two test accounts signed in to OST and a slot of its own.

- #3: not checked live: needs OST signed in to a test account.
<!-- SECTION:NOTES:END -->
