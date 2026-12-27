---
id: TASK-1325
title: >-
  Flatpak: screen sharing, the camera and the global call keys have no portal
  once the sign-in was read
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-27T16:58:00Z'
updated_date: '2026-12-27T17:43:00Z'
labels:
  - desktop
  - flatpak
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In OST's Flatpak the sign-in is sealed with the desktop's Secret portal. portal_secret.rs asks it on a Tokio runtime of its own that ends right after the answer, through ashpd's secret::retrieve, which makes the one connection that ashpd shares between all portal calls. A zbus connection works only as long as the runtime it was made on, so every later portal call of that run would fail: screen sharing, remote control, the camera list, the global call keys. Nothing in the Flatpak uses ashpd earlier (register_host_app returns at once in a sandbox). Only the Flatpak is affected: the other packages don't use the Secret portal. Read in the code; the released Flatpak hasn't been watched doing it yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A portal call made after the secret was read is answered (test on a private bus, red without the fix)
- [x] #2 No other place in OST makes a message-bus connection on a runtime that ends; the places looked at are listed
- [ ] #3 Live in the Flatpak, signed in with the Secret portal: a camera list and a screen share reach the desktop's portal
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Every runtime outside tests, read at 612d8b1dc for #2:
- OST's own (backend.rs, runtime()): lives as long as OST. The bus connections OST keeps are made on it.
- The camera's portal calls (calling/camera_pw.rs, portal_runtime): lives as long as OST.
- Teams' strings for a new app language (backend.rs): ends after the download, and makes web requests only.
- The Secret portal (config/portal_secret.rs): the fault. It still ends after the answer; the connection made on it is its own now and is closed there.
- The keyring's store and the tray (vendored) run their connections off Tokio.
All others are in tests.

The command line's runtime (src/main.rs) lives as long as the program.

Built so far: the Secret portal is asked on a connection of its own, closed after the answer (config/portal_secret.rs). Test: the secret is read from a stand-in portal on a private bus, then the Camera portal is asked in the same process, as OST does. With the old call put back it's red: no answer from the Camera portal within 10 s. A small program with zbus alone shows the same: a call on a connection whose runtime is gone ends with "the socket reader task was cancelled". #3, the look at the Flatpak, is open.
<!-- SECTION:NOTES:END -->
