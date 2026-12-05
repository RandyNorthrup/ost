---
id: TASK-0561
title: 'Perf: beat Teams on opening a post''s thread again (release scoreboard)'
status: In Progress
assignee:
  - '@scoreboard'
created_date: '2026-12-05T19:27:00Z'
labels:
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The 0.5.0 release scoreboard (TASK-0560, 2026-12-05) measured open_thread at 527 ms (p90 530, n=5, linuxlt load 0.0-0.3, main 6685bdc4) against Teams desktop's 398 ms (n=5, testpc1 CPU 2-5%): a loss. qmlprofiler of the open: of 328 ms in openPostView, 121 ms made two Loop components' WebEngineViews (two replies carry Loop components) before the thread's first frame, and every row made its hover bar (tooltips, popups, shadows, icons) though none is hovered.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 open_thread on linuxlt (release + test-harness, cold, n=5, load under 1.5) is faster than Teams desktop's same-day median
- [ ] #2 A Loop component in a timeline (chat message, post or reply) still loads and shows; its web view is made after the messages around it are shown
- [ ] #3 A post's and a reply's hover bar shows on hover, stays while the pointer is on it and while its menu is open, and Edit / Reply with quote / reactions / More work as before
- [ ] #4 A test covers the deferred parts
<!-- AC:END -->
