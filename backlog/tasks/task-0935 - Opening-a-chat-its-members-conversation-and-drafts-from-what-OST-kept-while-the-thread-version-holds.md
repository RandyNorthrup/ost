---
id: TASK-0935
title: >-
  Opening a chat: its members, conversation and drafts from what OST kept, while
  the thread version holds
status: To Do
assignee: []
created_date: '2026-12-21T04:53:00Z'
updated_date: '2026-12-31T10:31:00Z'
labels:
  - performance
  - chat
  - 0.6.1
dependencies: []
references:
  - desktop/src/backend_chat.rs
  - src/api/thread_read.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0917 live check (2026-12-21 04:17 UTC, linuxlt, ost-test1, release builds main e067289cf and #824): per open of 5 chats, OST reads beyond the messages, on main and the branch alike: the conversation (GET users/ME/conversations/<chat>, its facts, read position, suggested replies), the thread (load_chat_members: GET threads/<chat>) and the drafts page (load_scheduled), plus the read PUT. With TASK-0917 the messages come from the kept copy (in-run) or its syncState delta (first open after a start), and pins share the members thread read; these reads are what keep a cold open at main count (about 6.4 per open) and a warm one at about 4.4, against Teams 26334 about 1 (TASK-0849: read horizons and the read PUT). Keep them as Teams store does: the thread (members, pins, layout, meeting) per chat with the list row thread version (version/rosterVersion, which pins and member changes move and our own read marks and message changes do not, live 2026-12-21); the conversation facts and read position from the list row (consumptionhorizon) and pushes; scheduled drafts from the drafts sync and pushes, read once per run.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A cold or warm open of a chat whose kept thread version matches its row reads no thread, conversation or drafts page; it reads the read horizons and writes your read as Teams does
- [ ] #2 A rename, a member added or removed, a pin, a cleared history and a scheduled message made while OST was closed or in another client show on the next open
- [ ] #3 The kept data follows the kept chat list rules (owner-only, the account named, removed on sign-out or another account sign-in, set aside after a refused token)
- [ ] #4 A live re-measure of 5 opens cold and warm against main reads fewer requests on both, and ten opens on testpc2 are no higher than Teams
- [ ] #5 An app's tab that someone else adds through the middle tier, in a group chat that had none there, shows on the next open: measured live whether the row's thread version moves or a push names the chat; if neither does, the tabs are read again at every open
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Collection 2026-12-25: this file was only on compose-backlog-1221 and comes to main as it was there. Not a duplicate: TASK-0917 (main) keeps the newest page and the thread across opens; this task is the next step found in 0917s live check (the conversation, thread and drafts reads that 0917 leaves). Owner: compose.

2026-12-28, open: OST reads a group chat's middle tier tabs only once its thread has a tabs etag, and an open takes the thread as kept while the row's version holds. A tab added from OST itself has the thread read again (covered by a test); one added by someone else shows only if the service moves the version or sends a push, which has not been measured for this kind of tab. A meeting's chat is not affected while Teams' enableAdminPrePinnedTabsInMeetings is on (its default): its middle tier tabs are then read at every open.

2026-12-28, live on testpc2 (#1240 at 345b57c63, see TASK-0917's note of that day): warm opens 2 requests each against 4 on main; cold opens 6 each on both (the first 7, with the drafts), because the start's report of lost pushes left no kept thread to count. #1240 now has the list read once more for that report. #4 stays open: fewer than main on cold opens is to be measured with that, and OST sends more than Teams, which reads the read horizons alone.

2026-12-31 (#1240): until it has been watched live whether a changed tab, meeting or group picture moves the row's thread version or sends a push, those three are read again for every open, by one read of the thread beside the messages (thread_read::UNTOLD names them); pins and the layout come as kept. So a warm open of a group chat sends 3 requests, main 4. #1 stays open until a part is shown to be told of and leaves that list; #4 and #5 wait for the same live look.

Built so far (#1240): #3, and #2, in tests, but for a scheduled message made in another client. The list of drafts and scheduled messages is read once in a run and again after a push that names the drafts, lost pushes, a draft written here, a scheduled message coming due, or an hour. That push hasn't been watched live: if Teams sends none, a message scheduled on another device shows up to an hour late, where main read the list at every open. Watched in the same live look as #4; without a push the list is to be read again sooner. Open: #1, that part of #2, #4 and #5.
<!-- SECTION:NOTES:END -->
