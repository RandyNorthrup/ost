---
id: TASK-0542
title: >-
  Dependency roll-up: cargo major updates qrcode 0.15, sctp-proto 0.11, sdl2
  0.39 (Dependabot #207, #209, #212; #210 left out)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T22:24:00Z'
updated_date: '2026-12-04T22:27:00Z'
labels:
  - dependencies
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Codex doesn't review Dependabot's pull requests, so they can't pass the merge gate. Redo the cargo major updates on our own branch, fix any API breakage, and leave out what can't land, with the reason (foreign-types 0.5: openssl 0.10 implements foreign-types 0.3's traits).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 qrcode 0.15, sctp-proto 0.11 and sdl2 0.39 build, with third-party notices regenerated
- [ ] #2 The room QR code tests and the data channel code still pass; CI passes
- [ ] #3 foreign-types stays on 0.3 (openssl's), the reason is recorded, and Dependabot no longer proposes its major updates
<!-- AC:END -->
