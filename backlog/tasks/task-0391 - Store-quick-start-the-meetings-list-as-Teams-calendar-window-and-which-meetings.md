---
id: TASK-0391
title: >-
  Store quick start: the meetings list as Teams (calendar window and which
  meetings)
status: To Do
assignee: []
created_date: '2026-11-29T20:25:00Z'
labels:
  - teams
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0388 (Teams web as ost-test1 vs OST on linuxlt, Power BI and Polly, 2026-11-29). With no search, Teams' meetings View more lists 11: Weekly team sync, Weekly docs review, Design review, Release prep, Design review, Customer demo prep, 1:1 with OST Test 2, Release go/no-go, Team offsite, Server migration, Roadmap planning. OST lists 12 and more past it: no "Team offsite", but "Release readiness review", "OST TEST 240 recap meeting" and two "OST calendar test: created from OST". So searches like "meeting", "Test 3" and "Just me" show meetings in OST that Teams doesn't. OST takes the calendar a month either side of now (api::app_places); Teams' resolver (appInstallOptions) window and filters for calendar meetings are not traced yet.

Built so far: the meeting chats added after the calendar now pass the chat rule (TASK-0388).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The quick start's meetings (View more and while searching) list the same meetings as Teams for the same account
<!-- AC:END -->
