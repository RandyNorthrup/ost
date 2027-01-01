---
id: TASK-1188
title: An answer asked for the account before isn't shown to the next
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-26T03:19:00Z'
updated_date: '2027-01-01T01:36:00Z'
labels:
  - accounts
  - start
dependencies:
  - TASK-0909
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since TASK-1153 another account's sign-in restarts OST, so within one process an account's views go only at a refused sign-in or at sign-out: the sign-in page comes, then either the same account's load or the restart. A read asked before that can come back after it: Quick views (Mentions, Saved, Followed and the others) take the answer of channel_action whatever happened since, so an answer still on its way shows the account's rows again behind the sign-in page, or after the same account signs in again before its own read. The raw answers the views keep for the identity masking (channel_result_raw, and Find in chat's and the search page's ones to be checked) aren't emptied with the views either, and a masking change publishes them again. Nothing asked for or kept before a refused sign-in or sign-out is published after it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a refusal with something loaded or shown, OST restarts into the sign-in page, with the reason shown there; a policy refusal too (refuse_by_policy leaves the views up today: what is on the screen then is read and written down first)
- [ ] #2 With a call we have (has_call(), the one rule from #1036): the views are emptied at once as today, and the restart comes when the last call has ended; a clip being rendered, a recording being saved and a user's download are waited for the same way, the window showing the sign-in page meanwhile
- [x] #3 At most one restart per refusal, and none when nothing was loaded: the new process starts at the sign-in page without loading anything; a test with the refusal still standing sees exactly one restart
- [x] #4 Typed text is in the drafts before the restart and comes back only for the same account
- [ ] #5 A window shown at the refusal is shown again; a hidden or tray one stays hidden with one notification; notifications already shown are closed before the exit
- [x] #6 The policy's reason goes to the new process through the environment or a 0600 file, never the command line, and never holds a token; the restart is #1036's own, no second way
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read what a policy refusal leaves on the screen (refuse_by_policy) and note it.
2. The refusal restart on #1036's restart code: a reason carried to the new process (env or 0600 file), which starts at the sign-in page without loading; once per refusal.
3. A call we have, a clip render, a recording save and user downloads hold the restart until they end; the views are emptied at once meanwhile.
4. Drafts saved before; tray start shows the window; notifications closed before the exit.
5. Tests: one restart with the refusal still standing, none with nothing loaded, the wait for a call; drills for each.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the account-change sweep on TASK-0909's #976 (2026-12-26, all QML files with typed text, read one by one):
- Feeds the account change doesn't empty (forget_shown_account empties only the chats, messages, current chat, Activity and thread windows): teams, folders, communities, reminders, contacts, people, new-chat people, a chat's members, custom emoji, fun results, the search page, search suggestions, settings, the profile card, the app store's, and the calendar, calls and files backends.
- Main-window views that show rows from them after the change, until their next read: the chat list's teams and channels tree, folders, communities, reminders and followed threads (and its typed filter); the title bar's search text, pills, suggestions, top people and history; Search (query, filters, preview, results); Settings (with the out-of-office texts and copied people lists); Your teams and Join a team; Manage team and Manage channel with their members, pending requests and tags (reset only when a chat was open, by the current chat changing); the Store and Manage apps; the app bar's entries; People (work and personal); Calls with its dial pane and priority contacts; Meet; Meeting recaps; Events; OneDrive with its details and preview; Downloads; Discover; every main-window app page (loaded as the account before).
- The masking's forget at the change doesn't move maskingGeneration, so what reacts to it (Meeting recaps, the popups that close on masking) doesn't.
- Unsure: Find in chat's From list while its pane is hidden; a security key's PIN prompt in a main-window app page.
Another account signing in sees none of this once OST restarts for it; until then, and behind a refused sign-in's page, these are the account before's, and any answer still on its way fills them again.

