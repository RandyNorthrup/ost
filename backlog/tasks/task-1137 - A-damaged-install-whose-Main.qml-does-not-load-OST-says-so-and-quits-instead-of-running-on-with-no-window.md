---
id: TASK-1137
title: >-
  A damaged install whose Main.qml does not load: OST says so and quits, instead
  of running on with no window
status: To Do
assignee:
  - '@test-infra-agent'
created_date: '2026-12-25T05:22:00Z'
updated_date: '2026-12-25T22:32:00Z'
labels:
  - desktop
  - startup
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When Main.qml (or a file it needs) does not load, for example after a damaged or half-finished install or update, the release build prints Qt's error to its log and then keeps running with no window: the user sees nothing open. Because that process holds the single-instance socket, every later start hands its launch to it and quits, so nothing opens on a second start either, or from the launcher, a Teams link or autostart, until the process is killed or the user logs out. Found with TASK-1136, which makes test-harness runs quit at once with status 7 on the same signal (QQmlApplicationEngine::objectCreationFailed) but left release builds as they were.\n\nProposal: use the same hook in every build. On a load failure OST writes the file and Qt's errors to its log, shows a desktop notification through the notification service it already uses ("OST could not start: part of its installation is missing or damaged. Reinstall OST.", with the log's path), releases the single-instance socket and quits with a non-zero status, so a second start tries again instead of handing over to a process with no window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A release build whose Main.qml does not load quits within a few seconds with a non-zero status, after logging the file and Qt's errors
- [ ] #2 The user is told: a desktop notification says OST could not start because its installation is damaged, and where the log is
- [ ] #3 The single-instance socket is released, so the next start loads again instead of handing its launch to a process with no window
- [ ] #4 A test makes Main.qml fail to load in a release-like build and checks the exit status, the log line and that a second start runs on its own
<!-- AC:END -->
