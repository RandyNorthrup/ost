---
id: TASK-0516
title: >-
  Scorecard alerts 63 and 67: move to zbus 6 (no
  zvariant/zbus_names/zvariant_derive) and make merged PRs count for CI-Tests
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T02:15:00Z'
updated_date: '2026-12-04T05:30:00Z'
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
- [x] #6 Flatpak path (portal secret) still works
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

- Flatpak (linuxlt, flatpak-builder with the KDE 6.11 SDK from this branch's manifest and the regenerated cargo-sources.json; the vendored crates build in the sandbox; installed from a local repo, profile zb6fp): signed in as OST Test 3 (typed through a virtual keyboard after checking the Flatpak window was the active one; the release build has no CDP port). The log says "the sign-in is sealed with the desktop's Secret portal"; the profile has tokens.sealed, config.toml has tokens_in_keyring = true and no tokens, and the Secret Service has no item for the Flatpak account. Quit with SIGTERM and started again: "browser sign-in renewed", still signed in (a SIGKILL right after sign-in lost the web cookies and needed the password again, which is QtWebEngine's cookie flush, not the secret store). teams-cli logout inside the sandbox removed tokens.sealed and the chat caches.
- Found in the Flatpak: no tray ("No system tray: D-Bus connection error: ServiceUnknown"). OST spawned the tray with ksni's default, which requests org.kde.StatusNotifierItem-<pid>-<n>; the sandbox may not own that name. ksni 0.3.7 does the same (its docs say to call disable_dbus_name in a sandbox), so the released Flatpak had no tray either. tray.rs now passes disable_dbus_name(in_flatpak()). Rebuilt Flatpak: the item registers under its unique name (:1.7640, in the app's flatpak scope), GetLayout returns the full menu, and Be right back / Reset Status through dbusmenu Event work. The native build still owns the well-known name.
- Cleaned up on linuxlt: the Flatpak app and its Locale uninstalled, the local remote removed, ~/.var/app/io.github.RandyNorthrup.ost, the build, repo and state folders, the zb6 profile folders, web storage and scripts removed; Dolphin started by Show in folder stopped. No Secret portal item for the app was found in the keyring or in KWallet's xdg-desktop-portal folder.
- CI on 8fd8e03a (the migration) passed in full; Codex clean at fa75f3b2.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixes Scorecard code-scanning alerts 63 (Vulnerabilities) and 67 (CI-Tests). Alerts 64 (Code-Review), 65 (Maintained) and 66 (CII Best Practices) need the maintainer and are untouched.

Alert 63: RUSTSEC-2026-0370/0371/0372 (zvariant, zbus_names, zvariant_derive are unmaintained since zbus 6 merged them).
- OST's D-Bus code moved to zbus 6: notify_bus, work_location, lock_watch, launcher_badge, hfp_calls and room_ble.
  - Variant and OwnedVariant now come from the zbus root.
  - Builder errors come from build().
  - MessageStream takes a NonZeroUsize queue size.
  - RequestNameFlags is a bitflags type.
- ksni and zbus-secret-service-keyring-store have no zbus 6 release yet. vendor/ holds the upstream ports at fixed commits, patched in through [patch.crates-io]:
  - iovxw/ksni#48 at jmortlock e5bca1ee.
  - zbus-secret-service-keyring-store#39 at distronode-corporation 9c08ee2f, on secret-service 6.0.0.
  - They are copies, not git dependencies, for two reasons. ksni's repository brings KDE submodules with a symlink loop, which stops flatpak-cargo-generator. And deny.toml keeps the sources to crates.io.
- keyring's Secret Service store opens its connection on a plain thread, so zbus 6 runs it on its own runtime and not on a Tokio worker.
- deny.toml and .cargo/audit.toml no longer ignore the advisories.
- Regenerated: the notices and the Flatpak cargo-sources.json. Updated: the Scorecard table and the threat model.
- Cargo.lock now holds only zbus 6.2.1.
- Also fixed: the Flatpak had no tray, before this change too. The tray now uses ksni's disable_dbus_name inside the sandbox.

Alert 67: Scorecard 5.7.0 counts a merged PR when its head commit has a successful GitHub Actions check suite. prune-runs.yml deleted every run of a merged PR, and with each run went its check suite. It now keeps the newest successful run per workflow at each merged PR's head commit.

Tests:
- fmt, clippy (workspace, and desktop with test-harness, -D warnings), cargo test config, and tools/ci/dependency-audit.sh.
- CI passed on the migration.
- Live on linuxlt, native build:
  - Signed in, restarted and stayed signed in; signing out removed the keyring item.
  - Tray: icon, menu and status changes work.
  - Clicking a notification opened the chat.
  - Downloads > Show in folder opened Dolphin with the file selected.
- Live on linuxlt, Flatpak: sign-in is sealed with the Secret portal, survives a restart, and logout removes it. The tray works after the fix.

Follow-up: drop vendor/ksni and vendor/zbus-secret-service-keyring-store, and their patch entries, when those crates release on zbus 6.
<!-- SECTION:FINAL_SUMMARY:END -->
