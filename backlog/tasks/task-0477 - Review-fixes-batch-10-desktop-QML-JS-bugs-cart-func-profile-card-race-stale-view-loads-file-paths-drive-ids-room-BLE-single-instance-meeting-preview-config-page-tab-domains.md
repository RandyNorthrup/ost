---
id: TASK-0477
title: >-
  Review fixes batch 10: desktop QML/JS bugs (cart func, profile-card race,
  stale view loads, file:// paths, drive ids, room BLE/single-instance, meeting
  preview, config-page tab domains)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T08:17:00Z'
updated_date: '2026-12-03T08:17:00Z'
labels:
  - review
  - desktop
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Overall review batch 10 (overall-verified.md): H9, H7a-d, M2a, M2b, M3a, H17, M7a-e, plus meeting attachment Preview safe-open and validDomains check on tabs added from an app's configuration page.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 H9: cart actions use f, not undeclared func; JS test
- [ ] #2 H7a: profile card replies carry a generation; QML ignores a card whose id is not the person asked for
- [ ] #3 H7b-d: stale channel/view loads dropped; compose-app request ids per instance
- [ ] #4 M2a/M2b: MessageHost emoji target fallback and readers null guard
- [ ] #5 M3a: one file_url_to_path() using Url::to_file_path at every file:// site
- [ ] #6 H17: drive ids . and .. rejected
- [ ] #7 M7: BLE scan RAII guard, single-instance socket read timeout and cap (skip parts fixed by #164/#167)
- [ ] #8 Meeting attachment Preview uses the chat file safe-open rules
- [ ] #9 Configuration-page new tab contentUrl checked against validDomains
- [ ] #10 Tests for every fix
<!-- AC:END -->
