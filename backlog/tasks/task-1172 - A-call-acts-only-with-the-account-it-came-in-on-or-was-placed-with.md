---
id: TASK-1172
title: A call acts only with the account it came in on or was placed with
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-25T22:04:00Z'
updated_date: '2026-12-26T16:41:00Z'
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
- [x] #1 A call notes its account (object id and tenant) and its own Skype token when its invitation arrives, when it is placed or joined and when a meeting's conversation is kept; one place hands out every token its requests go with: the stored one only while the store holds the call's account, account and token from one read of the store; else the call's own while it is valid; else none, and nothing is sent. A signed-out store counts as another account
- [x] #2 The leave before the restart for another account goes with the call's own token, or not at all when that isn't valid any more; local clean-up doesn't wait for it
- [x] #3 A renewal begun for the call's account that ends after another account signed in neither saves over that sign-in nor hands its token to the call
- [x] #4 The same account signing in again keeps its call, which goes on with the new tokens
- [x] #5 Tests with two accounts on the stand-in: no request about the first account's call carries the second's token (accept, decline, keep-alive, hang-up, a conversation request); the store swapped between reading the account and the token; the renewal; the same account again; and a source check that call paths read the stored tokens only through that one place. Each red-drilled
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1052, head eb53dd972): CallKey in src/calling/call_account.rs hands out every token a call's request goes with (#1). The leave before the restart for another account goes with the call's own token or none (#2). A renewal ending after another sign-in is read again with the call's account and never hands over its token (#3). The same account again keeps its call (#4). src/calling/call_account_tests.rs: two accounts on the stand-in, the store swapped between the reads, the renewal, the same account again, the source check; drills k1-k4 and the review rounds' drills red (#5). A hang-up without a Skype token still leaves the call's conversation with its IC3 token; with no token at all it sends nothing and says why (outgoing_net_tests.rs, drilled).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A call's requests go only with the account it began under: CallKey (src/calling/call_account.rs) hands out every token, the stored one only while the store holds the call's account, else the call's own while valid, else none. Renewals are read again with the account, the same account signing in again keeps its call, the leave before another account's restart goes with the call's own token. Tested with two accounts on the stand-in and a source check, each red-drilled (#1052).
<!-- SECTION:FINAL_SUMMARY:END -->
