---
id: TASK-0502
title: 'Call waiting: a second call rings while in a call or meeting, as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T12:59:00Z'
updated_date: '2026-12-04T16:11:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0481 (2026-12-03). Teams desktop (ost-test1 on testpc1, in a 1:1 call with OST Test 3) shows a second incoming call as a toast over the call ("OST Test 2 is calling you", Accept / Decline) and keeps the call window as it is; if the caller gives up, Activity gets the missed call. OST (since TASK-0481) leaves the current call's window alone and doesn't show the second call at all while it rings; the service still reports it missed in Activity (an activity push "missedCall" arrived). Built so far: the busy check (CallSlot::busy) and the unanswered-while-busy bookkeeping in desktop/src/backend.rs (TASK-0481).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A second incoming call while in a call or meeting rings with Teams' incoming-call toast, over the current call
- [x] #2 Accept holds the current call (or leaves a meeting as Teams asks) and answers the second; Decline ends only the second
- [x] #3 If it rings out, the current call is untouched and the missed call shows in Activity
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams desktop call waiting (1:1 call and meeting): toast, Accept, Decline, ring out.
2. OST: ring a second call as a waiting call toast over the call; Accept holds the call/meeting and answers; Decline declines only it; ring-out clears the toast.
3. Restore the held call (on hold) when the second call ends.
4. Check side by side with Teams desktop.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-03 measured Teams desktop on testpc2 (OST Test 2): in a 1:1 call with OST Test 3, a call from OST Test 1 rings with the usual toast (its own window 372x252 at the primary screen's bottom right: Accept with video / Accept with audio / Decline call). Accept: the first call goes On Hold (Resume button; the other side shows On hold) and the second opens in its own window; when the second ends the first stays on hold. Decline: the first call untouched, Hold still offered (not held); the caller reached voicemail. In a Meet now meeting: Accept puts the meeting On hold (Resume) and opens the call. Screenshots: waiting-toast.png, waiting-after.png, meeting-after-second.png (scratch).

- Built: desktop/src/call_waiting.rs (+ hooks in backend.rs: the busy incoming call rings as the waiting call, its end and the held call's end, the restore on the second call's end or Leave), NotificationBanners' call card as the waiting toast (Main.qml), harness RC commands acceptwaiting / declinewaiting.
- Live (b11, 19:17-19:21 UTC; evidence docs/qa/call-waiting/ost-call-waiting.txt): OST Test 3 in a 1:1 call with Teams desktop (OST Test 2), OST Test 1 calls: the toast shows over the call; Accept puts the call on hold (Hold 202, holdCompletion) and answers the second; Leave on it brings the held call back, on hold (held=true), and Resume resumes it (Resume 202); Decline ends only the second (the call stays connected, not held); unanswered, the toast goes and the call is untouched.
- Found and fixed while testing: the second call's conversationEnd (untagged, no call id) ended the restored call; its ends are now its own (left_calls, and untagged ends without a call id for 30 s after the restore).
- Not run live: Accept while in a meeting (implemented as a local hold of the meeting, as the breakout code does, since the service's hold is for 1:1 calls; Teams desktop shows the meeting "On hold" with Resume). Differences: OST has one call window (Teams opens the second call in its own); an unanswered waiting toast goes at OST's 60 s ring time, Teams' when the caller reaches voicemail (about 30 s).

- Codex review fixes (after the live run): the first call is held locally whatever the hold request says; its camera and screen stop under the call lock; a held meeting lets go of its videos and presentation (asked again on the way back); its mic state and give / take control peer come back with it; a failed answer goes back to it; its re-offers are answered by its own media; its end is matched by call id or callback tag; the echo canceller survives either call ending; a call held only locally resumes locally. These came after the b11 live run and were not re-run live.

- After review (not re-run live): no switch while consulting, in a breakout room or returning from one; the held call keeps its roster, recorder state, recording consent (its gate holds again on return, TASK-0513), control peer, chat thread and its own re-offers, captions and real-time text; a held call's received video isn't published; parking or transferring the second call returns to the held one. Still to do live: the meeting case (Accept over a meeting) and a re-run of the 1:1 case on the final build.

- Structural fix (after #200): one owner check (call_waiting::held_event, at the top of on_call_event) gives the held call every signaling event of its own, told by callback tag, else call id, else (an answered 1:1 call) its other side's end or a roster naming only them; re-offers, end, roster, recorder state, server mute and recording consent go to it there, the rest is dropped. The per-handler hooks (held_roster, held_processing, held_recording_consent, held_server_mute, answer_held_renegotiation, the held part of ended) are gone. Media events of the held call are held at the media (set_held). The mixer peer roster for give / take control is kept with the held call.

- 2026-12-04, live on the final code (docs/qa/call-waiting/ost-call-waiting.txt, last section): toast and ringer over a 1:1 call with Teams 26304; Accept holds the call (202) and answers the second, the held call's re-offers and roster go to it (single owner check), the second caller's hang-up brings the held call back on hold, Resume (202); Decline ends only the second. Not run live: Accept over a meeting (the meeting is held locally, the same path otherwise).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Call waiting as Teams desktop does it: a second call rings with the usual toast (and ringtone) over a call or meeting; Accept holds the call and answers the second, Decline ends only the second, and when the second call ends the window goes back to the held call, on hold, with Resume.

- desktop/src/call_waiting.rs: the toast, accept / decline, hold (the service's for 1:1 calls, local for meetings, the media's own hold either way), restoring the held call (from the call itself: a meeting's window rebuilt as a joined meeting's), and the end and late-callback handling.
- One owner check (held_event, at the top of on_call_event) gives the held call every signaling event of its own (tag, call id, or its 1:1 other side): re-offers, end, roster, recorder, server mute, recording consent, capability, content sharing; media events of a held call are held at the media.
- No switch while consulting, in a breakout room, returning from one, or in a meeting's lobby.
- Live: 1:1 call with Teams desktop, accept / back / resume / decline, on the final code. Not live: accept over a meeting.
<!-- SECTION:FINAL_SUMMARY:END -->
