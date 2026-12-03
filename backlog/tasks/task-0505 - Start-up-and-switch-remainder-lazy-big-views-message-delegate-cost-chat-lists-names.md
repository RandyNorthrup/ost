---
id: TASK-0505
title: >-
  Start-up and switch, remainder: lazy big views, message delegate cost, chat
  list's names
status: Done
assignee:
  - '@perf-agent'
created_date: '2026-12-03T13:02:00Z'
updated_date: '2026-12-03T22:06:00Z'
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
- [x] #4 Before/after numbers recorded with --open-perf-startup on linuxlt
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

## --open-perf-startup, linuxlt, ost-test1, release + test-harness, alternating, load 0.8-1.7
| run | before (main 294dd1b9): qml_ready / first_frame / signed-in chat list / interactive | after (#203) |
|---|---|---|
| 1 | 3875 / 4118 / 11178 / 11831 ms | 1229 / 1435 / 8348 / 9236 ms |
| 2 | 3575 / 3871 / 15122 / 15948 ms | 1254 / 1473 / 6467 / 7079 ms |
| 3 | 3542 / 3811 / 10819 / 11846 ms | 1224 / 1443 / 8360 / 8801 ms |
OpenPerfTest's chat list waits for the sign-in check (the service's list). With the kept list the rows show at about 1.6 s (PerfTest, docs/perf/benchmarks.md).

## Not done here
The message delegate cost (10-25 ms per row) isn't in this task's criteria. It is TASK-0515.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Main.qml now makes none of the big off-screen views at start, every conversation view's popups are made on first use, and a start with unchanged rosters makes no group-chat member reads.

- LazyView (Main.qml): CalendarView, SettingsView, the call and pre-join windows, NewChat, Followed threads' and Activity's PostThread, ManageTeam, ManageChannel, the Store and the sign-in view are made when first shown or asked for (need<View>()). A holder shows its view only once it is made, so the view's onVisibleChanged work runs as before. The call and pre-join windows and Calendar are preloaded in the background 3 s after the chat list (--no-lazy-preload turns that off).
- MessageHost's 14 popups and CloudAttach's 4 are made on first use (<name>Now()). The ringers and the banner sound player are made on first use.
- chat-names.json keeps group chats' members by roster version and their profiles with their read time (owner-only, removed by the shared sign-out).

Numbers (linuxlt, release builds, 5 alternating runs): qml_ready 4.21 → 1.57 s cold; chat list 8.24 → 1.99 s cold, 12.88 → 1.56 s warm; no `threads/` member reads at start (60 before). --open-perf-startup: qml_ready 3.5-3.9 → 1.22-1.25 s.

Checks: --menu-keys-test and --flyouts-test 0 failures; --cal-test and --chatlist-menu-test the same lines; the echo-bot call with the call window made on the call; --preheat-test pre-join, join and leave. PERF lazy_made [] at the chat list in every run.

Follow-up: TASK-0515 (message delegate cost).
<!-- SECTION:FINAL_SUMMARY:END -->
