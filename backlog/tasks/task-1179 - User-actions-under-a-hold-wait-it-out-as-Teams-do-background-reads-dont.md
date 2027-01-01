---
id: TASK-1179
title: User actions under a hold wait it out as Teams' do, background reads don't
status: Done
assignee:
  - '@meetx-agent'
created_date: '2026-12-26T00:10:00Z'
updated_date: '2026-12-31T12:40:00Z'
labels:
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's chat-service transport retries every call after a 429: its retry policy (web worker inner~4, ECS ChatService defaults) treats THROTTLED as always retryable, up to maxRetryCount 4, each wait max(Retry-After, min(300 s, 1 s x 2^n)). OST's client::chat_gate (TASK-0728) refuses a chat_* call at once when more than 2 s of a hold are left, which is right for background reads (it protects the service and the gate's waiters) but makes a person's own action fail where Teams' goes through: a reaction, a message's edit or delete, a pin, a rename, mark unread, a member change. Only message sends have their own retry (the outbox). Seen 2026-12-25: a 180 s hold refused a scheduled message's cancel (that one is covered by the wait built for it in its own task; this task reuses the same helper for the rest).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A person's own chat-service actions wait out a hold (up to Teams' 4 tries, each max(Retry-After, backoff)) through the one wait helper, instead of being refused at once; background reads keep being refused as TASK-0728 has them
- [x] #2 While an action waits, its place in the UI says so (as Teams shows it, read from the bundle first); a final failure says so where the action was made
- [x] #3 A wait ends early at quit, sign-out or an account change, and the action never runs with another account's client
- [x] #4 Tests with a 429 then 200 for each action kind (one request reaches the server once), red-drilled
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One wrapper at the desktop call site (the API functions stay single-try, so the CLI and their tests keep their behaviour): a person's chat-service action goes through client::user_action::run (TASK-1178's helper: a hold waited out, a 429 asked again up to 4 times, each max(Retry-After, 1 s doubling up to 300 s)); only a real 429 is asked again, never a timeout or a 5xx (it may have gone through: a forward or a member change would happen twice).
2. Each try takes the sign-in as it is then and only if it is still the action's account; the wait ends at a new sign-in session (sign-out, another account). Background reads keep chat_gate's refusal (TASK-0728).
3. Actions: reactions, a message's edit, delete and undelete, pin, mark unread, save, follow, a chat's rename, mute, hide, leave, clear history, member add and remove, forward, a chat request's answer.
4. Words as Teams 26334's: while an edit or delete waits on a hold, the message's status says "Retrying... You've reached the current limit. Please wait a moment." ("Retrying..." otherwise); Teams shows nothing while a reaction, pin, rename, unread or member change waits, so OST neither; a final failure is said where the action was made (Teams' failure words).
5. Quit (tray Quit, SIGTERM/SIGINT/SIGHUP, log-out, and the restart for another account, which goes through the same teardown): no dialog, no last try. Actions still waiting are written as a note per account (0600: kind, chat, time, a short piece of the message; an edit's new text in full), a desktop notification is tried, and the next start of that same account shows once "These changes weren't saved: ..." with the chats to open. A sign-out ends the waits the same way.
6. Tests: a 429 then 200 for each action kind (one request reaches the server once); a 500 then 200 and a timeout: one request, the error returned; a wait ended by a sign-out or the restart writes the note under the old account; the next start of that account shows it once, another account's doesn't. Red drills.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: the code for all four criteria (desktop/src/user_actions.rs, the chat's actions in backend_chat.rs).
- #1: every own chat action goes through client::user_action::run, up to 4 tries after a 429. a_persons_actions_wait_out_a_hold checks each of the 24 call sites in the source; background reads are unchanged.
- #2: an edit, a delete or an undone delete says "Retrying..." on its message; Teams shows nothing for the other kinds while they wait, so OST doesn't either (read from the bundle, not compared live).
- #3: another_accounts_sign_in_stops_it_and_the_switch_counts_it: no request with the other sign-in. A quit leaves the action in the profile's owner-only file, and the next start of that account says it once.
- #4: each_kind_waits_out_a_429_and_goes_through runs a 429, then a 200 for five kinds (delete, rename, mute, pin, reaction), and a_failure_that_isnt_a_hold_is_one_request a 500 and a dropped connection. Still open: the same run for the other kinds, an edit first of all.
- Red drills: 18, each red at the assertion written down before the run.

- Forward, still open (goes with #4's follow-up): the chat it goes to is picked before the wait (picked_conversation, backend.rs), so forwarding to people picked by name (not to a chat) still fails at once during a hold, with "Failed to forward". A real 429 on creating the group chat means none was made, so that can be asked again; a dropped connection or a 5xx can't. The search for an existing group chat has to wait too: a chat whose members can't be read is skipped now, and a wait on the creation alone could then make a second group with the same people.
- After Codex's review of #1155 (2026-12-27): a first try that had to wait, for its turn or for the hold, makes its client when it goes; the one made at the press is used only when the action goes at once, because its token can lapse in the wait (a_first_try_after_a_wait_takes_the_sign_in_as_it_is_then). Your recent reactions, one list the service replaces whole, are written one at a time, and an earlier press's list never after a later one's (RecentWrites, a_recent_list_is_never_replaced_by_an_earlier_one).
- After the review's second round (2026-12-27): (1) a request that carries a time carries the press's, at every try: a removed history's cutoff, a hidden chat's time, a message marked unread, and the start of the past days' history shared with added people. It was the request's, so a message that came during the wait was removed or hidden with the rest (a_message_that_comes_while_a_removal_waits_stays, every_try_carries_the_time_of_the_press). (2) An edit left waiting is taken for saved only when no other edit of its message was under way at its press and the message reads as the edit leaves it in all the view shows, not its words alone (a_second_edit_isnt_taken_for_saved_by_the_first, an_edits_print_is_of_more_than_its_words); a file, a Loop component or a clip added or taken out can't be told, so it "may not have been saved" and the text comes back. A reaction is told by its skin tone too.
- Looked through for the same, nothing to change: pins read the chat's list again at each try; save, follow, mute, rename, a thread's read position, a request's answer, removing someone, leaving, a removed preview and a forward send what was chosen at the press and no time; a reaction and an edit carry the request's own time, which only says when it was made. A delete and an undone delete are told by the message's state, which is what was wanted whoever made it.
- For criterion 4's live check: read an edited message back from the real service and compare its print with the one kept at the press (shown_print, edited_print). The tests' service gives the sent HTML back unchanged. If the real one rewrites it in a way the view doesn't even out, an edit that was saved always reads as "may not have been saved" and its text comes back: safe, but wrong each time. No recorded read-back of an edit is at hand to tell.
- Joined with TASK-0883 (#1146): a press adds only its own emoticon to the Recent list the service has, so RecentWrites no longer leaves an earlier press's save out. It keeps each press until its emoticon is in the list and puts in all that are missing, with those pressed after them, in the order of the presses: also when an earlier one's reaction waited, or its save failed (every_emoticon_pressed_gets_into_recent_in_the_order_of_the_presses, a_recent_emoticon_not_saved_goes_with_the_next). Kept in memory, for the same sign-in only: one not saved when OST quits isn't in the list, though its reaction stands.

- At a sign-out and at another account's sign-in the waiting actions go through the one list of TASK-0967 (forget_what_is_held), which hands them back so that the notice counts them; its test has an action and its file (what_a_run_holds_of_its_account_goes_from_memory_and_disk). teams-cli logout names the files itself and had left out user-actions.json, scheduled-cancels.json and account.json: they stayed until OST's next start. All are on its list, and teams_cli_logout_removes_every_state_file_a_sign_out_does ties the two lists together. PRIVACY.md and docs/security/data-flows.md name the three files.
- Criterion 4 stays open: the 429-then-200 run for the other kinds, and the live check of an edit's print.

- Criterion 4's runs (2026-12-28): each of the 20 kinds of waiting action, in 25 calls, meets a 429 and then a 200 through the real calls (each_kind_waits_out_a_429_and_goes_through). It waits what the service asked (3 s in the tests, never less), says once that it waits, and sends what it should: every request the service took goes out once, the refused one twice. A new kind can't be left out (every_kind_of_action_is_tried reads the list of kinds in user_actions.rs).
- Two faults found that way and mended. (1) An edit of a post that is in other channels too went again after 1 s, whatever the service had asked: the cross-post call dropped its Retry-After (cross_post_calls_report_csas_refusal has it now). (2) For a forward to people picked by name, finding or making their group chat stood outside the wait: a hold there failed the forward at once, or made a second group of the same people, because a group whose members couldn't be read was passed over. Such a refusal now ends the search, the forward waits it out, and a group it made is kept for the next try (a_forward_to_people_makes_no_second_group: their group there with its members held, and no group with the new one held; the forward itself held in both). The same search finds the group for a call to several people and for sharing an app's card or a file: there a refusal is shown as an error, as before, and makes no second group either.
- Runs in the cloud: clippy clean, all 1756 desktop unit tests and 160 engine tests green. Drills, each red only where it was expected: the asked wait dropped (the post's edit again after 1.0 s); a refusal no longer told as one (a plain edit fails at once, and a second group is made); an action sent once more after its success (an undone delete three times, a forward's group twice).
- A work account's answer to a chat request goes to the middle tier, not the chat service. Teams 26334 fails a 429 there at once, and so does OST: nothing to wait out. What Teams does there after a lost connection is a task of its own.
- Criterion 4 stays open for one thing: an edited message read back from the real service and compared with the print kept at the press.

- An edited message read back from the real service (2026-12-31, OST Test 3's own notes, today's engine; both messages deleted afterwards and read as gone): eight edits, each print made at the press compared with the one of the message as read. Six were the same: a mention with a custom emoji, an emoticon, a link, code, a quote, and an edit with a delivery option. Two weren't: a list, and a plain edit with a line break under a kept quote. Both were saved as sent; the service writes line breaks of its own into the HTML, inside a list's items and after a <br> too, and the print counted them. So such an edit whose answer was lost always read as "may not have been saved", and its text came back.
- Mended in shown_print (evened, src/api/messages.rs): spaces and line breaks that show nothing don't count, as HTML collapses them; the text of a code block and hard spaces do. Only the comparison changed, not what is shown or sent. The service's two replies are the test's data (an_edit_reads_as_saved_with_the_services_own_line_breaks); the eight edits weren't sent again after the change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A person's own changes in a chat (a reaction, an edit or a delete, pin, save, follow, rename, mute, hide, leave, members, forwarding) wait out a "too many requests" pause of the chat service and then go, in the order they were made, instead of failing at once.

- **Waiting:** up to 4 tries after a 429, each after what the service asked. A timeout or a 5xx isn't asked again, because the change may have gone through. An edit or a delete says "Retrying..." on its message; Teams shows nothing for the other kinds, so OST doesn't either.
- **Quit, sign-out, another account:** the wait ends, and no action goes with another account's sign-in. What was left is said once at that account's next start, as not saved or maybe not saved, read from the message first; an edit's text comes back.
- **Told as saved:** an edit whose answer was lost counts as saved when the message reads as the edit leaves it. Line breaks the service adds between the tags don't count.

Tests: each of the 20 kinds meets a 429 and then a 200 through the real calls; a 500 and a dropped connection are one request; the read-back uses two replies recorded from the service. Red drills for each part are named in the notes.
<!-- SECTION:FINAL_SUMMARY:END -->
