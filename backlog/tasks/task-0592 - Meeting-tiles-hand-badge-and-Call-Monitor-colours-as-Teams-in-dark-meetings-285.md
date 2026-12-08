---
id: TASK-0592
title: >-
  Meeting tiles, hand badge and Call Monitor colours as Teams in dark meetings
  (#285)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-08T15:58:00Z'
updated_date: '2026-12-08T16:54:00Z'
labels:
  - desktop
  - meetings
  - theme
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #285: in a dark meeting (Dark, or Light with 'Always use dark theme for calls and meetings') OST's meeting tiles and raised-hand badge stay light (#F5F5F5 tile, white badge whose '1' can't be read) in the full meeting window, and the compact meeting window (Call Monitor) has its window/tile colours swapped against Teams. Built so far: PR #289 (47bc19fb, by Serph91P) made the Call Monitor follow the meeting theme (window theme.surface, tiles theme.bubble, badge theme.surface, Leave theme.nmcLeave), gated to the Call Monitor with MeetingTile.inCallMonitor. A live read of Teams' Call Monitor in dark mode (WebView2 debugging, testpc1) found: window/title bar/toolbar #292929, tile base #1F1F1F, tile border white 10%, hand badge #242424 with a #666666 border, radius 20.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Call Monitor in a dark meeting: window, title bar and toolbar, tile base, tile border and hand badge match Teams' measured values
- [x] #2 Full meeting window in a dark meeting: stage and gallery tiles, the me-overlay ring, tile border and hand badge match Teams' dark meeting window, measured live over WebView2 debugging
- [x] #3 Plain Light and High contrast render pixel-identical to main apart from the per-call random tile gradients; colours come from Theme palette entries or theme.pick, without the inCallMonitor gating
- [x] #4 Live check on linuxlt or a test PC: main-vs-branch screenshots of the Call Monitor and the full meeting window in Dark, Light + always-dark-calls, Light and High contrast, with Teams beside them
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams' dark meeting window (stage, gallery, me overlay, tile border, hand badge) and Call Monitor over WebView2 debugging on a Windows 11 test PC, read-only; restore Teams' theme and debugging port.
2. Theme.qml: meeting tile palette entries (tile, tile border, hand badge fill and border, Call Monitor surface) with Light/HC values equal to main's.
3. MeetingTile/CompactCallWindow/CallWindow use them; drop inCallMonitor and the const meetingTheme alias.
4. Live check on linuxlt with a main harness build and OST_QML_DIR for main and branch QML, in Dark, Light+dark calls, Light, High contrast; Teams side by side; pixel diff Light/HC.
5. PR (Fixes #285, builds on #289), CI and Codex clean, threads resolved.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Measured Teams desktop 26304 on testpc2 (OST Test 2) over WebView2 debugging (port 9631, read-only; registry value removed once listening), in a Meet now with OST Test Room, OST Test 1 and OST Test 3 (OST on linuxlt), hands raised.
- Dark meeting (Dark theme, and Light + "Always use dark theme for calls and meetings": identical): stage/gallery/speaker tiles base #1F1F1F, 2 px inset #1F1F1F in the meeting window and #292929 in the Call Monitor, inner border 1 px rgba(255,255,255,0.1) radius 6; me-overlay ring 2 px #1F1F1F; hand badge #242424, 1 px #666666, radius 20, count #FFFFFF 14/600; raised-hand outline 4 px #EFB839 radius 6; Call Monitor window, title bar and toolbar #292929.
- Plain Light: tiles #F5F5F5, border rgba(0,0,0,0.1), Call Monitor #FFFFFF (as main); hand outline 4 px #EAA300, badge #FAFAFA with #D1D1D1 border, count #252423 (main: 3 px, white badge, #EBEBEB border, #242424).
- High contrast: tiles, badge #000 with white border and count (as main); hand outline 4 px #FFFFFF (main: 3 px #EAA300).
- Light and High contrast kept pixel-identical to main as asked; their badge/outline differences are left for a follow-up.
- Teams restored afterwards: theme "Follow operating system theme", always-dark calls off.
- qmllint: MeetingTile unqualified kept at 36 (signing bar level qualified); CompactCallWindow baseline lowered 31 -> 30 with Qt 6.10 qmllint.

- Teams' calling-screen-background (the whole call screen) is #1F1F1F in a dark meeting and #F5F5F5 in Light, the same as the tile base, while OST's stage used theme.pane (#1A1A1A dark). One entry, callBackground, now serves the stage, the staging and manage-screen panels on it, the tile base and the me-overlay ring.
- Live check (linuxlt, harness build of 47bc19fb with OST_QML_DIR for main's and the branch's QML; OST Test 3 joining a Meet now with OST Test Room, OST Test 1 and Teams as OST Test 2, all hands raised, muted, no audio, no camera): in Dark and Light + always-dark calls the branch shows #1F1F1F stage/gaps, #242424 badges with #666666 borders and white counts, a 4 px #EFB839 outline and a #292929 Call Monitor; main showed light tiles and white badges in the meeting window. Light and High contrast: every differing pixel is inside a tile (the per-call random gradients, max channel diff 28); badges, outlines, avatars, name tags' surroundings, stage and Call Monitor chrome identical.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Dark meetings now draw their tiles, raised-hand badge and outline, stage and Call Monitor as Teams desktop does (measured live on testpc2 over WebView2 debugging, 2026-12-08); Light and High contrast are unchanged.

Changes:
- Theme.qml: callBackground (Teams' calling-screen-background: stage and camera-off tile base, #F5F5F5 / #1F1F1F / #000000), tileBorder (white 10% in the dark), handBadge (#242424) and handBadgeBorder (#666666) in the dark, handRaised #EFB839 and handRaisedWidth 4 in the dark; Light and High contrast values equal main's.
- MeetingTile.qml: uses them in both windows; the inCallMonitor gating and the const meetingTheme alias are gone.
- CompactCallWindow.qml: window theme.menu (#292929 dark, #FFFFFF light, #000000 HC).
- CallWindow.qml: the stage, its staging and manage-screen panels and the me-overlay ring use callBackground (#1F1F1F instead of #1A1A1A in the dark).
- docs/spec/call-and-meeting-window.md: the measured values.
- qmllint: MeetingTile stays at its baseline; CompactCallWindow's lowered 31 -> 30.

Live check: linuxlt, main vs branch QML on one harness build, Dark, Light + always-dark calls, Light, High contrast, with Teams beside them; Light/HC differ only inside tiles (random gradients).

Follow-up: Teams' Light and High contrast badge/outline (#FAFAFA badge with #D1D1D1 border and #252423 count, 4 px outline, white in HC) were left as main by request.
<!-- SECTION:FINAL_SUMMARY:END -->
