---
id: TASK-0652
title: >-
  Group chat audio drop-in as Teams: live roster popover and Ring others to join
  (Ring, Ring all)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-09T12:17:00Z'
updated_date: '2026-12-10T18:57:00Z'
labels:
  - calling
  - chat
dependencies: []
references:
  - desktop/qml/PeoplePane.qml
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Moved from TASK-0623 AC7. In Teams desktop 26304 "Ring" and "Ring all" are not in the call/meeting People pane (whose chat members get "Request to join", calling-roster Nudge / calling_roster_button_request_to_join) but in a group chat's audio drop-in (huddle), ECS enableGroupChatAudioDropin on in prod.

Teams' behaviour (bundle 944031, module 532811, read 2026-12-09):
- The chat header's live roster button (audio-drop-in-live-roster-button, tooltip messaging:audio_dropin_view_participants_button_title) opens a popover: the participants list (title messaging:audio_dropin_participants_list_title) and, when you're in the call, "Ring others to join" (audio-dropin-add-participants-roster-button).
- That opens the "Ring others to join" dialog (audio-dropin-add-participants-dialog-renderer): a Close button, "Call people who haven't joined yet." (_dialog_content), a subtitle (_dialog_subtitle, "Others in the chat"), a checkbox list of the chat's members not in the call (ChatAudioDropinChatMembersQuery chatMembers(convId), excluding you and those in the call; each with avatar and presence), then secondary "Ring all" (rings every member listed) and primary "Ring" (rings the checked ones). Each ring is the addParticipant mutation (kt.G {teamsCallId, userId}).
- Strings (messaging namespace, main-locale en-us): "Ring others to join", "Call people who haven't joined yet.", "Ring", "Ring all", "Others in the chat", "In this call", "ring others to join dialog members not in the call list" (the list's aria label).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A group chat's audio drop-in shows Teams' live roster popover with "Ring others to join" while you're in the call
- [ ] #2 "Ring others to join" opens Teams' dialog listing the chat's members not in the call with checkboxes; Ring rings the checked members and Ring all rings every member listed
- [ ] #3 Checked side by side with Teams desktop in a test group chat; unit tests for who is listed
<!-- AC:END -->
