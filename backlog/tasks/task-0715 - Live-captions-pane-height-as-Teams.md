---
id: TASK-0715
title: Live captions pane height as Teams
status: To Do
assignee: []
created_date: '2026-12-12T01:06:00Z'
labels:
  - calls
  - captions
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With captions on and nothing said yet, Teams' captions pane (closed-caption-v2-window-wrapper) is 184 px tall in a 712 px window (y 522..706), its ··· and Close at y 528; the stage keeps the rest. OST's pane starts under a stage that ends at y 434, about 278 px tall, so the stage shrinks much more. Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The captions pane is as tall as Teams' at the same window height (184 px at 712; check how it scales at other heights)
- [ ] #2 Its ··· and Close sit where Teams' do (6 px under its top edge)
<!-- AC:END -->
