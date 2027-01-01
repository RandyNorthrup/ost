---
id: TASK-1397
title: >-
  Calls: the meeting mutes you while OST is still joining, and the window can
  show your microphone as on
status: To Do
assignee:
  - '@calls-agent'
created_date: '2026-12-28T10:16:00Z'
labels:
  - bug
  - calling
  - meetings
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in the code on 2026-12-28 (main 1f160b7ea), not run.

While a meeting is still being joined, OST keeps the rosterUpdates that come and reads our own mute by the meeting from them once the join shows (keep_early_roster and replay_early_rosters, desktop/src/backend.rs and backend_calling.rs). It keeps the newest eight of all calls together, none older than 30 seconds. In a big meeting eight updates about other people can push out the one that says the meeting muted us, and a join that takes longer loses it by age. The same list keeps the updates for a call being joined out of an answered one.

The window then shows the microphone as on while the meeting has us muted: we speak and nobody hears us, until a later update names us again.

Only the display of the meeting's mute depends on this list. The recording consent has a record of its own per call (recording_consent::Kept) and doesn't read it.

Also seen there: the join's own answer says whether we're muted as we join (roster_seed_logic::own_server_muted), but seed_roster only logs it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Our own mute by the meeting that comes while a call is joined stays kept for that call until it shows, however many updates about other people come and however long the join takes; the newest one counts, and another call's isn't taken
- [ ] #2 Looked at in a capture or a live join after Mute all: whether the mute in the join's own answer also comes as an update. If it doesn't always, the join's answer is applied too; the notes say what was seen
- [ ] #3 Each case that is fixed has a test that is red without the fix
<!-- AC:END -->
