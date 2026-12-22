---
id: TASK-0942
title: >-
  CI: run the harness's no-account layout modes offscreen and fail on QML load
  errors
status: To Do
assignee: []
created_date: '2026-12-21T11:25:00Z'
updated_date: '2026-12-21T11:26:00Z'
labels:
  - ci
  - tests
  - desktop
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A QML file the app's module doesn't list (desktop/build.rs' qml files) loads nowhere, yet CI passes: qmllint reads the files on disk, qmltestrunner tests load desktop/qml directly, and cargo's tests never start the app (#839's MeetingChatCard.qml, caught by the coordinator; #836 makes an unlisted desktop/qml file a build error, which covers that case but not a type the module can't resolve). A harness build in CI should also run every --*-test=layouts-style mode that needs no account (the first: --meeting-chat-card-test=layouts, TASK-0931), offscreen (QT_QPA_PLATFORM=offscreen, a throwaway never-signed-in profile, OST_NO_KEYRING=1), and fail on any "is not a type" or "Cannot" line in its output, and on a mode that doesn't reach its DONE line. The general guard for module-membership and load-order bugs. Likely owner: the CI agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 CI (ci.yml, or agent-build.yml's harness kind) runs each no-account harness mode offscreen against the build it made, with a time limit, and the job fails on an "is not a type" / "Cannot" line or a missing DONE line
- [ ] #2 The modes it runs are found, not listed by hand (e.g. a harness-flags marker for no-account modes), so a new one is covered without a CI change
- [ ] #3 Red-drilled: a QML file dropped from build.rs' list, and a broken type in a covered component, each fail the step
<!-- AC:END -->
