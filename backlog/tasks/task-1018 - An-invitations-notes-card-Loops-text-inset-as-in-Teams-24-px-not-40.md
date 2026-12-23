---
id: TASK-1018
title: 'An invitation''s notes card: Loop''s text inset as in Teams (24 px, not 40)'
status: To Do
assignee: []
created_date: '2026-12-23T04:52:00Z'
labels:
  - calendar
  - parity
  - loop
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An invitation's meeting notes card (TASK-0936) shows Loop's page with its text 40 px in from the card's edge in OST, against 24 px in Teams desktop 26334. cal50 (2026-12-22, testpc2, Teams 26334.1708.5530.6563) read the same Loop bundle in both (loopPageContainer.ce9559708ddb04db-1.js), with the same inline values from the host. Teams' canvas (scriptor-canvas) is 599 px wide with --scriptor-canvasLeftMargin 24px and paragraphContentWidth 541px. OST's canvas is 602 px with 40px and 512px. Loop works the margin out once from the computed CSS of pageContainer, pageFrame and pageBody (their left padding and margin), not from anything the host hands it. The likely cause is a 600 px width breakpoint in Loop's stylesheet, which OST's 602 px canvas crosses and Teams' 599 px doesn't. That isn't proven yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The cause is measured: the computed padding and margin of pageContainer, pageFrame and pageBody in both, and the canvas width at which Loop's margin changes from 24 to 40 px.
- [ ] #2 OST's notes card gives Loop the same canvas width as Teams' card at the same window size, so the text sits 24 px in, side by side with Teams in Light, Dark and High contrast.
- [ ] #3 A test pins the card's content width to Teams' (below the breakpoint), with a red drill on today's width.
<!-- AC:END -->
