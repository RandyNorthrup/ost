---
id: TASK-1308
title: >-
  Video effects: a required background's retries never start again; three small
  faults beside it
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-27T15:18:00Z'
updated_date: '2026-12-27T21:33:00Z'
labels:
  - bug
  - rust
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by reading desktop/src/video_effects.rs while its tests were written (TASK-0657.10); none was seen in a real call.

- retry_required counts its tries in one static for as long as OST runs. After three failed loads of a background your organization requires, no later failure is tried again: not after one that worked, not for another background, not after signing out and in as somebody else. A failure of a load that a newer choice has replaced takes one of the three too.
- set_background asks whether its choice is still the newest and then sets the picture, with no lock over both: a choice made between the two is overwritten by the older picture.
- green_screen_pref asks ECS for enableGreenscreenVideoEffectPreference under 'host' only, while style_my_room_offered and the engine's meeting_branding.rs ask under 'host' and then 'Host'.
- download_tenant takes the 'tenant:' off an id with trim_start_matches, which takes off every one; strip_prefix takes one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A required background's tries start again after a load that worked, for another background and after signing out, and only a failure of the newest choice takes one; unit-tested
- [x] #2 A choice made while an older load sets its picture stays; tested or shown in the notes to be impossible to miss
- [x] #3 The green screen setting is asked for as the licence check is, unit-tested with both spellings, and an id loses one prefix only
- [x] #4 A page of the Avatars app that goes without a goodbye has its connection closed and leaves nothing running behind it, unit-tested
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The tries: a count per image, cleared by a background shown, another image and signing out; a replaced load takes none.
2. A turn (a lock) held from the look at the newest choice to the setting of the picture.
3. The green screen switch through the licence check's function; one prefix off an id.
4. serve() ends its sender with itself.
5. A test for each, a drill for each.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27 (finisher)
- #1: the three tries are for one row of failures of one image: a background shown, another image and signing out start them again; a load that a newer choice has replaced takes none (a_required_backgrounds_tries_start_again, a_replaced_loads_failure_takes_no_try).
- #2: a choice and a loaded picture take turns (the lock APPLYING, held from the look at the newest choice to the setting of the picture): a_loaded_picture_never_goes_over_a_newer_choice holds the turn, chooses again and lets both go on.
- #3: Host's green screen setting is asked for as "host", then "Host", by the function the licence check uses too; an id loses one "tenant:" (an_id_with_a_second_prefix_is_no_organization_background).
- #4: serve() in avatars.rs left on the read's error (a page that crashed says no goodbye) before it ended its sender, which kept its half of the connection and went round until the camera's next request. The sender is in a JoinSet now, which ends it with the function however that ends (a_page_gone_without_a_goodbye_has_its_connection_closed). Found by a wrong prediction in TASK-0657.10's measuring run.
- Cloud run on Ubuntu 26.04, 2026-12-27, on main e16341c85 with this branch and three others that touch other files: 1564 desktop, 156 ost-vfx, 5007 engine and 10 command line tests passed, clippy both ways and the QML lint clean.
- Nine drills in the same run, each red at the assert predicted before it. The tries not cleared after a background shown (V1), for another image (V2) and after signing out (V3): a_required_backgrounds_tries_start_again, at its three asserts. A replaced load's failure counted (V4): a_replaced_loads_failure_takes_no_try, an_older_load_of_the_same_background_failing_late_leaves_it_in_use and, not predicted, superseded_failed_load_leaves_current_choice_and_state_intact. No turn taken by the picture (V5) or by the choice (V6): a_loaded_picture_never_goes_over_a_newer_choice. Every "tenant:" taken off (V7): an_id_with_a_second_prefix_is_no_organization_background. "host" alone asked for (V8): ecs_flags_and_enforcement_modes_follow_teams_rules and style_my_room_gate_checks_ecs_and_asks_licence_once. The Avatars' sender a task of its own again (V9): a_page_gone_without_a_goodbye_has_its_connection_closed.
- Not seen in a real call: a background your organization requires, its failed downloads, and the page's crash.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A required background is tried again after each run of failures, a choice is never overwritten by an older picture, the green screen switch is read under both its spellings, and the Avatars' connection ends with its page. Each has a test and a red drill; none was seen in a real call.
<!-- SECTION:FINAL_SUMMARY:END -->
