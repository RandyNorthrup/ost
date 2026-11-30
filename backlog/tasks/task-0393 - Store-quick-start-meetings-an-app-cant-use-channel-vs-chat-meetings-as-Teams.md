---
id: TASK-0393
title: >-
  Store quick start: meetings an app can't use (channel vs chat meetings) as
  Teams
status: Done
assignee:
  - '@tstU'
created_date: '2026-11-29T22:35:00Z'
updated_date: '2026-11-30T00:32:00Z'
labels:
  - teams
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0391. Teams' picker (571721 useGetMeetingOptions, Teams web 2026-11-29) lists every channel meeting and private meeting, then marks a channel meeting unsupported (extensibility "app_not_supported_channel_meetings") when the app has no Team-scope meeting capability, and a private meeting ("app_only_supported_channel_meetings") when it has no GroupChat-scope one; unsupported rows show only while searching, under "Can't add to the following meetings". OST has one `places.meeting` flag and leaves channel meetings out entirely when the app has no channel place, so for such apps a search shows no "Can't add" meetings where Teams does.

Built so far: the meetings list itself (calendar store week, cancelled, all-day, meeting search) matches Teams (TASK-0391); channel reasons (archived, permissions, private/shared) already apply to channel meetings.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 For an app with meeting support in only one scope, the quick start's meetings while searching show the same rows and the same Can't add section and wording as Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams web's rule (571721 useGetMeetingOptions, 962312 `l`, 512365 `sC`/`Uu`, 266405 `rD`/`TA`) and compare live in my own headless Chrome as ost-test1 with Facilitator (meetings in group chats only) and Loop (meetings in teams only).
2. app_details::places: the meeting place by Teams' `sC`, plus per-scope meeting support (Team: bot, connector, meeting tab; GroupChat: bot, meeting tab).
3. ContextlessDialog: list channel meetings whatever the app's channel support, mark channel/private meetings with Teams' unsupported texts; unsupported rows as Teams draws them (info icon with the reason as tooltip, disabled radio).
4. Unit tests, store.md §9, live check OST vs Teams web.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams' rule (Teams web, live code): 571721 `useGetMeetingOptions` lists every channel and private meeting; channel meetings get "App isn't supported in channel meetings. Select another meeting." without Team-scope meeting support (962312 `l`: team bot, team connector, meeting tab for teams); private meetings get "App is made for channel meetings only. Select a channel meeting." without GroupChat-scope support (group chat bot, meeting tab for group chats). The meeting place itself is 512365 `sC` (a bot or meeting tab in either scope), so a team bot alone brings meetings. Meeting tab: 266405 `rD`/`TA`. ECS appDetailsExclusionList excludes none of these; enableStaticTabsPhase1 is on.
- Unsupported rows (571721 `ol`): disabled radio (#F0F0F0), normal text, 16 px info icon at the row end with the reason as an arrow tooltip. OST showed the reason as grey subtext; now as Teams.
- Live apps: Facilitator (group chat bot only) and Loop (team tab with MeetingStage). Opened through deep-link cards posted in ost-test1's own self chat (in-page, so the dialog can be opened twice without a reload).
- Teams race found (not copied): the first open after a page load can drop the calendar meetings (state set from the empty-text meeting search). Documented in store.md.
- Also found: Facilitator gets no Open in Teams. Its message extension has no commands, and Teams' personal check (939871 `Z1` with the command check) needs a personal-scope compose command. OST counted any message extension; fixed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Store quick start now lists and marks meetings an app can't use, as Teams does, for apps that support meetings in only one scope.

Changes:
- `app_details::places`:
  - The meeting place follows Teams' `sC`: a bot or a meeting tab for group chats or teams. A team bot alone now brings meetings.
  - New `meeting_channel` and `meeting_chat` flags, from the picker's per-scope check.
  - Open needs a personal-scope message extension with a compose command (Teams' `Z1`), not just any message extension.
- `ContextlessDialog.qml`:
  - Channel meetings are listed whatever the app's channel support.
  - Meetings the app can't use carry Teams' reasons ("App isn't supported in channel meetings. Select another meeting." / "App is made for channel meetings only. Select a channel meeting.").
  - Rows that can't take the app look as Teams draws them: disabled radio (#F0F0F0), normal text, an info icon whose arrow tooltip gives the reason (was grey subtext).
- Harness: `--quick-start-queries` also screenshots each search, scrolled to the end.
- docs/spec/store.md §9: the rule, live results, and a Teams race not copied.

Live (ost-test1, Teams web in my own headless Chrome vs OST on linuxlt): Facilitator and Loop, searches Design, review, Weekly, sync, OST, gave the same Meetings and "Can't add to the following meetings" rows; Facilitator has no Open in both.

Tests: `cargo test --lib -- app_details` (11 passed) on the GitHub agent build.
<!-- SECTION:FINAL_SUMMARY:END -->
