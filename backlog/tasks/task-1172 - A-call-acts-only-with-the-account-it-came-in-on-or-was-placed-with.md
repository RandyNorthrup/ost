---
id: TASK-1172
title: A call acts only with the account it came in on or was placed with
status: To Do
assignee:
  - '@shell-agent'
created_date: '2026-12-25T22:04:00Z'
updated_date: '2026-12-25T23:27:00Z'
labels:
  - calls
  - bug
  - security
  - desktop
dependencies:
  - TASK-1153
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1153 has OST restart when a sign-in completes for another account, ending a call in progress first (its #2). Every request about a call takes the stored sign-in's token: the call auth for accept, decline, hang-up and the answered call's requests (`CallAuth::load` in src/calling/incoming.rs), a running call's keep-alives and in-call requests (`current_skype_token` and `live_skype_token` there; the placed call's and the kept conversation's `skype_token` in src/calling/outgoing.rs) and a placed call's IC3 bearer (`cc_bearer`). So the requests that end the call before that restart, and any request about it until then, can go with the other account's token.

The fix: one place hands out every token a call's request goes with, and refuses the store's when it holds another account.

MUST BE IN before the next feature release from main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A call notes its account (object id and tenant) and its own Skype token when its invitation arrives, when it is placed or joined and when a meeting's conversation is kept; one place hands out every token its requests go with: the stored one only while the store holds the call's account, account and token from one read of the store; else the call's own while it is valid; else none, and nothing is sent. A signed-out store counts as another account
- [ ] #2 The leave before the restart for another account goes with the call's own token, or not at all when that isn't valid any more; local clean-up doesn't wait for it
- [ ] #3 A renewal begun for the call's account that ends after another account signed in neither saves over that sign-in nor hands its token to the call
- [ ] #4 The same account signing in again keeps its call, which goes on with the new tokens
- [ ] #5 Tests with two accounts on the stand-in: no request about the first account's call carries the second's token (accept, decline, keep-alive, hang-up, a conversation request); the store swapped between reading the account and the token; the renewal; the same account again; and a source check that call paths read the stored tokens only through that one place. Each red-drilled
<!-- AC:END -->
