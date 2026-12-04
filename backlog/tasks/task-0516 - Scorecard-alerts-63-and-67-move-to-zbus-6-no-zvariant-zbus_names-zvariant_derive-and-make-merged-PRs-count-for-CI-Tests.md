---
id: TASK-0516
title: >-
  Scorecard alerts 63 and 67: move to zbus 6 (no
  zvariant/zbus_names/zvariant_derive) and make merged PRs count for CI-Tests
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T02:15:00Z'
updated_date: '2026-12-04T03:49:00Z'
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
- [x] #1 cargo tree has no zvariant, zbus_names or zvariant_derive crate; Cargo.lock has only zbus 6
- [x] #2 OST's own zbus code (notifications, work location, downloads ShowItems, lock watch, launcher badge, HFP calls, room BLE) builds on zbus 6
- [x] #3 The tray (ksni) and the keyring Secret Service store run on zbus 6
- [x] #4 deny.toml has no RUSTSEC-2026-0370/0371/0372 ignores; cargo deny passes; third-party notices regenerated
- [x] #5 Live on linuxlt: sign in, restart and stay signed in, sign out removes the keyring entry, tray icon and menu, notification click opens the chat, downloads show in folder
- [ ] #6 Flatpak path (portal secret) still works
- [x] #7 Scorecard CI-Tests: cause found in the scorecard source for the pinned version, and fixed so merged PRs count
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Alert 63: no zbus 6 releases on crates.io for ksni (0.3.8 on zbus 5) or zbus-secret-service-keyring-store (1.0.1 on secret-service 5); secret-service 6.0.0 is out. Take the upstream ports pinned by commit via [patch.crates-io]: iovxw/ksni#48 (jmortlock e5bca1ee) and zbus-secret-service-keyring-store#39 (distronode-corporation 9c08ee2f, secret-service 6). Allow exactly those two repositories in deny.toml.
2. Port OST zbus code (Value to Variant, zbus::zvariant to the zbus root, builder errors at build(), NonZeroUsize queue, bitflags RequestNameFlags).
3. Open the keyring store on a thread with no Tokio runtime (zbus 6 with the tokio feature builds connections on the current Tokio runtime).
4. Drop the RUSTSEC ignores (deny.toml, .cargo/audit.toml), regenerate notices, docs.
5. Alert 67: read scorecard v5.7.0 (scorecard-action v2.6.0) CI-Tests; replicate on main; fix.
6. Clippy/tests on a build box; live checks on linuxlt; Flatpak portal path.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- CI-Tests (scorecard v5.7.0, the version scorecard-action v2.6.0 pins: checks/raw/ci_tests.go, probes/testsRunInCI/impl.go, clients/githubrepo/checkruns.go): for the last 30 commits on main, the first associated PR that is merged, and its headRefOid. A PR counts when that head commit has a success status whose context or URL looks like CI, or a completed SUCCESS check suite (GraphQL checkSuites on the PR's last commit; REST check-runs as the fallback) whose app slug contains "github-actions" (or another CI name).
- Replicated on main 672581a6: the 30 commits map to PRs 203, 204 and 202; each head (1e48b0a9, f9c47861, 4147cb75) has only the vercel and claude QUEUED suites and CodeQL's github-advanced-security suite, no github-actions suite; actions/runs for branch task-0513-recording-consent is empty. Cause: prune-runs.yml deletes every run of a merged or closed PR, and deleting a workflow run deletes its check suite. Not the skipped-build backlog commits (a run with skipped jobs still concludes success, and "Changed files" passes) and not rebase merges (Scorecard reads the PR's head SHA, not the SHA on main).
- Fix: prune-runs.yml keeps the newest successful run per workflow at each merged PR's final head commit (merged heads from pulls?state=closed). Dry run of the new script against the live repo: 73 runs, deleting 0, the merged-head run kept. PRs 202-204 can't get their runs back; the score rises as new PRs merge.

- Vulnerabilities: crates.io has no zbus 6 release of ksni (0.3.8 is on zbus 5) or zbus-secret-service-keyring-store (1.0.1, secret-service 5); secret-service 6.0.0 (zbus 6) is out, and ashpd 0.14 was already on zbus 6. The upstream ports exist: iovxw/ksni#48 (jmortlock/ksni e5bca1ee) and open-source-cooperative/zbus-secret-service-keyring-store#39 (distronode-corporation 9c08ee2f). First tried as git dependencies pinned by commit: flatpak-cargo-generator (the release's Flatpak step) then failed on ksni's repository, whose KDE reference submodules contain a symlink loop ("Too many levels of symbolic links" in plasma-workspace's autotests), and every Flatpak build would have cloned those submodules. So both ports are copied into vendor/ at those commits (manifest trimmed: no examples, tests, dev-dependencies; the store's secret-service requirement is "6", the released version) and patched in through [patch.crates-io]; deny.toml keeps sources to crates.io. Cargo.lock now has zbus 6.2.1 only, and no zvariant, zbus_names or zvariant_derive.
- zbus 6 with the tokio feature (ashpd turns it on) builds a connection on Tokio when a Tokio runtime is current. keyring's store keeps one connection for the process and secret-service 6 drives it with zruntime::block_on; built on a Tokio worker it would depend on that runtime's workers. src/config/mod.rs opens the store once on a plain thread, so its connection runs on zbus's own runtime.
- Clippy (workspace, and ost-desktop with test-harness) clean on testpc1/testpc2 with -D warnings; cargo fmt clean.
- Live on linuxlt (debug harness build of this branch, profile zb6 in its own XDG_CONFIG_HOME, OST_SYSTEM_NOTIFICATIONS=1): signed in as OST Test 3 with ost-signin; the keyring has the item (SearchItems service=ost username=teams-tokens:zb6 -> 1 unlocked item) and config.toml has tokens_in_keyring = true and no tokens. Restarted: signed in again without the sign-in page ("browser sign-in renewed", no token errors). Tray: StatusNotifierItem registered with KDE's watcher (Id ost-desktop, 64x64 pixmap), dbusmenu GetLayout returns the menu (account, Available submenu with 6 states and Reset Status, Help > Collect Support Files, Quit OST); clicking Be right back through dbusmenu Event set it, Reset Status put it back. Work location read NetworkManager over the system bus (WORKLOC first run). Downloads > Show in folder: OST called FileManager1.ShowItems with the file's URI (dbus-monitor) and Dolphin opened the folder with the file selected. Notification: a message from OST Test 2 (teams-cli on this branch, reading test2's existing keyring entry written by the zbus 5 build and saving the refreshed tokens back) raised a KDE notification from OST's connection; clicking it sent ActionInvoked(default) and OST opened the chat with OST Test 2. Sign out from the profile menu: OST restarted on the sign-in page, the keyring search returns no item, config.toml has no tokens.
<!-- SECTION:NOTES:END -->
