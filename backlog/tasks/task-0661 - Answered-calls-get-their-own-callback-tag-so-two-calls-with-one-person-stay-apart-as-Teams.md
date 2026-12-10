---
id: TASK-0661
title: >-
  Answered calls get their own callback tag, so two calls with one person stay
  apart, as Teams
status: To Do
assignee: []
created_date: '2026-12-10T07:23:00Z'
labels:
  - calling
dependencies: []
references:
  - TASK-0631
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's placed calls give each call its own callback URLs (…/x<tag>/callAgent/…), so every event comes back with a callTag naming its call. Answered calls use untagged callbacks: their events are told apart by call id when there is one, and otherwise by the other person (the held call's roster and end events, call_waiting::owns). Two calls with the same person (Teams on two devices, or two endpoints of one account) can then be mixed up: live on 2026-12-10 (TASK-0631, four callers into OST, test1 on two Teams web profiles) the held call's roster updates, which carry the person's merge leg, were filed under the other call with test1, and Merge Calls named a dead leg (addParticipantFailure 404/10202 "Replacement call was not found."). Teams' native calling stack registers per-call callbacks, so it never has this ambiguity.

Give answered calls a callback tag as placed calls have: forked answers build their callbacks from LocalParticipant (incoming.rs local_participant, trouter_callback), non-forked answers are accepted without our callback set and need to answer with one. Then held_owns/owns, left_tags and the end paths can rely on the tag. Review every place that infers "placed" or "another call" from an event having a tag: backend.rs superseded_untagged (a transfer or consult merge superseding an answered call must leave its tag in left_tags), ends_unanswered_call(tagged), the group-invite end, own_server_mute/early_rosters, live_roster::owns (watched calls), outgoing::is_other_calls_event, call_waiting::restore (the second call's late ends).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every answered call (forked or not) answers with its own callback tag, and its events carry it as callTag
- [ ] #2 Two calls with the same person at once (two endpoints of one account): each call's roster, merge leg, hold, re-offer and end events go to that call only; Merge Calls of one into the other's held call succeeds (live, test accounts only)
- [ ] #3 Transfer, consult transfer and consult merge of an answered call: the superseded call's late events don't end or change the call that replaced it (tests)
- [ ] #4 Call waiting with answered calls: accept, restore after the second call ends, Resume of a held call and a held call's own end behave as before (tests and a live check)
- [ ] #5 Events still untagged (an unanswered ringing call's end, a group invitation's end, watched meetings) are handled as before (tests)
<!-- AC:END -->
