---
id: TASK-1222
title: >-
  Privacy: the meeting-masks file, what stays after sign-out, in what form, and
  for how long
status: In Progress
assignee:
  - '@coverage-agent'
created_date: '2026-12-26T16:49:00Z'
updated_date: '2027-01-01T05:21:00Z'
labels:
  - privacy
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The kept meeting masks (desktop/src/backend_identity_mask.rs, state file meeting-masks, per profile, each account's under its identity, written with write_private) hold the real names of the people a meeting hides (Mask.hidden_names, and the real names given you while you were a presenter, which a joined call's masking and, with #803, a pre-join's learn). They are what keeps a masked meeting's chat masked after a restart: the chat's text comes from the server, so without them the names would be readable again.

Not settled (coordinator, 2026-12-26, for the joined call as much as the pre-join):
- meeting-masks isn't in PROFILE_STATE_STEMS (desktop/src/backend.rs), so after sign-out the real names of hidden people stay on the disk. Removing the file there would show them again at the next sign-in. What's right, and does the scrubbing need the names in clear text, or would a keyed hash per word sequence do?
- It has no end on main: nothing drops a meeting's masks by age or count. #803 adds only a bound per chat (KEPT_POSTS_PER_THREAD posts by post; the oldest are folded into the chat's own entry, never dropped); there is no bound on the number of chats, nor any age.
- PRIVACY.md's table of OST's files (~/.local/state/ost/) doesn't name meeting-masks.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A decision, written down: what happens to meeting-masks at sign-out, and whether the names are kept in clear text or as keyed hashes that still let the text be scrubbed (with the reason)
- [ ] #2 An end for what's kept (by age or count, or why none is needed), written in the task and the code
- [x] #3 PRIVACY.md names meeting-masks with what it holds and when it goes
- [ ] #4 Tests for whatever is decided (sign-out, the end), each red-drilled
- [x] #5 A mask lifted for a presenter's pre-join (State::lifted, memory only, at most PREJOIN_ASKED_KEPT = 64) survives a restart, or a demotion afterwards hides at least as much as before
- [x] #6 One list of the files OST keeps per profile, in the engine crate, used by both sign-outs (the desktop's and teams-cli logout); a test fails when a file is written per profile and is neither on it nor on a named list of exceptions
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The list in the engine crate (src/profile_state.rs): outbox, drafts, chat-requests, account, scheduled-cancels, meeting-masks; user-actions (TASK-1179) and held (TASK-1083 part 2) join it as they land.
2. The desktop's sign-out and teams-cli logout both use it; the desktop's forgets the meetings' masking first and doesn't take the signed-out account again until a sign-in.
3. A test that finds every per-profile file name the code builds and fails for one on neither the list nor the named exceptions; red-drilled.
4. Its PR after the kept-masks writer guard's PR is on main (no stacked PRs).
5. Then AC #1-#3 with the coordinator.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Since #803 (Mask.names_by_id) the file holds every participant's names, not only the hidden people's: that makes the sign-out and end questions weightier (priority high).

AC #5, met by #803's last round (on main since 2026-12-27 03:43 UTC, 1278ad6c7): a mask a presenter's pre-join lifts is no longer in memory only. State::lifted is written to the kept file with the other kept masks, by the same writer, under its meeting's key marked lifted (LIFTED_MARK), and read back into State::lifted after a restart; a later demotion starts from it. Tests: a_mask_lifted_for_a_presenter_outlasts_a_restart, a_mask_lifted_for_a_presenter_comes_back_with_the_people_who_left; red drills L1 (the mark not written) and L2 (not read back) in #803's cloud run 803-r14. Still bounded at PREJOIN_ASKED_KEPT = 64: a 65th lift loses the oldest, as before.

Widened (coordinator, 2026-12-27): the command line's sign-out had the same fault. On main, src/auth/oauth.rs remove_desktop_account_files removes only outbox, drafts and chat-requests; the desktop's own list (desktop/src/backend.rs) also has account and scheduled-cancels; neither has meeting-masks.

Decided (coordinator, 2026-12-27): meeting-masks goes at sign-out. A sign-out takes other people's names off the disk; afterwards OST is where it is on any second computer, signed in new with nothing kept. Knowing from the service whether a meeting hides names when its chat is opened is the cure for both; it is a leg of the live look at what the chat service gives an attendee.

Built so far on task-1222-profile-files (231b38276, on the kept-masks writer guard; not pushed, its PR after the guard is on main): the list (teams_cli::profile_state), both sign-outs on it, meeting-masks removed at sign-out, the masking forgotten and its writer flushed first, the signed-out account not taken as owner again until a sign-in, the source scan, PRIVACY.md and data-flows rows; cloud run 1222b: clippy and tests green, drills P1-P5 each red at its own test.

AC #3: PRIVACY.md's table of ~/.local/state/ost/ and docs/security/data-flows.md name meeting-masks.json, what it holds (the names a masked meeting hides) and that it goes at sign-out, in OST and with teams-cli logout.
AC #6: src/profile_state.rs is the one list (File, ALL, KEPT_AT_SIGN_OUT); the desktop's sign-out and teams-cli logout both call remove_signed_out. The test every_per_profile_file_the_code_names_is_on_the_list scans the source for per-profile file names and fails for one on neither list; it was red in cloud run 1222b's drill P2 (a name taken off the exceptions).
Still open: AC #1's second half (clear text or keyed hashes) and AC #2 (when kept masks end). AC #4 stays open with them: the sign-out's tests are there and red-drilled, the end's can't be yet.

On main in one PR with teams-cli logout (both sign-outs now go through one function) and the masking of a call that goes on. The list has draft-deletes and missed-channels too, which main got meanwhile. Built so far: the one list (src/profile_state.rs) for both sign-outs, meeting-masks removed at a sign-out with its masking forgotten first, PRIVACY.md and data-flows. Cloud run cov1222m (ec6272cf60) on today's main: both crates' tests green but one, which asks for a reason where the stored sign-in is read as it is (TASK-1205); the two reads have theirs now, and that test passes by itself.
<!-- SECTION:NOTES:END -->
