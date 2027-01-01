---
id: TASK-1227
title: >-
  Privacy: what the chat service gives an attendee for a hidden person's name,
  measured live; learned for the text if real names come
status: To Do
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T22:06:00Z'
updated_date: '2026-12-27T17:27:00Z'
labels:
  - privacy
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A meeting that hides attendees' identities is masked in OST by its roster: whoever the roster hides gets the shown name beside their identity, and every name the roster, a participant list or an update gave them (#803: names_by_id, the pre-join's names, note_call_names) is taken out of the text. The chat side is not a source of names: the meeting chat's members (memberNames, the members' answer), the message list's and pushes' sender names (imdisplayname) and a recap's speakers are shown to an attendee only where the roster shows that name, and a name beside a hidden identity is replaced by the shown one, but a name only the chat service gives for a hidden person is never learned, so another person's message saying it would stay readable. Whether the service gives an attendee real names there at all is a question to Teams, not to OST's code (also #803's open part of its #1, whether the service masks it itself). Wanted before the next feature release.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Measured live, with the date and Teams' version: what the chat's members, the message list and the pushes give an attendee for a hidden person's name, in the meeting and in its chat afterwards
- [ ] #2 If real names come: identity_mask learns them for the meeting's masking (the call's or the kept one) through note_name, as a participant list's names are (learn_chat_names), and the views are masked again when one is new; a test and a red drill each way (learned, and published)
- [ ] #3 If none come: the reading recorded here, and a test that keeps OST from showing a name the roster hides in each of those places
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Needs a meeting with hidden attendee names (Teams Premium trial, ends 2027-01-12). Runner proposal (organizer test1, attendees test3 and test5, OST as attendee; what it reads, which policy or meeting option it sets and its put-back) to the coordinator by 2026-12-27 20:00 UTC.

Measured live 2026-12-27 17:25 UTC, OST as ost-test1 (a Teams Premium trial account) on a scheduled test meeting of its own: the meeting options service lists 41 options, none for hiding attendees' names (the only name like it is AllowAnonymousUsersToJoinMeeting). So ost-test1 still can't make such a meeting from its options, as in TASK-0642's checks to 2026-12-21 (a webinar draft, the new Events flow and the meeting policy among them; not tried again today). Nothing was set. Graph beta's onlineMeeting property for it (anonymizeIdentityForRoles) wasn't tried: the test sign-in has no OnlineMeetings scope, and a new scope asks for consent. The test meeting was deleted and read back as gone.

Blocked until the service lists the option. Checked again every Sunday by the coverage agent, the same read on a new test meeting: next 2027-01-03, last 2027-01-10 (the trial ends 2027-01-12). When it is listed: the live measurement in this task's criteria.

What OST does today for a hidden-name meeting somebody else made (another organization's, say), read from main aa1caf8cd:
- From the pre-join on: the meeting's own word (meetingCapability.maskIdentitiesForRole) masks its people, its chat, its recap and every other view that names people, for an attendee; kept over a restart. A meeting without that word isn't masked.
- Its chat opened before any pre-join: shown as the chat service gives it. Teams' code does the same (TASK-0901).
- OST's Meeting options has no row for the setting, listed or not: an organizer can't turn it on in OST.
Tests: a_hidden_name_meetings_chat_is_masked_before_joining, a_preheat_whose_capability_comes_in_the_second_update_masks_its_chat, the_meeting_chat_keeps_its_masking_after_the_call, names_the_roster_never_gave_are_masked_by_their_identity (desktop/src/backend_identity_mask_tests.rs), meeting_capability's in src/calling/meeting_options.rs, and the walk over every view, --masked-meeting-test, in CI. Their answers are written by hand after Teams' code: no account of ours has been in such a meeting, so none is recorded.
<!-- SECTION:NOTES:END -->
