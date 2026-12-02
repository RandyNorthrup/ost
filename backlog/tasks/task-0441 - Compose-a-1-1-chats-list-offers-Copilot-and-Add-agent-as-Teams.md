---
id: TASK-0441
title: 'Compose: a 1:1 chat''s @ list offers Copilot and Add agent, as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T07:18:00Z'
updated_date: '2026-12-02T07:55:00Z'
labels:
  - compose
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during TASK-0437 on Teams 26304 (winpc): in a 1:1 chat, "@" alone lists the other person, Copilot, "Add agent to the chat" and Share; OST listed only the person and Share.

Teams' getChatMentionResults (930187) serves 1:1s like group chats: Add agent for an "@" alone (`ao`, not in your own chat or an external one), and the chat's bots from its entitlements, where a 1:1 has the Copilot app (4046041d…) PreConsented; the chat agent is offered in any state, and for an "@" alone because config-prod's botZeroMentionInclusionList names it. Once something is typed the Copilot goes before the people (`B`).

Built so far: group chats list their bots after the people with a Copilot first (TASK-0427), only once something is typed; canAddAgent and mentionChat covered group chats and channels only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 "@" alone in a 1:1 lists the person, Copilot, Add agent to the chat and Share, in Teams' order, checked side by side on winpc
- [x] #2 Typing after "@" in a 1:1 puts a matching Copilot before the person, as Teams does
- [x] #3 Your own chat and chats with people outside the org get no Copilot or Add agent row
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read getChatMentionResults (qn, B, Mn) and check a 1:1's chat entitlements.
2. mention_chat_bots takes 1:1 threads and keeps the chat's Copilot in any state; ComposeBox lists botZeroMentionInclusionList apps for an @ alone, people first; Add agent in 1:1s.
3. Check side by side on winpc.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 serves a 1:1 with getChatMentionResults like a group chat (930187 `Xn`/`so`): its people from `searchUsersByConversation` (members only, no directory), its bots from the chat's installed apps (`qn`), then Add agent for "@" alone (`ao`) and Share.
- The chat's Copilot (chat agent, `chatAgentCopilotBotIds`, app 4046041d…, Teams' `SI`) passes `go` whatever its state; it is dropped in an external chat and, with ECS `disableChatAgentInMeetingChats` (true), in a meeting chat. For an "@" alone only apps in `botZeroMentionInclusionList` show (`Mn`; config-prod default ["4046041d-19bb-4afe-a8d6-f464d894f139"], read from Teams' config bundles on winpc). Order `B`: nothing typed: people, then bots; with a query: the Copilot, then people, then other bots.
- ost-test1's 1:1 with OST Test 3 has the Copilot app PreConsented in its chat entitlements (mt_get on `/beta/chats/{1:1}/apps/chatentitlements`).
- The worker's member filter `l2`: the query at the start of the name, address or sign-in name or right after a non-letter (`(?:^|\P{L})`), accents ignored, names first, at most 5. So "@c"/"@co" find OST Test 2 by ".com".
- Measured on winpc (typed only): 1:1 OST Test 2 "@": OST Test 2, Copilot, Add agent to the chat, Share; "@c"/"@co": Copilot, OST Test 2, Share; "@o"/"@ost"/"@2": OST Test 2, Share (no directory people). Own chat: only Share.
- OST: `mention_chat_bots` takes 1:1 threads and keeps the chat's Copilot in any state (`mention_chat_entitlements`); Conversation sets `mentionChat` for a work account's 1:1, `canAddAgent` for 1:1s (not your own chat, not external or Teams free chats), and no directory search in a chat (`mentionDirectory` only for a personal account's 1:1, as before). ComposeBox lists `botZeroMentionInclusionList` apps for "@" alone after the people, a matching Copilot first once something is typed, and a chat's members by Teams' filter (`MentionQuery.chatMembers`, node tests).
- Side by side (`--mention-query-test`, ost-test1 on testpc1): 1:1 OST Test 2 "@": OST Test 2, Copilot, Add agent to the chat, Share; "@c"/"@co": Copilot, OST Test 2, Share; "@o"/"@os"/"@ost": OST Test 2, Share; own chat only Share; OST Personal 2 1:1 and group: no Copilot, no Add agent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A 1:1 chat's @ list now matches Teams 26304: "@" alone lists the person, Copilot, Add agent to the chat and Share. Once something is typed, a matching Copilot comes first.

**Teams' rule** (930187 getChatMentionResults, which serves 1:1s like group chats):
- Its bots come from the chat's apps. A 1:1 has the Copilot app PreConsented, and the chat's Copilot passes in any state. With nothing typed, only `botZeroMentionInclusionList` apps show (config-prod: Copilot).
- People come first for an "@" alone. Once something is typed, the Copilot comes before them.
- The people are the chat's members only, matched where a word of the name or address starts, at most 5. So "@c" finds OST Test 2 by ".com", and "@ost" finds no one from the directory.

**Changes**
- `mention_chat_bots` takes 1:1 threads, and the chat's Copilot is kept in any state (`mention_chat_entitlements`, unit test).
- Conversation: `mentionChat` and Add agent are on in a work account's 1:1, but not in your own chat or an external one. There is no directory search in chats.
- ComposeBox: zero-state bots, Teams' order, and no Copilot in external or meeting chats (ECS `disableChatAgentInMeetingChats`). A chat's members are found with the new `MentionQuery.chatMembers` (node tests).
- Spec §19 updated.

**Checked side by side** (ost-test1 on testpc1 against Teams on winpc), in the 1:1 with OST Test 2:
- "@": OST Test 2, Copilot, Add agent to the chat, Share.
- "@c" and "@co": Copilot, OST Test 2, Share.
- "@o" and "@ost": OST Test 2, Share.
- Your own chat: only Share.
<!-- SECTION:FINAL_SUMMARY:END -->
