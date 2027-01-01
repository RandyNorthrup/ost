---
id: TASK-1416
title: >-
  Testinfra: the compositor sandbox's private bus starts services in the real
  session
status: Done
assignee:
  - '@test-infra-agent'
created_date: '2026-12-28T15:21:00Z'
updated_date: '2026-12-28T15:21:00Z'
labels:
  - testinfra
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
tools/testinfra/compositor-sandbox/sandbox.sh started its private D-Bus session with the caller's environment, and a bus hands its environment to every service it starts. On a desktop a service started for the sandbox therefore worked on the real session: its runtime directory and its display.
Seen on a KDE desktop on 28 December 2026: four seconds after a sandbox started, the real session's document portal ended with status 21 and /run/user/<uid>/doc was unmounted; a second ksecretd ran for some seconds.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A service the sandbox's bus starts sees none of the caller's runtime directory, display or bus addresses
- [x] #2 By default the sandbox's bus starts no services; with --services they start inside the sandbox
- [x] #3 stop leaves neither a process nor a mount of the sandbox, and nothing is deleted through a live mount
- [x] #4 On a real desktop the session's own document portal and keyring are the same before and after sandbox runs
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
28 December 2026. Tools and their test only, nothing of the app.
- #1: compositor-sandbox/test_sandbox.py starts a probe service on the sandbox's bus and reads what it got. With the old start of the bus (drill) it is red: XDG_RUNTIME_DIR is the caller's.
- #2: same file; by default ListActivatableNames names only org.freedesktop.DBus and a start is refused with ServiceUnknown. Drill (services always on): red.
- #3: same file; the probe ignores SIGTERM and leaves the bus's session, and still ends with stop. A bind mount in the runtime directory is taken down; one that can't be taken down makes stop exit 1 and the next start refuse. Drills (stop without ending services; start without looking): red.
- #4: on a KDE desktop (Ubuntu 26.04), sway, KWin and Hyprland without services, the sway selftest, sway with --services (document and desktop portal, accessibility bus) and a document portal killed outright: after each stop no process, mount or link of the sandbox was left. The session's own document portal kept its pid and its mount, and its one ksecretd was the same before and after.
- The journal of that desktop has eleven such exits of the document portal since 28 November; five came 1 to 25 seconds after a sandbox start. One is older than any sandbox record there, so there is another cause too; the others can't be matched, since a sandbox keeps only its last start's record.
- kscreen-doctor's backend is a D-Bus service; it runs in-process now (KSCREEN_BACKEND_INPROCESS). KWin's two outputs were placed as asked without services.
- The mount tests need an unprivileged user namespace; they are skipped where there is none. No CI job runs this test, like the other testinfra self-tests.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
sandbox.sh's private bus gets the sandbox's own runtime directory and nothing of the caller's session, starts no services unless asked with --services, and stop ends what the bus started and unmounts what it mounted before anything is deleted.
<!-- SECTION:FINAL_SUMMARY:END -->
