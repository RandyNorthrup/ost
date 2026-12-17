---
id: TASK-0871
title: The pane's Retry (messages not loaded) works by keyboard
status: To Do
assignee: []
created_date: '2026-12-17T13:16:00Z'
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
- [ ] #1 Retry is a Tab stop; Enter and Space retry; it is an accessible Button named Retry
- [ ] #2 Fluent's focus ring shows when Retry has the keyboard's focus (Tab or Shift+Tab), not for a click
- [ ] #3 tst_messages_load_error.qml checks the Tab stop, Enter, Space and the ring
<!-- AC:END -->
