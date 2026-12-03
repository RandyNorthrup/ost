---
id: TASK-0460
title: >-
  Security: calling trust boundaries (recorder command URL, signaling links,
  remote control input, key logging, Trouter caps)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T01:55:00Z'
updated_date: '2026-12-03T02:58:00Z'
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
- [x] #1 The recorder command URL is only taken from a 28: (bot) participant's endpoint and only when it is a Teams service address; recorder::send refuses any other address before attaching a token
- [x] #2 Signaling, hang-up and end links get X-Skypetoken / IC3 tokens only when they pass is_service_link
- [x] #3 Trouter frames from the network whose callAgentPath is one of OST's internal ost/ paths are dropped
- [x] #4 Remote-control input is injected only while control is granted; take-back or release stops the injector and lets go of held keys and buttons
- [x] #5 The viewer side accepts control protocol messages only from the sharer it views
- [x] #6 Remote-control key bytes are never logged, on either side; the Trouter session id is not logged at INFO
- [x] #7 Gunzipped Trouter payloads are capped in size and chat_event_json's cp/gp unwrapping is depth-limited
- [x] #8 Unit tests cover a roster participant offering a foreign commandUrl, an ost/ path frame from the network, input after take-back, and the logging condition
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Re-checked on main 6a611f67: none of recorder.rs, signaling.rs, outgoing.rs, trouter/, presenting.rs, screen_control.rs, meeting_media.rs changed since the 7b54ab60 snapshot; every finding still applied.
- recorder.rs: command_url takes the URL only from a 28: participant and only when token_hosts::allowed(Teams) (the real one is api.flightproxy.teams.microsoft.com); send() calls token_hosts::ensure before any token is attached.
- signaling.rs: ensure_service_link before acceptance, mediaAnswer, acknowledgement, callLeg (register_cc_callbacks), leave and end; outgoing.rs hang_up and end_late_leg skip a callLeg/end link that is not a service link.
- trouter/mod.rs: is_internal_call_event drops a pushed call event whose top-level callAgentPath is under ost/, or whose text names an ost/ callAgentPath anywhere (the desktop matches the path as text, so a nested one would also dispatch). gunzip_base64 stops at 16 MiB; chat_event_json unwraps at most 2 cp/gp layers.
- presenting.rs: CONTROL_GRANTED gates control_input; set by the control plane's "changed" for our screen, cleared (with stop_injector, whose Injector::stop releases held keys and buttons) on takeBack/release, on control ended and when sharing stops. The injector slot is numbered so a failed start clears only its own session. Trade-off: the portal now asks again on the next give after a take back (it used to stay open for the whole share).
- screen_control.rs: a viewer ignores every message not from the sharer it watches; the sharer takes a terminate ack only from the controller.
- meeting_media.rs: logs_input_bytes = !key && (n <= 5 || n % 50 == 0) on both sides; keys get a count-only line. remote_input.rs no longer logs the VK of an unmapped key. trouter session.rs/websocket.rs: the socket.io session id is no longer logged (websocket logs only the host).

- Codex (PR #167, P2): handing control from one viewer to another emits ControlChanged(false) for the old controller (closing the injector) before ControlChanged(true) for the new one, so the new controller had no injector. Fixed: a "changed" that grants control starts the injector again (no-op while one runs).
- Tests: cargo test --lib for recorder/signaling/trouter/screen_control/meeting_media/outgoing/incoming on the MacBook build box, 91 passed; workspace + desktop clippy -D warnings clean (Agent build run 47016199194). No live calls (per the brief).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Closed the calling trust-boundary gaps from the security review (H-03, H-02, M-07.2/H13.2, H13.3, M-06 Trouter part).

Changes:
- recorder.rs: the command URL comes only from the 28: recorder bot and only on a Teams service host; send() refuses any other address before attaching the recorder or Skype token.
- signaling.rs / outgoing.rs: acceptance, mediaAnswer, acknowledgement, callLeg, leave and end links must pass is_service_link before a Skype/IC3 token goes to them.
- trouter/mod.rs: pushed call events on OST's internal ost/ paths are dropped (top level, or named anywhere in the text, since the desktop matches the path as text); gunzip capped at 16 MiB; cp/gp unwrapping limited to 2 layers.
- presenting.rs: remote-control input is injected only while control is granted; take back, release, control ended and sharing stopped end the injector session, releasing held keys; a new grant (handing control to another viewer) starts it again.
- screen_control.rs: a viewer accepts control messages only from the sharer it watches; the sharer takes a terminate ack only from the controller.
- meeting_media.rs / remote_input.rs: key bytes are never logged (one predicate for both directions); trouter session.rs/websocket.rs: the socket.io session id is no longer logged.

Tests: unit tests for a participant offering a foreign commandUrl, send() refusing it, foreign call links, ost/ path frames through handle_frame, the gunzip cap and wrapping depth, input after take back, viewer spoofing, and the key logging predicate.

Unverified live (no calls made): remote control end to end (the portal now asks again after a take back), captions/recording/Copilot against a real recorder.
<!-- SECTION:FINAL_SUMMARY:END -->
