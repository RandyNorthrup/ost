---
id: TASK-0601
title: >-
  Meeting stage as Teams: active-speaker swap, raised-hand promotion, more than
  9 videos, +N and 99+ tiles, side-bar sizing
status: To Do
assignee: []
created_date: '2026-12-09T01:02:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' stage rules (docs/spec/call-and-meeting-window.md §8.2; docs/spec/meeting-video.md): in MixedStage/SpeakerStage/LeanAudioStage a speaker who isn't visible replaces the first visible non-speaking tile (screen share, self-in-grid and pins keep their places; no swapping while anything is pinned or spotlighted); raised hands are promoted into view (enableRaiseHandPromotion); gallery limit = largest size <= min(maxNumberOfStreams, device decode limit 49 gallery / 9 sidebar), with the toast "You might not see everyone's video" / "The device you're using can only show a limited number of videos at this time." when the selection exceeds it; pagination adds a "+N" overflow tile (aria "{{hiddenItemsCount}} more participants"), a "99+" participants tile and the "Page {{currentPage}}/{{pageCount}} selected" announcement; side bar = one column of 16:9 tiles if all fit, else 2 columns of 4:3, widths from 70/90/100/120/160/240/327 and top-bar heights from 70/90/134/184 by stage-size buckets, gallery at top automatically when the central segment is portrait (enableDynamicNarrowMode).
Gap items: docs/parity/gaps-calls-meetings.md §4 (6 items: active speaker, side/top bar, pagination, raised-hand promotion, large gallery, device-limit toast).
Built so far: TASK-0047 (video tiles, 16:9 grid fitting, Speaker view from dsh, voice-level outline, ‹ n/m › pager), GalleryGrid.qml, CallWindow.qml tiles block (~3290-3640); receive slots fixed at 9 (src/calling/meeting_media.rs:17 SLOT_COUNT).

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With more people than the gallery page holds, a speaker who is off-page replaces the first visible non-speaking tile as in Teams; nothing swaps while someone is pinned or spotlighted
- [ ] #2 A raised hand is promoted into view as in Teams
- [ ] #3 Gallery size 16 and 49 show live video for as many tiles as Teams does (more than 9 receive streams), or the device-limit toast appears exactly as Teams words it
- [ ] #4 The pager shows Teams' +N overflow tile and 99+ participants tile and announces the page
- [ ] #5 The side gallery switches to 2 columns of 4:3 and sizes from Teams' buckets; gallery moves to the top automatically for a portrait centre
- [ ] #6 Unit tests for the swap and side-bar sizing; live side-by-side with Teams desktop in a meeting with 10+ participants
<!-- AC:END -->
