---
id: TASK-1259
title: >-
  Report a problem: × deletes the report's own picture, and a report closed
  unsent leaves no files
status: Done
assignee:
  - '@lander2-agent'
created_date: '2026-12-27T03:17:00Z'
updated_date: '2026-12-27T23:16:00Z'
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
- [x] #1 × on a screenshot or pasted picture the report made takes it off the list and deletes its file from the report's folder
- [x] #2 × on a file the user attached (Attach file, drag and drop) never touches that file, also when its name is like the report's own (Screenshot 2.png, Pasted image 1.png)
- [x] #3 Closing the report without sending it (Cancel, Escape, the window's close button, another report opened in its place, sign-out) leaves no file or folder of it, or the notes say why one stays; once it was sent, its files stay for the user to attach
- [x] #4 A test for each of the three, each shown red with its part of the change taken out
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The backend keeps a record of the folder and the files each unsent report made (desktop/src/report_files.rs). Only those are deleted, so a file's name never decides.
- #1 and #2: a_picture_the_report_made_goes_once_its_taken_off (the user's own Screenshot 2.png and Pasted image 2.png stay), test_a_picture_taken_off_is_told, and the integration flow chat_sent_files, which captures a screenshot and takes it off.
- #3: a_report_closed_unsent_leaves_nothing and a_report_open_at_quit_leaves_nothing; test_a_closed_report_is_told has a row for Cancel, Escape, the window's button, the account gone and a sent report. Another report opened in its place closes the first (openFeedback). The flow closes one report, sends one and leaves one open at a restart: only the sent one's two files are there afterwards. A folder stays only when somebody else put a file into it; that file is not the report's.
- #4, 2026-12-27 (cloud machine): all 1425 desktop tests and the flow pass, the flow seven times. Red with one part taken out: the picture taken off (R1), told apart by name (R2), the closed report (R3), a sent one treated as unsent (R5). The quit's part (R4) shows only when the app quits without closing its windows, as a sign-out's restart and a signal do: with such a quit the flow passes, and without at_quit() it finds the open report's file after the restart.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A picture the report made itself (a captured screenshot, a pasted picture) is deleted when it is taken off the list, and a report closed unsent or open when OST quits leaves no file or folder. A file attached from elsewhere is never touched, and a sent report's files stay for the user to attach. The report keeps a record of its own files (desktop/src/report_files.rs). Tested with desktop tests, a QML test and the flow chat_sent_files; not tried by hand in the running app.
<!-- SECTION:FINAL_SUMMARY:END -->
