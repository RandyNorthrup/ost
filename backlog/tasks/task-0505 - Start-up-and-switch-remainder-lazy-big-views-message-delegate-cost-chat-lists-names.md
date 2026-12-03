---
id: TASK-0505
title: >-
  Start-up and switch, remainder: lazy big views, message delegate cost, chat
  list's names
status: In Progress
assignee:
  - '@perf-agent'
created_date: '2026-12-03T13:02:00Z'
updated_date: '2026-12-03T20:41:00Z'
labels:
  - perf
  - desktop
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Left from TASK-0484 (review batch Q17, perf C-2/L2). After TASK-0484 the main window is made in about a third of the time, but these still cost start-up or switch time:
- Eager big views with many references (Main.qml and harness code): CalendarView (+ MeetingForm), SettingsView, CallWindow (the window itself), PreJoin, NewChat, the two PostThreads (Followed threads, Activity), ManageTeam. They need a lazy-load scheme that keeps their ids working for callers and the harness (best after the harness timers leave Main.qml, review Q10).
- MessageHost's eager popups (menus, Report, reminders, Forward, Share to Outlook, reaction and fun pickers) per conversation (MessageHost bugs belong to Q7).
- Message delegates: about 10-25 ms each on linuxlt (switches make 5-15).
- The chat list waits for ~30 group-chat member reads (generated titles, 4 at a time, memory cache only): keep them across starts by roster version.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Opening the window makes none of the listed views until first use, with their callers and harness checks working
- [x] #2 MessageHost's popups are made on first use
- [x] #3 Group chats' generated names show without member reads on a start where their rosters are unchanged
- [ ] #4 Before/after numbers recorded with --open-perf-startup on linuxlt
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Profile start-up (qmlprofiler, OST_QML_DEBUG) on linuxlt with current main.
2. Make CalendarView, SettingsView, CallWindow, PreJoin, NewChat, the two PostThreads and ManageTeam LazyViews (made on first show or first call; callers go through need*()); preload the call and pre-join windows and Calendar in the background after start.
3. MessageHost popups made on first use (<name>Now()).
4. Keep group chats' members and profiles on disk by roster version (chat-names.json).
5. Measure with --perf-startup / tools/perf before and after; run the harness checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## Profile of current main (2026-12-03, qmlprofiler, linuxlt, harness debug build of 294dd1b9)
- Creating 2.6 s, bindings 1.0 s at start. Main.qml's harness timers alone 373 ms of JS (createHarnessTimers). FluentIcon: 8,876 icons made at start (319 ms). SettingsView 236 ms, CalendarView 209 ms (+MeetingForm), PostThreads 184 ms, ComposeBoxes 172 ms, CallWindow 112 ms, SignIn's web view 90 ms, NewChat 66 ms, MessageHost popups (FunPicker 63 ms, ...), CloudAttach pickers 61 ms, ManageTeam 53 ms, ManageChannel 30 ms, StoreView 35 ms.

## Done
- LazyView (Main.qml inline component): CalendarView, SettingsView, CallWindow, PreJoin, NewChat, Followed threads' and Activity's PostThread, ManageTeam, ManageChannel, StoreView and the sign-in view are made when first shown or asked for (need<View>()); a holder is shown only once its view is made, so onVisibleChanged handlers run as before. The call and pre-join windows and Calendar are preloaded in the background (asynchronous Loader) 3 s after the chat list is in (--no-lazy-preload turns that off in harness builds). Harness code calls need<View>(); bindings read the nullable <view> property.
- MessageHost's 14 popups and CloudAttach's 4 are made on first use (<name>Now()); bindings read <name>Obj.
- Group chats' members (by roster version) and their short profiles kept in chat-names.json (profile config folder, 0600; removed at sign-out).
- Ringers and the banner sound player made when first needed (a MediaPlayer opens the media backend and its file when made).
<!-- SECTION:NOTES:END -->
