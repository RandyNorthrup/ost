---
id: TASK-0500
title: >-
  Q12: HTTP and token hygiene outside calling (SharePoint URLs, card images, HLS
  proxy, log redaction)
status: In Progress
assignee:
  - '@claude-q12'
created_date: '2026-12-03T12:15:00Z'
updated_date: '2026-12-03T12:15:00Z'
labels:
  - security
  - review-fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review-fix batch Q12 (security batch 4: H-12, M-01.1/.3, M-08.1/.3, M-07.1/.3/.4/.5, L-02; overall H13.1; perf H-1; Trouter leftovers from #176; in-session log cap from #166).

Tokens and server-supplied URLs outside the calling stack: SharePoint addresses are checked by string prefix/suffix, some token-bearing requests use bare clients, card and emoticon pictures are fetched with no size cap or timeout, the HLS proxy fetches any playlist-named URL, and the log redaction has gaps (quoted header values, lock held while redacting, no in-session cap with Extended diagnostics).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 SharePoint token requests go only to https *.sharepoint.com hosts checked by one URL-parsing helper (label match, no user info), with the shared https-only client
- [ ] #2 Card and emoticon pictures are fetched with a byte cap and a timeout; only raster data: URLs pass; remote SVG is refused; url_preview thumbnails go through thumbnail_allowed; svg::for_qt is linear
- [ ] #3 The HLS proxy fetches only https addresses on public IPs, with a byte cap; ids of . or .. are refused where still used in paths
- [ ] #4 Trouter's session id is not logged, redaction covers quoted header values and token-like parameter names, the support bundle is masked, the biometric token has no Debug output and its endpoint is checked
- [ ] #5 knowledge_agent's SharePoint reads stop at the size cap while streaming
- [ ] #6 Log lines are redacted outside the log lock; the feedback link reads only the log's tail; the Extended-diagnostics log rotates at its cap during the session
- [ ] #7 Trouter uses the shared client; the select loop no longer drops a frame while a reply is sent
- [ ] #8 Tests cover the URL helper, caps and timeouts against a local server, quoted-header redaction, redaction outside the lock, log rotation and the HLS proxy refusing private IPs
<!-- AC:END -->
