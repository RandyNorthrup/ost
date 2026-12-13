---
id: TASK-0790
title: >-
  Events registration: the read-only First name, Last name and Email fields have
  no accessible name
status: To Do
assignee: []
created_date: '2026-12-13T22:24:00Z'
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
