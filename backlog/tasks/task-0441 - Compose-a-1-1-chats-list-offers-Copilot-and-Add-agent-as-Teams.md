---
id: TASK-0441
title: 'Compose: a 1:1 chat''s @ list offers Copilot and Add agent, as Teams'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-02T07:18:00Z'
updated_date: '2026-12-02T07:18:00Z'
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
- [ ] #1 "@" alone in a 1:1 lists the person, Copilot, Add agent to the chat and Share, in Teams' order, checked side by side on winpc
- [ ] #2 Typing after "@" in a 1:1 puts a matching Copilot before the person, as Teams does
- [ ] #3 Your own chat and chats with people outside the org get no Copilot or Add agent row
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read getChatMentionResults (qn, B, Mn) and check a 1:1's chat entitlements.
2. mention_chat_bots takes 1:1 threads and keeps the chat's Copilot in any state; ComposeBox lists botZeroMentionInclusionList apps for an @ alone, people first; Add agent in 1:1s.
3. Check side by side on winpc.
<!-- SECTION:PLAN:END -->
