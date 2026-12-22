---
id: TASK-0944
title: >-
  Trouter: connect alongside the chat list's load, not after it, so live updates
  come sooner than Teams'
status: In Progress
assignee:
  - '@calls-agent'
created_date: '2026-12-21T14:10:00Z'
updated_date: '2026-12-22T04:45:00Z'
labels:
  - desktop
  - chat
  - calls
  - performance
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both of OST's Trouter paths (socket.io on main, v4/c since TASK-0823) start only after the window's backend has shown the chat list ("chat list shown"), so live updates (pushes, call callbacks) wait for the list. In the TASK-0823 live check (2026-12-21) the socket opened 0.62-1.00 s (v4/c) and the endpoint was registered and listening 1.47-1.99 s after "chat list shown"; Teams desktop 26334 sends its check request 184 ms before its v4/c socket opens (chat list agent's capture, 2026-12-15). Start Trouter's check and connect alongside the chat list's load instead of after it, so OST is listening earlier than it is now, and earlier than Teams where it can be (the coordinator's "better than Teams" goal). Picked up after #833 (TASK-0823) merges.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Trouter's check request and v4/c connect start alongside the chat list's load, not after it, and nothing that needs the chat list (its kept state, the chat sync after a message loss) runs before it's ready
- [ ] #2 Time from OST's start to registered and listening is measured live against main and against Teams desktop's 184 ms check-to-socket, and is no slower on any leg
- [ ] #3 Pushes that arrive before the chat list is ready are applied once it is, not lost (checked live: a message sent in the first seconds of a start shows)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Engine: trouter::reconnect_now() wakes a socket waiting out its reconnect backoff (backoff_wait, both sockets); paused-time tests.
2. Desktop: split start_push. start_push_socket() (once per process: event subscription, Better Together, room remote, listen) runs from refresh() alongside the chat list's load (start_push_early, queued so the call domain exists; not while the browser sign-in waits for its renewal). start_push, once the list is shown, takes the early subscription (pushes so far are buffered in it) and asks reconnect_now in case the early socket failed meanwhile; else starts the socket itself as before.
3. Box: tests + clippy after 0.6.1 ships (coordinator: no GitHub runs until then).
4. Live: time from start to registered/listening vs main and vs Teams desktop's 184 ms check-to-socket; a message sent in the first seconds of a start shows.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (2026-12-22, local only, not compiled: laptop rule; box runs wait for 0.6.1):
- src/trouter/mod.rs: RECONNECT_NOW Notify, reconnect_now(), backoff_wait/backoff_wait_on in listen_chat and listen_calling; 4 paused-time tests (backoff_wait_tests).
- desktop/src/backend_qobject.rs: start_push_socket(), EARLY_PUSHES, start_push_early() from refresh(); start_push takes the early subscription.
<!-- SECTION:NOTES:END -->
