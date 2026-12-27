---
id: TASK-1356
title: Report a concern lists people without a name too
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-27T21:32:00Z'
labels:
  - chat
  - calling
  - parity
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Report a concern for a meeting (in the call, and from a meeting chat's menu) offers the people to report by name. Someone no lookup gives a name (a deleted or hidden account, a failed lookup) is left out of a meeting chat's list; in a call someone in the roster without a name is an empty line. Somebody like that may be exactly who one wants to report.

What Teams does (its web client's code, read 2026-12-27; the dialog in the meeting and the one after it): the picker lists every member but you, and shows the id of someone without a name, in the list and on the chosen pill. The search looks at names only. The report carries the ids of the people chosen, which is what OST sends already.

OST can say it better than an id alone, but two people without a name must not look the same here: reporting the wrong one would be worse than not finding them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Report a concern lists the meeting's people without a name, in a call and from a meeting chat's menu, as "Unknown user" and so that two of them can be told apart
- [ ] #2 The report sends the id of the one chosen; the words shown for them are never sent
- [ ] #3 A meeting that hides its attendees' names shows no more about them here than its roster does
- [ ] #4 Tests: the list, the pill and the report for one named and two nameless people, red without the change
<!-- AC:END -->
