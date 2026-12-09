---
id: TASK-0625
title: >-
  Pre-join extras as Teams: participant summary and series icon, narrow layout,
  alert banners, anonymous/consent/OTP flows
status: To Do
assignee: []
created_date: '2026-12-09T01:04:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §2, L348-L363, L407-L410, L421, L440): the header shows the H1 title ("Microsoft Teams meeting" without one), and for Scheduled/Recurring meetings after 5000 ms the date, "start – end TZ", a participant summary ("Organizer joined" / "n others joined" with an "In this meeting" popover) and the recurring-series icon. Below 720 px the pre-join shows only the selected audio option plus a "More audio options" chevron and popover. Alert banners: watermark, audio-only, screen-capture protection; overflow / view-only notices. Rare flows: anonymous name box and validation, consent / CAPTCHA, email OTP verification, early-leave drop survey.
Gap items: docs/parity/gaps-calls-meetings.md §14 (4 items: narrow layout, header, account/anonymous/consent flows, alert banners).
Built so far: desktop/qml/PreJoin.qml header with title and times (L600-L604), account card with Change (L380), town hall Join as split button (L137, L1172); minimumWidth is still 1000 (L221).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The pre-join header shows the participant summary with its popover and the recurring-series icon for scheduled meetings, after Teams' delay, checked side by side with Teams desktop
- [ ] #2 Below 720 px the pre-join switches to Teams' narrow layout with "More audio options"
- [ ] #3 Watermark, audio-only and screen-capture-protection banners and the view-only notice show when the meeting has them
- [ ] #4 Each rare flow (consent/CAPTCHA, email OTP, drop survey) is either built as Teams or recorded as not reachable for signed-in desktop users with evidence
<!-- AC:END -->
