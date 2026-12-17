---
id: TASK-0831
title: >-
  New ▸ Webinar and Town hall: Teams opens the form in a window of its own (1225
  x 712), OST in the Events app
status: To Do
assignee: []
created_date: '2026-12-15T13:05:00Z'
labels:
  - calendar
  - events
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26304.1215.5447.8183 (testpc2, OST Test 2, 2026-12-15 12:47-13:04 UTC / 04:47-05:04 PT; Teams rolled back from 26334 at 04:39 UTC) opens the calendar's New ▾ ▸ Webinar and ▸ Town hall forms in a window of their own: "New webinar" / "New town hall", 1225 x 712 (the size of Channel meeting's window), not over the calendar. The form (the Events app's classic one): a 64 px header with the event type's icon and name (Webinar / Town hall) and Share event, View draft (webinar), Publish site / Publish; a left nav (Webinar: Setup ▸ Details, Presenter bios, Theming; Registration ▸ Configuration, Attendee status; Emails; Reports; Connect apps. Town hall: Details, Theming, Emails, Reports); a bar Save, Manage apps (webinar), Meeting options; a "Create a more powerful event" banner (Equal editing access to co-organizers, Interactive event page, Scale to 100k, Save events as templates; Try new experience); Basic info (Title*, filled "Webinar" / "Town hall"; Start date, the time, →, End date, the time, the duration, the time zone; Description with its toolbar); Event group (Organizer, Co-organizers, Presenters from your org, Add external presenters); Event access (webinar: Your organization / Public, Enable attendee emails, Allow sharing to social media; town hall: Public / Your organization / People and groups, Invite attendees, Enable attendee emails); Attendee experience (town hall: Max event capacity 3,000 attendees, In-meeting only). OST opens both in the main window's Events app (EventsView.startFormKey). Captures: p3l_webinar_form / p3l_town_hall_form (Light), p3d_webinar_form (Dark), p3h_webinar_form2 / p3h_town_hall_form (High contrast); the controls' dumps p3l_webinar_all / p3l_town_hall_all. Teams Premium's options (registration approval, waitlist, registration limits, RTMP, eCDN, …) are not testable: the trial's M365_TEAMS_PREMIUM on OST Test 2 and Test 3 lacks the TEAMSPRO_WEBINAR plan.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 New ▾ ▸ Webinar and ▸ Town hall open the form in a window of its own, titled and sized as Teams (New webinar / New town hall, 1225 x 712)
- [ ] #2 The form's header, left nav, bar, banner and sections as Teams' classic form (see the description), compared field by field
- [ ] #3 Compared side by side with Teams desktop in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes; Premium-only options recorded as not testable while the trial lacks TEAMSPRO_WEBINAR
<!-- AC:END -->
