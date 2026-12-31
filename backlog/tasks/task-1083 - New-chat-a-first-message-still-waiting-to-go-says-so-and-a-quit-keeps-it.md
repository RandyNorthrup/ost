---
id: TASK-1083
title: 'New chat: a first message still waiting to go says so, and a quit keeps it'
status: In Progress
assignee:
  - '@finisher-agent'
created_date: '2026-12-24T07:06:00Z'
updated_date: '2026-12-31T12:10:00Z'
labels:
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A New chat form's second and later messages wait in Main's in-memory queue for the chat's box (Conversation.sendKept): one with a clip until the box holds nothing of yours, the others while you write in the box. Nothing on screen says that a message you already pressed Send on hasn't gone, and a quit loses the queue.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While any first message waits for a chat, that chat shows a line above its compose box, A message is waiting to be sent, gone once none waits
- [ ] #2 On quit, messages still waiting go into the New chat form's draft or the chat's draft (with their files and clip) instead of being lost; checked with a restart
- [x] #3 QML tests for the line and for the quit path, each with a red drill
- [x] #4 Messages restored after a restart are held, never sent by themselves: when their chat is open and its box is empty, the first goes into the box and goes only when you press Send, then the next; the chat's own draft is never touched
- [x] #5 Held messages show their own line above the compose box (e.g. A message wasn't sent before OST closed) while any is there
- [x] #6 A QML test of the restart: zero sends without a press, red when restored messages are queued to send
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Part 2 (#2, #4-#6), main only, its own PR after #1's. Design agreed with the coordinator 2026-12-25.

1. Store: a file of its own, `held`, beside drafts.json in the profile's state folder (owner-only, written whole and atomically, with the account MRI checked as for the outbox and drafts). Not in drafts.json: it is read as chat id -> Draft, and an entry of another shape would fail an older version's whole read on a downgrade. Registered in three places: PROFILE_STATE_STEMS (profile removal, sign-out), the start sweep's own files (backend.rs clean_up_account_files), and account_files.rs all_profiles_state (the old shared folders' sweep: names starting "held" too). A held file that can't be read stops the sweep as drafts and outbox do (state_text None); tested.
2. Items: an id, text, html, media, importance, files (local paths), cloud lines, the clip (path, thumb, size, spec; id and url once stored), written_ms, the account, and where it goes: a chat id, or for a chat not made yet its people and topic. Written on every change, not only at quit.
3. What becomes an item: Main's firstMessages queue; NewChatFirstMessages.waiting and .held (no chat yet); FirstMessageClip's held first message with send, and ClipBoxes.discardAll's keep box (a clip whose Send was pressed while it was being stored: TASK-0973 #5).
4. Clips: a held item's recording isn't deleted at quit, and the sweep keeps it because the held file names it. Missing at restart: the item comes back without its clip and says so; text and files stay. A local file gone at restart is named in the box; the item stays held.
5. Restart: nothing goes by itself. An item with a chat: when that chat is open and its box is empty, the first item goes into the box and goes only at Send, then the next; a chat with its own draft keeps it untouched, and the item waits behind it. Line over the box while any is held: "A message wasn't sent before OST closed", read out once. An item with no chat yet goes back into the New chat form with its people and topic, as givenBack does; no chat is made by itself. If that chat was made just before the quit, sending again from the form can make a second group chat with the same people (a 1:1 opens the same chat).
6. In the box: the item is marked as in the box; its text is then also saved as the chat's draft as you type. After a crash such an item comes back once: files, clip and pictures from the item, the text from the chat's draft if there is one, else the item's.
7. Handover, so nothing goes twice: a text or clip message goes through the outbox. Its entry is written with the item's id, then the item is deleted; at start every item whose id the outbox holds is dropped. Files go without the outbox (send_files_in uploads and posts directly): such an item is deleted when the post succeeds. A crash after the post and before that leaves it held, shown in its box, never sent by itself; a crash before the post brings it back whole (the same question as for any file send in a crash).
8. Sign-out: the held file goes with the profile's state files (sign-out here, a teams-cli logout seen at start), recordings with the account's folder; nothing is written after a sign-out (the drafts' seal). Another account's file is left alone.
9. Tests (QML and Rust), each with a drill:
   - #6: a restart with an item for the open chat and an empty box, zero sends without a press; drill: items fed back into the send queue.
   - A chat with its own draft: untouched, the item waits.
   - A crash with the item in the box: exactly one message comes back, the last typing included.
   - The outbox handover: an item with an outbox entry is dropped at start, one without isn't.
   - A chat not made yet goes back to the form.
   - The sweep stops on an unreadable held file and keeps a recording it names.
   - Sign-out removes the file.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decided with the coordinator (2026-12-24, plan on 0.6.5's send paths): #1's line counts only Main's queue (firstMessages.queues), not a message held for its clip (the clip card shows its own state). #2's waiting messages are kept as a stored list per chat in the account's drafts file (text, formatting, pictures, files, cloud files and the clip with its recording), never in the chat's own draft, under the account they were written in. After a restart they are held (#4, #5): someone who quit yesterday doesn't expect a message to go out when OST starts. Built after the 0.6.5 merge-back.

- #1 built (2026-12-25): "A message is waiting to be sent" over the open chat's compose box while Main's queue holds any for it, gone once none does; a screen reader hears it once as it comes. Teams has no such line, as it keeps no such queue. tst_first_message_waiting_line.qml, four drills red. #2 and #4-#6 come after the merge-back.

- Part 2 design decided (2026-12-25, coordinator): the kept list goes in its own `held` file beside drafts.json, not in the drafts file as the note above says: drafts.json is read as chat id -> Draft, and an entry of another shape would fail an older version's whole read on a downgrade. The plan has the rest.

- 2026-12-25, part 2 on task-1083-held (local, under review): the account's held file (held.json, owner-only, swept and removed with the other state files) keeps what waits in a run, written on every change. After a restart nothing is sent by itself: a chat's held messages go into its box one at a time (never over the chat's own draft, one that arrives later included), and only Send sends them, under the item's own id as the client message id, so the outbox's copy lets it go. A message for a chat not made yet is shown in the New chat form ("This message wasn't sent before OST closed.") and stays held until it's sent or deleted there.
- Known and accepted: files that were being posted when OST died may already have gone and still come back as not sent (a separate task covers that).

2026-12-26 (finisher), #1: branch task-1083-waiting-line-r1, rebased onto main 07b85002e (one conflict in Main.qml's Conversation, both properties kept).
- tst_first_message_waiting_line.qml: 4 passed. Three of its four drills run again on the rebased branch, each red at its predicted assert (any chat's queue, typing row on the line, no line). The fourth (announced on every change) was red on the branch before the rebase only.
- All 172 QML test files on GitHub (Qt 6.10.2) passed (run 52022686446), on a test tree with this and three other finished branches merged. No Rust line changed. qmllint: no category higher than on main (this machine's).
- #1 stays open for a look in the real window: the test uses the real Conversation with a queue handed to it; Main.qml's line that hands it the queue is read, not tested.
- #2 and #4-#6 come on a branch of their own.

- Built so far (#1086): #1, the line over the box, and the line's half of #3. #1-#6 stay open: #1 for the look in the real window, #3 for its quit half, #2 and #4-#6 for the second part.

2026-12-26 (finisher), #2 and #4-#6: branch task-1083-held-r1, on top of the waiting line's branch. Shell's range (d7a7211c8) squashed onto it, then read through as code nobody had approved yet; what that found is fixed in a commit of its own:
- A first message still waiting for its chat had a made-up id and would have gone out under it after a restart: it has a real client message id from when it's asked for.
- Each waiting message carries its writer's account: another account's isn't written to this one's file, nor sent as this one's.
- Signed in again after the sign-in expired, a message still waiting was held too, there to send twice.
- Files that couldn't be sent while another chat was open stayed held beside that chat's draft. The backend now says where the message went.
- Going to another chat and back keeps the box as it was left (a removed file stays removed), and typed text isn't replaced.
- An edited clip not rendered yet is rendered before it's uploaded.
- held.json: written owner-only (private_fs::write_private), removed at sign-out, by teams-cli logout, for another account's sign-in and with a removed profile (the same state files), not written after a sign-out, and its text never in a log line. A test for each except the removed profile, whose call is read only. PRIVACY.md, docs/desktop.md and docs/security/data-flows.md name it.
- QML then: tst_held_messages 26 passed (29 now), tst_new_chat_first_messages 18, tst_first_message_waiting_line 4. 33 QML drills, each red at its predicted assert (one also reddened a second test, both cases of the line it changes).
- Rust, cloud run on Ubuntu 26.04, 2026-12-27, at 25209f1d9 (before the rebase onto the compose work): 1207 desktop and 4734 engine tests passed, clippy both ways, qmllint nothing above the baseline, all 172 QML test files on Qt 6.10.2. Two drill builds with 12 changed rules, red at exactly the 9 and 8 tests predicted before the run. A first run had found two of this branch's own faults: a test's list without held.json, and the two new signals not classed for the masking of names (they carry an id and a place, no names).
- Coverage: this PR's own run, its figures in the PR.
- 2026-12-27, a second cloud run (main 6c2e37b77 with this branch): the base had one red desktop test and one qmllint finding, both this branch's. send_next_as was a sender's name the restart's test didn't know: it sends nothing (it sets the id for the Send after it, each way of which is listed) and is listed with that reason. NewChat.isEmpty read a property that is gone since TASK-0959, so a held message could go over a form whose group's or tag's people were on their way: it asks `awaited` now. The rest: 4854 engine and 156 ost-vfx tests, clippy both ways, all 215 QML test files on Qt 6.10.2; two more drill builds red at the predicted asserts, beside that one test.
- Found while reading for that: a held message with a picture was let go at Send, though its picture goes up first and the message is in memory only until then. It stays held until the outbox has it or it's back in its box or draft, as one with files (test_one_with_a_picture_is_held_until_its_safe, a_held_message_with_pictures_is_let_go_only_once_its_safe; QML drills HK3, HK4 red as predicted). With files, a picture that couldn't go up left it held beside the box's copy: let go too.
- Rebased onto main with TASK-1023 and the edit box's check for lost pictures (one conflict, two functions side by side). Found while rereading: a sign-in while a held message's pictures go up dropped the message and then its held item too; held::done_with keeps the item (a_message_from_before_a_sign_in_lets_go_of_nothing).
- Two more cloud runs, desktop tests only. Before that rebase: 1433 passed; drill (the held one let go before its message is sent) red exactly at a_held_message_with_pictures_is_let_go_only_once_its_safe. After it, at e5223c9a1: 1460 passed, clippy with the test harness; drill (done_with blind to the sign-in) red exactly at its own test, "signed in since". Both as predicted.
- Known: one whose files were being posted when OST died may have gone already.
- Open: #2 with a real restart (quit with a first message waiting, start again, the message in its box, nothing sent without a press), signed in.
- Built so far: #3 to #6 whole, #1 and #2 built and tested; open are a look at the line in the real window (#1) and a real restart, signed in (#2).

- Codex on #1175 found two real losses, both fixed with a third seen while fixing. (1) What you took out of a held message in its box (file, cloud file, clip) was back after the next restart: every change is written now (keepHeldAttachments; what the box couldn't show stays with it, `unshown`). (2) A new chat's first message with files or pictures left held.json when its chat was made, while they were still going up: it's held as it went until they're posted or the outbox has it (goesUp). (3) A text deleted in the box, its file kept, came back after a restart.
- Tests: four new in tst_held_messages (40 passed; one of them eight cases), nine neighbouring QML files green. 12 QML drills, each red at the predicted test and case; CF8 through an exception in the same line instead of its compare.
- Known: a first message the service refuses right at Send stays in its box, its text the chat's draft; its files aren't kept across a restart.

- Codex's second round on #1175 (3d3a4026e): two losses and one security finding, each tried against that code before it was believed, all three right. (1) The rendered clip's path wasn't written to the held message, only its parts, which are deleted once it's rendered: written as soon as it's there, its chat open or not (keepHeldClips). (2) Another device's draft took the held message's files, cloud files and clip: they leave the box with it and are back with it (heldBehind). (3) A held file replaced by a link before the restart would have been sent with what the link leads to: held.json keeps where each path led (every link followed), and that is asked at the restore, at Send and right before the upload (held.rs: Leads, stands, missing). A path that leads elsewhere counts as gone: named, not sent, still held.
- Every place where the box's content is replaced was gone over for the same kind of fault. Found and fixed: New chat's message to somebody there's a chat with took the box from the held one, which came back without what had been written in it; a message that came back unsent was put together with the held one, files included; what was written in a held message was only the chat's draft; a first message waiting for its clip could be replaced by another device's draft or a second first message.
- Tests at that point: tst_held_messages 56 passed (16 more), first_messages_queue.test.mjs 3 (Main.qml's own function, run), six Rust tests with real links in a temporary folder. With nine neighbouring QML files: 166 passed on Qt 6.10.2 and on 6.11.2. All 126 Node test files: 839 passed.
- 17 QML drills, each red at the predicted test and case; CG7 at the next compare of the same test than the one written down, CG12 through an exception instead of its compare.
- Rust, cloud runs on Ubuntu 26.04. Before joining with TASK-1071: nine drills in seven builds, each red at the test predicted, clippy both ways, qmllint nothing above the baseline. After it: 1555 desktop, 156 ost-vfx, 5005 engine and 10 command line tests passed, every QML test file; two more drills (held.json left out of either sign-out list) red in the tests predicted and in two about the same file that weren't. One test of this branch was red in both: it read the old line of the call that says why a message with files didn't go. It asks for the new one now.
- After that fix: 1596 desktop, 156 ost-vfx, 5033 engine and 10 command line tests passed, clippy both ways, the QML lint and the keyboard check clean; QML tests 248 of 250 files, the two red ones went red on main as well when the date turned to 28 December. On main 900dcd6b4: 1605 desktop, 156 ost-vfx, 5069 engine and 10 command line tests and all 877 Node tests passed, clippy both ways.
- Known: between the last check and the read of a held file there is the same short window as for any file attached in this run.

- Joined with TASK-1071 (#1187), which sends New chat's message beside the chat's box: beside the box it goes under its held id and stays in held.json while its files or pictures go up, taken from the message and not from the box. At a quit TASK-1071 alone put a message still waiting there into the chat's draft; with held.json it would have been there twice after a restart, so that is gone and the chat's own draft is left alone. A draft an earlier version wrote stays an ordinary draft.
- #1's line counts the messages beside the box too, which no card shows, also one that couldn't go and waits for a box without a clip of its own. Once that clip is sent or taken out, it comes into the box (it came only when the chat was opened again).
- A held message in the box stays there while New chat's goes; it waits behind only one that comes into the box, also when its chat has just opened.
- Known: a new chat's first message that couldn't go and is back in its box is an ordinary draft from then on. Its text is kept over a restart, its files and clip aren't.
- Tests after joining: tst_held_messages 70 passed; with eleven neighbouring QML files 228 on Qt 6.10.2 and 228 on 6.11.2. All Node test files: 868 passed. The drills above ran once more on the joined code (16; one no longer applies), and 20 for the joining itself: each red at the predicted test, one through an exception instead of its compare.

- Rebased onto main a08a08e36 and then e9c73340d (the second time every commit unchanged). There a file that's gone since is named through the same lines as every other reason a file isn't sent, instead of beside them; test gone_files_are_named_after_every_reason. Its two drills run in an order of their own.
- Cloud run on Ubuntu 26.04 on main a08a08e36: 1770 desktop, 156 ost-vfx, 5200 engine and 10 command line tests passed, clippy both ways. With 13 neighbouring QML files 280 tests passed on Qt 6.10.2 and 280 on 6.11.2. All 887 Node tests passed on main e9c73340d.
- Main has another device's text join a draft with nothing written in it since TASK-1034 (#1238): it comes into the box the way another device's draft does, so a held message there waits behind it, with its files (that way is tested; that this draft takes it is read, not tested).

- Built so far (#1175): #3 to #6, and #1 and #2 as far as tests can show them. Open: the line in the real window (#1) and a real restart, signed in, with a first message waiting (#2).

- Codex's security review of 8f513d6a1 found the window the notes above call known: where a held file leads was asked of its path, and the upload opened the path again. Closed: the file is opened once (held::opened), asked where the open file is, and that one is uploaded (upload_opened_for_chat), its size and time taken from it. A pipe in its place is refused, not waited for. Tried before the fix, in a small program: with the check on the path, a link swapped in was read within a millisecond.
- Tests for it: three in held_tests.rs (one swaps the file and a link all the time while it's opened), one each for a work and a personal account's upload. Red when they should be: with the check, the hand-over and the upload back on the path, 4 tests (the swap, both uploads, and the one that reads the order in the source); without O_NONBLOCK, without O_NOFOLLOW and with the path's size and time, one test each.
- Joined with #1245, which shares a file only once all are up: run on Ubuntu 26.04 on main 1f160b7ea6: 1865 desktop, 156 ost-vfx and 5257 engine tests passed, clippy with and without the desktop's test feature, format. The run before, on main 1b77822186, had one desktop test red, files_are_shared_after_the_uploads_and_before_the_message: it reads the source and looked for the upload under its old name in send_files_in; it names the new one now. returned_files.test.mjs, which reads the same place, was corrected after the run: a file uploaded already still goes as its record (red with the lookup, the record or the single upload taken out).

2026-12-28, after Codex's review of the head with the one open handle:
- In a chat where files can't go (somebody outside the org), a held message came back without its files, cloud files and clip, nothing said so, and Send sent the text alone and let the held message go. Closed: it comes back whole, Send refuses with the chat's sentence until what can't go is taken out (as a new chat's message does), and its clip goes up only where files can go: later, once, if the chat's row had only not loaded yet.
- Tests: seven new rows in tst_held_messages.qml, all red on the code before. Faults put in: files or cloud files left out again, the clip sent up without asking the chat, not sent up once files can go, or not sent up on coming back to the chat: exactly the rows predicted went red. One check stays without a red test: that the clip belongs to the chat shown now, asked before it goes up. Qt lets go of the held message first today, so nothing reaches it.
- The test file counts plain text as sent now. It goes by a signal of its own, which the tests didn't listen to, so "nothing was sent" said nothing about it. All rows still hold.

2026-12-31, after Codex's review of the head above, and going over what a restart does with every state a new chat's first message can be in (in the form, in the queue, in its box waiting for its clip, there while you're in another chat, beside a box that's in use, going up, back in its box, behind a draft), each with its text, pictures, files, cloud files, link settings, "Reshare older file instead", clip, schedule, delivery option and quote:
- One that waited in its box for its clip came back split: its text as the chat's draft, and the whole message held behind that, so its text could be sent twice, the first time without its clip. It's one message now: the file says the chat's draft is its own, and is written together with that draft, also when OST quits. With another device's draft there by then it waits behind that, whole. The files and cloud files attached beside its clip are held with it; they were in neither place.
- "Reshare older file instead" (Teams free) was forgotten, and this device's file would have gone. It's kept with the message, also while the file goes up and for a file that isn't there at one start and is at the next.
- A cloud file still being read when OST closed kept Send refusing for good, and so did one whose link settings were being changed. The first is read again. The second has the link it had before, and the box says "Couldn't update the link settings. Please try again.": no link is made that you didn't ask for just then. The same when the message waited behind another meanwhile.
- A pasted link's card came back as a picked file and stayed for the next message when its own went with a clip. The quote is shown as the chat's meeting allows now, as in every other box.
- What was in order already: in the form and in the queue (kept whole), beside a box in use, going up, the clip in all its states, a schedule that has passed (Send refuses), and schedule, delivery option and quote in the box.
- Tests: tst_held_messages_come_back.qml, 16 rows, all red on the code before. Thirteen faults put in one at a time, each red at the rows predicted: the draft not called its own (in the box, or while you're in another chat), the quit's save written without it, the box's files left out (the same two), the older file's choice not put back, dropped for a file that isn't there, or dropped as it goes up, a cloud file not read again, link settings left as being changed, the pasted link forgotten, the quote as it was kept, and what was read while you were in another chat not written. One row (the older file, its chat left) read the file too early at first and missed two of them; it waits now, and those runs were repeated.
- With 17 neighbouring QML files 347 tests passed on Qt 6.11.2; all 895 Node tests passed. No Rust line changed.

2026-12-31, after Codex's security review of 1f883ab65: a held file that wasn't there when the message was held has no known place. What was at its path after a restart was taken for it as long as it was no link itself, also when a folder on the way was a link by then, and that place was noted as the right one. It counts as gone now, at the restore, at Send and before its upload (held::stands, held::opened), and nothing is noted later (held::missing).
- What it costs: a file that comes back to such a path has to be attached again, under another name while the message still has the old entry. A drive that was mounted when you pressed Send and isn't at the restart is known, so that is as before.
- Tests: a_held_file_not_known_where_it_led_is_never_taken (a real link in the folder's place, across three writes and restarts), and the read of one nobody noted. With the old rule back in stands the first goes red, with it back in opened both, and nothing else. All tests passed on Ubuntu 26.04 (1865 desktop, 156 ost-vfx, 5257 engine), and so did clippy with and without the desktop's test feature.

- The whole suite ran before the last rewrite of a condition in held::missing, which does the same; the 81 held tests and clippy ran after it.

2026-12-31, after Codex's security review of 1e2d7bd6d: Send trimmed each file's line, so "report " was looked for as "report". The held message doesn't have that path, and a path it doesn't have wasn't checked, so a link put there could have sent another of your files. Such a path is refused now, before the upload and when the files come back (held::led). Only the restore still takes one, the clip's recording, and asks no more than whether it's there. Every way a file leaves a box or a picker reads its lines with link_gate::file_lines, untrimmed, and a file:// address keeps a space at its end.
- That also fixes an ordinary fault: a file whose name begins or ends with a space couldn't be sent or uploaded at all.
- Tests: a_held_file_is_known_by_its_whole_name ("report " beside a real link "report") and four smaller ones. Red with the trim back, with the unchecked entry back, and with the address and Send's own trim back, nothing else each time. All tests passed on Ubuntu 26.04 (1869 desktop, 156 ost-vfx, 5257 engine), and so did clippy with and without the desktop's test feature.
- Joined with main 7dd2c35a2a after that: 1975 desktop, 157 ost-vfx and 5328 engine tests passed, clippy both ways; one engine test was red, every_other_reader_of_the_stored_sign_in_says_why, over a file this task doesn't touch. With 17 neighbouring QML files 347 tests passed on Qt 6.11.2 and 6.10.2; all 921 Node tests passed.
<!-- SECTION:NOTES:END -->
