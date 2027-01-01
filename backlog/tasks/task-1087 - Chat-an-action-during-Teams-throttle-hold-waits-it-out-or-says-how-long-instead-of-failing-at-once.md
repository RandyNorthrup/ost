---
id: TASK-1087
title: >-
  Chat: OST's own start-up brings on Teams' throttle hold; shared reads go out
  once
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-24T09:38:00Z'
updated_date: '2026-12-28T02:43:00Z'
labels:
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Start-up itself causes the chat service's 429 hold: in a run started 09:34:01 UTC on 2026-12-24 (test3 on linuxlt), OST made 68 chat calls in 90 s, among them GET /v1/users/ME/properties 10 times, 9 of them within one second (09:34:21); the 429 answered exactly the 10th properties read at 09:35:30, and the chat service held every chat call for 180 s. An earlier run was held from 09:33:06, also during start-up. A person may then wait 3 minutes after starting OST before anything can be sent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Everyone who reads /users/ME/properties shares one read: one request in flight, the others wait for its answer, the answer kept while it is valid and read again after OST writes a property; the callers that read it at start-up are listed here with file:line
- [ ] #2 The other chat calls that went out twice or more in the first 90 s are listed here (path, count, callers), and each is made only as often as Teams makes it
- [ ] #3 Teams' own start-up calls (method and path only, from a capture of its start on a test PC) are counted and noted here, and OST makes no more chat calls than Teams in its first 90 s
- [x] #4 A test starts OST against the mock server, counts requests by path in the first seconds and asserts at most one properties read; it fails on the code before the change
- [ ] #5 A restart on a test account shows no 429 hold
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Share the reads that went out twice (done). 2. Capture the calls of Teams' own start on a test PC, method and path only, and compare (#2, #3). 3. Restart on a test account and look for a 429 (#5).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-24: AC #1 is already on main as TASK-0883 (src/api/user_props.rs, 88397b125 to 582d6704c, 2026-12-18): one read in flight with the others waiting, kept 60 s, read again after a property write (client.rs:1044 calls wrote()); test user_props.rs:200 start_ups_readers_share_one_read_kept_for_a_minute.
- Readers on main, all through user_properties(): emoticons.rs:639, teams.rs:614, channels.rs:1709, messages.rs:6827 and 7574, preferences.rs:17, 99 and 192.
- TASK-0883 is in no release (not in release/0.6.4 at 14861816f): the 10 reads of the 09:34 run came from a 0.6.x build (ecd5f4e75) without it. AC #2 is measured again on main; whether 0883 goes into the release line is decided from the 0.6.x start-up logs (ordinary starts, 429 holds, what the hold refused).

- 2026-12-24 (compose's s065e run): OST Test 4 (42 chats) got a 429 1 min 53 s after the start (start 19:22:05, hold 180 s from 19:23:58) after only a few actions; app log without tokens in ~/.cache/ost-agents/compose/s065e/.

2026-12-27, start-up's reads (written by a Claude cloud agent, reviewed by the second reader):
- #1: on main since TASK-0883. The readers today, all through user_properties(): channels.rs:1750, emoticons.rs:639, messages.rs:7416 and 8261, preferences.rs:17, 99 and 192, teams.rs:614 (src/api).
- #4: the integration flow start-fresh starts OST with a new profile against the mock services and asserts one properties read, and no read of the chat service or CSA sent twice. With the shared read taken out it is red: 7 reads.
- #2, in part: against the mock services a fresh start sends 12 chat-service reads instead of 15. Gone: the Activity feed read three times (Activity, and each of two loads of the settings), the teams list read again by the people lists, and an untitled group chat's thread read for its name and again for its picture.
- Open: #2 and #3 need Teams' own start captured on a test PC; #5 a restart on a test account.

Built so far: the properties, the Activity feed, the settings, the teams list and a group chat's members are each read once in a start, held by the flow start-fresh. Open: the comparison with Teams' own start-up calls (#2, #3) and a restart without a 429 on a test account (#5).

2026-12-27, after Codex's review of #1192: a group chat's picture uses the members read for its name only within a minute of that read; later the chat's thread is read again, as somebody else may have changed the picture. The same after a person is added or removed in OST, and after the chat tells of a changed picture. Tests: a_picture_someone_else_changed_is_asked_for_by_its_new_address, the_members_kept_of_a_chat_go_with_a_change_of_them, a_changed_pictures_thread_is_read_again; five faults put in on purpose each turned the tests meant for them red (cloud machine).

2026-12-28 (shell), the quota on the user's properties, measured with two test accounts in OST's build of 0.6.7's code, which hasn't the shared read (s1140g, 01:10–01:40 UTC, testpc2):
- The service's answer names it: 429 "API calls quota exceeded! 10Per30Minutes" on /v1/users/ME/properties, with a wait of 180 s. The refusals didn't come at the 11th read every time: on one account at the 11th (96 s after the start, Teams signed in to the same account beside it) and at the 16th after that hold, on the other at the 14th (13 minutes after the start) and at the 13th after that hold. Counted are the reads that went out, not those OST refused itself during a hold; whether a write counts too was not measured (two went through).
- A start made 9 of these reads within a second, and every read of the chat list one more.
- OST then holds every call to the chat service for 180 s: the chat list, the unread state, a chat's messages, the settings, deletes and a message with a file failed meanwhile. All four holds of 180 s came from the properties. A text message, which OST sends during a hold, was taken by the service 100 s into one. A setting changed at the end wasn't saved: the read a save starts with was the one refused.
- Apart from that, four thread reads at one start were refused at the same moment, with a wait of 8 s.
- Still possible on main: the kept answer is good for a minute, so a chat list read every minute may ask up to 30 times in 30 minutes, three times the quota. Two ways out, neither built: keep the answer longer (a write already makes the next read ask again), and let a 429 on this path hold this path only.
<!-- SECTION:NOTES:END -->
