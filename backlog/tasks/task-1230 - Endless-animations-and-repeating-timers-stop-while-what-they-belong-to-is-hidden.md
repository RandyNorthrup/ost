---
id: TASK-1230
title: >-
  Endless animations and repeating timers stop while what they belong to is
  hidden
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-26T23:24:00Z'
labels:
  - performance
  - qml
dependencies: []
references:
  - desktop/qml/AnalyticsView.qml
  - desktop/qml/LoopChromeBar.qml
  - desktop/qml/ReasoningBlock.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An animation written as 'SequentialAnimation on opacity { running: parent.visible; loops: Animation.Infinite; ... }' doesn't read its own item's visible: an animation has no parent property, so the bare name is looked up in the component and gives the parent of the component's root. The animation therefore keeps running while its item is hidden, which costs power for nothing.

Seen by reading the code (2026-12-26): AnalyticsView.qml:161 and LoopChromeBar.qml:128 (loading skeletons). ReasoningBlock.qml:247 has the same line inside an inline component; its effect isn't checked yet. The pattern was confirmed in a small QML test (item hidden, its opacity still animated), not in the app.

Look for every case of the kind, not only these three: running: parent.<x> inside an animation, running: true with loops: Animation.Infinite inside something that can be hidden, and repeating Timers with the same pattern. Read each through the item's own id.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every endless animation and repeating timer in desktop/qml is listed in the notes with what stops it while its item is hidden, or why it has to go on
- [ ] #2 AnalyticsView's and LoopChromeBar's loading skeletons run no animation while hidden, and still animate while shown
- [ ] #3 ReasoningBlock's spinner is decided by a test: fixed if it runs while hidden, else noted as right
- [ ] #4 A QML test counts the running animations of a hidden skeleton: red on the code before the fix, green after
<!-- AC:END -->
