---
id: TASK-0788
title: >-
  ProfileCard: the LinkedIn notice's Check your own settings button never shows
  its pressed colour
status: To Do
assignee: []
created_date: '2026-12-13T22:23:00Z'
labels:
  - qml
  - bug
dependencies: []
references:
  - desktop/qml/ProfileCard.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ProfileCard.qml's Check your own settings button (the LinkedIn tab's notice) colours itself with setHover.pressed, but setHover is a HoverHandler, which has no pressed property: the read is undefined, so the button never takes its pressed fill (#444791, Fluent's BrandBackgroundPressed; #1AEBFF in High contrast) while it is held. Found by qmllint (missing-property) during TASK-0782.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The button shows the pressed fill while it is held, as Teams desktop draws its primary buttons pressed (checked against Teams)
- [ ] #2 A test covers the pressed, hovered and normal fills
<!-- AC:END -->
