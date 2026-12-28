---
id: TASK-1090
title: >-
  Harness runs write the device's calendar.ini and podcast.ini (QML Settings in
  ~/.config/OST)
status: Done
assignee:
  - '@lander2-agent'
created_date: '2026-12-24T09:57:00Z'
updated_date: '2026-12-28T13:37:00Z'
labels:
  - testing
  - harness
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1047 gives every harness run a config folder of its own for desktop.json, ddv.json and the autostart entry, and fails a run that changed ~/.config/ost. Three QML Settings objects keep files in Qt's AppConfigLocation instead, ~/.config/OST: CalendarView.qml and ChannelCalendarTab.qml write calendar.ini (unselected reservation filter, selected calendars, week preferences), and MeetingRecapsView.qml writes podcast.ini. They are per device too, so a calendar or recap harness mode still changes them for every profile on the PC and for whoever runs OST there next, and the end-of-run check does not watch that folder.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In a harness run, calendar.ini and podcast.ini are read and written in the run's own config folder, never in the device's ~/.config/OST
- [x] #2 The end-of-run check also watches those files in ~/.config/OST, with a test and a red drill
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The run's own folder starts with a copy of calendar.ini and podcast.ini too
2. The three QML Settings objects ask Backends.qmlSettingsLocation first: the run's file in an isolated run, else Qt's place
3. The check at the end of a run watches ~/.config/OST, once the engine and the application are gone
4. Tests: the real views in a harness run and in a normal start, each in a process and a home of its own; one fault per rule put in on purpose
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-28. #1: the real Calendar, channel calendar and recaps page, each run in a process and a home of its own: a_harness_runs_views_keep_their_settings_in_the_runs_folder (the device's values are read, the new ones are in the run's folder once the engine is gone, the device's files are the same bytes) and a_normal_starts_views_keep_their_settings_on_the_device (as before, with a stale OST_HARNESS_CONFIG in the environment). every_qml_settings_object_asks_for_the_runs_place_first holds it for a Settings object somebody adds.
- #2: a_run_that_changed_the_devices_qml_settings_fails (changed, removed, added, and a folder that wasn't there), and the built app with --harness-modes-check: exit 0 with both files as they were, exit 6 and the file's name when calendar.ini or podcast.ini changes while it runs.
- The check at a run's end stood before the engine was gone. QML's Settings write what they still hold when they go, so a late write would have been missed, and the run's own folder was already removed by then. It is asked behind both now, at every end of main; at a restart right before the exec, whose order is unchanged (main_checks_the_config_at_every_end_after_qml_is_gone).
- Red drills, seven faults in three builds, each red at its predicted assertion and nothing else red: any process takes the run's place; ~/.config/OST not watched; no check at a restart; podcast.ini not copied; no check at a quit; CalendarView not asking; the files read before the engine is gone.
- The two tests with the real views passed 40 times in a row in the cloud, with and without PipeWire's own configuration there, and all 1896 desktop tests with them. An eighth fault: a child that ends before it says it is done fails both of them, although its exit status is 0.
- Not tried: a signed-in run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A harness run starts with a copy of calendar.ini and podcast.ini in its own folder and reads and writes them there: the three QML Settings objects ask Backends.qmlSettingsLocation first, which is empty in every other process, so a normal start and a release build use ~/.config/OST as before. The check at the end of a run watches that folder too, and is asked once QML is gone.
<!-- SECTION:FINAL_SUMMARY:END -->
