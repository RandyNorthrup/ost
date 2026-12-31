---
id: TASK-1324
title: >-
  Calls: a consult call takes its recording consent while it's a consult, and
  the window shows it when it becomes the call
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-27T16:57:00Z'
updated_date: '2026-12-28T10:21:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While a call is a consult (a second call placed to ask someone before a transfer), OST drops every event of that call before its recording consent is read: on_call_event in desktop/src/backend.rs returns for the consult's tag before consent_event. A recording that asks for consent and starts during the consult is then unknown to the call. Once the consult is merged, or takes over because the held call ended, the gate for the microphone, the camera and sharing stays open until that call's next update, and the window doesn't show that consent is wanted. The behaviour is older than #1139, which gives every other answered or joined call its consent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 While a call is a consult, the recording consent in its conversation and roster updates is applied to that call, the gate included: its microphone, camera and share stay shut if a recording asks during the consult. A test, red on the old code
- [x] #2 When the consult call becomes the shown call (merged, or because the held call ended), the window is told that call's own consent in the same step. A test for both ways, red on the old code
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
How it was checked: tests and drills only; not testable live. Microsoft's page for the calling policy (Set-CsTeamsCallingPolicy, updated 2026-12-09) says ExplicitRecordingConsent there isn't released yet and changes nothing when it's switched on. A consult call is a 1:1 call, so a recording in it doesn't ask today.

Conclusion of the calls agent, not a measurement: hard to hit in practice for now.

Before the next feature release: look at that page again. Once the setting works for 1:1 calls, #1 and #2 get a live check.

Open question for the source, no slot: can a consult's call become a group call that asks, for example when it's merged or someone is added?

2026-12-28: shipped in 0.6.11 (c204d0188 on its tag). The port to main is under way; nothing is ticked before it is there.

How it was checked (2026-12-27, on 0.6.x's code, TASK-1321 and TASK-1324 together): 29 tests passed, clippy clean, 15 of 15 drills red at their own assertions. The four source tests are red on the code before the fix.
- Tests and drills only, no live call.

2026-12-28: 0.6.12 is out. Since then a Yes to a recording counts only for the call it was given in; main has that since #1139.
- Limits of the tests above: the flag test's first call is an answered one. It checks that nothing holds the next click back and sets the flag itself. Hold together with a consent request was read, not tested.

On main with #1258 (2026-12-28), the port of 0.6.11's commit on top of #1139.
- #1: a consult's updates go to its call (consent_elsewhere), also what comes while it rings; an Unmute is held back while the consult asks (consult_blocks), and the first call's microphone is shut with it. Tests a_consults_recording_consent_is_taken_and_told_when_its_the_call (it reads the source) and a_consult_that_asks_leaves_the_first_call_no_open_mic (real microphone flags).
- #2: merged, or taking over because the held call ended, the window is told the call's own consent under the same lock (tell_stored_consent). The first of the two tests holds both ways.
Run p1321d at 5331b6dbe, the same commits before the rebase: clippy 3 ways without a warning, desktop 1730 and the engine's call tests 1753 passed, 0 failed. Seven faults for the consult (c1 to c4, c6 to c8), each red as predicted, among them the consult without its updates and each of the two ways without the window being told.
Not tried live, for the reason above: a recording in a 1:1 call doesn't ask today.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A consult call takes its own recording consent now, also while it rings, and the window shows it as soon as the consult becomes the call. While the consult's recording asks, neither its microphone nor the first call's can come on without your agreement. In 0.6.11, and on main with #1258.
<!-- SECTION:FINAL_SUMMARY:END -->
