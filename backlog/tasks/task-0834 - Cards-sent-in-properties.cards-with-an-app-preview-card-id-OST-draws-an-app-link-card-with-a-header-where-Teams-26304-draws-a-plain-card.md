---
id: TASK-0834
title: >-
  Cards sent in properties.cards with an app-preview-card id: OST draws an app
  link card with a header where Teams 26304 draws a plain card
status: To Do
assignee: []
created_date: '2026-12-15T13:51:00Z'
labels:
  - parity
  - desktop
  - cards
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live, 2026-12-15 13:34 UTC (testpc2, Teams desktop 26304.1215.5447.8183, OST main + the TASK-0813 PR): test3 sent a synthetic Adaptive Card and an Office 365 connector card through OST's app-card send path (setNextAppCard), which gives each card an app-preview-card-ps<uuid> cardClientId and an appName (OST card test). Teams desktop drew both as plain cards: the Adaptive Card 448 wide in its own frame, the connector card in its own frame, with no app header. OST (api::link_unfurl::is_link_card) drew both as app link cards (AppLinkCard): an app header (OST card test), 418.67 wide. Teams' rule for when a card is an app link card (an unfurled link, a matching link in the message, the app id) needs reading from its bundles before OST changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' rule for drawing a properties.cards card as an app link card rather than a plain card is read from its bundles and written in docs/spec
- [ ] #2 OST draws such cards as Teams does: a plain card where Teams draws one, an app link card where it draws that
- [ ] #3 Compared side by side with Teams desktop on testpc2
<!-- AC:END -->
