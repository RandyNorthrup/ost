---
id: TASK-0889
title: 'Harness: the 76 mode files made in every run load by their flag'
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-18T22:07:00Z'
updated_date: '2026-12-19T00:50:00Z'
labels:
  - harness
  - test
  - ci
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0866 split HarnessTimers.qml into one HarnessMode_<flag>.qml per mode; HarnessTimers.qml makes a mode file only when the run has one of the flags on its third line. 76 of the 430 files say `// harness-flags: always` instead, so every harness run creates them: tools/harness/harness_modes.py (Block.gating) only counts a timer as gated when its running: starts with a plain test of its flag (indexOf("--x") >= 0, some(a => a.startsWith("--x")), or a property read from find(a => a.startsWith("--x="))), and a block with a handler that runs on its own (Component.onCompleted, on...Changed) or that is not a Timer counts as always. Examples: --call-toast-test reads its flag with find(a => a.indexOf("--call-toast-test=") === 0); before the split --embedded-apps-test's chatId binding ran in every run and logged a harness refusal (fixed by the split, since that file is gated). Built so far: nothing; the list is `grep -l "^// harness-flags: always$" desktop/qml/HarnessMode_*.qml`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each of the 76 files either names its flags (the blocks' running: start with a plain test of the flag, handlers gated the same way, or harness_modes.py taught the forms they use) or keeps always with a comment saying why it must run in every harness run
- [x] #2 harness_modes.py check passes, CI's --harness-modes-check loads every file, and a run with one flag creates only that mode's files plus the always ones that remain
- [x] #3 A before/after sample of the changed modes (offscreen where they run without an account) logs the same
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- harness_modes.py (Block.gating) now reads: an alias of the arguments (property var args: Qt.application.arguments); || and && anywhere in a condition; a block's own properties read from a flag ((find(...) || "") then .slice/.replace/.trim, .split(...).filter(...), [0] of a bare .split, double brackets; writable ones too when the block has no id) and HarnessTimers.qml's read-only ones (harness.sendTestText, callOut, ...); predicates with && and regex prefixes; a Connections' enabled: or a target: that is null without the flag; a Loader's active:; a Timer's onRunningChanged, and a Component.onCompleted that starts with if (<flag test>). Continuation lines count with their member.
- 16 timers it still couldn't follow (a function body, a ternary chain, parseInt, a Loader in HarnessTimers.qml, a writable header property) now start with their flag's own test; each is the same condition with the flag, which was already false without it: app_bar_test, call_bar_test, content_camera_test, cqf_test (brackets for (x && y) || step > 0), delete_test_messages, desktop_notify_test, hangup_after (2), loop_steps, meet_now_test, open_chat_named, post_view_check, preload_loop, shots, store_devices_test, tile_attendee; cal_test's Component.onCompleted log is guarded by --cal-test.
- 73 of the 76 now load by flag; 3 stay always with a '// always: <why>' line: accounts_cmd (OST_ACCOUNTS_CMD without the flag; the old gating had wrongly gated it, fixed on its own in #752), park_test (logs park codes in any run), see_more_test (holds the plain run's picture timer).
- check refuses a file that says always while its blocks need a flag, and an always file with no reason; split refreshes every file's flags line. 38 tests (9 for this).
- Before/after sample (winpc, offscreen, fresh homes; harness builds of main 505a3525d and this change on it, cf25aa107): plain picture run, --call-toast-test=plain and =queue,compact, --sso-wait-test, --websso-redirect-test, --banner-keys-test, --notif-banner-test, --webauthn-dialog-test, --device-signin-test, --harness-modes-check. The same logs but one line: 'CALTEST ready -1 false 0', which every harness run printed before (the calendar mode's file was made in every run) and none does now. HARNESS-MODES ok 430/430 both. 17 pictures: 13 identical, 2 differ by under 1/255 (backdrop blending) and 2 in Microsoft's sign-in page's Next button (its own anti-aliasing, also between two runs of one build).
- A run with one flag makes that mode's files and the 3 always ones: HarnessTimers.qml's loader makes a file only for the flags on its line (HarnessModes.qml), and the stray CALTEST line is gone from every non-calendar run of the sample.

- Codex on #753 (P2): the calendar mode's --cal-watch Connections, held by its --cal-test timer, has an enabled: of its own, so --cal-watch alone lost it once the file loaded only with --cal-test. The gating (object_gate) now also follows the objects a block holds: a Connections, Timer or Loader among them is gated the same way (by flags, or by the block's own <id>.running), a Component, a Loader's sourceComponent, a Timer nothing in it starts and an object with no handlers are inert, and anything else makes the file always. Two held Connections got their own flag test: cal_test's watchConn (--cal-watch: the file now loads for --cal-test or --cal-watch) and meeting_post_test's doneWatch (--meeting-post-test=, as its handler's own phase test). Test for those cases (39 tests; it fails on the previous gating).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The harness mode files made in every run go from 76 to 3: harness_modes.py's gating understands the ways the modes test their flags (aliases, flag properties, HarnessTimers.qml's read-only ones, Connections and Loaders, guarded handlers), 16 timers it couldn't follow start with their flag's own test, and the 3 that must run without a flag say why. The check refuses a stale always and an always with no reason, so the list doesn't grow back; a before/after sample logs the same but for the calendar mode's stray line in every run.
<!-- SECTION:FINAL_SUMMARY:END -->
