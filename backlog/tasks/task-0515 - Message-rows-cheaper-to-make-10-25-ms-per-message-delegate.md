---
id: TASK-0515
title: 'Message rows cheaper to make: 10-25 ms per message delegate'
status: Done
assignee:
  - '@rowmem-agent'
created_date: '2026-12-03T20:41:00Z'
updated_date: '2026-12-04T02:32:00Z'
labels:
  - perf
  - desktop
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Left from TASK-0505 (whose acceptance criteria covered the lazy views, popups and kept chat names). A conversation's message delegate costs about 10-25 ms to make on linuxlt (TASK-0484's ost_perf numbers, debug build at load ~14), and a chat switch makes 5-15 of them. Built so far: TASK-0484 kept delegates across updates and made avatar parts lazy; TASK-0505 made MessageHost's popups lazy (one per conversation, not per row).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Making a message row costs under 5 ms on linuxlt (release build), measured with RUST_LOG=ost_perf=debug over 50 switches
- [x] #2 A chat switch's first frame with its rows comes at least 30% sooner than before, same machine and load
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure first: PerfTest steps `switches` (50 chat switches; ost_perf "delegates made for the rows" per row) and `convscroll` (frame times scrolling a long chat); qmlprofiler of 20 switches (tools/perf/qtd_summary.py).
2. Make each row cost what it shows: every part that few rows show (Last read line, control-row text, avatar, status and translation bits, quote, agent actions and statements, see-more, cards, pictures, files, reactions, selection layer, thread line, badges, failed-send buttons) made by a Loader only when shown; MessageStatusIcons' tooltips on hover; one shared Undo metrics.
3. Check behaviour: pixel compare of chats (light/dark), conversation, keyed-update, scrolling and calendar harnesses.
4. Re-measure with release builds on linuxlt and record the numbers.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## Result (2026-12-03 night, linuxlt, release + test-harness builds; base = main 672581a6 with the new PerfTest steps, after = this branch; alternating, 3 launches each, load 0.2-0.6)
- Per message row (ost_perf "delegates made for the rows" over 3 x 51 switches, 1617 delegates each): 5.77 ms before, 2.13 ms after (median switch 6.83 -> 1.93 ms, p90 7.36 -> 3.50 ms).
- A switch's rows: made in 70 -> 22 ms (median, 14 delegates), and their first frame 19 -> 11 ms after that.
- Chat switch to messages shown (PerfTest switches, 50 per launch): p50 124 -> 81 ms (35% sooner), p90 159-163 -> 101-105 ms.
- Scrolling the 1:1 with OST Test 2 (55 messages, 10 passes at 4 px/ms): p50 17 / p90 20 ms both; p99 26-27 -> 23 ms; max 44-62 -> 41-59 ms; frames over 25 ms 1.0-1.8% -> 0.3-0.4%.
- qmlprofiler (20 switches, QML from files): the delegate's own QML time 575 -> 270 ms; what is left is mostly the message text (its TextEdit and rich-text binding, about 0.35 ms a row). Hidden parts made per row before: 4 ToolTips with shadowed surfaces (MessageStatusIcons twice), QuoteCard with 2 shadow effects, the agent components (each read ECS settings, OdslCards parsed the people-names JSON), two avatars, ~15 FluentIcons.
- Behaviour: pixel comparison of the 1:1 and group chats in light and dark (base vs after, 2 launches each): every pair matches within the noise of two base launches (presence badges, the pointer's hover bar); captures taken while a fresh page relayouts show in both builds. Harness checks (test2): --open-perf with --open-perf-keyed --open-perf-own, --find-test, --kb-dialog-test, --menu-keys-test, --calendar-test print the same lines before and after. One after run of --find-test crashed after the calendar preload's MeetingForm errors ("Model size of -2"); base crashed the same way once under qmlprofiler, and 3 more runs of each passed: not from this change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A message row now costs 2.1 ms to make instead of 5.8 ms (release build, linuxlt), and a chat switch shows its messages in 81 ms instead of 124 ms.

Cause: the message delegate made every part a message can have and hid most of them: MessageStatusIcons twice (four ToolTips on shadowed surfaces), a QuoteCard with two shadow effects, the suggested-actions row and the agent statements/cards (ECS reads, a people-names JSON parse per row), two avatars, the selection layer, the see-more box and ~15 icons.

Changes:
- Conversation.qml: each rarely shown part (Last read line, control-row text, avatar, status/translation bits, quote, agent parts, see-more, cards, pictures, files and their kinds, reactions, selection layer, replies divider, thread line, badges, failed-send buttons) is made by a Loader only for rows that show it; one shared Undo TextMetrics.
- MessageStatusIcons: tooltips made on hover (also in channel posts and threads).
- PerfTest: `switches` (50 chat switches) and `convscroll` (a long chat's scroll); tools/perf/rows_report.py and qtd_summary.py.

Measured (3 alternating launches each, load 0.2-0.6): per row 5.77 -> 2.13 ms; rows of a switch 70 -> 22 ms, their first frame 19 -> 11 ms after; switch p50 124 -> 81 ms; scroll p99 26-27 -> 23 ms, frames over 25 ms 1.0-1.8% -> 0.3-0.4%.

Checks: pixel comparison of two chats in light and dark; --open-perf (keyed, own), --find-test, --kb-dialog-test, --menu-keys-test, --calendar-test unchanged. Left: the message text's TextEdit and rich-text layout (~0.35 ms of QML time a row) is most of what remains.
<!-- SECTION:FINAL_SUMMARY:END -->
