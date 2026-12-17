---
id: TASK-0855
title: >-
  Meeting options: Teams Premium's protection rows (Restrict copying,
  watermarks, end-to-end encryption, Prevent screen capture) and meeting theme,
  as Teams
status: To Do
assignee: []
created_date: '2026-12-17T02:22:00Z'
labels:
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's Meeting options dialog (TASK-0107) draws a fixed list of 30 rows. With Teams Premium, Teams' Meeting options form, which the service builds for each meeting, has rows OST doesn't.
- On 2026-12-14, Teams showed "Restrict copying or forwarding of meeting content" (IsCopyRestrictionEnforced) under Advanced protection for test2's Meet now (TASK-0779's notes).
- On 2026-12-17, a meeting test2 scheduled carried these keys in its options: WatermarkVbssEnabled and WatermarkVideoEnabled (with their pattern and opacity), MeetingEndToEndEncryption, PreventScreenCapture, DetectSensitiveContentDuringScreenSharing, EnableMeetingBranding and AppliedMeetingTheme.
- OST's dialog shows none of them, so an organizer can't turn them on from OST.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' Meeting options rows for a Teams Premium scheduled meeting and a Meet now are recorded live: labels, order, descriptions, and the keys and values each sets
- [ ] #2 OST's Meeting options dialog shows the same rows for the same meetings, and reads and saves them through the meeting's options as Teams does
- [ ] #3 Rows whose keys a meeting's options don't carry (no Teams Premium, or a Meet now) stay hidden, as in Teams
<!-- AC:END -->
