---
id: TASK-0791
title: 'Primary buttons: the held fill is #444791 in light where Teams draws #383966'
status: To Do
assignee: []
created_date: '2026-12-13T22:47:00Z'
labels:
  - qml
  - bug
dependencies: []
references:
  - desktop/qml/SettingsParts.qml
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' Fluent primary buttons are #383966 while held, in light and dark (BrandBackgroundPressed; measured in Teams web on 2026-12-13 on a channel's Post in channel and on the profile card's Check your own settings, TASK-0788). Several OST primary buttons still use #444791 held in light (some in dark too): CallAlert.qml's action (light), ContentCameraDialog.qml, CopilotUpsellView.qml, PlansPage.qml, WorkPlanSetup.qml and SettingsParts.qml. Check each against Teams and correct those that are Fluent primary buttons; one Theme colour for the held fill would keep them in step.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each listed button's held fill matches Teams in light, dark and High contrast (checked against Teams)
- [ ] #2 A test covers the held fill
<!-- AC:END -->
