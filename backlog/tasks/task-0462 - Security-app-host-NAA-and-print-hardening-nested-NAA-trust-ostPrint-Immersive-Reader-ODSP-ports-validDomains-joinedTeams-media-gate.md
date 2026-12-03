---
id: TASK-0462
title: >-
  Security: app host, NAA and print hardening (nested NAA trust, ostPrint,
  Immersive Reader/ODSP ports, validDomains, joinedTeams, media gate)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T02:14:00Z'
updated_date: '2026-12-03T07:41:00Z'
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
- [x] #9 Tests cover each behaviour change; a normal app (Forms or Polls) still works live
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- All items reproduced on main at 6a611f67 (none already fixed).
- H-01: Teams was measured minting NAA tokens for untrusted nested frames (Office add-ins at *.resources.office.net in the Notes tab, docs/spec/app-host.md), so the gate (`api::app_host::nested_naa_tokens_allowed`) also lets a Microsoft-owned app's nested frames on Microsoft service hosts mint; any other untrusted nested frame gets API_CONTRACT_VIOLATION "The origin is not trusted.".
- M-02.3: Shifts (42f6c1da) is Microsoft-owned but not flagged isFullTrust and calls getUserJoinedTeams as it starts; with full-trust-only it showed "There was an error getting your teams" (live, testpc2). joinedTeams and teams.fullTrust are now for full-trust or Microsoft-owned apps (`joined_teams_allowed`); third-party apps get none.
- L-03: the profile-wide gate runs before a view's scripts (Qt runs profile scripts first), so instead of a per-view copy of the gate, the gate carries a per-run random key (backend media_gate_script) and the view's own script (media_allow_script) opens it with that key; the decision lives in the gate's closure.
- saveTab: the backend check fills missing {teamSiteDomain}/{mySiteDomain} from the tenant's SharePoint hosts and allows only {teamSitePath}/{mySitePath} right after the host.
- Not changed: tab_add::add_app_tab (a new tab from a configuration page) doesn't check validDomains either; it is user-driven and outside M-02.2c.
- Risk: the off-the-record printer loses images or frames that need the apps' sign-in cookies.
- Tests: node --test desktop/tests/*.test.mjs (77 pass, new cases red-checked against the old JS); cargo test --lib broker:: app_host:: tab_add:: (39 pass), cargo test -p ost-desktop ka_plan_slot media_gate_key (2 pass), workspace clippy clean (testpc1).
- Live (testpc2/testpc1 WSLg, OST Test 3, test-harness build of this branch): Notes tab in OST layout test (OneNote, deep NAA) framed, initialize, appLoaded, success, notebook open for editing, reload/expand/pop-out ok; Planner (My tasks) and Shifts (Welcome to Shifts) from the app bar load as before.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hardened OST's app host against the review's batch 6 findings (H-01, H-06, H-08, M-02.2/.3, L-03 media gate).

Changes:
- NAA: frames nested in an app get tokens only from a trusted origin (or Microsoft service hosts in Microsoft apps, as Teams does for Office add-ins); deepNaa defaults off.
- Print: ostPrint only from the app's own pages, 3 s apart, with the sender's origin as base; the printer view has its own off-the-record profile and can't navigate; the PDF is offered ("Saved … to Downloads", Open) instead of opened.
- Immersive Reader: explicit target origin, origin check, https-only subframes. ODSP Copilot pane: origin check, port bound once, host page anchored to mySite; odsp_token_resource limited to the tenant's SharePoint hosts and the by-type services; at most 2 knowledge-agent plans at once.
- validDomains checks for startTask dialog URLs and saved tab addresses (JS and backend); joinedTeams/teams.fullTrust for full-trust or Microsoft-owned apps only.
- Media gate: opened by a per-run key baked into OST's scripts, not a page-writable global.

Tests: node --test desktop/tests (77), Rust unit tests for broker, app_host, tab_add, plan slots and the gate key; clippy clean; live on WSLg (OST Test 3): Notes (deep NAA), Planner, Shifts.
<!-- SECTION:FINAL_SUMMARY:END -->
