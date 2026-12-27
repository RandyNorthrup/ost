---
id: TASK-1086
title: Bounds for per-stream call state
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-24T09:35:00Z'
updated_date: '2026-12-27T23:27:00Z'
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
<!-- SECTION:NOTES:END -->
