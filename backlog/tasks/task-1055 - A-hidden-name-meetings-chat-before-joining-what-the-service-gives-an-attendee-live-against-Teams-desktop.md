---
id: TASK-1055
title: >-
  A hidden-name meeting's chat before joining: what the service gives an
  attendee, live against Teams desktop
status: To Do
assignee:
  - '@coverage-agent'
created_date: '2026-12-24T03:44:00Z'
updated_date: '2026-12-27T17:27:00Z'
labels:
  - parity
  - desktop
  - meetings
  - privacy
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split off TASK-0901 AC #1 (2026-12-24, coordinator's decision). In a hidden-name meeting, an attendee may open the meeting's chat before joining. Record live what the chat service then gives that attendee (members, messages, typing), against the current Teams desktop build. Teams' bundles (Teams 26304 desktop and Teams web) do no client-side masking there: Teams learns a meeting hides names only from the call (isMeetingAnonymized reads meetingDetails.meetingCapability.maskIdentitiesForRole).
BLOCKED: "Hide attendee names" isn't offered to ost-test3 in the test tenant. That was checked 2026-12-20 on a plain meeting's options, a classic webinar draft and the new Events flow, with a Teams Premium trial seat and AttendeeIdentityMasking=Enabled applied and read back. Microsoft Learn lists it as an events feature included with Business Basic, Standard and Premium, so this waits on Microsoft's rollout to the tenant. Once the option shows, a meeting with it on, an attendee test account and the organizer are enough.
What the measurement decides: whether OST's own masking of such a chat (from the pre-join on, TASK-0901) is needed, or the service already masks it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Live, on the current Teams desktop build: what the chat service gives an attendee in a hidden-name meeting's chat before joining (members, messages, typing) is recorded against Teams desktop
- [ ] #2 If the service gives an attendee real names there before joining: what Teams desktop shows in that chat is recorded next to it, and OST shows no more than Teams does (a follow-up if it does)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Carries TASK-0901's open half (2026-12-24, coordinator): TASK-0901 masks such a chat from the pre-join on, because Teams learns a meeting hides names only from the call. A chat opened before any pre-join has no source for it in Teams or OST. If the service then gives an attendee real names, compare what Teams shows; OST must not show more than Teams does.

Measured live 2026-12-27 17:25 UTC, OST as ost-test1 (a Teams Premium trial account) on a scheduled test meeting of its own: the meeting options service lists 41 options, none for hiding attendees' names (the only name like it is AllowAnonymousUsersToJoinMeeting). So ost-test1 still can't make such a meeting from its options, as in TASK-0642's checks to 2026-12-21 (a webinar draft, the new Events flow and the meeting policy among them; not tried again today). Nothing was set. Graph beta's onlineMeeting property for it (anonymizeIdentityForRoles) wasn't tried: the test sign-in has no OnlineMeetings scope, and a new scope asks for consent. The test meeting was deleted and read back as gone.

Blocked until the service lists the option. Checked again every Sunday by the coverage agent, the same read on a new test meeting: next 2027-01-03, last 2027-01-10 (the trial ends 2027-01-12). When it is listed: the live measurement in this task's criteria.

What OST does today for a hidden-name meeting somebody else made (another organization's, say), read from main aa1caf8cd:
- From the pre-join on: the meeting's own word (meetingCapability.maskIdentitiesForRole) masks its people, its chat, its recap and every other view that names people, for an attendee; kept over a restart. A meeting without that word isn't masked.
- Its chat opened before any pre-join: shown as the chat service gives it. Teams' code does the same (TASK-0901).
- OST's Meeting options has no row for the setting, listed or not: an organizer can't turn it on in OST.
Tests: a_hidden_name_meetings_chat_is_masked_before_joining, a_preheat_whose_capability_comes_in_the_second_update_masks_its_chat, the_meeting_chat_keeps_its_masking_after_the_call, names_the_roster_never_gave_are_masked_by_their_identity (desktop/src/backend_identity_mask_tests.rs), meeting_capability's in src/calling/meeting_options.rs, and the walk over every view, --masked-meeting-test, in CI. Their answers are written by hand after Teams' code: no account of ours has been in such a meeting, so none is recorded.
<!-- SECTION:NOTES:END -->
