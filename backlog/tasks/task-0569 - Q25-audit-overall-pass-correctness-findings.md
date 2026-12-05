---
id: TASK-0569
title: 'Q25 audit: overall-pass correctness findings'
status: To Do
assignee: []
created_date: '2026-12-05T23:10:00Z'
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
- [ ] #1 AugLoop critique ranges can't panic the editor (#4: checked start+length)
- [ ] #2 RTCP interarrival jitter is computed per RFC 3550 when |D| < J (#9)
- [ ] #3 A failed WebRTC setup ends or reports the call instead of leaving it connected without media (#7)
- [ ] #4 Outbox retry, 401 handling, lock-guard and ecs.rs config writes are fixed or rejected with notes (#6, #8, #33 outbox)
- [ ] #5 Call keep-alive and token refresh for long calls, SDES and renegotiation paths are fixed or rejected with notes (#12, #13)
- [ ] #6 Trouter write errors and re-registration tokens are fixed or rejected with notes (#14)
- [ ] #7 All-day events in cast_meetings and respond_mt are fixed or rejected (#15)
- [ ] #8 Video in RTL layouts is not mirrored (#16)
- [ ] #9 The single-instance socket handover race and exit unlink are fixed or rejected (#18)
- [ ] #10 TUI calls keep working after the first token expires (#19)
- [ ] #11 id: pane shadowing in ThreadsPane, SearchPreview and TabConversationPane is fixed (#20)
- [ ] #12 qmllint fails CI on a Qt version mismatch instead of passing silently (#22.3)
- [ ] #13 The aur job, compare-builds.sh and shell.nix issues are fixed or rejected (#23)
- [ ] #14 richtext.cpp, hfp_calls.rs, set_my_status and ka_sandbox time zone order are fixed or rejected (#25-#28)
- [ ] #15 translation::language_code handles a non-ASCII first character (#29.1)
- [ ] #16 Reconnect, task-leak and audio-callback items (#30), much.rs decoder cap and HLS recursion (#10) are fixed or rejected
- [ ] #17 Test-coverage, qmllint-baseline, architecture and onboarding items (#21, #31, #32, #34, #36) have follow-up tasks or notes
<!-- AC:END -->
