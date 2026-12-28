---
id: TASK-0984
title: >-
  The refused-Send size check's test catches a picture counted without room for
  its link
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-22T11:22:00Z'
updated_date: '2026-12-27T07:22:00Z'
labels:
  - desktop
  - compose
  - tests
  - main
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A red drill on 0.6.2's refused Send (#863) set PICTURE_LINK_ROOM to 0 in backend_chat.rs and refusal_tests still passed (6 of 6). The test a_picture_not_up_yet_counts_with_room_for_its_link compares a picture not uploaded yet (no id: teams_html_with_media falls back to its long file path, and its size is counted as u64::MAX) with one uploaded with a short real id, so the not-yet-uploaded count stays the larger even with no room. The code is right (160); the test does not guard it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test compares a picture not uploaded yet with the same picture uploaded with a 160-character id and link, for every kind sent_len measures, and passes
- [x] #2 With PICTURE_LINK_ROOM set to 0 (or any value below the longest link) the test fails
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Compare a picture not uploaded yet with the same one uploaded with the longest id and link, for every kind sent_len measures.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built: a_picture_not_up_yet_has_room_for_the_longest_link (backend_chat_picture_room_tests.rs). It goes through a pasted picture and a captioned sticker, the kinds rich, reply, post, window and html, each with and without a clip and with and without a quote (a rich or window message with a quote is measured another way). No app code changes.

Red with PICTURE_LINK_ROOM at 0 (G1) and at 159 (G2); green at 160.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The size check a refused Send rests on is guarded: a picture counted with less room than its longest link turns a test red.
<!-- SECTION:FINAL_SUMMARY:END -->
