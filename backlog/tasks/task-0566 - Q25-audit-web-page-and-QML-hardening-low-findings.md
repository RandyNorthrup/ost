---
id: TASK-0566
title: 'Q25 audit: web page and QML hardening (low findings)'
status: To Do
assignee: []
created_date: '2026-12-05T22:46:00Z'
labels:
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Low-severity findings from the Q25 pre-0.5.0 security re-audit in OST's web views, injected scripts and QML, fixed because each is cheap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Service Markdown (Copilot meeting notes, recap template previews) never shows a picture or raw HTML, whatever its code spans, fences or escapes (the safeMarkdown bypasses are covered by tests)
- [ ] #2 media_gate.js decides with the built-ins it captured at start (a page replacing navigator.permissions.query can't open the gate) and reads a getUserMedia request's audio and video once
- [ ] #3 The app host takes an app's drawn video frames and logs only from the app's own origin, and PowerPoint's Cameo stream takes frames only from its host page, with a size limit
- [ ] #4 OneDrive Copilot's knowledge-agent tool addresses are parsed as URLs and kept only on Microsoft's CDN host
<!-- AC:END -->
