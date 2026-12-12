---
id: TASK-0714
title: >-
  Share tray as Teams: no presenter modes or Content from camera without a
  camera; a 360 px flyout under Share
status: In Progress
assignee:
  - '@meetx'
created_date: '2026-12-12T01:05:00Z'
updated_date: '2026-12-12T03:59:00Z'
labels:
  - calls
  - sharing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With no camera available Teams' share tray has no Presenter mode row and no Content from camera; OST shows both. Teams' tray is a 360 px wide flyout anchored under the Share button (left edge at the button's left), with rounded corners and a shadow, ending 18 px above the window's bottom (y 127..694 in a 712 px window); OST's is docked to the window's right edge (x 640..1008) and runs to the bottom. (Teams' Window (5) count and live screen thumbnail aren't available from the portal; not part of this.) Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Without a usable camera the tray has no Presenter mode section and no Content from camera, as Teams
- [x] #2 The tray is a 360 px flyout under the Share button (clamped to the window), with Teams' radius, shadow and bottom margin
- [x] #3 Measured against Teams (26334) with and without a camera
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on testpc1 (no camera, 2026-12-12 00:5x UTC): the tray has no Presenter mode section and no Content from camera; the rest sits higher (measured from the side-by-side screenshots: the Screen label 90.3 px higher, PowerPoint Live 61 more). OST now leaves both out when the bar's noCamera fact holds (no camera, or video not allowed) and moves the rest up by those amounts.
- Teams 26334 on testpc2 (a camera present, 03:56 UTC, CDP): share-popup at x 511, y 92, 360 wide, the Share button at x 511: the tray's left edge is the button's (26304 had it 2 px left). OST matches 26334, kept 8 px inside the window. With a camera 26334 shows Presenter mode and Content from camera, as OST does.
- Live 2026-12-12 03:56 UTC on testpc2 (OST test3 in WSL, no camera): tray at x 816, y 91.3, 360 x 541.7, Presenter mode and Content from camera gone, Screen/Window, Whiteboard, PowerPoint Live, Excel Live and Browse rows in Teams' order.
<!-- SECTION:NOTES:END -->
