---
id: TASK-1218
title: >-
  Merge-backs: every test and fix of the release is on main afterwards, or named
  as replaced
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-26T13:12:00Z'
updated_date: '2026-12-26T19:45:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Merge 6c23abc61 (0.6.4 into main) kept main's older chat_names_left over TASK-1031's, and the coordinator's scan of the 0.6 line found 13 tests v0.6.8 has and main hasn't. A merge-back resolved for main's side can drop a release's fix and its test without anything failing. A check after each merge-back that every test name of the release exists on main, or is in a short list naming the commit on main that replaced it, makes such a loss visible.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A script in tools/ci lists every test name of a release ref (Rust #[test] and #[tokio::test] functions, QML test_ functions, node test() titles) missing on a main ref, and fails unless each is in a replaced list naming a commit that is on main
- [x] #2 Its unit test runs in the lint and is red without the check
- [x] #3 Per release commit, the app-code lines still in the release but nowhere on main are counted; from 5 up the commit needs a line in the list (what replaced it, or lost); red test: 6c23abc61's parents against its result name 13248eda9 and 7d7c4ebf2
- [ ] #4 The merge-back steps run it after merge-dup-scan, over the commits since the last merged release, with the list for v0.6.0..v0.6.8 as its first entries
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. tools/ci/release_on_main.py: the two checks (test names; app lines per release commit), exit 1 on anything not in the list
2. tools/ci/release_on_main.tsv: the v0.6.0..v0.6.8 entries
3. tools/ci/test_release_on_main.py over a repository made in the test, in lint.sh
4. Red drills: each check taken out turns the tests red; 6c23abc61 by hand
5. The merge-back steps run it after merge-dup-scan; its first real run is the next merge-back
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1073): tools/ci/release_on_main.py <release> <result> <range> [--list], its list tools/ci/release_on_main.tsv and tools/ci/test_release_on_main.py (in lint.sh).
- Check 1: every test name of the release (Rust #[test]/#[tokio::test] fns, QML test_ functions, node test() titles) in the result, or listed with the commit on main that replaced it; that commit must be in the result's history and not the release's own (after a merge-back the release's commits are in it too).
- Check 2: per release commit in the range, the app-code lines it added that the release has and the result's app code has nowhere (src/, desktop/src/, desktop/qml/; test files and the live-test harness left out by name: tests?/ and testdata/ folders, _tests?.rs, .test.mjs, *Test.qml, *_test.qml, test_support.rs, HarnessMode_*, Harness*.qml, harness_*.rs/.js; AudioTestDialog.qml, TestCallReport.qml or test_tone.rs are the app); from 5 up the commit needs a "commit" line (replaced or lost). Exit 1 on anything not accounted for; the last line also names every commit listed as lost, so a lost fix shows at every merge-back until it is back.
- Tests: five cases over a repository made in the test. Red drills: check 2's limit taken out -> 2 failures; check 1's list lookup taken out -> 1 failure, 1 error; back -> OK.
- #3's red case by hand: release_on_main.py 6c23abc61^2 6c23abc61 6c23abc61^1..6c23abc61^2 --list /dev/null exits 1 and names 13248eda9 (5 lines) and 7d7c4ebf2 (23), with 425984116, d26986a12, 614af6aa5, 63b78b465 and ff4374e06.
- First entries: v0.6.0..v0.6.8 against main d0ffab049: 32 commit lines, 12 test lines. Two more than the hand table: ee446bb13 and c6ff2dbe4 (0.6.7's unmute fixes; main has their functions since the 0.6.7 merge-back, the lines left are source-text test asserts). The rtcp tests are listed with c062f510f (TASK-0925 moved jitter into recv_report.rs).
- Against d0ffab049 it exits 1 on five webrtc_video tests only (the 1:1 camera at 30 fps, c78f15cef, listed lost); #1072 brings all five back under the same names, after which the two commits' lines become "replaced".

- 2026-12-26 review round: the five TASK-1029/1031 commits listed lost are back on main since #1062 (49a71cca6, 450ff9c35, 6248314ab, cc79f9c08) and are listed as replaced; a test for the app/test names (TestCallReport.qml is the app) and one for the lost line. v0.6.0..v0.6.8 against d0ffab049 still exits 1 on the five webrtc_video tests only; 2 listed as lost: c43c04bf6, c78f15cef.

- 2026-12-26 Codex round on #1073 (three points, all taken): tests are counted per (kind, name), not per file: a name the result has fewer times than the release is missing, with all of the release's paths and "2 in the release, 1 in the result"; a test moved to another file still counts; a list entry covers the name. Comments (// and /* */) may stand between #[test] and its fn, like attributes. .cpp and .h are app code (desktop/src has no .hpp/.cc, and no vendored folder under src/ or desktop/src). Drills: each fix taken out turns its test red.
- What the old Rust pattern missed: 3 tests in v0.6.8 and on main (link_gate.rs qml_opens_links_only_through_the_gate, sdp_compress.rs an_oversized_blob_is_refused, twcc.rs sequence_jumps_and_the_arrivals_map_are_bounded). v0.6.8 now has 5516 tests under 5499 (kind, name) pairs (before: 5496 names); main d0ffab049 7747 under 7726. v0.6.0..v0.6.8 against d0ffab049 again: still only the five webrtc_video tests missing; with C++ one commit gains 3 lines (23af33bdd, under the limit), no new commit over it.

- 2026-12-26 after #1072 (main 147b9ce3d): c43c04bf6 and c78f15cef listed as replaced by 0a17d61d4, 6be3b1b00 and 147b9ce3d; release_on_main.py v0.6.8 147b9ce3d v0.6.0..v0.6.8 exits 0: the five webrtc_video tests are back under their names (12 names fewer, all listed), no commit listed as lost.

- 2026-12-26 Codex round 2 (CodeQL py/redos and two points): block comments read one way only (/\*(?:[^*]|\*(?!/))*\*/, a test with 5,000 "*//*" ends at once); lines starting with "*" count unless inside a block comment of the release file; a release merge counts its --remerge-diff (v0.6.0..v0.6.8: one with app lines, f35743dd1, 3 lines, all on main). Against main 600102f19: all accounted for, 5516 tests in v0.6.8, 7770 on main, 12 names fewer and all listed.

- 2026-12-26 Codex round 3: the result's block comments are taken out as the release's are (a fix main holds only in a comment is missing; test, red without it). v0.6.0..v0.6.8 against 600102f19: no count changes, all accounted for. Docstring: a "/*" inside a string hides lines up to the next "*/" on both sides.

- 2026-12-26 Codex round 4 (commented-out tests; inline comments on added lines): one code_only(text) reads every file on both sides before the test patterns and the line inventories: block and // comments in one left-to-right pass (a "/*" inside a // comment is that comment's: harness_web_guard.test.mjs line 8 would otherwise hide 29 tests on main; a "//" after ":" is an address); added lines go through the same removal. Tests: tests commented out with /* */ and // are missing, six lines whose inline comments were dropped are missing, the same six kept are there. v0.6.0..v0.6.8 against 600102f19: no count changes, all accounted for; the 0.6.8 merge-back 37cd3b3e2: all accounted for.
<!-- SECTION:NOTES:END -->
