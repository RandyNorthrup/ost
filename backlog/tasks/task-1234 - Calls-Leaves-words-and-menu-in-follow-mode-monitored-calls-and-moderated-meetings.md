---
id: TASK-1234
title: >-
  Calls: Leave's words and menu in follow mode, monitored calls and moderated
  meetings
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T00:20:00Z'
labels:
  - calls
  - meetings
  - parity
dependencies:
  - TASK-0619
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split off from TASK-0619 (its #6 and #8; the coordinator, 2026-12-27). Three of Teams' cases can't be produced in our test tenant, so OST has nothing to be compared with there:
- Meeting follow mode: Leave reads "Unfollow" while you follow a meeting. Teams has it behind enableMeetingFollowMode, which the tenant's settings don't carry.
- A monitored call: Leave reads "End monitoring" while the supervisor of a call queue monitors, whispers or barges in. It needs a call queue with supervisors and Teams Phone.
- A moderated meeting: a moderator gets Leave's menu with End meeting, as its organizer does. OST knows no moderator yet.

Needs a tenant that can produce them; don't start #1 to #3 before there is one. #4 needs no special tenant.

Built in TASK-0619: the announcements "Leaving..." and "You have left the call", Restart event, Leave and End meeting for the organizer only, "Leave on all my devices" (alone in a 1:1 call's menu), and the open-panel bar (desktop/qml/CallWindow.qml).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While you follow a meeting, Leave reads "Unfollow" and does what it does in Teams, compared with Teams desktop
- [ ] #2 While you monitor a call, Leave reads "End monitoring" and does what it does in Teams, compared with Teams desktop
- [ ] #3 In a moderated meeting, a moderator gets Leave and End meeting in Leave's menu and other participants don't, compared with Teams desktop
- [ ] #4 A test or a reading for each of the two things TASK-0619 built without one: leaving announces "Leaving..." and then "You have left the call" to screen readers; the arrow beside Leave in a 1:1 call opens a menu with only "Leave on all my devices", and is there only when you are in the call on more than one device
<!-- AC:END -->
