---
id: TASK-0898
title: Per-property audit of QML copies of people (after TASK-0642)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T04:58:00Z'
updated_date: '2026-12-19T11:25:00Z'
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
- [x] #1 A test lists every QML property or JS copy that holds a person's name, MRI, email or photo, by file and property, each classed with how it stays as a meeting allows
- [x] #2 A new such copy fails the test until classed
- [x] #3 Value-based detection: copies assigned from .name/.displayName/.mri/.email or roster/participant/member models are found even when the property's own name isn't name-like
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
every_qml_copy_of_names_is_classified now classes QML copies of people by file and property (QML_NAME_COPIES, 129 entries over 100 files), replacing the file-level table.
- The scanner (QmlScan) finds every assignment or push into a property or field (not a binding, a declaration, a comparison or a function's own variable, which it knows by scope) whose name looks like a person's, or whose value (continued on later lines too) reads a person's fields (.name, .displayName, .mri, .email, .upn, a photo...) or a model of people (roster, participants, members, attendees, invitees, people), whatever the property is called. It also knows whether each copy is made inside a popup (by its enclosing QML objects, or by the id it is copied into).
- Each entry is checked as far as it can be: LetGo (this file's masking handler, or a function it calls, holds the code given), LetGoBy (another file's handler does), InPopup (every copy is made inside a popup type the one tightening path closes), InPopupOf (copied into such a popup reached through a property), Reloaded and NotMeeting (a reason).
- A new copy fails the test, naming its file, line and property, until it is classed; an entry for a copy no longer made fails too.
- The copies #425's manual sweep found that the scanner can't know by name or value (a backend answer kept whole: smartReplies, podcasts, controlAlert...) are in QML_OPAQUE_COPIES, checked the same way and that each is still assigned where it says.
- the_qml_copy_scanner_finds_copies_by_value_and_scope red-drills the scanner: a copy under any name from a person's fields is found, a local and a binding aren't, a copy inside a popup is known as one. The audit found no copy left unhandled.
<!-- SECTION:FINAL_SUMMARY:END -->
