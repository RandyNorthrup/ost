---
id: TASK-1436
title: >-
  Calls: with the call group's last member removed, calls still go to the empty
  group
status: Done
assignee:
  - '@claude'
created_date: '2026-12-31T16:44:00Z'
updated_date: '2026-12-31T19:49:00Z'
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

Released versions do this too (0.6.15 has the same code). Until it is fixed: turn off what sends calls to the call group before you remove its last member.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With the call group's last member removed, or with any other change saved while the group is empty, no call is left going to it: the same as Teams saves
- [x] #2 A test per kind (every call, also ringing, unanswered calls), with voicemail allowed and not, is red without the change
- [x] #3 A group with members, and settings that don't use the group, are saved as before
- [x] #4 Settings read without a list of the group's members stay as they are
- [x] #5 The group is offered only with someone in it, and picking one that another device emptied since saves nothing
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. api::call_forwarding::without_empty_group: what Teams makes of the settings when it saves them with nobody in the group.
2. Every change of these settings goes through it (forwarding_change, call_group_change), so what Settings shows and what is saved are the same.
3. Tests per kind, with and without voicemail; a drill without it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built, 2026-12-31:
- api::call_forwarding::without_empty_group: what Teams makes of the settings when it saves them with nobody in the group. forwarding_change and call_group_change both end with it, so what Settings shows and what is saved are the same.
- It looks at the settings as they were read. When they don't say who is in the group, nothing is changed on its account.
- Picking the group in one of the three lists after another device emptied it saves nothing; Settings then shows what the service has. (The lists offer it only with someone in it, as before.)

Evidence (cloud runs with CI's Rust 1.93.1 and Qt 6.10.2; every drill's red tests were written down before the run):
- #1, #3: nothing_goes_to_an_empty_call_group and call_group_changes_reach_their_rule. With a member left, or with the calls going to a person, the settings stay as they are.
- #2: nothing_goes_to_an_empty_call_group has the six cases: every call, also ringing and unanswered calls, each with voicemail allowed and not. Without the rule each of the six comes out wrong (printed one by one, 6 of 6).
- #4: a_group_that_was_not_read_is_not_empty and forwarding_changes_reach_their_rule, red when a missing list counts as an empty one.
- #5: test_an_empty_call_group_is_not_offered in desktop/tests/tst_settings_calls_not_read.qml, its three lists red when the group is offered with nobody in it; calls_are_not_sent_to_a_group_emptied_elsewhere for the three lists, red without that rule.
- On the branch's last code the app's 1994 tests and the 922 Node tests are green. The engine's 57 of these settings and clippy were green just before its last small change (the place of a module line, one name in a test's list).

Teams' rule was read in its web files (26334), not watched live.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
With nobody left in the call group, OST now saves what Teams saves: calls that went to the group go to voicemail, or ring only you. Settings that don't say who is in the group stay as they are, and picking a group that another device emptied saves nothing.
<!-- SECTION:FINAL_SUMMARY:END -->
