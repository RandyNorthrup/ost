---
id: TASK-1091
title: A new meeting keeps the options picked in its form, or says which it does not
status: In Progress
assignee:
  - '@callbar'
created_date: '2026-12-24T10:41:00Z'
updated_date: '2026-12-24T10:54:00Z'
labels:
  - calendar
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The scheduling form's Options pane (Who can bypass the lobby, Record and transcribe automatically) was submitted but never sent: a new meeting got the defaults, silently. 0.6.6.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After the meeting is made, each option picked in the pane is set on it, and only those
- [ ] #2 When an option is not set (refused, locked or unconfirmed), a notice that stays until closed names it and says the meeting exists; no second meeting is made
- [ ] #3 The pane shows no default that is not the meeting's real one
- [ ] #4 No control in the pane does nothing: More options and the virtual appointment's two are hidden or work
- [ ] #5 Without a Teams meeting the pane offers no options
- [ ] #6 Tests: the pick reaches the backend through onSubmit, the backend sets it after the create, a failure is said; each with a red drill
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- a91e00738 + 240893262 (local, on c0dfe4bc5).
- Known limits:
  - If OST closes between the create and the options' save, the options aren't set and nothing says so.
  - The notice for a closed Calendar window goes to the main window's calendar; if that calendar hasn't been made yet, the notice is lost.
- Repeating meeting: the create gives the series' join link, so the options are set once for the whole series.
- Channel meeting: the same set on its join link (to measure in the live check).
- "Teams meeting" off: no join link, and the pane offers nothing.
<!-- SECTION:NOTES:END -->
