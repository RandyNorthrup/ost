---
id: TASK-1371
title: >-
  User properties: the kept answer follows Teams' push, so OST reads them far
  less often
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-28T01:58:00Z'
updated_date: '2026-12-28T08:14:00Z'
labels:
  - performance
  - network
dependencies: []
references:
  - src/api/user_props.rs
  - src/api/preferences.rs
  - src/event_hub.rs
  - desktop/src/backend_qobject.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' chat service refuses GET /v1/users/ME/properties after about ten reads in half an hour, as measured (HTTP 429, "10Per30Minutes"), and OST then holds every chat-service call for the Retry-After, 180 s: no message with a file goes out in that time. Since TASK-0883 the readers share one answer for a minute. In two runs of 21 and 28 minutes of ordinary use (2026-12-28, 28 and 36 reads asked for by an older build, two refusals each) that would still be 10 and 11 reads, as each chat list read more than a minute after the last asks again. How the service counts isn't known: an account with two clients had 11 reads in 27 minutes without a refusal, at most 6 of them from one client.

Teams reads the properties every 30 minutes and takes what changes in between from the push socket. OST's socket gets the same push (resourceType CustomUserProperties, the changed property with its new value) and drops it.

Found with it: a changed setting that is merged into the saved ones (Settings, live captions' settings, the header's call button) starts from the kept answer, which can be a minute old, and is written back whole: what another device changed in the same object in that minute is lost. TASK-0883 made the team order and the recent reactions start from a fresh read, not these.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A change merged into saved settings (Settings' JSON properties, the personal settings, the call accessibility settings) starts from a fresh read, one change at a time; when that read fails nothing is written and the error is shown as now
- [ ] #2 A pushed change of a user property (CustomUserProperties) reaches the kept answer: the next reader sees the new value; the echo of OST's own write costs no read
- [ ] #3 While the push socket is connected the kept answer lasts 30 minutes, as Teams' own; without it a minute, as now. A new connection, lost or missed pushes, a sign-out and the chat list's Retry drop it
- [ ] #4 A test replays a chat list read every 30 s for half an hour with the socket connected and counts one read of the properties; it fails on the code before the change
- [ ] #5 Seen live with two clients on one test account: the push comes for a pinned chat, a team move, a setting and a recent reaction changed in Teams, and OST shows or uses the new value; a property that isn't pushed keeps the short time
- [x] #6 Twelve settings changed right after each other cost at most two reads, and all twelve are saved: a saved value goes into the kept answer, and changes within 10 seconds share the first one's read
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Proposal, 2026-12-28 (main 2f6a9b293); nothing is built yet.

Who reads (all through user_props::user_properties):
- src/api/messages.rs:8550 favorites: every chat list read (load_overview): start, pushes a row can't settle by itself (at most one list read every 10 or 30 s), and after a chat is muted, renamed, hidden, left or made.
- src/api/teams.rs:645 teams_order: every read of the teams list: start, after a change of a team or channel, an app page that asks for the joined teams, adding a tab or an app, and up to 20 times 3 s apart while a new channel isn't listed yet.
- src/api/emoticons.rs:636, src/api/preferences.rs:17 and src/api/channels.rs:1750: once at start, one after the other (load_recent_reactions). preferences.rs:17 also each time a chat's notification menu or dialog opens or saves, and for the merged write of the header's call button.
- src/api/messages.rs:7705 read_receipts_enabled: once at start.
- src/api/preferences.rs:99: at each joined call or meeting, and for the merged write of its settings.
- src/api/preferences.rs:192 all_properties: at start, each time Settings is shown, the Calls view until the settings are there, and for each merged write of a setting.

Reads in the same two runs, replayed (first run: 3 setting changes; second run: none):
- kept 1 minute (now): 10 and 11
- kept 5 minutes, those writes from a fresh read: 7 and 5
- kept 10 minutes, the same: 6 and 3
- kept 30 minutes, the same: 6 and 1
- kept 30 minutes, the written value put into the kept answer: 4 and 1 (one at start, one for each setting change)

What the push looks like: 30 of them in 29 older logs of OST's own socket (2026-12-22 and 23), each {"resourceType": "CustomUserProperties", "resourceLink": "/v1/users/ME/properties", "resource": {"placesSettings": "…", "inQuarantine": false}}, 0.2 to 7 s after OST wrote that property, and once at the next start for a change made 84 s before it. Teams 26334 applies the named properties to its stored ones and reads all of them again every 30 minutes.

Not seen yet: the push for a favorite, the team order, a setting or a recent reaction, one for a change made in Teams itself, and any on a personal account.

Built, 2026-12-28 (step 1, criteria #1 and #6; the rest follows the live look):
- src/api/user_props.rs: change() reads, then writes, holding the account's turn, so changes are made one after the other; write() is the one way to save a property and puts the saved value into the kept answer. A failed write, one that crossed another, and Retry (read_again()) make the next read ask the service. A change within 10 s (SHARED_FOR) of the last fresh read starts from that answer.
- preferences.rs (all four merged settings), emoticons.rs, messages.rs, channels.rs and personal_files.rs save through it. When the read before a change fails nothing is written and the reader's error is shown.
- backend_chat.rs: the chat list's Retry drops the kept answer (the Retry part of #3; the push and the 30 minutes are still to come).

Evidence, 2026-12-28 (cloud runs on this code):
- #1: a_setting_changed_here_leaves_another_devices_as_they_are, two_settings_changed_at_once_are_both_saved and a_setting_isnt_written_when_the_fresh_read_fails go through the JSON settings, the personal settings and the call accessibility settings; red with a change that starts from the kept answer. The flow settings-elsewhere shows it in the app, red with the same drill.
- #6: twelve_settings_changed_in_a_row_cost_one_read (one read, all twelve saved); red when changes share no read and when a saved value stays out of the kept answer. The flow has two changes in a row and is red when they share no read.
- The whole engine and app tests (5,142 and 1,614) and all 21 flows passed; settings-elsewhere 6 of 6 again after its last step was made to wait for the save.

Built so far (#1246): #1 and #6, as described above. A change to saved settings starts from a fresh read, one change at a time, and changes in a row share that read. Checked at 9922f52f04: every check of the pull request passed, Coverage 91.15 % of the app code's lines. Open: #2 to #5, OST following Teams' pushes; a live look on 2026-12-29 shows first which properties Teams pushes.
<!-- SECTION:NOTES:END -->
