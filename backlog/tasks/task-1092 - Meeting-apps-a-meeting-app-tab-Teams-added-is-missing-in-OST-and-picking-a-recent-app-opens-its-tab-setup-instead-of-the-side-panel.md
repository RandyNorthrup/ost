---
id: TASK-1092
title: >-
  Meeting apps: a meeting app tab Teams added is missing in OST, and picking a
  recent app opens its tab setup instead of the side panel
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-24T10:45:00Z'
updated_date: '2027-01-01T04:40:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found live 2026-12-24 10:33-10:38 UTC (mta slot): Teams desktop 26334.1708.5530.6563 on testpc2 signed in as ost-test2, against OST (harness build eb8dd835, linuxlt) signed in as ost-test2 in the same Meet now ("OST-TEST mta start 102227"), Teams joined with "Add this device".

Teams: Get more apps, Add Polls; then the meeting Apps flyout lists Polls, and picking it opens Polls in the meeting side panel at once (no setup dialog), puts a Polls button on the call bar, and the meeting chat gets a Polls tab (in its tab overflow).

OST in the same meeting after that: the Apps pane lists Polls under recent apps, but its meeting apps stay empty after a reload (the chat's tabs from its thread properties come back as an empty list), so there is no Polls bar button. Picking Polls there opens the tab setup dialog (Polls' configuration page with Back, Save and "Post to the chat about this tab") instead of the side panel. Save was not pressed.

Evidence (local): ~/.cache/ost-agents/meetx/mta/o/teams-polls-pane.png, ost-polls.png, ost-polls-2.png, ost-meeting-tabs.txt, ost-apps-state.txt. The Polls tab was removed in Teams afterwards.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OST lists a meeting app tab that Teams added during the meeting (read where Teams reads it) and shows its call bar button
- [ ] #2 In a chat's meeting or call, picking a recent meeting app with no tab yet opens it as Teams does: in the side panel, with the tab added as Teams adds it, and no setup dialog where Teams shows none
- [x] #3 Tests for both, each with a red drill
- [ ] #4 Live check against Teams desktop in a test meeting
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams' calls when a tab is added and removed, captured 2026-12-24 13:21-13:23 UTC (k620 slot, Teams desktop 26334.1708.5530.6563 on testpc2 as ost-test2, request methods and paths only): Polls added to the meeting chat "Meeting with OST Test 3" (19:meeting_...) through Add a tab:
- POST {mt}/beta/chats/{thread}/apps/entitlements -> 201 (the app into the chat)
- POST {mt}/beta/chats/{thread}/tabs -> 201 (the tab)
- GET {mt}/beta/chats/{thread}/tabs (read back; also GET .../apps/chatentitlements and .../apps/definitionsv2)
- Remove (tab chevron, Remove, confirm "The Polls tab will be permanently removed."): DELETE {mt}/beta/chats/{thread}/tabs/{tabId}
So Teams keeps a meeting chat's added tabs in the middle tier's chat tabs (beta path in this tenant), not in the thread's tab:: properties OST reads.

