---
id: TASK-1394
title: A reaction from a notification takes its turn with the reactions of the window
status: To Do
assignee:
  - '@claude'
created_date: '2026-12-28T08:47:00Z'
labels:
  - bug
dependencies:
  - TASK-1204
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST sends one reaction at a time, because the service rejects two changes to a message's reactions that come at once. The reactions of the chat window keep to that (react in desktop/src/backend_chat.rs). A quick reaction from a notification (banner_react) doesn't wait for them: pressed while another reaction is on its way, one of the two can fail and be said as failed. Read in the code, not seen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A quick reaction from a notification waits for the reaction that is on its way, and the other way round; a test shows it, red when the notification's path doesn't wait
<!-- AC:END -->
