---
id: TASK-1245
title: >-
  The webinar and town hall form's window: who may see it by policy, saving
  first, the new event's body, a refused sign-in
status: To Do
assignee: []
created_date: '2026-12-27T01:54:00Z'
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
- [ ] #1 Who can view a webinar follows the organization's events policy, in the classic form and in the Events app's: Public is offered and preselected only when the policy lets everyone in, else Your organization, with the choice shown as Teams shows it; a policy that couldn't be read never offers what may be refused without saying so
- [ ] #2 Before the first save, another page of the form's navigation asks "Save your details first" ("Please fill out and save your details before continuing.", Save, Cancel) as Teams does; Save saves and opens the page, a failed save stays and says why
- [ ] #3 A new event from the classic form is sent with the client tags, event artifacts setting and presenters (the organizer among them) Teams' classic form sends, proven by a request captured from Teams; docs/spec has the captured body
- [ ] #4 When the window closes because the sign-in was refused, what was typed isn't lost silently: it is back in the form after the same account signs in again, or OST says it is gone; another account never sees it
- [ ] #5 Tests for each, with a red drill
<!-- AC:END -->
