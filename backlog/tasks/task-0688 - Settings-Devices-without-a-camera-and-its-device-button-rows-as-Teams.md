---
id: TASK-0688
title: Settings Devices without a camera, and its device-button rows, as Teams
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T00:00:00Z'
updated_date: '2026-12-12T05:16:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams with no camera: Video settings shows Camera 'None' (disabled) and its rows disabled, with no preview box. Audio settings has 'Sync device buttons' (This lets you use all the buttons on your device. The Teams button will always work.) as one switch row.
OST shows a large black preview box with 'Preview' when no camera exists, and its 'Audio device button controls' row (with 'Transfer controls to this app') draws over the 'Sync audio device buttons when in use on this app' text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With no camera, Devices shows Teams' camera row and disabled settings and no preview box
- [ ] #2 The device-button rows match Teams' wording and layout without overlap
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26304 (testpc1 capture): Devices without a camera (Camera None disabled, no preview, the camera's rows off), and the device-button rows (one "Sync device buttons" switch above Make a test call).
2. SettingsView: noCamera state, the preview sized to the card, the Sync device buttons row; test hooks keep working.
3. Spec; qmllint; live check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26334 on testpc2 (ost-test2), 2026-12-12: the device-button rows are the older two ("Audio device button controls" with "Transfer controls to this app", then "Sync audio device buttons when in use on this app"), with "Make a test call" right under "Automatically adjust mic sensitivity". Teams' code (26334) shows the form follows the calling flag enableSyncDeviceButtonsToggle (enableAudioDeviceSyncSetting), not the build. OST now reads that flag: on, the one "Sync device buttons" switch; off, the two rows (spaced as 26334, the transfer button 10 under the title's top).
<!-- SECTION:NOTES:END -->
