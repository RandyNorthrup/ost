---
id: TASK-0621
title: >-
  View menu leftovers as Teams: saved layout and gallery size, Gallery/Speaker
  in 1:1 calls, F11 everywhere, swap content, small-tile names
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T08:40:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §8.1-8.2): the chosen layout, gallery size, Show videos first and Myself in grid are saved per user via updateUserExperiencePreferences{stageSettings{preferredLayout, preferredGallerySize, isPrioritizeVideoLayoutPreference, isMyselfInGrid}}; Gallery (MixedGrid) and Speaker are hidden only for 1:1 PSTN, so 1:1 Teams calls have them; Full screen is F11 in every call and announces "Fullscreen mode was set" / "Fullscreen mode was exited"; selecting a video tile while content is shared swaps the videos to the centre and moves the content aside, selecting the content swaps back (docs/parity/meetings.md §12); on tiles smaller than 250x140 names show on hover only.
Gap items: docs/parity/gaps-calls-meetings.md §4 (5 items: 1:1 Gallery/Speaker, persisted layout, swap content, tile name chip, F11).
Built so far: View menu (CallWindow.qml:5066-5092, new controls 5358-5372), F11 in meetings only (CallWindow.qml:5142), mic-off on tiles (TASK-0058), side tiles nameless (MeetingTile.qml:22).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Layout, gallery size, Show videos first and Include me in gallery persist across calls (through Teams' user preferences service, or locally if the service isn't reachable) as in Teams
- [ ] #2 A 1:1 Teams call's View menu matches Teams desktop live (Gallery/Speaker where Teams shows them)
- [ ] #3 F11 toggles full screen in 1:1, group calls and meetings and announces Teams' strings
- [ ] #4 Selecting a video tile while content is shared swaps content and gallery as in Teams, and selecting the content swaps back
- [ ] #5 Gallery tiles below 250x140 show the name on hover only
- [ ] #6 Checked side by side with Teams desktop on winpc
- [ ] #7 F11 works outside meetings and the 1:1 View menu has Gallery / Speaker, as the View menu items in the gap list name them (gallery sizes past 9 videos are TASK-0601)
<!-- AC:END -->
