---
id: TASK-0569
title: 'Q25 audit: overall-pass correctness findings'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-05T23:10:00Z'
updated_date: '2026-12-08T07:19:00Z'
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
- [x] #2 RTCP interarrival jitter is computed per RFC 3550 when |D| < J (#9)
- [x] #3 A failed WebRTC setup ends or reports the call instead of leaving it connected without media (#7)
- [x] #4 Outbox retry, 401 handling, lock-guard and ecs.rs config writes are fixed or rejected with notes (#6, #8, #33 outbox)
- [x] #5 Call keep-alive and token refresh for long calls, SDES and renegotiation paths are fixed or rejected with notes (#12, #13)
- [x] #6 Trouter write errors and re-registration tokens are fixed or rejected with notes (#14)
- [x] #7 All-day events in cast_meetings and respond_mt are fixed or rejected (#15)
- [x] #8 Video in RTL layouts is not mirrored (#16)
- [x] #9 The single-instance socket handover race and exit unlink are fixed or rejected (#18)
- [x] #10 TUI calls keep working after the first token expires (#19)
- [x] #11 id: pane shadowing in ThreadsPane, SearchPreview and TabConversationPane is fixed (#20)
- [x] #12 qmllint fails CI on a Qt version mismatch instead of passing silently (#22.3)
- [x] #13 The aur job, compare-builds.sh and shell.nix issues are fixed or rejected (#23)
- [x] #14 richtext.cpp, hfp_calls.rs, set_my_status and ka_sandbox time zone order are fixed or rejected (#25-#28)
- [x] #15 translation::language_code handles a non-ASCII first character (#29.1)
- [x] #16 Reconnect, task-leak and audio-callback items (#30), much.rs decoder cap and HLS recursion (#10) are fixed or rejected
- [x] #17 Test-coverage, qmllint-baseline, architecture and onboarding items (#21, #31, #32, #34, #36) have follow-up tasks or notes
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

