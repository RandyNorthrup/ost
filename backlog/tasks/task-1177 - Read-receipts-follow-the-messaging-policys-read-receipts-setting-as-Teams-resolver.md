---
id: TASK-1177
title: >-
  Read receipts follow the messaging policy's read receipts setting, as Teams'
  resolver
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-25T23:49:00Z'
updated_date: '2026-12-27T06:43:00Z'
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
- [x] #1 OST reads the user's messaging policy read receipts setting, as Teams does, and keeps it with the other policies
- [x] #2 "None": no read horizons are asked and no Seen is shown in any chat; "Everyone": they are asked and shown in a chat that qualifies whatever the user's own preference; "UserPreference", or not known: as today
- [ ] #3 Settings' read receipts switch shows under each value as Teams 26334 shows it, measured with test accounts
- [x] #4 Tests on the stand-in server for each value, red-drilled
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built on task-1177-receipts-policy (bb1dfe5a4, cff5443e2); cloud run 1177 on cff5443e2, 2026-12-27: 1198 desktop and 4739 engine tests passed, both clippy runs clean.

AC #1: src/api/receipts_policy.rs keeps the messaging policy's readReceiptsEnabledType per account, from the policy read OST already makes (link previews, custom emoji): read_receipts_follow_the_messaging_policy (one policy read per case), a_receipts_policy_is_its_own_accounts, a_changed_receipts_policy_is_told_once.

AC #2: read_receipts_follow_the_messaging_policy (every value with the own switch on, off and unset; unknown, missing and a failed read), everyones_read_receipts_still_need_a_chat_that_qualifies (a bot, 21 members, alone, a channel), a_policy_that_comes_later_takes_a_kept_seen_back, a_policy_that_comes_during_the_read_drops_its_seen, and the desktop's the_open_chats_seen_follows_a_messaging_policy_that_comes_later and every_messaging_policy_read_lets_the_open_chat_follow_it. "None" also hides Read by (msgactions::readers asks nothing).

AC #3 open: the live look at Settings' switch under each value with a test account.

AC #4: nine drills on run 1177, each red at its predicted tests ("None" read as UserPreference; "Everyone" reading the own switch; the during-read and kept checks off; readers' early return off; a change never told; take_changed always false; with_lies without hiding; the settings reading the policy directly).

Not covered by a test: load_messages' second hide_seen_as_policy, and follow_receipts_policy's Qt part (show_readers' blanking).

Built so far (#1124): #1, #2 and #4 (the messaging policy's read receipts setting read and kept per account; None hides Seen and asks no read horizons, Everyone shows them in a chat that qualifies; nine red drills). Open: #3, the live look at Settings' read receipts switch under each value with a test account.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Read receipts follow the messaging policy as Teams' resolver does: "None" asks no read horizons and shows no Seen or Read by; "Everyone" asks and shows them in every chat that qualifies whatever the own switch says; "UserPreference" or an unknown policy leaves it to the own switch, as before. Open: #3, Settings' switch under each value, a live look.
<!-- SECTION:FINAL_SUMMARY:END -->
