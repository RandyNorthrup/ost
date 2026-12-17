---
id: TASK-0816
title: qmllint can't see desktop/qml's QML singletons (Mri, Presence, IconCache)
status: Done
assignee:
  - '@lint-debt-agent'
created_date: '2026-12-15T04:28:00Z'
updated_date: '2026-12-15T13:37:00Z'
labels:
  - qml
  - lint
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
IconCache, Mri and Presence are QML singletons (pragma Singleton; desktop/build.rs registers them so). tools/lint/qmllint.py lints each file in a scratch copy of desktop/qml with no qmldir, so qmllint takes them for ordinary types: every file that uses one gets 'Type Mri not declared as singleton in qmldir but using pragma Singleton' ([import]) and 'Member "work" not found on type "Mri"' ([missing-property]) findings, counted in the baseline and listed in the lint-debt PRs as 'singletons qmllint cannot see without the build's qmldir'. qmllint should see the directory as the build does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 qmllint reads desktop/qml with each singleton declared as one, made from the files themselves
- [x] #2 A test fails if a file has pragma Singleton and desktop/build.rs doesn't register it as one, or the other way round
- [x] #3 No finding about these singletons is left, and the baseline is lowered for every finding that goes (no count raised)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. tools/lint/qmllint.py writes a qmldir into its scratch copy of each directory: each QML type, and as a singleton each file with pragma Singleton.
2. Tests: the qmldir content; a real qmllint run on a file using a singleton; build.rs registers exactly the pragma Singleton files.
3. Full tree with CI's qmllint 6.10.2; lower the baseline (never raise it).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The qmldir made from the files themselves: IconCache, Mri and Presence are singletons, each other capitalised .qml a type.
- Full tree on testpc1 with CI's qmllint 6.10.2 (--update, 1 min 22 s): 18615 -> 18483 findings, 29 files lower, none higher; import 60 -> 0, missing-property 606 -> 534.
- test_qmllint.py: 24 tests OK (the singleton test fails without the qmldir); Ruff clean.

- Rebased after the 14 lint-debt PRs, #618, #623 and #532 (main 26b9d2fce); full tree again with CI's qmllint 6.10.2 on the MacBook (1 min 37 s): 15157 -> 15021, 29 files lower, none higher; import 60 -> 0, missing-property 576 -> 504.
- test_the_build_registers_exactly_the_files_that_say_pragma_singleton skips where desktop/build.rs is absent (qmllint_pr_check's archive); CI's Lint job has it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
qmllint reads desktop/qml's QML singletons (IconCache, Mri, Presence) as singletons (merged as #621): tools/lint/qmllint.py gives its scratch copy of the directory the qmldir the build gives it, made from the files (each type; pragma Singleton files as singletons).

Baseline with CI's qmllint 6.10.2 over the whole tree: 15157 -> 15021 (import 60 -> 0, missing-property 576 -> 504), 29 files lower, none higher. Tests: the qmldir's content, a real qmllint run reading a singleton's property and function (fails without it), and desktop/build.rs registering exactly the pragma Singleton files.
<!-- SECTION:FINAL_SUMMARY:END -->