Part c verdicts in full (PR #298):
- AC #8 (#16): fixed. i18n.cpp RtlLayout counter-mirrors VideoFrame, and ControlCapture maps clicks through the frame's own coordinates. The green-screen colour picker does the same (Codex P2). Tests: --video-item-test-rtl (CI step "Video tiles read unmirrored right to left") and rtl_checks_move_with_their_tiles.
- AC #11 (#20): fixed. The roots are now threadsPane, searchPreview and tabConversation, and the 46 "member not found on type bool" findings are gone. The baseline was regenerated with qmllint 6.10.2.
- AC #12 (#22.3): fixed. qmllint.py --strict fails on any qmllint version other than the baseline's. lint.sh passes --strict when CI=true; local runs with another Qt only warn.
- AC #13 (#23): fixed or rejected.
  - aur: fixed. It runs only when the release job published the release (new `published` output), and does one pacman -Syu.
  - compare-builds.sh: fixed. It matches ~ and . in .deb names, and fails on extra files other than .buildinfo/.changes (test compare_builds.test.mjs).
  - shell.nix: rejected. nixpkgs 25.11 is a release tag (871b9fd2), not a branch, so the URL and sha256 are stable; a comment says so.
- AC #14 (#25): richtext.cpp fixed. ost_rich_apply clamps the selection once; size/colour/code/clear/heading changes go per run, not per UTF-16 unit, so emoji aren't split and it's about 17x faster on 60k characters (48.6 ms to 2.8 ms). Auto-detected code languages join the typing's undo step. Test: rich_text.rs formatting_commands.
- AC #17: follow-ups TASK-0589 (#21 Backend split, coverage exclusion, harness objects in Main.qml), TASK-0590 (the rest of #31) and TASK-0591 (the rest of #32).
  - #31, fixed: FileViewer closeHover, DetailsPane numbered loads and modelData, PreJoin modelData, MeetingForm weekday case and dates with times.
  - #31, rejected: message_date future-as-weekday is Teams' rule (TASK-0450); CallsView's window is Teams' measured rule; TitleBar.presenceKind only gets the status menu's keys.
  - #32.4: ci_guard.sh fails on a crash or hang at exit (ci_guard.test.mjs). The fuzz patch and lockfile were already fixed by TASK-0562.
  - #34: fixed. Justfile build-desktop/run-desktop; test and lint-rust match CI; docs/desktop.md apt and Arch lines are complete; CI's doc check reads the apt line.
  - #36: fixed. layer_shell() refuses GNOME-family desktops; OST_DUMP_BADGE works only in test-harness builds.

Part a, calling and media (PR #302):
- AC #2 (#9): fixed. update_jitter keeps RFC 3550 A.8's integer form (16*J, so it falls again when |D| < J) and compares transit times modulo 2^32; the first packet is an Option rather than transit 0. is_rtcp_packet takes 200-207 (RTPFB, PSFB, XR).
  - Tests: jitter_falls_back_when_the_difference_is_below_the_estimate, jitter_follows_the_rfc_formula_and_ignores_timestamp_wrap, rtcp_feedback_and_extended_reports_are_rtcp.
  - No production path calls update_jitter: WebRTC sender reports carry no report block, and call health has its own f64 estimate, which was right.
- AC #3 (#7): fixed.
  - An incoming WebRTC or meeting-offer answer whose media fails (ICE, DTLS, fingerprint, SRTP) hangs up the leg and fails with "The call's media couldn't connect: ..." (end_if_media_failed). The desktop shows it and ends the call UI.
  - A placed call or join whose media fails, or whose answer has SDP without DTLS-SRTP, is left and fails the same way. An acceptance with no SDP at all is kept as before.
  - Test: a_call_whose_media_failed_is_hung_up_and_the_answer_fails.
  - Live on linuxlt (OST Test 3 calling OST Test 2, with non-DNS UDP dropped for one OST's cgroup by nft):
    - Caller logged "DTLS handshake timed out", hung up the leg (202) and ended with the message.
    - Callee logged "ICE found no path to the caller", answer failed, call UI ended.
- AC #5 (#13): fixed.
  - The keep-alive is an AbortOnDrop owned by the answer from its start. It sends the stored Skype token, renewed when due (live_skype_token), renews the token after a 401, and stops on 404/410.
  - OutgoingCall and KeptConversation requests use the stored token while it's valid (current_skype_token).
  - Test: keep_alives_use_the_stored_token_and_stop_once_the_leg_is_gone.
  - Live: a 10-minute 1:1 call stayed connected; the first keep-alive (600 s cap) returned HTTP 202.
- AC #5 (#12): SDES fixed; renegotiation fixed, with one part rejected.
  - SDES: the answer is written after binding its sockets, so it names their ports and a host candidate (it said m=audio 0). The dead relay candidate is gone (its TurnClient was dropped at once). A refused media answer fails the answer; a failed audio session ends the call.
  - Renegotiation: a 1:1 newOffer now answers the offered video as the first answer does, and the new session's E2EE is set from its answer (test a_new_offer_in_a_one_to_one_call_keeps_its_video).
  - Rejected: moving an active share to the new session. The desktop's share watcher already offers sharing again after the move (backend.rs).
  - Teams always offers DTLS, and research runs saw Teams end SDES answers with 406/4122, so SDES stays a fallback.
- AC #16 (#30.3, #30.4, #10): fixed or rejected.
  - #30.3: WebRtcAudioSession's Drop aborts the screen forwarder. CameraFeedRust has a Drop that cancels an open, closes the camera and clears its frame (test a_dropped_feed_leaves_no_frame_behind).
  - #30.4 fixed: device opens wait for the open's own result, up to 3 s, instead of a fixed 100 ms, so slow headset opens aren't missed and quick ones no longer wait (test a_slow_device_open_is_waited_for).
  - #30.4 rejected: "lock().unwrap() in RT callbacks". Those locks are poison-safe and short; try_lock would drop audio.
  - #10: x-much2 decoders are capped at 32 (the speaker heard longest ago gives way), with 16 decoded per packet (speakers_are_capped). Live: a Meet now with OST_OFFER_MUCH=1 negotiated x-much2 (pt=113); no second talker was available.
  - HLS: recursion was already one level (TASK-0571). The sniff now asks for bytes=0-4095 and reads 4 KiB (net::read_head, test a_head_is_read_without_the_rest).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
All 17 criteria are done across three PRs: #295 (chat, outbox, auth, Trouter, TUI and the desktop's instance socket), #298 (QML, the C++ front end, CI and tooling) and #302 (calling and media). Each confirmed finding has a fix with a regression test. The rejected ones have written reasons: shell.nix's tag, the editor's read-idle timer, moving a share across a media move, try_lock in the audio callbacks, and three QML date and presence rules that match Teams. Follow-ups: TASK-0589, TASK-0590, TASK-0591. Checked live on linuxlt with OST Test 2 and Test 3: a 10-minute 1:1 call with keep-alives, media failure ending both sides of a call, x-much2 negotiation, the instance handover, the TUI, RTL video and the threads pane. Not checked live: a call outlasting its token, Trouter re-registration (the personal test account is locked), and an SDES-only caller.
<!-- SECTION:FINAL_SUMMARY:END -->
