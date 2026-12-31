---
id: TASK-1394
title: A reaction from a notification takes its turn with the reactions of the window
status: Done
assignee:
  - '@close-out-agent'
created_date: '2026-12-28T08:47:00Z'
updated_date: '2026-12-31T22:16:00Z'
labels:
  - bug
dependencies:
  - TASK-1204
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST sends one reaction at a time, because the service rejects two changes to a message's reactions that come at once. The reactions of the chat window keep to that (react in desktop/src/backend_chat.rs). A quick reaction from a notification (banner_react) doesn't wait for them: pressed while another reaction is on its way, one of the two can fail and be said as failed. Read in the code, not seen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A quick reaction from a notification waits for the reaction that is on its way, and the other way round; a test shows it, red when the notification's path doesn't wait
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The notification's quick reaction goes through the same turn as the window's (one at a time).
2. A test for both halves, each red-drilled.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (#1681): banner_react goes through user_actions::banner_reaction, which takes the same turn as the window's reactions (REACTIONS).
- #1: test a_banners_reaction_takes_its_turn_with_the_windows, for both halves: while one of the window's is on its way, the notification's sends nothing; while the notification's goes, the turn is taken. It also reads in the source that the notification's button goes this way.
- Run in the cloud on the code before its rebase (2026-12-28; the change is the same since, and #1681 ran them again on main): 7139 tests and both clippys green. Two drills (not waiting; waiting but not holding the next one up) each turned exactly that test red.
Not tried on a real desktop: a notification clicked while a reaction of the window is on its way.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A quick reaction from a notification waits for the reaction of the chat window that is on its way, and the window's next one waits for it (#1681). One test covers both halves; each half taken out turned it red.
<!-- SECTION:FINAL_SUMMARY:END -->
