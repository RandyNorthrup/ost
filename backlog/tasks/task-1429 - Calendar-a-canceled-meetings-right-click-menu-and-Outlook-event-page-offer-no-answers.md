---
id: TASK-1429
title: >-
  Calendar: a canceled meeting's right-click menu and Outlook event page offer
  no answers
status: In Progress
assignee:
  - '@calendar-agent'
created_date: '2026-12-31T10:51:00Z'
updated_date: '2026-12-31T10:55:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the organizer has canceled a meeting you were invited to, OST's card and Teams' event page offer only Remove. The tile's right-click menu and Outlook's event page still offer Accept, Decline, Tentative (Follow, RSVP with note) and Propose new time, and Teams refuses each of them. Teams' own code (Outlook's calendar, which draws both) leaves them out and puts Remove event in Delete's place.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The right-click menu on a canceled invitation has no Accept, Decline, Tentative and Propose new time; Forward and the rest stay
- [ ] #2 In Delete's place that menu has Remove event, which takes the event out of the calendar without a question
- [ ] #3 Outlook's event page of a canceled invitation has no answer buttons, no answer menu, no RSVP with note and no Propose new time, and Remove event in Delete's place
- [ ] #4 An occurrence of a series canceled as a whole says Remove series in both places and removes the series
- [ ] #5 Teams' real menu on a canceled invitation was seen and OST's has the same entries
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams' rule, from its own code (Outlook's hosted calendar, which draws both; public scripts owa.CalendarItemContextMenu and owa.CalendarReadingPaneRibbon; read 2026-12-31, not yet seen on a screen):
- The answers show for a meeting that isn't yours, isn't in a group calendar and isn't canceled; Propose new time only where the answers do.
- Forward has no condition on canceled, nor have Show as, Categorize, Private, Duplicate and Save as .ics.
- Delete on someone else's meeting is only for one that isn't canceled. On a canceled one that isn't yours stands Remove event, or Remove series when the whole series was canceled (then the series goes, else the one event). On the page it runs at once, while Delete has a question with a Cancel; for the menu in the calendar the code behind the entry was not read.
- Which of the page's buttons have a label and which only an icon was not read.
Built: CalendarView's tileMenu.build and tileAct (remove), MeetingForm's outlookAnswers. Test desktop/tests/tst_calendar_canceled_invitation.qml, green on Qt 6.10 and the laptop's Qt; six faults put in one at a time each turned the expected checks red (with Delete left in the menu, the page's click test went red as well: the card's question lay over the page).
<!-- SECTION:NOTES:END -->
