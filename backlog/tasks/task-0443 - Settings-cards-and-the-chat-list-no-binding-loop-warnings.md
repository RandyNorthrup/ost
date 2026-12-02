---
id: TASK-0443
title: 'Settings cards and the chat list: no binding loop warnings'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T09:15:00Z'
updated_date: '2026-12-02T09:49:00Z'
labels:
  - desktop
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reported 2026-12-02: "Binding loop detected" warnings at desktop/qml/SettingsParts.qml:113 (a settings card's trailing control) and desktop/qml/ChatList.qml:1048 (the list's height). They are noise in every log and each one re-evaluates layout.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Neither warning appears any more where it did, with the same layout and behaviour as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce both warnings and find each loop.
2. Break the loop without changing what is computed.
3. Check the warnings are gone in a live run.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- SettingsParts.qml:113 (QML Loader, property "y"): reproduced on testpc1 (OST Test 3, 26 warnings at start-up, one per settings card with a control) and with a minimal card plus Toggle under qmltestrunner. The trailing Loader's y read the Loader's own height; setting y makes the Loader resize itself (QQuickLoader geometryChange -> _q_updateSize), which re-entered the y binding. Reading the control's height (item.height, which is what the Loader's height is, as it has no size of its own) gives the same value without the loop: the minimal card stops warning and its height (77.3) and header (36) are unchanged.
- ChatList.qml:1048 (Flickable "height"): reproduced on testpc1 at start-up with main's ChatList. The list's onHeightChanged ran updateJump at once, which can flip jumpShown, which the same height binding reads. updateJump now runs just after the height is set (Qt.callLater); the Jump to bar logic is unchanged.
- Live: with both fixes, three runs on testpc1 (OST Test 3 twice, ost-test1 once) log no "Binding loop" at all; the baseline run with main's ChatList logged the ChatList one.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removes two "Binding loop detected" warnings without changing layout or behaviour.

- SettingsParts.qml (Card's trailing Loader, y): it is centred by the loaded control's height instead of the Loader's own height. They are the same value, but setting y resized the Loader and re-entered the binding.
- ChatList.qml (the list's height): the Jump to bar check runs just after a height change (Qt.callLater) instead of inside it, since the bar showing changes that height.

Checked on testpc1 (WSLg, OST Test 3 and ost-test1): the warnings, 26 and 1 per start before, are gone; a minimal card under qmltestrunner keeps its height and header.
<!-- SECTION:FINAL_SUMMARY:END -->
