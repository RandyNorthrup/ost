---
id: TASK-0936
title: >-
  Add an agenda on an invitation's page beside Activity, as Teams 26334 draws it
  and what it does there
status: In Progress
assignee: []
created_date: '2026-12-21T05:48:00Z'
updated_date: '2026-12-22T00:14:00Z'
labels:
  - desktop
  - parity
  - calendar
dependencies:
  - TASK-0913
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 shows an Add an agenda row under the description on an invitation's page beside Activity, for an attendee too (cal41, Teams 26334.1703.5459.7547 on testpc2, ost-test2 invited by ost-test3, 2026-12-21). OST's form has the row only on pages it can edit (MeetingForm's agendaBox, hidden when read-only), so an invitation's page has none.

Teams (cal41_<theme>_folded.json in the calendar agent's audit folder, a page from x 488): a 32 px icon box at x+32 (#424242 / #D6D6D6 / white) and a button from x+74, 605.5 x 44, radius 4, #F5F5F5 / #3D3D3D / High contrast #1AEBFF with a 1 px white edge; Add an agenda 14/400 #242424 / white / white, 13 in. It sits about 31 under the description.

What pressing it does for an attendee isn't known yet: an attendee can't change the organizer's body, so it may open the meeting's notes or ask the organizer. Check it in Teams first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What pressing Add an agenda does on an invitation's page in Teams 26334 for an attendee is recorded here: the collab object and Loop requests it makes and what the page shows afterwards (checked in Teams with test accounts)
- [ ] #2 Pressing Add an agenda (Add meeting notes once the meeting has started) on an invitation's page beside Activity makes or attaches the meeting's Loop notes from the meeting blueprint as Teams does (reserve the collab object, make the Loop page, commit its link as Teams' calendar details page does) through src/api/meeting_notes.rs, with tests for the requests
- [ ] #3 Once a meeting has notes, its invitation's page shows them inline as Teams 26334 does instead of the button
- [ ] #4 Compared side by side with Teams 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334's fluid-calendar-meeting-notes bundle (hashed-assets of 26334.1703.5459.7547): the button is the meeting notes toggle (data-tid fluid-toggle-button). It reads Add an agenda (calendar:k9zaqoes6), or Add meeting notes (calendar:kakrraw3h) once the meeting's start time has passed, under ECS calendar enableParticipantAddNotesFromCalendar. It can be pressed while the meeting has no notes (isCompose is useRef(!url ...)), by an attendee too; otherwise only the organizer. Pressing reserves the meeting's collab object, makes the Loop meeting notes from the meeting blueprint (Agenda, Meeting notes, Follow-up tasks), commits their link to the collab object (hostClient TeamsCalendarDetailsPage) and shows them on the page. Its icon is Fluent's notepad_20_regular. cal43 (Teams in Light, 2026-12-21, an invitation of test2's from test3): the button has no aria-disabled and isn't disabled (cursor default), #F5F5F5 / #242424, 605 x 44 at x+74. Teams' Activity has no item for an invitation to a meeting that has already started, so the Add meeting notes page wasn't reached there. OST's row (this branch, three themes in cal43) sits as Teams' and switches its label once the meeting has started; pressing it is still to be built, after one look at what Teams shows once pressed.

cal44 (2026-12-21 16:22-16:34 UTC, testpc2; Teams 26334.1703.5459.7547 in Light, and OST's harness build of 9f0bae807, sha256 4ab2d700b8a6): Teams, as the invitee test2, pressed Add an agenda. It read the meeting's collab object (readcollabobject V2: no resources) and reserved it (reserveresource: type "notes", meetingUrl the meeting's scheduler link https://api.scheduler.teams.microsoft.com/teams/<tid>/<organizer oid>/<thread, ':' as '_'>/0, threadId, organizer, user, organizerUpn): isLeader, pending. It made the Loop page in test2's OneDrive Meetings folder, named after the meeting (<subject>.loop), and committed it (commitresource: type "notes", resourceUri the page's link with its nav, metadata {linkScope "organization", hostClient "TeamsCalendarDetailsPage"}). The button then gave way to the notes as a Loop component card under the description, from the button's place (74 in, 605 wide): a header with the Loop mark, the page's title and its actions, then the page (Agenda: Topic, @name, time allotted); the notepad icon stays at its left. OST (this branch) did the same: reserved as leader, made the page, committed it (logged committed); reopened, the page read its notes back and the button was gone. OST's pictures of its notes area came out blank in both runs, so how OST shows them is still to be checked. Teams' Activity had no item for the meeting already under way, and the calendar route didn't reach it either. Cleanup: both pages deleted (OST's test cleanup, then a Graph read-back: left=0), the meetings off both calendars (left=0); the collab object keeps its notes records (no API removes them).
<!-- SECTION:NOTES:END -->
