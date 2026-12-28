---
id: TASK-1304
title: >-
  zbus 6.9: a message with an unknown header field no longer cuts OST off from
  D-Bus (RUSTSEC-2026-0724)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T14:59:00Z'
updated_date: '2026-12-27T15:23:00Z'
labels:
  - security
  - dependencies
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
RUSTSEC-2026-0724 (GHSA-pw6x-mf6v-82h4, published 2026-12-27, medium, local denial of service): zbus before 6.9.0 stops reading from its connection when a message carries a header field with a code it doesn't know, instead of ignoring the field as the D-Bus specification says. Only another program on the same computer can send such a message, and only some buses pass it on (dbus-broker, dbus-daemon before 1.13). OST has zbus 6.6.0. The CI job Dependency audit fails on every pull request until the crate is updated.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cargo.lock and fuzz/Cargo.lock hold zbus 6.9.0 or later and nothing but what it needs changes with it; the third-party notices follow
- [x] #2 Dependency audit (cargo deny and cargo audit) passes
- [x] #3 What zbus 6.7 to 6.9 change is read against OST's uses of it (notifications, portals, keyring, tray, sleep and lock signals, headset calls), and the tests that talk to a D-Bus pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. zbus 6.9.0 in both lock files, no other crate moved. 2. The notices. 3. Read the release notes and the source against OST's uses. 4. Compile and run the D-Bus tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read, zbus 6.7.0 to 6.9.0 (release notes and source) against what OST uses:
- Header fields with an unknown code are ignored (6.9.0): the fix. OST builds no such fields itself.
- zbus calls the system through libc and a new crate of the same author, zocket, in place of rustix and socket2 (6.7.0). zocket is in the notices. zoter, for handing a connection to a restarted service, is in Cargo.lock only: the feature handover is off, so it is not compiled.
- Received file descriptors are close-on-exec (6.7.0). OST gives the camera's and the screen's PipeWire descriptor to PipeWire in its own process (camera_pw.rs, screencast.rs), never to a child.
- Handover, MessageStream::hand_over and take_over are gone or changed (6.8.0): not used.
- A stream's match rule goes only with its last clone, and a removal that failed is made good (6.8.0): OST keeps one stream per rule (notify_bus.rs), so nothing changes there.
- request_name listens for NameLost only where another program may take the name (6.8.0). hfp_calls.rs asks with ALLOW_REPLACEMENT, so it still does; the tray's name has the default flags and isn't given up.
- A literal % in a unix address is written %25 (6.7.0): one test builds such an address, from a folder without a %.
The lock files: cargo also moved errno, rustix, tempfile and winapi-util to older windows-sys and getrandom versions already in the lock; those lines are put back as they were.

Built so far (#1154): zbus 6.9.0 in both lock files, the notices and the changelog. Dependency audit, Clippy and Build and test (whose tests of the headset calls and of the notifications run over real zbus connections) passed on GitHub at c4475a7e8. Not looked at in the running app with this version: a notification's click, a screen share, the tray.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
zbus 6.6.0 to 6.9.0 (#1154), which ignores a message's unknown header fields: RUSTSEC-2026-0724 no longer applies, and Dependency audit passes again. Only zbus, its macros, zruntime, zocket, zoter (not compiled), windows-sys and windows-link change in the lock files. No code of OST changed.
<!-- SECTION:FINAL_SUMMARY:END -->
