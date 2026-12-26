---
id: TASK-1091
title: A new meeting keeps the options picked in its form, or says which it does not
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-24T10:41:00Z'
updated_date: '2026-12-26T00:10:00Z'
labels:
  - calendar
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The scheduling form's Options pane (Who can bypass the lobby, Record and transcribe automatically) was submitted but never sent: a new meeting got the defaults, silently.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After the meeting is made, each option picked in the pane is set on it, and only those
- [x] #2 When an option is not set (refused, locked or unconfirmed), a notice that stays until closed names it and says the meeting exists; no second meeting is made
- [x] #3 The pane shows no default that is not the meeting's real one
- [x] #4 No control in the pane does nothing: More options and the virtual appointment's two are hidden or work
- [x] #5 Without a Teams meeting the pane offers no options
- [x] #6 Tests: the pick reaches the backend through onSubmit, the backend sets it after the create, a failure is said; each with a red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- a91e00738 + 240893262 (local, on c0dfe4bc5).
- Known limits:
  - If OST closes between the create and the options' save, the options aren't set and nothing says so.
  - The notice for a closed Calendar window goes to the main window's calendar; if that calendar hasn't been made yet, the notice is lost.
- Repeating meeting: the create gives the series' join link, so the options are set once for the whole series.
- Channel meeting: the same set on its join link (to measure in the live check).
- "Teams meeting" off: no join link, and the pane offers nothing.

- 2026-12-24 (Teams 26334 on testpc1, test1, measured): New ▸ Event is Outlook's hosted form; turning on "Microsoft Teams meeting" makes the online meeting at once (createOnlineMeeting), and its options are readable 1.2 s later (200, no 404). Options opens the whole Meeting options dialog with the server's real values (this tenant: People in my org and guests, Off); Apply POSTs every option (AutoRecordAndTranscribeMode "AutoRecordingAndTranscription" for Record and transcribe) and gets a success per option; Save is CreateCalendarEvent with no options request after it. Teams has no "More options" link.
- The pane (AC #3): OST makes its meeting at Save, so there is nothing to read before then. Both lists open at "Organization default", which names no value and sends nothing; every real value picked, Off included, is set. A virtual appointment's recording starts there too. Editing an existing meeting is unchanged (no pane).
- Teams' lists have more values (lobby: People in my org, trusted orgs, and guests; recording: Transcribe only, Record only): main, not this hotfix.

- 2026-12-24 live (mt1640, linuxlt, test3): the old build drops the picks; the new one set both (confirmed by the set's own answer), but Save took 8.5 s against 4.0 s: Teams' Save never waits for options (they are set from its form before Save). 29baedd99: the form closes when the meeting exists; the picks are kept (meeting-options/pending.json, this profile) and set right after on its link; their answer ("newMeetingOptions") names what wasn't set, with Try again (exactly those picks, that meeting); a meeting gone (404/410) or changed since says so. OST closed before the set: the next start sets them (the first known limit above is gone). The options dialog shows picks still being set as picked ("Still being set").
- The notice for a closed Calendar window: its answers go to the main window's calendar, made for it if needed (the second known limit is gone too).
- Built so far (#954, head e331b1401): AC #1, #2, #3, #5 and #6 met, each checked in its test; AC #4 open (below).
- AC #1, live 2026-12-25 16:26 UTC (mt1626, linuxlt, a test account, build 656696a3f with the picks in the create): the meeting with both picks read back from the options service right after the create as AutoAdmittedUsers OrganizerOnly and AutoRecordAndTranscribeMode AutoRecordingAndTranscription; an untouched meeting made the same way read EveryoneInCompany and Off. OST's first read after the create already had both, so nothing was posted afterwards ("set posted: no"). Both meetings cancelled and read back gone. Tests: test_the_picks_reach_the_schedule (exactly the two picks in the schedule), test_the_organizations_default_sends_nothing_and_off_is_sent ("untouched: nothing sent"), a_new_meetings_picks_go_in_its_create, only_the_picks_the_create_missed_are_set_after_it, a_new_meetings_picked_options_are_set_and_confirmed (one POST, only the picked option changed).
- AC #2: a_new_meetings_option_not_set_is_named (locked by the organization (isDisabled), a 200 that refuses it or doesn't list it, a refused save (403): each one named, with why); test_a_lobby_pick_not_set_says_what_applies_until_then (the line names the option and says the meeting was created: "“Plan” was created, but these options weren't set: “Record and transcribe automatically”."); test_options_not_set_are_said_until_closed and test_the_lobby_not_set_stays_until_closed (still said after waiting, gone only at Close); a_new_meetings_picked_options_are_set_after_it_is_made (the options save refused: "one create per save") and a_create_refused_with_picks_is_not_made_again_without_them (no second meeting).
- AC #3: test_the_organizations_default_sends_nothing_and_off_is_sent (both lists open at "Organization default", which names no value and sends nothing) and test_a_virtual_appointment_claims_no_recording_value.
- AC #5: test_an_event_without_teams_offers_no_options (both lists hidden, nothing sent).
- AC #6, each part with a red drill: the pick through onSubmit, test_the_picks_reach_the_schedule, red with onSubmit sending `options: {}` (drill qa, e331b1401, local qmltestrunner Qt 6.11.2; base 40 passed, 0 failed); set after the create, only_the_picks_the_create_missed_are_set_after_it red with every pick sent (n3, run 51788196254) and a_new_meetings_picks_go_in_its_create red with the create left without them (n1, run 51784971043), both on 656696a3f, whose calendar.rs and set path e331b1401 keeps; a failure said, test_options_not_set_are_said_until_closed, red at "said" with the answer never noted (drill qc, e331b1401, local).
- AC #4 still open, what is missing: the pane hides a virtual appointment's Who can present and Meeting chat (vaOptionsSettable is false) and has no More options link (Teams' would open options that don't exist before the meeting is made), but no test asserts either; a test that every control in the pane is hidden or works, with its red drill, is still to come.

AC #4 (callbar, 2026-12-25): test_no_control_in_the_options_pane_does_nothing (desktop/tests/tst_new_meeting_options.qml, PR #995, 7648ebd0d) walks the Options pane's column in a meeting's form and a virtual appointment's: every control shown must change what Save sends with each value it offers, and a control the test can't drive (a tap or click handler, a link in a text, as Teams' More options is) fails. Main hides More options and the virtual appointment's two, so the pane passes (41 passed). Red drills, each 40 passed / 1 failed at this test: vaOptionsSettable true, a dead list, a dead tappable button, a More options link.

On main: #995 landed as 2f7ad8ffa (rebased; its PR head was 7648ebd0d).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The new meeting form's Options pane sets each picked option on the meeting after it is made (and only those), says in a notice that stays which ones weren't set while the meeting exists, shows no default that isn't the meeting's own, offers nothing without a Teams meeting, and shows no control that does nothing (More options and the virtual appointment's two are hidden; a test walks the pane so a later dead control fails, PR #995). Each part has tests with red drills.
<!-- SECTION:FINAL_SUMMARY:END -->
