---
id: TASK-1344
title: >-
  Chat: a chat's own window, a dialog and a picked file act on the chat they
  belong to
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-28T08:36:00Z'
updated_date: '2026-12-28T12:31:00Z'
labels:
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a chat opened in its own window, Name group chat, Add people, Remove, Leave (in the people list) and Copy link act on the chat open in the main window: rename_chat, add_chat_members, remove_chat_member and copy_message_link in desktop/src/backend_chat.rs take current_chat_id. A dialog, picker or menu of a chat stays open when another chat opens under it, and its answer goes to that one; the system's file dialog does the same with the files picked in it (a chat's Shared tab and Teams free's Files tab send them at once).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In a chat's own window, Name group chat, Add people, Remove, Leave and Copy link act on that window's chat, with another chat or none open in the main window; the window shows what was done, or why it wasn't
- [x] #2 A dialog, picker or menu opened over a chat closes when another chat opens in its place; none gives its answer to the other chat
- [x] #3 A file picked in the system's dialog goes to the chat, folder or box the dialog was opened for, or nowhere and it is said; never to someone else's sign-in
- [x] #4 Tests for each way in, each with a red drill
- [x] #5 Live: from a chat's own window a group is renamed, one person added and one removed, while another group is open in the main window; both groups read back
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The calls take the chat from the view that asks (rename_chat, add_chat_members, remove_chat_member, copy_message_link, the readers) and do nothing without one; what the main window shows follows only a change to its own chat.
2. A dialog, picker or menu closes when another chat opens under it; what changes a chat keeps the chat it was opened for.
3. The system's file dialog can't be relied on to close: what it gives goes to the chat, folder or box it was opened for, or nowhere, and it's said.
4. Tests for each way, each with its fault put in; a live look with test accounts.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Fixed in 0.6.12 first; this is the same fix on main, joined with what main had since (TASK-1013's rename that goes back, TASK-1179's waiting actions, a chat's member names kept).
- #1, by tests: desktop/tests/tst_chat_window_own_chat.qml (23: name by Enter and by Save, add, remove, leave, link, each with another chat open, with none and with the same one; the window shows what was done, says what failed, has a name that wasn't saved back in its box) and desktop/src/backend_chat_own_chat_tests.rs (5).
- #2: desktop/tests/tst_dialogs_close_with_their_chat.qml (15). #3: desktop/tests/tst_picked_files_keep_their_chat.qml (34).
- #4, on Ubuntu 26.04 on main e9c73340dd (28 Dec): 30 faults in the QML, one at a time, turned exactly the 60 tests predicted red. 11 in the Rust, in three rounds: the tests predicted were red. a_chats_name_and_people_are_changed_in_the_chat_named was red there without a fault too, because it looked for the calls as 0.6 writes them; corrected. In a second run the corrected test passed, and was red at its own line when adding and when removing people took the open chat again.
- The whole on Ubuntu 26.04 on main 1f160b7ea6, with one more branch on top: 1846 desktop, 156 ost-vfx and 5254 engine tests passed, clippy with and without the desktop's test feature, format, all 340 QML test files on Qt 6.10.2. In a joint run with 26 other open changes, 21 rows of tst_chat_window_own_chat.qml were red, because main's newer ChatWindow.qml asks chatStore.isGroup and the test's stand-in had none; three test files have it now. After the rebase on main f0ea74aef3 they pass (23, 15, 34; tst_rename_failed.qml 3), and all 903 Node tests
- #5, live on 28 Dec 05:59 to 06:00 UTC with 0.6.12's build and three test accounts: two groups, A in a window of its own, B open in the main window. Renamed from A's window, one person added, one removed, the name put back: after each step both groups were read from the service, and only A had changed, four times out of four. Main's version hasn't been run live by itself.
- Left: a chat's own window and the side pane load no older messages of their own; nothing goes to the wrong chat. Filed as a task of its own.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In a chat's own window, Name group chat, Add people, Remove, Leave and Copy link change that window's chat, whatever is open in the main window, and do nothing without one. A dialog, picker or menu closes when another chat opens under it, and what the system's file dialog gives goes where the dialog was opened, or nowhere, and it's said. Fixed first in 0.6.12; this is main's version. Tests for each way, 41 faults put in, a live look with test accounts and 0.6.12's build; main's version hasn't been run live by itself.
<!-- SECTION:FINAL_SUMMARY:END -->
