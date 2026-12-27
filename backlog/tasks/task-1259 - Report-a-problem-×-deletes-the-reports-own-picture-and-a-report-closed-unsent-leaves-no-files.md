---
id: TASK-1259
title: >-
  Report a problem: × deletes the report's own picture, and a report closed
  unsent leaves no files
status: To Do
assignee:
  - '@lander2-agent'
created_date: '2026-12-27T03:17:00Z'
labels:
  - bug
  - desktop
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In Settings and more ▸ Feedback ▸ Report a problem, × on a screenshot or a pasted picture only takes it off the list. Its file stays in the report's folder, which opens after Submit for the user to attach files from, so a picture that was taken off is there again. Closing the window without sending leaves the folder and everything in it until sign-out. Expected: a picture the report made itself (Capture screenshot, a pasted picture) is gone once it is taken off, and a report that was never sent leaves nothing. A file the user attached from elsewhere is only taken off the list. Found while reading TASK-0996; read in the code (desktop/qml/FeedbackWindow.qml), not tried in the app.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 × on a screenshot or pasted picture the report made takes it off the list and deletes its file from the report's folder
- [ ] #2 × on a file the user attached (Attach file, drag and drop) never touches that file, also when its name is like the report's own (Screenshot 2.png, Pasted image 1.png)
- [ ] #3 Closing the report without sending it (Cancel, Escape, the window's close button, another report opened in its place, sign-out) leaves no file or folder of it, or the notes say why one stays; once it was sent, its files stay for the user to attach
- [ ] #4 A test for each of the three, each shown red with its part of the change taken out
<!-- AC:END -->
