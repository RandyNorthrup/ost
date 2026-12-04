---
id: TASK-0518
title: >-
  Crash after the idle preload of Calendar and the call window ("Model size of
  -2")
status: In Progress
assignee:
  - '@preload-agent'
created_date: '2026-12-04T03:09:00Z'
updated_date: '2026-12-04T05:56:00Z'
labels:
  - crash
  - perf
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
During a find-harness run on linuxlt (TASK-0515's checks), OST crashed right after the background preload of Calendar, the pre-join and the call window that #203 added 3 s after the chat list shows. The log had MeetingForm errors, then "Model size of -2 is less than 0". The base build crashed the same way once under qmlprofiler, so it may predate #203, but the preload makes it more likely.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The crash is reproduced (preload loop and harness runs) and its root cause found with a backtrace
- [ ] #2 The cause is fixed: the preload loop runs 50 rounds without a crash
- [ ] #3 A regression test covers it (--preload-loop harness, and a Rust test where a model is at fault)
- [ ] #4 The calendar, find, open-chat and keyed-update harness checks print the same lines as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce: a --preload-loop=<n> harness (make the call window, pre-join and Calendar in the background, destroy, again, switching chats meanwhile), find-harness runs under gdb on linuxlt.
2. Find what prints "Model size of -2" (QT_MESSAGE_PATTERN backtrace, then a run with every Repeater tagged).
3. Backtrace the crash; fix the cause; keep the loop as the regression check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- "Model size of -2 is less than 0" is CloudPicker.qml's timeline scrubber: `Repeater { model: Math.ceil(scrub.height / 68) }` while the picker (inside MeetingForm, inside Calendar) is made and its height is still below the channel's margins. Found with QT_MESSAGE_PATTERN backtraces (QQuickRepeater::setModel from a binding during QQmlObjectCreator::finalize of the incubating Calendar) and a run with every Repeater logging a negative model. Qt 6.10 rejects a negative count (QQmlListAccessor::setList sets the model invalid, count 0), so the warning itself is harmless: now clamped at 0.
- --preload-loop=50 (debug harness build of main + the loop, spatest, linuxlt load 7-15): 50 rounds, no crash, no MeetingForm errors.

- Not reproduced by: 8 --find-test runs under gdb (main release cb9a3db5, test2), 6 under qmlprofiler, 5 PerfTest switch runs under qmlprofiler (the scenario of the base crash), 7 quits at 3.1-7.5 s into the preload, and 50 preload rounds of a debug build.
- Reproduced: --preload-loop=50 with a release harness build crashed at round 17 (under gdb) and round 30 (without), SIGSEGV on the GUI thread in QV4::Object::insertMember <- QV4::VariantAssociationObject::virtualPut <- Runtime::StoreElement. The crash handler added for harness builds (native + QML stacks to stderr) gave the QML stack: Conversation.qml:2652 syncRows (`store[k] = next[i]` on `rowStore`) <- rowsNow. apport logged the two earlier crashes (16:47 under qmlprofiler, 17:42 --find-test) as SIGSEGV without cores; both runs switch chats right after the preload, as the loop does.
- Root cause: `readonly property var rowStore: ({})` is compiled by qmlcachegen (AOT) to a QVariantMap, which Qt 6.10 hands to JavaScript as a VariantAssociationObject (a reference to the property, copied on each read and written back on each write). syncRows deletes every key and writes hundreds back in place on each rebuild; after enough rebuilds insertMember crashed. With the QML loaded from disk (no AOT, OST_QML_DIR) the same code makes no VariantAssociationObject deletes (gdb count 0 against 613 in 3 rounds of the AOT build), and the debug-QML runs never crashed.
- Fix: every `property var X: ({})` written or deleted in place starts as `Object.create(null)` (a plain JS object): Conversation rowStore, seeMoreFull and its test maps, ChatList's keyed rows (rowData, rowJson, rowItems, dragRows), ChannelPosts, ComposeBox, IconCache, Main's queues, MeetingRecapsView, MeetingTimerStrip, NotificationBanners, ThumbFeed, VideoEffectsState, CrossPostDialog. After it, 3 rounds make 0 VariantAssociationObject deletes. CallWindow.qml (tileBackgrounds, barItems) is left to the call work in flight there.
- Regression tests: desktop/tests/qml_maps.test.mjs (Node, in CI) fails when a map written in place starts as `({})` (red drill: it lists 24 maps on main, 0 on the branch apart from CallWindow's); --preload-loop=<n> (and --preload-quit) for live runs; harness builds log native + QML stacks on a crash.
- "Model size of -2 is less than 0" is unrelated and harmless: CloudPicker's scrubber Repeater (model: Math.ceil(scrub.height / 68)) while the picker is made; Qt 6.10 treats a negative count as an invalid model (count 0). Clamped at 0 anyway.
<!-- SECTION:NOTES:END -->
