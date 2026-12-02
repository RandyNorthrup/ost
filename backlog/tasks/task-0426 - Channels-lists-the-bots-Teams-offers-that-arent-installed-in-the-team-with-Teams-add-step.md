---
id: TASK-0426
title: >-
  Channels: @ lists the bots Teams offers that aren't installed in the team,
  with Teams' add step
status: In Progress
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
Found in TASK-0422 (2026-12-01, Teams desktop 26304 on winpc, OST Test Team > OST test channel). Teams' channel @ also lists team-scope bots from the team's entitlements that are NotInstalled or PreConsented, in the entitlements' order: "@s" lists SurveyMonkey, ScrumGenius, Site24x7 and Smartsheet, "@t" lists Talla after Forms (930187 Gt/Ht: a PreConsented app only when you may install apps). What Teams does when such a bot is picked and the post is sent (its add-app step, selectedAppInstallationState in 262200) needs research first; never add a third-party bot to the team just to look.

Built so far: installed bots (TASK-0422, store_content::mention_bots, ComposeBox.botRows).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A channel's @ lists the not-installed and pre-consented team bots Teams lists, in Teams' order, checked side by side
- [ ] #2 Picking one and posting does what Teams does (its add step), researched without adding a third-party bot
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 Gt/Ht/Co (930187) for which team bots @ lists, and the send path (571553 Gt/Zn, selectedAppInstallationState) for what happens on post.
2. store_content::mention_bots: every team-scope bot in the entitlements whatever its state, with its state; ComposeBox keeps PreConsented only when you may install apps (team role/settings).
3. Live side by side "@a".."@z" with Teams web as ost-test1; never send a post that mentions a not-installed bot.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (Teams desktop 26304 bundles on linuxlt ~/teams-26304; Teams web as ost-test1 in a headless Chrome on linuxlt, OST Test Team > OST test channel, driven over CDP; nothing posted):
  - Listing: getChannelMentionResults takes the team's apps from installedAppsV2 (scope Team, entry point BotMentions) and `Gt` keeps every app whose first bot has the Team scope and isn't notification-only, in the entitlements' order. There is no state filter except `Co`/`Ht`: with install scope Team a PreConsented app needs userAllowedToInstallApps (owner, or a member when teamSettings.installAndUninstallApps, or a guest when teamGuestSettings.installAndUninstallApps; 591360 `j`) and, when the channel supports channel apps (areAppsAllowed and not a standard non-NGC channel), also userAllowedToEnableDisableApps. So NotInstalled apps are listed for everyone.
  - Picking one: the same per-word bot mention with the app id as an installed bot (270952 onSelect), and the bot's command menu (TASK-0427). Network capture while typing "@surv" and picking SurveyMonkey: only profilesearch and tagCards; the apps and the command list come from Teams' cached entitlements, nothing is installed.
  - Posting (571553 `Gt`/`Zn`, useSaveAutoCompleteItem in 262200 storing selectedAppId/selectedAppStatus/selectedAppInstallationState in the draft): the consent/enable dialog (InContextStoreBotMention, context "install" for PreConsented/RequireConsent, else "enable") opens only when ECS enableAppSupportForLWGChannels and the channel is shared or private with the app not Enabled, or when enableAppsSlashCommandForCompose and the app is RequireConsent. Both flags default off (config-prod), and a standard channel never takes that path: Teams sends the post as it is, with the bot mention (mentionType bot, appId), and no client-side install call (computed.appIdsToInstall stays empty; it is only filled by link-preview cards). Whatever happens to a not-installed or pre-consented bot after that happens in the service.
- Fix: store_content::mention_bots_from_aggregated keeps every team-scope bot in the team's entitlements whatever its state (with the state), including the Outgoing Webhook app Teams lists ("@o", "@w"; TASK-0422 had left it out); ComposeBox.botRows drops a PreConsented one unless you may install apps in the team (owner, member with members may add apps, guest with guests may) and Teams' hidden meeting facilitator bot (ECS enableMultiModalAiHideBot / multiModalAiBotId, 641734 GK). Picking one inserts the same bot mention with the app id and opens its commands (TASK-0427); posting sends the post as Teams does, with no add step of its own in a standard channel.
- Side by side, "@a" to "@z" (Teams web as ost-test1 vs OST harness --bot-commands-test as ost-test1 on testpc1): the bot rows are the same for every letter: "@a" Asana, Adobe Creative Cloud; "@b" Calendar BOT; "@c" Nimble Contacts, Calendar BOT, Adobe Creative Cloud, Capriza; "@f" Forms; "@j" Jira; "@m" Forms, MindMeister; "@n" Nimble Contacts; "@o" Outgoing Webhook; "@p" Polly; "@s" SurveyMonkey, ScrumGenius, Site24x7, Smartsheet; "@t" Forms, Talla; "@w" Outgoing Webhook, Workflows (PreConsented, ost-test1 owns the team); "@x" Site24x7.
- AC #2 live check left open: posting a mention of a not-installed or pre-consented bot could install it in the service, which the rules forbid, and intercepting Teams' send (Fetch.failRequest) would leave the post in Teams' outbox to be retried. Built so far: the post goes out as Teams' client sends it (standard channel: no dialog, no install call), so OST matches the client side; what the service does with it is unverified.
- Other differences seen (not bots, left as they are): Teams shows no list at all when nothing but Share would be in it ("@d"); the group chat's Everyone row shows for any query in Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Partial: a channel's @ now lists the team bots Teams offers that aren't installed (NotInstalled, and PreConsented for someone who may install apps), in the entitlements' order; the post step is built to match Teams' client but its live check is left open.

**Research** (Teams 26304 bundles and network capture; Teams web as ost-test1): Gt lists every team-scope, non-notification bot in the entitlements; Ht keeps PreConsented only when you may install apps; the facilitator bot is hidden. Picking one makes no request. On post, a standard channel sends the message as it is (no consent dialog: that path needs enableAppSupportForLWGChannels or enableAppsSlashCommandForCompose, both off by default, and a shared/private channel or a RequireConsent app), with no client install call.

**Changes**: `mention_bots_from_aggregated` keeps every state (and the Outgoing Webhook app Teams lists); `ComposeBox.botRows` filters PreConsented by your team role/settings and hides the facilitator bot.

**Checked**: "@a" to "@z" side by side, bot rows identical for every letter (e.g. "@s" SurveyMonkey, ScrumGenius, Site24x7, Smartsheet; "@t" Forms, Talla).

**Open (AC #2)**: posting a mention of a not-installed bot wasn't done live: it could install the bot, which the rules forbid. Built so far: OST sends the post as Teams' client does.
<!-- SECTION:FINAL_SUMMARY:END -->
