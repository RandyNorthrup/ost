---
id: TASK-0447
title: >-
  Post view: Open Copilot in the post window's header for users without a
  Copilot licence
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T09:15:00Z'
updated_date: '2026-12-02T09:49:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reported 2026-12-02: Teams' post window header (Open conversation in new window) has an Open Copilot button and OST's didn't. To add it only if Teams shows it to users without a Copilot licence.

Built so far: OST's post view and post windows have Teams' Open Copilot button and pane (TASK-0263), shown when compose_copilot_state's channelPost is on: the licensed or unlicensed channel flag (copilot.enableBizChatCopilotInChannelLicensed / ...Unlicensed) and channels.enableChannelCopilotInL2Header.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Whether Teams shows the button to a user without a Copilot licence is checked, and OST matches it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Check whether ost-test1 has a Copilot licence, and read Teams' rule for the post header's Copilot.
2. Check OST for a licensed and an unlicensed account.
3. Add the button for unlicensed users only if Teams shows it to them.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- ost-test1 is not unlicensed: it holds the Microsoft 365 Copilot Business trial licence (assigned 2026-11-15, the only account with one). OST's licence check says so too (composeCopilotJson.licensed true for ost-test1, false for OST Test 3).
- Teams' rule (26304 bundle 447247, CopilotFromChannelsL2Header): shown when the channel feature flag is on and either the user has a Copilot licence (enableLicenseCheckForCopilot && isCopilotLicenseAvailable) or both copilot.enableBizChatCopilotInChannelUnlicensed and the Copilot Starter policy (isCopilotStarterEnabledPolicy) are on. config-prod sets enableBizChatCopilotInChannelUnlicensed false (true only for local builds), and OST Test 3's ECS has no value for it. So Teams shows no Open Copilot to a user without a licence on this tenant.
- OST already has the button (TASK-0263), behind the same licence and flags (compose_copilot_state channelPost). Live on testpc1, --post-view-check in a 588 x 493 thread window of the TASK-0420 post: ost-test1 (spatest) gets "Open Copilot" in the header (licensed true, channelPost true); OST Test 3 gets none (licensed false, unlicensed flag unset, channelPost false). Teams on winpc as ost-test1 shows Open Copilot in the same window.
- Nothing to add: the button is left out for unlicensed users because Teams leaves it out for them. (OST doesn't read the Starter policy; with the unlicensed flag off it makes no difference.)
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Not applicable: no change. Teams shows the post window's Open Copilot only to users with a Copilot licence here, and OST already does the same (TASK-0263).

- ost-test1 has a Copilot licence (the Copilot Business trial), so Teams on winpc shows it the button. Teams' rule (bundle 447247) needs a licence, or the unlicensed flag plus the Copilot Starter policy; the unlicensed flag is off in Teams' production config and unset in OST Test 3's ECS.
- Live on testpc1 (--post-view-check, 588 x 493 thread window): OST as ost-test1 shows Open Copilot; OST as OST Test 3 shows none, as Teams would.
<!-- SECTION:FINAL_SUMMARY:END -->
