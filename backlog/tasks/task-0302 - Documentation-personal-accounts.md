---
id: TASK-0302
title: 'Documentation: personal accounts'
status: Done
assignee:
  - '@tdocL'
created_date: '2026-11-25T15:26:00Z'
updated_date: '2026-11-29T19:43:00Z'
labels:
  - personal-accounts
dependencies:
  - TASK-0291
  - TASK-0295
  - TASK-0296
  - TASK-0299
  - TASK-0300
references:
  - docs/research/personal-accounts-features.md
  - docs/research/personal-accounts-protocol.md
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Document personal-account support for users once it ships.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 README, the wiki (new Personal accounts page, Installation, First sign-in, Differences from Teams, FAQ) and OST's built-in help describe signing in with a personal account, several accounts, and what differs, with screenshots of test accounts only
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read TASK-0287..0300, 0386/0387, PR #69 and PR #93; verify each claim in the code.
2. README: personal accounts in the intro and Also included.
3. Help (F1): sign-in article plus a new Personal accounts article (what works, limits).
4. docs/desktop.md: teams.live.com links now join in the personal account.
5. Wiki: new Personal accounts page; Installation, First sign-in, Differences from Teams, FAQ, Meeting links, sidebar and Home.
6. Screenshots of OST Personal 1 (test account) from the harness (--personal-shell-test, --accounts-cmd) with window grabs only.
7. PR; push the wiki once the PR is up.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-11-29 (tdocL) Read TASK-0287..0300, 0386, 0387, PR #69 and PR #93 (still open); checked each claim in the code (AppRail personalApps, TitleBar personal menu, PersonalRefusedDialog, Conversation externalChat/callsDisabled/filesAllowed, Main.qml personalMeeting link routing, Backend::personal_account_profile, SettingsView personalPages, PersonalPeopleView, MeetView, PlansPage, CallWindow RecordingButton, consumer::meeting_limits, teams-cli login --personal).
- Docs: README (intro, Also included), Help (F1) new article get-started/personal-accounts.md, sign-in.md and troubleshoot/sign-in-problems.md, docs/desktop.md (teams.live.com links now join in the personal account instead of the old "not supported" message).
- Wiki (pushed to the wiki repo, not part of the PR): new Personal-accounts page; Installation (requirements, new since 0.3.0), First sign-in, Differences from Teams (no guest invites; personal plan limits), FAQ, Meeting links (teams.live.com row was outdated), Settings, Presence and status, Home, sidebar.
- Screenshots: OST Personal 1 (test account) in an isolated config on linuxlt (own XDG dirs, OST_NO_KEYRING, BROWSER=/bin/true, no-op URL handlers, virtual mic ost_tdocL_mic; no OST audio stream), grabbed by the harness from the window (--personal-shell-test, --personal-files-test without sending, --accounts-cmd flyout); no camera was on. Kept: personal-chat, personal-menu, personal-files, personal-people, personal-meet, personal-plans. The isolated profile, its tokens and web data were deleted afterwards.
- Written as on main without PR #93 (group chat calls, Record on the bar, free Meeting options, Meet > Calls as Recent calls): to be added once #93 merges.

- 2026-11-29 (tdocL) After PR #93 merged: rebased; Help article and wiki page now cover 1:1 video calls, group chat Audio call / Meet now (group call bar with Raise and React), Record on the bar (CallWindow RecordingButton -> openPlans for personal accounts), Meeting options on the new meeting form (MeetingOptionsDialog: Who can bypass the lobby, Who can present; isPremium options disabled with "Unlock all meeting options"), the form without Show as / Category / optional / Online meeting, Meet > Calls as Recent calls (1:1 only; Call, Chat, Block user, Remove from view). Checked against the merged code and #93's verified-live list. Noted as a gap: Record never records for a personal account (opens the plans even with Microsoft 365).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
User docs for personal (Teams for personal use) accounts.

Changes:
- README: personal accounts in the intro and under Also included, linking the new wiki page.
- Help (F1): new "Use a personal account" article (adding one, switching, what it has, limits); the sign-in article points to it; Fix sign-in problems covers the personal renewal and the "Multiple personal accounts" dialog.
- docs/desktop.md: teams.live.com links join in the personal account (or go to it from a work window) instead of the old "not supported yet" message.
- Wiki: new Personal accounts page (adding, switching and signing out, teams-cli login --personal, chat and requests, files and photos, People, presence, Meet and calendar, calls and meetings, Activity, Settings/Copilot/plans, work accounts chatting with personal-account people, limits, what is not in OST yet), and personal-account notes on Installation, First sign-in, Differences from Teams, FAQ, Meeting links, Settings, Presence and status, Home and the sidebar. Six screenshots of OST Personal 1 (test account), grabbed from OST's own window.

Every claim was checked against the code or the tasks' and PRs' verified-live notes. Limits documented: one personal account per computer (as Teams), no calls between work and personal accounts (calls also off in chats over 20 people), the free plan's 60 minutes / 100 people (shown, not enforced; Teams did not end a free meeting either), recording needs Microsoft 365, 5 GB storage; missing parts from TASK-0386/0387 (Edit name, Change picture, Report a concern, Synced contacts, the Invite row, the personal event page, videos through Attach media).

PR #93's features are included after it merged (rebased on 6e36d6f9): 1:1 video calls, Audio call and Meet now in a group chat, Record on the call bar opening Plans and upgrades, the free plan's Meeting options (lobby and presenters; premium options locked under the Unlock banner), Meet > Calls as Recent calls. Gap noted: Record opens the plans for every personal account, so recording isn't available to subscribed personal accounts in OST.
<!-- SECTION:FINAL_SUMMARY:END -->
