---
id: TASK-1177
title: >-
  Read receipts follow the messaging policy's read receipts setting, as Teams'
  resolver
status: To Do
assignee:
  - '@shell-agent'
created_date: '2026-12-25T23:49:00Z'
labels:
  - chat
  - read-receipts
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's members' read horizons resolver (worker resolver `oG` in precompiled-web-worker-inner~2-12f6454d545acbe4.worker.js) reads the core setting `receiptsEnabledType`, which comes from the user's messaging policy `messagingPolicy.readReceiptsEnabledType` (default "UserPreference"; the settings map in async-entry-272c02b0234e0841.js and precompiled-web-worker-inner~1):
- "None": it returns false before anything else, so no read horizons are read and no Seen is shown in any chat;
- "Everyone": once the chat itself qualifies (2 to `maxRosterSizeInGroupChatChatServiceLimit` members, not a 1:1 with a bot), they are read whatever the user's own `readReceiptsEnabled` preference;
- "UserPreference": the preference decides, unset counting as on (with `enableSetDefaultReadReceiptUserPreference` Teams also saves "true" when it is unset).

OST doesn't read the policy, so it treats every user as "UserPreference". The policy comes with the user's effective policies (middle tier `beta/users/effectivePolicies`, namespace `teamsMessagingPolicy`; docs/spec/custom-emoji.md).

The resolver's first condition is the tenant's switch `enableReadReceipts` (core setting, live true); OST takes it as on, and nothing more is planned for it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST reads the user's messaging policy read receipts setting, as Teams does, and keeps it with the other policies
- [ ] #2 "None": no read horizons are asked and no Seen is shown in any chat; "Everyone": they are asked and shown in a chat that qualifies whatever the user's own preference; "UserPreference", or not known: as today
- [ ] #3 Settings' read receipts switch shows under each value as Teams 26334 shows it, measured with test accounts
- [ ] #4 Tests on the stand-in server for each value, red-drilled
<!-- AC:END -->
