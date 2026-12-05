---
id: TASK-0565
title: 'Q25 audit: Rust and desktop hardening (low findings)'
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
Low-severity findings from the Q25 pre-0.5.0 security re-audit in the Rust engine and the desktop backend, fixed because each is cheap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 cached_image refuses an image id that isn't a plain file name ([A-Za-z0-9_-], not empty), so no id from a service reaches a path outside the image cache
- [ ] #2 Log redaction removes SDES keys (a=crypto inline:) and ICE passwords (a=ice-pwd:) and the Trouter socket.io session id is never logged, at any level
- [ ] #3 A pending unmute (asked while the meeting muted you) is dropped when recording consent becomes required, and the meeting lifting its mute never unmutes you while consent is required
- [ ] #4 Third-party card pictures are fetched with TLS 1.2 or later and never from loopback, private or link-local addresses
- [ ] #5 The Loop host's token scopes are parsed as URLs: a host with anything but letters, digits, dots and hyphens gets no token
- [ ] #6 Event template descriptions are sanitized (html_safe) like every other event description
- [ ] #7 videonode.cpp releases the frame and draws nothing when the image or the texture can't be made, instead of dereferencing a null texture
- [ ] #8 OneDrive and SharePoint copies and previews OST caches are written owner-only (0600), and support logs go into an owner-only folder
- [ ] #9 The single-instance socket is used only when its folder is the user's own and not group- or world-writable
- [ ] #10 Room remote pairing stops taking salts for a meeting after repeated wrong ones across sessions, and never uses or accepts salt 0
<!-- AC:END -->
