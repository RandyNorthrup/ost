---
id: TASK-0823
title: >-
  Trouter: move the chat socket to Teams' v4/c protocol, so stored pushes are
  redelivered
status: To Do
assignee: []
created_date: '2026-12-15T08:41:00Z'
labels:
  - desktop
  - chat
  - calls
  - protocol
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live, 2026-12-15 (testpc2, OST Test 2; chat list agent's capture, startcap.mjs): Teams desktop (26334, then 26304) keeps its Trouter endpoint id across restarts and connects with GET go.trouter.teams.microsoft.com/?check=…&epid=… then wss://pub-ent-…-t.trouter.teams.microsoft.com/v4/c?tc=…. On that socket Trouter redelivers what it stored while Teams was closed: a new chat's ThreadUpdate, NewMessage (AddMember, TopicUpdate) and ConversationUpdate, each with trouter-request {…, "mstore":true, "flow":"messaging", "seq":…} and X-Trouter-Delivery-Control async; ttl=900; flow=messaging, in one burst 440 ms after connect. OST's socket.io socket (/socket.io/1/), even with the same kept epid, gets trouter.message_loss instead (tags "", messaging, messagingsync, pinnedchannel, tps) and no stored frames; OST reads the lost flows again on that report (TASK-0707). Call invitations aren't stored on either socket (no replay after a missed call). Moving the chat socket to v4/c moves CURRENT_ENDPOINT, which every call callback URL is built from, so it's to be planned with the calls agent (placed, answered forked/v1, video probe, transfer/consult, live roster and meetings checked live on the new socket).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's chat socket connects as Teams does (the check request, then the v4/c websocket with its tc and epid parameters) and acknowledges frames as Teams does
- [ ] #2 A chat made while OST was closed arrives as Trouter's stored frames at the next start, as Teams gets them (checked live)
- [ ] #3 Calls keep working on the new socket: a placed and an answered call and a meeting join checked live with the calls agent
<!-- AC:END -->
