---
id: TASK-1355
title: >-
  A picked meeting app whose tab can't be added says so in a toast of the main
  window, behind the call window; Teams shows a dialog in the meeting's window
status: To Do
assignee: []
created_date: '2026-12-27T21:31:00Z'
labels:
  - desktop
  - meetings
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in Teams 26334's code on 2026-12-27, not seen live. When the tab of an app picked during a meeting can't be added (#1188, TASK-1092), Teams' desktop app shows a dialog in the meeting's own window: "Something went wrong", "We couldn't save your tab. Please try again", with the button "Ok". If adding the app itself failed before that, the same dialog has the text for a failed install.

OST shows the same words as a toast, and toasts belong to the main window. During a meeting that window is often behind the call window or minimized, so the person sees nothing happen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A picked app whose tab can't be added shows Teams' title, text and button in the call window
- [ ] #2 An app that couldn't be added itself shows Teams' text for that, in the same place
- [ ] #3 A test with the real call window for both, red without the change
<!-- AC:END -->
