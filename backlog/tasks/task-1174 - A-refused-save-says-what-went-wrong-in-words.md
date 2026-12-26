---
id: TASK-1174
title: A refused save says what went wrong in words
status: To Do
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T22:56:00Z'
labels:
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the server refuses a calendar write, the status line shows the raw error: for a new yearly repeat the middle tier refused (rel2 y1, 2026-12-25 22:12:48 UTC) it read "400 Bad Request: {\"errorCode\":\"ErrorInvalidRequest\",\"message\":\"Failed to execute Office365 backend request CreateEventRequest_User…\"}" (backend short_error of the HTTP error). The form stayed open with everything typed in it, as it should. This covers all calendar writes (new meeting, update, cancel, reply, forward, a channel or team event, Outlook and middle-tier paths), not only yearly repeats.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A calendar write the server refuses shows a sentence in words that says what was not saved and what the person can do; the status code and the server JSON go to the log, not the screen
- [ ] #2 The form stays open with what was typed after a refused save (a test holds it)
- [ ] #3 A test per write path (middle tier, Outlook, Graph) with a real refused answer as captured shows the words
<!-- AC:END -->
