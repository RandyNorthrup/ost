---
id: TASK-1175
title: >-
  Calls: under a narrow uplink the estimate without transport-wide feedback
  stops near the link and says what bounds it
status: In Progress
assignee:
  - '@th3noname'
created_date: '2026-12-25T23:26:00Z'
updated_date: '2026-12-28T12:56:00Z'
labels:
  - calls
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a 1:1 call with Teams desktop (REMB, no transport-wide feedback), PR #860's send-side estimate is min(Teams' REMB, a cap from receiver-report loss). Live on 2026-12-25 (OST sending a busy 960x540 picture, the uplink limited to 1500 kbit/s): the estimate fell 4000 -> ~85 kbit/s (the 80 kbit/s floor) within 15 s and climbed back at 5 % per report, so video stayed at 320x180 for over a minute on a 1500 kbit/s link (medians 434 and 142 kbit/s over 90 s). That is worse than Teams.

From the review of #860 (send_bwe.rs and webrtc_video.rs at 99bc63826):
- A: nothing logs the REMB value, the report cap, or which of them bounds the estimate.
- B: the report-loss cuts compound: each lossy report (one per 0.9 s) cuts from the estimate that already holds the last cut, while the queue still drains what was sent at the old rate (send_bwe.rs report_loss).
- C: a 1:1 sender, once it follows the estimate, follows every later one too, also a REMB that doesn't hold (EstimateCap::follows); against Teams desktop that is within 5 s of the answer, so remb_holds decides nothing after that.
- D: a falling REMB doesn't start a new REMB run, so a ramp after a drop counts as steady (note_remb).
- E: the last REMB bounds the estimate for the rest of the call, also after transport-wide feedback took over (estimate_bps).
- F: with transport-wide feedback negotiated but never sent, probes go out that nothing measures (probe_due).

B and A are the core. th3noname takes it (#860, 2026-12-25); we run #3 live for them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A report-loss cut waits until the one before it has taken effect (or cuts from the rate actually sent); a test with a synthetic loss burst behind a 1500 kbit/s link shows the cap stopping above about 700 kbit/s
- [x] #2 A debug line on each change of the estimate names the REMB, the report cap and which of them bounds it
- [ ] #3 Live, the same runner (a 1:1 call to Teams desktop, OST's uplink limited to 1500 kbit/s): the estimate stays above about 700 kbit/s and is back near the link within 15 s
- [x] #4 C to F of the description each fixed with a test, or answered in the notes with the reason it stays
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- B and A: see the commit (a cut from the rate sent, waiting for the one before it; `send estimate` debug line on a move of 5 % or a change of bound).
- C stays: once a 1:1 sender follows the estimate it follows it down too, on purpose. The floor only decides when following starts (a REMB still ramping from the peer's start would otherwise hold it); after that a REMB is the peer's measurement, and a sender that stopped following a low one would push into a link the peer says is full. libwebrtc senders always follow REMB.
- D stays: a run is measured from its first REMB, so REMBs that swing under that level (Teams' do: `a_one_to_one_camera_follows_a_remb_that_stays_low`) count as steady. Lowering the run's level on a fall broke that test, as a swing back up then started a new run. A ramp after a drop stays under a level the link has already carried, and once the sender follows (C) `remb_holds` no longer decides anything.
- E fixed: with transport-wide feedback going on, a REMB older than REMB_STALE (5 s) stops bounding the estimate; one still sent stands.
- F fixed: once a probe went unanswered before any transport-wide feedback came, none goes until some has.
- AC #3 (live) is still open.

- AC #2: logged on a move of 5 % or a change of bound, not on every change: with transport-wide feedback that would be about 10 lines a second.
- A sender under ALR_RATIO of the estimate gets the first report-loss cut and no more until it sends near the cap (loss on a link it barely uses isn't its own).

Live, 2026-12-28 12:29-12:40 UTC (#3): OST (release test harness of #1148's head 2bef0bedb, OST Test 3, linuxlt) video-calls Teams desktop 26334.1708.5530.6563 (OST Test 5), direct on the LAN, 1280x720 snow as the camera, only OST's upload to that PC limited (htb, 200 ms queue).
- 1500 kbit/s, #1148: the estimate fell from 4000 to 415 kbit/s 2.3 s after the limit; its median from +15 s on was 599. Not met (above about 700, near the link within 15 s).
- 1500 kbit/s, main 6c2e37b77, read for comparison: down to 174 at +17.8 s, median 310, the picture at 320x180.
- 400 kbit/s, 640x360 camera, #1148: the estimate came down to 253-310 within 2 s and stayed; 87 % of the packets were still dropped in the last 20 s.
Why neither leg can judge the estimate alone: the encoder didn't keep to its rate on that picture. It sent 18.3 Mbit/s at 960x540 (target 1125 kbit/s), 5.0 Mbit/s at 640x360 (435-575) and 4.6 Mbit/s at 480x270 (about 160): OpenH264 stops at QP 42 (it has a task of its own, high, which names this one). So the link stayed flooded: 73 % of the packets dropped in the last 20 s behind 1500 kbit/s. On main the lower estimate took the picture to 320x180, where the encoder kept to its rate (0.18 Mbit/s), and the drops ended.
So a busy picture behind a narrow uplink floods it for longer with #1148 than without, until the encoder keeps to its rate.
The limit and the timer were taken off and read back; speakers muted before and after.

#3 stays open. #1148 waits for that task (the encoder keeps to its rate on a busy picture); then both legs run again with a picture whose rate the encoder keeps, tried out offline first.
<!-- SECTION:NOTES:END -->