Things that go on by themselves after an account change (checked 2026-12-26; the work location dialog and the Files tab's upload queue were fixed with #976):
- Main.qml saveAsDialog (a native dialog the popup closer doesn't reach): its queued requests and an answer given after the change run FilesBackend's pending_saves (a drive, file or clip download) with the next account's sign-in, into the folder picked. pending_saves and the QML queue aren't emptied at the change. Fix: empty both at accountGone (a later answer then finds nothing, save_as_answer returns).
- DiscoverView.pendingPrefs: the answer to the head after the change sends the next queued Discover preference (hide or show an author or channel) with the next account's sign-in. Fix: empty it at accountGone (a later answer then finds no head).
- WebApp.pendingPermissions: a page's permission request waiting for the app's facts is decided by the next account's facts, and granted to the page the account before loaded, if that page still lives. Fix: deny them at accountGone.
- ChatBackend's attach_uploads, keyed by chat and path only: an upload the account before started finishes with its sign-in, and its record (a link to its OneDrive file) stays. The next account attaching the same file in the same chat (a group chat both are in) gets that record and sends it. Fix: empty the store at the change, or key it by account too.
- CloudAttach.pending: no gap found. Its cards are kept per chat when the box leaves the chat and KeptBoxes forgets them all when the account changes; a read answered after finds no card (placeOf is null). Conversation, NewChat and PostThread pendingFiles likewise: the box's files go with KeptBoxes, NewChat and PostThread's windows close at accountGone; what stays is the backend's attach_uploads above.

Cut down (coordinator, 2026-12-26): since TASK-1153 another account's sign-in restarts OST, so #1-#4 hold for the refused sign-in and sign-out window alone. The former #5 (a finished attach upload of the account before reused by the next one) doesn't arise any more: the finished uploads are kept in memory and go with the process at the restart, and the same account signing in again after a refusal may reuse its own.

State check 2026-12-26 (main da5220d81): decided (coordinator, 2026-12-26 10:20 UTC): a refusal restarts OST into the sign-in page instead of every late answer being checked. Criteria #1-#4 before (an account counter checked by each read, the kept answers emptied) replaced by #1-#6 above.
- Why: an audit of the 234 places a backend takes its Qt thread (backend_chat, backend_qobject, backend, backend_files, backend_calendar, backend_settings, backend_app_host) found 131 reads to check, 28 with their own checks of which none covers a refusal, about a dozen whose answers also reset a running or busy mark, 6 long-lived loops, and more the checks couldn't reach: message loads writing the kept pages from their background task, typing and other views not emptied, live meetings' roster subscriptions never left, room mode with no stop, work-location detection left on, a scheduled window's rows. A restart covers all of them.
- The checked-reads work is kept as a patch (~/.cache/ost-agents/compose/t1188/wip-a3873099d.patch, the compose agent's), not a branch.
- What a restart doesn't cover: the server's subscriptions (presence endpoint, Trouter and call registrations, roster subscriptions) run out there by themselves; the web profile's cookies are the same account's; the kept files on disk are shown only to their own account; the time until the restart (a call's end) keeps today's emptying.
- Order: after the drafts fix and the tests/teardown PR (its 'end every call' is what #2 waits on); code only once #1036 is on main.

AC #5 reworded (coordinator, 2026-12-26): a window shown at the refusal is shown again, not raised and not given the focus; a hidden or tray one stays hidden while a tray (a StatusNotifierItem host) can bring it back, else it is shown; minimised starts minimised on X11, and counts as shown on Wayland, which can't tell. The new process shows one notification in Teams' words ("Your account needs attention" / "Open Teams for more info.", OST for Teams) for a window not seen (hidden or minimised); a click shows the window, and it is withdrawn once somebody has signed in. Source: Teams 26334's own strings and the way it shows them (a banner for the sign-in request, a notification when interaction is needed), read locally.

Teams' learn-more link on the refused sign-in's page is left out for now. Its setting is on by default in Teams' own configuration, so Teams very likely shows the link. One reading of the setting in a Teams slot decides; that is a small follow-up.

Built so far (#1074, 17c7f66cd; CI green, Coverage passed with 1734 app lines, Codex clean): a refusal of any kind (the ended refresh token, a renewal that needs you, the organization's policy) goes one way, refused(): drafts saved and sealed, the account's views and notifications gone, the sign-in page with the reason in Teams' words, then one restart through #1036's own exec once nothing holds it (a call we have, a clip render, a recording save, downloads, uploads, the outbox's send, messages on their way outside it, each with its limit). The reason and the window go to the new process as codes only in OST_RESTART_REASON, taken out of the environment first thing.
- Ticked by tests: #3 (a_refusal_restarts_only_once_an_account_was_loaded, a_refusal_goes_one_way_and_restarts_once_nothing_holds_it, a_refusals_restart_restarts_again_only_after_a_finished_load, a_refusals_drop_leaves_a_sign_in_stored_since); #4 (backend_helper_tests: a message given back while the restart waits is in its drafts file after it, one of A's after B's sign-in or a sign-out goes nowhere, the same account signing in again gets it back); #6 (a_restarts_reason_is_codes_only_and_reads_back; the audio-start CI case hands the whole value on).
- #2's holds are tested (what_holds_a_refusals_restart, every_download_upload_clip_and_recording_holds_the_restart, a_download_holds_the_restart_until_it_has_run, every_way_a_message_leaves_its_box_goes_through_the_outbox_or_holds_the_restart), with drills W1 and W2 red in cloud run box9 and W4 and W5 red in run 1188w. Drill W3 (a writer's call unwrapped) stayed green: the scan every_file_written_for_the_person_holds_the_restart counted parentheses inside strings and comments. Its fix is the next PR (W3 and W6 red in run scan1188); all 15 writer calls were checked wrapped by hand meanwhile.
- Open: #1, the sign-in page during #2's wait, and #5 are seen only live (the restart into the sign-in page with its reason, the window coming back as it was, the notification): a look of its own, to be booked (a refusal brought about with the harness's refusesession in a test build, on a desktop with a tray and notifications). A policy refusal goes through the same refused() (tested); its page is seen live only when a policy refuses.

Built so far (#1133), tests only: the scan every_file_written_for_the_person_holds_the_restart (which drill W3 above didn't turn red) reads the code alone: strings, character literals and comments are blanked, and a writer's call counts as wrapped only while one of the parentheses open around it is account_restart::download's or download_now's. A test of its own, the_restart_scan_reads_only_code, covers each kind of literal and comment.
- Cloud run on the branch's code: clippy and build clean, account_restart:: 25 passed. Drill W3 (the folder ZIP's call unwrapped) and W6 (the same call after an opener closed earlier on its line) are red only at the scan, naming backend_files.rs:1320; drill S1 (the blanking off) is red only at the new test. CI green at 57410b37c.
- All 15 writer calls in the desktop's sources are wrapped, so the app doesn't change. #1, #2 and #5 stay open as above.

#1, #2 and #5 not checked live: needs OST signed in to a test account. They stay open, and the look described above is not planned any more.
<!-- SECTION:NOTES:END -->
