---
id: TASK-1388
title: >-
  Accepting or blocking a chat request tries again after a lost connection, as
  Teams
status: To Do
assignee:
  - '@meetx-agent'
created_date: '2026-12-28T06:40:00Z'
updated_date: '2026-12-31T12:49:00Z'
labels:
  - chat
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A work account's answer to a chat request (Accept or Block) goes to Teams' middle tier. OST sends it once: a connection lost at that moment fails it, and you have to press again.

What Teams 26334 (26334.1703.5459.7547) does, read in its code on 2026-12-28 (TASK-1179), not seen live:

- It tries again after a lost connection, status 599 or a reply it can't read. The same failure is tried 3 times in all (after 1 s, then 1.5 s), a 599 twice. Only when the failures differ is there a third new try (after 2.25 s).
- Any other answer fails at once, a 429 too. OST does the same there, so waiting out a hold (TASK-1179) is not part of this.
- This is its newer way of sending. Its older way has no such rule of its own. Two settings from Teams' configuration service choose between them, one for the accept list (enableEndpointsManagerOnAcceptListService) and one for the block list (enableEndpointsManagerOnBlockService). In Teams' own settings file for the public cloud (config-prod, 26334.1708.5530.6563) both are on, and the configuration the service gave OST Test 3 on 2026-12-31 names neither, so Teams most likely takes the newer way; read both in a running Teams first.

In OST: answer_chat_request in src/api/msgactions.rs, the part for work accounts. Adding a person to either list twice changes nothing, so a new try after a lost reply is safe. A personal account's answer goes another way and wasn't looked at.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The live values of the two settings are read for a work account, and OST follows the way Teams then takes for each list
- [ ] #2 Where Teams tries again, so does OST: the same number of tries and the same waits for a lost connection and an unreadable reply; a refusal, a 429 too, still fails at once
- [ ] #3 A new try is never sent after a sign-out or with another account's sign-in
- [ ] #4 Tests with a mock server for each case, red-drilled
<!-- AC:END -->
