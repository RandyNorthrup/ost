---
id: TASK-0759
title: >-
  Chat list row hover and pressed fills as Teams 26334 in Light, Dark and High
  contrast
status: In Progress
assignee: []
created_date: '2026-12-12T08:47:00Z'
updated_date: '2026-12-15T08:10:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams (every tree row: chats, channels, teams, communities, quick views, Copilot, See more, See all channels; fui-TreeItemLayout, radius 4):
- Light: hover rgba(255,255,255,0.7) over the #F5F5F5 pane = #FCFCFC (pixel-checked), pressed rgba(255,255,255,0.5) = #FAFAFA, the open row #FFFFFF.
- Dark: hover rgba(36,36,36,0.8) over the #121212 pane = #212121 (pixel-checked), pressed rgba(36,36,36,0.5), the open row #242424.
- High contrast: hover, pressed and the open row #1AEBFF with black text.
- See all channels: its hover box is 24 tall (the row 28), its label 2 above a channel name's.

OST today (ChatList.qml): rows hover in theme.rowHover (#EBEBEB Light, darker than the pane where Teams lightens it; #2E2E2E Dark) and have no pressed state; See all channels hovers in theme.hover (#E0E0E0), 28 tall. (theme.rowHover is used well outside the list, so the list needs its own fills.)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 See all channels hovers in a 24-tall box with its label where Teams draws it
- [ ] #2 Section header rows hover as Teams does (measure it first)
- [ ] #3 Chat list rows hover and press in the reference Teams build's fills (26304: Light #FCFCFC / #FAFAFA on the #F5F5F5 pane, Dark #232323 / #202020 on the #1A1A1A pane, High contrast #1AEBFF with black text), checked as real pixels on chat, channel, team, community, quick view, See more and See all channels rows
- [ ] #4 Compared side by side with the reference Teams build (26304) on testpc2 in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-13 16:56–17:20 UTC, testpc2: an OST build of main plus #481–#485 (int3), run as OST Test 2 with QML_DISABLE_DISK_CACHE=1, read through its item tree in Light, Dark and High contrast (--theme): theme.listRowFill gives #B3FFFFFF / #80FFFFFF (hover / pressed) in Light, #CC242424 / #80242424 in Dark and #1AEBFF in High contrast, with the open row #FFFFFF / #242424 / #1AEBFF, as Teams 26334 measured on 2026-12-12. Every tree row's fill (chat, channel, team, community, link, See more, See all channels) is that function (code). Hover and press can't be driven in OST under WSLg from here, so the composite pixels (#FCFCFC, #FAFAFA) and AC #2 (See all channels' 24-tall box) are still to check, and AC #3 (section header hover) still needs Teams measured first.

Built so far: every chat list tree row (chat, channel, team, community, link, See more, See all channels) hovers and presses in Teams 26334's fills (theme.listRowFill: Light white at 0.7 / 0.5, Dark #242424 at 0.8 / 0.5, High contrast #1AEBFF with black text on it), and See all channels has Teams' 24-tall box with its label 2 down. Missing: the composite hover/press pixels checked on screen, See all channels' box checked live, and the section header hover (Teams not measured yet).

- Real pixels, Light, 2026-12-13 23:57–00:01 UTC (testpc2 WSL, OST Test 2, int6 build with this branch's QML). The Windows pointer was moved by SetCursorPos and pressed by mouse_event, through an interactive scheduled task run headless so no console window covers the screen. OST's client area was copied off the screen (CopyFromScreen) and the pixel read 6 in from the fill's left edge, at its middle:
  - chat row: rest #F5F5F5, hover #FCFCFC, pressed #FAFAFA;
  - channel row, community row and See more: rest #F5F5F5, hover #FCFCFC.
  - These are Teams 26334's Light values (#FCFCFC and #FAFAFA on #F5F5F5).
  - Still to do: team and quick view rows (the sample point fell on the chevron, and the quick views weren't in the screen band), See all channels, Dark and High contrast, and Teams' section header hover (#3).

- Real pixels, 2026-12-15 (Teams desktop 26334 on testpc2, page screenshots with a CDP mouse):
  - Dark: a read chat row is #1A1A1A at rest, #232323 hovered and #202020 pressed. The 0.8 / 0.5 #242424 read from the styles gives #222222 and #1F1F1F, 1 darker, so the Dark tokens are now Teams' solid #232323 and #202020 (Theme.listRowHover / listRowPressed). The criterion is reworded to the real values.
  - High contrast: #000000 at rest, #1AEBFF hovered and pressed. OST's tokens already match.
  - Still to check as real pixels in OST: Dark and High contrast after this change, and team, quick view and See all channels rows in each theme.

- Correction (2026-12-15 08:10 UTC): the 04:42–04:44 UTC Dark and High contrast pixels came from Teams 26304, which Teams' updater rolled testpc2 back to at 04:39:28 UTC. 26304 is now the reference build. The 0.8 / 0.5 #242424 from 26334's styles (on its #121212 pane) was 26334's; 26304's are the solid #232323 / #202020 on #1A1A1A.
<!-- SECTION:NOTES:END -->
