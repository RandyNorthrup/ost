---
id: TASK-1010
title: 'Start: do not ask two endpoints that refuse us before the chat list'
status: Done
assignee:
  - '@calls-agent'
created_date: '2026-12-22T21:00:00Z'
updated_date: '2026-12-26T21:59:00Z'
labels:
  - performance
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On every start OST's chat list (src/api/chat.rs list_chats_data) asks two endpoints that refuse it before the one that answers. The calls agent's TASK-0944 slot on linuxlt (2026-12-22 18:55 UTC; ~/.cache/ost-agents/calls/t0944live/out/ls-20261222T185510Z) measured it: CSA first (401 after 140–340 ms), then chatsvcagg (401 after 150–300 ms), then the chat service, which works. That is about 0.3–0.6 s of every start, before the 0.9–1.2 s the chat service takes to read 486 chats in 12 pages.

First find out why each one refuses. A wrong token audience or a missing header would mean OST could use the endpoint Teams itself uses, which may also be faster than 12 pages; that is worth more than skipping it. If they can't work for OST's sign-in, remember per account which endpoint worked last and start with it, falling back to the others when it fails, so an account where CSA works still gets it. A remembered choice must never hide chats: the same list, order and unread counts as now.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Why CSA and chatsvcagg answer 401 to OST is known (token audience, scopes, headers or tenant), recorded with the requests and answers (no tokens)
- [x] #2 Tests: the same list, order and unread counts as before, with the chat service answering and failing (no remembered endpoint: dropped on 2026-12-23 with the former #2 and #3)
- [x] #3 Start-to-list measured before and after with the TASK-0944 phase marks: 12 alternating rounds, medians
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What the code does today (calls agent, 2026-12-23, read from src/api/chat.rs list_chats_data and src/api/client.rs):
- Order: CSA `https://teams.microsoft.com/api/csa/api/v1/teams/users/ME/conversations?view=mychats` (csa_get), then the aggregator `{chatServiceAggregator}/api/v2/users/ME/conversations?view=mychats` (chat_get), then the chat service `{chatService}/v1/users/ME/conversations?view=mychats`. A personal account goes straight to the chat service.
- Credentials: csa_get sends the Skype token as `Authorization: Bearer`, and chat_get sends it as `Authentication: skypetoken=`. OST's other CSA requests (custom emoji, folders, the teams list, call history) use an AAD token for https://chatsvcagg.teams.microsoft.com/.default, and the CSA base with its region (`/api/csa/{region}`, client.csa_base). The list's CSA URL has no region. Both refusals are therefore probably the credential, and for CSA maybe the path too: to be proven by the probe below.
- Since the first commit (c2cf717cc, 2026-02-03) every start has fallen through both. Nothing shows that either has ever answered for OST, and the only success path is the mock test 'the_chat_list_as_teams_lists_it' case 3.
- If either answered, its body would be read as the chat service's: `conversations` and `_metadata.backwardLink`. Its older slices would then be fetched with chat_get (Skype token) from whatever link it gave. Nothing would be added on top: the same parse, the same kept older slices and the same ChatInfo list. A different shape would give an empty or partial list, and a link to the aggregator would fail its older slices.
- Teams itself reads no conversations list at start. It brings its store up to date with CSA's `v3/teams/users/me/updates` (docs/perf/chat-service-requests.md), which OST already uses in chat_sync.rs for the start's unread state.

Probe (WIP commit 71cdf1018, dev-hooks only, dropped before the PR): with OST_CHATLIST_PROBE=1, the start asks each endpoint (CSA without region; CSA with region, v1 and v2; the aggregator, v2 and v1; the chat service) with each credential (Skype as Bearer, Skype as Authentication, AAD chatsvcagg Bearer). It logs the status, time, WWW-Authenticate, the answer's keys and its count, and the start of any error. It never logs a token or a chat's content.

