---
id: TASK-1455
title: >-
  Calls: Unmute during a consult that asks for your agreement says why nothing
  opens
status: In Progress
assignee:
  - '@coverage-agent'
created_date: '2027-01-01T01:16:00Z'
labels:
  - bug
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While you consult someone (a second call, before a transfer) and that call's recording needs you to agree, OST keeps the mic off (TASK-1324): the question is asked only once the consult is the call the window shows. Pressing Unmute meanwhile does nothing and the window doesn't say why. The press should say it, and where you can agree.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Pressing Unmute in a consult whose recording needs our agreement shows a card in the call window: why the mic stays off, and that merging the calls lets you agree while ending the consult goes back to the first call. It goes once the mic is open, or the consult or the call is over
- [ ] #2 The card is shown in a 1:1 call too and doesn't cover the consult's banner with the buttons it names
- [ ] #3 Leaving during a consult tells the window that the consult is over, so the next call shows no banner of it
<!-- AC:END -->
