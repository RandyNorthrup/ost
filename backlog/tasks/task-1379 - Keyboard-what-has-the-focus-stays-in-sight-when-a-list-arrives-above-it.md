---
id: TASK-1379
title: 'Keyboard: what has the focus stays in sight when a list arrives above it'
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-28T03:50:00Z'
updated_date: '2026-12-28T03:59:00Z'
labels:
  - bug
  - keyboard
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Twelve pages scroll to what the keyboard puts the focus on (FocusFollow.qml, TASK-0857), but only once, at that moment. A list that arrives above it later pushes it out of sight, and it stays there until the next key: in a team's Members tab 700 px high, with the keyboard on "Members and guests" while the members load, twelve owners are enough. The same happens when the focus moves before Qt Quick has placed what has just changed (it does that at the next frame only); this made tst_recap_window_keys fail by chance in CI ("in sight: 1023.2 of 404.0").
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What has the focus stays in sight when a list arrives above it, and when the focus comes before the layout
- [x] #2 A page that has been scrolled by hand or pressed since stays where it is
- [x] #3 The recap window's test holds at any time between frames
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce CI's message with frames held apart, and look for a way a person meets it.
2. Let FocusFollow look again after a layout; end that when the page is scrolled by hand or pressed.
3. Tests for each, one of them in the Members tab, and red drills.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
FocusFollow keeps where focus_scroll.mjs left the page and the focused item. When the page's height changes, and at the first frame after the focus moved, it looks once more (QQuickWindow's afterAnimating: after the layout, before the drawing) and scrolls again if the layout has moved the item. A page that was scrolled meanwhile isn't followed any more, nor one that was pressed: a click that opens a row above the focus would otherwise move the page away from what was clicked.

Checked on Qt 6.11.2 and 6.10.2, with frames 5 and 60 ms apart: tst_focus_follow (four new tests), tst_recap_window_keys, tst_members_view_keys (one new test, the Members tab as a person meets it); on 6.11.2 also the eighteen other files with these pages. tst_recap_window_keys at twenty times between frames, 0 to 60 ms: 9 of 20 red before, 0 of 20 now.

Red drills: the old code, the height not watched, a press that doesn't end the following, a scrolled page followed on. Each turns tests red.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
What has the focus stays in sight when a list above it loads or grows, in all twelve pages that follow the keyboard. A page scrolled by hand or pressed stays where it is.
<!-- SECTION:FINAL_SUMMARY:END -->
