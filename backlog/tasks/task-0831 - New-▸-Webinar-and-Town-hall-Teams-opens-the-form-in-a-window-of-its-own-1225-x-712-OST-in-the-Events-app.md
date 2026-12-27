---
id: TASK-0831
title: >-
  New ▸ Webinar and Town hall: Teams opens the form in a window of its own (1225
  x 712), OST in the Events app
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-15T13:05:00Z'
updated_date: '2026-12-27T04:44:00Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read what the classic form shows and sends (docs/spec/town-halls-and-webinars.md)
2. EventsView in a classic layout, with the fields the Events app's form doesn't have
3. A window of its own for each of the two forms, opened by the calendar's New menu
4. QML tests, a coverage flow, the spec
5. Compare with Teams desktop in Light, Dark and High contrast
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- #1: tst_event_form_window.qml test_the_window_is_teams_size_and_title (title, 1225 x 712, asked for again: the same window), test_two_windows_keep_their_data_apart; the calendar's New menu opens it in the coverage flow event-window.
- #2 stays open: the header, navigation, bar, banner, sections and fields are there with Teams' words (test_header_navigation_and_bar, test_what_a_drafts_save_sends, test_sharing_goes_with_the_access), but nobody has compared them field by field with Teams on screen. Differences read in Teams 26334's code are listed in docs/spec/town-halls-and-webinars.md ("Where OST's window still differs from that code").
- #3 stays open: needs Teams desktop with OST Test 5 or OST Test 1 (OST Test 2 never signs in to Teams on testpc2) in the three themes, and a draft's save read on the wire (create with sharing on and with attendee emails off; update with access, capacity and communicationProperties).
- Closing with changes asks "Unsaved changes" (Discard changes, Save), as Teams 26334's code does: test_closing_with_changes_asks, test_the_question_by_keyboard.

- #1 stays open for the comparison with Teams' window. The flow event-window passed (2026-12-27, with the other eight): the calendar's New signal opens the webinar's window, a refused save stays in it, an accepted one closes without a question; it fails when the signal isn't led to the window. Not in the flow: a click in the menu itself, and the town hall.

Built so far: the calendar's New menu opens Teams' classic webinar and town hall form in a window of its own, with its sections, its closing question and its fields sent. Open: #1 to #3, the comparison with Teams desktop on screen in three themes and a save read on the wire.
<!-- SECTION:NOTES:END -->
