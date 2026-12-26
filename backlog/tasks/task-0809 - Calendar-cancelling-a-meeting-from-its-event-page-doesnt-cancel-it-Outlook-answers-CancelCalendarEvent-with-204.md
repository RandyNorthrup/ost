---
id: TASK-0809
title: >-
  Calendar: cancelling a meeting from its event page doesn't cancel it (Outlook
  answers CancelCalendarEvent with 204)
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-14T06:56:00Z'
updated_date: '2026-12-25T19:38:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during #425's AC #6 runs, 2026-12-14, as ost-test4 on testpc2 (the chokepoint build of #425, Ubuntu 26.04 WSL).

The flow: the harness ran `--cal-test --cal-cancel=OST~calendar~test:~created~from~OST` on a Teams meeting that OST had just created.

What happened:
- OST logged `calendar action failed: CancelCalendarEvent: Outlook gave no answer (204)` and showed it as an error.
- The meeting was still in the calendar afterwards, not cancelled: a later listing found both test meetings of the night.
- They were then removed with Delete (api::calendar::delete_event), which worked.

In the same session, GetCalendarEvent (the event page's outlookEvent action) also got 204 with no body, for the meeting just created.

So it's not a success misreported: Outlook answers 204 and nothing is cancelled. The request is probably not the one Outlook's own cancel sends (wrong id form or missing fields). Compare it with Outlook on the web's CancelCalendarEvent request for the same meeting.

Also: check every Outlook/Graph call OST treats as failed on 202/204. Some are success with no body (Graph event cancel answers 202 Accepted), and others mean "nothing" (204 on a read).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cancelling a meeting you organize from its event page cancels it (attendees get the cancellation), verified live
- [x] #2 A 204/202 from Outlook or Graph is treated as success or failure as that endpoint defines it, with tests for each call that can return one
- [x] #3 GetCalendarEvent's 204 for a just-created meeting is handled (retried or explained), not shown as an error
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Cause, found 2026-12-14 07:30-07:42 UTC (Sun 23:30-23:42 PT) on OST Test 6 (testpc2, cal14 = #490's head, debug logs): a mailbox never opened in Outlook on the web answers EVERY Outlook service action with an empty 204, not only GetCalendarEvent and CancelCalendarEvent (GetCalendarFoldersV2, GetUserUnifiedGroups, GetOwaUserConfiguration, GetCalendarView too), and Graph's /me/mailboxSettings/timeZone answers with no body. OST Test 2's mailbox (opened through Teams' hosted calendar for weeks) always worked, so it's the account, not how the meeting was made (test4's meetings came from Graph, test6's from Teams' middle tier). After Teams on the web's Calendar opened once as test6 (Outlook's hosted calendar booting), the same OST build read the event (GetCalendarEvent 200) and cancelled it from its page (CancelCalendarEvent 200 NoError, CALTEST cancelled true).
What Teams does (owa.hostedcalendar.e26feb6a.js, Teams' hosted calendar; its requests captured as test6, no authorization/cookies kept): before any action it boots with POST owa/startupdata.ashx?app=Calendar&n=0 (action StartupData). On the language/time-zone errors (OwaInvalidTimezoneException, OwaInvalidOperationException, OwaInvalidUserLanguageException: its 'langtz') it posts owa/lang.owa?app=Calendar (form: localeName=navigator.language, tzid=Intl's zone, saveLanguageAndTimezone=1; X-OWA-CANARY_cookie_is_null_or_empty without Outlook's cookie) and asks StartupData again with bO=1 (then reloads with hostedCalendarLangtzRetry=1). StartupData is asked again on 0/204/404/408/449/507/5xx, up to 3 times.
Fix (task-0809-outlook-204): OST makes the same start-up once a run before its first Outlook request (owa_action, ows, the Outlook REST post): StartupData, and on 'langtz' the lang.owa post with the app's language and the system's IANA zone, then StartupData again. A failed start-up is logged and the requests go ahead. An empty 204 from an Outlook action stays 'no answer' (a failure); Graph's writes already take 202/204 as success (event respond verbs 202, delete 204, patch). Tests: the start-up's answer rules, the language post body, and the whole sequence against the test server.

Live proof on a fresh mailbox, OST Test 5 (testpc2 WSL, profile calagent5), 2026-12-14 08:10-08:16 UTC (Mon 00:10-00:16 PT):
- Precondition (cal14, no start-up, 08:11-08:12): every Outlook action answered an empty 204 (GetCalendarView x3, GetCalendarFoldersV2, GetUserUnifiedGroups, GetOwaUserConfiguration: 204=6, 200=0). Nothing had opened Outlook on the web for test5.
- #597's first run on it (cal24, 08:13:38): the start-up's StartupData answered 204 with X-OWA-Error OwaInvalidUserLanguageException (its 'langtz'); the language/time-zone post (lang.owa) answered 417; from then on every action answered 200: GetCalendarView, GetCalendarFoldersV2, GetUserUnifiedGroups, GetOwaUserConfiguration, the page's GetCalendarEvent (op=outlookEvent ok) and CancelCalendarEvent (200 NoError, op=cancel ok, CALTEST cancelled true). The test meeting ('OST TEST 809 t5', nobody invited) is gone.
- As Teams' page, the start-up now asks StartupData again (bO=1) after the language post however it answered (the build above logged the 417 as a failed start-up; d0f6b2fbb's follow-up asks again), with a test for it.
- Failure bounds (d0f6b2fbb): the requests wait for the start-up at most 15 s; at most 4 tries; a failed one is tried again only 5 minutes later; it runs on the first Outlook request, never at app start.
AC #2: Outlook's empty 204 for an action stays a failure ('no answer'); the start-up's own 204 is asked again; lang.owa as the page; Graph's 202 (respond verbs) and 204 (patch, delete) were already success, with tests (calendar_net_tests). AC #3: the event page's GetCalendarEvent no longer gets a 204 (the start-up first), shown live above; its failure stays quiet in the page (the Outlook-only fields left out). AC #1 left: a meeting with an attendee cancelled from its page (test2 inviting test3, 2026-12-14 11:20 UTC window).

AC #1 live, with an attendee (2026-12-14 11:23-11:26 UTC / 03:23-03:26 PT, testpc2's WSL, OST Test 2, #597's build cal24): 'OST TEST 809 cancel' made with OST Test 3 invited, then cancelled from its page: the start-up's one StartupData (200, Ready), GetCalendarEvent 200, CancelCalendarEvent 200 NoError, CALTEST cancelled true; the cleanup at 11:47 found 'Canceled: OST TEST 809 cancel' (cancelled) in OST Test 3's calendar, so the attendee got the cancellation, and deleted it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Cancelling a meeting from its event page cancels it: OST now makes the start-up Teams' hosted calendar makes before its first Outlook request (StartupData, the language/time-zone post, StartupData again), so a fresh mailbox no longer answers every action with an empty 204. Outlook's empty 204 for an action stays a failure, Graph's 202/204 stay success, with tests (calendar_net_tests); the start-up waits 15 s at most, 4 tries, a failed one again after 5 minutes. Live: OST Test 5 fresh mailbox 2026-12-14 08:10-08:16 UTC, and a cancel with OST Test 3 invited 11:23-11:26 UTC (notes).
<!-- SECTION:FINAL_SUMMARY:END -->
