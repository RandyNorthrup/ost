---
id: TASK-1011
title: 'People in British Columbia and Alberta: the right zone for new meetings'
status: To Do
assignee: []
created_date: '2026-12-22T21:04:00Z'
labels:
  - calendar
  - timezone
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
British Columbia and Alberta stopped changing their clocks in 2026 (tzdata 2026d: America/Vancouver is -7 and America/Edmonton -6 all year from now on). TASK-1004's fix (release/0.6.3) maps a zone to the Windows id Graph takes and to Teams' key only when the zone keeps the same offsets. For these two, windows_id gives None, so a repeating or all-day event is refused. That happens only when the form has no zone because the availability read failed (mt_event_in's system-zone fallback): a clear refusal, never a wrong day, so it shipped. The bigger gap is elsewhere: for people there, local_zone_key gives PacificSt or MountainSt. Those zones still change their clocks, so a weekly meeting made in winter moves by an hour for them in March. Found by the coordinator while reviewing #882 (2026-12-22).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams does today is measured with the system on America/Vancouver and on America/Edmonton: its time zone list (any new zone for British Columbia or Alberta), and the zone and times its form sends for a new weekly meeting. The Teams version is recorded, and whether Microsoft has published new Windows zones for them.
- [ ] #2 OST does the same as Teams. If Teams gets it wrong and Outlook/Graph accepts a zone that keeps the time (checked live with a weekly event read back across March), OST uses that zone instead.
- [ ] #3 The same-offsets check (windows_id, keeps_same_time) looks from now on, not from the start of the year, so a zone whose rules changed this year matches the zone it now keeps time with (Vancouver matches US Mountain/Arizona from now on).
- [ ] #4 Tests don't depend on the box's tzdata. They include red drills that fail on the code before the change, for Vancouver and Edmonton in local_zone_key, windows_id and the middle tier's create.
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
On main once TASK-1004's fix (events_tz.rs) is merged there from release/0.6.3; not for 0.6.3.
<!-- SECTION:NOTES:END -->
