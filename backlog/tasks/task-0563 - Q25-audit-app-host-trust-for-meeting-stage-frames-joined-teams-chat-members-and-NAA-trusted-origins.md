---
id: TASK-0563
title: >-
  Q25 audit: app host trust for meeting stage frames, joined teams, chat members
  and NAA trusted origins
status: Done
assignee:
  - '@claude-q25'
created_date: '2026-12-05T22:46:00Z'
updated_date: '2026-12-05T23:43:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Hardening from the Q25 pre-0.5.0 security re-audit: pages framed in the meeting stage under Microsoft's Whiteboard and Excel app ids, and what a framed page gets from the app host.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The meeting stage frames a shared whiteboard, annotation or Excel Live page only from those services' own hosts; any other address isn't framed
- [x] #2 joinedTeams and getChatMembers answer only a page on the app's own valid domains (or a Microsoft-owned launch's)
- [x] #3 manageNAATrustedOrigins is honoured only for apps Teams offers deeply nested NAA to, and only from a trusted origin; requestedTrust counts only then
- [x] #4 Tests cover each rule and fail without the change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Host allowlist for stage frames (Rust, used by the board URL builder and ContentStage).
2. joinedTeams/chatMembers: OST checks the asking origin.
3. manageNAATrustedOrigins only for deepNaa apps from their own page; requestedTrust only for deep_naa Microsoft apps.
4. Rust and JS tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Q25 audit finding #1 (Antigravity security pass on 42cf9547, verified by hand; the reviewer said critical, confirmed as medium):
- ContentStage.qml framed a content-sharing session's address (whiteboard/annotation state url, Excel Live content url) in a WebApp running as Microsoft's Whiteboard or Excel app. The only check was https (app_host.rs shared_board_frame_url; none at all for extensible_app). The framed page became the app's first origin.
- The app host then answered that page as the app's. joinedTeams checked only the app (Microsoft-owned), not the asking origin; getChatMembers checked nothing. manageNAATrustedOrigins was honoured for the top frame whatever deepNaa said, and the backend counted requestedTrust for every Microsoft-owned app.
- Not verified: whether Microsoft's service relays an arbitrary address from a participant. Token minting through NAA still needs consent to the asking origin's Entra app.

Changes:
- app_host.rs stage_frame_allowed(kind, url): https, default port, no user info; Whiteboard's hosts for whiteboard/annotation, *.officeapps.live.com for Excel Live. shared_board_frame_url and board_url_to_save use it. ContentStage.qml checks Excel Live's address and the board addresses it posts to a loaded frame (backend.contentStageFrameAllowed).
- page_may_read_account (= the app's SSO origin rule): backend joinedTeams and chatMembers answer only the app's own pages. app_host.js passes the asking origin, sites and launch domains.
- naa_added_origin_trusted: requestedTrust counts only for Microsoft-owned apps with deeply nested NAA (deep_naa). app_host.js refuses manageNAATrustedOrigins unless deepNaa is on and the caller is the app's own page.

Tests: app_host.rs the_stage_frames_only_the_services_own_pages, only_the_apps_own_pages_read_the_account, added_naa_origins_count_only_for_deeply_nested_microsoft_apps; desktop/tests/app_host.test.mjs "joinedTeams and getChatMembers name the asking page" and "only an app with deeply nested NAA manages trusted origins" (fails on the old app_host.js).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The app host trusts only Microsoft's own pages for the meeting stage, and answers account data only to an app's own pages.

- The stage frames a shared whiteboard, annotation or Excel Live page only from that service's own hosts (api::app_host::stage_frame_allowed: https, default port, no user info; Whiteboard's hosts, *.officeapps.live.com). shared_board_frame_url, board_url_to_save, ContentStage.qml's Excel Live branch and the board addresses it posts to a loaded frame use it.
- joinedTeams and getChatMembers check the asking origin (page_may_read_account, the app's SSO origin rule); app_host.js passes origin, sites and launch domains.
- manageNAATrustedOrigins only when deepNaa is on and from the app's own page; the backend counts requestedTrust only for Microsoft apps with deeply nested NAA (naa_added_origin_trusted).
- qmllint baseline: ContentStage.qml's two new backend calls.

Tests: three app_host.rs unit tests; two app_host.test.mjs tests (one fails on the old app_host.js). Not live-checked in a meeting.
<!-- SECTION:FINAL_SUMMARY:END -->
