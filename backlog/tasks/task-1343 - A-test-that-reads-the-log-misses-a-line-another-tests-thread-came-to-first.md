---
id: TASK-1343
title: A test that reads the log misses a line another test's thread came to first
status: To Do
assignee: []
created_date: '2026-12-27T19:48:00Z'
labels:
  - bug
  - tests
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The engine's test a_list_without_an_answer_is_logged_without_sharepoints_words was red in a cloud run on 2026-12-27 (claude/run-joint5: 4481 passed, this one failed): one of the four lines it waits for wasn't in the log it read. Nothing it tests had changed.
Cause (tracing-core 0.1.36, src/callsite.rs): while one subscriber is alive, tracing doesn't look for it when somebody comes to a log line for the first time, it asks that thread for its own. Another test's thread has none, so the line is marked as wanted by nobody, for the whole process, and the test that listens never gets it. Any test that reads its thread's log can turn a pull request red that way: log_lines(), and four captures of their own (net_timing_tests, webrtc_audio_loop_tests, webrtc_audio_setup_tests, the desktop's open_timing_tests).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test lets another thread come to a log line first and reads the line itself afterwards; without the change it is red every time
- [ ] #2 Every test that reads its thread's log is safe from it
- [ ] #3 The task says which earlier red runs it explains
<!-- AC:END -->
