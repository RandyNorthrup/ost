---
id: TASK-1115
title: >-
  A message the service refuses for good holds back every later message in its
  chat
status: To Do
assignee: []
created_date: '2026-12-24T17:48:00Z'
updated_date: '2026-12-27T01:51:00Z'
labels:
  - compose
  - outbox
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's outbox sends a conversation's messages oldest first, and a message that fails stays at the head of that conversation's queue until it goes, is retried, or is deleted. Every later message in the chat waits behind it, a clip's or a picture's message too. That is right for temporary failures (order kept), but a message the chat service refuses for good never goes, so the chat's later messages never go either, and nothing says why they wait.

Found offline in the 0.6.5 replay: with a failed head (a 201 without a Location header, counted as a failure), the next Send replayed the old message and its own never went.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams desktop's behaviour is recorded: what it does with later messages in a chat after one failed (sent, held, or marked)
- [ ] #2 A temporary failure (401, 412, 429, 500, 502, 503, 504, 507, 509, 511, 599, no network) keeps the message to be tried again later, and later messages in the chat are each tried at once, as in Teams
- [ ] #3 Tests cover both: a refused-for-good head and a temporary-failure head, each with a later message that is tried at once
- [ ] #4 Which answers end a message for good is stated and tested: every status that isn't 2xx and isn't in #2's list, 408 among them, marks it failed, and later messages in the chat go
- [ ] #5 A 2xx without a usable id (no Location) counts as sent: it isn't POSTed again, doesn't hold back later messages, and takes its id from the echo or the history (same clientmessageid); tested with a service answer that has no Location
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read in the code of Teams 26334.1703.5459.7547 on 2026-12-27 (file and character position; nothing tried live).
- Later messages don't wait. Every message is tried at once on its first send, whatever is waiting ahead of it in its chat, unless it was marked as depending on an earlier action that isn't done. (precompiled-shared-worker-a4bc541cdf3e6f62.js, 9641375 to 9645800 and 9652283.) A strict order per queue exists, but its setting is off in the production configuration (config-prod-f36e33779b121485.js, 29097); a server-side setting can turn it on.
- An answer that isn't final: the message shows as retrying and goes into the stored queue, to be tried again (for 48 hours or 10 counted failures at most; the send's own transport tries a few times before that, up to 7 when there is no network). Such answers are 401, 412, 429, 500, 502, 503, 504, 507, 509, 511, 599, and no answer at all. (precompiled-shared-worker-a4bc541cdf3e6f62.js, 9638499 to 9639400 and 12637478 to 12640800; the transport 12209591; limits in config-prod, 29231, 29297 and 536947.)
- Any other status that isn't 2xx is final (400, 403, 404 and also 408): the message shows as failed, leaves the queue, and doesn't hold back what comes after it. (Same places, and 13065538.) #2 and #4 here count 408 as temporary; Teams doesn't.
- A scheduled message is the exception: any failed answer shows it as failed.
- With the order setting on, a message waits until those before it have gone or failed for good.
- Not covered by reading: what is on screen while later messages overtake one that is retrying.

#2 and #4 changed on 2026-12-27: Teams' code is the measure. It takes 408 for final and tries each message at once; both had said otherwise.

#3 changed with them: its second case had a later message that waits.
<!-- SECTION:NOTES:END -->
