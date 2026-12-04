---
id: TASK-0524
title: >-
  1:1 calls OST places to Teams desktop 26334: Teams adds no data line, so give
  / take control isn't offered
status: To Do
assignee: []
created_date: '2026-12-04T04:01:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0504 (2026-12-03, OST Test 3 on linuxlt calling OST Test 1 on testpc1, Teams 26334.1702). In the 2 minutes after the call connected, and in its re-offer when OST shared, Teams sent no x-data line (Teams 26304 on testpc2 adds it in its first re-offer, TASK-0503), so the data channel never opened and Teams offered no Request control on OST's share. When Teams 26334 places the call, it does add the line (about 50 s after connecting). Find out what Teams 26334 waits for (an endpoint capability in our call, our offer's own data line, ...) and do it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In a 1:1 call OST places to Teams 26334, the data channel opens and Teams offers Request control on OST's share
<!-- AC:END -->
