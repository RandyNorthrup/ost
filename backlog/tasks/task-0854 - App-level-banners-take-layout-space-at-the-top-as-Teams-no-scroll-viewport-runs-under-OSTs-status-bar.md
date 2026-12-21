---
id: TASK-0854
title: >-
  App-level banners take layout space at the top, as Teams': no scroll viewport
  runs under OST's status bar
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-17T02:16:00Z'
updated_date: '2026-12-18T15:15:00Z'
labels:
  - desktop
  - parity
  - shell
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found live on Randy's OST 0.6.0 by the NeoDesk field agent (2026-12-17): OST's status bar (backend.statusText: "Loading…", "Saving…", errors; #FDF3F4, 24 px) sits at the window's bottom from the chat list's right edge, and the views that don't anchor to it (Settings, Calendar, Calls, Meet, Activity and others: bottom: parent.bottom in Main.qml) scroll under it, so headings, subtitles and Devices' video preview are sliced mid-line; the chat timeline and compose box would be covered the same way. Teams 26304 shows its app-level banners (offline, live meeting, Do not disturb, work location, notes; TASK-0633 measured the offline banner) at the top of the main pane, pushing the content down, and has no bottom bar.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Where Teams 26304 puts app-level banners (offline, sign-in, service errors) is recorded: top or bottom, and whether they push content or overlay it
- [x] #2 OST's status bar takes layout space where Teams' banners do (under the top banners, pushing every view down), and no view's scroll viewport runs under it
- [x] #3 Every other app-level banner or toast that could overlay a ScrollView is audited; persistent ones take layout space, transient toasts keep Teams' floating placement
- [x] #4 A QML test shows, with a banner up, the last line of a page scrolled to the bottom fully visible and nothing intersecting the banner, and a check keeps every view in Main.qml anchored below the banners
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams: TASK-0633 measured Teams 26304's offline banner at the top of the main pane; OST's other app banners (live meeting, Do not disturb, notes, work location, threads) follow Teams' shell slot there. A read-only DOM check of Teams' banner slot (position, the main pane's top) rides in the 2026-12-17 08:45 testpc2 window.
2. Main.qml: the status line (StatusBanner.qml) under the app banner, full width; every view anchors top: statusBar.bottom and bottom: parent.bottom (nothing to statusBar.top).
3. Audit: appBanner and OtherDeviceBanner take layout space; the in-app toast floats 16 px over the window's bottom as Teams' does (transient); notification banners are their own window.
4. Tests: tst_status_banner_layout.qml (Main's frame: the last line of a page scrolled to its end whole, the viewport below the line) and status_banner_anchors.test.mjs (every view in Main.qml below the line; fails on the old Main.qml).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 (AC #1): TASK-0633 measured its app-level offline banner at the top of the main pane, pushing the content down; there is no bottom bar. A read of Teams' DOM on testpc2 (2026-12-17 08:45 and 11:15 UTC, OST Test 2) found its banners in the flow (Calendar's schedule-meeting banner: position relative, no overlay). No app-level error banner was showing, so that slot itself wasn't read.
- Built in #692 (merged 2026-12-17 18:41 UTC): StatusBanner.qml under the app banner, full width, every view in Main.qml anchored below it; #694's dismiss (issue #671) carried onto it, keyboard-accessible (Tab stop, Enter/Space, Accessible "Dismiss", a focus ring for the keyboard only).
- Audit (AC #3): the app banner and the other-device banner already take layout space; the in-app toast floats 16 px above the bottom, as Teams' transient toast; notification banners are their own window.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's status line takes layout space at the top, under the app banner, as Teams' app-level banners do; no view's scroll viewport runs under it (#692).

- StatusBanner.qml (text, kind, dismissible, dismissRequested): 24 px while there's text, nothing otherwise; Main's is an error line with #694's dismiss (backend.dismissStatus()), a keyboard-accessible AbstractButton.
- Every view in Main.qml runs from the line's bottom to the window's bottom (45+ anchors); nothing anchors to its top.

Tests: tst_status_banner_layout.qml (a page scrolled to its end shows its last line whole, nothing under the line; no text, no space; kind; the dismiss by click, Tab+Space and Return calls the backend, the ring for the keyboard only) and status_banner_anchors.test.mjs (every view below the line, Main's wiring).
<!-- SECTION:FINAL_SUMMARY:END -->
