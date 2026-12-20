---
id: TASK-0914
title: >-
  Conversation keep-alive and Trouter-URL-change re-registration
  (UpdateConversationLinks) as Teams does
status: To Do
assignee: []
created_date: '2026-12-19T12:04:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' calling stack (calling-pluginless, read in Teams 26304's desktop bundle for TASK-0876) re-registers a conversation's callbacks with UpdateConversationLinks: a POST to the conversation's notificationLinks link with {participants: {from: {id, displayName, endpointId, participantId, languageId}}, roster: {type: Delta, rosterUpdate: <callback>}, links: {every conversation callback}}. It sends it (1) as the conversation keep-alive, every conversationKeepAliveTimeoutSec (2700 s) less 10-20% random jitter (36-40.5 min), and (2) whenever its Trouter URL changes (updateLinksToTrouter: updateConversationLinks and updateKeepAliveUrl). OST sends neither: no notificationLinks use and no conversation keep-alive anywhere, so a call past about 45 min, or one whose Trouter URL changed (a reconnect to another Trouter), may stop getting roster, conversation and mute pushes. This affects every call, not only compliance (TASK-0876 sends one UpdateConversationLinks when a meeting's pushes are missing at its start; this task is the timer and the Trouter trigger). Re-check the request shape against Teams 26334 before shipping. It's the calls agent's call code: coordinate with them (TASK-0906, TASK-0910) before starting.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST sends UpdateConversationLinks for each joined conversation (placed, answered, preheated and held calls) every 2700 s less 10-20% random jitter, as Teams does, and stops when the conversation ends
- [ ] #2 When OST's Trouter URL changes during a call, each joined conversation's links are re-registered at once with the new URL (and the call's keep-alive link updated), as Teams' updateLinksToTrouter does
- [ ] #3 The request matches Teams' (body shape, links, headers), checked against Teams 26334's calling-pluginless chunk
- [ ] #4 Tests: the timer with jitter on a paused clock, the Trouter-URL-change trigger, and the body against a captured Teams request
- [ ] #5 Live: a meeting held past 45 min with roster or mute pushes confirmed still arriving after the 45-minute mark (another participant joining or muting)
<!-- AC:END -->
