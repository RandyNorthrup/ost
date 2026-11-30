---
id: TASK-0372
title: >-
  Files and Store leftovers as Teams: quick-start chat rule, Open-only dialog,
  Tiles folder marks, Ask a question setup, Home loop rows
status: Done
assignee:
  - '@tfsJ'
created_date: '2026-11-27T21:01:00Z'
updated_date: '2026-11-30T05:21:00Z'
labels:
  - desktop
  - files
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from TASK-0358 (PR #50). Left different or unverified: the Store quick-start dialog lists some chats Teams leaves out (Teams' rule unknown); the short Open-only quick-start dialog was never opened live; folder people/link marks are missing in Tiles view; OneDrive's knowledge-agent setup step for Copilot Ask a question is skipped; Teams' Home lists a loop_loopThread row OST leaves out.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The quick-start dialog's chat list follows Teams' rule (researched and documented) and matches Teams for the same account
- [x] #2 The Open-only quick-start dialog (personal-scope-only app) is checked live against Teams
- [x] #3 Shared folders and shortcuts show Teams' marks in Tiles view too
- [x] #4 Copilot Ask a question goes through OneDrive's knowledge-agent setup when Teams does
- [x] #5 Files Home lists Loop thread rows (loop_loopThread) as Teams does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research each leftover in Teams desktop (testpc1, ost-test1: UI Automation, read only) and in Teams' and OneDrive's own bundles (Teams package hashed-assets, OneDrive CDN bundles 2026-11-13.013).
2. AC1: port Teams' appInstallOptions chat rule (shared worker 40799/80647, dialog zd) to ContextlessDialog; compare with Teams' Power BI list.
3. AC2: open Avatars (personal only) in Teams and OST; match the short layout.
4. AC3: FolderCover signal and shortcut badge in Tiles.
5. AC4: trace OneDrive's knowledge agent flow for Ask a question; implement or document.
6. AC5: merge GetRecentFiles?top=40 into Home as OneDrive's RecentDataManager does.
7. Tests, build, live checks on linuxlt beside testpc1, PR with TASK-0359.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (2026-11-27): Teams package hashed-assets copied from testpc1 (26304.1207) and OneDrive CDN bundles odsp-web-prod_2026-11-13.013 (URLs from testpc1's WebView2 cache); Teams desktop on testpc1 (ost-test1) driven read-only with UI Automation (no CDP there); the knowledge agent flow from the winpc capture of 2026-11-26.
- AC1: the dialog's chats come from shared worker 40799 (enableAppDetailsConversationsManager on): conversations through 80647 Q9 and `we`, then the dialog's `zd` drops meeting chats. Against Teams' Power BI list (12 chats) OST had OST TEST 348 ×3 (chats you left), Just me (a `cfet` thread), Workflows (a bot 1:1 whose bot shows only as 28: sender/addedBy) too many and OST Personal 2 (Teams free 1:1, kept by Teams) missing. Fixed: unlisted, cfet (read where OST reads a thread), bot 1:1s left out; the 19:uni01_ exclusion dropped.
- AC2: Avatars (personal only) opens Teams' short dialog: 620 tall, "Let's go" 54 lower (286.8), Open at 388.3; OST matches; icon corners now take the band's shade.
- AC3: Tiles: People glyph and 20 px shortcut badge (FolderCover signal / shortcutTileOverlay), Shortcuts folder blue with its building, measured beside Teams' Tiles on testpc1.
- AC4: Teams sends updateKnowledgeAgentState only together with OneDrive's knowledge agent tools runtime (registerRemoteTools, execute_plan run in a sandbox against ~100 code-mode primitives). Not built here: TASK-0379 (follow-up).
- AC5: Home = GetRecentFiles?top=40 (prefer useSmartCache, filetypes) + DeltaSync, by Id (RecentDataManager). Live: OST's Home rows now equal Teams' on testpc1 (both loop_loopThread rows, both Highlights rows, in order, with Location and Owner).

- Live re-check with the final build (linuxlt, ost-test1, 2026-11-27): Power BI's quick start lists Teams' twelve chats in Teams' order plus "OST large chat test", which Teams leaves out for a reason not found (54 members of the tenant, last message 11-15, shown in Teams' chat list; likely Teams' local store). AC#1 stays open for it.
- AC#4 left open: TASK-0379 holds the knowledge agent tools runtime it needs.
- Tests: recent_files, drive::tests, chat::bot_chat_tests, app_places (19 passed, on linuxlt).

- Codex review: cfet marks are now read for every group chat the quick start may list (appPlaceChats → api::cfet_threads), not only for untitled chats; live: only "Just me" marked. Favorites: unplaced favorites resolve by address and unfavorite by their listed SharePoint ids.
- Agent build (GitHub Actions) of 46bff52: api:: tests 590 passed.

Built so far: PR #78 (merged 2026-11-27) built AC #2 (Open-only quick-start dialog, verified against Teams with Avatars), AC #3 (Tiles view people/shortcut marks), AC #5 (Home merges Teams' second recent-files request, so loop_loopThread and recap rows match Teams). Open: AC #1 (Store quick-start chat list: Teams' rule applied, but OST still shows 'OST large chat test' that Teams leaves out; likely Teams' local chat cache) and AC #4 (Copilot Ask a question knowledge-agent setup needs OneDrive's agent tools first, TASK-0379).

- AC#1 (tfsJ, 2026-11-29): researched in Teams web as ost-test1 (own headless Chrome on linuxlt, read-only logpoints in Teams' worker and page code). Teams' resolver does return "OST large chat test" (13 chats; appInstallOptionChatLimit 1000; not external; membersLimited 3). The picker's section component `oo` (module 571721) caps every kind at 12 places (`slice(0,12)`), so the 13th chat is cut; a search for "OST" shows it. Documented with the rest of the section rule in docs/spec/store.md §9.
- Built: View more and search lists capped at 12; View more always shown; while searching, "Channels"/"Chats"/"Meetings" headings, 12 rows, no View more, scope pills (measured), and the places that can't take the app in their own "Can't add to the following channels/meetings" section (hidden without a search, as Teams); the place picked when a view opened listed first (bubbled option); powerbar chats for searches of more than three letters (api::autosuggest::app_places_fetch / app_place_hits, events request appPlaceSearch).
- Not copied: Teams web repeating a chat a powerbar suggestion found again; the "Preferred" badge and section order by the app's defaultInstallScope (no app with one checked live).
- AC#4 stays open: Copilot Ask a question through OneDrive's knowledge-agent setup belongs to TASK-0379 (its own agent).

- Live (2026-11-29, Power BI, ost-test1; OST on linuxlt with --quick-start-test=Power~BI beside Teams web in headless Chrome): chats' View more = Teams' 12 in Teams' order (no "OST large chat test"); search "OST" = OST Personal 2, OST Test 3, OST Test 2, OST group test, OST large chat test in both; with the Chats pill the same five; "Test 2" = OST Test 3, OST Test 2, OST group test, OST large chat test in both. Pills measured and matched (16 under the search, 24 tall, 8 apart).
- Still different (not AC#1): channel order (Teams' last-read order differed between the two clients at the time), the meetings list (calendar loading/time), and searches where Teams adds local go-to suggestions from its IndexedDB store ("Just me" adds "Customer feedback" in Teams). Documented in docs/spec/store.md §9.

Built so far (updated 2026-11-29): ACs 1, 2, 3, 5 built (PR #78 and the TASK-0372 AC#1 PR). Open: AC #4 only, which waits for OneDrive's knowledge-agent tools runtime in TASK-0379 (that task's agent owns it).

- AC #4 (t379b, 2026-11-30, with TASK-0379): Ask a question now goes through OneDrive's knowledge-agent setup as in Teams. The pane is signed in to your OneDrive's host as Teams' frames are, so chat.aspx has your page context (isKnowledgeAgentEnabled true for ost-test1). Then configure isKnowledgeAgent, updateKnowledgeAgentState, registerRemoteTools (execute_plan in the registered list), and Copilot's plans run in OST's sandbox. Live on linuxlt beside Teams desktop (testpc1) and Teams web: both clients' hosts receive and run execute_plan for the same question.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
All five criteria are met. ACs 1, 2, 3 and 5 were built in PR #78 and the TASK-0372 AC#1 PR. AC #4 (Copilot Ask a question goes through OneDrive's knowledge-agent setup when Teams does) landed with TASK-0379 (PR #110): OST registers the knowledge-agent tools as Teams does, signs the chat page in to OneDrive, and runs Copilot's execute_plan in its sandbox, checked live beside Teams web.
<!-- SECTION:FINAL_SUMMARY:END -->
