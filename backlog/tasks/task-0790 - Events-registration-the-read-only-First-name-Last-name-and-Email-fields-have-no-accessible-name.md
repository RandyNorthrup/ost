---
id: TASK-0790
title: >-
  Events registration: the read-only First name, Last name and Email fields have
  no accessible name
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-13T22:24:00Z'
updated_date: '2026-12-13T22:57:00Z'
labels:
  - qml
  - bug
dependencies: []
references:
  - desktop/qml/EventsView.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
EventsView.qml's registration form Field gives its box Accessible.name: parent.parent.label, one level too far: the box's parent is the Field, whose parent (the form) has no label, so the name is undefined and screen readers announce the fields without a name. Found by qmllint (missing-property) during TASK-0782.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each read-only registration field has its label as its accessible name, as Teams names them (checked against Teams)
- [ ] #2 A test covers the accessible names of the fields
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Name the box from its own field: Accessible.name: fieldBox.label (the Field root's id), not parent.parent.label.
2. Check the names against Teams' Register dialog (Teams web, a draft webinar's preview).
3. A node test over EventsView.qml: the box's accessible name is its field's label, and the three fields are First name, Last name and Email; red against the old binding.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams (web, Chrome 159, OST Test 6, 2026-12-13): a draft webinar's Preview > Register shows the dialog; Chrome's accessibility tree names the three disabled, required text boxes "First name", "Last name" and "Email" (no "*"). The draft was cancelled afterwards (Manage shows no drafts).
- A Qt Quick Test can't load EventsView.qml: it imports com.ost.desktop (RichText, registered from Rust), which qmltestrunner doesn't have. The test reads the QML instead, as app_tile.test.mjs does for its accessible names.
<!-- SECTION:NOTES:END -->
