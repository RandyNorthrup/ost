---
id: TASK-0939
title: >-
  Effects pane: the "managed by your organization" banner as Teams 26334
  (dismiss button, border; shown again each time the pane opens)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-21T09:54:00Z'
updated_date: '2026-12-21T12:48:00Z'
labels:
  - calls
  - video-effects
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen side by side on 2026-12-21 (TASK-0721 s52, Teams 26334.1703.5459.7547, ost-test2 under a NoFilters test policy with 2 organization backgrounds): Teams' Backgrounds banner "Some settings are managed by your organization." is a Fluent multiline MessageBar with a border, an info icon and a transparent dismiss button (data-tid dismiss-backgrounds-panel-display-banner) at its end. OST's banner (VideoEffectsPane, TASK-0641's bannerText) has no dismiss button and no border. From Teams' code (calling-custom-video-backgrounds-panel, the banner component ti): the dismissal is component state only (useState(true), onClick sets false). It isn't kept per policy or per session: the banner shows again each time the pane is opened. Built so far: the banner's text and when it shows (video_backgrounds.mjs banner(), TASK-0641).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The banner has Teams' border, info icon and dismiss button, with Teams' sizes and colours in Light, Dark and High contrast, checked side by side
- [ ] #2 Dismissing hides it until the pane is next opened, as Teams does (not kept across opens), with a test
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. PolicyBanner.qml: Teams 26334's MessageBar from the s56 measurements (Light), with Dark and High contrast from the same Fluent tokens (NeutralBackground3, NeutralStroke1, NeutralForeground3/2), and a dismiss button reachable by keyboard.
2. VideoEffectsPane uses it; it's dismissed until the pane next opens (open bound to the pane's visibility).
3. tst_policy_banner.qml: geometry, no text, dismiss until reopen (red-drilled twice), dismiss by keyboard.
4. Live side by side in Light, Dark and High contrast: the banner only shows under a non-AllFilters policy with organization images, or with mandatory blur, so this goes with TASK-0934's test branding policy (requireBackgroundEffect shows the Blur banner).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-21: measured in Teams 26334.1703.5459.7547 (TASK-0721's s56, Light): the MessageBar is 323 x 72, #F5F5F5, 1 px #D1D1D1 border, radius 4, padding 10 0 0 12; the info icon 20 #616161 at 13; the text 14/20 at 41, 222.6 wide; the dismiss button 24 x 24 transparent at 286, with a 20 px #424242 glyph; all on one vertical centre; the tiles start 4 below.
- Built: PolicyBanner.qml, used by VideoEffectsPane. Dark and High contrast use the same Fluent tokens (OST's inputFilled, stroke, textSecondary and textStrong) and still need a live look. The dismiss button can be focused, and Space or Enter dismisses (Teams' has no label; OST's says "Dismiss").
- tst_policy_banner.qml: 4 cases. The reopen case fails without the open reset, and fails again when the tap doesn't dismiss.
<!-- SECTION:NOTES:END -->
