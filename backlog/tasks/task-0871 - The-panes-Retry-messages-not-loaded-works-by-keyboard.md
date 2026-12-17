---
id: TASK-0871
title: The pane's Retry (messages not loaded) works by keyboard
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-17T13:16:00Z'
updated_date: '2026-12-17T13:18:00Z'
labels:
  - bug
  - accessibility
  - 0.6.1
dependencies: []
references:
  - desktop/qml/MessagesLoadError.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
#694 (issue #671) added MessagesLoadError.qml: when the open chat's messages can't load, the pane says why and offers Retry. Its RetryButton is pointer-only (a TapHandler on a Rectangle): no Tab stop, no Enter or Space, and #693's keyboard lint counts it. Teams' buttons take the keyboard focus, press on Enter and Space and show Fluent's focus ring for the keyboard only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Retry is a Tab stop; Enter and Space retry; it is an accessible Button named Retry
- [x] #2 Fluent's focus ring shows when Retry has the keyboard's focus (Tab or Shift+Tab), not for a click
- [x] #3 tst_messages_load_error.qml checks the Tab stop, Enter, Space and the ring
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- RetryButton is now an AbstractButton: focusPolicy Qt.TabFocus (a Tab stop; a click doesn't take the focus), Space presses it natively, Return and Enter through Keys; Accessible.role Button, name Retry.
- The focus ring (2 px inside the edge, Fluent strokeFocus2: black, white in dark and High contrast) shows on visualFocus only (Tab, Shift+Tab, a shortcut).
- Found on the way: Item.focusReason is undefined on a plain Item in Qt 6.11 (it is a Control property), so a ring bound to it never shows (PreJoin.qml's cancelButton ring, reported to the coordinator).
- tst_messages_load_error.qml: test_retryByKeyboard (empty pane and bar): Tab reaches Retry with the ring, Return/Enter/Space retry, Tab moves on, Shift+Tab comes back with the ring, a mouse focus shows none. 7/7 pass locally (Qt 6.11.2, offscreen); qmllint 0 findings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The messages pane's Retry (issue #671's MessagesLoadError) now works by keyboard, as Teams' buttons do.

Changes (desktop/qml/MessagesLoadError.qml):
- RetryButton is an AbstractButton: a Tab stop (a click doesn't take the focus); Space, Enter and Return press it; an accessible Button named Retry.
- Fluent's 2 px focus ring shows for the keyboard's focus only (visualFocus).

Tests: tst_messages_load_error.qml checks the Tab stop, Return, Enter and Space, Tab and Shift+Tab, and that a mouse focus shows no ring, in the empty pane and in the bar over a kept timeline.
<!-- SECTION:FINAL_SUMMARY:END -->
