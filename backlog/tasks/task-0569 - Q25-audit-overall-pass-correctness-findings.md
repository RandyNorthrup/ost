---
id: TASK-0569
title: 'Q25 audit: overall-pass correctness findings'
status: In Progress
assignee: []
created_date: '2026-12-05T23:10:00Z'
updated_date: '2026-12-08T03:32:00Z'
labels:
  - correctness
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Correctness, robustness and maintainability findings from the Q25 audit's overall pass (Antigravity on 42cf9547). They are outside the security release gate; docs/security/audit-2026-12-05.md lists each with the hand check's verdict. Fix the confirmed ones, re-check the plausible ones, and note any that turn out wrong.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 AugLoop critique ranges can't panic the editor (#4: checked start+length)
- [ ] #2 RTCP interarrival jitter is computed per RFC 3550 when |D| < J (#9)
- [ ] #3 A failed WebRTC setup ends or reports the call instead of leaving it connected without media (#7)
- [x] #4 Outbox retry, 401 handling, lock-guard and ecs.rs config writes are fixed or rejected with notes (#6, #8, #33 outbox)
- [ ] #5 Call keep-alive and token refresh for long calls, SDES and renegotiation paths are fixed or rejected with notes (#12, #13)
- [x] #6 Trouter write errors and re-registration tokens are fixed or rejected with notes (#14)
- [x] #7 All-day events in cast_meetings and respond_mt are fixed or rejected (#15)
- [ ] #8 Video in RTL layouts is not mirrored (#16)
- [x] #9 The single-instance socket handover race and exit unlink are fixed or rejected (#18)
- [x] #10 TUI calls keep working after the first token expires (#19)
- [ ] #11 id: pane shadowing in ThreadsPane, SearchPreview and TabConversationPane is fixed (#20)
- [ ] #12 qmllint fails CI on a Qt version mismatch instead of passing silently (#22.3)
- [ ] #13 The aur job, compare-builds.sh and shell.nix issues are fixed or rejected (#23)
- [ ] #14 richtext.cpp, hfp_calls.rs, set_my_status and ka_sandbox time zone order are fixed or rejected (#25-#28)
- [x] #15 translation::language_code handles a non-ASCII first character (#29.1)
- [ ] #16 Reconnect, task-leak and audio-callback items (#30), much.rs decoder cap and HLS recursion (#10) are fixed or rejected
- [ ] #17 Test-coverage, qmllint-baseline, architecture and onboarding items (#21, #31, #32, #34, #36) have follow-up tasks or notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (PR #295, part b, chat, outbox, auth, Trouter and TUI):
- AC #1 (#4): editor::visible checks start+length with checked_add/get (test critique_ranges_past_the_text_are_dropped_not_panicked_on).
- AC #4: #6 manual Retry failure goes back to Error (a_retry_that_fails_again_can_be_retried); 401 forces oauth::refresh before its one retry (an_unauthorized_send_goes_again_with_a_renewed_token). #8 ecs licence saves go through oauth::save_license_details under REFRESHING + SESSION.commit (licence_details_are_kept_over_the_current_sign_in_only). #33 outbox: RunGuard frees running on any task end (a_run_frees_its_conversation_however_it_ends); arrived() takes one lock.
- AC #6 (#14): a failed Trouter reply fails the socket (reconnect), a frame already read first (a_reply_that_cant_be_sent_fails_the_socket); re-registration uses the current token, 3 attempts, then reconnect or retry in 60 s during a call, and the task is aborted with its session (re_registration_uses_the_current_token_and_tries_again).
- AC #7 (#15): calendar::event_instant reads floating all-day midnights in the local zone; used by cast_meetings, respond_mt and mt_start (all_day_events_read_as_local_days, all-day case in the respond net test).
- AC #9 (#18): launches claim the socket under an instance flock (FileLock::try_exclusive), retry a failed handover write until the lock frees (5 s), and only the owner removes the socket at quit/restart (launches_hand_over_under_the_instance_lock). Live on linuxlt: link handover, 3 concurrent launches, stale socket takeover, quit removes owned socket.
- AC #10 (#19): each TUI command gets TeamsClient::new() over the shared config cache (commands_use_the_tokens_stored_now); live TUI on linuxlt loaded teams/chats/messages.
- AC #14 (Rust part): #26 HFP per-bus errors logged, service continues (a_refused_update_is_logged_not_fatal); #27 failed Set status forgets LAST and reads presence back (a_failed_status_can_be_set_again); #28 already fixed by TASK-0578 (2cb6d99c: tzset/localtime_r before RLIMIT_NOFILE). richtext.cpp #25 is in PR (c).
- AC #15 (#29.1): language_code searches by char (language_codes test additions).
- AC #16 (non-calling): #30.1 editor backoff resets only after a 60 s session (sessions_closed_after_the_handshake_back_off); Compose Copilot drops a session that left a request unanswered. Editor read-idle timeout rejected: AugLoop gives no documented answer to our "~" ping, so an idle timer could reconnect idle sessions in a loop; half-open sockets still end when the 30 s ping write fails. #30.2 clip_mask stops feeding a dead worker (frames_stop_once_the_worker_is_gone).
- Not live-verified: Trouter re-registration (work TTL 24 h; OST Personal 1 / tpercp1 is locked by Microsoft, "show you are human", so its refresh token was refused and OST signed that profile out).

Built so far (PR #298, part c: QML, C++ front end, CI and tooling): AC #8 (RTL video unmirrored, CI pixel test), #11 (pane ids), #12 (qmllint --strict in CI fails on another version), #13 (aur gated on a published release, one pacman -Syu, compare-builds.sh ~/. names and extras; shell.nix rejected: 25.11 is a tag), #14's richtext.cpp part (clamped selection, per-run formatting, one undo step), #17's follow-ups TASK-0589 (#21), TASK-0590 (#31 rest), TASK-0591 (#32 rest); #31's small QML bugs, #32.4 ci_guard.sh, #34 Justfile and docs, #36 native.cpp fixed. AC checks and the full per-item notes land with PR (a).
<!-- SECTION:NOTES:END -->
