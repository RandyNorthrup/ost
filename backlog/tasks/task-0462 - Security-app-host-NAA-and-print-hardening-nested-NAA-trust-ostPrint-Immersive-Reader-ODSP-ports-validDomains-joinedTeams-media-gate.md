---
id: TASK-0462
title: >-
  Security: app host, NAA and print hardening (nested NAA trust, ostPrint,
  Immersive Reader/ODSP ports, validDomains, joinedTeams, media gate)
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-03T02:14:00Z'
updated_date: '2026-12-03T03:35:00Z'
labels:
  - security
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review batch 6 (security-verified.md): H-01, H-06, H-08, M-02.2/.3 and the L-03 media gate. Harden the app host: nested-frame NAA token requests need a trusted origin; ostPrint only from the app's origin with its base bound to the sender, rate-limited, off-the-record printer view with navigation blocked, PDF offered not auto-opened; Immersive Reader and ODSP Copilot message ports origin-checked; odsp_token_resource scoped to the tenant; knowledge-agent runs capped; startTask/saveTab URLs checked against validDomains; joinedTeams only for full-trust apps; media gate decision baked per view.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Nested-frame NAA Token requests from an untrusted origin are refused; deepNaa defaults to false
- [x] #2 ostPrint is accepted only from the app's origin, its base is the sender's origin, it is rate-limited, the printer view is off-the-record with navigation blocked, and the PDF is offered instead of opened
- [x] #3 Immersive Reader posts to an explicit target origin, checks e.origin and allows only https subframes
- [x] #4 ODSP Copilot pane locks its port after the first initialize, checks the origin and anchors the main-frame filter to mySite
- [x] #5 odsp_token_resource accepts only the tenant's SharePoint/mySite hosts and the by-type map; odsp_ka_run is capped by a small semaphore
- [x] #6 startTask dialog URLs and saveTab contentUrl must be in the app's validDomains
- [x] #7 joinedTeams is answered only for full-trust apps and teams.fullTrust is advertised only to them
- [x] #8 The media gate reads a per-view constant baked into its script instead of a page-writable global
- [ ] #9 Tests cover each behaviour change; a normal app (Forms or Polls) still works live
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. H-01: read `nested` in the backend NAA handler; broker refuses tokens when may_mint is false (nested and untrusted, except Microsoft hosts in Microsoft apps, as Teams measured for Office add-ins); deepNaa defaults false.
2. H-06: ostPrint only from the app's origin or valid domains, base bound to the sender, rate-limited; printer view on its own off-the-record profile with navigation blocked; PDF offered by a bar instead of opened.
3. H-08: Immersive Reader target origin, origin check and https-only subframes; ODSP pane port lock, origin check, host page anchored to mySite; odsp_token_resource limited to tenant SharePoint hosts and the by-type map; semaphore of 2 on odsp_ka_run.
4. M-02.2/.3: validDomains check for startTask URLs and saved tab content URLs (JS and backend); joinedTeams and teams.fullTrust for full-trust apps only.
5. L-03: media gate opened by a per-run key baked into the gate and the view's own script.
6. Tests: JS (app_host, media_gate), Rust unit tests; live check on testpc2 (test3): Notes (deep NAA), Planner, Shifts.
<!-- SECTION:PLAN:END -->
