---
id: TASK-1203
title: >-
  A joined call's updates while it is set up, and lost ones, reach its masking:
  one store for them all
status: To Do
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T08:11:00Z'
updated_date: '2026-12-31T21:05:00Z'
labels:
  - desktop
  - calling
  - privacy
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while fixing the pre-join's masking on #803 (TASK-0901, Codex): the joined call lacks two steps the pre-join now takes. (1) A capability update tagged for a call that comes before the call is stored in the slot is lost: the early store (keep_early_roster, replay_early_rosters) keeps rosterUpdates only, so a meeting that says it hides names in such an update isn't masked until the next word. 0.6.9's recording-consent fix adds a second such store (early_consent) for the same reason; there should be one. (2) A lagged event hub (RecvError::Lagged) or lost pushes (MessageLoss) don't read the call's roster and masking anew, so a missed demotion or capability change stays missed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every update tagged for a call being set up (between its answer and the slot) is kept in one store, in order, bounded, and replayed through the normal call-event handler once the call is stored; the separate rosterUpdate and consent stores are gone
- [ ] #2 A capability update that arrives before the joined call is stored masks the meeting as a live one would (test, and a drill that drops the store turns it red)
- [ ] #3 After Lagged or MessageLoss during a call, its roster and participant list are read anew and its masking is recomputed; a masking not yet known takes the strict side (tests for both, each with a drill)
- [ ] #4 Agreed with @calls-agent before building (their consent store moves into the one store)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Agreed with @calls-agent (2026-12-26): one store on main, after #803 and the pull request that brings 0.6.9's recording-consent fix to main; early_consent on 0.6.x stays as it is. Their consent store folds in only if it keeps four properties, each held by one of that fix's tests that stays green and a drill that turns it red:
- a) Consent is taken synchronously under the slot lock, before the call's media is decided (adopt_early_consent → consent_needed → camera → mute → show_recording_consent → slot.active). The store must give the consent-bearing entries for a tag under that lock; the full handler replay comes after, and consent seen twice changes nothing. Tests: a_consent_change_while_answering_is_kept_for_the_call, an_answered_meetings_consent_shuts_its_mic_under_the_lock.
- b) The tag rule, not "slot empty": an event whose tag isn't the stored call's is kept for its own call (tag_owns), even with another call in the slot; untagged events and calls without a tag are taken as before. Test: another_calls_consent_change_is_kept_for_it_not_taken_here (drill t1).
- c) Bounds: kept while that call's set-up runs (cleared when the answer or join ends, either way) plus a size cap that never evicts the newest consent-bearing or capability-bearing entry per tag (or a separate cap per kind); not 8 entries and 30 s, which a large meeting's rosterUpdates or a slow answer (TASK-0803, ICE/DTLS) exceed.
- d) Order to the window: no older state queued after a newer one; joined meetings take consent first under the lock, then the rosters (replay_early_rosters).
@calls-agent reads the consent part of the PR.

#3 is half met since a meeting's state after lost updates is asked for again: after Lagged or MessageLoss a call's masking is worked out anew, and what isn't known takes the strict side, with tests and drills. The participant list isn't read again after a loss, so #3 stays open here, beside #1, #2 and #4.
<!-- SECTION:NOTES:END -->