Probe result (testpc1 ost-c, test4, 2026-12-23 04:26 UTC; ~/.cache/ost-agents/calls/t1010/out/probe-20261223T042624Z.txt, no tokens in it): CSA without region v1, CSA with region (amer) v1 and v2, aggregator v2 and v1: 401 'User is not authorized.' (23 bytes, 30-200 ms) with the Skype token as Bearer or as Authentication; 404 with an empty body with the chatsvcagg AAD token. The chat service: 200 with conversations and _metadata (30 chats, 346 ms) only with Authentication: skypetoken (401 errorCode 911 with either Bearer). So neither CSA nor the aggregator has a conversations list at these paths for any credential: the 401 is the token, but with the right token there is no endpoint. AC #2's condition (a refusing endpoint can work for OST) is false, and AC #3 (remember the endpoint that worked) has nothing to remember: the coordinator agreed to drop both (2026-12-23).
Account kinds: a personal account went straight to the chat service already (is_personal). A government cloud can't sign in to OST at all (commercial authority and authsvc only), so it never reached these requests.
Built (344ad0578): list_chats_data asks the chat service only. Tests: the list tests serve the chat service. Case 1: the chat service failing gives the error as before, and neither CSA nor the aggregator is asked instead, even when they would answer.

Measured (linuxlt, quiet, test1, 2026-12-23 06:40-06:50 UTC; GitHub release test-harness builds: main 65bf1f076, branch 4da4b5d00; 12 rounds ABBA plus a prime each, all counted; ~/.cache/ost-agents/calls/t1010/out/ls-20261223T064010Z): chat list read, median ms from start, main 2759 (IQR 2287-3123) vs branch 1870 (1702-2007); list shown 3366 (3178-3786) vs 2716 (2422-3254); push channel listening 3160 vs 3050. Paired per round: the list is read 657 ms sooner (9 of 12 rounds) and shown 591 ms sooner (8 of 12). In main's 4 debug starts the two refusals took 657-981 ms before the chat service was asked. The same list on both: 493 conversations in 12 pages in all 34 starts.

Acceptance criteria (the coordinator, 2026-12-23): the former #2 and #3 dropped. The probe showed no conversations list behind CSA or the aggregator for any credential (401 to the Skype token, 404 to their own AAD token), so no refusing endpoint can work (former #2) and there is nothing to remember (former #3); the chat service, the only one that answers, is asked alone. Former #4 (tests): the list tests serve the chat service's list (11 mocks moved from CSA, the direct-titles and TUI tests too) and give the same chats, order, unread and hidden state as before; case 1 has the chat service failing (502): the read fails as before and neither dropped endpoint is asked instead. Former #5: the 12 ABBA rounds above (list shown 591 ms sooner, median, 8 of 12 rounds; read 657 ms sooner, 9 of 12).

Record for the PR (2026-12-25, rebased onto main 9c03fecf9 unchanged, range-diff "="): #2's test is the_chat_list_as_teams_lists_it (chat_net_tests.rs; case 1: the chat service failing gives its error, and CSA and the aggregator aren't asked even though they would answer; case 2: asked first and alone, pageSize as asked). Its drills (CSA asked before the chat service; pageSize not the one asked) run before the PR; the final summary follows the PR's CI. Changelog: changelog.d/TASK-1010.changed.md.

Rebased onto main 147b9ce3d (2026-12-26): main's newer blocks of the_chat_list_as_teams_lists_it (block 6, blocks 10-14 and hold_list) mocked and counted CSA for the list; they now serve the chat service's list (SVC_LIST) in the chat-list commit. Clippy clean and the full tests green on this head (6068 run, 0 failed); both drills red as written (CSA asked before the chat service: case 1; pageSize not the one asked: case 2).

Checked on main 07b85002e (calls agent, 2026-12-26): #2 still named the remembered endpoint, dropped on 2026-12-23 with the former #2 and #3; it now says what was tested (the chat service answering and failing), the same evidence as above. Not recorded before: the review finding on the PR that the coverage flows still served the list from CSA. The flows chat, chat-cold, chat-empty, chat_push_apply and files now serve the chat service's list (their routes.json, 7 entries with the away and made phases); the Coverage run on head 6ef252513 (52006792064) passed all 8 flows.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The start's chat list is read from the chat service alone: CSA and the aggregator, which the probe showed have no conversations list for any credential OST holds (401 to the Skype token, 404 to their own AAD token), are no longer asked first. One request instead of three, the same for personal and work accounts. Tests: the_chat_list_as_teams_lists_it serves the chat service's list; case 1 shows neither CSA nor the aggregator is asked even when they would answer, case 2 that the chat service is asked first and alone with the page size asked; both drills red. Measured on linuxlt (12 ABBA rounds): the list read 2759 -> 1870 ms median from start, shown 3366 -> 2716 ms.

The coverage flows (chat, chat-cold, chat-empty, chat_push_apply, files) serve the chat service's list too; Coverage passed all 8 flows.
<!-- SECTION:FINAL_SUMMARY:END -->
