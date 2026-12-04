---
id: TASK-0537
title: 'Coverage: desktop backend helpers tests'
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
Part of TASK-0529 (statement coverage at least 80% for the OpenSSF silver badge). Tests must check behaviour and edge cases (no tests that only execute code), production behaviour stays the same, and the network code is driven through the local HTTPS test server (src/test_support.rs). Area: desktop/src (the backend's helper functions outside the QObject, ka_sandbox.rs, presenting.rs, room_remote.rs, work_location.rs, video_effects.rs, clip_frames.rs, launcher_badge.rs, rich_text.rs, teams_link.rs, settings_search.rs, timeline_cache.rs and the rest). Pure logic is moved out of Qt-thread code only where that keeps behaviour identical.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The desktop crate's pure logic (JSON shaping for QML, link handling, layouts, caches) is tested for behaviour and edge cases
- [ ] #2 The notes list what in desktop/src can only run with a Qt event loop, a device or a live account, and why
<!-- AC:END -->
