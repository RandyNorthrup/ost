---
id: TASK-0536
title: >-
  Coverage: Trouter, TUI, config, auth helpers, video effects and engine
  utilities tests
status: To Do
assignee: []
created_date: '2026-12-04T05:55:00Z'
labels:
  - testing
dependencies:
  - TASK-0529
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: src/trouter, src/tui (with ratatui's test backend), src/config, src/auth (aad.rs, broker.rs, skype.rs, spa.rs), src/i18n.rs, src/policy.rs, src/net.rs, src/html_safe.rs, src/feedback.rs, src/private_files.rs and the other engine utilities, src/main.rs's argument handling, and vfx/src.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Trouter framing and registration, the TUI's screens and keys, config and policy are tested for behaviour and edge cases
- [ ] #2 Each of these files reaches at least 80% line coverage, or the notes say which lines can't be reached in tests and why
<!-- AC:END -->
