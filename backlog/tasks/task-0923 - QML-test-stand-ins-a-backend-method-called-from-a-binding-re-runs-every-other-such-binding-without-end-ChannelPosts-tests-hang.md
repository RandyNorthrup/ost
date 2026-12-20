---
id: TASK-0923
title: >-
  QML test stand-ins: a backend method called from a binding re-runs every other
  such binding without end (ChannelPosts tests hang)
status: To Do
assignee: []
created_date: '2026-12-20T17:26:00Z'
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
- [ ] #1 A stand-in records its calls without notifying the bindings that made them, and a binding that calls a stand-in method is evaluated once
- [ ] #2 A qmltestrunner test of ChannelPosts with posts and replies loads in seconds, with no binding-loop warning from the stand-ins
- [ ] #3 The existing QML unit tests pass with the changed stand-ins
<!-- AC:END -->
