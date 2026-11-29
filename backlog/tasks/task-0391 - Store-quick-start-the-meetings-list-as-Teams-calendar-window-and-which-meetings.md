---
id: TASK-0391
title: >-
  Store quick start: the meetings list as Teams (calendar window and which
  meetings)
status: In Progress
assignee:
  - '@tstR'
created_date: '2026-11-29T20:25:00Z'
updated_date: '2026-11-29T22:20:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Trace Teams' meeting list (resolver appInstallOptions, calendar store, sync window, search step) in the 26304 bundles and live in Teams web as ost-test1.
2. Match it in api::app_places (window, cancelled, all-day) and add the meeting search step.
3. Document in docs/spec/store.md §9.
4. Compare OST on linuxlt with Teams web side by side.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams' resolver (shared worker 40799 Ge/Se/ze/Ae, same code in Teams web) lists the meetings in its calendar store (IndexedDB), not the calendar service. With the M365 calendar the store is the week synced at the day's first start: Sunday 00:00 to Saturday 00:00 local (Saturday left out). Browsing Calendar adds nothing (Outlook-hosted).
- No isCancelled check: cancelled meetings are listed. Uninitialized meeting chats are listed (enableContextlessConfigUninitializedMeetings true live).
- OST differences: it took the calendar a month either side (hence Release readiness review, OST TEST 240 recap, OST calendar test x2), dropped cancelled events, and dropped all-day events (floating end didn't parse: Team offsite).
- Searching, Teams adds searchMeetings hits (substrate search/api/v2/query, Event, +-30 days): channel meetings in your channels, private ones only when their chat is already offered. OST had no such step.
- Live in Teams web (fresh profile, ost-test1): 11 meetings = the store's 11 events. Test events: cancelled one (OST Test 2 organizer) listed first, Sunday-morning one listed (13th), Saturday one not in the store or the dialog.
<!-- SECTION:NOTES:END -->