Built 2026-12-24 on 66b6d9092 (branch task-1092-meeting-app-tabs, 38e3b1380, local): chat_tabs also reads the middle tier's chat tabs (GET {mt}/beta/chats/{thread}/tabs; v1.0 when extensibility.enableConfigurableTabsFromMT) when the thread's extensionDefinitionContainer has a tabs etag or the chat is a meeting's (enableAdminPrePinnedTabsInMeetings, default on); merged as Teams merges them (the thread's first, one per id; the middle tier's webpage-tab, tab-folder and pinned-message-tab left out, and those without an order of 0 or more); a failed read leaves the thread's tabs. Remove on such a tab is DELETE {mt}/beta/chats/{thread}/tabs/{id} (the meeting app's Uninstall on an event too); Rename isn't offered for them (how Teams renames them isn't known).
Evidence: tab_add tests on macmini "BASE OK: 59 ran, 0 failed"; clippy green (ghbuild); drill A (MT read off, directive filter off, etag ignored) RED for a_meeting_chats_tabs_include_the_ones_teams_added_in_the_middle_tier, a_middle_tier_that_fails_leaves_the_threads_tabs_and_a_plain_chat_doesnt_ask_it, a_meeting_chat_or_a_tabs_etag_reads_the_middle_tiers_tabs, the_middle_tiers_tabs_read_as_thread_properties_without_websites_folders_or_pins (4 of 59); drill B (MT first in the merge, Remove always through the thread, failed read an error) RED for a_chats_tabs_merge_the_threads_first_one_per_id_in_order, a_middle_tier_that_fails_leaves..., a_meeting_chats_tabs_include... (3 of 59). #1 stays open until the live check shows the call bar button; #2 needs the capture of Teams picking Polls under More, Apps (18:00 slot).

Live, 2026-12-24 18:00–18:39 UTC slot (meetx; Teams desktop 26334 on testpc2 as ost-test2; OST harness build of 4bb80f383 on main 66b6d9092, sha256 0882cf79d1bf…, on linuxlt as ost-test2, profile meetx2):
- #1 evidence: in the test meeting chat "Meeting with OST Test 3" (19:meeting_ZjE0YjRh…), Teams picked Polls under More > Apps (18:11:26). OST then listed the chat's tabs as [tab::6873a343… "OST-TEST site 1092b" Website (the thread's, added by OST), 0cecb493-5081-497d-81c4-75612ec859a1 "Polls" Extension, meeting_side_panel true] — the same two, same ids, as Teams' own strip (data-tid tab-item-tab::6873a343… and tab-item-0cecb493…). OST joined the meeting (muted, camera off, no audio) and its call bar showed the Polls button (callWindow.meetingAppTabs = ["Polls"]; screenshot ~/.cache/ost-agents/meetx/s1800/o/t1092-bar.png).
- Remove, live: OST removed Polls (channelTabChange remove, bare GUID: the middle tier's DELETE), ok; Teams re-read GET {mt}/beta/chats/{thread}/tabs at once (18:20:52) and its strip dropped Polls; OST's bar dropped the button. OST then removed both of its website tabs (tab::, thread properties), ok; Teams' strip back to Chat, Shared, Recap, Meeting Whiteboard.
- The ids (coordinator's question): Teams' GET {mt}/beta/chats/{thread}/tabs answer right after the removal held 0 tabs while the thread's website tab tab::6873a343… was still there: the middle tier doesn't return the thread's tabs, under a bare GUID or otherwise. (Only id, directive and appId were kept from the answer, in memory.)
- #2, what Teams does (capture, methods and paths only): picking Polls (recent, already in the chat) → POST {mt}/beta/chats/{thread}/tabs 201 (18:11:26.9) → GET {mt}/beta/chats/{thread}/tabs 200 → GET {mt}/beta/users/apps/activityv2 → the app's content page (forms.office.com/Pages/TeamsMeetingPollPage.aspx) in the meeting's side panel ("You will be sharing content from Polls"). No setup page, no dialog. ~/.cache/ost-agents/meetx/s1800/o/t1092-pick-netcap.txt
- Timing (OST's "chat tabs" log line, 18 reads, 18:02–18:21): the thread's 111–374 ms (median ~175); the middle tier's 219–950 ms (median ~350; 10 of 18 over 300 ms). Over the coordinator's ~300 ms line: the strip is to show the thread's tabs first and add the middle tier's when they come. ~/.cache/ost-agents/meetx/s1800/o/t1092-timing.txt
- Left in the tenant: Polls stays installed in that meeting chat ("added for everyone in the meeting"; its tab is gone). The leftovers line in the brief covers it.
Built so far (#953): the middle tier's tabs read where Teams reads them and merged in Teams' order, removal by the middle tier's DELETE, the thread's tabs shown before the middle tier answers, and late answers dropped per slot (#1, live 2026-12-24). Left for a PR of its own: #2, picking a recent meeting app as Teams does (POST {mt}/beta/chats/{thread}/tabs, GET the tabs, the app's page in the side panel, no setup page).

Settings on a middle-tier tab (2026-12-24, after Codex's review of #953): OST no longer offers it, because saving writes the thread's property and these tabs have none. Whether Teams offers Settings on such a tab was not seen (the live slots captured Polls' menus only in OST). If Teams offers it, saving needs Teams' update call for a middle-tier tab, likely PATCH or PUT {mt}/beta/chats/{thread}/tabs/{id} with the new configuration; that call hasn't been captured. That would be a parity gap for later, not part of #953.

Picking an app without setup (2026-12-27, for the PR with #2 and #3). Criterion 2 is about a chat's meeting or call. A channel meeting keeps what it did before: Teams adds that tab at another address, which OST doesn't use yet.

What Teams 26334 does, read in its code, beside the capture of 2026-12-24:
- An app one of whose own tabs is a meeting side panel in the chat's scope is never set up, also when it has a setup page.
- Teams reads the chat's tabs first and opens the app's tab only if it was added without setup. A tab whose directive is extension-tab was set up and isn't looked at: the app gets a second one. This was not seen live.
- POST {mt}/beta/chats/{thread}/tabs has the app's id, an order after the last tab's and its name. An errorCode in a 2xx is a failure. "duplicateid" and "conflict" show nothing. Any other failure shows "Something went wrong" and "We couldn't save your tab. Please try again".

What OST does now:
- api::tab_add::open_app_tab does the same, one pick at a time, and only in the sign-in the app was picked in. A tab the service took, or may have taken (a lost answer), is looked for first and never added twice.
- The page opens after the read that has the tab. If that read fails, or doesn't have the tab yet, the app's own page opens and the call bar's button comes with a later read.
- An app the organization blocks sends nothing and says so.
- A meeting in a channel with an old @thread.skype id counts as a channel's.

Tests: tab_add_net_tests.rs (the picked_app and pick tests), backend_app_host.rs (tests), tst_meeting_app_pick.qml with the real call window.

For the live check (#4): which directive the service gives a tab that was added without setup, and what Teams' call bar shows when an app has both kinds of tab.

Live in Teams, 2027-01-01 04:12–04:20 UTC (slot s1092t: Teams desktop 26334.1708.5530.6563 on winpc as OST Test 1, alone in a Meet now; OST was not running; requests read without tokens or ids of people):
- Polls picked under Apps with no tab in the chat: POST {mt}/beta/chats/{thread}/tabs with the app's id, order 110000 and optimisticName, nothing else, → 201 with directive null, entityId "TeamsMeetingPollPage" and the page's address filled in by the service; then GET the tabs. Polls opens at the side at once, no setup dialog, and the call bar has a Polls button (under More in that narrow window).
- Polls added through the chat's "Add a tab" sends the same request, without a setup dialog either. Picking Polls under Apps with that tab there sends nothing and opens the tab that is there: no second one.
- Remove: DELETE {mt}/beta/chats/{thread}/tabs/{id} → 204, and the list was empty after each.
OST beside it: api::tab_add sends the same three keys and also takes a tab without a directive for one added without setup (is_static). That is read in the code, not seen live in OST.
Not seen: a tab that was set up (directive "extension-tab") beside one that wasn't. Neither way of adding set Polls up, so it can't be made with Polls; no app is known to do it, and by Teams' code (above) none with a side panel of its own is set up any more. Such a tab could be left from an older Teams, or from OST before #1188.
So the first open question under "For the live check (#4)" is answered (no directive), the second isn't.
Criteria: #2 and #4 stay open for OST itself in a real meeting, not checked live; that needs OST signed in, and the poll page (Microsoft Forms) in OST's side panel stays unproven until then. #3 is met: the drills for the tabs Teams added are above, those for the picked app in #1188 ("each new behaviour with a red drill").
Evidence (local): ~/.cache/ost-agents/meetx/s1092t/s1092t/out (net-hand.jsonl, hand.log, leg1-apps.png, leg1-polls.png, leg1-more.png, leg2b-polls.png).
<!-- SECTION:NOTES:END -->
