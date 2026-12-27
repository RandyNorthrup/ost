---
id: TASK-1313
title: >-
  OneDrive: the filter's name field shows its words in the desktop's color, not
  OST's: dark on dark
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-27T15:43:00Z'
labels:
  - accessibility
  - onedrive
  - qml
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In OneDrive's filter pane, Editor's field "Enter a name or email address" (OneDriveView.qml, peopleBox) sets neither the color of what is typed nor the hint's, so both come from the desktop's palette while the field is in OST's own color. On a light desktop with OST in dark or High contrast they are dark on dark. Found on 2026-12-27 by a search over all text fields: of 20 with a hint, this one and the sharing bar's "Give control of your screen to" set no hint color (that one measured 1.0 to 1 in High contrast and 1.2 in dark, TASK-1309, fixed there), and this is the only visible one without a text color. Read in the code, not seen in the running app.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What is typed and the hint have 4.5 to 1 or more against the field in light, dark and High contrast, whatever the desktop's palette
- [ ] #2 A QML test measures it, red before
<!-- AC:END -->
