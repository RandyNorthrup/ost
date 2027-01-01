---
id: TASK-1417
title: >-
  zbus 6.10: one message from another program no longer cuts OST off from D-Bus
  or uses up its memory (RUSTSEC-2026-0740)
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-31T01:27:00Z'
updated_date: '2026-12-31T04:26:00Z'
labels:
  - security
  - dependencies
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
RUSTSEC-2026-0740 (GHSA-v9rf-3vmw-55xv, published 2026-12-29, medium 5.5, local denial of service): before 6.10.0 a single message from a program that may send messages to OST on a D-Bus could end OST's connection to that bus (a message zbus finds invalid; dbus-daemon passes on some of them), make it use up to 3 GiB of memory (a method call of 1 MiB), or cause a panic where a structure is converted to a type with more fields. Only a program on the same computer can send such a message: on the session bus one of the same user, on the system bus (screen lock, network, headset calls, Bluetooth rooms) also one of another local user. OST has zbus 6.9.0. The daily Advisories run and the CI job Dependency audit fail until the crate is updated.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cargo.lock and fuzz/Cargo.lock hold zbus 6.10.0 or later and nothing but what it needs changes with it; the desktop's manifest doesn't allow an older one; the third-party notices follow
- [x] #2 Dependency audit (cargo deny and cargo audit) passes
- [x] #3 What zbus 6.10 changes is read against OST's uses of it (notifications, portals, keyring, tray, screen lock, network, headset calls), and the tests that talk to a D-Bus pass, those that restart a real dbus-daemon included
- [x] #4 ws in the Loop host's lock file is a version without GHSA-rx28-c24h-x234 and GHSA-w7p6-25gg-jppr (published 2026-12-30, the npm part of the same audit); the bundle OST ships is the same byte for byte
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. zbus 6.10.0, zbus_macros 6.10.0, zbus_utils 6.2.1 and zruntime 0.3.0 in both lock files, no other crate moved; the desktop's manifest asks for zbus 6.10 or later. 2. The third-party notices. 3. Read the release notes and the source against OST's uses. 4. The dependency audit, and the tests that talk to a D-Bus, with a real dbus-daemon.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read, zbus 6.10.0 (release notes and source) against what OST uses:
- On a connection to a bus, an invalid message is ignored, and if it is a reply, only the call it belongs to fails (6.10.0): the fix. What still ends such a connection (another protocol version, a message or header longer than D-Bus allows, a repeated reply serial) is met by keep (desktop/src/message_bus.rs) and by the portal's connection, which connect again.
- After an invalid message that does end the connection, zbus closes the socket itself. is_closed and closed() are true from the same point on as before; keep, kept and portal_bus.rs ask nothing else.
- A property stream still doesn't end with its connection, so keep goes on waiting for closed() as well.
- A Structure with fewer fields than the type it is converted to is an error instead of a panic. OST converts none itself; ashpd and ksni do in their derived types.
- A match rule with arguments reads the message only as far as it needs. OST's rules name path, interface and member; the argument rules are zbus's own (name owners).
- The limits of the handshake, Channel sockets and hand-over concern peer-to-peer servers: OST has them in tests only.
- zruntime 0.3.0 comes in for zbus alone; the Secret Service store and secret-service stay on 0.2.5, without its sockets now, so zocket is used by zbus and zruntime 0.3.0 only.
- Not taken: 6.11.0, in which an object server left out calls that come without a destination, and 6.11.1 (2026-12-30), which mends that. Dependabot offers later versions as usual.
The lock files: cargo also moved zbus_macros and zbus_utils to 6.11.1's, zruntime to 0.3.1 with a second zocket, and errno, rustix, tempfile, winapi-util, dirs-sys, termina and walkdir to other windows-sys and getrandom versions already in the lock; all put back.

ws (npm, published 2026-12-30 21:10 and 21:17 UTC, high): the audit's npm part names it in desktop/vendor/fluid-loader/package-lock.json. The lock's override goes from 8.23.0 to 8.23.4 (fixed since 8.23.2). It is only in the lock: engine.io-client uses it under Node, the bundle for the web engine uses the browser's own WebSocket. Built twice from the lock file, with 8.23.0 and with 8.23.4: both are fluid-loader.js as committed (SHA-256 97fc266e...7478).

Built so far (#1342): both lock updates, the desktop manifest's minimum and the notices; everything the task asks for is in it.
Coverage on #1342's head (run 52880409747) passed. Tests in it that restart a real dbus-daemon and passed: the screen lock and the network are followed again (message_bus), the portal answers again and sharing, control and the global shortcuts are bound again (portal_bus, global_shortcuts), the keyring is there again (config), the tray icon is back (tray), a headset call is there again (hfp_calls).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST is built with zbus 6.10.0, which ignores an invalid message on a bus connection instead of ending it, limits the memory one message can take, and returns an error where a structure with too few fields caused a panic (RUSTSEC-2026-0740). The desktop's manifest asks for 6.10 or later. No code of OST changed. ws in the Loop host's lock file is 8.23.4; the bundle OST ships is the same byte for byte. The dependency audit passes, and so do the tests that restart a real dbus-daemon (#1342).
<!-- SECTION:FINAL_SUMMARY:END -->
