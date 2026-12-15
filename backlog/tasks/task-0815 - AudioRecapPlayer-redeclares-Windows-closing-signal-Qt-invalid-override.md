---
id: TASK-0815
title: 'AudioRecapPlayer redeclares Window''s closing signal (Qt: invalid override)'
status: To Do
assignee: []
created_date: '2026-12-15T04:20:00Z'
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
- [ ] #1 The player's own signal has a name of its own; RecapWindow connects to that
- [ ] #2 Creating, hiding and closing the player prints no invalidOverride warning
- [ ] #3 Hiding the player still tells the recap window once, which drops and destroys it
- [ ] #4 A test guards against any Window-rooted QML file redeclaring one of Window's own signals
<!-- AC:END -->
