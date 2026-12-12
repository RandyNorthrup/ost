---
id: TASK-0673
title: >-
  App details dialog as Teams: 900 x 720, screenshots carousel, AI stat tile,
  agent badge
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-11T23:55:00Z'
updated_date: '2026-12-12T03:35:00Z'
labels:
  - parity
  - desktop
  - store
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams (Store > an app that isn't added, e.g. Jira): the dialog is 900 x 720 (radius 8, shadow 0 0 8 / 0 32 64), the header 'Jira' with the agent badge, publisher, Add (96 x 32) and Share; five stat tiles 100 wide (ratings, installs, 'Includes an agent and uses AI', Works in, Free); then the screenshots carousel (692 x 380 slides, Previous/Next 32 px, dots), then the description; the footer 'By using Jira, you agree to ...'.
OST: a smaller dialog (about 828 x 560) with four stat tiles, no carousel and no agent badge.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The app details dialog has Teams' size, header (agent badge), stat tiles (including 'Includes an agent and uses AI' when the app has one) and screenshots carousel with Previous/Next and dots
- [ ] #2 Keyboard and screen-reader names match Teams (carousel buttons 'Previous', 'Next', 'Carousel navigation button N')
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26304 over CDP: the dialog's size rules, the header badge, the stats builder (571721 t6) and the carousel (Fluent Carousel) for Jira; the agent rule from module 805808 R.
2. Rust: AppDetails gains screenshots (screenshotUrls, https) and agent (copilotPlugins or copilotExtensions); tests.
3. QML: 900 x 720 (95% caps), tile at 24, badge, agent tile, tiles sharing 806, AppScreenshots carousel, short description under it.
4. Spec; qmllint; live check side by side in Light, Dark and High contrast.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 (testpc1 2026-12-12, CDP on Jira's details): DialogBody 900 x 720 (max 95vw / 95vh); tile 64 at (56, 24), name at (142, 28); agent badge: 571721 tK shows it when !enableAgentDetailsStatsV2 && (805808 R: metaCapabilities.copilotPlugins || copilotExtensions, or enableRebrandBotsAsAgents && bots) - Azure Boards (bots only) has none, so the rebrand flag is off; stats t6: rating, installs, M365 certified (securityComplianceInfo.status m365certified), agent, platform, pricing; the tiles are buttons scrolling to reviews / capabilities / details.
- Carousel: Fluent circular Carousel of screenshotUrls (692 x 380 slides, picture 676 radius 8, Previous at -8 and Next 16 in, round 32 px buttons with shadow 4; dots 24 px tabs with an 8 px 60% dot, the current a 16 x 8 pill).
- Not done here: the Microsoft 365 certified tile (no such app in the test views) and a video slide (videoUrl).
<!-- SECTION:NOTES:END -->
