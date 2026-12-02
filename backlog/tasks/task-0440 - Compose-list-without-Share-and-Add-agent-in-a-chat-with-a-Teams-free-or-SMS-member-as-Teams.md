---
id: TASK-0440
title: >-
  Compose: @ list without Share and Add agent in a chat with a Teams free or SMS
  member, as Teams
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T07:17:00Z'
updated_date: '2026-12-02T07:55:00Z'
labels:
  - compose
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during TASK-0437 on Teams 26304 (winpc): in a chat with a Teams free (personal account) or SMS member, Teams' @ list has no "Share someone's contact info" and no "Add agent to the chat" (930187 `ao`/`co`: hasTflConsumerUser drops both, an SMS member drops Share; isExternalChat also drops Add agent). OST still showed both there.

Built so far: ComposeBox always added Share, and Add agent for an "@" alone in group chats and channels (canAddAgent). TASK-0437 wrote the rule down in spec §19 but left OST as it was.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In a 1:1 or group chat with a Teams free member, OST's @ list has no Share and no Add agent, checked side by side with Teams on winpc
- [x] #2 Other chats keep Share (and Add agent for an @ alone) as Teams does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the rule in 930187 (ao, co).
2. Conversation: canShareContact and canAddAgent off for a work account's chat with a Teams free member or external people; ComposeBox closes a list with no rows.
3. Check side by side on winpc.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304, 930187 `ao`: Add agent ("@" alone) unless the chat has a Teams free member (`hasTflConsumerUser`), is external (`isExternalChat`), is your own chat, or you are a guest or anonymous; Share whenever the query holds "@", unless `co`: a Teams free or SMS member (`hasTflSmsVerifiedUser`/`…Unverified`).
- Measured on winpc in my own pop-outs (typed only, nothing sent): 1:1 with OST Personal 2: "@", "@c", "@o" list only OST Personal 2. "OST Personal 2, +2": "@" OST Personal 2, OST Test 3, Everyone, Add someone; "@c" OST Test 3, OST Personal 2, Everyone, Add someone. Your own chat: only Share. OST AUDITD 1: Everyone, Add agent, Add someone, Share.
- OST: Conversation.teamsFreeMember (a work account's chat with an 8:live/8:sms… member, or the chat list's `external` flag) turns off `canShareContact` and `canAddAgent`; an external chat (`externalChat`) also turns off Add agent and the Copilot row. A list with no rows at all now closes (Teams' Autocomplete), and opens again when an answer brings a row. A personal account's picker is unchanged.
- Side by side (`--mention-query-test --mention-query-rows`, ost-test1 on testpc1): OST Personal 2 1:1 "@" and "@o" list only OST Personal 2, "@zz" closed; the group lists OST Personal 2, OST Test 3, Everyone, Add someone for "@" and Everyone, Add someone for "@zz"; own chat only Share; OST AUDITD 1 as Teams.
- Left over: "@c" finds a Teams free member by their address in Teams ("…@outlook.com"), but OST has that address only for the person who started the chat (`chat_members`), so OST leaves them out there.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In a chat with a Teams free or SMS member, OST's @ list no longer offers Share or Add agent, as in Teams 26304. Chats with people outside the org get no Add agent and no Copilot row.

**Teams' rule** (930187 `ao`/`co`):
- Add agent is left out with a Teams free member, in an external chat and in your own chat.
- Share is left out with a Teams free or SMS member.

**Changes**
- Conversation: new `teamsFreeMember`, from the roster or the chat list's `external` flag. It turns off the new ComposeBox `canShareContact` and `canAddAgent`. `externalChat` is passed through.
- ComposeBox: a list with no rows at all closes, and opens again when an answer brings a row.
- A personal account's picker is unchanged. Spec §19 updated.

**Checked side by side** (ost-test1 on testpc1 against Teams on winpc):
- 1:1 with OST Personal 2: only OST Personal 2.
- "OST Personal 2, +2": the people, Everyone and Add someone.
- Your own chat: only Share.
- A plain group chat: Everyone, Add agent, Add someone and Share.

**Left over**
- Teams also finds a Teams free member by their address ("@c" for "…@outlook.com"). OST has that address only for whoever started the chat.
<!-- SECTION:FINAL_SUMMARY:END -->
