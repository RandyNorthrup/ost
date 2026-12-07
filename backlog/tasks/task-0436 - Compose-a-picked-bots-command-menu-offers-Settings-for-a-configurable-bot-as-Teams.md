---
id: TASK-0436
title: >-
  Compose: a picked bot's command menu offers Settings for a configurable bot as
  Teams
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T01:59:00Z'
updated_date: '2026-12-07T04:46:00Z'
labels:
  - channels
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0427 (Teams 26304, 930187 `In`/`En`). After a bot is picked in a channel's or group chat's @, Teams adds a "Settings" item (extensibility bot_configuration_settings_option_title/description) after the bot's commands when ECS enableBotConfiguration is on, the bot has a `configuration` and the app supports it in that scope (627711 r8); picking it opens the bot's configuration (launchBotConfig, ReConfig). No bot in the test tenant has a configuration, so TASK-0427 left it out.

Built so far: the command menu itself (TASK-0427: ComposeBox botMenu/botCommandRows, store_content::MentionBot.commands).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A picked bot with a configuration lists Teams' Settings item after its commands, as Teams does
- [x] #2 Picking Settings opens the bot's configuration as Teams does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 930187 In/Zt/En, 627711 r8/launchBotConfig, 564701 BotConfig task module, bots-platform resolvers botConfig/submitBotConfig.
2. store_content: MentionBot.configuration (configuration.team / groupChat unless fetchTask is null).
3. compose_apps: config/fetch and config/submit invokes.
4. ComposeBox: Settings row (bot_menu.mjs) after the commands for any query; picking it opens the configuration (Conversation: fetch or the page, submit back).
5. Tests: node bot_menu tests, Rust tests; live with the harness and a synthetic configurable bot (no tenant bot has a configuration).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams 26304 bundles on linuxlt ~/teams-26304):
  - 930187 `In` (bot input menu): after the commands that start with the typed text, `P && se?.configuration && te && (0,Ct.r8)(ce,te)` pushes `H.sO` (`En`/`Zt`): itemtype botinputmenu, key "Settings", header/content = extensibility bot_configuration_settings_option_title ("Settings", k4noj3qpk), displayText = bot_configuration_settings_option_description ("Reconfigure bot settings", k6lhex6n4), onSelected = launchBotConfig(teamId in a channel or the chat id, scope, app, ReConfig). P is ECS extensibility enableBotConfiguration (config-prod default true). The Settings item is pushed whatever the query (only the commands are filtered).
  - Scope: a channel is Team (only with enableBotsInputMenuInChannels), a group chat GroupChat, a 1:1 with the bot Personal (r8 returns null: no Settings).
  - 627711 `r8`: bots[0].configuration.team (Team) or .groupChat (GroupChat), unless that one's fetchTask is null. launchBotConfig (`W`/`j`/`H`) launches a task module with entryPoint BotConfig: {appName, appIcon, appId, botInvokeParams {threadId, botMri 28:{bot}, appId}, fetchTask, taskInfo (the configuration's), …}.
  - 564701 BotConfig task module (`pr`/`cr`/`Bn`/`un`): fetchTask → the botConfig resolver; else the configuration's taskInfo page; the page's submit → submitBotConfig; the answer (`Po`/`vn`): continue → that page, message → shown, auth/config → Teams' auth flow.
  - r_data-resolvers-bots-platform: botConfig = executeBotInvoke "config/fetch" with {context: {theme}}; submitBotConfig = "config/submit" with {data, context}.
  - The unified at-mentions menu (591360, ECS enableUnifiedAtMentionsCDLQuery, off by default) marks the item TRIGGER_BROWSER_HANDLER: picking it runs onSelected and puts nothing in the box; OST does that.
- Implemented: store_content::bot_configuration and MentionBot.configuration; compose_apps configFetch/configSubmit (config/fetch, config/submit); desktop/qml/bot_menu.mjs (rows, opens, launch, answer) used by ComposeBox (Settings row, a configurable bot with no commands opens its menu too) and Conversation.openBotSettings (task module from the bot's answer or the configuration's page; submit back; message as a toast); reply boxes in posts via MessageHost.
- No bot in the test tenant has a configuration (BOTS log in --bot-commands-test shows the flag per bot), and the rules allow only our own bot or the team's installed bots, so Teams' Settings item can't be shown side by side live. --bot-commands-test adds a synthetic configurable bot (no fetchTask, no page: never asked) to check the row and the pick path in OST.

- Live (linuxlt, ost-test1, harness --bot-commands-test with this branch's build): BOTS lists every team bot with configuration false; the synthetic configurable bot's menu: help / Tips, then Settings / Reconfigure bot settings; after typing zz only Settings stays; picking it logged BOTCONFIG open (none: the synthetic configuration has no fetch and no page) and the box kept the bot mention and zz, nothing inserted.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A picked bot's command menu ends with Teams' Settings for a bot with a configuration, and picking it opens the bot's configuration, as Teams 26304's code does. Done with an accepted limit: no bot we may use has a configuration, so neither step could be compared live with Teams.

**Research** (Teams 26304 bundles): 930187 `In` pushes Settings (extensibility "Settings" / "Reconfigure bot settings") after the commands, whatever is typed, when ECS enableBotConfiguration is on (Teams' default) and 627711 `r8` finds the bot's configuration for the scope (configuration.team in a channel, .groupChat in a group chat, unless its fetchTask is null; never in a 1:1 with the bot). Picking it runs launchBotConfig: a task module from `config/fetch` (`{context: {theme}}`) when fetchTask, else the configuration's page; the page's submit goes back as `config/submit` (`{data, context}`); a continue answer opens the next page, a message is shown. The unified menu marks the item TRIGGER_BROWSER_HANDLER: nothing goes in the box.

**Changes**
- `store_content::bot_configuration`, `MentionBot.configuration`.
- `compose_apps`: `configFetch` / `configSubmit` invokes (`config/fetch`, `config/submit`).
- `desktop/qml/bot_menu.mjs` (rows, opens, launch, answer) used by ComposeBox (the Settings row; a configurable bot with no commands opens its menu too) and Conversation (`openBotSettings`: the bot's answer or the page in Teams' task module, submit back, message as a toast); posts' reply boxes go through MessageHost.

**Checked**: `--bot-commands-test` as ost-test1 in OST Test Team: no team bot has a configuration (Outgoing Webhook, Forms and the not-installed store bots all false); a synthetic configurable bot added in the harness lists help then Settings / Reconfigure bot settings, keeps Settings after "zz", and picking it puts nothing in the box and opens its configuration path (BOTCONFIG open).

**Tests**: `desktop/tests/bot_menu.test.mjs` (5), store_content `a_bots_configuration_is_offered_per_scope_as_teams_reads_it`, compose_apps `a_bots_settings_ask_as_teams`.

**Accepted limit**: Teams' own Settings item and a real `config/fetch` round trip weren't seen live: the test tenant has no bot with a configuration, and the rules allow only our own bot (there is none) or the team's installed bots (none configurable).
<!-- SECTION:FINAL_SUMMARY:END -->
