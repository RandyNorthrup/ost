---
id: TASK-0536
title: >-
  Coverage: Trouter, TUI, config, auth helpers, video effects and engine
  utilities tests
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T05:55:00Z'
updated_date: '2026-12-04T05:59:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Split the area: TUI (ratatui TestBackend + synthetic keys), Trouter (framing, registrar via the HTTPS harness, websocket against a local server), vfx crate, and config/auth helpers/engine utilities/main.rs.
2. Tests in new *_tests.rs module files hooked with a two-line #[cfg(test)] #[path] mod per source file.
3. Build/test on the build boxes, measure with covcheck.sh, iterate until each file >= 80% or document why not.
4. One PR stacked on the harness PR; CI + Codex clean; DRY merge check.
<!-- SECTION:PLAN:END -->
