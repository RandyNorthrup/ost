---
id: TASK-0440
title: >-
  Compose: @ list without Share and Add agent in a chat with a Teams free or SMS
  member, as Teams
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-02T07:17:00Z'
updated_date: '2026-12-02T07:18:00Z'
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
- [ ] #1 In a 1:1 or group chat with a Teams free member, OST's @ list has no Share and no Add agent, checked side by side with Teams on winpc
- [ ] #2 Other chats keep Share (and Add agent for an @ alone) as Teams does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the rule in 930187 (ao, co).
2. Conversation: canShareContact and canAddAgent off for a work account's chat with a Teams free member or external people; ComposeBox closes a list with no rows.
3. Check side by side on winpc.
<!-- SECTION:PLAN:END -->
