---
id: TASK-1278
title: >-
  Meeting Recaps: controls that do nothing, and what is still mouse only after
  keyboard round e
status: To Do
assignee: []
created_date: '2026-12-27T04:52:00Z'
updated_date: '2026-12-27T04:52:00Z'
labels:
  - bug
  - meetings
  - a11y
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by keyboard round e of TASK-0857 (the six Meeting Recaps files), not fixed there: each is a matter of its own, not of the keyboard.

- Controls that do nothing for the mouse either, so they got no keyboard stop: the Audio recap mini player's More options; the transcript's Useful / Not useful; an audio recap's Like / Dislike (they change their look only, nothing is sent). What Teams does with each is still to be read.
- The Generate audio recap dialog: Missed, Mentions and Followed filter nothing, and its Close button is named "Generated audio recaps" for a screen reader.
- Meeting Recaps Home's Grid view changes nothing.
- A long AI summary or transcript without buttons can't be scrolled by keyboard; past a week's header on Home, Up and Down start again at a row's first button (cell_rows.mjs keeps one column).
- People's pictures (Avatar.qml) and links inside a Text are still mouse only in these views.
- tools/lint/qml-keyboard-baseline.json: SettingsView and EffectTile are one below their baseline since before round e.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each control listed does what Teams' does, or is gone as Teams has it, with a test
- [ ] #2 The Generate dialog's filters filter, and its Close is named Close
- [ ] #3 A long summary or transcript scrolls by keyboard, and a person's picture and a link in a text are reachable by keyboard where Teams' are
- [ ] #4 The baseline is exact for SettingsView and EffectTile
<!-- AC:END -->
