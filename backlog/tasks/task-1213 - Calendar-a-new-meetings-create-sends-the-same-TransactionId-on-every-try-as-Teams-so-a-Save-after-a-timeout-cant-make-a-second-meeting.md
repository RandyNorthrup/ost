---
id: TASK-1213
title: 'Calendar: saving a new meeting again after a timeout doesn''t make a second one'
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-26T12:49:00Z'
updated_date: '2026-12-31T17:44:00Z'
labels:
  - calendar
  - reliability
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a new meeting's create times out or is cut off after it was sent, the meeting may exist. OST's create can't be repeated safely: the middle tier's create (api::calendar mt_event_with) sends a new random TransactionId on every call, so the form's second Save is a new request; a channel meeting's create and Graph's create into another of your calendars send none. TASK-1174 therefore keeps today's words ("The connection timed out") for that case rather than Teams' "We could not schedule this meeting. Please try again.".

Teams 26334 (bundle, precompiled shared worker): Teams sends a new clientOptimisticEventId with every Save and repeats it only in its own automatic retries (createEventWithRetries), so a second Save by hand after a timeout can make a second meeting there. OST keeps one id per form on purpose. The create/update mutation takes the service's ErrorDuplicateTransactionId as done (returns true) rather than as an error. ErrorDuplicateTransactionId is among Teams' expected calendar error codes.

