---
id: TASK-1313
title: >-
  OneDrive: the filter's name field shows its words in the desktop's color, not
  OST's: dark on dark
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-27T15:43:00Z'
updated_date: '2026-12-28T00:30:00Z'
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
- [x] #1 What is typed and the hint have 4.5 to 1 or more against the field in light, dark and High contrast, whatever the desktop's palette
- [x] #2 A QML test measures it, red before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Give the field Theme's text and textSecondary, as OST's other fields have. 2. Measure what is typed and the hint in the picture, in light, dark and High contrast, with a light and a dark desktop palette; see it red without the change.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28: OneDriveView.qml's peopleBox takes what is typed from Theme's text and the hint from textSecondary, like OST's other fields.

desktop/tests/tst_onedrive_filter_field.qml opens the pane in OneDrive, gives the field the desktop's palette (black or white) and measures both in the picture, in light, dark and High contrast on a light and on a dark desktop: 4.5 to 1 or more in all six. Without the change it fails (1.0 to 1.3 to 1 where OST and the desktop differ). It passes on Qt 6.10.2 and 6.11.2 and with a wider font.

Not looked at in the running app: the test draws OneDrive's page itself, with a made-up file.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OneDrive's Filter by, for people: what is typed and the hint have OST's own colors instead of the desktop's. A test measures both in the picture in six combinations of OST's look and the desktop's, 4.5 to 1 or more each, and fails without the change.
<!-- SECTION:FINAL_SUMMARY:END -->
