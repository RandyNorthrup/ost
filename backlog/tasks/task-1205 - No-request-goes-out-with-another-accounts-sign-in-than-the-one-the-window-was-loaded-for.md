---
id: TASK-1205
title: >-
  No request goes out with another account's sign-in than the one the window was
  loaded for
status: To Do
assignee:
  - '@compose-agent'
created_date: '2026-12-26T08:34:00Z'
labels:
  - security
  - accounts
dependencies:
  - TASK-1153
  - TASK-1172
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since TASK-1153 another account's sign-in only ever restarts OST, so no request of this process with the new account's tokens is ever right. Yet TeamsClient::new() (about 330 callers) takes whatever sign-in is stored at that moment: work begun for the account before that makes its client after the new account's tokens were stored goes out with them, until the restart. The roamed drafts were one such path (TASK-1153). One check where every client is made closes the class: the process keeps the account its window was loaded for, and a client for a surely different account is refused.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The account the window was loaded for is kept once per process in teams_cli, set where the load records it (TASK-1153's load_begins); the command line tool sets none and is unaffected
- [ ] #2 TeamsClient::new() refuses a sign-in that is surely another account than the kept one, before any token refresh, with one error (another account signed in, restarting); an account that can't be told, or none kept, goes as today
- [ ] #3 Every path that reads the stored sign-in for a request without TeamsClient::new() is in the notes' table, one line each: pinned, the call's own key (TASK-1172), or harmless because it reads only a flag; web_sso's account_name and content sharing first
- [ ] #4 The refusal shows no toast and no error status of its own: at most the restart's status
- [ ] #5 Tests: the pin's rows (same account: a client; another: refused before any refresh; can't be told or none kept: a client), the error's display, and each pinned path; each red without its line
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- A client keeps the sign-in it was made with (its Config snapshot, shared by detached()): one made before another account signed in still sends with its own account's token, so only clients made after need the check. Whether a waiting action should still go at all is the session check that already exists (client.session() against auth::session(); the session renews at every completed sign-in and every sign-out).
- Refused only on a sure "another account": new() is on every path, and a sign-in of the same account whose identity isn't told yet must not lock the window. The roamed drafts' own guard (TASK-1153) stays strict and is the second line.
- Nothing in one process needs another account's client: switching account starts another process (launch_profile), the sign-in's policy checks read the stored config without a request, and the sign-in flows don't use TeamsClient.

Paths that read the stored sign-in without TeamsClient::new() (main da5220d81), to be decided one line each:

| Where | What it does | Goes by |
|---|---|---|
| desktop/src/web_sso.rs account_name | the broker header for the stored account's UPN | pin (first) |
| src/calling/outgoing.rs content sharing (~2198, ~4274) | IC3 token read per request | the call's own key (TASK-1172) (first) |
| src/calling/incoming.rs content sharing (~3412) | IC3 token read per request | the call's own key (TASK-1172) (first) |
| src/calling/outgoing.rs cc_bearer (~4327) | IC3 token for conversation requests | the call's own key (TASK-1172) |
| src/calling/incoming.rs (~1984), CallAuth::load (~3839) | the call's MRI and tokens | the call's own key (TASK-1172) |
| src/trouter/mod.rs config_with_live_token (~343) | the push socket's reconnect | TASK-1153's dropped pushes and restart; to check |
| desktop/src/room_remote.rs (~745, ~1081) | room remote | to check |
| desktop/src/backend_app_host.rs (~520, ~1037, ~1984) | app host | to check |
| src/api/calendar.rs (~357), event_form.rs (~1150, ~1276) | tenant and anchor | to check (likely a flag only) |
| src/api/presence.rs (~221, ~672), ecs.rs (~270) | personal or not, licenses | to check (likely a flag only) |
<!-- SECTION:NOTES:END -->
