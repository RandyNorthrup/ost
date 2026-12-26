---
id: TASK-1072
title: >-
  New chat keeps a recorded clip, or says it can't go, when someone external or
  on Teams free is picked
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-24T06:25:00Z'
updated_date: '2026-12-25T19:37:00Z'
labels:
  - compose
  - new-chat
  - 0.6.5
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the send-path audit (2026-12-24, at 14861816f). Record a clip in the New chat form, then pick someone external or on Teams free: only files are cleared (NewChat.qml:614, :216) and the clip card stays in the box, but message() sends clip: null (NewChat.qml:199). With no text nothing is sent at all (:201; Main.qml:3299) and submit() clears the clip (:211): it disappears without a word. Unsettled in the audit: a personal account starting a chat with someone on Teams free. The backend reports the new chat before it reloads the chat list (backend_chat.rs:13700-13704), and the box keeps files only if the chat isn't external or you made it (Conversation.qml:7803), so files, cloud files and the clip may be dropped silently if the chat counts as external at that moment.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A clip that can't go to the people picked is refused with a word and stays in the box; nothing is cleared that was not sent
- [ ] #2 A personal account's first message with files, cloud files or a clip to someone on Teams free either goes with them or is refused with a word, never dropped (checked once the chat's members have loaded)
- [ ] #3 Tests for both, red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Confirmed in the code (coordinator, 2026-12-24); not yet reproduced live.

The personal account to Teams free case (#2) is a code trace only: unsettled from the code.

Plan agreed with the coordinator (2026-12-24, on 0.6.5's send paths): #1 is in 0.6.5 (2eaae90bd, NewChat.clipKept, tst_new_chat_external_clip.qml); after the merge-back its test runs on main with a red drill, then #1 is ticked. #2 from the 0.6.5 code: at the first message's adoptAndSend the made chat has no row yet (chatEntry null, chatPhotoId empty, members likely not loaded), so it isn't external and files and the clip go; the open case is a clip stored after the list reloads, where a personal account's chat with a work user turns external and keeps files only if its row says you made it. A QML test in the backend's documented order (Select, Created, Answered, Reload) comes first; a flag for a chat made here only if that test is red. Either way a message whose files or clip can't go is never emptied silently: it stays in the box with Teams' sentence and nothing goes.

- #2, QML test in the backend's order (2026-12-25, tst_new_chat_personal_first_files.qml): the first message goes with its files at Answered (no row yet). A kept later one, after the Reload, went without its files when the row didn't say isCreator: that is the chat service's own thread property, which a new chat's row may not carry. Red there; fixed: the chats New chat made in the session count as yours, and a message whose files or clip can't go stays in the box with Teams' sentence for the chat, nothing sent (at Send either). Four drills red.
- #2 live stays open: it needs a second personal test account (personal to someone on Teams free), which we don't create ourselves. A run to a work user isn't the case #2 names, wouldn't tick it, and would leave a chat behind. #2 stays unticked.

Backlog collection 2026-12-25 (status checked against origin/main 5a02ebc4d): In Progress, not To Do: the first part is on main (2eaae90bd). The follow-up (e7a654a2d, branch task-1072-personal-first) has no PR yet; no criterion is ticked until its tests and drills run on the PR.
<!-- SECTION:NOTES:END -->
