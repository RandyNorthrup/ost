---
id: TASK-0564
title: 'Q25 audit: Open in desktop app checks the downloaded file''s own type'
status: To Do
assignee: []
created_date: '2026-12-05T22:46:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Hardening from the Q25 pre-0.5.0 security re-audit: Open in desktop app (Settings > Files and links) checked the type of the name the message gave, not of the file it then downloaded.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Open in desktop app hands a file to the desktop only when the downloaded item's own name is an Office file OST may open locally (link_gate::previewable_locally); otherwise it opens the file on the web or refuses
- [ ] #2 A test fails without the change
<!-- AC:END -->
