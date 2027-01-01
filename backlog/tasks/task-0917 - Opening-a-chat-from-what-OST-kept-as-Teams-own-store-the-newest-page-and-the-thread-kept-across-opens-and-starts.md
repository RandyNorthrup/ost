---
id: TASK-0917
title: >-
  Opening a chat from what OST kept, as Teams' own store: the newest page and
  the thread kept across opens and starts
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-19T15:42:00Z'
updated_date: '2026-12-31T12:51:00Z'
labels:
  - performance
  - 0.6.1
dependencies: []
references:
  - desktop/src/backend_chat.rs
  - src/api/messages.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0849's re-run (2026-12-19 13:20 UTC): for ten opens Teams 26334 read 1 message page and no thread, rcmetadata or conversation (its local store, brought up to date by pushes and its sync); OST read every chat's page, thread, rcmetadata and conversation on each open. Keep the open chat's newest page, its thread properties and its rcmetadata with the profile (owner-only, by account, with the kept chat list's rules), show them at once, and read only what changed (the chat list's version for the chat, a push, or a gap). With the kept older list slices (it builds on that task's store and its rules). Target: opening chats sends no more requests than Teams.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An open of a chat whose kept copy is current reads no page, thread, rcmetadata or conversation; it reads the read horizons and writes your read as Teams does
- [ ] #2 A chat changed while it wasn't open (a message, an edit, a delete, a reaction, a rename, a member change), in this run or while OST was closed, shows changed on its next open
- [ ] #3 The kept copies follow the kept chat list's rules: owner-only, the account named, removed on an explicit sign-out or another account's sign-in, set aside after a refused token
- [ ] #4 A test or coverage flow counts the opens' requests, and a re-measure of the ten opens on testpc2 is no higher than Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Teams 26334 opens a chat from its own store: in TASK-0849's re-run it read read horizons (5 of 9 chats), wrote your read, and read one page; no thread, rcmetadata or conversation. OST (after TASK-0916) reads, on each open, the page, the conversation (shared with the suggestions), the read horizons, rcmetadata and the thread. Plan, each step measured:
1. The page: OST already shows the kept timeline at once (timeline_cache on disk, server_timelines in the run). Read the newest page only when the kept one is not current: its newest message is not the chat list row's lastMessage (the list is kept current by pushes and list loads), pushes were lost since it was kept (the push channel's message loss, Lagged), or nothing is kept.
2. The thread (pins, members, layout, meeting): kept per chat, in the run and on disk with the timeline, with the thread's version (threadProperties.version in the list row). Read only when the version moved on or a thread push came.
3. The conversation (facts, your read position, suggested replies): taken from the list row's properties where it has them (consumptionhorizon, the suggestions from pushes, TASK-0879); read only for what the row lacks.
4. rcmetadata (saved, followed, reminders): kept per chat. Writes here (the client hook) and pushes to 48:saved, 48:threads or 48:reminders make it read again.
5. Read horizons and your read: as Teams (horizons on open, then pushes; the read PUT).
6. Kept data follows the kept chat list's rules (owner-only, by account, set aside after a refused token, deleted on sign-out or another account's sign-in).
7. Tests: opens against the mock services count requests (current kept copy: no page, thread, rcmetadata or conversation read); each change kind while not open, or while OST was closed, shows changed. Then re-measure ten opens against Teams on testpc2.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-20 23:12-23:21 UTC probe (examples/msg_delta.rs on probe-0917, not for merge; test5 posting, test6 reading; linuxlt, throwaway profiles signed out and removed, keyring entries checked gone): the newest page's _metadata.syncState (a URL) read later answers 200 with each message changed since at its latest version: a new message, an older one edited (edittime, new version), deleted (deletetime, no content, new version) and reacted to (emotions, new version); one syncState read after all four gave 3 (edit and reaction folded in). Each answer has the next syncState. A changed syncState answers HTTP 400; one older than 45 s untried. Test chat: "OST TEST 917 delta" (test5, test6), 19:8e36c7dce3a74d11969c82a22a73dd76@thread.v2, left empty (the probe's messages deleted and read back gone). Option B (approved): a first open after a start reads this delta instead of the full open.

