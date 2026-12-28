---
id: TASK-1281
title: >-
  Listening to a language's interpretation: the join is tried again when the
  meeting's language group isn't ready yet, as Teams does
status: To Do
assignee: []
created_date: '2026-12-27T05:39:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams joins an interpretation's meeting group up to 6 times, 1.5 s apart, when the service answers 404 with sub code 6011 or 500 with 5406. OST means to (join_meeting_group_request, src/calling/outgoing.rs), but it looks for these numbers in the error's text, and cc_send_in_call's error has only the HTTP status, never the answer's body: the first refusal is final. ai_interpreter::retriable(status, sub code) is there for this and nothing calls it. Found by reading while TASK-0657.07's tests were written; not seen live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A join answered 404 with sub code 6011 or 500 with 5406 is sent again, as often and as far apart as Teams does; decided from the answer's status and sub code (ai_interpreter::retriable), not from words in an error's text; any other answer is not tried again
- [ ] #2 Where the sub code stands in the answer comes from a captured answer or from Teams' own code, named in the notes, not assumed
- [ ] #3 Nothing more is sent once you stopped listening, picked another language or left the call; after the last try the failure is told as it is today
- [ ] #4 Tests against the mock service for both codes, another answer and the last try, without waiting on the clock, each with a red drill
<!-- AC:END -->
