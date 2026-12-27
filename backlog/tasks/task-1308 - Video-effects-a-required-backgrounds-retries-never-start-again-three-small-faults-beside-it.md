---
id: TASK-1308
title: >-
  Video effects: a required background's retries never start again; three small
  faults beside it
status: To Do
assignee: []
created_date: '2026-12-27T15:18:00Z'
updated_date: '2026-12-27T16:27:00Z'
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
- [ ] #1 A required background's tries start again after a load that worked, for another background and after signing out, and only a failure of the newest choice takes one; unit-tested
- [ ] #2 A choice made while an older load sets its picture stays; tested or shown in the notes to be impossible to miss
- [ ] #3 The green screen setting is asked for as the licence check is, unit-tested with both spellings, and an id loses one prefix only
- [ ] #4 A page of the Avatars app that goes without a goodbye has its connection closed and leaves nothing running behind it, unit-tested
<!-- AC:END -->
