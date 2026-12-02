---
id: TASK-0427
title: 'Compose: picking a bot in @ opens its command menu as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-01T20:44:00Z'
updated_date: '2026-12-02T03:13:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0422 (2026-12-01, Teams desktop 26304 on winpc, OST test channel). After picking "Forms for Microsoft Teams" in a channel's @, Teams opens the bot's command suggestions over the box ("Your question? Option1, Option2 / Example: What color do you like? Red, Green", "Help / Get quick answers and advanced tips"): getAtMentionResultsProvider with the bot id (In, the bot's commandLists for the scope, its Settings item when it has a configuration). OST inserts the mention and stops.

Built so far: the bot rows and their mention (TASK-0422).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Picking a bot in a channel's or chat's @ opens its commands as Teams lists them, checked side by side
- [x] #2 Picking a command puts its text after the mention as Teams does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 (930187 In/Zt, 270952 onSelect, 846901) and Teams web side by side: a picked bot's command list, filtering, and what picking a command inserts.
2. store_content: MentionBot carries the bot's commands for the scope; group chat bots (chat entitlements + definitions).
3. ComposeBox: bot pick leaves Teams' word joiner and opens the command menu; typing filters; picking inserts " title "; chat bots after people.
4. Harness --bot-commands-test; live side by side; unit tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams desktop 26304 bundles on linuxlt ~/teams-26304; Teams web as ost-test1 in my own headless Chrome on linuxlt, OST Test Team > OST test channel and OST group test, driven over CDP; winpc's Teams pop-out was in use by another agent, so I only read it and opened nothing there; nothing posted):
  - 270952 onSelect: picking a bot inserts its per-word mention with no space after it (Teams' readonly wrapper and word joiners) and keeps botIdSelected; the at-mention provider (930187 Tt) is then asked with the bot id and returns `In`: the bot's app (846901 installedApp, Team scope in a channel when enableBotsInputMenuInChannels, GroupChat in a chat), its first bot's commandLists for that scope, each command whose title starts with what is typed after the mention (case-insensitive), as `Zt` rows (title, description, no picture), then a Settings item when the bot has a configuration (left for TASK-0436).
  - Picking a command (onSelect / _getUnifiedBotCommandText) inserts `${title} ` with a space before while the bot is picked, at the caret, after whatever was typed (Teams leaves "He" there: "...Teams</readonly>He Help&nbsp;").
  - Teams web side by side: "@forms" + Enter opens "Your question? Option1, Option2 / Example: What color do you like? Red, Green" and "Help / Get quick answers and advanced tips", 300 wide, rows 53 apart (48 tall item), text 20 in, title 14, description 12 at 26, the popup at the caret. "He" leaves Help with "He" bold; "Your" and "Your " keep the first command; "Yourq" or a space right after the mention closes the menu for good. SurveyMonkey (not installed) opens help / ask / connect / disconnect, 379 wide. OST group test's Workflows has no group chat commands: nothing opens.
- Fix: store_content::MentionBot carries the bot's state and its commands for the scope (mention_bot_from_definition); mention_chat_bots (chat entitlements, installed or PreConsented per ECS enablePreconsentedBotAtMention, and batched definitions) for a group chat's @; events mentionBots takes `chat`. ComposeBox: group chat bots after the people (a Copilot first, 930187 `B`), the meeting facilitator's voice bot hidden (ECS enableMultiModalAiHideBot, multiModalAiBotId), a picked bot ends with Teams' word joiner (U+2060, not sent: teams_html_with_media drops it) and opens its commands (botMenu/botCommandRows) at the caret; typing filters, a non-match or closing ends it; picking inserts " title ". "Add agent" only for an @ alone in chats too (Teams' chat provider).
- Harness --bot-commands-test (testpc1 WSL, ost-test1/spatest, this branch): "@forms" + pick: the two commands, 300 wide; "He": Help; Help picked: "...Teams</a>\u2060He&nbsp;Help&nbsp;"; first command picked: "...Teams</a>\u2060&nbsp;Your question? Option1, Option2&nbsp;"; "Your", "Your ": the first command; "Yourq" and a space: closed; SurveyMonkey: its four commands; OST group test "@w": Workflows, picked: nothing opens. Same as Teams. Nothing was posted.
- Unit tests: mention_bots_are_the_teams_team_bots_in_entitlement_order_whatever_their_state, mention_chat_bots_are_the_chats_group_chat_bots_with_their_group_chat_commands, the_word_joiner_after_a_picked_bot_isnt_sent (testpc1).
- Differences left: Teams puts a regular space before a picked command (OST a no-break space, as its other picks: a leading HTML space is dropped); Teams' menu stays if the mention itself is deleted; the bot Settings item (TASK-0436). Not verified live: a chat bot with group chat commands (the tenant has none).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Picking a bot in a channel's or group chat's @ now opens its command menu, as Teams desktop 26304 does.

**Research** (Teams' 26304 bundles; Teams web as ost-test1 side by side, nothing posted): the menu is the bot's commandLists for the scope (Team / GroupChat), filtered by what is typed after the mention (prefix, case-insensitive) and gone for good once nothing matches; picking a command inserts " title " at the caret. Teams leaves no space after the bot mention (its word joiners).

**Changes**
- `store_content`: `MentionBot` carries the state and the commands for the scope; `mention_chat_bots` lists a group chat's bots (chat entitlements + definitions).
- `ComposeBox`: group chat bots after the people (Copilot first); the facilitator bot hidden; a picked bot ends with a word joiner (not sent) and opens `botMenu` at the caret; typing filters; picking inserts the title. "Add agent" only for an @ alone in chats too.
- `teams_html_with_media` drops the word joiner. Harness `--bot-commands-test`.

**Checked** side by side (OST as ost-test1 on testpc1): Forms' two commands, "He" -> Help, the inserted text, "Yourq"/space closing, SurveyMonkey's four commands, OST group test's Workflows (no commands). Unit tests pass.

**Follow-up**: TASK-0436 (the Settings item for configurable bots).
<!-- SECTION:FINAL_SUMMARY:END -->
