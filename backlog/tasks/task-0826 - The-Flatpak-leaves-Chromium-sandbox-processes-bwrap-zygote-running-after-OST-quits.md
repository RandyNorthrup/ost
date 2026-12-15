---
id: TASK-0826
title: >-
  The Flatpak leaves Chromium sandbox processes (bwrap, zygote) running after
  OST quits
status: To Do
assignee: []
created_date: '2026-12-15T11:34:00Z'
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
- [ ] #1 The cause is known and written down: which side keeps the bwrap alive (the portal Spawn flags OST's Qt WebEngine uses, e.g. watch-bus, or the zygote's shutdown), for the BaseApp build and for the zypak/Qt 6.12 draft
- [ ] #2 A start-and-quit of the installed Flatpak leaves no bwrap, zygote or renderer process behind (checked with ps after quit, also after a quit while a web view is open)
- [ ] #3 The fix ships in the Flatpak, and the installed-Flatpak certification checks for leftover processes after quit
<!-- AC:END -->
