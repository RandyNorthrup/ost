---
id: TASK-1455
title: >-
  Calls: Unmute during a consult that asks for your agreement says why nothing
  opens
status: Done
assignee:
  - '@coverage-agent'
created_date: '2027-01-01T01:16:00Z'
updated_date: '2027-01-01T02:25:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While you consult someone (a second call, before a transfer) and that call's recording needs you to agree, OST keeps the mic off (TASK-1324): the question is asked only once the consult is the call the window shows. Pressing Unmute meanwhile does nothing and the window doesn't say why. The press should say it, and where you can agree.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Pressing Unmute in a consult whose recording needs our agreement shows a card in the call window: why the mic stays off, and that merging the calls lets you agree while ending the consult goes back to the first call. It goes once the mic is open, or the consult or the call is over
- [x] #2 The card is shown in a 1:1 call too and doesn't cover the consult's banner with the buttons it names
- [x] #3 Leaving during a consult tells the window that the consult is over, so the next call shows no banner of it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The press on Unmute is held back in `mute_to` (desktop/src/backend_calling.rs) by `consult_blocks`, as before (TASK-1324); it now sends `recordingConsentFailed(false, "consult")`, and RecordingConsent.qml shows the reason as its card (`heldBack`).
- CallWindow.qml shows that card in every call, also where no recording notice would be, below the consult's banner. It goes as the mic opens, `callConsultJson` empties or the call ends.
- `hang_up` reset the consult's state without publishing it; it calls `publish_consult` now.
- The card's text is OST's own (desktop/i18n/untranslated.txt); Teams has no wording for it. Its title is Teams' own text.
- Tests: tst_recording_consent_call_end.qml (words, when it goes) and tst_call_window_bound_rows.qml (shown in a 1:1 call, place under the banner), in Qt 6.10 and 6.11; each of these rules was red when taken out. What the press sends and what Leave publishes is read from the source (call_waiting.rs), not run.
- Checked at 04483ed1af: fmt, cargo check, all of the desktop's tests (2138 passed), clippy with and without the test harness.
- Not tried in a live call.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
While you consult someone in a call that needs you to agree to being recorded or transcribed, Unmute now says why your mic stays off and what you can do: merge the calls to agree, or end the consult to go back to the first call. The card is shown in a 1:1 call too, under the consult's banner, and goes once the mic is open or the consult or call is over. Leaving during a consult tells the window, so the next call shows no banner of the last one. Covered by QML tests in both Qt versions and by source checks in Rust; not tried in a live call.
<!-- SECTION:FINAL_SUMMARY:END -->
