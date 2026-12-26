---
id: TASK-0768
title: A meeting you schedule shows in the calendar at once, as Teams
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-12T10:45:00Z'
updated_date: '2026-12-25T19:38:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After a successful schedule, backend_calendar's calendar_action refreshes once, at once (refresh_calendar), only the stored calendar_range, with no retry; CalendarView reloads only the other calendars (loadExtraEvents). So a new meeting shows only when the server's calendar view already has it: in the meeting-extras agent's session (2026-12-12) one scheduled as ost-test2 (profile meetx2) never appeared in about 2 minutes, one as ost-test3 (meetx3) after about 10 s. Teams shows a new meeting at once. Put the event the create call returns (the middle tier's value, or Graph's event for another calendar) into the view at once, keep it until a read has it (then the read's copy wins), refresh the range on view again shortly after until it does, and refresh the visible range even when none is stored.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A meeting or event you schedule shows in the calendar as soon as the create call answers
- [x] #2 It stays through a refresh that doesn't have it yet and gives way to the server's copy once a read has it
- [x] #3 No range read right after the create (Teams 26334 reads only the new item): the calendar's live sync reads the ranges shown when the server says the calendar changed, and only if no read has the event 30 s on, one more read; the event waits at most a minute
- [x] #4 Unit tests: the created event read from the middle tier's and Graph's answers; the merge keeps a pending event and drops it once read
- [x] #5 Live: scheduling as ost-test2 shows the meeting at once, and it stays
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #3 reworded to what Teams 26334 does and the coordinator asked for (2026-12-13): show the made event from the create's answer, rely on live sync, one fallback read 30 s later; OST's requests after a schedule stay at or below Teams' (Teams reads only the new item after its create).
Built (task-0768-schedule-shows): show_created puts the made event (created_event: the middle tier's answer, or Graph's; a work event's id translated to its immutable one, /me/translateExchangeIds) in the calendar at once as a pending copy; windows_json merges the pending copies into every window; still_waiting keeps one until every view's read has it (matched by id, or iCal UID) or a minute passes; a cancel or a remove ends its wait (removes_event), other changes show on its copy (patch_pending). The fallback: 30 s after the create, one refresh only if an event still waits.
Tests (AC #4): backend_calendar_logic a_calendar_window_shows_a_made_event_until_its_read_has_it, a_made_event_waits_until_every_views_read_has_it, a_made_event_waits_a_minute_at_most_and_matches_by_id_without_a_uid, only_a_cancel_or_a_remove_ends_a_made_events_wait, a_change_to_a_made_event_shows_on_its_copy, a_change_to_a_made_event_ends_its_wait; calendar a_created_event_is_read_from_the_middle_tiers_answer_or_graphs; calendar_net_tests a_new_work_events_id_is_translated_to_its_immutable_id, a_new_event_keeps_its_answer_when_its_id_cant_be_translated.
Live (AC #1, #2, #5), cal14 (this branch's head b39b5374) in testpc2's WSL as ost-test2, 1600 x 852, 2026-12-14 11:22 UTC (03:22 PT): 'OST TEST 768 head' scheduled (schedule ok 11:22:25.55); its card opened at once from the calendar (capture f16_sched_head: Wed 12/16/2026 1:00-1:30 PM); no range read after the create: the next read was live sync's ('calendar changed elsewhere: reloading the ranges shown' 11:22:26.5), and its read had the event (events 18 -> 19), which then stayed. Deleted in the cleanup at 11:47.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A meeting or event you schedule shows in the calendar as soon as the create call answers (show_created: the middle tier's or Graph's answer, a work event's id made immutable), stays as a pending copy through reads that lack it and gives way to the server's copy once a read has it; no range read follows the create, live sync reads the shown ranges when the server says the calendar changed. Tests: backend_calendar_logic a_calendar_window_shows_a_made_event_until_its_read_has_it and its three neighbours. Live: cal14 on testpc2 as ost-test2, 2026-12-14 11:22 UTC (notes).
<!-- SECTION:FINAL_SUMMARY:END -->
