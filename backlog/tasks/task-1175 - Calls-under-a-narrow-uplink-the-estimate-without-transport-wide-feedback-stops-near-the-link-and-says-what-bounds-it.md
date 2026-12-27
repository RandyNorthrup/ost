---
id: TASK-1175
title: >-
  Calls: under a narrow uplink the estimate without transport-wide feedback
  stops near the link and says what bounds it
status: In Progress
assignee:
  - '@th3noname'
created_date: '2026-12-25T23:26:00Z'
updated_date: '2026-12-27T15:44:12Z'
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
<!-- SECTION:NOTES:END -->
