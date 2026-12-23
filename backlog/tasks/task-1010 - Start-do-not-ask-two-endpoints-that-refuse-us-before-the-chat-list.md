---
id: TASK-1010
title: 'Start: do not ask two endpoints that refuse us before the chat list'
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-22T21:00:00Z'
updated_date: '2026-12-23T03:14:00Z'
labels:
  - performance
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On every start OST's chat list (src/api/chat.rs list_chats_data) asks two endpoints that refuse it before the one that answers. The calls agent's TASK-0944 slot on linuxlt (2026-12-22 18:55 UTC; ~/.cache/ost-agents/calls/t0944live/out/ls-20261222T185510Z) measured it: CSA first (401 after 140–340 ms), then chatsvcagg (401 after 150–300 ms), then the chat service, which works. That is about 0.3–0.6 s of every start, before the 0.9–1.2 s the chat service takes to read 486 chats in 12 pages.

First find out why each one refuses. A wrong token audience or a missing header would mean OST could use the endpoint Teams itself uses, which may also be faster than 12 pages; that is worth more than skipping it. If they can't work for OST's sign-in, remember per account which endpoint worked last and start with it, falling back to the others when it fails, so an account where CSA works still gets it. A remembered choice must never hide chats: the same list, order and unread counts as now.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Why CSA and chatsvcagg answer 401 to OST is known (token audience, scopes, headers or tenant), recorded with the requests and answers (no tokens)
- [ ] #2 If a refusing endpoint can work for OST (Teams own), the chat list uses it, with the same chats, order and unread counts
- [ ] #3 Otherwise each account starts with the endpoint that worked for it last and falls back to the others when that one fails; an account where CSA works still gets CSA
- [ ] #4 Tests: the same list, order and unread counts as before, with the remembered endpoint answering, refusing and failing
- [ ] #5 Start-to-list measured before and after with the TASK-0944 phase marks: 12 alternating rounds, medians
<!-- AC:END -->
