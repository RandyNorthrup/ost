---
id: TASK-1325
title: >-
  Flatpak: screen sharing, the camera and the global call keys have no portal
  once the sign-in was read
status: To Do
assignee: []
created_date: '2026-12-27T16:58:00Z'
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
- [ ] #1 A portal call made after the secret was read is answered (test on a private bus, red without the fix)
- [ ] #2 No other place in OST makes a message-bus connection on a runtime that ends; the places looked at are listed
- [ ] #3 Live in the Flatpak, signed in with the Secret portal: a camera list and a screen share reach the desktop's portal
<!-- AC:END -->
