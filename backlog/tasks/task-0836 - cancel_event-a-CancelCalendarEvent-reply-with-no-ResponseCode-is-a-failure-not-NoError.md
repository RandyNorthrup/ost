---
id: TASK-0836
title: >-
  cancel_event: a CancelCalendarEvent reply with no ResponseCode is a failure,
  not NoError
status: To Do
assignee: []
created_date: '2026-12-15T15:40:00Z'
labels:
  - calendar
  - outlook
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
cancel_event reads the reply's ResponseCode at /Body/ResponseMessages/Items/0/ResponseCode or /Body/ResponseCode and treats a missing one as NoError. So a 200 whose body is empty, HTML or another shape would report the meeting cancelled when Outlook never confirmed it. The release check of 2026-12-15 found the cancel working (200, ResponseClass Success, ResponseCode NoError at /Body), but nothing would catch a reply without a code. The same default is in send_event_update (calendar.rs) and in event_form.rs (save_now's UpdateCalendarEvent, attach_file's CreateAttachmentFromLocalFile, delete_attachment's DeleteAttachment).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 cancel_event fails with a clear message (Outlook didn't confirm the cancel) when the reply has no ResponseCode at either place
- [ ] #2 A reply with ResponseCode NoError still succeeds, and one with an error code still fails with that code
- [ ] #3 The other owa_action callers that default a missing ResponseCode to NoError (send_event_update, save_now, attach_file, delete_attachment) are treated the same, or the task notes say why one isn't
- [ ] #4 Net tests in calendar_net_tests.rs cover each case: no ResponseCode (empty body, HTML, an object without it), NoError, and an error code
<!-- AC:END -->
