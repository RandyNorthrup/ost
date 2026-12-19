---
id: TASK-0898
title: Per-property audit of QML copies of people (after TASK-0642)
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-19T04:58:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to #425 (TASK-0642), high priority, right after it: every_qml_copy_of_names_is_classified classes QML copies of names by file, so a file classed as letting go on a masking change can hold a newer copy it doesn't let go of (Codex found CallWindow's privateTabs that way). Classify per property instead: every QML property, field, JS array or map that holds a person's name, displayName, MRI, email or photo (assigned from .name/.displayName/.mri/.email, or from roster/participant/member models), with how it stays as a meeting allows (cleared or re-read on maskingGeneration, closed with its popup by the one tightening path, re-read from a masked view, or not a meeting's people), and fail on a new one until it is classed. The manual sweep for #425 is the starting list (its PR body).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test lists every QML property or JS copy that holds a person's name, MRI, email or photo, by file and property, each classed with how it stays as a meeting allows
- [ ] #2 A new such copy fails the test until classed
- [ ] #3 Value-based detection: copies assigned from .name/.displayName/.mri/.email or roster/participant/member models are found even when the property's own name isn't name-like
<!-- AC:END -->
