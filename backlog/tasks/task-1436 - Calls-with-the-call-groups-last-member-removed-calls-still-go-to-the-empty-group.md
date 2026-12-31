---
id: TASK-1436
title: >-
  Calls: with the call group's last member removed, calls still go to the empty
  group
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-31T16:44:00Z'
updated_date: '2026-12-31T17:04:00Z'
labels:
  - settings
  - calls
  - bug
dependencies: []
references:
  - src/api/call_forwarding.rs
  - desktop/src/backend.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Settings > Calls: calls can go to your call group in two ways: every call or the ones that also ring (callForwardingSettings.targetType "Group"), and unanswered calls (unansweredCallSettings.targetType "Group"). When the last member is removed there (api::call_forwarding::call_group_remove), both stay as they are, so those calls ring nobody.

Teams changes both whenever it saves these settings with an empty group: every call goes to voicemail, also ringing the group is turned off, and unanswered calls go to voicemail, or nowhere when the calling policy has voicemail off. Read in Teams' web files (26334) on 2026-12-31, not seen live.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the call group's last member removed, or with any other change saved while the group is empty, no call is left going to it: the same as Teams saves
- [ ] #2 A test per kind (every call, also ringing, unanswered calls), with voicemail allowed and not, is red without the change
- [ ] #3 A group with members, and settings that don't use the group, are saved as before
- [ ] #4 Settings read without a list of the group's members stay as they are
- [ ] #5 The group is offered only with someone in it, and picking one that another device emptied since saves nothing
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. api::call_forwarding::without_empty_group: what Teams makes of the settings when it saves them with nobody in the group.
2. Every change of these settings goes through it (forwarding_change, call_group_change), so what Settings shows and what is saved are the same.
3. Tests per kind, with and without voicemail; a drill without it.
<!-- SECTION:PLAN:END -->
