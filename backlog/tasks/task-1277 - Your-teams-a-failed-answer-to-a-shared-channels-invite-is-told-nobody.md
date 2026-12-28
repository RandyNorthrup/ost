---
id: TASK-1277
title: 'Your teams: a failed answer to a shared channel''s invite is told nobody'
status: Done
assignee:
  - '@finisher-agent'
created_date: '2026-12-27T04:48:00Z'
updated_date: '2026-12-28T02:18:00Z'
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
- [x] #1 A failed Accept or Decline says so with the words Teams shows there, and a screen reader hears it
- [x] #2 Where Teams keeps the dialog and the picked team after a failure, so does OST
- [x] #3 Tested in a QML test: the answer fails, the message shows, and it goes with the next answer that works
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27 (finisher), read in Teams' web client 26334 and built the same way:
- Accept: Teams keeps its dialog open with the team picked, says "Validating..." while it asks, and on a failure shows its words under that team until another is picked; the button is off meanwhile. OST does so now. A screen reader hears both (Teams announces only "Validating...", so the second is on purpose). An answer to another invite leaves the dialog alone; an answer that comes after the dialog was closed is told above the list.
- Decline: Teams takes the row away at once and tells nobody when it fails; the invite is back at the next read. OST keeps the row until the answer, as before, and says Teams' general words above the list on a failure, until an answer works or the tab is left. On purpose, for #1.
- The list that can't be read says "We ran into a problem getting your pending invites." instead of looking empty.
- The same failure twice in a row was equal to the first, so the page never heard the second: such answers carry a count now, with the invite and the team they are for.
- Not taken over: Teams' two sentences for teams with sensitivity labels (another label than the host team's, not a private team). They hang on codes in its own service's answer that OST hasn't seen; the general sentence is shown.
- Tests: three in tst_your_teams_keys.qml and invite_answers_name_the_invite_and_the_team. Red drills in QML (Qt 6.11): the page as before (all three red), the keyboard left on the button that went off, the line not taken away by an answer that works. Cloud runs on Ubuntu 26.04: 27 December 2026, on main b27a89d8f with two branches that touch other files, 1605 desktop, 156 ost-vfx and 5051 engine tests, clippy both ways, the QML lint and the keyboard check clean (two of 254 QML files were red by date, as on main then); 28 December, after the rebase on main 1c6bd9828, 1606 desktop tests and clippy both ways clean. The 12 QML test files concerned are green on Qt 6.11.2 and 6.10.2.
- Seen only in tests: no real invite was refused.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Your teams and channels: when accepting an invite to a shared channel fails, the dialog stays open with the team you picked and Teams' words under it until you pick another; a failed Decline is told above the list, which Teams doesn't do; an invite list that can't be read says so. A screen reader hears each. The same failure twice is told twice. Tested in QML and in Rust. Not seen live: no real invite was refused.
<!-- SECTION:FINAL_SUMMARY:END -->
