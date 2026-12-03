---
id: TASK-0507
title: Remote control of an OST sharer with two monitors lands on the wrong screen
status: Done
assignee:
  - '@claude-a0478'
created_date: '2026-12-03T14:17:00Z'
updated_date: '2026-12-03T14:29:00Z'
labels:
  - calling
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the remote-control certification (row O5b, 2026-12-03, TASK-0478's run). OST on linuxlt (KDE Plasma 6.6 Wayland) shared its second monitor (HDMI-A-1, 1920x1080 at 1920,0) in a meeting; when it gave control, KDE's RemoteDesktop dialog (Approve/Deny, no screen choice) handed over the whole workspace (a stream with no position, 3840x1080). The injector mapped the controller's positions over that whole stream, so a click at the centre of the shared picture landed on the boundary between the monitors and every position was off. Built so far: the injector (remote_input.rs) and the share (screencast.rs), both via the portal.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Control of a shared monitor lands on that monitor when the desktop hands over the whole workspace
- [x] #2 A controlled stream that doesn't contain the shared screen ends control instead of moving the pointer elsewhere
- [x] #3 Unit tests for the mapping; live check with two monitors
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- The share records where its stream sits (portal position and size); the injector compares the stream KDE gives for control: the same screen is used whole; a larger stream with no position (KDE's workspace, from its top-left) that contains the shared screen is used for that screen's part (offset and size); anything else ends control (Terminate, as a denied portal does). Unit tests streams_compare_by_their_place_on_the_desktop and the_shared_monitor_is_found_inside_the_controlled_workspace (screencast.rs).
- Live 2026-12-03 on linuxlt with a second monitor (i915 debugfs EDID override on HDMI-A-1, removed afterwards): before, the controlled stream was the 3840x1080 workspace for a shared 1920x1080 monitor at 1920,0; after, area ((1920,0),(1920,1080)) and the controller's click at the picture's centre put KWin's cursor at 2880,540, the second monitor's centre. Evidence docs/qa/remote-control/o5b-two-monitors.txt.
- Assumes the workspace stream starts at the layout's top-left at 0,0 (monitors at negative positions would be offset); KDE gave no position to check against.

- Codex (PR #192): a same-size control stream with no position could be another monitor; when both geometries are known the shared screen must lie inside it from the layout's top-left (one monitor still maps whole).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An OST sharer with more than one monitor now lets the controller move the shared monitor, not the whole workspace. KDE's RemoteDesktop dialog hands over the whole workspace; OST now maps the controller's positions onto the shared monitor's part of it (from the share's and the control stream's portal geometry), and ends control if the stream given doesn't contain the shared screen.

Changes: screencast.rs (StreamGeometry, the shared stream's geometry while a share runs, area_within), remote_input.rs (the mapping and the refusal), harness --join-control-wait.

Tests: unit tests for the comparison and the mapping; live on linuxlt with a phantom second monitor (cursor at the shared monitor's centre after a centre click).
<!-- SECTION:FINAL_SUMMARY:END -->
