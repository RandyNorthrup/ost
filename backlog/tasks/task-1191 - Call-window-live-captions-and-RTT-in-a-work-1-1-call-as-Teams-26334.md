---
id: TASK-1191
title: 'Call window: live captions and RTT in a work 1:1 call, as Teams 26334'
status: To Do
assignee: []
created_date: '2026-12-26T04:16:00Z'
updated_date: '2027-01-01T04:30:00Z'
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

Read live 2027-01-01 02:08-02:12 UTC (slot cb1231g, leg C; same two Teams, a work 1:1):
- Show live captions: no first-use question, no dialog. One POST to the recorder's command address: action "start", mode "transcription", processingModes ["closedCaptions"], actionParameters {correlationId, type "start"}; answer 200 {}. Then GET …/getUserTranscriptMeetingSettings. Only the one who turned them on sees them (the captions row has "Closed captions overflow menu" and "Hide live captions"); the other side's window shows nothing of it.
- Hide live captions (More > Language and speech): no request in the web part.
- Turn on RTT for this call: a dialog "RTT" / "RTT (real-time text) will be turned on for everyone in the call." with Cancel and Turn on. Then a pane "RTT" with "RTT (Real-time text) has been enabled by you for all participants throughout this call. All typed conversations in the RTT text box will be recorded, transcribed, and included in the transcript, in accordance with the Microsoft Privacy Statement." No web request at the press (it goes another way: Teams' calling stack, not seen by this capture). 27 s into the call the other side's window showed nothing of RTT yet.
<!-- SECTION:NOTES:END -->
