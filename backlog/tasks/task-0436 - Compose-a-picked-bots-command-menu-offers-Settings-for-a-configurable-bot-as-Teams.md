---
id: TASK-0436
title: >-
  Compose: a picked bot's command menu offers Settings for a configurable bot as
  Teams
status: To Do
assignee: []
created_date: '2026-12-02T01:59:00Z'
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
- [ ] #1 A picked bot with a configuration lists Teams' Settings item after its commands, as Teams does
- [ ] #2 Picking Settings opens the bot's configuration as Teams does
<!-- AC:END -->
