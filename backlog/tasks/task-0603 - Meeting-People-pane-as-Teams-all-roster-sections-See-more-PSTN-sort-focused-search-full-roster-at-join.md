---
id: TASK-0603
title: >-
  Meeting People pane as Teams: all roster sections, See more, PSTN sort,
  focused search, full roster at join
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-09T02:57:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (spec §6 L589-639): sections in order Waiting in lobby, Presenters ("In this meeting" / "Currently in this call"), Attendees, Interpreters, Following, Others invited (with RSVP status), People added to the chat, Suggestions, View-only attendees, Agents; titles "{{title}} ({{n}})", empty ones hidden, at most 20 rows per root section then "See more" (a drill-in with back "Return to main Participants panel"). Sort: raised hands by rank, you, PSTN, then name (localeCompare). The search box (`roster-participants-search-input`) takes focus when the pane opens. People already in the meeting show their roles, mute state and hands from the first list.
Gap items: docs/parity/gaps-calls-meetings.md §8 (Section structure, Sort order, Search box, Close/drill-in aria, Roster identity: 5 items).
Built so far: desktop/qml/PeoplePane.qml (lobby with Suspected threats, Presenters/Attendees/In this meeting, People added to the chat, search, Close participants pane, hand-rank sort TASK-0597); getAllParticipants keeps id/name/screening only (src/calling/outgoing.rs:628-658).

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The pane shows Teams' sections in Teams' order with counts, hiding empty ones; Others invited carries RSVP status
- [ ] #2 A section over 20 rows shows See more, which drills in with Teams' back button and aria
- [ ] #3 PSTN participants sort after you and before the rest
- [ ] #4 The search box has focus when the pane opens
- [ ] #5 Roles, mute and raised hands of people present before you joined show at once (checked live)
- [ ] #6 Checked side by side with Teams desktop in the test meeting; unit tests for the sort and sections
- [ ] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: Stop all spotlights has no confirmation (CallWindow.qml:645), and Lock the meeting isn't hidden while breakout rooms are open (CallWindow.qml:572); "More info" for a single waiting person (LobbyToast.qml:103-106)
<!-- AC:END -->
