---
id: TASK-1393
title: >-
  Manage team and OneDrive: a question or an upload stays with the team, channel
  or folder it was opened for
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-31T10:23:00Z'
updated_date: '2026-12-31T23:42:00Z'
labels:
  - teams
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Delete, Leave, Archive, Hide all channels, Edit team details and Change team picture asked about one team. When another team's page opened under the question (See all members in a channel's own window), the answer changed that other team. The same held for Deny all join requests, the tag dialogs, a new webhook, removing an app, and a channel's Leave, Archive, Delete, Edit, email address, notifications and moderators. OneDrive's Files and Folder upload went into the folder shown when the system's dialog answered, not the one they were picked for.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A question or dialog about a team or channel acts on the one it was opened for, whatever page opens meanwhile
- [x] #2 Manage team and Manage channel close what is open over them when they show another team or channel
- [x] #3 OneDrive's Files and Folder upload go into the folder they were picked for, and not at all once somebody else is signed in
- [x] #4 Tests for each of them, each with a red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Fixed in 0.6.14 first; the same fix came to main with that release's merge-back. On main Deny all join requests also takes only the people without an answer at the moment it opens.
- What is asked keeps the team's or channel's id, thread and name, taken together as it opens; Manage team and Manage channel close what is open over them when they show another one.
- #1 to #4, by tests: desktop/tests/tst_what_is_asked_keeps_its_team.qml, 35 passed on Qt 6.11.2 and 6.10.2, with the app's own dialogs and pages and a stand-in backend.
- 33 faults put in one at a time on main's version, each red at exactly the tests predicted, on both Qt versions.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Questions and dialogs about a team or a channel, and OneDrive's uploads, stay with the team, channel or folder they were opened for, whatever page opens meanwhile. Released in 0.6.14 and on main with that release's merge-back. Tests in desktop/tests/tst_what_is_asked_keeps_its_team.qml, each with a red drill.
<!-- SECTION:FINAL_SUMMARY:END -->
