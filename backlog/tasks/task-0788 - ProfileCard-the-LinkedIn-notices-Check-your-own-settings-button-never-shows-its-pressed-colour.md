---
id: TASK-0788
title: >-
  Primary buttons that never show their pressed fill: the LinkedIn notice's
  Check your own settings and the app dialog's Open
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-13T22:23:00Z'
updated_date: '2026-12-13T22:48:00Z'
labels:
  - qml
  - bug
dependencies: []
references:
  - desktop/qml/ProfileCard.qml
  - desktop/qml/ContextlessDialog.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ProfileCard.qml's Check your own settings button (the LinkedIn tab's notice) colours itself with setHover.pressed, but setHover is a HoverHandler, which has no pressed property: the read is undefined, so the button never takes its pressed fill while it is held. ContextlessDialog.qml's Open button (an app with a personal place) reads openHover.pressed, a property declared false and never set: the same. Found by qmllint (missing-property) during TASK-0782.

Measured in Teams web (Chrome 159, OST Test 6, 2026-12-13) on the notice's button itself (OST Test 4's card, LinkedIn tab): at rest #5B5FC7 light, #4F52B2 dark, #FFFFFF in High contrast (BrandBackground); hovered #4F52B2, #5B5FC7, #1AEBFF (BrandBackgroundHover); held #383966 in light and dark, #1AEBFF in High contrast (BrandBackgroundPressed); its text white, black in High contrast. OST had the held fill as #444791 (#3D3E78 dark in the dialog), and the notice's button at rest in BrandForeground1 (#7F85F5 dark, #1AEBFF in High contrast) rather than BrandBackground.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The button shows the pressed fill while it is held, as Teams desktop draws its primary buttons pressed (checked against Teams)
- [ ] #2 A test covers the pressed, hovered and normal fills
- [ ] #3 The notice's button at rest and hovered takes Teams' fills in light, dark and High contrast (checked against Teams)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Colour each button from its TapHandler's pressed (the state the pointer press really sets), not a HoverHandler property that never changes.
2. Take the fills measured in Teams web on the notice's button: BrandBackground at rest, BrandBackgroundHover hovered, #383966 held (light and dark), #1AEBFF in High contrast.
3. Qt Quick Tests with real mouse events for rest, hovered, held and released, in light, dark and High contrast; red drill against the old code.
<!-- SECTION:PLAN:END -->
