---
id: TASK-1420
title: >-
  Message box: the rest of a numbered list keeps its start and an item only
  touched by the marking stays, as in Teams
status: To Do
assignee:
  - '@callbar-agent'
created_date: '2026-12-31T02:02:00Z'
updated_date: '2027-01-01T00:07:00Z'
labels:
  - compose
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two small differences to Teams 26334's message box, read on a test PC on 2026-12-28 (the readings are in TASK-1173's notes). Shift+Tab on the middle item of a numbered list that starts at 3 leaves the rest of the list starting at 3 again in Teams, and at 1 in OST. An item that the marking only touches at its edge (marked from the end of one item into the next, or up to the start of the next) isn't moved by Tab in Teams; OST's behaviour there isn't compared yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Taking an item out of the middle of a numbered list that starts at 3 leaves the rest as a list that starts at 3 again; one that starts at 1 goes on at 1, as today
- [ ] #2 Tab and Shift+Tab leave an item alone when the marking only touches its end or its start; checked in OST first and changed only if it differs
- [ ] #3 Both are in exported_code_blocks with a red drill by name
- [ ] #4 Shift+Tab in the first item of a list in a table's cell is read in Teams (not among the 20 cases of 2026-12-28); OST takes the item out of the list there, and is changed only if Teams does something else
<!-- AC:END -->