A gateway's 502 or 504 and a connection cut after the request was sent belong here as well: there too OST can't know whether the meeting was made, so TASK-1174 keeps today's words for them. Once the same TransactionId goes with every try, those cases can be retried safely.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A new meeting's TransactionId is made once, when the form opens, and every Save of that form sends the same one on the middle tier's path (own and channel meetings), until the form has said the meeting may already exist: then the next Save gets a new one. (On purpose not as Teams, which makes a new id for every Save.)
- [ ] #2 The service's ErrorDuplicateTransactionId is taken as made. A work account's own meeting is read back and only what changed since the first Save is sent (an update, and a patch for categories, reminder and Private); then the form closes and the meeting is shown. Where it can't be read back or changed that way (a personal account, a channel meeting, not found, a failed read, the Teams meeting switch changed), the form stays open and says the meeting may already have been scheduled.
- [x] #3 Graph's create into another of your calendars carries Graph's transactionId by the same rule
- [ ] #4 A create that timed out, was cut off after sending or got a gateway's 502 or 504 shows Teams' words, as a refusal does; a test sends the same form twice against a mock that answers the second with ErrorDuplicateTransactionId and finds one meeting.
- [x] #5 A create with no clear answer (a timeout, a connection cut after sending, a 408, 502 or 504, another 5xx but a 503 without the service's own error code) says "This meeting may already have been scheduled. Check your calendar before you try again." and the form stays open, on the middle tier's path (own and channel meetings) and Graph's; a failure before the create was sent, and the service's own no, keep Teams' words.
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Description corrected (2026-12-26, the coordinator's wording) after reading Teams' createUpdateEvent: Teams makes a new clientOptimisticEventId on every Save. The old wording was: "Teams 26334 (bundle, precompiled shared worker): the create sends calendarEvent.clientOptimisticEventId as TransactionId (one per new event, the same on each try); createEventWithRetries repeats it, and the create/update mutation takes the service's ErrorDuplicateTransactionId as done (returns true) rather than as an error."

Title and criteria #1, #2 and #4 reworded (2026-12-26, the coordinator's wording): Teams makes a new id for every Save, so OST's per-form id is on purpose not as Teams; and a meeting made already is now compared with the form, changed where it differs, or the form stays open. Old title: "Calendar: a new meeting's create sends the same TransactionId on every try, as Teams', so a Save after a timeout can't make a second meeting". Old #1: "A new meeting's TransactionId is made once per new meeting (when the form opens) and sent again unchanged by every Save of that form, on the middle tier's path (own and channel meetings), as Teams' clientOptimisticEventId". Old #2: "The service's ErrorDuplicateTransactionId is taken as made: the form closes, and the meeting is read back and shown, as Teams". Old #4: "With the three above in place, a create that timed out, was cut off after sending or got a gateway's 502 or 504 shows Teams' words, as a refusal does; a test sends the same form twice against a mock that answers the second with ErrorDuplicateTransactionId".

Built (#1080, on main as c2edd2710, c69436265 and 4976b6cbc, 2026-12-27):
- One TransactionId per form, made when the form opens; every Save sends it: the middle tier's create for own and channel meetings (TransactionId and clientOptimisticEventId; a channel meeting's create sent none before), Graph's create into another calendar as transactionId. After "may already have been scheduled" the next Save gets a new one. On purpose not as Teams 26334, which makes a new clientOptimisticEventId on every Save.
- ErrorDuplicateTransactionId (by its code, whatever its status) means made already. A work account's own meeting is read back by its transactionId over both tries' times; only what changed since the first Save is sent (an update for title, times, people, place, body and repeat; a patch for categories, reminder and Private, compared with the meeting as read back); nothing changed, nothing sent; then the form closes and shows the meeting. A series is changed through its master. Not read back (a personal account, a channel meeting, not found, a failed read), the Teams switch changed or a virtual appointment's guests changed: the form stays open and says the meeting may already have been scheduled. Read back but the update or patch failed: "This meeting was scheduled, but your latest changes weren't saved." with the same id.
- With the form's id, a create whose outcome is open (a timeout, a cut connection, a 408, 502 or 504) shows Teams' "We could not schedule this meeting. Please try again.", as a refusal does.

Ticks, each with its tests on main:
- #1: calendar_transaction_tests every_save_of_a_form_sends_its_transaction_id (own, online or not, and channel); tst_meeting_form_transaction_id test_every_save_of_a_form_sends_the_same_id, test_each_new_form_has_its_own, test_after_may_exist_the_next_save_is_a_new_create.
- #2: a_meeting_made_already_with_the_same_content_is_made_with_no_update, a_meeting_made_already_by_an_older_version_of_the_form_is_updated, a_body_as_the_first_try_sent_it_is_no_change, a_meeting_made_already_that_cant_be_read_back_may_exist (not found, a channel meeting), a_personal_accounts_meeting_made_already_may_exist, categories_reminder_and_private_changed_since_the_first_try_are_patched (and the switch changed: may exist), a_series_made_already_is_changed_as_one, a_virtual_appointments_guest_changed_since_may_exist, a_change_that_fails_after_the_read_back_says_so_and_the_next_save_sends_it.
- #3: graphs_create_in_another_calendar_sends_it_as_transaction_id, another_calendars_event_made_already_is_read_back_there.
- #4: desktop calendar_open_outcome_net_tests a_new_meetings_create_said_again_after_a_gateway_is_made_once (the same form twice, the second answered ErrorDuplicateTransactionId: one meeting, Teams' words) and a_meeting_that_may_exist_says_so_and_the_next_save_makes_it; backend_calendar_logic only_a_create_with_its_forms_transaction_id_is_retry_safe.
Runs: #1080's CI green at 97c579a47; coverage run 52037201689 passed; on a cloud test machine at 97c579a47 the tests as CI runs them and all 168 QML test files, green. 22 red drills written down before they ran (13 at the first push, 4 and 5 after Codex's two rounds), each failing its test; one (T7) missed one prediction and tripped a test it didn't predict, as #1080's text says.

Built so far (#1282): a new meeting's create with no clear answer (2026-12-28) says "This meeting may already have been scheduled. Check your calendar before you try again." and the form stays open with everything typed: your own calendar, a channel meeting and another of your calendars. What fails before the create was sent, and the service's own no, keep Teams' words. Tests: a_new_meetings_create_with_no_clear_answer_says_it_may_exist, a_new_meeting_that_was_not_made_can_be_tried_again, only_a_definite_no_to_the_create_made_nothing_for_sure, a_timeout_after_sending_keeps_todays_words; nine changes put into the fix on purpose each turned the tests red that were named before, but for one test the run's filter left out. Open: #2 and #4, as the middle tier never refuses a repeat; what Graph answers one isn't read yet.

Still open, for the live check s1213j (booked 2026-12-27 11:05 UTC): a Teams meeting made already whose body OST changes through the made-before path (a second Save of the same form, Outlook's UpdateCalendarEvent) must keep Teams' join block, read at the organizer and at the guest, with Teams' own edit of the same kind of meeting as the comparison. The task stays In Progress until that has run.
Known open cell (named in #1080's text): an update with no clear answer, then the first values put back: body and repeat aren't sent though the meeting may have the failed Save's. The next calendar PR closes it.

The known open cell is closed by #1116 (on main as 229a2dd2a, 2026-12-27): an update with no clear answer is marked so, and the next Save sends body and repeat when they differ from any the meeting may have, so A, then B maybe taken, then A again sends A (calendar_transaction_tests an_update_with_no_clear_answer_may_be_taken_and_a_body_put_back_is_sent; tst_meeting_form_transaction_id test_an_update_maybe_taken_is_compared_with_too). #1116 also reads a meeting a recovery found again by its id, not by time (a_meeting_found_once_is_read_again_by_its_id_not_by_time).

Read live (2026-12-28, Test 5's own calendar and Test 3 as a guest; every event deleted after, read back as gone):
- s1213j: the second Save of the same form (same TransactionId, another body, about 65 s later) through the middle tier was a plain success and made a second meeting, with its own join link; the guest got both invitations.
- s1213k: six creates by OST, two with each TransactionId (the same body; another body; no Teams meeting): six events, no error. Graph reads no transactionId on any of them, right after, 12 s later or after a PATCH. A $filter on transactionId is refused (400 ErrorInvalidProperty: "The property 'transactionId' does not support filtering."). An event is not always in the calendar's read 2 s after it was made. Graph's own create (201) keeps its transactionId, in the calendarView right after. NOT READ: what Graph answers a repeat (the runner chained the repeats to the refused filter: 424, never tried); it goes into slot s1021.
- So the middle tier neither keeps the TransactionId nor refuses a repeat. OST sends it where Teams 26334 sends its own (calendarEvent.TransactionId; checked again in the bundle), so Teams' id does no more. #2 and #4 are unticked: ErrorDuplicateTransactionId is taken as made as built, but the middle tier never gave it, and "Please try again" was a promise nothing kept. No release has it (v0.6.10 to v0.6.13 have no renewTransactionId).
- s1213j, Teams' part: after Teams' own edit of a Teams meeting the join text and both links are still in the body at both accounts (KEPT by text and both links); only the div class me-email-text is gone, by which the runner looked, so its LOST was the runner's mistake.

Changed for it: a create with no clear answer is marked (CreateMaybeMade) and says the meeting may exist (#5, the coordinator's decision). The code that takes ErrorDuplicateTransactionId as made stays for Graph's create.

Graph's own create sent again with one transactionId, measured in slot s1021 (2026-12-31 17:01-17:02 UTC, OST Test 5's own calendar, four creates of one event, both events deleted): the same body again: HTTP 201 with the same event, no second one; another body: HTTP 400 ErrorDuplicateTransactionId ("The TransactionId specified in the request has already been used to create a different event."), still one event; the event deleted and the same create again: HTTP 201, a new event. So a repeat can't make a second meeting on Graph's path, and OST, which goes by the error's code and not by its status, takes that 400 as made.
<!-- SECTION:NOTES:END -->
