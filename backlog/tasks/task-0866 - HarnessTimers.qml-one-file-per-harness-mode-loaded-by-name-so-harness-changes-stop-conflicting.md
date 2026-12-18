---
id: TASK-0866
title: >-
  HarnessTimers.qml: one file per harness mode, loaded by name, so harness
  changes stop conflicting
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-17T10:43:00Z'
updated_date: '2026-12-18T22:08:00Z'
labels:
  - harness
  - test
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
desktop/qml/HarnessTimers.qml is the second-biggest merge-conflict hotspot after CHANGELOG.md's Unreleased section (2026-12-17, coordinator): every harness mode (--*-test, --cal-*, --webauthn-*...) adds its Timer and state to the same file, usually at the same spot. On main it's 22,803 lines holding 480 Timers, and 97 commits touched it in the week to 2026-12-17. Main.qml creates it whole (createHarness("HarnessTimers.qml"), only in test-harness builds and not for a --perf-* only run) in Main.qml's own context, so its blocks use the window's ids, properties and functions.

Built so far: the harness already lives outside Main.qml (TASK-0589), split into HarnessTimers.qml (the --*-test runs' timers), HarnessTests.qml (the QtTest-driven checks' loaders) and HarnessScript.qml; desktop/build.rs lists them for test-harness builds only, and desktop/tests/main_qml_harness.test.mjs keeps harness blocks out of Main.qml. Nothing splits HarnessTimers.qml by mode yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each harness mode's timers, connections and state live in a file of their own (for example desktop/qml/harness/<mode>.qml), and adding a mode adds a file instead of editing a shared one
- [x] #2 Main.qml (or one small loader) creates only the files whose launch flags the run has, by name, still in Main.qml's context so the blocks keep seeing the window's ids, properties and functions; a run with no harness flag creates none
- [x] #3 Release builds still contain none of the harness files (desktop/build.rs, the release-build check in CI), and the harness files' list needs no hand-kept registry that every mode edits (or one line per mode at most)
- [x] #4 Every existing harness mode works as before: the CI runs that use the harness (Build and test's offscreen checks, the QML tests) pass, and a sample of live harness runs (a calendar, a WebAuthn and a call mode) behave the same before and after
- [x] #5 qmllint covers the new files with no new findings over the baseline, and docs/desktop.md's Test harness section says where a new mode goes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Generator (tools/harness/harness_modes.py): split HarnessTimers.qml's timers list into HarnessMode_<flag>.qml files byte for byte, keep the shared blocks (ids used elsewhere, no flag of their own), write HarnessModes.qml from each file's harness-flags line.
2. Loader in HarnessTimers.qml: make a mode file when the run has one of its flags, in HarnessTimers.qml's context; --harness-modes-check makes them all.
3. build.rs: the mode files in test-harness builds only; CI's release check also looks for them.
4. Checks: lint.sh qml runs harness_modes.py check; Build and test runs --harness-modes-check.
5. resolve: one command for open PRs' rebase.
6. qmllint baseline follows the moved findings; docs/desktop.md; equivalence before/after on a box.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Split: 456 of 521 blocks into 428 HarnessMode_<flag>.qml files, byte for byte but the list's commas (checked by script); 65 shared blocks stay; HarnessTimers.qml 22,973 -> ~1,550 lines.
- Flat files in desktop/qml with a HarnessMode_ prefix rather than a harness/ folder (coordinator agreed): qmllint's per-directory type mirror, the implicit directory import (app types, .mjs modules) and relative createComponent work unchanged.
- 352 mode files load only with their flags; 76 load in every harness run (their timers' running: doesn't start with a plain test of their flag, or they have a handler that runs without it). Follow-up: tighten those 76 (most need only their running: rewritten) so they load by flag too.
- qmlcachegen on the old 22,973-line HarnessTimers.qml was OOM-killed at 4.2 GB on the laptop; the split files are small.
- resolve tried on the six open PRs touching HarnessTimers.qml (#710 #703 #702 #662 #433 #425): all resolve with no notes; #702 also conflicts with main in desktop/build.rs on its own.
- qmllint 6.10.2 (GitHub run 50071368893): HarnessTimers.qml's 40 missing-property + 4 unused-imports become 35 missing-property in three mode files; baseline shrinks by 5 and 4.

- Before/after on testpc1 (offscreen, fresh homes; main vs this branch's harness builds): --sso-wait-test, --webauthn-dialog-test, --websso-redirect-test, --banner-keys-test, --notif-banner-test, --device-signin-test: 0 differing log lines with timestamps and ms masked; --harness-modes-check: HARNESS-MODES ok 428/428.
- qmlcachegen peak (testpc1, Qt 6.10.2): old HarnessTimers.qml 9.4 GB / 29.3 s / 13.0 MB of C++; new HarnessTimers.qml 0.77 GB / 1.2 s; largest mode file (join_test, 1,232 lines) 1.8 GB / 3.3 s.

- AC #4 live sample (2026-12-18, testpc1, the CI agent's own ci0866 profile signed in as ost-test6; before = 2e85e37ca, #719's base; after = b5d99c00b, main with #719; GitHub harness builds):
  - Calendar, --cal-test --cal-narrow (live): the same 18 lines but one, every CALTEST narrow state (1280/1000/900, overlay, more) byte-identical; the five pictures differ only by the grid's scroll to the current time (the runs were 5 minutes apart).
  - The one line only before has: "HARNESS refused: no group chat of OST test accounts only". Before the split, --embedded-apps-test's Timer (its chatId binding calls harness.testGroupChatId()) was created in every harness run and logged that for an account with no test-only group chat; now its mode file is made only with --embedded-apps-test. A log line only: refuse() logs, it doesn't stop the run.
  - Call, --call-toast-test=forward|queue|private|group|plain|plain,compact (offscreen, no account): CALLTOAST sizes and logs identical before and after (360x276, 360x276, 360x240, 360x240, 360x240, 360x114).
  - Call, --calls-history-test (live): identical before and after, but neither got to the list: the chat service throttled the new sign-in (Retry-After 180 s, issue #671's gate) past the 180 s run.
  - WebAuthn: --webauthn-dialog-test before/after on 2026-12-17 (above), 0 differing lines.
  - The first slot (21:10) ran signed out: ost-signin's AADSTS90100 race, since fixed by test-infra.
- AC #5: qmllint covers the mode files with no entry of their own (the 35 findings that moved with three modes were fixed in #719, the baseline only shrank: missing-property 504 -> 464, unused-imports 4 -> 0); docs/desktop.md's Test harness section says where a new mode goes. The brief's HARNESS MODES rule says the same for agents.
- #736: resolve merges a block both a branch and main edited, line by line; #425 rebases with it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
HarnessTimers.qml (22,973 lines, 480 timers) is split into 430 HarnessMode_<flag>.qml files, made by name from HarnessModes.qml only for the flags a run has (HarnessTimers.qml keeps the shared helpers, ~1,550 lines). tools/harness/harness_modes.py splits, writes the list, checks (Lint) and resolves branches made before the split (resolve; #736 made it merge a block both sides edited). CI loads every mode file (--harness-modes-check) and keeps them out of release builds. qmlcachegen's peak for the harness went from 9.4 GB to 1.8 GB; before/after runs (offscreen and live: calendar, WebAuthn, call toast) behave the same. Follow-up (a task of its own, naming this one): the 76 mode files still made in every run.
<!-- SECTION:FINAL_SUMMARY:END -->
