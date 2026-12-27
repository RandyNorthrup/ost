---
id: TASK-1351
title: 'Chat: the first cloud file picked in the Shared tab is never sent'
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-27T21:00:00Z'
updated_date: '2026-12-27T21:51:00Z'
labels:
  - bug
  - files
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a chat's Shared tab, Upload > Attach cloud files: the first file you pick is never sent, and nothing says so. With the next one an empty list is handed on instead, and both files are gone from the tab. A file that can't be read isn't said either. Upload from this device isn't affected.

Found while reading the tab's code; seen in a QML test on 0.6.9 and on main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A cloud file picked in the Shared tab goes to the chat once it's read: the first one, the next ones, each once, and two picked together in one message
- [x] #2 One that can't be read is said, and the others still go
- [x] #3 One Teams didn't take is said once, stays picked and goes with the next
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Judge from the picked files themselves (CloudAttach.pending), as the tab runs while they change; hear CloudAttach's failed; one handler, so a refusal is said once.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The tab's sendPicked ran on CloudAttach's busy and pending changes and asked busy and hasFiles, two bindings that hadn't followed the change yet: the first file wasn't seen, the next pass had an empty list, which was handed on, and the picked files were cleared.
- #1-#3: tst_shared_tab_cloud_files.qml (new), a real Conversation with its Shared tab: 6 passed on Qt 6.11.2 and on 6.10.2. Before the fix all four of its tests were red.
- Four drills, each red at the predicted test: the two bindings asked again (all four), failed not heard, both changes heard (said twice), the files not cleared (sent again).
- Not seen with a real chat: the send itself is the call Upload from this device makes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Upload > Attach cloud files in a chat's Shared tab sends what you pick, the first file too, and says one that can't be attached.
<!-- SECTION:FINAL_SUMMARY:END -->
