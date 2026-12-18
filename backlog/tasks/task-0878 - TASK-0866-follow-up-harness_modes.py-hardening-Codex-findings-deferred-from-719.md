---
id: TASK-0878
title: >-
  TASK-0866 follow-up: harness_modes.py hardening (Codex findings deferred from
  #719)
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-17T18:49:00Z'
updated_date: '2026-12-18T17:58:00Z'
labels:
  - harness
  - ci
  - tools
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tools/harness/harness_modes.py (TASK-0866, #719) splits the harness's modes into HarnessMode_<flag>.qml files and brings changes made before the split over (resolve, port). Six rounds of Codex review on #719 found cases where later edits could go wrong: a missing import on append, ids shared across mode files, flags after a port, an emptied mode file, imports the split dropped, names inside template literals. All are fixed there with tests.

From 2026-12-17 (coordinator), a further Codex finding on #719 lands here instead, with a 'tracked in' reply on its thread, unless it (a) changes the split of the current tree or (b) breaks resolve on a known open pull request (#703, #425, checked by test-rebasing them). Those two kinds are still fixed in #719.

Built so far: the generator, its checks and 21 tests (tools/harness/test_harness_modes.py); the deferred findings are listed in this task's notes as they come.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every Codex finding deferred from #719 (listed in this task's notes with its thread) is fixed in harness_modes.py, with a test that reproduces the finding's own example
- [x] #2 harness_modes.py check still passes on the tree and split still changes nothing there, after each fix
- [x] #3 tools/harness/test_harness_modes.py passes in CI's Lint (lint.sh qml), as now
- [x] #4 resolve merges a block that both the change and main edited since the change's base line by line (git merge-file), as git did before the split: one copy of the block, markers and a note only for a real clash; a change that edits a block next to one it adds or removes keeps each edit with its own block
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-18 (after #719 merged): resolve on #425 stopped with "a block this change edited isn't in the tree any more": #425 edits --link-preview-test's Timer (its LINKPREVIEW lines) and main had since edited the same Timer elsewhere (harness.testGroupChat()/stopNoTestChat(), the test-chat guard). Git merged those lines before the split; resolve, block by block, didn't, and it added #425's version next to main's in HarnessMode_link_preview_test.qml (two Timers would run). Now port finds main's version of such a block (the most similar block main changed or added since BASE, at least 60% the same) and merges the two edits with git merge-file; a removed block main edited stays with a note. Pairing inside a replaced run is by similarity when the change also added or removed blocks there. Test-rebased #425 (1 stop) and #703 (3 stops) onto main with it: no notes, no markers, check passes; #703's tree is the same as with the old resolve; #425's HarnessMode_link_preview_test.qml has one Timer with both edits. 4 new tests (25 in all).

- No Codex finding was deferred from #719: its last review (b7ec8cb0c) was clean, so criterion 1 has nothing left; this task carries the resolve fix #425 needed (criterion 4). harness_modes.py check passes on main's tree and split moves nothing (criterion 2); the 25 tests run in lint.sh qml (criterion 3).

- Codex on #736 (P2): a similarity match alone could land a change's edit of a block main removed on a similar block main kept (its --alpha-test/--beta-test example). main_version now also wants the same flag (no flag: none) and a mutual best match: the block main has must be more like the change's base block than like any other of BASE's blocks, else the note and the old by-hand path. Tests for Codex's example and for two timers of one mode (27 tests; both fail on the previous version). #425 and #703 test-rebased again: no notes, no markers.

- Codex on #736, second round (P2): pair_up's similarity pairing could pair an old timer with another mode's new one when a run also added a block (its example: alpha edited a lot, beta a little, a third added, main edited alpha's handler; beta's file was lost). pair_up now pairs only blocks of the same mode that are each other's best match (at least half the same); an equal-length run pairs in order only when each pair is one mode's. Test for that example (28 tests; it fails on the previous version, beta's mode file gone). #425 test-rebased again: 1 stop, no notes, its link-preview Timer has both edits; #703 has since been rebased by its owner past the split.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
resolve/port now merge a harness block that both the change and main edited line by line instead of adding a second copy, so #425 (and any branch whose edited block main also touched) rebases over the split with no hand work; 4 new tests.
<!-- SECTION:FINAL_SUMMARY:END -->
