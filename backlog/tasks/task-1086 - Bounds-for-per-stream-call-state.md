---
id: TASK-1086
title: Bounds for per-stream call state
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-24T09:35:00Z'
updated_date: '2026-12-28T10:45:00Z'
labels:
  - calls
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Some state a call keeps per media stream or per data channel peer has no fixed upper size. Give each a bound, so a call holds a known amount of it however its media arrives.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each kind of per-stream or per-peer call state has a stated upper bound
- [ ] #2 Unit tests count each bound and use no wall-clock waits
- [ ] #3 The fuzz targets that reach this state assert the bounds, not only the absence of a crash
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27: a first part shipped in 0.6.10. The port to main is under way; nothing is ticked before it is there.

- Live text: 2,000 characters a line, 100 lines. Live transcript: 4,000 characters a row, 200 rows from a 1:1 call's data channel (558c797f3).
- A peer's certificates in the DTLS handshake: 32 KB (ca1dcbee0).
- Streams a peer opens on a data channel: 16; one more ends the channel, the call goes on (0147960f8).
- #1: open until every kind of per-stream and per-peer state is listed with its bound.
- #2: tests for these bounds are in 0.6.10: a_line_keeps_what_teams_lets_anyone_type, a_new_line_takes_the_place_of_an_ended_one, a_live_rows_strings_are_kept_up_to_a_length, a_certificate_list_is_taken_up_to_the_limit_and_refused_past_it, a_peers_streams_up_to_the_limit_are_read_and_ours_goes_on, one_stream_more_than_the_limit_ends_the_channel. Not yet checked for wall-clock waits.
- #3: open. 0.6.10 changed no fuzz target.

Built so far (#1213): the part shipped in 0.6.10, ported to main.

- The same bounds as above, and the certificate check in a call: the fingerprint in the call's setup alone decides, OpenSSL no longer builds a chain whose result was ignored.
- Captions and transcript take in new text once a frame at most; a closed transcript pane is neither written nor read.
- Tests on main 65f3c5324 together with #1211: teams-cli 5133 passed, ost-desktop 1612, ost-vfx 156, none failed. CI, CodeQL and Coverage passed at dc4df39e4.
- Red drills, both as predicted: live rows never counted as the other side's turn words_say_whether_a_1_1_calls_other_side_sent_them red; a certificate limit of 8 KB doesn't compile.
- Not tried in a live call on main. #1, #2 and #3 stay open for the reasons above.

Parked (2026-12-28): the branch parked/task-1086-fuzz (79519f3254, one commit on main 4357cabced) has a fuzz target for the call's data channel (data_channel), its seeds and the replay test. It asserts the stream and message limits, so it is a part of #3. Before a pull request: build the target, replay the seeds, and give #3's other state (live text, transcript rows, certificates) the same.
<!-- SECTION:NOTES:END -->
