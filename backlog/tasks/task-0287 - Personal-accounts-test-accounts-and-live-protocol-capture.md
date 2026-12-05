---
id: TASK-0287
title: 'Personal accounts: test accounts and live protocol capture'
status: Done
assignee:
  - '@tperP'
created_date: '2026-11-25T15:26:00Z'
updated_date: '2026-12-05T06:36:00Z'
labels:
  - personal-accounts
dependencies: []
references:
  - docs/research/personal-accounts-features.md
  - docs/research/personal-accounts-protocol.md
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams for personal use (personal Microsoft accounts: outlook.com, hotmail, live.com) uses different sign-in and services from work Teams. The research in docs/research/ is from documentation, Teams' public web client and open-source clients; nothing has been checked with a signed-in personal account. Before building, capture the real flows with dedicated personal test accounts (never the user's own account, so no real people are ever messaged), on teams.live.com and on the Teams desktop app on winpc.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every item of 'Must verify live' in personal-accounts-protocol.md is confirmed or corrected from captures, and the doc marks each as verified
- [x] #2 The test tenant's setting for chat with personal accounts (AllowTeamsConsumer) is known, and enabled if it is off
- [x] #3 Two personal test accounts exist (created or signed in by an agent or the user) and are recorded in ~/coding/.secrets/creds.md
- [x] #4 Accepted limit, not met (Randy accepted it on 2026-12-05): every item of 'Verify on real Teams' in personal-accounts-features.md is checked on Teams desktop with a personal account, except two the test accounts can't show: the 20-person limit for calls from a chat (needs 21 member accounts) and a Microsoft 365 subscriber's features (no subscribed account). Those two are documented as known limits.
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-11-26 correction (user): agents may sign in to the test accounts themselves, typing the password (and TOTP) from ~/coding/.secrets/creds.md without printing it. "The assistant may not enter passwords" / "the user has to do it" was never a rule. How: backlog/docs "Signing in to test accounts".

- 2026-11-27: two personal test accounts created by the coordinator: ost-personal1-5135@outlook.com (OST Personal 1) and ost-personal2-0238@outlook.com (OST Personal 2). Passwords in ~/coding/.secrets/creds.md under '# OST personal test account 1/2'. Recovery emails ost-test1/ost-test2@scnetsolutions.com (codes readable with examples/graph_beta_get on linuxlt, OST_PROFILE=test2 for ost-test2). No MFA set up yet.

- 2026-11-27 AC3: read with Teams PowerShell (Connect-MicrosoftTeams device login as Randy). Get-CsTenantFederationConfiguration (Global): AllowTeamsConsumer True, AllowTeamsConsumerInbound True, AllowFederatedUsers True, AllowedDomains AllowAllKnownDomains, ExternalAccessWithTrialTenants Blocked. External access policy Global: EnableTeamsConsumerAccess True, EnableTeamsConsumerInbound True; ost-test1 and ost-test2 have no policy of their own (Global applies). Already on: nothing changed in the tenant.

- 2026-11-27 AC1 capture setup: two isolated headless Chrome profiles on this PC (CDP ports 9333/9334, own user-data dirs, fake media devices, no real mic) signed in to teams.live.com as OST Personal 1 and 2; a redacting CDP capture (tokens shown only as prefix/length/segments, JWT claims decoded without signatures). Sign-in needed the email code to the recovery mailbox (read with graph_beta_get). Probe script redeemed its own PKCE code and tried scopes/endpoints directly.
- AC2 setup: testpc2 Teams: OST Personal 2 added via profile menu > Add another account (Verify your email > Use your password instead > password > "Use this account everywhere on your device": chose "Microsoft apps only"; no email code was needed there). Opens in its own window. WebView2 CDP on testpc2 hung twice when Teams opened a new window/flyout, so the desktop checks use UIA + screenshots (screenshots in ~/.local/share/ost-remaining/personal/).

