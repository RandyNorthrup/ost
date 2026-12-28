---
id: TASK-1390
title: Tests and tools remove the temporary folders they make
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-28T07:58:00Z'
updated_date: '2026-12-28T08:25:00Z'
labels:
  - tests
  - ci
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Three test files (desktop/tests/verify_release.test.mjs, changelog_summary.test.mjs, tst_avatar_placeholder.qml), tools/ci/app-steps.sh and tools/ci/flatpak-quit-check.sh left what they made in the system's temporary folder: 17 folders and files on every run of their five tests. /tmp is memory on many systems; on a development laptop such folders added up to about 22,000 and filled it. Tests and tools only, nothing in the app.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each of the three leaves as many entries in an empty TMPDIR as it found, also when a test or a step fails
- [x] #2 app-steps.sh keeps its folder when asked to (APPSTEPS_KEEP=1), and says whether it did
- [x] #3 Every other test of desktop/tests and tools was run in an empty TMPDIR and leaves nothing, or is fixed here
- [x] #4 A cheap test goes red when a test file makes a temporary folder and doesn't remove it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Measure every test of desktop/tests and tools in an empty temporary folder, make each one that leaves something remove it (also when it fails), and check that in the tests that run them.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Left before and after: verify_release 6 and 0, changelog_summary 1 and 0, test_app_steps 5 and 0, test_flatpak_quit_check 4 and 0, tst_avatar_placeholder 1 and 0 (Qt 6.11 and 6.10.2); with a failing test in the first two and the last still 0. The other 131 JavaScript and 35 Python and shell tests, each by itself in an empty TMPDIR, left nothing. One run of all 315 QML files with their own TMPDIR: the avatar test's picture is all they write there, and no other names a path to save to. Each clean-up taken out turns a test red: temp_folders.test.mjs names the three files, the two shell tests say what was left. The QML runner's own removal is measured, no test checks it. temp_folders.test.mjs reads the files' text: it finds a JavaScript file with no clean-up at all, not one that forgets one of several folders. A run stopped by a signal can still leave its folder; tools/ci/qml-tests.sh's has a name that says whose it is (ost-tmp-qmltests). The Rust tests weren't measured. tools/coverage/flows/run.py without --work keeps its folder on purpose: it names the logs in it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The two JavaScript tests, the avatar's QML test, the app steps script and the Flatpak quit check remove their temporary folders and files, also after a failure; APPSTEPS_KEEP=1 keeps the app steps' folder to look into. The QML runner keeps all a run writes in one folder and removes it. Their tests and a small new one go red when a clean-up is missing.
<!-- SECTION:FINAL_SUMMARY:END -->
