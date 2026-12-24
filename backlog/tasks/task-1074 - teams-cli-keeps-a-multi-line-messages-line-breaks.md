---
id: TASK-1074
title: teams-cli keeps a multi-line message's line breaks
status: To Do
assignee: []
created_date: '2026-12-24T06:29:00Z'
updated_date: '2026-12-24T06:31:00Z'
labels:
  - cli
  - 0.6.5
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the send-path audit (2026-12-24, at 14861816f). The TUI offers Ctrl+Enter for a new line (src/tui/compose.rs:208, src/tui/app.rs:326-328) and the CLI send takes newlines, but send_message_with_client wraps the text in <p> without turning newlines into <br> (src/api/chat.rs:2382-2384), unlike the desktop's plain_html (src/api/outbox.rs:863-867). A multi-line message arrives as one run-on line.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A multi-line message from the TUI and from teams-cli send arrives with its line breaks, as the desktop sends it
- [ ] #2 A test of the HTML sent for a three-line message, red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
A code trace (send-path audit, 2026-12-24); not yet confirmed or reproduced.
<!-- SECTION:NOTES:END -->
