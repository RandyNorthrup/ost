---
id: TASK-0841
title: >-
  Calendar harness runs invite OST test accounts only: refuse and log anything
  else
status: To Do
assignee: []
created_date: '2026-12-15T18:23:00Z'
updated_date: '2026-12-15T20:38:00Z'
labels:
  - calendar
  - harness
  - safety
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On 2026-12-15 test1's meeting chat "OST calendar test: created from OST" (the --calendar-test meeting of 2026-11-05) was found to include Randy's real account. --calendar-test never invited anyone (its attendee list has always been empty; test1's events have no attendees and Sent Items no invitation): the real account became a chat member at 2026-11-05 21:41:57 UTC by joining the meeting while meeting join was being built (b17fff008, 21:55 UTC). Nothing stops a harness run from inviting a real person, though: --cal-attendee takes any address, and the calendar actions that send (schedule, update, forward, cancel, propose) and createEvent send to whoever their arguments name. In harness runs only (a test-harness build started with a harness flag), they should refuse any address that isn't an OST test account (ost-*@scnetsolutions.com) and log the refusal; a normal build, and a harness build without harness flags, must keep inviting anyone.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 --cal-attendee can only invite an OST test account (the backend refuses anyone else in a harness run and logs it) and --calendar-test invites no one
- [ ] #2 In a harness run, the calendar actions that send to people (schedule, update, forward, cancel, propose) and createEvent refuse an argument naming a non-test address, with a warning in the log and the action's error
- [ ] #3 The check is off in a normal build and in a harness build started without harness flags: a test proves a normal build doesn't refuse
- [ ] #4 Unit tests cover test and non-test addresses, nested attendee shapes and thread ids that look like addresses
- [ ] #5 One choke point decides: every calendar change (Outlook's service.svc and OWS, Teams' middle tier, Graph's calendar writes) gathers everyone it reaches (its body, the target event's organizer and attendees, or the team's members) and is refused unless all are OST test accounts; people who can't be read refuse; an unknown change naming anyone is refused (tested)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-15 (after four Codex rounds of per-action holes, the coordinator's design): one choke point, src/api/harness_guard.rs. In a harness run (the desktop sets it at start: a test-harness build with a harness flag, ordinary options aside) every calendar request that changes something passes check(): Outlook service.svc (non-Get/Find actions), OWS and Teams' middle tier through GuardedSend::send_guarded (calendar.rs, event_form.rs, channel_meetings.rs have no reqwest send left: a test says so), Graph's writes through TeamsClient's write methods (send_timed_guarded). It gathers the body's people, the target event's organizer and attendees (Graph id, Outlook ItemId, middle-tier iCalUId or objectId) or the team's members (group id or smtp: mailbox), refuses unless all are OST test accounts (OST_HARNESS_ACCOUNTS for personal ones), and refuses when they can't be read. The per-action checks are gone: they only build requests now.
<!-- SECTION:NOTES:END -->
