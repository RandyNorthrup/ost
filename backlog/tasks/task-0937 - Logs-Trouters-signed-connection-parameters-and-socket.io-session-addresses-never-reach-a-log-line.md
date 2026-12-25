---
id: TASK-0937
title: >-
  Logs: Trouter's signed connection parameters and socket.io session addresses
  never reach a log line
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-21T08:10:00Z'
updated_date: '2026-12-21T09:19:00Z'
labels:
  - security
  - logging
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's log scrubbing (src/redact.rs) took a Trouter socket's sig out, but not the rest of its signed connection parameters: the socket.io session request's debug line ("Session URL") kept sr (seen in the calls agent's TASK-0910 debug logs, 2026-12-20), and a socket.io socket's address carries its session id, a credential, in its path. Teams' v4/c protocol (TASK-0823) adds connectparams and reconnectUrl in trouter.connected frames. Any path that logs a Trouter frame or address should leave them out, not only the lines written today.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Trouter frame's connectparams and reconnectUrl never reach a log line, whether the frame is whole, cut short or carried JSON escaped
- [x] #2 The socket.io session request's signed parameters (sr and sig) and a socket.io socket's session-id path are redacted
- [x] #3 Tested with made-up values only, and red-drilled: the test fails against main's redact.rs
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- src/redact.rs: connectparams goes whole (SECRET_OBJECT_KEYS for parsed JSON; a pattern for a frame cut short and one for JSON carried escaped); reconnectUrl is a credential field (key and pattern); sr= is a credential parameter beside sig=; a socket.io socket's /socket.io/1/websocket/<session id> path is redacted.
- Test trouter_connection_parameters_and_socket_addresses_go (made-up values): a whole trouter.connected frame, the same cut short, carried as a JSON string, the socket.io session request's signed address and a socket.io socket's path; surl and ttl stay.
- Box (GitHub Actions, CI's container): redact:: 21 pass; clippy -D warnings clean.
- Red drill: the test alone against main's redact.rs fails (run 50760826756: main left "sr":"SECRETsr" in a logged connectparams while redacting sig).
- Found by the calls agent (TASK-0823): the TASK-0910 debug logs kept the socket.io session URL's sr (sig was redacted); those copies (laptop and testpc1) were scrubbed by hand on 2026-12-21.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Logs no longer keep a Trouter socket's signed connection parameters or a socket.io socket's session id.

OST's log scrubbing took a Trouter socket's `sig` out, but the socket.io session request's debug line kept `sr` (the rest of its signed parameters), and a socket.io socket's address carries its session id in its path. Teams' v4/c protocol (TASK-0823) adds `connectparams` and `reconnectUrl` in `trouter.connected` frames. src/redact.rs now takes all of these out of every log line: `connectparams` whole (parsed, cut short or carried escaped), `reconnectUrl`, `sr=` beside `sig=`, and `/socket.io/1/websocket/<session id>`.

Tests: `trouter_connection_parameters_and_socket_addresses_go` (made-up values; five shapes; `surl` and `ttl` stay). redact:: 21 pass and clippy clean on GitHub Actions; red drill: the test fails against main's redact.rs.
<!-- SECTION:FINAL_SUMMARY:END -->
