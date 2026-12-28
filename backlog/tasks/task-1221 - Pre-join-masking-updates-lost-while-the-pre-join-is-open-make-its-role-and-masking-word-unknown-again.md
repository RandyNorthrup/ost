---
id: TASK-1221
title: >-
  Pre-join masking: updates lost while the pre-join is open make its role and
  masking word unknown again
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T15:05:00Z'
updated_date: '2026-12-31T23:41:00Z'
labels:
  - rust
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex security review on #803 (TASK-0901, thread on desktop/src/backend_calling.rs, PrejoinMasking::lost). If the event hub lags or Trouter loses messages while a meeting's pre-join is open, lost() only treats a masking word we haven't had yet as the strict one (hides names). A word already had (the meeting doesn't hide names) and a role already had (you're its presenter) stay as they were. So if the lost updates were the service turning name hiding on, or making you an attendee, step() still lifts or forgets the meeting's kept masking, and its chat shows names to an attendee. The getAllParticipants read after a loss brings no roles and no capability, so it can't correct that.

Rare: the loss and the change have to fall in the same window, while the pre-join is open, so a normal meeting doesn't show a hidden name. A joined call has the same gap on main today: its roster and capability updates come over the same channel, and a lost one is skipped. Nothing reads the call's capability or your role again after a loss.

The way the coordinator proposed: after a loss, anything that ALLOWS names (a role above attendee, the capability off) counts as unknown. No new Lift or Forget comes from it, and one fresh answer that carries both (the pre-join's own preheat request, asked again) decides. Until that answer the chat stays as it is on screen. If it fails, the chat is masked. Asking for the preheat again is a call placement of its own, so this is more than a small change to #803.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After a loss, a masking word and a role that allow names, had before the loss, count as not known: no Lift or Forget comes from them, and a lift not done yet waits
- [x] #2 One fresh answer carrying the capability and your role (the pre-join's preheat asked again) decides; if it fails, the meeting's chat is masked as for a meeting that hides names
- [x] #3 The joined call does the same after a loss (its capability and your role read again), or the task says why it needn't
- [x] #4 Tests for a loss after 'doesn't hide' and after 'you're presenter' (pre-join and joined call), each red-drilled
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built: src/calling/after_loss.rs counts the losses and says, for the meeting's word on hiding names and for your role, whether each was named since the last one.

- #1: in the pre-join, what was known before a loss no longer lifts or forgets the chat's masking; what is on screen stays until the answer (PrejoinMasking).
- #2: the pre-join asks with a second preheat, left at once. Without an answer the chat is masked, and it is asked again after 60, 120 and 240 s.
- #3: a joined call asks its conversation (UpdateConversationLinks), at once and then after the same waits. Your role isn't in that answer, so it isn't read again there: until the next update that names it you count as an attendee. In a meeting that hides names a presenter therefore sees "Attendee" until then.
- A question still waiting for its turn 60 s after the loss hides the names as "not known". That is a state of its own, never "asked, no answer".
- #4: what_let_you_see_names_before_a_loss_waits_for_a_word_from_after (pre-join) and a_joined_calls_names_wait_for_a_word_from_after_a_loss (joined call) each start from both words, "doesn't hide" and "you're presenter". Drills on the code before the last rebases turned both red for either word.

Run of 2026-12-28, code of this change on main 1f3098d6a: 1,842 desktop and 5,262 engine tests pass, no clippy finding. Seven more drills in three builds were red at exactly the 4, 5 and 4 tests named beforehand.

Run of 2026-12-31 after the last rebase (on the merge-back of 0.6.14, with a meeting's people listed only once its capability is known): 2,102 desktop and 1,818 calling tests pass, no clippy finding in either build. Three more drills in one build were red at exactly the 3 tests named beforehand; one of them takes out the line that works out the masking after lost updates before those people are listed.

Known:

- Losses in a row are each asked about, one question after another, never two at once.
- A call without a link to its conversation hides names at once after a loss: nothing would answer there.
- The second preheat was not tried live, nor what a meeting's answer to UpdateConversationLinks holds in its details.
- The participant list isn't read again after a loss (TASK-1203).
- A meeting that called you in, answered, isn't asked after a loss: its word on hiding names stays as last known. A task of its own is filed with this change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
After lost updates, what a meeting said before the loss no longer allows names. The pre-join asks with a second preheat and a joined call asks its conversation; until an answer comes, nothing is lifted or forgotten, and without one the names are masked and the question goes again after 60, 120 and 240 s.

- New: src/calling/after_loss.rs (what counts after a loss) and the question in src/calling/outgoing.rs and call_links.rs.
- Changed: the pre-join's and the joined call's masking in desktop/src/backend.rs and backend_calling.rs; a meeting's people are listed only after the masking is worked out anew.
- Tests for both places and both words, each red-drilled (see the notes).
- Not covered: a meeting that called you in, the participant list (TASK-1203). The new questions were not tried live.
<!-- SECTION:FINAL_SUMMARY:END -->
