---
id: TASK-0518
title: >-
  Crash after the idle preload of Calendar and the call window ("Model size of
  -2")
status: Done
assignee:
  - '@preload-agent'
created_date: '2026-12-04T03:09:00Z'
updated_date: '2026-12-04T17:11:00Z'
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
- [x] #1 The crash is reproduced (preload loop and harness runs) and its root cause found with a backtrace
- [x] #2 The cause is fixed: the preload loop runs 50 rounds without a crash
- [x] #3 A regression test covers it (--preload-loop harness, and a Rust test where a model is at fault)
- [x] #4 The calendar, find, open-chat and keyed-update harness checks print the same lines as before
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

- The reported crash itself ("MeetingForm errors", then "Model size of -2", then SIGSEGV) reproduces with --calendar-test: main cb9a3db5 crashed in 2 of 4 runs (test2, release, linuxlt), the branch before the next fix in 1 of 5. Each crashing run logs 300-400 "QML <Type>: Cannot find member data" lines from MeetingForm.qml (FluentIcon, FluentSurface, MenuPopup, OutlookToolButton inside its inline components) and two TypeErrors, then dies in QQmlConnections::connectSignalsToMethods <- QQmlObjectCreator::finalize <- QQmlIncubatorPrivate::incubate (an incubation slice). The calendar test asks for Calendar (needCalendar(), LazyView.get()) 4 s after sign-in, about 1 s into the background preload; get() then set the Loader to synchronous, and Qt forces the asynchronous incubation to finish (QQuickLoader::setAsynchronous -> QQmlIncubator::forceCompletion). The objects it finishes lack their parents' default property ("data"), and the next incubation slice crashes. The find harness of TASK-0515 reached the same path; a user does with a meeting link, Alt+N or a call during the first seconds. With the QML loaded from disk (no qmlcachegen) 3 runs of main didn't crash.
- Fix: LazyView.get() during a background preload drops it (active = false clears the incubator) and makes the view synchronously. --preload-get=<ms> (loop harness) asks for the views mid-preload every round.

- Dropping the preload in get() wasn't enough: with --preload-get asking during the start's own preload, the new get() crashed once in 9 launches (a jump to a bad address, no stack), and the old forced completion didn't crash in 9. Later rounds (types already compiled) never crashed either way (66 gets). The asynchronous incubation of these trees is what breaks, whatever interrupts it.
- Final fix: the preload makes each view in one go (asynchronous = false), one at a time: the call window 3 s after the chat list, the pre-join and Calendar 400 ms apart, each only once the pointer has rested over the window for 1.5 s (a HoverHandler on the window's content), so the pause doesn't land on a click or a scroll. get() is as before. Measured (release, linuxlt, --preload-log, 3 starts): call window 306-755 ms, pre-join 48-142 ms, Calendar 265-738 ms (the high ones at load 6-9). TASK-0505's qmlprofiler had CallWindow 112 ms and CalendarView 209 ms of QML creation.
- The --preload-get/--preload-force/--preload-quit harness options went with the asynchronous preload; --preload-loop remains (each round logs how long each view took).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
I found and fixed both crashes behind "OST crashed after the background Calendar/CallWindow preload". The "Model size of -2" line was a red herring.

**1. The asynchronous preload itself (the reported crash: MeetingForm errors, "Model size of -2", SIGSEGV).**
- `--calendar-test` asks for Calendar about 1 s into the preload. On main `cb9a3db5` that crashed in 2 of 10 runs.
- Each crash logged 300–400 "QML FluentIcon/MenuPopup/FluentSurface: Cannot find member data" lines from MeetingForm's inline components. It then died in `QQmlConnections::connectSignalsToMethods` ← `QQmlObjectCreator::finalize` ← an incubation slice.
- Dropping the incubation in `get()` instead of forcing it to finish still crashed once in 9 launches, so the asynchronous incubation of these big trees is the problem.
- Now each view is made in one go, one at a time: the call window 3 s after the chat list, then the pre-join and Calendar 400 ms apart.
- Each waits until the pointer has rested over the window for 1.5 s, so its pause doesn't land on a click or a scroll.
- The pauses (release, linuxlt, 3 starts): call window 306–755 ms, pre-join 48–142 ms, Calendar 265–738 ms. The high ones were at load 6–9.

**2. Conversation's keyed message rows crashed V4** (`QV4::Object::insertMember` ← `StoreElement`, Conversation.qml `syncRows`).
- In a release build of main, `--preload-loop=50` crashed at rounds 17 and 30.
- `readonly property var rowStore: ({})` is compiled by qmlcachegen to a QVariantMap, which Qt 6.10 hands to JavaScript as a `VariantAssociationObject`.
- As a plain object it still crashed: every chat switch deleted all its keys and added a few hundred.
- Now Conversation's rows and the chat list's keyed rows are `Map`s. Every other `property var X: ({})` written in place starts as `Object.create(null)`. CallWindow.qml's two are left to the call work in flight there.

"Model size of -2" is CloudPicker's scrubber `Repeater` (`Math.ceil(scrub.height / 68)`) while the picker is made. Qt 6.10 treats a negative count as count 0, so it was harmless; it's clamped at 0 now.

**Tests and tools:**
- `desktop/tests/qml_maps.test.mjs` (Node, in CI) fails on a map written in place that starts as `({})`. Red drill: on main it lists 24.
- `--preload-loop=<n>` rebuilds the preloaded views n times while switching chats, and logs how long each took. `--preload-log` logs the start's preload.
- Harness builds write the native and QML stacks to the log on a crash.

**Checks:**
- After the fixes (release, linuxlt), `--preload-loop=50` passed and `--calendar-test` passed 8 of 8 (main: 2 of 10 crashed).
- `--find-test`, `--calendar-test` and `--open-perf` with `--open-perf-keyed --open-perf-own` print the same lines as main.
- A Rust model test wasn't needed: no item model was at fault (OST has no QAbstractItemModel), and the faulty maps are covered by the Node test.
<!-- SECTION:FINAL_SUMMARY:END -->
