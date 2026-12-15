---
id: TASK-0816
title: qmllint can't see desktop/qml's QML singletons (Mri, Presence, IconCache)
status: To Do
assignee: []
created_date: '2026-12-15T04:28:00Z'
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
- [ ] #1 qmllint reads desktop/qml with each singleton declared as one, made from the files themselves
- [ ] #2 A test fails if a file has pragma Singleton and desktop/build.rs doesn't register it as one, or the other way round
- [ ] #3 No finding about these singletons is left, and the baseline is lowered for every finding that goes (no count raised)
<!-- AC:END -->
