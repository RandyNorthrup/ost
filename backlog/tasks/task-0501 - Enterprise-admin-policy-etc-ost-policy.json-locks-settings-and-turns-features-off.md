---
id: TASK-0501
title: >-
  Enterprise admin policy: /etc/ost/policy.json locks settings and turns
  features off
status: In Progress
assignee:
  - '@claude-q27'
created_date: '2026-12-03T12:38:00Z'
updated_date: '2026-12-03T12:38:00Z'
labels:
  - security
  - enterprise
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST has no admin policy (docs/security/hardening.md, #166): every setting is per user and some features (update check, Better Together, room proximity) have no off switch. Add a system-wide, read-only policy file that admins control, which locks settings (shown as "Managed by your organization" with a lock, as Teams shows policy-managed settings) and turns features off so they make no network calls and run no background tasks. Also research recording-consent prompt parity with Teams and whether a participant can hide themselves from the roster through their own metadata (src/calling/roster.rs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Policy is read from /etc/ost/policy.json (native) and from the same path exposed read-only to the Flatpak; versioned JSON schema; unknown keys are ignored with a warning; a malformed file fails closed to 'no policy' with a warning
- [ ] #2 Policy covers: update check, Better Together/phone pairing, room remote and Teams Rooms proximity, web apps allow/deny by app id, Copilot/AI, optional connected experiences, log level ceiling and Extended diagnostics, link handling, download folder, feedback/diagnostic data submission, auto-start, allowed account types and tenant IDs
- [ ] #3 Policy wins over user settings at read time, and update_settings rejects writes to a locked key
- [ ] #4 Settings shows a locked setting with a lock icon and 'Managed by your organization', control disabled
- [ ] #5 A feature turned off by policy makes no network call and runs no background task (update check, Better Together, room proximity)
- [ ] #6 A sign-in of a disallowed account type or tenant is refused and its tokens dropped
- [ ] #7 ost-desktop --print-policy prints the effective policy for admins
- [ ] #8 hardening.md documents the policy with the schema and an example policy.json
- [ ] #9 Research notes: recording-consent prompt parity, and roster self-hiding via metadata (fixed if Teams doesn't allow it)
- [ ] #10 Tests: parsing, precedence, write rejection, disabled feature makes no network call, tenant restriction; live check on linuxlt with a test policy file
<!-- AC:END -->
