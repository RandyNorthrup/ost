---
id: TASK-0721
title: >-
  Video effects policy follow-ups as Teams: NoFilters hides the effects button,
  green screen and uploads gated
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T01:51:00Z'
updated_date: '2026-12-21T09:56:00Z'
labels:
  - parity
  - desktop
  - calls
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0641 (#410), from the meeting-extras agent's notes, verified against Teams 26304's code on testpc1 (2026-12-12):
- The pre-join and call bar Background effects button (w2 in ef8519e7b3156650) shows only with ECS Calling enableVideoBackground and either a policy other than NoFilters or organization images (tenantVideoBackgroundImages). The quick picker's backgrounds part follows the same rule (shouldShowBackgroundsPart).
- Green screen settings (useShouldShowGreenScreenSetting, 328a9de40da2ff63) need customVideoBackgroundsFilterByPolicy set to neither NoFilters nor BlurOnly.
- Add new (_getBackgroundsOperationItemsMetaDataBasedOnPolicy) also needs ECS Calling enableVideoBackgroundUserUpload. Animated backgrounds need AllFilters or BlurAndDefaultBackgrounds.
- The pre-join pane reads the same VideoEffectsState policy (check it live).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Background effects buttons (pre-join, call bar, video flyout) and the quick pickers' backgrounds part follow Teams' NoFilters rule (shown with organization images)
- [ ] #2 Green screen settings show only when Teams shows them (policy neither NoFilters nor BlurOnly)
- [ ] #3 Add new needs ECS enableVideoBackgroundUserUpload as Teams; animated backgrounds follow the policy
- [ ] #4 Unit tests for the rules; checked against Teams desktop
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-21, rules re-read from Teams 26334.1703.5459.7547's code (its hashed assets, kept local; only the rules are used):
  - The quick pickers' Backgrounds part (shouldShowBackgroundsPart, 540246): policy not NoFilters, or the organization's images. Those count only while ECS enableMandatoryTenantBackground is on.
  - The pre-join effects button (calling-app wh): with video extensibility (OST's Custom Filters) it is "Video effects", whatever the policy. Only the "Background filters" fallback (no extensibility, no auto adjust) needs enableVideoBackground and a policy other than NoFilters or organization images.
  - The call bar's button (unified-bar oq/oU) and the pane's title and tabs (video-effects-and-settings-panel 513320 T): "Video effects and settings" with enableVideoBackground and a policy other than NoFilters, or organization images, or extensibility. Otherwise "Video settings" ("Video settings and avatar" with avatars), with no Video effects tab, opening on Settings.
  - Green screen (useShouldShowGreenScreenSetting, 451822 and settings-app): needs a policy set and neither NoFilters nor BlurOnly, plus the preference (Calling enableGreenScreenVideoEffectPreference, on for desktop; or Host's key). It shows on desktop whatever the camera (disableToggleOnVideoEffectIncapable).
  - Add new (_getBackgroundsOperationItemsMetaDataBasedOnPolicy): not in a quick picker, policy AllFilters or unset, ECS enableVideoBackgroundUserUpload (on for desktop).
  - Animated backgrounds are Microsoft's images: shown under AllFilters and BlurAndDefaultBackgrounds, which OST's tiles already follow. Teams also drops them below 2 CPUs or 4 GB of browser-reported memory (useIsAnimatedBackgroundCompatible). OST doesn't apply that device check (outside this task).
  - Prod defaults: enableVideoBackground true, enableMandatoryTenantBackground true, enableDecorateMeetingBackground false.
- Implemented:
  - video_backgrounds.mjs: backgroundsPart, effectsOn, greenScreen, addNew, with unit tests (12/12; red-drilled).
  - CallBackend::video_background_policy: also returns policySet, videoBackground, userUpload, greenScreenPref, extensibility and tenantCount. It registers for the ECS-loaded refresh, so the call bar and Settings have the policy before any picker opens. That refresh only re-reads the policy until a picker has loaded backgrounds, so nothing more loads at start.
  - Wired in PreJoin's picker, VideoFlyout, VideoEffectsPane (title, tabs, Green screen settings), CallWindow (the button's name) and SettingsView (the Green Screen row and its colour preview).

- Found while reading Teams 26334's policy-backed settings (async-entry's setting map): customVideoBackgroundsFilterByPolicy is meetingPolicy.videoFiltersMode, not an ECS key. OST read it only from ECS, so a real meeting policy's VideoFiltersMode never reached OST (it showed AllFilters).
  - Now meeting_gates_of returns videoFiltersMode, and the settings load hands it to video_effects::set_filters_policy, which tells the views to re-read the policy. ECS' key is used only where the policy has none.
  - In the same map, enableMandatoryBackgroundPolicy is teamsMeetingBrandingPolicy.requireBackgroundEffect. OST still reads it from ECS. That's outside this task's criteria; it's left for a follow-up.

- 2026-12-21 live checks under the test-only meeting policy "OST-TEST VideoFiltersMode" (test-infra granted it to ost-test2 only at 07:37:59 UTC: a copy of Global with only VideoFiltersMode changed, Global untouched, systemd revert at 13:35). Teams 26334.1703.5459.7547; OST #827's harness at bde2de6db.
  - s49 (08:05, OST only): the policy reached OST at the first read. mt.callingPolicy.videoFiltersMode was NoFilters (the cached meeting policy too), while ECS' customVideoBackgroundsFilterByPolicy was empty, so reading only ECS would have missed it. The effects state followed: Green Screen and Add new hidden. The organization has 2 meeting backgrounds (tenantCount 2).
  - s52 (09:45-10:20, side by side; a test-only Meet now made by OST test2 and joined by Teams test2 and OST test2; testpc2's camera on its test pattern). OST and Teams matched:
    - pre-join picker: Backgrounds with None and the 2 organization images, no Blur; Filters and More video effects. OST's state matched; its picker said "turn on camera" because WSL has no camera.
    - Camera ▾: None and the 2 images, no Blur.
    - the pane: "Video effects and settings", the "Some settings are managed by your organization." banner, None and the 2 images, no Blur, no Add new, no Green screen settings.
    - the call's button: "Video effects and settings", because the organization images and filters count.
    - Green Screen: in neither Teams' Settings ▸ Devices nor its pane's Settings tab; hidden in OST.
    - Cleanup: chat hidden, OST stopped, CDP off, Teams Light and signed in, testpc2 restored and muted.
  - Differences outside this task, each filed as its own backlog task: the banner's dismiss button and border; the pane's empty Frames thumbnails.
<!-- SECTION:NOTES:END -->
