---
id: TASK-0460
title: >-
  Security: calling trust boundaries (recorder command URL, signaling links,
  remote control input, key logging, Trouter caps)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T01:55:00Z'
updated_date: '2026-12-03T01:55:00Z'
labels:
  - security
  - calling
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A security review (verified on 7b54ab60, re-checked on main 6a611f67) found that OST's calling code trusts more than it should:
- H-03.1: the recorder command URL is taken from any roster participant's endpointMetadata.commandUrl (only an https check), and recorder::send posts the recorder Bearer token, plus X-Skypetoken for captions and Copilot, to it when the user turns on captions, recording or Copilot.
- H-03.2: the call-controller links (acceptance, mediaAnswer, acknowledgement, end, callLeg, leave) get X-Skypetoken / IC3 tokens without the Teams host check the other call links have.
- H-02: a Trouter push whose callAgentPath starts with ost/ (OST's own internal event paths, e.g. ost/controlInput/) is published like OST's own events and reaches presenting::control_input, which injects input with no check that control is granted; the injector keeps running (and holding keys) after take-back; the viewer side accepts control messages from any participant, not only the sharer.
- M-07.2 / H13.2: meeting_media.rs logs remote-control key bytes (operator precedence on the inbound side, no key check outbound); the Trouter session id is logged at INFO.
- M-06 (Trouter part): gunzip of pushed payloads has no output cap and chat_event_json recurses on cp/gp without a depth limit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The recorder command URL is only taken from a 28: (bot) participant's endpoint and only when it is a Teams service address; recorder::send refuses any other address before attaching a token
- [ ] #2 Signaling, hang-up and end links get X-Skypetoken / IC3 tokens only when they pass is_service_link
- [ ] #3 Trouter frames from the network whose callAgentPath is one of OST's internal ost/ paths are dropped
- [ ] #4 Remote-control input is injected only while control is granted; take-back or release stops the injector and lets go of held keys and buttons
- [ ] #5 The viewer side accepts control protocol messages only from the sharer it views
- [ ] #6 Remote-control key bytes are never logged, on either side; the Trouter session id is not logged at INFO
- [ ] #7 Gunzipped Trouter payloads are capped in size and chat_event_json's cp/gp unwrapping is depth-limited
- [ ] #8 Unit tests cover a roster participant offering a foreign commandUrl, an ost/ path frame from the network, input after take-back, and the logging condition
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. recorder.rs: command_url only from 28: participants and token_hosts::allowed(Teams); send() calls ensure.
2. signaling.rs: a guard before each send of acceptance/mediaAnswer/acknowledgement/end/callLeg/leave links; outgoing.rs hang_up and end_late_leg check call_leg/end links.
3. trouter/mod.rs: drop network frames with an internal ost/ callAgentPath; cap gunzip output; depth-limit chat_event_json.
4. presenting.rs: control-granted flag gates control_input; stop the injector (releases held keys) on take-back/release/control ended.
5. screen_control.rs: viewer arms require from == sharer; terminate ack from the peer only.
6. meeting_media.rs: one log predicate, never key bytes; session.rs/websocket.rs: no session id at INFO.
7. Unit tests; fmt; CI.
<!-- SECTION:PLAN:END -->
