---
id: TASK-1245
title: >-
  The webinar and town hall form's window: who may see it by policy, saving
  first, the new event's body, a refused sign-in
status: In Progress
assignee:
  - '@lander2-agent'
created_date: '2026-12-27T01:54:00Z'
updated_date: '2026-12-31T07:18:00Z'
labels:
  - calendar
  - events
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0831 gave the calendar's New ▸ Webinar and Town hall Teams' classic form in a window of its own. Reading Teams 26334's own code of that form (docs/spec/town-halls-and-webinars.md once TASK-0831 is on main; not yet seen on screen or on the wire) left differences. The first matters most: OST offers Public for a webinar whatever the organization's events policy says, so a person can choose what the service then refuses. The Events app's form in OST has the same gap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Who can view a webinar follows the organization's events policy, in the classic form and in the Events app's: Public is offered and preselected only when the policy lets everyone in, else Your organization, with the choice shown as Teams shows it; a policy that couldn't be read never offers what may be refused without saying so
- [x] #2 Before the first save, another page of the form's navigation asks "Save your details first" ("Please fill out and save your details before continuing.", Save, Cancel) as Teams does; Save saves and opens the page, a failed save stays and says why
- [ ] #3 A new event from the classic form is sent with the client tags, event artifacts setting and presenters (the organizer among them) Teams' classic form sends, proven by a request captured from Teams; docs/spec has the captured body
- [x] #4 When the window closes because the sign-in was refused, what was typed isn't lost silently: it is back in the form after the same account signs in again, or OST says it is gone; another account never sees it
- [ ] #5 Tests for each, with a red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1: src/api/event_access.rs decides it from the policy's eventAccessType and townhallEventAttendeeAccess, for the classic form and the Events app's. Its three tests cover both forms, both kinds of event and a policy that can't be read; tst_event_access_policy.qml covers what the forms show, and the flow event-window reads the choice in the running app.

#2: tst_event_form_window.qml has the question, its Save and Cancel and a save that fails; the flow event-window asks it in the running app.

#4: event_forms_kept.rs keeps a form for its own account; tests cover its return, another account, a sign-out in the app and on the command line, and a form that can't be kept. A refused sign-in was not tried in the running app: no flow refuses one. Two limits stay: a save under way when the sign-in ends can make the event twice, and the words that a form couldn't be kept aren't shown after a restart.

#5: the tests of #1, #2 and #4 have their red drills: nine faults in the Rust code and the window, nine in the QML, each red at the check it was meant for. One of the QML drills also turned five more tests red, by the same effect. #3 has no test yet, so #5 stays open with it.

#3: open. It needs a request captured from Teams' own classic form.

Run on 2026-12-27 on another machine, on this branch's commit: engine 4869 tests, desktop 1478, all 227 QML test files on Qt 6.10.2, both clippy runs, qmllint and all 11 flows, event-window five times more.

Built so far (#1185): who may see a webinar or town hall follows the organization's events policy, in the classic form and in the Events app's. Where the policy lets only invited people in, the classic webinar form takes Your organization, as Teams' own does. Another page of the form asks to save first, and what was typed comes back after a refused sign-in. Open: #3 and #5, which wait for a create request captured from Teams' classic form (planned for 2026-12-28).

#3, tried twice in Teams on the web as a test account (2026-12-28 and 2026-12-31), not captured: the form's address, opened straight in the browser, shows no form. On 2026-12-31 it answered HTTP 400 on teams.microsoft.com and on teams.cloud.microsoft. So the address is no way in from outside. Next to try: opening the form from Teams' own calendar. Nothing was saved, no draft was left. #3 and #5 stay open.
<!-- SECTION:NOTES:END -->
