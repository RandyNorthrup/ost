---
id: TASK-0906
title: >-
  Calls: a re-offer of ours that is never answered leaves the camera and Share
  stuck for the rest of the call (timeout; glare with the other side's re-offer)
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-19T09:34:00Z'
updated_date: '2026-12-19T14:40:00Z'
labels:
  - calls
  - video
dependencies: []
references:
  - https://github.com/RandyNorthrup/ost/pull/652#issuecomment-7864692940
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the 2026-12-19 08:45 UTC live check of #652 (leg DESK: Teams desktop 26334.1703.5459.7547 video-calls OST Test 3 on testpc1). OST's camera re-offer, sent 3.7 s after answering, got no answer for the rest of the call (no sdp-reanswer-theirs in the log), so Teams showed OST's avatar for 2.5 minutes; Teams' own first re-offer came about 50 s in, not at about 2 s as usual. In the code, webrtc_audio's pending_offer (our re-offer waiting for its answer) is cleared only by an answer (take_reoffer_answer) or a refusal or failed send (cancel_reoffer). There is no timeout, so when no answer comes, every later camera or Share change in that call fails with 'Another media change is still waiting for an answer', and the camera button stays stuck. When the other side re-offers while ours waits (glare), OST answers theirs from what was last negotiated, and ours is neither sent again nor dropped. Built so far: nothing (sync_unmixed_audio only defers its own re-offer while one is pending).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A re-offer of ours with no answer within the time Teams allows (from Teams' bundle) is dropped: what we send stays as negotiated, the camera or Share button works again, and the user is told as Teams tells them; an answer that comes after the drop changes nothing
- [x] #2 Glare: when the other side re-offers while ours waits, we answer theirs and then send ours again (as Teams does, from its bundle), so the camera or share starts when that answer comes
- [x] #3 Red drill: tests for both fail on the old code and pass with the fix
- [x] #4 Live: turning the camera on and off in a 1:1 with Teams desktop and in a call with Teams web still works (no regression)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- What Teams does (calling-pluginless bundle, Teams 26304 web build, its RenegotiationManager and call):
  - **Timeout:** its own re-offer starts a MEDIA_ANSWER timer of mediaAnswerTimeoutSec (35 s by default) once the request is out. When it runs out, handleMediaAnswerTimeout fails the renegotiation (TIMEOUT, MEDIA_FINAL_ANSWER_TIMEOUT 3105) the same way as a rejection: the FSM goes back to connected and the call's onMediaRenegotiationRejection runs. An answer that arrives later finds the FSM connected and is ignored. Teams doesn't match answers to offers by id either.
  - **Glare:** a re-offer that arrives while Teams' own waits moves its FSM to RENEGOTIATION_GLARE, and the incoming offer is still raised and answered. Teams' own offer fails with RENEGOTIATION_ERROR.glare, which sets retryOutgoingRenegotiation; once the other negotiation completes it renegotiates again (updateMediaModalities). enableGlareReconciliation is on, with renegotiationAttempts 3.
  - **Refusing for glare:** a re-offer Teams can't take while it renegotiates is refused with mediaNegotiationFailure GLARE_ERROR 491, MEDIA_GLARE_ERROR 3118, "NegotiationIsInProgress".
- Fix in webrtc_audio:
  - REOFFER_ANSWER_TIMEOUT is 35 s and GLARE_RETRIES is 3.
  - expire_reoffer(version) drops our re-offer only if it's still that one. cancel_reoffer returns what it was for. Both move the version on, so what we send next is newer than an offer that may still reach the other side.
  - answer_reoffer drops a re-offer of ours that waits, answers theirs (newer than ours), and keeps ours for take_glare_resend. note_glare does the same for a glare refusal. take_glare_resend gives up after GLARE_RETRIES in a row, and an answer resets the count.
  - incoming::reoffer_reply returns a ReofferRefused error; is_glare recognises 491, 3118 or the phrase.
- Fix in the desktop:
  - Every re-offer (MediaCall::offer_media_op, plus spatial audio's) gets a 35 s watch (watch_reoffer). If it's still unanswered then, reoffer_timed_out drops it as refused, lets go of a share capture that waited for it, and shows what a refusal shows: "The call didn't take your camera" or "... your screen". The camera and Share then work again.
  - After we answer their re-offer, resend_after_glare sends ours again. A glare refusal does the same: at once if their re-offer comes, otherwise after 2 s. After 3 tries it's given up as refused.
  - A refused camera no longer turns Share off (refusal_stops_sharing).
- Codex review of dbd3736e6, three findings, all fixed:
  - **Session-bound watches:** a watch is bound to a re-offer token that is never reused, so a new media session, whose versions start over, can't have its re-offer dropped by an old timer.
  - **Changes held behind a glare resend:** while a change dropped by glare waits to go again, other changes wait for it (reoffer refuses, as it does while one waits for its answer). An answer then resets only the glare count, so a share can't be silently abandoned for a camera change.
  - **Capture released:** a glare resend of a share that fails to go out lets go of its waiting capture on that call.
- A held call also drops a change that glare deferred, so it can't turn the camera back on after the hold.
- Not matched exactly:
  - The text shown is OST's existing refusal text. Teams' strings for a camera that doesn't start ("We couldn't start video", "Couldn't turn on your camera") weren't traced to this path.
  - A late answer that arrives while a newer re-offer of ours waits is taken as that one's answer, as Teams' FSM would take it.
- Live, 2026-12-19 14:05–14:11 UTC: OST test3 ran the f7e3614ff release harness on testpc1 WSL (D3D12), with a test clip as camera; the binary was checked by its BUILD line and a log string only this code has.
  - **Teams desktop 26334.1703.5459.7547 (test2) video-called OST.** The camera went on, off and on again.
    - Each of OST's 3 re-offers was answered in 1.4 s.
    - The camera's first frame came 0.06–0.09 s after each "on" answer, and "media changed" shows the turn each time.
    - The 5 re-offers Teams desktop sent in the leg were answered as before.
  - **OST called Teams web 2026.12.14.2 (Chrome 159, test1)** with the same three turns, each answered in 0.5–0.65 s. Teams web's getStats showed:
    - 640x360 at 15 fps while the camera was on;
    - frames stopping at the off turn (14:09:56) and resuming at the next on turn (14:10:20);
    - no freezes.
  - **No timeouts or glare in either leg:** no "re-offer: no answer", no glare lines, no "still waiting" errors and no re-offer warnings.
  - The 35 s path and glare are covered by the unit tests and their red drill.
  - Share wasn't driven live, because WSLg has no ScreenCast portal for an unattended pick.
  - Logs: testpc1 /home/ost/live-logs-1215/r906.log.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A camera or Share re-offer of ours that the other side never answers is dropped after 35 s, as Teams does (mediaAnswerTimeoutSec). The window then shows a refusal, and the camera and Share buttons work again instead of failing for the rest of the call with "Another media change is still waiting for an answer".

Glare follows Teams too. If the other side re-offers while ours waits, theirs is answered and ours goes again afterwards. A glare refusal (491 / 3118 / NegotiationIsInProgress) sends ours again as well. Either way it goes again at most 3 times, then is given up as refused.

Timeout watches are bound to a token that is never reused. Other changes wait behind a glare resend. A held call drops a deferred change. A refused camera no longer turns Share off.

Unit tests cover all of this, and a red drill shows each new test failing on the old code. Live, the camera went on, off and on in a Teams desktop 1:1 and a Teams web call, with every re-offer answered and no regressions.
<!-- SECTION:FINAL_SUMMARY:END -->
