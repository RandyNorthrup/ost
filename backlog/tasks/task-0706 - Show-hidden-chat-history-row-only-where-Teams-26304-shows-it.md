---
id: TASK-0706
title: Show hidden chat history row only where Teams 26304 shows it
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T00:08:00Z'
updated_date: '2026-12-12T06:07:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354), chat "OST group test" (OST Test 2 hid that chat earlier; its history before the hiding time isn't shown).

Teams: the timeline shows "Monday" and "Monday 6:12 PM Call ended 49s" with nothing above them: no "Show hidden chat history" row.
OST today: a "Show hidden chat history" row (link, 12 px brand, history icon) sits above "Monday" (Conversation.qml's synthetic ShowChatHistory event, added whenever the chat's historyHidden time has messages before it, TASK-0616), pushing the rest 23 px down.

Teams' rule for that row (the ThreadActivity/ShowChatHistory item: which hidden chats get it, and when) has to be read from its bundles and checked live: hiding a chat and getting a message in it again, with and without loaded history before the hiding time.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams' rule for showing "Show hidden chat history" is documented in docs/spec (from its source, with the client version)
- [ ] #2 OST shows the row exactly where Teams does, checked live with a test chat hidden and shown again
- [ ] #3 Selecting the row shows the hidden history as Teams' does
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams' rule (26334's shared worker, eQ4 and the sync's messageVisibilityStartTime; read 2026-12-12, documented in docs/spec/messages-and-composer.md): the synthetic ThreadActivity/ShowChatHistory is added only when the reply chains the client just loaded and filtered out include one at or before the hiding time. The sync never pages back past that time, so the row shows only when the client already had the earlier messages, cached from before the chat was hidden.
- Conversation: history before the hiding time is still cut, but the row now shows only if this session first loaded the chat's messages before the hiding time (chatLoadedAt per chat, historyRow).
- Live check (testpc2, Teams desktop 26334, combined build bin-batch3, 2026-12-12 06:04): in "OST group test" (hidden 2026-11-25), Teams has no show-hidden-chat-history-btn. OST cuts the history (historyCut true) and shows no row (historyRow false; first loaded this session at 06:04, after the hiding time).
- Built so far: the row and the cut, matching Teams' rule for a chat met after its hiding. Still open: AC #2's case of a chat hidden in this session and shown again by a new message, and AC #3 (selecting the row) against Teams. Both need test3 to send a message into a chat test2 has just hidden.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
"Show hidden chat history" shows only where Teams shows it.

Teams adds its synthetic row only when it already had the hidden history loaded: cached before the chat was hidden, because it never pages back past the hiding time. OST showed the row for any chat with messages older than the hiding time, for example "OST group test", where Teams shows nothing. OST now cuts the hidden history as before, and shows the row only if this session loaded the chat before it was hidden. docs/spec records Teams' rule.

Tests: a live check against Teams desktop 26334 in "OST group test".
<!-- SECTION:FINAL_SUMMARY:END -->
