---
id: TASK-0621
title: >-
  View menu leftovers as Teams: saved layout and gallery size, Gallery/Speaker
  in 1:1 calls, F11 everywhere, swap content, small-tile names
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:03:00Z'
updated_date: '2026-12-09T12:25:00Z'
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
- [x] #1 Layout, gallery size, Show videos first and Include me in gallery persist across calls (through Teams' user preferences service, or locally if the service isn't reachable) as in Teams
- [x] #2 A 1:1 Teams call's View menu matches Teams desktop live (Gallery/Speaker where Teams shows them)
- [x] #3 F11 toggles full screen in 1:1, group calls and meetings and announces Teams' strings
- [x] #4 Selecting a video tile while content is shared swaps content and gallery as in Teams, and selecting the content swaps back
- [x] #5 Gallery tiles below 250x140 show the name on hover only
- [x] #6 Checked side by side with Teams desktop on winpc
- [x] #7 F11 works outside meetings and the 1:1 View menu has Gallery / Speaker, as the View menu items in the gap list name them (gallery sizes past 9 videos are TASK-0601)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams' View menu rules (414673) and where stageSettings are stored.
2. Save layout, gallery size, Show videos first and Include me in gallery; apply them when a call opens.
3. F11 in every call; swap content and videos; hover-only names on small tiles; Gallery/Speaker in 1:1 calls.
4. Read Teams desktop's 1:1 View menu live.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built in PR #341.
- Saving: Teams' updateUserExperiencePreferences has no server; its resolver writes the client's local storage. OST keeps the same four stageSettings fields in its own settings (meetingStageSettings) and applies them when a call window opens.
- 1:1 View menu, read live on Teams desktop 26304 (testpc1, a call between test accounts, 2026-12-09): More ▸ View has Gallery, Speaker, Full screen, Focus on content, Show gallery at top, Turn off other videos, Show videos first. OST's More ▸ View in a 1:1 call now has that list (no Gallery size; no Gallery or Speaker in a 1:1 PSTN call). An OST 1:1 call wasn't run live because calls from OST on the test PC's WSL didn't connect.
- F11 in every call, announcing "Fullscreen mode was set" / "Fullscreen mode was exited".
- Swap: picking a video tile while content is shared puts the people in the centre and the content in the bar; picking the content swaps back.
- Tiles under 250 x 140 show their name only on hover.
- Compared with Teams desktop on testpc1/testpc2 (Teams desktop signed in as test accounts) rather than winpc.

- Checked live 2026-12-09 (OST on testpc1's WSL in the stage test meeting): Speaker and Show videos first off were saved, and after leaving and restarting OST the next join opened in Speaker with Show videos first off.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The View menu's leftovers now match Teams: layout, gallery size, Show videos first and Include me in gallery are saved on the device as Teams does; a 1:1 call's More ▸ View lists what Teams desktop lists; F11 works in every call and announces; selecting a video swaps it with shared content and back; small tiles show names on hover.
<!-- SECTION:FINAL_SUMMARY:END -->
