---
id: TASK-0960
title: >-
  Chat: a refused or failed pop-out new chat doesn't pop out the next chat
  opened
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-22T01:11:00Z'
updated_date: '2026-12-27T00:53:00Z'
labels:
  - chat
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the TASK-0946 sweep (2026-12-22) of window- and backend-wide values the next chat, thread or account switch consumes. Main.qml popOutChatName is never cleared on refusal, error or the Teams free no-message early return, so the next chat you open pops out into its own window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 popOutChatName is cleared on every refusal, failure and early return
- [x] #2 Test
- [ ] #3 Seen live: a pop-out new chat with a person whose chat is open gets its own window, and the next chat opened stays in the main window
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A test that refuses, fails or skips a pop-out new chat and then opens another chat
2. The request carries what to do once its own chat is open, instead of a name kept by the window
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC #1: Main.qml's popOutChatName is gone, so nothing is left to clear. The request itself carries what to do once its chat is open (NewChatFirstMessages.qml, `opened`), and it is called for that chat only, before its message goes. A refusal, a failure and a Teams free contact without a message leave nothing waiting. Also right now: a chat that was open already gets its window (it had none, and the next chat you opened did), and the window has its own chat's name, not that of the chat open before.

AC #2: desktop/tests/tst_new_chat_first_messages.qml, 5 new tests. With main's lines all of them fail, for one the refused chat: the next chat opened goes into a window (`[19:me_t1,OST Test 3]` for `[]`). With the fix all pass, here and on GitHub's Qt 6.10 (run 52022331182, all QML tests). Rust tests passed (run 52021147600).

Not checked live in OST.

Live look (with the compose slot):
1. Ctrl+Shift+N to a person whose chat is open in the main window already, send: that chat gets its own window, titled with its own name. Then click another chat in the list: it opens in the main window. (Without the fix it is the other way round.)
2. If one can be had: a chat Teams refuses. No chat window opens, and the next chat clicked opens in the main window.

Built so far: Only the chat started from a New message window opens in a window of its own; one that was refused or failed no longer sends the next chat you open into a window.
Open: the live look.
<!-- SECTION:NOTES:END -->
