---
id: TASK-1468
title: 'QML tests: a binding loop after a file''s 2000th warning fails the file too'
status: Done
assignee:
  - '@calendar-agent'
created_date: '2027-01-01T04:11:00Z'
updated_date: '2027-01-01T04:52:00Z'
labels:
  - testing
  - ci
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tools/ci/qml-tests.sh fails a test file when its output has a "Binding loop detected" (TASK-0923). Qt's test runner prints at most 2000 warnings a file, though, and says nothing after that: a loop past the 2000th stays unseen and the file is green. Found on 2027-01-01 while TASK-0857.02 was tested: tst_calendar_behind_a_page.qml prints 3390 warnings without the limit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 qml-tests.sh runs every file without the limit of 2000 warnings, on both of its runner calls
- [x] #2 Shown by a drill: a file with a loop after its 2000th warning is green with the old script and red with the new one, on Qt 6.10 and 6.11
- [x] #3 The whole suite is green with the new script on Qt 6.10 and 6.11; the files that turned red are fixed, with no list of exceptions
- [x] #4 The files that print more than 2000 warnings are listed in the notes with their number and their most frequent line
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Run the files without the limit; a drill with a planted loop.
2. The whole suite on both Qt: which files turn red, which print more than 2000 warnings.
3. Fix what turns red, and the lines that warn most.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Measured on 2027-01-01, every QML test file on Qt 6.10 and 6.11.3 (main 487b942f0e, 404 files):
- **Without the limit alone:** 377232 warnings, 37 files over 2000, and one file with a loop nobody saw: tst_calendar_behind_a_page, after its 2000th warning, at CalendarView.qml:3496 (the month's event time). All 4163 tests passed on both. The output was 91 MB; with the limit it is 45 MB.
- **With the stand-ins for icons and date formats, and that loop fixed:** 44363 warnings, 3 files over 2000, no loop, all 404 files green on both. The output was 13 MB, so the log needed no shortening.
- **With the backends given in tst_compose_list_tab and tst_compose_tab:** 178 warnings in the two instead of 26922 (both files run on both Qt). tst_outer_win_id stays over 2000 (4800): it makes its views bare on purpose.

What warned most: 324043 of the 377232 were "Invalid image provider: image://fluent", one for each icon. 4006 were "Invalid date format" at Theme.qml:164.

Drill (Qt 6.10.2 and 6.11.2): a file with 2100 warnings and then a loop is green with the old script (exit 0, no loop printed) and red with the new one (exit 1, one loop).

The 37 files over 2000 warnings before, with their number and most frequent line:
- tst_compose_list_tab 33192 (3321 x Avatar.qml:106:5: Connections without onPhotoReady)
- tst_a_page_takes_its_own_answers 26205 (1944 x MeetingForm.qml:4002:45: icon)
- tst_a_dialog_answers_for_its_meeting 24475 (1620 x MeetingForm.qml:4002:45: icon)
- tst_held_messages 21063 (3389 x Avatar.qml:344:26: icon)
- tst_event_form_window 13597 (3761 x EventButton.qml:32:9: icon)
- tst_outlook_page_tab 12272 (1771 x Theme.qml:164: date)
- tst_calendar_open_over_changes 9764 (1386 x Theme.qml:164: date)
- tst_draft_options_stay 9427 (1618 x Avatar.qml:344:26: icon)
- tst_held_messages_come_back 7385 (1193 x Avatar.qml:344:26: icon)
- tst_dialogs_close_with_their_chat 7022 (1011 x Avatar.qml:344:26: icon)
- tst_files_with_posts_and_times 6478 (1062 x Avatar.qml:344:26: icon)
- tst_settings_files_page 5708 (1365 x SettingsParts.qml:100:9: icon)
- tst_compose_tab 5684 (533 x Avatar.qml:344:26: icon)
- tst_picked_files_keep_their_chat 5420 (739 x Avatar.qml:344:26: icon)
- tst_delete_failed_notice 5389 (981 x MenuPopup.qml:681:9: icon)
- tst_what_is_asked_keeps_its_team 5242 (1225 x ManageChannel.qml:470: TypeError: Cannot read property 'verticalCenter' of null)
- tst_chat_window_own_chat 5203 (861 x Avatar.qml:344:26: icon)
- tst_outer_win_id 5067 (267 x FluentIcon.qml:29: TypeError: Cannot read property 'rtl' of null)
- tst_shared_link_page 4665 (1027 x OneDriveShare.qml:272:9: icon)
- tst_settings_app_permissions 4662 (1092 x SettingsParts.qml:100:9: icon)
- tst_new_chat_keeps_your_draft 4515 (783 x Avatar.qml:344:26: icon)
- tst_meeting_app_pick 4134 (272 x AppDetailsDialog.qml:392:9: icon)
- tst_new_chat_first_message_keeps_the_draft 3611 (621 x Avatar.qml:344:26: icon)
- tst_call_stage_dark 3557 (150 x CallAlert.qml:166:9: icon)
- tst_search_suggest_click_through 3407 (352 x SearchSuggest.qml:529:13: icon)
- tst_calendar_behind_a_page 3390 (693 x Theme.qml:164: date)
- tst_box_keeps_its_time_over_a_switch 3218 (597 x Avatar.qml:344:26: icon)
- tst_call_invite_closes 3197 (192 x CompactCallWindow.qml:223:17: icon)
- tst_nested_taps_files 3107 (277 x OneDriveView.qml:2634:9: icon)
- tst_header_tabs_keyboard 3104 (465 x MenuPopup.qml:681:9: icon)
- tst_settings_view_rows 2767 (637 x SettingsParts.qml:100:9: icon)
- tst_calendar_repeat_row 2706 (417 x MenuPopup.qml:681:9: icon)
- tst_event_access_policy 2520 (588 x EventButton.qml:32:9: icon)
- tst_onedrive_shift_click 2430 (228 x OneDriveView.qml:1728:25: icon)
- tst_calendar_default_end 2310 (345 x MenuPopup.qml:681:9: icon)
- tst_core_window_sections 2202 (164 x Avatar.qml:106:5: Connections without onPhotoReady)
- tst_refusal_keeps_replies 2080 (323 x FormatBar.qml:266:21: icon)
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
tools/ci/qml-tests.sh runs each QML test file without Qt's limit of 2000 printed warnings, so a binding loop anywhere in a file fails it.

- One loop had been hidden that way, in the month's event times. It is fixed.
- The icons and the date formats have stand-ins in the tests, which end 88 % of all warnings. The output of the step is 13 MB instead of 45.
- No list of exceptions: every file is green without one.
<!-- SECTION:FINAL_SUMMARY:END -->
