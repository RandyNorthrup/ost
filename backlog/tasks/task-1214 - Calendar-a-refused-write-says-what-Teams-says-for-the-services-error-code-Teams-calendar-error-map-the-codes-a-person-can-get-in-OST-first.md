---
id: TASK-1214
title: >-
  Calendar: a refused write says what Teams says for the service's error code
  (Teams' calendar error map), the codes a person can get in OST first
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-26T12:59:00Z'
updated_date: '2026-12-31T11:24:00Z'
labels:
  - calendar
  - reliability
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1174 shows Teams' sentence for the write that failed, and Teams' overload sentence for ApplicationThrottled. Teams 26334 (bundle, services-io-calendar) maps about 30 more error codes from the service's answer (errorCode) to their own sentences before it falls back to the action's: among them CalendarEventEndDateIsEarlierThanStartDate / ErrorCalendarEndDateIsEarlierThanStartDate ("Start time can't be after end time."), ErrorCalendarIsCancelledFor* ("This event has been canceled."), CalendarEventNotFound / ErrorItemNotFound ("This meeting is no longer available, or you don't have permission to view it."), ErrorQuotaExceeded / QuotaExceeded ("Due to limited storage, this meeting could not be updated. Contact your IT admin to resolve this.", titled "Limited storage"), ErrorCalendarIsOrganizerFor* ("This event is already in your calendar."), ErrorInvalidRecipients, ErrorNonExistentMailbox, ErrorTimeZone, ErrorOccurrenceCrossingBoundary, ErrorCalendarIsNotOrganizer, ErrorInSchedulingServiceOutdatedEvent ("This event has been changed. Refresh your calendar to get the latest."), InvalidExchangeId / InvalidICalUid, ErrorOccurrenceTimeSpanTooBig. ApplicationThrottled, ErrorQuotaExceeded and QuotaExceeded also get a modal title. First: which of them a person can really get through OST's writes (end before start, cancelled, not found, quota), from a live answer or the bundle.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The codes a person can get through OST's writes are listed with how each was found (a live answer or the code path), end before start, cancelled, not found and quota first
- [x] #2 Each listed code shows Teams' sentence for it by its calendar id, the action's sentence staying the fallback; ApplicationThrottled and the quota codes with Teams' title where Teams shows one
- [x] #3 A test per listed code with the answer's shape as the service sends it (the middle tier's errorCode, Graph's and Outlook's error.code)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1116, on main as 229a2dd2a, 2026-12-27):
- teams_error_words: every code of Teams 26334's calendar error map (services-io-calendar, module 894670; 37 codes) with Teams' en-us sentence by its calendar id; the action's sentence stays the fallback. teams_error_title: "Limited storage" for ErrorQuotaExceeded and QuotaExceeded, "System overload" for ApplicationThrottled, shown before the error in the status line.
- The code is read as each service sends it: the middle tier's errorCode, Graph's error.code, Outlook's ResponseCode (Outlook's own refusal is now an error that keeps its code).
- The status line is an AlertMessage named "title. text" and announces once per change.
- In the same PR: a Save whose update had no clear answer is compared with too (TASK-1213's open cell), and a meeting a recovery found is read again by its id.

#1 ticked: the codes a person can get through OST's writes, each found by the code path (no live answer was taken): not found (an event deleted since the calendar was read: Graph's read before an update, Outlook's update and cancel, the middle tier's update); cancelled (an answer to a meeting cancelled since: Outlook's RespondToCalendarEvent, the middle tier's answer for a personal account); quota (any write to a full mailbox); ApplicationThrottled. End before start can't come from OST's form (its End is never before its Start); its sentence is in the map.
#2 ticked, tests on main: backend_calendar_logic every_code_of_teams_calendar_error_map_says_teams_sentence and a_refusal_with_a_code_shows_no_code; calendar_error_words_net_tests a_full_mailbox_says_teams_quota_sentence_titled_limited_storage and an_overload_is_titled_and_an_unknown_code_keeps_the_actions_words; tst_status_banner_layout test_a_title_goes_before_the_text and test_the_line_is_read_out_as_an_alert; status_banner_anchors.test.mjs "the status line's title belongs to its own text".
Still open, #3: calendar_error_words_net_tests has a test per listed code in each service's shape (an_event_deleted_since_says_teams_not_found_sentence, an_answer_to_a_meeting_cancelled_since_says_teams_cancelled_sentence, a_full_mailbox_..., an_overload_...), but one shape is assumed, not seen: no refused RSVP answer from Outlook's RespondToCalendarEvent was captured, so the cancelled test's Outlook half gives it the class and code in the answer's Body, as owa_action reads a refused action. #3 stays open until such an answer is captured live (an answer to a meeting cancelled since, on a test account) and the test takes its shape.

#3, an answer to a cancelled meeting, live on 2026-12-31 (slot s1214c: OST Test 1 invites OST Test 3, OST as Test 3 reads the calendar, Test 1 cancels, then Accept and Tentative on what was read before). Both refused, the copy stayed unanswered:
- Teams' calendar service first: 400 ErrorInvalidRequest, "Your request can't be completed. You can't respond to ..." (OST's log cuts it there).
- Then Outlook's RespondToCalendarEvent: 200, its body an Error with ErrorInvalidRequest, "The request is invalid., Your request can't be completed. You can't respond to a meeting that's been canceled."
- OST said "Unable to accept '<subject>'. Close and try again." and "Unable to respond to '<subject>'. Close and try again."
So the codes in Teams' map (ErrorCalendarIsCancelledForAccept, ...ForTentative) didn't come: Microsoft sends the general ErrorInvalidRequest, and "This event has been canceled." isn't shown for it. What Teams itself shows then wasn't read. Decline wasn't tried.

Built on 2026-12-31: a refusal of an answer with the general ErrorInvalidRequest makes OST read the meeting once more; canceled says "This event has been canceled." and the calendar is read again, anything else (or a read that fails) keeps the action's words. Microsoft's own sentence isn't matched. A refusal with another code reads nothing more. On a personal account the middle tier is asked, not Graph.
#3: calendar_error_words_net_tests has the refusal as both services sent it on 2026-12-31 (a_general_refusal_of_an_answer_goes_by_the_meeting_itself: work and personal account, the meeting canceled, not canceled, unreadable), and another_refusal_of_an_answer_reads_nothing_more.
Checked in the cloud: 272 desktop and 264 engine tests around the calendar passed, both clippys clean. Five drills with their predictions written first, each red. Two predictions were not quite right: reading after every refusal also turned an_answer_the_service_may_have_taken_isnt_sent_again_through_outlook red (it counts the reads), and leaving out Outlook's code did not touch the overload test, whose refusal comes from Graph.
Not tried live: Decline, which takes the same path, and the new words themselves. What Teams shows in this case wasn't read. That the calendar is read again has no test of its own.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every refusal a person can get from a calendar write says Teams' sentence for its code, with Teams' title where Teams has one (#1116). An answer to a meeting canceled in the meantime, which Microsoft refuses with a general code only, is now told by the meeting itself: "This event has been canceled.", and the calendar is read again.
<!-- SECTION:FINAL_SUMMARY:END -->
