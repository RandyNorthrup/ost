---
id: TASK-0620
title: 'Call shortcuts as Teams: OS-wide call keys and the remaining in-call shortcuts'
status: To Do
assignee: []
created_date: '2026-12-09T01:03:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §13): Ctrl+Shift+Space (go to the sharing toolbar), Ctrl+Shift+A/S/D (accept video / accept audio / decline), Ctrl+Shift+J/R (join from the meeting-started toast / open its chat) are global (OS-wide); Ctrl+Shift+M/O/H are app-wide. Also Ctrl+Shift+U toggle speaker, Ctrl+Shift+P toggle background blur, Ctrl+Shift+L announce raised hands (screen reader), Alt+Shift + / − / 0 / arrows zoom, reset and pan shared content.
Gap items: docs/parity/gaps-calls-meetings.md §17 (2 items).
Built so far: Ctrl+Shift+M/O/H/A/S/D as Qt.ApplicationShortcut (desktop/qml/Main.qml:537-542), Ctrl+Shift+Space in desktop/qml/SharingControlBar.qml:307, Ctrl+Space, Ctrl+Shift+K/E/Y, F11, Alt+Shift+C, Ctrl+Alt+Shift+S in desktop/qml/CallWindow.qml:5142-5210, Alt+Shift+A/V in Main.qml:533-534, the meetings_alt profile (Main.qml:289).
Ctrl+Shift+U and Ctrl+Shift+L are delivered by the mic/camera and raise-hand tasks; the in-app Meeting started toast keys by call-entry-points-and-ring-context; this task makes the listed keys OS-wide.

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Ctrl+Shift+Space and Ctrl+Shift+A/S/D/J/R work while another application has focus (e.g. via the xdg-desktop-portal GlobalShortcuts portal, with a fallback where it's missing)
- [ ] #2 Ctrl+Shift+P toggles background blur, as Teams (Ctrl+Shift+U comes with mic-camera-button-states, Ctrl+Shift+L with raise-hand-completion-as-teams)
- [ ] #3 Alt+Shift + / − / 0 / arrows zoom, reset and pan shared content when viewing a share
- [ ] #4 Live check against Teams desktop for each shortcut, with OST unfocused for the global ones
<!-- AC:END -->
