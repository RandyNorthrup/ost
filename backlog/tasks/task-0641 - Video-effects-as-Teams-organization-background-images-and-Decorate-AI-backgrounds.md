---
id: TASK-0641
title: >-
  Video effects as Teams: organization background images and Decorate (AI
  backgrounds)
status: To Do
assignee: []
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T03:38:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' background effects pane (docs/spec/call-and-meeting-window.md, Background effects pane): images list the selected/recent one first, then the organization's images (Teams Premium custom meeting backgrounds), then Microsoft's CDN images, then uploads; policy banners "Your org sets background to Blur unless something else is selected." / "Some settings are managed by your organization."; Decorate (AI-generated backgrounds, Premium) in the Backgrounds picker (docs/parity/calls.md §18, meetings.md §4).
Gap items: docs/parity/gaps-calls-meetings.md §5 (1 item: avatars/Decorate/org backgrounds/filters).
Built so far: TASK-0064 (blur, images, brightness), TASK-0138 (custom backgrounds), TASK-0139 (filters, super resolution), TASK-0140 (avatars); desktop/qml/VideoEffectsPane.qml, desktop/src/video_effects.rs.

Priority from the gap list: P2 (raised in the 2026-12-08 recheck: it now covers P2 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Organization background images appear in Teams' position when the tenant sets them, with Teams' policy banners
- [ ] #2 Decorate is offered where Teams offers it (licence/flag) and generates/apply backgrounds as Teams does, or is documented as not available for the test tenant
- [ ] #3 Checked side by side with Teams desktop
- [ ] #4 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: organization (tenant) background images (only Teams' catalog and uploads, desktop/src/video_effects.rs:17, 133)
<!-- AC:END -->
