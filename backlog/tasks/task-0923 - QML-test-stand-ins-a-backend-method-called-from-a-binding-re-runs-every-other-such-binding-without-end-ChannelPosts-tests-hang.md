---
id: TASK-0923
title: >-
  QML test stand-ins: a backend method called from a binding re-runs every other
  such binding without end (ChannelPosts tests hang)
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-20T17:26:00Z'
updated_date: '2026-12-20T17:33:00Z'
labels:
  - tests
  - qml
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The QML unit tests' backend stand-ins (tools/lint/backend_qmltypes.py --mocks, TASK-0818) record each call with mockCalls = mockCalls.concat(...). A method called from a binding (SeeMoreRules' projectAgentBots, teamAgentApp, copilotApps and chatAgentBots call backend.ecsSetting) reads mockCalls, so the binding depends on it, and then writes it, which notifies every other binding that called a stand-in method. They re-run each other without end while the copied array grows. A qmltestrunner test of ChannelPosts with two posts and a reply printed 2.5 million "Binding loop detected" lines and took 23 s on linuxlt (Qt 6.10.2); in CI's container it was killed at 120 s before its first test line (TASK-0918's ChannelPosts test). The app itself is not affected: the real backend's methods change no property.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A stand-in records its calls without notifying the bindings that made them, and a binding that calls a stand-in method is evaluated once
- [x] #2 A qmltestrunner test of ChannelPosts with posts and replies loads in seconds, with no binding-loop warning from the stand-ins
- [x] #3 The existing QML unit tests pass with the changed stand-ins
- [x] #4 tools/ci/qml-tests.sh fails a QML test file whose output has a "Binding loop detected" line
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-20, CI agent, on linuxlt (Qt 6.10.2), with the compose agent's repro (ChannelPosts with two posts and a reply, the stand-ins as host backends):
  - The repro didn't hang there. It printed 2,554,438 lines, nearly all "Binding loop detected" for SeeMoreRules' projectAgentBots, teamAgentApp, copilotApps and chatAgentBots (each calls backend.ecsSetting), and took 23 s. In CI's container that ran past qmltestrunner's 120 s.
  - Cause: the stand-ins' mockCall did `mockCalls = mockCalls.concat(...)`. A binding that called a method read mockCalls (a dependency) and wrote it (a notification), so every binding that had called one re-ran, called again and notified the others. They kept re-running each other while the copied array grew. ChannelPosts itself has no loop, and the real backend's methods change no property.
- Fix (tools/lint/backend_qmltypes.py --mocks): calls go into mockRec.calls, a plain object's array that mockCalls is, in place. A binding that calls a method depends on neither, so neither a call nor a test's `mockCalls = []` re-runs it. Tests read and reset mockCalls as before.
- Results:
  - The repro now loads in 1.6 s, with no binding-loop line.
  - All 23 QML test files pass with the new stand-ins.
  - The new desktop/tests/tst_backend_mock_bindings.qml checks that three bindings calling methods run once each, that calls and a reset re-run none, and that a new return value re-runs each once.
  - Red drill: against main's stand-ins it fails, with the bindings having run [3,2,1] times instead of once and 10 binding-loop lines.

- The guard: tools/ci/qml-tests.sh now fails a test file whose output has a "Binding loop detected" line (coordinator, 2026-12-20).
  - On main, in CI's container (Lint job of run 50651963140 at 655ce1c6f), three files already printed them: tst_app_rail_badge.qml 820 (AppRail's Image sources, Theme.regional), tst_avatar_placeholder.qml 50 and tst_profile_card_first_frame.qml 32 (Theme.regional). linuxlt gives the same counts.
  - With the fixed stand-ins all three print none and still pass, so none of their assertions needed the loop.
  - qml-tests.sh on linuxlt passes all 22 files. Red drill with main's stand-ins: it fails those three (820, 50 and 32 lines) and the new test.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The QML unit tests' backend stand-ins no longer make bindings re-run each other without end. A ChannelPosts test with posts now loads in 1.6 s instead of running past qmltestrunner's 120 s in CI (TASK-0918's test can be written).

Cause: each stand-in method recorded its call with `mockCalls = mockCalls.concat(...)`. Called from a binding (SeeMoreRules' four ECS lists call backend.ecsSetting, made once per ChannelPosts), it made the binding depend on mockCalls and notified every other binding that had called one. On linuxlt that was 2.5 million "Binding loop detected" lines and 23 s. ChannelPosts itself has no loop, and the app is not affected: the real backend's methods change no property.

Changes:
- tools/lint/backend_qmltypes.py: the stand-ins record calls in mockRec.calls (in place), which mockCalls is. A binding that calls a method depends on neither. Tests read and reset mockCalls as before; mockReturns still re-runs the bindings that called a method when a test changes it.
- desktop/tests/tst_backend_mock_bindings.qml: bindings calling methods run once; calls and a reset re-run none; a new return value re-runs each once.

Tests (linuxlt, qmltestrunner offscreen as tools/ci/qml-tests.sh runs it):
- The new test passes.
- Red drill: against main's stand-ins it fails ([3,2,1] runs, 10 binding-loop lines).
- The ChannelPosts repro loads in 1.6 s with no binding loop.
- All 23 QML test files pass.
- python3 -m unittest tools/lint/test_qmllint.py.

Also: tools/ci/qml-tests.sh fails a test file whose output has a "Binding loop detected" line.
- On main in CI's container, three tests passed through such lines: tst_app_rail_badge 820, tst_avatar_placeholder 50, tst_profile_card_first_frame 32. All of them came from the stand-ins.
- With this fix the three print none and still pass, so none of their assertions depended on the loop.
- Red drill: with main's stand-ins the script fails exactly those three, plus the new test.
<!-- SECTION:FINAL_SUMMARY:END -->
