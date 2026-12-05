---
id: TASK-0561
title: 'Perf: beat Teams on opening a post''s thread again (release scoreboard)'
status: In Progress
assignee:
  - '@scoreboard'
created_date: '2026-12-05T19:27:00Z'
updated_date: '2026-12-05T20:18:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Profile the cold thread open (qmlprofiler, PerfTest chats,channel,thread) on linuxlt
2. Make what nobody sees yet at the open later: the hover bars (a Loader made when first wanted, as Conversation since TASK-0457) and the Loop components' web views (made once a frame has drawn their card on screen)
3. --thread-open-test harness check (red on main, green on the branch)
4. A/B against the scoreboard build on linuxlt, cold launches alternated, load under 1.5
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Profile (main 6685bdc4, cold): openPostView took 328 ms of GUI-thread QML; 121 ms of it made two WebEngineViews for the two replies with Loop components (LoopPage); most of the rest was every row's HoverBar (296 ToolTips, 524 FluentSurfaces with two RectangularShadows each, 158 Popups, 850 FluentIcons).
- Hover bars: the post's and each reply's bar is a Loader made the first time it's wanted (hover, its menu, the keyboard's forceChannelBarId), then kept, as Conversation's.
- Loop cards in a timeline (embed and message modes): the LoopPage loader activates after a frameSwapped that finds the card on screen, and incubates asynchronously; compose and edit cards are made at once as before. A first version waited only for the first frame: the web views were then made right after the thread's first frame and blocked the GUI thread there (and PerfTest's frame callback), so the open still measured about 410 ms.
- --thread-open-test (ThreadOpenTest.qml, harness only): red on main's PostThread (14 bars made at the open), green here (no bar and no Loop web view at the open, each web view made once scrolled to, a bar made and shown when wanted, hidden and kept after). Synthetic pointer moves don't reach Qt Quick's hover on linuxlt's Wayland, so the test wants the bars through forceChannelBarId (the keyboard and menu path).
<!-- SECTION:NOTES:END -->
