---
id: TASK-1248
title: SharePoint's own error text stays out of the log
status: To Do
assignee: []
created_date: '2026-12-27T02:03:00Z'
updated_date: '2026-12-27T02:28:00Z'
labels:
  - files
  - logging
  - privacy
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When SharePoint refuses a request, its answer carries a sentence of its own, and that sentence can name a file, a site or a person. OST shows it to the person who asked, which is right. Some log lines write it too, and the log is what people attach to bug reports (the rule of TASK-0995: a log line carries a status, a code, a count or an id, never an answer's text).

TASK-1082 brings the tools with its pull request: `Refusal::for_log()` (src/api/sharing.rs) gives the status and SharePoint's error code, `log_error()` (src/api/client.rs) picks it for a log line, and Share's own line uses it already.

The other 16 lines on main (974d456c6), found by following every function that passes on an error of src/api/sharing.rs, copy_jobs.rs and create_files.rs up to a log call in the same function:

- desktop/src/backend.rs (warn): "For you" 8426, "OneDrive shortcuts" 8583, "OneDrive rows" 8587, "Favorites" 8646
- desktop/src/backend_app_host.rs (warn): "changing the Loop component's link failed" 2553
- desktop/src/backend_files.rs (warn): "Add shortcut to OneDrive" 517, "OneDrive {view}" 638, "OneDrive filter values" 697, "OneDrive filter people" 719, "picker rows" 1700, "drive {op}" 1757 (copy, move, new file, versions, details, comments, playlists)
- desktop/src/content_share.rs (warn): "recent decks" 408
- src/api/quick_access.rs (warn): "Quick access pins" 192
- src/api/recent_files.rs (warn): "Recent files (top)" 481
- src/api/shared_files.rs: "Shared with you" 399 (debug), "Collaborators" 423 (warn)

One more line, of another service: src/api/meeting_notes.rs 393 (info), "collab object service: HTTP …", writes up to 400 characters of that service's error answer. It gets the status and the answer's error code, if it has one, like the others.

Five places turn the refusal into plain text on its way, so a log line can't tell it from OST's own words any more: `sp_message` in copy_jobs.rs and in create_files.rs, `shortcut_error` and a copy job's own error in copy_jobs.rs, `add_file` in create_files.rs. (`ok_or_bail` in channel_upload.rs does the same; no log line writes it today.)

What Teams says when these fail (26334, read in its code, not seen live):

- Copy link: its dialog is SharePoint's page in a frame. When that page reports an error or doesn't load, Teams shows its own card: "Couldn't copy link.", "Try again later." and OK. What the page itself says about a refusal isn't in Teams' code.
- Share this file: the dialog is Teams' own. When sending fails, a toast says "Quick Share Failed" (2 seconds) and screen readers hear "Failed to share the file".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every line listed in the description writes the status and SharePoint's error code only, through log_error() or Refusal::for_log(); the refusal keeps its type on the five paths that turn it into plain text today
- [ ] #2 A test per kind of line (a list, a file action, a copy job, a new file) plants a name in SharePoint's answer and finds the status and code in the log line, not the name
- [ ] #3 The log lint (desktop/src/log_lint_tests.rs, TASK-0995) has a rule that fails on a new log line that writes such an error any other way, with a red drill
- [ ] #4 The collab object service's error answer (src/api/meeting_notes.rs) goes into the log as its status and error code only (test with a planted name)
- [ ] #5 Copy link that fails says what Teams' card says, "Couldn't copy link." and "Try again later.", not SharePoint's sentence (test)
- [ ] #6 Share that fails says what Teams says, "Quick Share Failed", with "Failed to share the file" for screen readers, not SharePoint's sentence (test)
- [ ] #7 Everything else people see when a file action or a list fails stays as it is (test)
<!-- AC:END -->
