---
id: TASK-0839
title: >-
  Signed out, closing OST's window hides it with no tray icon and no Quit: do
  what Teams does signed out
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-15T18:00:00Z'
updated_date: '2026-12-19T09:41:00Z'
labels:
  - parity
  - tray
  - lifecycle
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the v0.6.0 package smoke test (2026-12-15, release dry run 49553637505 on 93462e9db2; the .deb, AppImage and Flatpak all behave the same). With no account signed in, OST shows Microsoft's sign-in page but no tray icon: Main.qml's trayShown needs backend.signedIn, so update_tray (desktop/src/backend_qobject.rs, tray.rs) never runs. Closing the window then only hides it (Main.qml onClosing: keepRunning defaults on), so ost-desktop and its Qt WebEngine processes keep running with no window, no tray icon and no Quit anywhere (Quit is only in the tray: onTrayQuit). Launching OST again brings the window back (the single-instance socket), and only a kill or logging out ends the process. docs/spec/tray-and-lifecycle.md doesn't cover the signed-out state.

Built so far: the tray with Quit (tray.rs, onTrayQuit), Settings > General > On close, keep the application running (keepRunning), and the single-instance raise. Nothing handles the signed-out case.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What Teams desktop does with no account signed in is recorded in docs/spec/tray-and-lifecycle.md, read from the real app: whether its tray icon and menu (and Quit Teams) show, and what closing the sign-in window does. Read it in a booked window on a machine where signing Teams out breaks no other agent's session, and sign it back in after
- [ ] #2 OST does the same: signed out, closing the window never leaves an invisible ost-desktop with no way to quit
- [ ] #3 Signing out of a signed-in OST ends in the same tray and close behaviour as a fresh signed-out start (today the tray, once made, is never removed: check it)
- [ ] #4 A test covers the signed-out close (the close decision in a QML test, or a harness run that checks the process exits or the tray shows Quit)
<!-- AC:END -->