- 2026-11-27 TENANT SIDE EFFECT (Teams' own behavior, recorded here): when a work user (ost-test2 on testpc2 desktop, ost-test1 on the web) starts a chat by typing a personal email that Teams' externalsearchv3?includeTFLUsers=true does not resolve, Teams calls PUT mt/beta/teams/inviteAndAddSingleGuestToTenant and creates an Entra B2B guest. Two guests now exist in scnetsolutions: ost-personal1-5135_outlook.com#EXT# (from ost-test2) and ost-personal2-0238_outlook.com#EXT# (8:orgid:28de4412-b652-418f-b073-1259e0332819, from ost-test1). Remove them in Entra (Users > guests) when no longer needed.
- Personal accounts' email discoverability was OFF after first sign-in (Settings > Privacy > Manage contact information: name on, email off) even though onboarding POSTed scd/searchability {searchable:true}. Turned email on for both personal accounts (desktop for personal 2, web for personal 1); ~45 min later searchUsers / externalsearchv3 still did not find them by email.

- 2026-11-27 AC1 results written to docs/research/personal-accounts-protocol.md §7 (each item Verified/Corrected/Partly verified). Main corrections: return address /v2/authv2; Origin required (AADSTS90023 otherwise); access tokens are MSA tickets or JWE (both opaque), identity from id_token/client_info (oid 00000000-0000-0000-<cid>), MRI cid has no leading zeros; authz v2 only (v1 40013), expiresIn 28799, consumerLicenseDetails; Graph token = Files.ReadWrite only (calendar via MT v2.0/me/calendars/default/calendarView); CSA v1-v3 work with x-skypetoken; MT needs bearer+skype, search is users/searchUsers, work users via fetchFederated, pictures via imageauth cookie; UPS ups/global works (skype token alone too); Trouter v4/c direct, TeamsCDLWebWorker_2.7/TFL ttl 3600, chat push confirmed; calling cpconv + flightproxy ep links, web media is DTLS/BUNDLE; work side: externalsearchv3?includeTFLUsers, fetchTflProfiles, inQuarantine request state, guest invite for unresolved emails.
- Open: OST desktop SDES dialect acceptance (needs the consumer calling code); file message send with attachment never completed in headless web; personal-to-personal chat request (email search kept answering NotFound); how a pasted teams.live.com/meet link opens in the desktop app.

- AC2 results written to docs/research/personal-accounts-features.md "Verify on real Teams" (16 items, testpc2 desktop with OST Personal 2 next to OST Test 2; screenshots in ~/.local/share/ost-remaining/personal/ac2-*). Partly verified: 7 (pasted meet link opening in desktop not tried), 8 (single-organizer meeting ran past 60 min with no warning, two-person end not observed), 9 (personal-to-personal request not seen: email search NotFound), 10 (file send from personal side did not complete in headless web), 12 (group-chat QR/join-link toggle not checked), 13 (subscribed account not available).
- Cleanup: headless Chromes and captures stopped, their profiles deleted; testpc2 Teams restarted without the debug port (env value removed, port closed), helper folder removed, tunnel closed; OST Personal 2 stays added on testpc2 for later tasks. Local ost-signin: ssh output now decoded with errors=replace (status crashed on non-UTF-8 output once two accounts were in Teams).

Reopened 2026-11-27 (Codex review on PR #51): AC #1 and #2 are not fully met.
Built so far: all AC #3/#4 work done; protocol doc items verified or corrected except consumer SDES acceptance (needs consumer calling code, TASK-0298); features doc verified except: meeting warning/end at 60 min with 2+ people present, personal-to-personal chat request (Teams answered NotFound for both personal emails), delivery of a file message from headless Chrome, the 20-person limit for calls from a chat (needs more accounts), opening a pasted teams.live.com/meet link in Teams desktop, and the group-chat QR code. See PR #46 docs.

- 2026-11-29 (tperG): AC #1 done: every item of protocol doc §7 is now Verified/Corrected/Not needed. Item 10 (calling) settled: OST's consumer calls use the browser dialect (DTLS-SRTP, BUNDLE), which consumer 1:1 calls, group chat calls and meetings accepted live; an SDES offer was never needed or tried. Item 12 (OneDrive) points to §13's captured send.
- Features doc: item 8 (60-minute limit) verified with two people present: no warning, no end after 27 h 24 min (§10.4); item 12 (invites) group chat link checked on the web (Invite others to chat ▸ Share link, Invite via link dialog with Allow join via link; no QR code on the web).
- Still open for AC #2 (why): 7, opening a pasted teams.live.com/meet link in Teams desktop, and the desktop's group chat QR code (testpc2's Teams desktop holds OST Personal 2 but the shared-PC rules say its windows aren't to be touched, and winpc's Teams is ost-test1 and must be left as found); 9, a personal-to-personal chat request (the two accounts are already contacts and email search answered NotFound); 10, delivery of a personal user's file message to a work user; 13, a subscribed (Microsoft 365) account (none exists).

- 2026-11-29 (tperP) AC #2 follow-up on Teams desktop 26304 (OST Personal 2's window on testpc2; OST Test 1's Teams desktop on testpc1 for the work side; Teams is not off limits) next to OST signed in as OST Personal 1 (own config folder, testpc2 WSL). Screenshots: ~/.local/share/ost-remaining/personal/ac2p-* on the coordinator PC. Features doc updated:
  - Item 7 verified: a pasted teams.live.com/meet link gets a 'Join meeting on Teams' preview card; clicking it opens 'Meeting join | Microsoft Teams meeting' (account card with Change, Computer/Phone (disabled)/Don't use audio, no Room audio); Join now waits in the lobby ('Hi, OST. Someone will let you in when the meeting starts.').
  - Item 9 verified personal to personal: Block + Delete (Settings > People > Blocked users) on Personal 2's side, then Personal 1's next message made the 1:1 a request (Requests row, chat kept in Chats with 'New message', '{name} wants to chat with you', Note line, Block/Accept); the other way round with People > Delete in OST. Accept on each side restored the contacts.
  - Item 10: a file sent from Teams desktop as Personal 2 to OST Test 1 arrived on the work side as the file name as a link (no card).
  - Item 12: the desktop has no group-chat QR code either (Invite via link dialog only).
  - Item 13 / open questions: no Microsoft 365 subscription exists for the test accounts and none was bought.
  - Item 8's 20-person limit couldn't be shown: a group chat's call has no join link (anonymous guests can't join), at most six test accounts exist, and Teams free's bundle/config has no client-side 20-person check.
- OST fixes found on the way (this PR): a teams.live.com/meet link clicked in a chat went to the browser instead of the pre-join (Conversation.openLink lacked personalMeeting); Teams free's link previews never came (consumer GTMs have only urlp, no urlpV2; now falls back to urlp, checked with the url_preview example: 'Join meeting on Teams' and the same picture as Teams); Teams free previews links in notes to self too; the notes chat's avatar read 'O(' (initials now drop bracketed words, as Fluent's getInitials); a Teams free request read '{name} (live:.cid.…) wants to chat with you' (the Skype id was used as the address; now '{name} wants to chat with you' with the Note line, as Teams); the link pre-join showed Room audio and the meeting's own title for a personal account (now none and 'Microsoft Teams meeting').
- Not OST's: Personal 1 can't start a 1:1 with any work user (groups service POST /v1/threads → 403 'ChatService request failed'; Personal 2 could on 2026-11-27). Follow-ups filed as TASK-0389 (request listing, Teams free pictures, the link pre-join's account card, that 403's message).

Built so far (2026-11-29): AC #1, #3, #4 done; every item of the features doc's 'Verify on real Teams' list is now checked on Teams desktop except two that the test setup can't show: the 20-person limit for calls from a chat (needs 21 member accounts; group chat calls take no anonymous guests) and a subscribed (Microsoft 365 Personal/Family) account's features (no subscription exists; not to be bought). AC #2 stays open for those two; check it if Randy accepts them as documented limits.

- 2026-12-05 (@limits0550): Randy accepted the two remaining AC #2 items as known limits: the 20-person limit for calls from a chat (needs 21 member accounts; group chat calls take no anonymous guests) and a Microsoft 365 subscriber's features (no subscription exists; not to be bought). The original AC #2 was replaced by an "Accepted limit, not met" criterion saying exactly that, so the task closes without claiming them verified. Documented in CHANGELOG [Unreleased] Known limits and docs/help/get-started/personal-accounts.md (Limits).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Verified the personal-account (Teams free) research live and recorded the results in both research docs (PR #46, docs only).

What was done:
- Captured teams.live.com sign-in and services with OST Personal 1/2 in isolated headless Chrome (redacting CDP capture, plus a probe that redeemed its own PKCE code), the work side on teams.microsoft.com as ost-test1, and Teams desktop on testpc2 with OST Personal 2 added next to OST Test 2.
- personal-accounts-protocol.md: §7 marks all 14 items Verified/Corrected/Partly verified; contradicted rows in §1-§6 fixed.
- personal-accounts-features.md: all 16 "Verify on real Teams" items checked, with screenshots kept outside the repo.
- AC3: AllowTeamsConsumer and AllowTeamsConsumerInbound already on (Global); nothing changed.

Key facts for TASK-0289..0302: redirect /v2/authv2 + mandatory Origin; opaque tokens (MSA ticket or JWE), identity from id_token/client_info, MRI cid without leading zeros; authz v2 only (consumerLicenseDetails, expiresIn 28799); Graph token is Files.ReadWrite only (calendar via MT v2.0 calendarView, two-way with Outlook.com); CSA works with x-skypetoken; MT needs bearer+skype, search = users/searchUsers; chat push over Skype Trouter (TeamsCDLWebWorker_2.7/TFL); calling via cpconv/flightproxy ep links; work side uses externalsearchv3/fetchTflProfiles and quarantined requests; unresolved emails become B2B guest invites.

Not verified (reasons in the docs): OST desktop SDES offer on consumer calls, file-message delivery, personal-to-personal request, 60-minute end with 2+ people, 20-person chat-call limit.

Side effect: Teams created two B2B guests (ost-personal1/2 #EXT#) in scnetsolutions when work users started chats by email.

Closed 2026-12-05 as an accepted limit (Randy): two items of the features doc's "Verify on real Teams" list stay unverified because the test accounts can't show them, the 20-person limit for calls from a chat (needs 21 accounts) and Microsoft 365 subscriber features (no subscribed account). They are listed as known limits in CHANGELOG [Unreleased] and the personal-accounts help article.
<!-- SECTION:FINAL_SUMMARY:END -->
