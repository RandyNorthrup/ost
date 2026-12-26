---
id: TASK-1170
title: >-
  A General channel's Hide or Show in an ownerless legacy team is not shown as
  failed (GitHub #614)
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-25T20:06:00Z'
updated_date: '2026-12-26T00:10:00Z'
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
- [x] #1 A General channel's Hide or Show writes only isGeneralChannelFavorite and the interest, as Teams' resolver; other channels as today
- [x] #2 When only the interest write is refused for an ownerless group (StoreInvalidInput, no owner), the hide or show stands, nothing says it failed, and the refusal is logged; any other refusal, and a refused visibility write, is still an error
- [x] #3 Mock-service tests for both, each red-drilled
- [x] #4 A changelog fragment credits pbjorklund's report in #614
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
On main: #1000 landed as ec932f26f (rebased; its PR head was 45862a6c0), with changelog.d/TASK-1170.fixed.md.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
GitHub PR #1000 (45862a6c0), part of #614.

- #1: Hide and Show on General write only isGeneralChannelFavorite and the interest, as Teams' showChannel resolver; other channels still write the interest, then favorite.
- #2: the interest write refused for an ownerless group (HTTP 400, StoreInvalidInput 201, no owner) on General is logged at info and the hide or show stands; any other refusal, the same refusal on another channel, and a refused visibility write are still errors. The topic thread's tolerance of a refused "not interested" is kept, in its own function.
- #3: mock-service tests in src/api/channels_net_tests.rs: hiding_general_in_an_ownerless_legacy_team_succeeds, hiding_and_showing_a_channel_write_favorite_and_interest. 83 of 83 api::channels tests pass on GitHub at 45862a6c0. Drills, each RED only at its own test: D1 (General writes the plain favorite again) at line 239, D2 (the refusal an error again) at line 277, D3 (the refusal accepted for any channel) at line 284.
- #4: changelog.d/TASK-1170.fixed.md credits pbjorklund's report in #614.

Not tried live: none of the test accounts has a legacy team, let alone one without an owner; the refusal's text is the one in the #614 report.
<!-- SECTION:FINAL_SUMMARY:END -->
