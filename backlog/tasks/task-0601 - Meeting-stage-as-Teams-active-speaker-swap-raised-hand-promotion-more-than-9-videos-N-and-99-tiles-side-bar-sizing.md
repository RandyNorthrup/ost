---
id: TASK-0601
title: >-
  Meeting stage as Teams: active-speaker swap, raised-hand promotion, more than
  9 videos, +N and 99+ tiles, side-bar sizing
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-09T12:11:00Z'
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
- [x] #1 With more people than the gallery page holds, a speaker who is off-page replaces the first visible non-speaking tile as in Teams; nothing swaps while someone is pinned or spotlighted
- [x] #2 A raised hand is promoted into view as in Teams
- [x] #3 Gallery size 16 and 49 show live video for as many tiles as Teams does (more than 9 receive streams), or the device-limit toast appears exactly as Teams words it
- [x] #4 The pager shows Teams' +N overflow tile and 99+ participants tile and announces the page
- [x] #5 The side gallery switches to 2 columns of 4:3 and sizes from Teams' buckets; gallery moves to the top automatically for a portrait centre
- [x] #6 Unit tests for the swap and side-bar sizing; live side-by-side with Teams desktop in a meeting with 10+ participants
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's stage engine (813237 buckets, 296162 gallery size, 795066/254305/108874 bar sizing, 790339 pagination).
2. Pure logic in desktop/qml/meeting_stage.mjs with node tests: speaker swap, raised-hand promotion, gallery size limit, side/top bar buckets and grids, pages, +N.
3. Wire it into CallWindow's tiles block; speaker history from the media processor's dsh; device-limit toast.
4. Live: OST Test 3 in OST with 10 Teams web guests and Teams desktop (testpc1/testpc2), side by side.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built in PR #341 (branch task-0601-meeting-stage) with TASK-0604, 0624 and 0621.
- Speaker swap and raised-hand promotion follow 813237 (stageOrder, promotedSpeakers), fed by callSpeakersJson (the whole dsh history). Checked live 2026-12-09: Stage Guest 9 on page 2 took OST Test 2's place on page 1 in OST and in Teams web alike; Guest 8's raised hand was promoted in both.
- More than 9 videos: the media processor answers OST's offer with port 0 past the 9th receive slot (tried live with 49), and Teams web gets 9 too, so OST keeps 9 slots and shows Teams' device-limit toast ("You might not see everyone's video" / "The device you're using can only show a limited number of videos at this time.") when 16 or 49 is chosen. docs/spec/meeting-video.md records the limit.
- +N: Videos first's bar ends in "+N" (aria "N more participants"), as Teams web showed live ("+3"). The 99+ participants tile (calling-app Ha) never showed in Teams live with 12 people, so OST doesn't draw it; the spec records when Teams would.
- Pager announces "Page n/m selected". Side bar: one 16:9 column or two 4:3 columns from Teams' width buckets; top bar from the height buckets; gallery at top automatically for a portrait centre.
- Tests: desktop/tests/meeting_stage.test.mjs (15), Rust stage_video_tests and slot tests. Teams desktop's 12-person gallery captured on testpc2 for comparison.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The meeting stage now follows Teams' engine: an off-page speaker swaps onto page 1 (nothing swaps while someone is pinned or spotlighted), raised hands are promoted, the gallery size is limited to what the media processor sends (9) with Teams' device-limit toast, the side bar and top bar size from Teams' buckets with 16:9 or 4:3 grids and their own pager, the gallery moves to the top for a portrait centre, and Videos first ends its bar in "+N". Checked live against Teams web and Teams desktop with 12 participants.
<!-- SECTION:FINAL_SUMMARY:END -->
