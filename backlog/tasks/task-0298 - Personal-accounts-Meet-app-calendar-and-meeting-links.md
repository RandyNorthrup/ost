---
id: TASK-0298
title: 'Personal accounts: Meet app, calendar and meeting links'
status: Done
assignee:
  - '@tperG'
created_date: '2026-11-25T15:26:00Z'
updated_date: '2026-11-29T17:11:00Z'
labels:
  - personal-accounts
dependencies:
  - TASK-0293
  - TASK-0297
references:
  - docs/research/personal-accounts-features.md
  - docs/research/personal-accounts-protocol.md
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Meet app creates meeting links, schedules meetings, joins with an ID and lists meeting links, scheduled meetings and recent calls. The Calendar has Meet now, New meeting and Join with an ID. Personal meeting links are teams.live.com/meet/... links.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Meet app works as in Teams desktop for a personal account
- [x] #2 The Calendar shows what Teams shows for a personal account (Outlook.com events or Teams meetings, as verified) with Meet now and New meeting
- [x] #3 teams.live.com/meet links open in OST, from any account
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Capture the Meet app, Calendar and New meeting on teams.live.com.
2. Meet app view (Meeting links, Create a meeting link, Join with a meeting ID, Schedule a meeting, Calls) on a personal account's rail.
3. Calendar through the consumer middle tier (v2.0 calendarView), MT auth with the Skype token for Meet now / New meeting.
4. teams.live.com links: join in a personal account, hand over from a work account to the personal profile.
5. Live-check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- TASK-0369 (2026-11-27): OST now takes teams.live.com links (https://teams.live.com/meet/<ID>?p=…, teams.live.com/l/meetup-join/…, and msteams: links with fqdn=teams.live.com) from the command line, the msteams:/web+msteams: handler and messages, read as TeamsLink::PersonalMeeting (desktop/src/teams_link.rs). Until personal accounts can join, Main.qml openTeamsLink shows "OST can't join Teams (free) meetings yet." with Open in browser. AC #3 here: route PersonalMeeting to the personal account's profile (its instance socket, as open_in_account does) and join it there.

Built so far: OST takes teams.live.com/meet, meetup-join and fqdn=teams.live.com msteams: links (TASK-0369, PR #57; desktop/src/teams_link.rs TeamsLink::PersonalMeeting) but only offers Open in browser (Main.qml); routing them to the personal account and joining are left.

- 2026-11-28 (tperC): captured the Meet app, Calendar, Meet now and New meeting on teams.live.com (docs/research/personal-accounts-protocol.md §10.3): meeting links are Meet now chats (privateMeeting/schedulingService/create {meetingType: MeetNow}, then the chat's topic and meeting property); the calendar is the middle tier's v2.0/me/calendars/default/calendarView; event pages read and save v2.0/me/calendars/events/{objectId}.
- Built: MeetView.qml (Meeting links from api::calendar::meeting_links, Create a meeting link, Join with a meeting ID, Schedule a meeting, Calls) on a personal account's rail (Chat, Meet, Calendar, Activity); the calendar, event page and edits through the middle tier with the Skype token; the personal toolbar (Join with an ID, Meet now, New meeting); teams.live.com links joined in a personal account and handed over from a work account (Backend::open_link_in_account, personal_account_profile).
- Live: the Meet app listed Personal 1's link made on the web ("Meeting with OST Personal 1"); Create a meeting link's popup matches Teams; the calendar week loaded from the middle tier (1 event); OST Test 3's window, started with a teams.live.com/meet link, started Personal 1's window with it and the meeting resolved. That run opened the link in the browser too: the calendar's join handler only took teams.microsoft.com short links (fixed).

- Live (--personal-meet-test, PR #84): the Meet app listed 4 links (made on the web, by Meet now and here) and Create a meeting link added one; the calendar toolbar had Join with an ID, Meet now and New meeting; New meeting showed "With your current Teams plan, you get up to 60 minutes per meeting with up to 100 participants." (Facilitator, channel, agenda and Scheduling Assistant left out for a personal account; the Options pane is still the work one). Event page, save and Cancel meeting go through the middle tier (GET/PUT/DELETE v2.0/me/calendars/events/{objectId}, captured; unit-tested, not run from OST).

Built so far (PR #84): AC #2 and #3 done. Left for AC #1: Meet ▸ Calls opens OST's Calls app (Teams free's recent-calls list wasn't captured), and the Meet app's Join and Share link weren't clicked live (they use the checked join path); the New meeting form's Options pane should offer only Bypass lobby and Share screen.

- 2026-11-29 (tperG): Meet ▸ Calls captured (protocol doc §10.6) and built: Recent calls (1:1 calls only, as Teams free's showGroupCalls false; picture, name, direction arrow and duration or red Missed call, time today or date, Call, More options: Chat, Block user, Remove from view) from the call log. Live (--personal-meet2-test): Recent calls listed 6-8 calls matching Teams' list; Share link copied the card's link; Join opened the pre-join and connected; New meeting ▸ Meeting options (Teams free's dialog), Save, event page edit and Cancel meeting all went through.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Meet app for personal accounts as Teams for personal use: Meeting links (create, Join, Share link), Join with a meeting ID, Schedule a meeting and Calls (Recent calls, 1:1 only); the calendar through Teams free's middle tier with Meet now and New meeting (Meeting options as Teams free); teams.live.com links joined in the personal account. All checked live (PR #84 and this PR).
<!-- SECTION:FINAL_SUMMARY:END -->
