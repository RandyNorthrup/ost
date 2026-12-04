---
id: TASK-0516
title: >-
  Scorecard alerts 63 and 67: move to zbus 6 (no
  zvariant/zbus_names/zvariant_derive) and make merged PRs count for CI-Tests
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T02:15:00Z'
updated_date: '2026-12-04T02:15:00Z'
labels:
  - security
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OpenSSF Scorecard (scorecard.yml, PR #201) opened code-scanning alerts 63 (Vulnerabilities: RUSTSEC-2026-0370/0371/0372, zvariant, zbus_names and zvariant_derive are unmaintained since they merged into zbus 6) and 67 (CI-Tests: 1 out of 3 merged PRs checked by a CI test). Move OST, the tray (ksni) and keyring's Secret Service store to zbus 6 so none of the three crates is left in Cargo.lock, drop the deny.toml ignores, and make every merged PR's head carry a CI check that Scorecard's CI-Tests check recognises, without weakening CI. Alerts 64 (Code-Review), 65 (Maintained) and 66 (CII Best Practices) are out of scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 cargo tree has no zvariant, zbus_names or zvariant_derive crate; Cargo.lock has only zbus 6
- [ ] #2 OST's own zbus code (notifications, work location, downloads ShowItems, lock watch, launcher badge, HFP calls, room BLE) builds on zbus 6
- [ ] #3 The tray (ksni) and the keyring Secret Service store run on zbus 6
- [ ] #4 deny.toml has no RUSTSEC-2026-0370/0371/0372 ignores; cargo deny passes; third-party notices regenerated
- [ ] #5 Live on linuxlt: sign in, restart and stay signed in, sign out removes the keyring entry, tray icon and menu, notification click opens the chat, downloads show in folder
- [ ] #6 Flatpak path (portal secret) still works
- [ ] #7 Scorecard CI-Tests: cause found in the scorecard source for the pinned version, and fixed so merged PRs count
<!-- AC:END -->
