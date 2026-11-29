---
id: TASK-0386
title: >-
  Personal accounts: profile editing, Report a concern, Synced contacts and
  presence gaps, as Teams
status: In Progress
assignee:
  - '@tperM'
created_date: '2026-11-29T18:44:00Z'
updated_date: '2026-11-29T20:47:00Z'
labels:
  - personal-accounts
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups left by PR #89 (TASK-0295/0296): not built or not matched.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Your profile: Edit name and Change profile picture work for a personal account as in Teams for personal use (checked live, restored after)
- [ ] #2 The profile card's Report a concern opens Teams' flow (opened and cancelled; nothing sent)
- [ ] #3 Settings > People > Synced contacts lists synced contacts and Remove works as in Teams (or matches Teams' empty state)
- [ ] #4 A work user's presence on a personal account's card reads as Teams shows it (Unknown), and the People list's Invite button for contacts not on Teams matches Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research on teams.live.com (own headless Chrome on linuxlt, Personal 1): Your profile ··· (Edit name, Change profile picture), card Report a concern (open, cancel), Settings > People > Synced contacts (Remove, Sync back), work user card, off-network rows (bundle).
2. Engine: personal_settings (picture PATCH/DELETE, contact sync PATCH, claim-code link), tfl_people (off-network contacts, report_user).
3. QML: PersonalPeopleView profile ··· + Edit name + ProfilePictureDialog; off-network Invite rows; ProfileCard Report a concern + work-user External/managed line/Status unknown; SettingsView Synced contacts page + ContactSyncQrDialog.
4. --tfl-profile-test harness; live check on linuxlt in own config dir as Personal 1; restore everything.
5. Docs (protocol §15), PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (2026-11-29, teams.live.com 1415/26101516645 as OST Personal 1 in my own headless Chrome on linuxlt, requests logged with tokens redacted; protocol doc §15): Your profile ··· = Edit name (v2 dialog: go to your Microsoft account, Manage account -> account.microsoft.com/profile) and Change profile picture (Profile picture dialog; PATCH/DELETE {mt}/beta/users/profilePicture, raw image bytes as the body). Picture uploaded and removed again on the web (back to initials).
- Report a concern (Teams free person's card ▸ More options; work users get only Block contact): 11 reasons, details box, Send -> POST {groupsServiceV2}/v1/users/{mri}/report {concernCategory, notes} (from the worker bundle). Opened and cancelled; nothing sent.
- Synced contacts: Remove = PATCH {mt}/beta/contacts/syncSettings [{accountId,isSyncAllowed:false,source,id}] at once (no question); Sync = same with true + GET contacts/sync/outlook. Done on the web and put back (Outlook synced again). From your mobile device = QR of teams.live.com/l/contact-sync/<you>?claimCode (GET contacts/claimcode).
- Work user on a personal card: External tag, "… is using Teams with an account managed by an organization. Learn more", "Status unknown" (UPS PresenceUnknown) with the open-ring badge.
- Off-network contacts: buddies with MRI 8:tfloffnetwork:email:/phone: (isTFLOffNetworkUser); row = no presence/status/card, not in Active now, single Invite button copying the invite link. Neither test account has one (Outlook address books empty), so the row is built from the bundle only.

- Found while checking the picture live: OST showed initials for every Teams free picture because the middle tier now refuses imageauth/cookie without an Origin (403 "Cookie will not return as request does not contains origin information.") and the picture GET without Origin/Referer (401). Fixed (web origin on both), and pictures are asked for with the person's account imageUri as Teams free does (without it the service always draws initials).
- Profile picture body: the raw image bytes (CDP reports the binary body base64-encoded; a base64 body gets 400 "Unable to process image").
<!-- SECTION:NOTES:END -->
