---
id: TASK-1262
title: An urgent message its sender deleted stops reminding you
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-27T03:41:00Z'
updated_date: '2026-12-27T19:01:00Z'
labels:
  - notifications
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while TASK-1069 was built (2026-12-27), seen in a test. Each reminder round reads the message again to see whether its sender withdrew it (urgent_withdrawn, desktop/src/backend_chat.rs). For someone else's deleted message api::messages::read_message (src/api/messages.rs:2364) returns an error, "not a message Teams shows", not a view with deleted set. The round takes every error as "couldn't be asked", so the deletion is never seen and the reminders go on every 2 minutes, up to ten, for a message that is no longer in the chat. Only that answer means withdrawn: with no network, a refused token or a busy service the message may still be there, and the reminders go on as today.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After its sender deletes an urgent message, the next round neither notifies nor asks again
- [x] #2 No network, a 401 and a 5xx answer don't end the reminders
- [x] #3 Tests for both, the first red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1, #2: read_message_if_shown (src/api/messages.rs) gives nothing for a message Teams doesn't show, a 404 and a 403, which end the reminders. No network, a 401, a throttle and a 5xx stay errors, and the reminders go on. read_message keeps its errors for the rest of the app.

AC #3: urgent_reminders_end_when_the_sender_deletes_the_message (desktop/src/backend_net_tests.rs) and a_message_that_is_gone_is_told_from_one_that_couldnt_be_read (src/api/messages_net_tests.rs). Cloud run 2026-12-27: five broken-on-purpose changes, each red there; without the fix a second reminder comes for the deleted message.

Not seen live: that Teams answers 403 once you are out of the chat is from comments in our own code. A look is on the list.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A reminder round tells a message that is gone from one that couldn't be asked for. A deleted message, a 404 and a 403 end the reminders; no network, a 401 and a busy service don't.
<!-- SECTION:FINAL_SUMMARY:END -->
