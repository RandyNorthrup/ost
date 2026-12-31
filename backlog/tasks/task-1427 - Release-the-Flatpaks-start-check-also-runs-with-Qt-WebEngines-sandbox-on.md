---
id: TASK-1427
title: 'Release: the Flatpak''s start check also runs with Qt WebEngine''s sandbox on'
status: To Do
assignee:
  - '@ci-agent'
created_date: '2026-12-31T09:08:00Z'
labels:
  - ci
  - packaging
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The release workflow installs the finished Flatpak bundle and checks that OST starts, runs for 30 seconds, quits cleanly and shows a page in Qt WebEngine ("The bundle starts headless" in .github/workflows/release.yml). Both starts set QTWEBENGINE_DISABLE_SANDBOX=1. People run the Flatpak with that sandbox on, where Qt WebEngine starts its page processes through Flatpak's own portal (org.freedesktop.portal.Flatpak). A fault that only shows on that way, for example after a change in Flathub's QtWebEngine BaseApp or the KDE runtime, passes the workflow unnoticed.

For 0.6.14 this was checked by hand, in a virtual machine with a private session bus and the machine's own flatpak-portal: the page was drawn with the sandbox on. The question here is whether the workflow's job can do the same, either in the step it has or in a second start beside it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 It's settled by a run whether the job that checks the bundle can start OST with Qt WebEngine's sandbox on; if it can't, the reason is written down here and in the step's comment
- [ ] #2 If it can, --check-web runs once without QTWEBENGINE_DISABLE_SANDBOX, and the release stops when no page is drawn
- [ ] #3 The check is shown to fail once with the sandbox's way broken on purpose (no Flatpak portal on the bus)
<!-- AC:END -->
