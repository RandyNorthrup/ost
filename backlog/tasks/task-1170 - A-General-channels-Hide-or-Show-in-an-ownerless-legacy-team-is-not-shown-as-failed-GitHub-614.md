---
id: TASK-1170
title: >-
  A General channel's Hide or Show in an ownerless legacy team is not shown as
  failed (GitHub #614)
status: To Do
assignee: []
created_date: '2026-12-25T20:06:00Z'
labels:
  - channels
  - teams
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reported by pbjorklund in GitHub #614 (2026-12-15): Hide on General in an ownerless legacy team worked, yet OST showed a failure toast. OST saved the channel's visibility (isGeneralChannelFavorite), then the chat service refused the interest write (HTTP 400, StoreInvalidInput 201, 'resource group has no owner'). Teams' showChannel resolver (worker module 298743) writes only isGeneralChannelFavorite and the interest for General; OST also wrote the plain favorite.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A General channel's Hide or Show writes only isGeneralChannelFavorite and the interest, as Teams' resolver; other channels as today
- [ ] #2 When only the interest write is refused for an ownerless group (StoreInvalidInput, no owner), the hide or show stands, nothing says it failed, and the refusal is logged; any other refusal, and a refused visibility write, is still an error
- [ ] #3 Mock-service tests for both, each red-drilled
- [ ] #4 A changelog fragment credits pbjorklund's report in #614
<!-- AC:END -->