2026-12-21: option B built (a chat's first open after a start reads the messages delta from the syncState kept with its copy on disk; pins and members kept while the list's thread version holds), option A kept (in-run opens from this run's copy). PR #824. ghbuild: clippy; full harness tests 666 passed, one unrelated flake (the picture cache's sweep-scaling test at 16.6x, its bound raised to 25x by #819). Live check against main on linuxlt to come (5 chats cold and warm, 3 rounds; staleness in OST TEST 908: a message, an edit, a delete, a pin while closed; own read marks keep the thread version).

Live run 2026-12-24 12:10-12:24 UTC on testpc2 (#824 at 65298a68d, debug build):
- #2 staleness in OST TEST 908: all six legs shown as expected (message, reaction, member added and removed, renamed and back); each first open after a start read the delta, each open after a push read the page.
- #4 five chats: OST 33 requests for five cold opens (all from the kept copy by delta), 22 for five warm opens (all kept); Teams desktop opened only two of the five (one read-horizons request an open): three of test1's chats have no row by that name in test2's Teams list. Not yet a complete comparison; next run picks chats both sides list by the same title.

Remove chat history (Codex on #824, at 301e51ee8): a load of the chat that is already running when its history is removed can still write the file once more; the next open then reads the conversation and hides it, and the write count keeps that copy from being used warm.

Built so far (#824): options A and B as planned. A chat's newest page, thread properties, members and pins are kept with the profile; an in-run open of a chat that hasn't changed reads none of them again, a first open after a start reads only what changed since (the delta), and a chat dropped from the kept timelines opens in full again. The seven drills are red as expected. Still open: #4's comparison (ten opens on testpc2, of chats that both sides list by the same title, no more requests than Teams); #1 to #3 are ticked with it, on the merged code (the live run of 2026-12-24 was at 65298a68d, before the later fixes).

2026-12-27, why #3 and the count in #4 are open: two commits of this task never came to main. They are not in #824 as it was merged (b7121753e); its text counts the set-aside rule as timeline_cache's own, and says nothing of leaving them out.
- c3ae3721b: the test cold_and_warm_opens_send_exactly_these_requests, which holds the exact requests of a cold and a warm open of three chats (#4's test half).
- 3c801d3ba: the kept timelines follow the kept chat list when a refresh token is refused: set aside for the same account for 15 minutes, gone for another account, at the deadline and at a sign-out (#3). On main src/auth/kept_aside.rs moves only the chat list, its older slices and the names.
Both are being ported to today's main, together with the tasks about what opening a chat asks the service for.

Live 2026-12-28 05:48-05:58 UTC on testpc2 (#1240 at 345b57c63, debug builds, ost-test4, five group chats it shares with ost-test5; one start, its five first opens and the same five again, each for the branch and for main; every request of an open counted, writes too): cold 7, 6, 6, 6, 6 on both; warm 2 each on the branch, 4 each on main. Teams (ost-test5, the same five chats): one read of the read horizons per open, cold and warm; its opens weren't confirmed on screen in that run, so that number is to be taken again.

Why cold was no better than main: in all four starts of that evening the push service's report of lost pushes came 1.3 to 1.8 s after the start's chat list read, so nothing kept of a thread counted and each cold open read it. #1240 now has the list read once more for that report; to be counted live again.

What a cold open then still sends, 5: what changed in the messages since the kept copy (the delta), the conversation, the read horizons, the saved marks (rcmetadata), and the write of where you have read to. Teams sends the read horizons alone: it opens from its own store, which its pushes and its sync at the start keep whole for every chat, opened or not. So #4 stays open: no higher than Teams would need the conversation and the saved marks of every chat kept up to date by pushes and one sync, and the delta left out where the start's sync names no change.

Built so far (#1240): #2 in tests (its live legs ran on #824's code, 2026-12-24), and #3: the kept timelines follow the kept chat list when a renewal is refused, set aside for 15 minutes for the same account. Of #4 the counting (backend_open_kept_tests.rs and the flow chat_load). Open: #1, since a group chat's open still reads its thread once, for its tabs, meeting and picture, until it has been watched live whether the service tells of a change to them, and #4's comparison with Teams.
<!-- SECTION:NOTES:END -->
