---
id: TASK-0815
title: 'AudioRecapPlayer redeclares Window''s closing signal (Qt: invalid override)'
status: Done
assignee:
  - '@lint-debt-agent'
created_date: '2026-12-15T04:20:00Z'
updated_date: '2026-12-15T13:37:00Z'
labels:
  - qml
  - bug
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
AudioRecapPlayer.qml is a Window and declares its own signal closing(), which Window already has (closing(close)). Qt warns at every creation: qt.qml.invalidOverride ... Duplicate signal name: invalid override of property change signal or superclass signal. The recap window connects to it (p.closing.connect) to drop and destroy the player when it hides. Qt still lets the QML signal shadow the Window one, so the player works, but it is an override Qt calls invalid, it hides the Window signal from anything that reads the player as a Window, and the warning is noise in every log that opens an audio recap. Found by the lint-debt bench (TASK-0782), whose warnings diff listed it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The player's own signal has a name of its own; RecapWindow connects to that
- [x] #2 Creating, hiding and closing the player prints no invalidOverride warning
- [x] #3 Hiding the player still tells the recap window once, which drops and destroys it
- [x] #4 A test guards against any Window-rooted QML file redeclaring one of Window's own signals
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Rename the player's signal (dismissed) and connect RecapWindow to it.
2. A QML test: hiding sends dismissed once; close() sends Window's closing with its event and dismissed once; no invalid-override warning.
3. A node guard: no Window-rooted file redeclares Window's signals (list from Qt 6.10's plugins.qmltypes).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Behaviour checked with Qt's qml tool (offscreen): with `signal closing()` the QML signal shadows Window's (close() never reaches a closing handler with its event); renamed, close() sends Window's closing(close) and dismissed once, and the warning is gone.
- Both new tests fail on main (the invalid-override warning, no close event, no dismissed) and pass with the fix. Node tests 414 pass; qmltestrunner (laptop, Qt 6.11) 4/4.
- Not a Teams behaviour: an internal signal name, so no Teams comparison applies.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
AudioRecapPlayer's own signal is `dismissed` (merged as #618): it no longer redeclares Window's `closing(close)`, so Qt's "Duplicate signal name: invalid override" warning is gone from every audio recap, and the player keeps Window's own closing. RecapWindow connects to `dismissed` to drop and destroy the player, as before.

Tests: tst_audio_recap_player.qml (hiding sends dismissed once; close() sends Window's closing with its event and dismissed once; no invalid-override warning) and window_signals.test.mjs (no Window-rooted file redeclares one of Window's signals). Both failed on main and pass with the fix.
<!-- SECTION:FINAL_SUMMARY:END -->
