---
id: TASK-1272
title: Enter could choose another person than the marked one when the list changed
status: To Do
assignee:
  - '@meetx-agent'
created_date: '2026-12-27T04:19:00Z'
labels:
  - bug
  - qml
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In many of OST's lists Up and Down move a mark kept as a row number, and Enter acts on whatever is in that row when it is pressed. When the rows change by themselves in between (a search answer that comes after the typing stopped, a second answer for the same text, people joining or leaving a call, apps or people loaded late), the row number stays and Enter acts on somebody else than the one marked and announced. Found by a scan of main 619f626e5 (2026-12-27, meetx) after TASK-0857's keyboard rounds met it in their pickers.
Where Enter acts outside the app at once: the call's People pane invites (rings) the marked person into the live call (PeoplePane.qml); the search box's /call places a call to the marked person (TitleBar.qml pickSlashPerson); the voicemail, forwarding, call group, delegate and interpreter pickers in Settings save the marked person at once (VoicemailTransferPicker.qml, fixed in TASK-0857's round d, not on main yet); the search box's / commands set your status (the list grows when the apps load).
Elsewhere Enter adds a chip, inserts a mention or opens a chat: the search box's suggestions and go-to, New chat's To line, the message box's @mention popup, the meeting options' people picker, a channel's meetings organizer filter, the status note's @mention. (PeopleTagPicker and SharePeoplePicker: TASK-0857 round d; PersonalEventPage: round a; PeopleView's Add contact: round g.)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A shared helper keeps a list's mark by its item's key, not its row, with a Node test; every list named in the description that is not in a running keyboard round uses it
- [ ] #2 A new answer that keeps the marked item keeps the mark on it, wherever it now stands; Enter acts on that item; one test per list, with a red drill each
- [ ] #3 A new answer without the marked item: Enter acts on nobody else, it marks and announces the first, as TASK-0857 round a's attendees do; a second Enter acts; tested
- [ ] #4 Where Enter acts outside the app at once (the call's invite, /call, the status commands, and the Settings pickers once round d is on main) the test sends a new answer between the arrow and Enter and shows the marked one is the one invited, called, set or saved
<!-- AC:END -->
