---
id: TASK-0465
title: >-
  Security docs: STRIDE threat model, data flows, hardening guide; SECURITY.md
  and PRIVACY.md match the code
status: In Progress
assignee:
  - '@claude-q24'
created_date: '2026-12-03T02:20:00Z'
updated_date: '2026-12-03T02:20:00Z'
labels:
  - security
  - docs
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST needs enterprise-grade security documentation built from the actual code: a STRIDE threat model per trust boundary (Microsoft services, other Teams users, embedded web apps/NAA, meeting participants, local IPC, local files, Flatpak vs native, supply chain), a personal-data flow inventory, and a deployment hardening guide for organizations. SECURITY.md and PRIVACY.md must agree with the code. Docs only (Q24 of the review fixes); real bugs found are reported, not fixed here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 docs/security/threat-model.md covers every listed trust boundary with assets, STRIDE threats, mitigations cited by file:line and honest residual risks, marking items under an open fix task as being fixed
- [ ] #2 docs/security/data-flows.md lists the personal data OST stores (where, permissions, retention) and sends (to whom), checked against the code
- [ ] #3 docs/security/hardening.md gives organizations recommended settings by their real names: package choice, log level, extended diagnostics, Better Together and room remote, web apps, Copilot, auto-update
- [ ] #4 SECURITY.md lists 0.4.2 as supported, the reporting process and attestation verification, and links the new docs
- [ ] #5 PRIVACY.md statements the code contradicts are corrected and each contradiction is listed in the task notes
<!-- AC:END -->
