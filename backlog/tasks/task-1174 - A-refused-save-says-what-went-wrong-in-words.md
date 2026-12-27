---
id: TASK-1174
title: A refused save says what went wrong in words
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-25T22:56:00Z'
updated_date: '2026-12-26T23:41:00Z'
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
- [x] #1 A calendar write the server refuses shows a sentence in words that says what was not saved and what the person can do; the status code and the server JSON go to the log, not the screen
- [x] #2 The form stays open with what was typed after a refused save (a test holds it)
- [ ] #3 A test per write path (middle tier, Outlook, Graph) with a real refused answer as captured shows the words
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built so far (#1063, 5d4e8e4ae, open, not merged):
  - A refused calendar write shows Teams' sentence for that write, by its calendar id, with the meeting's title where Teams names it. The status code and the server's answer go to the log (refusal_detail).
  - Words OST wrote for the person (the api::calendar::ForThePerson error) are shown as they are.
  - A request that may have been made with no answer back (a timeout or cut connection after sending, 502, 504) keeps today's words with no code. Its log line says "calendar write failed, outcome open".
  - ApplicationThrottled gets Teams' overload sentence (Teams 26334's calendar error map).
  - The middle tier's refusal is an HttpError.
  - The form stays open with what was typed (tst_new_meeting_options' test_a_refused_save_keeps_what_was_typed).
  - For #3, the middle tier's captured refusal is a test (a_refused_middle_tier_create_is_an_http_error). Graph's and Outlook's come from slot s1174 (2026-12-26 18:04 UTC).
  - No criterion is ticked before the merge and the red drills.

- #1063 at 5d1225332 (Codex review): every calendar writer that reads a status gives an HttpError, so a 408, 502 or 504 after sending is an open outcome on every path (Outlook's actions, the answers and proposals sent through Outlook, the middle tier, Teams free). An answer or proposed time that may already have been sent isn't sent a second time (the middle tier's answer isn't repeated through Outlook, a proposal isn't repeated through Graph). Tests: calendar_open_outcome_net_tests, each writer with 502 and 504.

State check 2026-12-26 (main 169e81628): #1063 is merged (2026-12-26 17:33 UTC).
- #1: desktop/src/backend_calendar_logic.rs a_refused_create_says_so_in_words_and_logs_the_answer, every_refused_write_has_teams_words. Drill with the words taken out: RED (run 51974464159, base 51970000105 green).
- #2: desktop/tests/tst_new_meeting_options.qml test_a_refused_save_keeps_what_was_typed; its drill is red too.
Open: #3, a captured refusal for Outlook and Graph (the middle tier's is a test). Needs slot s1174 (2026-12-27 07:40 UTC).
<!-- SECTION:NOTES:END -->
