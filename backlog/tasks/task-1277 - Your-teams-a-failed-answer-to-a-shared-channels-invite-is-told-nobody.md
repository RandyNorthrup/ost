---
id: TASK-1277
title: 'Your teams: a failed answer to a shared channel''s invite is told nobody'
status: To Do
assignee: []
created_date: '2026-12-27T04:48:00Z'
labels: []
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Your teams and channels, Pending invites: when Accept or Decline fails, desktop/qml/YourTeams.qml (onChannelActionResultChanged, op invitation-answer) only sets page.inviteError, which nothing shows. Accept's dialog closes and the invite just stays in the list, so the user doesn't know whether it worked. Teams' words for this case are not known yet. Its texts for the page are in the teams-and-channels language file of the web build 26334.1703; general ones there are 'Something went wrong on our end. Please try again.' (k8h2fr9d3) and 'We ran into a problem' (kafp68ozx). Which one Pending invites uses must be read in its code first. Found while the page was made usable by keyboard (TASK-0857).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A failed Accept or Decline says so with the words Teams shows there, and a screen reader hears it
- [ ] #2 Where Teams keeps the dialog and the picked team after a failure, so does OST
- [ ] #3 Tested in a QML test: the answer fails, the message shows, and it goes with the next answer that works
<!-- AC:END -->
