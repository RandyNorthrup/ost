---
id: TASK-1276
title: An event's text is lost when an update goes out before its details have loaded
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-27T04:38:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The page of an event you organize opens before the event's details are read; its text comes with them. An update sent before that, or when they can't be read, harmed the text:

- **Only the title changed:** MeetingForm compared the open event's text, still empty, with the text of the event opened before it (`bodyAtLoad` was set when details came and never reset). It said the text had changed and sent an empty one: the agenda and the join details in it were gone for everybody invited. Every event but the first one opened since OST started was open to this.
- **Something typed into the text:** it was sent as the whole text, in place of the event's own.
- **The details came while somebody typed:** what was typed was thrown away without a word.

A whole-day meeting of a channel has the same gap: its team's calendar lists it without saying that it's all day, so such an update made it a timed one.

In 0.6.8 and 0.6.9 too. Found by reading beside TASK-1256, shown with a form test, not seen live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An update sent before the event's details are in doesn't change the event's text when only something else was changed, also for the second event opened
- [x] #2 What was typed into the text before its own came stays above it, in the form when the details come and in the update when they don't
- [x] #3 When the event's own text can't be read, nothing is sent and the page says so
- [x] #4 A whole-day channel meeting stays one; if its times were changed before that was known, nothing is sent
- [x] #5 An event whose text is empty can be left empty, and a text can be emptied
- [ ] #6 Seen live: only the title changed and sent before the details came, the text and the join details are still on the event
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: #1 to #5 whole; #6, the live look, is open.

The rule is TASK-1256's: the form says whether it holds the event's details (`detailsKnown`), and the engine, which reads the event before each update, keeps what the form doesn't know. `with_own_text` in src/api/calendar.rs puts what was typed at the start of the event's own text (inside `<body>`, Outlook's text is a whole document). `update_meeting` always carries the whole text, so it reads the event's own first.

The other values the form compares were looked at too: the repeat, the people, the title, times and place are set again with each event, and Outlook's options are only compared once they're read.

Tests: desktop/tests/tst_calendar_late_text.qml (what the form hands over; red on the old form) and the text's part of src/api/calendar_people_net_tests.rs (what goes out).
<!-- SECTION:NOTES:END -->
