---
id: TASK-0934
title: >-
  Mandatory blur from the meeting branding policy (requireBackgroundEffect), as
  Teams reads it
status: To Do
assignee: []
created_date: '2026-12-21T04:11:00Z'
updated_date: '2026-12-21T04:12:00Z'
labels:
  - calls
  - video-effects
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334.1703.5459.7547 reads its Calling setting enableMandatoryBackgroundPolicy as a policy-backed setting: the user's effective teamsMeetingBrandingPolicy.requireBackgroundEffect (its policy-backed settings map in async-entry, read 2026-12-21). OST reads enableMandatoryBackgroundPolicy as an ECS key (backend_calling.rs video_background_policy mandatoryBlur, video_effects.rs enforcement), so an organization's branding policy that requires a background effect doesn't reach OST: None stays None instead of Blur, and the pane shows no "Your org sets background to Blur" banner. Built so far: the enforcement and the banner exist (TASK-0641, video_backgrounds.mjs applied/banner, video_effects.rs); only the source of the flag is wrong. The branding policy is already fetched for the organization's backgrounds (api::meeting_branding::tenant_backgrounds).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST takes mandatory blur from the effective teamsMeetingBrandingPolicy.requireBackgroundEffect (with ECS enableMandatoryBackground), as Teams does, for both the applied background and the banner
- [ ] #2 Unit tests for the policy on, off and absent
- [ ] #3 Checked live with a test-only branding policy on one test account, through the coordinator (tenant-wide branding settings go to Randy)
<!-- AC:END -->
