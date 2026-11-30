---
id: TASK-0394
title: >-
  Personal accounts: invitee's event page and the Reshare older file banner, as
  Teams
status: In Progress
assignee:
  - '@tperT'
created_date: '2026-11-29T23:16:00Z'
updated_date: '2026-11-29T23:38:00Z'
labels:
  - personal-accounts
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups from TASK-0387 (PR #97): only the organizer's personal event page was captured and built (neither test invite reached Personal 2's calendar); the compose box's 'Reshare older file instead' banner for a duplicate file name isn't built, because OST uploads at Send.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An invitee's view of a personal meeting's event page matches Teams for personal use (captured with an invite that reaches the other test account)
- [ ] #2 Attaching a file whose name already exists in the chat offers Teams' 'Reshare older file instead' banner
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find why PR #97's invites never showed in Personal 2's Teams calendar (email vs MRI invite; Teams free calendar = Outlook.com calendar via the middle tier calendarView).
2. Get an invite to land on a weekday (P1 organizer, P2 invitee by email and by MRI), capture Teams for personal use's invitee card and page on teams.live.com (P2 headless Chrome on linuxlt), and build it in PersonalEventPage/CalendarView.
3. Capture the compose box's Reshare older file instead banner on teams.live.com (P2), build it: name check at pick (Graph), banner + hover card, Reshare sends the older file (createLink on its SharePoint id, Teams' reference record).
4. Unit tests, harness (--personal-reshare-test, invitee page via --personal-event-test), live checks on linuxlt, cleanup, PR.
<!-- SECTION:PLAN:END -->
