---
id: TASK-0484
title: 'Startup and chat switching faster than Teams: lazy views, QML hot spots (Q17)'
status: In Progress
assignee:
  - '@claude-q17'
created_date: '2026-12-03T11:34:00Z'
updated_date: '2026-12-03T12:36:00Z'
labels:
  - perf
  - desktop
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST should start and switch chats faster than Teams desktop. TASK-0457 (#182) measured the GUI thread busy with start-up work for 5-13 s after launch (the first chat waits for it even when its data is ready in ~1 s) and 250-1200 ms of other views reacting to every chat switch.

Scope (perf review C-2, B7, L2): profile start-up and remove the GUI-thread work before the chat list and first chat; make rarely used views (secondary Conversations, CallWindow, PreJoin, ImmersiveReader, VideoFilterHost, VideoClipRecorder, Calendar, Settings, ...) lazy; remove the work other views do on currentChat; and fix the QML hot spots: CalendarView's dashed-line Repeater, VideoFilterHost idle loading and polling, @mention searching twice per keystroke without debounce, never-unloaded web apps, Avatar's 2x canvas. Out of scope: OneDrive tiles/thumbs (TASK-0470), harness-timer extraction (Q10), ProfileCard/MessageHost bug fixes (Q7).

Built so far: TASK-0457 added the --open-perf harness and ost_perf timing lines, lazy per-delegate pieces in Conversation and a keyed message list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Cold start to chat list and to first chat interactive measured on linuxlt (5 runs each) before and after, with where the start-up time went
- [ ] #2 Start-up GUI-thread work before the first chat is interactive is cut: rarely used views and secondary Conversations are created on first use
- [ ] #3 Chat switch measured before and after (5 runs); work other views do on a chat change is removed
- [ ] #4 CalendarView's slot dashes are drawn without a per-dash Repeater
- [ ] #5 VideoFilterHost loads no page and polls nothing until a filter is on
- [ ] #6 @mention search runs once per changed query, debounced
- [ ] #7 Hosted web apps not used for a while are unloaded (least recently used first)
- [ ] #8 Avatar draws its photo without a 2x canvas on high-DPI screens
- [ ] #9 Existing conversation and chat-list harness checks behave identically
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure: --open-perf-startup (qml_ready, first frame, chat list, first chat interactive) on linuxlt with test2, plus the --open-perf switch rounds; qmlprofiler (OST_QML_DEBUG) and perf for where the time goes.
2. Start-up: make what is built eagerly but rarely shown lazy, guided by the creation profile (menus' rows, pickers, dialogs, secondary Conversations, web views, avatars' hidden parts).
3. Switch: remove the work other views do on currentChatId (hidden lists rebuilt, chat panes following the main chat, per-call allocations).
4. B7 hot spots: calendar dashes, VideoFilterHost, @mention, web-app LRU, Avatar canvas.
5. Behaviour checks before/after; 5 alternating runs before/after for the numbers.
<!-- SECTION:PLAN:END -->
