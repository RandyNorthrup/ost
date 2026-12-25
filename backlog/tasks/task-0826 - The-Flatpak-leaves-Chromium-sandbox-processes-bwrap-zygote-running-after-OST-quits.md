---
id: TASK-0826
title: >-
  The Flatpak leaves Chromium sandbox processes (bwrap, zygote) running after
  OST quits
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-15T11:34:00Z'
updated_date: '2026-12-20T16:47:00Z'
labels:
  - packaging
  - flatpak
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
linuxlt had five bwrap processes from OST Flatpak runs of 2026-12-01 and 2026-12-03 (the QtWebEngine BaseApp build), alive 11-14 days after their OST had quit: parent /usr/libexec/flatpak-portal (not OST), each in its own app-flatpak-io.github.RandyNorthrup.ost-<n>.scope, cmdline "bwrap --args 75|76 -- /app/bin/QtWebEngineProcess --type=zygote --application-name=OST ...", sleeping, 116-196 kB RSS, no children (the zygote inside had exited), and flatpak ps listed no instance for them. Chromium starts its zygote through the Flatpak portal Spawn (flatpak-spawn --sandbox); the portal kept each sandbox after the app was gone. Captured and stopped (by pid) on 2026-12-15 11:34 UTC.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A start-and-quit of the installed Flatpak leaves no bwrap, zygote or renderer process behind (checked with ps after quit, also after a quit while a web view is open)
- [x] #2 The cause is known and written down: which side keeps the bwrap alive, for the BaseApp build and for the zypak/Qt 6.12 draft (both spawn through the portal's Spawn with EXPOSE_PIDS: zypak's spawn_launcher_delegate.cc passes kExposePids)
- [x] #3 The cause is reported where it can be fixed (bubblewrap, https://github.com/containers/bubblewrap/issues/855: none of OST's code runs when its pid 1 is SIGKILLed), agents stop a Flatpak OST the safe way (the brief's rule), and the release job's Flatpak check fails on any process left after the quit (tools/ci/flatpak-quit-check.sh)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Parked 2026-12-17 (coordinator), after three unattended rounds on linuxlt with the v0.6.0 Flatpak (flatpak and flatpak-portal 1.16.6, bubblewrap 0.11.1, xdg-desktop-portal 1.21.1, Qt WebEngine 6.11.3 from Flathub's BaseApp; each run a fresh profile, the Flatpak removed after).
- How the zygote starts: Chromium spawns it through org.freedesktop.portal.Flatpak.Spawn with flags 100 = SANDBOX | EXPOSE_PIDS | NOTIFY_START, no WATCH_BUS (Flathub BaseApp patch chromium-flatpak-add-initial-sandbox-support.patch adds WatchBus only when launch_options.kill_on_parent_death is set, and the zygote launch doesn't set it). The portal's outer bwrap is a child of flatpak-portal in its own app-flatpak-io.github.RandyNorthrup.ost-<n>.scope and never has children of its own; the sandbox itself (inner bwrap, zygote, renderers) lives in OST's pid namespace under OST's sandbox init.
- Not the cause, each tried 1-5 times, nothing left after OST was gone: OST's own quit (--check-web), SIGTERM to ost-desktop, SIGKILL to ost-desktop, SIGKILL while the zygote is being spawned (0-1 s after the Spawn call), and systemctl --user restart flatpak-portal under a running OST (the restart only reparents existing outer bwraps to systemd). The portal sent SpawnExited within a second each time.
- Finding: SIGTERM to the flatpak run pid (the outer bwrap, what a script's $! of 'flatpak run ... &' holds) does NOT stop OST: only that bwrap ends; OST's sandbox init, ost-desktop, its zygotes and renderer keep running, orphaned, with the portal's zygote sandbox. The five old leftovers (flatpak ps listed no instance for them) most likely came from such orphaned OSTs ended partially later. 'No children' doesn't mark a stale outer bwrap (a live one has none either); stale = no ost-desktop of that run alive.
- For agents: stop a Flatpak OST by ost-desktop's own pid (the ost-desktop process under OST's sandbox init: ps --ppid <child-pid from flatpak ps>), or by its own Quit, never by the flatpak run pid.
- Not done: reproduce the old leftovers (likely: kill the flatpak-run pid, then ost-desktop, then check for an outer zygote bwrap with no ost-desktop of its run alive), and the upstream report (WatchBus) only once that's reproduced. Related: PR #706 makes SIGTERM to ost-desktop quit through OST's teardown.

- 2026-12-19/20, CI agent: CAUSE FOUND. v0.6.0 Flatpak on linuxlt (flatpak and flatpak-portal 1.16.6, bubblewrap 0.11.1, KDE). Six ways of ending OST, one OST at a time, the portal's zygote sandboxes checked 10 s after each:
  - OST's own quit (SIGTERM to ost-desktop): nothing left.
  - SIGTERM to the flatpak run pid, then the quit: nothing left.
  - SIGKILL to flatpak run, then SIGKILL to ost-desktop: nothing left.
  - SIGKILL to ost-desktop: nothing left.
  - Stopping the app's systemd scope: nothing left.
  - SIGKILL to the app's pid-1 bwrap: the portal sandbox is LEFT. `flatpak kill io.github.RandyNorthrup.ost` does exactly that and leaves it too (reproduced 2026-12-19 16:10 UTC).
- Mechanism (bubblewrap.c on main, v0.13.1):
  - The zygote is spawned through org.freedesktop.portal.Flatpak.Spawn with EXPOSE_PIDS, so flatpak-portal runs `bwrap --userns FD --pidns FD --unshare-pid`.
  - That bwrap's monitor sets PR_SET_CHILD_SUBREAPER, then its child setns()es into the app's pid namespace and leaves through fork_intermediate_child().
  - The kernel reparents the orphan to the app namespace's pid 1, not to the monitor (a subreaper only applies within the orphan's own pid namespace). So the monitor (a child of flatpak-portal, no children, polling a signalfd and an eventfd) never gets a SIGCHLD for the sandbox.
  - It only learns that the sandbox ended through the eventfd, which the nested pid 1 (do_init) writes when the zygote exits.
  - SIGKILL to the app's pid 1 kills the whole namespace tree, including that nested pid 1, before it can write, and an eventfd gives no EOF. So the monitor waits forever, one per spawn: the 11-14-day-old leftovers.
  - Plain bwrap reproduces it, with no Flatpak (bubblewrap 0.12.0, Arch). SIGKILL to the nested sandbox's own pid 1 hangs its monitor too.
