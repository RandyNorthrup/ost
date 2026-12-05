---
id: TASK-0559
title: >-
  View more apps search: full height, clear button and No results found, as
  Teams desktop
status: To Do
assignee: []
created_date: '2026-12-05T15:29:00Z'
updated_date: '2026-12-05T15:39:00Z'
labels:
  - ui
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking TASK-0556 side by side with Teams 26334 on testpc1 (ost-test1, 2026-12-05). With text in View more apps' search box, Teams keeps the flyout at its full height (the rows found at the top, empty space under them) and shows a clear (X) button at the box's right end. When nothing matches, it shows "No results found", a divider and a "Search in Store" link (the tenant's appAcquisitionLinks[0], which searches the Store for the text). OST shrinks the flyout to the rows found, has no clear button and shows an empty list.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With a search typed, View more apps keeps its height and shows Teams' clear button, which empties the box, checked side by side with Teams desktop
- [ ] #2 When nothing matches, View more apps shows No results found and Search in Store, which opens the Store's search for the text
<!-- AC:END -->
