---
id: TASK-1382
title: >-
  Settings: a setting changed while Settings is still loading flips back on
  screen, although it was saved
status: Done
assignee:
  - '@claude'
created_date: '2026-12-28T04:08:00Z'
updated_date: '2026-12-28T05:16:00Z'
labels:
  - settings
  - bug
dependencies: []
references:
  - desktop/src/backend_settings.rs
  - desktop/src/backend_settings_logic.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Settings asks Teams for the account's settings at sign-in and each time it opens. The properties are read first, and what was read is shown only at the end, after all the other reads (calling, out of office, voicemail, apps) and up to 20 s of waiting for Teams' configuration. A setting changed in that time is saved, but the late answer puts the older value back on screen until the next load. What reads the same copy uses the older value too: with notification previews turned off in that time, messages still show their text in notifications.

A save that fails has a similar fault: it puts back all settings as they were before the change, so a second setting changed meanwhile, and saved, flips back as well.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A setting changed while the settings are loading stays as changed when the load answers, for the user properties and for the calling, voicemail and out of office settings; everything not changed here is shown as the load says
- [x] #2 A change that fails takes only itself back, not a change made after it nor settings loaded meanwhile
- [x] #3 Of two changes to the same setting the later one is shown, whichever is answered first
- [x] #4 The integration flow settings-elsewhere checks the changed settings again once the load begun at the start has answered, and no request for the properties is added
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One list of the changes made here on top of what the service has, in backend_settings_logic.rs. 2. Load, change and save go through it. 3. Unit tests, and the flow settings-elsewhere looks again after the late load.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Settings keeps what the service has and, beside it, the changes made here that are still on their way or were made after a load began (ShownSettings in desktop/src/backend_settings_logic.rs). What is shown is the one with the other on top. A load takes only what wasn't changed here since it began; a failed change goes from the list and nothing else does. The list lives as long as the process; another account always gets a new one (account_restart).

Evidence, one cloud run of the commit (check, both clippys, format clean; the app's 1677 tests; all 21 flows):
- #1: a_late_load_keeps_what_was_saved_since (properties, calling, out of office, voicemail), a_load_brings_what_another_device_changed, the_booking_page_read_meanwhile_stays
- #2: a_failed_change_takes_only_itself_back
- #3: the_later_of_two_changes_shows_whichever_is_answered_first
- #4: settings-elsewhere passed five times in a row, with 3 reads of the properties as before the fix

Three faults put in on purpose failed exactly the tests written down beforehand: a late load that replaces everything (four tests, and the flow with the old values back on screen), a failed change that puts back everything (two), the change answered last shown (one).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A setting changed while Settings is still loading stays as set, and a change that can't be saved takes only itself back. What's shown is what the service has with the changes made here on top (ShownSettings).
<!-- SECTION:FINAL_SUMMARY:END -->
