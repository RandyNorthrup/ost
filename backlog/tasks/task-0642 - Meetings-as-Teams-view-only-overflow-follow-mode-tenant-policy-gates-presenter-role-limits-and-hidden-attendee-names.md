---
id: TASK-0642
title: >-
  Meetings as Teams: view-only overflow, follow mode, tenant policy gates,
  presenter role limits and hidden attendee names
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-09T01:06:00Z'
updated_date: '2026-12-11T22:44:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams: a meeting over capacity admits extra attendees view-only (streamed); follow mode (Following section, Unfollow) for town hall/webinar; the client honours tenant meeting/calling policies (AllowIPVideo, ScreenSharingMode, allowTeamworkReactions, etc.) by hiding or disabling controls (docs/parity/calls.md §27, meetings.md §18, §26, §32; spec call-and-meeting-window.md §1.4).
Gap items: docs/parity/gaps-calls-meetings.md §22 (2 items: webinar/town hall extras, policy gates); §8 (2 items: role limits; hidden attendee names and compliance-recording notice).
Built so far: webinars and town halls (TASK-0184, TASK-0217, TASK-0227), meeting reactions option (src/calling/ubar.rs:865), calling policy reads (src/api/preferences.rs; TASK-0354), recording consent (TASK-0513), E2EE policy (TASK-0146).

Also (docs/parity/meetings.md §8-9; spec §6 L627): LimitPresenterRolePermissions restricts what presenters can do; maskIdentitiesForRole hides attendee names from attendees; a compliance-recording bot shows its notice. Built: co-organizer role and role changes (desktop/qml/CallWindow.qml:558, src/calling/outgoing.rs:839).

Priority from the gap list: P3. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Joining a full meeting gives Teams' view-only experience
- [ ] #2 Follow mode and Unfollow work as Teams
- [ ] #3 Camera, Share and Reactions are hidden or disabled with Teams' reasons when the tenant policy disallows them
- [ ] #4 Presenters' controls follow LimitPresenterRolePermissions as in Teams
- [ ] #5 With hidden attendee names on, an attendee sees names masked as Teams shows them
- [ ] #6 A compliance-recording bot in the call shows Teams' notice
- [ ] #7 Tests cover the policy reads; live comparison with Teams desktop where a test policy can be set
<!-- AC:END -->
