---
id: TASK-0539
title: 'Live smoke test of PR #223''s lint fixes; OpenSSF silver/gold answers'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T20:03:00Z'
updated_date: '2026-12-04T21:55:00Z'
labels:
  - testing
  - security
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PR #223 (TASK-0526..0528) renamed duplicate QML ids, removed unused imports, renamed MeetingForm's recurrenceChanged property (it hid the recurrence change signal) and limited OneDrive/SharePoint Open in app to an allowlist of file types, none of it clicked through live. Check it in a release build of main against the commit before it, fix what regressed, and bring the OpenSSF page and form up to date (coding_standards_enforced, build_repeatable, input_validation, build_reproducible, crypto_used_network after TASK-0467).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The calendar, find, open-chat, keyed-update, menu-keys and flyouts harness checks print the same results on main as on the commit before #223, with no new QML warnings
- [x] #2 A meeting with a weekly recurrence is created from MeetingForm and a change to its recurrence is sent and applied (then deleted)
- [x] #3 Open in app opens an allowed OneDrive file type and refuses a disallowed one (.sh) with the message; the test file is deleted
- [x] #4 The OpenSSF page and form answer coding_standards_enforced, build_repeatable, input_validation, build_reproducible and crypto_used_network with evidence
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Release harness builds of main and of 914312ba (before #223); run calendar, find, open-perf (open-chat), open-perf-keyed, menu-keys and flyouts on linuxlt as test2 and diff the results and QML warnings.
2. Recurrence: --cal-schedule with a weekly repeat, then --cal-repeat to change its days (Edit series), then delete.
3. Open in app: a harness (--open-in-app-test) on an allowed file and an uploaded .sh, deleted afterwards.
4. OpenSSF doc row for crypto_used_network; the form at bestpractices.dev.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Release harness builds: main d98cad42 (+ this branch's harness additions) and 914312ba (the parent of #223), linuxlt (Qt 6.10.2), profile test2 unless noted.

- find (--find-test --open-chat=<OST group test> --find=OST): FIND lines identical.
- open-chat (--open-perf=<group>,<1:1>,48:notes, 2 rounds): OPENPERF loaded/done identical.
- keyed-update (--open-perf-keyed --open-perf-own): same lines (reaction shown, 6 of 6 delegates kept, scroll kept, own message sent/edited/deleted); both runs end at the 400 s timeout after "own deleted".
- menu keys: main 1 failure, "a chat with a message to open the menu of" (test2 data). The first pre run had 7 more on the first test menu; a rerun of pre gave the same single failure, so those were flaky.
- flyouts: 0 failures on both; only object addresses and an event tile's y (calendar data) differ.
- calendar (--calendar-test): pre's first run hit HTTP 429 (MailboxConcurrency); on the rerun both print "created false ... status Scheduled": the check reads calendarJson 8 s after the request. Same on both.
- QML warnings: every log of both builds has exactly one, AudioRecapPlayer.qml:34 "Duplicate signal name" (qt.qml.invalidOverride), present before #223. No ReferenceError, "is not defined" or TypeError in any run.

- Recurrence (MeetingForm): test2's profile has no browser sign-in (no auth_flow teams-web), so the update failed there with "Embedded apps' tokens need the browser sign-in". As test3: --cal-schedule weekly on Monday 12/7..12/31 (scheduled, occurrence), then --cal-repeat "|2,4": the form showed "Occurs every Tuesday and Thursday", recurrenceEdited true, the Edit series dialog opened, update ok. Reopened: "Occurs every Tuesday and Thursday starting 12/8/2026 until 12/31/2026". Series deleted for test2 and test3; month view of December shows none left.
- Open in app (test3, --open-in-app-test): an uploaded .txt opened (local copy handed to xdg-open, Sublime Text opened it; closed again). An uploaded .sh was refused: notice "The file couldn't be opened: This file can't be opened in an app. Download it to open it." Both files deleted (OneDrive recycle bin).

- Harness bugs found: cal-norepeat logged f.recurrenceChanged (now the signal) instead of recurrenceEdited. New: --open-in-app-test, --cal-delete (test clean-up).
- crypto_used_network: no plain-text protocol left (HTTPS clients https_only, Trouter wss only since TASK-0467, SDES-SRTP media, loopback-only HTTP listeners). Silver row and gold row now Yes; gap row removed. calling/outgoing.rs still builds three plain reqwest clients for fixed https addresses (noted by #223), not a plain-text protocol.
- bestpractices.dev 17461: coding_standards_enforced, build_repeatable, input_validation, crypto_used_network (silver) and build_reproducible (gold) set Met with evidence. Silver 91% -> 96%, gold 39%.

- Codex (PR #233): the Open in app driver could delete a namesake in My files (uploads are renamed on conflict). It now refuses to upload over a namesake and deletes only the item it uploaded, by id. Live: .sh rerun (refused, deleted), namesake refusal with Attachments.
- --cal-delete now waits up to a minute for the calendar to load the events and no longer falls into the default view sequence. Live: a single test3 meeting scheduled, deleted in week view, none left in December's month view.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Live smoke test of PR #223 (TASK-0526..0528) found no regression.

Results (release harness builds, main d98cad42 against 914312ba, linuxlt):
- find, open-chat, keyed-update, menu keys and flyouts print the same results. Menu keys has 1 failure on both, which depends on the test data; flyouts has 0 on both.
- calendar behaves the same on both.
- No new QML warnings: each log has the single AudioRecapPlayer "Duplicate signal name" line that was there before.
- MeetingForm's renamed recurrenceEdited: a weekly series was created, then changed to Tuesday and Thursday through Edit series, and the change was applied (checked by reopening it). Then deleted.
- The Open in app allowlist: a .txt opens; a .sh is refused with "This file can't be opened in an app. Download it to open it."

Changes:
- HarnessTimers.qml:
  - cal-norepeat logs recurrenceEdited (it logged the signal);
  - new --open-in-app-test / --open-in-app-upload;
  - new --cal-delete (test clean-up).
- openssf-best-practices.md: crypto_used_network is now Yes for silver and gold (no plain-text protocol since TASK-0467). Its gap row is removed, and the status line gives the form's percentages.
- bestpractices.dev: five criteria answered Met with evidence. Silver is at 96% (was 91%), gold at 39%.

Checks: qmllint --strict (Qt 6.10.2) 0 above baseline; cargo fmt; live runs above.
<!-- SECTION:FINAL_SUMMARY:END -->
