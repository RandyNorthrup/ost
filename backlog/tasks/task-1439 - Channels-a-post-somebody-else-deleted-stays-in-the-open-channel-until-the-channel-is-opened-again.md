---
id: TASK-1439
title: >-
  Channels: a post somebody else deleted stays in the open channel until the
  channel is opened again
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-31T17:32:00Z'
labels:
  - desktop
  - channels
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in the running app, 2026-12-31 (main 934e0e42d4): OST Test 3 had OST test channel open when OST Test 2 deleted its post there (17:27:57 UTC). The post was still shown in each of ten readings over the next 20 s. Another chat opened and then the channel again: the post was gone. On 2026-12-29 the same: shown until the run ended.

What the log and the code say: OST reads an open channel again when a chat push names it or one of its threads (on_chat_push). Two chat pushes came a second after the delete; neither made it read the channel, so neither named it. Not known yet: what they held, and by which way Teams learns of it. The account that deleted the post saw it go at once, from its own action.

Whether an edit or a reaction by somebody else shows late in the same way was not looked at.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Known from both apps side by side: what the service sends to an open channel when somebody else deletes, edits or reacts to a post or a reply, and what Teams does with it
- [ ] #2 A post or reply somebody else deletes goes (or shows the tombstone, where Teams does) in the open channel without opening it again, as soon as in Teams (test, red without the fix)
- [ ] #3 Looked at in the running app with two accounts
<!-- AC:END -->
