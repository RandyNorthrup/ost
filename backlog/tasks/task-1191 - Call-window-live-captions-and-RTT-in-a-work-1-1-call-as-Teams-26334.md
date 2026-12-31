---
id: TASK-1191
title: 'Call window: live captions and RTT in a work 1:1 call, as Teams 26334'
status: To Do
assignee: []
created_date: '2026-12-26T04:16:00Z'
updated_date: '2026-12-31T02:01:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334 offers More ▸ Language and speech ▸ (Show live captions Alt+Shift+C, Turn on RTT for this call) in a 1:1 audio call between two work accounts (cb1226s leg A, 2026-12-26 02:40 UTC). OST shows Language and speech, live captions and RTT only in meetings and group calls (src/calling/ubar.rs), where the meeting's recorder gives the captions and RTT goes on the meeting's data channel; a peer-to-peer call has neither. How Teams does them in a 1:1 call isn't known. The work starts with a capture of Teams doing it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's requests for live captions on and off and for RTT in a work 1:1 call are captured and written into the spec, with any first-use question and what the other side sees
- [ ] #2 OST's More in a work 1:1 call has Language and speech ▸ (Show live captions, Turn on RTT for this call) where Teams does, and each works against Teams
- [ ] #3 A unit test for the 1:1 rule and a red drill by name
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read live 2026-12-29 03:37 UTC (slot w1229, leg M, Teams 26334 on winpc, a work 1:1): More's Language and speech holds two items, Show live captions (Alt+Shift+C, closed-captions-button-off) and Turn on RTT for this call (real-time-text-button-off), both off. Not pressed.
#1 (the requests, a first-use question, what the other side sees) is booked for 2027-01-01 02:00 UTC (slot cb1231g).
<!-- SECTION:NOTES:END -->
