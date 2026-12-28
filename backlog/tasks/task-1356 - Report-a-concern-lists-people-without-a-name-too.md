---
id: TASK-1356
title: Report a concern lists people without a name too
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-27T21:32:00Z'
updated_date: '2026-12-28T09:03:00Z'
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
- [x] #1 Report a concern lists the meeting's people without a name, in a call and from a meeting chat's menu, as "Unknown user" and so that two of them can be told apart
- [x] #2 The report sends the id of the one chosen; the words shown for them are never sent
- [x] #3 A meeting that hides its attendees' names shows no more about them here than its roster does
- [x] #4 Tests: the list, the pill and the report for one named and two nameless people, red without the change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
List people by id, on top of TASK-1350's member list; 'Unknown user' with as much of the id as tells two apart; turn a hidden person's stand-in back into the id before the report goes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Checked in the cloud on Ubuntu 26.04: the unit tests, every QML test file, the report's tests six times at each of nine frame times, and a walk through a masked meeting in the built app that read 9,957 strings and found no hidden name. 17 single changes (3 in Rust, 14 in QML and JavaScript) each turned a test red.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Report a concern lists people without a name, in a call and from a meeting chat's menu, as 'Unknown user' with the start of the id. Only ids are sent. From a meeting that hides names, the report now carries the person's id instead of a stand-in that named nobody; the dialog shows no part of a hidden person's id.
<!-- SECTION:FINAL_SUMMARY:END -->