- Not OST's side: none of OST's code runs when its pid 1 is SIGKILLed.
- Reported upstream: https://github.com/containers/bubblewrap/issues/855 (the plain-bwrap reproducer, with a pidfd fix suggested). No duplicate in bubblewrap, flatpak or xdg-desktop-portal.
- The brief's STOPPING A FLATPAK OST rule now forbids `flatpak kill` and SIGKILL to the sandbox init, and says how to clear a leftover.
- The certification check: tools/ci/flatpak-quit-check.sh in the release workflow's Flatpak job. The job used to end OST with `timeout … flatpak run`, which kills the flatpak run pid; the check starts OST, quits it through OST's own teardown, and fails on any leftover process of the run or new portal zygote sandbox. Its tests are tools/ci/test_flatpak_quit_check.sh, a fake flatpak, run in CI.

- 2026-12-20 16:45-16:46 UTC box test, linuxlt KDE with the portal, v0.6.0 Flatpak, profile ci0826:
  - tools/ci/flatpak-quit-check.sh --seconds 20 exited 0. It counted 6 processes under flatpak run and one portal zygote sandbox before the quit; OST quit in 1 s and left nothing.
  - Red drill, with the quit replaced by `flatpak kill`: exit 1. It found the portal sandbox `bwrap --args 75 -- /app/bin/QtWebEngineProcess --type=zygote …` left, and stopped it by pid.
  - Then uninstalled, with 0 OST, 0 portal sandboxes and 0 ci0826 paths left.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Cause found and reported upstream. OST's release job now fails if the Flatpak's quit leaves anything running.

Cause: bubblewrap, not OST.
- Chromium's zygote (Qt WebEngine) is spawned through the portal's org.freedesktop.portal.Flatpak.Spawn with EXPOSE_PIDS. zypak does the same. flatpak-portal then runs `bwrap --userns FD --pidns FD --unshare-pid`.
- That bwrap's sandbox is reparented to the app's pid 1. The subreaper doesn't apply across pid namespaces, so the bwrap monitor only learns that the sandbox ended from an eventfd that the nested pid 1 writes.
- SIGKILL to the app's pid 1 kills the whole namespace tree before that write. `flatpak kill` does exactly that. The monitor then waits forever, one per spawn, as a child of flatpak-portal: the 11-14-day-old leftovers.
- The other five ways of ending OST leave nothing: its own quit, SIGTERM or SIGKILL to the flatpak run pid then the quit or a kill, SIGKILL to ost-desktop, and stopping its systemd scope.
- Reproduced with plain bwrap and no Flatpak, and reported: https://github.com/containers/bubblewrap/issues/855 (a pidfd fix suggested).

Changes:
- tools/ci/flatpak-quit-check.sh: starts the installed Flatpak and checks it's still running after N s. It quits OST by SIGTERM to ost-desktop, not to the flatpak run pid, then fails on any process of the run, any `flatpak ps` instance or any new portal zygote sandbox left. Whatever is left is stopped by its pid.
- The release workflow's Flatpak job uses it instead of `timeout … flatpak run`, which killed the flatpak run pid and left OST running.
- tools/ci/test_flatpak_quit_check.sh tests it with a fake flatpak (clean, leftover, early exit, no start), and ci.yml runs it.
- docs/desktop.md says how to stop a Flatpak OST, and why not with `flatpak kill`.
- The brief's STOPPING A FLATPAK OST rule covers `flatpak kill`.

Tests:
- sh tools/ci/test_flatpak_quit_check.sh
- shellcheck
- Box test on linuxlt (KDE, the portal, v0.6.0 Flatpak): the check exits 0 on OST's quit. As a red drill with `flatpak kill`, it exits 1, finds the portal sandbox and stops it.
<!-- SECTION:FINAL_SUMMARY:END -->
