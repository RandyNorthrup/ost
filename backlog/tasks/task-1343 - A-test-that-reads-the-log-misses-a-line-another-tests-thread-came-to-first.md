---
id: TASK-1343
title: A test that reads the log misses a line another test's thread came to first
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T19:48:00Z'
updated_date: '2026-12-27T20:35:00Z'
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
- [x] #1 A test lets another thread come to a log line first and reads the line itself afterwards; without the change it is red every time
- [x] #2 Every test that reads its thread's log is safe from it
- [x] #3 The task says which earlier red runs it explains
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
test_support::keep_log_lines() keeps a second subscriber alive that takes nothing: with two, tracing asks them all instead of the thread that happens to come first. log_lines() calls it, and so do the four captures of their own (net_timing_tests, webrtc_audio_loop_tests, webrtc_audio_setup_tests, the desktop's open_timing_tests). The test a_line_another_thread_came_to_first_is_read lets another thread come to a line first.
Earlier red runs it explains: claude/run-joint5 (4481 passed, 1 failed) and claude/run-1077-box (5007 passed, 1 failed), both 2026-12-27 and both a_list_without_an_answer_is_logged_without_sharepoints_words. The neighbour that came to its line first is only_the_recent_service_must_answer: it asks the same lists, and its thread reads no log.
Cloud run on 74f19f777, 2026-12-27: without the second subscriber the new test was red in 20 of 20 runs, and so was the old one run beside only_the_recent_service_must_answer; with it none in 20 each, and the engine's whole suite passed three times (5003 tests).
<!-- SECTION:FINAL_SUMMARY:END -->
