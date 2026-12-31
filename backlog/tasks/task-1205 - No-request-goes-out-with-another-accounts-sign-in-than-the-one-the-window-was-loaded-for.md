---
id: TASK-1205
title: >-
  No request goes out with another account's sign-in than the one the window was
  loaded for
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-26T08:34:00Z'
updated_date: '2026-12-31T01:31:00Z'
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
- [x] #1 The account the window was loaded for is kept once per process in teams_cli, set where the load records it (TASK-1153's load_begins); the command line tool sets none and is unaffected
- [x] #2 TeamsClient::new() refuses a sign-in that is surely another account than the kept one, before any token refresh, with one error (another account signed in, restarting); so do a token minted or brokered for a request and a refresh of the stored tokens, each reading the stored sign-in once and using exactly the one it checked. An account that can't be told, or none kept, goes as today; after a first load that couldn't tell its own account, one stored by another sign-in counts as another, as it does for the load. The new account's own sign-in is never refused
- [x] #3 Every path that reads the stored sign-in for a request without TeamsClient::new() is in the notes' table, one line each: pinned, the call's own key (TASK-1172), or harmless because it reads only a flag; web_sso's account_name and content sharing first
- [x] #4 The refusal shows no toast and no error status of its own: at most the restart's status
- [x] #5 Tests: the pin's rows (same account: a client; another: refused before any refresh; can't be told or none kept: a client), the error's display, and each pinned path; each red without its line
- [x] #6 A silent renewal answered for another account than the one it renews (another object ID, or the same one in another tenant) stores nothing, asks nothing more with that answer and counts as a renewal that needs the user; also right after the refresh token was refused, when nothing of the account is stored any more. An answer whose account can't be told goes as today
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Two pull requests, both on TASK-1153's end of every call at an exit and on the fix that an unknown first load never becomes another sign-in's account.
1. The pin (src/auth/pin.rs): load_begins' record moves from the desktop into teams_cli; Config::of_window() refuses a stored sign-in that is surely another account's; TeamsClient::new(), the minters, the broker's token and the refresh read through it. A refusal restarts OST as a load that finds another account does: a message being sent is held for, a call is ended as at every exit (TASK-1153). The restart waits while a sign-in in this window is being stored and checked, 30 s at most, so the second account's own sign-in and its policy checks run to their end (criteria #1, #2, #4; #5's rows for them).
2. The direct readers of the stored sign-in, each read through Config::of_window() or on a list in the tests with its reason, which a new reader turns red (criterion #3 and the rest of #5). The notes' table is brought up to date with it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- A client keeps the sign-in it was made with (its Config snapshot, shared by detached()): one made before another account signed in still sends with its own account's token, so only clients made after need the check. Whether a waiting action should still go at all is the session check that already exists (client.session() against auth::session(); the session renews at every completed sign-in and every sign-out).
- Refused only on a sure "another account": new() is on every path, and a sign-in of the same account whose identity isn't told yet must not lock the window. The roamed drafts' own guard (TASK-1153) stays strict and is the second line.
- Nothing in one process needs another account's client: switching account starts another process (launch_profile), the sign-in's policy checks read the stored config without a request, and the sign-in flows don't use TeamsClient.

Paths that read the stored sign-in without TeamsClient::new(), and what each goes by. "Checked" is Config::of_window(): the stored sign-in, refused when it is surely another account's than the window's. src/auth/pin_tests.rs holds every reader that isn't checked, with its reason (38), and fails for a new one:

| Where | What it does | Goes by |
|---|---|---|
| desktop/src/web_sso.rs account_name | the account a page is opened signed in as | checked |
| src/calling/outgoing.rs, incoming.rs: content sharing, conversation requests, a call's MRI and tokens | the requests of a call | the call's own key (TASK-1172); the key is made from a checked read (call_account.rs of_store), and takes a stored token only when it is the call's own account's |
| src/calling/outgoing.rs, join_checks.rs, live_roster.rs: a call placed, a meeting ID, a captcha, a roster | the start of each | checked |
| src/trouter/mod.rs config_with_live_token | the push socket's connection and reconnect | checked |
| desktop/src/room_remote.rs | who this device is to a room | checked |
| desktop/src/backend_app_host.rs | what an embedded app is told, its tenant | checked |
| src/api/calendar.rs, event_form.rs | the organizer, the tenant and the anchor of an event | checked |
| src/api/directory.rs middle_tier_token | the pictures' token of a personal account | checked |
| src/api/ecs.rs | licenses and the kind of account | checked |
| desktop/src/user_actions.rs me | whose a waiting action is | checked |
| src/api/presence.rs current, signed_in_personal | only which kind of account; the token comes from a checked read | as stored, on the list |

- How another account's sign-in gets beside an open window (read in main's code on 2026-12-28, not run): `teams-cli login --force` as another account in the same profile while OST is open. Until the window's next load, which restarts OST, every request goes out as that account: in a chat both are in, a reaction, a rename or a leave is really made by the wrong one, and a waiting action is filed under it. Older than TASK-1179. In the window itself a sign-in as another account starts only from the sign-in page, which covers the chats from the refusal on.
- A second way, found while reading for the first: a silent renewal stored whatever account Microsoft answered for. After a refused refresh token it didn't even ask for one by name, as the account's identity goes with its tokens. So with another account's Microsoft session in the web view, the profile was signed in as that one, and nobody had chosen it. begin_renewal() now takes the account from what is stored, else from the sign-in that just ended in this process, else from the window's record; finish_browser_sign_in() compares the answer before it asks for anything more or stores it. Refused, it is logged as "an answer for another account" and ends as login_required does: the sign-in page, or a personal account carries on with its refresh token.

Evidence. Runs before the last rebase, each with its predictions written first: t1205c (6363 tests; thirteen faults put in one at a time), t1205i (1789 desktop and 5226 engine tests, two faults) and t1205j (1789 and 5228, seven faults). Each fault turned red only the tests of its rule. Two source tests were red in the last two runs, because main had renamed functions they look for: put right in the tests.
#1: only_the_desktop_records_an_account, a_load_for_another_account_isnt_recorded, the_process_after_the_restart_is_the_new_accounts.
#2: no_token_of_another_account_is_minted_brokered_or_refreshed, a_sign_in_stored_while_a_client_waits_is_refused_too, a_request_goes_by_the_sign_in_that_was_checked, only_surely_another_accounts_sign_in_is_refused, after_a_load_that_couldnt_tell_only_the_same_sign_in_is_taken, another_accounts_own_sign_in_is_never_refused, a_restart_waits_until_this_windows_sign_in_is_checked.
#3: the table, and every_other_reader_of_the_stored_sign_in_says_why.
#4: a_refused_request_is_quiet_and_restarts_once, a_refusal_tells_the_desktop_and_names_nobody.
#5: the tests of #2, and for the pinned paths what_reads_the_sign_in_itself_never_goes_by_another_accounts, no_socket_connects_with_another_accounts_token, a_call_begun_under_another_accounts_sign_in_has_none, an_action_pressed_beside_another_accounts_sign_in_isnt_the_others. The other checked places (rooms, embedded apps, the calendar, licenses) have no test of their own: #3's test goes red when one of them reads the sign-in as stored again, shown with middle_tier_token. Not put to the test by a fault of their own: the test call, the voicemail greeting and the attendant (the start of a call behind them refuses too).
#6: a_renewal_answered_for_another_account_stores_nothing, a_renewal_after_a_refused_refresh_token_is_for_the_same_account, only_an_error_that_needs_the_user_refuses_a_renewals_sign_in.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The window's account is kept once per process (src/auth/pin.rs), and Config::of_window() gives the stored sign-in only when it isn't surely another account's. A client, a minted or brokered token and a refresh read through it (#1278), and so do the places that read the sign-in themselves: calls, meeting IDs, rosters, the push socket, room remote, embedded apps, an event's organizer, the owner of a waiting action. A refusal sends nothing, shows no message of its own and restarts OST for the new account. What still reads the sign-in as stored is on a list in src/auth/pin_tests.rs with a reason each, and a new reader fails that test.

A silent renewal asks Microsoft for the account by name, also right after its refresh token was refused, and an answer for another account is stored nowhere: the sign-in page follows, or a personal account carries on with its refresh token.
<!-- SECTION:FINAL_SUMMARY:END -->
