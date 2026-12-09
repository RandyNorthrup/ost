---
id: TASK-0646
title: Meeting captions language prompt and other people's network warnings as Teams
status: To Do
assignee: []
created_date: '2026-12-09T02:55:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/parity/meetings.md §captions, line 634; docs/spec/call-and-meeting-window.md network indicator):
- When the spoken language detected in captions differs from the meeting's spoken language, Teams prompts to change it ("Yes, change it" / Settings).
- The network strength indicator also shows when other participants have a poor network (on their tile and roster row), not only for you.

Gap items: docs/parity/gaps-calls-meetings.md Live captions, Network strength indicator (partial after the 2026-12-08 recheck).

Built so far: live captions with a manual Meeting spoken language (CaptionsSettingsMenu.qml:123); your own 3-bar network indicator (MeetingTile.qml:251, CallWindow.qml:457-486).

Priority from the gap list: P2. Created by the 2026-12-08 recheck of the parity audit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A spoken-language mismatch in captions shows Teams' prompt, and Yes, change it updates the meeting's spoken language
- [ ] #2 Other participants' poor network shows on their tile and row as Teams shows it (from the roster's network state)
- [ ] #3 Checked in a test meeting against Teams desktop
<!-- AC:END -->
