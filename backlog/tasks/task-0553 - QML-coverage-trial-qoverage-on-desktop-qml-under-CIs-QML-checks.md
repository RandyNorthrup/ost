---
id: TASK-0553
title: 'QML coverage trial: qoverage on desktop/qml under CI''s QML checks'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-05T09:42:00Z'
labels:
  - testing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy asked whether QML coverage can be measured. The only maintained FLOSS tool is qoverage (GPL-3.0, pre-alpha, line coverage only). Try it on desktop/qml (362 files, ~172k lines) against the QML that CI's automated checks run (the startup guard and the video tile test), and either report a trustworthy figure next to the Rust ones or document, with evidence, why it isn't one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 qoverage is run on all of desktop/qml under CI's QML checks, with the steps written down so the run can be repeated
- [ ] #2 docs/testing/coverage.md has a QML section: the result, the tool's gaps as measured on OST's QML, and whether the figure can be quoted
<!-- AC:END -->
