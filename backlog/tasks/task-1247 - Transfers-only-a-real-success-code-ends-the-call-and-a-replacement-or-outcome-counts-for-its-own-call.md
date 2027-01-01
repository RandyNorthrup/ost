---
id: TASK-1247
title: >-
  Transfers: only a real success code ends the call, and a replacement or
  outcome counts for its own call
status: In Progress
assignee:
  - '@lander2-agent'
created_date: '2026-12-27T02:02:00Z'
updated_date: '2026-12-28T11:17:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while reading TASK-0943.06, by reading only; neither was seen live (main 974d456c6).

1. A failed transfer can count as taken. transfer_outcome (src/calling/incoming.rs) reads the completion's code as a non-negative whole number and takes anything else as 0, a success: "486" as text, a negative code, null. OST then says the call was transferred and leaves it. retarget_hold, just below it, reads its code the same way. No such code has been captured so far.

2. A replacement (call/replacement/) or a transfer's outcome isn't matched to the call it belongs to:
- on_call_event (desktop/src/backend.rs) applies it to the call shown. Events tagged for a consult, held or left call are taken out before that. One without a tag, or with the tag of a call that has ended since, isn't: a late completion for the last call would end the call shown now.
- One tagged for a call on hold (call waiting) is dropped without a word (call_waiting::held_event): when the other side transfers a held call, its replacement never rings.

Lead (calls agent): no capture shows a field in the body that names the replaced call. Each of our calls has its own callback tag, which its events carry as callTag; on_call_event already reads it, and tag_owns (TASK-1149's rule) already matches roster updates by it. The measured flows are in docs/spec/call-and-meeting-window.md (transfer, park, consult).

Smaller, same place: replaced_peer stays from an earlier replacement when a placed call is replaced; the doc comments of transfer_outcome and transfer_accepted have run together.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A transfer completion whose code is text, negative or null is read as what it says, or as a failure when it can't be read; OST doesn't leave the call then. Tested with a red drill
- [ ] #2 A replacement or transfer outcome tagged for a call that has ended doesn't touch the call shown now; an untagged one goes on as today. Tested with red drills
- [ ] #3 What a replacement of a held call does in Teams is measured or read from Teams' code, and OST does the same instead of dropping it
- [ ] #4 Checked live with test accounts: a blind transfer, a consult transfer and a park still end and ring as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read a completion's code as Teams does: only the number 0 is a success.
2. Count a transfer's or a park's outcome only for the call it belongs to.
3. The call on hold, as in Teams.
4. Tests for each rule with a fault put in, then the live check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1260):
- A transfer counts as done only with code 0, as in Teams 26334 (src/calling/incoming.rs, completed()). A code that isn't a whole number, a negative one or none is a failure, and OST stays in the call. A hold's retarget is read the same way.
- The outcome of a transfer or a park counts only for the call it belongs to (desktop/src/call_handover_logic.rs, outcome_counts): a late one for a call that has ended doesn't end the call shown. One without a tag goes on as before.
- When the other side is transferred while you have the call on hold, the call stays on hold, as in Teams.
- The person noted for an earlier replacement is forgotten when a placed call is replaced; the two doc comments that had run together are apart.
Evidence, 2026-12-28 (cloud machine): the engine's 1757 calling tests and the desktop's whole suite. With 200 or a negative code taken for a success, and with a code that can't be read taken for one, only_code_zero_completes_a_transfer_or_a_hold and a_transfers_outcome_is_its_completions_code_and_phrase are red (#1). With every outcome counted, an_outcome_counts_for_its_own_call is red; with the event handler not asking, holds_and_outcomes_are_asked_about_first is.
Not seen live, and no completion with another code has been captured. A test call has no media, so the hold is tested as a rule and by where the event handler asks it.
Open: #2, #3 and #4.
<!-- SECTION:NOTES:END -->
