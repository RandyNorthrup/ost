---
id: TASK-0792
title: >-
  Join a team with a code: the page doesn't go to the team or clear the code
  after joining
status: To Do
assignee: []
created_date: '2026-12-13T23:04:00Z'
labels:
  - qml
  - bug
dependencies: []
references:
  - desktop/qml/JoinTeamPage.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
JoinTeamPage.qml's reply handler for a join by code (r.op "team-join-code") runs codeField.text = "" before page.joined(...), but codeField is an id inside the CodeCard inline component, which the page's own code can't see: the line throws a ReferenceError, so after Teams accepts the code the field keeps the code and the page never goes to the joined team (page.joined isn't reached). Found by qmllint (unqualified codeField) during TASK-0782.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a code is accepted, the code field is empty and the page opens the joined team, as in Teams (checked against Teams)
- [ ] #2 A test covers a successful join by code and a refused one
<!-- AC:END -->
