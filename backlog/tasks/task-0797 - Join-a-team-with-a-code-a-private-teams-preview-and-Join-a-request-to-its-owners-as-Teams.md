---
id: TASK-0797
title: >-
  Join a team with a code: a private team's preview and Join (a request to its
  owners), as Teams
status: In Progress
assignee: []
created_date: '2026-12-14T01:28:00Z'
updated_date: '2026-12-27T15:30:00Z'
labels:
  - qml
  - parity
dependencies: []
references:
  - desktop/qml/JoinTeamPage.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (web, OST Test 6 with a private test team's code, 2026-12-13): Add team posts the code (POST {mt}/beta/teams/joinByCode?restrictJoinToPublicTeam=true) and, for a private team, gets its JoinTeamInfo with isTeamOwnerApprovalRequired true (displayName, accessType Private, description, siteInfo.groupId) and joins nothing. It then shows the team: its picture, name, member count, Private with the lock, description, and Join. Join sends POST {mt}/beta/teams/joinRequest/{groupId} and the button becomes "Request sent"; the owners approve or deny it under Pending requests. OST has no preview: since TASK-0792 it says the team is private and needs a team owner's approval, and sends nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A private team's code shows the team (picture, name, members, privacy, description) with Join, as Teams (checked against Teams)
- [x] #2 Join sends the request and the button reads Request sent; nothing is sent before Join
- [x] #3 A test covers the preview, Join and a refused request
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams' side: the capture in the description (web, 2026-12-13) and Teams' own code, build 26334. The join dialog reads GET beta/teams/getTeamInfo?groupId=… (membersCount; the count's text is always "N members"), and Join is POST beta/teams/joinRequest/{groupId}. A refused Join shows no error, and Join can be pressed again. For a team you're already in Teams' "go to the team" step is switched off in its production settings; OST goes to the team.

AC #1, open: the dialog in the running app hasn't been looked at beside Teams. What is proven: the join-team flow in the real app shows the private team's name, its 4 members, Private and Join; the QML test checks the texts, a team that can't be found and one whose members a rule decides.

AC #2: src/api/team_create_net_tests.rs (a_private_team_is_looked_up_and_only_join_asks_its_owners), tst_join_team_code.qml (nobody is asked before Join, or when the dialog is closed) and the flow (one joinRequest, "Request sent").

AC #3: the same tests; test_a_refused_request_can_be_made_again has the refused request.

Cloud run 2026-12-27 on 141cfad25: 6,212 Rust tests and all 181 QML test files passed, the flow three times out of three. 18 broken-on-purpose changes, each red where predicted.

An answer to a Join names its team when it was refused too: with two teams waiting, the wrong card could go back to Join.

Built so far: a private team's code shows the team and asks its owners on Join, as Teams' code has it (#2, #3 ticked). Open: #1, the dialog looked at beside Teams.
<!-- SECTION:NOTES:END -->
