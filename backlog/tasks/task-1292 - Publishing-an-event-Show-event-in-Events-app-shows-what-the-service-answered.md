---
id: TASK-1292
title: 'Publishing an event: Show event in Events app shows what the service answered'
status: To Do
assignee: []
created_date: '2026-12-27T06:47:00Z'
labels:
  - calendar
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
publish() in src/api/events.rs takes isDiscoverable only from the top of the service's answer and says false when it isn't there. The same request for the dialog's own switch (set_discoverable) looks in access first, where the event's card and the overview have it too. If the answer to publishing has it in access as well, "Show event in Events app" is off after publishing although the event is listed. No captured publish reply: found by reading while the review of #1135 was answered, not seen live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 publish() reads isDiscoverable in access first, then at the top, as set_discoverable does; what neither place says stays off
- [ ] #2 A test against the mock service with the flag in either place, on and off, and without it, seen red on the code before
- [ ] #3 The reply of a published test event is captured (its keys only, no ids) and named in docs/spec/town-halls-and-webinars.md, and the dialog's switch agrees with it
<!-- AC:END -->
