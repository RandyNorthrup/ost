---
id: TASK-0847
title: Focusing side by side with Teams through a Viva focus plan on a test account
status: To Do
assignee: []
created_date: '2026-12-17T00:30:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0607 AC #3 settled Focusing from Teams 26304's me-control table: on this tenant's test accounts, Viva's Focus mode timer, a booked focus-time event and moving that event to now all left Teams' status Available or Away, and Viva's Protect time settings have no status control outside a focus plan (2026-12-16, OST Test 1). Teams shows Focusing for Do not disturb with the presence service's focus extension, which Viva's focus plan sets. Enrolling a test account in a focus plan (Protect time ▸ Configure your focus plan ▸ Get started; Leave plan undoes it) is the remaining way to see Focusing live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test account in a Viva focus plan shows Focusing in Teams desktop during its plan's focus time, and OST's title bar and flyout show the same word, badge and colour side by side
- [ ] #2 The focus plan is left afterwards and its remaining focus-time events are removed, with the account's status back to what it was
<!-- AC:END -->
